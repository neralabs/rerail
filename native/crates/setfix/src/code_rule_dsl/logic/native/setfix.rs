//! A native semi-naive fixpoint for one recursive component of set-valued relations.
//!
//! `set_fixpoint_open(spec)` reads the relations' current rows (their seeds, which SQL has inserted) and the edge
//! tables. `set_fixpoint_run(name)` runs the waves and inserts the new tuples into the relations' tables.
//! `set_fixpoint_close(name)` frees the component. Between open and close, `set_rel` virtual tables expose each
//! relation's tuples (`full`) or the previous wave's new tuples (`delta`), with a hash index on every column.
//!
//! A rule is one of two kinds:
//! - **Edge.** Linear (one recursive atom), with its non-recursive rest evaluated once by SQL into an edge table
//!   keyed by the variables the rest shares with the recursive atom. A wave joins the atom's delta with the edges
//!   natively.
//! - **Probe.** Anything else: several recursive atoms, or a rest too costly to evaluate on its own (a
//!   demand-guarded rule's rest is the undemanded relation). Its SQL runs once per wave for each recursive atom
//!   whose delta is non-empty, reading that atom from the `delta` vtab and the others from `full`. So the joins
//!   stay set-at-a-time in SQL, and the native side does the deduplication, the delta bookkeeping and the
//!   scheduling. There is no DDL per round, and a statement whose delta is empty does not run.
//!
//! The spec has one item per line, tokens separated by spaces. Symbols and SQL are hex, so they can hold anything:
//!   name <component name>
//!   rel <table> <types> [empty]                types: one char per column, `i` (int or node) or `s` (symbol)
//!   rule <head rel> <src rel> <edge table|-> <edge types|-> key <slot..> ; ecols <slot..> ; pat <tok..> ; head <tok..>
//!   probe <head rel> <delta rel> <hex SQL>     the SQL's columns are the head's
//!   seed <head rel> <hex join>                 a native join run once, in the first wave
//!   join <head rel> <delta rel> <hex join> [<hex join>]   a native probe; the second, if given, runs instead in the
//!                                              wave whose delta is the whole relation (any order, read in full)
//!   request <rel>                              a relation whose new rows the caller answers: a wave that adds to it
//!                                              ends the run (done 2) before any gate opens (`pending`, `add`)
//!   produced <rel>                             a relation only the caller adds to (`add`); not written
//!   gate <done rel> <src rel|-> <quiet rels|-> <gates|->   after a wave in which no quiet relation changed and the
//!                                              listed (earlier) gates have nothing left to pass, the src rows not yet
//!                                              passed join done as its delta (`-`: one row, 0); comma lists
//! Rels are numbered in order. A pattern token is `_`, `v<slot>` (binds the slot, or tests it if already bound),
//! `i:<int>` or `x:<hex symbol>`. The edge table's columns are the key slots, then the ecols slots. A head token is
//! `v<slot>`, `i:<int>`, `x:<hex>` or `cat:<slot>:<slot>` (`@dot` of the symbols: joined by ".", `""` first gives the second).
//! `set_fixpoint_run(name[, max_waves])` returns "new_rows waves visits probe_runs probe_skips solve_ms total_ms
//! per_probe done": per_probe is a comma-separated "ms:rows" for each probe line in spec order, and done is 1 at the
//! fixpoint (new rows are written then), 0 when max_waves stopped it. `set_fixpoint_stats(name)` and
//! `set_fixpoint_reprobe(name, i, hex SQL)` let the caller replan probes between bounded runs.
use rerail_blocks::relation::RelationW;
use rerail_blocks::bistate::{Bistate, ColumnIndex, RowId, Since};
use rerail_blocks::vector::Vector;
use rerail_section::{Handle, Section};
pub mod scalars;
mod bounds;
pub mod liveness;
/// The index-cost spike: column orders as sorted runs of row ids (`RERAIL_INDEX_SPIKE`).
pub mod ordered;
/// A relation's indexes (decision 0112): sorted orders of row ids for the key sets probes bind, one run a wave.
pub mod runs;
pub mod keys;
mod held;
use runs::{Index, RowData};
mod rows;
pub use rows::{Facts, InBlock, Kept, Row, Written, in_chunk, in_chunk_kept, in_chunk_measured};
use rows::{InRelations, Rows};
/// A column's statistics in a fixed size (decision 0112): no index is kept for them.
pub mod sketch;
use sketch::Sketch;
mod join_filter;
mod join_cache;
pub mod rowcode;
use crate::code_rule_dsl::logic::analysis::scalars::Kind as ScalarKind;
use rusqlite::ffi;
use rusqlite::types::{Value, ValueRef};
use rusqlite::vtab::{Context as VContext, CreateVTab, Filters, IndexConstraintOp, IndexInfo, VTab, VTabConnection, VTabCursor, VTabKind};
use rusqlite::{Connection, Error, Result};
use crate::code_rule_dsl::facts::vtab::Scoped;
use std::borrow::Cow;
use hashbrown::HashTable;
use rustc_hash::{FxHashMap as HashMap, FxHasher};
use std::ffi::{CStr, CString};
use std::hash::Hasher;
use std::os::raw::c_int;
use std::sync::atomic::{AtomicU64 as OrderCount, Ordering as AtomicOrdering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock, RwLock};
use std::time::Instant;

/// Strata captured and run again on their own (decision 0095, step 0).
pub mod lab;
/// The join lab's scalar replay: strata known across runs, and what they made (`replay`).
pub mod replay;
pub mod spec;
pub mod steps;
#[cfg(test)]
mod survivor_tests;
#[cfg(test)]
mod maintain_mode_tests;
#[cfg(test)]
mod cut_tests;
#[cfg(test)]
mod class_site_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod key_tests;
#[cfg(test)]
mod index_order_tests;
#[cfg(test)]
mod order_at_close_tests;
#[cfg(test)]
mod loop_lab_tests;
// `bounded_tests` reads the language (`rr::parse_version`), and `retain_tests` the planner's retention: `rerail-logic`'s
// facade of this module mounts them.
#[cfg(test)]
mod view_tests;
#[cfg(test)]
mod base_probe;
mod inputs_tests;
// macOS's: it reads the malloc zones' statistics and logger, an OS fact (decision 0440 step E keeps those there).
#[cfg(all(test, target_os = "macos"))]
mod blocks_compare_tests;
#[cfg(test)]
mod verdict_tests;
#[cfg(test)]
mod block_index_tests;
use spec::{ArchivedArg as Arg, ArchivedJoinItem as JoinItem, ArchivedJoinSpec, ArchivedLine as Line, ArchivedSource as Source, ArchivedStart as Start, ArchivedTok as Tok, ComponentSpec, Join, JoinSpec, Reprobe, Spec};
pub mod closure;
mod forms;
#[cfg(any(test, feature = "test-hooks"))]
pub use forms::executor_names;
mod cands;
mod class_site;
/// The relational lab's write-back over the run's setting (`set_write_back`): 0 the run's, 1 on, 2 off.
#[cfg(any(test, feature = "test-hooks"))]
static TEST_WRITE_BACK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Sets the write-back over the run's (`TEST_WRITE_BACK`): the lab's timed runs without it (2), its checked run with
/// it (1), the run's again (0).
#[cfg(any(test, feature = "test-hooks"))]
pub fn set_write_back(m: u8) {
    TEST_WRITE_BACK.store(m, std::sync::atomic::Ordering::Relaxed);
}

/// Whether a stratum's new rows are inserted into their tables at its end (`RERAIL_SETFIX_WRITE_BACK=0`: not; the
/// rows stay where they lie, counted).
fn write_back() -> bool {
    #[cfg(any(test, feature = "test-hooks"))]
    match TEST_WRITE_BACK.load(std::sync::atomic::Ordering::Relaxed) {
        1 => return true,
        2 => return false,
        _ => {}
    }
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SETFIX_WRITE_BACK").as_deref() != Ok("0"))
}

std::thread_local! {
    /// The settle's way on this thread over the run's: rows kept as they came (1), sorted into the first order (2),
    /// the run's (0). A test's own thread: tests in one process do not set it for each other.
    static TEST_SETTLE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// Sets the settle's way on this thread (`TEST_SETTLE`): sorted, as they came, or the run's (`None`).
#[cfg(any(test, feature = "test-hooks"))]
pub fn set_settle_sorted(sorted: Option<bool>) {
    TEST_SETTLE.set(match sorted { None => 0, Some(false) => 1, Some(true) => 2 });
}

/// Whether a wave's rows are sorted into their relation's first order as they settle, in the run that made them (the
/// classes order and dedup a head's rows: its close and its readers' open order none), not kept in the order they
/// came with that order recorded (`Fresh::settle_as_came`, `RERAIL_SETTLE=came`, a measurement's other side): kept
/// so, the first order was built at the relation's close (`index_rest`), 1.75 s of the `all` corpus's 3.5 s of closes.
fn settle_sorted() -> bool {
    match TEST_SETTLE.get() {
        1 => return false,
        2 => return true,
        _ => {}
    }
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SETTLE").as_deref() != Ok("came"))
}

/// Rows settled as they came (`Fresh::settle_as_came`), over the process: what a test asserts reached that path.
static SETTLED_AS_CAME: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The rows settled as they came since the last call.
pub fn take_settled_as_came() -> u64 {
    SETTLED_AS_CAME.swap(0, std::sync::atomic::Ordering::Relaxed)
}

/// The orders rows settled as they came were found in (`lying_order`), by the relation's first order and the order
/// found (none: rows in no stretch of `IN_ORDER`): rows each. What the lab prints.
static SETTLE_ORDERS: std::sync::Mutex<Option<std::collections::BTreeMap<(Vec<usize>, Vec<usize>), u64>>> = std::sync::Mutex::new(None);

/// The orders rows came in since the last call (`SETTLE_ORDERS`): (first order, order found, rows).
pub fn take_settle_orders() -> Vec<(Vec<usize>, Vec<usize>, u64)> {
    let m = SETTLE_ORDERS.lock().unwrap_or_else(|e| e.into_inner()).take().unwrap_or_default();
    m.into_iter().map(|((a, b), n)| (a, b, n)).collect()
}

/// The order rows `lo..hi` of `d` lie in, as they came: the column they are most in order on (the first order's
/// first, on a tie), then each next column that keeps the rows equal on those before it in order; and the stretches
/// of at least `IN_ORDER` rows between the rows out of that order, each in it. `first`: the relation's first order.
/// `f` on each row `i` of `lo + 1..hi` that orders before the row before it on `cols` (as `runs::cmp_ids`
/// compares them), until `f` returns `true`: the columns read a window of 256 rows at a time where they lie
/// (`RowData::values`), each row compared with the one before it in the window, not two value searches a compare.
/// `false` (nothing done) where `cols` are none or past 8.
fn each_break<D: runs::RowData + ?Sized>(d: &D, k: usize, cols: &[usize], lo: u32, hi: u32, mut f: impl FnMut(u32) -> bool) -> bool {
    const W: usize = 256;
    let m = cols.len();
    if m == 0 || m > 8 {
        return false;
    }
    let mut buf = [[0i64; W]; 8];
    let mut prev = [0i64; 8];
    let mut at = lo;
    while at < hi {
        let n = ((hi - at) as usize).min(W);
        for (j, &c) in cols.iter().enumerate() {
            d.values(at, k, c, &mut buf[j][..n]);
        }
        // Row `x` of the window across its columns' buffers.
        #[allow(clippy::needless_range_loop)]
        for x in 0..n {
            let i = at + x as u32;
            if i > lo {
                let mut ord = std::cmp::Ordering::Equal;
                for j in 0..m {
                    ord = prev[j].cmp(&buf[j][x]);
                    if ord.is_ne() {
                        break;
                    }
                }
                if ord.is_gt() && f(i) {
                    return true;
                }
            }
            for j in 0..m {
                prev[j] = buf[j][x];
            }
        }
        at += n as u32;
    }
    true
}

fn lying_order<D: runs::RowData + ?Sized>(d: &D, k: usize, lo: u32, hi: u32, first: &[usize]) -> Vec<(u32, u32, Vector<usize>)> {
    if hi <= lo || k == 0 {
        return Vec::new();
    }
    // The rows out of order on `cols`, counted to `stop` at most.
    let breaks = |cols: &[usize], stop: usize| {
        let mut n = 0;
        if each_break(d, k, cols, lo, hi, |_| {
            n += 1;
            n > stop
        }) {
            return n;
        }
        for i in lo + 1..hi {
            if runs::cmp_ids(d, k, cols, i - 1, i).is_gt() {
                n += 1;
                if n > stop {
                    break;
                }
            }
        }
        n
    };
    let tries: Vec<usize> = first.iter().copied().chain((0..k).filter(|c| !first.contains(c))).collect();
    let mut cols: Vec<usize> = Vec::new();
    let mut best = usize::MAX;
    loop {
        let mut pick: Option<(usize, usize)> = None;
        for &c in tries.iter().filter(|c| !cols.contains(c)) {
            let mut t = cols.clone();
            t.push(c);
            let b = breaks(&t, pick.map_or(best, |p| p.1).min(hi as usize));
            // A next column only where it puts no row out of the order the columns before it keep.
            if (cols.is_empty() || b <= best) && pick.is_none_or(|p| b < p.1) {
                pick = Some((c, b));
            }
        }
        let Some((c, b)) = pick else { break };
        cols.push(c);
        best = b;
    }
    let mut out = Vec::new();
    let mut start = lo;
    let mut cut = |i: u32| {
        if (i - start) as usize >= IN_ORDER.min((hi - lo) as usize) {
            out.push((start, i, cols.iter().copied().collect()));
        }
        start = i;
    };
    let mut at: Vec<u32> = Vec::new();
    if each_break(d, k, &cols, lo, hi, |i| {
        at.push(i);
        false
    }) {
        at.into_iter().chain([hi]).for_each(&mut cut);
    } else {
        for i in lo + 1..=hi {
            if i == hi || runs::cmp_ids(d, k, &cols, i - 1, i).is_gt() {
                cut(i);
            }
        }
    }
    out
}
pub use class_site::{CompRows, DeviceClass, Inputs};
mod kinds;
#[cfg(any(test, feature = "test-hooks"))]
pub use kinds::{batched_rows_for_tests as kind_batched_rows, force_for_tests as kind_batches_forced};
#[cfg(any(test, feature = "test-hooks"))]
pub use scalars::built_whole_for_tests as summaries_built_whole;
#[cfg(any(test, feature = "test-hooks"))]
pub use kinds::term_atoms_for_tests as node_text_term_atoms;
/// A node's text read as its term's atom (decision 0706 E1), counted for the tests: the device's decode's too.
pub use kinds::count_term_atom_for_tests;
#[cfg(any(test, feature = "test-hooks"))]
pub use kinds::{keyed_force_for_tests as keyed_batches_forced, keyed_rows_for_tests as keyed_batched_rows};
#[cfg(any(test, feature = "test-hooks"))]
pub use kinds::{span_force_for_tests as span_batches_forced, spanned_rows_for_tests as spanned_rows};
#[cfg(any(test, feature = "test-hooks"))]
pub use access::value_indexes_built_for_tests as value_indexes_built;
#[cfg(any(test, feature = "test-hooks"))]
pub use cands::value_bit_tests_for_tests as value_bit_tests;
pub mod access;
mod sorted_hash;
mod bitmaps;
mod serving;
pub mod table;
pub mod level;
// cratify: `device` is rerail-device-metal's (it mounts it)
pub use crate::code_rule_dsl::logic::device::{Report as DeviceReport, take_report as device_report};
use crate::code_rule_dsl::logic::device::{JoinPlan, solver};

fn err(m: impl Into<String>) -> Error { Error::UserFunctionError(m.into().into()) }

/// Symbols are the store's atoms (`content_store::atoms`, C12), so a symbol column holds atom ids and joins
/// directly with fact families' atom columns. T numbered symbols per process and stored them as text.
/// A run interns the symbols it creates (`cat`) in the process's arena of the database, the one the store uses
/// (decision 0049): they are pending until a write transaction or a due flush appends them, and SQL sees them
/// through the `atoms` virtual table meanwhile. `buf`: scratch for `cat`, so joining two symbols allocates only when
/// the result is new. `failed`: the first interning that failed (the atoms lease not obtained), returned by `check`
/// at the run's next boundary; its symbol is -1, which matches nothing.
pub struct Interner { pub atoms: Arc<crate::content_store::atoms::Atoms>, buf: String, failed: Mutex<Option<String>>,
                       /// A morsel's texts not yet atoms (`Deferred`): none is interned while it walks.
                       deferred: Option<Box<Deferred>> }

/// The texts a morsel of a walk made that are not atoms yet, each under a value of its own from `DEFERRED` on, in the
/// order the morsel first made them. The walk's merge interns every morsel's in the morsels' order, which is the
/// order one walk would have made them in, so each gets the atom one walk would have given it, and the morsels'
/// rows are read with those atoms in place of these values (`morsels`). The morsels then intern nothing as they
/// walk: no atom's id follows the threads' timing, and no morsel takes the arena's every shard to write.
/// Each text held once, in `texts`; `at` finds it by its text, a slot an index into `texts` (a text held as its
/// key too was a copy a deferred text: 1.62 M on cold PostHog).
#[derive(Default)]
struct Deferred { texts: Vec<String>, at: hashbrown::HashTable<u32> }

impl Deferred {
    fn hash(s: &str) -> u64 {
        use std::hash::BuildHasher as _;
        foldhash::fast::FixedState::with_seed(0).hash_one(s)
    }
    /// The place of text `s`, if deferred.
    fn find(&self, s: &str) -> Option<u32> {
        self.at.find(Self::hash(s), |&i| self.texts[i as usize] == s).copied()
    }
    /// Defers `s` (not deferred yet): its place.
    fn add(&mut self, s: &str) -> u32 {
        let at = self.texts.len() as u32;
        self.texts.push(s.to_owned());
        let texts = &self.texts;
        self.at.insert_unique(Self::hash(s), at, |&i| Self::hash(&texts[i as usize]));
        at
    }
}


/// The first value of a text a morsel deferred (`Deferred`): past every atom (`Sym` is 32 bits) and below every node
/// (whose document is in the high 32 bits, from 0x6000… on).
const DEFERRED: i64 = 1 << 40;

/// A database's shared symbols: its interner, behind the lock that `sym_atom`, `sym_cat` and `cat_symbols`
/// write under, with its atom arena beside the lock. The arena is the interner's own and never changes, so a
/// loader's cursor (`Interner::for_loading`, at every component's open) reads it without the lock: it waited there
/// behind the SQL functions' writes, 2,004 of 2,204 samples parked (Q203 item 3, ab71).
pub struct Symbols { atoms: Arc<crate::content_store::atoms::Atoms>, cursor: RwLock<Interner> }

impl Symbols {
    fn new(atoms: Arc<crate::content_store::atoms::Atoms>) -> Symbols {
        Symbols { atoms: Arc::clone(&atoms), cursor: RwLock::new(Interner { atoms, buf: String::new(), failed: Mutex::new(None), deferred: None }) }
    }
    /// The atom arena the symbols are in, read without the lock.
    pub fn atoms(&self) -> &Arc<crate::content_store::atoms::Atoms> { &self.atoms }
}

impl std::ops::Deref for Symbols {
    type Target = RwLock<Interner>;
    fn deref(&self) -> &RwLock<Interner> { &self.cursor }
}

impl Interner {
    /// A loader's scratch cursor over the same atom arena. Loading SQL may call sym_text/sym_atom,
    /// so it must not hold the registered cursor's lock across SQLite execution; nor does it take it.
    fn for_loading(shared: &Symbols) -> Self {
        Self { atoms: Arc::clone(shared.atoms()), buf: String::new(), failed: Mutex::new(None), deferred: None }
    }
    /// Whether the walk has deferred no text: an atom interned now is the value every read of its text gives.
    fn defers_none(&self) -> bool {
        self.deferred.as_ref().is_none_or(|d| d.texts.is_empty())
    }
    /// The text `v` stands for if it is a text this morsel deferred.
    fn deferred_text(&self, v: i64) -> Option<&str> {
        let d = self.deferred.as_ref()?;
        let at = usize::try_from(v.checked_sub(DEFERRED)?).ok()?;
        d.texts.get(at).map(String::as_str)
    }
    /// The atom `id` would give `s`, if it would not make one (`Atoms::existing`): found as interning finds it, with
    /// no read interning would not make. In a morsel, a text it deferred is its deferred value.
    fn held(&self, s: &str) -> Option<i64> {
        self.atoms.existing(s).map(i64::from).or_else(|| Some(DEFERRED + i64::from(self.deferred.as_ref()?.find(s)?)))
    }
    /// `v`, unless it is a text this walk made and deferred: no row of a relation the walk reads holds one, so a probe
    /// of it (`PROBE_OUT`) matches nothing, as a text that is no atom (decision 0666: the device's atoms find, which
    /// knows the atoms from before the walk, drops the row at the same step).
    fn before_walk(&self, v: Option<i64>) -> Option<i64> {
        v.filter(|&v| self.deferred_text(v).is_none())
    }
    /// The value of text `s`: its atom (interned when new), or a morsel's deferred value.
    pub fn id(&mut self, s: &str) -> i64 {
        if self.deferred.is_some()
            && let Some(v) = self.held(s)
        {
            return v;
        }
        if let Some(d) = self.deferred.as_mut() {
            return DEFERRED + i64::from(d.add(s));
        }
        match self.atoms.intern(s) {
            Ok(atom) => i64::from(atom),
            Err(e) => {
                self.failed.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(|| e.to_string());
                -1
            }
        }
    }
    /// The atom arena the symbols are in (the device interns the texts it makes into it).
    pub fn atoms(&self) -> &Arc<crate::content_store::atoms::Atoms> { &self.atoms }
    /// The atom of `s` in this process's arena (`symbols` read the database's atoms into it).
    fn get(&self, s: &str) -> Option<i64> { self.atoms.get(s).map(i64::from).or_else(|| Some(DEFERRED + i64::from(self.deferred.as_ref()?.find(s)?))) }
    /// Atom `v`'s text, reading the database's atoms written since `symbols` when `v` is past the arena; "" if there
    /// is no such atom or they could not be read (a join step has no error to return: it matches as it did before).
    pub fn name(&self, v: i64) -> String {
        if let Some(t) = self.deferred_text(v) {
            return t.to_owned();
        }
        let Ok(atom) = crate::content_store::atoms::Sym::try_from(v) else { return String::new() };
        self.atoms.with_str(atom, str::to_owned).or_else(|| self.atoms.value(atom).ok().flatten()).unwrap_or_default()
    }
    /// `f` of atom `v`'s text, as `name` reads it, borrowed where the arena holds it (no text made). `f` runs under
    /// the arena's read lock: it must not intern or read atoms.
    pub fn with_name<R>(&self, v: i64, f: impl FnOnce(&str) -> R) -> R {
        if let Some(t) = self.deferred_text(v) {
            return f(t);
        }
        let Ok(atom) = crate::content_store::atoms::Sym::try_from(v) else { return f("") };
        let mut f = Some(f);
        if let Some(r) = self.atoms.with_str(atom, |s| (f.take().expect("called once"))(s)) {
            return r;
        }
        let owned = self.atoms.value(atom).ok().flatten().unwrap_or_default();
        (f.take().expect("called once"))(&owned)
    }
    /// Whether `v` is an atom of the database, read as `name` reads it.
    fn known(&self, v: i64) -> Result<bool> {
        if self.deferred_text(v).is_some() {
            return Ok(true);
        }
        let Ok(atom) = crate::content_store::atoms::Sym::try_from(v) else { return Ok(false) };
        Ok(self.atoms.with_str(atom, |_| ()).is_some() || self.atoms.value(atom).map_err(|e| err(e.to_string()))?.is_some())
    }
    /// The first interning that failed since the last check. Taken under a read of the shared symbols: a write
    /// waited on the device's read of them for its whole fixpoint, and every reader after queued behind it.
    fn check(&self) -> Result<()> {
        match self.failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() { Some(e) => Err(err(e)), None => Ok(()) }
    }
}

/// The shared object's symbols of each database (decision 0442), kept from run to run with their arena: a run need not read a large
/// store's atoms again. They hold no file open: the store's last handle closes them (`ContentStore`'s drop).
/// `RERAIL_LEVELS_ON_CYCLES`: a leveled component keeps levels only on its relations on a cycle (`open`).
#[derive(Default)]
struct DatabaseSymbols(Mutex<HashMap<String, Arc<Symbols>>>);
/// The symbols of `conn`'s database: the shared object's arena of it.
pub fn symbols(conn: impl Scoped) -> Result<Arc<Symbols>> {
    let conn = conn.db();
    // A connection's symbols are found once (by its path) and kept for it until it closes (`forget_scope`).
    let on = on(conn);
    if let Some(s) = on.syms.lock().as_ref() {
        sketch_atoms_from(s);
        return Ok(Arc::clone(s));
    }
    let s = symbols_by_path(conn)?;
    forgotten_on_close();
    *on.syms.lock() = Some(Arc::clone(&s));
    sketch_atoms_from(&s);
    Ok(s)
}

/// The run's atoms, whose texts' hashes its sketches of symbol columns count by (`sketch::text_hash`, decision 0742):
/// the first symbols the run reads.
#[derive(Default)]
struct SketchAtoms(parking_lot::Mutex<Option<Arc<crate::content_store::atoms::Atoms>>>);

fn sketch_atoms_from(s: &Symbols) {
    if sketch::text_hash() {
        crate::code_rule_dsl::logic::run::local::<SketchAtoms>().0.lock().get_or_insert_with(|| Arc::clone(s.atoms()));
    }
}

/// The columns of each relation the program declares symbols (`sym`): over atoms the spec types them as integers
/// (`i`, the planner's `sym_char`), so the planner notes them here for the sketches (`sketch::text_hash`).
#[derive(Default)]
struct SymbolColumns(parking_lot::Mutex<rustc_hash::FxHashMap<String, Vec<bool>>>);

/// Notes `rel`'s symbol columns (`SymbolColumns`), where the run sketches symbols by their texts.
pub fn note_symbol_columns(rel: &str, syms: impl Iterator<Item = bool>) {
    if sketch::text_hash() {
        crate::code_rule_dsl::logic::run::local::<SymbolColumns>().0.lock().entry(rel.to_owned()).or_insert_with(|| syms.collect());
    }
}

/// `f` of the hash column `c` of `table` is sketched by (`sketch::StatHash`): its texts' where the run counts symbols
/// so and the column holds symbols, else none (`mix`).
fn with_stat_hash<R>(table: &str, c: usize, f: impl FnOnce(sketch::StatHash<'_>) -> R) -> R {
    let sym = sketch::text_hash() && crate::code_rule_dsl::logic::run::local::<SymbolColumns>().0.lock().get(table).is_some_and(|s| s.get(c) == Some(&true));
    let atoms = if sym { crate::code_rule_dsl::logic::run::local::<SketchAtoms>().0.lock().clone() } else { None };
    match atoms {
        Some(a) => a.with_hashes(|hash| {
            let by = |v: i64| match u32::try_from(v) {
                Ok(id) if v < DEFERRED => hash(id).unwrap_or_else(|| sketch::mix(v)),
                _ => sketch::mix(v),
            };
            f(Some(&by))
        }),
        None => f(None),
    }
}
/// The path of `conn`'s main database (`""` in memory), found once per connection and kept until it closes
/// (`forget_scope`): SQLite's `sqlite3_db_filename` takes the connection's mutex at every call.
fn conn_path(conn: impl Scoped) -> Arc<str> {
    let conn = conn.db();
    let on = on(conn);
    if let Some(p) = on.path.lock().as_ref() {
        return Arc::clone(p);
    }
    forgotten_on_close();
    // Off the run's thread (a strand, decision 0113) the path is not known unless the run's thread found it
    // (`prime`): not kept, so the run's own lookup finds it.
    let Ok(sql) = conn.sql() else { return Arc::from("") };
    let p: Arc<str> = Arc::from(sql.path().unwrap_or_default());
    *on.path.lock() = Some(Arc::clone(&p));
    p
}

/// What a stratum off the run's thread reads of its connection, found here first (decision 0113): its path and its
/// symbols, kept by its scope.
pub fn prime(conn: &Connection) -> Result<Arc<crate::content_store::atoms::Atoms>> {
    conn_path(conn);
    let syms = symbols(conn)?;
    Ok(Arc::clone(syms.atoms()))
}
/// What the evaluator keeps for one connection (decision 0442): on the connection itself (`vtab::ConnData`), dropped
/// as it closes, or (its relations and components) as a run reuses it (`forget_engine`). Two connections, on any
/// threads, never reach each other's.
#[derive(Default)]
pub struct OnConn {
    /// Its main database's path (`conn_path`): SQLite's `sqlite3_db_filename` takes the connection's mutex.
    path: parking_lot::Mutex<Option<Arc<str>>>,
    /// Its symbols (`symbols`).
    syms: parking_lot::Mutex<Option<Arc<Symbols>>>,
    /// Its open components, by name.
    components: parking_lot::Mutex<HashMap<String, Arc<Mutex<Component>>>>,
    /// The relations of components run with `nowrite`, by table, until they are materialized.
    derived: parking_lot::Mutex<HashMap<String, Arc<InRel>>>,
    /// The relations `adopt`ed into its next run.
    adopted: parking_lot::Mutex<std::collections::BTreeSet<String>>,
    /// Input relations loaded for joins, by spec, for the run that loaded them (`INPUTS` before: see `forget_inputs`).
    inputs: parking_lot::Mutex<HashMap<spec::InputKey, Arc<InRel>>>,
    /// Relations whose rows change between its native runs (`keep_inputs`).
    changing: parking_lot::Mutex<Option<std::collections::BTreeSet<String>>>,
    /// The given versions of a run's changed reads (`give_versions`), by table: `Old`, `Minus`, `Plus`, `New`.
    given: parking_lot::Mutex<HashMap<String, [Arc<InRel>; 4]>>,
    /// Told to the machine's `Held` (heap sampling on): the profile reads its relations at the footprint's peak.
    noted: std::sync::atomic::AtomicBool,
    /// The histograms `step_histograms` counted off its runs' input relations, by the relation's id, the step's
    /// constants, the columns and the sample's cap: an input's rows do not change while it lives, and a rule split
    /// by constants into many lines (one per pair of kinds) asks the same of each. Each kept while its relation lives:
    /// a relation released (decision 0592) took its histograms with it only when the chunk's relations went, and they
    /// were what stood at the peak of them (ab197).
    histograms: parking_lot::Mutex<HashMap<(u64, Vec<(usize, i64)>, Vector<usize>, usize), (std::sync::Weak<InRel>, Histogram)>>,
}

/// What the evaluator keeps for `conn` (`OnConn`).
fn on(conn: impl Scoped) -> Arc<OnConn> {
    let on = conn.db().data().get::<OnConn>();
    if rerail_prof::heap::on() && !on.noted.swap(true, std::sync::atomic::Ordering::Relaxed) {
        let held = crate::code_rule_dsl::logic::profile::machine::<Held>();
        let mut h = held.0.lock();
        h.retain(|w| w.strong_count() > 0);
        h.push(Arc::downgrade(&on));
        let _ = crate::code_rule_dsl::logic::profile::machine::<crate::code_rule_dsl::logic::profile::memory::RelationsByName>().0.set(held_by_name);
    }
    on
}

/// The connections' evaluator state, while each lives (heap sampling on): what `held_by_name` reads.
#[derive(Default)]
struct Held(parking_lot::Mutex<Vec<std::sync::Weak<OnConn>>>);

/// The runs' relations held now, by name: their rows, columns, values' bytes (allocated), and the runs holding one
/// of that name; most bytes first. A run's derived relations, and its loaded inputs as `input: <spec>`.
/// The rows `r` holds of the run's, as the memory profile counts them (`held_by_name`). A view holds none: its rows are
/// its source's, read where they lie, and its length is not asked, as a source made on lookup makes every row for it
/// (the memory sampler's thread held 87 MB of `within`'s rows on the M3's 300 files, made only for this count).
pub(crate) fn rows_held(r: &InRel) -> usize {
    if r.view.is_some() { 0 } else { r.len() }
}

/// The relations `conn`'s runs hold now, its derived ones and its loaded inputs (`input: <spec>`): name, rows, columns,
/// and bytes of values, of rows' levels, and of its dedup set, dead bits and indexes (`InRel::held_bytes`). What a
/// chunk holds at its end, for the profile (`a chunk's relations at its end`).
pub fn held_on(conn: impl Scoped) -> Vec<(String, usize, usize, [usize; 3])> {
    let on = on(conn);
    let row = |name: String, r: &InRel| {
        let (values, levels, index) = r.held_bytes();
        (name, rows_held(r), r.k, [values, levels, index])
    };
    let mut out: Vec<_> = on.derived.lock().iter().map(|(n, r)| row(n.clone(), r)).collect();
    out.extend(on.inputs.lock().iter().map(|(key, r)| row(format!("input: {}", key.sql.chars().take(80).collect::<String>()), r)));
    out
}

pub fn held_by_name() -> Vec<(String, usize, usize, usize, usize, usize, usize)> {
    let held = crate::code_rule_dsl::logic::profile::machine::<Held>();
    let conns: Vec<Arc<OnConn>> = held.0.lock().iter().filter_map(std::sync::Weak::upgrade).collect();
    let mut by: HashMap<String, (usize, usize, usize, usize, usize, usize)> = HashMap::default();
    let mut add = |name: String, r: &InRel| {
        let e = by.entry(name).or_default();
        e.0 += rows_held(r);
        e.1 = r.k;
        e.2 += r.held_bytes().0;
        e.3 += 1;
        // What of its values' room is in memory, and of its indexes'.
        e.4 += r.rows.resident_bytes();
        e.5 += r.rows.index_resident_bytes();
    };
    for c in &conns {
        for (name, r) in c.derived.lock().iter() {
            add(name.clone(), r);
        }
        for (key, r) in c.inputs.lock().iter() {
            add(format!("input: {}", key.sql.chars().take(80).collect::<String>()), r);
        }
    }
    let mut out: Vec<(String, usize, usize, usize, usize, usize, usize)> = by.into_iter().map(|(n, (rows, k, b, runs, res, ix))| (n, rows, k, b, runs, res, ix)).collect();
    out.sort_by_key(|o| std::cmp::Reverse(o.3));
    out
}
fn symbols_by_path(conn: impl Scoped) -> Result<Arc<Symbols>> {
    let conn = conn.db();
    let key = conn_path(conn).to_string();
    let held_ = crate::code_rule_dsl::logic::profile::shared::<DatabaseSymbols>();
    let mut syms = held_.0.lock().unwrap();
    let atoms = crate::content_store::atoms::Atoms::for_connection(conn.sql()?);
    // A store created again at the same path has new atoms (`Atoms::for_database`, checked by `Atoms::attach`).
    if let Some(s) = syms.get(&key) && Arc::ptr_eq(s.atoms(), &atoms) {
        return Ok(Arc::clone(s));
    }
    // An arena made after the store was written holds none of its atoms yet: the run's SQL and joins read them.
    atoms.read_stored().map_err(|e| err(e.to_string()))?;
    let s = Arc::new(Symbols::new(atoms));
    syms.insert(key, Arc::clone(&s));
    Ok(s)
}

/// The symbol of `text` in `conn`'s symbols, where it has one (a rule's text constant as its column holds it).
pub fn symbol_id(conn: impl Scoped, text: &str) -> Result<Option<i64>> {
    Ok(symbols(conn)?.read().unwrap().get(text))
}

/// Intern a whole producer result without SQLite callbacks or a lock held across SQL.
pub fn intern_batch<'a>(conn: &Connection, texts: impl IntoIterator<Item = &'a str>) -> Result<Vector<i64>> {
    let shared = symbols(conn)?;
    // All at once (`Atoms::intern_all`): hashed outside the arena's locks, the new ones given ids under one write lock.
    // One at a time, each new text took the write lock alone, and the chunks' threads queued on it.
    let texts: Vec<&str> = texts.into_iter().collect();
    let ids = shared.atoms().intern_all(&texts).map_err(|e| err(e.to_string()))?;
    Ok(ids.iter().map(|&a| i64::from(a)).collect())
}

/// `sym_text(a)` read from `conn`'s symbols in memory, without a statement: the text of a request's atom, answered in a
/// wave (decision 0104).
pub fn sym_text_of(conn: &Connection, a: i64) -> Result<String> {
    let syms = symbols(conn)?;
    let s = syms.read().unwrap();
    if !s.known(a)? {
        return Err(err(format!("no symbol {a}")));
    }
    Ok(s.name(a))
}

/// `sym_text(a)`, `sym_atom(text)` and `sym_cat(a, b)` (`@dot`: `a.b`, `"" . b` is `b`) over `conn`'s symbols: the planner's SQL holds symbols
/// as atoms (decision 0009), and these are the only places it reads or makes their text. NULL gives NULL. Also
/// registers `atoms` on `conn` (decision 0049; its opener registered the store's commit hook, `Atoms::install`).
pub fn register_symbols(conn: &Connection) -> Result<()> {
    use rusqlite::functions::FunctionFlags;
    crate::content_store::atoms::Atoms::attach(conn)?;
    let det = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    let syms = symbols(conn)?;
    let s = Arc::clone(&syms);
    conn.create_scalar_function(c"sym_text", 1, det, move |ctx| {
        let Some(a) = ctx.get::<Option<i64>>(0)? else { return Ok(None) };
        let s = s.read().unwrap();
        if !s.known(a)? {
            return Err(err(format!("no symbol {a}")));
        }
        Ok(Some(s.name(a)))
    })?;
    let s = Arc::clone(&syms);
    conn.create_scalar_function(c"sym_atom", 1, det, move |ctx| {
        let Some(t) = ctx.get::<Option<String>>(0)? else { return Ok(None) };
        let mut s = s.write().unwrap();
        let id = s.id(&t);
        s.check()?;
        Ok(Some(id))
    })?;
    conn.create_scalar_function(c"sym_cat", 2, det, move |ctx| {
        let (Some(a), Some(b)) = (ctx.get::<Option<i64>>(0)?, ctx.get::<Option<i64>>(1)?) else { return Ok(None) };
        let mut s = syms.write().unwrap();
        for v in [a, b] {
            if !s.known(v)? {
                return Err(err(format!("no symbol {v}")));
            }
        }
        let id = cat(&mut s, a, b);
        s.check()?;
        Ok(Some(id))
    })?;
    Ok(())
}

/// Decode a composed output through the shared atom arena, without a SQL query per row.
/// The texts of `atoms`, read under one lock of `conn`'s symbols.
pub fn symbol_texts(conn: &Connection, atoms: &[i64]) -> Result<Vec<String>> {
    let symbols = symbols(conn)?;
    let s = symbols.read().unwrap();
    atoms.iter().map(|&a| if s.known(a)? { Ok(s.name(a).to_owned()) } else { Err(err(format!("no symbol {a}"))) }).collect()
}

pub fn symbol_text(conn: &Connection, atom: i64) -> Result<String> {
    let symbols=symbols(conn)?;
    let s=symbols.read().unwrap();
    if !s.known(atom)? {return Err(err(format!("no symbol {atom}")))}
    Ok(s.name(atom).to_owned())
}

/// Whether a maintained component's first wave is its input changes' seeds, not its kept rows (`plan::reads_change`,
/// decision 0122 §2): the default; `RERAIL_WAVE0=kept` makes the kept rows the first wave's delta, as before (a
/// measurement aid). Read at each stratum planned, so a test can set it; the spec carries the choice (`KeptOld`).
pub fn wave0_changes() -> bool {
    !crate::code_rule_dsl::logic::profile::var("RERAIL_WAVE0").is_ok_and(|v| v == "kept")
}

/// Appends the symbols pending in `conn`'s database if a flush is due (decision 0049 §4.2): a run's end.
pub fn flush_symbols(conn: &Connection) -> Result<()> {
    crate::content_store::atoms::Atoms::for_connection(conn).flush_if_due(conn).map_err(|e| err(e.to_string()))
}

enum Pat { Any, Slot(usize), Int(i64), Sym(i64) }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Term { Slot(usize), Const(i64), Cat(usize, usize) }

fn hash_vals(vals: impl Iterator<Item = i64>) -> u64 {
    let mut h = FxHasher::default();
    for v in vals { h.write_i64(v); }
    h.finish()
}

/// `RERAIL_INDEX_REPORT` (the index-cost spike): every probe of a relation, by its name and the key columns it binds
/// (`+delta` for a probe of the delta alone), and the planner's reads of its per-column indexes (`[stats]`,
/// `[postings]`, `[lead]`). Measurement only: nothing reads it but the report.
pub mod probed {
    use rerail_blocks::vector::Vector;
    use std::collections::HashMap;
    /// The run's probes (decision 0442).
    #[derive(Default)]
    struct Probes(std::sync::Mutex<HashMap<(String, Vector<usize>), u64>>);
    #[inline]
    pub fn on() -> bool {
        rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_INDEX_REPORT").is_some())
    }
    #[inline]
    pub(crate) fn note(rel: &str, cols: impl Iterator<Item = usize>) {
        if on() {
            add(rel, cols.collect());
        }
    }
    #[cold]
    fn add(rel: &str, mut cols: Vector<usize>) {
        cols.sort_unstable();
        cols.dedup();
        crate::code_rule_dsl::logic::run::with_local(|p: &Probes| *p.0.lock().unwrap_or_else(|e| e.into_inner()).entry((rel.to_owned(), cols)).or_insert(0) += 1);
    }
    /// The probes since the last `take`.
    pub fn take() -> HashMap<(String, Vector<usize>), u64> {
        crate::code_rule_dsl::logic::run::local_if_any::<Probes>().map(|p| std::mem::take(&mut *p.0.lock().unwrap_or_else(|e| e.into_inner()))).unwrap_or_default()
    }
}

/// The rows a reader of a relation's live rows takes at a time (`InRel::each_live_batch`).
pub const LIVE_BATCH: usize = 4096;

/// Whether row `id` is dead in bitset `dead` (a relation started from a kept one, its deleted rows marked, not
/// removed: decision 0090 step 4). Empty: none is.
#[inline]
pub fn is_dead(dead: &[u64], id: u32) -> bool {
    !dead.is_empty() && dead.get(id as usize >> 6).is_some_and(|w| w >> (id & 63) & 1 == 1)
}
/// A bitset of dead rows that grows: a step's own or a relation's, in its block.
trait Bits: std::ops::DerefMut<Target = [u64]> {
    fn grow_to(&mut self, n: usize);
}
impl Bits for Vector<u64> {
    fn grow_to(&mut self, n: usize) {
        self.resize(n, 0);
    }
}
fn kill(dead: &mut impl Bits, id: u32) -> bool {
    let w = id as usize >> 6;
    if dead.len() <= w {
        dead.grow_to(w + 1);
    }
    let was = dead[w] >> (id & 63) & 1 == 1;
    dead[w] |= 1 << (id & 63);
    !was
}
/// A relation's tuples in insertion order, flat (`k` columns each); `lo..hi` is the previous wave's delta, the rows
/// added in wave `wave`. `idx`: its orders (decision 0112), sorted row ids, one for each chain of key sets its probes
/// bind (`want`); the first holds every column and is the dedup test. Each is a list of runs: a wave's rows become one
/// run when its delta is set (`set_delta`), so rows `indexed..n`, pushed since, are in none yet: `pending` holds them
/// for the dedup test until then. `sketches`: each column's statistics (`Sketch`), over rows `..indexed`.
/// `dead`: rows deleted but kept in place (`based`), which every reader skips; `ndead` of them.
/// `level`: each row's level (decision 0090, levels for recursive strata): `lbase` plus the wave that pushed it, or
/// the kept row's level for a row started from a kept relation. A row's level is above the levels of the rows it was
/// first derived from, as they were pushed in earlier waves; `lbase` is above every kept row's level in the
/// component, so a maintained run's new rows are above the rows they read.
pub struct Rel { table: String, types: Vec<u8>, pub k: usize, pub n: usize, data: Rows, stored: usize, lo: usize, hi: usize,
             wave: u32, idx: Vec<Index>, serves: Vec<Vec<Vector<usize>>>, indexed: usize, pending: keys::RowSet, sketches: Vec<Sketch>,
             /// The orders it writes for its later readers (`want_order`, the order planner's), by place in `idx` (bit i).
             later: u64,
             /// Each column's least and greatest value over rows `0..indexed` (dead ones too), counted with the
             /// sketches (`indexed_to_n`): a bound a device sort packs a row's key to. `[MAX, MIN]` with no rows.
             pub ranges: Vec<[i64; 2]>,
             /// Its dead rows (bit `id`), in its rows' block (decision 0478 step 5d): handed to its block relation when
             /// it is frozen.
             dead: rerail_blocks::vector::Vector<u64>, ndead: usize, summaries: scalars::Pool,
             /// Its row ranges known to be in an order already (decision 0180), recorded as its waves write them.
             sorted: runs::Sorted,
             /// The kept relation it started as (`InRel::delta_since`).
             from: Option<Origin>,
             /// Each row's level (decision 0090: `lbase` plus the wave that pushed it), while every row has one.
             /// Each row's level, in a block (decision 0478 R5).
             level: rerail_blocks::vector::Vector<u32>, lbase: u32,
             /// Whether its rows get levels: only a relation of a recursive stratum reads them (`open`), and at 4
             /// bytes a row they are not held for the others.
             leveled: bool,
             /// Its statistics kept as its rows come (`kept_stats`), the planner's form of them kept by delta
             /// (decision 0096): its live rows `..indexed`, each kill taken out as it is made (`uncount_row`).
             stats: Option<KeptStats>,
             /// A lattice relation's key and join (`lattice` lines): one live row a key, its value the join of all the
             /// key's values derived (`Lat::fold`). `None`: a set.
             lat: Option<Box<Lat>>,
             /// The maintain mode's level cap (decision 0364): while a recursive candidate is checked, a row of this
             /// level or above is no row (`dead`), as a row present only below the candidate's level supports it.
             /// `u32::MAX`: none.
             cap: u32,
             /// Declared sorted (`.decl … sorted`, decision 0456 K7): its live rows laid out sorted on column 0 (one
             /// sort column, decision 0678 step 8) when its component is done (`InRel::moved`).
             ordered: bool,
             /// The keys its layout declares (`key` lines, decision 0361 step 6), each checked as rows are written;
             /// and those a second row of a key broke, not checked again, until `key_breaks` takes them.
             keyed: Vec<KeyCheck>, broke: Vec<Vector<usize>>,
             /// The room past its rows its wave's writers write their rows into, where they will lie (decision 0353
             /// step 6, row 8; `Fresh`), from the first row a wave derives for it until the wave's end takes them
             /// (`push_fresh`). Nothing is pushed while it is open.
             room: std::sync::OnceLock<Arc<rows::WaveRoom>>,
             /// A set relation's rows `0..members_n` by their values' hash (`keys::RowSet`, in its rows' block): a
             /// head row a rule derives again is found there as it is offered (`Fresh::offer`) and never written,
             /// sorted or merged (on flow0, 2.17M derived for 567k kept). Filled to `n` as each wave's rows land
             /// (`push_fresh`); read only while it holds every row (`members_n == n`).
             members: keys::RowSet, members_n: usize,
             /// Rows written one at a time (`push`), not by a wave's settle or a device's lot: the profile's count of
             /// rows whose writer noted no order.
             pushed_one: u64,
             /// Where those rows were pushed from, each site's count (`push`'s caller).
             pushed_at: Vec<(&'static std::panic::Location<'static>, u64)>,
             /// The last wave's rows written for it (its `Seen`'s): the next wave's table sized for them at once.
             seen_rows: usize }

/// How a relation's keys are checked where its rows are written (`Rel::check_key`): `RERAIL_KEY_CHECK`, read once.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyChecking {
    /// Every row of the first `KEY_CHECK_WHOLE`, then the rows of one 64th of the keys' hashes: a gross failure found.
    Slice,
    /// Every row (`full`).
    Full,
    /// None (`off`): each key taken as held.
    Off,
}

/// The rows a key is checked over whole before only its slice is (`KeyChecking::Slice`).
pub const KEY_CHECK_WHOLE: usize = 4096;

/// The run's key checking (`RERAIL_KEY_CHECK`: `full`, `off`, else the slice).
pub fn key_check() -> KeyChecking {
    static MODE: std::sync::OnceLock<KeyChecking> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("RERAIL_KEY_CHECK").as_deref() {
        Ok("full") => KeyChecking::Full,
        Ok("off") => KeyChecking::Off,
        _ => KeyChecking::Slice,
    })
}

/// Probes `Csr::at_most_one` answered from a key the rows' maker checked (`InBlock::key_held`), for tests.
#[cfg(feature = "test-hooks")]
pub static KEYS_HELD_READ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A key a relation's layout declares (decision 0361 step 6): its columns, and an index of the relation's rows by
/// them in its block (`keys::KeyMap`), each key's first live row. A second live row of a key breaks the fact.
#[derive(Clone)]
pub struct KeyCheck {
    cols: Vector<usize>,
    map: keys::KeyMap,
    /// The rows checked from the first on, none skipped: rows a GPU placed are not checked here (`push_fresh`), and
    /// past them the key is not known to hold. `usize::MAX`: taken as held, checked over none (`KeyChecking::Off`).
    upto: usize,
}

/// A lattice relation's state (decision 0124): its last column is the value, the columns before it the key. A key's
/// row is replaced when a wave's values for it join to a new value: the old row dead, the new one the next wave's
/// delta, so readers and later probes see the folded value only. As the SQL kernel folds (`schedule::lattice::fold`):
/// absence is bottom, the top absorbs, and after `widen` changes of a key its next value is the lattice's widening.
pub struct Lat {
    /// The lattice's name (`front::LatticeDecl::lattice`).
    name: String,
    keys: usize,
    lattice: Arc<dyn super::Lattice>,
    widen: Option<u32>,
    /// Each key's live row, its changes so far (its first value counts one) and its round: an index of the relation in
    /// its block, the one the device folds through too (decision 0384 step 5).
    map: keys::KeyMap,
}

impl Lat {
    /// The rows `rows` (row-major, `k` columns) folded by key, in first-seen key order: (key, the join of its values).
    fn group<D: RowData + ?Sized>(&self, rows: &D, ids: &[u32], k: usize) -> Vec<(Box<[i64]>, i64)> {
        let mut order: Vec<(Box<[i64]>, i64)> = Vec::new();
        let mut slot: HashMap<Box<[i64]>, usize> = HashMap::default();
        for &id in ids {
            let row = rows.row(id, k);
            let (key, v) = (&row[..self.keys], row[self.keys]);
            match slot.get(key) {
                Some(&i) => order[i].1 = self.lattice.join(order[i].1, v),
                None => {
                    slot.insert(key.into(), order.len());
                    order.push((key.into(), v));
                }
            }
        }
        order
    }
}

/// The id of a live row equal to `row` in the relation of `orders` (its first holds every column), not `skip`.
/// Each column's sketch (`Sketch`) of rows `0..n` of `rows` (`k` columns) of relation `table`, its live rows counted,
/// each column by its statistic's hash (`with_stat_hash`).
fn sketches_of(table: &str, rows: &Rows, k: usize, n: usize, dead: &[u64]) -> Vec<Sketch> {
    let mut sketches = vec![Sketch::default(); k];
    for (c, sk) in sketches.iter_mut().enumerate() {
        with_stat_hash(table, c, |stat| {
            for id in (0..n as u32).filter(|&id| !is_dead(dead, id)) {
                sk.add_by(rows.value(id, k, c), stat);
            }
        });
    }
    for (c, sk) in sketches.iter_mut().enumerate() {
        sk.grow(|| (0..n as u32).map(|id| rows.value(id, k, c)));
    }
    sketches
}

fn find_row<D: RowData + ?Sized>(orders: &[Index], data: &D, k: usize, row: &[i64], skip: impl Fn(u32) -> bool) -> Option<u32> {
    let o = orders.first()?;
    let mut key = [0i64; MAX_KEY];
    let key = permuted(&o.cols, |c| row[c], &mut key);
    o.find(data, k, key, None).ids().find(|&id| !skip(id) && data.row(id, k) == row)
}

/// The widest key an order is probed with inline; a relation of more columns is not indexed (`Rel::new`).
const MAX_KEY: usize = 64;

/// The values of `cols`, in order, from `value` (by column), into `out`.
#[inline]
fn permuted<'a>(cols: &[usize], value: impl Fn(usize) -> i64, out: &'a mut [i64; MAX_KEY]) -> &'a [i64] {
    for (j, &c) in cols.iter().enumerate() {
        out[j] = value(c);
    }
    &out[..cols.len()]
}

/// The columns of a chain of key sets (each a subset of the next) as an order: each set's new columns in turn, then
/// the rest of `k`'s.
fn chained(sets: &[Vector<usize>], k: usize) -> Vector<usize> {
    chained_as(sets, k, &[])
}

/// `chained`, its free columns (the order of each set's own past the sets before it, and the columns past every
/// set) taken as the rows lie (`lying`, `Sorted::lying`) as far as the sets let them: the order then leads with
/// the columns the rows came in, and its runs read them in place (or sort their ties alone, `Sorted::led`).
fn chained_as(sets: &[Vector<usize>], k: usize, lying: &[usize]) -> Vector<usize> {
    let mut cols: Vector<usize> = rerail_blocks::vector::Vector::with_capacity(k);
    let mut by: Vec<&Vector<usize>> = sets.iter().collect();
    by.sort_by_key(|s| s.len());
    let all: Vector<usize> = (0..k).collect();
    // How far `cols` still follows `lying` (None once it left it).
    let mut on = Some(0usize);
    for set in by.into_iter().chain(std::iter::once(&all)) {
        let mut left: Vec<usize> = set.iter().copied().filter(|c| !cols.contains(c)).collect();
        while let Some(p) = on
            && let Some(&c) = lying.get(p)
            && let Some(i) = left.iter().position(|&x| x == c)
        {
            cols.push(left.remove(i));
            on = Some(p + 1);
        }
        if !left.is_empty() {
            on = None;
            cols.extend(left);
        }
    }
    cols
}

/// The kept relation (by address) a maintained relation started as, and how its rows follow from that one's.
#[derive(Clone)]
enum Origin {
    /// Its first `n` rows are the old relation's (`Rel::based`), less those it marked dead; it added the rest.
    /// `dead`: the old relation's dead rows, as it started (its version at the run's start, decision 0364 stage 2:
    /// what `old`, `minus` and `plus` are read from, with no other relation kept).
    /// `killed`: every row it marked dead since it started, as `Origin::killed` says.
    Based { at: usize, n: usize, dead: Arc<rerail_blocks::vector::Vector<u64>>, killed: Vector<u32> },
    /// Made from the old relation's survivors (too many dead to keep in place): its first `kept` rows, then those
    /// it added; `removed`, the old rows it left out, row-major.
    Compacted { at: usize, old_n: usize, kept: usize, removed: Vector<i64>, killed: Vector<u32> },
}
/// An input relation at one state (decision 0678 step 6): its rows up to `end`, those not in `dead` live, read where
/// they lie. Its version's two states (`InRel::version`) are two of these over the same rows. A table of one run,
/// on no sort column, answered by the relation's own indexes, each candidate checked in this state.
pub struct InState<'r> {
    pub rel: &'r InRel,
    pub end: RowId,
    pub dead: &'r [u64],
    pub since: Option<Since<'r>>,
}

impl rerail_blocks::bistate::Read for InState<'_> {
    type Column<'s>
        = rerail_blocks::bistate::Cells<'s, Self>
    where
        Self: 's;

    fn arity(&self) -> usize {
        self.rel.k
    }

    fn end(&self) -> RowId {
        self.end
    }

    #[inline]
    fn live_word(&self, w: rerail_blocks::ids::WordIndex) -> u64 {
        rerail_blocks::bistate::below(self.end, w) & !self.dead.get(w.get()).copied().unwrap_or(0)
    }

    fn get(&self, id: RowId, c: ColumnIndex) -> i64 {
        self.rel.value(id.get() as usize, c.get())
    }

    fn since(&self) -> Option<Since<'_>> {
        self.since
    }

    fn column(&self, c: ColumnIndex) -> Self::Column<'_> {
        rerail_blocks::bistate::Cells::new(self, c)
    }
}

impl rerail_blocks::table::Table for InState<'_> {
    fn sort(&self) -> Option<ColumnIndex> {
        None
    }

    fn runs(&self) -> rerail_blocks::table::Runs {
        rerail_blocks::table::Runs::one(rerail_blocks::table::Run { from: RowId::new(0), to: self.end })
    }

    fn access(&self, cols: &[ColumnIndex]) -> rerail_blocks::table::Access {
        if self.rel.view.is_none() && !cols.is_empty() { rerail_blocks::table::Access::Indexed } else { rerail_blocks::table::Access::Scan }
    }

    /// The relation's index on `cols` (`InRel::probe_ids`), each candidate below `end`, live here and equal on
    /// `cols`; a view's rows by scan.
    fn probe(&self, cols: &[ColumnIndex], key: &[i64], each: &mut dyn FnMut(RowId) -> bool) -> bool {
        use rerail_blocks::bistate::Read;
        let mut cs = [0usize; MAX_KEY];
        for (j, c) in cols.iter().enumerate() {
            cs[j] = c.get();
        }
        let end = self.end.get();
        let answered = self.rel.probe_ids(&cs[..cols.len()], key, &mut |id| {
            let at = RowId::new(id);
            if id >= end || !self.live(at) || !cols.iter().zip(key).all(|(&c, &v)| self.get(at, c) == v) {
                return true;
            }
            each(at)
        });
        match answered {
            Some(go) => go,
            None => rerail_blocks::table::probe_by_runs(self, cols, key, each),
        }
    }
}

impl Origin {
    /// The rows it marked dead since it started: its version's change, read in the change's size (decision 0678
    /// step 4). Each kill is pushed as it is made; `InRel::moved` sorts them and drops repeats, so an input's are
    /// ascending and each once. Kills of rows it added are among them; a reader checks each.
    fn killed(&mut self) -> &mut Vector<u32> {
        match self {
            Origin::Based { killed, .. } | Origin::Compacted { killed, .. } => killed,
        }
    }
}
/// Rows `lo..hi`' values of column `c`, read where they lie (`Rows::each_value`), for a sketch (`Sketch::add_batch`),
/// with their bounds kept in `bounds` as they are read; the live rows' alone where `dead` is given (a sketch counts
/// its live rows, decision 0678 step 7).
struct ColValues<'a> {
    data: &'a Rows,
    c: usize,
    lo: usize,
    hi: usize,
    bounds: Option<&'a std::cell::Cell<[i64; 2]>>,
    dead: Option<&'a [u64]>,
}

impl sketch::Values for ColValues<'_> {
    #[inline]
    fn each(&self, mut f: impl FnMut(i64)) {
        let (lo, hi) = (self.lo as u32, self.hi as u32);
        if let Some(dead) = self.dead {
            let mut id = lo;
            let mut r = self.bounds.map(std::cell::Cell::get);
            self.data.each_value(lo, hi, self.c, |v| {
                let live = !is_dead(dead, id);
                id += 1;
                if live {
                    if let Some(r) = &mut r {
                        *r = [r[0].min(v), r[1].max(v)];
                    }
                    f(v)
                }
            });
            if let (Some(b), Some(r)) = (self.bounds, r) {
                b.set(r);
            }
            return;
        }
        match self.bounds {
            Some(b) => {
                let mut r = b.get();
                self.data.each_value(lo, hi, self.c, |v| {
                    r = [r[0].min(v), r[1].max(v)];
                    f(v)
                });
                b.set(r);
            }
            None => self.data.each_value(lo, hi, self.c, f),
        }
    }
}

impl Rel {
    /// Marks row `id` dead: whether it was live. A kill since it started is recorded in its origin (`Origin::killed`).
    /// Its dead rows' bits are placed in its home's room when first made, beside its rows: at its freeze they are
    /// handed to the block relation that holds its last rows (`in_block_dead`, decision 0478 step 5d), which they can
    /// be only from there.
    fn kill_row(&mut self, id: u32) -> bool {
        if self.dead.is_empty()
            && let Some(home) = self.data.home()
        {
            self.dead = crate::code_rule_dsl::facts::rows::vector_in(Some(&home), 0);
        }
        if !kill(&mut self.dead, id) {
            return false;
        }
        self.ndead += 1;
        // Its kills since its start ascending (`Since`'s flips), each in its place as it is made: its close orders none.
        if let Some(o) = &mut self.from {
            let killed = o.killed();
            let at = killed.partition_point(|&x| x < id);
            killed.insert(at, id);
        }
        self.uncount_row(id);
        true
    }

    /// Row `id`, just killed, taken out of its sketches and kept statistics where they counted it (decision 0678
    /// step 7: a statistic follows a delta in the delta's size): a row below `indexed`. One not yet counted never
    /// will be (`indexed_to_n` counts live rows only).
    fn uncount_row(&mut self, id: u32) {
        if id as usize >= self.indexed {
            return;
        }
        let (data, k, table) = (&self.data, self.k, self.table.as_str());
        for (c, sk) in self.sketches.iter_mut().enumerate() {
            with_stat_hash(table, c, |stat| sk.remove_by(data.value(id, k, c), stat));
        }
        if let Some(stats) = &mut self.stats {
            let row: Vec<i64> = (0..k).map(|c| data.value(id, k, c)).collect();
            stats.0.delta(&[], &row, k);
        }
    }
    /// A relation of no rows yet, stored in `order` (AD-015: every column once, its first order; no default). Its
    /// writers write each row in it, and its first order never changes once it holds a row: a reader's other key is
    /// another order (`want`).
    pub fn new(table: &str, types: &[u8], order: &[usize]) -> Rel {
        let k = types.len();
        assert!(k <= MAX_KEY, "{table}: {k} columns, past the {MAX_KEY} an order is probed with");
        let mut each = order.to_vec();
        each.sort_unstable();
        assert!(each.iter().copied().eq(0..k), "{table}: its order {order:?} is not its {k} columns, each once");
        Rel { table: table.to_string(), types: types.to_vec(), k, n: 0, data: Rows::new(k), stored: 0, lo: 0, hi: 0, wave: 0, later: 0,
              idx: vec![Index::led(order.iter().copied().collect())], serves: vec![Vec::new()], indexed: 0, pending: keys::RowSet::default(),
              sketches: vec![Sketch::default(); k], ranges: vec![[i64::MAX, i64::MIN]; k], dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), sorted: runs::Sorted::no_rows(), from: None,
              level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), lbase: 0, leveled: true, stats: None, lat: None, cap: u32::MAX, ordered: false, keyed: Vec::new(), broke: Vec::new(), room: std::sync::OnceLock::new(), members: keys::RowSet::default(), members_n: 0, pushed_one: 0, pushed_at: Vec::new(), seen_rows: 0 }
    }
    /// Its columns of symbols (its type `s`): where a device's made texts are named (`fixpoint_classes`).
    pub fn symbol_cols(&self) -> Vec<usize> {
        self.types.iter().enumerate().filter(|&(_, &t)| t == b's').map(|(c, _)| c).collect()
    }

    /// Its first order's columns: the order its rows are noted sorted in (`Sorted::note`), by value (no order carries
    /// a tag, decision 0187 P1), which a device writes a head's rows in.
    pub fn first_order(&self) -> &[usize] {
        &self.idx[0].cols[..]
    }
    /// Makes this relation a lattice's (its `lattice` line): the rows it holds so far fold by key, as a wave's do.
    fn set_lattice(&mut self, name: &str, keys: usize, lattice: Arc<dyn super::Lattice>, widen: Option<u32>) -> Result<()> {
        if keys + 1 != self.k {
            return Err(err(format!("{}: a lattice of {keys} key columns over {} columns", self.table, self.k)));
        }
        let rows = self.data.to_vec(0, self.n, self.k);
        let mut fresh = Rel::new(&self.table, &self.types.clone(), &self.idx[0].cols.clone());
        fresh.stored = 0;
        fresh.lat = Some(Box::new(Lat { name: name.to_owned(), keys, lattice, widen, map: keys::KeyMap::new(None, 0) }));
        fresh.fold(&rows);
        *self = fresh;
        Ok(())
    }
    /// Whether its rows keep levels (decision 0090; the device writes them, 0311).
    /// Its rows as one relation in a block, its dead rows marked: what the device reads in place (decision 0325).
    /// `None` with no rows, or when they are not all in it.
    pub fn in_block(&self) -> Option<InBlock> {
        let b = if self.ndead > 0 { self.data.in_block_dead(&self.dead) } else { self.data.in_block() };
        b.filter(|b| b.rows as usize == self.n)
    }
    /// The room its wave's rows are written into where they will lie (decision 0353 step 6, row 8): opened by the
    /// wave's first writer (a lattice's, a relation of their own: its fold reads them), joined by the rest.
    pub fn wave_room(&self) -> Arc<rows::WaveRoom> {
        Arc::clone(self.room.get_or_init(|| Arc::new(rows::WaveRoom::open(&self.data, self.k, self.lat.is_some()))))
    }
    /// Room for `n` rows past its rows in its tail's block, for the device to write them there (decision 0384 step
    /// 3): the tail, and the place in it of the first. `push_fresh` then claims them (`Placed::Tail`).
    pub fn tail_room(&self, n: usize) -> Option<crate::code_rule_dsl::facts::rows::Lent> {
        self.data.tail_room(n)
    }
    /// `tail_room`, when its tail's block has no room: the tail moved into a relation with room (`Rows::tail_moved`).
    pub fn tail_moved(&self, n: usize) -> Option<crate::code_rule_dsl::facts::rows::Lent> {
        self.data.tail_moved(n)
    }
    /// Its table's name.
    pub fn table(&self) -> &str {
        &self.table
    }
    /// Whether it folds rows into a lattice (decision 0124) rather than adding them.
    pub fn folds(&self) -> bool {
        self.lat.is_some()
    }
    pub fn keeps_levels(&self) -> bool {
        self.leveled
    }
    /// Whether this is a lattice relation, and how the device folds it (`metal_join::Batch::lattice_fold`): `(code,
    /// top, widen)`, code 0 min, 1 max, 2 flat, 3 shortlex_min; or why it cannot (another lattice's join is the CPU's).
    pub fn device_lattice(&self) -> Option<std::result::Result<(u32, i64, Option<u32>), String>> {
        let lat = self.lat.as_ref()?;
        Some(match lat.name.as_str() {
            "min" => Ok((0, lat.lattice.top(), lat.widen)),
            "max" => Ok((1, lat.lattice.top(), lat.widen)),
            "flat" => Ok((2, lat.lattice.top(), lat.widen)),
            // Its values are texts the component's rules make into one arena, compared there (decision 0307).
            "shortlex_min" => Ok((3, lat.lattice.top(), lat.widen)),
            other => Err(format!("the lattice {other} (the device folds min, max, flat and shortlex_min)")),
        })
    }
    /// A lattice relation's new rows `rows` (row-major): each key's values joined with its row's, and a key whose
    /// value changed replaced (`Lat`). Whether any key changed.
    fn fold(&mut self, rows: &[i64]) -> bool {
        let ids: Vec<u32> = (0..(rows.len() / self.k.max(1)) as u32).collect();
        self.fold_rows(rows, &ids)
    }
    /// `fold`, of rows `ids` read where they lie.
    fn fold_rows<D: RowData + ?Sized>(&mut self, rows: &D, ids: &[u32]) -> bool {
        let k = self.k;
        let mut lat = self.lat.take().expect("a lattice relation");
        let top = lat.lattice.top();
        let mut any = false;
        let mut row = vec![0i64; k];
        for (key, agg) in lat.group(rows, ids, k) {
            lat.map.reserve(&self.data, k, lat.keys, self.data.home().as_ref());
            let slot = lat.map.find(&self.data, k, &key);
            let held = slot.ok().map(|s| lat.map.row(s));
            let changes = slot.map_or(0, |s| lat.map.changes(s));
            let old = held.map(|id| self.data.value(id, k, lat.keys));
            let mut v = match old {
                None => agg,
                Some(o) if o == top => top,
                Some(o) => lat.lattice.lub(o, agg),
            };
            if old == Some(v) {
                continue;
            }
            if let (Some(after), Some(o)) = (lat.widen, old) {
                if changes >= after {
                    v = lat.lattice.widen(o, v);
                }
                if v == o {
                    continue;
                }
            }
            if let Some(id) = held {
                self.kill_row(id);
            }
            row[..lat.keys].copy_from_slice(&key);
            row[lat.keys] = v;
            let id = self.n as u32;
            self.data.extend_from_slice(&row);
            if self.leveled && self.level.len() == self.n {
                self.level.push(self.lbase + self.wave + 1);
            }
            self.n += 1;
            let (Ok(s) | Err(s)) = slot;
            lat.map.set(s, id, changes + 1, self.wave);
            any = true;
        }
        self.lat = Some(lat);
        any
    }
    /// A relation that starts as `old` (a kept one: its rows copied as memory; its orders' runs and its sketches
    /// shared, not built again) less the rows of `gone`, marked dead in place (decision 0090 step 4). Its rows are
    /// stamped the first wave's delta, as the survivors rule it replaced derived them (b3d4958c3); a component whose
    /// spec says `KeptOld` (the default, decision 0122 §2) stamps them no wave's. `None` when `old` has no orders to start from,
    /// or when too many of its rows would be dead (then it is made from its rows, compacted). No `gone`: all of
    /// `old`'s rows.
    pub fn based(table: &str, types: &[u8], old: &InRel, gone: Option<&InRel>) -> Option<Rel> {
        let none = InRel::empty(old.k);
        let gone = gone.unwrap_or(&none);
        let k = old.k;
        if old.view.is_some() || k != types.len() || gone.k != k {
            return None;
        }
        // A kept relation read from the frames (a new process's) has no orders or sketches: the dedup order is made
        // by one sort of its ids and its sketches counted, its rows still shared (smoking gun 8: it was made from
        // its rows, each pushed again through the dedup set, `compacted`).
        // Only the orders that hold every row are started from: one a reader built over fewer (a lazily filled
        // order) is left out, not a reason to copy every row (0364 R2).
        let whole: Vec<bool> = old.chains.iter().map(|o| o.rows() == old.n).collect();
        // Its sketches are held where each counts as the run counts its column (`with_stat_hash`): a row they remove
        // leaves the cell its add counted (decision 0742).
        let held = old.chains.first().is_some_and(|o| o.cols.len() == k && o.rows() == old.n)
            && old.sketches.len() == k
            && old.sketches.iter().enumerate().all(|(c, s)| s.by_text == with_stat_hash(table, c, |stat| stat.is_some()));
        let made: Option<(Index, Vec<Sketch>)> = (!held).then(|| {
            let mut ix = Index::led((0..k).collect());
            ix.add_run_known(&old.rows, k, 0, old.n, 0, &old.sorted);
            (ix, sketches_of(table, &old.rows, k, old.n, &old.dead))
        });
        let orders: Vec<Index> = match &made { Some((ix, _)) => vec![ix.clone()], None => old.chains.iter().zip(&whole).filter(|(_, w)| **w).map(|(o, _)| o.clone()).collect() };
        let data = &old.rows;
        let mut dead = old.dead.clone();
        let mut ndead = old.ndead;
        let mut killed: Vector<u32> = Vector::new();
        let mut row = vec![0i64; k];
        for g in 0..gone.n {
            if is_dead(&gone.dead, g as u32) {
                continue;
            }
            let r = gone.at(g);
            for (c, v) in row.iter_mut().enumerate() {
                *v = r.at(c);
            }
            if let Some(id) = find_row(&orders, data, k, &row, |id| is_dead(&dead, id)) && kill(&mut dead, id) {
                ndead += 1;
                killed.push(id);
            }
        }
        if ndead * 8 > old.n.max(1) {
            return None;
        }
        let mut idx: Vec<Index> = orders;
        if idx.iter().any(|ix| ix.rows() != old.n) {
            return None;
        }
        // Every row is the first wave's (`open` makes it the delta): its runs are stamped so.
        for ix in &mut idx {
            ix.restamp(1);
        }
        let serves = if made.is_none() && old.serves.len() == whole.len() { old.serves.iter().zip(&whole).filter(|(_, w)| **w).map(|(s, _)| s.clone()).collect() } else { idx.iter().map(|_| Vec::new()).collect() };
        let mut sketches = match made { Some((_, sketches)) => sketches, None => old.sketches.clone() };
        // The rows `gone` killed, taken out of its sketches and statistics (counted over `old`'s live rows): the
        // change's rows, not the relation's (decision 0678 step 7).
        let mut stats = old.stats.clone();
        for &id in killed.iter() {
            for (c, sk) in sketches.iter_mut().enumerate() {
                with_stat_hash(table, c, |stat| sk.remove_by(old.rows.value(id, k, c), stat));
            }
            if let Some(stats) = &mut stats {
                let row: Vec<i64> = (0..k).map(|c| old.rows.value(id, k, c)).collect();
                stats.0.delta(&[], &row, k);
            }
        }
        let level = if old.has_levels() { old.level.clone() } else { crate::code_rule_dsl::facts::rows::vector_in(None, 0) };
        let from = Some(Origin::Based { at: old as *const InRel as usize, n: old.n, dead: Arc::new(old.dead.clone()), killed });
        Some(Rel { table: table.to_string(), types: types.to_vec(), k, n: old.n, data: old.rows.shared(old.n), stored: 0, lo: 0, hi: 0, wave: 0, later: 0, idx, serves,
                   indexed: old.n, pending: keys::RowSet::default(), sketches,
                   // Its rows' bounds as its kept relation's (read once there); a relation it cannot read so, none.
                   ranges: (0..k).map(|c| old.col_range(c).unwrap_or(if old.n > 0 { [i64::MIN, i64::MAX] } else { [i64::MAX, i64::MIN] })).collect(),
                   dead, ndead, summaries: Default::default(), sorted: old.sorted.clone(), from, level,
                   lbase: 0, leveled: true, stats, lat: None, cap: u32::MAX, ordered: false, keyed: Vec::new(), broke: Vec::new(), room: std::sync::OnceLock::new(), members: keys::RowSet::default(), members_n: 0, pushed_one: 0, pushed_at: Vec::new(), seen_rows: 0 })
    }
    /// `based`'s relation, made from `old`'s rows less those of `gone` rather than in place (compacted).
    fn compacted(table: &str, types: &[u8], old: &InRel, gone: Option<&InRel>) -> Rel {
        // Its rows pushed in `old`'s order: stored in the order `old`'s rows lie in (its runs' most rows'), its
        // other columns after.
        let lying = old.orders().lying(0, old.len() as u32).unwrap_or_default();
        let mut order: Vec<usize> = lying.into_iter().filter(|&c| c < types.len()).collect();
        let rest: Vec<usize> = (0..types.len()).filter(|c| !order.contains(c)).collect();
        order.extend(rest);
        let mut rel = Rel::new(table, types, &order);
        let k = rel.k;
        let mut gone_rows: rustc_hash::FxHashSet<Vector<i64>> = Default::default();
        if let Some(gone) = gone {
            for id in 0..gone.len() { if !is_dead(&gone.dead, id as u32) { let r = gone.at(id); gone_rows.insert((0..k).map(|c| r.at(c)).collect()); } }
        }
        // Each row keeps its kept level; without levels, none are recorded (`Rel::push`).
        let levels = old.has_levels();
        if !levels { rel.level = crate::code_rule_dsl::facts::rows::collect_in(None, [0]); }
        let mut row = rerail_blocks::vector![0i64; k];
        let mut removed = rerail_blocks::vector::Vector::new();
        for id in 0..old.len() {
            if is_dead(&old.dead, id as u32) { continue; }
            let r = old.at(id);
            for (c, v) in row.iter_mut().enumerate() { *v = r.at(c); }
            if gone_rows.contains(&row) { removed.extend_from_slice(&row); } else if rel.push(&row) && levels { *rel.level.last_mut().expect("a level pushed") = old.level[id]; }
        }
        if !levels { rel.level.resize(0, 0); }
        // A kept relation read in place (decision 0456 step 6, a view of its entry) is counted by its view.
        if old.k == k {
            rel.from = Some(Origin::Compacted { at: old as *const InRel as usize, old_n: old.len(), kept: rel.n, removed, killed: Vector::new() });
        }
        rel
    }
    #[inline]
    fn dead(&self, id: u32) -> bool {
        is_dead(&self.dead, id) || (self.cap != u32::MAX && self.level.get(id as usize).is_some_and(|&l| l >= self.cap))
    }
    /// `members` filled to `n`: its rows `members_n..n` put in (a set relation's: a lattice folds by its key map).
    fn members_to_n(&mut self) {
        if self.lat.is_some() {
            return;
        }
        if self.members_n > self.n {
            self.members = keys::RowSet::default();
            self.members_n = 0;
        }
        let (k, lo, hi) = (self.k, self.members_n, self.n);
        if lo == hi {
            return;
        }
        self.members.reserve(&self.data, k, hi - lo);
        for id in lo..hi {
            self.members.insert(&self.data, k, id as u32);
        }
        self.members_n = hi;
    }
    /// `members` given rows `from..from + tags.len()` by their tags, as they land after every row it holds.
    fn members_tagged(&mut self, from: usize, tags: &[u32]) {
        if self.lat.is_some() || self.members_n != from || tags.is_empty() {
            return;
        }
        self.members.insert_tagged(&self.data, self.k, from as u32, tags);
        self.members_n = from + tags.len();
    }
    /// The slot `holds` reads first for a row of hash `h`, asked of memory.
    #[inline(always)]
    fn prefetch_holds(&self, h: u64) {
        if self.lat.is_none() && self.members_n == self.n {
            self.members.prefetch(h);
        }
    }
    /// Whether a live row equal to `row` (of hash `h`, `rerail_blocks::key_hash`'s) is held, by `members`, when it
    /// holds every row (`None`: it does not).
    #[inline(always)]
    fn holds(&self, row: &[i64], h: u64) -> Option<bool> {
        (self.lat.is_none() && self.members_n == self.n).then(|| self.members.find_hashed(&self.data, self.k, row, h, |id| self.dead(id)).is_some())
    }
    /// What the dead rows a held row's test reads depend on: its rows, those killed, and the level cap.
    #[inline]
    fn liveness(&self) -> (usize, usize, u32) {
        (self.n, self.ndead, self.cap)
    }
    fn row(&self, id: usize) -> Row { self.data.row(id as u32, self.k) }
    /// Row `id`'s value in column `c`, read where it lies.
    fn value(&self, id: usize, c: usize) -> i64 { self.data.value(id as u32, self.k, c) }
    /// A live row equal to `row`, not one of `skip`: in the first order, or pushed since the last wave (`pending`).
    fn find(&self, row: &[i64], skip: impl Fn(u32) -> bool) -> Option<u32> {
        let (data, k) = (&self.data, self.k);
        if let Some(id) = self.pending.find(data, k, row, &skip) {
            return Some(id);
        }
        find_row(&self.idx, data, k, row, skip)
    }
    pub fn contains(&self, row: &[i64]) -> bool {
        self.find(row, |id| is_dead(&self.dead, id)).is_some()
    }
    /// Probes will bind the key set `keys` (columns): an order whose leading columns are that set answers them. An
    /// order past the first whose key sets are a chain with it is reordered to answer it too (re-sorted, as rarely as
    /// a probe is planned); otherwise a new order is made, 4 bytes a row. The first order is never reordered: it is
    /// the order its rows are stored in (AD-015).
    fn want(&mut self, keys: &[usize]) {
        self.want_from(keys, 1);
    }
    /// `want`, while the component's orders are planned (`open`, before `plan_orders`): the first order of a relation
    /// holding no row yet may be reordered to answer it too, the readers' choice the plan weighs (nothing is sorted).
    fn want_planning(&mut self, keys: &[usize]) {
        let first = usize::from(self.n > 0 || self.indexed > 0);
        self.want_from(keys, first);
    }
    fn want_from(&mut self, keys: &[usize], first: usize) {
        self.want_shaped(keys, first, true);
    }
    /// An extra order answering `keys`, written with the relation's rows from now (the order planner's forms): led by
    /// the key's hash (`hashed`) or by its columns; none where an order answers them already.
    fn want_order(&mut self, keys: &[usize], hashed: bool) {
        let before = self.idx.len();
        self.want_shaped(keys, 1, hashed);
        if self.idx.len() > before && before < 64 {
            self.later |= 1 << before;
        }
    }
    /// The order answering most of `keys` (`best_order`); under `RERAIL_FORMS=waves-unshared` (a measurement aid), not
    /// one it writes for its later readers (`later`).
    fn best(&self, keys: &[usize]) -> Option<(&Index, usize)> {
        if self.later != 0 && serving::waves_unshared() {
            let open: Vec<&Index> = self.idx.iter().enumerate().filter(|(i, _)| *i >= 64 || self.later >> i & 1 == 0).map(|(_, ix)| ix).collect();
            let at = best_order_in(open.iter().copied(), keys)?;
            return Some(at);
        }
        best_order(&self.idx, keys)
    }
    fn want_shaped(&mut self, keys: &[usize], first: usize, hashed: bool) {
        let _reads_for = rerail_blocks::col::reads::tag(2);
        let mut set: Vector<usize> = keys.iter().copied().collect();
        set.sort_unstable();
        set.dedup();
        if set.is_empty() || set.len() > self.k {
            return;
        }
        // Answered already: the order keeps answering it (a later reorder keeps every set it serves a prefix).
        if let Some(i) = self.idx.iter().position(|ix| ix.answers(&set)) {
            if !self.serves[i].contains(&set) { self.serves[i].push(set); }
            return;
        }
        let chain = |sets: &[Vector<usize>]| sets.iter().all(|t| t.iter().all(|c| set.contains(c)) || set.iter().all(|c| t.contains(c)));
        let (data, k) = (&self.data, self.k);
        // The first order, holding no row yet (pass 1, `want_planning`), may lead with a reader's key: the rows are
        // then written in it. No order holding rows is reordered.
        if first == 0 && self.n == 0 && self.indexed == 0 && chain(&self.serves[0]) {
            self.serves[0].push(set);
            let cols = chained(&self.serves[0], k);
            self.idx[0].reorder(data, k, cols, &self.sorted);
        } else {
            // A reader's key no order answers: an order of its own led by the key's hash, then the key, then the first
            // order's other columns (`Index::hashed`), written with every wave's rows (`set_delta`).
            let rest: Vec<usize> = self.idx[0].cols.iter().copied().filter(|c| !set.contains(c)).collect();
            // Led by the key's columns, printed on all of them: its probes give the whole key, so they read prints, as an
            // order made from the frozen rows does (the lab: 125 to 149 ns a probe, printed on its lead alone 170 to 215).
            let mut ix = if hashed { Index::hashed(&set, rest) } else { Index::printed_on(set.iter().copied().chain(rest).collect(), set.len()) };
            charge(Unit::IndexEntry, self.indexed as u64);
            // The rows already in runs: those before the delta as of wave 0, the delta's as of its wave; the rest are
            // indexed with the others' at the next `set_delta`.
            let lo = self.lo.min(self.indexed);
            ix.add_run_known(data, k, 0, lo, 0, &self.sorted);
            ix.add_run_known(data, k, lo, self.indexed, self.wave, &self.sorted);
            self.idx.push(ix);
            self.serves.push(vec![set]);
        }
    }
    /// Room for `n` more rows, so a wave's rows are not copied as the rows grow (the pack's joins spent 18 s of 155 s
    /// growing tables). The orders take a wave's rows at once (`set_delta`).
    fn reserve(&mut self, n: usize) {
        if n < 64 {
            return;
        }
        let k = self.k;
        self.data.reserve(n * k);
        self.pending.reserve(&self.data, k, n);
    }
    /// A row of the device's fixpoint (decision 0311): pushed, or folded into its lattice, a new row's level
    /// `lbase + round + 1`, as the CPU's `lbase + wave + 1` (its seeds' wave is 1, the device's first round).
    fn push_leveled(&mut self, row: &[i64], round: u32) -> bool {
        let before = self.n;
        let any = if self.lat.is_some() { self.fold(row) } else { self.push(row) };
        // A row folded in: recorded in the first order, as `push_row` records one.
        if self.lat.is_some() && self.n > before {
            let cols = self.idx[0].cols.clone();
            for id in before as u32..self.n as u32 {
                self.sorted.note(&self.data, self.k, &cols, id, id + 1);
            }
        }
        if self.n > before && self.leveled && self.level.len() == self.n {
            *self.level.last_mut().expect("a level pushed") = self.lbase + round + 1;
        }
        any
    }
    /// Checks columns `cols` as a key of its rows from now on (a `key` line, decision 0361 step 6), the rows it holds
    /// already first. A lattice relation's key is its own (it folds by it), and a key it broke is not checked again.
    /// A key of no columns is a relation of one row at most (`doc(d, "a/b.py", _)`'s, a path fixing its document):
    /// every row is of the one key, so a second live row breaks it.
    /// Its columns `mask` names (a bit a column) held 4 bytes a row from its first row (`Rows::narrowed`): every value
    /// its rules can write there fits 32 bits unsigned (`bounds::written`).
    fn set_narrow(&mut self, mask: u64) {
        debug_assert_eq!(self.n, 0, "narrowed before its first row");
        let data = std::mem::take(&mut self.data);
        self.data = data.narrowed(mask);
    }
    fn set_key(&mut self, cols: Vector<usize>) -> Result<()> {
        if cols.len() > MAX_KEY || cols.iter().any(|&c| c >= self.k) {
            return Err(err(format!("{}: key {cols:?} of {} columns", self.table, self.k)));
        }
        if self.lat.is_some() || self.keyed.iter().any(|x| x.cols == cols) || self.broke.contains(&cols) {
            return Ok(());
        }
        // Off (`RERAIL_KEY_CHECK=off`): the key taken as held, checked over no row.
        if key_check() == KeyChecking::Off {
            self.keyed.push(KeyCheck { cols, map: keys::KeyMap::new(None, 0), upto: usize::MAX });
            return Ok(());
        }
        self.keyed.push(KeyCheck { cols, map: keys::KeyMap::new(None, 0), upto: 0 });
        let n = self.n;
        self.check_key(self.keyed.len() - 1, 0, n);
        Ok(())
    }
    /// Checks every declared key over rows `from..` (written since `from`).
    fn check_keys(&mut self, from: usize) {
        for i in (0..self.keyed.len()).rev() {
            if self.keyed[i].upto == usize::MAX {
                continue;
            }
            self.check_key(i, from, self.n);
        }
    }
    /// Checks key `i` over rows `from..to`: each live row's key put in the map, or found there. Found with another live
    /// row (of other values: dedup leaves no two equal), the key is broken: moved to `broke`, its map dropped. A key
    /// whose row died is taken by the next row of it (a maintained run's removal, then its add).
    ///
    /// A check for a gross failure, cheap (`KeyChecking::Slice`, the default): every row of the first
    /// `KEY_CHECK_WHOLE`, and past them the rows whose key's hash falls in one 64th of the hashes (its top bits), every
    /// row of such a key. A key broken in many values is found; one value of two rows past the first rows, one time in
    /// 64. Past the slice a row costs its key's read, in place, and a hash, no map. `RERAIL_KEY_CHECK=full` checks
    /// every row.
    fn check_key(&mut self, i: usize, from: usize, to: usize) {
        let whole = key_check() == KeyChecking::Full;
        let k = self.k;
        let (dead, cap, level, data) = (&self.dead, self.cap, &self.level, &self.data);
        let gone = |id: u32| is_dead(dead, id) || (cap != u32::MAX && level.get(id as usize).is_some_and(|&l| l >= cap));
        let check = &mut self.keyed[i];
        // copy: not block data: one key's values at a time, what the map's hash reads.
        let mut key = [0i64; MAX_KEY];
        let mut broken = false;
        // The key's columns of rows `from..to` read in place, each resolved once where they lie in one part.
        let ncols = check.cols.len();
        let readers: [Option<rows::RangeRead<'_>>; MAX_KEY] = std::array::from_fn(|j| if j < ncols { data.range_reader(from as u32, to as u32, check.cols[j]) } else { None });
        let in_place = readers[..ncols].iter().all(Option::is_some);
        for id in from..to {
            let id = id as u32;
            if gone(id) {
                continue;
            }
            for (j, &c) in check.cols.iter().enumerate() {
                key[j] = match &readers[j] {
                    Some(r) if in_place => r.get(id),
                    _ => data.value(id, k, c),
                };
            }
            let key = &key[..ncols];
            if !whole && ncols > 0 && id as usize >= KEY_CHECK_WHOLE && rerail_blocks::key_hash(key) >> 58 != 0 {
                continue;
            }
            check.map.reserve_at(data, k, &check.cols, None);
            match check.map.find_at(data, k, &check.cols, key) {
                Ok(s) => {
                    let held = check.map.row(s);
                    if held == id {
                        continue;
                    }
                    if gone(held) {
                        check.map.set(s, id, 0, 0);
                    } else if (0..k).any(|c| data.value(held, k, c) != data.value(id, k, c)) {
                        broken = true;
                        break;
                    }
                }
                Err(s) => check.map.set(s, id, 0, 0),
            }
        }
        if broken {
            let c = self.keyed.remove(i);
            self.broke.push(c.cols);
        } else if from <= check.upto {
            check.upto = check.upto.max(to);
        }
    }
    /// Adds a row (of the next wave, its delta) unless it is there.
    #[track_caller]
    pub fn push(&mut self, row: &[i64]) -> bool {
        let from = self.n;
        let new = self.push_row(row);
        if new && crate::code_rule_dsl::logic::profile::on() {
            let at = std::panic::Location::caller();
            match self.pushed_at.iter_mut().find(|p| std::ptr::eq(p.0, at)) {
                Some(p) => p.1 += 1,
                None => self.pushed_at.push((at, 1)),
            }
        }
        if new && !self.keyed.is_empty() {
            self.check_keys(from);
        }
        new
    }
    /// Rows a loader read (a table's, a query's), written in the relation's order (the design "Planned Row Orders",
    /// step 4: inputs are loaded in an order): as they came where they lie in it, else sorted into it, the loader's
    /// sort counted by its relation.
    fn load(&mut self, mut rows: Vec<Vector<i64>>) {
        let cols = self.idx[0].cols.clone();
        let cmp = |a: &Vector<i64>, b: &Vector<i64>| runs::cmp_vals(&cols, a, b);
        if rows.windows(2).any(|w| cmp(&w[0], &w[1]).is_gt()) {
            crate::code_rule_dsl::prof::count("input load: rows written sorted by their loader", rows.len());
            crate::code_rule_dsl::prof::count_named_args(format_args!("input load: rows written sorted, of {}", self.table), rows.len());
            rows.sort_unstable_by(cmp);
        }
        for row in rows {
            self.push(&row);
        }
    }
    fn push_row(&mut self, row: &[i64]) -> bool {
        assert!(self.room.get().is_none(), "{}: a row pushed while its wave's rows are written past its rows", self.table);
        // A dead row derived again is a new row (its old id stays dead).
        if self.contains(row) { return false; }
        let k = self.k;
        let id = self.n as u32;
        self.data.extend_from_slice(row);
        // A relation started from a kept one without levels has none (`has_levels` then says so).
        if self.leveled && self.level.len() == self.n {
            self.level.push(self.lbase + self.wave + 1);
        }
        self.n += 1;
        self.pushed_one += 1;
        // Its row recorded in the relation's order (the design "Planned Row Orders", step 4): the last run goes on
        // where it is not below that run's last row, else it starts one.
        let cols = self.idx[0].cols.clone();
        self.sorted.note(&self.data, k, &cols, id, id + 1);
        self.pending.insert(&self.data, k, id);
        true
    }
    /// A wave's derived rows added as the next wave's, each once, unless held: checked as one sorted batch
    /// (`Fresh::settle`), so the dedup test reads each of the first order's runs once, in order, not row by row
    /// (decision 0112). `pend`: the rows stay in no order past this wave's end (a gate's relation, its delta set
    /// later), so they are also put in `pending` for the dedup tests until then. Whether any was new.
    fn push_fresh(&mut self, f: Fresh, pend: bool) -> bool {
        let (from, placed) = (self.n, !f.placed.is_empty());
        let new = self.push_fresh_rows(f, pend);
        self.members_to_n();
        // A declared key's check over the rows written (decision 0361 step 6). Rows a GPU placed are not read on the
        // host (decision 0384: no host work on the Metal path): their key's check is the device's, left open.
        if new && !self.keyed.is_empty() && !placed {
            self.check_keys(from);
        }
        new
    }
    fn push_fresh_rows(&mut self, mut f: Fresh, pend: bool) -> bool {
        self.seen_rows = f.seen.n;
        // Rows placed by the device (decision 0325 step 4) are taken as they lie: in this relation's wave room with
        // the CPU's (decision 0353 step 6), claimed in its tail where the device wrote them past a lot of its own
        // (decision 0384 step 3), or their relation made its tail. Beside rows derived here, those a rule here
        // repeats are dropped; into a lattice (which folds each), they are read where they lie.
        let placed = std::mem::take(&mut f.placed);
        let k = self.k;
        let in_order = std::mem::take(&mut f.in_order);
        // A lattice relation's rows the device folded, with its key map (decision 0384 step 5): taken as they lie,
        // the map its own, into a relation with none yet (a device fixpoint's heads start empty).
        if let Some(map) = f.map.take()
            && f.n == 0 && self.n == 0 && placed.len() == 1
            && let Some(lat) = self.lat.as_mut()
        {
            drop(self.room.take());
            let (p, rounds) = placed.into_iter().next().expect("one lot");
            let m = p.len() as usize;
            debug_assert_eq!(map.keys(), m, "a key a row");
            match p {
                Placed::Part(p) => self.data.append_part(p),
                // SAFETY: the writer finished, and wrote every value of the rows `n` counts.
                Placed::Tail { lent, n } => unsafe { self.data.claim_tail(&lent, n) },
                Placed::Wave { .. } => unreachable!("a fold's rows in a relation of their own"),
            }
            lat.map = map;
            for x in 0..m {
                if self.leveled && self.level.len() == self.n {
                    let round = rounds.as_ref().map_or(self.wave, |r| r[x]);
                    self.level.push(self.lbase + round + 1);
                }
                self.n += 1;
            }
            return m > 0;
        }
        // A lattice's derived rows are folded, each read where it lies: its wave room is a relation of their own
        // (`Rel::wave_room`), the rows the fold reads, not the relation's.
        if self.lat.is_some() {
            debug_assert!(!pend, "a lattice relation in a gate's place");
            f.settle(self);
            let mut any = false;
            if let Some(slots) = f.slots() {
                let ids: Vec<u32> = (0..f.n as u32).collect();
                let from = self.n as u32;
                any |= self.fold_rows(&slots, &ids);
                // Settled into the first order (its keys lead it), and folded a key at a time in the order the keys
                // first came (`Lat::group`): the rows it adds lie in the first order, recorded so (the design
                // "Planned Row Orders", step 4: every row is recorded in an order).
                // That holds where the first order leads with the keys (a key's row is one, its value the fold's).
                let cols = self.idx[0].cols.clone();
                let keys = self.lat.as_ref().map_or(0, |l| l.keys);
                if cols.len() >= keys && (0..keys).all(|c| cols[..keys].contains(&c)) {
                    self.sorted.note(&self.data, self.k, &cols, from, self.n as u32);
                } else {
                    for id in from..self.n as u32 {
                        self.sorted.note(&self.data, self.k, &cols, id, id + 1);
                    }
                }
            }
            for (p, _) in &placed {
                let ids: Vec<u32> = (0..p.len()).collect();
                any |= self.fold_rows(p, &ids);
            }
            drop((f, placed));
            drop(self.room.take());
            return any;
        }
        f.settle(self);
        let from = self.n;
        // The CPU's rows: slots `0..n`, sorted, distinct, none held. Those a device's lot holds too are dropped (each
        // lot distinct, none held), the lots read where they lie in the first order.
        let mut keep: Vec<u32> = (0..f.n as u32).collect();
        // A CPU row a lot holds, found by its hash: neither side in an order for it.
        if !keep.is_empty() && !placed.is_empty() {
            let slots = f.slots().expect("rows in a room");
            let mut dev: rustc_hash::FxHashMap<u64, Vec<(u32, u32)>> = rustc_hash::FxHashMap::default();
            for (l, (p, _)) in placed.iter().enumerate() {
                for i in 0..p.len() {
                    dev.entry(Seen::hash(p.row(i, k).iter().copied())).or_default().push((l as u32, i));
                }
            }
            keep.retain(|&q| {
                let row = slots.row(q, k);
                !dev.get(&Seen::hash(row.iter().copied())).is_some_and(|v| v.iter().any(|&(l, i)| placed[l as usize].0.row(i, k)[..] == row[..]))
            });
        }
        let cpu = keep.len();
        // The wave room's slots each new row comes from: the CPU's kept rows, then the device's lots in it; and
        // each row's round (`u32::MAX`: this wave's).
        // Each lot's rows where they land, after the CPU's: the wave room's lots first, in their order, then the rest.
        let landed: Vec<(usize, u32)> = {
            let wave = |p: &Placed| matches!(p, Placed::Wave { .. });
            let lots = || placed.iter().enumerate();
            lots().filter(|(_, (p, _))| wave(p)).chain(lots().filter(|(_, (p, _))| !wave(p))).map(|(l, (p, _))| (l, p.len())).collect()
        };
        let mut src: Vec<u32> = Vec::new();
        let mut rounds: Vec<u32> = Vec::new();
        let room = self.room.take();
        if let Some(room) = &room {
            if let Some(slots) = f.slots() {
                assert!(std::ptr::eq(&**room, slots.room), "a wave's rows in another wave's room");
                for &q in &keep {
                    let (r, row) = slots.at(q);
                    src.push(room.global(r, row));
                }
                rounds.extend(keep.iter().map(|&q| f.levels.get(q as usize).copied().unwrap_or(u32::MAX)));
            }
            for (p, r) in &placed {
                if let Placed::Wave { r: reg, row, n, .. } = p {
                    src.extend((0..*n).map(|i| room.global(*reg, row + i)));
                    rounds.extend((0..*n as usize).map(|i| r.as_ref().map_or(u32::MAX, |r| r[i])));
                }
            }
        }
        debug_assert!(room.is_some() || f.n == 0, "a wave's rows with no room");
        let tags: Option<Vec<u32>> = (!f.untagged && f.tags.len() == f.end).then(|| keep.iter().map(|&q| f.tags[q as usize]).collect());
        // The CPU's rows' stretches in an order where they land: those `keep` keeps of each (in order still).
        let known: Vec<(u32, u32, Vector<usize>)> = f.known.iter().map(|(a, b, c)| (keep.partition_point(|&q| q < *a) as u32, keep.partition_point(|&q| q < *b) as u32, c.clone())).collect();
        drop(f);
        // Each lot by its place in `placed` (`in_order` names them so).
        let lots: Vec<(usize, (Placed, Option<Vector<u32>>))> = placed.into_iter().enumerate().filter(|(_, (p, _))| !matches!(p, Placed::Wave { .. })).collect();
        if let Some(room) = room {
            let room = Arc::try_unwrap(room).unwrap_or_else(|_| panic!("{}: a wave's room still held past its end", self.table));
            // SAFETY: every writer of the room is done (its last holder is this), and wrote the slots `src` names.
            unsafe {
                room.lay_out(&src, None);
                room.finish(&mut self.data, src.len() as u32);
            }
        }
        if let Some(tags) = tags {
            self.members_tagged(from, &tags);
        }
        // The lots' rows come after the room's, in the lots' order.
        let mut at = from + src.len();
        for (l, (p, r)) in lots {
            let m = p.len();
            match p {
                Placed::Part(p) => self.data.append_part(p),
                // SAFETY: the writer finished, and wrote every value of the rows `n` counts.
                Placed::Tail { lent, n } => unsafe { self.data.claim_tail(&lent, n) },
                Placed::Wave { .. } => unreachable!("taken with the room"),
            }
            rounds.extend((0..m as usize).map(|i| r.as_ref().map_or(u32::MAX, |r| r[i])));
            // Written in the first order (t58 increment A): known sorted, its orders take it in place; a run of it at
            // a time where it is runs (a fixpoint's rounds' rows, each round's in the order).
            if let Some((_, runs)) = in_order.iter().find(|(x, _)| *x == l) {
                if runs.is_empty() {
                    self.sorted.note(&self.data, k, &self.idx[0].cols, at as u32, (at + m as usize) as u32);
                }
                let mut r0 = at as u32;
                for &n in runs {
                    self.sorted.note(&self.data, k, &self.idx[0].cols, r0, r0 + n);
                    r0 += n;
                }
                debug_assert!(runs.is_empty() || r0 as usize == at + m as usize, "a lot's runs its rows");
            }
            at += m as usize;
        }
        // The CPU's rows lie in the orders their settle found (`Fresh::known`): their runs take them so.
        if cpu > 0 {
            for (a, b, c) in &known {
                self.sorted.note(&self.data, k, c, from as u32 + a, from as u32 + b);
            }
        }
        // The device's lots written in the first order (t58 increment A): known sorted, their orders take them in place;
        // a run of one at a time where it is runs (a fixpoint's rounds' rows, each round's in the order).
        let mut at = (from + cpu) as u32;
        for (lot, m) in landed {
            if let Some((_, runs)) = in_order.iter().find(|(l, _)| *l == lot) {
                if runs.is_empty() {
                    self.sorted.note(&self.data, k, &self.idx[0].cols, at, at + m);
                }
                let mut r0 = at;
                for &n in runs {
                    self.sorted.note(&self.data, k, &self.idx[0].cols, r0, r0 + n);
                    r0 += n;
                }
                debug_assert!(runs.is_empty() || r0 == at + m, "a lot's runs its rows");
            }
            at += m;
        }
        for round in rounds {
            if self.leveled && self.level.len() == self.n {
                self.level.push(self.lbase + if round == u32::MAX { self.wave } else { round } + 1);
            }
            self.n += 1;
        }
        if pend {
            self.pending.reserve(&self.data, k, self.n - from);
            for id in from..self.n {
                self.pending.insert(&self.data, k, id as u32);
            }
        }
        self.n > from
    }
    /// Rows `indexed..n` counted in the sketches; `pending` emptied (they are in the orders now).
    fn indexed_to_n(&mut self) {
        let _reads_for = rerail_blocks::col::reads::tag(2);
        let _s = (self.n - self.indexed >= SPANNED_ROWS).then(|| crate::code_rule_dsl::logic::profile::span(|| "rows sketched and counted (indexed_to_n)".into()));
        // Its live rows only: one killed before it is counted is never counted (`uncount_row`); every value is its
        // filter's when it grows (a filter may hold more keys than its column, never fewer).
        let (data, dead, k, lo, hi, table) = (&self.data, &self.dead, self.k, self.indexed, self.n, self.table.as_str());
        // Each column's sketch and its live rows' bounds, in one read of each value.
        let sketch = |c: usize, sk: &mut Sketch, r: &mut [i64; 2]| {
            let b = std::cell::Cell::new(*r);
            let batch = ColValues { data, c, lo, hi, bounds: Some(&b), dead: Some(&dead[..]) };
            with_stat_hash(table, c, |stat| sk.add_batch(&batch, &ColValues { data, c, lo: 0, hi, bounds: None, dead: None }, stat));
            *r = b.get();
        };
        let count = |stats: &mut Option<KeptStats>| if let Some(stats) = stats {
            let live: Vec<i64> = (lo..hi).filter(|&id| !is_dead(dead, id as u32)).flat_map(|id| (0..k).map(move |c| data.value(id as u32, k, c))).collect();
            stats.0.delta(&live, &[], k);
        };
        // Many rows: each column's sketch, and the statistics, a job of its own (decision 0294). A sketch takes its
        // column's values in the rows' order, as one thread gives them (its exact counts give way in that order).
        if hi - lo >= SPANNED_ROWS && crate::threads::max() > 1 {
            let (sketches, stats, ranges) = (&mut self.sketches, &mut self.stats, &mut self.ranges);
            crate::threads::scope(|jobs| {
                for (c, (sk, r)) in sketches.iter_mut().zip(ranges.iter_mut()).enumerate() {
                    jobs.spawn("a column sketched", move |_| sketch(c, sk, r));
                }
                jobs.spawn("rows counted", move |_| count(stats));
            });
        } else {
            for (c, (sk, r)) in self.sketches.iter_mut().zip(self.ranges.iter_mut()).enumerate() {
                sketch(c, sk, r);
            }
            count(&mut self.stats);
        }
        self.indexed = self.n;
        self.pending = keys::RowSet::default();
    }
    /// The next wave: its delta is rows `lo..hi`. The rows pushed since the last wave become each order's runs: those
    /// before `lo` as of the wave ending, the rest as the new wave's (its delta). First, each order's older runs merge
    /// if its probes paid for it (`Index::settle`).
    fn set_delta(&mut self, lo: usize, hi: usize) {
        let w = self.wave + 1;
        let (from, n, k) = (self.indexed, self.n, self.k);
        let split = lo.clamp(from, n);
        // A delta of rows already in runs (a closure gone semi-naive from its seeds, `set_delta(0, n)` after the
        // seeds' own): those rows are the delta's in every order too. Labelled with the wave they were indexed in,
        // every read of the delta through an order (`find_at`'s `delta`: a delta's probe, a delta scan's range read)
        // found none of them, while its scan of `lo..hi` read them all.
        if lo < from {
            for ix in self.idx.iter_mut() {
                if lo == 0 {
                    ix.restamp(w);
                } else {
                    let mut fresh = ix.emptied();
                    fresh.add_run_known(&self.data, k, 0, lo, 0, &self.sorted);
                    fresh.add_run_known(&self.data, k, lo, from, w, &self.sorted);
                    *ix = fresh;
                }
            }
        }
        let profiled = crate::code_rule_dsl::logic::profile::on();
        for (i, ix) in self.idx.iter_mut().enumerate() {
            let c0 = if profiled && i > 0 { thread_cpu() } else { 0.0 };
            ix.settle(&self.data, k, w);
            ix.add_run_known(&self.data, k, from, split, self.wave, &self.sorted);
            ix.add_run_known(&self.data, k, split, n, w, &self.sorted);
            if profiled && i > 0 {
                extra_order_written("a wave", n - from, thread_cpu() - c0);
            }
        }
        self.indexed_to_n();
        self.lo = lo;
        self.hi = hi;
        self.wave = w;
    }
    /// The rows pushed before the first wave (the kept rows the store was given) in every order, as rows of the wave
    /// before it: the maintain mode probes before any wave (decision 0364), and a probe reads every row in no order
    /// yet (`Cands::Pending`). Its rechecks then scanned the kept relation, a candidate at a time (t43, step 1).
    fn index_kept(&mut self) {
        let (from, n, k) = (self.indexed, self.n, self.k);
        if from >= n {
            return;
        }
        for ix in self.idx.iter_mut() {
            ix.add_run_known(&self.data, k, from, n, self.wave, &self.sorted);
        }
        self.indexed_to_n();
    }
    /// The rows pushed since the last wave as runs of no wave's delta (a relation frozen, `InRel::moved`), then at
    /// most `FROZEN_RUNS` runs an order: its probes cannot merge them later.
    fn index_rest(&mut self) {
        let span = |what: &'static str| crate::code_rule_dsl::logic::profile::span(move || what.into());
        let (from, n, k) = (self.indexed, self.n, self.k);
        let profiled = crate::code_rule_dsl::logic::profile::on();
        for (i, ix) in self.idx.iter_mut().enumerate() {
            let c0 = if profiled && i > 0 { thread_cpu() } else { 0.0 };
            {
                let _s = span("close: an order's runs settled (Index::settle)");
                ix.settle(&self.data, k, u32::MAX);
            }
            {
                let _s = span("close: an order's run of its rows since (add_run_known)");
                ix.add_run_known(&self.data, k, from, n, 0, &self.sorted);
            }
            {
                let _s = span("close: an order's runs merged (tier)");
                ix.tier(&self.data, k, FROZEN_RUNS);
            }
            if profiled && i > 0 {
                extra_order_written("close", n - from, thread_cpu() - c0);
            }
        }
        // `RERAIL_HASH_ORDERS=1` (a measurement aid): each hash-led order a relation closes with, and its rows.
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_HASH_ORDERS").is_some()) {
            for ix in self.idx.iter().filter(|ix| ix.is_hashed()) {
                eprintln!("RERAIL_HASH_ORDERS {} key {:?} rows {}", self.table, ix.hash_key(), ix.rows());
            }
        }
        self.indexed_to_n();
    }
    /// The rows whose columns `keys` hold the values `key` (in that order), in the delta only or in all:
    /// (candidates, count). The order answering the most of them leads (each is checked by the caller); with none,
    /// every row of the delta or of all. Rows pushed since the last wave (in no order yet; none on the engine's own
    /// path, which probes after `set_delta`) are candidates of all, as they are of no delta.
    /// `probe`, each run of the order searched from where this sequence of probes last was in it (`hints`).
    /// `within`: a range of a column (`Ranged`), read as such where the order's column after the key's is that column.
    fn probe_at(&self, keys: &[usize], key: &[i64], delta: bool, hints: &mut [u32; runs::HINTS], within: Within) -> (Cands<'_>, usize) {
        let Some((ix, m)) = self.best(keys) else { return self.probe(keys, key, delta) };
        let mut buf = [0i64; MAX_KEY];
        let at = |c: usize| key[keys.iter().position(|&x| x == c).expect("a key column")];
        let mut found = ix.find_at(&self.data, self.k, permuted(&ix.key_cols()[..m], at, &mut buf), delta.then_some(self.wave), hints);
        if let Some((c, lo, hi)) = within
            && m == keys.len()
            && ix.key_cols().get(m) == Some(&c)
        {
            found = found.within(&self.data, self.k, c, lo, hi);
            if probed::on() { probed::note(&format!("{} range", self.table), std::iter::once(c)); }
        }
        let n = found.len();
        if !delta && self.indexed < self.n {
            return (Cands::Pending(found, self.indexed as u32, self.n as u32), n + self.n - self.indexed);
        }
        (Cands::Runs(found), n)
    }
    /// Its rows (its delta's, `delta`) whose column `c` lies in `within`'s range, read with no key: an order that leads
    /// with `c` searched, two searches a run; rows pushed since its orders were made stay candidates, as a probe's do
    /// (`probe_at`). `None` where no order leads with `c`.
    fn scan_within(&self, delta: bool, hints: &mut [u32; runs::HINTS], within: Within) -> Option<(Cands<'_>, usize)> {
        let (c, lo, hi) = within?;
        let ix = self.idx.iter().find(|ix| ix.cols.first() == Some(&c))?;
        let found = ix.find_at(&self.data, self.k, &[], delta.then_some(self.wave), hints).within(&self.data, self.k, c, lo, hi);
        let n = found.len();
        if !delta && self.indexed < self.n {
            return Some((Cands::Pending(found, self.indexed as u32, self.n as u32), n + self.n - self.indexed));
        }
        Some((Cands::Runs(found), n))
    }
    fn probe(&self, keys: &[usize], key: &[i64], delta: bool) -> (Cands<'_>, usize) {
        let Some((ix, m)) = self.best(keys) else {
            let (lo, hi) = if delta { (self.lo, self.hi) } else { (0, self.n) };
            return (Cands::Range(lo as u32, hi as u32), hi - lo);
        };
        let mut buf = [0i64; MAX_KEY];
        let at = |c: usize| key[keys.iter().position(|&x| x == c).expect("a key column")];
        let found = ix.find(&self.data, self.k, permuted(&ix.key_cols()[..m], at, &mut buf), delta.then_some(self.wave));
        let n = found.len();
        if !delta && self.indexed < self.n {
            return (Cands::Pending(found, self.indexed as u32, self.n as u32), n + self.n - self.indexed);
        }
        (Cands::Runs(found), n)
    }
}



/// The order of `orders` whose leading columns hold the most of the columns `keys` (all of them leading), with how
/// many: `None` when none leads with one of them.
fn best_order<'a>(orders: &'a [Index], keys: &[usize]) -> Option<(&'a Index, usize)> {
    best_order_in(orders.iter(), keys)
}
fn best_order_in<'a>(orders: impl Iterator<Item = &'a Index>, keys: &[usize]) -> Option<(&'a Index, usize)> {
    // A hash-led order answers a key holding every column it hashes (`Index::hashed`), its key columns counted.
    orders.map(|ix| (ix, ix.key_cols().iter().take_while(|c| keys.contains(c)).count())).filter(|&(ix, m)| m > 0 && m >= ix.hash_key().len()).max_by_key(|&(_, m)| m)
}

/// A frozen relation's runs an index at most (`Rel::index_rest`): one, as its probes cannot merge it later, and
/// each probe of a frozen order otherwise read every run (O125: 9 G instructions of the cold run's 346 G cheaper
/// than four, and 3 G of step 01's 181 G).
const FROZEN_RUNS: usize = 1;

/// Candidate row ids: a range, a list, or a key's ranges of an index's runs.
/// A join step's last probe of a source's lookup: its key and the candidates it gave.
/// A step's probe state, kept across its probes: the last probe's key and answer (`memo`, replayed when the next key
/// is the same: probes in key order repeat adjacent keys), the source's cursor (`ProbeCursor`: where the last probe ended
/// and the plan of a match's reads, made on the step's first probe), and the match list of the probe before, refilled
/// in place once no candidate list holds it (`spare`): a probe of several matches allocates nothing after the first.
#[derive(Clone, Default)]
struct LastProbe {
    memo: Option<(Vector<i64>, Probed)>,
    cursor: crate::code_rule_dsl::facts::vtab::ProbeCursor,
    spare: Option<Arc<Vec<(u32, [i64; READ])>>>,
    /// A probe's list of ids the memo let go and no candidates hold (`Probed::put`): the next probe's to fill, so a
    /// step's probes fill one list (decision 0687), not one each.
    spare_ids: Option<Arc<Vector<u32>>>,
    /// The run's settings a probe reads, read at the step's first probe (`Settings`), not at each.
    settings: Option<ProbeSettings>,
    /// The probes the memo answered (its key the last probe's), as a profile counts them (`JoinRule::step_lookups`).
    hits: u64,
}
/// The run's settings a step's probes read (decision 0442): the probe report's (`probed::on`) and the within test's.
#[derive(Clone, Copy)]
struct ProbeSettings {
    noted: bool,
    within_test: bool,
}
impl LastProbe {
    /// An empty list of ids for a probe to fill: the memo's own, where no candidates hold it now, or the one it let go
    /// (`spare_ids`); else a new one.
    fn ids(&mut self) -> Arc<Vector<u32>> {
        if let Some((_, q)) = &mut self.memo
            && matches!(&*q, Probed::Ids(a) if Arc::strong_count(a) == 1)
            && let Probed::Ids(mut a) = std::mem::replace(q, Probed::Pending)
        {
            Arc::get_mut(&mut a).expect("the step's own list").clear();
            return a;
        }
        match self.spare_ids.take() {
            Some(mut a) => {
                Arc::get_mut(&mut a).expect("the step's own list").clear();
                a
            }
            None => Arc::new(Vector::new()),
        }
    }

    /// A join's steps' probe states, their cursors sharing one node memo (`ProbeCursor::node`): a rule's body probes
    /// several views by the same node in turn, each step from inside the read of the step before.
    /// SPIKE (local fixes, 4): each boxed, so that a step takes its state out and puts it back as a pointer, not the
    /// state's bytes (two memmoves of it a step entered were 1% of the walker's samples).
    fn for_steps(n: usize) -> Vec<Option<Box<LastProbe>>> {
        let node = std::rc::Rc::new(std::cell::Cell::new(crate::code_rule_dsl::facts::vtab::NodeMemo::default()));
        (0..n)
            .map(|_| Some(Box::new(LastProbe { cursor: crate::code_rule_dsl::facts::vtab::ProbeCursor { node: Some(node.clone()), ..Default::default() }, ..Default::default() })))
            .collect()
    }
    #[inline]
    fn settings(&mut self) -> ProbeSettings {
        *self.settings.get_or_insert_with(|| ProbeSettings {
            noted: probed::on(),
            within_test: rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_WITHIN_TEST").map_or(true, |v| v != "off")),
        })
    }
}
/// A probe's candidates: their ids, or their ids with their rows' values read as they were found (`View::find_read`);
/// `Pending`: a probe read into its step as found (`Cands::Stream`) and not yet read through, which is no answer.
#[derive(Clone)]
enum Probed { Ids(Arc<Vector<u32>>), Read(Found, u64), Pending }
impl Probed {
    /// Puts `new` in `q`; a list of ids it held that no candidates hold goes to `spare` (`LastProbe::ids`).
    fn put(q: &mut Probed, new: Probed, spare: &mut Option<Arc<Vector<u32>>>) {
        if let Probed::Ids(a) = std::mem::replace(q, new)
            && Arc::strong_count(&a) == 1
        {
            *spare = Some(a);
        }
    }
}
/// A read probe's rows, each with the values the step reads: none or one (the usual answer of a node's view or axis
/// probe) held as they are, more in a list the step's last-probe memo shares, so a probe of one row allocates nothing.
#[derive(Clone)]
enum Found { None, One((u32, [i64; READ])), Many(Arc<Vec<(u32, [i64; READ])>>) }
impl Found {
    fn rows(&self) -> &[(u32, [i64; READ])] {
        match self {
            Found::None => &[],
            Found::One(row) => std::slice::from_ref(row),
            Found::Many(rows) => rows,
        }
    }
}
#[derive(Clone)]
enum Cands<'a> { Range(u32, u32), Slice(&'a [u32]), Owned(Vector<u32>),
    /// A probe's ids, shared with its step's memo (`Probed::Ids`).
    Shared(Arc<Vector<u32>>),
    Runs(runs::Found<'a>), Pending(runs::Found<'a>, u32, u32),
    /// Rows with the values a step reads, read as the probe found them (`View::find_read`).
    Read(Found),
    /// A probe of a view read into the step as it finds its rows (`Rows::each`).
    Stream(Stream<'a>),
    /// The rows holding the key's values in its columns' value bitmaps (the bitmap form), ascending.
    Bits(bitmaps::Bits<'a>) }

/// A probe of a view whose rows the step reads as the source finds them (`Rows::each`): the join goes on inside the
/// source's walk of its matches, which are kept only for the step's next probe of the same key (`LastProbe::memo`,
/// adjacent in a sorted batch of probes). Its key (at most `STREAM_KEY` columns) is kept for the probe of ids a
/// source that refuses the read is asked instead (`View::find_keyed`).
#[derive(Clone, Copy)]
struct Stream<'a> {
    view: &'a View,
    cols: &'a [usize],
    lead: usize,
    key: [i64; STREAM_KEY],
    len: usize,
}
const STREAM_KEY: usize = 4;
impl Cands<'_> {
    /// Calls `f` on each id until it returns true; returns whether one did.
    fn any(self, mut f: impl FnMut(u32) -> bool) -> bool {
        match self {
            Cands::Range(lo, hi) => (lo..hi).any(f),
            Cands::Slice(ids) => ids.iter().any(|&id| f(id)),
            Cands::Owned(ids) => ids.into_iter().any(f),
            Cands::Shared(ids) => ids.iter().any(|&id| f(id)),
            Cands::Runs(found) => found.ids().any(f),
            Cands::Pending(found, lo, hi) => found.ids().any(&mut f) || (lo..hi).any(f),
            Cands::Read(rows) => rows.rows().iter().any(|&(id, _)| f(id)),
            Cands::Stream(s) => {
                let mut hit = false;
                s.view.each_keyed(s.cols, &s.key[..s.len], s.lead, &mut |r| hit = hit || f(r));
                hit
            }
            Cands::Bits(b) => b.any(f),
        }
    }
}

/// The tuples of one relation derived in a wave, not yet checked against it (decision 0112: the dedup test a batch
/// at a time), written where they will lie: in the relation's wave room (`Rel::wave_room`, decision 0353 step 6, row
/// 8), spans of it claimed as they come (`WAVE_SPAN` slots each; its slot `q` is span `q / WAVE_SPAN`'s). Slots
/// `..end` are written, but for `holes` (a span's rest, where another writer's rows came after, `absorb`); `n` hold
/// rows. Rows `..settled` (slots `..settled`, no hole among them) are distinct, not held by the relation, and sorted
/// by its first order; the rest are as derived. A settle lays its rows out in place (`rows::permute`), and the
/// relation takes them where they lie (`Rel::push_fresh`). `emitted`: every row a rule derived this wave, new or not
/// (`RERAIL_SPIKE_DERIVATIONS`: the derivations a counting scheme would count).
/// `breaks`: the slots past `settled` whose rows come before the row derived just before them in the first order
/// (decision 0187: the writer records what it knows), so `settle` sorts only the stretches out of order and merges
/// the rest.
/// `levels`: per slot, the device fixpoint's round that made its row (decision 0311), where its relation keeps
/// levels; else empty.
#[derive(Default)]
pub struct Fresh { room: Option<Arc<rows::WaveRoom>>, spans: Vec<(u8, u32)>, end: usize, holes: Vec<(u32, u32)>,
                   n: usize, emitted: u64, settled: usize, breaks: Vector<u32>, levels: Vector<u32>,
                   /// The relation's first order when its first row came, or as of its last settle: the order its
                   /// settled rows are in and `breaks` were noted in. A relation's first order never changes once it
                   /// holds a row (AD-015).
                   order: Vector<usize>,
                   /// Its settled rows' stretches in an order, as `Sorted` keeps them (`lying_order`): the order they
                   /// came in, where they were kept so (`settle_as_came`), else the first order.
                   known: Vec<(u32, u32, Vector<usize>)>,
                   /// Rows written in place by another writer (the device, decision 0325 step 4), each lot distinct,
                   /// not held by the relation, and in no order: the relation takes them as they lie (`push_fresh`).
                   /// With each lot, its rows' rounds when the device's fixpoint made them (decision 0311's levels).
                   placed: Vec<(Placed, Option<Vector<u32>>)>,
                   /// The lots of `placed` written in the relation's first order (t58 increment A): taken as rows known
                   /// sorted (`Sorted::note`), so no order of them is sorted on the host. Each with its runs' rows where
                   /// it is sorted a run at a time (none: the lot one run).
                   in_order: Vec<(usize, Vec<u32>)>,
                   /// A lattice relation's key map the device folded its placed rows through (decision 0384 step 5):
                   /// the relation takes it as its own with them.
                   map: Option<keys::KeyMap>,
                   /// Each written row's slot by its hash (`Seen`): a row offered again in the wave is found there and
                   /// not written (two in three of a recursive stratum's are), so no settle sorts, lays out or drops it.
                   seen: Seen,
                   /// Each span's columns where their values lie (`SpanCol`, `k` a span), resolved as the span is
                   /// claimed: a row is written, and compared with a row offered again, one access a value.
                   span_cols: Vec<SpanCol>,
                   /// The relation's rows and dead ones (`Rel::liveness`) when its rows past `settled` were each
                   /// found not held as offered (`Rel::holds`); `unchecked`: one was written without that test (`add`,
                   /// a relation `members` did not cover, a change of its rows or their values since). The settle
                   /// then tests none of them against the relation again.
                   checked: Option<(usize, usize, u32)>, unchecked: bool,
                   /// Another writer's rows were absorbed (`absorb`): they may repeat these (each writer's `seen` its
                   /// own), so the settle drops the repeats.
                   absorbed: bool,
                   /// Each slot's hash's tag (`keys::RowSet::tag`), made as its row was offered: the relation's set
                   /// takes them as the rows land (`Rel::members_tagged`). `untagged`: a row came without one.
                   tags: Vector<u32>, untagged: bool,
                   /// Its head's dedup (decision 0747, `rerail_join_classes::dedup`, `set_dedup`): `Proven` and `One`
                   /// keep no table of the wave's rows (`seen`), each row probed against the relation alone; `One`
                   /// takes its first row offered and no other (`one_taken`).
                   dedup: rerail_join_classes::dedup::DedupMethod, one_taken: bool,
                   /// A run is open (`plan_open`, `plan_run_led`): every row is offered in one (AD-015), its writer's,
                   /// in the order its plan derives or one it sorts. A row offered with none open is an error.
                   planning: bool,
                   /// The open run's leading columns (`plan_run_led`'s), its run opened again after a settle within it.
                   run_led: usize,
                   /// The planned runs (`plan_run_led`): each its start (a break) and how many of the first order's
                   /// columns lead its order (`usize::MAX`: all of them; 0: none, a run its writer sorts). The settle
                   /// takes each as known in order, and puts the ties of one led by fewer in order.
                   led: Vec<(u32, usize)>,
                   /// Its writer's plan writes its rows sorted (`JoinRule::write_sorted`): where a planned run of its
                   /// own ends, its rows after are a run it sorts, not rows in no planned run.
                   sorting: bool }

/// The slots of a wave's written rows by their values' hash, open addressing: each entry a row's hash's high 32 bits
/// (its tag, which places it) and its slot plus one (0: free). Only a shortcut: a repeat it misses is dropped by
/// the settle as before. A settle moves rows (`rows::permute`), an absorb or a change of values (`map_rows`) adds or
/// changes them: then `stale`, made again from the rows at the next offer.
#[derive(Default)]
struct Seen { table: Vector<u64>, n: usize, stale: bool, last: usize }

impl Seen {
    /// A row's hash: the key map's (`rerail_blocks::key_hash`), so the relation's set (`keys::RowSet`) is asked
    /// with the same one.
    #[inline(always)]
    fn hash(vals: impl Iterator<Item = i64>) -> u64 {
        vals.fold(rerail_blocks::SEED, rerail_blocks::mix)
    }
    /// The slot of a row of hash `h` for which `same` holds, or else `q` entered as the row's (`None`).
    #[inline]
    fn find_or_add(&mut self, h: u64, q: u32, mut same: impl FnMut(u32) -> bool) -> Option<u32> {
        if (self.n + 1) * 2 > self.table.len() {
            self.grow();
        }
        let mask = self.table.len() - 1;
        let tag = h >> 32;
        let mut i = Self::place(tag) & mask;
        loop {
            let e = self.table[i];
            if e == 0 {
                self.table[i] = tag << 32 | u64::from(q + 1);
                self.n += 1;
                self.last = i;
                return None;
            }
            if e >> 32 == tag && same((e as u32) - 1) {
                return Some((e as u32) - 1);
            }
            i = (i + 1) & mask;
        }
    }
    /// Room for `rows` rows without growing (an empty table's: a wave's first offer sizes it by the last wave's).
    fn presize(&mut self, rows: usize) {
        if self.table.is_empty() && rows > 512 {
            self.table = rerail_blocks::vector![0u64; (rows * 2).next_power_of_two()];
        }
    }
    /// Twice the room (at least 1024 entries), its entries placed again by their tags: no row read.
    fn grow(&mut self) {
        let old = std::mem::take(&mut self.table);
        let cap = (old.len() * 2).max(1024);
        self.table = rerail_blocks::vector![0u64; cap];
        let mask = cap - 1;
        for e in old.into_iter().filter(|&e| e != 0) {
            let mut i = Self::place(e >> 32) & mask;
            while self.table[i] != 0 {
                i = (i + 1) & mask;
            }
            self.table[i] = e;
        }
    }
    /// The entry `find_or_add` reads first for hash `h`, asked of memory (`keys::prefetch`).
    #[inline(always)]
    fn prefetch(&self, h: u64) {
        if !self.table.is_empty() {
            keys::prefetch(self.table.as_ptr().wrapping_add(Self::place(h >> 32) & (self.table.len() - 1)));
        }
    }
    /// An entry's place, from its tag alone: so growth places entries again without their rows.
    #[inline(always)]
    fn place(tag: u64) -> usize {
        (tag.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 16) as usize
    }
    /// The entry `find_or_add` added last taken out (its row was not written). The last placed, it ends its probe
    /// run: no entry placed since was placed past it.
    fn forget_last(&mut self) {
        self.table[self.last] = 0;
        self.n -= 1;
    }
    fn clear(&mut self) {
        self.table.iter_mut().for_each(|e| *e = 0);
        self.n = 0;
        self.stale = false;
    }
}

/// Only an empty one is cloned (a vector of them made): a clone of rows would be a second writer of their slots.
impl Clone for Fresh {
    fn clone(&self) -> Fresh {
        assert!(self.spans.is_empty() && self.placed.is_empty() && self.map.is_none(), "a wave's rows cloned");
        Fresh { order: self.order.clone(), emitted: self.emitted, ..Fresh::default() }
    }
}

/// Where another writer (the device) wrote rows of a relation (decision 0325 step 4).
#[derive(Clone)]
pub enum Placed {
    /// Into a relation of their own, which the relation takes as its tail (`Rows::append_part`): where its tail
    /// had no room for them.
    Part(crate::code_rule_dsl::facts::rows::Part),
    /// Into a relation's room past its rows, rows `at..at + n` of the room it gave (`Part::room`, decision 0384 step
    /// 3): a next lot after a lot of its own (`Part`); the relation claims them (`Rows::claim_tail`).
    Tail { lent: Arc<crate::code_rule_dsl::facts::rows::Lent>, n: u32 },
    /// Into the relation's wave room (`Rel::wave_room`, decision 0353 step 6): rows `row..row + n` of its region `r`,
    /// slots of the room as the CPU's rows are, which the relation takes with them, where they lie.
    Wave { room: Arc<rows::WaveRoom>, r: u8, row: u32, n: u32 },
}

impl Placed {
    /// Its rows.
    pub fn len(&self) -> u32 {
        match self {
            Placed::Part(p) => p.len(),
            Placed::Tail { n, .. } | Placed::Wave { n, .. } => *n,
        }
    }

    /// Its row `i`'s `k` values, where the writer put them.
    fn row(&self, i: u32, k: usize) -> crate::code_rule_dsl::facts::rows::Row {
        match self {
            Placed::Part(p) => crate::code_rule_dsl::facts::rows::Row::from_fn(k, |c| p.get(i, c)),
            // SAFETY: the writer finished (the lot is placed after its batch), and wrote every row of its room.
            Placed::Tail { lent, .. } => unsafe { Rows::unclaimed(lent, i, k) },
            Placed::Wave { room, r, row, .. } => room.row(*r, row + i),
        }
    }
}

impl RowData for Placed {
    #[inline]
    fn row(&self, i: u32, k: usize) -> crate::code_rule_dsl::facts::rows::Row {
        Placed::row(self, i, k)
    }
    #[inline]
    fn value(&self, i: u32, k: usize, c: usize) -> i64 {
        Placed::row(self, i, k)[c]
    }
}

/// The shortest stretch of a wave's batch taken as in order (`Fresh::settle`): shorter ones are sorted with their
/// neighbours, as merging them costs about what sorting them does.
const IN_ORDER: usize = 64;

/// Rows a wave's derived tuples hold before they are checked against their relation (`Fresh::offer`): a wave that
/// derives many rows already held keeps at most about this many more.
const FRESH_BATCH: usize = 1 << 16;

/// `RERAIL_SPIKE_DERIVATIONS`: rows derived (new or already held) and rows held new, by relation, over the run
/// (`run::local`, decision 0442).
#[derive(Default)]
pub struct Derivations(pub std::sync::Mutex<std::collections::BTreeMap<String, (u64, u64)>>);

/// A wave's rows read where they lie (`Fresh`'s slots), by slot.
struct Slots<'a> {
    room: &'a rows::WaveRoom,
    spans: &'a [(u8, u32)],
}

impl Slots<'_> {
    /// Slot `q`'s region and row.
    #[inline(always)]
    fn at(&self, q: u32) -> (u8, u32) {
        let (r, row) = self.spans[(q / rows::WAVE_SPAN) as usize];
        (r, row + q % rows::WAVE_SPAN)
    }
    /// Writes slot `q`.
    ///
    /// # Safety
    /// The slot is its writer's, and no one else reads or writes it meanwhile.
    #[inline(always)]
    unsafe fn put(&self, q: u32, vals: &[i64]) {
        let (r, row) = self.at(q);
        // SAFETY: the caller's.
        unsafe { self.room.put(r, row, vals) };
    }
}

impl<'a> Slots<'a> {
    /// The same slots, each span's columns resolved once (`SlotRuns`).
    fn resolved(self, k: usize) -> SlotRuns<'a> {
        let mut runs = Vec::with_capacity(self.spans.len() * k);
        for &(r, at) in self.spans {
            for c in 0..k {
                runs.push(SpanCol::of(self.room, r, at, c));
            }
        }
        SlotRuns { slots: self, k, runs }
    }
}

impl SpanCol {
    /// Column `c` of the span at region `r`'s row `at`, where its values lie.
    fn of(room: &rows::WaveRoom, r: u8, at: u32, c: usize) -> SpanCol {
        // SAFETY: a span's slots are claimed whole (`WaveRoom::claim`), so reserved.
        let first = unsafe { room.run(r, at, c) };
        match first {
            Some((p0, left)) if left >= rows::WAVE_SPAN => SpanCol { p0, split: rows::WAVE_SPAN, p1: std::ptr::null_mut() },
            Some((p0, left)) => {
                // SAFETY: as above.
                let next = unsafe { room.run(r, at + left, c) };
                match next {
                    // Slot `o` past the split is `p1 + o`: the next chunk's first value less the split.
                    Some((p1, more)) if left + more >= rows::WAVE_SPAN => SpanCol { p0, split: left, p1: p1.wrapping_sub(left as usize) },
                    _ => SpanCol { p0, split: left, p1: std::ptr::null_mut() },
                }
            }
            None => SpanCol { p0: std::ptr::null_mut(), split: 0, p1: std::ptr::null_mut() },
        }
    }
    /// Where the span's slot `o`'s value lies, if resolved.
    #[inline(always)]
    fn at(self, o: u32) -> Option<*mut i64> {
        if o < self.split {
            Some(self.p0.wrapping_add(o as usize))
        } else if !self.p1.is_null() {
            Some(self.p1.wrapping_add(o as usize))
        } else {
            None
        }
    }
}

/// A span's column where its values lie (`SlotRuns`): slot `o` of the span (`o < split`) at `p0 + o`, the rest at
/// `p1 + o` (its next chunk's), or, with `p1` null, read as `Slots` reads them (a column of 4-byte values, a sealed
/// chunk, a span over more than two chunks).
#[derive(Clone, Copy)]
struct SpanCol {
    p0: *mut i64,
    split: u32,
    p1: *mut i64,
}

// SAFETY: the pointers are into a wave room's slots of one writer's spans (`Fresh`): the writer moves with them, and
// only it writes them (a settle's readers on other threads only read).
unsafe impl Send for SpanCol {}
unsafe impl Sync for SpanCol {}

/// A wave's rows where they lie (`Slots`), each span's columns resolved once to where their values lie (`SpanCol`):
/// a settle's sort, merges and layout read and write a value with one access, not the region's, the relation's and
/// its chunk's resolution each time (decision 0353: the read of the block, not a copy of it).
struct SlotRuns<'a> {
    slots: Slots<'a>,
    k: usize,
    runs: Vec<SpanCol>,
}

// SAFETY: the pointers are into the wave room's slots, which are this writer's while it settles: the settle's
// readers on other threads (a merge's) only read, and its one writer (the layout) writes alone.
unsafe impl Send for SlotRuns<'_> {}
unsafe impl Sync for SlotRuns<'_> {}

impl SlotRuns<'_> {
    /// Where slot `q`'s value in column `c` lies, if resolved.
    #[inline(always)]
    fn at(&self, q: u32, c: usize) -> Option<*mut i64> {
        self.runs[(q / rows::WAVE_SPAN) as usize * self.k + c].at(q % rows::WAVE_SPAN)
    }
    /// Writes slot `q`.
    ///
    /// # Safety
    /// As `Slots::put`.
    #[inline(always)]
    unsafe fn put(&self, q: u32, vals: &[i64]) {
        for (c, &v) in vals.iter().enumerate() {
            match self.at(q, c) {
                // SAFETY: the caller's; the slot's value where it lies.
                Some(p) => unsafe { *p = v },
                // A column not resolved: the row written as `Slots` writes it.
                None => return unsafe { self.slots.put(q, vals) },
            }
        }
    }
}

impl RowData for SlotRuns<'_> {
    #[inline(always)]
    fn row(&self, q: u32, k: usize) -> crate::code_rule_dsl::facts::rows::Row {
        crate::code_rule_dsl::facts::rows::Row::from_fn(k, |c| self.value(q, k, c))
    }
    #[inline(always)]
    fn value(&self, q: u32, k: usize, c: usize) -> i64 {
        match self.at(q, c) {
            // SAFETY: a written slot's value where it lies.
            Some(p) => unsafe { *p },
            None => self.slots.value(q, k, c),
        }
    }
}

impl RowData for Slots<'_> {
    #[inline(always)]
    fn row(&self, q: u32, _k: usize) -> crate::code_rule_dsl::facts::rows::Row {
        let (r, row) = self.at(q);
        self.room.row(r, row)
    }
    #[inline(always)]
    fn value(&self, q: u32, _k: usize, c: usize) -> i64 {
        let (r, row) = self.at(q);
        self.room.get(r, row, c)
    }
}

impl Fresh {
    /// Rows another writer wrote in place (`placed`): distinct, none held by the relation; with `rounds`, each row's
    /// round of the device's fixpoint (its level, as `add_leveled`'s).
    /// `place`'s, the rows written in the relation's first order (t58 increment A, the device's sorted dedup): the
    /// relation notes them so, and sorts nothing of them.
    pub fn place_in_order(&mut self, placed: Placed) {
        if placed.len() > 0 {
            self.in_order.push((self.placed.len(), Vec::new()));
            self.placed.push((placed, None));
        }
    }
    /// `place`'s, the rows a run at a time in the relation's first order (`runs`, their rows, end to end: a device
    /// fixpoint's rounds', each round's new rows sorted by its dedup): each run noted so.
    pub fn place_in_runs(&mut self, placed: Placed, rounds: Option<Vector<u32>>, runs: Vec<u32>) {
        debug_assert_eq!(runs.iter().map(|&n| n as u64).sum::<u64>(), placed.len() as u64, "the runs' rows its rows");
        if placed.len() > 0 {
            self.in_order.push((self.placed.len(), runs));
            self.place(placed, rounds);
        }
    }
    pub fn place(&mut self, placed: Placed, rounds: Option<Vector<u32>>) {
        debug_assert!(rounds.as_ref().is_none_or(|r| r.len() == placed.len() as usize), "a round per row");
        if placed.len() > 0 {
            self.placed.push((placed, rounds));
        }
    }
    /// A lattice relation's rows another writer folded in place (the device, decision 0384 step 5): one live row a
    /// key, each with its round where the relation keeps levels, and the key map it folded them through.
    pub fn place_folded(&mut self, placed: Placed, rounds: Option<Vector<u32>>, map: keys::KeyMap) {
        debug_assert!(self.placed.is_empty() && self.n == 0, "a fold's rows beside others");
        self.place(placed, rounds);
        self.map = Some(map);
    }
    /// The lots other writers wrote (`place`) and the relation has not taken yet, in order.
    pub fn lots(&self) -> impl Iterator<Item = &Placed> {
        self.placed.iter().map(|(p, _)| p)
    }
    /// The last lot another writer wrote (`place`): where a next one for the same relation goes on (decision 0384 step 3).
    pub fn last_placed(&self) -> Option<&Placed> {
        self.placed.last().map(|(p, _)| p)
    }
    /// Its rows' values, in its slots' order (a test's look at them).
    #[cfg(test)]
    pub(super) fn data(&self) -> Vec<i64> {
        let Some(slots) = self.slots() else { return Vec::new() };
        let k = slots.room.k();
        self.live_from(0).into_iter().flat_map(|q| slots.row(q, k).to_vec()).collect()
    }
    /// Its rows where they lie, by slot (none before its first).
    fn slots(&self) -> Option<Slots<'_>> {
        self.room.as_deref().map(|room| Slots { room, spans: &self.spans })
    }
    /// Its live slots from `from`, in order (the holes skipped).
    fn live_from(&self, from: usize) -> Vec<u32> {
        let mut out = Vec::with_capacity(self.end.saturating_sub(from));
        let mut at = from as u32;
        for &(lo, hi) in self.holes.iter().filter(|h| h.1 as usize > from) {
            out.extend(at..lo.max(at));
            at = at.max(hi);
        }
        out.extend(at..self.end as u32);
        out
    }
    /// `seen` made again from its rows where they lie now (after a settle moved them, or rows came another way).
    fn reseen(&mut self, k: usize) {
        self.seen.clear();
        let live = self.live_from(0);
        let Fresh { seen, room, spans, span_cols, .. } = self;
        let Some(room) = room.as_deref() else { return };
        let d = SlotRuns { slots: Slots { room, spans }, k, runs: std::mem::take(span_cols) };
        for q in live {
            let h = Seen::hash((0..k).map(|c| d.value(q, k, c)));
            seen.find_or_add(h, q, |p| (0..k).all(|c| d.value(p, k, c) == d.value(q, k, c)));
        }
        *span_cols = d.runs;
    }
    /// Writes `row` at its next slot, in `rel`'s wave room (its first row opens it, or joins it).
    #[inline]
    fn write(&mut self, row: &[i64], rel: &Rel) {
        let room = self.room.get_or_insert_with(|| rel.wave_room());
        debug_assert!(rel.room.get().is_some_and(|w| Arc::ptr_eq(w, room)), "a wave's rows in another wave's room");
        let q = self.end as u32;
        let k = row.len();
        let s = (q / rows::WAVE_SPAN) as usize;
        if s == self.spans.len() {
            let (r, at) = room.claim(rows::WAVE_SPAN);
            self.spans.push((r, at));
            debug_assert_eq!(self.span_cols.len(), s * k, "each span's columns resolved");
            self.span_cols.extend((0..k).map(|c| SpanCol::of(room, r, at, c)));
        }
        let o = q % rows::WAVE_SPAN;
        let cols = &self.span_cols[s * k..s * k + k];
        if cols.iter().all(|e| e.at(o).is_some()) {
            for (e, &v) in cols.iter().zip(row) {
                // SAFETY: the slot is this writer's span's, past every row it wrote; its value where it lies.
                unsafe { *e.at(o).expect("resolved") = v };
            }
        } else {
            let (r, at) = self.spans[s];
            // SAFETY: as above.
            unsafe { room.put(r, at + o, row) };
        }
        self.end += 1;
        self.n += 1;
    }
    /// A row its writer writes sorted (the device's decode: its rows in no order it carries), in a run of its own
    /// the settle sorts.
    pub fn add(&mut self, row: &[i64], rel: &Rel) {
        if !self.planning || self.run_led != 0 {
            self.plan_run_led(Some(0));
        }
        self.write(row, rel);
        self.seen.stale = true;
        self.unchecked = true;
        self.untagged = true;
    }
    /// A row of the device's fixpoint and the round that made it (decision 0311: its level, above the run's base).
    pub fn add_leveled(&mut self, row: &[i64], round: u32, rel: &Rel) {
        debug_assert_eq!(self.levels.len(), self.end, "a leveled row among unleveled ones");
        self.add(row, rel);
        self.levels.push(round);
    }
    /// A row a rule derived for `rel`: kept unchecked, the rows past `settled` checked a batch at a time. Whether it
    /// comes before the last one in `rel`'s first order is noted (`breaks`): one comparison of two rows at hand.
    #[inline]
    fn offer(&mut self, row: &[i64], rel: &Rel) {
        self.offer_hashed(row, Seen::hash(row.iter().copied()), rel);
    }
    /// Its head's dedup as chosen from its facts (`rerail_join_classes::dedup::choose`): its rows offered so.
    pub fn set_dedup(&mut self, method: rerail_join_classes::dedup::DedupMethod) {
        self.dedup = method;
    }
    /// Rows `rows` (`rel.k` values each) offered in order, as `offer` offers each, while the wave's rows and the
    /// relation's stay under `cap` (`false`: stopped there). Their hashes are made `OFFER_BATCH` at a time and the
    /// slots the wave's table and the relation's set read first for them asked of memory before the first is
    /// probed: the misses of a batch overlap, where each offer alone waited on two.
    fn offer_batch(&mut self, rows: &[i64], rel: &Rel, cap: usize) -> bool {
        const OFFER_BATCH: usize = 16;
        let k = rel.k;
        if self.seen.stale {
            self.reseen(k);
        }
        // Pipelined: row `i + OFFER_BATCH`'s hash made and its slots (this wave's `Seen`, the relation's set)
        // prefetched as row `i` is offered, so a slot's line has had OFFER_BATCH rows' work to arrive. Prefetched a
        // batch at a time, the batch's first rows were offered as their lines were asked for: the profile's hottest
        // instruction was the compare after `Seen`'s slot load.
        let n = if k == 0 { 0 } else { rows.len() / k };
        let mut h = [0u64; 2 * OFFER_BATCH];
        let row = |i: usize| &rows[i * k..i * k + k];
        for (i, x) in h.iter_mut().enumerate().take(n.min(OFFER_BATCH)) {
            *x = Seen::hash(row(i).iter().copied());
            self.seen.prefetch(*x);
            rel.prefetch_holds(*x);
        }
        for i in 0..n {
            if i + OFFER_BATCH < n {
                let a = Seen::hash(row(i + OFFER_BATCH).iter().copied());
                self.seen.prefetch(a);
                rel.prefetch_holds(a);
                h[(i + OFFER_BATCH) % (2 * OFFER_BATCH)] = a;
            }
            if self.n + rel.n >= cap {
                return false;
            }
            self.offer_hashed(row(i), h[i % (2 * OFFER_BATCH)], rel);
        }
        true
    }
    /// `offer`, of `row`'s hash `h` (`Seen::hash`'s) made.
    #[inline(always)]
    /// A planned run starts (AD-010): the rows offered from here, until the next run's start or `plan_end`, come in
    /// the relation's first order as its writer's plan derives it (`arrives::of_join`). Its start is a break; no row
    /// in it is compared with the last, and the settle takes it as known in order, whatever its length.
    pub(super) fn plan_run(&mut self) {
        self.plan_run_led(None);
    }
    /// `plan_run`, its rows in the first order's leading `m` columns' order alone (`Some(m)`, AD-013): rows equal on
    /// them come in no order the plan knows. The settle puts each such tie in order, nothing else.
    pub(super) fn plan_run_led(&mut self, m: Option<usize>) {
        if self.breaks.last() != Some(&(self.end as u32)) {
            self.breaks.push(self.end as u32);
        }
        // In the whole first order: led by every column (`usize::MAX`), no tie to put in order.
        let m = m.unwrap_or(usize::MAX);
        match self.led.last_mut() {
            Some(l) if l.0 == self.end as u32 => l.1 = m,
            _ => self.led.push((self.end as u32, m)),
        }
        self.run_led = m;
        self.planning = true;
    }
    /// A writer starts: its rows a run it sorts (`plan_run_led(Some(0))`) until its plan starts a run of an order it
    /// derives.
    pub(super) fn plan_open(&mut self) {
        self.plan_run_led(Some(0));
    }
    /// A writer ends: no run is open; the next writer opens its own.
    pub(super) fn plan_close(&mut self) {
        self.planning = false;
    }
    /// The planned run ends within its writer: the rows it offers after are a run it sorts.
    pub(super) fn plan_end(&mut self) {
        self.plan_run_led(Some(0));
    }
    /// A writer whose plan writes its rows sorted (`JoinRule::write_sorted`) starts (`on`) or ends: its rows a run
    /// of their own, sorted whole by the settle (a run led by none of the first order's columns, `plan_run_led`),
    /// counted as its plan's sort.
    pub(super) fn plan_sorted(&mut self, on: bool) {
        if on {
            self.sorting = true;
            self.plan_run_led(Some(0));
        } else {
            self.sorting = false;
            self.plan_close();
        }
    }
    fn offer_hashed(&mut self, row: &[i64], h: u64, rel: &Rel) {
        let k = rel.k;
        if self.n == 0 {
            self.order.clone_from(&rel.idx[0].cols);
            self.seen.presize(rel.seen_rows);
        }
        // A row written already this wave is not written again (`Seen`).
        if self.seen.stale {
            self.reseen(k);
        }
        // Its head's dedup (decision 0747): every row of a `One` head's wave is its first; a `Proven` head's rows are
        // each made once (`makes_distinct_rows`). Neither keeps the wave's table: its fact is trusted, as the device's
        // dedup trusts it, and rows each found new are settled without a check for repeats.
        use rerail_join_classes::dedup::DedupMethod;
        match self.dedup {
            DedupMethod::One if self.one_taken => return,
            DedupMethod::One => self.one_taken = true,
            _ => {}
        }
        let tabled = matches!(self.dedup, DedupMethod::Whole | DedupMethod::BitmapSort);
        let q = self.end as u32;
        let Fresh { seen, room, spans, span_cols, .. } = self;
        let same = |p: u32| {
            let (s, o) = ((p / rows::WAVE_SPAN) as usize, p % rows::WAVE_SPAN);
            span_cols[s * k..s * k + k].iter().zip(row).enumerate().all(|(c, (e, &v))| match e.at(o) {
                // SAFETY: a written slot's value where it lies.
                Some(x) => (unsafe { *x }) == v,
                None => room.as_deref().is_some_and(|room| Slots { room, spans }.value(p, k, c) == v),
            })
        };
        if tabled && seen.find_or_add(h, q, same).is_some() {
            return;
        }
        // A row the relation holds is not written (`Rel::holds`); else it is new to the relation as it stands.
        match rel.holds(row, h) {
            Some(true) => {
                if tabled {
                    self.seen.forget_last();
                }
                return;
            }
            Some(false) => match self.checked {
                None => self.checked = Some(rel.liveness()),
                Some(c) => self.unchecked |= c != rel.liveness(),
            },
            None => self.unchecked = true,
        }
        // Every row in a run (AD-015): its writer's plan's order, or one it sorts.
        assert!(self.planning, "a row of {} offered in no run: its writer opens one (`plan_open`, `plan_run_led`)", rel.table);
        if !self.untagged && self.tags.len() == q as usize {
            self.tags.push(keys::RowSet::tag(h));
        } else {
            self.untagged = true;
        }
        self.write(row, rel);
        // Within the wave, settled only where rows came unchecked (`unchecked`): those may repeat held rows. Rows
        // each found new as offered repeat none, so the wave's end settles them once.
        if self.unchecked && self.n - self.settled >= FRESH_BATCH.max(self.settled) {
            self.settle(rel);
        }
    }
    /// Each row's values changed in place by `f` (a deferred text made its atom, in the head's columns that may hold
    /// one): its writer's plan writing its rows sorted (`plan_sorted`), one run it sorts; else each planned run in
    /// the order it was planned in, its rows outside planned runs in no order known. A plan orders a made column only
    /// as a function of columns before it in the order, or as one value a run (`arrives`'s `deps` and `fixed`): its
    /// atom is a function of the same columns, so the planned order holds with the atoms in place.
    fn map_rows(&mut self, k: usize, made: &[bool], cols: &[usize], mut f: impl FnMut(&mut [i64])) {
        let Some(slots) = self.slots() else { return };
        let mut row = vec![0i64; k];
        for q in self.live_from(0) {
            row.copy_from_slice(&slots.row(q, k));
            f(&mut row);
            // SAFETY: the slot is this writer's, and it alone writes them now.
            unsafe { slots.put(q, &row) };
        }
        if self.sorting {
            self.settled = 0;
            self.breaks.clear();
            self.led.clear();
            self.led.push((0, 0));
            self.planning = true;
        } else if self.settled > 0 {
            // The rows settled in the first order by their deferred values: in order still on its columns before the
            // first made one, a run led by them (none: a run its writer sorts); the rows after, in their runs.
            let lead = cols.iter().take_while(|&&c| !made.get(c).copied().unwrap_or(false)).count();
            let m = if lead == cols.len() { usize::MAX } else { lead };
            self.settled = 0;
            if self.breaks.first() != Some(&0) {
                self.breaks.insert(0, 0);
            }
            match self.led.first_mut() {
                Some(l) if l.0 == 0 => l.1 = l.1.min(m),
                _ => self.led.insert(0, (0, m)),
            }
        }
        self.seen.stale = true;
        self.unchecked = true;
        self.untagged = true;
    }
    /// Drops the rows `rel` holds and the repeats: the rest, distinct, sorted by `rel`'s first order (so a wave's rows
    /// are checked against it as one sorted batch, each run searched once in order, not row by row), laid out in
    /// place at slots `0..n`.
    fn settle(&mut self, rel: &Rel) {
        let _reads_for = rerail_blocks::col::reads::tag(3);
        let _kind = rerail_prof::work::doing(rerail_prof::work::HEAD);
        if self.settle_as_came(rel) {
            return;
        }
        // Its settled rows are in the relation's first order, which never changes once it holds a row (AD-015); or,
        // kept as they came (`settle_as_came`, `RERAIL_SETTLE=came`, a measurement aid), they are a run its writer
        // sorts.
        if self.order != rel.idx[0].cols {
            assert!(self.order.is_empty(), "{}: rows settled in {:?}, its first order now {:?}: a relation's first order never changes (AD-015)", rel.table, &self.order[..], &rel.idx[0].cols[..]);
            if self.settled > 0 {
                self.settled = 0;
                if self.breaks.first() != Some(&0) {
                    self.breaks.insert(0, 0);
                }
                match self.led.first_mut() {
                    Some(l) if l.0 == 0 => l.1 = 0,
                    _ => self.led.insert(0, (0, 0)),
                }
            }
            self.order.clone_from(&rel.idx[0].cols);
        }
        let (k, settled) = (rel.k, self.settled);
        if settled == self.n {
            return;
        }
        let room = Arc::clone(self.room.as_ref().expect("rows in a room"));
        let data = SlotRuns { slots: Slots { room: &room, spans: &self.spans }, k, runs: std::mem::take(&mut self.span_cols) };
        // The first order's sort (`runs::cmp_vals`: the columns in turn).
        let cols = &rel.idx[0].cols;
        let cmp = |a: u32, b: u32| -> std::cmp::Ordering {
            runs::cmp_ids(&data, k, cols, a, b)
        };
        let mut order = self.live_from(settled);
        runs::presorted::site(runs::presorted::FRESH, order.len(), |i| cmp(order[i - 1], order[i]).is_gt());
        if !runs::known_beyond_runs() {
            // Known runs set aside (`RERAIL_KNOWN_SORTED`, a measurement aid): sorted whole.
            if crate::code_rule_dsl::prof::on() {
                crate::code_rule_dsl::prof::count_named_args(format_args!("settle: a wave's rows sorted whole, known runs set aside (a measurement aid): {}", rel.table), order.len());
            }
            runs::note_ordered(order.len() as u64);
            runs::sort_keyed(&mut order, cols.len(), |q, i| data.value(q, k, cols[i]), cmp);
        } else {
            // Every row came in a run (AD-015): each stretch between breaks is one, known in its order, merged with the
            // others, not sorted again.
            let mut known: Vec<(usize, usize)> = Vec::new();
            let mut start = 0;
            // The run each piece starts, led by the first order's first `m` columns alone (`led`): its ties on them
            // put in order here (all its rows where `m` is 0, a run its writer sorts).
            let (mut from, mut tied, mut whole) = (settled as u32, 0usize, 0usize);
            let mut ties = |v: &mut [u32], from: u32| {
                let m = self.led.iter().find(|l| l.0 == from).unwrap_or_else(|| panic!("{}: rows from slot {from} in no run", rel.table)).1;
                if m >= cols.len() {
                    return;
                }
                let mut i = 0;
                while i < v.len() {
                    let mut j = i + 1;
                    while j < v.len() && runs::cmp_ids(&data, k, &cols[..m], v[i], v[j]).is_eq() {
                        j += 1;
                    }
                    if j - i > 1 {
                        if m == 0 { whole += j - i } else { tied += j - i }
                        runs::note_ordered((j - i) as u64);
                        v[i..j].sort_unstable_by(|&a, &b| cmp(a, b));
                    }
                    i = j;
                }
            };
            for &b in self.breaks.iter() {
                let bi = order.partition_point(|&q| q < b);
                if bi > start {
                    ties(&mut order[start..bi], from);
                    known.push((start, bi));
                }
                start = bi;
                from = b;
            }
            if order.len() > start {
                let n = order.len();
                ties(&mut order[start..n], from);
                known.push((start, n));
            }
            if whole > 0 {
                crate::code_rule_dsl::prof::count("settle: a writer's run sorted, as its plan chose (AD-015)", whole);
                crate::code_rule_dsl::prof::count_named_args(format_args!("settle: a writer's run sorted, as its plan chose, of {}", rel.table), whole);
            }
            if tied > 0 {
                crate::code_rule_dsl::prof::count("settle: a led run's ties put in order (AD-013)", tied);
                crate::code_rule_dsl::prof::count_named_args(format_args!("settle: a led run's ties put in order, of {}", rel.table), tied);
            }
            let taken = runs::sort_pieces(&mut order, &known, |_| unreachable!("every row in a run (AD-015)"), |a, b| cmp(a, b).is_le());
            runs::presorted::site_known(runs::presorted::FRESH, taken as u64);
            crate::code_rule_dsl::prof::count("settle: a wave's rows in planned runs, merged (AD-010)", taken);
        }
        let whole = !runs::known_beyond_runs();
        self.breaks.clear();
        self.led.clear();
        let rows_in = order.len();
        // Each found not held as it was offered (`Rel::holds`), the relation as it stands: none tested again; and,
        // none absorbed, none a repeat of another (`seen`).
        let checked = !self.unchecked && self.checked.is_none_or(|c| c == rel.liveness());
        if !checked || self.absorbed {
            order.dedup_by(|a, b| cmp(*a, *b).is_eq());
        }
        // The new rows' check: rows pushed since the last wave (in no order yet), then the first order.
        let mut held = vec![false; order.len()];
        let one_by_one = if !checked && rel.indexed < rel.n { order.len() } else { 0 };
        if !checked {
            if rel.indexed < rel.n {
                for (h, &q) in held.iter_mut().zip(&order) {
                    *h = rel.contains(&data.row(q, k));
                }
            }
            rel.idx[0].held_sorted(&rel.data, k, &data, &order, |id| !rel.dead(id), &mut held);
        }
        self.checked = None;
        self.unchecked = false;
        self.absorbed = false;
        let nheld = held.iter().filter(|&&h| h).count();
        // Merged with the settled rows (sorted, distinct, not held), less those the new rows repeat: the slots each
        // kept row comes from, in order.
        let mut src: Vec<u32> = Vec::with_capacity(settled + order.len());
        let mut s = 0u32;
        for (&q, h) in order.iter().zip(held) {
            while (s as usize) < settled && cmp(s, q).is_lt() {
                src.push(s);
                s += 1;
            }
            if !h && !((s as usize) < settled && cmp(s, q).is_eq()) {
                src.push(q);
            }
        }
        src.extend(s..settled as u32);
        let runs = rel.idx[0].runs().saturating_sub(1) * order.len();
        runs::presorted::settled([1, u64::from(whole), rows_in as u64, order.len() as u64, one_by_one as u64, nheld as u64, settled as u64, src.len() as u64, runs as u64]);
        drop(order);
        if !self.untagged && self.tags.len() == self.end {
            let tags: Vector<u32> = src.iter().map(|&q| self.tags[q as usize]).collect();
            self.tags = tags;
        } else {
            self.untagged = true;
        }
        let levels = (!self.levels.is_empty()).then_some(&mut self.levels);
        rows::permute(&src, |q| data.row(q, k), |q, row| {
            // SAFETY: its slots are this writer's, and it alone reads and writes them now.
            unsafe { data.put(q, row) }
        }, levels);
        // Its spans' columns where they lie, kept for the next rows (the rows moved, not the spans).
        self.span_cols = data.runs;
        self.n = src.len();
        self.settled = self.n;
        self.end = self.n;
        self.holes.clear();
        self.known = if self.n > 0 { vec![(0, self.n as u32, rel.idx[0].cols.clone())] } else { Vec::new() };
        self.reopen();
        // Its rows moved: their slots by hash made again at the next offer.
        self.seen.stale = true;
        if !self.levels.is_empty() {
            self.levels.truncate(self.n);
        }
    }
}
impl Fresh {
    /// `settle`, its rows kept in the order they came: each was found new as it was offered (`Seen`, `Rel::holds`),
    /// or is found so here by its hash, so nothing is sorted to find the held ones and the repeats. The ones dropped
    /// leave their slots; the rest close up, in order. The order they lie in is recorded (`known`, `lying_order`),
    /// and the relation's orders take them as they lie (`Sorted`). False where the relation's set cannot answer
    /// whether it holds a row (a lattice's, or one `members` does not cover), or `RERAIL_SETTLE=sorted`.
    fn settle_as_came(&mut self, rel: &Rel) -> bool {
        let _reads_for = rerail_blocks::col::reads::tag(3);
        let checked = !self.unchecked && self.checked.is_none_or(|c| c == rel.liveness());
        if settle_sorted() || rel.lat.is_some() || (!checked && rel.members_n != rel.n) {
            return false;
        }
        let (k, settled) = (rel.k, self.settled);
        if settled == self.n {
            return true;
        }
        let Some(room) = self.room.clone() else { return false };
        let data = SlotRuns { slots: Slots { room: &room, spans: &self.spans }, k, runs: std::mem::take(&mut self.span_cols) };
        let live = self.live_from(settled);
        let mut drop = vec![false; live.len()];
        let mut row = vec![0i64; k];
        // Rows another writer wrote (`absorb`) may repeat these: each writer's `seen` was its own.
        if self.absorbed {
            let mut seen = Seen::default();
            seen.presize(self.end);
            let at = |q: u32| live.binary_search(&q).ok();
            for q in self.live_from(0) {
                let h = Seen::hash((0..k).map(|c| data.value(q, k, c)));
                if seen.find_or_add(h, q, |p| (0..k).all(|c| data.value(p, k, c) == data.value(q, k, c))).is_some()
                    && let Some(i) = at(q)
                {
                    drop[i] = true;
                }
            }
        }
        if !checked {
            for (d, &q) in drop.iter_mut().zip(&live) {
                if *d {
                    continue;
                }
                for (c, v) in row.iter_mut().enumerate() {
                    *v = data.value(q, k, c);
                }
                *d = rel.holds(&row, Seen::hash(row.iter().copied())) == Some(true);
            }
        }
        let src: Vec<u32> = (0..settled as u32).chain(live.iter().zip(&drop).filter(|(_, d)| !**d).map(|(&q, _)| q)).collect();
        let moved = src.iter().enumerate().any(|(i, &q)| i as u32 != q);
        if !self.untagged && self.tags.len() == self.end {
            if moved {
                let tags: Vector<u32> = src.iter().map(|&q| self.tags[q as usize]).collect();
                self.tags = tags;
            } else {
                self.tags.truncate(src.len());
            }
        } else {
            self.untagged = true;
        }
        if moved {
            let levels = (!self.levels.is_empty()).then_some(&mut self.levels);
            rows::permute(&src, |q| data.row(q, k), |q, row| {
                // SAFETY: its slots are this writer's, and it alone reads and writes them now.
                unsafe { data.put(q, row) }
            }, levels);
        }
        let n = src.len();
        let found = lying_order(&data, k, settled as u32, n as u32, &rel.idx[0].cols);
        {
            let mut m = SETTLE_ORDERS.lock().unwrap_or_else(|e| e.into_inner());
            let m = m.get_or_insert_with(Default::default);
            let first: Vec<usize> = rel.idx[0].cols.iter().copied().collect();
            let mut covered = 0;
            for (a, b, c) in &found {
                *m.entry((first.clone(), c.iter().copied().collect())).or_default() += u64::from(b - a);
                covered += b - a;
            }
            *m.entry((first, Vec::new())).or_default() += u64::from(n as u32 - settled as u32 - covered);
        }
        self.known.extend(found);
        self.span_cols = data.runs;
        SETTLED_AS_CAME.fetch_add((n - settled) as u64, std::sync::atomic::Ordering::Relaxed);
        if moved || n < self.end {
            self.seen.stale = true;
        }
        self.n = n;
        self.settled = n;
        self.end = n;
        self.holes.clear();
        if !self.levels.is_empty() {
            self.levels.truncate(n);
        }
        // Its rows lie as they came: a sorted settle after (`settle`) sorts them all.
        self.order = Vector::new();
        self.breaks.clear();
        self.led.clear();
        self.reopen();
        self.checked = None;
        self.unchecked = false;
        self.absorbed = false;
        true
    }
    /// The rows a morsel of the same walk settled (`settle`: sorted by the first order, distinct, none held), after
    /// this one's: one stretch in order, so the next `settle` merges it rather than sorting it. Its slots are taken
    /// as they lie, after these (no row moves): this one's last span's rest is a hole.
    fn absorb(&mut self, mut o: Fresh) {
        self.emitted += o.emitted;
        self.seen.stale = true;
        if o.n == 0 {
            return;
        }
        self.absorbed = true;
        self.untagged = true;
        debug_assert_eq!(o.settled, o.n, "a morsel's rows are settled");
        // The morsels of one walk settle in their relation's first order, which never changes (AD-015).
        if self.settled == 0 {
            self.order = o.order.clone();
        } else {
            assert!(o.order == self.order, "a morsel settled in {:?}, the rows it joins in {:?}: a relation's first order never changes (AD-015)", &o.order[..], &self.order[..]);
        }
        let base = self.spans.len() * rows::WAVE_SPAN as usize;
        // Its rows settled are in the first order (`settle`): a run known in it, merged with the others.
        if !(self.n == 0 && base == 0) {
            if self.breaks.last() != Some(&(base as u32)) {
                self.breaks.push(base as u32);
            }
            self.led.push((base as u32, usize::MAX));
        }
        match (&self.room, &o.room) {
            (Some(a), Some(b)) => assert!(Arc::ptr_eq(a, b), "a morsel's rows in another wave's room"),
            (None, _) => self.room = o.room.take(),
            _ => {}
        }
        if self.end < base {
            self.holes.push((self.end as u32, base as u32));
        }
        if !o.levels.is_empty() || !self.levels.is_empty() {
            self.levels.resize(base, 0);
            o.levels.resize(o.end, 0);
            self.levels.extend_from_slice(&o.levels);
        }
        self.holes.extend(o.holes.iter().map(|&(lo, hi)| (lo + base as u32, hi + base as u32)));
        // A first absorbed into none settled: its rows are the settled stretch.
        if self.n == 0 && base == 0 {
            self.settled = o.settled;
            self.known = std::mem::take(&mut o.known);
        }
        if self.settled == 0 {
            self.known.clear();
        }
        self.spans.append(&mut o.spans);
        self.span_cols.append(&mut o.span_cols);
        self.end = base + o.end;
        self.n += o.n;
        self.reopen();
    }
    /// The open run (`planning`), its rows offered from here on: opened again where it is (after a settle, or another
    /// writer's rows absorbed, ended the stretch it began).
    fn reopen(&mut self) {
        if self.planning {
            let m = self.run_led;
            if self.breaks.last() != Some(&(self.end as u32)) {
                self.breaks.push(self.end as u32);
            }
            match self.led.last_mut() {
                Some(l) if l.0 == self.end as u32 => l.1 = m,
                _ => self.led.push((self.end as u32, m)),
            }
        }
    }
}

/// A wave of at least this many rows has its settling, indexing and sketching profiled apart (spans cost a clock read).
const SPANNED_ROWS: usize = 1 << 16;

struct EdgeRule { head: usize, src: usize, key: Vector<usize>, ecols: Vector<usize>, pat: Vec<Pat>, out: Vec<Term>,
                  edges: HashMap<Vector<i64>, Vec<Vector<i64>>>, has_edge: bool, nslots: usize }
/// A probe's body: SQL over the `set_rel` vtabs, or a native join pipeline (`join.rs` spec).
/// `Unplanned`: a join probe whose plan is made when its delta first has rows (decision 0123 §9, `Line::Unplanned`).
enum Body { Sql(String), Join(Box<JoinRule>), Unplanned }
/// `whole`: a join probe's plan for the wave whose delta is its whole relation (the relation was empty before it), in
/// any literal order, reading that relation in full. `wkey`: its spec, the same for each probe of one rule: in a wave
/// the store does not change, so a whole plan run once derives what each of its rule's probes would (it is not run
/// again).
/// `budget`: the work (steps entered) the probe may still do before it is cut (decision 0206), set by the stratum's
/// driver; none, no limit.
/// `full`: its head reached the width cap under `RERAIL_WIDEST=cut` (decision 0462): it derives no more this run.
/// `whole_due`: a whole plan wanted, made when its delta first has rows from its relation's first (`wholes_due`):
/// the run returns for it (`done 4`) before the wave that would run it. Its delta first with rows past others (a
/// relation that started with rows of an earlier wave) wants none: the whole plan never runs then.
struct ProbeRule { head: usize, delta: usize, body: Body, whole: Option<JoinRule>, wkey: Option<Join>, budget: std::cell::Cell<Option<u64>>, full: std::cell::Cell<bool>, whole_due: std::cell::Cell<bool> }

pub struct Store { pub rels: Vec<Rel>, syms: Arc<Symbols>,
                   /// Its stratum's identity across runs (`replay::opened`), which the device names on each run it
                   /// encodes: `0` where strata are not identified.
                   pub stratum: u64 }
/// `seeded`: the seed joins have run (in the first wave). `write`: at the fixpoint, insert the new rows into the
/// relations' tables (else they stay native, in `DERIVED`, until `set_fixpoint_materialize`).
/// `requests`: relations whose new rows the caller answers (`pending`, `add`), each with the rows answered so far.
/// `produced`: relations only the caller adds to, which the fixpoint does not write.
/// `device`: the seed joins' device plans, by probe, when the spec asked for the device and it takes every one of them
/// (`device::compile`); `seed_specs`, their specs, to parse them again with the CPU's indexes when the device refuses
/// one at run time.
struct Component { store: Arc<RwLock<Store>>, edges: Vec<EdgeRule>, probes: Vec<ProbeRule>, gates: Vec<Gate>, seeded: bool, write: bool, done: bool,
                   requests: Vec<(usize, usize)>, produced: Vector<usize>, form: Option<Box<dyn forms::Form>>,
                   /// The relations no other stratum reads (`Line::Inner`): a form that runs the component whole keeps
                   /// their rows in its own scratch.
                   inner: Vector<usize>,
                   /// Request rows the caller held back (`defer`): asked again once the run is otherwise quiet. Until
                   /// then they are as rows not yet asked (they keep no gate shut).
                   deferred: Vec<(usize, Vec<Vector<i64>>)>,
                   /// The run paused quiet with rows held back: `pending` gives them again.
                   presenting: bool,
                   /// A closure whose launches wait in this thread's device wave (`lanes::wave`), with their tickets.
                   waiting: Option<(Box<dyn forms::Form>, Vector<u64>)>,
                   device: Option<Vec<(usize, JoinPlan)>>,
                   /// Device joins waiting in this thread's wave (`submit`): their ticket.
                   device_wait: Option<u64>,
                   seed_specs: Vec<(usize, Join)>,
                   /// A wave stopped at a probe that spent its budget (decision 0206): resumed by the next `run`.
                   cut: Option<Cut>,
                   /// The last cut, for the driver (`take_cut`).
                   last_cut: Option<CutReport>,
                   /// The rows of the cut probe's first trial to finish (O169): its probe, its sample, the rows it
                   /// made (flat, its head's width). Every finished trial over that sample made the same rows.
                   trial_rows: Option<(usize, Rows0, Vector<i64>)>,
                   /// The maintain mode's joins (decision 0364 stage 3), run once before the seeds.
                   maint: MaintMode }

/// The maintain mode of a non-recursive component (decision 0364 stage 3). Its relations start as their kept ones,
/// in place (`Start::Base`). Each removal join reads the versions of what changed below (a changed atom's rows gone
/// over the others' rows at the start) and gives candidates; a candidate that no rule derives over the relations now
/// (`rechecks`, its head bound) is killed in place. The add joins are the component's seeds (exact: a changed atom's
/// rows added, over the relations now), and `adds` those checked first. Candidates are a buffer of the run.
#[derive(Default)]
struct MaintMode {
    removes: Vec<(usize, JoinRule)>,
    /// Per removal line, its spec's first two items, as the profile names the line's span.
    remove_names: Vec<String>,
    adds: Vec<(usize, JoinRule)>,
    rechecks: Vec<(usize, JoinRule)>,
    /// A recursive component's (by levels, decision 0364 §2): per delta probe, the relation whose row drives it, its
    /// head, the probe's join without that atom (its slots bound), and that atom's arguments: the rows that read a
    /// row gone, found from the row; last, the probe it is made from (its index in `probes`), whose kept plan its
    /// work is reported under (`driver_step_counts`).
    drivers: Vec<(usize, usize, JoinRule, (Join, usize), usize)>,
    leveled: bool,
    /// A component the static check proved (`Line::Measured`): candidates in its measure's order, rechecked once
    /// each, with no levels.
    measured: Option<Measured>,
    done: bool,
    /// Candidates, those killed, and checked adds added: the run's report.
    counts: [u64; 3],
}

/// A proved component's measure (`Line::Measured`).
struct Measured {
    desc: bool,
    /// The relation of each node's key (`ast_depth`, `node_order`), read through its bound source in place: no SQL
    /// inside the waves (decision 0104).
    key: Option<String>,
    /// Whether the order is the measure's: else a candidate that stays is checked again when a row it may read goes.
    keyed: bool,
    cols: Vector<usize>,
    ranks: Vector<usize>,
}

impl Measured {
    /// Row `row` of relation `r`'s place in the order, as the heap pops it (least first): its key, then its rank.
    /// `None`: its node has no key now (a removal's candidate at a node the edit took out of the tree).
    fn key(&self, conn: Option<&Connection>, r: usize, row: &[i64]) -> Result<Option<(i64, u32)>> {
        let v = *row.get(self.cols[r]).ok_or_else(|| err(format!("measured: relation {r} has no column {}", self.cols[r])))?;
        let k = match &self.key {
            None => v,
            Some(rel) => {
                let conn = conn.ok_or_else(|| err("measured: a key read with no connection".to_owned()))?;
                let source = crate::code_rule_dsl::facts::vtab::bound_source(conn, rel).ok_or_else(|| err(format!("measured: no source bound to {rel}")))?;
                let cols = source.columns();
                let at = |c: &str| cols.iter().position(|x| x == c).ok_or_else(|| err(format!("measured: {rel} has no column {c}")));
                let (n, kc) = (at("n")?, at("k")?);
                let rows = match source.lookup(n, &[v]) {
                    Some(rows) => rows,
                    None => {
                        source.prepare_index(&[n]);
                        source.lookup(n, &[v]).ok_or_else(|| err(format!("measured: {rel} has no lookup by its node")))?
                    }
                };
                match rows.first() {
                    Some(&row) => source.value(row, kc),
                    None => return Ok(None),
                }
            }
        };
        Ok(Some((if self.desc { !k } else { k }, self.ranks[r] as u32)))
    }
}

impl MaintMode {
    /// Whether one of `head`'s rules derives `row` over the relations now.
    fn derives(&self, head: usize, row: &[i64], store: &Store, syms: &mut Interner, out: &mut Vector<i64>) -> Result<bool> {
        self.derives_by(head, row, store, syms, out, false)
    }

    /// `derives`, by `head`'s rules that read a relation of the component alone where `recursive`.
    fn derives_by(&self, head: usize, row: &[i64], store: &Store, syms: &mut Interner, out: &mut Vector<i64>, recursive: bool) -> Result<bool> {
        let reads_component = |j: &JoinRule| j.plan.steps.iter().any(|s| matches!(s, Step::Atom { src: Src::Full(_) | Src::FullMulti(..) | Src::Delta(_), .. }));
        'rules: for (_, j) in self.rechecks.iter().filter(|(h, j)| *h == head && (!recursive || reads_component(j))) {
            // The rule's head must be able to name the row: its constants equal the row's values, a slot repeated
            // the same value. Else it derives no such row (`v("CYC", i)` is not derived by `v("SEESE", i) :- …`).
            let mut preset: Vec<(usize, i64)> = Vec::with_capacity(j.out.len());
            for (t, &v) in j.out.iter().zip(row) {
                match t {
                    Term::Const(c) if *c != v => continue 'rules,
                    Term::Const(_) => {}
                    Term::Slot(s) => match preset.iter().find(|(x, _)| x == s) {
                        Some(&(_, w)) if w != v => continue 'rules,
                        Some(_) => {}
                        None => preset.push((*s, v)),
                    },
                    // A computed term is not bound by the candidate: the rows the rule derives are compared below.
                    Term::Cat(..) => {}
                }
            }
            out.clear();
            run_join_collect(j, store, syms, &preset, out)?;
            // The row itself, not only a row of its bound columns: a computed head term, or a slot a later step binds
            // again (an aggregate's value), makes rows the candidate must equal.
            if out.chunks_exact(row.len().max(1)).any(|got| got == row) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// A profile's view of `head`'s rechecks: per rule, its steps as source:keys (`F` full, `M` several keys, `D`
    /// delta, `I` input), `!` negated.
    fn recheck_shape(&self, head: Option<usize>) -> String {
        let Some(head) = head else { return String::new() };
        self.rechecks.iter().filter(|(h, _)| *h == head).map(|(_, j)| {
            j.steps.iter().filter_map(|s| match s {
                Step::Atom { src, neg, keys, .. } => Some(format!("{}{}{}:{}", if *neg { "!" } else { "" }, match src { Src::Full(_) => "F", Src::FullMulti(..) => "M", Src::Delta(_) => "D", Src::In(r, _) => if j.bound(r).view.is_some() { "V" } else { "I" } },
                    match src { Src::Full(r) | Src::FullMulti(r, _) | Src::Delta(r) => r.to_string(), Src::In(r, _) => j.bound(r).n.to_string() }, keys.len())),
                _ => None,
            }).collect::<Vec<_>>().join(" ")
        }).collect::<Vec<_>>().join(" | ")
    }

    /// The rows of `driver`'s head that read `row` of its relation (`drivers`): its atom's slots preset from the row,
    /// where the row matches the atom's constants and repeated slots.
    fn readers(driver: &(usize, usize, JoinRule, (Join, usize), usize), row: &[i64], store: &Store, syms: &mut Interner, out: &mut Vector<i64>) -> Result<()> {
        let (_, _, j, (join, at), _) = driver;
        let JoinItem::Atom { args, .. } = &join.items[*at] else { unreachable!("a driver's delta atom") };
        let mut preset: Vec<(usize, i64)> = Vec::with_capacity(args.len());
        for (a, &v) in args.iter().zip(row) {
            match a {
                Arg::Tok(Tok::Slot(s)) => match preset.iter().find(|(x, _)| *x == *s as usize) {
                    Some(&(_, w)) if w != v => return Ok(()),
                    Some(_) => {}
                    None => preset.push((*s as usize, v)),
                },
                Arg::Tok(Tok::Int(i)) if *i != v => return Ok(()),
                Arg::Tok(Tok::Sym(x)) if syms.id(x) != v => return Ok(()),
                _ => {}
            }
        }
        out.clear();
        run_join_collect(j, store, syms, &preset, out)?;
        Ok(())
    }

    /// A recursive component by levels (decision 0364 §2): candidates in level order, lowest first. One stays when a
    /// rule derives it from rows of its component present and below its level (`Rel::cap`); else it goes for now,
    /// and the rows that read it are candidates at their own levels. Then each row gone that a rule derives now is
    /// added again (a new row, above every kept level: a rewrite is a kill and an add), with the checked adds, as the
    /// first wave's delta: the waves carry them on.
    ///
    /// A component the static check proved (`measured`, decision 0364 §5) keeps no levels: its candidates go in its
    /// measure's order, and a row's derivations read only rows before it there, all decided. So each is rechecked
    /// once, over the relations as they are (no `cap`), and a row gone is never derived again. Where the run cannot
    /// read the measure's key (`!keyed`), a candidate that stays is checked again when a row it may read goes: a
    /// kill is sound whatever the order (rows only go, so a row no rule derives now none derives at the end), and
    /// with no cycle every stay is checked against rows that stay. A candidate whose node has no key now (`loose`: the
    /// edit took the node out of the tree) is treated so alone: it goes first, and when it stays it is checked again
    /// as a row it may read goes; a loose row that goes queues its readers again, decided or not.
    fn run_leveled(&mut self, store: &mut Store, syms: &mut Interner, conn: Option<&Connection>) -> Result<()> {
        use std::cmp::Reverse;
        type Heap = std::collections::BinaryHeap<Reverse<(i64, u32, usize, u32)>>;
        let mut out = rerail_blocks::vector::Vector::new();
        let mut heap: Heap = Default::default();
        let mut seen: rustc_hash::FxHashSet<(usize, u32)> = Default::default();
        let measured = self.measured.take();
        let what = if measured.is_some() { "measure" } else { "levels" };
        // `seen`: the rows queued once, ever; unkeyed, the rows queued now (a decided row may be queued again).
        let again = measured.as_ref().is_some_and(|m| !m.keyed);
        let mut loose: rustc_hash::FxHashSet<(usize, u32)> = Default::default();
        let push = |heap: &mut Heap, store: &Store, r: usize, rows: &[i64], seen: &mut rustc_hash::FxHashSet<(usize, u32)>, counts: &mut [u64; 3], loose: &mut rustc_hash::FxHashSet<(usize, u32)>, force: bool| -> Result<()> {
            let rel = &store.rels[r];
            for row in rows.chunks_exact(rel.k.max(1)) {
                if let Some(id) = rel.find(row, |id| is_dead(&rel.dead, id)) && (seen.insert((r, id)) || force) {
                    counts[0] += 1;
                    let (k, rank) = match &measured {
                        Some(m) => match m.key(conn, r, row)? {
                            Some(key) => key,
                            None => {
                                loose.insert((r, id));
                                (i64::MIN, 0)
                            }
                        },
                        None => (i64::from(rel.level.get(id as usize).copied().unwrap_or(0)), 0),
                    };
                    heap.push(Reverse((k, rank, r, id)));
                }
            }
            Ok(())
        };
        for (head, j) in &self.removes {
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("mode: a removal join ({what})"));
            let mut rows = Vector::new();
            run_join_collect(j, store, syms, &[], &mut rows)?;
            push(&mut heap, store, *head, &rows, &mut seen, &mut self.counts, &mut loose, false)?;
        }
        let mut gone: Vec<(usize, Vector<i64>)> = Vec::new();
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("mode: candidates by {what} ({} first)", heap.len()));
        while let Some(Reverse((l, _, r, id))) = heap.pop() {
            let is_loose = loose.contains(&(r, id));
            if again || is_loose {
                seen.remove(&(r, id));
            }
            let row: Vector<i64> = store.rels[r].row(id as usize).iter().copied().collect::<rerail_blocks::vector::Vector<_>>();
            let stays = if measured.is_some() {
                self.derives(r, &row, store, syms, &mut out)
            } else {
                for rel in &mut store.rels {
                    rel.cap = l as u32;
                }
                let stays = self.derives(r, &row, store, syms, &mut out);
                for rel in &mut store.rels {
                    rel.cap = u32::MAX;
                }
                stays
            };
            if stays? {
                continue;
            }
            let rel = &mut store.rels[r];
            if rel.kill_row(id) {
                self.counts[1] += 1;
            }
            for d in self.drivers.iter().filter(|d| d.0 == r) {
                Self::readers(d, &row, store, syms, &mut out)?;
                let rows = std::mem::take(&mut out);
                push(&mut heap, store, d.1, &rows, &mut seen, &mut self.counts, &mut loose, is_loose)?;
                out = rows;
            }
            if measured.is_none() {
                gone.push((r, row));
            }
        }
        drop(_s);
        // Added again where a rule derives it now, and the checked adds; then the first wave's delta.
        let before: Vector<usize> = store.rels.iter().map(|r| r.n).collect();
        let mut again: Vec<(usize, Vector<i64>)> = Vec::new();
        let _s = crate::code_rule_dsl::logic::profile::span(|| format!("mode: the rows gone derived again? ({}) {}", gone.len(), self.recheck_shape(gone.first().map(|g| g.0))));
        // A rule that reads no relation of the component read only lower strata, final, when the row went: capped or
        // not, it derived the row no more then than now. Only the rules that read the component can derive it again.
        for (r, row) in gone {
            if self.derives_by(r, &row, store, syms, &mut out, true)? {
                again.push((r, row));
            }
        }
        drop(_s);
        for (head, j) in &self.adds {
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("mode: a checked add ({what})"));
            let mut rows = rerail_blocks::vector::Vector::new();
            run_join_collect(j, store, syms, &[], &mut rows)?;
            let k = store.rels[*head].k;
            for row in rows.chunks_exact(k.max(1)) {
                let rel = &store.rels[*head];
                if rel.find(row, |id| rel.dead(id)).is_none() && self.derives(*head, row, store, syms, &mut out)? {
                    again.push((*head, row.iter().copied().collect::<rerail_blocks::vector::Vector<_>>()));
                }
            }
        }
        for (r, row) in again {
            if store.rels[r].push(&row) {
                self.counts[2] += 1;
            }
        }
        for (r, rel) in store.rels.iter_mut().enumerate() {
            if rel.n > before[r] {
                rel.set_delta(before[r], rel.n);
            }
        }
        Ok(())
    }

    /// The removals, then the checked adds (decision 0364 stage 3). A non-recursive component's rules read no
    /// relation of it, so a recheck reads only lower strata, whose rows are final: candidates are decided in any order.
    fn run(&mut self, store: &mut Store, syms: &mut Interner, conn: Option<&Connection>) -> Result<()> {
        if self.done {
            return Ok(());
        }
        self.done = true;
        {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "mode: the kept rows indexed".into());
            for rel in &mut store.rels {
                rel.index_kept();
            }
        }
        if self.leveled {
            return self.run_leveled(store, syms, conn);
        }
        let mut out = rerail_blocks::vector::Vector::new();
        let mut kills: Vec<(usize, u32)> = Vec::new();
        let mut seen: rustc_hash::FxHashSet<(usize, u32)> = Default::default();
        for (i, (head, j)) in self.removes.iter().enumerate() {
            let mut rows = rerail_blocks::vector::Vector::new();
            {
                let _s = crate::code_rule_dsl::logic::profile::span(|| format!("mode: a removal join: {}", self.remove_names.get(i).map_or("", String::as_str)));
                run_join_collect(j, store, syms, &[], &mut rows)?;
            }
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("mode: rechecks ({} candidate rows)", rows.len() / store.rels[*head].k.max(1)));
            let k = store.rels[*head].k;
            // A derived relation has a column at least (`simplify::unit_columns`).
            for row in rows.chunks_exact(k.max(1)) {
                let rel = &store.rels[*head];
                let Some(id) = rel.find(row, |id| rel.dead(id)) else { continue };
                if !seen.insert((*head, id)) {
                    continue;
                }
                self.counts[0] += 1;
                if !self.derives(*head, row, store, syms, &mut out)? {
                    kills.push((*head, id));
                }
            }
        }
        for &(head, id) in &kills {
            let rel = &mut store.rels[head];
            if rel.kill_row(id) {
                self.counts[1] += 1;
            }
        }
        let mut added: Vec<(usize, Vector<i64>)> = Vec::new();
        for (head, j) in &self.adds {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "mode: a checked add".into());
            let mut rows = rerail_blocks::vector::Vector::new();
            run_join_collect(j, store, syms, &[], &mut rows)?;
            let k = store.rels[*head].k;
            for row in rows.chunks_exact(k.max(1)) {
                let rel = &store.rels[*head];
                if rel.find(row, |id| rel.dead(id)).is_none() && self.derives(*head, row, store, syms, &mut out)? {
                    added.push((*head, row.iter().copied().collect::<rerail_blocks::vector::Vector<_>>()));
                }
            }
        }
        for (head, row) in added {
            if store.rels[head].push(&row) {
                self.counts[2] += 1;
            }
        }
        Ok(())
    }
}

/// A relation's change since a relation it started as (`InRel::delta_ids_since`): the ids of its rows added, and of
/// those gone, or the rows gone that a compaction recorded (no row of it holds them). Rows are read where they lie.
pub struct DeltaIds<'a> {
    rel: &'a InRel,
    gone: Gone<'a>,
    added: Vector<u32>,
}

enum Gone<'a> {
    Ids(Vector<u32>),
    Rows(&'a [i64]),
}

impl DeltaIds<'_> {
    /// Its rows gone and added, counted.
    pub fn counts(&self) -> (usize, usize) {
        let gone = match &self.gone { Gone::Ids(ids) => ids.len(), Gone::Rows(rows) => rows.len() / self.rel.k.max(1) };
        (gone, self.added.len())
    }
    /// Each row gone (`sign` −1) or added (+1), read where it lies.
    pub fn each(&self, sign: i64, f: &mut dyn FnMut(&[i64])) {
        let k = self.rel.k.max(1);
        if sign > 0 {
            self.added.iter().for_each(|&id| f(&self.rel.row(id as usize)));
            return;
        }
        match &self.gone {
            Gone::Ids(ids) => ids.iter().for_each(|&id| f(&self.rel.row(id as usize))),
            Gone::Rows(rows) => rows.chunks_exact(k).for_each(f),
        }
    }
}

/// A wave stopped at probe `next` (decision 0206): its rows so far, and the rows of its first step's atom it has
/// left (`None`: all of them). The next `run` goes on with the probe's body as it is then (the replacement the
/// driver planned), reading only those rows of that atom (`restricted`).
/// `whole`: the probe ran its whole plan (O168), which goes on there.
struct Cut { fresh: Vec<Fresh>, next: usize, left: Option<Rows0>, step: Option<usize>, on_device: bool, whole: bool }

/// Where a step's rows are, so that rows left by one order are read as the same rows by another: an input's rows, or
/// a component relation's (its delta's ids are the relation's).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RowsOf { In(usize), Delta(usize), Comp(usize) }
impl RowsOf {
    fn of(p: &Section<steps::Plan>, src: &Src) -> RowsOf {
        match src {
            Src::In(r, _) => RowsOf::In(Arc::as_ptr(p.bound(r)) as usize),
            Src::Delta(r) => RowsOf::Delta(*r),
            Src::Full(r) | Src::FullMulti(r, _) => RowsOf::Comp(*r),
        }
    }
}

/// The step of `j` that reads the rows a cut left (`of`): the step the driver named (`cut_step`: its replacement
/// leads with the atom the old order led with) where it reads them, else the one positive atom that reads them (a
/// delta probe's delta). None where that is not known (two atoms read them, a self-join): the step then reads all its
/// rows, as many twice as the cut order had finished; they make the same rows.
fn restricted(j: &JoinRule, of: RowsOf, named: Option<usize>) -> Option<usize> {
    let reads = |s: &Step| matches!(s, Step::Atom { src, neg: false, .. } if RowsOf::of(j, src) == of);
    if let Some(i) = named && j.steps.get(i).is_some_and(reads) {
        return Some(i);
    }
    let mut at = j.steps.iter().enumerate().filter(|(_, s)| reads(s)).map(|(i, _)| i);
    match (at.next(), at.next()) {
        (Some(i), None) => Some(i),
        _ => None,
    }
}

/// An atom's rows still to read: a bitset over `lo..`.
#[derive(Clone)]
/// `order`: the rows in the order a cut walk was to read them (`Rows0::left`), which a walk going on from the cut
/// reads them in where its scan's key orders them so (`scan_order`). `by`: the columns that order is on, where the cut
/// walk put its scan in its next probe's key order (`scan_by`).
struct Rows0 { of: RowsOf, lo: u32, bits: Vector<u64>, n: u64, order: Option<Vector<u32>>, by: Option<Vector<usize>> }
impl Rows0 {
    /// A cut walk's rows left, in the order it was to read them, that order on `by` where known.
    fn left(of: RowsOf, ids: &[u32], by: Option<Vector<usize>>) -> Rows0 {
        if by.is_none() && crate::code_rule_dsl::prof::on() && !ids.is_sorted() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("cut: rows left in no recorded order, {}", WHY_UNPLANNED.with(std::cell::Cell::get)), ids.len());
        }
        Rows0 { order: Some(ids.iter().copied().collect::<rerail_blocks::vector::Vector<_>>()), by, ..Rows0::of(of, ids) }
    }
    #[inline]
    fn has(&self, id: u32) -> bool {
        let at = id.wrapping_sub(self.lo) as usize;
        self.bits.get(at / 64).is_some_and(|w| w >> (at % 64) & 1 == 1)
    }
    fn of(of: RowsOf, ids: &[u32]) -> Rows0 {
        let lo = ids.iter().copied().min().unwrap_or(0);
        let hi = ids.iter().copied().max().map_or(lo, |h| h + 1);
        let mut bits = rerail_blocks::vector![0u64; (hi - lo) as usize / 64 + 1];
        let mut n = 0;
        for &id in ids {
            let at = (id - lo) as usize;
            if bits[at / 64] >> (at % 64) & 1 == 0 { n += 1; }
            bits[at / 64] |= 1 << (at % 64);
        }
        Rows0 { of, lo, bits, n, order: None, by: None }
    }
}

/// What a cut probe did (decision 0206): its probe, the work it did in this run, the rows of its first step's atom
/// it finished and those it left. `led`: that step read an atom's rows, so the rows finished are known; else none
/// are, and all are left (its partial rows are kept: they are a set's).
#[derive(Clone, Debug, PartialEq)]
pub struct CutReport { pub probe: usize, pub work: u64, pub done: u64, pub left: u64, pub led: bool, pub whole: bool }


/// Decision 0206's counts: cuts, then waves gone on over the rows left only, and over all rows; then trials run.
pub fn cut_counts() -> [u64; 4] {
    run_counts().cuts.each_ref().map(|c| c.load(std::sync::atomic::Ordering::Relaxed))
}

/// The limit a join's walk runs under (`run_join_in_each`): set by `run` for the probe it is about to run. `only`:
/// the rows a step (by index) may read.
struct Limit { budget: u64, only: Option<(usize, Rows0)> }
/// What a limited walk did: its work, and at a cut the first step's rows left (`None`: not cut; `Some(None)`: cut,
/// with every row left).
struct Spent { work: u64, left: Option<Option<Rows0>>, done: u64, led: bool }
/// A walk's limit, handed to it (`run_join_in_each` takes it, so no walk nested in it sees it), and what the walk
/// did under it, handed back.
struct Limited { limit: Option<Limit>, spent: Option<Spent> }

impl Limited {
    /// Decision 0206: probe `p`'s limit for a run of its join `j`: its budget, and where the run goes on from a cut,
    /// the rows the cut left (`left`, with the step it named), read at the step of `j` that reads them now
    /// (`restricted`). `None` where neither holds.
    fn of(p: &ProbeRule, j: &JoinRule, left: Option<(Option<usize>, Rows0)>) -> Option<Limited> {
        let only = left.and_then(|(named, l)| match restricted(j, l.of, named) {
            Some(i) => { run_counts().cuts[1].fetch_add(1, std::sync::atomic::Ordering::Relaxed); Some((i, l)) }
            // At a step no longer known: the run reads all its rows.
            None => { run_counts().cuts[2].fetch_add(1, std::sync::atomic::Ordering::Relaxed); None }
        });
        let budget = p.budget.get();
        (budget.is_some() || only.is_some()).then(|| Limited { limit: Some(Limit { budget: budget.unwrap_or(u64::MAX), only }), spent: None })
    }

    /// After probe `pi`'s run under `limited` (`of`): its budget less the work it spent, and where it spent it all,
    /// its cut: the rows of its first step it left, and the cut's report (`left` is filled in by the caller).
    fn cut(limited: Option<Limited>, p: &ProbeRule, pi: usize, whole: bool) -> Option<(Option<Rows0>, CutReport)> {
        let b = p.budget.get()?;
        let spent = limited?.spent?;
        p.budget.set(Some(b.saturating_sub(spent.work)));
        let left = spent.left?;
        p.budget.set(None);
        run_counts().cuts[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some((left, CutReport { probe: pi, work: spent.work, done: spent.done, left: 0, led: spent.led, whole }))
    }
}

/// A gated negation's `done` relation, fed from `src` (its demand) once `quiet` is: `passed` src rows so far.
struct Gate { done: usize, src: Option<usize>, quiet: Vector<usize>, after: Vector<usize>, passed: usize }

/// The connection a component or a derived relation belongs to (its handle): two runs in one process (two corpora,
/// or tests in parallel) name their components and relations alike, and must not see each other's.
///
/// A handle is an address, and a closed connection's address is given to the next one opened: what a connection
/// left here is dropped when it closes (`sqlite3_set_clientdata`'s destructor runs in `sqlite3_close`), so a new
/// connection at the same address starts with none of it. Without this a second run over the same store read the
/// first run's fixpoint as its own (a cone's loaded documents counted as the workspace's).
pub fn scope(conn: &Connection) -> usize {
    crate::code_rule_dsl::facts::vtab::connection_scope(conn)
}

/// What the evaluator keeps for a connection is dropped when the connection closes (`forget_scope`, through
/// `vtab::install_forget`), in every binary that runs it: installed here, before the first state is kept, as well as
/// at the engine's load (`code_rule_dsl`'s installs). Without it the logic crate's own tests, which never load the
/// engine, kept a closed connection's relations for the next connection at its address (a join over a test's
/// `events` read the rows of another test's `events`).
pub(crate) fn forgotten_on_close() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| crate::code_rule_dsl::facts::vtab::install_forget(crate::code_rule_dsl::facts::vtab::Forget { scope: forget_scope, engine: forget_engine }));
}

/// Drops what the connection at `at` left: its components and derived relations (`scope`).
pub fn forget_scope(_at: usize, data: &crate::code_rule_dsl::facts::vtab::ConnData) {
    // Its symbols, path, loaded inputs and what its runs left in SQL (`plan::Left`) go with the connection's own
    // values (`OnConn`).
    forget_engine(data);
}

/// Drops the engine's relations and components a run left on the connection at `at` (when it closes, or when the
/// next run reuses it, `vtab::reuse`). They are freed on a thread of their own: no run's work.
pub fn forget_engine(data: &crate::code_rule_dsl::facts::vtab::ConnData) {
    let Some(on) = data.get_if_any::<OnConn>() else { return };
    let gone: (Vec<Arc<Mutex<Component>>>, Vec<Arc<InRel>>) =
        (std::mem::take(&mut *on.components.lock()).into_values().collect(), std::mem::take(&mut *on.derived.lock()).into_values().collect());
    on.adopted.lock().clear();
    on.given.lock().clear();
    if !gone.0.is_empty() || !gone.1.is_empty() {
        rerail_accel::exec::drop_beside(gone);
    }
}
fn component(conn: impl Scoped, name: &str) -> Result<Arc<Mutex<Component>>> {
    component_in(&on(conn), name)
}
fn component_in(on: &OnConn, name: &str) -> Result<Arc<Mutex<Component>>> {
    on.components.lock().get(name).cloned().ok_or_else(|| err(format!("no set fixpoint named {name:?}")))
}

fn unhex(s: &str) -> Result<String> { spec::unhex(s).map_err(err) }

fn read_value(v: ValueRef<'_>, ty: u8, syms: &mut Interner) -> Result<i64> {
    match (v, ty) {
        (ValueRef::Integer(i), b'i') => Ok(i),
        (ValueRef::Text(t), b's') => Ok(syms.id(std::str::from_utf8(t).map_err(|e| err(e.to_string()))?)),
        (ValueRef::Integer(i), b's') => { let _ = syms; Ok(i) }
        (other, _) => Err(err(format!("unexpected value {other:?} for a column of type {}", ty as char))),
    }
}

use crate::code_rule_dsl::logic::profile::{Unit, work as charge};

fn read_rows(conn: impl Scoped, table: &str, types: &[u8], syms: &mut Interner) -> Result<Vec<Vector<i64>>> {
    let conn = conn.db();
    let cols: Vec<String> = (0..types.len()).map(|i| format!("c{i}")).collect();
    read_sql(conn, &format!("SELECT {} FROM {}", cols.join(", "), crate::code_rule_dsl::logic::sql::table(table)), types, syms).map_err(|e| err(format!("{table}: {e}")))
}

fn read_sql(conn: impl Scoped, sql: &str, types: &[u8], syms: &mut Interner) -> Result<Vec<Vector<i64>>> {
    let conn = conn.db();
    let table = sql;
    let mut st = conn.sql()?.prepare(sql)?;
    let mut rows = st.query([])?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let mut row = Vector::with_capacity(types.len());
        for (i, &t) in types.iter().enumerate() { row.push(read_value(r.get_ref(i)?, t, syms).map_err(|e| err(format!("{table}: {e}")))?); }
        out.push(row);
    }
    drop(rows);
    // The roofline's work: the statement's VM steps, and each row entered in a component relation or edge map.
    charge(Unit::VmStep, st.get_status(rusqlite::StatementStatus::VmStep) as u64);
    charge(Unit::IndexEntry, out.len() as u64);
    Ok(out)
}


/// Whether an environment setting is on, read once per process (these are asked per index and per join).
macro_rules! env_set {
    ($name:literal) => {{
        rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os($name).is_some())
    }};
}

/// Opens a component from its spec's text (the SQL function's form, `set_fixpoint_open`).
pub fn open(conn: &Connection, spec: &str) -> Result<String> {
    open_spec(conn, &ComponentSpec::parse(spec).map_err(err)?.encode())
}

/// Opens a component from its spec's section (decision 0628 §4): the planner's, in process, or one read from text.
pub fn open_spec(conn: impl Scoped, section: &Spec) -> Result<String> {
    // The component lives through its run: its relations, their indexes and the views of its inputs are made in the
    // thread's long-lived room (decision 0342 amended 2026-11-24), each growing where it was made. On the thread's
    // stack they held every region taken after them while the component ran.
    rerail_blocks::maps::long(|| open_spec_within(conn, section))
}

fn open_spec_within(conn: impl Scoped, section: &Spec) -> Result<String> {
    let conn = conn.db();
    let (name, comp) = build_component(conn, section)?;
    on(conn).components.lock().insert(name.clone(), Arc::new(Mutex::new(comp)));
    Ok(name)
}

/// A component's instance: its relations, joins and forms made from its spec, not registered.
fn build_component(conn: impl Scoped, section: &Spec) -> Result<(String, Component)> {
    let conn = conn.db();
    let spec = section.get();
    // A line's join: the section it names.
    let bound = |h: &rerail_section::Handle<rerail_section::Section<JoinSpec>>| -> Join { rerail_section::Bound(section.bound(h).clone()) };
    let symbols = symbols(conn)?;
    let mut syms = Interner::for_loading(&symbols);
    let (mut rels, mut edges, mut probes, mut gates) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let name = spec.name.to_string();
    let mut write = true;
    let (mut requests, mut produced) = (Vec::new(), Vector::new());
    let mut maint = MaintMode::default();
    let joins = |j: &ArchivedJoinSpec, syms: &mut Interner| -> Result<JoinRule> {
        let _j = crate::code_rule_dsl::logic::profile::span(|| "open: joins".into());
        join_rule(conn, j, syms)
    };
    // `device`: the placement put the stratum on the device (decision 0095 §7); its seeds are parsed without the
    // CPU's indexes, and compiled for the device below.
    let mut device_wanted = false;
    // The delta joins' specs, by probe, for the device's plans of a recursive component (their rules' keys).
    let mut delta_specs: Vec<(usize, String)> = Vec::new();
    let mut leveled = false;
    // The relations whose statistics are kept as their rows come (`Line::Stats`).
    let mut counted: Vector<usize> = rerail_blocks::vector::Vector::new();
    // The relations declared sorted (`Line::Sorted`, decision 0456 K7).
    let ordered: Vector<usize> = spec.lines.iter().find_map(|l| if let Line::Sorted(r) = l { Some(r.iter().map(|&x| x as usize).collect()) } else { None }).unwrap_or_default();
    let mut cyclic: Vector<usize> = rerail_blocks::vector::Vector::new();
    let mut kept_old = false;
    // The own relations' columns of symbols held as atoms (`Line::Atoms`): read as texts by the device's stages.
    let mut atom_cols: Vec<(usize, usize)> = Vec::new();
    let mut seed_specs: Vec<(usize, Join)> = Vec::new();
    // Each relation's kept rows (`Start::Base`), by index: under `wave0_changes` they are no wave's delta.
    let mut kept_n: Vector<usize> = rerail_blocks::vector::Vector::new();
    // The relations whose rows outlive the run: their own blocks (`Life::Kept`).
    let kept_rows: Vector<usize> = spec.lines.iter().find_map(|l| if let Line::KeptRows(r) = l { Some(r.iter().map(|&x| x as usize).collect()) } else { None }).unwrap_or_default();
    let inner: Vector<usize> = spec.lines.iter().find_map(|l| if let Line::Inner(r) = l { Some(r.iter().map(|&x| x as usize).collect()) } else { None }).unwrap_or_default();
    let us = |xs: &[u64]| -> Vector<usize> { xs.iter().map(|&x| x as usize).collect() };
    for line in spec.lines.iter() {
        match line {
            Line::Rel { name: table, types, start } => {
                // Stored in its columns in turn: a loaded relation's rows are written so by their loader (`load`); one
                // holding no row at open takes the plan's order before any row lands (`want_planning`, `plan_orders`).
                let mut rel = Rel::new(table, types.as_bytes(), &(0..types.len()).collect::<Vec<_>>());
                if kept_rows.contains(&rels.len()) {
                    rel.data = Rows::living(rel.k, rows::Life::Kept);
                }
                // `Empty`: the table was made this run and nothing wrote it (no statement). `From`: its rows are a
                // query's (an input's, read where it is).
                // `Base`: the relation starts as a kept native relation less another's rows (the survivors of a
                // maintained stratum, `h__old` less `h__del`), dead in place; else, made from those rows. `seeded`:
                // rows a SQL seed or the program's facts wrote to the table, added to it.
                let what: &'static str = match start { Start::Base { .. } => "open: survivors", Start::From(_) => "open: rows from SQL", Start::Rows => "open: rows from its table", Start::Empty => "open: empty" };
                let _rows = crate::code_rule_dsl::logic::profile::span(move || what.into());
                match start {
                    Start::Base { old, gone, seeded } => {
                        let (o, g) = { let on = on(conn); let d = on.derived.lock(); (d.get(old.as_str()).cloned(), if gone == "-" { None } else { d.get(gone.as_str()).cloned() }) };
                        // `-`: no rows gone (a copy of the kept relation, its levels with it).
                        let o = o.ok_or_else(|| err(format!("rel: no native relation {old}")))?;
                        // The rows gone, from the stratum that made them: a native relation, or a table where a SQL
                        // stratum wrote them (an overdelete reading an input's delta); they are the delta's size.
                        let g = match g {
                            Some(g) => Some(g),
                            None if gone == "-" => None,
                            None => {
                                Some(InRel::flat(&read_rows(conn, gone, types.as_bytes(), &mut syms)?, types.as_bytes().to_vec()))
                            }
                        };
                        match Rel::based(table, types.as_bytes(), &o, g.as_deref()) {
                            Some(b) => rel = b,
                            None => rel = Rel::compacted(table, types.as_bytes(), &o, g.as_deref()),
                        }
                        kept_n.resize(rels.len(), 0);
                        kept_n.push(rel.n);
                        if *seeded {
                            let rows = read_rows(conn, &rel.table, &rel.types.clone(), &mut syms)?;
                            rel.load(rows);
                        }
                    }
                    Start::From(sql) => {
                        let rows = match bound_rows(conn, sql, rel.types.as_slice(), &mut syms)? { Some(rows) => rows, None => read_sql(conn, sql, &rel.types.clone(), &mut syms)? };
                        rel.reserve(rows.len());
                        rel.load(rows);
                    }
                    Start::Rows => {
                        let rows = read_rows(conn, &rel.table, &rel.types.clone(), &mut syms)?;
                        rel.reserve(rows.len());
                        rel.load(rows);
                    }
                    Start::Empty => {}
                }
                // A relation started from a kept one has none of its rows in its table (made this run).
                rel.stored = if matches!(start, Start::Base { .. }) { 0 } else { rel.n };
                rels.push(rel);
            }
            Line::Probe { head, delta, sql } => probes.push(ProbeRule { head: *head as usize, delta: *delta as usize, body: Body::Sql(sql.to_string()), whole: None, wkey: None, budget: Default::default(), full: Default::default(), whole_due: Default::default() }),
            Line::Unplanned { head, delta } => probes.push(ProbeRule { head: *head as usize, delta: *delta as usize, body: Body::Unplanned, whole: None, wkey: None, budget: Default::default(), full: Default::default(), whole_due: Default::default() }),
            Line::Device => device_wanted = solver().is_some(),
            Line::Leveled(rels) => { leveled = true; cyclic.extend(rels.iter().map(|&r| r as usize)); }
            Line::Measured { desc, key, keyed, cols, ranks } => maint.measured = Some(Measured { desc: *desc, key: key.as_ref().map(|k| k.to_string()), keyed: *keyed, cols: us(cols), ranks: us(ranks) }),
            Line::KeptOld => kept_old = true,
            Line::KeptRows(_) | Line::Inner(_) | Line::Sorted(_) => {}
            Line::Lattice { rel, keys, name, widen } => {
                let lattice = super::lattice(name).map_err(|e| err(format!("lattice {name}: {e}")))?;
                rels.get_mut(*rel as usize).ok_or_else(|| err(format!("lattice: no relation {rel}")))?.set_lattice(name, *keys as usize, lattice, widen.get())?;
            }
            Line::Key { rel, cols } => rels.get_mut(*rel as usize).ok_or_else(|| err(format!("key: no relation {rel}")))?.set_key(us(cols))?,
            Line::Atoms { rel, cols } => atom_cols.extend(cols.iter().map(|&c| (*rel as usize, c as usize))),
            Line::Seed { head, join, est } => {
                let join = bound(join);
                let mut j = { let _j = crate::code_rule_dsl::logic::profile::span(|| "open: joins".into()); join_rule_with(conn, &join, &mut syms, !device_wanted)? };
                j.est = est.0.iter().copied().collect();
                if device_wanted { seed_specs.push((probes.len(), join)); }
                probes.push(ProbeRule { head: *head as usize, delta: SEED, body: Body::Join(Box::new(j)), whole: None, wkey: None, budget: Default::default(), full: Default::default(), whole_due: Default::default() });
            }
            Line::Remove { head, join } => {
                let join = bound(join);
                if crate::code_rule_dsl::logic::profile::on() {
                    let d: Vec<String> = join.items.iter().take(2).map(|i| format!("{i:?}")).collect();
                    maint.remove_names.push(d.join(" , ").chars().take(200).collect());
                }
                maint.removes.push((*head as usize, joins(&join, &mut syms)?))
            }
            Line::AddChecked { head, join } => maint.adds.push((*head as usize, joins(&bound(join), &mut syms)?)),
            Line::Recheck { head, join } => {
                let join = bound(join);
                // Its head's slots are bound by the candidate before its first step.
                let pre: Vector<usize> = join.items.last().and_then(|i| match i { JoinItem::Head(t) => Some(t), _ => None }).into_iter().flatten()
                    .filter_map(|t| match t { spec::ArchivedHeadTok::Tok(Tok::Slot(s)) => Some(*s as usize), _ => None }).collect();
                let _j = crate::code_rule_dsl::logic::profile::span(|| "open: joins".into());
                maint.rechecks.push((*head as usize, join_rule_bound(conn, &join, &mut syms, true, &pre, None)?));
            }
            Line::NoWrite => write = false,
            Line::Request(r) => requests.push((*r as usize, 0)),
            Line::Produced(r) => produced.push(*r as usize),
            Line::Stats(r) => counted.push(*r as usize),
            Line::Gate { done, src, quiet, after } => gates.push(Gate { done: *done as usize, src: src.get().map(|s| s as usize), quiet: us(quiet), after: us(after), passed: 0 }),
            Line::Join { head, delta, join, whole, est } => {
                let (join, whole) = (bound(join), whole.as_ref().map(bound));
                let w = match &whole { Some(w) => Some(joins(w, &mut syms)?), None => None };
                if device_wanted { delta_specs.push((probes.len(), join.to_text())); }
                let mut j = joins(&join, &mut syms)?;
                j.est = est.0.iter().copied().collect();
                probes.push(ProbeRule { head: *head as usize, delta: *delta as usize, body: Body::Join(Box::new(j)), whole: w, wkey: whole, budget: Default::default(), full: Default::default(), whole_due: Default::default() });
            }
            Line::Edge(e) => {
                let mut pat = Vec::new();
                for t in e.pat.iter() {
                    pat.push(match t { Tok::Wild => Pat::Any, Tok::Int(i) => Pat::Int(*i), Tok::Sym(x) => Pat::Sym(syms.id(x)), Tok::Slot(s) => Pat::Slot(*s as usize) });
                }
                let mut out = Vec::new();
                for t in e.out.iter() {
                    out.push(match t {
                        spec::ArchivedHeadTok::Tok(Tok::Int(i)) => Term::Const(*i),
                        spec::ArchivedHeadTok::Tok(Tok::Sym(x)) => Term::Const(syms.id(x)),
                        spec::ArchivedHeadTok::Tok(Tok::Slot(s)) => Term::Slot(*s as usize),
                        spec::ArchivedHeadTok::Tok(Tok::Wild) => return Err(err("bad slot _")),
                        spec::ArchivedHeadTok::Cat(a, b) => Term::Cat(*a as usize, *b as usize),
                    });
                }
                let (key, ecols) = (us(&e.key), us(&e.ecols));
                let nslots = key.iter().chain(&ecols).copied().chain(pat.iter().filter_map(|p| if let Pat::Slot(s) = p { Some(*s) } else { None }))
                    .max().map_or(0, |m| m + 1);
                let mut map: HashMap<Vector<i64>, Vec<Vector<i64>>> = HashMap::default();
                if let Some(rerail_section::Tuple2(table, types)) = e.edge.as_ref() {
                    for row in read_rows(conn, table, types.as_bytes(), &mut syms)? {
                        let (k, v) = row.split_at(key.len());
                        map.entry(k.iter().copied().collect::<rerail_blocks::vector::Vector<_>>()).or_default().push(v.iter().copied().collect::<rerail_blocks::vector::Vector<_>>());
                    }
                }
                edges.push(EdgeRule { head: e.head as usize, src: e.src as usize, key, ecols, pat, out, edges: map, has_edge: e.edge.is_some(), nslots });
            }
        }
    }
    // A recursive component in the maintain mode (decision 0364 §2): each delta probe is also a driver, its delta atom
    // taken out and its slots bound, to find the rows that read a row gone.
    if !maint.removes.is_empty() || !maint.adds.is_empty() {
        // A probe's index: the lines that make probes, in spec order, as the loop above pushed them.
        let mut probe = 0;
        for line in spec.lines.iter() {
            let at_probe = probe;
            if matches!(line, Line::Probe { .. } | Line::Unplanned { .. } | Line::Seed { .. } | Line::Join { .. }) {
                probe += 1;
            }
            let Line::Join { head, delta, join, .. } = line else { continue };
            let join = bound(join);
            let Some(at) = join.items.iter().position(|i| matches!(i, JoinItem::Atom { neg: false, src: spec::ArchivedSource::Delta(d), .. } if d == delta)) else { continue };
            let JoinItem::Atom { args, .. } = &join.items[at] else { unreachable!() };
            let pre: Vector<usize> = args.iter().filter_map(|a| match a { Arg::Tok(Tok::Slot(s)) => Some(*s as usize), _ => None }).collect();
            // The join less its delta atom, that atom's slots bound by the row before the first step.
            let j = join_rule_bound(conn, &join, &mut syms, true, &pre, Some(at))?;
            maint.drivers.push((*delta as usize, *head as usize, j, (join.clone(), at), at_probe));
        }
        maint.leveled = spec.lines.iter().any(|l| matches!(l, Line::Join { .. }));
    }
    // The device's plans of the seeds, or why it takes none of them: then they are parsed again with the CPU's indexes.
    let device_plans = if let Some(dev) = solver().filter(|_| device_wanted) {
        let _plan = crate::code_rule_dsl::logic::profile::span(|| "open: device plans".into());
        let recursive = probes.iter().any(|p| p.delta != SEED);
        let refused = if !edges.is_empty() || !gates.is_empty() || !requests.is_empty() || !produced.is_empty() {
            Some("a component with gates, requests or edge rules".to_owned())
        } else if let Some(why) = rels.iter().filter_map(Rel::device_lattice).find_map(std::result::Result::err).filter(|_| recursive) {
            // A recursive one folds each round on the device (`device::fixpoint`); a lattice it has no fold for
            // stays on the CPU. Seeds alone fold as the store takes the rows.
            Some(format!("a recursive component over {why}"))
        } else if recursive && probes.iter().any(|p| p.delta != SEED && matches!(p.body, Body::Sql(_))) {
            Some("a recursive component with a SQL probe".to_owned())
        } else {
            None
        };
        // A shortlex_min relation's value column holds the texts its rules make (decision 0307): read as texts. In a
        // recursive component, so does a set head's column any of its rules makes a text into (decision 0659): its
        // rounds keep each text one value a content in one arena. Such a column found, the rules are compiled again,
        // so every rule reads it as texts and puts texts in it, until no more are found.
        let mut own_texts: Vec<(usize, usize)> = rels.iter().enumerate().filter(|(_, r)| matches!(r.device_lattice(), Some(Ok((3, ..))))).map(|(i, r)| (i, r.k - 1)).collect();
        let specs: Vec<(usize, String)> = seed_specs.iter().map(|(pi, js)| (*pi, js.to_text())).chain(delta_specs.iter().cloned()).collect();
        // A column a rule's head makes a text into as written: a cat, or a text function's value.
        if recursive {
            for (pi, _) in &specs {
                if let Body::Join(j) = &probes[*pi].body {
                    for c in made_text_columns(j) {
                        let at = (probes[*pi].head, c);
                        if !own_texts.contains(&at) {
                            own_texts.push(at);
                        }
                    }
                }
            }
        }
        // The own relations' columns of symbols: read as texts where the atoms blocks hold them (a column of made
        // texts is not one of them: `own_texts`, read in the arena).
        let syms_of = |own_texts: &[(usize, usize)]| -> Vec<(usize, usize)> {
            let typed = rels.iter().enumerate().flat_map(|(i, r)| r.types.iter().enumerate().filter(|&(_, &t)| t == b's').map(move |(c, _)| (i, c)));
            typed.chain(atom_cols.iter().copied()).filter(|at| !own_texts.contains(at)).collect()
        };
        let plans = loop {
            let own_syms = syms_of(&own_texts);
            let plans = match &refused {
                Some(r) => Err(r.clone()),
                None => specs.iter().map(|(pi, text)| match &probes[*pi].body {
                    Body::Join(j) => dev.compile_join(j, text, &own_texts, &own_syms, probes[*pi].head).map(|p| (*pi, p)),
                    Body::Sql(_) => Err("a SQL seed".to_owned()),
                    Body::Unplanned => Err("a probe not planned yet".to_owned()),
                }).collect::<std::result::Result<Vec<_>, String>>(),
            };
            let (Ok(ps), true) = (plans.as_ref(), recursive) else { break plans };
            let before = own_texts.len();
            for (pi, p) in ps {
                for c in dev.made_columns(p) {
                    let at = (probes[*pi].head, c);
                    if !own_texts.contains(&at) {
                        own_texts.push(at);
                    }
                }
            }
            if own_texts.len() == before {
                break plans;
            }
        };
        match plans {
            Ok(p) if !p.is_empty() && dev.join_available() => Some(p),
            other => {
                let why = match other { Err(e) => e, Ok(p) if p.is_empty() => "no seed join".to_owned(), Ok(_) => "no Metal device".to_owned() };
                dev.refuse(why);
                for (pi, js) in &seed_specs {
                    // The line's estimates go with the rule parsed again (`Line::Seed`'s `est`).
                    let est = match &mut probes[*pi].body { Body::Join(j) => std::mem::take(&mut j.est), _ => Vector::new() };
                    let mut j = join_rule(conn, js, &mut syms)?;
                    j.est = est;
                    probes[*pi].body = Body::Join(Box::new(j));
                }
                seed_specs.clear();
                None
            }
        }
    } else {
        None
    };
    let _multi = crate::code_rule_dsl::logic::profile::span(|| "open: indexes".into());
    // Levels only where they are read: in a component that keeps them (`leveled`, a session's), a relation on a
    // cycle of the component's rules (a recursive stratum's), or one started from a kept
    // relation with levels. The others hold none.
    {
        let n = rels.len();
        let mut next: Vec<Vector<usize>> = vec![rerail_blocks::vector::Vector::new(); n];
        // A seed probe (`SEED`) reads no relation of the component.
        for p in probes.iter().filter(|p| p.delta < n) { next[p.delta].push(p.head); }
        for e in edges.iter().filter(|e| e.src < n) { next[e.src].push(e.head); }
        let mut keep = vec![false; n];
        // A relation that reaches itself through the stratum's rules as written keeps levels though this run left out
        // the rules that close its cycle (they joined an empty relation): the next run may run them, and a session
        // maintains a stratum by levels only when every relation of it has them.
        for &r in cyclic.iter().filter(|&&r| r < n && leveled) { keep[r] = true; }
        for r in 0..n {
            if keep[r] || (rels[r].n > 0 && rels[r].level.len() == rels[r].n) { keep[r] = true; continue; }
            if !leveled { continue; }
            // In a component that keeps levels, every relation keeps them: a session maintains a recursive stratum by
            // levels only when every relation of it has them (`maintain`), and a relation of the stratum that its
            // rules here leave off every cycle (`garg`, `gcall` once `gpar`'s rules joined empty relations) held
            // none, so the whole stratum (174 relations, O125 `acls`) was overdeleted and derived again instead. A
            // row's wave orders its supports whether or not a cycle reads it. `RERAIL_LEVELS_ON_CYCLES` keeps them
            // only on cycles, as before.
            if !rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_LEVELS_ON_CYCLES").is_some()) { keep[r] = true; continue; }
            // Whether `r` reaches itself.
            let mut seen = vec![false; n];
            let mut stack = next[r].clone();
            while let Some(x) = stack.pop() {
                if x == r { keep[r] = true; break; }
                if !std::mem::replace(&mut seen[x], true) { stack.extend(next[x].iter().copied()); }
            }
        }
        for (r, keep) in rels.iter_mut().zip(keep) {
            if !keep { r.leveled = false; r.level = crate::code_rule_dsl::facts::rows::vector_in(None, 0); }
        }
    }
    // Rows this run pushes go above every kept row's level in the component (`Rel::level`).
    let lbase = rels.iter().filter(|r| r.level.len() == r.n).flat_map(|r| r.level.iter().copied()).max().unwrap_or(0);
    for r in &mut rels { r.lbase = lbase; }
    for &r in &ordered {
        if let Some(rel) = rels.get_mut(r) {
            rel.ordered = true;
        }
    }
    // Counted from their first rows (a relation started from a kept one has its statistics already).
    for &r in &counted {
        if let Some(rel) = rels.get_mut(r).filter(|rel| rel.stats.is_none() && rel.indexed == 0) {
            rel.stats = Some(KeptStats::of(rel.k));
        }
    }
    // The first wave reads the seeds as its delta; under `KeptOld`, not a relation's kept rows (`Start::Base`): their
    // orders' runs (`Rel::based` stamps them the first wave's) are of no wave, so a keyed delta read skips them too.
    for (i, r) in rels.iter_mut().enumerate() {
        let n = r.n;
        let kept = if kept_old { kept_n.get(i).copied().unwrap_or(0) } else { 0 };
        if kept > 0 {
            for ix in &mut r.idx {
                ix.restamp(0);
            }
        }
        r.set_delta(kept, n);
    }
    // Its readers' keys, while the orders are planned (`want_planning`): a relation holding no row yet may take the
    // first's columns from them, which `plan_orders` weighs against its writers'.
    for p in &probes {
        if let Body::Join(j) = &p.body { for m in j.multi.iter() { rels[m.rel].want_planning(&m.cols); } }
        if let Some(j) = &p.whole { for m in j.multi.iter() { rels[m.rel].want_planning(&m.cols); } }
    }
    // The orders its later readers' reads chose it to write with its rows (the design "The Order Planner",
    // `serving::written`), priced over the run's earlier chunks against the forms their opens make.
    serving::written(&mut rels);
    // The maintain mode's joins probe the component's relations too (decision 0364): a recheck by its head's
    // values, a level's readers by the row gone. Without their orders, each probe read every row (t43, step 1).
    let mode_joins = maint.removes.iter().chain(&maint.adds).chain(&maint.rechecks).map(|(_, j)| j).chain(maint.drivers.iter().map(|d| &d.2));
    for j in mode_joins {
        for m in j.multi.iter() { rels[m.rel].want_planning(&m.cols); }
    }
    // Each relation's columns whose values its rules keep within 32 bits unsigned, held 4 bytes a row (the column
    // bounds, `bounds::written`). Not where the device writes the heads (its writers' rows are 8 bytes a value).
    if !device_wanted {
        let edge_heads: Vec<usize> = edges.iter().map(|e| e.head).collect();
        let others: Vec<usize> = requests.iter().map(|r| r.0).chain(produced.iter().copied()).collect();
        let bounds = bounds::written(&rels, &probes, &maint.adds, &edge_heads, &gates, &others);
        let (mut narrowed, mut cols) = (0usize, 0usize);
        for (r, b) in rels.iter_mut().zip(&bounds) {
            let mask = b.as_deref().map_or(0, bounds::narrow_mask);
            if mask != 0 {
                r.set_narrow(mask);
                narrowed += 1;
                cols += mask.count_ones() as usize;
            }
        }
        if narrowed > 0 {
            crate::code_rule_dsl::logic::profile::decision("relations whose columns are held 4 bytes a row (their rules' bounds)", || format!("{narrowed} relations, {cols} columns"));
        }
    }
    syms.check()?;
    drop(syms);
    if join_frames() {
        for (i, p) in probes.iter().enumerate() {
            if let Body::Join(j) = &p.body {
                // Its class's shape too (`class_site::shape_parts`), its samples' by shape.
                let shape = class_site::shape_parts(j).map_or_else(|_| "none".to_owned(), |n| n.join(","));
                join_frame_line(format!("join-frame {:016x} {name} {i} {} {shape}", j.spec, rels.get(p.head).map_or("?", |r| r.table.as_str())));
            }
        }
    }
    // The join lab's: the stratum known across runs, by its name, its relations and its batch's documents.
    let stratum = replay::opened(&name, rels.iter().map(|r| r.table.as_str()), || batch_paths(conn));
    let mut store = Store { rels, syms: symbols, stratum };
    plan_orders(&mut store, &probes);
    let store = Arc::new(RwLock::new(store));
    forgotten_on_close();
    let mut comp = Component { store, edges, probes, gates, seeded: false, write, done: false, requests, produced, inner, form: None, waiting: None, device_wait: None,
                               device: device_plans, seed_specs, deferred: Vec::new(), presenting: false, cut: None, last_cut: None, trial_rows: None, maint };
    // A stratum placed on the device runs there whole: a recursive one as the device's rounds (`fixpoint`), not as
    // a closure (decision 0098 §1's form, for a stratum on the CPU).
    let on_device_rounds = match (solver(), comp.device.as_ref()) {
        (Some(dev), Some(d)) => d.iter().any(|(_, p)| dev.reads_own(p)),
        _ => false,
    };
    // The maintain mode's component neither: its first wave's delta is the rows its removals put back.
    if !on_device_rounds && comp.maint.drivers.is_empty() {
        comp.form = {
            let _h = crate::code_rule_dsl::logic::lanes::prof::host("closure", "plan: recognize the form");
            forms::open(&comp)
        };
    }
    Ok((name, comp))
}

/// At the fixpoint the component's relations move to `DERIVED`, the input of later strata (`r:` sources), with the
/// hash indexes the waves kept (`InRel::chains`): nothing is copied or indexed again.
pub fn close(conn: impl Scoped, name: &str) -> Result<()> {
    let conn = conn.db();
    let on = on(conn);
    forgotten_on_close();
    let mut reg = on.components.lock();
    let Some(comp) = reg.remove(name) else { return Ok(()) };
    drop(reg);
    let comp = comp.lock().unwrap();
    if comp.done {
        let rels = std::mem::take(&mut comp.store.write().unwrap().rels);
        forgotten_on_close();
        let moved: Vec<Arc<InRel>> = rels.into_iter().map(|rel| Arc::new(InRel::moved(rel))).collect();
        // Freeze builds the forms its readers' recorded reads were planned (the design "The Order Planner", P4).
        serving::build_at_freeze(&moved);
        let mut derived = on.derived.lock();
        for moved in moved {
            let table = moved.name.get().cloned().unwrap_or_default();
            crate::code_rule_dsl::logic::profile::author_joins::observe(&table, || moved.rows());
            derived.insert(table, moved);
        }
    }
    Ok(())
}

/// Runs waves until the fixpoint, or until `max_waves` more have run (0: no bound). Rows are written to the
/// relations' tables only at the fixpoint, so a bounded run can be resumed after the caller replans probes from
/// `stats`. A bounded run also returns when a multi-relation delta join outgrows the statistics available at
/// entry. This prevents a later wave's first substantial demand from running several times before replanning.
pub fn run(conn: impl Scoped, name: &str, max_waves: u32) -> Result<String> {
    run_one(conn, name, max_waves)
}

fn run_one(conn: impl Scoped, name: &str, max_waves: u32) -> Result<String> {
    crate::code_rule_dsl::prof::count("walk callers: setfix::run calls", 1);
    let conn = conn.db();
    let t0 = Instant::now();
    // The run's limits (decision 0462): its cap, whether it cuts, its memory stop, and its record.
    let limits = super::width::Limits::here();
    let comp = component(conn, name)?;
    let mut comp = comp.lock().unwrap();
    let (nrels, symbols, stratum) = { let s = comp.store.read().unwrap(); (s.rels.len(), Arc::clone(&s.syms), s.stratum) };
    // The join lab's: this run's CPU charged to its stratum (`replay::Charge`), where strata are identified.
    let charge = replay::Charge::new(stratum);
    // This run's own cursor over the shared atoms (decision 0114 §3): the atoms lock themselves, so a stratum need
    // not hold the connection's symbols for its run, and strata on other threads intern at once.
    let mut cursor = Interner::for_loading(&symbols);
    {
        let store=comp.store.read().unwrap();
        for probe in &comp.probes {
            if let Body::Join(join)=&probe.body {scalars::register(join,Some(&store));}
            if let Some(join)=&probe.whole {scalars::register(join,Some(&store));}
        }
        let plans = || comp.probes.iter().flat_map(|p| [match &p.body { Body::Join(j) => Some(&**j), _ => None }, p.whole.as_ref()]).flatten();
        scalars::build_ahead(plans());
        access::orders_ahead(plans());
    }
    let mut stmts = Vec::new();
    for p in &comp.probes { stmts.push(match &p.body { Body::Sql(sql) => Some(conn.sql()?.prepare(sql)?), Body::Join(_) | Body::Unplanned => None }); }
    let (mut waves, mut visits, mut runs, mut skips) = (0u32, 0u64, 0u64, 0u64);
    let mut done = false;
    let mut paused = false;
    let mut seeded = comp.seeded;
    // Per probe: seconds spent in its statement, rows it returned, and, while profiling, this thread's CPU seconds
    // in it (the profile's `native.tsv`, per join plan).
    let mut per: Vec<(f64, u64, f64)> = vec![(0.0, 0, 0.0); comp.probes.len()];
    let cpu_timed = crate::code_rule_dsl::logic::profile::on();
    let cpu_now = || if cpu_timed { crate::code_rule_dsl::logic::profile::now() } else { 0.0 };
    let mut row: Vector<i64> = rerail_blocks::vector::Vector::new();
    let wave_trace = crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RDL_WAVE_TRACE").is_some());
    // Whole-plan probes can start at a selective external input. Maintenance's delta-only probes cannot:
    // their order depends on the delta's measured domain. Watch the existing index counts, without scanning
    // rows or computing full statistics on every wave. Unbounded callers retain run-to-fixpoint semantics.
    let planning_counts: Vec<(usize, Vector<usize>)> = if max_waves == 0 { Vec::new() } else {
        let mut watched = vec![false; nrels];
        for p in &comp.probes {
            if p.delta == SEED || p.whole.is_some() { continue; }
            if let Body::Join(j) = &p.body
                && j.steps.iter().filter(|s| matches!(s, Step::Atom { neg: false, .. })).count() > 1 {
                watched[p.delta] = true;
            }
        }
        let store = comp.store.read().unwrap();
        store.rels.iter().enumerate().filter(|(r,_)| watched[*r]).map(|(r,rel)| {
            (r, std::iter::once(rel.n).chain(rel.sketches.iter().map(Sketch::ndv)).collect())
        }).collect()
    };
    let mut gates = std::mem::take(&mut comp.gates);
    let (held_back, mut present) = (!comp.deferred.is_empty(), false);
    let gates_done: Vector<usize> = gates.iter().map(|g| g.done).collect();
    // The closure form (decision 0098 §1): seeds once, then the walk's reach over distinct nodes, in two halves around
    // its launches. When the caller can wait (`lanes::wave::can_wait`: the stratum driver, which runs a level's
    // strata to their launches first), the launches join this thread's device wave and the run returns `3`; the run
    // after the wave ran finishes it. Otherwise they run here, as a batch of their own.
    let mut closure_ran: Option<Option<forms::Ran>> = None;
    let mut form_name = "";
    let (mut form_rows, mut form_visits) = (0u64, 0u64);
    // The maintain mode's removals and checked adds (decision 0364 stage 3), before the seeds add the rest.
    if !seeded && comp.cut.is_none() && !comp.maint.done && !(comp.maint.removes.is_empty() && comp.maint.adds.is_empty()) {
        let _m = crate::code_rule_dsl::logic::profile::span(|| "maintain mode: removals and rechecks".into());
        let mut maint = std::mem::take(&mut comp.maint);
        let store = Arc::clone(&comp.store);
        let mut guard = store.write().unwrap();
        let ran = maint.run(&mut guard, &mut cursor, conn.sql().ok());
        drop(guard);
        crate::code_rule_dsl::logic::profile::decision("the maintain mode (decision 0364)", || format!("{name}: {} candidates, {} killed, {} checked adds added", maint.counts[0], maint.counts[1], maint.counts[2]));
        comp.maint = maint;
        ran?;
    }
    let tp = Instant::now();
    if let Some((mut cl, tickets)) = comp.waiting.take() {
        let mut outs = Some(crate::code_rule_dsl::logic::lanes::wave::take(&tickets).map_err(|e| err(format!("{name}: {e}")))?);
        let mut guard = comp.store.write().unwrap();
        form_name = cl.name();
        closure_ran = Some(forms::framed(form_name, name, &mut || cl.finish(outs.take().expect("one finish"), &mut guard)));
        drop(guard);
        comp.form = Some(cl);
    } else if !seeded && let Some(mut cl) = comp.form.take() {
        // Its seeds first, each under its budget as any seed is (decision 0206): one that spends it is cut, and the
        // run returns `5`; the next goes on from the rows it left, then runs the closure. Run unlimited, a seed that
        // read 41 M rows a stratum (corpus0's `open_tuple`, 2026-11-21) was never checked against its price.
        let resume = comp.cut.take();
        let start = resume.as_ref().map_or(0, |c| c.next);
        let mut resume_left = resume.as_ref().and_then(|c| c.left.clone().map(|l| (c.step, l)));
        let mut fresh: Vec<Fresh> = match resume { Some(c) => c.fresh, None => vec![Fresh::default(); nrels] };
        let mut guard = comp.store.write().unwrap();
        let store = &mut *guard;
        let syms = &mut cursor;
        // Each head's dedup chosen from its rules' facts (decision 0747).
        for (h, m) in dedup_methods(&comp.probes, store) {
            fresh[h].set_dedup(m);
        }
        let mut cut_at: Option<(usize, Option<Rows0>, CutReport)> = None;
        // The relation whose seeds the form takes itself (the design's S4, the start joined in the climb): their rows
        // collected here, never written to it, and handed to the form.
        let folds = cl.seeds();
        let mut folded: Vector<i64> = Vector::new();
        for (pi, p) in comp.probes.iter().enumerate() {
            let (Body::Join(j), SEED) = (&p.body, p.delta) else { continue };
            if pi < start { continue; }
            runs += 1;
            if folds == Some(p.head) {
                let n = run_join_collect(j, store, syms, &[], &mut folded)?;
                visits += n;
                per[pi].1 += n;
                continue;
            }
            let mut limited = Limited::of(p, j, if pi == start { resume_left.take() } else { None });
            let n = run_seed(j, p.head, store, syms, &mut fresh, limited.as_mut())?;
            visits += n;
            per[pi].1 += n;
            if let Some((left, report)) = Limited::cut(limited, p, pi, false) {
                cut_at = Some((pi, left, report));
                break;
            }
        }
        if let Some((next, left, mut report)) = cut_at {
            report.left = left.as_ref().map_or(0, |l| l.n);
            drop(guard);
            comp.cut = Some(Cut { fresh, next, left, step: Some(0), on_device: false, whole: false });
            comp.last_cut = Some(report);
            comp.trial_rows = None;
            comp.form = Some(cl);
            let per: Vec<String> = per.iter().map(|(t, n, c)| format!("{:.1}:{n}:{:.3}", t * 1e3, c * 1e3)).collect();
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            return Ok(format!("0 0 {visits} {runs} {skips} {ms:.1} {ms:.1} {} 5", per.join(",")));
        }
        // The seeds' rows, into their relation (the walk's; a reader has none, decision 0561), pending (`pend`) as
        // a push puts them, where they were written: the closure's dedup tests find them before any index has them.
        // A lattice relation of the stratum folds its rows by its key map (`push_fresh_rows`), its own dedup: none
        // pending.
        for (r, f) in fresh.iter_mut().enumerate() {
            let rel = &mut store.rels[r];
            let pend = rel.lat.is_none();
            rel.push_fresh(std::mem::take(f), pend);
        }
        if folds.is_some() {
            cl.take_seeds(std::mem::take(&mut folded));
        }
        form_name = cl.name();
        let prep = forms::framed(form_name, name, &mut || cl.prepare(store, syms));
        match prep {
            None => closure_ran = Some(None),
            Some(launches) if !launches.is_empty() && crate::code_rule_dsl::logic::lanes::wave::can_wait() => {
                let tickets = crate::code_rule_dsl::logic::lanes::wave::queue("closure", launches);
                drop(guard);
                comp.waiting = Some((cl, tickets));
                comp.seeded = true;
                let per: Vec<String> = per.iter().map(|(t, n, c)| format!("{:.1}:{n}:{:.3}", t * 1e3, c * 1e3)).collect();
                let ms = t0.elapsed().as_secs_f64() * 1e3;
                return Ok(format!("0 1 {visits} {runs} {skips} {ms:.1} {ms:.1} {} 3", per.join(",")));
            }
            Some(launches) => {
                let mut outs = Some(if launches.is_empty() {
                    Vec::new()
                } else {
                    let batch = rerail_accel::Batch(launches.into_iter().map(rerail_accel::Launch::new).collect());
                    let (done, _) = crate::code_rule_dsl::logic::lanes::prof::run("closure", batch).map_err(|e| err(format!("{name}: {e}")))?;
                    done.into_iter().map(|d| d.out).collect()
                });
                closure_ran = Some(forms::framed(form_name, name, &mut || cl.finish(outs.take().expect("one finish"), store)));
            }
        }
        drop(guard);
        comp.form = Some(cl);
    }
    if let Some(ran) = closure_ran {
        seeded = true;
        waves = 1;
        let mut guard = comp.store.write().unwrap();
        let store = &mut *guard;
        let ns: Vec<usize> = store.rels.iter().map(|r| r.n).collect();
        match ran {
            Some(r) => {
                visits += r.nodes as u64 + r.rows as u64;
                form_visits += r.nodes as u64 + r.rows as u64;
                form_rows += r.rows as u64;
                crate::code_rule_dsl::logic::profile::decision("closure (decision 0098 §1)", || format!("a walk along an edge run as its closure, by {}", r.how));
                if wave_trace { eprintln!("      {name}: closure over {} nodes by {}, {} rows, {:.1} ms", r.nodes, r.how, r.rows, tp.elapsed().as_secs_f64() * 1e3); }
                for (rel, &n) in store.rels.iter_mut().zip(&ns) {
                    rel.set_delta(n, n);
                }
                done = true;
            }
            None => {
                crate::code_rule_dsl::logic::lanes::prof::count("closure", "closures run semi-naive (the edge search failed)", 1);
                crate::code_rule_dsl::logic::profile::decision("closure (decision 0098 §1)", || format!("a walk's edge search failed: semi-naive from its seeds ({name})"));
                for (rel, &n) in store.rels.iter_mut().zip(&ns) {
                    rel.set_delta(0, n);
                }
            }
        }
    }
    // Decision 0113 §3 for the device joins: when the caller can wait for its level's wave, a stratum placed on the
    // device encodes its seed joins into the wave's one command buffer and returns `3`; the run after the wave
    // finishes them (`SolverDevice::resume`). A level's small strata so share one commit and one wait. A recursive one
    // runs its rounds here.
    if !seeded && comp.cut.is_none() && comp.device_wait.is_none() && crate::code_rule_dsl::logic::lanes::wave::can_wait()
        && let Some(dev) = solver()
        && let Some(plans) = comp.device.as_ref()
        && !plans.iter().any(|(_, p)| dev.reads_own(p))
        && crate::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_DEVICE_WAVES").map_or(true, |v| v != "off"))
    {
        let rules: Vec<(&JoinPlan, &JoinRule, usize)> = plans.iter().map(|(pi, plan)| match &comp.probes[*pi].body {
            Body::Join(j) => (plan, &**j, comp.probes[*pi].head),
            Body::Sql(_) | Body::Unplanned => unreachable!("a device plan is a join's"),
        }).collect();
        let submitted = { let syms = symbols.read().unwrap(); let s = comp.store.read().unwrap(); dev.submit(&rules, &s, &syms) };
        if let Ok(Some(t)) = submitted {
            comp.device_wait = Some(t);
            let per: Vec<String> = per.iter().map(|(t, n, c)| format!("{:.1}:{n}:{:.3}", t * 1e3, c * 1e3)).collect();
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            return Ok(format!("0 1 {visits} {runs} {skips} {ms:.1} {ms:.1} {} 3", per.join(",")));
        }
    }
    // A stratum back from its wave: its device joins are finished below, in their place.
    let mut device_ticket = comp.device_wait.take();
    // A probe not planned yet whose delta has rows (decision 0123 §9): the run returns for its plan before the wave
    // that would read them (`done 4`), and goes on from there when run again.
    let mut unplanned = false;
    // A wave cut at a probe that spent its budget (decision 0206): the run returns `5`, and the next goes on there.
    let mut was_cut = false;
    while !done {
        if comp.probes.iter().any(|p| matches!(p.body, Body::Unplanned) || p.whole_due.get()) {
            let s = comp.store.read().unwrap();
            // A whole plan due whose delta first has rows past the relation's first never runs: none is made.
            for p in comp.probes.iter().filter(|p| p.whole_due.get() && p.delta != SEED) {
                if s.rels[p.delta].lo != 0 && s.rels[p.delta].lo < s.rels[p.delta].hi {
                    p.whole_due.set(false);
                }
            }
            if comp.probes.iter().any(|p| (matches!(p.body, Body::Unplanned) || p.whole_due.get()) && p.delta != SEED && s.rels[p.delta].lo < s.rels[p.delta].hi) {
                unplanned = true;
                break;
            }
        }
        // A cut wave goes on (decision 0206): its rows so far, from the probe it was cut at, which reads only the
        // delta rows it had left (with its body as it is now, the driver's replacement). The probes before it, the
        // SQL ones and the device's, ran already.
        let resume = comp.cut.take();
        let resuming = resume.is_some();
        let start = resume.as_ref().map_or(0, |c| c.next);
        let resumed_on_device = resume.as_ref().is_some_and(|c| c.on_device);
        let mut resume_left = resume.as_ref().and_then(|c| c.left.clone().map(|l| (c.step, l)));
        let mut fresh: Vec<Fresh> = match resume { Some(c) => c.fresh, None => vec![Fresh::default(); nrels] };
        // Probe rules: SQL over the vtabs, while no lock is held (the vtab cursors take read locks).
        let mut raw: Vec<(usize, Vec<Vec<Value>>)> = Vec::new();
        for (pi, (p, st)) in comp.probes.iter().zip(stmts.iter_mut()).enumerate() {
            let Some(st) = st else { continue };
            if resuming { continue; }
            let tp = Instant::now();
            let empty = { let s = comp.store.read().unwrap(); s.rels[p.delta].lo == s.rels[p.delta].hi };
            if empty { skips += 1; continue; }
            runs += 1;
            let c0 = cpu_now();
            let k = comp.store.read().unwrap().rels[p.head].types.len();
            let mut rows = st.query([])?;
            let mut got = Vec::new();
            while let Some(r) = rows.next()? { got.push((0..k).map(|i| r.get::<_, Value>(i)).collect::<Result<Vec<_>>>()?); }
            per[pi].0 += tp.elapsed().as_secs_f64();
            per[pi].1 += got.len() as u64;
            per[pi].2 += cpu_now() - c0;
            raw.push((p.head, got));
        }
        let mut guard = comp.store.write().unwrap();
        let mut store = &mut *guard;
        let mut syms = &mut cursor;
        // Each head's dedup chosen from its rules' facts (decision 0747).
        for (h, m) in dedup_methods(&comp.probes, store) {
            fresh[h].set_dedup(m);
        }
        for (head, got) in raw {
            let types = store.rels[head].types.clone();
            // Its rows in the order the SQL gave them, none it carries: a run its writer sorts.
            fresh[head].plan_open();
            for vals in got {
                visits += 1;
                row.clear();
                // A function with no value (`rx_group` with no match) gives no row, as the SQL strata's inserts.
                if vals.iter().any(|v| matches!(v, Value::Null)) { continue; }
                for (v, &ty) in vals.iter().zip(&types) {
                    row.push(read_value(ValueRef::from(v), ty, syms).map_err(|e| err(format!("{}: {e}", store.rels[head].table)))?);
                }
                fresh[head].emitted += 1;
                fresh[head].offer(&row, &store.rels[head]);
            }
            fresh[head].plan_close();
        }
        // The seed joins on the device, in one batch, when the stratum was placed there (decision 0095, step 4).
        let dev = solver();
        let tried = !resuming && !seeded && comp.device.is_some() && dev.is_some();
        // The component's fixpoint ran on the device (a recursive one): its rows are all of them, and it is done.
        let mut device_fixed = false;
        // Or the device handed it back after a round too narrow for it (decision 0657): its rows so far are this
        // wave's, and the CPU's waves go on from them.
        let mut handed_back = false;
        let on_device = resumed_on_device || tried && {
            let dev = dev.expect("a device");
            let plans = comp.device.as_ref().expect("device plans");
            let tp = Instant::now();
            let c0 = cpu_now();
            let rules: Vec<(&JoinPlan, &JoinRule, usize)> = plans.iter().map(|(pi, plan)| match &comp.probes[*pi].body {
                Body::Join(j) => (plan, &**j, comp.probes[*pi].head),
                Body::Sql(_) | Body::Unplanned => unreachable!("a device plan is a join's"),
            }).collect();
            let mut dev_fresh: Vec<Fresh> = vec![Fresh::default(); nrels];
            let (seeds, deltas): (Vec<_>, Vec<_>) = rules.iter().copied().partition(|r| !dev.reads_own(r.0));
            device_fixed = !deltas.is_empty();
            let got = if device_fixed {
                let mut heads: Vector<usize> = rules.iter().map(|r| r.2).collect();
                heads.sort_unstable();
                heads.dedup();
                // Each rule's rows in `plans`' order, from the fixpoint's seeds-then-deltas order.
                dev.fixpoint(&seeds, &deltas, &heads, store, syms, &mut dev_fresh).map(|(made, fixed)| {
                    handed_back = !fixed;
                    let (mut s, mut d) = (made[..seeds.len()].iter(), made[seeds.len()..].iter());
                    rules.iter().map(|r| *if dev.reads_own(r.0) { d.next() } else { s.next() }.expect("a count per rule")).collect::<Vector<u64>>()
                })
            } else if let Some(t) = device_ticket.take() {
                dev.resume(t, &rules, store, syms, &mut dev_fresh)
            } else {
                dev.run_joins(&rules, store, syms, &mut dev_fresh)
            };
            // Decision 0462: a head the device's rows would take to the width cap is the scalar joins', which stop the
            // run there or cut it, as the rule says (the device's run has no cap of its own).
            let got = match got {
                Ok(made) if {
                    // Each head's rows: what it held, and what the device's rules made of it (staged, or in place).
                    let mut to = vec![0usize; nrels];
                    for ((pi, _), n) in plans.iter().zip(made.iter().copied()) {
                        to[comp.probes[*pi].head] += n as usize;
                    }
                    to.iter().enumerate().any(|(r, n)| *n > 0 && store.rels[r].n + n >= limits.cap)
                } => Err(format!("a head at the width cap ({} rows, decision 0462)", limits.cap)),
                got => got,
            };
            match got {
                Ok(made) => {
                    let cpu = cpu_now() - c0;
                    let wall = tp.elapsed().as_secs_f64();
                    for ((pi, _), n) in plans.iter().zip(made) {
                        runs += 1;
                        visits += n;
                        per[*pi].1 += n;
                        per[*pi].0 += wall / plans.len() as f64;
                        per[*pi].2 += cpu / plans.len() as f64;
                    }
                    for (r, (f, d)) in fresh.iter_mut().zip(dev_fresh).enumerate() {
                        let mut d = d;
                        // Its rows written in place (decision 0325 step 4), and a lattice's key map they were folded
                        // through (decision 0384 step 5).
                        // Its lots in the first order with them, at their places past `f`'s own.
                        let at = f.placed.len();
                        f.in_order.extend(d.in_order.drain(..).map(|(l, r)| (at + l, r)));
                        f.placed.append(&mut d.placed);
                        if d.map.is_some() {
                            debug_assert!(f.map.is_none(), "two folds' maps for one relation");
                            f.map = d.map.take();
                        }
                        // The rows read back, in the head's wave room where they were written (decision 0353 step
                        // 6), with their rounds where the relation keeps levels (decision 0311): settled, then the
                        // wave's after this one's, as a morsel's are.
                        d.settle(&store.rels[r]);
                        f.absorb(d);
                    }
                    true
                }
                Err(why) => {
                    // Refused at run time (a table past the device's budget): the seeds run on the CPU, named.
                    dev.refuse(why);
                    device_fixed = false;
                    false
                }
            }
        };
        if handed_back {
            device_fixed = false;
        }
        if tried && !on_device {
            // The seeds were parsed without the CPU's indexes: each input step gets its index now, on the relation
            // the seed was parsed with. Parsed again from its spec, it looked each relation up by name on the
            // connection, which a stratum that waited for its wave reaches later, on the run's thread, after other
            // chunks' jobs had bound or dropped their own under those names: it could read another chunk's relation, or
            // find it gone ("no native relation": t50 step 9, Metal at 32 MB on s1000, every run).
            drop(guard);
            for (pi, _) in std::mem::take(&mut comp.seed_specs) {
                if let Body::Join(j) = &mut comp.probes[pi].body {
                    j.indexed();
                }
            }
            comp.device = None;
            guard = comp.store.write().unwrap();
            store = &mut *guard;
            syms = &mut cursor;
        }
        // Join probes, natively; seed joins in the first wave only (none when the device ran the fixpoint).
        // The whole plans run this wave, by head: a spec says what a body derives, not where, so two rules with one
        // body and different heads (a magic relation and its reader's, decision 0145's demand) are two runs.
        let mut wholes_run: Vec<(usize, &Join)> = Vec::new();
        let mut cut_at: Option<(usize, Option<Rows0>, CutReport)> = None;
        for (pi, p) in comp.probes.iter().enumerate() {
            if cut_at.is_some() { break; }
            let Body::Join(j) = &p.body else { continue };
            if p.full.get() { continue; }
            let tp = Instant::now();
            if device_fixed { break; }
            if p.delta == SEED { if seeded || on_device { continue } }
            else if store.rels[p.delta].lo == store.rels[p.delta].hi { skips += 1; continue; }
            let (j, whole) = match (&p.whole, &p.wkey) {
                (Some(w), Some(k)) if p.delta != SEED && store.rels[p.delta].lo == 0 => {
                    if wholes_run.iter().any(|&(h, w)| h == p.head && (Arc::ptr_eq(w, k) || **w == **k)) { skips += 1; continue; }
                    wholes_run.push((p.head, k));
                    (w, true)
                }
                _ => (&**j, false),
            };
            if pi < start { continue; }
            runs += 1;
            if wave_trace {
                let d = if p.delta == SEED { 0 } else { store.rels[p.delta].hi - store.rels[p.delta].lo };
                eprintln!("      wave {waves} probe {pi} of {name} starts, head {}, delta {} {d} (lo {}){}", store.rels[p.head].table, store.rels[p.delta.min(store.rels.len() - 1)].table, if p.delta == SEED { 0 } else { store.rels[p.delta].lo }, if whole { ", its whole plan" } else if p.whole.is_some() { ", has a whole plan" } else { "" });
            }
            let c0 = cpu_now();
            // Decision 0206: a probe's budget (a seed's, a delta probe's or its whole plan's, O168), and the rows it
            // has left after a cut.
            let mut limited = Limited::of(p, j, if pi == start { resume_left.take() } else { None });
            let ran = if p.delta == SEED { run_seed(j, p.head, store, syms, &mut fresh, limited.as_mut()) } else { run_join_limited(j, p.head, store, syms, &mut fresh, limited.as_mut()) };
            // Decision 0462: a head at the width cap. Cut, the probe keeps what it made and derives no more; else the
            // run stops, its error naming the relation and the probe (the driver adds its rule).
            let n = match ran {
                Ok(n) => n,
                Err(e) if super::width::as_too_wide(&e).is_some() => {
                    if !limits.cutting() { return Err(super::width::with_rules(e, |t| vec![format!("probe {pi} of {name} (head `{t}`)")])); }
                    p.full.set(true);
                    limits.note_cut(&store.rels[p.head].table, name, pi);
                    0
                }
                Err(e) => return Err(e),
            };
            if let Some((left, report)) = Limited::cut(limited, p, pi, whole) {
                cut_at = Some((pi, left, report));
            }
            visits += n;
            per[pi].0 += tp.elapsed().as_secs_f64();
            per[pi].1 += n;
            per[pi].2 += cpu_now() - c0;
            // RDL_WAVE_TRACE: each probe of a wave as it runs (probe lines in spec order, seeds first).
            if wave_trace {
                let d = if p.delta == SEED { 0 } else { store.rels[p.delta].hi - store.rels[p.delta].lo };
                let steps: Vec<String> = j.counts.iter().map(|[a, b]| format!("{}:{}", a.get(), b.get())).collect();
                eprintln!("      wave {waves} probe {pi}: {:.0} ms, delta {d}, {n} derived, steps {}", tp.elapsed().as_secs_f64() * 1e3, steps.join(","));
            }
        }
        if let Some((next, left, mut report)) = cut_at {
            report.left = left.as_ref().map_or(0, |l| l.n);
            drop(guard);
            // Its body as it is, the rows left are its first step's; a reprobe forgets that (`cut_step`).
            let whole = report.whole;
            comp.cut = Some(Cut { fresh, next, left, step: Some(0), on_device, whole });
            comp.last_cut = Some(report);
            comp.trial_rows = None;
            was_cut = true;
            break;
        }
        // Edge rules, natively.
        let (mut slots, mut bound, mut key): (Vector<i64>, Vec<bool>, Vector<i64>) = (rerail_blocks::vector::Vector::new(), Vec::new(), rerail_blocks::vector::Vector::new());
        // Decision 0462: an edge rule's head at the width cap takes no more rows; the run stops after the edges, or
        // goes on with the relation cut (`RERAIL_WIDEST=cut`).
        let mut edge_full: Option<usize> = None;
        for rule in &comp.edges {
            slots.clear();
            slots.resize(rule.nslots, 0);
            // An edge rule's rows: a run its writer sorts.
            fresh[rule.head].plan_open();
            let (lo, hi) = (store.rels[rule.src].lo, store.rels[rule.src].hi);
            for ti in lo..hi {
                if store.rels[rule.src].dead(ti as u32) { continue; }
                visits += 1;
                bound.clear();
                bound.resize(rule.nslots, false);
                let ok = {
                    let t = store.rels[rule.src].row(ti);
                    rule.pat.iter().zip(t.iter()).all(|(p, &v)| match p {
                        Pat::Any => true,
                        Pat::Int(c) | Pat::Sym(c) => *c == v,
                        Pat::Slot(s) => if bound[*s] { slots[*s] == v } else { bound[*s] = true; slots[*s] = v; true },
                    })
                };
                if !ok { continue; }
                let mut emit = |slots: &[i64], store: &Store, syms: &mut Interner, fresh: &mut [Fresh]| {
                    row.clear();
                    row.extend(rule.out.iter().map(|o| match o {
                        Term::Slot(s) => slots[*s],
                        Term::Const(c) => *c,
                        Term::Cat(a, b) => cat(syms, slots[*a], slots[*b]),
                    }));
                    if fresh[rule.head].n + store.rels[rule.head].n >= limits.cap { edge_full = Some(rule.head); return; }
                    fresh[rule.head].emitted += 1;
                    fresh[rule.head].offer(&row, &store.rels[rule.head]);
                };
                if !rule.has_edge { emit(&slots, store, syms, &mut fresh); continue; }
                key.clear();
                key.extend(rule.key.iter().map(|&s| slots[s]));
                if let Some(es) = rule.edges.get(&key[..]) {
                    for e in es {
                        for (&s, &v) in rule.ecols.iter().zip(e) { slots[s] = v; }
                        emit(&slots, store, syms, &mut fresh);
                    }
                }
            }
            fresh[rule.head].plan_close();
        }
        if let Some(h) = edge_full {
            let table = &store.rels[h].table;
            if !limits.cutting() { return Err(super::width::with_rules(super::width::too_wide(table, limits.cap), |t| vec![format!("an edge rule of {name} (head `{t}`)")])); }
            limits.note_cut_by(table, format!("an edge rule of {name}"));
        }
        // The run's memory watch said stop (decision 0462): the wave's rows are dropped and the run stops.
        if let Some(e) = limits.stop_error() {
            return Err(e);
        }
        waves += 1;
        seeded = true;
        let mut any = false;
        let mut lo_of = vec![0; nrels];
        let counting = crate::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_SPIKE_DERIVATIONS").is_some());
        for (r, f) in fresh.into_iter().enumerate() {
            let rel = &mut store.rels[r];
            let lo = rel.n;
            let emitted = f.emitted;
            let big = f.n >= SPANNED_ROWS;
            any |= { let _s = big.then(|| crate::code_rule_dsl::logic::profile::span(|| "a wave's rows settled (Fresh::settle)".into())); rel.push_fresh(f, gates_done.contains(&r)) };
            limits.note_rows(&rel.table, rel.n);
            if counting && emitted > 0 {
                crate::code_rule_dsl::logic::run::with_local(|all: &Derivations| {
                    let mut all = all.0.lock().unwrap();
                    let e = all.entry(rel.table.clone()).or_default();
                    e.0 += emitted;
                    e.1 += (rel.n - lo) as u64;
                });
            }
            lo_of[r] = lo;
            if !gates_done.contains(&r) { let hi = rel.n; let _s = (big && hi > lo).then(|| crate::code_rule_dsl::logic::profile::span(|| "a wave's rows indexed (set_delta)".into())); rel.set_delta(lo, hi); }
        }
        // A request relation that gained rows pauses the run before any gate opens: the caller answers them
        // (`pending`, `add`) and runs again. A gate opens only once no request is unanswered.
        if comp.requests.iter().any(|&(r, answered)| store.rels[r].n > answered) {
            for &r in &gates_done { let (lo, hi) = (lo_of[r], store.rels[r].n); store.rels[r].set_delta(lo, hi); }
            paused = true;
            break;
        }
        // Gates, lowest first: one whose quiet relations got nothing this wave, and whose earlier gates have nothing
        // left to pass, passes its source's new rows. Its `done` relation's delta is set after, so they are this
        // wave's rows.
        let mut busy = vec![false; gates.len()];
        for gi in 0..gates.len() {
            let g = &gates[gi];
            let n = g.src.map_or(1, |s| store.rels[s].n);
            let quiet = g.quiet.iter().all(|&r| store.rels[r].lo == store.rels[r].hi) && g.after.iter().all(|&a| !busy[a]);
            busy[gi] = n > g.passed;
            if !quiet || n <= g.passed { continue; }
            let lo = store.rels[g.done].n as u32;
            let mut from: Vec<u32> = Vec::new();
            for id in g.passed..n {
                let row: Vector<i64> = match g.src { Some(s) => store.rels[s].row(id).iter().copied().collect::<rerail_blocks::vector::Vector<_>>(), None => rerail_blocks::vector![0] };
                if store.rels[g.done].push(&row) {
                    any = true;
                    from.push(id as u32);
                }
            }
            // Its rows are its source's, in their order: the source's record carried as it is (AD-005).
            if let (Some(s), Some(&a), Some(&b)) = (g.src, from.first(), from.last()) && s != g.done {
                let ranges = store.rels[s].sorted.ranges(a, b + 1);
                closure::note_mapped(&mut store.rels[g.done], &ranges, lo, &from, Some);
            }
            gates[gi].passed = n;
        }
        for &r in &gates_done { let (lo, hi) = (lo_of[r], store.rels[r].n); store.rels[r].set_delta(lo, hi); }
        if device_fixed {
            for r in 0..nrels { let n = store.rels[r].n; store.rels[r].set_delta(n, n); }
            done = true;
            break;
        }
        // Quiet, with request rows held back: the caller is asked them again (`defer`).
        if !any && held_back { present = true; paused = true; break; }
        if !any { done = true; break; }
        if max_waves > 0 && waves >= max_waves { break; }
        if planning_counts.iter().any(|(r, before)| {
            let rel = &store.rels[*r];
            std::iter::once(rel.n).chain(rel.sketches.iter().map(Sketch::ndv)).zip(before)
                .any(|(now,then)| (*then == 0 && now > 0) || now as f64 > (*then).max(1) as f64 * crate::code_rule_dsl::logic::costs::PRICE_DRIFT)
        }) {
            if wave_trace { eprintln!("      {name}: return for planning after {waves} waves; delta statistics grew"); }
            break;
        }
    }
    comp.seeded = seeded;
    comp.presenting = present;
    comp.gates = gates;
    // A symbol a wave could not intern fails the run.
    cursor.check()?;
    symbols.read().unwrap().check()?;
    let solve = t0.elapsed();
    // The rows the form made, each return; the generic joins' are counted where their step counts are taken
    // (`step_counts`), once each.
    forms::account(form_name, name, form_rows, form_visits, 0);
    let per: Vec<String> = per.iter().map(|(t, n, c)| format!("{:.1}:{n}:{:.3}", t * 1e3, c * 1e3)).collect();
    if was_cut {
        return Ok(format!("0 {waves} {visits} {runs} {skips} {:.1} {:.1} {} 5", solve.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3, per.join(",")));
    }
    if paused {
        return Ok(format!("0 {waves} {visits} {runs} {skips} {:.1} {:.1} {} 2", solve.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3, per.join(",")));
    }
    if unplanned {
        return Ok(format!("0 {waves} {visits} {runs} {skips} {:.1} {:.1} {} 4", solve.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3, per.join(",")));
    }
    if !done {
        return Ok(format!("0 {waves} {visits} {runs} {skips} {:.1} {:.1} {} 0", solve.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3, per.join(",")));
    }
    comp.done = true;
    // The join lab's: what the stratum made, where its record is wanted (a captured launch's, or a replay's).
    if let Some(charge) = &charge && replay::wanted(stratum) {
        let store = comp.store.read().unwrap();
        let rels = store.rels.iter().map(|rel| {
            let rows = (0..rel.n).filter(|&i| !rel.dead(i as u32)).map(|i| (0..rel.k).map(|c| rel.value(i, c)).collect::<Vec<i64>>());
            let (n, d) = replay::digest(rows, &rel.types, &mut |v| cursor.name(v));
            (rel.table.replace(char::is_whitespace, "_"), n, d)
        }).collect();
        let record = replay::Record { stratum, name: name.replace(char::is_whitespace, "_"), cpu: charge.so_far(), rels };
        replay::done(&record).map_err(|e| err(format!("the join lab's record of {name}: {e}")))?;
    }
    let mut new_rows = 0usize;
    // `RERAIL_SETFIX_WRITE_BACK=0`: the rows are kept where they lie and counted, not inserted into their tables
    // (nothing after the stratum reads them through SQL: a measurement of the engine's own work).
    let write_back = write_back();
    if comp.write && !write_back {
        let store = comp.store.read().unwrap();
        new_rows = store.rels.iter().enumerate().filter(|(ri, _)| !comp.produced.contains(ri)).map(|(_, rel)| rel.n.saturating_sub(rel.stored)).sum();
    } else if comp.write {
        // Each relation's new rows into its table, `WRITE_ROWS` rows a statement: one statement of that many rows a
        // table, parsed once (cached) and bound again for each batch, its values read where they lie. (A statement of
        // as many rows as SQLite binds, made anew each batch, was mostly SQLite parsing its text: 13% of flow0's run.)
        const WRITE_ROWS: usize = 256;
        let store = comp.store.read().unwrap();
        let sql = conn.sql()?;
        for (ri, rel) in store.rels.iter().enumerate() {
            if comp.produced.contains(&ri) || rel.stored >= rel.n { continue; }
            let k = rel.k;
            let per = (32000 / k.max(1)).clamp(1, WRITE_ROWS);
            let insert = |m: usize| format!("INSERT INTO {} VALUES {}", crate::code_rule_dsl::logic::sql::table(&rel.table), vec![format!("({})", vec!["?"; k].join(", ")); m].join(", "));
            let values = |lo: usize, hi: usize| rusqlite::params_from_iter((lo..hi).flat_map(move |i| (0..k).map(move |c| rel.value(i, c))));
            let mut full = sql.prepare_cached(&insert(per))?;
            let mut id = rel.stored;
            while id < rel.n {
                let end = (id + per).min(rel.n);
                if end - id == per {
                    full.execute(values(id, end))?;
                } else {
                    sql.prepare_cached(&insert(end - id))?.execute(values(id, end))?;
                }
                new_rows += end - id;
                id = end;
            }
        }
    }
    Ok(format!("{new_rows} {waves} {visits} {runs} {skips} {:.1} {:.1} {} 1", solve.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3, per.join(",")))
}

/// A request's rows as its answerer reads them, where they lie (decision 0353 step 8): its relation's rows not yet
/// answered, read through a handle on its rows (`Rows::clone` shares them; a row the engine killed is skipped), then
/// the rows held back from an earlier answer (`defer`), or an answer's held-back rows asked again (`Asked::rows`),
/// which are rows the answers made.
/// An answer's rows of one relation (decision 0114), with the order they arrive in (AD-008): its runs, each ending
/// at a row and in order on its columns (none: no order known), as the answerer read them where they lay. They read as
/// the rows (`Deref`); nothing reorders them in place, so the runs stay true. `add` notes them as the rows land.
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Given {
    rows: Vec<Vector<i64>>,
    runs: Vec<(usize, Vec<usize>)>,
}

impl Given {
    /// Rows in no order known.
    pub fn new(rows: Vec<Vector<i64>>) -> Given {
        let n = rows.len();
        Given { rows, runs: if n == 0 { Vec::new() } else { vec![(n, Vec::new())] } }
    }
    /// Rows in order on `cols`, as their maker made or read them (debug builds check it).
    pub fn in_order(rows: Vec<Vector<i64>>, cols: Vec<usize>) -> Given {
        debug_assert!(rows.windows(2).all(|w| cols.iter().map(|&c| w[0][c]).le(cols.iter().map(|&c| w[1][c]))), "rows said in order on {cols:?} are not");
        let n = rows.len();
        Given { rows, runs: if n == 0 { Vec::new() } else { vec![(n, cols)] } }
    }
    /// `other`'s rows after these, its runs after these.
    pub fn append(&mut self, other: Given) {
        let at = self.rows.len();
        self.rows.extend(other.rows);
        self.runs.extend(other.runs.into_iter().map(|(e, c)| (e + at, c)));
    }
    /// A copy of the rows `keep` holds, in their order: each run keeps its order over the rows it keeps.
    pub fn filtered(&self, mut keep: impl FnMut(&Vector<i64>) -> bool) -> Given {
        let (mut rows, mut runs) = (Vec::new(), Vec::new());
        let mut from = 0;
        for (end, cols) in &self.runs {
            // copy: derived: an answer's rows of one request, out of the rows its callee made for every request.
            rows.extend(self.rows[from..*end].iter().filter(|r| keep(r)).cloned());
            from = *end;
            if runs.last().is_none_or(|r: &(usize, Vec<usize>)| r.0 < rows.len()) {
                runs.push((rows.len(), cols.clone()));
            }
        }
        Given { rows, runs }
    }
    /// Its runs: each `(lo, hi, cols)`, the rows `lo..hi` in order on `cols` (empty: none known).
    pub fn runs(&self) -> impl Iterator<Item = (usize, usize, &[usize])> + '_ {
        let mut lo = 0;
        self.runs.iter().map(move |(e, c)| {
            let r = (lo, *e, c.as_slice());
            lo = *e;
            r
        })
    }
    /// The rows, their order dropped.
    pub fn into_rows(self) -> Vec<Vector<i64>> {
        self.rows
    }
}

impl std::ops::Deref for Given {
    type Target = Vec<Vector<i64>>;
    fn deref(&self) -> &Vec<Vector<i64>> {
        &self.rows
    }
}

impl From<Vec<Vector<i64>>> for Given {
    fn from(rows: Vec<Vector<i64>>) -> Given {
        Given::new(rows)
    }
}

impl FromIterator<Vector<i64>> for Given {
    fn from_iter<I: IntoIterator<Item = Vector<i64>>>(it: I) -> Given {
        Given::new(it.into_iter().collect())
    }
}

impl IntoIterator for Given {
    type Item = Vector<i64>;
    type IntoIter = std::vec::IntoIter<Vector<i64>>;
    fn into_iter(self) -> Self::IntoIter {
        self.rows.into_iter()
    }
}

impl<'a> IntoIterator for &'a Given {
    type Item = &'a Vector<i64>;
    type IntoIter = std::slice::Iter<'a, Vector<i64>>;
    fn into_iter(self) -> Self::IntoIter {
        self.rows.iter()
    }
}

#[derive(Clone, Default)]
pub struct Asked {
    data: Option<(Rows, usize, AskedIds)>,
    /// A relation's live rows, read through it (`of_rel`).
    rel: Option<(Arc<InRel>, AskedIds)>,
    held: Vec<Vector<i64>>,
}

#[derive(Clone)]
enum AskedIds {
    Range(std::ops::Range<u32>),
    Ids(Vec<u32>),
}

impl Asked {
    /// Rows an answer made (its held-back keys, a test's).
    pub fn rows(held: Vec<Vector<i64>>) -> Asked {
        Asked { data: None, rel: None, held }
    }
    /// A relation's live rows, read through it where they lie (`InRel::value`: its own rows, or a view's source).
    pub fn of_rel(rel: &Arc<InRel>) -> Asked {
        let n = rel.len() as u32;
        let ids = if rel.ndead == 0 { AskedIds::Range(0..n) } else { AskedIds::Ids((0..n).filter(|&id| !is_dead(&rel.dead, id)).collect()) };
        Asked { data: None, rel: Some((Arc::clone(rel), ids)), held: Vec::new() }
    }
    pub fn len(&self) -> usize {
        let count = |ids: &AskedIds| match ids {
            AskedIds::Range(r) => r.len(),
            AskedIds::Ids(ids) => ids.len(),
        };
        self.data.as_ref().map_or(0, |d| count(&d.2)) + self.rel.as_ref().map_or(0, |r| count(&r.1)) + self.held.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// Each row, in order: the relation's, then those held.
    pub fn iter(&self) -> impl Iterator<Item = Row> + '_ {
        let own: Box<dyn Iterator<Item = Row> + '_> = match &self.data {
            None => Box::new(std::iter::empty()),
            Some((rows, k, AskedIds::Range(r))) => Box::new(r.clone().map(move |id| rows.row(id, *k))),
            Some((rows, k, AskedIds::Ids(ids))) => Box::new(ids.iter().map(move |&id| rows.row(id, *k))),
        };
        let through: Box<dyn Iterator<Item = Row> + '_> = match &self.rel {
            None => Box::new(std::iter::empty()),
            Some((rel, ids)) => {
                let row = move |id: u32| Row::from_fn(rel.k, |c| rel.value(id as usize, c));
                match ids {
                    AskedIds::Range(r) => Box::new(r.clone().map(row)),
                    AskedIds::Ids(ids) => Box::new(ids.iter().map(move |&id| row(id))),
                }
            }
        };
        own.chain(through).chain(self.held.iter().map(|r| Row::of(r)))
    }
    /// Its row `i` (`iter`'s order).
    pub fn row(&self, mut i: usize) -> Row {
        let at = |ids: &AskedIds, i: usize| match ids {
            AskedIds::Range(r) => (i < r.len()).then(|| r.start + i as u32),
            AskedIds::Ids(ids) => ids.get(i).copied(),
        };
        let count = |ids: &AskedIds| match ids {
            AskedIds::Range(r) => r.len(),
            AskedIds::Ids(ids) => ids.len(),
        };
        if let Some((rows, k, ids)) = &self.data {
            if let Some(id) = at(ids, i) {
                return rows.row(id, *k);
            }
            i -= count(ids);
        }
        if let Some((rel, ids)) = &self.rel {
            if let Some(id) = at(ids, i) {
                return Row::from_fn(rel.k, |c| rel.value(id as usize, c));
            }
            i -= count(ids);
        }
        Row::of(&self.held[i])
    }
    /// Its rows as rows of their own: for a test's answerer, which keeps what it was asked.
    pub fn to_vec(&self) -> Vec<Vector<i64>> {
        self.iter().map(|r| r.iter().copied().collect()).collect()
    }
}

/// The request rows not yet answered, per request relation (its table), now counted as answered: read where they lie
/// (`Asked`), nothing copied.
pub fn pending(conn: impl Scoped, name: &str) -> Result<Vec<(String, Asked)>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let mut comp = comp.lock().unwrap();
    let store = Arc::clone(&comp.store);
    let store = store.read().unwrap();
    let mut out: Vec<(String, Asked)> = Vec::new();
    for (r, answered) in &mut comp.requests {
        let rel = &store.rels[*r];
        if rel.n > *answered {
            let range = *answered as u32..rel.n as u32;
            let ids = if (range.clone()).any(|i| rel.dead(i)) { AskedIds::Ids(range.filter(|&i| !rel.dead(i)).collect()) } else { AskedIds::Range(range) };
            out.push((rel.table.clone(), Asked { data: Some((rel.data.clone(), rel.k, ids)), rel: None, held: Vec::new() }));
            *answered = rel.n;
        }
    }
    // Quiet with rows held back: those rows, asked again.
    if std::mem::take(&mut comp.presenting) {
        for (r, rows) in std::mem::take(&mut comp.deferred) {
            let table = store.rels[r].table.clone();
            match out.iter_mut().find(|(t, _)| *t == table) {
                Some((_, got)) => got.held.extend(rows),
                None => out.push((table, Asked::rows(rows))),
            }
        }
    }
    Ok(out)
}

/// Holds back request rows the caller does not answer yet (a load past the budget's current level, decision 0145):
/// they are asked again once the run is otherwise quiet. Until then they are as rows not yet asked.
pub fn defer(conn: impl Scoped, name: &str, table: &str, rows: Vec<Vector<i64>>) -> Result<()> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let mut comp = comp.lock().unwrap();
    let r = comp.store.read().unwrap().rels.iter().position(|rel| rel.table == table).ok_or_else(|| err(format!("{name}: no relation {table}")))?;
    if !comp.requests.iter().any(|(q, _)| *q == r) { return Err(err(format!("{name}: {table} is not a request"))); }
    if !rows.is_empty() { comp.deferred.push((r, rows)); }
    Ok(())
}

/// Adds an answer's rows to a produced relation (by table), as its delta for the next wave: once per relation per
/// pause. Returns how many were new.
pub fn add(conn: &Connection, name: &str, table: &str, rows: &Given) -> Result<usize> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let mut store = comp.store.write().unwrap();
    let r = store.rels.iter().position(|rel| rel.table == table).ok_or_else(|| err(format!("{name}: no relation {table}")))?;
    if !comp.produced.contains(&r) { return Err(err(format!("{name}: {table} is not a produced relation"))); }
    let rel = &mut store.rels[r];
    if rel.lo != rel.hi { return Err(err(format!("{name}: {table} was added to twice in one pause"))); }
    let lo = rel.n;
    rel.reserve(rows.len());
    // Each run of the answer's rows lands in its order, noted as it lands (AD-008): the rows it keeps (a row held
    // already is not pushed) keep it.
    let mut new = 0;
    for (a, b, cols) in rows.runs() {
        let from = rel.n as u32;
        new += rows[a..b].iter().filter(|row| rel.push(row)).count();
        let to = rel.n as u32;
        if !cols.is_empty() && from < to {
            let cols: Vector<usize> = cols.iter().copied().collect();
            rel.sorted.note(&rel.data, rel.k, &cols, from, to);
        }
    }
    let hi = rel.n;
    rel.set_delta(lo, hi);
    Ok(new)
}

/// Live statistics of a component's relations, one line per relation in spec order: its row count, then each
/// column's distinct count (its hash index's key count), then each column's sum of squared posting lengths (the
/// skew: sum/rows is the expected postings of a row's value, the planner's `fan`). What the planner lacks for a relation still being derived.
pub fn stats(conn: &Connection, name: &str) -> Result<String> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let syms = store.syms.read().unwrap();
    Ok(store.rels.iter().map(|r| {
        if probed::on() { probed::note(&format!("{} [stats]", r.table), std::iter::empty()); }
        let cols = &r.sketches;
        let mut line = std::iter::once(r.n).chain(cols.iter().map(Sketch::ndv))
            .chain(cols.iter().map(|sk| sk.sq() as usize))
            .map(|n| n.to_string()).collect::<Vec<_>>().join(" ");
        // Each value's postings while the bounded histogram remains exact, as `|col:hexvalue=n,..`: a
        // constant there is priced exactly, as stat_val prices an input's.
        for (c, sk) in cols.iter().enumerate() {
            let Some(small) = sk.exact_counts() else { continue };
            let vals: Vec<String> = small.iter().map(|&[v, n]| {
                let text = if r.types[c] == b's' { syms.name(v) } else { v.to_string() };
                format!("{}={}", rerail_prof::code_rule_dsl::prof::lower_hex(text.as_bytes()), n)
            }).collect();
            line.push_str(&format!(" |{c}:{}", vals.join(",")));
        }
        line
    }).collect::<Vec<_>>().join("\n"))
}

/// A fused filter over an input relation that a device can run alone (`scans`): its row program, its inputs, its
/// atom's gathered rows, its parameters, and the rows the CPU passes with the CPU it took.
pub struct ScanCase {
    pub rule: String,
    pub program: rerail_compiler::block::BlockProgram,
    pub inputs: Vec<rowcode::Word>,
    pub gathered: Vec<(usize, Vector<i64>)>,
    pub params: Vector<i64>,
    pub passed: Vector<u32>,
    pub cpu_seconds: f64,
}

/// Each fused filter of an open component's rules whose atom reads an input relation with constant keys and whose
/// parameters are constants: the whole of what it filters is known before the run, so a device scan of it can be
/// checked against the CPU's (the relational lab).
pub fn scans(conn: &Connection, name: &str) -> Result<Vec<ScanCase>> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let mut out = Vec::new();
    let rules = comp.probes.iter().enumerate().flat_map(|(p, probe)| {
        let body = match &probe.body { Body::Join(j) => Some((format!("probe{p}"), &**j)), Body::Sql(_) | Body::Unplanned => None };
        body.into_iter().chain(probe.whole.as_ref().map(|j| (format!("probe{p}.whole"), j)))
    });
    for (label, j) in rules {
        for i in 0..j.steps.len() {
            let Some(f) = j.fused_at(i) else { continue };
            // A device runs a scan's program alone: no input asked, no call.
            if !f.tests.is_empty() || !f.calls.is_empty() { continue; }
            let Step::Atom { src: src @ Src::In(..), keys, tests, .. } = &j.steps[i] else { continue };
            if keys.iter().any(|(_, k)| matches!(k, Key::Slot(_))) || f.params.iter().any(|p| matches!(p.key, Key::Slot(_))) { continue; }
            let key: Vector<i64> = keys.iter().map(|&(_, k)| match k { Key::Const(c) => c, Key::Slot(_) => unreachable!("constants") }).collect();
            let Src::In(rel, _) = src else { unreachable!("an input") };
            let rel = j.bound(rel);
            // Every row, its keys checked (the index finds the same ones).
            let keep: Vector<u32> = (0..rel.len() as u32).filter(|&id| !is_dead(&rel.dead, id)).filter(|&id| {
                let row = rel.at(id as usize).read();
                keys.iter().zip(&key).all(|(&(c, _), &v)| row.at(c) == v) && tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0))
            }).collect();
            let gathered: Vec<(usize, Vector<i64>)> = f.gather.iter().map(|&(_, c)| (c, keep.iter().map(|&id| rel.at(id as usize).read().at(c)).collect())).collect();
            let params: Vector<i64> = f.params.iter().map(|p| { let Key::Const(v) = p.key else { unreachable!("constants") }; if p.doc { j.document(v) } else { v } }).collect();
            // The CPU: the chunks as the run takes them.
            let c0 = thread_cpu();
            let mut s = rowcode::Scratch { columns: vec![rerail_blocks::vector::Vector::new(); f.columns.len()], params: params.clone(), cells: j.cells.clone(), ..Default::default() };
            let mut passed = rerail_blocks::vector::Vector::new();
            for start in (0..keep.len()).step_by(rowcode::CHUNK) {
                let end = (start + rowcode::CHUNK).min(keep.len());
                for (g, (_, col)) in f.gather.iter().zip(&gathered) {
                    s.columns[g.0].clear();
                    s.columns[g.0].extend_from_slice(&col[start..end]);
                }
                s.rows = end - start;
                let words = f.run(&mut s, |_, _| {}, |_| unreachable!("no test"), |_, _, _, _, _| unreachable!("no test"));
                for (w, &word) in words.iter().enumerate() {
                    let mut m = word;
                    while m != 0 { passed.push((start + 64 * w + m.trailing_zeros() as usize) as u32); m &= m - 1; }
                }
            }
            let cpu_seconds = thread_cpu() - c0;
            out.push(ScanCase { rule: format!("{label} step {i}"), program: f.program.clone(), inputs: f.columns.clone(), gathered, params, passed, cpu_seconds });
        }
    }
    Ok(out)
}

/// Two atoms of a rule over input relations, the second's keys all bound by the first (`tiles`): the first's rows (its
/// constant keys checked) by the columns the second's keys read, the second's rows by its key columns, and the pairs
/// a CPU hash join gives (left row, right row id) with the CPU it took.
pub struct TileCase {
    pub rule: String,
    pub left: Vec<Vector<i64>>,
    pub right: Vec<Vector<i64>>,
    pub right_ids: Vector<u32>,
    /// The right side's identity: its relation, key columns and column tests (one sort serves every case of it).
    pub right_key: String,
    /// Whether each key holds symbols.
    pub symbols: Vec<bool>,
    pub pairs: rerail_blocks::vector::Vector<[u32; 2]>,
    pub cpu_seconds: f64,
}

/// Each rule's first two steps when both are atoms over input relations and the second's keys are slots the first
/// binds: a join whose whole input is known before the run (the relational lab's `tile`).
pub fn tiles(conn: &Connection, name: &str) -> Result<Vec<TileCase>> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let mut out = Vec::new();
    let rules = comp.probes.iter().enumerate().flat_map(|(p, probe)| {
        let body = match &probe.body { Body::Join(j) => Some((format!("probe{p}"), &**j)), Body::Sql(_) | Body::Unplanned => None };
        body.into_iter().chain(probe.whole.as_ref().map(|j| (format!("probe{p}.whole"), j)))
    });
    for (label, j) in rules {
        let (Some(Step::Atom { src: Src::In(a, _), neg: false, keys: ak, binds, tests: at }), Some(Step::Atom { src: Src::In(b, _), neg: false, keys: bk, tests: bt, .. })) = (j.steps.first(), j.steps.get(1)) else { continue };
        let (a, b) = (j.bound(a), j.bound(b));
        if bk.is_empty() || ak.iter().any(|(_, k)| matches!(k, Key::Slot(_))) { continue; }
        let Some(lcols) = bk.iter().map(|&(_, k)| match k { Key::Slot(s) => binds.iter().find(|b| b.1 == s).map(|b| b.0), Key::Const(_) => None }).collect::<Option<rerail_blocks::vector::Vector<usize>>>() else { continue };
        let rcols: Vector<usize> = bk.iter().map(|&(c, _)| c).collect();
        let akey: Vec<(usize, i64)> = ak.iter().map(|&(c, k)| (c, match k { Key::Const(v) => v, Key::Slot(_) => unreachable!("constants") })).collect();
        let lrows: Vector<u32> = (0..a.len() as u32).filter(|&id| !is_dead(&a.dead, id)).filter(|&id| {
            let row = a.at(id as usize).read();
            akey.iter().all(|&(c, v)| row.at(c) == v) && at.iter().all(|&(c, c0)| row.at(c) == row.at(c0))
        }).collect();
        let right_ids: Vector<u32> = (0..b.len() as u32).filter(|&id| !is_dead(&b.dead, id)).filter(|&id| {
            let row = b.at(id as usize).read();
            bt.iter().all(|&(c, c0)| row.at(c) == row.at(c0))
        }).collect();
        let left: Vec<Vector<i64>> = lcols.iter().map(|&c| lrows.iter().map(|&id| a.at(id as usize).read().at(c)).collect()).collect();
        let right: Vec<Vector<i64>> = rcols.iter().map(|&c| right_ids.iter().map(|&id| b.at(id as usize).read().at(c)).collect()).collect();
        // The CPU: a hash join, built on the right and probed by each left row.
        let c0 = thread_cpu();
        let mut table: HashMap<Vector<i64>, Vector<u32>> = HashMap::default();
        for r in 0..right_ids.len() { table.entry(right.iter().map(|c| c[r]).collect()).or_default().push(r as u32); }
        let mut pairs = Vector::new();
        let mut key = Vector::new();
        for l in 0..lrows.len() {
            key.clear();
            key.extend(left.iter().map(|c| c[l]));
            if let Some(rs) = table.get(&key) { pairs.extend(rs.iter().map(|&r| [l as u32, r])); }
        }
        let cpu_seconds = thread_cpu() - c0;
        let symbols = rcols.iter().map(|&c| b.types.get(c) == Some(&b's')).collect();
        let right_key = format!("{:p} {rcols:?} {bt:?}", Arc::as_ptr(b));
        out.push(TileCase { rule: label, left, right, right_ids, right_key, symbols, pairs, cpu_seconds });
    }
    Ok(out)
}

/// `set_fixpoint_steps(name)`: per probe line (spec order), its join steps' "in:out" counts since the last call,
/// comma-separated (empty for a SQL probe); the counts restart.
/// Per probe (spec order), its join steps' (in, out) binding counts since the last call (empty for a SQL probe); the
/// counts restart.
/// The design's S5: step `i` is a min or max of column `c` over a group, bound to slot `out`, and step `i + 1`
/// joins the same relation back at it: positive, keyed by the group's keys and `c` at `out`, its rows tested by
/// all of the group's tests. That step's rows are then the group's rows at the extreme, which step `i` read
/// already: it binds them from those rows, with no probe of its own. `RERAIL_SHAPE_LATEST=off` turns it off.
fn back_at_extreme(j: &JoinRule, i: usize) -> bool {
    let (Some(Step::Scalar { src, keys, tests, col: Some(c), kind, out, bag, bound, .. }), Some(Step::Atom { src: s2, neg: false, keys: k2, tests: t2, .. })) = (j.steps.get(i), j.steps.get(i + 1)) else { return false };
    if !matches!(kind, ScalarKind::Max | ScalarKind::Min) || (bound.is_none() && bag.is_some()) {
        return false;
    }
    if std::env::var("RERAIL_SHAPE_LATEST").is_ok_and(|v| v == "off") {
        return false;
    }
    let same = match (src, s2) {
        (Src::In(r1, x1), Src::In(r2, x2)) => Arc::ptr_eq(j.src_in(r1, x1).0, j.src_in(r2, x2).0),
        (Src::Full(a), Src::Full(b)) => a == b,
        _ => false,
    };
    let key_eq = |a: &Key, b: &Key| match (a, b) {
        (Key::Slot(x), Key::Slot(y)) => x == y,
        (Key::Const(x), Key::Const(y)) => x == y,
        _ => false,
    };
    same && k2.iter().any(|(kc, k)| kc == c && matches!(k, Key::Slot(o) if o == out))
        && keys.iter().all(|(kc, k)| k2.iter().any(|(c2, k2)| c2 == kc && key_eq(k, k2)))
        && tests.iter().all(|t| t2.iter().any(|u| u == t))
}

/// Per probe, per plan step, whether it is walked as no step of its own (`JoinRule::plan_unwalked`): its plan's, not a
/// run's, so read as often as asked.
pub fn unwalked_steps(conn: impl Scoped, name: &str) -> Result<Vec<Vec<bool>>> {
    let comp = component(conn.db(), name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body { Body::Join(j) => j.plan_unwalked(), Body::Sql(_) | Body::Unplanned => Vec::new() }).collect())
}

/// Names every column the component `name` and its connection's input relations hold for the read census
/// (`rerail_blocks::col::reads`, `RERAIL_COUNT_READS`): the relation's table (an input's, its SQL's last word) and the
/// column. Called at a run's end, before `close`.
#[cfg(any(test, feature = "test-hooks"))]
pub fn name_reads(conn: impl Scoped, name: &str) -> Result<()> {
    let on = on(conn);
    let name_rows = |rows: &Rows, what: &str| {
        rows.each_part_rows(|r| {
            for c in 0..r.ncols as usize {
                rerail_blocks::col::reads::name_col(r.col(c) as *const _ as usize, what, c);
            }
        });
    };
    if let Ok(comp) = component_in(&on, name) {
        let comp = comp.lock().unwrap();
        let store = comp.store.read().unwrap();
        for rel in &store.rels {
            name_rows(&rel.data, &rel.table);
        }
    }
    for (key, rel) in on.inputs.lock().iter() {
        let table = key.sql.split(|c: char| c.is_whitespace() || c == '"' || c == '`').filter(|w| !w.is_empty()).last().unwrap_or("?");
        name_rows(&rel.rows, &format!("input {table}"));
    }
    for (table, rel) in on.derived.lock().iter() {
        name_rows(&rel.rows, &format!("derived {table}"));
    }
    Ok(())
}

pub fn step_counts(conn: impl Scoped, name: &str) -> Result<Vec<Vec<(i64, i64)>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let (mut generic, mut latest) = (0u64, 0u64);
    let out = comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => {
            let c: Vec<(u64, u64)> = j.counts.iter().map(|[a, b]| (a.replace(0), b.replace(0))).collect();
            access::observe(j, &c);
            // A min or max joined back at its extreme (the design's S5): the join back's rows are the fused step's.
            let back: u64 = (0..j.steps.len()).filter(|&i| back_at_extreme(j, i)).map(|i| c.get(i + 1).map_or(0, |x| x.1)).sum();
            latest += back;
            generic += c.iter().map(|(_, b)| b).sum::<u64>() - back;
            j.plan_counts(&c).into_iter().map(|(a, b)| (a as i64, b as i64)).collect()
        }
        Body::Sql(_) | Body::Unplanned => Vec::new(),
    }).collect();
    forms::account("latest", name, latest, 0, 0);
    // The rows the generic joins' steps made since the last call (their out bindings), under the component's form.
    let form = comp.form.as_ref().map(|f| f.name()).or_else(|| comp.waiting.as_ref().map(|(f, _)| f.name())).unwrap_or("");
    forms::account(form, name, 0, 0, generic);
    Ok(out)
}

/// What a stratum waits for before it runs (decision 0730), each an item built once by whoever takes it:
/// - the indexes its membership steps' use so far in the run pays for, on the relations `reads` that the run holds
///   (decision 0706 step 1);
/// - the count tables its count reads `wants` that an earlier chunk found worth building (decision 0095 §5);
/// - the indexes its seed joins `specs` probe their relations by, as the device would compile them (decision 0707),
///   where the strata run on the device (`device`).
///
/// Made from the connection's scope alone (its data: the derived relations, the bound sources, the memoized symbols;
/// no SQL), so on any thread: a job of the stream, beside the strata (decision 0730). Built off it too.
pub fn ahead_items(conn: impl Scoped, reads: &std::collections::BTreeSet<String>, wants: &std::collections::BTreeSet<(String, Vector<usize>)>, specs: &[&Join], device: bool) -> Result<Vec<crate::code_rule_dsl::logic::device::Ahead>> {
    let conn = conn.db();
    let on = on(conn);
    let mut items = access::items(reads, |name| on.derived.lock().get(name).cloned(), |name| crate::code_rule_dsl::facts::vtab::bound_source(conn, name));
    items.extend(table::items(wants, |name| on.derived.lock().get(name).cloned()));
    if !device {
        return Ok(items);
    }
    let Some(dev) = solver().filter(|d| d.join_available()) else { return Ok(items) };
    if specs.is_empty() {
        return Ok(items);
    }
    let symbols = symbols(conn)?;
    let mut syms = Interner::for_loading(&symbols);
    let plans: Vec<JoinPlan> = specs.iter().filter_map(|spec| {
        let j = join_rule(conn, spec, &mut syms).ok()?;
        // No own texts: the plan's head is not read (`usize::MAX`).
        dev.compile_join(&j, &spec.to_text(), &[], &[], usize::MAX).ok()
    }).collect();
    items.extend(dev.index_items(&plans.iter().collect::<Vec<_>>()).map_err(err)?);
    Ok(items)
}

/// Per probe (spec order), its whole plan's join steps' (in, out) binding counts since the last call (`step_counts`
/// reads the probe's own join alone): empty for a probe with none. The counts restart. A whole plan's work is kept
/// under its own key (decision 0122): without it every whole plan read as never run, and was priced again.
pub fn whole_step_counts(conn: impl Scoped, name: &str) -> Result<Vec<Vec<(i64, i64)>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.whole {
        Some(j) => {
            let c: Vec<(u64, u64)> = j.counts.iter().map(|[a, b]| (a.replace(0), b.replace(0))).collect();
            j.plan_counts(&c).into_iter().map(|(a, b)| (a as i64, b as i64)).collect()
        }
        None => Vec::new(),
    }).collect())
}

/// Marks probe lines `lines` of component `name` as wanting a whole plan, made when it is due (`ProbeRule::whole_due`),
/// or (`due` false) as wanting none.
pub fn wholes_due(conn: impl Scoped, name: &str, lines: &[usize], due: bool) -> Result<()> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    for &i in lines {
        let p = comp.probes.get(i).ok_or_else(|| err(format!("no probe {i} of {name}")))?;
        if p.delta == SEED {
            return Err(err(format!("probe {i} of {name} is a seed: it has no whole plan")));
        }
        p.whole_due.set(due);
    }
    Ok(())
}

/// The probe lines of component `name` whose whole plan is due now: wanted, and its delta's rows from its relation's
/// first.
pub fn wholes_pending(conn: impl Scoped, name: &str) -> Result<Vec<usize>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let s = comp.store.read().unwrap();
    Ok(comp.probes.iter().enumerate().filter(|(_, p)| p.whole_due.get() && p.delta != SEED && s.rels[p.delta].lo == 0 && s.rels[p.delta].lo < s.rels[p.delta].hi).map(|(i, _)| i).collect())
}

/// The declared keys (`key` lines, decision 0361 step 6) a second row broke in component `name`'s relations since the
/// last call: each relation's place in the spec and the key's columns. Taken: each is reported once.
pub fn key_breaks(conn: impl Scoped, name: &str) -> Result<Vec<(usize, Vector<usize>)>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let mut store = comp.store.write().unwrap();
    Ok(store.rels.iter_mut().enumerate().flat_map(|(i, r)| std::mem::take(&mut r.broke).into_iter().map(move |c| (i, c))).collect())
}

/// The maintain mode's lines of component `name` (decision 0364 stage 3): its removal joins, its checked adds and its
/// rechecks, each in spec order, with each one's steps' (in, out) binding counts by plan step since the last call (as
/// `step_counts`'s); the counts restart. Their work, for the next run's planning budget (Q208).
pub fn maint_step_counts(conn: impl Scoped, name: &str) -> Result<[Vec<Vec<(i64, i64)>>; 3]> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let of = |js: &[(usize, JoinRule)]| -> Vec<Vec<(i64, i64)>> {
        js.iter().map(|(_, j)| {
            let c: Vec<(u64, u64)> = j.counts.iter().map(|[a, b]| (a.replace(0), b.replace(0))).collect();
            j.plan_counts(&c).into_iter().map(|(a, b)| (a as i64, b as i64)).collect()
        }).collect()
    };
    Ok([of(&comp.maint.removes), of(&comp.maint.adds), of(&comp.maint.rechecks)])
}

/// The drivers of component `name`'s maintain mode (a recursive component's, decision 0364 §2): per driver, the probe
/// it is made from (its index in `step_counts`'s list) and its steps' (in, out) binding counts by its own plan steps
/// since the last call; the counts restart. A driver runs its probe's order less the delta atom, so its work is
/// that probe's kept plan's, for the next run's planning budget (Q208).
pub fn driver_step_counts(conn: impl Scoped, name: &str) -> Result<Vec<(usize, Vec<(i64, i64)>)>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.maint.drivers.iter().map(|(_, _, j, _, probe)| {
        let c: Vec<(u64, u64)> = j.counts.iter().map(|[a, b]| (a.replace(0), b.replace(0))).collect();
        (*probe, j.plan_counts(&c).into_iter().map(|(a, b)| (a as i64, b as i64)).collect())
    }).collect())
}

/// Profiled: per probe of component `name`, its plan steps' CPU seconds since the last call, and last its head's
/// (its computed terms and rows made: `JoinRule::step_ns`, `plan_cpu`); the clocks restart. Taken when `step_counts` is, so the two cover the same walks.
pub fn step_cpu(conn: impl Scoped, name: &str) -> Result<Vec<Vector<f64>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => {
            let c: Vector<f64> = j.step_ns.iter().map(|c| c.replace(0) as f64 / 1e9).collect();
            let shapes: Vec<Vec<u64>> = j.shapes.iter().map(|s| s.iter().map(|c| c.replace(0)).collect()).collect();
            if shapes.iter().any(|s| s.iter().any(|&x| x > 0)) {
                crate::code_rule_dsl::logic::profile::native_shapes(format!("{name}: {}", shape_key(j)), &shapes);
            }
            j.plan_cpu(&c)
        }
        Body::Sql(_) | Body::Unplanned => rerail_blocks::vector::Vector::new(),
    }).collect())
}

/// One join's steps as a profile reads them (`step_profile`): its head and steps, its last class run's parts (none,
/// walked), and per step its rows in and out, CPU nanoseconds (`JoinRule::step_ns`; last, the head's rows made) and
/// lookups (`LOOKUPS`).
pub struct JoinSteps {
    pub head: String,
    pub delta: Option<usize>,
    pub steps: Vec<String>,
    pub parts: Vec<(&'static str, usize, usize)>,
    /// Classes on, why it walked (no parts): its last run's reason.
    pub walked: Option<&'static str>,
    pub rows: Vec<[u64; 2]>,
    pub ns: Vec<u64>,
    pub lookups: Vec<[u64; LOOKUPS]>,
}

/// Profiled: each join of component `name` (its probes', their whole plans', its drivers'), its steps' counts, CPU
/// and lookups since the last call (`JoinSteps`), which restart. Not with `steps` or `step_cpu`, which take them too.
pub fn step_profile(conn: impl Scoped, name: &str) -> Result<Vec<JoinSteps>> {
    let comp = component(conn.db(), name)?;
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let table = |h: usize| store.rels.get(h).map_or_else(|| format!("r{h}"), |r| r.table.to_string());
    let of = |j: &JoinRule, head: String, delta: Option<usize>| JoinSteps {
        head,
        delta,
        steps: j.steps.iter().map(shape_token).collect(),
        parts: std::mem::take(&mut *j.class_parts.lock().unwrap()),
        walked: j.walk_why.lock().unwrap().take(),
        rows: j.counts.iter().map(|[a, b]| [a.replace(0), b.replace(0)]).collect(),
        ns: j.step_ns.iter().map(|c| c.replace(0)).collect(),
        lookups: j.step_lookups.iter().map(|l| std::array::from_fn(|k| l[k].replace(0))).collect(),
    };
    let mut out = Vec::new();
    for p in &comp.probes {
        if let Body::Join(j) = &p.body {
            out.push(of(j, table(p.head), Some(p.delta)));
        }
        if let Some(j) = &p.whole {
            out.push(of(j, table(p.head), None));
        }
    }
    for (head, _, j, _, _) in &comp.maint.drivers {
        out.push(of(j, table(*head), None));
    }
    Ok(out)
}

/// SPIKE (join shapes): per probe of component `name`, by plan step (as `step_counts`'s), the shape of the step made
/// first for it (`shape_token`); empty for a probe that is not a join.
pub fn step_shapes(conn: impl Scoped, name: &str) -> Result<Vec<Vec<String>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => (0..j.plan_steps).map(|k| j.step_of(k).map_or_else(|| "-".to_owned(), |s| shape_token(&j.steps[s]))).collect(),
        Body::Sql(_) | Body::Unplanned => Vec::new(),
    }).collect())
}

/// SPIKE (join shapes): a step's kind as a shape names it: an atom's source (`in` an input relation, `full` a computed
/// one, `delta`, `multi`), its access (`scan`: no key; `probeN`: N key columns; `exists`: binds nothing, a semi-join;
/// `neg`) and its binds and tests (`bN`, `tN`); any other step by its kind.
fn shape_token(s: &Step) -> String {
    let src_of = |src: &Src| match src { Src::In(..) => "in", Src::Full(_) => "full", Src::Delta(_) => "delta", Src::FullMulti(..) => "multi" };
    match s {
        Step::Atom { src, neg, keys, binds, tests } => {
            let mode = if *neg { "neg".to_owned() } else if keys.is_empty() { "scan".to_owned() } else { format!("probe{}", keys.len()) };
            let ex = if !*neg && binds.is_empty() { "-exists" } else { "" };
            format!("{}:{mode}{ex}:b{}t{}", src_of(src), binds.len(), tests.len())
        }
        Step::StrJoin { src, keys, .. } => format!("strjoin:{}:probe{}", src_of(src), keys.len()),
        Step::Scalar { src, keys, .. } => format!("scalar:{}:probe{}", src_of(src), keys.len()),
        Step::Func { name, bind, .. } => format!("func:{name}{}", if *bind { ":bind" } else { "" }),
        Step::Test { op, .. } => format!("test:{op}"),
        Step::Unused { .. } => "unused".to_owned(),
        Step::Cat { .. } => "cat".to_owned(),
        Step::Split { .. } => "split".to_owned(),
        Step::Eq { .. } => "eq".to_owned(),
        Step::Lt { .. } => "lt".to_owned(),
        Step::Let { .. } => "let".to_owned(),
        Step::Ne { .. } => "ne".to_owned(),
        Step::Doc { .. } => "doc".to_owned(),
        Step::DocOf { .. } => "docof".to_owned(),
        Step::In { .. } => "inset".to_owned(),
    }
}

/// A join's steps in full, one a line, then its probe flags and head: what a shape's naming reads of it (the
/// "Drop-in Join Classes" shape map's account of a rule the two sites name differently).
pub fn rule_detail(j: &JoinRule) -> String {
    let k = |k: &Key| match k { Key::Slot(s) => format!("s{s}"), Key::Const(c) => format!("#{c}") };
    let ks = |v: &[(usize, Key)]| v.iter().map(|(c, x)| format!("{c}={}", k(x))).collect::<Vec<_>>().join(" ");
    let pairs = |v: &[(usize, usize)]| v.iter().map(|(a, b)| format!("{a}:{b}")).collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for (i, st) in j.steps.iter().enumerate() {
        let line = match st {
            Step::Atom { keys, binds, tests, .. } => format!("{} keys[{}] binds[{}] tests[{}]", shape_token(st), ks(keys), pairs(binds), pairs(tests)),
            Step::Func { name, args, out, bind, texts, kept, .. } => format!("func {name}({}) -> s{out} bind={bind} nodes={} kept={kept:?}", args.iter().map(k).collect::<Vec<_>>().join(","), texts.is_some()),
            Step::Cat { out, a, b, bind } => format!("cat {} {} -> s{out} bind={bind}", k(a), k(b)),
            Step::Test { op, s, p, matcher, want, .. } => format!("test {op} {} {} matcher={} want={want}", k(s), k(p), matcher.is_some()),
            Step::Eq { a, b } => format!("eq {} {}", k(a), k(b)),
            Step::Ne { a, b } => format!("ne {} {}", k(a), k(b)),
            Step::Lt { a, b, or_eq } => format!("lt {} {} or_eq={or_eq}", k(a), k(b)),
            Step::Let { a, b } => format!("let s{a} = {}", k(b)),
            Step::DocOf { out, n, bind } => format!("docof {} -> s{out} bind={bind}", k(n)),
            Step::Doc { a, b, eq } => format!("doc {} {} eq={eq}", k(a), k(b)),
            Step::Scalar { keys, col, out, bind, .. } => format!("{} keys[{}] col={col:?} -> s{out} bind={bind}", shape_token(st), ks(keys)),
            _ => shape_token(st),
        };
        out.push_str(&format!("  {i}: {line} probe={:#x}\n", j.probes.get(i).copied().unwrap_or(0)));
    }
    let head = j.out.iter().map(|t| match t { Term::Slot(s) => format!("s{s}"), Term::Const(c) => format!("#{c}"), Term::Cat(a, b) => format!("cat(s{a},s{b})") }).collect::<Vec<_>>().join(", ");
    out.push_str(&format!("  head ({head}) nslots {}\n", j.nslots));
    out
}

/// Per probe of component `name`, by plan step (as `step_counts`'s), whether the CPU's probe there reads only the
/// range of its index that later comparisons bound (`ranges`, Q245 item 5): its rows out are then fewer than a
/// probe's that reads every row of its key (the device's), from the same bindings. A probe that is not a join: none.
pub fn step_ranged(conn: impl Scoped, name: &str) -> Result<Vec<Vec<bool>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => {
            let mut by = vec![false; j.plan_steps];
            for (i, r) in j.ranges.iter().enumerate() {
                if let (Some(_), Some(&at)) = (r, j.from.get(i)) && at < by.len() {
                    by[at] = true;
                }
            }
            by
        }
        Body::Sql(_) | Body::Unplanned => Vec::new(),
    }).collect())
}

/// Per probe of component `name`, the first step past the one that binds its head's slots (`tail`): from it on, the
/// CPU's walk counts one witness (decision 0229) and the device's stages every row (decision 0277), so the two
/// counts agree only before it. A probe that is not a join: 0.
pub fn step_tails(conn: impl Scoped, name: &str) -> Result<Vector<usize>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => tail(j),
        Body::Sql(_) | Body::Unplanned => 0,
    }).collect())
}

/// One step's histogram (`step_histograms`): its rows past its constants, and their counts by key (`histogram_key`),
/// shared by the strata that read the same input's (`OnConn::histograms`).
pub type Histogram = (u64, Arc<Counts>);

/// A histogram's counts by key (decision 0203 §3), in a block of the run's (decision 0353): an open-addressed table of
/// a power of two slots, each a key and its count (a count of 0: an empty slot), three quarters full at most. A map on
/// the heap before (`pth_unpack`'s held 25.6 MB at a run's peak on the M3's 300 files), cloned into the cache. A count
/// is of the rows read (at most `HISTOGRAM_ROWS`, so a `u32`), times the stride they were read at (`scale`): 12 bytes
/// a slot, not 16, and a quarter more of them used (`pth_unpack`'s and `unparen`'s 72 MB at the peak, ab197).
pub struct Counts {
    keys: rerail_blocks::vector::Vector<u64>,
    counts: rerail_blocks::vector::Vector<u32>,
    len: usize,
    scale: u64,
}

impl Counts {
    fn new() -> Self {
        Counts::with_slots(64)
    }

    fn with_slots(n: usize) -> Self {
        let (mut keys, mut counts) = (crate::code_rule_dsl::facts::rows::vector_in(None, n), crate::code_rule_dsl::facts::rows::vector_in(None, n));
        keys.resize(n, 0);
        counts.resize(n, 0);
        Counts { keys, counts, len: 0, scale: 1 }
    }

    /// Key `key`'s slot: where it is, or the empty one it would go in.
    fn slot(&self, key: u64) -> usize {
        Self::slot_in(&self.keys, &self.counts, key)
    }

    /// A key's hash, its slot the top bits: every bit of the key mixed into every bit of the hash (splitmix64's
    /// finalizer). A multiply's top bits alone (Fibonacci hashing) clustered ids, a document's hash above a node's
    /// number: a 296k-row histogram's inserts walked runs of thousands at 2^16 and 2^17 slots, 2.7 s of a run's 15.
    #[inline]
    fn mix(key: u64) -> u64 {
        let mut x = key ^ (key >> 30);
        x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x ^= x >> 27;
        x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^ (x >> 31)
    }

    /// `slot` in the table's two arrays, each taken once (a `BlockVec`'s read is checked against the GPU's queued
    /// uses of its chunk: once a call, not twice a probe).
    #[inline]
    fn slot_in(keys: &[u64], counts: &[u32], key: u64) -> usize {
        let bits = keys.len().trailing_zeros();
        let mask = keys.len() - 1;
        let mut i = (Self::mix(key) >> (64 - bits)) as usize;
        while counts[i] != 0 && keys[i] != key {
            i = (i + 1) & mask;
        }
        i
    }

    /// Adds `n` (more than 0) to `key`'s count.
    fn add(&mut self, key: u64, n: u64) {
        debug_assert_eq!(self.scale, 1, "counted before it is scaled");
        if 4 * (self.len + 1) > 3 * self.keys.len() {
            let mut next = Counts::with_slots(2 * self.keys.len());
            for (&k, &c) in self.keys.iter().zip(self.counts.iter()).filter(|(_, c)| **c != 0) {
                next.add(k, c as u64);
            }
            *self = next;
        }
        let (keys, counts) = (&mut *self.keys, &mut *self.counts);
        let i = Self::slot_in(keys, counts, key);
        if counts[i] == 0 {
            keys[i] = key;
            self.len += 1;
        }
        counts[i] += u32::try_from(n).expect("a histogram counts at most HISTOGRAM_ROWS rows");
    }

    /// Every count times `by`: a strided read's, scaled to the rows read past.
    fn scale(&mut self, by: u64) {
        self.scale *= by;
    }

    /// Key `key`'s count: 0 when no row has it.
    pub fn get(&self, key: u64) -> u64 {
        self.counts[self.slot(key)] as u64 * self.scale
    }

    /// How many keys it counts.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Each key and its count, in no order.
    pub fn iter(&self) -> impl Iterator<Item = (u64, u64)> + '_ {
        self.keys.iter().zip(self.counts.iter()).filter(|(_, c)| **c != 0).map(|(&k, &c)| (k, c as u64 * self.scale))
    }
}

#[cfg(test)]
mod counts_tests {
    use super::Counts;

    /// Every bit of a key moves a slot's bits (the top 17, a table of 2^17 slots): flipped, each flips about half
    /// of them. A multiply alone (Fibonacci hashing) moves only those at and above the bit: a key's high bits (a
    /// document's hash) barely place it, and one session's 233k ids walked runs of 14,700 slots at 2^16.
    #[test]
    fn every_key_bit_moves_a_histograms_slot() {
        let mut h = 0x2545_f491_4f6c_dd1du64;
        let keys: Vec<u64> = (0..256).map(|_| { h ^= h << 13; h ^= h >> 7; h ^= h << 17; h }).collect();
        for bit in 0..64 {
            let flipped: u32 = keys.iter().map(|&k| ((Counts::mix(k) ^ Counts::mix(k ^ 1 << bit)) >> 47).count_ones()).sum();
            let mean = f64::from(flipped) / keys.len() as f64;
            assert!((6.5..=10.5).contains(&mean), "key bit {bit} flips {mean:.1} of a slot's 17 bits");
        }
    }
}

/// A histogram's key for one row's key columns (`values`): the value itself for one column; for several, a 64-bit mix
/// of them (two keys of a million rows meet once in 10^7 histograms), so a key is 8 bytes in place, not a vector of
/// its own (Q74: 0.24 GB of `Vec` keys at a cold run's peak, 300 files). Both sides of a pair key alike.
fn histogram_key(values: impl Iterator<Item = Option<i64>>) -> Option<u64> {
    let mut h: u64 = 0;
    let mut n = 0;
    for v in values {
        let v = v? as u64;
        h = if n == 0 { v } else { (h.rotate_left(5) ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (h >> 29) };
        n += 1;
    }
    Some(if n > 1 { h ^ (h >> 32).wrapping_mul(0xbf58_476d_1ce4_e5b9) } else { h }) // bits: a hash's mix
}

/// Decision 0203 §3: per wanted (step, key columns) of probe `line`'s join, the rows of the step's relation (every
/// live row, not its delta alone) that pass the step's constants, counted by the values of those columns. A relation
/// of more than `cap` rows is read at a stride, its counts scaled. `None` for a step that is not a positive atom.
/// `whole`: the steps are of the line's whole plan (O168), whose order is not its delta join's.
pub fn step_histograms(conn: impl Scoped, name: &str, line: usize, whole: bool, wanted: &[(usize, Vector<usize>)], cap: usize) -> Result<Vec<Option<Histogram>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    let j = comp.probes.get(line).and_then(|p| match (whole, &p.body) {
        (true, _) => p.whole.as_ref(),
        (false, Body::Join(j)) => Some(j),
        (false, _) => None,
    });
    let Some(j) = j else { return Ok(vec![None; wanted.len()]) };
    let on = on(conn);
    Ok(wanted.iter().map(|(at, cols)| {
        // `at` is the plan's step: the atom is the step made first for it.
        let Some(Step::Atom { src, neg: false, keys, .. }) = j.step_of(*at).and_then(|s| j.steps.get(s)) else { return None };
        let consts: Vec<(usize, i64)> = keys.iter().filter_map(|&(c, k)| match k { Key::Const(v) => Some((c, v)), Key::Slot(_) => None }).collect();
        let mut counts = Counts::new();
        let mut passed = 0u64;
        let mut count = |n: usize, value: &dyn Fn(u32, usize) -> Option<i64>| -> u64 {
            let stride = n.div_ceil(cap.max(1)).max(1);
            let mut id = 0usize;
            while id < n {
                let i = id as u32;
                if consts.iter().all(|&(c, v)| value(i, c) == Some(v)) && let Some(key) = histogram_key(cols.iter().map(|&c| value(i, c))) {
                    passed += 1;
                    counts.add(key, 1);
                }
                id += stride;
            }
            stride as u64
        };
        let stride = match src {
            Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => {
                let rel = &store.rels[*r];
                count(rel.n, &|i, c| (!rel.dead(i)).then(|| rel.value(i as usize, c)))
            }
            // Rows made per looked-up value (a tree axis, `within`): read whole, every one is made (159 M rows of
            // `within`'s chains on 3,089 files, 2.6 GB, for one histogram). Their counts are the structure's, not a
            // histogram's: no histogram, as for a step that is not a positive atom.
            Src::In(rel, _) if j.bound(rel).view.as_ref().is_some_and(|v| v.src.made_on_lookup()) => return None,
            Src::In(rel, _) => {
                let rel = j.bound(rel);
                // Counted once per input, constants and columns (`OnConn::histograms`).
                let key = (rel.uid.0, consts.clone(), cols.clone(), cap);
                if let Some((_, h)) = on.histograms.lock().get(&key) {
                    return Some(h.clone());
                }
                let stride = count(rel.len(), &|i, c| (!is_dead(&rel.dead, i)).then(|| rel.at(i as usize).read().at(c)));
                if stride > 1 {
                    counts.scale(stride);
                }
                let h = (passed * stride, Arc::new(counts));
                let mut cached = on.histograms.lock();
                cached.retain(|_, (r, _)| r.strong_count() > 0);
                cached.insert(key, (Arc::downgrade(rel), h.clone()));
                return Some(h);
            }
        };
        if stride > 1 {
            counts.scale(stride);
        }
        Some((passed * stride, Arc::new(counts)))
    }).collect())
}

/// A trial of an order (decision 0207): its work over the sample, the sample's rows, the rows it made, and whether it
/// passed its budget (its work is then a lower bound). `done`: the sample's rows finished before a cut (all of them
/// where it was not cut).
#[derive(Clone, Debug, PartialEq)]
pub struct TrialRun {
    pub work: u64,
    pub rows: u64,
    pub done: u64,
    pub made: u64,
    pub cut: bool,
    /// Each step's rows in and out over the trial (decision 0354: an order the planner did not keep, as samples).
    pub steps: Vec<(u64, u64)>,
}

/// Decision 0207: runs probe `probe`'s body, or `spec` in its place, over a sample of at most `sample` rows of its
/// first atom (the rows its cut left, where it was cut; else every row its first step reads), under `budget` steps.
/// Nothing is added to any relation: the rows made are counted and dropped. The probe's own counts are as they were.
/// `step`: where `spec` reads those rows (it leads with the same atom); else where known (`restricted`). `None` when
/// the sample cannot be placed in `spec`, or the probe is no join.
pub fn trial(conn: impl Scoped, name: &str, probe: usize, spec: Option<&ArchivedJoinSpec>, step: Option<usize>, sample: usize, budget: u64) -> Result<Option<TrialRun>> {
    trial_over(conn, name, probe, spec, step, Err(sample), budget)
}

/// The rows `trial` draws its sample from, for probe `probe`: the rows its cut left, else every row its first step
/// reads, as row ids of the relation they live in (decision 0209's split spike picks among them).
pub fn trial_ids(conn: impl Scoped, name: &str, probe: usize) -> Result<Option<Vector<u32>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let cut = comp.cut.as_ref().filter(|c| c.next == probe);
    if let Some(left) = cut.and_then(|c| c.left.as_ref()) {
        return Ok(Some((0..left.bits.len() * 64).filter(|&b| left.bits[b / 64] >> (b % 64) & 1 == 1).map(|b| left.lo + b as u32).collect()));
    }
    let Some(p) = comp.probes.get(probe) else { return Ok(None) };
    let Body::Join(own) = &p.body else { return Ok(None) };
    let store = comp.store.read().unwrap();
    let Some(Step::Atom { src, .. }) = own.steps.first() else { return Ok(None) };
    Ok(Some(match src {
        Src::Delta(r) => (store.rels[*r].lo as u32..store.rels[*r].hi as u32).collect(),
        Src::Full(r) | Src::FullMulti(r, _) => (0..store.rels[*r].n as u32).collect(),
        Src::In(r, _) => (0..own.bound(r).len() as u32).collect(),
    }))
}

/// `trial` over the rows `pick` names (`Ok`, among those `trial_ids` gives), or a sample of at most that many at a
/// stride (`Err`).
pub fn trial_over(conn: impl Scoped, name: &str, probe: usize, spec: Option<&ArchivedJoinSpec>, step: Option<usize>, pick: std::result::Result<&[u32], usize>, budget: u64) -> Result<Option<TrialRun>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let mut comp = comp.lock().unwrap();
    let symbols = Arc::clone(&comp.store.read().unwrap().syms);
    let mut syms = Interner::for_loading(&symbols);
    let made = match spec {
        Some(spec) => {
            let j = join_rule(conn, spec, &mut syms)?;
            let mut store = comp.store.write().unwrap();
            for m in j.multi.iter() { store.rels[m.rel].want(&m.cols); }
            Some(j)
        }
        None => None,
    };
    let cut = comp.cut.as_ref().filter(|c| c.next == probe);
    let from_cut = cut.and_then(|c| c.left.as_ref()).is_some();
    let Some(p) = comp.probes.get(probe) else { return Ok(None) };
    // The probe's own body: its whole plan where the cut stopped that (O168).
    let own = match (&p.body, &p.whole, cut.is_some_and(|c| c.whole)) {
        (_, Some(w), true) => w,
        (Body::Join(j), _, _) => j,
        _ => return Ok(None),
    };
    let head = p.head;
    let store = comp.store.read().unwrap();
    // The rows: those the cut left, else all the first step reads; a sample at a stride.
    let (of, ids): (RowsOf, Vector<u32>) = match cut.and_then(|c| c.left.as_ref()) {
        Some(left) => (left.of, (0..left.bits.len() * 64).filter(|&b| left.bits[b / 64] >> (b % 64) & 1 == 1).map(|b| left.lo + b as u32).collect()),
        None => {
            let Some(Step::Atom { src, .. }) = own.steps.first() else { return Ok(None) };
            let range = match src {
                Src::Delta(r) => store.rels[*r].lo as u32..store.rels[*r].hi as u32,
                Src::Full(r) | Src::FullMulti(r, _) => 0..store.rels[*r].n as u32,
                Src::In(r, _) => 0..own.bound(r).len() as u32,
            };
            (RowsOf::of(own, src), range.collect())
        }
    };
    if ids.is_empty() { return Ok(None) }
    let picked: Vector<u32> = match pick {
        Ok(only) => { let only: std::collections::HashSet<u32> = only.iter().copied().collect(); ids.iter().copied().filter(|i| only.contains(i)).collect() }
        Err(sample) => { let stride = ids.len().div_ceil(sample.max(1)).max(1); ids.iter().step_by(stride).copied().collect() }
    };
    if picked.is_empty() { return Ok(None) }
    let rows = Rows0::of(of, &picked);
    let j = made.as_ref().unwrap_or(own);
    let named = if made.is_some() { step } else { Some(0) };
    let Some(at) = restricted(j, of, named) else { return Ok(None) };
    scalars::register(j, Some(&store));
    let counts: Vector<[u64; 2]> = j.counts.iter().map(|[a, b]| [a.get(), b.get()]).collect();
    let step_ns: Vector<u64> = j.step_ns.iter().map(Count::get).collect();
    let mut out = rerail_blocks::vector::Vector::new();
    let n = rows.n;
    let kept = rows.clone();
    let mut limited = Limited { limit: Some(Limit { budget, only: Some((at, rows)) }), spent: None };
    let got = run_join_in_each(j, 0, &store, &mut syms, &mut [], &[], Some(&mut out), None, None, Some(&mut limited));
    let spent = limited.spent;
    let steps: Vec<(u64, u64)> = j.counts.iter().zip(&counts).map(|(c, [a, b])| (c[0].get().saturating_sub(*a), c[1].get().saturating_sub(*b))).collect();
    for (c, [a, b]) in j.counts.iter().zip(counts) { c[0].set(a); c[1].set(b); }
    for (c, t) in j.step_ns.iter().zip(step_ns) { c.set(t); }
    let made_rows = got?;
    syms.check()?;
    drop(store);
    run_counts().cuts[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let run = spent.map(|s| TrialRun { work: s.work, rows: n, done: if s.left.is_some() { s.done.min(n) } else { n }, made: made_rows, cut: s.left.is_some(), steps });
    // O169: the first trial to finish over the rows a cut left keeps its rows, to be the wave's (`keep_trial_rows`).
    if from_cut && run.as_ref().is_some_and(|r| !r.cut) && comp.trial_rows.as_ref().is_none_or(|t| t.0 != probe) {
        comp.trial_rows = Some((probe, kept, out));
        let _ = head;
    }
    Ok(run)
}

/// Decision 0245: runs `spec` over a sample of its own first step's rows, at a stride, under `budget` steps: an
/// order that leads with another atom than the cut's cannot read the rows the cut left (`restricted`), and its work
/// over the line is its work over the sample scaled by the lead's rows. `size` gives the sample's rows for the
/// lead's. Nothing is added to any relation, and its rows are not kept (O169 keeps a trial's over the cut's rows).
/// With the lead's rows, and the ids of those sampled (a walk over them scales the trial, decision 0233). `None`
/// where its first step reads no atom's rows.
pub fn trial_own(conn: impl Scoped, name: &str, spec: &ArchivedJoinSpec, size: &dyn Fn(usize) -> usize, budget: u64) -> Result<Option<(TrialRun, usize, Vector<u32>)>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let symbols = Arc::clone(&comp.store.read().unwrap().syms);
    let mut syms = Interner::for_loading(&symbols);
    let j = join_rule(conn, spec, &mut syms)?;
    {
        let mut store = comp.store.write().unwrap();
        for m in j.multi.iter() { store.rels[m.rel].want(&m.cols); }
    }
    let store = comp.store.read().unwrap();
    let Some(Step::Atom { src, neg: false, .. }) = j.steps.first() else { return Ok(None) };
    let range = match src {
        Src::Delta(r) => store.rels[*r].lo as u32..store.rels[*r].hi as u32,
        Src::Full(r) | Src::FullMulti(r, _) => 0..store.rels[*r].n as u32,
        Src::In(r, _) => 0..j.bound(r).len() as u32,
    };
    let all = range.len();
    if all == 0 { return Ok(None) }
    let stride = all.div_ceil(size(all).max(1)).max(1);
    let picked: Vector<u32> = range.step_by(stride).collect();
    let rows = Rows0::of(RowsOf::of(&j, src), &picked);
    let n = rows.n;
    scalars::register(&j, Some(&store));
    // The rows made are collected and dropped: a join emits to its head's fresh rows otherwise.
    let mut out = rerail_blocks::vector::Vector::new();
    let mut limited = Limited { limit: Some(Limit { budget, only: Some((0, rows)) }), spent: None };
    let got = run_join_in_each(&j, 0, &store, &mut syms, &mut [], &[], Some(&mut out), None, None, Some(&mut limited));
    drop(out);
    let spent = limited.spent;
    let steps: Vec<(u64, u64)> = j.counts.iter().map(|[a, b]| (a.get(), b.get())).collect();
    let made = got?;
    syms.check()?;
    run_counts().cuts[3].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(spent.map(|s| (TrialRun { work: s.work, rows: n, done: if s.left.is_some() { s.done.min(n) } else { n }, made, cut: s.left.is_some(), steps }, all, picked)))
}

/// O169: the rows the cut probe's first finished trial made join its wave, and its sample's rows leave the rows the
/// probe has left: the order that goes on does not make them again. The rows kept.
pub fn keep_trial_rows(conn: impl Scoped, name: &str) -> Result<u64> {
    let comp = component(conn.db(), name)?;
    let mut comp = comp.lock().unwrap();
    let Some((probe, sample, rows)) = comp.trial_rows.take() else { return Ok(0) };
    let head = comp.probes[probe].head;
    let store = Arc::clone(&comp.store);
    let store = store.read().unwrap();
    let Some(cut) = comp.cut.as_mut().filter(|c| c.next == probe) else { return Ok(0) };
    let Some(left) = cut.left.as_mut().filter(|l| l.of == sample.of) else { return Ok(0) };
    let k = store.rels[head].k.max(1);
    // Collected by the trial (`run_join_in_each`'s `collect`), in no order its plan carried: its writer writes them
    // sorted, a run of their own (the design "Planned Row Orders", step 4, item 2).
    cut.fresh[head].plan_sorted(true);
    for row in rows.chunks_exact(k) {
        cut.fresh[head].emitted += 1;
        cut.fresh[head].offer(row, &store.rels[head]);
    }
    cut.fresh[head].plan_sorted(false);
    for (w, b) in sample.bits.iter().enumerate() {
        let mut m = *b;
        while m != 0 {
            let id = sample.lo + (64 * w) as u32 + m.trailing_zeros();
            m &= m - 1;
            let at = id.wrapping_sub(left.lo) as usize;
            if let Some(word) = left.bits.get_mut(at / 64) && *word >> (at % 64) & 1 == 1 {
                *word &= !(1u64 << (at % 64));
                left.n -= 1;
            }
        }
    }
    Ok((rows.len() / k) as u64)
}

/// A relation's live statistics (`stats`): rows, then per column its distinct values and sum of squared postings,
/// and each value's postings when a bounded exact histogram is available.
/// `keys`: each column's keys (`Sketch::keys`, decision 0488), read where they are kept; `counts`, its counts for
/// join sizes (`Sketch::counts`).
pub struct Live { pub n: i64, pub delta: i64, pub ndv: Vector<i64>, pub sq: Vector<i64>, pub freq: Vec<(usize, Vector<[i64; 2]>)>, pub keys: Vec<crate::code_rule_dsl::logic::bloom::Keys>, pub counts: Vec<std::sync::Arc<crate::code_rule_dsl::logic::join_size::JoinCounts>> }
pub fn live(conn: impl Scoped, name: &str) -> Result<Vec<Live>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    Ok(store.rels.iter().map(live_of).collect())
}

/// `live`, of only the relations whose rows moved since the caller last read them (`seen`, its last reading of
/// each: rows, delta's start and end); `None` for the others. A relation's statistics are its rows' count, its delta
/// and its sketches, and the sketches change only as rows are pushed: equal readings, equal statistics. A wave of a
/// component of 220 relations moves a few of them.
pub fn live_changed(conn: impl Scoped, name: &str, seen: &mut Vector<[usize; 3]>) -> Result<Vec<Option<Live>>> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    let store = comp.store.read().unwrap();
    seen.resize(store.rels.len(), [usize::MAX; 3]);
    Ok(store.rels.iter().zip(seen.iter_mut()).map(|(r, last)| {
        let now = [r.n, r.lo, r.hi];
        (*last != now).then(|| { *last = now; live_of(r) })
    }).collect())
}

fn live_of(r: &Rel) -> Live {
    if probed::on() { probed::note(&format!("{} [stats]", r.table), std::iter::empty()); }
    live_from(r.n, r.hi - r.lo, &r.sketches)
}

/// `n` rows' live statistics, `delta` of them the last wave's, from their columns' sketches.
fn live_from(n: usize, delta: usize, cols: &[Sketch]) -> Live {
    let freq = cols.iter().enumerate().filter_map(|(c, sk)| sk.exact_counts().map(|s| (c, s))).collect();
    Live {
        n: n as i64,
        delta: delta as i64,
        ndv: cols.iter().map(|sk| sk.ndv() as i64).collect(),
        sq: cols.iter().map(|sk| sk.sq() as i64).collect(),
        freq,
        keys: cols.iter().map(Sketch::keys).collect(),
        counts: cols.iter().map(|s| std::sync::Arc::new(s.counts())).collect(),
    }
}

/// Per probe, the rows its factored steps passed over since it was last asked (`JoinRule::passed_over`).
pub fn passed_over(conn: &Connection, name: &str) -> Result<Vector<u64>> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => j.passed_over.replace(0),
        Body::Sql(_) | Body::Unplanned => 0,
    }).collect())
}

/// Per probe, the runs of its join class since it was last asked (`JoinRule::class_runs`): in place of its walk,
/// or checked beside it.
pub fn class_runs(conn: &Connection, name: &str) -> Result<Vector<u64>> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => j.class_runs.replace(0),
        Body::Sql(_) | Body::Unplanned => 0,
    }).collect())
}

/// Per probe, the work its join class's runs in place of its walk did since it was last asked
/// (`JoinRule::class_work`): what a budget spends.
pub fn class_work(conn: &Connection, name: &str) -> Result<Vector<u64>> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => j.class_work.replace(0),
        Body::Sql(_) | Body::Unplanned => 0,
    }).collect())
}

pub fn steps(conn: &Connection, name: &str) -> Result<String> {
    let comp = component(conn, name)?;
    let comp = comp.lock().unwrap();
    Ok(comp.probes.iter().map(|p| match &p.body {
        Body::Join(j) => {
            let c: Vec<(u64, u64)> = j.counts.iter().map(|[a, b]| (a.replace(0), b.replace(0))).collect();
            j.plan_counts(&c).iter().map(|(a, b)| format!("{a}:{b}")).collect::<Vec<_>>().join(",")
        }
        Body::Sql(_) | Body::Unplanned => String::new(),
    }).collect::<Vec<_>>().join("\n"))
}

/// Decision 0206: each probe's work budget, by probe index (`None`, no limit). A probe that spends it is cut at the
/// delta row it is at: the run returns `5`, and `take_cut` says where.
pub fn set_budgets(conn: impl Scoped, name: &str, budgets: &[(usize, Option<u64>)]) -> Result<()> {
    let comp = component(conn.db(), name)?;
    let comp = comp.lock().unwrap();
    for &(i, b) in budgets {
        if let Some(p) = comp.probes.get(i) { p.budget.set(b); }
    }
    Ok(())
}

/// Where the rows a cut probe left are read in its body now (decision 0206): the step of its replacement that reads
/// the atom its old first step read.
pub fn cut_step(conn: impl Scoped, name: &str, step: usize) -> Result<()> {
    let comp = component(conn.db(), name)?;
    let mut comp = comp.lock().unwrap();
    if let Some(c) = &mut comp.cut { c.step = Some(step); }
    Ok(())
}

/// The last cut of the run (decision 0206), taken.
pub fn take_cut(conn: impl Scoped, name: &str) -> Result<Option<CutReport>> {
    let comp = component(conn.db(), name)?;
    let mut comp = comp.lock().unwrap();
    Ok(comp.last_cut.take())
}

/// Replaces probe `i`'s body, replanned from `stats`: `kind` is `sql` (hex SQL, prepared by the next `run`) or `join`
/// (a hex join spec).
pub fn reprobe(conn: &Connection, name: &str, i: usize, kind: &str, body: &str) -> Result<()> {
    reprobe_spec(conn, name, i, &Reprobe::parse(kind, body).map_err(err)?)
}

/// `reprobe` of the planner's values, in process.
pub fn reprobe_spec(conn: impl Scoped, name: &str, i: usize, new: &Reprobe) -> Result<()> {
    let conn = conn.db();
    let comp = component(conn, name)?;
    let mut comp = comp.lock().unwrap();
    reprobe_into(conn, &mut comp, i, new)
}

/// `reprobe_spec` of one instance.
fn reprobe_into(conn: impl Scoped, comp: &mut Component, i: usize, new: &Reprobe) -> Result<()> {
    let conn = conn.db();
    let n = comp.probes.len();
    let head = comp.probes.get(i).map(|p| p.head);
    let joined = |comp: &Component, spec: &ArchivedJoinSpec| -> Result<JoinRule> {
        let symbols = Arc::clone(&comp.store.read().unwrap().syms);
        let mut syms = Interner::for_loading(&symbols);
        let j = join_rule(conn, spec, &mut syms)?;
        syms.check()?;
        let mut store = comp.store.write().unwrap();
        for m in j.multi.iter() { store.rels[m.rel].want(&m.cols); }
        // Its write planned as every writer's is (pass 1).
        if let Some(h) = head {
            plan_write(&j, &store, h);
        }
        Ok(j)
    };
    let body = match new {
        Reprobe::Sql(sql) => Body::Sql(sql.clone()),
        Reprobe::Join(spec) => Body::Join(Box::new(joined(&comp, spec)?)),
        // The probe's whole plan (`ProbeRule::whole`), planned again from live statistics.
        Reprobe::Whole(spec) => {
            let j = joined(&comp, spec)?;
            let p = comp.probes.get_mut(i).ok_or_else(|| err(format!("no probe {i} of {n}")))?;
            p.whole = Some(j);
            p.wkey = Some(spec.clone());
            p.whole_due.set(false);
            if let Some(c) = &mut comp.cut && c.next == i { c.step = None; }
            return Ok(());
        }
    };
    comp.probes.get_mut(i).ok_or_else(|| err(format!("no probe {i} of {n}")))?.body = body;
    // A cut probe's new body reads the rows it left where the driver says (`cut_step`), else where known.
    if let Some(c) = &mut comp.cut && c.next == i { c.step = None; }
    Ok(())
}

// ---- set_rel(component, rel, full|delta): a relation's tuples while its component runs -------------------------

#[repr(C)]
pub struct RelTab { base: ffi::sqlite3_vtab, store: Arc<RwLock<Store>>, rel: usize, delta: bool }

unsafe impl<'vtab> VTab<'vtab> for RelTab {
    type Aux = ();
    type Cursor = RelCursor;
    fn connect(db: &mut VTabConnection, _: Option<&()>, _: &[u8], _: &[u8], _: &[u8], args: &[&[u8]]) -> Result<(Cow<'static, CStr>, Self)> {
        let arg = |i: usize| std::str::from_utf8(args.get(i).copied().unwrap_or(b"")).unwrap_or("").trim().trim_matches('\'').to_string();
        // SAFETY: the connecting connection's own handle, not closed by the borrowed `Connection` made of it.
        let conn = unsafe { Connection::from_handle(db.handle()) }?;
        let comp = component_in(&on(&conn), &arg(0)).map_err(|e| Error::ModuleError(e.to_string()))?;
        let store = comp.lock().unwrap().store.clone();
        let rel: usize = arg(1).parse().map_err(|_| Error::ModuleError("bad rel".into()))?;
        let types = store.read().unwrap().rels[rel].types.clone();
        let cols: Vec<String> = types.iter().enumerate().map(|(i, &t)| format!("c{i} {}", if t == b's' { "TEXT" } else { "INTEGER" })).collect();
        let schema = CString::new(format!("CREATE TABLE x({})", cols.join(", "))).map_err(|e| Error::ModuleError(e.to_string()))?;
        Ok((Cow::Owned(schema), RelTab { base: ffi::sqlite3_vtab::default(), store, rel, delta: arg(2) == "delta" }))
    }
    fn best_index(&self, info: &mut IndexInfo) -> Result<bool> {
        // Every usable equality, one per column: the cursor picks the column whose posting list for the actual values
        // is shortest and checks the others itself. The plan is fixed when the probe is prepared, while the relation
        // is still empty, so no choice made here could know which column is selective (taking the first one made
        // `pv($o, "inst", $c)` read every instance row through the constant).
        let rows = { let s = self.store.read().unwrap(); let r = &s.rels[self.rel]; if self.delta { r.hi - r.lo } else { r.n } };
        let mut cols: Vec<(usize, i32)> = Vec::new();
        for (i, c) in info.constraints().enumerate() {
            if c.is_usable() && c.operator() == IndexConstraintOp::SQLITE_INDEX_CONSTRAINT_EQ && c.column() < 31
                && !cols.iter().any(|&(_, col)| col == c.column()) { cols.push((i, c.column())); }
        }
        cols.sort_by_key(|&(_, col)| col);
        let mut mask = 0;
        for (arg, &(i, col)) in cols.iter().enumerate() {
            let mut u = info.constraint_usage(i);
            u.set_argv_index(arg as c_int + 1);
            u.set_omit(true);
            mask |= 1 << col;
        }
        info.set_idx_num(mask);
        if cols.is_empty() {
            info.set_estimated_cost(rows.max(1) as f64);
            info.set_estimated_rows(rows.max(1) as i64);
        } else {
            info.set_estimated_cost(2.0 / cols.len() as f64);
            info.set_estimated_rows(2);
        }
        Ok(true)
    }
    fn open(&mut self) -> Result<RelCursor> {
        Ok(RelCursor { base: ffi::sqlite3_vtab_cursor::default(), store: self.store.clone(), rel: self.rel, delta: self.delta, ids: rerail_blocks::vector::Vector::new(), pos: 0 })
    }
}
impl CreateVTab<'_> for RelTab { const KIND: VTabKind = VTabKind::Default; }

#[repr(C)]
pub struct RelCursor { base: ffi::sqlite3_vtab_cursor, store: Arc<RwLock<Store>>, rel: usize, delta: bool, ids: Vector<u32>, pos: usize }
unsafe impl VTabCursor for RelCursor {
    fn filter(&mut self, idx_num: c_int, _: Option<&str>, args: &Filters<'_>) -> Result<()> {
        let s = self.store.read().unwrap();
        let r = &s.rels[self.rel];
        self.pos = 0;
        self.ids.clear();
        if idx_num == 0 {
            if self.delta { self.ids.extend((r.lo as u32..r.hi as u32).filter(|&id| !r.dead(id))) } else { self.ids.extend((0..r.n as u32).filter(|&id| !r.dead(id))) }
            return Ok(());
        }
        // Bit c of idx_num: column c is constrained, the constraints' values in column order.
        let mut keys: Vec<(usize, i64)> = Vec::new();
        let mut arg = 0;
        for col in 0..r.types.len() {
            if idx_num & (1 << col) == 0 { continue; }
            let key = match (args.get::<Value>(arg)?, r.types[col]) {
                (Value::Integer(i), b'i') => Some(i),
                (Value::Text(t), b'i') => t.parse().ok(),
                (Value::Text(t), b's') => s.syms.read().unwrap().get(&t),
                (Value::Integer(i), b's') => Some(i),
                _ => None,
            };
            arg += 1;
            match key { Some(k) => keys.push((col, k)), None => return Ok(()) }
        }
        if probed::on() && !keys.is_empty() { probed::note(&format!("{}{}", r.table, if self.delta { "+delta" } else { "" }), keys.iter().map(|&(c, _)| c)); }
        let cols: Vector<usize> = keys.iter().map(|&(c, _)| c).collect();
        let vals: Vector<i64> = keys.iter().map(|&(_, k)| k).collect();
        let (cands, _) = r.probe(&cols, &vals, self.delta);
        let ids = &mut self.ids;
        cands.any(|id| { if !r.dead(id) && keys.iter().all(|&(c, k)| r.value(id as usize, c) == k) { ids.push(id) } false });
        Ok(())
    }
    fn next(&mut self) -> Result<()> { self.pos += 1; Ok(()) }
    fn eof(&self) -> bool { self.pos >= self.ids.len() }
    fn column(&self, ctx: &mut VContext, i: c_int) -> Result<()> {
        let s = self.store.read().unwrap();
        let r = &s.rels[self.rel];
        let v = r.value(self.ids[self.pos] as usize, i as usize);
        ctx.set_result(v)
    }
    fn rowid(&self) -> Result<i64> { Ok(self.ids[self.pos] as i64) }
}

// ---- native join probes ---------------------------------------------------------------------------------------
//
// A join probe is the planned body of a probe rule, run natively: the planner's literal order, with the delta atom
// reading the previous wave's tuples. Its spec (hex in the `join` line) has one literal per line, then the head:
//   pos <src> <tok..>      a positive atom; <src> is `d<rel>` (delta), `c<rel>` (full), or `t:<hex table>:<hex
//                          columns>:<types>`, an input relation (a facts table, a view or a lower stratum's table)
//   neg <src> <tok..>      a negated atom (every variable bound)
//   cat <tok> <tok> <tok>  first = `@dot(second, third)`, binding the first or testing it; with the first bound and a
//                          part unbound, splitting the first (binding the unbound parts, testing a bound one)
//   eq <tok> <tok>, ne <tok> <tok> equal (binding the first if unbound) or not
//   lt <tok> <tok>, le <tok> <tok> integer order, both bound
//   count <src> <tok..> <tok>      the atom's matching tuples (its variables bound), binding or testing the last
//   head <tok..>           the head's terms (`cat:v<a>:v<b>` too)
// Tokens are `_`, `v<slot>`, `i:<int>`, `x:<hex symbol>`. Which columns of an atom are keys (bound) or bind is fixed
// here, in literal order, so each step looks up one index and never re-derives the binding pattern.
// An input relation is read once per process (`INPUTS`) with a hash index per key-column set, built on first use.
// T's `near`/`down` steps (ancestor climbs over a loaded tape) are not kept: tree axes run in the transducer.

/// `@dot(a, b)` (`core.rerail`): `a.b`, and `b` when `a` is "".
/// `cat(a, b)` as a rule's head computes it, with `conn`'s symbols (the recursive-maintenance spike's evaluator).
pub fn cat_symbols(conn: impl Scoped, a: i64, b: i64) -> i64 {
    let syms = symbols(conn).expect("the connection's symbols");
    let mut syms = syms.write().unwrap();
    cat(&mut syms, a, b)
}

/// `cat`'s text if it is an atom (`Interner::held`): none made.
fn cat_held(syms: &mut Interner, a: i64, b: i64) -> Option<i64> {
    if let (Ok(x), Ok(y)) = (crate::content_store::atoms::Sym::try_from(a), crate::content_store::atoms::Sym::try_from(b)) {
        let mut s = std::mem::take(&mut syms.buf);
        let got = syms.atoms.cat_held(x, y, &mut s);
        let id = match got {
            Some(Ok(Some(atom))) => Some(i64::from(atom)),
            Some(Ok(None)) if syms.atoms.misses_are_final() => None,
            Some(Ok(None)) => syms.held(&s),
            Some(Err(())) => Some(b),
            None => { syms.buf = s; return cat_held_read(syms, a, b) }
        };
        syms.buf = s;
        return id;
    }
    cat_held_read(syms, a, b)
}

/// Value `v`'s text pushed on `s`, read where it is, as `Interner::name` reads it: a text the morsel deferred, an
/// atom's in memory, or an atom's in the database. Read from memory alone, an atom not loaded was pushed as no text
/// (`cat_read` is for texts not all in memory): `@cat("m", x)` of a function's name gave `m.`.
fn push_text(syms: &Interner, s: &mut String, v: i64) {
    if let Some(t) = syms.deferred_text(v) {
        return s.push_str(t);
    }
    let Ok(atom) = crate::content_store::atoms::Sym::try_from(v) else { return };
    if syms.atoms.with_str(atom, |t| s.push_str(t)).is_none()
        && let Some(t) = syms.atoms.value(atom).ok().flatten()
    {
        s.push_str(&t);
    }
}

/// `cat_held` for texts not all in memory: each read where it is.
fn cat_held_read(syms: &mut Interner, a: i64, b: i64) -> Option<i64> {
    if syms.with_name(a, str::is_empty) {
        return Some(b);
    }
    let mut s = std::mem::take(&mut syms.buf);
    s.clear();
    push_text(syms, &mut s, a);
    s.push('.');
    push_text(syms, &mut s, b);
    let id = syms.held(&s);
    syms.buf = s;
    id
}

fn cat(syms: &mut Interner, a: i64, b: i64) -> i64 {
    if let (Ok(x), Ok(y)) = (crate::content_store::atoms::Sym::try_from(a), crate::content_store::atoms::Sym::try_from(b)) {
        let mut s = std::mem::take(&mut syms.buf);
        let got = syms.atoms.cat_held(x, y, &mut s);
        let id = match got {
            Some(Ok(Some(atom))) => i64::from(atom),
            Some(Ok(None)) => syms.id(&s),
            Some(Err(())) => b,
            None => { syms.buf = s; return cat_read(syms, a, b) }
        };
        syms.buf = s;
        return id;
    }
    cat_read(syms, a, b)
}

/// `cat` for texts not all in memory: each read where it is.
fn cat_read(syms: &mut Interner, a: i64, b: i64) -> i64 {
    if syms.with_name(a, str::is_empty) {
        return b;
    }
    let mut s = std::mem::take(&mut syms.buf);
    s.clear();
    push_text(syms, &mut s, a);
    s.push('.');
    push_text(syms, &mut s, b);
    let id = syms.id(&s);
    syms.buf = s;
    id
}

/// This thread's CPU seconds (wasm32: `prof::single_thread_cpu`).
#[cfg(target_family = "wasm")]
pub fn thread_cpu() -> f64 {
    crate::code_rule_dsl::prof::single_thread_cpu().as_secs_f64()
}

/// This thread's CPU seconds.
#[cfg(unix)]
pub fn thread_cpu() -> f64 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) };
    t.tv_sec as f64 + t.tv_nsec as f64 / 1e9
}

/// This thread's CPU seconds (user + kernel).
#[cfg(windows)]
pub fn thread_cpu() -> f64 {
    let (user, kernel) = crate::code_rule_dsl::prof::windows_cpu(true);
    (user + kernel).as_secs_f64()
}

/// CPU seconds and rows of input loads and index builds: [base facts (construction), lower strata's tables], over
/// the run (decision 0442).
#[derive(Default)]
struct Loads(Mutex<[(f64, u64); 2]>);

/// Adds `cpu` seconds and `rows` to the run's loads of part `i` (`Loads`).
fn loaded(i: usize, cpu: f64, rows: u64) {
    crate::code_rule_dsl::logic::run::with_local(|l: &Loads| {
        let l = &mut l.0.lock().unwrap()[i];
        l.0 += cpu;
        l.1 += rows;
    });
}

/// The run's rows put in an order, at every site (`SetfixCounts::rows_ordered`).
pub fn rows_ordered() -> u64 {
    run_counts().rows_ordered.load(AtomicOrdering::Relaxed)
}

pub fn orders_counted() -> (u64, u64) {
    (run_counts().orders_opened.load(AtomicOrdering::Relaxed), run_counts().orders_made.load(AtomicOrdering::Relaxed))
}

/// `set_fixpoint_loads()`: "base_cpu_ms base_rows derived_cpu_ms derived_rows". Base-fact relations and their
/// indexes are construction (the product's tape and anchor index hold them), reported apart from execution.
pub fn loads() -> String {
    let l = crate::code_rule_dsl::logic::run::local_if_any::<Loads>().map(|l| *l.0.lock().unwrap()).unwrap_or_default();
    format!("{:.1} {} {:.1} {}", l[0].0 * 1e3, l[0].1, l[1].0 * 1e3, l[1].1)
}

/// An input relation: `n` rows flat (`k` columns each), and hash indexes by key-column bitmask. `base`: read from
/// the facts (or a view of them), not from a derived relation.
/// `set`, `dead`, `ndead`: a moved relation's dedup set and dead rows (`Rel`), kept so a later run's relation can
/// start from it (`Rel::based`).
pub struct InRel { pub k: usize, n: usize, rows: Rows, pub view: Option<View>, base: bool, types: Vec<u8>, stored: usize, idx: Mutex<HashMap<u64, Arc<Csr>>>, chains: Vec<Index>,
                   /// Its row ranges known to be in an order already (decision 0180): its relation's, when moved.
                   sorted: runs::Sorted,
                   /// Its columns' statistics and its orders' key sets, as its relation had them (`Rel`).
                   sketches: Vec<Sketch>, serves: Vec<Vec<Vector<usize>>>,
                   /// Its dead rows (bit `id`): read in its block, which its block relation keeps (decision 0478 step 5d;
                   /// `rows::shared`), unless they were held in another block.
                   pub dead: rerail_blocks::vector::Vector<u64>, pub ndead: usize, summaries: scalars::Pool,
                   /// Each column's statistics (`syntax::measured`), measured when first asked: a kept relation's rows
                   /// do not change, so a session's later runs read them, not measure them again (0094 §4).
                   /// In a block (decision 0478 step 6).
                   measured: std::sync::OnceLock<rerail_blocks::vector::Vector<[i64; 4]>>,
                   /// Each column's least and greatest value over its rows (dead ones too: a bound, not the live set),
                   /// read once when first asked (`col_range`): the widths a device sort packs a row's key to.
                   ranges: std::sync::OnceLock<Vec<[i64; 2]>>,
                   /// Rows per value of the columns the rules test by constants (`Source::value_counts`), counted when
                   /// first asked, a column at a time, for the same reason.
                   /// Each a column's (value, rows), sorted by value, in a block (decision 0478 step 6).
                   counted: Mutex<Vec<(usize, rerail_blocks::vector::Vector<[i64; 2]>)>>,

                   /// Its count tables by key columns (decision 0098 §1, `table`), built when a count step's walks have
                   /// cost as much, or ahead in a level's device wave; shared by every step that counts it so.
                   tables: Mutex<HashMap<Vector<usize>, Arc<table::Table>>>,
                   /// Its value bitmaps by column (`bitmaps::ValueBitmaps`, the order planner's bitmap form), made
                   /// where a plan serves a read by them (`InRel::bitmaps_of`), shared by every read of the column.
                   bitmaps: Mutex<HashMap<usize, Arc<bitmaps::ValueBitmaps>>>,
                   /// Indexes the level's builds ahead made in its block (decision 0706, `access::items`): a reader
                   /// that found none looks again only when this has moved.
                   ahead: std::sync::atomic::AtomicU32,
                   /// The relation's table, once the run holds it by name (`r:` sources).
                   name: std::sync::OnceLock<String>,
                   /// The kept relation a maintained one started as (`Rel::from`).
                   from: Option<Origin>,
                   /// Its id for the run: the executor keeps what a lane built from it by this (decision 0100 §4).
                   uid: level::Uid,
                   /// Each row's level, when the native engine derived it (`Rel::level`); empty otherwise.
                   /// In a block (decision 0478 R5).
                   level: rerail_blocks::vector::Vector<u32>,
                   /// Its statistics, kept as its relation's rows came and went (`Rel::stats`).
                   stats: Option<KeptStats>,
                   /// A view of an input's columns held in place (`hold_view_in_place`, Q37): nothing of it is kept,
                   /// it is held again.
                   pub viewed: bool,
                   /// A column each of whose values is at most one row, found without an order of its own (`Keyed`): a
                   /// view's column its source keys (`hold_view_in_place`). Its probes make no order (`keyed_rows`).
                   keyed: Option<Keyed>,
                   /// Its versions as read (`version_view`, decision 0364 stage 2): `Old`, `Minus`, `Plus`, each made
                   /// once, so every join of the run that reads one reads the same relation and its indexes.
                   vers: [std::sync::OnceLock<Option<Arc<InRel>>>; 3] }

/// the source keys (`Source::key_row`: a node's own column, through the batch's own index of its documents), the
/// view's rows its source's row for row.
#[derive(Clone)]
pub struct Keyed { col: usize, src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, at: usize }
impl Keyed {
    /// The first of a view's columns `cols` of `src` that the source keys, if any.
    fn of(src: &Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, cols: &[usize]) -> Option<Keyed> {
        (0..cols.len()).find(|&c| src.keys_rows(cols[c])).map(|c| Keyed { col: c, src: Arc::clone(src), at: cols[c] })
    }
}
/// A base input read in place: the bound vtab source's columns `cols`, at its rows `ids` (all rows when `None`, the
/// rows passing the atom's constant filters otherwise). Nothing of the source is copied.
/// A version of a relation that started from a kept one (decision 0364 stage 2, `InRel::version_view`): its rows
/// at the run's start (`Old`), those of them dead now (`Minus`), and those added since and live (`Plus`). The
/// relation itself is its rows now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ver {
    Old,
    Minus,
    Plus,
}

/// `ids`: the source's rows a view of some rows reads, in order (`None`: every row). A view filtered by constants
/// (`eqs`) finds them on its first scan (`View::ids`), not when it is opened: its probes check the filters
/// themselves (`find`), so a source made on lookup (a batch's relation, decision 0494) makes only the documents
/// its probes name.
pub struct View { pub src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, cols: Vector<usize>, ids: Option<OnceLock<Vector<u32>>>, eqs: Vec<(usize, i64)>, of: Option<Arc<str>>,
                  /// Its rows' runs by value as a query reads them (`runs::Sorted::of_laid` of `laid`), made on first use.
                  orders: OnceLock<runs::Sorted> }
/// `order`, an order of a source's columns, as one of a view's (`cols`, the source's column each view column reads):
/// its value columns each where the view reads it, a column the view holds to one value (`eqs`) passed over, cut at
/// the first it does not read; a hashed lead's columns all read. `None` where the view reads none of what leads it.
fn order_through(order: &rerail_blocks::order::Order, cols: &[usize], eqs: &[(usize, i64)]) -> Option<rerail_blocks::order::Order> {
    let at = |c: usize| cols.iter().position(|&x| x == c);
    let held = |c: &usize| eqs.iter().any(|e| e.0 == *c);
    let then: Vec<usize> = order.value_cols().filter(|c| !held(c)).map_while(at).collect();
    match order.hash_cols() {
        Some(hs) => {
            let hs: Vec<usize> = hs.map(at).collect::<Option<_>>()?;
            Some(rerail_blocks::order::Order::hashed(hs[0], &hs[1..], &then))
        }
        None => rerail_blocks::order::Order::of_cols(&then),
    }
}

impl View {
    /// How its rows lie (the design "Planned Row Orders", step 4): each in its source's run, in that run's order as
    /// the view's columns read it (`order_through`), rows of one run joined while their places in the source rise. A
    /// run whose order the view's columns do not carry is its rows in order on every view column, split where a row
    /// falls below the last: a comparison a row, counted (`view: rows compared for an order its source's does not
    /// carry`).
    pub fn laid(&self) -> rerail_blocks::order::Laid {
        use rerail_blocks::order::{Laid, Order};
        let src = self.src.laid();
        let runs: Vec<(u32, u32, Option<Order>)> = src.runs().map(|(a, b, o)| (a, b, order_through(o, &self.cols, &self.eqs))).collect();
        let k = self.cols.len();
        let every = Order::on(0, &(1..k).collect::<Vec<_>>());
        let val = |id: u32| move |c: usize| self.src.value(id as usize, self.cols[c]);
        let mut out = Laid::no_rows();
        let mut compared = 0usize;
        // Each row of the view by its place in the source: its run, and whether it goes on from the row before.
        let mut last: Option<(usize, u32)> = None;
        let each = |id: u32, last: &mut Option<(usize, u32)>, out: &mut Laid, compared: &mut usize| {
            let r = runs.partition_point(|&(_, b, _)| b <= id);
            let goes_on = last.is_some_and(|(lr, lid)| lr == r && lid < id);
            match &runs[r].2 {
                Some(o) => out.push_joined(1, o.clone(), goes_on),
                None => {
                    *compared += 1;
                    let joins = goes_on && last.is_some_and(|(_, lid)| every.le(&val(lid), &val(id)));
                    out.push_joined(1, every.clone(), joins);
                }
            }
            *last = Some((r, id));
        };
        match self.ids() {
            None => {
                for (a, b, o) in &runs {
                    match o {
                        Some(o) => {
                            out.push(b - a, o.clone());
                            last = None;
                        }
                        None => (*a..*b).for_each(|id| each(id, &mut last, &mut out, &mut compared)),
                    }
                }
            }
            Some(ids) => ids.iter().for_each(|&id| each(id, &mut last, &mut out, &mut compared)),
        }
        if compared > 0 {
            crate::code_rule_dsl::prof::count("view: rows compared for an order its source's does not carry", compared);
        }
        out
    }
    /// The relation it is a view of, by name, where it was made for one (a measurement aid's label).
    pub fn of(&self) -> Option<&str> {
        self.of.as_deref()
    }
    /// Its rows' places in the source, a view of some rows': found when first asked, for a filtered one.
    fn ids(&self) -> Option<&[u32]> {
        self.ids.as_ref().map(|ids| ids.get_or_init(|| self.filtered()).as_slice())
    }
    /// Whether it is a view of some rows whose rows were found, none.
    fn known_empty(&self) -> bool {
        self.ids.as_ref().and_then(OnceLock::get).is_some_and(|v| v.is_empty())
    }
    /// Its rows: every row of its source, or those `ids` names.
    fn len(&self) -> usize {
        self.ids().map_or(self.src.len(), <[u32]>::len)
    }
    /// Whether it has no row: of a whole source, asked of the source (`Source::holds_none`), which need not count.
    fn holds_none(&self) -> bool {
        match &self.ids {
            None => self.src.holds_none(),
            Some(_) => self.len() == 0,
        }
    }
    /// The source's rows that pass every filter, through the source's index of one filtered column where it has one.
    fn filtered(&self) -> Vector<u32> {
        let src = &self.src;
        let eqs = &self.eqs;
        let Some(&first) = eqs.first() else { return (0..src.len() as u32).collect() };
        let (c, v) = eqs.iter().copied().find(|&(c, _)| src.indexed(c)).unwrap_or(first);
        // The roofline's work: each candidate's filter values read.
        match src.lookup(c, &[v]) {
            Some(cands) => {
                // The lookup's column holds its value in every row it gives: the other filters are read.
                let rest: Vec<(usize, i64)> = eqs.iter().copied().filter(|&e| e != (c, v)).collect();
                charge(Unit::Value, (cands.len() * rest.len()) as u64);
                cands.into_iter().filter(|&r| rest.iter().all(|&(c, v)| src.value(r, c) == v)).map(|r| r as u32).collect()
            }
            None => {
                charge(Unit::Value, (src.len() * eqs.len()) as u64);
                // A walk of the column the source keeps no index of: the catalogue's (decision 0706 E4).
                if let Some(of) = &self.of {
                    access::observe_walk(of, c, src);
                }
                let t0 = scalars::trace().then(Instant::now);
                let out = src.filter_eq(eqs);
                if let Some(t0) = t0 {
                    scalars::note(|| format!("filter_eq {eqs:?}"), 1, 0, t0.elapsed().as_micros() as u64, src.len() as u64);
                }
                out
            }
        }
    }
    /// The relation it reads, by its table's name (`main.def_unit`'s `def_unit`), where it was found by one.
    pub fn name(&self) -> Option<&str> {
        self.of.as_deref()
    }
    /// Whether the view reads every row of its source (no constant filters chose its rows).
    pub fn whole(&self) -> bool {
        self.ids.is_none()
    }
    /// Whether it reads its source's columns each at its own place, every one of them.
    fn identity(&self) -> bool {
        self.cols.len() == self.src.columns().len() && self.cols.iter().enumerate().all(|(i, &c)| i == c)
    }
    /// Whether a node's row may be read by its own id (`Source::read_own_batch`), its filters (`eqs`) checked on the row
    /// read: a whole view, or one its constants filter of a source whose rows are all there while it is read (not made
    /// on lookup, so none the first scan's `ids` left out appears later: decision 0706 step 2's record).
    /// `rr_near_child_fdef WHERE f = body`, `rf_in`'s read of a site's function, walked 1,168 sites a step of its own.
    fn read_by_own(&self) -> bool {
        self.ids.is_none() || (self.by_constants() && !self.src.made_on_lookup())
    }
    /// Whether constants chose its rows (a statement's `WHERE c = v`), not a version's or a pick's ids.
    pub fn by_constants(&self) -> bool {
        !self.eqs.is_empty()
    }
    /// The constants that chose its rows: each a source's column and its value.
    pub fn eqs(&self) -> &[(usize, i64)] {
        &self.eqs
    }
    /// Its columns: the source's it reads (none for `SELECT 1`, whose relation's one column is no source column).
    pub fn arity(&self) -> usize {
        self.cols.len()
    }
    /// The source's column that view column `c` reads.
    pub fn column(&self, c: usize) -> usize {
        self.cols[c]
    }
    /// The source's column that view column `c` reads, if any: `SELECT 1`'s (an atom of constants alone, whether rows
    /// are there) reads none, its relation's one column the constant no step reads.
    pub fn column_read(&self, c: usize) -> Option<usize> {
        self.cols.get(c).copied()
    }
    /// The source's rows whose view column `c` is `v` and which pass the filters, through the source's own index.
    /// The candidates of a probe of key columns `cols` (view columns) with values `key`, found through column
    /// `cols[lead]`. Where the key binds the source's document column and a key column whose lookup can be kept to
    /// one document (a held `node` view's kind, decision 0329), that document's alone: a probe by kind otherwise
    /// reads every document of the language, and by document every node of it. Every key is checked by the step.
    fn find_keyed(&self, cols: &[usize], key: &[i64], lead: usize) -> Vector<u32> {
        let mut out = Vector::new();
        self.find_keyed_into(cols, key, lead, &mut out);
        out
    }
    /// `find_keyed`'s rows, written into `out` (emptied first): the caller's list, which a step's probes fill in turn.
    fn find_keyed_into(&self, cols: &[usize], key: &[i64], lead: usize, out: &mut Vector<u32>) {
        out.clear();
        self.each_keyed(cols, key, lead, &mut |r| out.push(r));
    }
    /// `find_keyed`'s rows, each given to `each` in order, no list made of them: a probe that walks its rows once
    /// (a test, a fold's read) made a list a probe (2.7 M on cold PostHog, `find_into`'s).
    fn each_keyed(&self, cols: &[usize], key: &[i64], lead: usize, each: &mut dyn FnMut(u32)) {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(u32) = &mut |r| { let _caller = _kind.paused(); outer(r) };
        if self.eqs.is_empty()
            && let Some(dc) = self.src.doc_column()
            && let Some(j) = cols.iter().position(|&k| self.cols[k] == dc)
            && let Some(i) = cols.iter().position(|&k| self.src.kept_to_doc(self.cols[k]))
            && let Some(rows) = self.src.lookup_in(self.cols[cols[i]], &[key[i]], key[j])
        {
            rows.iter().for_each(|&r| each(r as u32));
            return;
        }
        if let Some(rows) = self.find_columns(cols, key) {
            rows.iter().for_each(|&r| each(r));
            return;
        }
        self.each_one(cols[lead], key[lead], each)
    }
    /// The rows of a probe binding several key columns, where the source keeps it to the rows they name together
    /// (`Source::lookup_columns`: a made relation's documents every column routes to, none made for the others).
    fn find_columns(&self, cols: &[usize], key: &[i64]) -> Option<Vector<u32>> {
        if cols.len() < 2 || !self.eqs.is_empty() {
            return None;
        }
        let src: Vec<usize> = cols.iter().map(|&k| self.cols[k]).collect();
        self.src.lookup_columns(&src, key).map(|rows| rows.into_iter().map(|r| r as u32).collect())
    }
    /// `find_keyed`'s rows read by position, in its order: one lookup's as the source holds them
    /// (`Source::lookup_seq`), none listed; a document-kept lookup's or a filtered one's listed.
    fn find_seq(&self, cols: &[usize], key: &[i64], lead: usize) -> crate::code_rule_dsl::facts::vtab::Seq<'_> {
        use crate::code_rule_dsl::facts::vtab::Seq;
        let kept = self.src.doc_column().is_some_and(|dc| cols.iter().any(|&k| self.cols[k] == dc)) && cols.iter().any(|&k| self.src.kept_to_doc(self.cols[k]));
        if self.eqs.is_empty() && !kept {
            // No such lookup: `find`'s none.
            return self.src.lookup_seq(self.cols[cols[lead]], key[lead]).unwrap_or_else(|| Seq::rows(Vector::new()));
        }
        Seq::rows(self.find_keyed(cols, key, lead).into_iter().map(|r| r as usize).collect())
    }
    /// `find_keyed`'s rows, each with its values of view columns `need` (bit `c`: column `c`), read as the source's
    /// probe found them (`Source::lookup_read`); `None` where it has no such read, or the probe is not `find`'s.
    /// `cursor`: the step's probe cursor (`Source::lookup_read_at`); `spare`: the step's list of the probe before,
    /// refilled where no candidate list still holds it.
    /// Whether a probe of `cols` is `find_read`'s read as found (`Source::lookup_read_at`), which a step can read its
    /// rows from as the source finds them (`Cands::Stream`): one key column, no equalities or ids of its own, and not
    /// a document-kept lookup.
    /// Whether a probe by `cols` is read into the step as found (`Cands::Stream`): by its lead column, the other key
    /// columns checked by the step from the values read (they are in its `need`: no exact probe). Not where the
    /// source looks several columns up together (`Source::looks_up_columns`) or keeps the probe to a document
    /// (`find_read`'s order).
    fn streams(&self, cols: &[usize]) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let dc = self.src.doc_column();
        self.eqs.is_empty()
            && self.ids.is_none()
            && self.cols.len() <= READ
            && cols.len() <= STREAM_KEY
            && (cols.len() == 1 || !self.src.looks_up_columns())
            && !(dc.is_some_and(|dc| cols.iter().any(|&k| self.cols[k] == dc)) && cols.iter().any(|&k| self.src.kept_to_doc(self.cols[k])))
    }
    /// Whether a probe binding every key column `cols` (nothing else read) is a test of the source (`tests_keys`): a
    /// whole view, no constants, each key read with the lead's matches. One key is a membership: the source's own test
    /// of the value (a made relation's bits, layer c of the joins' design), else its matches read.
    fn keys_tested(&self, cols: &[usize]) -> bool {
        self.eqs.is_empty() && self.ids.is_none() && (1..=READ).contains(&cols.len())
    }
    /// Whether some row of the view has values `key` in view columns `cols`: the source's matches by the lead column
    /// read with the other key columns and compared as found, the first equal one ending it (a membership step's
    /// probe, `exists`: no row of it read into the step). `None` where the source has no such read.
    fn tests_keys(&self, cols: &[usize], key: &[i64], lead: usize, cursor: &mut crate::code_rule_dsl::facts::vtab::ProbeCursor) -> Option<bool> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let (mut src, mut want, mut m) = ([0usize; READ], [0i64; READ], 0);
        for (j, &c) in cols.iter().enumerate() {
            if j != lead {
                src[m] = self.cols[c];
                want[m] = key[j];
                m += 1;
            }
        }
        // The source's own test, where it has one: no match handed here.
        if let Some(held) = self.src.test_at(self.cols[cols[lead]], key[lead], &src[..m], &want[..m], cursor) {
            return Some(held);
        }
        let mut found = false;
        // The other key's value, which the source may keep its matches to (checked here all the same).
        cursor.also = (m == 1).then(|| (src[0], want[0]));
        let read = self.src.lookup_read_at(self.cols[cols[lead]], key[lead], &src[..m], cursor, &mut |_, got| found |= got == &want[..m]);
        cursor.also = None;
        read.then_some(found)
    }
    /// `find_read`'s read of probe `s`, each match given to `each` with its values of view columns `need` as the
    /// source finds it; `false` where the source has no such read (before any match).
    fn read_each(&self, s: &Stream<'_>, need: u64, cursor: &mut crate::code_rule_dsl::facts::vtab::ProbeCursor, each: &mut dyn FnMut(u32, [i64; READ])) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(u32, [i64; READ]) = &mut |r, v| { let _caller = _kind.paused(); outer(r, v) };
        let (mut src, mut at, mut m) = ([0usize; READ], [0usize; READ], 0);
        for c in 0..self.cols.len() {
            if need >> c & 1 != 0 {
                src[m] = self.cols[c];
                at[m] = c;
                m += 1;
            }
        }
        // A probe by two columns: the other's value, which the source may keep its matches to (the step checks it).
        cursor.also = (s.len == 2).then(|| (self.cols[s.cols[1 - s.lead]], s.key[1 - s.lead]));
        let read = self.src.lookup_read_at(self.cols[s.cols[s.lead]], s.key[s.lead], &src[..m], cursor, &mut |row, got| {
            let mut vals = [0i64; READ];
            for j in 0..m {
                vals[at[j]] = got[j];
            }
            each(row as u32, vals);
        });
        cursor.also = None;
        read
    }
    fn find_read(&self, cols: &[usize], key: &[i64], lead: usize, need: u64, cursor: &mut crate::code_rule_dsl::facts::vtab::ProbeCursor, spare: &mut Option<Arc<Vec<(u32, [i64; READ])>>>) -> Option<Found> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        // A version's or a pick's rows (`ids` with no constants) are refused; a view chosen by constants has its
        // constants' rows as its ids (`filtered`), which the checks below find as `find` does, in the source's rows.
        if (self.ids.is_some() && self.eqs.is_empty()) || self.cols.len() > READ {
            return None;
        }
        // A view chosen by constants (`field(p, #f, c)`): probed by one column, each match's constant columns read
        // with its others and checked here, and one constant given to the source (`ProbeCursor::also`), which may
        // keep its matches to it (a field's children under that field alone): no row list of the matches, each row
        // then found again by number (`find`), and no list of the constants' rows made first.
        if !self.eqs.is_empty() && (cols.len() > 1 || self.eqs.len() > 2) {
            return None;
        }
        // `find_keyed`'s probe of several columns goes first where the source keeps it to them.
        if cols.len() > 1 {
            let src: Vec<usize> = cols.iter().map(|&k| self.cols[k]).collect();
            if let Some(rows) = self.src.lookup_columns(&src, key) {
                let all: &[usize] = &self.cols;
                let mut got = vec![0i64; all.len()];
                let mut found: Vec<(u32, [i64; READ])> = rows
                    .into_iter()
                    .map(|row| {
                        self.src.row_at(row, all, &mut got);
                        let mut vals = [0i64; READ];
                        for c in 0..all.len() {
                            if need >> c & 1 != 0 {
                                vals[c] = got[c];
                            }
                        }
                        (row as u32, vals)
                    })
                    .collect();
                return Some(match found.len() {
                    0 => Found::None,
                    1 => Found::One(found.pop().expect("one row")),
                    _ => Found::Many(Arc::new(found)),
                });
            }
        }
        // `find_keyed`'s document-kept lookup goes first where it applies.
        if let Some(dc) = self.src.doc_column()
            && cols.iter().any(|&k| self.cols[k] == dc)
            && cols.iter().any(|&k| self.src.kept_to_doc(self.cols[k]))
        {
            return None;
        }
        let (mut src, mut at, mut m) = ([0usize; READ + 2], [0usize; READ], 0);
        for c in 0..self.cols.len() {
            if need >> c & 1 != 0 {
                src[m] = self.cols[c];
                at[m] = c;
                m += 1;
            }
        }
        let (mut eq, k) = ([0i64; 2], self.eqs.len());
        for (j, &(c, v)) in self.eqs.iter().enumerate() {
            src[m + j] = c;
            eq[j] = v;
        }
        // The step's list of the probe before, when nothing else holds it now; else a new one, on a second match.
        let mut list = spare.take().filter(|l| Arc::strong_count(l) == 1);
        let (mut first, mut n) = (None, 0usize);
        cursor.also = self.eqs.first().copied();
        let read = self.src.lookup_read_at(self.cols[cols[lead]], key[lead], &src[..m + k], cursor, &mut |row, got| {
            if got[m..m + k] != eq[..k] {
                return;
            }
            let mut vals = [0i64; READ];
            for j in 0..m {
                vals[at[j]] = got[j];
            }
            n += 1;
            if n == 1 {
                first = Some((row as u32, vals));
                return;
            }
            let rows = Arc::get_mut(list.get_or_insert_with(|| Arc::new(Vec::new()))).expect("the step's own list");
            if n == 2 {
                rows.clear();
                rows.extend(first);
            }
            rows.push((row as u32, vals));
        });
        cursor.also = None;
        if !read {
            *spare = list;
            return None;
        }
        Some(match (n, first) {
            (0, _) | (_, None) => {
                *spare = list;
                Found::None
            }
            (1, Some(one)) => {
                *spare = list;
                Found::One(one)
            }
            _ => Found::Many(list.expect("a list of several matches")),
        })
    }
    fn find(&self, c: usize, v: i64) -> Vector<u32> {
        let mut out = Vector::new();
        self.find_into(c, v, &mut out);
        out
    }
    /// `find`'s rows, added to `out`: the source's rows given as it finds them (`Source::lookup_each`), no list of its own.
    fn find_into(&self, c: usize, v: i64, out: &mut Vector<u32>) {
        self.each_one(c, v, &mut |r| out.push(r));
    }
    /// `find_into`'s rows, each given to `each`.
    fn each_one(&self, c: usize, v: i64, each: &mut dyn FnMut(u32)) {
        if !self.eqs.is_empty() && let Some(rows) = self.src.lookup_eq(self.cols[c], v, &self.eqs) {
            rows.iter().for_each(|&r| each(r as u32));
            return;
        }
        let eqs = &self.eqs;
        self.src.lookup_each(self.cols[c], &[v], &mut |r| {
            if eqs.iter().all(|&(c, v)| self.src.value(r, c) == v) {
                each(r as u32);
            }
        });
    }
}
/// One row of an input relation: a slice of its flat rows, or a row of its view.
#[derive(Clone, Copy)]
pub enum RowRef<'a> { Flat(&'a [i64]), Rows(&'a rows::Rows, u32, usize), View(&'a View, usize), Source(&'a View, usize), Read([i64; READ], usize) }
/// The widest view row read whole (`RowRef::read`); a wider one is read a value at a time.
const READ: usize = 8;
/// The fewest rows of a view's scan read in one walk (`Rows::each`), not a row at a time: a walk reads each document
/// the range holds whole.
const WALK_SCAN: u32 = 64;
/// The most rows of a view's scan read in one walk and held with their values to be put in the next step's key order
/// (`walked_in_order`): 68 bytes a row, 17 MB at most; a longer scan's rows are read a row at a time as they are
/// ordered.
const WALKED_ROWS: usize = 1 << 18;
impl<'a> RowRef<'a> {
    #[inline]
    pub fn at(self, c: usize) -> i64 {
        match self {
            RowRef::Flat(r) => r[c],
            RowRef::Rows(r, id, k) => r.value(id, k, c),
            RowRef::View(v, id) => v.src.value(v.ids().map_or(id, |ids| ids[id] as usize), v.cols[c]),
            RowRef::Source(v, row) => v.src.value(row, v.cols[c]),
            RowRef::Read(vals, _) => vals[c],
        }
    }
    /// `read`, the view's columns in `need` alone (bit `c`: column `c`), the others left 0 and never read: a step
    /// reads only the columns it binds, tests or checks. A view's column may be a search on the tape (a node's
    /// parent), which a key the probe already matched need not pay (decision 0353 step 2).
    #[inline]
    pub fn read_need(self, need: u64) -> RowRef<'a> {
        let (v, row) = match self {
            RowRef::View(v, id) => (v, v.ids().map_or(id, |ids| ids[id] as usize)),
            RowRef::Source(v, row) => (v, row),
            other => return other,
        };
        let n = v.cols.len();
        if n > READ {
            return self;
        }
        if need & ((1u64 << n) - 1) == (1u64 << n) - 1 {
            return self.read();
        }
        let (mut cols, mut at, mut m) = ([0usize; READ], [0usize; READ], 0);
        for c in 0..n {
            if need >> c & 1 != 0 {
                cols[m] = v.cols[c];
                at[m] = c;
                m += 1;
            }
        }
        let (mut got, mut vals) = ([0i64; READ], [0i64; READ]);
        v.src.row_at(row, &cols[..m], &mut got[..m]);
        for j in 0..m {
            vals[at[j]] = got[j];
        }
        RowRef::Read(vals, row)
    }
    /// The row with its view's columns read at once (`Source::row_at`): a view of a batch finds the row's document
    /// once, not once per column a step reads.
    #[inline]
    pub fn read(self) -> RowRef<'a> {
        let (v, row) = match self {
            RowRef::View(v, id) => (v, v.ids().map_or(id, |ids| ids[id] as usize)),
            RowRef::Source(v, row) => (v, row),
            other => return other,
        };
        if v.cols.len() > READ {
            return self;
        }
        let mut vals = [0i64; READ];
        v.src.row_at(row, &v.cols, &mut vals[..v.cols.len()]);
        RowRef::Read(vals, row)
    }
}
/// A hash index of an immutable relation on `cols`: each key's row ids are one run of `ids`, found from the key's
/// first row (`rep`) and its run (`start`, `len`). Two passes over the rows, no allocation per key.
/// Over a view whose source indexes the one key column, the source's index serves (`source`), and nothing is built.
/// Over an unfiltered view of a source with a sorted index (`sorted`), a probe is a slice of that index.
/// Over a moved relation whose waves kept an index on the key columns (`chain`), a probe walks that index's chain.
/// An input's index on key columns: its own hash table, or (`sorted`, `source`) the source's index on one key column,
/// `cols[lead]`, whose candidates the step checks against every key.
/// Over a view of a source answering several columns at once (`Source::composite`, the reach index), a probe is the
/// source's `lookup_all` (`composite`).
/// Over a derived relation (no view) with no kept chain answering the key, the index is a sorted order of its own on
/// the key columns (`order`, decision 0112: 4 bytes a row, not a hash table's 18 and its build's 46). It is made
/// when first probed (`ordered`: printed or not, decision 0186), so an order no probe reaches costs nothing.
/// Over a relation whose key column `cols[lead]` ascends over its rows (`InRel::keyed`), a probe is that column's
/// binary search, at most one row, every other key checked by the step (`keyed`): nothing is built.
pub struct Csr { cols: Vector<usize>, source: bool, sorted: bool, chain: Option<usize>, lead: usize, composite: bool, keyed: bool, ordered: Option<bool>, order: OnceLock<Index>,
    /// A derived input's order (`ordered`) for a ranged probe (`Ranged`): the key's columns, then this one, so a key's
    /// rows are in its order and a range of it is found by searching (`Found::within`).
    then: Option<usize>,
                 /// A whole source's rows in one block relation, probed by that relation's own index there (its number;
                 /// decision 0325 step 5), shared with the device: no host table of its rows. Its buckets' rows are
                 /// candidates, checked against the key by the reader.
                 block: Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>,
                 /// A test's whole key's index (`sorted_hash`, t50 step 5): made at its first test of a derived input.
                 hashed: OnceLock<sorted_hash::SortedHash>,
                 /// A one-column key's node-keyed index in its relation's block (decision 0694 step 1): a test of a bound
                 /// value is one bit there. Built by the level's build ahead (decision 0706), found by its first test after.
                 bits: OnceLock<(crate::code_rule_dsl::facts::rows::InBlock, usize)>,
                 /// A one-column key's node-keyed index with rows in its relation's block (`NODE_ROWS`): a probe's rows
                 /// by position. Built with its probe's order by the level's build ahead (decision 0706 E5,
                 /// `access::orders_ahead`), found by its first probe after.
                 by_value: OnceLock<(crate::code_rule_dsl::facts::rows::InBlock, usize)>,
                 /// A test's membership filter on its key's columns in its relation's block (decision 0706 E2), built by
                 /// the level's build ahead (`access::items`), found at its first test: the filter, its number, and
                 /// the key's places in the filter's (sorted) column order.
                 filter: OnceLock<(crate::code_rule_dsl::facts::rows::InBlock, usize, Vector<u8>)>,
                 /// Its relation's `ahead` when it last found none of its node bits, filter and rows by value, plus one
                 /// (0: never looked).
                 seen: [std::sync::atomic::AtomicU32; 3],
                 /// Whether each key of its columns has at most one live row (`at_most_one`), measured at its first ask.
                 one: OnceLock<bool>,
                 /// A view's index on its columns in a block (`InRel::view_index`), made once a join class's probes of
                 /// it by its source (`source`, a lead's) are many against its rows (decision 0724): the chunk's keys'
                 /// buckets read at once, none looked up a key at a time. `None` where it has none.
                 grouped: OnceLock<Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>>,
                 /// The key's columns served by value bitmaps (the bitmap form, `bitmaps`), each with its place in
                 /// `cols`: a probe's candidates are the rows holding each of their values (`bitmaps::holding`), the
                 /// other key columns checked by the reader. Empty for any other form.
                 value_bits: Vec<(usize, Arc<bitmaps::ValueBitmaps>)>,
                 /// A block hash index whose read had no planned form (`InRel::made_index`, path 10): built in the
                 /// relation's block at its first probe (`block_of`, into `made`), never at its open (the design "The
                 /// Order Planner", P4); an open no probe reaches builds nothing.
                 lazy: bool,
                 made: OnceLock<Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)>> }
impl Csr {
    /// Its block hash index (`block`), or the one its read makes at its first probe (`lazy`), built now if this is it:
    /// counted and named as a read whose form its reader built (P4).
    fn block_of(&self, rel: &InRel) -> Option<&(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        self.block.as_ref().or_else(|| {
            self.lazy.then(|| self.made.get_or_init(|| {
                let name = rel.name.get().map_or("?", String::as_str);
                access::built_at_open(name, &self.cols, &format!("a block hash index, at its first probe, {}, {} rows, at {:p}", serving::why_unbuilt(name, rel.k, &self.cols), rel.len(), std::ptr::from_ref(rel)));
                rel.block_index(&self.cols, true).or_else(|| rel.home_index(&self.cols))
            }).as_ref()).flatten()
        })
    }
    /// Whether its form is a block hash index, made or made at its first probe.
    pub(super) fn blocked(&self) -> bool {
        self.block.is_some() || self.lazy
    }
    /// A read of `cols` with no index of its own (as `InRel::made_index` starts from).
    fn bare(cols: &[usize]) -> Csr {
        Csr { cols: cols.iter().copied().collect::<rerail_blocks::vector::Vector<_>>(), source: false, sorted: false, chain: None, lead: 0, composite: false, keyed: false, ordered: None, order: OnceLock::new(), block: None, then: None, hashed: OnceLock::new(), bits: OnceLock::new(), by_value: OnceLock::new(), filter: OnceLock::new(), seen: Default::default(), one: OnceLock::new(), grouped: OnceLock::new(), value_bits: Vec::new(), lazy: false, made: OnceLock::new() }
    }
    /// The rows of `rel` whose one key column holds `v`, by its value-keyed index (`node_rows`), `hint` where the last
    /// probe ended: `None` when it has none (a view, dead rows, rows in several parts, a key of several columns).
    pub(super) fn by_value<'a>(&'a self, rel: &InRel, v: i64, hint: &mut u32) -> Option<&'a [u32]> {
        Some(self.by_value_index(rel)?.rows(v, hint))
    }
    /// Its value-keyed index (`by_value`'s), read in place: a reader of many keys resolves it once.
    pub(super) fn by_value_index<'a>(&'a self, rel: &InRel) -> Option<rerail_blocks::relation::NodeIndex<'a>> {
        if !self.by_value_kind() {
            return None;
        }
        let (ib, i) = match self.by_value.get() {
            Some(b) => b,
            None => {
                let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
                let rows = if cands::by_value_on() && self.looks_again(rel, 2) { rel.node_rows(self.cols[0]) } else { None };
                let _ = self.by_value.set(rows?);
                self.by_value.get()?
            }
        };
        Some(ib.relation().node_index(*i))
    }
    /// Whether `rel`'s rows hold `v` in this index's one column, by its node-keyed index (decision 0694 step 1):
    /// `None` when it has none (a view, dead rows, rows in several parts).
    fn node_bits_has(&self, rel: &InRel, v: i64, hint: &mut u32) -> Option<bool> {
        let (ib, i) = match self.bits.get() {
            Some(b) => b,
            None => {
                let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
                let bits = if cands::node_bits_on() && self.looks_again(rel, 0) { rel.node_bits(self.cols[0]) } else { None };
                run_counts().node_bits[usize::from(bits.is_none())].fetch_add(1, AtomicOrdering::Relaxed);
                let bits = bits?;
                let _ = self.bits.set(bits);
                self.bits.get()?
            }
        };
        Some(ib.relation().node_index(*i).has(v, hint))
    }
    /// Whether each key of its columns has at most one live row of `rel`, a derived input (fixed while the rules that
    /// read it run, so the measure is exact for them): measured once, from the indexes its probes read. A one-column
    /// key's node-keyed index holds as many values as rows; a sorted order's groups by the key's columns (those it
    /// leads with, `candidates`' prefix) hold one live row each. `false` for a view (its source states its keys,
    /// `setfix::at_most_one`) and where no such index answers the key.
    pub(super) fn at_most_one(&self, rel: &InRel) -> bool {
        *self.one.get_or_init(|| {
            if self.cols.is_empty() || rel.view.is_some() {
                return false;
            }
            if rel.len() <= 1 {
                return true;
            }
            // A key the stratum that made its rows checked over every one (decision 0361 step 6,
            // `InBlock::key_held`), among the columns: nothing measured, nothing built.
            if let Some(ib) = rel.rows.in_one_block()
                && let Ok(cols) = self.cols.iter().map(|&c| u16::try_from(c)).collect::<std::result::Result<Vec<u16>, _>>()
                && ib.key_held(&cols, rel.n as u32)
            {
                #[cfg(feature = "test-hooks")]
                KEYS_HELD_READ.fetch_add(1, AtomicOrdering::Relaxed);
                return true;
            }
            if self.cols.len() == 1 && let Some((ib, i)) = rel.node_rows(self.cols[0]) {
                let h = ib.relation().node_index(i).head;
                return h.values == h.rows && h.rows as usize == rel.n;
            }
            // A hashed index in the relation's block (`block`): no two live rows of a bucket share the key. A bucket of
            // more rows than `BUCKET` is taken to hold a key's several (a measure, not a search).
            let distinct = |ib: &crate::code_rule_dsl::facts::rows::InBlock, i: usize| {
                const BUCKET: usize = 64;
                ib.relation().buckets(i).all(|b| {
                    let live: rerail_blocks::frame::InlineVec<u32, { BUCKET + 1 }> = b.iter().copied().filter(|&id| !is_dead(&rel.dead, id)).take(BUCKET + 1).collect();
                    live.len() <= BUCKET && live.iter().enumerate().all(|(x, &a)| live[..x].iter().all(|&b| self.cols.iter().any(|&c| rel.at(a as usize).at(c) != rel.at(b as usize).at(c))))
                })
            };
            // Measured once a key of the relation where it lies (`InBlock::keys_one`): each chunk's open probes it again.
            let kept = |ib: &crate::code_rule_dsl::facts::rows::InBlock, i: usize| ib.keys_one(i, rel.n as u32, rel.ndead as u32, || distinct(ib, i));
            if let Some((ib, i)) = self.block_of(rel) {
                return kept(ib, *i);
            }
            // No order of it to read: a device-bound rule's probe (`join_rule_bound`, `index` false), its stage's
            // index the device's own. The index in the relation's block (`block_index`), found or built there as the
            // host's probe builds it (`InRel::index`), the one the device's stage then finds: whether its key is a
            // lookup is the relation's, not whether a build ahead reached its block first.
            let Some(index) = self.runs(rel) else {
                return !self.keyed && rel.block_index(&self.cols, true).is_some_and(|(ib, i)| kept(&ib, i));
            };
            let m = index.served(|c| self.cols.contains(c));
            if m == 0 {
                return false;
            }
            let walk = || {
                let t0 = std::time::Instant::now();
                let _spike = SpikeWalk(t0, index.rows(), env_set!("RERAIL_SPIKE_INDEX"));
                let mut one = true;
                let _walk = crate::code_rule_dsl::logic::profile::span(|| "open: an order's groups walked, at most one a key".into());
                // To the first key of two live rows.
                index.each_group_while(&rel.rows, rel.k, m, |g| {
                    one = g.len() <= 1 || g.iter().filter(|&id| !is_dead(&rel.dead, id)).nth(1).is_none();
                    one
                });
                one
            };
            walk()
        })
    }
    /// Whether a probe of it may read its rows by value (`by_value`): a one-column key, not a lattice's keyed rows, a
    /// composite's, or a ranged order's.
    pub(super) fn by_value_kind(&self) -> bool {
        self.cols.len() == 1 && !self.keyed && !self.composite && self.then.is_none()
    }
    /// Whether this index is to look for an index built ahead (`seen[k]`: 0 its node bits, 1 its filter, 2 its rows by value): the first
    /// time, and again only once a build ahead has made one in its relation's block since it last looked.
    fn looks_again(&self, rel: &InRel, k: usize) -> bool {
        let now = rel.ahead.load(AtomicOrdering::Acquire) + 1;
        self.seen[k].swap(now, AtomicOrdering::Relaxed) != now
    }
    /// Whether `rel`'s rows certainly lack `key` (this index's columns' values, in its order), by the membership
    /// filter the level's build ahead made (decision 0706 E2): `false` when it may hold it, or there is none.
    fn filter_rejects(&self, rel: &InRel, key: &[i64]) -> bool {
        let (ib, i, at) = match self.filter.get() {
            Some(f) => f,
            None => {
                if rel.view.is_some() || rel.ndead != 0 || self.cols.len() < 2 || !self.looks_again(rel, 1) {
                    return false;
                }
                let mut sorted: Vec<u16> = self.cols.iter().map(|&c| c as u16).collect();
                sorted.sort_unstable();
                let Some(ib) = rel.rows.in_one_block().filter(|b| b.rows as usize == rel.n) else { return false };
                let Some(i) = ib.own_filter(&sorted, false) else { return false };
                let at: Vector<u8> = sorted.iter().map(|&c| self.cols.iter().position(|&x| x as u16 == c).expect("a key column") as u8).collect();
                let _ = self.filter.set((ib, i, at));
                let Some(f) = self.filter.get() else { return false };
                f
            }
        };
        let mut buf = [0i64; MAX_KEY];
        for (b, &p) in buf.iter_mut().zip(at.iter()) {
            *b = key[p as usize];
        }
        !ib.relation().filter_may_hold(*i, rerail_blocks::bloom::key(&buf[..at.len()]))
    }
    /// The sorted hash of `rel`'s rows by this index's columns, made at its first ask.
    pub(super) fn hashed(&self, rel: &InRel) -> &sorted_hash::SortedHash {
        self.hashed.get_or_init(|| {
            let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
            let _span = crate::code_rule_dsl::logic::profile::span(|| "probe: sorted hash of a derived input".into());
            let h = sorted_hash::SortedHash::new(rel.n, |id| {
                let row = rel.at(id as usize);
                sorted_hash::hash_key(self.cols.iter().map(|&c| row.at(c)))
            });
            crate::code_rule_dsl::prof::count("setfix.sorted_hash.bytes", h.bytes());
            h
        })
    }
    /// Whether a probe of it walks an index's runs (`runs`): a derived input's order, or its kept chain.
    pub(super) fn runs_kind(&self) -> bool {
        self.ordered.is_some() || self.chain.is_some()
    }
    /// Whether `get` gives a key's rows alone (not a bucket's candidates).
    fn exact(&self) -> bool {
        !self.blocked()
    }
    /// The sorted order a probe walks: the relation's kept chain (`chain`) or this index's own order, made now if
    /// this is its first probe.
    fn runs<'a>(&'a self, rel: &'a InRel) -> Option<&'a Index> {
        match self.ordered {
            // Made under its lock, on this thread alone (`runs::inline`, Q136): a sort on the pool let this thread's
            // wait run another job, a probe of this index, which waited on the lock its own thread held. Made outside
            // the lock instead (ba519e73a), each probe racing the first made its own order, one a thread, and a probe
            // run inside the sort's wait made another: the same sort several times over. Under the lock, the others
            // wait for the one build.
            Some(printed) => Some(self.order.get_or_init(|| runs::inline(|| {
                let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
                let _index = crate::code_rule_dsl::logic::profile::span(|| "probe: order of a derived input".into());
                // A reader's (decision 0706 E5: its component's plans' orders are built ahead, `access::orders_ahead`).
                let by_reader = access::count_order_made();
                if by_reader && !rel.base && rel.view.is_none() {
                    let name = rel.name.get().map_or("?", String::as_str);
                    access::order_made_by_reader(name, &self.cols, serving::why_unbuilt(name, rel.k, &self.cols));
                }
                if by_reader && env_set!("RERAIL_SPIKE_ORDER_BT") {
                    static SHOWN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
                    if SHOWN.fetch_add(1, AtomicOrdering::Relaxed) < 12 {
                        eprintln!("O125 reader order bt rows={}\n{}", rel.len(), std::backtrace::Backtrace::force_capture());
                    }
                }
                let c0 = thread_cpu();
                charge(Unit::IndexEntry, rel.len() as u64);
                // A ranged probe's order holds the range's column after the key's; it prints the key's columns alone,
                // which every probe gives.
                let cols: Vector<usize> = self.cols.iter().copied().chain(self.then).collect();
                let mut order = Index::printed_on(cols.clone(), if printed { self.cols.len() } else { 0 });
                order.add_run_known(&rel.rows, rel.k, 0, rel.n, 0, &rel.sorted);
                run_counts().orders_made.fetch_add(1, AtomicOrdering::Relaxed);
                loaded(1, thread_cpu() - c0, 0);
                if env_set!("RERAIL_SPIKE_INDEX") {
                    let known: u32 = rel.sorted.within(&cols, 0, rel.n as u32).iter().map(|(a, b)| b - a).sum();
                    let led: u32 = rel.sorted.led(&cols, 0, rel.n as u32).iter().map(|(a, b, _)| b - a).sum();
                    eprintln!("O125 order made took {:.3} ms rows={} cols={:?} of {} viewed={} reader={by_reader} then={:?} ahead_in_one={} known={known} led={led} runs={}", (thread_cpu() - c0) * 1e3, rel.len(), self.cols, rel.name.get().map_or("?", String::as_str), rel.viewed, self.then, self.one.get().is_some(), order.runs_of(None));
                }
                // Into the directory of the block that holds the relation's last rows, as a frozen relation's orders
                // (decision 0478 step 5e): this keeps a handle to it.
                in_block_orders(vec![order], &rel.rows, rel.k, rel.n).pop().expect("the order, in its block or as it was")
            }))),
            None => self.chain.map(|i| &rel.chains[i]),
        }
    }
    /// `key` holds the values of `cols`, in order. Its rows of the key; for an index in the block (`block`), its
    /// bucket's rows, a key's candidates, which the reader checks (`exact`).
    fn get<'a>(&'a self, rel: &InRel, key: &[i64]) -> &'a [u32] {
        let _ = rel;
        // Its index is its block's (decision 0478 step 5e); without one (an empty view) no row has the key.
        self.block_of(rel).map_or(&[], |(ib, i)| ib.relation().group(*i, key.iter().fold(rerail_blocks::SEED, |h, &v| rerail_blocks::mix(h, v))))
    }
}


/// A frozen relation's dead rows `dead` handed to the block relation that holds its last rows (decision 0478 step
/// 5d: `Relation::adopt_dead`), and read there (borrowed: `rows::shared`): its kills delta, the device's dead
/// rows, reads the same words (`Relation::try_kills_own`). Bits that grew elsewhere (a relation's `dead` starts in
/// the run's open block, before its rows have a home of their own) are written once in its rows' block first, as
/// `InRel::held`'s are; left as they are when that block has no room for them.
fn in_block_dead(dead: rerail_blocks::vector::Vector<u64>, rows: &Rows) -> rerail_blocks::vector::Vector<u64> {
    let Some(p) = rows.parts().last() else { return dead };
    if dead.is_empty() || dead.is_shared() {
        return dead;
    }
    let facts = p.facts();
    let dead = if dead.can_give(facts) { dead } else { crate::code_rule_dsl::facts::rows::collect_in(Some(&p.home()), dead) };
    match dead.into_chunk(facts) {
        Ok(g) => {
            let adopted = {
                let _g = facts.ix.lock().unwrap_or_else(|e| e.into_inner());
                // SAFETY: the chunk is the relation's dead rows, written, in its block; under the block's index lock, at
                // its freeze.
                unsafe { p.rel().adopt_dead(&facts.block, g.at, g.len, g.kept) }
            };
            run_counts().dead_kept[usize::from(!adopted)].fetch_add(1, AtomicOrdering::Relaxed);
            // SAFETY: adopted, `p`'s relation keeps the words.
            if adopted { unsafe { crate::code_rule_dsl::facts::rows::shared(p, g.at, g.len) } } else { crate::code_rule_dsl::facts::rows::from_chunk(facts, p.life(), g) }
        }
        Err(dead) => {
            run_counts().dead_kept[1].fetch_add(1, AtomicOrdering::Relaxed);
            dead
        }
    }
}



/// A frozen relation's orders `idx` (rows `rows`, `n` of `k` values) in its block (decision 0478 step 5b, the user's
/// choice): each that holds every row, merged into one run, its arrays handed to the directory of the relation that
/// holds its last rows (`Relation::try_add_order`), where any reader finds it by its key, the device too. What is
/// returned are handles to them, which read them there (`Run::in_block`) and keep that relation. A key is at most
/// the block's `MAX_KEY` (8) columns: a wider order stays as it was. An order read in
/// an older relation's directory already (a maintained relation's, `Rel::based`) stays read there. One whose arrays
/// lie in another block, over fewer rows, or whose directory is full, stays as it was, in its blocks.
fn in_block_orders(idx: Vec<Index>, rows: &Rows, k: usize, n: usize) -> Vec<Index> {
    let Some(ib) = rows.last_in_block() else { return idx };
    let part = ib.part.as_ref().expect("a part's relation");
    let mut out = Vec::with_capacity(idx.len());
    for ix in idx {
        if ix.is_hashed() && order_verify() && let Some(at) = ix.first_unsorted(rows, k) {
            eprintln!("RERAIL_ORDER_VERIFY: a hash-led order {:?} out of its order at (run, place, runs) {at:?}", &ix.cols[..]);
        }
        // A hash-led order (`Index::hashed`) stays the relation's own: a block's orders are on its columns.
        if ix.rows() != n || ix.cols.is_empty() || ix.cols.len() > rerail_blocks::relation::MAX_KEY || ix.is_hashed() {
            run_counts().orders_kept[2].fetch_add(1, AtomicOrdering::Relaxed);
            out.push(ix);
            continue;
        }
        if ix.runs() == 1 && ix.borrowed() {
            run_counts().orders_kept[1].fetch_add(1, AtomicOrdering::Relaxed);
            out.push(ix);
            continue;
        }
        if ix.runs() == 0 {
            // No rows: nothing to keep in a block.
            out.push(ix);
            continue;
        }
        let Some((cols, printed, run)) = ix.into_one(rows, k) else { unreachable!("an order of runs") };
        let given = match run.give(&ib.facts) {
            Ok(given) => given,
            Err(run) => {
                run_counts().orders_kept[2].fetch_add(1, AtomicOrdering::Relaxed);
                out.push(Index::of_run(cols, printed, *run));
                continue;
            }
        };
        let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
        let added = {
            let _g = ib.facts.ix.lock().unwrap_or_else(|e| e.into_inner());
            // SAFETY: under the block's index lock; the chunks are the run's, in this block, written.
            unsafe { ib.relation().try_add_order(&ib.facts.block, &key, given.0) }
        };
        match added {
            // SAFETY: order `i` was just built in `part`'s relation's directory, which `part` keeps.
            Some(i) => {
                run_counts().orders_kept[0].fetch_add(1, AtomicOrdering::Relaxed);
                out.push(Index::of_run(cols, printed, unsafe { runs::Run::in_block(part, i) }));
            }
            None => {
                // The directory is full: the order stays as it was, its chunks its own again.
                run_counts().orders_kept[2].fetch_add(1, AtomicOrdering::Relaxed);
                out.push(Index::of_run(cols, printed, given.into_run(&ib.facts, part.life())));
            }
        }
    }
    out
}

/// Drops native relations `tables` of `conn`'s run: no later stratum reads them (`plan::last_reads`), so their rows
/// and the indexes the waves kept are freed now, not when the run ends.
pub fn release(conn: &Connection, tables: &[String]) {
    forgotten_on_close();
    let on = on(conn);
    let mut derived = on.derived.lock();
    for t in tables {
        derived.remove(t);
    }
}

/// Drops the indexes of native relations `tables` that stay to the run's end (outputs, kept relations) but that no
/// later stratum reads: their rows are read once more, in order, and their per-column indexes were most of their
/// size. A relation shared with a reader still open keeps them.
/// The head columns `j` makes texts into as written (decision 0659): a cat, or a slot a text function, a `cat` or a
/// `str_concat` binds.
fn made_text_columns(j: &JoinRule) -> Vec<usize> {
    use crate::code_rule_dsl::logic::device::caps::{self, DeviceFn};
    let makes = |s: usize| {
        j.steps.iter().any(|st| match st {
            Step::Cat { out, bind: true, .. } | Step::StrJoin { out, bind: true, .. } => *out == s,
            Step::Func { name, out, bind: true, .. } => *out == s && (*name == "str_concat" || matches!(caps::device_fn(name), Some(DeviceFn::Text { .. } | DeviceFn::RegexReplace))),
            _ => false,
        })
    };
    j.out.iter().enumerate().filter(|(_, t)| match **t {
        Term::Cat(..) => true,
        Term::Slot(s) => makes(s),
        Term::Const(_) => false,
    }).map(|(c, _)| c).collect()
}

pub fn unindex(conn: &Connection, tables: &[String]) {
    forgotten_on_close();
    let on = on(conn);
    let mut derived = on.derived.lock();
    for t in tables {
        if let Some(rel) = derived.get_mut(t).and_then(Arc::get_mut) {
            rel.chains = Vec::new();
            *rel.idx.get_mut().unwrap() = HashMap::default();
            // Its orders lie in its block's directory (decision 0478 step 5b), given back with the relation's other chunks
            // when it is released (`Relation::release`).
        }
    }
}

/// Drops the input relations loaded on `conn`'s database that read any of `tables` (their views and indexes), and
/// the stored tables of those names: no later stratum reads them.
pub fn forget_inputs_of(conn: &Connection, tables: &[String]) {
    let path = conn_path(conn).to_string();
    let reads = |key: &spec::InputKey| key.sql.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| tables.iter().any(|t| t == w));
    on(conn).inputs.lock().retain(|key, _| !reads(key));
    crate::code_rule_dsl::logic::profile::shared::<StoredTables>().0.lock().unwrap().retain(|(p, t), _| *p != path || !t.rsplit('.').next().is_some_and(|n| tables.iter().any(|x| x == n)));
}

/// Drops every native relation of `conn`'s runs: a chunk's, once its exports are written to the cross-file part.
pub fn forget_derived(conn: &Connection) {
    let on = on(conn);
    on.derived.lock().clear();
    on.histograms.lock().clear();
}

/// A native relation of `conn`'s run, for a caller that keeps it past the run with the indexes it has (a session's
/// relations, decision 0090 step 3).
pub fn held(conn: impl Scoped, table: &str) -> Option<Arc<InRel>> {
    let conn = conn.db();
    on(conn).derived.lock().get(table).cloned()
}

/// A native relation of `conn`'s run as the caller reads an output: each live row, its columns `text` gives as the
/// symbols' text (what `sym_text` gives in SQL), the others as integers. `None`: the run holds no such relation. The
/// rows are read where the engine holds them: an output is not written to a table to be read back.
/// How an output's column is shown (`output_rows`, `source_rows`): an integer as it is, a symbol by its text, a node
/// path by its text (`path_tables::path_text`, decision 0722).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    Int,
    Text,
    Path,
}

/// Column value `v`, shown as `how` says, the symbols' texts read in `syms`.
fn shown(syms: &Interner, how: Shown, v: i64, at: &str) -> Result<Value> {
    let text = |v: i64| -> Result<String> {
        if !syms.known(v)? {
            return Err(err(format!("{at}no symbol {v}")));
        }
        Ok(syms.name(v))
    };
    Ok(match how {
        Shown::Int => Value::Integer(v),
        Shown::Text => Value::Text(text(v)?),
        Shown::Path => Value::Text(rerail_lang::code_rule_dsl::path_tables::path_text(&text(i64::from(rerail_blocks::located::path_atom(v)))?, v)),
    })
}

pub fn output_rows(conn: &Connection, table: &str, how: &[Shown]) -> Result<Option<Vec<Vec<Value>>>> {
    let Some(rel) = held(conn, table) else { return Ok(None) };
    let syms = symbols(conn)?;
    let syms = syms.read().unwrap();
    let mut out = Vec::with_capacity(rel.rows());
    let at = format!("{table}: ");
    for id in 0..rel.len() {
        if is_dead(&rel.dead, id as u32) {
            continue;
        }
        let row = rel.values(id);
        let mut vals = Vec::with_capacity(row.len());
        for (c, &v) in row.iter().enumerate() {
            vals.push(shown(&syms, how.get(c).copied().unwrap_or(Shown::Int), v, &at)?);
        }
        out.push(vals);
    }
    Ok(Some(out))
}

/// The rows of `src`, an input bound on `conn`, as an output is read (`output_rows`): its columns `text` gives as the
/// symbols' text, the others as integers. An input the run hands on as an output is read where it is bound.
pub fn source_rows(conn: &Connection, src: &dyn crate::code_rule_dsl::facts::vtab::Source, how: &[Shown]) -> Result<Vec<Vec<Value>>> {
    let syms = symbols(conn)?;
    let syms = syms.read().unwrap();
    let k = src.columns().len();
    let mut out = Vec::with_capacity(src.len());
    for row in 0..src.len() {
        let mut vals = Vec::with_capacity(k);
        for c in 0..k {
            vals.push(shown(&syms, how.get(c).copied().unwrap_or(Shown::Int), src.value(row, c), "")?);
        }
        out.push(vals);
    }
    Ok(out)
}

/// `finding` decoded where the engine holds it: each (check, node) with the node's document's path and the node's
/// start, from the bound `node` and `doc` inputs, as SQL's join of `finding` with them gives (each distinct).
/// `None`: the run holds no `finding`, or `node` or `doc` is not bound in place.
pub fn finding_rows(conn: &Connection) -> Result<Option<Vec<(String, String, i64)>>> {
    let Some(rel) = held(conn, "finding") else { return Ok(None) };
    let (Some(node), Some(doc)) = (crate::code_rule_dsl::facts::vtab::bound_source(conn, "node"), crate::code_rule_dsl::facts::vtab::bound_source(conn, "doc")) else { return Ok(None) };
    let col = |src: &dyn crate::code_rule_dsl::facts::vtab::Source, name: &str| src.columns().iter().position(|c| c == name);
    let (Some(nn), Some(nd), Some(ns), Some(dd), Some(dp)) = (col(node.as_ref(), "n"), col(node.as_ref(), "d"), col(node.as_ref(), "start"), col(doc.as_ref(), "d"), col(doc.as_ref(), "path")) else { return Ok(None) };
    let syms = symbols(conn)?;
    let syms = syms.read().unwrap();
    let name = |v: i64| if !syms.known(v)? { Err(err(format!("finding: no symbol {v}"))) } else { Ok(syms.name(v)) };
    let mut out = Vec::with_capacity(rel.rows());
    for id in 0..rel.len() {
        if is_dead(&rel.dead, id as u32) {
            continue;
        }
        let row = rel.values(id);
        let Some(ks) = node.lookup(nn, &[row[1]]) else { return Ok(None) };
        for k in ks {
            let Some(ds) = doc.lookup(dd, &[node.value(k, nd)]) else { return Ok(None) };
            for d in ds {
                out.push((name(row[0])?, name(doc.value(d, dp))?, node.value(k, ns)));
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(Some(out))
}

/// Puts a relation kept from an earlier run into `conn`'s next run as the input `table`: its strata read it in place,
/// with the indexes it has (`r:` sources), not copied into a source and indexed again. The run's planner takes the
/// names (`adopted`).
pub fn adopt(conn: &Connection, table: &str, rel: Arc<InRel>) {
    crate::code_rule_dsl::logic::run::shape::held(table);
    let _ = rel.name.set(table.to_owned());
    forgotten_on_close();
    let on = on(conn);
    on.derived.lock().insert(table.to_owned(), rel);
    on.adopted.lock().insert(table.to_owned());
}

/// Holds `table` in `conn`'s run as `rel`, a relation it already holds under another name: a quiet stratum's
/// relation is its kept one, unchanged (decision 0101 §1), shared with its indexes.
pub fn hold_as(conn: impl Scoped, table: &str, rel: Arc<InRel>) {
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    hold_maintained(conn, table, rel);
}

/// Holds `table` in `conn`'s run as `rel`, its kept relation, for a component that maintains it from its deltas: the
/// rows an earlier snapshot left, which the profile does not count as this run's (the component's close does).
pub fn hold_maintained(conn: impl Scoped, table: &str, rel: Arc<InRel>) {
    crate::code_rule_dsl::logic::run::shape::held(table);
    let _ = rel.name.set(table.to_owned());
    let conn = conn.db();
    forgotten_on_close();
    on(conn).derived.lock().insert(table.to_owned(), rel);
}

/// A native fact operator's completed set. No rows are published until a SQL consumer materializes it.
/// Unlike `adopt`, this is a result of the current run, not an input scheduled for the next one.
/// `retain`, `rows` (a request's answers) held with the rows `table` holds now: those rows shared where they lie (a
/// clone of its `Rows`, decision 0353 step 8), each answer it lacks written after them. Its rows are read once, to
/// drop the answers it holds; none is copied. A relation it holds as a view, or of another width, is replaced.
pub fn retain_with(conn: impl Scoped, table: &str, rows: Vec<Vector<i64>>, types: Vec<u8>) -> Result<()> {
    let db = conn.db();
    let old = on(db).derived.lock().get(table).cloned().filter(|o| o.view.is_none() && o.k == types.len() && o.k > 0);
    let Some(old) = old else { return retain(db, table, rows, types) };
    if rows.iter().any(|r| r.len() != types.len()) { return Err(err(format!("{table}: native result width differs from its declaration"))); }
    let mut new: std::collections::HashSet<Vec<i64>> = rows.iter().map(|r| r.to_vec()).collect();
    let mut row = vec![0i64; old.k];
    for id in 0..old.len() {
        if old.ndead > 0 && is_dead(&old.dead, id as u32) { continue; }
        for (c, v) in row.iter_mut().enumerate() { *v = old.value(id, c); }
        new.remove(&row);
        if new.is_empty() { break; }
    }
    if new.is_empty() { return Ok(()); }
    let mut new: Vec<Vec<i64>> = new.into_iter().collect();
    new.sort_unstable();
    let mut data = old.rows.clone();
    for r in &new { data.extend_from_slice(r); }
    let n = old.len() + new.len();
    // Its dead rows' bits, the answers after them live.
    let dead = if old.ndead == 0 { Vector::new() } else { let mut d: Vector<u64> = old.dead.iter().copied().collect(); d.resize(n.div_ceil(64), 0); d };
    let mut rel = InRel::held(data, n, types, dead);
    Arc::get_mut(&mut rel).unwrap().stored = 0;
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    on(db).derived.lock().insert(table.to_owned(), rel);
    Ok(())
}

/// `retain` of rows given flat, `types.len()` cells each (a Rust form's): sorted and their repeats dropped where they
/// lie, no row a vector of its own.
pub fn retain_cells(conn: impl Scoped, table: &str, mut cells: Vector<i64>, types: Vec<u8>) -> Result<()> {
    let conn = conn.db();
    let k = types.len();
    if k == 0 || !cells.len().is_multiple_of(k) { return Err(err(format!("{table}: native result width differs from its declaration"))); }
    let n = sort_cells(cells.as_mut_slice(), k);
    cells.truncate(n * k);
    holds_sorted(conn, table, InRel::of_cells(cells, n, types));
    Ok(())
}

/// Sorts `cells`' rows of `k` cells and moves each row once to the front: the rows kept.
/// A native result `rel` of `table`, its rows sorted whole and distinct (`sort_cells`, `retain`, `retain_flat`),
/// held under its name with that order recorded: its readers read it in place, not sorting it again (AD-014).
fn holds_sorted(conn: impl Scoped, table: &str, mut rel: Arc<InRel>) {
    let n = rel.len();
    runs::note_ordered(n as u64);
    let r = Arc::get_mut(&mut rel).expect("a new relation");
    r.stored = 0;
    if n > 0 {
        let cols: Vector<usize> = (0..r.k).collect();
        r.sorted.note(&r.rows, r.k, &cols, 0, n as u32);
    }
    let _ = rel.name.set(table.to_owned());
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    on(conn.db()).derived.lock().insert(table.to_owned(), rel);
}

fn sort_cells(cells: &mut [i64], k: usize) -> usize {
    fn sorted<const K: usize>(cells: &mut [i64]) -> usize {
        let (rows, _) = cells.as_chunks_mut::<K>();
        rows.sort_unstable();
        let mut n = 0;
        for i in 0..rows.len() {
            if n == 0 || rows[i] != rows[n - 1] {
                rows[n] = rows[i];
                n += 1;
            }
        }
        n
    }
    match k {
        1 => sorted::<1>(cells),
        2 => sorted::<2>(cells),
        3 => sorted::<3>(cells),
        4 => sorted::<4>(cells),
        5 => sorted::<5>(cells),
        6 => sorted::<6>(cells),
        _ => {
            let mut rows: Vec<Vec<i64>> = cells.chunks(k).map(<[i64]>::to_vec).collect();
            rows.sort_unstable();
            rows.dedup();
            for (i, r) in rows.iter().enumerate() {
                cells[i * k..(i + 1) * k].copy_from_slice(r);
            }
            rows.len()
        }
    }
}

pub fn retain(conn: impl Scoped, table: &str, mut rows: Vec<Vector<i64>>, types: Vec<u8>) -> Result<()> {
    let conn = conn.db();
    if rows.iter().any(|r| r.len() != types.len()) { return Err(err(format!("{table}: native result width differs from its declaration"))); }
    rows.sort_unstable();
    rows.dedup();
    holds_sorted(conn, table, InRel::flat(&rows, types));
    Ok(())
}

/// SPIKE (`spike_strata`): `retain` of rows held flat, `types.len()` values a row: sorted and deduplicated by their
/// places, then copied once into the relation's rows, with no vector a row.
pub fn retain_flat(conn: impl Scoped, table: &str, flat: &[i64], types: Vec<u8>) -> Result<()> {
    let conn = conn.db();
    let k = types.len();
    if k == 0 || !flat.len().is_multiple_of(k) {
        return Err(err(format!("{table}: native result width differs from its declaration")));
    }
    let row = |i: u32| &flat[i as usize * k..(i as usize + 1) * k];
    let mut order: Vec<u32> = (0..(flat.len() / k) as u32).collect();
    order.sort_unstable_by(|&a, &b| row(a).cmp(row(b)));
    order.dedup_by(|a, b| row(*a) == row(*b));
    let n = order.len();
    let rows: Vector<i64> = order.iter().flat_map(|&i| row(i).iter().copied()).collect();
    holds_sorted(conn, table, InRel::from_flat(rows, n, types));
    Ok(())
}

/// SPIKE (`spike_eval`): `retain` of rows held flat that are distinct already (`types.len()` values a row), kept in
/// their order: copied once into the relation's rows, with no sort.
pub fn retain_distinct(conn: impl Scoped, table: &str, flat: &[i64], types: Vec<u8>) -> Result<()> {
    let conn = conn.db();
    let k = types.len();
    if k == 0 || !flat.len().is_multiple_of(k) {
        return Err(err(format!("{table}: native result width differs from its declaration")));
    }
    let rows: Vector<i64> = flat.iter().copied().collect();
    let rel = InRel::from_flat(rows, flat.len() / k, types);
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    on(conn).derived.lock().insert(table.to_owned(), rel);
    Ok(())
}

/// Holds `table` in `conn`'s run as a view of `src`'s columns `cols`, read in place (decisions 0329, 0353): a rule that
/// copies a bound input's columns (`kind(n, k) :- node(_, n, k, _, _)`, Q37), no stratum, no row read or copied. Its
/// probes are the source's: by a column the source keys (`Keyed`), its own index or order (a batch's `node`:
/// `Source::sorted_rows`, a field by child off the tape), else an index of its rows in its block. The caller gives
/// its statistics (`plan`'s `hold_view_in_place`: its base's, or counted when first planned with).
pub fn hold_view_in_place(conn: impl Scoped, table: &str, src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, cols: Vector<usize>, types: Vec<u8>) {
    crate::code_rule_dsl::logic::run::shape::held(table);
    let conn = conn.db();
    let rel = InRel::viewed(src, cols, types);
    let _ = rel.name.set(table.to_owned());
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    on(conn).derived.lock().insert(table.to_owned(), rel);
}

/// A changed read's versions given, not marked (0364 R1, R2): an input's old rows, its rows gone, its rows added and
/// its rows now,
/// each read in place over its source (its columns `cols` of it, or all), as `Version(table, Old | Minus | Plus)`
/// reads them while the maintain mode runs a stratum that reads it. Beside the relation, not in its place: an input
/// the engine holds is read as it is, with its indexes, and none is held under another name. `take_versions` drops
/// them.
pub fn give_versions(conn: impl Scoped, table: &str, types: Vec<u8>, given: [(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Option<rerail_blocks::vector::Vector<usize>>); 4]) {
    let conn = conn.db();
    let k = types.len();
    let view = |(src, cols): (Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Option<rerail_blocks::vector::Vector<usize>>)| -> Arc<InRel> {
        let viewed = cols.is_some();
        let view = View { src, cols: cols.unwrap_or_else(|| (0..k).collect()), ids: None, eqs: Vec::new(), of: None, orders: OnceLock::new() };
        Arc::new(InRel { vers: Default::default(), viewed, keyed: None, k, n: 0, rows: Rows::new(k), view: Some(view), base: false, types: types.clone(), stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    };
    forgotten_on_close();
    let given = given.map(view);
    for (rel, ver) in given.iter().zip(["old", "minus", "plus", "now"]) {
        let _ = rel.name.set(format!("{table} ({ver})"));
    }
    on(conn).given.lock().insert(table.to_owned(), given);
}

/// Drops `tables`' given versions (`give_versions`).
pub fn take_versions(conn: impl Scoped, tables: &[String]) {
    let conn = conn.db();
    let on = on(conn);
    let mut given = on.given.lock();
    for t in tables {
        given.remove(t.as_str());
    }
}

/// Holds `table` in `conn`'s run as `src`'s rows, read in place (a view of every row): a relation an index holds
/// (the reach index, decision 0119) is probed through the source's own lookups, never copied into rows.
pub fn hold_source(conn: impl Scoped, table: &str, src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, types: Vec<u8>) {
    let conn = conn.db();
    let rel = InRel::over_source(src, types);
    let _ = rel.name.set(table.to_owned());
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    on(conn).derived.lock().insert(table.to_owned(), rel);
}

/// The source a relation of `conn`'s run is held as (`hold_source`), for a caller that reads the index itself.
pub fn held_source(conn: impl Scoped, table: &str) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    let conn = conn.db();
    let rel = on(conn).derived.lock().get(table).cloned()?;
    rel.held_source()
}

/// Holds `table` in `conn`'s run as a relation with no rows, as a component that derived none would leave it: for a
/// stratum with nothing to run, which opens no component.
pub fn hold_empty(conn: impl Scoped, table: &str, types: Vec<u8>) {
    let conn = conn.db();
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || 0);
    on(conn).derived.lock().insert(table.to_owned(), InRel::flat(&[], types));
}

/// Holds `table` in `conn`'s run as a relation of `rows` (flat, `types.len()` values each): the program's stated facts
/// (the planner's), every document's alike, which every unit of a chunk reads whole (decision 0724 §9) as a program's
/// constants are. Held while units are bound, they were taken for rows of any document's, and the 28 components of
/// the Rust pack that read one ran whole (200 files, 2026-11-28), and those that read theirs after them.
pub fn hold_rows(conn: &Connection, table: &str, types: Vec<u8>, rows: Vector<i64>, n: usize) {
    crate::code_rule_dsl::logic::run::shape::held(table);
    let rel = InRel::kept(types, rows, n);
    let _ = rel.name.set(table.to_owned());
    forgotten_on_close();
    crate::code_rule_dsl::logic::profile::author_joins::observe(table, || rel.rows());
    on(conn).derived.lock().insert(table.to_owned(), rel);
}

/// `rel`, an earlier run's kept relation bound where it lies (decision 0401 F3), held as `conn`'s run's `table`.
pub fn hold_bound(conn: &Connection, table: &str, rel: Arc<InRel>) {
    crate::code_rule_dsl::logic::run::shape::held(table);
    let _ = rel.name.set(table.to_owned());
    forgotten_on_close();
    // Not observed (`author_joins::observe`): an earlier run's set, which this run's maintenance changes, not its own.
    on(conn).derived.lock().insert(table.to_owned(), rel);
}

/// A native relation of `conn`'s run with rows of its own (not a view), as a reader that keeps it reads it: where its
/// rows lie (decision 0353 step 8).
pub fn kept_rel(conn: &Connection, table: &str) -> Option<Arc<InRel>> {
    on(conn).derived.lock().get(table).filter(|rel| rel.view.is_none()).cloned()
}

/// Holds `table` in `conn`'s run as relation `of` (`hold_as`) where every live row of `of` passes `keep` (t52 step 3:
/// a filter every row passes is its relation), read where they lie to check. The rows held; `None` where `of` is not
/// held as rows, or a row fails `keep`.
pub fn hold_as_where_all(conn: &Connection, table: &str, of: &str, keep: impl Fn(&dyn crate::code_rule_dsl::facts::vtab::Source, usize) -> bool) -> Option<usize> {
    let rel = on(conn).derived.lock().get(of).cloned()?;
    if rel.view.is_some() {
        return None;
    }
    let src = Derived::source(Arc::clone(&rel), None);
    let n = src.len();
    if !(0..n).all(|r| keep(&*src, r)) {
        return None;
    }
    hold_as(conn, table, rel);
    Some(n)
}

/// A native relation of `conn`'s run as it can be kept and held again (`hold_rows`): its columns' types and its live
/// rows where they lie, as a source (`Derived`). Not a view.
pub fn kept_source(conn: &Connection, table: &str) -> Option<(Vec<u8>, Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)> {
    let rel = on(conn).derived.lock().get(table).cloned()?;
    if rel.view.is_some() {
        return None;
    }
    let types = rel.types.clone();
    Some((types, Derived::source(rel, None)))
}

/// The relations `adopt`ed into `conn`'s next run, taken by its planner.
pub fn adopted(conn: &Connection) -> std::collections::BTreeSet<String> {
    std::mem::take(&mut *on(conn).adopted.lock())
}

/// Under `RERAIL_WIDTH_CENSUS`: each relation's rows and values held when it is let go, by its name.
impl Drop for InRel {
    fn drop(&mut self) {
        if crate::code_rule_dsl::logic::profile::memory::width_census::on() && self.view.is_none() && self.n > 0 {
            // An unnamed relation by the span its first block was made in, and whether its rows are its own block's.
            let unnamed = || {
                let first = self.rows.parts().next();
                let span = first.and_then(|p| p.made_in()).unwrap_or("(no span)");
                let span: String = span.split('/').map(|p| p.split(" (").next().unwrap_or(p)).collect::<Vec<_>>().join("/");
                let segs = self.rows.parts().count();
                format!("(unnamed, {} parts) {span}", if segs > 1 { "several" } else { "one" })
            };
            let name = self.name.get().cloned().unwrap_or_else(unnamed);
            crate::code_rule_dsl::logic::profile::memory::width_census::relation(&name, self.n as u64, (self.n * self.k) as u64);
        }
    }
}

impl InRel {
    /// How its rows lie (the design "Planned Row Orders", step 4): a view's as it reads its source's (`View::laid`);
    /// its own rows' runs as their writers recorded them (`Sorted::laid`), dead rows too, every row in one. A row in
    /// none is a writer that recorded no order, and the panic names its relation and rows.
    pub fn laid(&self) -> rerail_blocks::order::Laid {
        if let Some(v) = &self.view {
            return v.laid();
        }
        let n = self.n as u32;
        self.sorted.laid(n).unwrap_or_else(|(a, b)| panic!("relation {:?}: its rows {a}..{b} of {n} were written in no order recorded", self.name.get()))
    }
    /// The record of the orders its rows lie in, by value (`runs::Sorted`): its own rows' as their writers noted them;
    /// a view's, its laid's runs led by values (`View::laid`), made when first asked.
    pub(super) fn orders(&self) -> &runs::Sorted {
        match &self.view {
            Some(v) => v.orders.get_or_init(|| runs::Sorted::of_laid(&v.laid())),
            None => &self.sorted,
        }
    }
    /// The ranges of its rows known in an order, each `(lo, hi, cols)`, in row order (`Sorted::ranges`): what a reader
    /// taking its rows in row order carries to what it makes of them (AD-008).
    pub fn runs(&self) -> Vec<(u32, u32, Vec<usize>)> {
        self.orders().ranges(0, self.len() as u32)
    }
    /// Column `c`'s least and greatest value over its rows (dead ones too), each column's read once when first asked
    /// (`[MAX, MIN]` with no rows); a view's from its source, where its source knows them (`Source::col_bounds`).
    pub fn col_range(&self, c: usize) -> Option<[i64; 2]> {
        if c >= self.k {
            return None;
        }
        // A view's, its source's where it knows them (a stored table's), over all its rows: a bound of a view of some.
        if let Some(v) = &self.view {
            return v.src.col_bounds(*v.cols.get(c)?);
        }
        if self.n == 0 {
            return Some([i64::MAX, i64::MIN]);
        }
        let r = self.ranges.get_or_init(|| {
            let mut r = vec![[i64::MAX, i64::MIN]; self.k];
            for id in 0..self.n {
                for (col, x) in r.iter_mut().enumerate() {
                    let v = self.rows.get(id as u32, col);
                    x[0] = x[0].min(v);
                    x[1] = x[1].max(v);
                }
            }
            r
        });
        Some(r[c])
    }

    /// Column `c`'s kept filter (decision 0488), where its sketches count every row of its own (no view's): what a
    /// screen of a probe of it may borrow, the CPU's and the device's.
    pub fn kept_keys(&self, c: usize) -> Option<&Arc<crate::code_rule_dsl::logic::bloom::Kept>> {
        if self.view.is_some() || self.sketches.len() != self.k {
            return None;
        }
        self.sketches.get(c).and_then(sketch::Sketch::filter)
    }

    /// A relation of `rows` (flat, `types.len()` values each) an earlier run kept (decision 0077 §4), in no table.
    pub fn kept(types: Vec<u8>, rows: Vector<i64>, n: usize) -> Arc<InRel> {
        let k = types.len();
        let rows = Rows::frozen(k, rows, n);
        let sorted = stated_sorted(&rows, k, n);
        Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows, view: None, base: false, types, stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted, sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    }
    /// Its columns' value types (the engine's codes).
    /// Its table's name, once the run holds it by name.
    pub fn table_name(&self) -> Option<&str> {
        self.name.get().map(String::as_str)
    }
    pub fn types(&self) -> &[u8] {
        &self.types
    }
    /// A relation of `rows` (each of `types.len()` values), for one a run left in a table rather than in the engine.
    pub fn flat(rows: &[Vector<i64>], types: Vec<u8>) -> Arc<InRel> {
        let flat: Vector<i64> = rows.iter().flat_map(|r| r.iter().copied()).collect();
        Self::of_cells(flat, rows.len(), types)
    }
    /// A relation of `n` rows given flat, `types.len()` cells each, held where they lie.
    pub fn of_cells(flat: Vector<i64>, n: usize, types: Vec<u8>) -> Arc<InRel> {
        let k = types.len();
        let rows = Rows::frozen(k, flat, n);
        let sorted = stated_sorted(&rows, k, n);
        Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows, view: None, base: false, types, stored: n, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted, sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    }
    /// `src`'s columns `cols`, filtered by `eqs` (each a column of `src` and its value), as `view` opens a
    /// `SELECT cols ... WHERE c = v` input (`cols` empty: `SELECT 1`, a gate's, its one column no source column).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn over_filtered(src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, cols: Vector<usize>, eqs: Vec<(usize, i64)>, types: Vec<u8>) -> Arc<InRel> {
        let k = types.len();
        debug_assert!(cols.len() == k || cols.is_empty());
        let view = View { src, cols, ids: Some(OnceLock::new()), eqs, of: None, orders: OnceLock::new() };
        Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n: 0, rows: Rows::new(k), view: Some(view), base: false, types, stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ranges: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    }
    /// A view of `src`'s columns `cols`, read in place (`hold_view_in_place`): its rows the source's, row for row, a
    /// row found by a column the source keys (`Keyed`).
    pub fn viewed(src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, cols: Vector<usize>, types: Vec<u8>) -> Arc<InRel> {
        let k = types.len();
        debug_assert_eq!(cols.len(), k);
        let keyed = Keyed::of(&src, &cols);
        let view = View { src, cols, ids: None, eqs: Vec::new(), of: None, orders: OnceLock::new() };
        Arc::new(InRel { vers: Default::default(), viewed: true, keyed, k, n: 0, rows: Rows::new(k), view: Some(view), base: false, types, stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    }
    /// A relation of `n` rows, flat (`types.len()` values each), as a stored frame gives them (t33 K4): read as a
    /// relation the run derived.
    /// `from_flat`, its rows recorded in order on `cols` (debug builds check it): a test's relation made in an order.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn from_flat_in_order(rows: Vector<i64>, n: usize, types: Vec<u8>, cols: &[usize]) -> Arc<InRel> {
        let mut rel = Arc::try_unwrap(Self::from_flat(rows, n, types)).ok().expect("a new relation");
        let cols: Vector<usize> = cols.iter().copied().collect();
        rel.sorted.note(&rel.rows, rel.k, &cols, 0, n as u32);
        Arc::new(rel)
    }
    /// A relation of `rows` as they are given, recorded as they lie (`stated_sorted`: a run where a row falls below
    /// the one before it, AD-015).
    pub fn from_flat(rows: Vector<i64>, n: usize, types: Vec<u8>) -> Arc<InRel> {
        let k = types.len();
        let rows = Rows::frozen(k, rows, n);
        let sorted = stated_sorted(&rows, k, n);
        Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows, view: None, base: false, types, stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted, sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    }
    /// A kept recursive relation (`packed`, an entry that keeps its rows' levels) read in for a run that maintains it
    /// (`Rel::based`), its types the engine's `types`: `None` when it keeps no levels or is not of `types`' width.
    ///
    /// copy: load: the rows and their levels into the run's relation, which maintains a recursive stratum by them.
    /// One pass over its columns decoded where they lie, a chunk of rows at a time (`ColDec::fill`): each chunk's rows
    /// written once into the relation's part, raw (`freeze_raw`). When its rows lie strictly sorted on every column in
    /// turn (packed with its first columns as its order key, `KeptW::put_rows`), the same pass counts its columns'
    /// sketches, its dedup order is the rows as they lie (`Index::of_lex`, no list), and `based` starts
    /// from both. Before, its values were each found through their column's parts (`Packed::get`), gathered, written,
    /// sealed in new encodings (`Rows::frozen`), then read back one by one to be sorted and counted. Each column's
    /// sketch makes its filter for all `n` rows (`Sketch::expecting`) and folds it to its keys after (`fit`): the
    /// columns were read a second time where a filter made small outgrew them (`Sketch::grow`, 57 of this load's 212
    /// samples on a callreal edit).
    pub fn kept_leveled(packed: &rerail_blocks::packed::Packed, types: Vec<u8>) -> Option<Arc<InRel>> {
        use rerail_blocks::packed::FILL;
        let (k, n) = (types.len(), packed.len());
        let levels = packed.levels()?;
        if packed.arity as usize != k {
            return None;
        }
        let key = &packed.okey[..packed.nokey as usize];
        let lex = !key.is_empty() && key.iter().enumerate().all(|(i, &c)| c as usize == i);
        let ordered = lex && k >= 2;
        let cols: Vec<_> = (0..k).map(|c| packed.col(c).dec()).collect();
        let mut rows = Rows::with_hint(k, n);
        let mut sketches: Vec<Sketch> = if ordered { (0..k).map(|_| Sketch::expecting(n)).collect() } else { Vec::new() };
        // copy: not block data: a chunk of decoded values, written into the relation and never kept.
        let mut chunk: Vector<i64> = Vector::with_capacity(FILL * k);
        let mut col = [0i64; FILL];
        for at in (0..n).step_by(FILL) {
            let m = (n - at).min(FILL);
            // SAFETY: plain values, each of the `m * k` written below before anything reads it.
            unsafe { chunk.set_len(m * k) };
            for (c, d) in cols.iter().enumerate() {
                d.fill(at, &mut col[..m]);
                for (i, &v) in col[..m].iter().enumerate() {
                    chunk[i * k + c] = v;
                }
                if let Some(sk) = sketches.get_mut(c) {
                    col[..m].iter().for_each(|&v| sk.add(v));
                }
            }
            // copy: load: the chunk's rows written once into the relation's part.
            rows.extend_from_slice(&chunk);
        }
        for (sk, d) in sketches.iter_mut().zip(&cols) {
            // Past the largest filter it is made at that and may still outgrow it: made again, as before.
            sk.grow(|| (0..n).map(|i| d.get(i)));
            sk.fit();
        }
        let mut level = Vector::with_capacity(n);
        levels.for_each(|v| level.push(v as u32));
        let mut rel = Arc::into_inner(Self::from_flat(rerail_blocks::vector::Vector::new(), 0, types)).expect("a new relation");
        rel.rows = rows.freeze_raw(n);
        rel.n = n;
        let home = rel.rows.home();
        // Each row's level, written once in its rows' block (decision 0478 R5).
        rel.level = crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), level);
        // Its rows lie in its sort key's order (`Packed::okey`), as its view's source says (`KeptSource::order`): the
        // whole row's where the key is every column in turn, else its leading columns'.
        if !key.is_empty() && n > 0 {
            let on: Vec<usize> = if lex { (0..k).collect() } else { key.iter().map(|&c| c as usize).collect() };
            rel.sorted = runs::Sorted::whole(n as u32, &on);
        } else {
            // No sort key: its rows recorded as they lie (AD-015).
            rel.sorted = stated_sorted(&rel.rows, k, n);
        }
        if ordered && n > 0 {
            rel.chains = vec![Index::of_lex(&rel.rows, k, n as u32)];
            rel.sketches = sketches;
        }
        Some(Arc::new(rel))
    }
    /// Its live rows' levels, in `live_rows`' order: `None` unless every row has one (`has_levels`).
    /// Each live row's level, by its place among the live rows, where it has them (`has_levels`).
    pub fn each_live_level(&self, f: &mut dyn FnMut(usize, u32)) {
        if !self.has_levels() {
            return;
        }
        for (i, id) in (0..self.n).filter(|&id| self.ndead == 0 || !is_dead(&self.dead, id as u32)).enumerate() {
            f(i, self.level[id]);
        }
    }
    pub fn live_levels(&self) -> Option<Vector<u32>> {
        if !self.has_levels() {
            return None;
        }
        Some((0..self.n).filter(|&id| self.ndead == 0 || !is_dead(&self.dead, id as u32)).map(|id| self.level[id]).collect())
    }
    /// A relation of `rows` (`n` of them, `types.len()` values each) gathered where they lie (`Rows::append_part`),
    /// rows `dead` marks not among them: an export the chunks handed on, read in place.
    pub fn held(rows: Rows, n: usize, types: Vec<u8>, dead: Vector<u64>) -> Arc<InRel> {
        // Its dead rows written once in its rows' block (decision 0478 step 5d).
        let dead = crate::code_rule_dsl::facts::rows::collect_in(rows.home().as_ref(), dead);
        Self::held_shared(rows, n, types, dead, crate::code_rule_dsl::facts::rows::vector_in(None, 0))
    }
    /// `held`, its dead bits and levels a kept block's, read where they lie (decision 0401 F3).
    pub fn held_shared(rows: Rows, n: usize, types: Vec<u8>, dead: rerail_blocks::vector::Vector<u64>, level: rerail_blocks::vector::Vector<u32>) -> Arc<InRel> {
        let k = types.len();
        debug_assert!(level.is_empty() || level.len() == n, "{} levels of {n} rows", level.len());
        let ndead = dead.iter().map(|w| w.count_ones() as usize).sum();
        let sorted = stated_sorted(&rows, k, n);
        Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows, view: None, base: false, types, stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted, sketches: Vec::new(), serves: Vec::new(), dead, ndead, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level, stats: None })
    }
    /// Its rows, as a source of columns `names`.
    pub fn source(self: &Arc<Self>, names: Vec<String>) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
        Derived::source(Arc::clone(self), Some(names))
    }
    /// Its rows' bytes and their levels' (decision 0090, 4 bytes a row); its indexes not counted.
    pub fn bytes(&self) -> usize {
        self.rows.bytes() + self.level.len() * 4
    }
    /// What it holds in memory, by part: its values, its rows' levels, and its dedup set, dead bits and hash
    /// indexes (each by capacity, the bytes allocated).
    /// The index-cost spike (`RERAIL_INDEX_SPIKE`): its probed key-column sets `shapes` answered by column orders
    /// (`ordered`) and by today's per-column chains, timed on keys of its own rows (every `stride`th), with the
    /// counts checked equal; and its dedup test by the set and by the order holding every column. A line, and the
    /// orders' bytes; `None` for a view.
    /// The index-cost spike's growth (`RERAIL_INDEX_GROW`): the relation's rows again, wave by wave (by the level each
    /// row was pushed at; 4096 rows a wave without levels), with as many duplicates offered as its derivations had
    /// (`RERAIL_SPIKE_DERIVATIONS`), into today's dedup set and chains (`Rel::push`, the engine's own) and into the
    /// mixed shape grown (`Growing` for the whole row and `hot`, `Runs` for the `orders`, each wave's run its delta).
    fn grow_spike(&self, name: &str, hot: &[Vector<usize>], orders: Vec<Vector<usize>>, rest: &[Vector<usize>], rest_counts: &[u64]) -> String {
        let flat = self.rows.to_vec(0, self.n, self.k);
        let (k, n, rows) = (self.k, self.n, &flat[..]);
        // Waves: runs of one level, or of 4096 rows.
        // The rows a maintained run added to the kept relation it started as (`Origin::Based`), else the last wave:
        // the delta path, timed apart.
        let based = match &self.from { Some(Origin::Based { n: old, .. }) if *old < n => Some(*old), _ => None };
        let mut waves: Vec<(usize, usize)> = Vec::new();
        let mut lo = 0;
        for id in 1..=n {
            let cut = id == n || Some(id) == based || if self.level.len() == n { self.level[id] != self.level[lo] } else { id - lo >= 4096 };
            if cut {
                waves.push((lo, id));
                lo = id;
            }
        }
        // Duplicates offered: (derived - new) / new of the relation's derivations, spread evenly, each a row of an
        // earlier wave.
        let dup = crate::code_rule_dsl::logic::run::with_local(|all: &Derivations| all.0.lock().unwrap().get(name).copied()).map_or(0.0, |(d, nw)| if nw > 0 { d.saturating_sub(nw) as f64 / nw as f64 } else { 0.0 });
        let mut offers: Vec<Vector<u32>> = Vec::with_capacity(waves.len());
        let mut owed = 0.0f64;
        let mut seed = 0x9e37_79b9u64;
        for &(lo, hi) in &waves {
            let mut o: Vector<u32> = (lo as u32..hi as u32).collect();
            owed += dup * (hi - lo) as f64;
            while owed >= 1.0 && hi > 0 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                o.push(((seed >> 33) % hi as u64) as u32);
                owed -= 1.0;
            }
            offers.push(o);
        }
        let offered: usize = offers.iter().map(|v| v.len()).sum();
        let split = based.unwrap_or_else(|| waves.last().map_or(0, |w| w.0));
        let in_delta = |wi: usize| waves[wi].0 >= split;
        let delta_offers: usize = offers.iter().enumerate().filter(|(i, _)| in_delta(*i)).map(|(_, o)| o.len()).sum();
        // Today: a fresh relation with the kept one's composite chains, the engine's own push.
        let t = Instant::now();
        let mut now = Rel::new(name, &self.types, &(0..self.types.len()).collect::<Vec<_>>());
        now.leveled = false;
        for ix in &self.chains {
            now.want(if ix.is_hashed() { ix.hash_key() } else { &ix.cols });
        }
        let mut held_now = 0usize;
        let (mut now_delta, mut now_copy) = (0.0f64, 0.0f64);
        for (wi, o) in offers.iter().enumerate() {
            if wi > 0 && in_delta(wi) && !in_delta(wi - 1) {
                // Today a maintained run starts from a copy of the kept relation's set and chains (`Rel::based`).
                let t = Instant::now();
                std::hint::black_box(now.idx.clone());
                now_copy = t.elapsed().as_secs_f64() * 1e3;
            }
            let tw = Instant::now();
            let lo = now.n;
            now.reserve(o.len());
            for &id in o {
                held_now += usize::from(now.push(&rows[id as usize * k..][..k]));
            }
            let hi = now.n;
            now.set_delta(lo, hi);
            if in_delta(wi) {
                now_delta += tw.elapsed().as_secs_f64() * 1e3;
            }
        }
        let now_ms = t.elapsed().as_secs_f64() * 1e3;
        let now_bytes = now.idx.iter().map(Index::bytes).sum::<usize>();
        drop(now);
        // The mixed shape. Ids are the kept relation's: a duplicate offer is an earlier row's id again.
        let id_bits = 32 - (n as u32 + 1).leading_zeros();
        let t = Instant::now();
        let mut set = ordered::Growing::new((0..k).collect(), id_bits);
        let mut placed: Vec<ordered::Growing> = hot.iter().map(|c| ordered::Growing::new(c.clone(), id_bits)).collect();
        let fanout: usize = std::env::var("RERAIL_RUNS_FANOUT").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
        let prefix: Vector<usize> = orders.iter().map(|o| rest.iter().filter(|s| o[..s.len()].iter().all(|c| s.contains(c))).map(|v| v.len()).max().unwrap_or(1)).collect();
        let mut runs: Vec<ordered::Runs> = orders.iter().cloned().map(|o| ordered::Runs::with_fanout(o, fanout)).collect();
        let mut waves_fresh: Vec<Vector<u32>> = Vec::new();
        let mut held_new = 0usize;
        let (mut t_set, mut t_placed, mut t_runs) = (0.0f64, 0.0f64, 0.0f64);
        let mut seen = vec![0u64; n.div_ceil(64)];
        let (mut new_delta, mut new_copy) = (0.0f64, 0.0f64);
        for (wi, o) in offers.iter().enumerate() {
            if wi > 0 && in_delta(wi) && !in_delta(wi - 1) {
                let t = Instant::now();
                std::hint::black_box((set.clone_slots(), placed.iter().map(ordered::Growing::clone_slots).collect::<Vec<_>>(), runs.iter().map(|r| r.runs.clone()).collect::<Vec<_>>()));
                new_copy = t.elapsed().as_secs_f64() * 1e3;
            }
            let t0 = Instant::now();
            // The wave's rows by hash, so the inserts walk the table forward.
            let mut hs: Vec<(u64, u32)> = o.iter().map(|&id| (ordered::key_hash(rows[id as usize * k..][..k].iter().copied()), id)).collect();
            hs.sort_unstable();
            set.reserve(rows, k, hs.len());
            let mut fresh: Vector<u32> = rerail_blocks::vector::Vector::with_capacity(hs.len());
            for &(h, id) in &hs {
                // A duplicate offer names an earlier row; its own id was placed then.
                let first = seen[id as usize / 64] & (1 << (id % 64)) == 0;
                if first && set.insert(rows, k, id, h, true) {
                    seen[id as usize / 64] |= 1 << (id % 64);
                    fresh.push(id);
                } else if !first {
                    // Probe only: found, so not inserted (`insert` returns false before placing a duplicate).
                    std::hint::black_box(set.insert_probe(rows, k, id, h));
                }
            }
            held_new += fresh.len();
            let t1 = Instant::now();
            for p in &mut placed {
                let mut hs: Vec<(u64, u32)> = fresh.iter().map(|&id| (ordered::key_hash(p.cols.iter().map(|&c| rows[id as usize * k + c])), id)).collect();
                hs.sort_unstable();
                p.reserve(rows, k, hs.len());
                for &(h, id) in &hs {
                    p.insert(rows, k, id, h, false);
                }
            }
            let t2 = Instant::now();
            for r in &mut runs {
                r.add_wave(rows, k, fresh.clone());
            }
            waves_fresh.push(fresh);
            t_runs += t2.elapsed().as_secs_f64();
            t_placed += (t2 - t1).as_secs_f64();
            t_set += (t1 - t0).as_secs_f64();
            if in_delta(wi) {
                new_delta += t0.elapsed().as_secs_f64() * 1e3;
            }
        }
        let new_ms = t.elapsed().as_secs_f64() * 1e3;
        // The orders grown again four ways, each timed, with a probe's time over what it ends as (each order's
        // longest covered key, at sampled rows) and the step's probes of the order (its covered sets' counts):
        // merged as runs come (fanout 2), the same with each id's tag, never merged (a run a wave), and that too
        // with tags. A run never merged is merged once (timed) where the step's probes would cost more over its
        // runs than over one run and the merge.
        let mut variants = String::new();
        if !orders.is_empty() {
            let live: Vector<u32> = (0..n as u32).filter(|&id| !is_dead(&self.dead, id)).collect();
            let sample: Vector<u32> = live.iter().step_by((live.len() / 2048).max(1)).copied().collect();
            // Each covered set's probes go to the first order it is a prefix of.
            let mut probes = vec![0u64; orders.len()];
            for (s, &c) in rest.iter().zip(rest_counts) {
                if let Some(i) = orders.iter().position(|o| o[..s.len()].iter().all(|c| s.contains(c))) {
                    probes[i] += c;
                }
            }
            let keys = |order: &[usize], len: usize| -> Vec<Vector<i64>> {
                sample.iter().map(|&id| { let r = self.row(id as usize); order[..len].iter().map(|&c| r[c]).collect() }).collect()
            };
            let best_ns = |f: &dyn Fn()| -> f64 {
                let mut best = f64::MAX;
                for _ in 0..3 {
                    let t = Instant::now();
                    f();
                    best = best.min(t.elapsed().as_nanos() as f64 / sample.len().max(1) as f64);
                }
                best
            };
            // (grow ms, probe-weighted ms over what it ends as, merge-once ms or 0, probe ns, rows read by merges)
            let mut sums = [(0.0f64, 0.0f64, 0.0f64, 0.0f64, 0usize); 6];
            for (oi, order) in orders.iter().enumerate() {
                let len = prefix[oi];
                let ks = keys(order, len);
                let w = probes[oi] as f64;
                // 0: merged as they come.
                let t = Instant::now();
                let mut eager = ordered::Runs::with_fanout(order.clone(), 2);
                for f in &waves_fresh { eager.add_wave(rows, k, f.clone()); }
                let grow = t.elapsed().as_secs_f64() * 1e3;
                let ns = best_ns(&|| for key in &ks { std::hint::black_box(eager.count(rows, k, key)); });
                sums[0] = (sums[0].0 + grow, sums[0].1 + w * ns / 1e6, 0.0, sums[0].3 + ns, sums[0].4 + eager.merged);
                // 1: the same with tags.
                let t = Instant::now();
                let mut tagged = ordered::TaggedRuns::with_fanout(order.clone(), 2);
                for f in &waves_fresh { tagged.add_wave(rows, k, f.clone()); }
                let grow = t.elapsed().as_secs_f64() * 1e3;
                let ns = best_ns(&|| for key in &ks { std::hint::black_box(tagged.count(rows, k, key)); });
                sums[1] = (sums[1].0 + grow, sums[1].1 + w * ns / 1e6, 0.0, sums[1].3 + ns, sums[1].4 + tagged.row_compares);
                // 4: the same, its probes from the tag's interpolated place (mldb's PathIndex); the merges' tag
                // collisions (ties of different leading values).
                let ns = best_ns(&|| for key in &ks { std::hint::black_box(tagged.count_interp(rows, k, key)); });
                sums[4] = (sums[4].0 + grow, sums[4].1 + w * ns / 1e6, 0.0, sums[4].3 + ns, sums[4].4 + tagged.collisions);
                // 2: never merged; merged once where its probes pay for it.
                let t = Instant::now();
                let mut lazy = ordered::Runs::with_fanout(order.clone(), usize::MAX);
                for f in waves_fresh.iter().filter(|f| !f.is_empty()) { lazy.add_wave(rows, k, f.clone()); }
                let grow = t.elapsed().as_secs_f64() * 1e3;
                let ns_runs = best_ns(&|| for key in &ks { std::hint::black_box(lazy.count(rows, k, key)); });
                let t = Instant::now();
                let one = lazy.merged_all(rows, k);
                let merge_ms = t.elapsed().as_secs_f64() * 1e3;
                let ns_one = best_ns(&|| for key in &ks { std::hint::black_box(one.count(rows, k, key)); });
                let (over_runs, merged_then) = (w * ns_runs / 1e6, merge_ms + w * ns_one / 1e6);
                let (probe_ms, merge_ms, ns) = if merged_then < over_runs { (w * ns_one / 1e6, merge_ms, ns_one) } else { (over_runs, 0.0, ns_runs) };
                sums[2] = (sums[2].0 + grow, sums[2].1 + probe_ms, sums[2].2 + merge_ms, sums[2].3 + ns, sums[2].4 + usize::from(merge_ms > 0.0));
                // 3: never merged, tagged; merged once where its probes pay for it.
                let t = Instant::now();
                let mut lazy_t = ordered::TaggedRuns::with_fanout(order.clone(), usize::MAX);
                for f in waves_fresh.iter().filter(|f| !f.is_empty()) { lazy_t.add_wave(rows, k, f.clone()); }
                let grow = t.elapsed().as_secs_f64() * 1e3;
                let ns_runs = best_ns(&|| for key in &ks { std::hint::black_box(lazy_t.count(rows, k, key)); });
                let t = Instant::now();
                let one = lazy_t.merged_all(rows, k);
                let merge_ms = t.elapsed().as_secs_f64() * 1e3;
                let merge_ms_t = merge_ms;
                let ns_one = best_ns(&|| for key in &ks { std::hint::black_box(one.count(rows, k, key)); });
                let (over_runs, merged_then) = (w * ns_runs / 1e6, merge_ms + w * ns_one / 1e6);
                let (probe_ms, merge_ms, ns) = if merged_then < over_runs { (w * ns_one / 1e6, merge_ms, ns_one) } else { (over_runs, 0.0, ns_runs) };
                // 5: the same, probed from the tags' interpolated places.
                let merge_once = merge_ms_t;
                let ns_runs = best_ns(&|| for key in &ks { std::hint::black_box(lazy_t.count_interp(rows, k, key)); });
                let ns_one = best_ns(&|| for key in &ks { std::hint::black_box(one.count_interp(rows, k, key)); });
                let (over_runs, merged_then) = (w * ns_runs / 1e6, merge_once + w * ns_one / 1e6);
                let (probe_i, merge_i, ns_i) = if merged_then < over_runs { (w * ns_one / 1e6, merge_once, ns_one) } else { (over_runs, 0.0, ns_runs) };
                sums[5] = (sums[5].0 + grow, sums[5].1 + probe_i, sums[5].2 + merge_i, sums[5].3 + ns_i, sums[5].4 + usize::from(merge_i > 0.0));
                sums[3] = (sums[3].0 + grow, sums[3].1 + probe_ms, sums[3].2 + merge_ms, sums[3].3 + ns, sums[3].4 + usize::from(merge_ms > 0.0));
            }
            let unprobed = probes.iter().filter(|&&p| p == 0).count();
            VARIANTS.with(|v| {
                let mut v = v.borrow_mut();
                for (i, x) in sums.iter().enumerate() {
                    v.0[i].0 += x.0;
                    v.0[i].1 += x.1;
                    v.0[i].2 += x.2;
                    v.0[i].3 += x.3;
                    v.0[i].4 += x.4;
                }
                v.1 += orders.len();
                v.2 += unprobed;
            });
            variants = format!(
                "; orders: eager {:.1}+{:.1} ms, tagged {:.1}+{:.1} ms, lazy {:.1}+{:.1}+{:.1} ms, lazy tagged {:.1}+{:.1}+{:.1} ms (grow + probes [+ merge once]; {unprobed} of {} orders unprobed)",
                sums[0].0, sums[0].1, sums[1].0, sums[1].1, sums[2].0, sums[2].2, sums[2].1, sums[3].0, sums[3].2, sums[3].1, orders.len()
            );
        }
        let new_bytes = set.bytes() + placed.iter().map(ordered::Growing::bytes).sum::<usize>() + runs.iter().map(ordered::Runs::bytes).sum::<usize>();
        GROWN.with(|g| { let mut g = g.borrow_mut(); g.0 += now_ms; g.1 += new_ms; g.2 += offered; g.3 += held_now; g.4 += now_bytes; g.5 += new_bytes; g.6 += t_set * 1e3; g.7 += t_placed * 1e3; g.8 += t_runs * 1e3; g.9 += delta_offers; g.10 += now_delta; g.11 += now_copy; g.12 += new_delta; g.13 += new_copy; g.14 += set.rehashed + placed.iter().map(|p| p.rehashed).sum::<usize>(); g.15 += usize::from(based.is_some()); });
        format!(
            "grown over {} waves, {offered} offers ({dup:.2} duplicates a row): today {now_ms:.1} ms {:.1} B/row ({held_now} held), mixed {new_ms:.1} ms = set {:.1} + {} placed {:.1} + {} orders {:.1} ms, {:.1} B/row ({held_new} held; set grew {}x, {} rows read again, runs {:?}); delta {delta_offers} offers{}: today {now_delta:.2} ms + copy {now_copy:.2}, mixed {new_delta:.2} ms + copy {new_copy:.2}",
            waves.len(),
            now_bytes as f64 / held_now.max(1) as f64,
            t_set * 1e3,
            placed.len(),
            t_placed * 1e3,
            runs.len(),
            t_runs * 1e3,
            new_bytes as f64 / held_new.max(1) as f64,
            set.grew,
            set.rehashed,
            runs.iter().map(|r| r.runs.len()).collect::<Vec<_>>(),
            if based.is_some() { " (a maintained run's)" } else { " (the last wave)" }
        ) + &variants
    }
    /// The spike's growth totals since the last take: today's ms, the mixed ms, offers, rows held, today's bytes, the
    /// mixed bytes, and the mixed ms by part (set, placed, orders).
    /// The orders' totals by variant since the last take (`VARIANTS`).
    pub fn index_spike_variants() -> ([(f64, f64, f64, f64, usize); 6], usize, usize) {
        VARIANTS.with(|f| std::mem::take(&mut *f.borrow_mut()))
    }
    pub fn index_spike_grown() -> Grown {
        GROWN.with(|g| std::mem::replace(&mut *g.borrow_mut(), GROWN_ZERO))
    }
    /// The spike's mixed shape's bytes and probe-weighted ns, summed over the relations measured since the last take.
    pub fn index_spike_mixed() -> (usize, f64) {
        MIXED.with(|m| std::mem::take(&mut *m.borrow_mut()))
    }
    pub fn index_spike(&self, name: &str, shapes: &[Vector<usize>], counts: &[u64]) -> Option<(String, usize, usize, usize, f64, f64, f64)> {
        if self.view.is_some() || self.k == 0 || self.n == 0 {
            return None;
        }
        let flat = self.rows.to_vec(0, self.n, self.k);
        let (k, n, rows) = (self.k, self.n, &flat[..]);
        let t = Instant::now();
        let cover = ordered::cover(shapes, k);
        let orders: Vec<ordered::Ordered> = cover.iter().map(|o| ordered::Ordered::build(rows, k, n, |id| is_dead(&self.dead, id), o.clone(), false)).collect();
        let build_ms = t.elapsed().as_secs_f64() * 1e3;
        let load: f64 = std::env::var("RERAIL_PLACED_LOAD").ok().and_then(|v| v.parse().ok()).unwrap_or(0.75);
        let t = Instant::now();
        let mut placed_sets: Vec<Vector<usize>> = shapes.to_vec();
        placed_sets.push((0..k).collect());
        let placed: Vec<ordered::Placed> = placed_sets.iter().map(|c| ordered::Placed::build(rows, k, n, |id| is_dead(&self.dead, id), c.clone(), load)).collect();
        let hashed_ms = t.elapsed().as_secs_f64() * 1e3;
        let placed_bytes: usize = placed.iter().map(ordered::Placed::bytes).sum();
        // Placed for dedup only, the orders for the probes.
        let dedup_placed = placed.last().map_or(0, ordered::Placed::bytes);
        let bytes: usize = orders.iter().map(ordered::Ordered::bytes).sum();
        let now = self.chains.iter().map(Index::bytes).sum::<usize>();
        let live: Vector<u32> = (0..n as u32).filter(|&id| !is_dead(&self.dead, id)).collect();
        let stride = (live.len() / 4096).max(1);
        let sample: Vector<u32> = live.iter().step_by(stride).copied().collect();
        let mut parts = Vec::new();
        let (mut w_now, mut w_new, mut w_hash) = (0.0f64, 0.0f64, 0.0f64);
        let mut checks = shapes.to_vec();
        checks.push((0..k).collect());
        let mut measured: Vec<(Vector<usize>, bool, f64, f64, u64)> = Vec::new();
        for (si, shape) in checks.iter().enumerate() {
            let dedup = si == shapes.len();
            let Some((oi, len)) = orders.iter().enumerate().find_map(|(i, o)| o.prefix(shape).map(|l| (i, l))) else { continue };
            let o = &orders[oi];
            // The new: the order's range on the key in the order's column order.
            let time = |o: &ordered::Ordered| -> (f64, usize) {
                let (mut ns, mut got) = (f64::MAX, 0usize);
                for _ in 0..3 {
                    let t = Instant::now();
                    got = 0;
                    let mut key = vec![0i64; len];
                    for &id in &sample {
                        let r = self.row(id as usize);
                        for (j, &c) in o.order[..len].iter().enumerate() { key[j] = r[c]; }
                        got += std::hint::black_box(o.range(rows, k, &key)).len();
                    }
                    ns = ns.min(t.elapsed().as_nanos() as f64 / sample.len() as f64);
                }
                (ns, got)
            };
            let (new_ns, got_new) = time(o);
            let pl = &placed[si];
            let (mut hash_ns, mut got_hash) = (f64::MAX, 0usize);
            for _ in 0..3 {
                let t = Instant::now();
                got_hash = 0;
                let mut key = vec![0i64; pl.cols.len()];
                for &id in &sample {
                    let r = self.row(id as usize);
                    for (j, &c) in pl.cols.iter().enumerate() { key[j] = r[c]; }
                    pl.each(rows, k, &key, |x| { std::hint::black_box(x); got_hash += 1 });
                }
                hash_ns = hash_ns.min(t.elapsed().as_nanos() as f64 / sample.len() as f64);
            }
            // Today's: the dedup set for the whole row; else a chain on exactly the key's columns, or the shortest
            // single-column chain, walked and filtered on the key.
            let (mut now_ns, mut got_now) = (f64::MAX, 0usize);
            for _ in 0..3 {
            let t = Instant::now();
            got_now = 0;
            for &id in &sample {
                let r = self.row(id as usize);
                if dedup {
                    got_now += usize::from(find_row(&self.chains, rows, k, &r, |x| is_dead(&self.dead, x)).is_some());
                    continue;
                }
                let exact = self.chains.iter().find(|ix| ix.cols == *shape);
                let pick = exact.map(|ix| ix.find(rows, k, &shape.iter().map(|&c| r[c]).collect::<Vec<_>>(), None)).or_else(|| {
                    shape.iter().filter_map(|&c| self.chains.iter().find(|ix| ix.cols == [c])).map(|ix| ix.find(rows, k, &[r[ix.cols[0]]], None)).min_by_key(runs::Found::len)
                });
                let Some(found) = pick else { continue };
                for at in found.ids() {
                    let x = self.row(at as usize);
                    if !is_dead(&self.dead, at) && shape.iter().all(|&c| x[c] == r[c]) { got_now += 1; }
                }
            }
            now_ns = now_ns.min(t.elapsed().as_nanos() as f64 / sample.len() as f64);
            }
            measured.push((shape.clone(), dedup, new_ns, hash_ns, counts.get(si).copied().unwrap_or(0)));
            let same = got_now == got_new && got_now == got_hash;
            let w = counts.get(si).copied().unwrap_or(0) as f64;
            (w_now, w_new, w_hash) = (w_now + w * now_ns, w_new + w * new_ns, w_hash + w * hash_ns);
            parts.push(format!("{}{shape:?}: {now_ns:.0} ns now, {new_ns:.0} fenced, {hash_ns:.0} placed{}", if dedup { "dedup " } else { "" }, if same { String::new() } else { format!(" (COUNTS DIFFER: {got_now} vs {got_new} vs {got_hash})") }));
        }
        // The mixed shape: the whole row placed (dedup); each probed set probed at least once a live row a step
        // whose placed index is faster than its order placed too; the rest covered by orders.
        let live_n = live.len().max(1);
        let mut mixed_bytes = dedup_placed;
        let mut mixed_ns = 0.0f64;
        let mut rest: Vec<Vector<usize>> = Vec::new();
        for (shape, dedup, fenced, placed_ns, count) in &measured {
            if *dedup {
                continue;
            }
            let hot = *count as usize >= live_n && placed_ns < fenced;
            if hot {
                mixed_bytes += placed.iter().find(|p| p.cols == *shape).map_or(0, ordered::Placed::bytes);
                mixed_ns += *count as f64 * placed_ns;
            } else {
                rest.push(shape.clone());
                mixed_ns += *count as f64 * fenced;
            }
        }
        if !rest.is_empty() {
            let mut chains = ordered::cover(&rest, k);
            // The whole row is placed already: an order for it alone is not needed.
            chains.retain(|o| rest.iter().any(|s| o[..s.len()].iter().all(|c| s.contains(c))));
            mixed_bytes += chains.len() * live_n * 4 + chains.len() * (live_n / ordered::FENCE + 1) * 8;
        }
        MIXED.with(|m| { let mut m = m.borrow_mut(); m.0 += mixed_bytes; m.1 += mixed_ns; });
        if std::env::var_os("RERAIL_INDEX_GROW").is_some() {
            let hot: Vec<Vector<usize>> = measured.iter().filter(|(_, d, f, p, c)| !*d && *c as usize >= live_n && p < f).map(|m| m.0.clone()).collect();
            let mut chains = ordered::cover(&rest, k);
            chains.retain(|o| rest.iter().any(|s| o[..s.len()].iter().all(|c| s.contains(c))));
            let rest_counts: Vector<u64> = rest.iter().map(|r| measured.iter().find(|m| !m.1 && m.0 == *r).map_or(0, |m| m.4)).collect();
            parts.push(self.grow_spike(name, &hot, chains, &rest, &rest_counts));
        }
        parts.push(format!("mixed {:.1} B/row", mixed_bytes as f64 / live_n as f64));
        Some((
            format!(
                "  SPIKE {name}: {} rows, k {k}; {} orders {:?}, {:.2} MB ({:.1} B/row) vs sets and chains {:.2} MB ({:.1} B/row); built in {build_ms:.1} ms fenced, {hashed_ms:.1} ms placed; placed on every set {:.1} B/row, on the whole row {:.1} B/row; {}",
                live.len(),
                orders.len(),
                orders.iter().map(|o| o.order.clone()).collect::<Vec<_>>(),
                bytes as f64 / 1e6,
                bytes as f64 / live.len().max(1) as f64,
                now as f64 / 1e6,
                now as f64 / live.len().max(1) as f64,
                placed_bytes as f64 / live.len().max(1) as f64,
                dedup_placed as f64 / live.len().max(1) as f64,
                parts.join("; ")
            ),
            bytes,
            placed_bytes,
            dedup_placed,
            w_now,
            w_new,
            w_hash,
        ))
    }
    /// For the index-cost spike (`RERAIL_INDEX_REPORT`): its columns, its dedup set's bytes, and each kept chain
    /// index's columns, keys and bytes; then the lazily built key indexes' columns and bytes.
    pub fn index_detail(&self) -> (usize, usize, Vec<(Vector<usize>, usize, usize)>, Vec<(Vector<usize>, usize)>) {
        let set = self.sketches.iter().map(Sketch::bytes).sum::<usize>() + self.dead.capacity() * 8;
        let chains = self.chains.iter().map(|ix| (ix.cols.clone(), ix.runs(), ix.bytes())).collect();
        let csr = self.idx.lock().map(|m| m.values().map(|c| (c.cols.clone(), c.order.get().map_or(0, Index::bytes))).collect()).unwrap_or_default();
        (self.k, set, chains, csr)
    }
    pub fn held_bytes(&self) -> (usize, usize, usize) {
        let values = self.rows.capacity_bytes();
        let levels = self.level.capacity() * 4;
        // A hash table's entry and its control byte.
        let set = self.sketches.iter().map(Sketch::bytes).sum::<usize>() + self.dead.capacity() * 8;
        let chains: usize = self.chains.iter().map(Index::bytes).sum();
        (values, levels, set + chains)
    }
    pub fn rows(&self) -> usize {
        self.len() - self.ndead
    }
    /// Whether it has no live row (`rows() == 0`), asked of a view without counting its rows (`Source::holds_none`).
    pub fn holds_none(&self) -> bool {
        match &self.view {
            Some(v) if self.ndead == 0 => v.holds_none(),
            _ => self.rows() == 0,
        }
    }
    /// Whether none of its rows are in its table: a reader of it sees them all only in the engine.
    pub fn none_stored(&self) -> bool {
        self.stored == 0
    }
}


/// The index-cost spike's growth totals (`InRel::grow_spike`): today's ms, the mixed ms, offers, rows held, today's
/// bytes, the mixed bytes, the mixed ms by part (set, placed, orders); the delta path's offers, today's ms and copy
/// ms, the mixed ms and copy ms; rows read again by doublings; relations with a maintained run's delta.
pub type Grown = (f64, f64, usize, usize, usize, usize, f64, f64, f64, usize, f64, f64, f64, f64, usize, usize);
const GROWN_ZERO: Grown = (0.0, 0.0, 0, 0, 0, 0, 0.0, 0.0, 0.0, 0, 0.0, 0.0, 0.0, 0.0, 0, 0);

thread_local! {
    /// The index-cost spike's mixed shape totals (`InRel::index_spike`).
    static MIXED: std::cell::RefCell<(usize, f64)> = const { std::cell::RefCell::new((0, 0.0)) };
    /// Its growth totals (`InRel::grow_spike`).
    static GROWN: std::cell::RefCell<Grown> = const { std::cell::RefCell::new(GROWN_ZERO) };
    /// The orders grown four ways (`InRel::grow_spike`: eager, tagged, lazy, lazy tagged): grow ms, probe-weighted
    /// ms, merge-once ms, probe ns summed over orders, and rows read by merges (eager, tagged) or orders merged once
    /// (lazy); then orders, and orders no probe read.
    static VARIANTS: std::cell::RefCell<([(f64, f64, f64, f64, usize); 6], usize, usize)> = const { std::cell::RefCell::new(([(0.0, 0.0, 0.0, 0.0, 0); 6], 0, 0)) };
}

/// Tests: this thread's count steps build their tables at their first probe.
#[cfg(any(test, feature = "test-hooks"))]
pub fn count_tables_at_once(on: bool) {
    table::AT_ONCE.with(|c| c.set(on));
}

/// The count tables built so far in this process: histograms, counts per row, and the rows they read.
pub fn tables_built() -> (u64, u64, u64) {
    let b = table::built();
    (b.histograms, b.per_row, b.rows)
}

/// The relations of components run with `nowrite`, by table, until they are materialized.
const SEED: usize = usize::MAX;

/// A native relation's rows, in place (for a caller that keeps an output in the engine): a source of columns
/// `c0`, `c1`, ….
pub fn derived(conn: impl Scoped, table: &str) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    let conn = conn.db();
    let rel = on(conn).derived.lock().get(table).cloned()?;
    Some(Derived::source(rel, None))
}
/// A derived relation's ranges of rows known in an order, each `(lo, hi, cols)` in row order, the order carried to
/// the first `width` columns (`arrives::carried`; a range with none left is not given): what a reader taking those
/// columns of its rows in row order gives with them (AD-008).
pub fn derived_runs(conn: impl Scoped, table: &str, width: usize) -> Vec<(u32, u32, Vec<usize>)> {
    let conn = conn.db();
    let Some(rel) = on(conn).derived.lock().get(table).cloned() else { return Vec::new() };
    rel.runs().into_iter().filter_map(|(a, b, c)| {
        let cols = crate::code_rule_dsl::logic::plan::arrives::carried(&c, |x| (x < width).then_some(x));
        (!cols.is_empty()).then_some((a, b, cols))
    }).collect()
}
/// A derived relation's source's ranges of rows known in an order (`InRel::runs`; none for another source or a
/// view): a reader taking its rows where they lie (an export's segment) keeps them with it (AD-008).
pub fn held_runs(src: &dyn crate::code_rule_dsl::facts::vtab::Source) -> Vec<(u32, u32, Vec<usize>)> {
    src.as_any().and_then(|a| a.downcast_ref::<Derived>()).filter(|d| d.0.view.is_none()).map_or_else(Vec::new, |d| d.0.runs())
}
/// A derived relation's rows where they lie (a `Derived` source, not a view): its rows, how many, its dead bits
/// (empty when none) and its columns' types. For a reader that keeps them rather than copying them (an export).
pub fn held_rows(src: &dyn crate::code_rule_dsl::facts::vtab::Source) -> Option<(&Rows, usize, &[u64], &[u8])> {
    let d = src.as_any()?.downcast_ref::<Derived>()?;
    let r = &d.0;
    r.view.is_none().then(|| (&r.rows, r.n, if r.ndead > 0 { &r.dead[..] } else { &[][..] }, &r.types[..]))
}
/// A held relation's source (`Derived`, not a view, as wide as `width`): its relation, for readers that walk its rows
/// where they lie, part by part, not a value at a time through the source.
fn held_rel(src: &dyn crate::code_rule_dsl::facts::vtab::Source, width: usize) -> Option<&InRel> {
    let d = src.as_any()?.downcast_ref::<Derived>()?;
    (d.0.view.is_none() && d.0.k == width).then_some(&*d.0)
}
/// `src`'s rows in its order, row-major, a batch of at most `LIVE_BATCH` rows at a time, read where they lie: `None`
/// unless it is a held relation's source of `width` columns.
pub fn each_held_batch(src: &dyn crate::code_rule_dsl::facts::vtab::Source, width: usize, f: impl FnMut(&[i64])) -> Option<()> {
    let rel = held_rel(src, width)?;
    rel.each_live_batch(0, rel.n, f)
}
/// A native relation's rows as a source; `live`, a relation with dead rows' live row ids (dense, as a source's are);
/// `orders`, each column's rows (the source's) sorted by value, built on first probe: SQL that reads a kept relation
/// (a session's, or one a new process read back, t32 4.1) probes it as it probes any held source, not by a scan.
struct Derived(Arc<InRel>, Option<Vec<String>>, Option<Vector<u32>>, Vec<std::sync::OnceLock<Vector<u32>>>);
impl Derived {
    fn source(rel: Arc<InRel>, names: Option<Vec<String>>) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
        let live = (rel.ndead > 0).then(|| (0..rel.len() as u32).filter(|&id| !is_dead(&rel.dead, id)).collect());
        let orders = (0..rel.k).map(|_| std::sync::OnceLock::new()).collect();
        Arc::new(Derived(rel, names, live, orders))
    }
    /// Column `c`'s rows, sorted by value.
    fn order(&self, c: usize) -> &[u32] {
        use crate::code_rule_dsl::facts::vtab::Source as _;
        self.3[c].get_or_init(|| {
            let mut rows: Vector<u32> = (0..self.len() as u32).collect();
            rows.sort_by_key(|&r| self.value(r as usize, c));
            rows
        })
    }
    /// The held index's answer (row ids of the whole relation) as this source's rows: with dead rows, a row is its
    /// position among the live ones (`len`, `value`), and a dead row is no answer.
    fn live_rows(&self, ids: Vector<usize>) -> Vector<usize> {
        match &self.2 {
            None => ids,
            Some(live) => ids.into_iter().filter_map(|id| live.binary_search(&(id as u32)).ok()).collect(),
        }
    }
    /// The rows whose column `c` is `v`, as a slice of its order.
    fn rows_of(&self, c: usize, v: i64) -> &[u32] {
        use crate::code_rule_dsl::facts::vtab::Source as _;
        let order = self.order(c);
        let lo = order.partition_point(|&r| self.value(r as usize, c) < v);
        let hi = order.partition_point(|&r| self.value(r as usize, c) <= v);
        &order[lo..hi.max(lo)]
    }
}
impl crate::code_rule_dsl::facts::vtab::Source for Derived {
    fn as_any(&self) -> Option<&dyn std::any::Any> { Some(self) }
    /// Its relation's runs (`InRel::laid`), each cut to its live rows where some are dead (a dead row is no row of it).
    fn laid(&self) -> rerail_blocks::order::Laid {
        let all = self.0.laid();
        let Some(live) = &self.2 else { return all };
        let mut out = rerail_blocks::order::Laid::no_rows();
        for (a, b, o) in all.runs() {
            let (lo, hi) = (live.partition_point(|&x| x < a), live.partition_point(|&x| x < b));
            out.push((hi - lo) as u32, o.clone());
        }
        out
    }
    // Its relation's rows where they lie (decision 0353 step 6: nothing is uploaded): in their block, or a whole view's
    // source's, which the device reads in place as the relation's own readers do. None for some of its rows (`live`).
    fn in_block(&self) -> Option<crate::code_rule_dsl::facts::rows::InBlock> {
        match &self.0.view {
            _ if self.2.is_some() => None,
            Some(v) if self.0.ndead == 0 && v.whole() && v.eqs.is_empty() && v.identity() => v.src.in_block(),
            Some(_) => None,
            None => self.0.in_block(),
        }
    }
    fn in_block_whole(&self) -> Option<crate::code_rule_dsl::facts::rows::InBlock> {
        match &self.0.view {
            Some(v) if self.2.is_none() && self.0.ndead == 0 && v.whole() && v.eqs.is_empty() && v.identity() => v.src.in_block_whole(),
            _ => self.in_block(),
        }
    }
    fn whole_in_block(&self) -> bool {
        match &self.0.view {
            Some(v) if self.2.is_none() && self.0.ndead == 0 && v.whole() && v.eqs.is_empty() && v.identity() => v.src.whole_in_block(),
            _ => self.in_block().is_some(),
        }
    }
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn device_view(&self) -> Option<crate::code_rule_dsl::facts::vtab::DeviceView> {
        match &self.0.view {
            Some(v) if self.2.is_none() && self.0.ndead == 0 && v.whole() && v.eqs.is_empty() && v.identity() => v.src.device_view(),
            _ => None,
        }
    }
    fn host_view(&self) -> Option<crate::code_rule_dsl::facts::vtab::HostView> {
        match &self.0.view {
            Some(v) if self.2.is_none() && self.0.ndead == 0 && v.whole() && v.eqs.is_empty() && v.identity() => v.src.host_view(),
            _ => None,
        }
    }
    fn columns(&self) -> Vec<String> { self.1.clone().unwrap_or_else(|| (0..self.0.k).map(|i| format!("c{i}")).collect()) }
    fn len(&self) -> usize { self.2.as_ref().map_or_else(|| self.0.len(), |v| v.len()) }
    fn estimated_matches(&self, c: usize, batch: bool) -> usize {
        // A view of every row of a source (an input, a changed input's version, a kept relation read in place) is
        // estimated as its source estimates it (a batch's relation by its kept statistics, none made), unless its
        // statistics are at hand: every column of every row is not read for one column's estimate.
        if self.2.is_none()
            && self.0.measured.get().is_none()
            && let Some(v) = self.0.view.as_ref().filter(|v| v.ids.is_none() && v.eqs.is_empty())
            && let Some(&sc) = v.cols.get(c)
        {
            return v.src.estimated_matches(sc, batch);
        }
        let ndv = self.statistics().and_then(|s| s.get(c).map(|x| x.2)).unwrap_or(1).max(1) as usize;
        let one = self.len().div_ceil(ndv);
        if batch { one * 8 } else { one }
    }
    fn indexed(&self, c: usize) -> bool { c < self.0.k }
    // A relation an index holds answers from the index (`hold_source`), not from orders sorted over its rows.
    fn composite(&self) -> bool { self.0.held_source().is_some_and(|s| s.composite()) }
    fn lookup_all(&self, equal: &[(usize, i64)]) -> Option<rerail_blocks::vector::Vector<usize>> { self.0.held_source()?.lookup_all(equal).map(|ids| self.live_rows(ids)) }
    fn sorts_rows(&self, c: usize) -> bool { self.0.held_source().is_none() && c < self.0.k }
    fn lookup(&self, c: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        if c >= self.0.k {
            return None;
        }
        if let Some(src) = self.0.held_source() {
            return src.lookup(c, values).map(|ids| self.live_rows(ids));
        }
        let mut out: rerail_blocks::vector::Vector<usize> = values.iter().flat_map(|&v| self.rows_of(c, v).iter().map(|&r| r as usize)).collect();
        out.sort_unstable();
        Some(out)
    }
    fn sorted_rows(&self, c: usize, v: i64) -> Option<&[u32]> { (c < self.0.k && self.0.held_source().is_none()).then(|| self.rows_of(c, v)) }
    fn value(&self, row: usize, column: usize) -> i64 { self.0.at(self.2.as_ref().map_or(row, |l| l[row] as usize)).at(column) }
    fn value_counts(&self, wanted: &[(usize, i64)]) -> Option<Vector<i64>> {
        // The held index counts dead rows too: with dead rows, the live ones are counted here.
        if self.2.is_none() && let Some(src) = self.0.held_source() { return src.value_counts(wanted); }
        let mut counted = self.0.counted.lock().unwrap();
        for &(c, _) in wanted {
            if c < self.0.k && !counted.iter().any(|(x, _)| *x == c) {
                // The rows ordered by their value, read where it lies, then each value's rows: the counts written once
                // in a block (decision 0478 step 6). No value is copied.
                let mut ids: Vector<u32> = (0..self.len() as u32).collect();
                ids.sort_unstable_by_key(|&r| self.value(r as usize, c));
                let home = self.0.rows.home();
                let mut counts = crate::code_rule_dsl::facts::rows::vector_in(home.as_ref(), 0);
                let mut at = 0;
                while at < ids.len() {
                    let v = self.value(ids[at] as usize, c);
                    let end = at + ids[at..].partition_point(|&r| self.value(r as usize, c) == v);
                    counts.push([v, (end - at) as i64]);
                    at = end;
                }
                counted.push((c, counts));
            }
        }
        let count = |c: usize, v: i64| {
            let m = &counted.iter().find(|(x, _)| *x == c)?.1;
            m.binary_search_by_key(&v, |e| e[0]).ok().map(|i| m[i][1])
        };
        Some(wanted.iter().map(|&(c, v)| count(c, v).unwrap_or(0)).collect())
    }
    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        if let Some(src) = self.0.held_source() && let Some(s) = src.statistics() {
            return Some(self.columns().into_iter().zip(s).map(|(n, (_, a, b, c, d))| (n, a, b, c, d)).collect());
        }
        // Kept by the engine as its rows came (`InRel::kept_stats`), or given when it was bound (`give_measured`):
        // read, not measured.
        if self.0.measured.get().is_none()
            && let Some(stats) = self.0.kept_stats(self.columns())
        {
            self.0.give_measured(&stats.statistics(&|_| true));
        }
        let m = self.0.measured.get_or_init(|| {
            let m: Vector<[i64; 4]> = self.0.posted().unwrap_or_else(|| {
                crate::code_rule_dsl::logic::profile::decision("a held relation's statistics measured by reading its rows", || {
                    format!("{} ({} rows)", self.0.name.get().map_or("?", String::as_str), self.len())
                });
                crate::code_rule_dsl::facts::vtab::syntax::measured(self).into_iter().map(|(_, a, b, c, d)| [a, b, c, d]).collect()
            });
            // Written once in a block (decision 0478 step 6).
            crate::code_rule_dsl::facts::rows::collect_in(self.0.rows.home().as_ref(), m)
        });
        Some(self.columns().into_iter().zip(m).map(|(n, s)| (n, s[0], s[1], s[2], s[3])).collect())
    }
}

/// `set_fixpoint_materialize(table)`: inserts a native relation's rows (those not already in its table) into the
/// table, for SQL that reads it. Returns the rows written.
pub fn materialize(conn: &Connection, table: &str) -> Result<i64> {
    let Some(rel) = on(conn).derived.lock().get(table).cloned() else { return Err(err(format!("no native relation {table}"))) };
    if rel.k > DERIVED_COLUMNS {
        return Err(err(format!("{table}: more than {DERIVED_COLUMNS} columns")));
    }
    // One statement: the rows come from `set_derived` (a scan of the native relation), not one INSERT each.
    let cols: Vec<String> = (0..rel.k).map(|i| format!("c{i}")).collect();
    // OR IGNORE: a relation started from a kept one (`base … seeded`) holds rows its table has too.
    conn.execute(&format!("INSERT OR IGNORE INTO {} SELECT {} FROM set_derived WHERE rel = ?1", crate::code_rule_dsl::logic::sql::table(table), cols.join(", ")), [table])?;
    Ok((rel.len() - rel.stored) as i64)
}

/// Columns `set_derived` serves (a wider relation is refused).
const DERIVED_COLUMNS: usize = 16;

// ---- set_derived(rel): a native relation's rows not yet in its table, for one INSERT … SELECT ----------------------

#[repr(C)]
pub struct DerivedTab { base: ffi::sqlite3_vtab, on: Arc<OnConn> }
unsafe impl<'vtab> VTab<'vtab> for DerivedTab {
    type Aux = ();
    type Cursor = DerivedCursor;
    fn connect(db: &mut VTabConnection, _: Option<&()>, _: &[u8], _: &[u8], _: &[u8], _: &[&[u8]]) -> Result<(Cow<'static, CStr>, Self)> {
        // SAFETY: the connecting connection's own handle, not closed by the borrowed `Connection` made of it.
        let on = on(&unsafe { Connection::from_handle(db.handle()) }?);
        let cols: Vec<String> = (0..DERIVED_COLUMNS).map(|i| format!("c{i}")).collect();
        let schema = CString::new(format!("CREATE TABLE x({}, rel HIDDEN)", cols.join(", "))).map_err(|e| Error::ModuleError(e.to_string()))?;
        Ok((Cow::Owned(schema), DerivedTab { base: ffi::sqlite3_vtab::default(), on }))
    }
    fn best_index(&self, info: &mut IndexInfo) -> Result<bool> {
        let rel = info.constraints().position(|c| c.is_usable() && c.operator() == IndexConstraintOp::SQLITE_INDEX_CONSTRAINT_EQ && c.column() == DERIVED_COLUMNS as c_int);
        let Some(i) = rel else { return Err(Error::ModuleError("set_derived needs rel = <table>".into())) };
        let mut u = info.constraint_usage(i);
        u.set_argv_index(1);
        u.set_omit(true);
        info.set_estimated_cost(1.0);
        Ok(true)
    }
    fn open(&mut self) -> Result<DerivedCursor> {
        Ok(DerivedCursor { base: ffi::sqlite3_vtab_cursor::default(), on: Arc::clone(&self.on), rel: None, id: 0 })
    }
}

#[repr(C)]
pub struct DerivedCursor { base: ffi::sqlite3_vtab_cursor, on: Arc<OnConn>, rel: Option<Arc<InRel>>, id: usize }
unsafe impl VTabCursor for DerivedCursor {
    fn filter(&mut self, _: c_int, _: Option<&str>, args: &Filters<'_>) -> Result<()> {
        let table: String = args.get(0)?;
        let rel = self.on.derived.lock().get(table.as_str()).cloned().ok_or_else(|| Error::ModuleError(format!("no native relation {table}")))?;
        self.id = rel.stored;
        while self.id < rel.len() && is_dead(&rel.dead, self.id as u32) { self.id += 1; }
        self.rel = Some(rel);
        Ok(())
    }
    fn next(&mut self) -> Result<()> {
        self.id += 1;
        if let Some(rel) = &self.rel { while self.id < rel.len() && is_dead(&rel.dead, self.id as u32) { self.id += 1; } }
        Ok(())
    }
    fn eof(&self) -> bool { self.rel.as_ref().is_none_or(|r| self.id >= r.len()) }
    fn column(&self, ctx: &mut VContext, i: c_int) -> Result<()> {
        let rel = self.rel.as_ref().expect("a filtered cursor");
        match rel.values(self.id).get(i as usize) { Some(v) => ctx.set_result(v), None => ctx.set_result(rusqlite::types::Null) }
    }
    fn rowid(&self) -> Result<i64> { Ok(self.id as i64) }
}
/// A relation's statistics in the planner's form (`statkeep::RelStats`, paired: kept by rows that are not whole
/// documents), counted as its rows are indexed and as they die, so a kept relation carries them to the next run and
/// is not counted again from its rows there (decision 0096 step 4). Columns named `c0`, `c1`, … until read.
#[derive(Clone)]
pub struct KeptStats(crate::code_rule_dsl::logic::plan::statkeep::RelStats);
/// A relation as `InRel::mark` saw it: enough to find its change later (`delta_since_mark`). A view's mark holds its
/// source's allocation (`src`, weakly: none of its rows), so a view made later at the same address is not taken for it.
/// `uid`: the relation's own (`level::Uid`, one a relation in the process), so the same relation is told from one
/// made later at its address without a copy of its dead bits (an `InRel` never changes its rows or marks: decision
/// 0678 step 7).
#[derive(Clone, Debug)]
pub struct RelMark { at: usize, n: usize, k: usize, uid: u64, src: Option<std::sync::Weak<dyn crate::code_rule_dsl::facts::vtab::Source>> }

impl KeptStats {
    fn of(k: usize) -> KeptStats {
        KeptStats(crate::code_rule_dsl::logic::plan::statkeep::RelStats::paired((0..k).map(|c| format!("c{c}")).collect()))
    }
}
impl InRel {
    /// Its statistics as kept while its rows came (`Rel::stats`), its columns named `names`: `None` for one not
    /// derived by the native engine, or whose rows were not all counted.
    /// Its statistics as measured of its rows before (a kept relation's, by an earlier run: decision 0120 §3), each
    /// column's rows, distinct values, sum of squared postings and that sum by document: what its source answers
    /// (`Derived::statistics`) without reading its rows. Ignored once it has some, or if they are of another width.
    pub fn give_measured(&self, measured: &[(String, i64, i64, i64, i64)]) {
        if measured.len() == self.k && self.measured.get().is_none() {
            let _ = self.measured.set(crate::code_rule_dsl::facts::rows::collect_in(self.rows.home().as_ref(), measured.iter().map(|&(_, a, b, c, d)| [a, b, c, d])));
        }
    }
    pub fn kept_stats(&self, names: Vec<String>) -> Option<crate::code_rule_dsl::logic::plan::statkeep::RelStats> {
        let s = self.stats.as_ref()?;
        (s.0.rows() == (self.n - self.ndead) as i64 && names.len() == self.k).then(|| s.0.renamed(names))
    }
    /// A component's relation at its fixpoint, its rows and indexes moved.
    pub fn moved(rel: Rel) -> InRel {
        // The keys checked over every row it wrote (`KeyCheck::upto`), noted with its rows where they lie: a reader's
        // probe by one is a lookup, measured by nothing (`Csr::at_most_one`).
        let held: Vec<Vec<u16>> = rel.keyed.iter().filter(|c| c.upto == rel.n || c.upto == usize::MAX).filter_map(|c| c.cols.iter().map(|&x| u16::try_from(x).ok()).collect()).collect();
        let out = Self::moved_rows(rel);
        if !held.is_empty() && let Some(ib) = out.rows.in_one_block() {
            for cols in &held {
                ib.note_key_held(cols, out.n as u32);
            }
        }
        out
    }
    fn moved_rows(mut rel: Rel) -> InRel {
        {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "close: its orders finished (index_rest)".into());
            rel.index_rest();
        }
        // A maintained relation's kills lie ascending as `kill_row` placed them, each once.
        if let Some(o) = &mut rel.from {
            debug_assert!(o.killed().windows(2).all(|w| w[0] < w[1]), "{}: its kills ascending, each once", rel.table);
        }
        // Declared sorted (decision 0456 K7): laid out sorted on column 0, or on the column its rows came in order on,
        // unless its rows are numbered as the kept relation it started from numbers them (its versions are read by
        // id, decision 0364).
        if rel.ordered && rel.from.is_none() && rel.lat.is_none() && rel.k > 0 {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "close: its rows laid out on one column (sorted_on_one)".into());
            return InRel::sorted_on_one(rel);
        }
        let _s = crate::code_rule_dsl::logic::profile::span(|| "close: its rows frozen, its orders into its block".into());
        let rows = rel.data.freeze(rel.n);
        let chains = in_block_orders(rel.idx, &rows, rel.k, rel.n);
        // Its known-sorted ranges in its block too (decision 0478 step 5c).
        let mut sorted = rel.sorted;
        // Every row is in a range its writer noted (AD-015): a row in none is a writer that recorded no order. (A
        // relation of no columns has no order to state.)
        if rel.k > 0 && let Err((a, b)) = sorted.laid(rel.n as u32) {
            panic!("{}: its rows {a}..{b} of {} were written in no order recorded", rel.table, rel.n);
        }
        if let Some(p) = rows.parts().last() {
            run_counts().sorted_kept[usize::from(!sorted.move_into_block(p))].fetch_add(1, AtomicOrdering::Relaxed);
        }
        let dead = in_block_dead(rel.dead, &rows);
        InRel { vers: Default::default(), viewed: false, keyed: None, k: rel.k, n: rel.n, rows, view: None, base: false, types: rel.types, stored: rel.stored, idx: Mutex::new(HashMap::default()), chains, sorted,
                sketches: rel.sketches, serves: rel.serves, dead, ndead: rel.ndead, summaries: rel.summaries, measured: Default::default(), ranges: std::sync::OnceLock::from(rel.ranges), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: std::sync::OnceLock::from(rel.table), from: rel.from, uid: Default::default(), level: rel.level, stats: rel.stats }
    }
    /// `rel`'s live rows sorted on one column, stably (decision 0678 step 8; as the keep sorts a kept relation):
    /// column 0, unless they lie in order on it or on another column already (a join's output, in its probe side's
    /// order), which is then kept (the user, 2026-11-25). So the keep sorts nothing, and its readers probe that column
    /// as a range of rows in place (`runs::Sorted` over every row, on it). Its levels follow their rows; its orders
    /// are made again as probed.
    fn sorted_on_one(rel: Rel) -> InRel {
        let k = rel.k;
        let mut ids: Vector<u32> = (0..rel.n as u32).filter(|&id| !is_dead(&rel.dead, id)).collect();
        let sorted = |c: usize| ids.windows(2).all(|w| rel.data.value(w[0], k, c) <= rel.data.value(w[1], k, c));
        let on = (0..k).find(|&c| sorted(c));
        if on.is_none() {
            runs::note_ordered(ids.len() as u64);
            ids.sort_by_key(|&id| rel.data.value(id, k, 0));
        }
        let on = on.unwrap_or(0);
        let n = ids.len();
        let mut flat = rerail_blocks::vector::Vector::with_capacity(n * k);
        for &id in &ids {
            flat.extend((0..k).map(|c| rel.data.value(id, k, c)));
        }
        let level = if rel.level.len() == rel.n { ids.iter().map(|&id| rel.level[id as usize]).collect() } else { Vec::new() };
        let mut sorted = runs::Sorted::no_rows();
        let lead: Vector<usize> = [on].into_iter().collect();
        sorted.note(&flat[..], k, &lead, 0, n as u32);
        let rows = Rows::frozen(k, flat, n);
        // Its known-sorted ranges and its levels in its block too (decision 0478 steps 5c, R5).
        if let Some(p) = rows.parts().last() {
            run_counts().sorted_kept[usize::from(!sorted.move_into_block(p))].fetch_add(1, AtomicOrdering::Relaxed);
        }
        let level = crate::code_rule_dsl::facts::rows::collect_in(rows.home().as_ref(), level);
        InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows, view: None, base: false, types: rel.types, stored: rel.stored, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted,
                sketches: rel.sketches, serves: rel.serves, dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: rel.summaries, measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: std::sync::OnceLock::from(rel.table), from: None, uid: Default::default(), level, stats: rel.stats }
    }
    /// What `delta_since_mark` needs of this relation later, without holding it: its address, rows and dead rows.
    /// The rows whose columns `cols` hold `key`, each given to `f` (a row: its value of a column), read as a join
    /// step reads this relation (`run_join`'s candidates of `Src::In`): through its own index for `cols`, made once
    /// and kept with the joins' (`index`). A probe neither scans nor sorts the relation; every key column is checked.
    /// The per-key sampling of decision 0232 probes with it.
    pub fn probe_each(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&dyn Fn(usize) -> i64)) {
        self.probe_each_in(&self.index(cols), cols, key, f);
    }
    /// `probe_each` through the read `ix` (a form of the read of `cols`).
    fn probe_each_in(&self, ix: &Csr, cols: &[usize], key: &[i64], f: &mut dyn FnMut(&dyn Fn(usize) -> i64)) {
        // The index is kept by its set of columns: the key in the index's own column order.
        let mut buf = [0i64; MAX_KEY];
        for (j, c) in ix.cols.iter().enumerate() { buf[j] = key[cols.iter().position(|x| x == c).expect("a key column")]; }
        let (cols, key) = (&ix.cols[..], &buf[..ix.cols.len()]);
        let mut give = |row: RowRef<'_>| if cols.iter().zip(key).all(|(&c, &v)| row.at(c) == v) { f(&|c| row.at(c)) };
        if cols.is_empty() {
            for id in 0..self.len() { if !is_dead(&self.dead, id as u32) { give(self.at(id).read()) } }
        } else if !ix.value_bits.is_empty() {
            // The bitmap form: the rows holding each bitmapped column's value, the key's other columns checked.
            let keyed: Vec<(&bitmaps::ValueBitmaps, i64)> = ix.value_bits.iter().map(|(at, b)| (&**b, key[*at])).collect();
            bitmaps::holding(&keyed).any(|id| { if !is_dead(&self.dead, id) { give(self.at(id as usize).read()) } false });
        } else if let Some(ids) = ix.by_value(self, key[0], &mut 0) {
            // A one-column key's rows by its value-keyed index, the order built ahead for it (`access::build_orders`),
            // as the walker's probe reads them (`cands::candidates`).
            for &id in ids { if !is_dead(&self.dead, id) { give(self.at(id as usize).read()) } }
        } else if let Some(index) = ix.runs(self) {
            let m = index.served(|c| ix.cols.contains(c));
            let mut buf = [0i64; MAX_KEY];
            let at = |c: usize| key[ix.cols.iter().position(|&x| x == c).expect("a key column")];
            let mut hints = [0u32; runs::HINTS];
            Cands::Runs(index.find_at(&self.rows, self.k, permuted(&index.key_cols()[..m], at, &mut buf), None, &mut hints))
                .any(|id| { if !is_dead(&self.dead, id) { give(self.at(id as usize).read()) } false });
        } else if ix.keyed {
            for id in self.keyed_rows(key[ix.lead]) { if !is_dead(&self.dead, id) { give(self.at(id as usize).read()) } }
        } else if ix.composite && let Some(v) = &self.view {
            let eq: Vec<(usize, i64)> = ix.cols.iter().zip(key).map(|(&c, &k)| (v.cols[c], k)).collect();
            for r in v.src.lookup_all(&eq).unwrap_or_default() { give(RowRef::Source(v, r).read()) }
        } else if ix.sorted && let Some(v) = &self.view {
            let (c, k) = (v.cols[ix.cols[ix.lead]], key[ix.lead]);
            match v.src.sorted_range(c, k) {
                Some(range) => for r in range { give(RowRef::Source(v, r as usize).read()) },
                None => for &r in v.src.sorted_rows(c, k).unwrap_or(&[]) { give(RowRef::Source(v, r as usize).read()) },
            }
        } else if ix.source && let Some(v) = &self.view {
            v.each_keyed(&ix.cols, key, ix.lead, &mut |r| give(RowRef::Source(v, r as usize).read()));
        } else {
            let exact = ix.exact();
            for &id in ix.get(self, key) {
                if !is_dead(&self.dead, id) && (exact || ix.cols.iter().zip(key).all(|(&c, &v)| self.at(id as usize).at(c) == v)) { give(self.at(id as usize).read()) }
            }
        }
    }

    /// The ids of a relation of its own rows (no view) whose `cols` may equal `key`, dead or not, from the index
    /// `probe_each` reads: given to `f` until it returns false; false when it did. A reader checks each id's key and
    /// its liveness in the state it reads (`InState`). `None` for a view.
    pub fn probe_ids(&self, cols: &[usize], key: &[i64], f: &mut dyn FnMut(u32) -> bool) -> Option<bool> {
        if self.view.is_some() {
            return None;
        }
        let ix = self.index(cols);
        let mut buf = [0i64; MAX_KEY];
        for (j, c) in ix.cols.iter().enumerate() { buf[j] = key[cols.iter().position(|x| x == c).expect("a key column")]; }
        let key = &buf[..ix.cols.len()];
        if ix.cols.is_empty() {
            return Some((0..self.len() as u32).all(f));
        }
        if let Some(index) = ix.runs(self) {
            let m = index.served(|c| ix.cols.contains(c));
            let mut kb = [0i64; MAX_KEY];
            let at = |c: usize| key[ix.cols.iter().position(|&x| x == c).expect("a key column")];
            let mut hints = [0u32; runs::HINTS];
            let mut go = true;
            Cands::Runs(index.find_at(&self.rows, self.k, permuted(&index.key_cols()[..m], at, &mut kb), None, &mut hints)).any(|id| {
                go = f(id);
                !go
            });
            return Some(go);
        }
        if ix.keyed {
            return Some(self.keyed_rows(key[ix.lead]).into_iter().all(f));
        }
        Some(ix.get(self, key).iter().all(|&id| f(id)))
    }

    /// Decision 0236: `probe_each`, sampled where the index gives more than `limit` candidates: `limit` of them are
    /// drawn by position (with replacement, from `draw`), and `f` sees those that match. The matches, estimated as the
    /// candidates times the share drawn that match; exact, with `f` on every match, where there are `limit` or fewer
    /// candidates. A source's lookup is drawn from by position too: its candidate rows, as `probe_each` finds them.
    pub fn probe_sample<'s>(&'s self, cols: &[usize], key: &[i64], limit: usize, draw: &mut dyn FnMut() -> u64, f: &mut dyn FnMut(&dyn Fn(usize) -> i64)) -> f64 {
        let ix = self.index(cols);
        let mut buf = [0i64; MAX_KEY];
        for (j, c) in ix.cols.iter().enumerate() { buf[j] = key[cols.iter().position(|x| x == c).expect("a key column")]; }
        let (icols, ikey) = (&ix.cols[..], &buf[..ix.cols.len()]);
        // The candidates by position: their count, and the `i`th's row where it is live.
        let mut run = |n: usize, row: &dyn Fn(usize) -> Option<RowRef<'s>>| -> f64 {
            let mut m = 0u64;
            let mut one = |i: usize| if let Some(r) = row(i) && icols.iter().zip(ikey).all(|(&c, &v)| r.at(c) == v) { m += 1; f(&|c| r.at(c)) };
            if n <= limit {
                (0..n).for_each(&mut one);
                return m as f64;
            }
            for _ in 0..limit { one((draw() % n as u64) as usize) }
            n as f64 * m as f64 / limit as f64
        };
        let live = |id: u32| (!is_dead(&self.dead, id)).then(|| self.at(id as usize).read());
        if icols.is_empty() {
            run(self.len(), &|i| live(i as u32))
        } else if let Some(index) = ix.runs(self) {
            let m = index.served(|c| ix.cols.contains(c));
            let mut pbuf = [0i64; MAX_KEY];
            let at = |c: usize| ikey[ix.cols.iter().position(|&x| x == c).expect("a key column")];
            let mut hints = [0u32; runs::HINTS];
            let found = index.find_at(&self.rows, self.k, permuted(&index.key_cols()[..m], at, &mut pbuf), None, &mut hints);
            run(found.len(), &|i| live(found.nth(i)))
        } else if ix.keyed {
            let rows = self.keyed_rows(ikey[ix.lead]);
            run(rows.len(), &|i| live(rows.start + i as u32))
        } else if !ix.composite && ix.sorted && let Some(v) = &self.view {
            let (c, k) = (v.cols[ix.cols[ix.lead]], ikey[ix.lead]);
            if let Some(range) = v.src.sorted_range(c, k) {
                run(range.len(), &|i| Some(RowRef::Source(v, range.start as usize + i).read()))
            } else {
                let rows = v.src.sorted_rows(c, k).unwrap_or(&[]);
                run(rows.len(), &|i| Some(RowRef::Source(v, rows[i] as usize).read()))
            }
        } else if (ix.composite || ix.source) && let Some(v) = &self.view {
            // A source's lookup: its candidates, as `probe_each` finds them, drawn by position where the source holds
            // them (`View::find_seq`) as an index's are. Read whole, each match read and kept by the walk, one search at
            // a run's end took 36 s and 14 GB (t50 step 9).
            let seq = if ix.composite {
                let eq: Vec<(usize, i64)> = icols.iter().zip(ikey).map(|(&c, &k)| (v.cols[c], k)).collect();
                crate::code_rule_dsl::facts::vtab::Seq::rows(v.src.lookup_all(&eq).unwrap_or_default())
            } else {
                v.find_seq(icols, ikey, ix.lead)
            };
            run(seq.len(), &|i| Some(RowRef::Source(v, seq.nth(i)).read()))
        } else {
            let ids = ix.get(self, ikey);
            run(ids.len(), &|i| live(ids[i]))
        }
    }

    /// Decision 0247: how many candidates a probe by `key` at `cols` reads before testing them, without reading
    /// them: at least its matches, and exact where the index holds the key's columns alone. A walk weighs a
    /// binding's next step by it.
    pub fn probe_size(&self, cols: &[usize], key: &[i64]) -> f64 {
        let ix = self.index(cols);
        let mut buf = [0i64; MAX_KEY];
        for (j, c) in ix.cols.iter().enumerate() { buf[j] = key[cols.iter().position(|x| x == c).expect("a key column")]; }
        let (icols, ikey) = (&ix.cols[..], &buf[..ix.cols.len()]);
        if icols.is_empty() {
            self.len() as f64
        } else if let Some(index) = ix.runs(self) {
            let m = index.served(|c| ix.cols.contains(c));
            let mut pbuf = [0i64; MAX_KEY];
            let at = |c: usize| ikey[ix.cols.iter().position(|&x| x == c).expect("a key column")];
            let mut hints = [0u32; runs::HINTS];
            index.find_at(&self.rows, self.k, permuted(&index.key_cols()[..m], at, &mut pbuf), None, &mut hints).len() as f64
        } else if ix.keyed {
            self.keyed_rows(ikey[ix.lead]).len() as f64
        } else if !ix.composite && ix.sorted && let Some(v) = &self.view {
            let (c, k) = (v.cols[ix.cols[ix.lead]], ikey[ix.lead]);
            v.src.sorted_range(c, k).map_or_else(|| v.src.sorted_rows(c, k).map_or(0, |r| r.len()), |r| r.len()) as f64
        } else if !ix.exact() {
            // A bucket of the block's index holds other keys too: the key's own rows among it (decision 0247: exact
            // where the index holds the key's columns alone).
            ix.get(self, ikey).iter().filter(|&&id| icols.iter().zip(ikey).all(|(&c, &v)| self.at(id as usize).at(c) == v)).count() as f64
        } else if !ix.composite && !ix.source || self.view.is_none() {
            ix.get(self, ikey).len() as f64
        } else {
            // A source's lookup: its candidates, as `probe_each` finds them, counted where the source holds them
            // (`View::find_seq`), none listed or read. Reading each one to test it (`Viewed::row_at`) cost a run's end
            // 195 s of a search's walk, and listing them (a file's every node, a kind's) 15 s more (t50 step 9).
            let v = self.view.as_ref().expect("a relation with no view is answered above");
            if ix.composite {
                let eq: Vec<(usize, i64)> = icols.iter().zip(ikey).map(|(&c, &k)| (v.cols[c], k)).collect();
                v.src.lookup_all(&eq).map_or(0, |r| r.len()) as f64
            } else {
                v.find_seq(icols, ikey, ix.lead).len() as f64
            }
        }
    }

    pub fn mark(&self) -> RelMark {
        RelMark { at: self as *const InRel as usize, n: self.len(), k: self.k, uid: self.uid.0, src: self.view.as_ref().map(|v| Arc::downgrade(&v.src)) }
    }
    /// Its rows' change from `old`, the kept relation it started as (`Rel::based`), as `(added, removed)` row-major:
    /// the rows it added after `old`'s, and `old`'s live rows it marked dead. A row deleted and derived again is in
    /// both. Costs the change and a pass over the dead bits, not the rows. `None` if it did not start as `old`.
    /// A test's view of it: the engine reads a change where it lies (`delta_ids_since`).
    #[cfg(test)]
    pub fn delta_since(&self, old: &InRel) -> Option<(Vector<i64>, Vector<i64>)> {
        if self.k != old.k || self.view.is_some() {
            return None;
        }
        // The same relation, held on unchanged (a quiet stratum's, decision 0101 §1): no change.
        if std::ptr::eq(self, old) {
            return Some((rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new()));
        }
        self.delta_from(old as *const InRel as usize, old.len())
    }
    /// Its rows gone and added since its version at the run's start, counted, none copied: `None` without a version.
    pub fn version_counts(&self) -> Option<(usize, usize)> {
        Some((self.version_ids(Ver::Minus)?.len(), self.version_ids(Ver::Plus)?.len()))
    }
    /// Its change from its version at the run's start (decision 0364), `(added, removed)` row-major: `None` without
    /// a version. Only a frame's delta is made from it (`plan::Delta::rows`): the rows are that frame's bytes, written
    /// to the store, not a change kept in memory, so they are not counted as copied (0364 R2).
    pub fn version_delta(&self) -> Option<(Vector<i64>, Vector<i64>)> {
        // copy: derived: a frame's delta rows, written to the store, not kept (0364 R2)
        let rows_of = |ids: Vector<u32>| ids.into_iter().fold(Vector::new(), |mut v, id| { v.extend_from_slice(&self.row(id as usize)); v });
        Some((rows_of(self.version_ids(Ver::Plus)?), rows_of(self.version_ids(Ver::Minus)?)))
    }
    /// `old` made `new` in place (0364 R2, R4): a stratum derived again past θ keeps its kept relation. The rows it no
    /// longer derives are marked dead and those it newly derives added, so its change is its version (its marks),
    /// which its readers read in place, as any maintained relation's, not rows diffed into delta relations. Every row
    /// takes `new`'s level (R4: a derive again resets levels): where `new` has none, the kept levels are dropped;
    /// where `old` had none, every live row is then one `new` derives, found or added, and takes its level. `None`
    /// where `old` cannot be started from (`Rel::based`), or the two differ in width.
    pub fn rebased(table: &str, old: &InRel, new: &InRel) -> Option<InRel> {
        let levels = new.has_levels();
        if old.k != new.k || new.view.is_some() {
            return None;
        }
        let types = old.types().to_vec();
        // Too many of its rows dead to start from in place: compacted first (its live rows, collected), so the
        // version starts from those, and the change is still marks against them.
        let mut rel = match Rel::based(table, &types, old, None) {
            Some(rel) => rel,
            None if old.view.is_none() => Rel::compacted(table, &types, old, None),
            None => return None,
        };
        if !levels {
            rel.level = crate::code_rule_dsl::facts::rows::vector_in(None, 0);
        } else if rel.level.len() != rel.n {
            rel.level = crate::code_rule_dsl::facts::rows::collect_in(rel.data.home().as_ref(), std::iter::repeat_n(0, rel.n));
        }
        let start = rel.n;
        let k = new.k;
        let mut found = vec![false; start];
        let mut row = vec![0i64; k];
        for j in 0..new.n {
            if is_dead(&new.dead, j as u32) {
                continue;
            }
            let r = new.at(j);
            for (c, v) in row.iter_mut().enumerate() {
                *v = r.at(c);
            }
            let level = if levels { new.level[j] } else { 0 };
            match rel.find(&row, |id| rel.dead(id)) {
                Some(id) if (id as usize) < start => {
                    found[id as usize] = true;
                    if levels {
                        rel.level[id as usize] = level;
                    }
                }
                Some(_) => {}
                None => {
                    if rel.push(&row) && levels {
                        *rel.level.last_mut().expect("a level pushed") = level;
                    }
                }
            }
        }
        for (id, &kept) in found.iter().enumerate() {
            if !kept {
                rel.kill_row(id as u32);
            }
        }
        Some(InRel::moved(rel))
    }
    /// `delta_since_mark`'s change, as the ids of the rows it names (`DeltaIds`): read where they lie, none copied
    /// (0364 R2). `None` where it did not start as the marked relation.
    pub fn delta_ids_since_mark(&self, old: &RelMark) -> Option<DeltaIds<'_>> {
        // A view is a read of its source, which does not change while it is held: the same view over the same source
        // and rows has no change (corpus0's `kind` view had its heavy values counted again 594 times, decision 0488).
        // Any other view's change is not known.
        if let Some(v) = &self.view {
            let same = self as *const InRel as usize == old.at && self.k == old.k && self.len() == old.n
                && old.src.as_ref().is_some_and(|w| std::ptr::addr_eq(w.as_ptr(), Arc::as_ptr(&v.src)));
            return same.then(|| DeltaIds { rel: self, gone: Gone::Ids(rerail_blocks::vector::Vector::new()), added: rerail_blocks::vector::Vector::new() });
        }
        if self.k != old.k {
            return None;
        }
        if self.uid.0 == old.uid {
            return Some(DeltaIds { rel: self, gone: Gone::Ids(rerail_blocks::vector::Vector::new()), added: rerail_blocks::vector::Vector::new() });
        }
        self.ids_from(old.at, old.n)
    }
    /// `delta_since`'s change, as the ids of the rows it names (`DeltaIds`): none copied (0364 R2).
    pub fn delta_ids_since(&self, old: &InRel) -> Option<DeltaIds<'_>> {
        if self.k != old.k || self.view.is_some() {
            return None;
        }
        if std::ptr::eq(self, old) {
            return Some(DeltaIds { rel: self, gone: Gone::Ids(rerail_blocks::vector::Vector::new()), added: rerail_blocks::vector::Vector::new() });
        }
        self.ids_from(old as *const InRel as usize, old.n)
    }
    fn ids_from(&self, at: usize, n: usize) -> Option<DeltaIds<'_>> {
        match &self.from {
            Some(Origin::Based { at: a, n: n0, .. }) if *a == at && *n0 == n => {
                Some(DeltaIds { rel: self, gone: Gone::Ids(self.version_ids(Ver::Minus)?), added: self.version_ids(Ver::Plus)? })
            }
            // Compacted with nothing removed (a version started from the kept relation's live rows, `rebased`): its
            // marks are its change, as a based relation's.
            Some(Origin::Compacted { at: a, old_n, removed, .. }) if *a == at && *old_n == n && removed.is_empty() => {
                Some(DeltaIds { rel: self, gone: Gone::Ids(self.version_ids(Ver::Minus)?), added: self.version_ids(Ver::Plus)? })
            }
            Some(Origin::Compacted { at: a, old_n, kept, removed, .. }) if *a == at && *old_n == n => {
                let added = (*kept..self.n).filter(|&id| !is_dead(&self.dead, id as u32)).map(|id| id as u32).collect();
                Some(DeltaIds { rel: self, gone: Gone::Rows(removed), added })
            }
            _ => None,
        }
    }
    /// `delta_since`'s change from the relation at `at` of `n` rows it started as: read from its version (decision
    /// 0364 stage 2), the rows live at the start and dead now and those added since; from its survivors' record
    /// when it was compacted.
    #[cfg(test)]
    fn delta_from(&self, at: usize, n: usize) -> Option<(Vector<i64>, Vector<i64>)> {
        match &self.from {
            Some(Origin::Based { at: a, n: n0, .. }) if *a == at && *n0 == n => {
                // copy: derived: a test's delta rows (0364)
                let rows_of = |ids: Vector<u32>| { crate::code_rule_dsl::logic::run::shape::rows_copied(ids.len()); ids.into_iter().fold(rerail_blocks::vector::Vector::new(), |mut v, id| { v.extend_from_slice(&self.row(id as usize)); v }) };
                Some((rows_of(self.version_ids(Ver::Plus)?), rows_of(self.version_ids(Ver::Minus)?)))
            }
            Some(Origin::Compacted { at: a, old_n, kept, removed, .. }) if *a == at && *old_n == n => {
                // copy: derived: a test's delta, the rows added since (0364)
                let added = (*kept..self.n).filter(|&id| !is_dead(&self.dead, id as u32)).fold(rerail_blocks::vector::Vector::new(), |mut v, id| { v.extend_from_slice(&self.row(id)); v });
                crate::code_rule_dsl::logic::run::shape::rows_copied(added.len() / self.k.max(1) + removed.len() / self.k.max(1));
                Some((added, removed.clone()))
            }
            _ => None,
        }
    }
    /// Column `c`'s postings, from the index the engine kept on it (`Rel::new`): each value with the first-column
    /// values of its live rows (a row's document, as `syntax::measured` reads it), so nothing is hashed again. A
    /// posting of one live row is handed on as it is; a longer one is walked. `false`, and nothing visited, for a
    /// relation without that index (a view, or rows loaded flat).
    pub fn each_posting(&self, c: usize, visit: &mut dyn FnMut(i64, &[i64])) -> bool {
        if self.view.is_some() || c >= self.k {
            return false;
        }
        if probed::on() { probed::note(&format!("{} [postings]", self.name.get().map_or("?", String::as_str)), std::iter::once(c)); }
        let Some(ix) = self.chains.iter().find(|ix| ix.groups_on(c)).filter(|ix| ix.rows() >= self.n) else { return false };
        let (k, data) = (self.k, &self.rows);
        let mut firsts: Vector<i64> = rerail_blocks::vector::Vector::new();
        ix.each_group(data, k, 1, |ids| {
            let v = data.row(ids.first(), k)[c];
            firsts.clear();
            firsts.extend(ids.iter().filter(|&id| !is_dead(&self.dead, id)).map(|id| data.value(id, k, 0)));
            if !firsts.is_empty() {
                visit(v, &firsts);
            }
        });
        true
    }
    /// Whether every column has its postings (`each_posting`): what its statistics are counted from without reading
    /// its rows (decision 0123: else they are counted from its rows, not begun from postings and then dropped).
    pub fn posts_all(&self) -> bool {
        self.view.is_none() && (0..self.k).all(|c| self.chains.iter().any(|ix| ix.groups_on(c) && ix.rows() >= self.n))
    }
    /// Its live rows of ids `lo..hi`, row-major, read where they lie a batch at a time into one scratch of at most
    /// `LIVE_BATCH` rows (`f` per batch): a frame's digest and bytes are made from these, with no copy of the relation
    /// (`retain::held_frame`). A view's rows are read through it, where they lie (a kept relation bound in place,
    /// decision 0456 step 6b, has no rows of its own and no dead ones).
    pub fn each_live_batch(&self, lo: usize, hi: usize, mut f: impl FnMut(&[i64])) -> Option<()> {
        let k = self.k;
        // A view's rows read through it where they lie (a kept relation bound in place, decision 0456 step 6).
        if self.view.is_some() {
            let hi = hi.min(self.len());
            // copy: not block data: a batch of a view's values handed to the reader, never kept.
            let mut buf: Vector<i64> = rerail_blocks::vector::Vector::with_capacity(LIVE_BATCH.min(hi.saturating_sub(lo)) * k);
            let mut id = lo;
            while id < hi {
                let end = (id + LIVE_BATCH).min(hi);
                buf.clear();
                for i in id..end {
                    let r = self.at(i);
                    buf.extend((0..k).map(|c| r.at(c)));
                }
                f(&buf);
                id = end;
            }
            return Some(());
        }
        let hi = hi.min(self.n);
        let mut buf: Vector<i64> = rerail_blocks::vector::Vector::with_capacity(LIVE_BATCH.min(hi.saturating_sub(lo)) * k);
        let mut id = lo;
        while id < hi {
            let end = (id + LIVE_BATCH).min(hi);
            buf.clear();
            // Part by part: each part found once, its rows read in order.
            self.rows.each_run(id as u32, end as u32, |p, from, to, first| {
                for i in from..to {
                    if self.ndead == 0 || !is_dead(&self.dead, first + (i - from)) {
                        buf.extend((0..k).map(|c| p.get(i, c)));
                    }
                }
            });
            f(&buf);
            id = end;
        }
        Some(())
    }
    /// Its live rows, row-major (a view's read through it, `each_live_batch`).
    pub fn live_rows(&self) -> Option<Vector<i64>> {
        if self.view.is_some() {
            let mut out = rerail_blocks::vector::Vector::with_capacity(self.len() * self.k);
            // copy: load: a view's rows for a caller that takes them flat.
            self.each_live_batch(0, self.len(), |b| out.extend_from_slice(b))?;
            return Some(out);
        }
        if self.ndead == 0 {
            return Some(self.rows.to_vec(0, self.n, self.k));
        }
        let mut out = rerail_blocks::vector::Vector::with_capacity((self.n - self.ndead) * self.k);
        for id in 0..self.n {
            if !is_dead(&self.dead, id as u32) {
                out.extend_from_slice(&self.row(id));
            }
        }
        Some(out)
    }
    /// No rows, `k` columns.
    fn empty(k: usize) -> InRel {
        InRel { vers: Default::default(), viewed: false, keyed: None, k, n: 0, rows: Rows::new(k), view: None, base: false, types: vec![b'i'; k], stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None }
    }
    /// Rows, levels held, and whether it is a view (`RERAIL_LEVELS_WHY`).
    pub fn levels_shape(&self) -> (usize, usize, bool) {
        (self.n, self.level.len(), self.view.is_some())
    }
    /// Each row's level, every row's (dead ones too), when it has them (`has_levels`); none otherwise.
    pub fn levels(&self) -> &[u32] {
        if self.has_levels() { &self.level } else { &[] }
    }
    /// Its dead rows' bits (bit `id`); none when no row is dead.
    pub fn dead_bits(&self) -> &[u64] {
        if self.ndead > 0 { &self.dead } else { &[] }
    }
    /// Whether every row has its level (a relation the native engine derived; decision 0090's levels).
    /// Whether it is read through a view (`Some`), not rows of its own.
    pub fn view_kind(&self) -> Option<()> {
        self.view.as_ref().map(|_| ())
    }
    pub fn has_levels(&self) -> bool {
        self.view.is_none() && self.level.len() == self.n
    }
    /// A whole view's rows are its source's, counted when first asked: a source that makes its rows on lookup
    /// (`syntax::within`) makes them all only for a scan.
    pub fn len(&self) -> usize {
        match &self.view { Some(v) => v.len(), None => self.n }
    }
    /// Its rows' count for a reader that sizes by it and reads the rows where they lie (a device stage's table):
    /// `len`, but a view filtered by constants whose rows were not found is not filtered for it. It is its source's
    /// estimate of its rarest constant's rows (`Source::estimated_matches`). Found, its rows for a size alone were a
    /// list of every filtered row's place, 3.7% of the device joins' host side on `all`.
    pub fn rows_guess(&self) -> usize {
        match &self.view {
            Some(v) if v.ids.as_ref().is_some_and(|i| i.get().is_none()) && !v.eqs.is_empty() => {
                v.eqs.iter().map(|&(c, _)| v.src.estimated_matches(c, false)).min().unwrap_or(0).min(v.src.len())
            }
            _ => self.len(),
        }
    }
    /// A flat relation's row (a derived one: views are base inputs, or an index's relation, `hold_source`).
    pub fn row(&self, id: usize) -> Row { self.rows.row(id as u32, self.k) }
    /// A flat relation's rows in one block, for a reader that binds its block (the device, decision 0325): none for
    /// a view, a relation with dead rows (a reader skips no rows yet) or no columns.
    /// Its version at the run's start (decision 0364 stage 2): its row count then and its dead rows then, when it
    /// started from a kept relation (`Rel::based`, or `Rel::compacted` with no rows gone). `None` for one made from
    /// rows, or compacted with rows gone (those are in no row of it).
    pub fn start(&self) -> Option<(usize, &[u64])> {
        match &self.from {
            Some(Origin::Based { n, dead, .. }) if self.view.is_none() => Some((*n, &dead[..])),
            // Compacted with no rows gone (the maintain mode's start, decision 0364): its first `kept` rows are the
            // kept relation's live ones, every one live at the start.
            Some(Origin::Compacted { kept, removed, .. }) if self.view.is_none() && removed.is_empty() => Some((*kept, &[])),
            _ => None,
        }
    }
    /// Its rows now, as a table (`InState`): every row it holds, those its dead bits mark not live.
    pub fn state(&self) -> InState<'_> {
        InState { rel: self, end: RowId::new(u32::try_from(self.n).expect("a relation's rows fit a row id")), dead: &self.dead, since: None }
    }
    /// The rows it killed since its start, ascending and each once (`Origin::killed`): `None` where `start` is.
    fn start_kills(&self) -> Option<&[u32]> {
        self.start()?;
        match &self.from {
            Some(Origin::Based { killed, .. } | Origin::Compacted { killed, .. }) => Some(&killed[..]),
            None => None,
        }
    }
    /// The ids of its version `ver` that are not the relation's own live rows (`Ver::Minus`: rows live at the
    /// start and dead now; `Ver::Plus`: rows added since, live), ascending. `None` without a version, or for `Old`.
    /// Read through its version (`version`), the change as `blocks::bistate` reads every change (decision 0678).
    pub fn version_ids(&self, ver: Ver) -> Option<Vector<u32>> {
        let v = self.version()?;
        match ver {
            Ver::Old => None,
            Ver::Minus => Some(v.gone().map(RowId::get).collect()),
            Ver::Plus => Some(v.added().map(RowId::get).collect()),
        }
    }
    /// Its version as a bistate (decision 0678): before, its first rows less the dead bits they had at the start
    /// (`start`); after, all its rows less its dead bits now. Both read its rows where they lie. `None` without a
    /// version.
    pub fn version(&self) -> Option<Bistate<InState<'_>>> {
        let (n0, dead0) = self.start()?;
        let end = |n: usize| RowId::new(u32::try_from(n).expect("a relation's rows fit a row id"));
        // Its change, read from the kills it recorded since it started (`Origin::killed`): its size, not its rows'.
        let since = self.start_kills().map(|flips| Since { end: end(n0), flips });
        let before = InState { rel: self, end: end(n0), dead: dead0, since: None };
        let v = Bistate::new(before, InState { rel: self, end: end(self.n), dead: &self.dead, since });
        // Every kill since the start goes through `Rel::kill_row`: a debug build checks the record against the
        // liveness words.
        #[cfg(debug_assertions)]
        {
            let by_words = Bistate::new(InState { rel: self, end: end(n0), dead: dead0, since: None }, InState { rel: self, end: end(self.n), dead: &self.dead, since: None });
            debug_assert_eq!(v.counts(), by_words.counts(), "{}: its recorded kills are its change", self.name.get().map_or("", String::as_str));
        }
        Some(v)
    }
    /// Its version `ver` as a relation read in place, no row copied (decision 0364 stage 2): `Old`, its first rows
    /// with the start's dead rows (its rows shared); `Minus` and `Plus`, a view of their ids over it. `None` without
    /// a version (a relation made from rows, or a view).
    pub fn version_view(self: &Arc<Self>, ver: Ver) -> Option<Arc<InRel>> {
        self.vers[ver as usize].get_or_init(|| self.version_made(ver)).clone()
    }
    fn version_made(self: &Arc<Self>, ver: Ver) -> Option<Arc<InRel>> {
        let (n0, dead0) = self.start()?;
        match ver {
            Ver::Old => {
                let mut old = InRel::held(self.rows.shared(n0), n0, self.types.clone(), dead0.iter().copied().collect::<rerail_blocks::vector::Vector<_>>());
                // Its rows' levels as they were (a recursive stratum's, decision 0364): a level is never lowered in
                // place, so the first `n0` are the start's.
                if self.has_levels() {
                    let home = self.rows.home();
                    Arc::get_mut(&mut old).expect("just made").level = crate::code_rule_dsl::facts::rows::collect_in(home.as_ref(), self.level[..n0].iter().copied());
                }
                Some(old)
            }
            Ver::Minus | Ver::Plus => {
                let ids = self.version_ids(ver)?;
                let k = self.k;
                let names: Vec<String> = (0..k).map(|c| format!("c{c}")).collect();
                // Over its rows with no dead marks (shared, not copied), so a view's ids are the relation's own: a
                // source of it would number its live rows, and a row gone is not among them.
                let every = InRel::held(self.rows.shared(self.n), self.n, self.types.clone(), rerail_blocks::vector::Vector::new());
                let view = View { src: every.source(names), cols: (0..k).collect(), ids: Some(OnceLock::from(ids)), eqs: Vec::new(), of: None, orders: OnceLock::new() };
                let n = view.len();
                Some(Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows: Rows::new(k), view: Some(view), base: false, types: self.types.clone(), stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None }))
            }
        }
    }
    /// Rows `ids` of `src`, read where they lie, as a source of columns `names` (0364 R2): an input's change named
    /// by its rows' places in its kept frames and its appended rows, not copied out.
    pub fn picked(src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, ids: Vector<u32>, names: Vec<String>) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
        let k = names.len();
        let n = ids.len();
        let view = View { src, cols: (0..k).collect(), ids: Some(OnceLock::from(ids)), eqs: Vec::new(), of: None, orders: OnceLock::new() };
        let rel = Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n, rows: Rows::new(k), view: Some(view), base: false, types: vec![b'i'; k], stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None });
        rel.source(names)
    }
    /// A relation read in place from every row of `src`, its columns in order (`hold_source`).
    pub fn over_source(src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, types: Vec<u8>) -> Arc<InRel> {
        let k = types.len();
        // Rows that lie in an order (a kept relation's canonical one) are known sorted: a scan of them for the next
        // step's probes is not sorted again (decision 0187).
        let sorted = runs::Sorted::no_rows();
        let view = View { src, cols: (0..k).collect(), ids: None, eqs: Vec::new(), of: None, orders: OnceLock::new() };
        Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k, n: 0, rows: Rows::new(k), view: Some(view), base: false, types, stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted, sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ranges: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None })
    }
    pub fn in_block(&self) -> Option<InBlock> {
        if self.view.is_some() || self.k == 0 {
            return None;
        }
        let b = if self.ndead > 0 { self.rows.in_block_dead(&self.dead) } else { self.rows.in_block() };
        b.filter(|b| b.rows as usize == self.n)
    }
    /// Its rows, dead ones too, as one relation in one block (`Rows::in_block`): for a reader that takes its dead bits
    /// apart (`dead_bits`), as a kept entry's writer does. `in_block` writes the dead rows' delta into that block,
    /// which a kept relation bound over its read-only mapping (decision 0401 F3) cannot take.
    pub fn rows_in_block(&self) -> Option<InBlock> {
        if self.view.is_some() || self.k == 0 {
            return None;
        }
        self.rows.in_block().filter(|b| b.rows as usize == self.n)
    }
    /// Row `id`'s value in column `c`, read where it lies: its own rows', or a view's through it (a kept relation
    /// bound in place, decision 0456 step 6).
    pub fn value(&self, id: usize, c: usize) -> i64 {
        match &self.view { None => self.rows.value(id as u32, self.k, c), Some(_) => self.at(id).at(c) }
    }
    /// Column `c`'s values at ids `from..from + out.len()` into `out`, read where they lie a chunk at a time
    /// (`Rows::read_range`); false for a view, whose rows are its source's.
    pub fn read_range(&self, c: usize, from: usize, out: &mut [i64]) -> bool {
        if self.view.is_some() {
            return false;
        }
        self.rows.read_range(c, from as u32, out);
        true
    }
    /// The row whose `keyed` column is `v`, by the source's key (its rows are the view's). None or one.
    fn keyed_rows(&self, v: i64) -> std::ops::Range<u32> {
        let ky = self.keyed.as_ref().expect("a keyed relation");
        match ky.src.key_row(ky.at, v) { Some(r) => r as u32..r as u32 + 1, None => 0..0 }
    }
    /// Row `id`'s values, flat or read from its view.
    pub fn values(&self, id: usize) -> Row {
        match &self.view {
            None => self.row(id),
            Some(_) => { let r = self.at(id).read(); Row::from_fn(self.k, |c| r.at(c)) }
        }
    }
    /// Whether it is a kept relation read where it lies (a view of a `Source::kept` source): its rows are a relation's,
    /// kept as a relation the run holds is, not made again as a view of an input's columns is.
    pub fn kept_in_place(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.src.kept())
    }
    /// The source a derived relation is read from in place, every row and column in order (`hold_source`); `None`
    /// for rows held flat, and for a view of some of its source's columns (`hold_view_in_place`), whose column numbers are
    /// not the source's.
    pub fn held_source(&self) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
        self.view
            .as_ref()
            .filter(|v| !self.base && v.ids.is_none() && v.eqs.is_empty() && v.cols.iter().enumerate().all(|(i, &c)| i == c) && v.src.columns().len() == v.cols.len())
            .map(|v| Arc::clone(&v.src))
    }
    #[inline]
    pub fn at(&self, id: usize) -> RowRef<'_> {
        match &self.view { Some(v) => RowRef::View(v, id), None => RowRef::Rows(&self.rows, id as u32, self.k) }
    }
    /// For a key of several columns over a view, the most selective column the source indexes (sorted, or by its
    /// lookup) with at most `LEAD_MATCHES` rows a value: its position in `cols`, and whether sorted.
    /// For a key of several columns of a derived relation (no view), the chain (`chains`) of one of them whose
    /// postings are short, as `lead` takes a source's own index: (the chain, the key column it is on). `None` when
    /// no column's chain holds every row or each is long.
    /// A key column whose own chain gives a probe few candidates, to be checked against the other keys: its values'
    /// mean rows (`n / ndv`) and the mean a probe meets when probes fall as the rows do (`sq / n`, each value's rows
    /// weighted by its rows) both at most `LEAD_MATCHES`. A skewed column fails the second: `bound_in(s, x)` led by
    /// `s` gives about 8 a scope on average, but a module scope binds hundreds, and the probes that climb a scope chain
    /// are the ones that reach it (t50 step 5). Such a key reads the sorted order over all its columns.
    fn chain_lead(&self, cols: &[usize]) -> Option<(usize, usize)> {
        const LEAD_MATCHES: usize = 8;
        if self.view.is_some() || cols.len() < 2 || self.n == 0 {
            return None;
        }
        cols.iter()
            .enumerate()
            .filter_map(|(j, &c)| {
                let i = self.chains.iter().position(|ix| ix.groups_on(c))?;
                let ix = &self.chains[i];
                let sketch = self.sketches.get(c)?;
                let ndv = sketch.ndv();
                let met = (sketch.sq() as usize).div_ceil(self.n);
                (ix.rows() >= self.n && ndv > 0).then(|| (self.n.div_ceil(ndv).max(met), i, j))
            })
            .filter(|&(m, _, _)| m <= LEAD_MATCHES)
            .min()
            .map(|(_, i, j)| (i, j))
    }
    fn lead(&self, cols: &[usize]) -> Option<(usize, bool)> {
        const LEAD_MATCHES: usize = 8;
        let v = self.view.as_ref().filter(|_| cols.len() > 1)?;
        cols.iter()
            .enumerate()
            .filter_map(|(j, &c)| {
                let sc = v.cols[c];
                let sorted_source = v.src.sorts_rows(sc);
                let sorted = sorted_source && v.ids.is_none() && v.eqs.is_empty();
                let source = !sorted_source && v.ids.is_none() && v.src.indexed(sc);
                (sorted || source).then(|| (v.src.estimated_matches(sc, false), j, sorted))
            })
            // A source made on lookup leads with its index whatever the estimate: a hash table of every row would make them all.
            .filter(|&(m, _, _)| m <= LEAD_MATCHES || v.src.made_on_lookup())
            .min()
            .map(|(_, j, sorted)| (j, sorted))
    }
    /// Each column's statistics as `syntax::measured` gives them (live rows, distinct values, the sum of squared
    /// postings, and that sum by document `id >> 32` of the first column), read from the postings the engine kept
    /// while it derived the rows (one index per column, `Rel::new`): a posting's length is its value's count, so
    /// nothing is sorted. A posting of one live row counts once; a longer one, or one holding a dead row, is walked
    /// for its rows' documents. `None` for a relation without those indexes (a view, or rows loaded flat).
    fn posted(&self) -> Option<Vector<[i64; 4]>> {
        if self.view.is_some() {
            return None;
        }
        let k = self.k;
        let data = &self.rows;
        let doc = |id: u32| rerail_blocks::located::Located::key_wide(data.value(id, k, 0));
        let live = (self.n - self.ndead) as i64;
        let mut out = rerail_blocks::vector::Vector::with_capacity(k);
        let mut docs: Vector<i64> = rerail_blocks::vector::Vector::new();
        let _walk = crate::code_rule_dsl::logic::profile::span(|| "statistics: a relation's chains' groups walked".into());
        for c in 0..k {
            let ix = self.chains.iter().find(|ix| ix.groups_on(c))?;
            if ix.rows() < self.n {
                return None;
            }
            let (mut ndv, mut sq, mut sqd) = (0i64, 0i64, 0i64);
            ix.each_group(data, k, 1, |ids| {
                docs.clear();
                docs.extend(ids.iter().filter(|&id| !is_dead(&self.dead, id)).map(&doc));
                let l = docs.len() as i64;
                if l == 0 {
                    return;
                }
                ndv += 1;
                sq += l * l;
                if docs.iter().all(|d| *d == docs[0]) {
                    sqd += l * l;
                } else {
                    docs.sort_unstable();
                    let mut at = 0;
                    while at < docs.len() {
                        let end = at + docs[at..].partition_point(|d| *d == docs[at]);
                        sqd += ((end - at) * (end - at)) as i64;
                        at = end;
                    }
                }
            });
            out.push([live, ndv, sq, sqd]);
        }
        Some(out)
    }
    /// `index(cols)` for a probe that reads a range of column `c` (`Ranged`): where that index is a derived input's
    /// sorted order made on its first probe, one on `cols` then `c`, so a key's rows are in `c`'s order. Otherwise the
    /// plain index (a range is read where its order happens to hold `c` next, else the comparisons filter).
    fn index_then(&self, cols: &[usize], c: usize) -> Arc<Csr> {
        let plain = self.index(cols);
        // No key: an order of the range's column alone, of a derived input's own rows (a view's are its source's).
        let keyless = cols.is_empty() && self.view.is_none();
        if (plain.ordered.is_none() && !keyless) || cols.contains(&c) || c >= 56 {
            return plain;
        }
        let mask = cols.iter().fold(0u64, |m, &x| m | 1 << x) | (c as u64 + 1) << 56;
        let mut idx = self.idx.lock().unwrap();
        idx.entry(mask).or_insert_with(|| {
            run_counts().orders_opened.fetch_add(1, AtomicOrdering::Relaxed);
            Arc::new(Csr { cols: cols.iter().copied().collect::<rerail_blocks::vector::Vector<_>>(), source: false, sorted: false, chain: None, lead: 0, composite: false, keyed: false, ordered: Some(false), order: OnceLock::new(), block: None, then: Some(c), hashed: OnceLock::new(), bits: OnceLock::new(), by_value: OnceLock::new(), filter: OnceLock::new(), seen: Default::default(), one: OnceLock::new(), grouped: OnceLock::new(), value_bits: Vec::new(), lazy: false, made: OnceLock::new() })
        }).clone()
    }
    /// Its rows' index on `cols` in their block (decision 0478 step 5, R2): the one the device finds and builds, over
    /// every row, dead ones too (a reader skips them by its dead bits, as the device reads a delta's). Built now when
    /// `build` and none is; `None` for a view, rows in several parts, or a block with no room for it.
    /// Its value-keyed rows index on `col` in its block (`NODE_ROWS`), built with its probe's order by the build ahead
    /// (decision 0706 E5, `access::orders_ahead`): found, never built here. `None` as `node_bits`'s.
    fn node_rows(&self, col: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        if self.view.is_some() || self.k == 0 || self.ndead != 0 || col >= self.k {
            return None;
        }
        let ib = self.rows.in_one_block().filter(|b| b.rows as usize == self.n)?;
        let i = ib.relation().find_node_index(rerail_blocks::relation::NODE_ROWS, col as u16, ib.rows)?;
        Some((ib, i))
    }
    /// Its rows' node-keyed index on column `col` in their block (decision 0694 step 1), built by the level's build
    /// ahead (decision 0706, `access::items`): found, never built here. `None` for a view, dead rows, rows in
    /// several parts, or none built.
    fn node_bits(&self, col: usize) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        if self.view.is_some() || self.k == 0 || self.ndead != 0 || col >= self.k {
            return None;
        }
        let ib = self.rows.in_one_block().filter(|b| b.rows as usize == self.n)?;
        // Its rows' index holds the bits too: read there where it is.
        use rerail_blocks::relation::{NODE_BITS, NODE_ROWS};
        let r = ib.relation();
        let i = r.find_node_index(NODE_ROWS, col as u16, ib.rows).or_else(|| r.find_node_index(NODE_BITS, col as u16, ib.rows))?;
        Some((ib, i))
    }
    /// Column `c`'s value bitmaps (the bitmap form), made at their first ask over its rows (dead ones too: a
    /// reader skips them, as in every index), then shared by every read of the column.
    fn bitmaps_of(&self, c: usize) -> Arc<bitmaps::ValueBitmaps> {
        let mut held = self.bitmaps.lock().unwrap();
        Arc::clone(held.entry(c).or_insert_with(|| {
            let _span = crate::code_rule_dsl::logic::profile::span(|| "a form made: value bitmaps".into());
            charge(Unit::IndexEntry, self.len() as u64);
            Arc::new(bitmaps::ValueBitmaps::of(self.len() as u32, c, |id| self.at(id as usize).at(c)))
        }))
    }
    /// A read of `cols` served by value bitmaps on `on` (columns of `cols`; the rest checked by the reader).
    fn index_by_bitmaps(&self, cols: &[usize], on: &[usize]) -> Arc<Csr> {
        Arc::new(self.bitmapped(cols, on))
    }
    fn bitmapped(&self, cols: &[usize], on: &[usize]) -> Csr {
        let value_bits = on.iter().map(|&c| (cols.iter().position(|&x| x == c).expect("a bitmapped key column"), self.bitmaps_of(c))).collect();
        Csr { value_bits, ..Csr::bare(cols) }
    }
    fn block_index(&self, cols: &[usize], build: bool) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        if self.view.is_some() || self.k == 0 || cols.is_empty() || cols.len() > rerail_blocks::relation::MAX_KEY {
            return None;
        }
        let ib = self.rows.in_one_block().filter(|b| b.rows as usize == self.n)?;
        let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
        let i = if build { ib.own_index(&key) } else { ib.found_index(&key) }?;
        Some((ib, i))
    }
    /// An index on `cols` of this view's rows in a block: a home of no columns and the view's row count, in the run's
    /// own memory (`Part::for_host`: the CPU builds and probes it, and a host with no device makes it too), its index
    /// built from each row's key read through the view. Dead rows are in it, as in every block index; a probe skips
    /// them by their bits.
    fn view_index(&self, cols: &[usize]) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        if self.view.is_none() || cols.is_empty() || self.len() == 0 {
            return None;
        }
        assert!(cols.len() <= rerail_blocks::relation::MAX_KEY, "a view's key of {} columns", cols.len());
        let n = self.len();
        let home = crate::code_rule_dsl::facts::rows::Part::for_host(0, n).unwrap_or_else(|e| panic!("a view's index home of {n} rows: {e}"));
        let ib = home.in_block(n as u32);
        let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
        charge(Unit::IndexEntry, n as u64);
        let v = self.view.as_ref().expect("a view");
        let i = if v.whole() {
            // Every row of the source, its keys' hashes read in row order (`Source::for_rows`: a view of the tape walks
            // each document once), as the index's build takes them.
            let src_cols: Vec<usize> = cols.iter().map(|&c| v.column(c)).collect();
            let mut hashes: Vector<u64> = Vector::with_capacity(n);
            v.src.for_rows(&src_cols, &mut |_, vals| hashes.push(vals.iter().fold(rerail_blocks::SEED, |h, &x| rerail_blocks::mix(h, x))));
            debug_assert_eq!(hashes.len(), n);
            ib.own_index_hashed(&key, &|i: u32| hashes[i as usize])
        } else {
            return self.home_index(cols);
        }
        .expect("room for its one index");
        Some((ib, i))
    }
    /// An index on `cols` of its rows (or its view's) in a home of its own in a block (as `view_index`'s), each row's
    /// key hashed where it lies: where its rows' block has no room for it (`block_index`). Dead rows are in it.
    fn home_index(&self, cols: &[usize]) -> Option<(crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        if cols.is_empty() || self.len() == 0 || cols.len() > rerail_blocks::relation::MAX_KEY {
            return None;
        }
        let n = self.len();
        let home = crate::code_rule_dsl::facts::rows::Part::for_host(0, n).unwrap_or_else(|e| panic!("an index home of {n} rows: {e}"));
        let ib = home.in_block(n as u32);
        let key: Vector<u16> = cols.iter().map(|&c| c as u16).collect();
        charge(Unit::IndexEntry, n as u64);
        let hash = |i: u32| {
            let row = self.at(i as usize);
            cols.iter().fold(rerail_blocks::SEED, |h, &c| rerail_blocks::mix(h, row.at(c)))
        };
        let i = ib.own_index_hashed(&key, &hash).expect("room for its one index");
        Some((ib, i))
    }
    /// Its view's index on `ix`'s columns in a block (`view_index`), made at the first ask and kept with `ix`: the
    /// join classes' probe of a whole view by a chunk's keys at once (decision 0724). `None` for no view, or a view
    /// of some rows (whose rows its constants choose: the step checks only the keys).
    pub(super) fn view_block<'a>(&self, ix: &'a Csr) -> Option<&'a (crate::code_rule_dsl::facts::rows::InBlock, usize)> {
        ix.grouped
            .get_or_init(|| {
                let v = self.view.as_ref()?;
                if !v.whole() || !v.eqs.is_empty() || ix.cols.is_empty() || ix.cols.len() > rerail_blocks::relation::MAX_KEY {
                    return None;
                }
                self.view_index(&ix.cols)
            })
            .as_ref()
    }
    /// The order on `cols`' columns (in the order their rows lie in) that every row is recorded to lie in (`sorted`:
    /// the ranges its writer noted, a frozen relation's in its block): the order a reader's probe of `cols` reads
    /// them in place by. `None` where some row is not known so.
    fn lies_on(&self, cols: &[usize]) -> Option<Vector<usize>> {
        let n = self.n as u32;
        if n == 0 || cols.is_empty() {
            return None;
        }
        let lying = self.sorted.lying(0, n)?;
        let head = lying.get(..cols.len())?;
        if !cols.iter().all(|c| head.contains(c)) {
            return None;
        }
        let known: u64 = self.sorted.within(head, 0, n).iter().map(|&(a, b)| u64::from(b - a)).sum();
        (known == u64::from(n)).then(|| head.iter().copied().collect())
    }
    fn index(&self, cols: &[usize]) -> Arc<Csr> {
        let mask = cols.iter().fold(0u64, |m, &c| m | 1 << c);
        let mut idx = self.idx.lock().unwrap();
        match idx.get(&mask) {
            Some(ix) => {
                // A form built ahead of its readers, read (P4).
                access::form_opened(ix);
                ix.clone()
            }
            None => idx.entry(mask).or_insert_with(|| self.made_index(cols)).clone(),
        }
    }

    /// `index` in the column order `cols` gives: the one kept for their set where it is in that order, else one made
    /// in it, not kept. A rule's key order may not be an earlier rule's index of the same set: its keys are read in
    /// the index's order.
    fn index_in_order(&self, cols: &[usize]) -> Arc<Csr> {
        let ix = self.index(cols);
        if ix.cols.iter().eq(cols.iter()) {
            return ix;
        }
        self.made_index(cols)
    }

    fn made_index(&self, cols: &[usize]) -> Arc<Csr> {
        {
            let base = self.base;
            let _index = crate::code_rule_dsl::logic::profile::span(move || (if base { "open: index of a base input" } else { "open: index of a derived input" }).into());
            let (t0, c0) = (Instant::now(), thread_cpu());
            // No key columns: the step reads every row, not an index.
            let took = std::cell::Cell::new(0usize);
            // The order planner's form for the read, where it was asked (`serving::planned`).
            let planned = std::cell::Cell::new(None::<crate::code_rule_dsl::logic::access::Form>);
            let path = |i: usize| { took.set(i); run_counts().index_paths[i].fetch_add(1, AtomicOrdering::Relaxed); };
            let empty = |source, sorted| Csr { cols: cols.iter().copied().collect::<rerail_blocks::vector::Vector<_>>(), source, sorted, chain: None, lead: 0, composite: false, keyed: false, ordered: None, order: OnceLock::new(), block: None, then: None, hashed: OnceLock::new(), bits: OnceLock::new(), by_value: OnceLock::new(), filter: OnceLock::new(), seen: Default::default(), one: OnceLock::new(), grouped: OnceLock::new(), value_bits: Vec::new(), lazy: false, made: OnceLock::new() };
            let m = if cols.is_empty() {
                path(0); empty(false, false)
            } else if let Some(b) = self.block_index(cols, false) {
                path(1);
                // An index in the relation's block, which the device or an earlier probe built (decision 0478 R2).
                Csr { block: Some(b), ..empty(false, false) }
            } else if let Some(i) = self.chains.iter().position(|ix| ix.answers(cols)).filter(|_| !serving::unread(self, cols)) {
                path(2);
                Csr { chain: Some(i), ..empty(false, false) }
            } else if let Some(lead) = self.keyed.as_ref().and_then(|ky| cols.iter().position(|&x| x == ky.col)) {
                path(3);
                Csr { keyed: true, lead, ..empty(false, false) }
            } else if let (Some(v), [c]) = (&self.view, cols) && v.ids.is_none() && v.eqs.is_empty() && v.src.sorts_rows(v.cols[*c]) {
                path(4); empty(false, true)
            } else if let Some(v) = self.view.as_ref().filter(|v| v.ids.is_none() && v.eqs.is_empty())
                && let Some((ib, i)) = v.src.own_index(&cols.iter().map(|&c| v.cols[c]).collect::<Vec<_>>())
            {
                // A whole source held as one block relation to be probed so (`held`): its own index, found or
                // built there and shared with the device (decision 0325 step 5), not a host table or a lookup a probe.
                path(5); Csr { block: Some((ib, i)), ..empty(false, false) }
            } else if let (Some(v), [c]) = (&self.view, cols) && v.src.indexed(v.cols[*c]) && !v.src.sorts_rows(v.cols[*c]) {
                // (A source's lookup allocates each probe's rows; over a sorted source a filtered view builds its own.)
                path(6); empty(true, false)
            } else if let Some(v) = &self.view && cols.len() > 1 && v.ids.is_none() && v.eqs.is_empty() && v.src.composite() {
                // The source answers every key column at once (the reach index's bitmap test).
                path(7); Csr { composite: true, ..empty(false, false) }
            } else if let Some((lead, sorted)) = self.lead(cols) {
                // A key of several columns, one of them selective in the source's own index (a node column of
                // `inside_<set>`, `node`, `name`): its candidates, checked against the other keys by the step, not a
                // hash table of every row.
                path(8); Csr { lead, ..empty(!sorted, sorted) }
            } else if let Some((chain, lead)) = self.chain_lead(cols) {
                // The same for a derived relation: one of its key columns' own chains, kept from the waves that made
                // it, is selective, so no composite index is built.
                path(9); Csr { chain: Some(chain), lead, ..empty(false, false) }
            } else {
                // `RERAIL_KEY_PRINTS` (measurement aids): `off` probes the sorted order by its rows, `hash` builds the hash
                // table of before decision 0112's derived-input order.
                // 0: prints (the default), 1: `off`, 2: `hash`.
                let mode = rerail_prof::code_rule_dsl::logic::profile::setting(|| match std::env::var("RERAIL_KEY_PRINTS").as_deref() { Ok("off") => 1, Ok("hash") => 2, _ => 0 });
                if let Some(order) = self.view.is_none().then(|| self.lies_on(cols)).flatten() {
                    // Its rows lie in an order on the key's columns, recorded where they were made (`Sorted`, its
                    // block's known ranges): that order, its runs the rows in place (`Csr::runs`, `add_run_known`),
                    // nothing sorted and no index built. The classes ordered them; a reader's open orders none.
                    path(15); Csr { cols: order, ordered: Some(mode != 1), ..empty(false, false) }
                } else if mode == 0 && !self.base && let Some((form, _)) = { let p = serving::planned(self, cols); planned.set(p.map(|p| p.0)); p }
                    && matches!(form, crate::code_rule_dsl::logic::access::Form::Bitmaps | crate::code_rule_dsl::logic::access::Form::Order)
                    && (form != crate::code_rule_dsl::logic::access::Form::Order || serving::orders_arm() == 0)
                {
                    // The form the order planner chose for this read, made from the frozen rows (`serving::planned`):
                    // value bitmaps of every key column, or an order built ahead of the walk (E5, `Csr::runs`).
                    if form == crate::code_rule_dsl::logic::access::Form::Bitmaps {
                        path(16); self.bitmapped(cols, cols)
                    } else {
                        path(11); run_counts().orders_opened.fetch_add(1, AtomicOrdering::Relaxed);
                        Csr { ordered: Some(true), ..empty(false, false) }
                    }
                } else if mode == 0 && planned.get().is_none_or(|f| f == crate::code_rule_dsl::logic::access::Form::Block) && !access::is_ahead() && serving::planner_on() && cols.len() <= rerail_blocks::relation::MAX_KEY
                    && self.rows.in_one_block().is_some_and(|b| b.rows as usize == self.n)
                {
                    // A block hash index not built at freeze (no record of the read: an early chunk's; or planned so
                    // for a read some chunks make), made at its first probe (`Csr::block_of`), not at its open (P4).
                    path(10); Csr { lazy: true, ..empty(false, false) }
                } else if let Some(b) = self.block_index(cols, true).filter(|_| mode == 0) {
                    // A derived relation's rows in their block: its index built there, the one the device finds
                    // (decision 0478 step 5), not an order or table of its own.
                    if planned.get() == Some(crate::code_rule_dsl::logic::access::Form::Order) && serving::orders_arm() == 2 {
                        // `RERAIL_FORMS=orders-unread` (a measurement aid): the planned order built, as path 11 builds
                        // it, and dropped; the read by the block hash index.
                        let mut order = Index::printed_on(cols.iter().copied().collect(), cols.len());
                        order.add_run_known(&self.rows, self.k, 0, self.n, 0, &self.sorted);
                        std::hint::black_box(&order);
                    }
                    path(10); Csr { block: Some(b), ..empty(false, false) }
                } else if self.view.is_none() && mode != 2 {
                    // A derived relation's rows are its own: a sorted order on the key columns (dead rows are in
                    // it, as in a kept chain; readers skip them). Its probes give whole keys, so it keeps a print a
                    // row and a probe reads prints, not rows (`runs::print_span`).
                    // It is made on its first probe (`Csr::runs`), unless `RERAIL_LAZY_ORDERS=off` (a measurement aid).
                    path(11); let csr = Csr { ordered: Some(mode != 1), ..empty(false, false) };
                    run_counts().orders_opened.fetch_add(1, AtomicOrdering::Relaxed);
                    if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_LAZY_ORDERS").is_ok_and(|v| v == "off")) { csr.runs(self); }
                    csr
                } else if let Some(v) = self.view.as_ref().filter(|v| v.ids.is_none() && v.eqs.is_empty())
                    && let Some(ib) = v.src.in_block().filter(|ib| ib.rows as usize == v.src.len())
                    && let Some(i) = ib.own_index(&cols.iter().map(|&c| v.cols[c] as u16).collect::<Vec<_>>())
                {
                    // A whole source in one block relation: that relation's own index, found or built there.
                    path(12); Csr { block: Some((ib, i)), ..empty(false, false) }
                } else if let Some(b) = self.view_index(cols) {
                    // A view's key read once a row, its index built in a home of its own in a block (decision 0478 step
                    // 5e): the view's rows are the tape's, so the home holds none, only the index.
                    path(13);
                    Csr { block: Some(b), ..empty(false, false) }
                } else {
                    // A view of no rows: nothing to index. Any other has its index in a block (`view_index`).
                    assert_eq!(self.len(), 0, "a view's index in a block of its own: none could be made");
                    path(14);
                    empty(false, false)
                }
            };
            if env_set!("RERAIL_SPIKE_INDEX") {
                eprintln!("O125 index path={} base={} took {:.3} ms rows={} cols={cols:?} chain={} source={} sorted={} lead={} view={} of {:?}", took.get(), self.base, (thread_cpu() - c0) * 1e3, self.len(), m.chain.is_some(), m.source, m.sorted, m.lead, self.view.is_some(), self.view.as_ref().map(|v| (v.src.columns(), v.cols.clone())));
            }
            // A derived input's read by the form its open made (the run's profile): as the order planner planned it, or
            // today's shape where it had no record of the read; a wave's order planned and not written is today's shape.
            if self.view.is_none() && !self.base && !cols.is_empty() {
                let form = match took.get() {
                    15 => Some(crate::code_rule_dsl::logic::access::Form::InPlace),
                    10 => Some(crate::code_rule_dsl::logic::access::Form::Block),
                    11 => Some(crate::code_rule_dsl::logic::access::Form::Order),
                    16 => Some(crate::code_rule_dsl::logic::access::Form::Bitmaps),
                    2 => self.chains.iter().find(|ix| ix.answers(cols)).map(|ix| if ix.is_hashed() { crate::code_rule_dsl::logic::access::Form::WaveHashOrder } else { crate::code_rule_dsl::logic::access::Form::WaveOrder }),
                    _ => None,
                };
                serving::served(form, planned.get());
                // A form a reader's open builds (P4: built ahead of it, never at its open).
                if matches!(took.get(), 10 | 16) && !m.lazy {
                    let mask = cols.iter().fold(0u64, |m, &c| m | 1 << c);
                    let kept = match self.idx.try_lock() { Ok(idx) => if idx.contains_key(&mask) { "kept another order" } else { "none kept" }, Err(_) => "at its first open" };
                    let name = self.name.get().map_or("?", String::as_str);
                    let what = format!("{}, {}, {kept}, {} rows, at {:p}", if took.get() == 10 { "a block hash index" } else { "value bitmaps" }, serving::why_unbuilt(name, self.k, cols), self.len(), self as *const InRel);
                    access::built_at_open(name, cols, &what);
                }
            }
            if self.view.is_none() && crate::code_rule_dsl::logic::profile::on() {
                crate::code_rule_dsl::logic::profile::decision("a derived relation's index at a reader's open (relation: k, key, path)", || {
                    format!("{}: k {}, key {cols:?}, path {}", self.name.get().map_or("?", String::as_str), self.k, took.get())
                });
            }
            loaded(usize::from(!self.base), thread_cpu() - c0, 0);
            run_counts().index_path_ns[took.get()].fetch_add(((thread_cpu() - c0) * 1e9) as u64, AtomicOrdering::Relaxed);
            if env_set!("RDL_PROFILE") {
                eprintln!("      index on {cols:?} of {} rows in {:.1} ms", self.len(), t0.elapsed().as_secs_f64() * 1e3);
            }
            Arc::new(m)
        }
    }
}
// Input relations loaded for joins (`OnConn::inputs`), by spec, for the run that loaded them: the base relations are
// vtabs rebound per batch, so a load is not reused across runs (`forget_inputs`). A connection's, not its database's:
// connections on one database bind sources of their own (a run's chunks evaluating at once, decision 0254), and one's
// run must neither read nor drop another's. T cached them for its process, which ran one program over one facts file.

/// Drops the input relations loaded on `conn`'s database: a run starts over the relations bound now.
pub fn forget_inputs(conn: &Connection) {
    let path = conn_path(conn).to_string();
    let on = on(conn);
    let changing = on.changing.lock().clone();
    let Some(changing) = changing else {
        on.inputs.lock().clear();
        crate::code_rule_dsl::logic::profile::shared::<StoredTables>().0.lock().unwrap().retain(|(p, _), _| *p != path);
        return;
    };
    // Kept: base inputs (`b:` specs) that read none of the relations that change between runs; their rows and
    // indexes are the same in the next run. Derived inputs (`d:`, a SQL stratum's table) are made again.
    let reads_changing = |sel: &str| sel.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| changing.contains(w));
    on.inputs.lock().retain(|key, _| key.base && !reads_changing(&key.sql));
    crate::code_rule_dsl::logic::profile::shared::<StoredTables>().0.lock().unwrap().retain(|(p, table), _| *p != path || (!table.starts_with("main.") && !table.starts_with("temp.") && !reads_changing(table)));
}

// Relations whose rows change between the native runs on a connection (`OnConn::changing`, `keep_inputs`): while
// set, `forget_inputs` keeps every other base input loaded, with its indexes.

/// Runs on `conn` that read the same inputs but for `changing` (the bounded rounds: each round rebinds only its
/// `__prev` inputs) keep the others loaded; `None` ends it, and the next `forget_inputs` drops everything.
pub fn keep_inputs(conn: &Connection, changing: Option<std::collections::BTreeSet<String>>) {
    *on(conn).changing.lock() = changing;
}

/// An input from its spec's text (`<b|d|x>:<hex select>:<hex columns>:<types>`).
fn input(conn: &Connection, spec: &str, syms: &mut Interner) -> Result<Arc<InRel>> {
    input_of(conn, &spec::InputKey::parse(spec).map_err(err)?, syms)
}

/// The record of rows `0..n` of `rows` (`k` columns) as their loader wrote them, stated in order on every column: a
/// run where a row falls below the one before it (`Laid::stated`; the design "Planned Row Orders", step 4: every row
/// is recorded in an order).
fn stated_sorted(rows: &Rows, k: usize, n: usize) -> runs::Sorted {
    if k == 0 || n == 0 {
        return runs::Sorted::no_rows();
    }
    let laid = rerail_blocks::order::Laid::stated(n as u32, rerail_blocks::order::Order::every(k), &|r, c| rows.value(r, k, c));
    runs::Sorted::of_laid(&laid)
}

fn input_of(conn: impl Scoped, spec: &spec::InputKey, syms: &mut Interner) -> Result<Arc<InRel>> {
    let conn = conn.db();
    let on = on(conn);
    if let Some(r) = on.inputs.lock().get(spec) { return Ok(r.clone()); }
    let keep = |rel: &Arc<InRel>| { on.inputs.lock().insert(spec.clone(), rel.clone()); };
    let _load = crate::code_rule_dsl::logic::profile::span(|| "open: input load".into());
    let base = spec.base;
    let (table, cols, types) = (&spec.sql, &spec.cols, spec.types.as_bytes());
    let (t0, c0) = (Instant::now(), thread_cpu());
    // A stored table holds symbols as atoms (integers), so any column types read in place there.
    if base && (types.iter().all(|&t| t == b'i') || !table.starts_with("main."))
        && let Some(view) = view(conn, table, cols) {
            // A held relation bound whole (an export the chunks handed on): its rows bound where they lie, as the
            // relation's own, not read a value at a time through its source.
            if view.ids.is_none() && view.eqs.is_empty() && view.cols.iter().enumerate().all(|(i, &c)| i == c)
                && let Some(held) = held_rel(view.src.as_ref(), types.len())
            {
                // Another name of the same held rows (decision 0611: an export read as the export of its source) is
                // that one's relation, not a second one over the same parts.
                let parts = |r: &InRel| r.rows.parts().map(|p| std::ptr::from_ref(p.rel()) as usize).collect::<Vec<_>>();
                let mine = parts(held);
                let same = on.inputs.lock().values().find(|r| r.view.is_none() && r.base == base && r.types == types && r.n == held.n && r.dead == held.dead && parts(r) == mine).cloned();
                if let Some(rel) = same {
                    loaded(0, thread_cpu() - c0, 0);
                    keep(&rel);
                    return Ok(rel);
                }
                let rel = Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k: held.k, n: held.n, rows: held.rows.clone(), view: None, base, types: types.to_vec(), stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: held.sorted.clone(), sketches: Vec::new(), serves: Vec::new(), dead: held.dead.clone(), ndead: held.ndead, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None });
                loaded(0, thread_cpu() - c0, 0);
                let _ = rel.name.set(table.clone());
                // Held rows bound here are frozen here: the forms its recorded reads were planned (P4).
                if !base {
                    serving::build_at_freeze(std::slice::from_ref(&rel));
                }
                keep(&rel);
                return Ok(rel);
            }
            // A filtered view's rows are counted on its first scan (`InRel::len`), not here.
            let n = 0;
            let rel = Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k: types.len(), n, rows: Rows::new(types.len()), view: Some(view), base, types: types.to_vec(), stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted: runs::Sorted::no_rows(), sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None });
            loaded(0, thread_cpu() - c0, 0);
            let _ = rel.name.set(table.clone());
            if env_set!("RDL_PROFILE") {
                eprintln!("      view of {n} rows in {:.1} ms: SELECT {cols} FROM {table}", t0.elapsed().as_secs_f64() * 1e3);
            }
            keep(&rel);
            return Ok(rel);
        }
    let mut st = conn.sql()?.prepare(&format!("SELECT {cols} FROM {}", crate::code_rule_dsl::logic::sql::table(table)))?;
    let mut q = st.query([])?;
    let (mut rows, mut n) = (Vector::new(), 0);
    while let Some(r) = q.next()? {
        for (i, &t) in types.iter().enumerate() { rows.push(read_value(r.get_ref(i)?, t, syms).map_err(|e| err(format!("{table}: {e}")))?); }
        n += 1;
    }
    // Its rows in an order (the design "Planned Row Orders", step 4): as the table gave them where they lie in order on
    // every column, else written so, the loader's sort, counted by its table.
    let k = types.len();
    let mut rows = rows;
    if k > 0 && n > 1 && rows.chunks_exact(k).zip(rows.chunks_exact(k).skip(1)).any(|(a, b)| a > b) {
        let mut sorted: Vec<&[i64]> = rows.chunks_exact(k).collect();
        sorted.sort_unstable();
        crate::code_rule_dsl::prof::count("input load: rows written sorted (a table in no order)", n);
        crate::code_rule_dsl::prof::count_named_args(format_args!("input load: rows written sorted, of {table}"), n);
        rows = sorted.into_iter().flatten().copied().collect();
    }
    let sorted = if k > 0 && n > 0 { runs::Sorted::whole(n as u32, &(0..k).collect::<Vec<_>>()) } else { runs::Sorted::no_rows() };
    let rel = Arc::new(InRel { vers: Default::default(), viewed: false, keyed: None, k: types.len(), n, rows: Rows::frozen(types.len(), rows, n), view: None, base, types: types.to_vec(), stored: 0, idx: Mutex::new(HashMap::default()), chains: Vec::new(), sorted, sketches: Vec::new(), serves: Vec::new(), dead: crate::code_rule_dsl::facts::rows::vector_in(None, 0), ndead: 0, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: crate::code_rule_dsl::facts::rows::vector_in(None, 0), stats: None });
    loaded(usize::from(!base), thread_cpu() - c0, rel.len() as u64);
    if env_set!("RDL_PROFILE") {
        eprintln!("      input {} rows in {:.1} ms: SELECT {cols} FROM {table}", rel.len(), t0.elapsed().as_secs_f64() * 1e3);
    }
    // A relation the SQL derived is frozen at its load: named, so its reads are recorded (`serving::note`), and the
    // forms they were planned built (P4).
    if !base {
        let _ = rel.name.set(table.clone());
        serving::build_at_freeze(std::slice::from_ref(&rel));
    }
    keep(&rel);
    Ok(rel)
}

/// The rows of `sql`, `SELECT <cols> FROM main.<input>[ WHERE …]` over a bound input, read from the input where it is
/// held (`view`), each cell as SQL reads it (`read_value`). `None` for any other query.
fn bound_rows(conn: impl Scoped, sql: &str, types: &[u8], syms: &mut Interner) -> Result<Option<Vec<Vector<i64>>>> {
    let conn = conn.db();
    let Some((cols, table)) = sql.strip_prefix("SELECT ").and_then(|s| s.split_once(" FROM ")) else { return Ok(None) };
    let Some(v) = table.starts_with("main.").then(|| view(conn, table, cols)).flatten() else { return Ok(None) };
    let ids: Box<dyn Iterator<Item = usize>> = match v.ids() { Some(ids) => Box::new(ids.iter().map(|&r| r as usize)), None => Box::new(0..v.src.len()) };
    let mut rows = Vec::with_capacity(v.len());
    for r in ids {
        let mut row = Vector::with_capacity(types.len());
        for (&c, &t) in v.cols.iter().zip(types) {
            row.push(read_value(ValueRef::from(&v.src.cell(r, c)), t, syms).map_err(|e| err(format!("{table}: {e}")))?);
        }
        rows.push(row);
    }
    Ok(Some(rows))
}

/// The paths of the documents of the batch bound on `conn` (its `node`, `child` or `doc` source's): none where no
/// batch is bound.
fn batch_paths(conn: impl Scoped) -> Vec<String> {
    use crate::code_rule_dsl::facts::vtab::syntax::PythonBatch as _;
    let conn = conn.db();
    ["node", "child", "doc"]
        .iter()
        .find_map(|n| crate::code_rule_dsl::facts::vtab::bound_source(conn, n).and_then(|s| s.python_batch()))
        .map(|b| (0..b.docs.len()).map(|i| b.docs.path(i).to_owned()).collect())
        .unwrap_or_default()
}

/// A base input over a bound vtab, read in place: `main.<table>` with `<col> = <int>` filters (joined by AND), its
/// columns named. `None` when the table is not a bound source or the select is another shape (it is copied then).
fn view(conn: impl Scoped, table: &str, cols: &str) -> Option<View> {
    let conn = conn.db();
    let (schema, rest) = table.split_once('.')?;
    let (name, filters) = match rest.split_once(" WHERE ") { Some((n, f)) => (n, Some(f)), None => (rest, None) };
    // The name as the statement writes it: a relation named like a SQLite keyword is quoted (`main."plan"`,
    // `sql::ident`), and is bound by its own name (O-pse-alone-strict).
    let name = &*crate::code_rule_dsl::logic::sql::unquote(name);
    let src = if schema == "main" {
        crate::code_rule_dsl::facts::vtab::bound_source(conn, name)?
    } else {
        // The columns read and those filtered.
        let filtered = filters.into_iter().flat_map(|f| f.split(" AND ")).filter_map(|f| f.split_once(" = ").map(|(c, _)| c));
        let need: Vec<&str> = cols.split(',').filter(|c| c.trim() != "1").chain(filtered).collect();
        stored_table(conn.sql().ok()?, schema, name, &need)?
    };
    let src=src.frozen().unwrap_or(src);
    // Its columns as its table names them (`vtab::named`): a relation handed on as `c0`, `c1` under a base one's name
    // (`value`) is read by the base names, as its statements write them.
    let names = if schema == "main" { crate::code_rule_dsl::facts::vtab::named(name, src.as_ref()) } else { src.columns() };
    let column = |c: &str| names.iter().position(|n| n == c.trim());
    // `SELECT 1`: whether rows are there (a gate's `done_N(0)`), no columns read.
    let cols: Vector<usize> = if cols.trim() == "1" { rerail_blocks::vector::Vector::new() } else { cols.split(',').map(column).collect::<Option<_>>()? };
    let mut eqs = Vec::new();
    for f in filters.map(|f| f.split(" AND ").collect::<Vec<_>>()).unwrap_or_default() {
        let (c, v) = f.split_once(" = ")?;
        eqs.push((column(c)?, v.trim().parse::<i64>().ok()?));
    }
    // A filtered view's rows are found on its first scan (`View::ids`).
    let ids = (!eqs.is_empty()).then(OnceLock::new);
    Some(View { src, cols, ids, eqs, of: Some(Arc::from(name)), orders: OnceLock::new() })
}

/// A table of integer columns in an attached schema (the cross-file pass's `x`), read in place: the columns an input
/// reads are loaded by one statement the first time any input of the run needs them (a table scan, `NOT INDEXED`,
/// so every column is in the table's row order), and every filtered or projected input over it is then a view
/// (`View`). A column's index is built on its first lookup. A table holding a non-integer value is not one.
struct Stored {
    columns: Vec<String>,
    n: std::sync::OnceLock<usize>,
    values: Vec<std::sync::OnceLock<Vector<i64>>>,
    /// Each column's rows ordered by value, with its distinct values and where each one's run starts (`Sorted`).
    index: Vec<std::sync::OnceLock<Sorted>>,
    /// Each column's count of distinct values, from its index (for SQL's estimates).
    distinct: Vec<std::sync::OnceLock<usize>>,
    /// Lexicographic orders over several columns, built on a first `lookup_all` over them (4 bytes a row each;
    /// the table never changes, so an order costs no insert). One serves every search whose columns are its prefix.
    orders: Mutex<Vec<(Vector<usize>, Arc<Vector<u32>>)>>,
    /// Whether each column is in row order (a table's column read in its order): its probes are ranges found by a
    /// search of the column (`sorted_range`), its distinct values counted along it; no `Sorted` is built for it.
    in_order: Vec<std::sync::OnceLock<bool>>,
}
impl Stored {
    fn new(columns: Vec<String>, values: Vec<std::sync::OnceLock<Vector<i64>>>) -> Self {
        let k = columns.len();
        Stored { columns, n: std::sync::OnceLock::new(), values, index: (0..k).map(|_| std::sync::OnceLock::new()).collect(), distinct: (0..k).map(|_| std::sync::OnceLock::new()).collect(), orders: Mutex::default(), in_order: (0..k).map(|_| std::sync::OnceLock::new()).collect() }
    }
    fn distinct(&self, c: usize) -> usize {
        *self.distinct[c].get_or_init(|| {
            if self.in_order(c) {
                let col = self.col(c);
                (1 + (1..col.len()).filter(|&i| col[i] != col[i - 1]).count()).min(col.len()).max(1)
            } else {
                self.sorted(c).keys.len().max(1)
            }
        })
    }
    /// Whether column `c` is held and in row order (`in_order`).
    fn in_order(&self, c: usize) -> bool {
        self.values[c].get().is_some() && *self.in_order[c].get_or_init(|| self.col(c).is_sorted())
    }
    /// Column `c`'s rows whose value is `v`, the column in row order: two searches of the column.
    fn range_of(&self, c: usize, v: i64) -> std::ops::Range<u32> {
        let col = self.col(c);
        col.partition_point(|&x| x < v) as u32..col.partition_point(|&x| x <= v) as u32
    }
    /// An order whose leading columns are exactly `cols` (as a set), built most selective column first.
    fn order(&self, cols: &[usize]) -> (Vector<usize>, Arc<Vector<u32>>) {
        let mut orders = self.orders.lock().unwrap();
        let fits = |o: &[usize]| o.len() >= cols.len() && { let mut p = o[..cols.len()].to_vec(); p.sort_unstable(); p == cols };
        if let Some((o, ids)) = orders.iter().find(|(o, _)| fits(o)) { return (o.clone(), Arc::clone(ids)); }
        let mut by: Vector<usize> = cols.iter().copied().collect();
        by.sort_by_key(|&c| std::cmp::Reverse(self.distinct(c)));
        let cols_v: Vec<&[i64]> = by.iter().map(|&c| self.col(c)).collect();
        let mut ids: Vector<u32> = (0..self.n.get().copied().unwrap_or(0) as u32).collect();
        ids.sort_by(|&a, &b| cols_v.iter().map(|v| v[a as usize].cmp(&v[b as usize])).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
        let ids = Arc::new(ids);
        orders.push((by.clone(), Arc::clone(&ids)));
        (by, ids)
    }
    fn col(&self, c: usize) -> &[i64] { self.values[c].get().map_or(&[], |v| v.as_slice()) }
    /// Column `c`'s rows ordered by value (4 bytes a row, no allocation per key); a value's rows are one run.
    fn index(&self, c: usize) -> &[u32] {
        &self.sorted(c).ids
    }
    fn sorted(&self, c: usize) -> &Sorted {
        self.index[c].get_or_init(|| {
            let _s = crate::code_rule_dsl::logic::profile::span(|| format!("sort a stored column ({} rows)", self.col(c).len()));
            Sorted::of(self.col(c))
        })
    }
    /// The rows whose column `c` is `v`: a search of the column's distinct values (contiguous, one per value), not of
    /// its rows through their ids (a cache miss a step).
    fn rows_of(&self, c: usize, v: i64) -> &[u32] {
        let s = self.sorted(c);
        match s.keys.binary_search(&v) {
            Ok(i) => &s.ids[s.starts[i] as usize..s.starts[i + 1] as usize],
            Err(_) => &[],
        }
    }
    /// Loads the columns among `need` not yet loaded, in one statement. False if one holds a non-integer value.
    fn load(&self, conn: &Connection, table: &str, need: &[usize]) -> bool {
        let missing: Vector<usize> = need.iter().copied().filter(|&c| self.values[c].get().is_none()).collect::<std::collections::BTreeSet<_>>().into_iter().collect();
        if missing.is_empty() { return true; }
        let names: Vec<&str> = missing.iter().map(|&c| self.columns[c].as_str()).collect();
        let read = || -> rusqlite::Result<Option<Vec<Vector<i64>>>> {
            // Its rows in an order (the design "Planned Row Orders", step 4): its loader writes them in order on every
            // column, each load in the same order, its sort counted.
            let every: Vec<String> = self.columns.iter().map(|c| crate::code_rule_dsl::logic::sql::ident(c).into_owned()).collect();
            let mut st = conn.prepare(&format!("SELECT {} FROM {} ORDER BY {}", names.join(", "), crate::code_rule_dsl::logic::sql::table(table), every.join(", ")))?;
            let mut values = vec![Vector::new(); missing.len()];
            let mut q = st.query([])?;
            while let Some(r) = q.next()? {
                for (i, v) in values.iter_mut().enumerate() {
                    match r.get_ref(i)? { ValueRef::Integer(x) => v.push(x), _ => return Ok(None) }
                }
            }
            drop(q);
            charge(Unit::VmStep, st.get_status(rusqlite::StatementStatus::VmStep) as u64);
            Ok(Some(values))
        };
        let Ok(Some(values)) = read() else { return false };
        crate::code_rule_dsl::prof::count("input load: a stored table's rows written sorted by its loader", values.first().map_or(0, |v| v.len()));
        for (c, v) in missing.into_iter().zip(values) {
            let _ = self.n.set(v.len());
            let _ = self.values[c].set(v);
        }
        true
    }
}
/// A column's rows ordered by value (`ids`, in row order within a value), its distinct values ascending (`keys`), and
/// where each value's run of `ids` starts (`starts`, one more than `keys`: the last is the row count). 4 bytes a row
/// and 12 a distinct value.
struct Sorted { ids: Vector<u32>, keys: Vector<i64>, starts: Vector<u32> }
impl Sorted {
    fn of(col: &[i64]) -> Sorted {
        charge(Unit::IndexEntry, col.len() as u64);
        // In each case the rows of a value are in row order, as a stable sort by value leaves them.
        // A column already in order (a node column of rows in document order): its runs, nothing sorted.
        if col.is_sorted() {
            let (mut keys, mut starts) = (Vector::new(), Vector::new());
            for (i, &v) in col.iter().enumerate() {
                if keys.last() != Some(&v) {
                    keys.push(v);
                    starts.push(i as u32);
                }
            }
            starts.push(col.len() as u32);
            return Sorted { ids: (0..col.len() as u32).collect(), keys, starts };
        }
        // Few values (a kind, a name): counted, the values alone sorted, and each row placed at its value's next slot.
        let mut counts: rustc_hash::FxHashMap<i64, u32> = rustc_hash::FxHashMap::default();
        let few = col.len() / 8;
        for &v in col {
            *counts.entry(v).or_default() += 1;
            if counts.len() > few {
                break;
            }
        }
        if counts.len() <= few {
            let mut keys: Vector<i64> = counts.keys().copied().collect();
            keys.sort_unstable();
            let mut starts = rerail_blocks::vector::Vector::with_capacity(keys.len() + 1);
            let mut at = 0u32;
            for k in &keys {
                starts.push(at);
                let n = counts[k];
                // The value's next slot, counted up from its start as its rows are placed.
                counts.insert(*k, at);
                at += n;
            }
            starts.push(at);
            let mut ids = rerail_blocks::vector![0u32; col.len()];
            for (r, v) in col.iter().enumerate() {
                let slot = counts.get_mut(v).expect("counted");
                ids[*slot as usize] = r as u32;
                *slot += 1;
            }
            return Sorted { ids, keys, starts };
        }
        // Sorted as (value, row) pairs in place: the same order as rows sorted stably by value, without reading a
        // value through its row id at each comparison.
        let mut pairs: Vec<(i64, u32)> = col.iter().enumerate().map(|(r, &v)| (v, r as u32)).collect();
        pairs.sort_unstable();
        let mut keys = rerail_blocks::vector::Vector::new();
        let mut starts = rerail_blocks::vector::Vector::new();
        for (i, &(v, _)) in pairs.iter().enumerate() {
            if keys.last() != Some(&v) {
                keys.push(v);
                starts.push(i as u32);
            }
        }
        starts.push(pairs.len() as u32);
        Sorted { ids: pairs.into_iter().map(|(_, r)| r).collect(), keys, starts }
    }
}
impl crate::code_rule_dsl::facts::vtab::Source for Stored {
    fn as_any(&self) -> Option<&dyn std::any::Any> { Some(self) }
    /// Its rows as its loader wrote them (`load`): in order on every column.
    fn laid(&self) -> rerail_blocks::order::Laid {
        rerail_blocks::order::Laid::one(self.len() as u32, rerail_blocks::order::Order::every(self.columns.len()))
    }
    fn columns(&self) -> Vec<String> { self.columns.clone() }
    fn len(&self) -> usize { self.n.get().copied().unwrap_or(0) }
    fn estimated_matches(&self, c: usize, batch: bool) -> usize {
        let one = self.len().div_ceil(self.distinct(c).max(1));
        if batch { one * 8 } else { one }
    }
    fn composite(&self) -> bool { true }
    fn lookup_all(&self, equal: &[(usize, i64)]) -> Option<rerail_blocks::vector::Vector<usize>> {
        // Omitted columns read as zero, just as `value` does. They have no array to sort or probe.
        // Remove their satisfied predicates before using an order over the columns that are held.
        if equal.iter().any(|&(c, _)| self.values[c].get().is_none()) {
            if equal.iter().any(|&(c, v)| self.values[c].get().is_none() && v != 0) {
                return Some(rerail_blocks::vector::Vector::new());
            }
            let held: Vec<_> = equal.iter().copied().filter(|&(c, _)| self.values[c].get().is_some()).collect();
            return self.lookup_all(&held);
        }
        if equal.is_empty() {
            return Some((0..self.len()).collect());
        }
        let cols: Vector<usize> = equal.iter().map(|e| e.0).collect();
        let (on, order) = self.order(&cols);
        let by: Vec<(&[i64], i64)> = on[..cols.len()].iter().map(|&c| (self.col(c), equal.iter().find(|e| e.0 == c).map_or(0, |e| e.1))).collect();
        let cmp = |r: u32| by.iter().map(|&(v, x)| v[r as usize].cmp(&x)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal);
        let lo = order.partition_point(|&r| cmp(r).is_lt());
        let hi = order.partition_point(|&r| cmp(r).is_le());
        let mut out: rerail_blocks::vector::Vector<usize> = order[lo..hi.max(lo)].iter().map(|&r| r as usize).collect();
        out.sort_unstable();
        Some(out)
    }
    /// For SQL over its vtab and a view's constant filters (`lookup`); a join probes the sorted index in place
    /// (`sorted_rows`), or builds its own over a filtered view.
    fn indexed(&self, _: usize) -> bool { true }
    fn lookup(&self, c: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        if self.values[c].get().is_none() {
            return Some(if values.contains(&0) { (0..self.len()).collect() } else { rerail_blocks::vector::Vector::new() });
        }
        let mut out: rerail_blocks::vector::Vector<usize> = if self.in_order(c) {
            values.iter().flat_map(|&v| self.range_of(c, v).map(|r| r as usize)).collect()
        } else {
            values.iter().flat_map(|&v| self.rows_of(c, v).iter().map(|&r| r as usize)).collect()
        };
        out.sort_unstable();
        Some(out)
    }
    /// A column held nowhere (no rule names it, `columns_source`) reads as 0.
    fn value(&self, row: usize, c: usize) -> i64 { self.col(c).get(row).copied().unwrap_or(0) }
    fn sorted_rows(&self, c: usize, v: i64) -> Option<&[u32]> { self.values[c].get().map(|_| self.rows_of(c, v)) }
    fn sorted_range(&self, c: usize, v: i64) -> Option<std::ops::Range<u32>> { self.in_order(c).then(|| self.range_of(c, v)) }
    fn sorts_rows(&self, c: usize) -> bool { self.values[c].get().is_some() }
}
/// A relation held in memory as columns (`None`: a column no rule reads, which reads as 0), read in place: a
/// probe on a column is a slice of its sorted index, built on first use. Its holder gives its rows in `order`, a run
/// at a time (`Held::new`).
pub fn columns_source(columns: Vec<String>, values: Vec<Option<Vector<i64>>>, order: rerail_blocks::order::Order) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
    Arc::new(held::Held::new(columns, values, order, None))
}
/// `columns_source`, its statistics given (kept by delta, decision 0096): read as they are, never measured.
pub fn columns_source_measured(columns: Vec<String>, values: Vec<Option<Vector<i64>>>, order: rerail_blocks::order::Order, statistics: Vec<(String, i64, i64, i64, i64)>) -> Arc<dyn crate::code_rule_dsl::facts::vtab::Source> {
    Arc::new(held::Held::new(columns, values, order, Some(statistics)))
}
/// The table `schema.name` read once into memory, every column (`None`: not a table of integers).
pub fn table_source(conn: &Connection, schema: &str, name: &str) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    let columns: Vec<String> = conn.prepare(&format!("SELECT * FROM {schema}.{}", crate::code_rule_dsl::logic::sql::ident(name))).ok()?.column_names().map(str::to_owned).collect();
    let need: Vec<&str> = columns.iter().map(String::as_str).collect();
    stored_table(conn, schema, name, &need)
}
/// The stored tables read this run, by database and `schema.table` (dropped with the inputs, `forget_inputs`).
#[derive(Default)]
struct StoredTables(Mutex<HashMap<(String, String), Option<Arc<Stored>>>>);
/// The stored table `schema.name` with the columns named in `need` loaded (`None`: not one, or not integers).
fn stored_table(conn: &Connection, schema: &str, name: &str, need: &[&str]) -> Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Source>> {
    if schema == "temp" || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') { return None; }
    let key = (conn_path(conn).to_string(), format!("{schema}.{name}"));
    let held_ = crate::code_rule_dsl::logic::profile::shared::<StoredTables>();
    let t = held_.0.lock().unwrap().get(&key).cloned();
    let t = match t {
        Some(t) => t?,
        None => {
            // The columns' names, from the statement (prepared, not run).
            let columns: Vec<String> = conn.prepare(&format!("SELECT * FROM {schema}.{}", crate::code_rule_dsl::logic::sql::ident(name))).ok()?.column_names().map(str::to_owned).collect();
            let k = columns.len();
            let t = Arc::new(Stored::new(columns, (0..k).map(|_| std::sync::OnceLock::new()).collect()));
            crate::code_rule_dsl::logic::profile::shared::<StoredTables>().0.lock().unwrap().insert(key.clone(), Some(t.clone()));
            t
        }
    };
    let need: Vector<usize> = need.iter().map(|c| t.columns.iter().position(|n| n == c.trim())).collect::<Option<_>>()?;
    if !t.load(conn, &format!("{schema}.{name}"), &need) {
        crate::code_rule_dsl::logic::profile::shared::<StoredTables>().0.lock().unwrap().insert(key, None);
        return None;
    }
    Some(t as Arc<dyn crate::code_rule_dsl::facts::vtab::Source>)
}

pub use steps::{ArchivedMulti as Multi, ArchivedPlan as Plan, ArchivedSrc as Src, ArchivedStep as Step, Edit, Key};

/// t50 step 7: a split whose second part a later step requires to hold no "." (`split_dot`'s `!contains(x, ".")`) is
/// the split at the last "." (`Step::Split::last`): one split a row in place of one at every ".", and the test, true
/// by construction, is unused. The rows that go on are the same whoever else reads the part (`rf_via_import`'s
/// `$q = @cat($m, $x), @contains($x, ".") = 0, rf_imported($m, $x, $t)`: 76 splits of 22 names, 22 passing) or holds
/// it (the head). Where the part is read nowhere else it is not interned either (`probes`), so a walk up a dotted
/// name's prefixes makes no symbol a step but the prefix its row holds. The edits, on the plan's view (`steps::Edit`).
fn last_splits(steps: &[Step], is_dot: impl Fn(i64) -> bool) -> Vec<Edit> {
    let mut edits = Vec::new();
    for (i, st) in steps.iter().enumerate() {
        let Step::Split { b: Some(sb), last: false, .. } = st else { continue };
        let sb = *sb;
        let test = (i + 1..steps.len()).find(|&j| matches!(&steps[j], Step::Test { op, s: Key::Slot(s), p: Key::Const(dot), want: false, .. }
            if op.as_str() == "contains" && *s == sb && is_dot(*dot)));
        let Some(j) = test else { continue };
        edits.push(Edit::Last(i));
        edits.push(Edit::Unused(j, crate::code_rule_dsl::logic::analysis::Decision::new(true, "a split at its last \".\" leaves none in its second part")));
    }
    edits
}

/// A text's parts as `str_concat` steps made it (`made`: each slot a concatenation bound or tested before), the empty
/// constants (`is_empty`) left out: a slot no concatenation made is its own part.
fn concat_parts_of(k: Key, made: &HashMap<usize, Vec<Key>>, is_empty: &impl Fn(i64) -> bool) -> Vec<Key> {
    match k {
        Key::Slot(x) => made.get(&x).cloned().unwrap_or_else(|| vec![k]),
        Key::Const(c) if is_empty(c) => Vec::new(),
        Key::Const(_) => vec![k],
    }
}

/// The concatenation inverses (`simplify::ConcatInverses`) a plan reaches with their part bound: `$x =
/// @str_between($v, before, after)` tested where `$v` is the concatenation of `before`, `$x` and `after`, as a
/// `str_concat` step before it bound or tested it. It holds of every row there, by construction (the inverse is for
/// the plan that reaches `$v` first), and is unused. Each one read the text it tests as a whole, two per dotted name:
/// `rf_method`, `rf_super_method` and `reach_edges` had no device form for it, and the CPU walk spent about a quarter
/// of its time a row on them (2026-11-29). The edits, on the plan's view (`steps::Edit`).
fn implied_inverses(steps: &[Step], is_empty: impl Fn(i64) -> bool) -> Vec<Edit> {
    let mut made: HashMap<usize, Vec<Key>> = HashMap::default();
    let mut edits = Vec::new();
    for (i, st) in steps.iter().enumerate() {
        // A concatenation step of the plan's own (`Step::Cat`), as a `str_concat` call is.
        if let Step::Cat { a, b, out, bind: true } = st {
            let mut parts = concat_parts_of(*a, &made, &is_empty);
            parts.extend(concat_parts_of(*b, &made, &is_empty));
            made.insert(*out, parts);
            continue;
        }
        let Step::Func { name, args, out, bind, .. } = st else { continue };
        match (name.as_str(), &args[..]) {
            ("str_concat", [a, b]) => {
                let mut parts = concat_parts_of(*a, &made, &is_empty);
                parts.extend(concat_parts_of(*b, &made, &is_empty));
                made.insert(*out, parts);
            }
            ("str_between", [Key::Slot(v), before, after]) if !*bind => {
                let Some(whole) = made.get(v) else { continue };
                let mut parts = concat_parts_of(*before, &made, &is_empty);
                parts.push(Key::Slot(*out));
                parts.extend(concat_parts_of(*after, &made, &is_empty));
                if parts == *whole {
                    edits.push(Edit::Unused(i, crate::code_rule_dsl::logic::analysis::Decision::new(true, "a concatenation's inverse tested where the concatenation of its part made the text")));
                }
            }
            _ => {}
        }
    }
    edits
}

/// Whether every rule of `rules` (a head's) makes the same row of constants: a round's rows are then one row
/// (`DedupFacts::at_most_one`, decision 0747 step 5).
pub fn one_row_of_constants<'a>(mut rules: impl Iterator<Item = &'a JoinRule>) -> bool {
    let Some(first) = rules.next() else { return false };
    let consts = |j: &JoinRule| j.out.iter().map(|t| match t {
        Term::Const(c) => Some(*c),
        _ => None,
    }).collect::<Option<Vec<i64>>>();
    let Some(row) = consts(first) else { return false };
    rules.all(|j| consts(j).as_ref() == Some(&row))
}

/// Whether rule `j` makes each of its head's rows once in a round (decision 0747, step 5: `Proven`). Sound, not
/// complete: each step makes at most one binding of each it is given, and two bindings differ in a head column. So an
/// atom reads a relation of distinct rows, the component's own (a set head's, or a lattice's by its key), each of its
/// columns a key, a slot it binds or a test against one, and every slot it binds a head column's; a step past atoms
/// filters or computes one value (a split, a row a part, does not). An input is not taken for distinct: a table's rows
/// are read as SQL keeps them (`input_of`), and a view's are a projection of its source, either of which may repeat a
/// row.
pub fn makes_distinct_rows(j: &JoinRule, store: &Store) -> bool {
    let head: std::collections::HashSet<usize> = j.out.iter().filter_map(|t| match *t {
        Term::Slot(s) => Some(s),
        _ => None,
    }).collect();
    j.steps.iter().all(|st| match st {
        Step::Atom { neg: true, .. } => true,
        Step::Atom { src, keys, binds, tests, .. } => {
            let k = match src {
                Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r as usize].k,
                Src::In(..) => return false,
            };
            let mut read = vec![false; k];
            for &(c, _) in keys.iter() {
                read.get_mut(c as usize).map(|r| *r = true);
            }
            for &(c, s) in binds.iter() {
                if !head.contains(&(s as usize)) {
                    return false;
                }
                read.get_mut(c as usize).map(|r| *r = true);
            }
            // A test's column equal to one read.
            for &(a, b) in tests.iter() {
                let (a, b) = (a as usize, b as usize);
                if read.get(a).copied().unwrap_or(false) || read.get(b).copied().unwrap_or(false) {
                    read.get_mut(a).map(|r| *r = true);
                    read.get_mut(b).map(|r| *r = true);
                }
            }
            read.iter().all(|&r| r)
        }
        Step::Split { .. } => false,
        _ => true,
    })
}

/// Each head's dedup method on the CPU (decision 0747), from its probes' facts: one probe into it whose rule makes
/// each row once, `Proven`; every probe a row of the same constants, `One`; else one table. A head held as bits or
/// packed into a key is the device's; the CPU keeps its table for those (`Whole`).
fn dedup_methods(probes: &[ProbeRule], store: &Store) -> Vec<(usize, rerail_join_classes::dedup::DedupMethod)> {
    use rerail_join_classes::dedup::{DedupFacts, DedupMethod, choose};
    let mut heads: Vec<usize> = probes.iter().map(|p| p.head).collect();
    heads.sort_unstable();
    heads.dedup();
    heads.into_iter().map(|h| {
        let into: Vec<&ProbeRule> = probes.iter().filter(|p| p.head == h).collect();
        let joins: Option<Vec<&JoinRule>> = into.iter().map(|p| match &p.body {
            Body::Join(j) => Some(&**j),
            _ => None,
        }).collect();
        let facts = match joins {
            Some(js) => DedupFacts {
                at_most_one: one_row_of_constants(js.iter().copied()),
                proven: js.len() == 1 && makes_distinct_rows(js[0], store),
                ..DedupFacts::default()
            },
            None => DedupFacts::default(),
        };
        let method = match choose(&facts).method {
            DedupMethod::BitmapSort => DedupMethod::Whole,
            m => m,
        };
        (h, method)
    }).collect()
}

/// A native join: its plan, in a section (`steps::Plan`), and what its walks count and keep as they run.
/// `counts`: per step, the bindings that entered it and those it passed on, since `set_fixpoint_steps` last read
/// them: the observed fanout of each step, which replanning uses in place of the estimate.
/// `forms`: per step, its count-table form's state (`table`).
pub struct JoinRule {
    pub plan: Section<steps::Plan>,
    pub counts: Vector<[Count; 2]>,
    // copy: not block data: per step, its count table's run state (flags, the table once built), no plan data.
    forms: Vec<table::StepForm>,
    /// Rows passed over by a factored step (`factored`): counted in `counts` as joined, not walked.
    pub passed_over: Count,
    /// Runs of its join class (`class_site`), in place of its walk or checked beside it: taken with `class_runs`.
    pub class_runs: Count,
    /// The work its class's runs in place of its walk did (`class_site::class_work`, decision 0206's budget spent):
    /// taken with `class_work`.
    pub class_work: Count,
    /// Whether a run of its join class did its work in place of its walk (`class_site::run`): its reads priced at the
    /// class's prices (`serving::note`). Never taken.
    pub classed: Count,
    /// Profiled: per step, and last the head's rows made, the CPU nanoseconds its walks spent there, the source's
    /// lookups included (`StepClock`); added as `counts` are, and taken with them.
    pub step_ns: Vector<Count>,
    /// Profiled: per step, its `Rows::each` calls' shapes (`SHAPES`), taken with `step_ns` (`step_cpu`).
    pub shapes: Vector<[Count; SHAPES]>,
    /// Profiled: per step, its lookups (`LOOKUPS`), taken with `step_ns` (`step_profile`).
    pub step_lookups: Vector<[Count; LOOKUPS]>,
    /// Profiled: its last class run's parts, each its name, first step and steps (`step_profile`).
    pub class_parts: std::sync::Mutex<Vec<(&'static str, usize, usize)>>,
    /// Profiled, classes on: why its last run walked, where it did (`step_profile`).
    pub walk_why: std::sync::Mutex<Option<&'static str>>,
    /// Profiled: its id in the CPU sampler's words (`rerail_prof::work::join`), its steps named as `shape_key` names
    /// them; made at its first profiled walk.
    pub work_id: OnceLock<u16>,
    /// The rows the planner expects after each plan step, every row walked (`JoinSpec::est`); empty where it did not
    /// price the rule.
    pub est: Vector<f64>,
    /// Its write's plan (the design "Planned Row Orders", step 4, pass 1, `plan_orders`): its rows arrive in no order
    /// its head's first order leads with, so it writes them sorted into it, a run its own, priced and counted by
    /// its relation (`Fresh::plan_sorted`).
    pub write_sorted: std::sync::atomic::AtomicBool,
    /// Nonzero once a device has run it (`setfix::device`'s counts): its steps are then walked as the device's
    /// stages walk them (`in_stage`), not as the CPU's row programs fuse them.
    pub on_device: Count,
    /// Per step, nonzero where a device's stage runs it after the stage's first step: its rows enter no step of their
    /// own (a call or filter the stage computes, `rowcode::fused_calling`).
    pub in_stage: Vector<Count>,
    /// The node cells of the chunk the rule is made in (`vtab::cells_of`, decision 0724 §9): what its document
    /// tests and `docof` read a cell's document by (`document`).
    pub cells: Option<Arc<dyn crate::code_rule_dsl::facts::vtab::Cells>>,
    /// Its join class at setfix's site (`class_site::plan`), chosen at its first run: `None`, it walks.
    class: OnceLock<std::result::Result<class_site::Plan, &'static str>>,
    /// The planner's spec it was made of, its slots bound before its walk and its item left out, which the walk
    /// derives its head rows' order from (`arrives::of_join`): its planned runs (AD-010), and debug builds' check of
    /// its rows (`OrderCheck`).
    planned: Option<Arc<Planned>>,
}

/// Counts an order past a relation's first written (the run's profile): at a wave or at close, `rows` rows, `cpu` s.
fn extra_order_written(at: &str, rows: usize, cpu: f64) {
    crate::code_rule_dsl::prof::count_named_args(format_args!("orders past the first: written at {at}, rows"), rows);
    crate::code_rule_dsl::prof::count_named_args(format_args!("orders past the first: written at {at}, CPU us"), (cpu * 1e6) as usize);
    crate::code_rule_dsl::prof::count_named_args(format_args!("orders past the first: written at {at}, calls"), 1);
}

/// A join's plan as the planner made it (`JoinRule::planned`): its spec, its slots bound before its walk,
/// its item left out, and each step's item.
pub(super) struct Planned {
    spec: spec::JoinSpec,
    pre: Vec<usize>,
    skip: Option<usize>,
    items: Vec<usize>,
}

impl std::ops::Deref for JoinRule {
    type Target = Section<steps::Plan>;
    fn deref(&self) -> &Section<steps::Plan> {
        &self.plan
    }
}

impl JoinRule {
    /// A join of `plan` as it is, its run state new.
    pub(super) fn encoded(plan: Section<steps::Plan>) -> JoinRule {
        let n = plan.steps.len();
        JoinRule {
            counts: (0..n).map(|_| Default::default()).collect(),
            forms: (0..n).map(|_| table::StepForm::default()).collect(),
            passed_over: Default::default(),
            write_sorted: Default::default(),
            class_runs: Default::default(),
            class_work: Default::default(),
            classed: Default::default(),
            step_ns: (0..=n).map(|_| Default::default()).collect(),
            shapes: (0..n).map(|_| std::array::from_fn(|_| Default::default())).collect(),
            step_lookups: (0..n).map(|_| std::array::from_fn(|_| Default::default())).collect(),
            class_parts: Default::default(),
            walk_why: Default::default(),
            work_id: OnceLock::new(),
            est: Vector::new(),
            on_device: Count::default(),
            in_stage: (0..n).map(|_| Default::default()).collect(),
            plan,
            cells: None,
            class: Default::default(),
            planned: None,
        }
    }
    /// The document of node cell `v` (`Step::Doc`, `Step::DocOf`, a fused test's `doc` columns and parameters): the
    /// chunk's cells' (`cells`), the one read of a cell's document in the evaluator. A cell's key where none is bound.
    #[inline]
    pub(super) fn document(&self, v: i64) -> i64 {
        match &self.cells {
            Some(c) if rerail_blocks::located::is_based_cell(v) => c.document(v).unwrap_or(-1),
            _ => rerail_blocks::located::Located::key_wide(v),
        }
    }

    /// The row program step `i` is fused into, if it is one's atom.
    pub fn fused_at(&self, i: usize) -> Option<&rowcode::Fused> {
        self.plan.fused.get(i)?.as_ref().map(|h| &**self.plan.bound(h))
    }

    /// Step `i`'s fusion as a stage record holds it (the device's stage, a class's part): the filters after its
    /// atom (`fused_at`), with no test of an input asked in the chunk (`rowcode::Test`) and no call it computes
    /// (`rowcode::Word::Call`), the walk's alone: a class computes a call in a part of its own, the device in a fusion
    /// of its own calls and lookups (`setfix::device`'s `device_call`, `look_blocks`).
    pub fn program_fusion(&self, i: usize) -> Option<std::borrow::Cow<'_, rowcode::Fused>> {
        let f = self.fused_at(i)?;
        if f.tests.is_empty() && f.calls.is_empty() {
            return Some(std::borrow::Cow::Borrowed(f));
        }
        let Step::Atom { binds, .. } = &self.steps[i] else { return None };
        rowcode::fused(binds, &self.steps[i + 1..], false, &[]).map(std::borrow::Cow::Owned)
    }

    /// Step `i`'s range (`Ranged`) where its read takes only the rows in it, every run: an input's whose index is an
    /// order on the range's column after its keys (`index_then`, read by `cands::candidates`). Another step's range
    /// narrows its candidates only as its relation's orders stand when it runs (a component's own: rows pushed since
    /// stay candidates), or not at all. The device takes the same rows (`mj::Stage::rng`).
    pub fn range_read(&self, i: usize) -> Option<Ranged> {
        let r = (*self.plan.ranges.get(i)?)?;
        let Step::Atom { src: Src::In(rel, ix), neg: false, .. } = self.plan.steps.get(i)? else { return None };
        (self.src_in(rel, ix).1.then == Some(r.col)).then_some(r)
    }

    /// Step `i`'s fusion as a class's part and the device's stage run it (the shape's one form): the filters after
    /// its atom, not the tests of an input the walk asks in the chunk (`rowcode::Test`), nor the calls it computes
    /// (`rowcode::Word::Call`): the device's stage computes those after its atom, one step each.
    pub fn device_fused_at(&self, i: usize) -> Option<std::borrow::Cow<'_, rowcode::Fused>> {
        let f = self.fused_at(i)?;
        if f.tests.is_empty() && f.calls.is_empty() {
            return Some(std::borrow::Cow::Borrowed(f));
        }
        let Step::Atom { binds, .. } = &self.steps[i] else { return None };
        rowcode::fused(binds, &self.steps[i + 1..], false, &[]).map(std::borrow::Cow::Owned)
    }

    /// Step `i`'s spanning fusion (`rowcode::spanning`), where it is a fused probe: its keyed batch's chunk form.
    pub fn span_at(&self, i: usize) -> Option<&rowcode::Fused> {
        self.plan.spans.get(i)?.as_ref().map(|h| &**self.plan.bound(h))
    }

    /// The derived relation and index an `In` source reads.
    pub fn src_in(&self, rel: &Handle<InRel>, ix: &Handle<Csr>) -> (&Arc<InRel>, &Arc<Csr>) {
        (self.plan.bound(rel), self.plan.bound(ix))
    }

    /// Step `i`'s scan of an input with no key, ranged (`ranges`: its column between constants), as a reader that
    /// searches its rows where they lie reads it (the device's keyless stage, `scan_rows`): the CPU's scan of the same
    /// rows (`cands::candidates`, `scan_within`). Its rows are in the column's order themselves (`sorted`), or the
    /// order the CPU's scan reads (`index_then`) is made, into its block's directory where it can be (`runs`). None
    /// for a step that is no such scan, a view's (whose ranged read is its source's), or a document's range.
    pub fn ranged_scan(&self, i: usize) -> Option<RangedScan> {
        let Some(Step::Atom { neg: false, keys, src: Src::In(rel, ix), .. }) = self.steps.get(i) else { return None };
        let r = self.ranges.get(i)?.as_ref().filter(|r| keys.is_empty() && !r.doc)?;
        let konst = |e: Option<(Key, bool)>| match e {
            None => Some(None),
            Some((Key::Const(v), eq)) => Some(Some((v, eq))),
            Some((Key::Slot(_), _)) => None,
        };
        let (lo, hi) = (konst(r.lo)?, konst(r.hi)?);
        let (rel, ix) = self.src_in(rel, ix);
        if rel.view.is_some() {
            return None;
        }
        let n = rel.len() as u32;
        let sorted = rel.sorted.within(&[r.col], 0, n) == [(0, n)];
        if !sorted {
            if ix.then != Some(r.col) {
                return None;
            }
            ix.runs(rel)?;
        }
        Some(RangedScan { col: r.col, lo, hi, sorted, rows: n })
    }
}

/// A keyless ranged scan of an input (`JoinRule::ranged_scan`): its column `col`, its ends (each a constant, and
/// whether it is in the range), whether its rows are in `col`'s order themselves (else the order of `col` in its
/// block's directory is), and how many they are.
#[derive(Clone, Copy, Debug)]
pub struct RangedScan {
    pub col: usize,
    pub lo: Option<(i64, bool)>,
    pub hi: Option<(i64, bool)>,
    pub sorted: bool,
    pub rows: u32,
}

#[cfg(test)]
impl JoinRule {
    /// The join with its steps edited (a test's sources in place of its spec's), its run state new.
    pub(super) fn edited(&self, mut f: impl FnMut(&mut steps::Step)) -> JoinRule {
        let mut plan = steps::Plan::decoded(&self.plan);
        plan.steps.iter_mut().for_each(&mut f);
        let mut j = JoinRule::encoded(plan.encode());
        j.cells = self.cells.clone();
        j.planned.clone_from(&self.planned);
        j
    }
}

impl JoinRule {
    /// Why a source it reads could not make the rows it read (`Source::failed`), if one could not.
    fn failed(&self) -> Option<String> {
        self.steps.iter().find_map(|s| match s {
            Step::Atom { src: Src::In(rel, _), .. } => self.bound(rel).view.as_ref().and_then(|v| v.src.failed()),
            _ => None,
        })
    }

    /// The CPU's indexes of its inputs, on the relations its steps hold: what `join_rule` gives a rule parsed with
    /// them, for one parsed without (a seed placed on the device, which then refused it). Every step that probes an
    /// input gets its index: an atom, a count, a min or max, a strjoin. One parsed without holds a probe of no index,
    /// which finds no rows (t50 step 9: a refused seed's counts over an input were 0, and Metal's bench lost rows).
    /// Its keys go in the index's column order, as the parse puts them (`in_index_order`).
    fn indexed(&mut self) {
        let edits: Vec<Edit> = self
            .plan
            .steps
            .iter()
            .zip(self.plan.ranges.iter())
            .enumerate()
            .filter_map(|(i, (st, r))| match st {
                Step::Atom { src: Src::In(rel, ix), .. } | Step::Scalar { src: Src::In(rel, ix), .. } | Step::StrJoin { src: Src::In(rel, ix), .. } => {
                    // A ranged probe is an atom's (`ranges`).
                    let atom = matches!(st, Step::Atom { .. });
                    let (rel, ix) = self.src_in(rel, ix);
                    let ix = rel.index(&ix.cols);
                    // A ranged probe reads the order on its key then the range's column, as `join_rule` gives it.
                    Some(Edit::Index(i, match r.as_ref() {
                        Some(r) if atom && (ix.ordered.is_some() || ix.cols.is_empty()) && ix.then.is_none() => rel.index_then(&ix.cols, r.col),
                        _ => ix,
                    }))
                }
                _ => None,
            })
            .collect();
        let mut plan = steps::Plan::decoded(&self.plan);
        plan.edit(edits);
        self.plan = plan.encode();
    }
}
impl JoinRule {
    /// Its steps' (in, out) counts by plan step (`plan_counts`).
    pub fn plan_counts(&self, c: &[(u64, u64)]) -> Vec<(u64, u64)> {
        plan_counts(&self.from, self.plan_steps, c)
    }
    /// Its steps' CPU by plan step, and last the head's (`plan_cpu`).
    pub fn plan_cpu(&self, c: &[f64]) -> Vector<f64> {
        plan_cpu(&self.from, self.plan_steps, c)
    }
    /// The step made first for plan step `p`.
    pub fn step_of(&self, p: usize) -> Option<usize> {
        self.from.iter().position(|&f| f == p)
    }
    /// Per plan step, whether it is walked as no step of its own, so no step of the join's work (`plan_work`): its first
    /// step runs inside an earlier atom's row program (`fused_at`, `rowcode`), one pass over the atom's rows with it,
    /// or it made no step (a test of a relation proven empty, folded away: `nameref`'s `!kwpat_key($n), !pat_tail($n)`,
    /// charged 1,620 rows each it never read), its counts the rows it passes on (`plan_counts`), or its step is unused
    /// (`Step::Unused`: a test true by construction, as after a last split; the walk passes its rows on). Run by a
    /// device, its stages' fusion (`in_stage`) in the row programs' place.
    pub fn plan_unwalked(&self) -> Vec<bool> {
        let device = self.on_device.get() > 0;
        let fused = |i: usize| if device { self.in_stage.get(i).is_some_and(|c| c.get() > 0) } else { (0..i).any(|k| self.fused_at(k).is_some_and(|f| i <= k + f.steps)) };
        (0..self.plan_steps).map(|p| self.step_of(p).is_none_or(|i| matches!(self.steps[i], Step::Unused { .. }) || fused(i))).collect()
    }
}

/// The id function `name`'s text is kept by in the store's rolling cache (decision 0478 step 2e): a text function the
/// device makes too (`caps::device_fn`), of a text, its other arguments constants. The chain is one step, named as the
/// device names it (`text::automata::text_functions`).
fn kept_text(name: &str, kinds: &[crate::code_rule_dsl::logic::strings::functions::Kind], args: &[Key]) -> Option<u32> {
    use crate::code_rule_dsl::logic::device::caps;
    let text = matches!(caps::device_fn(name)?, caps::DeviceFn::Text { texts: 1.., .. } | caps::DeviceFn::RegexReplace);
    if !text || !matches!(kinds.first(), Some(crate::code_rule_dsl::logic::strings::functions::Kind::Text)) || !matches!(args.first(), Some(Key::Slot(_))) {
        return None;
    }
    let consts: Vector<i64> = args[1..].iter().map(|a| match *a { Key::Const(c) => Some(c), Key::Slot(_) => None }).collect::<Option<_>>()?;
    crate::code_rule_dsl::text::automata::text_functions(&format!("/{name}{consts:?}"))
}

/// Where a node read (`Step::Func`'s `texts`) finds the run's long-text nodes: the binding, when the join was made
/// after it, or the connection's data (weakly), looked up as the step runs when it was made before (a phase's plan
/// made before its run binds its nodes). Without a binding a read is NULL, as the SQL function's
/// (`functions::register`).
#[derive(Clone)]
pub enum NodeTexts {
    Held(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>),
    At(std::sync::Weak<crate::code_rule_dsl::facts::vtab::ConnData>),
}

impl std::fmt::Debug for NodeTexts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NodeTexts::Held(_) => f.write_str("Held"),
            NodeTexts::At(_) => f.write_str("At"),
        }
    }
}

/// Runs `f` with each rule whose shape has a join class run by its class (`class`) or by its walk, over the run's
/// setting (`RERAIL_SETFIX_CLASS`): the relational lab's walk-or-class switch.
pub fn with_join_classes<R>(class: bool, f: impl FnOnce() -> R) -> R {
    class_site::with_mode(if class { class_site::Mode::On } else { class_site::Mode::Off }, f)
}

/// Runs `f` with each join class's parts counting the distinct keys they look up (`class_site::with_keys`), profiled.
pub fn with_key_counts<R>(f: impl FnOnce() -> R) -> R {
    class_site::with_keys(f)
}

/// The parts setfix maps `j`'s shape to (`class_site::shape_parts`): its class's chain as its walk offers its rows,
/// built or not. The device's plan of `j` maps to the same (the shape-mapping test).
pub fn join_shape_parts(j: &JoinRule) -> std::result::Result<Vec<&'static str>, &'static str> {
    class_site::shape_parts(j)
}

/// `j`'s class as the device runs it (decision 0724, step 4: `class_site::device_class`), the slots `preset` holds
/// constants: its chain, each part's record, the blocks its inputs lie in; or why it has none on the device.
pub fn device_class(j: &JoinRule, preset: &[(usize, i64)], comp: &dyn CompRows, atoms: &crate::content_store::atoms::Atoms) -> std::result::Result<DeviceClass, &'static str> {
    let plan = j.class.get_or_init(|| class_site::plan(j)).as_ref().map_err(|e| *e)?;
    class_site::device_class(plan, j, preset, comp, atoms)
}

/// Runs `f` with each rule whose shape has a join class walked and run by its class beside the walk, the two's rows,
/// rows made and counts asserted equal (`class_site::Mode::Check`): the setfix equivalence test's.
pub fn checking_join_classes<R>(f: impl FnOnce() -> R) -> R {
    class_site::with_mode(class_site::Mode::Check, f)
}

/// The most keys a device stage holds (`metal_join::MAX_KEYS`, asserted equal there).
pub const STAGE_KEYS: usize = 8;

/// The most tests a device stage holds (`metal_join::MAX_TESTS`, asserted equal there).
pub const STAGE_TESTS: usize = 8;

/// The most probes a device witness takes after its first atom (`metal_join::WITNESS_PROBES`, asserted equal there).
pub const WITNESS_PROBES: usize = 3;

/// Why the device cannot read `rel` by `keys` keys (`device::readable`): a kind-set axis or containment is made whole
/// by the batch's solve, and read so (decision 0277); a `has` axis probed by one key is read off the tape (decision
/// 0353 step 5, `device_read`): nothing is made. `choose`: the device reads it so now, and a source made on lookup
/// chooses its solve for its later lookups too (`complete_rows`). A plan that only weighs where an atom could be read
/// (a join class's, `class_site::witness_at`) asks without choosing (`can_complete_rows`): asking chose the solve,
/// and every later lookup of the axis, the walk's too, read it and built its index by the outer node.
pub fn device_readable(rel: &InRel, keys: usize, choose: bool) -> Result<(), &'static str> {
    match &rel.view {
        // A walked axis (`has`, `inside`, `nearest`, containment) probed by either key or both is read off the tape
        // (decision 0353 step 5, `device_read`): nothing is made. Asked first: `complete_rows` chooses the batch's solve.
        Some(v) if (1..=2).contains(&keys) && rel.ndead == 0 && v.src.has_walk().is_some() => Ok(()),
        // A kind-set axis or containment is made whole by the batch's solve, and read so (decision 0277).
        Some(v) if keys > 0 && v.src.made_on_lookup() && !(if choose { v.src.complete_rows() } else { v.src.can_complete_rows() }) => Err("an atom read by keys over a relation made on lookup"),
        // A source whose scan reads more than the rows it gives (`Source::scan_cost`: a text test before its batch is
        // made whole tests every string, every document made, where a lookup tests the keys alone).
        Some(v) if keys > 0 && v.src.scan_cost() > 1.0 => Err("an atom read by keys over a relation whose scan makes more than its rows"),
        _ => Ok(()),
    }
}

/// Where the device reads an input (decisions 0325 and 0353; `device::resident` acts on it): the one choice its
/// stage's form, and a class's name of that stage, follow. A view read in place is a view's part (`ViewJoin`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeviceRead {
    /// Rows in a block, read where they lie (`placed`).
    Block,
    /// A `has` axis read off the tape, probed by one of its columns.
    Axis,
    /// A view filtered by constants, read in place whole, its constants keys its stage adds.
    FilteredView,
    /// A view filtered by constants of a source in a block, read there.
    FilteredBlock,
    /// A whole view read in place.
    WholeView,
    /// No rows: nothing read.
    Empty,
    /// Read neither way: no device form (the stratum runs on the CPU).
    Unread,
}

impl DeviceRead {
    /// Whether its rows are a view's read in place (its stage's record bound as a view's).
    pub fn viewed(self) -> bool {
        matches!(self, DeviceRead::Axis | DeviceRead::FilteredView | DeviceRead::WholeView)
    }
}

/// Input `rel`'s rows in a block, as the device reads them where they lie: a whole view's source's (one made on
/// lookup makes them when read), else its own; and how many columns the block's relation holds.
pub fn device_placed(rel: &InRel) -> Option<(InBlock, usize)> {
    match &rel.view {
        // A source made on lookup numbers only the rows looked up so far; the relation it is bound by holds every pair
        // (a layered axis's, its tape values' too, decision 0431 §8). A stage reads the view whole: a source whose rows
        // are made later makes them (`in_block_whole`; a batch's matcher relations, before any other read made them).
        Some(view) if view.whole() && rel.ndead == 0 => view.src.in_block_whole().filter(|b| b.rows as usize == rel.len() || view.src.made_on_lookup()).map(|b| (b, view.src.columns().len())),
        _ => rel.in_block().map(|b| (b, rel.k)),
    }
}

/// Column `c` of `rel` as its owner holds it: a whole view's source's column, else its own.
/// A column the view reads none of (`SELECT 1`'s): no place (`usize::MAX`, the device's `NONE` as a `u32`), as no
/// stage reads it.
pub fn owner_col(rel: &InRel, c: usize) -> usize {
    match &rel.view {
        Some(v) if v.whole() && rel.ndead == 0 => v.column_read(c).unwrap_or(u32::MAX as usize),
        _ => c,
    }
}

/// Whether a stage probing `rel` by `cols` would walk it on the tape (`DeviceRead::Axis`), where its source has a walk
/// (`Source::has_walk`).
pub fn device_walked(rel: &InRel, cols: &[usize]) -> bool {
    rel.ndead == 0 && matches!(cols.iter().map(|&c| owner_col(rel, c)).collect::<Vec<_>>()[..], [0] | [1] | [0, 1] | [1, 0])
}

/// Where the device reads `rel` for a stage keyed by its columns `cols`, one that checks keys (`keyed`: a join, a
/// semi- or anti-join, an aggregate's or a witness's) or not, of at most `max_keys` keys.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_read(rel: &InRel, cols: &[usize], keyed: bool, max_keys: usize) -> DeviceRead {
    // A walked axis (`has`, `inside`, `nearest`, containment) probed by one of its columns or both is read off the tape
    // (decision 0353 step 5). First: where its pairs were solved into a block, an index of them is not built either.
    if device_walked(rel, cols) && rel.view.as_ref().is_some_and(|v| v.src.has_walk().is_some()) {
        return DeviceRead::Axis;
    }
    if device_placed(rel).is_some() {
        return DeviceRead::Block;
    }
    // A view filtered by constants, where its stage checks keys and they fit with the constants (decision 0353 step 4):
    // in place, or in its source's block (step 6).
    if let Some(view) = rel.view.as_ref().filter(|v| rel.ndead == 0 && !v.whole() && !v.eqs().is_empty() && v.arity() == rel.k && cols.len() + v.eqs().len() <= max_keys)
        && keyed
    {
        if view.src.device_view().is_some() {
            return DeviceRead::FilteredView;
        }
        if view.src.in_block().is_some_and(|b| b.rows as usize == view.src.len()) {
            return DeviceRead::FilteredBlock;
        }
    }
    let n = rel.len() - rel.ndead;
    match &rel.view {
        Some(view) if view.whole() && rel.ndead == 0 && view.src.device_view().is_some_and(|d| d.rows == n) => DeviceRead::WholeView,
        _ if n == 0 => DeviceRead::Empty,
        _ => DeviceRead::Unread,
    }
}

/// `device_read(rel, cols, keyed, max_keys).viewed()`, asked without making a row: a join class's plan names its parts
/// before any read (`class_site::part_at`), and a source made on lookup answers `device_read`'s placement by its whole
/// solve (`in_block_whole`: `within`'s axis, 11 s of a run's CPU asked by plans alone). Its placement is asked as
/// `Source::whole_in_block`, which makes nothing; a filtered view's block (`FilteredBlock`, not viewed) is not asked.
#[cfg(any(target_os = "macos", target_os = "linux", windows))]
pub fn device_viewed(rel: &InRel, cols: &[usize], keyed: bool, max_keys: usize) -> bool {
    if device_walked(rel, cols) && rel.view.as_ref().is_some_and(|v| v.src.has_walk().is_some()) {
        return true;
    }
    let placed = match &rel.view {
        Some(view) if view.whole() && rel.ndead == 0 && view.src.made_on_lookup() => view.src.whole_in_block(),
        _ => device_placed(rel).is_some(),
    };
    if placed {
        return false;
    }
    if let Some(view) = rel.view.as_ref().filter(|v| rel.ndead == 0 && !v.whole() && !v.eqs().is_empty() && v.arity() == rel.k && cols.len() + v.eqs().len() <= max_keys)
        && keyed
    {
        return view.src.device_view().is_some();
    }
    let n = rel.len() - rel.ndead;
    matches!(&rel.view, Some(view) if view.whole() && rel.ndead == 0 && view.src.device_view().is_some_and(|d| d.rows == n))
}

/// Whether a scan's walk may run in morsels (`run_join_in_each`'s `morsels`): `RERAIL_MORSELS=off` walks every join
/// on its caller's thread, as before (to compare).
/// Not under `walks_whole`.
fn morsels_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_MORSELS").map_or(true, |v| v != "off")) && !rerail_prof::code_rule_dsl::logic::profile::bound::<WalksWhole>().0
}

thread_local! {
    /// The walks this thread ran in morsels (`morsels_walked`).
    static IN_MORSELS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Runs `f` with each join walked whole on its thread, not in morsels: for work that already keeps the pool busy
/// beside others like it (a run's chunks evaluating at once, decision 0254), where morsels would only add jobs and
/// the memory of their rows. The jobs `f` starts walk so too (`carried`).
pub fn walks_whole<R>(f: impl FnOnce() -> R) -> R {
    let _whole = rerail_prof::code_rule_dsl::logic::profile::bind(WalksWhole(true));
    f()
}

/// Bound under `walks_whole`: this run's joins each walk on one thread, in its jobs too (the run's context).
#[derive(Clone, Copy, Default)]
struct WalksWhole(bool);

/// Enters a scope of the run's chunk in a job of the run (`rows::enter_chunk`, Q203 item 3): what the job holds is
/// the chunk's. The chunk itself is the run's context's, which the job carries.
/// The carriers of a program without the planner (setfix's own test binary): the run's, then a job's scope of the
/// run's chunk.
pub const RUN_CARRIERS: &[fn(&mut crate::code_rule_dsl::logic::run_state::Capture)] =
    &[crate::code_rule_dsl::logic::run::carried, carried];

pub fn carried(c: &mut crate::code_rule_dsl::logic::run_state::Capture) {
    c.part(&["TOP"], crate::code_rule_dsl::logic::run_state::Shared(crate::code_rule_dsl::facts::rows::current_chunk(), crate::code_rule_dsl::facts::rows::enter_chunk));
}


/// Tests: the rows a cut left that walks going on from it read in their order (`run_counts().left_in_order`).
#[cfg(any(test, feature = "test-hooks"))]
pub fn left_read_in_order() -> u64 {
    run_counts().left_in_order.load(std::sync::atomic::Ordering::Relaxed)
}

/// Tests: the walks this thread has run in morsels.
#[cfg(any(test, feature = "test-hooks"))]
pub fn morsels_walked() -> u64 {
    IN_MORSELS.with(std::cell::Cell::get)
}

/// A count of a join's (`JoinRule::counts`, `passed_over`): a walk counts into cells of its own and adds them here
/// once, as it ends, so a scan walked in morsels on several threads (`morsels`) counts as one walk does.
#[derive(Default, Debug)]
#[repr(transparent)]
pub struct Count(std::sync::atomic::AtomicU64);
// SAFETY: an atomic word, valid at any bits, with no drop.
rerail_blocks::pod_struct!(Count(0));
impl Count {
    pub fn get(&self) -> u64 { self.0.load(std::sync::atomic::Ordering::Relaxed) }
    pub fn set(&self, v: u64) { self.0.store(v, std::sync::atomic::Ordering::Relaxed) }
    pub fn replace(&self, v: u64) -> u64 { self.0.swap(v, std::sync::atomic::Ordering::Relaxed) }
    fn add(&self, v: u64) { if v > 0 { self.0.fetch_add(v, std::sync::atomic::Ordering::Relaxed); } }
}

/// A step's `Rows::each` calls' counts (`JoinRule::shapes`, profiled): by call site (`SITE_GATHER`, `SITE_WALK`,
/// `SITE_LIST0`) its calls (`0..3`) and the candidates they walked (`3..6`); its calls by their candidates' kind
/// (`6..14`, `Cands`' variants in order); its calls by candidates walked (`14..20`: 0, 1, 2-3, 4-15, 16-255, more);
/// every ask of the step by the rows it matched (`20..23`: 0, 1, more), its keys and tests held (a test's first match
/// ends it, so it counts as 1), its `Rows::each` calls and its one-row reads (a lookup's, a node-keyed bit's, a fused
/// test's) alike; and of those asks, the one-row reads (`23`); and a fused chunk's rows passed on, by where they go
/// (`24..27`: the head, a lookup, another step); and a fused chunk's rows asked row by row, by why `ask_chunk` has no
/// read for them (`27..31`, `cands::CHUNK_REFUSALS`).
pub const SHAPES: usize = 31;

/// A step's lookups (`JoinRule::step_lookups`, profiled), counted alike by its walk and by its class: the lookups it made
/// (a walk's `Rows::each` call or one-row read, a class's row whose keys a part looked up), the candidates they gave,
/// those holding their keys, the rows its walk passed over (`factored`, the rest of the body not run for them), and
/// (counting, `class_site::with_keys`: a class's run alone) the distinct keys looked up, and the walk's lookups its
/// step's last-probe memo answered (`LastProbe::memo`: its key the last lookup's, no search made).
pub const LOOKUPS: usize = 6;
/// A fused step's gather of its candidates into its chunk.
const SITE_GATHER: usize = 0;
/// The walk's step, a candidate at a time.
const SITE_WALK: usize = 1;
/// A first step's candidates listed for a cut (decision 0206).
const SITE_LIST0: usize = 2;

/// `Cands`' variant, as `SHAPES` counts it.
fn cands_kind(c: &Cands<'_>) -> usize {
    match c {
        Cands::Range(..) => 0,
        Cands::Slice(_) => 1,
        Cands::Owned(_) => 2,
        Cands::Shared(_) => 3,
        Cands::Runs(_) => 4,
        Cands::Pending(..) => 5,
        Cands::Read(_) => 6,
        Cands::Stream(_) => 7,
        // Counted with the lists: `SHAPES` holds eight kinds.
        Cands::Bits(_) => 2,
    }
}

/// Counts one `Rows::each` call of step `i` from `site`, of candidates kind `kind`, that walked `walked`.
fn count_shape(j: &JoinRule, i: usize, site: usize, kind: usize, walked: u64) {
    if let Some(l) = j.step_lookups.get(i) {
        l[0].add(1);
        l[1].add(walked);
    }
    let Some(s) = j.shapes.get(i) else { return };
    s[site].add(1);
    s[3 + site].add(walked);
    s[6 + kind].add(1);
    s[14 + match walked { 0 => 0, 1 => 1, 2..=3 => 2, 4..=15 => 3, 16..=255 => 4, _ => 5 }].add(1);
}

/// Counts one ask of step `i` that matched `matched` rows (`SHAPES` `20..24`): `direct`, a one-row read.
fn count_match(j: &JoinRule, i: usize, matched: u64, direct: bool) {
    if let Some(l) = j.step_lookups.get(i) {
        // A one-row read is a lookup of its own, its candidate the row it read.
        if direct {
            l[0].add(1);
            l[1].add(matched);
        }
        l[2].add(matched);
    }
    let Some(s) = j.shapes.get(i) else { return };
    s[20 + matched.min(2) as usize].add(1);
    if direct { s[23].add(1); }
}

/// Counts a chunk's asks of step `i` (`ask_chunk`, or row by row): `none` found no row, `one` found one; one-row reads.
fn count_asks(j: &JoinRule, i: usize, none: u64, one: u64) {
    if let Some(l) = j.step_lookups.get(i) {
        l[0].add(none + one);
        l[1].add(one);
        l[2].add(one);
    }
    let Some(s) = j.shapes.get(i) else { return };
    s[20].add(none);
    s[21].add(one);
    s[23].add(none + one);
}

/// A join's steps as `native_shapes.tsv` names them: each atom's relation (`!` negated), else its kind.
pub fn shape_key(j: &JoinRule) -> String {
    let src = |s: &Src| match s {
        Src::In(rel, _) => j.plan.bound(rel).name.get().cloned().unwrap_or_else(|| "?".to_owned()),
        Src::Delta(r) => format!("delta{r}"),
        Src::Full(r) | Src::FullMulti(r, _) => format!("comp{r}"),
    };
    j.steps.iter().enumerate().map(|(i, s)| match s {
        Step::Atom { src: s, neg, .. } => format!("{}{}{}", if *neg { "!" } else { "" }, src(s), lookup_why(&j.plan, i)),
        Step::Scalar { src: s, .. } => format!("agg {}", src(s)),
        Step::StrJoin { src: s, .. } => format!("strjoin {}", src(s)),
        Step::Func { name, .. } => format!("@{name}"),
        Step::Lt { .. } | Step::Eq { .. } | Step::Ne { .. } => "cmp".to_owned(),
        _ => "other".to_owned(),
    }).collect::<Vec<_>>().join(" , ")
}

/// Steps' (in, out) counts by the plan step each was made for (`from`, of `plan_steps`): a plan step's bindings into
/// its first step and out of its last. A plan step that made no step passes its rows on; the head's computed terms'
/// steps are no plan step's.
pub fn plan_counts(from: &[usize], plan_steps: usize, c: &[(u64, u64)]) -> Vec<(u64, u64)> {
    let mut out: Vec<Option<(u64, u64)>> = vec![None; plan_steps];
    for (&p, &(a, b)) in from.iter().zip(c) {
        if let Some(o) = out.get_mut(p) {
            *o = Some(o.map_or((a, b), |(a0, _)| (a0, b)));
        }
    }
    let mut last = 0;
    out.into_iter().map(|o| { let o = o.unwrap_or((last, last)); last = o.1; o }).collect()
}

/// Steps' CPU, and last the head's rows made (`c`'s last), by plan step, and last the head's: its computed terms'
/// steps and its rows made.
pub fn plan_cpu(from: &[usize], plan_steps: usize, c: &[f64]) -> Vector<f64> {
    let mut out = rerail_blocks::vector![0.0; plan_steps + 1];
    for (i, &t) in c.iter().enumerate() {
        out[from.get(i).copied().unwrap_or(plan_steps).min(plan_steps)] += t;
    }
    out
}

/// The processor's tick counter (`profile::ticks`).
#[inline(always)]
fn ticks() -> u64 {
    crate::code_rule_dsl::logic::profile::ticks()
}

/// What one step switch of a profiled walk costs (`StepClock::to`), in ticks: measured once a run (the run's
/// setting), as switches between two places of a clock of its own, the fewest ticks of several rounds (a round a
/// thread was descheduled in costs more, never less).
fn switch_ticks() -> f64 {
    crate::code_rule_dsl::logic::profile::setting(measure_switch_ticks)
}

fn measure_switch_ticks() -> f64 {
    const N: u64 = 4096;
    // With the thread's word set as a walk's switch sets it (`rerail_prof::work`), and put back after.
    let word = rerail_prof::work::mine().map(|slot| (slot, slot.word.load(std::sync::atomic::Ordering::Relaxed)));
    let mut c = StepClock { ticks: rerail_blocks::vector![0; 3], switches: rerail_blocks::vector![0; 3], at: 2, last: ticks(), t0: 0, cpu0: 0.0, acc: crate::code_rule_dsl::logic::profile::accounted_ticks(), acc0: (0, 0.0), cost: 0.0, word };
    let fewest = (0..8).map(|_| switch_between_empty(&mut c, N) as f64 / N as f64).fold(f64::INFINITY, f64::min);
    if let Some((slot, was)) = word {
        slot.word.store(was, std::sync::atomic::Ordering::Relaxed);
    }
    fewest
}

/// `n` switches of `c` between places 0 and 1, as a walk makes them between two empty steps: the ticks they took.
/// The cost is measured on it, and a test of the clock makes its switches with it: the same code, so the same cost
/// (a loop of a test's own, compiled apart, cost 6.2 ticks a switch beside this one's 2.5 under Relax).
fn switch_between_empty(c: &mut StepClock, n: u64) -> u64 {
    let t0 = ticks();
    for k in 0..n {
        std::hint::black_box(c.to(std::hint::black_box((k & 1) as usize)));
    }
    ticks().wrapping_sub(t0)
}

/// A profiled walk's CPU per step (Q36: a view's row can cost far more than a unit of work, and the stratum's CPU
/// alone does not say which step's source it is). Each step entered and left charges the ticks since the last
/// charge to the step the walk was in, so a step's time is its own, its source's lookups and tests included, the
/// steps after it not. At the end the ticks are scaled to the thread's CPU over the walk: a thread descheduled
/// mid-walk spreads that time over the steps in proportion, not onto the one it stopped in.
///
/// The clock's own cost is not a step's: a switch (two counter reads and the account's) costs about what a cheap
/// step does, and a step entered once a row was charged one a row, a membership test's three times its own cost on
/// all (t57). So each place counts the switches charged to it (`switches`), and the walk's end takes off what they
/// cost (`switch_ticks`, measured once a run) before the ticks are scaled.
struct StepClock { ticks: Vector<u64>, switches: Vector<u64>, at: usize, last: u64, t0: u64, cpu0: f64, acc: u64, acc0: (u64, f64), cost: f64, word: Option<(&'static rerail_prof::work::Slot, u64)> }
impl StepClock {
    /// Off unless profiling. `steps + 2` places: each step, the head's rows made, and the walk outside any step. The
    /// CPU sampler's word (`rerail_prof::work`) names the join (`JoinRule::work_id`, the head `head` and its steps) and
    /// the place the walk is in, as `to` moves it; `end` puts the word back.
    fn start(j: &JoinRule, head: &str) -> Option<Box<StepClock>> {
        use crate::code_rule_dsl::logic::profile;
        let steps = j.steps.len();
        profile::on().then(|| {
            let cost = switch_ticks();
            let word = rerail_prof::work::mine().map(|slot| {
                let id = *j.work_id.get_or_init(|| {
                    let key = shape_key(j);
                    rerail_prof::work::join(&format!("{head} :- {key}"), || key.split(" , ").map(str::to_owned).collect())
                });
                // bits: a profile slot's parts: the rule's id, its steps and the walk's kind, each in its field
                (slot, slot.set_part(rerail_prof::work::JOIN | rerail_prof::work::STEP | rerail_prof::work::KIND, u64::from(id) << 32 | ((steps + 2) as u64) << 48 | u64::from(rerail_prof::work::WALK) << 56))
            });
            let t = ticks();
            let acc0 = crate::code_rule_dsl::logic::profile::accounted();
            Box::new(StepClock { ticks: rerail_blocks::vector![0; steps + 2], switches: rerail_blocks::vector![0; steps + 2], at: steps + 1, last: t, t0: t, cpu0: crate::code_rule_dsl::logic::profile::now(), acc: acc0.0, acc0, cost, word })
        })
    }
    /// Charges the ticks since the last switch to the step the walk was in, less those a scope inside it accounted
    /// for (`profile::accounted_ticks`: a span, another walk), and enters step `at`.
    #[inline(always)]
    fn to(&mut self, at: usize) -> usize {
        let t = ticks();
        let acc = crate::code_rule_dsl::logic::profile::accounted_ticks();
        self.ticks[self.at] += t.wrapping_sub(self.last).saturating_sub(acc.wrapping_sub(self.acc));
        self.switches[self.at] += 1;
        (self.last, self.acc) = (t, acc);
        if let Some((slot, _)) = self.word {
            slot.set_part(rerail_prof::work::STEP | rerail_prof::work::KIND, ((at + 1) as u64) << 48 | u64::from(rerail_prof::work::WALK) << 56);
        }
        std::mem::replace(&mut self.at, at)
    }
    /// Place `k`'s own ticks: its charge less the switches' cost charged to it (none below nothing).
    fn own(&self, k: usize) -> f64 {
        (self.ticks[k] as f64 - self.switches[k] as f64 * self.cost).max(0.0)
    }
    /// The walk's CPU, by step, added to the join's (`JoinRule::step_ns`): its own ticks scaled to its own CPU, both
    /// less what the scopes inside it accounted for (t56 step 1). The walk then accounts for its whole time, for a
    /// scope around it.
    /// By reference, the clock's box dropped by its holder after: under Relax a step clock moved out of its box
    /// (`end(self)` on a `Box<StepClock>`) was dropped again with the box, its `Vector`s freed twice (a segfault in
    /// `scratch::Stack::free`, the relational lab's first profiled class run).
    fn end(&mut self, j: &JoinRule, by: &str) {
        use crate::code_rule_dsl::logic::profile;
        let outside = self.ticks.len() - 1;
        self.to(outside);
        if let Some((slot, was)) = self.word {
            slot.word.store(was, std::sync::atomic::Ordering::Relaxed);
        }
        let (cpu1, acc1) = (profile::now(), profile::accounted());
        let (span, cpu) = (self.last.wrapping_sub(self.t0), cpu1 - self.cpu0);
        profile::account_scope(self.acc0, span, cpu);
        let own_span = span.saturating_sub(acc1.0.wrapping_sub(self.acc0.0));
        let own_cpu = cpu - (acc1.1 - self.acc0.1);
        if own_span == 0 || own_cpu <= 0.0 { return; }
        let ns = own_cpu * 1e9 / own_span as f64;
        for (k, c) in j.step_ns.iter().enumerate().take(self.ticks.len()) { c.add((self.own(k) * ns) as u64); }
        // Each place's time as a stage of the run (`rerail_prof::stages`), by who ran the join (`by`: the walk or
        // its class) and the step: a test's and a profile's measure of where a join's time goes.
        let steps = j.steps.len();
        let key = shape_key(j);
        let names: Vec<&str> = key.split(" , ").collect();
        for k in 0..self.ticks.len() {
            let what = if k < steps { format!("{k} {}", names.get(k).copied().unwrap_or("?")) } else if k == steps { "head".into() } else { "outside".into() };
            rerail_prof::add_time(format!("join step ({by}): [{key}] {what}"), std::time::Duration::from_nanos((self.own(k) * ns) as u64));
        }
    }
}

fn parse_join(conn: &Connection, spec: &str, syms: &mut Interner) -> Result<JoinRule> {
    join_rule(conn, &JoinSpec::parse(spec).map_err(err)?.encode(), syms)
}

impl Step {
    /// Whether the step reads slot `x`: what it observes (`observes`, a step that tests its result against a bound
    /// slot reading that slot), or a `Let`'s source. One definition for every reader of the question (the probes,
    /// the factoring, the device). A second copy here missed a `@cat`'s and a function's tested result: a split's
    /// part only a later `$r = @substr(…)` tested was taken as read by nothing and held 0, so the test failed on
    /// every row (`hexpr`'s dotted annotations, once a plan split `res`'s names).
    pub fn mentions(&self, x: usize) -> bool {
        self.observes(x) || matches!(self, Step::Let { b: Key::Slot(s), .. } if *s == x)
    }
}

pub const PROBE_OUT: u8 = 1;
pub(crate) const PROBE_A: u8 = 2;
pub(crate) const PROBE_B: u8 = 4;
/// Read by nothing (`UNREAD_OUT`, `_A`, `_B`): the text must exist (a function's NULL ends the branch) but needs no
/// atom, nor a lookup: the slot holds 0. `match("(?<m>…): *(?<rest>.*)", l)` binds `rest` for no reader.
pub(crate) const UNREAD_OUT: u8 = 8;
pub(crate) const UNREAD_A: u8 = 16;
pub(crate) const UNREAD_B: u8 = 32;
/// Read only as text (decision 0228): every later reader is a `cat`'s part or a text function's text argument, so
/// the text is held in the join's scratch for its branch (`Ctx::texts`, a value `SCRATCH + i`), as the device holds
/// one in its arena, and needs no atom. The findings' JSON is one text of thirty pieces: each piece was an atom.
pub(crate) const TEXT_OUT: u8 = 64;

/// The first value of a text held in a join's scratch (`TEXT_OUT`): below every atom and every integer a rule reads.
const SCRATCH: i64 = i64::MIN / 2;

/// Which texts the steps make only to look them up: a `@dot`, a text function's result or a split's part whose slot no
/// head reads, and every later step reads only as a key of a positive atom. Such a text needs no atom of its own: one
/// with no atom (`Interner::held`, found as interning finds one, none made) is in no row, and the join's branch ends
/// there. Interned instead, every split of every qualified name and every `@dot` probe was a new atom (12.7 M
/// over PostHog, 789 MB in the store). A step that tests its result against a bound slot (`bind: false`) probes
/// whatever reads the slot: a text that is no atom is no bound slot's value.
fn probes(steps: &[Step], out: &[Term]) -> Vec<u8> {
    let in_head = |x: usize| out.iter().any(|t| match t { Term::Slot(s) => *s == x, Term::Cat(a, b) => *a == x || *b == x, Term::Const(_) => false });
    // `unread`, `probe` or 0 by what reads slot `x` after step `from`. A positive atom reads a slot only as a key
    // (`mentions`); any other reader (a test of its name, a negative atom, which must see a miss as "no row") needs it.
    let use_of = |from: usize, x: usize, unread: u8, probe: u8| {
        if in_head(x) {
            return 0;
        }
        let mut readers = steps[from + 1..].iter().filter(|step| step.mentions(x)).peekable();
        if readers.peek().is_none() {
            return unread;
        }
        if readers.all(|step| matches!(step, Step::Atom { neg: false, .. })) { probe } else { 0 }
    };
    // Whether every reader of slot `x` after step `from` reads it as text alone (`TEXT_OUT`).
    let as_text = |from: usize, x: usize| {
        let me = |k: &Key| matches!(k, Key::Slot(s) if *s == x);
        let mut readers = steps[from + 1..].iter().filter(|step| step.mentions(x)).peekable();
        !in_head(x) && readers.peek().is_some() && readers.all(|step| match step {
            Step::Cat { out, a, b, .. } => *out != x && (me(a) || me(b)),
            Step::Func { kinds, args, out, .. } => {
                *out != x && args.iter().zip(kinds.iter()).all(|(a, k)| !me(a) || matches!(k, crate::code_rule_dsl::logic::strings::functions::Kind::Text))
            }
            _ => false,
        })
    };
    steps
        .iter()
        .enumerate()
        .map(|(i, step)| match step {
            Step::Cat { bind: false, .. } | Step::Func { bind: false, .. } => PROBE_OUT,
            Step::Cat { out, bind: true, .. } | Step::Func { out, bind: true, .. } if as_text(i, *out) => TEXT_OUT,
            Step::Cat { out, bind: true, .. } | Step::Func { out, bind: true, .. } => use_of(i, *out, UNREAD_OUT, PROBE_OUT),
            Step::Split { a, b, .. } => a.map_or(0, |x| use_of(i, x, UNREAD_A, PROBE_A)) | b.map_or(0, |x| use_of(i, x, UNREAD_B, PROBE_B)),
            _ => 0,
        })
        .collect()
}

/// A native join's steps from its spec: each slot bound by its first step, tested by later ones.
fn join_rule(conn: impl Scoped, spec: &ArchivedJoinSpec, syms: &mut Interner) -> Result<JoinRule> {
    let conn = conn.db();
    join_rule_with(conn, spec, syms, true)
}

/// A step's keys in its index's column order (`ix`): a probe reads its key in that order (`candidates`).
fn in_index_order(ix: &Csr, keys: &mut [(usize, Key)]) {
    if ix.cols.len() == keys.len() && ix.cols.iter().zip(keys.iter()).any(|(&c, &(k, _))| c != k) {
        keys.sort_by_key(|&(c, _)| ix.cols.iter().position(|&x| x == c).unwrap_or(usize::MAX));
    }
}

/// `join_rule`, with the CPU's indexes of its input relations (`index`) or without them: a join the device runs
/// reads its relations by its own sorts (`device`), so building the CPU's would be work for nothing. Without them
/// the join must not run on the CPU (`open` parses it again with them when the device refuses it).
fn join_rule_with(conn: impl Scoped, spec: &ArchivedJoinSpec, syms: &mut Interner, index: bool) -> Result<JoinRule> {
    join_rule_bound(conn, spec, syms, index, &[], None)
}

/// `join_rule_with`, its slots `pre` bound before its first step (a recheck's head, decision 0364 stage 3): a step
/// that names one probes by it, and the caller presets them (`run_join_collect`). `skip`: an item read as if it were
/// not in the spec (a maintain-mode driver's delta atom, its slots bound before the first step).
fn join_rule_bound(conn: impl Scoped, spec: &ArchivedJoinSpec, syms: &mut Interner, index: bool, pre: &[usize], skip: Option<usize>) -> Result<JoinRule> {
    let conn = conn.db();
    let mut j = join_rule_whole(conn, spec, syms, index, pre, skip)?;
    j.cells = crate::code_rule_dsl::facts::vtab::cells_of(conn);
    Ok(j)
}

fn join_rule_whole(conn: impl Scoped, spec: &ArchivedJoinSpec, syms: &mut Interner, index: bool, pre: &[usize], skip: Option<usize>) -> Result<JoinRule> {
    use steps::{Src, Step};
    use rerail_section::Bound;
    let conn = conn.db();
    let unindexed = |cols: &[usize]| Arc::new(Csr { cols: cols.iter().copied().collect::<rerail_blocks::vector::Vector<_>>(), source: false, sorted: false, chain: None, lead: 0, composite: false, keyed: false, ordered: None, order: OnceLock::new(), block: None, then: None, hashed: OnceLock::new(), bits: OnceLock::new(), by_value: OnceLock::new(), filter: OnceLock::new(), seen: Default::default(), one: OnceLock::new(), grouped: OnceLock::new(), value_bits: Vec::new(), lazy: false, made: OnceLock::new() });
    let mut bound: Vec<bool> = Vec::new();
    for &s in pre {
        if bound.len() <= s { bound.resize(s + 1, false) }
        bound[s] = true;
    }
    let mut steps = Vec::new();
    let mut out = Vec::new();
    let mut multi = Vec::new();
    fn tok(t: &Tok, syms: &mut Interner) -> Option<Key> {
        match t { Tok::Wild => None, Tok::Int(i) => Some(Key::Const(*i)), Tok::Sym(x) => Some(Key::Const(syms.id(x))), Tok::Slot(s) => Some(Key::Slot(*s as usize)) }
    }
    let grow = |b: &mut Vec<bool>, s: usize| if b.len() <= s { b.resize(s + 1, false) };
    // An aggregate's value goes into its out slot: bound there (true), or tested where an earlier step bound it.
    fn out_slot(o: &Tok, what: &str, bound: &mut Vec<bool>, syms: &mut Interner) -> Result<(usize, bool)> {
        let Some(Key::Slot(o)) = tok(o, syms) else { return Err(err(format!("bad {what}"))) };
        let bind = !bound.get(o).copied().unwrap_or(false);
        if bound.len() <= o { bound.resize(o + 1, false) }
        bound[o] = true;
        Ok((o, bind))
    }
    // The items whose steps are left out: an anti-join with a relation held empty passes every row (a narrow copy
    // read in place reads `!rr_gone_<x>`, empty for most copies: 286 such steps read 2 M rows, 145 ms, on leg-083).
    let mut dropped: Vec<usize> = Vec::new();
    for (at, item) in spec.items.iter().enumerate() {
        // `skip`: an item read as if it were not in the spec (its slots bound before the first step).
        if Some(at) == skip {
            dropped.push(at);
            continue;
        }
        let is_bound = |b: &Vec<bool>, k: Key| match k { Key::Slot(s) => b.get(s).copied().unwrap_or(false), Key::Const(_) => true };
        if let JoinItem::Atom { neg: true, src: Source::Native(table), .. } = item
            && on(conn).derived.lock().get(table.as_str()).is_some_and(|r| r.len() == 0)
        {
            dropped.push(at);
            continue;
        }
        match item {
            JoinItem::Atom { src, args: atoks, .. } | JoinItem::Count { src, args: atoks, .. } | JoinItem::Extreme { src, args: atoks, .. } | JoinItem::StrJoin { src, args: atoks, .. } => {
                let neg = matches!(item, JoinItem::Atom { neg: true, .. });
                let extreme = matches!(item, JoinItem::Extreme { .. });
                // A strjoin counts its rows as a count does, then joins its value column's.
                let count = matches!(item, JoinItem::Count { .. } | JoinItem::StrJoin { .. });
                let (mut keys, mut binds, mut tests) = (Vec::new(), Vec::new(), Vec::new());
                let mut locals: HashMap<&str, usize> = HashMap::default();
                for (col, t) in atoks.iter().enumerate() {
                    let t = match t {
                        spec::ArchivedArg::Local(local) if count || extreme => {
                            if let Some(previous) = locals.insert(local.as_str(), col) { tests.push((col, previous)); }
                            continue;
                        }
                        spec::ArchivedArg::Local(local) => return Err(err(format!("bad slot a{local}"))),
                        spec::ArchivedArg::Tok(t) => t,
                    };
                    match tok(t, syms) {
                        None => {}
                        Some(k) if is_bound(&bound, k) => keys.push((col, k)),
                        Some(Key::Slot(s)) => {
                            if neg || count || extreme { return Err(err(format!("unbound v{s} in a negated or aggregated atom"))); }
                            match binds.iter().find(|&&(_, b)| b == s) { Some(&(c0, _)) => tests.push((col, c0)), None => binds.push((col, s)) }
                        }
                        Some(Key::Const(_)) => unreachable!(),
                    }
                }
                for &(_, s) in &binds { grow(&mut bound, s); bound[s] = true; }
                // Every key set a component relation is probed by has its order (`Rel::want`).
                if let Source::Delta(r) | Source::Full(r) = src && !keys.is_empty() {
                    multi.push((*r as usize, keys.iter().map(|&(c, _)| c).collect()));
                }
                let src = match src {
                    Source::Delta(r) => Src::Delta(*r as usize),
                    Source::Full(r) if keys.len() >= 2 => {
                        Src::FullMulti(*r as usize, keys.iter().map(|&(c, _)| c).collect())
                    }
                    Source::Full(r) => Src::Full(*r as usize),
                    Source::Native(table) => {
                        let rel = on(conn).derived.lock().get(table.as_str()).cloned().ok_or_else(|| err(format!("no native relation {table}")))?;
                        let cols: Vector<usize> = keys.iter().map(|&(c, _)| c).collect();
                        let ix = if index { rel.index(&cols) } else { unindexed(&cols) };
                        Src::In(Bound(rel), Bound(ix))
                    }
                    // A held relation's version (decision 0364): a maintained stratum's removal and add joins read
                    // its rows at the run's start, those gone and those new, in place.
                    Source::Version(table, ver) => {
                        // A changed input's versions are given beside it (`give_versions`); a held relation's are its marks.
                        let on = on(conn);
                        let given = on.given.lock().get(table.as_str()).cloned();
                        let rel = if let Some([old, minus, plus, now]) = given {
                            Some(match ver { spec::ArchivedVer::Old => old, spec::ArchivedVer::Minus => minus, spec::ArchivedVer::Plus => plus, spec::ArchivedVer::New => now })
                        } else {
                        let held = on.derived.lock().get(table.as_str()).cloned().ok_or_else(|| err(format!("no native relation {table}")))?;
                        match ver {
                            spec::ArchivedVer::New => Some(held),
                            spec::ArchivedVer::Old => held.version_view(Ver::Old),
                            spec::ArchivedVer::Minus => held.version_view(Ver::Minus),
                            spec::ArchivedVer::Plus => held.version_view(Ver::Plus),
                        }
                        };
                        let rel = rel.ok_or_else(|| err(format!("{table} has no version (it did not start from a kept relation)")))?;
                        let cols: Vector<usize> = keys.iter().map(|&(c, _)| c).collect();
                        let ix = if index { rel.index(&cols) } else { unindexed(&cols) };
                        Src::In(Bound(rel), Bound(ix))
                    }
                    Source::Input(key) => {
                        let cols: Vector<usize> = keys.iter().map(|&(c, _)| c).collect();
                        let rel = input_of(conn, &key.owned(), syms)?;
                        let ix = if index { rel.index(&cols) } else { unindexed(&cols) };
                        Src::In(Bound(rel), Bound(ix))
                    }
                };
                // An input's index is kept by its set of key columns (`InRel::index`), in the column order of the join
                // that asked for it first. A probe reads its key in that order (the index's lead, its table, the
                // order's columns, `candidates`): the step's keys go in it. In the step's own order, a second join on
                // the same columns looked a node up in a constant's chain and found nothing (t50 step 1: `rf_ref` by
                // `[0, 1, 2, 3]` through an index made for `[1, 0, 2, 3]`, a handoff's replacement that derived none
                // of its 295 rows).
                if let Src::In(_, ix) = &src {
                    in_index_order(ix, &mut keys);
                }
                match item {
                    JoinItem::StrJoin { x, by, sep, out: o, .. } => {
                        let Some(Key::Const(sep)) = tok(sep, syms) else { return Err(err("a strjoin's separator is a constant")) };
                        let (o, bind) = out_slot(o, "strjoin", &mut bound, syms)?;
                        steps.push(Step::StrJoin { src, keys, tests, x: (x.0 as usize, x.1), by: by.iter().map(|b| (b.0 as usize, b.1)).collect(), sep, out: o, bind });
                    }
                    JoinItem::Extreme { op, col, out: o, bound: limit, .. } => {
                        let col = *col as usize;
                        if col >= atoks.len() { return Err(err("native scalar value column is out of range")); }
                        let limit = match limit.as_ref() {
                            Some(rerail_section::Tuple2(b, strict)) => match tok(b, syms) {
                                Some(Key::Slot(s)) if bound.get(s).copied().unwrap_or(false) => Some((Key::Slot(s), *strict)),
                                Some(Key::Const(c)) => Some((Key::Const(c), *strict)),
                                _ => return Err(err("a bounded min or max reads its bound before it binds")),
                            },
                            None => None,
                        };
                        let (o, bind) = out_slot(o, "min or max", &mut bound, syms)?;
                        let kind = match op { spec::ArchivedExtreme::Sum => ScalarKind::Sum, spec::ArchivedExtreme::Min => ScalarKind::Min, spec::ArchivedExtreme::Max => ScalarKind::Max };
                        steps.push(Step::Scalar { src, keys, tests, col: Some(col), out: o, bind, kind, bag: None, bound: limit });
                    }
                    JoinItem::Count { out: o, .. } => {
                        let (o, bind) = out_slot(o, "count", &mut bound, syms)?;
                        steps.push(Step::Scalar { src, keys, tests, col: None, out: o, bind, kind: ScalarKind::Count, bag: None, bound: None });
                    }
                    _ => steps.push(Step::Atom { src, neg, keys, binds, tests }),
                }
            }
            JoinItem::Cat { out: o, a, b } => {
                let (o, a, b) = (tok(o, syms), tok(a, syms), tok(b, syms));
                let (Some(Key::Slot(o)), Some(a), Some(b)) = (o, a, b) else { return Err(err(format!("bad cat: {item}"))) };
                if !is_bound(&bound, a) || !is_bound(&bound, b) {
                    if !is_bound(&bound, Key::Slot(o)) { return Err(err("cat of an unbound slot")); }
                    let part = |b: &mut Vec<bool>, k: Key| match k {
                        Key::Slot(s) if !is_bound(b, k) => { grow(b, s); b[s] = true; Some(s) }
                        _ => None,
                    };
                    let (sa, sb) = (part(&mut bound, a), part(&mut bound, b));
                    steps.push(Step::Split { whole: Key::Slot(o), a: sa, b: sb, ka: a, kb: b, last: false });
                    continue;
                }
                let bind = !is_bound(&bound, Key::Slot(o));
                grow(&mut bound, o); bound[o] = true;
                steps.push(Step::Cat { out: o, a, b, bind });
            }
            JoinItem::Lt { a, b, or_eq } => {
                let (Some(a), Some(b)) = (tok(a, syms), tok(b, syms)) else { return Err(err("bad comparison")) };
                if !is_bound(&bound, a) || !is_bound(&bound, b) { return Err(err("order of an unbound slot")); }
                steps.push(Step::Lt { a, b, or_eq: *or_eq });
            }
            JoinItem::Func { name, out: o, args } => {
                let Some((name, kinds, _)) = crate::code_rule_dsl::logic::strings::functions::signature(name) else { return Err(err(format!("no function {name}"))) };
                let args: Vec<Key> = args.iter().map(|t| tok(t, syms)).collect::<Option<Vec<_>>>().ok_or_else(|| err("a function of `_`"))?;
                if args.len() != kinds.len() || args.iter().any(|&a| !is_bound(&bound, a)) { return Err(err(format!("{name} of unbound or missing arguments"))); }
                let Some(Key::Slot(o)) = tok(o, syms) else { return Err(err("a function's value into a constant")) };
                let bind = !is_bound(&bound, Key::Slot(o));
                grow(&mut bound, o); bound[o] = true;
                // A node's text or value is read through the run's binding of the long-text nodes, which holds its
                // batch (`syntax::LongTexts`).
                let texts = if crate::code_rule_dsl::facts::vtab::syntax::NODE_READS.contains(&name) {
                    let long = crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES;
                    Some(Bound::new(match crate::code_rule_dsl::facts::vtab::bound_source(conn, long) {
                        Some(nodes) => NodeTexts::Held(nodes),
                        None => NodeTexts::At(conn.db().data_weak()),
                    }))
                } else {
                    None
                };
                let kept = kept_text(name, kinds, &args).filter(|_| texts.is_none());
                steps.push(Step::Func { name, kinds, args, out: o, bind, texts, kept });
            }
            JoinItem::Test { op, s, p, want } => {
                use crate::code_rule_dsl::logic::strings;
                let Some(&op) = strings::TESTS.iter().find(|&&t| t == op.as_str()) else { return Err(err(format!("no text test {op}"))) };
                let (Some(s), Some(p)) = (tok(s, syms), tok(p, syms)) else { return Err(err("a text test of `_`")) };
                if !is_bound(&bound, s) || !is_bound(&bound, p) { return Err(err(format!("{op} of an unbound slot"))); }
                let matcher = match p {
                    Key::Const(c) => {
                        let patterns: Vec<String> = syms.name(c).split(strings::SET_SEP).map(str::to_owned).collect();
                        // A pattern that does not compile matches nothing, as SQL's `str_test`: `strings::test` per row.
                        strings::Matcher::new(op, &patterns).ok().map(Arc::new)
                    }
                    Key::Slot(_) => None,
                };
                let test = matcher.as_ref().and_then(|m| crate::code_rule_dsl::text::table::test_id(m.plans()));
                steps.push(Step::Test { op, s, p, matcher: matcher.map(Bound), test, want: *want });
            }
            JoinItem::DocOf { out: o, n } => {
                let (Some(Key::Slot(o)), Some(n)) = (tok(o, syms), tok(n, syms)) else { return Err(err("bad docof")) };
                if !is_bound(&bound, n) { return Err(err("the document of an unbound slot")); }
                let bind = !is_bound(&bound, Key::Slot(o));
                grow(&mut bound, o); bound[o] = true;
                steps.push(Step::DocOf { out: o, n, bind });
            }
            JoinItem::TestSet { op, s, want, members } => {
                // A text test against a set of symbols' names.
                use crate::code_rule_dsl::logic::strings;
                let Some(&op) = strings::TESTS.iter().find(|&&t| t == op.as_str()) else { return Err(err(format!("no text test {op}"))) };
                let Some(s) = tok(s, syms) else { return Err(err("a text test of `_`")) };
                if !is_bound(&bound, s) { return Err(err(format!("{op} of an unbound slot"))); }
                let patterns = members.iter().map(|t| match tok(t, syms) { Some(Key::Const(c)) => Ok(syms.name(c).to_string()), _ => Err(err("a pattern that is not a constant")) }).collect::<Result<Vec<String>>>()?;
                let matcher = strings::Matcher::new(op, &patterns).ok().map(Arc::new);
                // A set that does not compile matches nothing, as SQL's `str_test`.
                let p = Key::Const(syms.id(&patterns.join(&strings::SET_SEP.to_string())));
                let test = matcher.as_ref().and_then(|m| crate::code_rule_dsl::text::table::test_id(m.plans()));
                steps.push(Step::Test { op, s, p, matcher: matcher.map(Bound), test, want: *want });
            }
            JoinItem::In { a, want, set } => {
                let Some(a) = tok(a, syms) else { return Err(err("a membership test of `_`")) };
                if !is_bound(&bound, a) { return Err(err("a membership test of an unbound slot")); }
                let set = set.iter().map(|t| match tok(t, syms) { Some(Key::Const(c)) => Ok(c), _ => Err(err("a set member that is not a constant")) }).collect::<Result<Vector<_>>>()?;
                steps.push(Step::In { a, set, want: *want });
            }
            JoinItem::Doc { a, b, eq } => {
                let (Some(a), Some(b)) = (tok(a, syms), tok(b, syms)) else { return Err(err("bad comparison")) };
                if !is_bound(&bound, a) || !is_bound(&bound, b) { return Err(err("a document comparison of an unbound slot")); }
                steps.push(Step::Doc { a, b, eq: *eq });
            }
            JoinItem::Eq { a, b, ne } => {
                let (Some(a), Some(b)) = (tok(a, syms), tok(b, syms)) else { return Err(err("bad comparison")) };
                if !is_bound(&bound, b) { return Err(err("comparison with an unbound right side")); }
                match (*ne, a) {
                    (false, Key::Slot(s)) if !is_bound(&bound, a) => { grow(&mut bound, s); bound[s] = true; steps.push(Step::Let { a: s, b }) }
                    _ if !is_bound(&bound, a) => return Err(err("comparison with an unbound left side")),
                    (false, _) => steps.push(Step::Eq { a, b }),
                    _ => steps.push(Step::Ne { a, b }),
                }
            }
            JoinItem::Near { down, .. } => return Err(err(format!("unknown join item {}", if *down { "down" } else { "near" }))),
            JoinItem::Head(terms) => {
                for t in terms {
                    out.push(match t {
                        spec::ArchivedHeadTok::Cat(a, b) => Term::Cat(*a as usize, *b as usize),
                        spec::ArchivedHeadTok::Tok(t) => match tok(t, syms) { Some(Key::Const(c)) => Term::Const(c), Some(Key::Slot(s)) => Term::Slot(s), None => return Err(err("_ in a head")) },
                    });
                }
            }
        }
    }
    // Every head term reads a slot the body binds: an unbound one is refused here, not read out of range later.
    let unbound = |s: usize| !bound.get(s).copied().unwrap_or(false);
    if out.iter().any(|t| match t { Term::Slot(s) => unbound(*s), Term::Cat(a, b) => unbound(*a) || unbound(*b), Term::Const(_) => false }) {
        return Err(err(format!("a head reads a slot its body does not bind: {}", spec.to_text())));
    }
    // Each step's plan step, where the planner said (a spec read from text did not: each step is its own).
    let (from, plan_steps) = if spec.from.len() == steps.len() + dropped.len() {
        (spec.from.iter().enumerate().filter(|(k, _)| !dropped.contains(k)).map(|(_, &p)| p as usize).collect(), spec.plan_steps as usize)
    } else {
        ((0..steps.len()).collect(), steps.len())
    };
    let multi = multi.into_iter().map(|(rel, cols)| steps::Multi { rel, cols }).collect();
    let plan = steps::Plan { steps, out, nslots: bound.len(), multi, probes: Vec::new(), fused: Vec::new(), spans: Vec::new(), spec: level::digest(spec), from, plan_steps, ranges: Vec::new(), lookups: Vec::new(), one: Vec::new() };
    let mut j = JoinRule::encoded(analysed(plan, !env_set!("RERAIL_NO_ROW_PROGRAMS"), |c| syms.name(c) == ".", |c| syms.name(c).is_empty()));
    let items: Vec<usize> = (0..spec.items.len()).filter(|at| !dropped.contains(at) && !matches!(spec.items[*at], spec::ArchivedJoinItem::Head(_))).collect();
    if items.len() == j.steps.len() {
        let spec = <spec::JoinSpec as rerail_section::Decode>::decode(spec, &rerail_section::Names::NONE);
        j.planned = Some(Arc::new(Planned { spec, pre: pre.to_vec(), skip, items }));
    }
    Ok(j)
}

/// `plan`'s section, its analyses made on its view and their edits on its steps (`steps::Edit`): the splits at the
/// last "." (`last_splits`, a constant `is_dot`), the concatenations' inverses tested where they hold
/// (`implied_inverses`, `is_empty` the empty text's constant), the sums and copies no one reads elided (`liveness`), the scalars'
/// bags (`scalars`), the ranged probes' orders (`ranges`), and then what is read by step: the texts only probed (`probes`) and, where `fuse`, the row programs (`rowcode`).
fn analysed(mut plan: steps::Plan, fuse: bool, is_dot: impl Fn(i64) -> bool, is_empty: impl Fn(i64) -> bool) -> Section<steps::Plan> {
    let mut s = plan.encode();
    let last = last_splits(&s.steps, is_dot);
    if !last.is_empty() {
        plan.edit(last);
        s = plan.encode();
    }
    let implied = implied_inverses(&s.steps, is_empty);
    if !implied.is_empty() {
        plan.edit(implied);
        s = plan.encode();
    }
    let unused = liveness::sums(&s.steps, &s.out);
    if !unused.is_empty() {
        plan.edit(unused);
        s = plan.encode();
    }
    let bags = scalars::plan(&s);
    if !bags.is_empty() {
        plan.edit(bags);
        s = plan.encode();
    }
    plan.ranges = ranges(&s.steps);
    // A ranged probe of a derived input reads the order on its key then the range's column (`index_then`). Given
    // before the key is measured below: that order's groups by the key are its plain order's, so the measure reads the
    // one order the step reads (measured on the plain order, a ranged read made both).
    let ordered: Vec<Edit> = s.steps.iter().zip(&plan.ranges).enumerate().filter_map(|(i, (st, r))| match (st, r) {
        (Step::Atom { src: Src::In(rel, ix), .. }, Some(r)) => {
            let (rel, ix) = (s.bound(rel), s.bound(ix));
            ((ix.ordered.is_some() || ix.cols.is_empty()) && ix.then.is_none()).then(|| Edit::Index(i, rel.index_then(&ix.cols, r.col)))
        }
        _ => None,
    }).collect();
    if !ordered.is_empty() {
        plan.edit(ordered);
        s = plan.encode();
    }
    // A key that names at most one row (`at_most_one`) has no candidates a range narrows: its step is a lookup
    // (`lookups`), its comparisons the row program's. Ranged, `rf_same_qn`'s `rf_qn($g, $q), $g > $f` was a probe of
    // 96 rows of its own, not one read a name in the seed's row program.
    for (i, r) in plan.ranges.iter_mut().enumerate() {
        if r.is_some() && at_most_one(&s, i).is_some() {
            *r = None;
        }
    }
    // A ranged read of a component relation with no key (a document's rows, `Ranged::doc`) reads an order that leads
    // with the range's column (`Rel::scan_within`): every key set has its order (`Rel::want`), this one too.
    for (st, r) in s.steps.iter().zip(&plan.ranges) {
        if let (Step::Atom { src: Src::Full(rel) | Src::Delta(rel), keys, .. }, Some(r)) = (st, r)
            && keys.is_empty()
            && !plan.multi.iter().any(|m| m.rel == *rel && m.cols.as_slice() == [r.col])
        {
            plan.multi.push(steps::Multi { rel: *rel, cols: [r.col].into_iter().collect() });
        }
    }
    let s = plan.encode();
    plan.probes = probes(&s.steps, &s.out);
    plan.one = (0..s.steps.len()).map(|i| at_most_one(&s, i).is_some()).collect();
    fused_tail(plan, fuse)
}

/// A plan's lookups and fused row programs (`rowcode::fuse`) and their spanning forms, made from its steps as their
/// sources are bound.
fn fused_tail(mut plan: steps::Plan, fuse: bool) -> Section<steps::Plan> {
    let s = plan.encode();
    // A fused test by a derived input's view (t57 E6) reads a whole view's source, of an input with no dead rows, or a
    // view its constants filter whose rows the read checks them against (`View::read_by_own`).
    let view = |src: &Src| -> Option<(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, Vector<usize>, Vec<(usize, i64)>)> {
        let Src::In(rel, _) = src else { return None };
        let rel = s.bound(rel);
        let v = rel.view.as_ref()?;
        (v.read_by_own() && rel.ndead == 0 && view_tests_on()).then(|| (Arc::clone(&v.src), v.cols.clone(), v.eqs.clone()))
    };
    plan.one = (0..s.steps.len()).map(|i| at_most_one(&s, i).is_some()).collect();
    let s = plan.encode();
    plan.lookups = lookups(&s, &plan.ranges);
    plan.fused = if fuse { rowcode::fuse(&s.steps, &plan.lookups, &view).into_iter().map(|f| f.map(|f| rerail_section::Bound(Arc::from(f)))).collect() } else { s.steps.iter().map(|_| None).collect() };
    // A fused probe's spanning form, for the walk's keyed batch: its candidates of many bindings in one chunk.
    plan.spans = s.steps.iter().enumerate().map(|(i, st)| match st {
        Step::Atom { neg: false, keys, binds, .. } if i > 0 && !keys.is_empty() && plan.fused[i].is_some() => {
            rowcode::spanning(binds, &s.steps[i + 1..], plan.lookups.get(i + 1..).unwrap_or(&[])).map(|f| rerail_section::Bound(Arc::from(f)))
        }
        _ => None,
    }).collect();
    let s = plan.encode();
    scalars::register(&s, None);
    s
}

/// Whether a fused row program tests nodes by views (t57 E6): `RERAIL_VIEW_TESTS=off` leaves each such test to its
/// own step's probe, as before (a measurement aid). Read where a plan is made: a process's plans are kept from run to
/// run, so it holds for a process's runs, as a measurement's (one run a process).
fn view_tests_on() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_VIEW_TESTS").map_or(true, |v| v != "off"))
}

/// Whether view `v`'s source reads its rows by their own id in its column `c` (`Source::read_own_batch` asked with no
/// values: a node's own facts by its id, `kind(n, k)` by `n`).
fn reads_own(v: &View, c: usize) -> bool {
    v.src.read_own_batch(v.cols[c], &[], &[], &mut [], &mut [], &mut crate::code_rule_dsl::facts::vtab::ProbeCursor::default())
}

/// Whether a view's source states that `keys` (its step's) name at most one row together (`Source::names_one_row`):
/// each keyed column of the source, with its constant.
fn names_one_row(v: &View, keys: &[(usize, Key)]) -> bool {
    // A view's filters (`eqs`: the place, the field) key its probe too.
    let keyed: Vec<(usize, Option<i64>)> = keys.iter().filter_map(|&(c, k)| Some((*v.cols.get(c)?, match k { Key::Const(x) => Some(x), Key::Slot(_) => None })))
        .chain(v.eqs.iter().map(|&(c, x)| (c, Some(x)))).collect();
    v.src.names_one_row(&keyed) != crate::code_rule_dsl::facts::vtab::OneRow::No
}

/// Why step `i` of `s`'s key names at most one row, or `None` (a component's relation, or no such key known):
/// - every column bound, or none bound in a negation (a test: one answer, whether its row is there);
/// - a view's column whose rows the source reads by their own id (`reads_own`), or that it states has at most one row
///   a value (`Source::keys_rows`: `docof(n, d)` by `n`), bound; or columns it states name one row together
///   (`names_one_row`: `child(p, c, 0)` by `p` and the place);
/// - a derived input's key whose every value has at most one live row, measured (`Csr::at_most_one`).
fn at_most_one(s: &Section<steps::Plan>, i: usize) -> Option<&'static str> {
    let Some(Step::Atom { src: Src::In(rel, ix), keys, binds, neg, .. }) = s.steps.get(i) else { return None };
    if binds.is_empty() || *neg {
        return Some("a test");
    }
    let rel = s.bound(rel);
    match &rel.view {
        Some(v) => ((v.eqs.is_empty() && v.ids.is_none()
            && keys.iter().any(|&(c, k)| matches!(k, Key::Slot(_)) && (reads_own(v, c) || v.src.keys_rows(v.cols[c]))))
            || (keys.iter().any(|&(_, k)| matches!(k, Key::Slot(_))) && names_one_row(v, keys)))
            .then_some("a view's key"),
        None => s.bound(ix).at_most_one(rel).then_some("measured"),
    }
}

/// Per step, whether it is a lookup, not ranged: its rows are one row, a value computed from the key, not a loop over
/// candidates. A fused chunk reads its rows' with the chunk's others as computed columns (`rowcode`), and no lookup
/// starts a fused scan. `RERAIL_LOOKUPS=off` (a measurement aid, the run's setting) makes none. Two kinds:
/// - an atom of a view whose source reads its rows by their own id in a column the step's keys bind (`reads_own`): a
///   chunk reads them as one batch (`rowcode::ViewTest`), and the walk batches it as any node read (`kinds::OwnRead`);
/// - an atom of a view whose keys name at most one row together (`Source::names_one_row`: `child(p, c, 0)` by its
///   parent and place), one bound, that binds columns: a chunk asks it a row at a time (`cands::look`), the walk probes
///   it;
/// - an atom of a derived input whose key names at most one row (`Plan::one`, measured) and that binds columns: a
///   chunk asks it at once by the key's value-keyed index (`cands::ask_chunk`), and the walk probes it.
fn lookups(s: &Section<steps::Plan>, ranges: &[Option<Ranged>]) -> Vec<bool> {
    let on = rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_LOOKUPS").map_or(true, |v| v != "off"));
    s.steps.iter().enumerate().map(|(i, st)| {
        let Step::Atom { src: Src::In(rel, _), keys, binds, neg, .. } = st else { return false };
        on && ranges.get(i).is_none_or(Option::is_none) && match &s.bound(rel).view {
            Some(v) => (v.read_by_own() && v.cols.len() + v.eqs.len() <= READ
                && keys.iter().any(|&(c, k)| matches!(k, Key::Slot(_)) && reads_own(v, c)))
                || (!binds.is_empty() && !*neg && keys.iter().any(|&(_, k)| matches!(k, Key::Slot(_))) && names_one_row(v, keys)),
            None => !binds.is_empty() && !*neg && s.one.get(i).copied().unwrap_or(false),
        }
    }).collect()
}

/// Why step `i` of `s` is or is not a lookup (`lookups`), with the test's inputs: profiled, for `native_shapes.tsv`.
fn lookup_why(s: &Section<steps::Plan>, i: usize) -> String {
    let Some(Step::Atom { src, keys, .. }) = s.steps.get(i) else { return String::new() };
    let Src::In(rel, _) = src else { return "[not a relation]".to_owned() };
    let one = at_most_one(s, i).unwrap_or("many");
    let lookup = if s.lookups.get(i).copied().unwrap_or(false) { "LOOKUP" } else { "walk" };
    let Some(v) = &s.bound(rel).view else { return format!("[no view; {one}; {lookup}]") };
    let cols: Vec<String> = v.cols.iter().map(usize::to_string).collect();
    let keyed: Vec<String> = keys.iter().map(|&(c, _)| v.cols[c].to_string()).collect();
    let own: Vec<String> = keys.iter().filter(|&&(c, _)| reads_own(v, c)).map(|&(c, _)| v.cols[c].to_string()).collect();
    format!("[{one}; {lookup}; cols {}; keyed {}; own {}; eqs {:?}]", cols.join(" "), keyed.join(" "), own.join(" "), v.eqs)
}

/// Runs a join probe over the store; its new head tuples go to `fresh`. Returns the tuples it derived.
fn run_join(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh]) -> Result<u64> {
    run_join_limited(j, head, store, syms, fresh, None)
}

/// `run_join` under a limit (decision 0206), what it did handed back in `limited`.
fn run_join_limited(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], limited: Option<&mut Limited>) -> Result<u64> {
    walk_entry("probe");
    run_join_in_each(j, head, store, syms, fresh, &[], None, None, None, limited)
}

/// Runs a seed join: from its pairs when a level's batch made them (`level`), else by the host's walk.
fn run_seed(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], limited: Option<&mut Limited>) -> Result<u64> {
    match level::take(j) {
        Ok(Some(p)) => {
            level::run_counts().used.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            // From a level's pairs: unlimited.
            walk_entry("seed pairs");
            run_join_in(j, head, store, syms, fresh, &[], None, Some(&p))
        }
        Ok(None) => {
            WALK_SEED.with(|c| c.set(true));
            run_join_limited(j, head, store, syms, fresh, limited)
        }
        // The level's batch failed (a submission the device failed: its pairs partly written, none read): the
        // seed's own walk, as when no batch made them.
        Err(_) => {
            crate::code_rule_dsl::prof::count("level joins: a batch failed, its seeds walked on the host", 1);
            run_join_limited(j, head, store, syms, fresh, limited)
        }
    }
}

/// Sends a level's seed joins as one batch (decision 0100 §5): the launches sent.
pub fn prefetch_joins(conn: impl Scoped, specs: &[Join]) -> Result<usize> {
    level::prefetch(conn, specs)
}

/// Drops a chunk's pending pairs and what the lanes keep for it.
pub fn level_clear() {
    level::clear()
}

/// The level batches' launches, and the seeds run from their pairs.
pub fn level_counts() -> (u64, u64) {
    level::counts()
}

/// Runs `j` with `preset` slots bound, and its head rows appended to `out` (not added to any relation).
fn run_join_collect(j: &JoinRule, store: &Store, syms: &mut Interner, preset: &[(usize, i64)], out: &mut Vector<i64>) -> Result<u64> {
    walk_entry("collect");
    run_join_in(j, 0, store, syms, &mut [], preset, Some(out), None)
}

/// The join's rows for each value of slot `y` in turn, collected: `next` is handed the previous value's rows (empty
/// the first time) and gives the next value, or `None` to stop. One context for every value (a closure's search of
/// its edges, node after node), not one per value.
fn run_join_each(j: &JoinRule, store: &Store, syms: &mut Interner, y: usize, next: &mut dyn FnMut(&mut Vector<i64>) -> Option<i64>) -> Result<u64> {
    let mut one = |out: &mut Vector<i64>, v: &mut [i64]| next(out).map(|x| v[0] = x).is_some();
    run_join_each_row(j, store, syms, &[y], &mut one)
}

/// The join's rows for each binding of slots `ys` in turn, collected: `next` is handed the previous binding's rows
/// (empty the first time) and writes the next binding's values, one per slot of `ys`, or returns false to stop. One
/// context for every binding (a keyed closure's steps, row after row: decision 0570).
fn run_join_each_row(j: &JoinRule, store: &Store, syms: &mut Interner, ys: &[usize], next: &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool) -> Result<u64> {
    let mut out = rerail_blocks::vector::Vector::new();
    walk_entry("each binding");
    run_join_in_each(j, 0, store, syms, &mut [], &[], Some(&mut out), None, Some((ys, next)), None)
}

#[allow(clippy::too_many_arguments)]
fn run_join_in(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: Option<&mut Vector<i64>>, paired: Option<&level::Paired>) -> Result<u64> {
    run_join_in_each(j, head, store, syms, fresh, preset, collect, paired, None, None)
}

/// Whether a positive atom of `j` reads an input relation known to be empty, so the whole conjunction is: the CPU's
/// walk then returns at once (`run_join_in_each`), and the device encodes nothing for it (`device::run`, `submit`).
/// A lazy view's length is not known without enumerating it, so a view is known empty only once its rows were found.
pub fn reads_empty_input(j: &JoinRule) -> bool {
    j.steps.iter().any(|s| matches!(s, Step::Atom { src: Src::In(r, _), neg: false, .. } if { let r = j.bound(r); r.view.as_ref().map_or(r.n == 0, View::known_empty) }))
}

/// Measurement: whether each join runs under frames that name it (`RERAIL_JOIN_FRAMES`, a file), so a profiler's
/// samples split by rule: `framed`, and the `join-frame` lines `open_spec_within` writes to that file.
pub(crate) fn join_frames() -> bool {
    env_set!("RERAIL_JOIN_FRAMES")
}

/// Appends a `join-frame` line to the file `RERAIL_JOIN_FRAMES` names (a profiler's launch may drop the run's stderr).
pub(crate) fn join_frame_line(line: String) {
    use std::io::Write;
    let Some(path) = std::env::var_os("RERAIL_JOIN_FRAMES") else { return };
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let _ = f.write_all(format!("{line}\n").as_bytes()); }
}

/// Runs `f` under four frames, `frame_z::<Z>`, `frame_a::<A>`, `frame_b::<B>` and `frame_c::<C>`, whose numbers are
/// `spec`'s low 20 bits, 5 apiece: a profiler's stacks then show which join a sample is in (the `join-frame` lines map a digest to
/// its component, probe and head). Measurement only.
pub(crate) fn framed<K: FrameKind, R>(spec: u64, f: &mut dyn FnMut() -> R) -> R {
    macro_rules! pick {
        ($k:expr, $g:ident, $($a:expr),*) => { match $k {
            0 => $g::<0, K, R>($($a),*), 1 => $g::<1, K, R>($($a),*), 2 => $g::<2, K, R>($($a),*), 3 => $g::<3, K, R>($($a),*),
            4 => $g::<4, K, R>($($a),*), 5 => $g::<5, K, R>($($a),*), 6 => $g::<6, K, R>($($a),*), 7 => $g::<7, K, R>($($a),*),
            8 => $g::<8, K, R>($($a),*), 9 => $g::<9, K, R>($($a),*), 10 => $g::<10, K, R>($($a),*), 11 => $g::<11, K, R>($($a),*),
            12 => $g::<12, K, R>($($a),*), 13 => $g::<13, K, R>($($a),*), 14 => $g::<14, K, R>($($a),*), 15 => $g::<15, K, R>($($a),*),
            16 => $g::<16, K, R>($($a),*), 17 => $g::<17, K, R>($($a),*), 18 => $g::<18, K, R>($($a),*), 19 => $g::<19, K, R>($($a),*),
            20 => $g::<20, K, R>($($a),*), 21 => $g::<21, K, R>($($a),*), 22 => $g::<22, K, R>($($a),*), 23 => $g::<23, K, R>($($a),*),
            24 => $g::<24, K, R>($($a),*), 25 => $g::<25, K, R>($($a),*), 26 => $g::<26, K, R>($($a),*), 27 => $g::<27, K, R>($($a),*),
            28 => $g::<28, K, R>($($a),*), 29 => $g::<29, K, R>($($a),*), 30 => $g::<30, K, R>($($a),*), _ => $g::<31, K, R>($($a),*),
        } };
    }
    #[inline(never)]
    fn frame_c<const C: u64, K: FrameKind, R>(f: &mut dyn FnMut() -> R) -> R { std::hint::black_box((C, K::ID)); std::hint::black_box(f()) }
    #[inline(never)]
    fn frame_b<const B: u64, K: FrameKind, R>(c: u64, f: &mut dyn FnMut() -> R) -> R { std::hint::black_box((B, K::ID)); std::hint::black_box(pick!(c, frame_c, f)) }
    #[inline(never)]
    fn frame_a<const A: u64, K: FrameKind, R>(b: u64, c: u64, f: &mut dyn FnMut() -> R) -> R { std::hint::black_box((A, K::ID)); std::hint::black_box(pick!(b, frame_b, c, f)) }
    #[inline(never)]
    fn frame_z<const Z: u64, K: FrameKind, R>(a: u64, b: u64, c: u64, f: &mut dyn FnMut() -> R) -> R { std::hint::black_box((Z, K::ID)); std::hint::black_box(pick!(a, frame_a, b, c, f)) }
    pick!((spec >> 15) & 31, frame_z, spec & 31, (spec >> 5) & 31, (spec >> 10) & 31, f)
}

/// Which frames `framed` puts a run under: a join's (`JoinFrames`) or a stratum's (`StratumFrames`), told apart by the
/// frames' type in a profiler's symbols.
pub trait FrameKind { const ID: u8; }
pub struct JoinFrames;
impl FrameKind for JoinFrames { const ID: u8 = 0; }
pub struct StratumFrames;
impl FrameKind for StratumFrames { const ID: u8 = 1; }
/// A specialized executor's form (`forms::framed`).
pub struct FormFrames;
impl FrameKind for FormFrames { const ID: u8 = 2; }

/// Measurement (`RERAIL_JOIN_FRAMES`): runs stratum `key`'s `f` under frames that name it, as `framed` does a join's,
/// and writes a `stratum-frame` line mapping the frames' number to the key.
pub fn stratum_framed<R>(key: &dyn Fn() -> String, f: &mut dyn FnMut() -> R) -> R {
    if !join_frames() { return f() }
    let key = key();
    let h = { use std::hash::{Hash, Hasher}; let mut h = rustc_hash::FxHasher::default(); key.hash(&mut h); h.finish() };
    join_frame_line(format!("stratum-frame {h:016x} {key}"));
    framed::<StratumFrames, R>(h, f)
}

/// `RERAIL_PROF`: per plan (its head and steps, each named by its source), its calls and each step's rows in and out,
/// summed over the run (`walk_report`): the run's own (`run::local`, decision 0442), as the profile's counts are.
#[derive(Default)]
struct WalkPlans(std::sync::Mutex<std::collections::BTreeMap<String, (u64, Vec<[u64; 2]>)>>);

/// The plans whose walks entered the most steps, with their loops' rows (`RERAIL_PROF`), printed to stderr.
pub fn walk_report(top: usize) {
    if !crate::code_rule_dsl::prof::on() {
        return;
    }
    let plans = std::mem::take(&mut *crate::code_rule_dsl::logic::run::local::<WalkPlans>().0.lock().unwrap());
    let total: u64 = plans.values().map(|(_, c)| c.iter().map(|x| x[0]).sum::<u64>()).sum();
    // By shape: the steps' kinds alone, the entry and the relations' names left out.
    let mut shapes: std::collections::BTreeMap<String, (u64, u64)> = std::collections::BTreeMap::new();
    for (k, (_, c)) in &plans {
        let shape: Vec<&str> = k.lines().skip(1).map(|l| l.split(' ').next().unwrap_or("")).collect();
        let e = shapes.entry(shape.join(" > ")).or_default();
        e.0 += 1;
        e.1 += c.iter().map(|x| x[0]).sum::<u64>();
    }
    let mut sh: Vec<_> = shapes.into_iter().collect();
    sh.sort_by_key(|(_, (_, e))| std::cmp::Reverse(*e));
    let mut acc = 0u64;
    eprintln!("walk shapes: {} shapes of {} plans", sh.len(), plans.len());
    for (n, (k, (np, e))) in sh.iter().enumerate() {
        acc += e;
        if n < 40 || [50, 100, 200, 400].contains(&n) {
            eprintln!("  shape {n:4}: {e:>11} steps ({:5.1}%, cumulative {:5.1}%), {np} plans: {k}", 100.0 * *e as f64 / total.max(1) as f64, 100.0 * acc as f64 / total.max(1) as f64);
        }
    }
    let mut by: Vec<_> = plans.into_iter().collect();
    by.sort_by_key(|(_, (_, c))| std::cmp::Reverse(c.iter().map(|x| x[0]).sum::<u64>()));
    eprintln!("walk plans: {} plans, {total} steps entered", by.len());
    for (k, (calls, c)) in by.iter().take(top) {
        let e: u64 = c.iter().map(|x| x[0]).sum();
        eprintln!("== {e} steps entered ({:.1}%), {calls} calls: {}", 100.0 * e as f64 / total.max(1) as f64, k.lines().next().unwrap_or(""));
        for (i, (line, x)) in k.lines().skip(1).zip(c).enumerate() {
            eprintln!("   {i:2} {:>12} in {:>12} out  {line}", x[0], x[1]);
        }
    }
}

thread_local! {
    /// The walk's entry, for its tallies (`RERAIL_PROF`): set by the caller, taken by the walk.
    static WALK_ENTRY: std::cell::Cell<&'static str> = const { std::cell::Cell::new("other") };
    static WALK_SEED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
fn walk_entry(e: &'static str) {
    WALK_ENTRY.with(|c| c.set(e));
}

#[allow(clippy::too_many_arguments)]
fn run_join_in_each(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: Option<&mut Vector<i64>>,
                    paired: Option<&level::Paired>, each: Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limited: Option<&mut Limited>) -> Result<u64> {
    // The join's thread CPU, the walk's or the class's (`SetfixCounts::join_ns`).
    let (c0, runs0) = (thread_cpu(), j.class_runs.get());
    why_unplanned(if each.is_some() { "walk: for each value" } else if paired.is_some() { "walk: a level's pairs" } else { "walk: no first scan of a range" });
    // Its plan writes its rows sorted (pass 1, `plan_orders`): a run of their own, sorted as planned.
    // Else its rows a run it sorts until its plan starts one of an order it derives (`plan_open`).
    let writes = collect.is_none() && head < fresh.len();
    let sorted = writes && j.write_sorted.load(std::sync::atomic::Ordering::Relaxed);
    if sorted {
        fresh[head].plan_sorted(true);
    } else if writes {
        fresh[head].plan_open();
    }
    let out = run_join_in_each_framed(j, head, store, syms, fresh, preset, collect, paired, each, limited);
    if sorted {
        fresh[head].plan_sorted(false);
    } else if writes {
        fresh[head].plan_close();
    }
    why_unplanned("another writer");
    let by = usize::from(j.class_runs.get() != runs0);
    run_counts().join_ns[by].fetch_add(((thread_cpu() - c0) * 1e9) as u64, std::sync::atomic::Ordering::Relaxed);
    out
}

#[allow(clippy::too_many_arguments)]
fn run_join_in_each_framed(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: Option<&mut Vector<i64>>,
                    paired: Option<&level::Paired>, each: Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, limited: Option<&mut Limited>) -> Result<u64> {
    if join_frames() {
        let mut args = Some((syms, fresh, collect, each, limited));
        return framed::<JoinFrames, _>(j.spec, &mut || {
            let (syms, fresh, collect, each, limited) = args.take().expect("a join runs once");
            run_join_in_each_unframed(j, head, store, syms, fresh, preset, collect, paired, each, limited)
        });
    }
    run_join_in_each_unframed(j, head, store, syms, fresh, preset, collect, paired, each, limited)
}

/// The columns of step `i`'s scan that `scan_order` puts its rows in order on, in turn: those of the next step's key
/// its probe's order leads with (constants hold no order).
pub(super) fn scan_by(j: &JoinRule, store: &Store, i: usize, binds: &[(usize, usize)]) -> Option<Vector<usize>> {
    let Some(Step::Atom { src, keys, .. }) = j.steps.get(i + 1) else { return None };
    let cols: Vector<usize> = keys.iter().map(|&(c, _)| c).collect();
    let (index, m) = match src {
        Src::Delta(r) | Src::Full(r) => store.rels[*r].best(&cols)?,
        Src::FullMulti(r, mc) => store.rels[*r].best(mc)?,
        Src::In(rel, ix) => { let (rel, ix) = j.src_in(rel, ix); let index = ix.runs(rel)?; let m = index.served(|c| ix.cols.contains(c)); (index, m) }
    };
    // A hash-led order's keys in no order of their columns: no scan's order serves its probes.
    if index.is_hashed() {
        return None;
    }
    let mut by: Vector<usize> = rerail_blocks::vector::Vector::new();
    for c in &index.key_cols()[..m] {
        let &(_, key) = keys.iter().find(|(kc, _)| kc == c)?;
        if let Key::Slot(s) = key {
            let col = binds.iter().find(|&&(_, b)| b == s)?.0;
            if !by.contains(&col) {
                by.push(col);
            }
        }
    }
    (!by.is_empty()).then_some(by)
}

/// The rows of step `i`'s scan (`cands`, a range of at least `SCAN_SORTED` rows) in the order of the key step
/// `i + 1` probes with, when the scan binds all of that key: the next step's probes then come as one sorted batch,
/// each starting where the last ended in each run (`Index::find_at`), and read each run once, in order.
/// `left`: the rows to read are these (a cut's rows left, in the order its walk read them, `Rows0::order`) of
/// the range: in the key's order when they are already (`None`), else sorted. A walk going on from a cut sorted
/// all of the range again, then filtered it (decision 0294: a seed cut at each check, 7 sorts of 2.2 M rows).
/// `pre`: the range's rows already read, each with its values by column (`walked_in_order`), read from there.
pub(super) fn scan_order(j: &JoinRule, store: &Store, i: usize, rows: cands::Rows<'_>, cands: &Cands<'_>, binds: &[(usize, usize)], left: Option<&[u32]>, pre: Option<&[(u32, [i64; READ])]>) -> Option<Vector<u32>> {
    use self::cands::Rows;
    const SCAN_SORTED: u32 = 256;
    let &Cands::Range(lo, hi) = cands else { return None };
    let n = left.map_or((hi - lo) as usize, <[u32]>::len);
    if n < SCAN_SORTED as usize || j.fused_at(i).is_some() {
        return None;
    }
    let Some(Step::Atom { src, keys, .. }) = j.steps.get(i + 1) else { return None };
    if keys.is_empty() {
        return None;
    }
    let cols: Vector<usize> = keys.iter().map(|&(c, _)| c).collect();
    let (index, m) = match src {
        Src::Delta(r) | Src::Full(r) => store.rels[*r].best(&cols)?,
        Src::FullMulti(r, mc) => store.rels[*r].best(mc)?,
        Src::In(rel, ix) => { let (rel, ix) = j.src_in(rel, ix); let index = ix.runs(rel)?; let m = index.served(|c| ix.cols.contains(c)); (index, m) }
    };
    // A hash-led order's keys in no order of their columns: the scan's rows are not sorted for its probes.
    if m == 0 || index.is_hashed() {
        return None;
    }
    // Each of the order's key columns, from this step's row: a column it binds, or a constant.
    enum From { Col(usize), Const(i64) }
    let mut from = Vec::with_capacity(m);
    for c in &index.key_cols()[..m] {
        let &(_, key) = keys.iter().find(|(kc, _)| kc == c)?;
        from.push(match key {
            Key::Const(v) => From::Const(v),
            Key::Slot(s) => From::Col(binds.iter().find(|&&(_, b)| b == s)?.0),
        });
    }
    // The scan's rows known sorted by the probes' key (decision 0187): its columns in turn (constants hold no
    // order).
    let mut by: Vector<usize> = rerail_blocks::vector::Vector::new();
    for f in &from {
        if let From::Col(c) = *f && !by.contains(&c) {
            by.push(c);
        }
    }
    let known: Vec<(usize, usize)> = if left.is_some() || !runs::known_beyond_runs() { Vec::new() } else { match rows {
        Rows::In(r) => r.orders().within(&by, lo, hi),
        Rows::Comp(r) => r.sorted.within(&by, lo, hi),
        Rows::Source(_) => Vec::new(),
    }.into_iter().map(|(a, b)| ((a - lo) as usize, (b - lo) as usize)).collect() };
    if known == [(0, n)] {
        // In the key's order already: the scan's rows as they are.
        runs::presorted::site_known(runs::presorted::SCAN, n as u64);
        return None;
    }
    // The row at each place, and each place's key values; many rows are read in parts at once (decision 0294), as
    // the morsels read them.
    let id_at = |p: usize| left.map_or(lo + p as u32, |l| l[p]);
    let mut vals = vec![0i64; n * m];
    let read = |part: &mut [i64], first: usize| for (r, out) in part.chunks_exact_mut(m).enumerate() {
        if let Some(pre) = pre {
            let v = &pre[first + r].1;
            for (o, f) in out.iter_mut().zip(&from) { *o = match *f { From::Col(c) => v[c], From::Const(x) => x }; }
            continue;
        }
        let row = rows.row(id_at(first + r));
        for (o, f) in out.iter_mut().zip(&from) { *o = match *f { From::Col(c) => row.at(c), From::Const(v) => v }; }
    };
    if n >= runs::PAR_ROWS && crate::threads::max() > 1 {
        let size = n.div_ceil(crate::threads::max() * 4);
        crate::threads::scope(|jobs| for (p, part) in vals.chunks_mut(size * m).enumerate() {
            jobs.spawn("a scan's keys read", move |_| read(part, p * size));
        });
    } else {
        read(&mut vals, 0);
    }
    let cmp = |a: u32, b: u32| vals[a as usize * m..][..m].cmp(&vals[b as usize * m..][..m]);
    let key_cmp = cmp;
    // Rows a cut left come in the order their walk read them: in this key's order where the walk's order was
    // the same (one pass tells), and then they are read as they are.
    let known: Vec<(usize, usize)> = match left {
        Some(_) if (1..n).all(|p| key_cmp(p as u32 - 1, p as u32).is_le()) => {
            runs::presorted::site_known(runs::presorted::SCAN, n as u64);
            run_counts().left_in_order.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
            return None;
        }
        _ => known,
    };
    let mut order: Vector<u32> = (0..n as u32).collect();
    runs::presorted::site(runs::presorted::SCAN, n, |i| key_cmp(i as u32 - 1, i as u32).is_gt());
    // The stretches not known sorted are sorted, then every piece merged (several in-order ranges are merged,
    // not sorted again).
    let taken = runs::sort_pieces(&mut order, &known, |v| { runs::sort_keyed(v, m, |q, i| vals[q as usize * m + i], cmp); }, |a, b| key_cmp(a, b).is_le());
    runs::presorted::site_known(runs::presorted::SCAN, taken as u64);
    Some(order.into_iter().map(|q| id_at(q as usize)).collect())
}

#[cfg(any(test, feature = "test-hooks"))]
thread_local! {
    /// The rows this thread's fresh rows compared with the last offered to find their order (`breaks`): none in a
    /// planned run (AD-010).
    pub static ROWS_COMPARED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

thread_local! {
    /// Profiled: why the writer running on this thread plans no run of an order it derives (AD-010), its rows a run it
    /// sorts: read by a cut leaving rows in no recorded order.
    static WHY_UNPLANNED: std::cell::Cell<&'static str> = const { std::cell::Cell::new("another writer") };
}

/// Profiled: a join's spec as one line, its component relations named (`d<i>`/`c<i>` as `d<i>=<table>`), for the
/// profile's details of a writer with no planned run.
pub(super) fn spec_line(j: &JoinRule, store: &Store) -> String {
    let Some(p) = j.planned.as_ref() else { return String::new() };
    let mut t = p.spec.to_text().replace('\n', " ; ");
    for (i, r) in store.rels.iter().enumerate().rev() {
        t = t.replace(&format!(" d{i} "), &format!(" d{i}={} ", r.table)).replace(&format!(" c{i} "), &format!(" c{i}={} ", r.table));
    }
    t
}

/// Whether a planned order is checked against the rows made in a release build too (`RERAIL_ORDER_VERIFY=1`): a
/// corpus run's check of the plans' orders (AD-012). Debug builds always check.
pub(super) fn order_verify() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_ORDER_VERIFY").as_deref() == Ok("1"))
}

/// A row made out of the order its plan says (`order_verify`): a debug build stops; a release build counts it by
/// relation and says the first one of each.
pub(super) fn order_violated(table: &str, on: &[usize], last: &[i64], row: &[i64], spec: &str) {
    if cfg!(debug_assertions) {
        panic!("{table}: a head row out of the order its plan derives ({on:?}): {row:?} after {last:?}\n{spec}");
    }
    static SAID: std::sync::Mutex<Option<std::collections::HashSet<String>>> = std::sync::Mutex::new(None);
    if SAID.lock().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(Default::default).insert(table.to_string()) {
        eprintln!("RERAIL_ORDER_VERIFY: {table}: a head row out of the order its plan derives ({on:?}): {row:?} after {last:?} :: {spec}");
    }
    crate::code_rule_dsl::prof::count_named_args(format_args!("order verify: rows out of their plan's order, of {table}"), 1);
}

/// How a writer whose plan's order is `arrives` writes a head whose first order is `first` (AD-010, AD-013): in planned
/// runs in that order (`Some(None)`), in runs led by its first `m` columns alone (`Some(Some(m))`: the longest leading
/// part the order holds), or in none (`None`).
pub(super) fn led_by(arrives: &crate::code_rule_dsl::logic::plan::arrives::Arrives, first: &[usize]) -> Option<Option<usize>> {
    if arrives.holds(first) {
        return Some(None);
    }
    (1..first.len()).rev().find(|&m| arrives.holds(&first[..m])).map(Some)
}

/// A walk's or a class's plan as `order_violated` says it: its first scan's step, the slots bound before, the item
/// left out, each step's item and its probe's order (`probe_order`).
pub(super) fn plan_detail(j: &JoinRule, store: &Store, class: bool, first: usize) -> String {
    let Some(p) = j.planned.as_ref() else { return "no plan kept".into() };
    let probes: Vec<String> = j.steps.iter().enumerate().map(|(k, st)| format!("{k}@{}:{:?}", p.items[k], probe_order(j, store, class, st))).collect();
    format!("{} first step {first}, pre {:?}, skip {:?}, steps {}", if class { "class" } else { "walk" }, p.pre, p.skip, probes.join(" "))
}

/// Profiled: the reason the writer on this thread writes no planned run.
pub(super) fn why_unplanned(why: &'static str) {
    WHY_UNPLANNED.with(|c| c.set(why));
}

/// The order a join's head rows arrive in by its plan (`arrives::of_join`, AD-009), where its first atom (step `i`)
/// scans the range `lo..hi` of rows recorded (`ranges`, `Sorted::ranges`) in runs of orders back to back: for each run,
/// its first row and the head's order from it, each later atom's rows for a key in its probe's order (`probe_order`,
/// the walk's or the class's, `class`), each step's bindings put in order by `regroups`' slot (a keyed batch's). Each
/// run's head rows are a run of their own (a document's, a write's); where several runs feed one keyed batch, its
/// bindings come from several, so the order after its key is not carried. `unknown`: a step whose rows for a key come
/// in no order known (a level's pairs' right rows, in row order). `Err`, why not: a step before `i` may read rows (the
/// scan is not the first's), the range lies in no recorded order, or the plan derives no order.
pub(super) fn planned_arrives(j: &JoinRule, store: &Store, class: bool, i: usize, ranges: &[(u32, u32, Vec<usize>)], lo: u32, hi: u32, regroups: &[Option<usize>], unknown: Option<usize>) -> std::result::Result<Vec<(u32, crate::code_rule_dsl::logic::plan::arrives::Arrives)>, &'static str> {
    use crate::code_rule_dsl::logic::plan::arrives::{Arrives, Runs, of_join};
    let Planned { spec, pre, skip, items } = &**j.planned.as_ref().ok_or("no plan kept")?;
    if j.steps[..i].iter().any(|s| matches!(s, Step::Atom { .. } | Step::Scalar { .. } | Step::StrJoin { .. } | Step::Unused { .. })) {
        return Err("a step before its scan reads rows");
    }
    if ranges.is_empty() {
        return Err("its scan's range in no recorded order");
    }
    // The runs tile the range, each in an order.
    let mut at = lo;
    for (a, b, cols) in ranges {
        if *a != at || cols.is_empty() {
            return Err("its scan's range partly in a recorded order");
        }
        at = *b;
    }
    if at != hi {
        return Err("its scan's range partly in a recorded order");
    }
    let first = spec.items.iter().enumerate().position(|(at, item)| Some(at) != *skip && matches!(item, spec::JoinItem::Atom { neg: false, .. })).ok_or("no first atom")?;
    let regroup = |at: usize| items.iter().position(|&x| x == at).and_then(|step| regroups.get(step).copied().flatten());
    let runs = if ranges.len() == 1 { Runs::One } else { Runs::Many };
    let mut out: Vec<(u32, Arrives)> = Vec::with_capacity(ranges.len());
    for (a, _, cols) in ranges {
        // Runs of one order give one head order: found once.
        if let Some(k) = ranges[..out.len()].iter().position(|r| r.2 == *cols) {
            let prev = out[k].1.clone();
            out.push((*a, prev));
            continue;
        }
        let arrives = of_join(spec, pre, *skip, &mut |at, _, _| {
            if at == first {
                return Arrives::on(cols).map(|a| Arrives { runs, ..a });
            }
            let step = items.iter().position(|&x| x == at)?;
            if Some(step) == unknown {
                return None;
            }
            probe_order(j, store, class, &j.steps[step]).and_then(|c| Arrives::on(&c))
        }, &mut |at| regroup(at)).ok_or("its plan derives no order of its head")?;
        out.push((*a, arrives));
    }
    Ok(out)
}

/// The order a join's head rows arrive in by its plan (`arrives::of_join`), where its first atom (step `i`) is probed
/// by a key (its constants, or slots bound before the walk): one probe's rows, in its probe's order (`probe_order`,
/// the walk's or the class's, `class`), each later atom's for a key in its own. `Err`, why not.
pub(super) fn probed_arrives(j: &JoinRule, store: &Store, class: bool, i: usize, regroups: &[Option<usize>]) -> std::result::Result<crate::code_rule_dsl::logic::plan::arrives::Arrives, &'static str> {
    let first = probe_order(j, store, class, &j.steps[i]).ok_or("its first atom's probe in no order known")?;
    arrives_from(j, store, class, i, &first, regroups)
}

/// The order a join's head rows arrive in by its plan (`arrives::of_join`), its first atom's (step `i`) rows read in
/// order on `first` (one run), each later atom's for a key in its probe's order (`probe_order`). `Err`, why not.
pub(super) fn arrives_from(j: &JoinRule, store: &Store, class: bool, i: usize, first: &[usize], regroups: &[Option<usize>]) -> std::result::Result<crate::code_rule_dsl::logic::plan::arrives::Arrives, &'static str> {
    use crate::code_rule_dsl::logic::plan::arrives::{Arrives, of_join};
    let Planned { spec, pre, skip, items } = &**j.planned.as_ref().ok_or("no plan kept")?;
    if j.steps[..i].iter().any(|s| matches!(s, Step::Atom { .. } | Step::Scalar { .. } | Step::StrJoin { .. } | Step::Unused { .. })) {
        return Err("a step before its scan reads rows");
    }
    let at_first = items[i];
    let regroup = |at: usize| items.iter().position(|&x| x == at).and_then(|step| regroups.get(step).copied().flatten());
    let arrives = of_join(spec, pre, *skip, &mut |at, _, _| {
        if at == at_first {
            return Arrives::on(first);
        }
        let step = items.iter().position(|&x| x == at)?;
        probe_order(j, store, class, &j.steps[step]).and_then(|c| Arrives::on(&c))
    }, &mut |at| regroup(at));
    arrives.ok_or("its plan derives no order of its head")
}

/// The order a join's head rows arrive in by its plan, ahead of any wave (the design "Planned Row Orders", step 4,
/// pass 1): its first atom's rows as they are stored (a scan: its source's one recorded order over every row, a
/// component relation's its first order; a probe: `probe_order`), each later atom's rows for a key in its probe's
/// order. `None` where it derives no order: a step before its first atom reads rows, or its first atom's rows lie in
/// no one order.
pub(super) fn natural_arrives(j: &JoinRule, store: &Store, class: bool) -> Option<crate::code_rule_dsl::logic::plan::arrives::Arrives> {
    use crate::code_rule_dsl::logic::plan::arrives::{Arrives, Runs, of_join};
    let Planned { spec, pre, skip, items } = &**j.planned.as_ref()?;
    let i = j.steps.iter().position(|s| matches!(s, Step::Atom { neg: false, .. }))?;
    if j.steps[..i].iter().any(|s| matches!(s, Step::Atom { .. } | Step::Scalar { .. } | Step::StrJoin { .. } | Step::Unused { .. })) {
        return None;
    }
    let Step::Atom { src, keys, .. } = &j.steps[i] else { return None };
    // A component's scan narrowed by a range reads its rows through its order that leads with the range's column
    // (`ranged_order`, `Rel::scan_within`).
    let ranged = |r: usize| j.ranges.get(i).copied().flatten().and_then(|g| store.rels[r].idx.iter().find(|ix| ix.cols.first() == Some(&g.col))).map_or(&store.rels[r].idx[0].cols, |ix| &ix.cols);
    let first: Arrives = if !keys.is_empty() {
        Arrives::on(&probe_order(j, store, class, &j.steps[i])?)?
    } else {
        match src {
            Src::Delta(r) => Arrives { runs: Runs::PerWave, ..Arrives::on(ranged(*r))? },
            Src::Full(r) => Arrives { runs: Runs::Many, ..Arrives::on(ranged(*r))? },
            Src::FullMulti(r, _) => Arrives { runs: Runs::Many, ..Arrives::on(&store.rels[*r].idx[0].cols)? },
            Src::In(r, _) => {
                let rel = j.bound(r);
                let runs = rel.runs();
                let cols = runs.first().map(|r| r.2.clone())?;
                // Every row in a run of one order (a view's: a run a document).
                if cols.is_empty() || runs.iter().any(|r| r.2 != cols) || runs.iter().map(|r| (r.1 - r.0) as usize).sum::<usize>() != rel.len() {
                    return None;
                }
                Arrives { runs: if runs.len() == 1 { Runs::One } else { Runs::Many }, ..Arrives::on(&cols)? }
            }
        }
    };
    let at_first = items[i];
    of_join(spec, pre, *skip, &mut |at, _, _| {
        if at == at_first {
            return Some(first.clone());
        }
        let step = items.iter().position(|&x| x == at)?;
        probe_order(j, store, class, &j.steps[step]).and_then(|c| Arrives::on(&c))
    }, &mut |_| None)
}

/// Pass 1 of the design "Planned Row Orders", step 4: each relation of a component not yet holding rows stores them
/// in the order that costs its writers least to write in: each writer's rows arrive in an order (`natural_arrives`),
/// and a writer whose order leads with none of the relation's first order sorts its rows into it (priced at its
/// rows, as its plan estimates them, by their logarithm). The candidates are each writer's order and the one every
/// writer holds (`arrives::together`), each completed by the relation's other columns in turn. The key sets its
/// readers' probes asked of its first order (`want`) go to an order of their own where that order does not answer
/// them. A writer reading its relation's delta carries the relation's order, so the plan is found again until it
/// holds (three times at most). Then every writer of the component whose rows lead with none of its relation's first
/// order is planned to write them sorted (`JoinRule::write_sorted`).
fn plan_orders(store: &mut Store, probes: &[ProbeRule]) {
    use crate::code_rule_dsl::logic::plan::arrives::{Arrives, together};
    let writers_of = |r: usize| probes.iter().filter(move |p| p.head == r).flat_map(|p| {
        let body = match &p.body { Body::Join(j) => Some(&**j), _ => None };
        body.into_iter().chain(p.whole.as_ref())
    });
    // A writer's rows as its plan estimates them (at least one).
    let rows = |j: &JoinRule| j.est.last().copied().filter(|r| r.is_finite()).unwrap_or(1.0).max(1.0);
    // What a writer of `rows` rows arriving in `arrives` costs to write in `cols`: nothing in it, its ties' sort
    // where it leads with some of it, a sort where it leads with none.
    let price = |arrives: Option<&Arrives>, rows: f64, cols: &[usize]| match arrives.and_then(|a| led_by(a, cols)) {
        Some(None) => 0.0,
        Some(Some(_)) => rows,
        None => rows * rows.log2().max(1.0),
    };
    let complete = |order: &[usize], k: usize| -> Vector<usize> {
        let mut cols: Vector<usize> = order.iter().copied().filter(|&c| c < k).collect();
        for c in 0..k {
            if !cols.contains(&c) {
                cols.push(c);
            }
        }
        cols
    };
    for _ in 0..3 {
        let mut planned: Vec<(usize, Vector<usize>, f64)> = Vec::new();
        for (r, rel) in store.rels.iter().enumerate() {
            if rel.n > 0 || rel.lat.is_some() || rel.ordered || rel.k == 0 {
                continue;
            }
            let writers: Vec<(Option<Arrives>, f64)> = writers_of(r).map(|j| (natural_arrives(j, store, j.class_runs.get() > 0), rows(j))).collect();
            if writers.iter().all(|w| w.0.is_none()) {
                continue;
            }
            let mut candidates: Vec<Vector<usize>> = vec![rel.idx[0].cols.clone()];
            let known: Vec<Arrives> = writers.iter().filter_map(|w| w.0.clone()).collect();
            let all = known.split_first().and_then(|(first, rest)| together(first, rest));
            for a in all.iter().chain(known.iter()) {
                candidates.push(complete(&a.cols, rel.k));
            }
            let cost = |cols: &[usize]| writers.iter().map(|(a, n)| price(a.as_ref(), *n, cols)).sum::<f64>();
            // The cheapest; of equal ones, the first (the readers' choice, then the order every writer holds).
            let mut best = (cost(&candidates[0]), 0);
            for (i, c) in candidates.iter().enumerate().skip(1) {
                let x = cost(c);
                if x < best.0 {
                    best = (x, i);
                }
            }
            if best.1 != 0 {
                planned.push((r, candidates[best.1].clone(), best.0));
            }
        }
        if planned.is_empty() {
            break;
        }
        for (r, cols, cost) in planned {
            let rel = &mut store.rels[r];
            let asked = std::mem::take(&mut rel.serves[0]);
            if crate::code_rule_dsl::logic::profile::on() {
                crate::code_rule_dsl::logic::profile::decision("relations stored in their writers' order (Planned Row Orders, step 4, pass 1)", || format!("{}: {:?}, was {:?}, its writers' sorts priced {cost:.0}", rel.table, &cols[..], &rel.idx[0].cols[..]));
            }
            rel.idx[0] = runs::Index::led(cols);
            for set in asked {
                rel.want(&set);
            }
        }
    }
    // Each writer whose rows lead with none of its relation's first order writes them sorted.
    for (r, rel) in store.rels.iter().enumerate() {
        if rel.k == 0 {
            continue;
        }
        for j in writers_of(r) {
            plan_write(j, store, r);
        }
    }
}

/// Pass 1's plan of writer `j`'s write into relation `head` (the design "Planned Row Orders", step 4): where its rows
/// lead with none of the relation's first order (`natural_arrives`, `led_by`), it writes them sorted
/// (`JoinRule::write_sorted`). Made for each writer at its component's open (`plan_orders`), and again for a writer
/// planned again (`Reprobe`).
fn plan_write(j: &JoinRule, store: &Store, head: usize) {
    let Some(rel) = store.rels.get(head).filter(|r| r.k > 0) else { return };
    let a = natural_arrives(j, store, j.class_runs.get() > 0);
    let sorted = a.as_ref().and_then(|a| led_by(a, &rel.idx[0].cols)).is_none();
    j.write_sorted.store(sorted, std::sync::atomic::Ordering::Relaxed);
    if sorted && crate::code_rule_dsl::logic::profile::on() {
        let rows = j.est.last().copied().filter(|r| r.is_finite()).unwrap_or(1.0).max(1.0);
        crate::code_rule_dsl::logic::profile::decision("writers that write their rows sorted (Planned Row Orders, step 4, pass 1)", || format!("{}: {rows:.0} rows, its order {:?} :: {}", rel.table, a.as_ref().map(|a| &a.cols), spec_line(j, store)));
    }
}

/// The order a later atom's rows come in for one key (step 4 of "Planned Row Orders"): its relation's columns, the
/// key's among them or not (`arrives::of_join` passes over those it binds). By the read the walk's probe
/// (`cands::candidates`) or the class's (`class_site::ordered_as`, `class`) makes of it:
/// - an index's runs (`runs::Index`): one run (of the wave's, for a delta) gives a key's rows on its columns past the
///   key, then by id; several runs, or rows pushed since it was made (`Cands::Pending`), none;
/// - a derived input's rows by value (`Csr::by_value`) or a lattice's keyed row: by id, at most one for the latter;
/// - ids in row order are the input's own order where it lies in one recorded run whole (`InRel::runs`);
/// - a view's probes, a block's group, a probe of a component with no order: none.
pub(super) fn probe_order(j: &JoinRule, store: &Store, class: bool, step: &Step) -> Option<Vec<usize>> {
    let Step::Atom { src, keys, neg: false, .. } = step else { return None };
    let kcols: Vec<usize> = keys.iter().map(|&(c, _)| c).collect();
    match src {
        Src::In(r, x) => {
            let (rel, ix) = j.src_in(r, x);
            let all = || (0..rel.k).collect::<Vec<usize>>();
            if ix.keyed {
                // One row a key (`InRel::keyed_rows`): in every order.
                return Some(all());
            }
            if rel.view.is_some() || rel.ndead != 0 {
                return None;
            }
            let lying = || match rel.runs().as_slice() {
                [(0, n, c)] if *n as usize == rel.len() => Some(c.clone()),
                _ => None,
            };
            if kcols.is_empty() {
                return lying();
            }
            // The walk reads a one-column key by value first, the class by the index's runs first: both by id within
            // the key where the index holds the key's column alone.
            let by_value = kcols.len() == 1 && ix.by_value_kind();
            if ix.runs_kind() && !(by_value && !class) {
                let index = ix.runs(rel)?;
                if index.runs_held() != 1 {
                    return None;
                }
                let m = index.served(|c| kcols.contains(c));
                let mut cols: Vec<usize> = index.key_cols()[m..].to_vec();
                let rest: Vec<usize> = lying()?.into_iter().filter(|c| !cols.contains(c)).collect();
                cols.extend(rest);
                return Some(cols);
            }
            if by_value && (!class || !ix.blocked()) {
                return lying();
            }
            None
        }
        Src::Delta(r) | Src::Full(r) | Src::FullMulti(r, _) => {
            let rel = &store.rels[*r];
            let delta = matches!(src, Src::Delta(_));
            let cols: Vec<usize> = match src { Src::FullMulti(_, c) => c.to_vec(), _ => kcols };
            if cols.is_empty() {
                return None;
            }
            let (index, m) = rel.best(&cols)?;
            if !delta && rel.indexed < rel.n {
                return None;
            }
            if index.runs_of(delta.then_some(rel.wave)) != 1 {
                return None;
            }
            Some(index.key_cols()[m..].to_vec())
        }
    }
}

/// The order a first scan (step `i`, no key) narrowed by a later comparison's range (`j.ranges`, `Ranged`) reads its
/// rows in, as `cands::candidates` reads them under the range (`within`): a component relation's through its order
/// that leads with the range's column (`Rel::scan_within`), in that order where it is one run over every row; an
/// input's as they lie where every row lies in one recorded run that leads with it (`cands::scan_within`, two
/// searches). `None`: none known (an order of several runs, rows not yet in it, a view's source's range lookup).
pub(super) fn ranged_order(j: &JoinRule, store: &Store, i: usize) -> Option<Vec<usize>> {
    let Step::Atom { src, keys, neg: false, .. } = &j.steps[i] else { return None };
    let c = j.ranges.get(i).copied().flatten()?.col;
    if !keys.is_empty() {
        return None;
    }
    match src {
        Src::Delta(r) | Src::Full(r) => {
            let rel = &store.rels[*r];
            let delta = matches!(src, Src::Delta(_));
            let ix = rel.idx.iter().find(|ix| ix.cols.first() == Some(&c))?;
            if !delta && rel.indexed < rel.n {
                return None;
            }
            (ix.runs_of(delta.then_some(rel.wave)) == 1).then(|| ix.cols.to_vec())
        }
        Src::In(r, ix) => {
            // Read through its step's order on the range's column (`index_then`, `cands::candidates`): that order.
            if j.bound(ix).then == Some(c) {
                return Some(vec![c]);
            }
            let rel = j.bound(r);
            match rel.runs().as_slice() {
                [(0, n, cols)] if *n as usize == rel.len() && cols.first() == Some(&c) => Some(cols.clone()),
                _ => None,
            }
        }
        Src::FullMulti(..) => None,
    }
}

/// A first scan (step `i`, no key) narrowed by a range whose rows `cands::candidates` reads from its range as they lie
/// (`Cands::Range`, the rows the range holds among them): a component's with no order that leads with the range's
/// column (`Rel::scan_within`'s none), an input's but a view's whose source reads the range itself
/// (`cands::scan_within`'s `range_lookup`). Its source, and whether it is.
pub(super) fn ranged_as_lies<'a>(j: &'a JoinRule, store: &Store, i: usize) -> Option<(&'a Src, bool)> {
    let Step::Atom { src, keys, neg: false, .. } = &j.steps[i] else { return None };
    let c = j.ranges.get(i).copied().flatten()?.col;
    if !keys.is_empty() {
        return None;
    }
    let lies = match src {
        Src::Delta(r) | Src::Full(r) => !store.rels[*r].idx.iter().any(|ix| ix.cols.first() == Some(&c)),
        // Read through its step's order on the range's column (`index_then`): not as it lies (`ranged_order`).
        Src::In(_, ix) if j.bound(ix).then == Some(c) => false,
        Src::In(r, _) => {
            let rel = j.bound(r);
            let n = rel.len() as u32;
            rel.orders().within(&[c], 0, n) == [(0, n)] || !rel.view.as_ref().is_some_and(|v| v.ids.is_none() && v.eqs.is_empty() && v.src.range_indexed(v.cols[c]))
        }
        Src::FullMulti(..) => false,
    };
    Some((src, lies))
}

/// The order a join's head rows arrive in by its plan where its first scan (step `i`) is narrowed by a range
/// (`ranged_order`): each binding's rows in that order, one run.
pub(super) fn ranged_arrives(j: &JoinRule, store: &Store, class: bool, i: usize, regroups: &[Option<usize>]) -> std::result::Result<crate::code_rule_dsl::logic::plan::arrives::Arrives, &'static str> {
    let first = ranged_order(j, store, i).ok_or("its first scan's range in no order known")?;
    arrives_from(j, store, class, i, &first, regroups)
}

/// The head rows a walk made with its plan's order checked (`OrderCheck`, debug builds): its tests read that the check
/// ran.
#[cfg(any(test, feature = "test-hooks"))]
pub static ORDER_CHECKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[allow(clippy::too_many_arguments)]
fn run_join_in_each_unframed(j: &JoinRule, head: usize, store: &Store, syms: &mut Interner, fresh: &mut [Fresh], preset: &[(usize, i64)], collect: Option<&mut Vector<i64>>,
                    paired: Option<&level::Paired>, each: Option<(&[usize], &mut dyn FnMut(&mut Vector<i64>, &mut [i64]) -> bool)>, mut limited: Option<&mut Limited>) -> Result<u64> {
    // The limit `run` handed this walk (decision 0206). A walk for each value, or from a level's pairs, runs
    // unlimited.
    let t_call = crate::code_rule_dsl::prof::on().then(Instant::now);
    let entry = {
        let e = WALK_ENTRY.with(|c| c.replace("other"));
        if WALK_SEED.with(|c| c.replace(false)) && e == "probe" { "seed walk" } else { e }
    };
    let limit = limited.as_mut().and_then(|l| l.limit.take()).filter(|_| each.is_none() && paired.is_none());
    // An empty required relation makes the entire conjunction empty. Check once per
    // invocation, before expanding another input; the next wave can grow this relation.
    // Negative atoms and scalar aggregates do not obey this rule.
    // An empty input is the device's test too (`reads_empty_input`); the component's own relations are the store's.
    if reads_empty_input(j) || j.steps.iter().any(|step| match step {
        Step::Atom { src, neg: false, .. } => match src {
            Src::Delta(r) => store.rels[*r].lo == store.rels[*r].hi,
            Src::Full(r) | Src::FullMulti(r, _) => store.rels[*r].n == 0,
            Src::In(..) => false,
        },
        _ => false,
    }) {
        // The per-binding driver also records empty answers (closure adjacency,
        // for example). Drain it even though this join cannot emit any rows.
        if let Some((ys, next)) = each {
            let out = collect.expect("a join run for each value collects");
            out.clear();
            let mut vals = vec![0i64; ys.len()];
            while next(out, &mut vals) { out.clear(); }
        }
        return Ok(0);
    }
    // The rule's join class, where its shape has one (the design "Drop-in Join Classes"): run in place of the walk,
    // over the same rows, into the same fresh rows, in each of the walk's entry forms (`class_site::Drive`).
    // Checked (`class_site::Mode::Check`), the class runs aside first and the walk after it, its rows compared; for
    // each value, after it, over the values the walk took.
    let mut check = None;
    let mode = class_site::mode();
    let each_ys: Option<&[usize]> = each.as_ref().map(|e| e.0);
    let fits = |p: &class_site::Plan| !(each.is_some() && paired.is_some()) && class_site::fits(p, collect.is_some(), paired.is_some(), each.is_none() && limit.is_none());
    if mode != class_site::Mode::Off && class_site::takes(limit.as_ref())
        && let Some(plan) = j.class.get_or_init(|| class_site::plan(j)).as_ref().ok().filter(|p| fits(p))
    {
        if mode == class_site::Mode::On {
            let drive = match each {
                Some((ys, next)) => class_site::Drive::Each(ys, next),
                None => class_site::Drive::Once,
            };
            return class_site::run(plan, class_site::Args { j, head, store, fresh, preset, collect, paired, syms }, limit.as_ref(), limited, drive);
        }
        if each.is_some() {
            check = Some(Box::new(class_site::Check { class: None, walked: Vec::new(), each: Some((Vec::new(), 0, Vec::new())), class_ns: 0, walk_t0: thread_cpu() }));
        } else {
            // Checked, the class runs aside over the rows the walk reads (a cut's left, `only`), its budget unspent:
            // a walk that cuts makes some of them, and is not compared.
            let only = limit.as_ref().and_then(|l| l.only.as_ref()).map(|o| &o.1);
            let t0 = thread_cpu();
            let class = class_site::run_aside(plan, class_site::Args { j, head, store, fresh: &mut [], preset, collect: None, paired, syms: &mut *syms }, collect.is_some(), only, class_site::Drive::Once)?;
            let t1 = thread_cpu();
            check = Some(Box::new(class_site::Check { class: Some(class), walked: Vec::new(), each: None, class_ns: ((t1 - t0) * 1e9) as u64, walk_t0: t1 }));
        }
    } else if mode != class_site::Mode::Off && (crate::code_rule_dsl::prof::on() || crate::code_rule_dsl::logic::profile::on()) {
        let why = match j.class.get_or_init(|| class_site::plan(j)) {
            Err(why) => why,
            Ok(_) if each.is_some() && paired.is_some() => "a walk for each value of a level's pairs",
            Ok(_) if paired.is_some() && !class_site::fits(j.class.get().and_then(|p| p.as_ref().ok()).expect("a plan"), collect.is_some(), true, true) => "a walk of a level's pairs",
            Ok(_) if (each.is_some() || limit.is_some()) && class_site::fits(j.class.get().and_then(|p| p.as_ref().ok()).expect("a plan"), collect.is_some(), paired.is_some(), true) => "a view's scan first, run for each value or under a budget",
            Ok(_) if !class_site::takes(limit.as_ref()) => "a walk whose later step's rows a cut restricts",
            Ok(_) if collect.is_some() => "a collecting walk's form",
            Ok(_) => "past the tail, more than its last step",
        };
        if crate::code_rule_dsl::logic::profile::on() {
            *j.walk_why.lock().unwrap() = Some(why);
        }
        // A run whose shape's chain has no class built, by the chain's parts: what `join-lab gen-classes --unfit`
        // builds the classes of (`class::UNFIT`, `class::UNBUILT`).
        if crate::code_rule_dsl::prof::on()
            && matches!(j.class.get(), Some(Err(_)))
            && let Ok(names) = class_site::shape_parts(j)
            && !rerail_join_classes::class::built(&names)
        {
            use rerail_join_classes::class::{UNBUILT, UNFIT};
            crate::code_rule_dsl::prof::count_named_args(format_args!("{UNFIT}{UNBUILT}{}", names.join(",")), 1);
        }
        if mode == class_site::Mode::Check && crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: walks with no class: {why}"), 1);
            if matches!(j.class.get(), Some(Err(_))) {
                let steps: Vec<String> = j.steps.iter().map(shape_token).collect();
                crate::code_rule_dsl::prof::count_named_args(format_args!("setfix class: {why}: {}", steps.join(" , ")), 1);
            }
        }
    }
    struct Ctx<'a, 'c> { j: &'a JoinRule, head: usize, store: &'a Store, syms: &'a mut Interner, fresh: &'a mut [Fresh], n: u64,
                     /// Per step, `Some` where a min or max is joined back at its extreme by the next step (the design's
                     /// S5, `back_at_extreme`): the ids of its group's rows at the extreme, which that step's rows are.
                     extreme: Vec<Option<Vector<u32>>>,
                     key: Vector<i64>, row: Vector<i64>, error: Option<Error>, pending: Vec<(usize,i128)>, scratch: Vec<rowcode::Scratch>,
                     /// The run's cap on a derived relation's rows (decision 0462, `width::Limits`).
                     cap: usize,
                     /// The texts the branch being walked holds as text alone (`TEXT_OUT`), by `value - SCRATCH`: each
                     /// dropped as its step's branch returns.
                     texts: Vec<String>,
                     /// Each step's place in the runs of the order it probes (`Index::find_at`): the step's keys come
                     /// in a sorted batch where they can (`scan_order`), so each probe starts where the last ended.
                     hints: Vec<[u32; runs::HINTS]>,
                     /// Per step, the view bits by a constant its tests read (`cands::value_bits_test`): found at its
                     /// first test in the walk.
                     vbits: Vec<Option<Option<crate::code_rule_dsl::facts::vtab::ValueBits>>>,
                     /// Each step's last probe of a source's lookup and the candidates it gave: the step's keys come
                     /// sorted where they can, so a key the step probed just before is answered by its candidates
                     /// again, not by the source (a held `kind` probed by kind reads every document of the language).
                     last: Vec<Option<Box<LastProbe>>>,
                     collect: Option<&'c mut Vector<i64>>,
                     /// The row the first step is at (a count table's counts per row are by it).
                     at0: u32,
                     /// Whether the first step has reached a row (`at0` is one): a cut before it left every row.
                     seen0: bool,
                     /// Per atom step, the slots it binds that the steps before `upto` read, and `upto` (`factored`):
                     /// a row whose rest of the body fails before reaching `upto` fails by those values alone.
                     factor: Vec<Option<Factor>>,
                     screen: Option<&'a join_filter::JoinFilter>,
                     /// Per step, a kind test whose rows wait to be tested a batch at a time (decision 0706 E1,
                     /// `kinds::OwnRead`): the read, and the waiting rows' slots, one after another.
                     batch: Vec<Option<(kinds::Batched<'a>, Vec<i64>)>>,
                     /// This walk's (morsel's) tests of `screen`, added to its counts as it ends.
                     screening: join_filter::Screening,
                     /// The walk's tallies (`RERAIL_PROF`): probes (`candidates`), candidate rows visited, rows an
                     /// atom passed on, scalar probes.
                     tally: [u64; 10],
                     /// The deepest step entered (`go`), so a factored step knows where its row's descent stopped.
                     deep: usize,
                     /// Per such step, in its current probe, the values of those slots the rest of the body failed for,
                     /// each with what that failure added to the steps' counts from this step on (`counts[i..]`, in
                     /// and out per step): a row passed over adds them again, so the counts are the join's rows, as
                     /// the walk with no factoring (and the device) counts them; only the work is saved.
                     failed: Vec<join_cache::Failures>,
                     /// The counts from a factored step on, before its row's descent (a stack: descents nest).
                     snap: Vector<u64>,
                     /// Rows passed over by `failed`: read and tested, not joined on.
                     skipped: u64,
                     /// Decision 0206: the steps entered, the most the walk may enter (`u64::MAX`, no limit), and
                     /// whether it passed that and stops.
                     work: u64, budget: u64, stop: bool,
                     /// The step whose rows are restricted, the rows it may still read (others are passed over), and
                     /// the first step's candidates in the order read, under a budget.
                     only_step: usize, only: Option<Rows0>, list0: Option<(RowsOf, Vector<u32>)>,
                     /// The columns `list0` is in order on, where the first step put its scan in its next probe's key
                     /// order (`scan_by`).
                     list0_by: Option<Vector<usize>>,
                     /// The first step from which the body binds nothing the head reads (`tail`), or `usize::MAX` for
                     /// a walk that collects: from it on, a row made ends its step's loop (one witness is enough).
                     cut_from: usize,
                     /// Per step, the bindings that entered it and those it passed on in this walk: added to the
                     /// join's (`JoinRule::counts`) as the walk ends.
                     counts: Vec<[std::cell::Cell<u64>; 2]>,
                     /// A morsel's rows of the first step (`morsels`): read in place of its candidates.
                     first: Option<(Rows<'a>, Cands<'a>)>,
                     /// At a cut of a walk in morsels, the first step's rows its morsels left (each one's from the row
                     /// it stopped in), in place of those from one row of `list0` on.
                     left0: Option<Vector<u32>>,
                     /// Profiled: the CPU per step (`StepClock`).
                     clock: Option<Box<StepClock>>,
                     /// Checked against its class (`class_site::Check`): the rows the walk makes, kept.
                     check: Option<Box<class_site::Check>>,
                     /// The order its plan says its head rows arrive in (`order_check`): its planned runs where it
                     /// covers the head's first order (AD-010), and debug builds check each row made by it; and whether
                     /// its first atom was entered (a second scan of it ends the plan's order).
                     order_check: Option<OrderCheck>, order_entered: bool,
                     /// The step of its first atom where no step before it reads rows (`usize::MAX`: none such).
                     first_atom: usize }
    /// The head's order a walk's plan derives (`arrives::of_join`) from the order its first atom's rows lie in, and
    /// the last head row made: each row made is checked to come after it.
    /// `batch`: the last step whose keyed batch puts its bindings in order (`kinds::Keyed`): each of its batches is a
    /// run of the rows, so its batch's start starts the check again.
    /// `runs`: the order covers the head's first order, and the walk's rows are planned runs of its fresh rows
    /// (`Fresh::plan_run`).
    /// `parts`: each recorded run of the scan, its first row, the head's order from it and its leading columns
    /// (`led`); `next`, the next one the scan reaches (`order_part`).
    /// `sorted`: its plan derives no order of the head from this scan, or one that leads with none of the head's first
    /// order: the writer writes its run sorted (the design "Planned Row Orders", step 4, item 2), and the scan is not
    /// read as it lies for it (`as_lies`).
    struct OrderCheck { cols: Vec<usize>, last: Option<Vector<i64>>, batch: Option<usize>, runs: bool, led: Option<usize>, first: usize,
                        parts: Vec<(u32, Vec<usize>, Option<usize>)>, next: usize, sorted: bool }
    /// A run its writer writes sorted, its plan deriving no order of its head from the scan from row `at` (`OrderCheck::sorted`).
    fn sorted_check(i: usize, at: u32, cols: Vec<usize>) -> OrderCheck {
        OrderCheck { cols: cols.clone(), last: None, batch: None, runs: true, led: Some(0), first: i, parts: vec![(at, cols, Some(0))], next: 1, sorted: true }
    }
    /// The walk leaves its plan's order: its planned run, if any, ends.
    fn leave_order(cx: &mut Ctx<'_, '_>) {
        if cx.order_check.take().is_some_and(|c| c.runs) {
            cx.fresh[cx.head].plan_end();
        }
    }
    /// Debug builds: the walk's check of its head rows' order, where its first atom (step `i`) scans the range
    /// `lo..hi` of `rows` as it lies, in one recorded run of an order: its plan's order of the head rows
    /// (`arrives::of_join`), from that order, the later atoms' rows in no order known. `None`: no order derived.
    fn order_check(j: &JoinRule, store: &Store, i: usize, rows: Rows<'_>, lo: u32, hi: u32, regroups: &[Option<usize>], first_order: &[usize], unknown: Option<usize>) -> Option<OrderCheck> {
        let ranges = match rows {
            Rows::In(r) => r.orders().ranges(lo, hi),
            Rows::Comp(r) => r.sorted.ranges(lo, hi),
            Rows::Source(_) => { why_unplanned("its scan a source's rows"); return None; }
        };
        let arrives = match planned_arrives(j, store, false, i, &ranges, lo, hi, regroups, unknown) {
            Ok(a) => a,
            Err(why) => {
                let what = match (rows, &j.steps[i]) {
                    (Rows::Comp(_), Step::Atom { src: Src::Delta(_), .. }) => "walk, a delta",
                    (Rows::Comp(_), _) => "walk, a component's whole",
                    (Rows::In(r), _) if r.view.is_some() => "walk, a view",
                    _ => "walk, a held relation",
                };
                why_unplanned(why);
                if crate::code_rule_dsl::prof::on() {
                    let name = match rows { Rows::In(r) => r.name.get().map_or_else(|| format!("? :: {}", spec_line(j, store)), |n| n.to_string()), Rows::Comp(r) => r.table.to_string(), Rows::Source(_) => "?".into() };
                    crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: {why}: {what} {name}"), (hi - lo) as usize);
                    if why == "its plan derives no order of its head" {
                        crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned plan: walk {:?} :: {} | {}", ranges.first().map(|r| r.2.clone()), spec_line(j, store), plan_detail(j, store, false, i)), (hi - lo) as usize);
                    }
                }
                // Its plan derives no order of the head: the writer writes the run sorted.
                if why == "its plan derives no order of its head" {
                    return Some(sorted_check(i, lo, Vec::new()));
                }
                return None;
            }
        };
        let batch = regroups.iter().rposition(Option::is_some);
        let mut parts: Vec<(u32, Vec<usize>, Option<usize>)> = Vec::with_capacity(arrives.len());
        let mut runs = true;
        for (at, a) in arrives {
            let led = led_by(&a, first_order);
            if led != Some(None) && crate::code_rule_dsl::prof::on() {
                crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: walk order {:?} fixed {:?}, first {:?} :: {}", a.cols, a.fixed, &first_order[..], spec_line(j, store)), (hi - lo) as usize);
            }
            runs &= led.is_some();
            // Leading with none of the head's first order: the writer writes that run sorted.
            parts.push((at, a.cols, led.unwrap_or(Some(0))));
        }
        let (_, cols, led) = parts[0].clone();
        Some(OrderCheck { cols, last: None, batch, runs: true, led, first: i, parts, next: 1, sorted: !runs })
    }
    /// The step of `j`'s first atom, where no step before it reads rows.
    fn first_atom(j: &JoinRule) -> usize {
        match j.steps.iter().position(|s| matches!(s, Step::Atom { .. } | Step::Scalar { .. } | Step::StrJoin { .. } | Step::Unused { .. })) {
            Some(i) if matches!(j.steps[i], Step::Atom { neg: false, .. }) => i,
            _ => usize::MAX,
        }
    }
    /// `order_check` of a first atom probed by a key (`probed_arrives`).
    fn probed_check(j: &JoinRule, store: &Store, i: usize, regroups: &[Option<usize>], first_order: &[usize]) -> Option<OrderCheck> {
        first_check(j, store, i, probed_arrives(j, store, false, i, regroups), "probed first", regroups, first_order)
    }
    /// `order_check` of the walk's first scan put in order on `by` (`scan_order`: its next probe's key).
    fn reordered_check(j: &JoinRule, store: &Store, i: usize, by: &[usize], regroups: &[Option<usize>], first_order: &[usize]) -> Option<OrderCheck> {
        first_check(j, store, i, arrives_from(j, store, false, i, by, regroups), "reordered scan", regroups, first_order)
    }
    /// `order_check` of the head's order `arrives` its first atom's rows give.
    fn first_check(j: &JoinRule, store: &Store, i: usize, arrives: std::result::Result<crate::code_rule_dsl::logic::plan::arrives::Arrives, &'static str>, what: &str, regroups: &[Option<usize>], first_order: &[usize]) -> Option<OrderCheck> {
        let arrives = match arrives {
            Ok(a) => a,
            Err(why) => {
                why_unplanned(why);
                if crate::code_rule_dsl::prof::on() {
                    crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned plan: walk, {what}: {why} :: {} | {}", spec_line(j, store), plan_detail(j, store, false, i)), 1);
                }
                // Its plan derives no order of the head: the writer writes the run sorted.
                if why == "its plan derives no order of its head" {
                    return Some(sorted_check(i, 0, Vec::new()));
                }
                return None;
            }
        };
        let led = led_by(&arrives, first_order);
        if led != Some(None) && crate::code_rule_dsl::prof::on() {
            crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: walk order {:?} fixed {:?}, first {:?} :: {}", arrives.cols, arrives.fixed, first_order, spec_line(j, store)), 1);
        }
        let batch = regroups.iter().rposition(Option::is_some);
        // Leading with none of the head's first order: the writer writes the run sorted.
        let (sorted, led) = (led.is_none(), led.unwrap_or(Some(0)));
        Some(OrderCheck { cols: arrives.cols.clone(), last: None, batch, runs: true, led, first: i, parts: vec![(0, arrives.cols, led)], next: 1, sorted })
    }
    /// Whether row `id` of step `i` starts the next of its scan's recorded runs (`order_part`).
    #[inline]
    fn order_crosses(cx: &Ctx<'_, '_>, i: usize, id: u32) -> bool {
        cx.order_check.as_ref().is_some_and(|c| c.first == i && c.next < c.parts.len() && id >= c.parts[c.next].0)
    }
    /// The walk's first step reads row `id`: where it starts the next of the scan's recorded runs, the head's rows
    /// start a planned run of their own, in that run's order.
    #[inline]
    fn order_part(cx: &mut Ctx<'_, '_>, i: usize, id: u32) {
        let Some(c) = &mut cx.order_check else { return };
        if c.first != i || c.next >= c.parts.len() || id < c.parts[c.next].0 {
            return;
        }
        while c.next < c.parts.len() && id >= c.parts[c.next].0 {
            c.next += 1;
        }
        let (_, cols, led) = &c.parts[c.next - 1];
        c.cols.clone_from(cols);
        c.led = *led;
        c.last = None;
        if c.runs {
            cx.fresh[cx.head].plan_run_led(c.led);
        }
    }
    /// The steps whose keyed batch puts the bindings in order by a slot (those up to the tail): each its slot. A step
    /// an earlier step's row program takes in (`Fused::steps`, its own or its spanning form's) is never entered: its
    /// batch never runs.
    fn regroups_of(cx: &Ctx<'_, '_>, j: &JoinRule) -> Vec<Option<usize>> {
        let absorbed = |s: usize| (0..s).any(|k| [j.fused_at(k), j.span_at(k)].into_iter().flatten().any(|f| k + f.steps >= s));
        (0..j.steps.len()).map(|s| match cx.batch.get(s) {
            Some(Some((kinds::Batched::Keyed(t), _))) if s <= cx.cut_from && !absorbed(s) => Some(t.slot()),
            _ => None,
        }).collect()
    }
    fn val(slots: &[i64], k: Key) -> i64 { match k { Key::Slot(s) => slots[s], Key::Const(c) => c } }
    use self::cands::Rows;
    /// A scan of a whole view put in the next step's key order (`scan_order`, decision 0112), its rows read in one walk
    /// (`Source::for_rows_in`, decision 0353 step 2) with the values the step reads (`need`), then ordered by them: not
    /// each row read alone twice, its keys to sort by and then its values (Q220: `kind`, a view of `node`, scanned at
    /// 61 ns a row against 13 when it was a relation of its own). `None` where the walk does not serve: a range a
    /// `Rows::each` walk reads as it is, or one past `WALKED_ROWS`.
    /// `reordered`: the columns the scan was put in order on, where `scan_order` did.
    fn walked_in_order<'b>(j: &JoinRule, store: &Store, i: usize, rows: Rows<'_>, cands: &Cands<'_>, binds: &[(usize, usize)], need: u64, reordered: &mut Option<Vector<usize>>) -> Option<Cands<'b>> {
        let (Rows::In(r), &Cands::Range(lo, hi)) = (rows, cands) else { return None };
        let v = r.view.as_ref().filter(|v| v.ids.is_none() && v.cols.len() <= READ)?;
        let n = (hi - lo) as usize;
        if !(256..=WALKED_ROWS).contains(&n) || j.fused_at(i).is_some() {
            return None;
        }
        if !matches!(j.steps.get(i + 1), Some(Step::Atom { keys, .. }) if !keys.is_empty()) {
            return None;
        }
        let (mut cols, mut at, mut m) = ([0usize; READ], [0usize; READ], 0);
        for c in 0..v.cols.len() {
            if need >> c & 1 != 0 {
                cols[m] = v.cols[c];
                at[m] = c;
                m += 1;
            }
        }
        let mut read: Vec<(u32, [i64; READ])> = Vec::with_capacity(n);
        v.src.for_rows_in(lo as usize..hi as usize, &cols[..m], &mut |row, got| {
            let mut vals = [0i64; READ];
            for k in 0..m {
                vals[at[k]] = got[k];
            }
            read.push((row as u32, vals));
            true
        });
        debug_assert!(read.len() == n && read.iter().enumerate().all(|(p, &(id, _))| id == lo + p as u32), "the walk reads the range's rows in order");
        let read = match scan_order(j, store, i, rows, cands, binds, None, Some(&read)) {
            Some(order) => {
                *reordered = scan_by(j, store, i, binds);
                order.into_iter().map(|id| read[(id - lo) as usize]).collect()
            }
            None => read,
        };
        Some(Cands::Read(Found::Many(Arc::new(read))))
    }
    /// The text a scratch value names (`TEXT_OUT`), if `v` is one.
    fn scratch<'s>(cx: &'s Ctx<'_, '_>, v: i64) -> Option<&'s str> {
        let at = v.checked_sub(SCRATCH).filter(|&at| at >= 0 && v < 0)?;
        cx.texts.get(at as usize).map(String::as_str)
    }
    /// Value `v`'s text: a scratch text's, or an atom's.
    fn text(cx: &Ctx<'_, '_>, v: i64) -> String {
        scratch(cx, v).map_or_else(|| cx.syms.name(v), str::to_owned)
    }
    /// The value a step's made text `t` gets, by how its slot is read (`probes`): held as text, none, looked up
    /// (-1: no atom, so no row holds it), or interned. A test of a bound slot (`bind` false) looks `t` up as the
    /// slot's value: a text this walk deferred is one (`m = cat(w, ":", j)` tests `j` against the text it recovers
    /// from `m`, and `j` a `join` this walk made), where a row of a relation it probes never holds one
    /// (`before_walk`). Read as a probe's, the test dropped every row whose `j` the walk had made: phase 0's modules
    /// of two files (`core:a+b`) were planned by no row.
    fn text_value(cx: &mut Ctx<'_, '_>, probe: u8, bind: bool, t: &str) -> i64 {
        if probe & TEXT_OUT != 0 {
            cx.texts.push(t.to_owned());
            SCRATCH + cx.texts.len() as i64 - 1
        } else if probe & UNREAD_OUT != 0 {
            0
        } else if probe & PROBE_OUT != 0 && !bind {
            cx.syms.held(t).unwrap_or(-1)
        } else if probe & PROBE_OUT != 0 {
            cx.syms.before_walk(cx.syms.held(t)).unwrap_or(-1)
        } else {
            cx.syms.id(t)
        }
    }
    /// Enters step `i` (past the last, the head's row): profiled, its time is charged to it until it returns.
    #[inline(always)]
    /// Per step, an empty list where `back_at_extreme` holds of it.
    fn extremes(j: &JoinRule) -> Vec<Option<Vector<u32>>> {
        (0..j.steps.len()).map(|i| back_at_extreme(j, i).then(Vector::new)).collect()
    }
    /// Step `i + 1` of a min or max joined back at its extreme (`back_at_extreme`), from step `i`'s rows at it: each
    /// that its keys and tests hold of binds its columns, as its own probe would have, its counts as its own.
    fn at_extreme<'a>(cx: &mut Ctx<'a, '_>, i: usize, slots: &mut [i64], rows: cands::Rows<'a>) {
        let (j, store): (&'a JoinRule, &'a Store) = (cx.j, cx.store);
        let _ = store;
        let Some(Step::Atom { keys, binds, tests, .. }) = j.steps.get(i + 1) else { return };
        let ids = cx.extreme[i].take().unwrap_or_default();
        // Entering step `i + 1`, as `enter` counts it.
        cx.work += 1;
        { let c = &cx.counts[i][1]; c.set(c.get() + 1); }
        if let Some(c) = cx.counts.get(i + 1) { c[0].set(c[0].get() + 1); }
        if i + 1 > cx.deep { cx.deep = i + 1; }
        for &id in ids.iter() {
            let row = rows.row(id);
            if keys.iter().all(|&(c, k)| row.at(c) == match k { Key::Slot(s) => slots[s], Key::Const(v) => v }) && tests.iter().all(|&(a, b)| row.at(a) == row.at(b)) {
                for &(c, s) in binds.iter() { slots[s] = row.at(c); }
                go(cx, i + 2, slots);
                if cx.error.is_some() || cx.stop { break; }
            }
        }
        cx.extreme[i] = Some(ids);
    }
    /// Step `i`'s call (`Step::Func`) of the arguments in `slots`: its value, `None` where it has none (no row holds
    /// it). The walk's step, and a fused chunk's (`rowcode::Word::Call`), evaluate it here.
    /// Step `i`'s split at its last "." (`Step::Split::last`) of the row `slots` hold: its parts' values (a part a
    /// slot does not bind, 0), or none (no split: a "." first; a part looked up and not held; a tested part not its
    /// key's). One split a row, as `cat` makes it: at the last "." with a part before it, or `""` and the whole with
    /// none. The walk's step and a fused one's calls (`rowcode::Call::part`) split so.
    fn last_split(cx: &mut Ctx<'_, '_>, i: usize, slots: &[i64]) -> Option<[i64; 2]> {
        let j = cx.j;
        let Step::Split { whole, a, b, ka, kb, .. } = &j.steps[i] else { unreachable!("a split") };
        let probe = j.probes[i];
        // The whole's text, and each part's atom where the part is only looked up (`PROBE_A`, `PROBE_B`), read under
        // one read of the arena. `Err`: not known in memory, looked up after (`held`). A part not in memory where a
        // miss is final has no atom (`Atoms::misses_are_final`).
        type Part = Result<Option<i64>, ()>;
        let at = |w: &str| -> Option<Option<usize>> {
            match w.rfind('.') {
                None => Some(None),
                Some(0) => None,
                Some(p) => Some(Some(p)),
            }
        };
        let (pa, pb) = (a.is_some() && probe & PROBE_A != 0 && probe & UNREAD_A == 0, b.is_some() && probe & PROBE_B != 0 && probe & UNREAD_B == 0);
        let fin = cx.syms.atoms.misses_are_final();
        let read = crate::content_store::atoms::Sym::try_from(val(slots, *whole)).ok().and_then(|id| cx.syms.atoms.in_memory(|m| {
            let w = m.str(id)?;
            let look = |t: &str| -> Part { match m.get(t) { Some(v) => Ok(Some(i64::from(v))), None if fin => Ok(None), None => Err(()) } };
            let part = at(w).map(|p| {
                let (x, y) = p.map_or(("", w), |p| (&w[..p], &w[p + 1..]));
                (p, if pa { look(x) } else { Err(()) }, if pb { look(y) } else { Err(()) })
            });
            Some((w.to_owned(), part))
        }));
        let (w, part) = read.unwrap_or_else(|| {
            let w = cx.syms.name(val(slots, *whole));
            let part = at(&w).map(|p| (p, Err(()), Err(())));
            (w, part)
        });
        let (p, ax, by) = part?;
        let (x, y) = p.map_or(("", w.as_str()), |p| (&w[..p], &w[p + 1..]));
        let held = |cx: &mut Ctx<'_, '_>, part: Part, t: &str| match part { Ok(v) => v, Err(()) => cx.syms.before_walk(cx.syms.held(t)) };
        let va = match a {
            Some(_) if probe & UNREAD_A != 0 => 0,
            Some(_) if probe & PROBE_A != 0 => held(cx, ax, x)?,
            Some(_) => cx.syms.id(x),
            None => if cx.syms.with_name(val(slots, *ka), |t| t == x) { 0 } else { return None },
        };
        let vb = match b {
            Some(_) if probe & UNREAD_B != 0 => 0,
            Some(_) if probe & PROBE_B != 0 => held(cx, by, y)?,
            Some(_) => cx.syms.id(y),
            None => if cx.syms.with_name(val(slots, *kb), |t| t == y) { 0 } else { return None },
        };
        Some([va, vb])
    }

    fn func_value(cx: &mut Ctx<'_, '_>, i: usize, slots: &[i64]) -> Option<i64> {
        let j = cx.j;
        let Step::Func { name, kinds, args, bind, texts, kept, .. } = &j.steps[i] else { unreachable!("a call") };
        let _kind = rerail_prof::work::doing(rerail_prof::work::TEXT);
        use crate::code_rule_dsl::logic::strings::functions::{eval, Kind};
        use crate::code_rule_dsl::facts::vtab::NodeRead;
        use rusqlite::types::Value;
        // A text kept for its symbol (decision 0478 step 2e), the CPU's or the device's.
        let keep = kept.and_then(|f| u32::try_from(val(slots, args[0])).ok().filter(|_| !matches!(args[0], Key::Const(_))).map(|s| (f, s)));
        let found = keep.and_then(|(f, s)| cx.syms.atoms.kept().text(f, s));
        // A text is read where it lies (a node's, on its tape) and given its value (`text_value`).
        let probe = j.probes[i];
        let text_v = |cx: &mut Ctx<'_, '_>, t: &str| match text_value(cx, probe, *bind, t) {
            // Looked up and no atom: no row holds it.
            -1 if probe & PROBE_OUT != 0 => None,
            v => Some(v),
        };
        let at_nodes;
        if let Some(t) = found {
            text_v(cx, &t)
        } else if let Some(nodes) = texts.as_ref().map(|h| &**j.bound(h)) {
            // A node read's further arguments (`op_at`'s place).
            let more: Vec<i64> = args[1..].iter().map(|a| val(slots, *a)).collect();
            let nodes: Option<&dyn crate::code_rule_dsl::facts::vtab::Source> = match nodes {
                NodeTexts::Held(nodes) => Some(&**nodes),
                NodeTexts::At(at) => {
                    at_nodes = at.upgrade().and_then(|d| crate::code_rule_dsl::facts::vtab::bound_source_in(&d, crate::code_rule_dsl::facts::vtab::syntax::LONG_TEXT_NODES));
                    at_nodes.as_deref()
                }
            };
            // A node's text as its value, read where it lies (decision 0706 E1, `Source::node_atom`), for every way
            // of reading the text out but a scratch text's or an unread one's: as `held` gives it (its atom, or the
            // value this walk deferred it as, as `Interner::id` takes them), else, bound, its atom made where `id`
            // would make it or defer it (the `text` view's reads make it so). A probe takes an atom alone: a value
            // deferred it reads as before (`before_walk` drops it).
            let atom = if probe & (TEXT_OUT | UNREAD_OUT) == 0 {
                let make = probe & PROBE_OUT == 0;
                let syms = &cx.syms;
                let existing = |s: &str| syms.held(s).filter(|&v| make || u32::try_from(v).is_ok());
                // The run's atom table, which the source's atoms must be (a batch shaped in another store numbers its
                // atoms apart).
                let table = (Arc::as_ptr(syms.atoms()).cast(), syms.atoms().database());
                nodes.and_then(|s| s.node_atom(name, val(slots, args[0]), make, &existing, table))
            } else { None };
            if let Some(a) = atom {
                kinds::count_term_atom_for_tests();
                Some(a)
            } else if nodes.is_none() && crate::code_rule_dsl::facts::vtab::syntax::PATH_ATOM_READS.contains(&name.as_str()) {
                // A node path's base text read off its atom, with no batch bound (the cross part, decision 0727): the
                // path's high 32 bits are the base's atom in the run's table.
                use crate::code_rule_dsl::facts::vtab::syntax::paths;
                let base = cx.syms.name(i64::from(rerail_blocks::located::path_atom(val(slots, args[0]))));
                match name.as_str() {
                    "path_file" => paths::file_of_text(&format!("{base}\t/1")).map(str::to_owned).and_then(|t| text_v(cx, &t)),
                    _ => paths::unit_of(&base).filter(|u| !u.is_empty()).map(str::to_owned).and_then(|u| text_v(cx, &u)).filter(|&a| a >= 0).map(|a| rerail_blocks::located::path(a, 1)),
                }
            } else { match nodes.and_then(|s| s.node_read_ref(name, val(slots, args[0]), &more)) {
                Some(NodeRead::Text(t)) => text_v(cx, t),
                Some(NodeRead::Value(Value::Text(t))) => text_v(cx, &t),
                Some(NodeRead::Value(Value::Integer(n))) => Some(n),
                _ => None,
            } }
        } else {
            // The arguments' texts read into one buffer, the interner's, and their places, numbers and
            // slices in arrays: a string an argument and two lists a call were 3.7 M on cold PostHog.
            const ARGS: usize = 8;
            let v = if args.len() <= ARGS {
                let mut buf = std::mem::take(&mut cx.syms.buf);
                buf.clear();
                let (mut ends, mut numbers) = ([0usize; ARGS], [0i64; ARGS]);
                let (mut nt, mut nn) = (0, 0);
                for (k, a) in kinds.iter().zip(args) {
                    let x = val(slots, *a);
                    match k {
                        Kind::Text => {
                            match scratch(cx, x) {
                                Some(t) => buf.push_str(t),
                                None => cx.syms.with_name(x, |t| buf.push_str(t)),
                            }
                            ends[nt] = buf.len();
                            nt += 1;
                        }
                        Kind::Number => {
                            numbers[nn] = x;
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
                let v = eval(name, &strs[..nt], &numbers[..nn]);
                cx.syms.buf = buf;
                v
            } else {
                let mut strs = Vec::new();
                let mut numbers = Vec::new();
                for (k, a) in kinds.iter().zip(args) {
                    match k { Kind::Text => strs.push(text(cx, val(slots, *a))), Kind::Number => numbers.push(val(slots, *a)) }
                }
                let strs: Vec<&str> = strs.iter().map(String::as_str).collect();
                eval(name, &strs, &numbers)
            };
            if let (Some((f, s)), Value::Text(t)) = (keep, &v) {
                cx.syms.atoms.kept().keep_text(f, s, t);
            }
            match v {
                Value::Integer(n) => Some(n),
                Value::Text(t) => text_v(cx, &t),
                _ => None,
            }
        }
    }
    fn go<'a>(cx: &mut Ctx<'a, '_>, i: usize, slots: &mut [i64]) {
        let Some(clock) = cx.clock.as_mut() else { return walk_step(cx, i, slots) };
        let was = clock.to(i);
        walk_step(cx, i, slots);
        if let Some(clock) = cx.clock.as_mut() { clock.to(was); }
    }
    /// Step `i`'s waiting rows tested (decision 0706 E1): their nodes' values read as one batch, and each row whose
    /// value is the test's (or is not, negated) goes on to the next step.
    fn run_batch(cx: &mut Ctx<'_, '_>, i: usize) {
        // The step's read and rows, out of the batch while they are read: a row probed as one row (`Answer::Probe`)
        // is entered at the step with no batch there, and no other row comes to it meanwhile (rows go forward only).
        let Some(Some((t, mut rows))) = cx.batch.get_mut(i).map(Option::take) else { return };
        // The last ordering batch's batch is a run of the rows: a planned run starts, and the check starts again.
        if let Some(c) = &mut cx.order_check && c.batch == Some(i) {
            c.last = None;
            if c.runs {
                cx.fresh[cx.head].plan_run_led(c.led);
            }
        }
        let w = cx.j.nslots.max(1);
        let mut n = rows.len() / w;
        if n == 0 || cx.error.is_some() {
            cx.batch[i] = Some((t, rows));
            return;
        }
        // Every row of the batch goes on, a cut or not: they are rows of first-step rows the walk has passed, which a
        // cut counts as finished. The budget waits until the batch is done; past it, the walk stops at its next step.
        let (stop, budget) = (cx.stop, cx.budget);
        cx.stop = false;
        cx.budget = u64::MAX;
        if kinds::trace() { eprintln!("RERAIL_KIND_TRACE batch {n}"); }
        let was = cx.clock.as_mut().map(|c| c.to(i));
        // Entered again as it was: its counts and work, taken at its first entry, are not taken twice.
        let again = |cx: &mut Ctx<'_, '_>, slots: &mut [i64]| {
            if i > 0 { let c = &cx.counts[i - 1][1]; c.set(c.get() - 1); }
            if let Some(c) = cx.counts.get(i) { c[0].set(c[0].get() - 1); }
            cx.work -= 1;
            enter(cx, i, slots);
        };
        let mut slots = vec![0i64; w];
        // The screened step's rows (decision 0488) screened as a batch before its read: a row the screen refuses has
        // no rows (a negated step's goes on), and the others are read.
        if let Some(f) = cx.screen
            && f.step == i
        {
            let mut m = 0;
            for r in 0..n {
                slots.copy_from_slice(&rows[r * w..(r + 1) * w]);
                if cx.screening.refuses(f, &slots) {
                    if f.neg {
                        go(cx, i + 1, &mut slots);
                    }
                    continue;
                }
                rows.copy_within(r * w..(r + 1) * w, m * w);
                m += 1;
            }
            rows.truncate(m * w);
            n = m;
        }
        // Entered again as it was, its screen asked once (above): its counts and work, taken at its first entry,
        // are not taken twice.
        let again = |cx: &mut Ctx<'_, '_>, slots: &mut [i64]| {
            let screen = cx.screen.take_if(|f| f.step == i);
            again(cx, slots);
            if screen.is_some() { cx.screen = screen; }
        };
        match &t {
            kinds::Batched::Own(t) => {
                let (mut vals, mut answers) = (Vec::new(), Vec::new());
                t.read(&rows, w, &mut vals, &mut answers);
                let k = vals.len() / n.max(1);
                for (r, &a) in answers.iter().enumerate() {
                    if a == kinds::Answer::No {
                        continue;
                    }
                    slots.copy_from_slice(&rows[r * w..(r + 1) * w]);
                    if a == kinds::Answer::Yes {
                        t.bind(&mut slots, &vals[r * k..(r + 1) * k]);
                        go(cx, i + 1, &mut slots);
                    } else {
                        again(cx, &mut slots);
                    }
                }
            }
            kinds::Batched::Held(t) => {
                let mut answers = Vec::new();
                t.read(&rows, w, &mut answers);
                for (r, &a) in answers.iter().enumerate() {
                    if a == kinds::Answer::No {
                        continue;
                    }
                    slots.copy_from_slice(&rows[r * w..(r + 1) * w]);
                    if a == kinds::Answer::Yes { go(cx, i + 1, &mut slots) } else { again(cx, &mut slots) }
                }
            }
            // The rows in their keys' order (E5). A held input's probe runs here, not through the walker's entry: each
            // row's key probed with the step's hints and memo (so the sorted keys merge against the order's runs),
            // its candidates checked and bound, and each passing row handed to the next step (the chain). A step the
            // walker restricts (a range, a delta's rows, a factored or screened step) is entered again instead.
            kinds::Batched::Keyed(t) => {
                let (j, store) = (cx.j, cx.store);
                let direct = match &j.steps[i] {
                    Step::Atom { src: Src::In(..), neg: false, .. } => {
                        j.ranges[i].is_none() && i != cx.only_step && cx.factor[i].is_none() && cx.screen.is_none_or(|f| f.step != i) && i > 0
                    }
                    _ => false,
                };
                let order = t.order(&rows, w);
                // A fused probe's spanning form (`rowcode::spanning`): every row's candidates gathered into one chunk,
                // its row program run once a chunk (not once a binding's row or two), and each row it passes handed
                // on with its binding's slots. Not past the tail (the first row made ends a binding's loop) nor where
                // a fused test reads a delta's step: those are walked as the walker walks them.
                // A ranged probe (a later comparison bounds a column it binds) spans too: each binding's range is its
                // own, taken as the walker takes it.
                let spans = matches!(&j.steps[i], Step::Atom { src: Src::In(..), neg: false, .. })
                    && i != cx.only_step && cx.factor[i].is_none() && cx.screen.is_none_or(|f| f.step != i) && i > 0;
                let span = j.span_at(i).filter(|f| spans && i < cx.cut_from && !f.tests.iter().any(|t| i + 1 + t.at == cx.only_step));
                if crate::code_rule_dsl::prof::on() && j.span_at(i).is_some() {
                    let why = if span.is_some() { "spanned" } else if !spans {
                        match &j.steps[i] {
                            Step::Atom { src: Src::In(..), .. } if j.ranges[i].is_some() => "not direct: ranged",
                            Step::Atom { src: Src::In(..), .. } if i == cx.only_step => "not direct: a delta's step",
                            Step::Atom { src: Src::In(..), .. } if cx.factor[i].is_some() => "not direct: factored",
                            Step::Atom { src: Src::In(..), .. } => "not direct: screened",
                            Step::Atom { src: Src::Delta(_), .. } => "not direct: a delta",
                            _ => "not direct: the component's own",
                        }
                    } else if i >= cx.cut_from { "past the tail" } else { "a delta's test" };
                    crate::code_rule_dsl::prof::count_named_args(format_args!("walk span: batches {why}"), 1);
                    crate::code_rule_dsl::prof::count_named_args(format_args!("walk span: rows {why}"), n);
                }
                if let (Some(f), Step::Atom { src, keys, tests, .. }) = (span, &j.steps[i]) {
                    use self::cands::candidates;
                    let exact: u64 = cands::exact_cols(j, src, false);
                    let need: u64 = keys.iter().filter(|&&(c, _)| exact >> c & 1 == 0).fold(0u64, |m, &(c, _)| m | 1 << c)
                        | tests.iter().fold(0u64, |m, &(c, c0)| m | 1 << c | 1 << c0)
                        | f.gather.iter().fold(0u64, |m, &(_, c)| m | 1 << c);
                    if i + f.steps > cx.deep { cx.deep = i + f.steps; }
                    let mut last = cx.last[i].take().expect("the step's probe state, put back after each entry");
                    let mut s = std::mem::take(&mut cx.scratch[i]);
                    s.columns.resize_with(f.columns.len(), rerail_blocks::vector::Vector::new);
                    s.columns.iter_mut().for_each(|c| c.clear());
                    // A spanning fusion's parameters are constants: every slot bound before it is a column.
                    s.params.clear();
                    s.params.extend(f.params.iter().map(|p| { let v = val(&slots, p.key); if p.doc { cx.j.document(v) } else { v } }));
                    (s.rows, s.from) = (0, rerail_blocks::vector::Vector::new());
                    let mut out = vec![0i64; w];
                    for r in order {
                        if cx.stop || cx.error.is_some() {
                            break;
                        }
                        let r = r as usize;
                        slots.copy_from_slice(&rows[r * w..(r + 1) * w]);
                        cx.key.clear();
                        cx.key.extend(keys.iter().map(|&(_, k)| val(&slots, k)));
                        cx.tally[0] += 1;
                        let within: Within = j.ranges[i].map(|r| (r.col, r.lo.map(|(k, eq)| (val(&slots, k), eq)), r.hi.map(|(k, eq)| (val(&slots, k), eq))));
                        let (held, cands) = candidates(j, src, store, &cx.key, keys, &mut cx.hints[i], &mut last, need, within, true);
                        // Profiled, each row's lookup counted as the walk's other paths count theirs.
                        let shape = cx.clock.is_some().then(|| cands_kind(&cands));
                        let (mut walked, mut matched) = (0u64, 0u64);
                        held.each(cands, need, &mut last, |id, row| {
                            cx.tally[1] += 1;
                            walked += 1;
                            if cx.stop || cx.error.is_some() { return true; }
                            if held.dead(id) { return false; }
                            if !keys.iter().all(|&(c, k)| exact >> c & 1 != 0 || row.at(c) == val(&slots, k)) || !tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) { return false; }
                            matched += 1;
                            for &(k, c) in &f.gather { s.columns[k].push(row.at(c)); }
                            for &(k, slot, doc) in &f.bound { let v = slots[slot]; s.columns[k].push(if doc { cx.j.document(v) } else { v }); }
                            s.from.push(r as u32);
                            s.rows += 1;
                            if s.rows == rowcode::CHUNK { span_flush(cx, i, f, &mut s, &rows, w, &mut out); }
                            false
                        });
                        if let Some(k) = shape { count_shape(j, i, SITE_GATHER, k, walked); count_match(j, i, matched, false); }
                    }
                    if s.rows > 0 && !cx.stop && cx.error.is_none() { span_flush(cx, i, f, &mut s, &rows, w, &mut out); }
                    (s.rows, s.from) = (0, rerail_blocks::vector::Vector::new());
                    s.columns.iter_mut().for_each(|c| c.clear());
                    cx.scratch[i] = s;
                    cx.last[i] = Some(last);
                } else if let (true, Step::Atom { src, keys, binds, tests, .. }) = (direct, &j.steps[i]) {
                    use self::cands::candidates;
                    let exact: u64 = cands::exact_cols(j, src, false);
                    let need: u64 = keys.iter().filter(|&&(c, _)| exact >> c & 1 == 0).fold(0u64, |m, &(c, _)| m | 1 << c)
                        | tests.iter().fold(0u64, |m, &(c, c0)| m | 1 << c | 1 << c0)
                        | binds.iter().fold(0u64, |m, &(c, _)| m | 1 << c);
                    let mut last = cx.last[i].take().expect("the step's probe state, put back after each entry");
                    for r in order {
                        if cx.stop || cx.error.is_some() {
                            break;
                        }
                        let r = r as usize;
                        slots.copy_from_slice(&rows[r * w..(r + 1) * w]);
                        cx.key.clear();
                        cx.key.extend(keys.iter().map(|&(_, k)| val(&slots, k)));
                        cx.tally[0] += 1;
                        let (held, cands) = candidates(j, src, store, &cx.key, keys, &mut cx.hints[i], &mut last, need, None, true);
                        let shape = cx.clock.is_some().then(|| cands_kind(&cands));
                        let (mut walked, mut matched) = (0u64, 0u64);
                        held.each(cands, need, &mut last, |id, row| {
                            cx.tally[1] += 1;
                            walked += 1;
                            if cx.stop { return true; }
                            if held.dead(id) { return false; }
                            if !keys.iter().all(|&(c, k)| exact >> c & 1 != 0 || row.at(c) == val(&slots, k)) || !tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) { return false; }
                            matched += 1;
                            for &(c, s) in binds { slots[s] = row.at(c); }
                            let made = cx.n;
                            cx.tally[2] += 1;
                            go(cx, i + 1, &mut slots);
                            i >= cx.cut_from && cx.n > made
                        });
                        if let Some(k) = shape { count_shape(j, i, SITE_WALK, k, walked); count_match(j, i, matched, false); }
                    }
                    cx.last[i] = Some(last);
                } else {
                    for r in order {
                        let r = r as usize;
                        slots.copy_from_slice(&rows[r * w..(r + 1) * w]);
                        again(cx, &mut slots);
                    }
                }
            }
        }
        if let (Some(c), Some(was)) = (cx.clock.as_mut(), was) { c.to(was); }
        cx.budget = budget;
        cx.stop |= stop || cx.work > budget;
        // The read back, with the buffer's room for the step's next rows.
        rows.clear();
        cx.batch[i] = Some((t, rows));
    }
    /// A spanning chunk's rows (`run_batch`, a fused probe's batch): its fused tests asked of each row with its
    /// binding's slots (`rows`, `w` a row, the row's place in `s.from`), its row program run once over the chunk, and
    /// each row it passes handed on, its binding's slots and the fusion's binds set in `out`. Counted as a fused
    /// step's chunk is (`enter`'s `flush`): each step's entries and passes, and its filters' work.
    fn span_flush(cx: &mut Ctx<'_, '_>, i: usize, f: &rowcode::Fused, s: &mut rowcode::Scratch, rows: &[i64], w: usize, out: &mut [i64]) {
        let n = s.rows;
        kinds::count_spanned_for_tests(n);
        let counts = &cx.counts;
        let bump = |m: usize, n: u64| {
            let c = &counts[i + m][1]; c.set(c.get() + n);
            let c = &counts[i + 1 + m][0]; c.set(c.get() + n);
        };
        bump(0, n as u64);
        let added = std::cell::Cell::new(n as u64);
        let mut asked = std::mem::take(&mut s.asked);
        asked.resize_with(f.tests.len(), Default::default);
        let from = std::mem::take(&mut s.from);
        let (j, store) = (cx.j, cx.store);
        let asked = std::cell::RefCell::new(asked);
        let profiled = cx.clock.is_some();
        // A test of a derived input asked of the chunk at once where it reads so (`cands::ask_chunk`), as `flush`'s.
        let ask = |mut a: rowcode::Ask<'_>| {
            let t = a.test;
            let at = i + 1 + f.tests[t].at;
            let Some((none, one)) = cands::ask_chunk(j, &j.steps[at], &f.tests[t], &mut a, &mut asked.borrow_mut()[t]) else { return false };
            if profiled { count_asks(j, at, none, one); }
            true
        };
        let held = |t: usize, r: usize, columns: &[rerail_blocks::vector::Vector<i64>], params: &[i64], vals: &mut [i64]| {
            let test = &f.tests[t];
            let b = from[r] as usize;
            out.copy_from_slice(&rows[b * w..(b + 1) * w]);
            for &(slot, bd) in &test.slots {
                out[slot] = match bd { rowcode::Bind::Column(k) => columns[k][r], rowcode::Bind::Param(k) => params[k] };
            }
            if j.lookups.get(i + 1 + test.at).copied().unwrap_or(false) {
                return cands::look(j, &j.steps[i + 1 + test.at], store, out, &mut asked.borrow_mut()[t], vals);
            }
            cands::holds(j, &j.steps[i + 1 + test.at], store, out, &mut asked.borrow_mut()[t])
        };
        let words: rerail_blocks::frame::InlineVec<u64, { rowcode::CHUNK / 64 }> =
            { let _kind = rerail_prof::work::doing(rerail_prof::work::CHUNK); f.run(s, |m, n| if m + 1 < f.steps { bump(m + 1, n); added.set(added.get() + n) }, ask, held) }.iter().copied().collect();
        s.asked = asked.into_inner();
        'rows: for (k, &word) in words.iter().enumerate() {
            let mut m = word;
            while m != 0 {
                if cx.stop || cx.error.is_some() { break 'rows; }
                let r = 64 * k + m.trailing_zeros() as usize;
                m &= m - 1;
                let b = from[r] as usize;
                out.copy_from_slice(&rows[b * w..(b + 1) * w]);
                for &(slot, bd) in &f.binds {
                    out[slot] = match bd { rowcode::Bind::Column(c) => s.columns[c][r], rowcode::Bind::Param(c) => s.params[c] };
                }
                cx.tally[2] += 1;
                go(cx, i + 1 + f.steps, out);
            }
        }
        cx.work += added.get();
        s.from = from;
        s.from.clear();
        s.rows = 0;
        s.columns.iter_mut().for_each(|c| c.clear());
    }
    /// Every step's waiting rows tested, in step order (a step's passing rows wait at later steps only), a cut or not
    /// (`run_batch`): a walk cut at its budget finishes the rows waiting, past it by at most a batch a step. Its rows
    /// from the cut on are walked again, and a head row made twice is one row of its set (decision 0206).
    fn flush_batches(cx: &mut Ctx<'_, '_>) {
        for i in 0..cx.batch.len() {
            while cx.batch[i].as_ref().is_some_and(|(_, r)| !r.is_empty()) {
                if cx.error.is_some() {
                    cx.batch[i].as_mut().expect("a batch").1.clear();
                    break;
                }
                run_batch(cx, i);
            }
        }
    }
    /// A binding into step `i`: the head's row (`to_head`) by a function of its own, every other step by `enter`. A row
    /// a chunk or a walk passes on to the head is then no frame of the walk's every step (`enter` holds them all, its
    /// frame their room): 17.2 M of the 43.8 M rows chunks passed on in the corpus went to the head.
    #[inline]
    fn walk_step<'a>(cx: &mut Ctx<'a, '_>, i: usize, slots: &mut [i64]) {
        if cx.pending.is_empty() && i >= cx.j.steps.len() {
            return to_head(cx, i, slots);
        }
        enter(cx, i, slots)
    }
    /// The walk's bookkeeping of a binding into step `i`: whether it goes on (no error, not stopped, its work within
    /// the budget), the rows into and out of the steps counted.
    #[inline]
    fn arrive_at(cx: &mut Ctx<'_, '_>, i: usize) -> bool {
        if cx.error.is_some() || cx.stop { return false; }
        // The walk's work is the steps it enters, as the planner counts a line's (`profile::plan_work`).
        cx.work += 1;
        if cx.work > cx.budget { cx.stop = true; return false; }
        if i > 0 { let c = &cx.counts[i - 1][1]; c.set(c.get() + 1); }
        if let Some(c) = cx.counts.get(i) { c[0].set(c[0].get() + 1); }
        if i > cx.deep { cx.deep = i; }
        true
    }
    /// The head's row of the binding (`i` past the last step), no sum pending.
    fn to_head(cx: &mut Ctx<'_, '_>, i: usize, slots: &mut [i64]) {
        if arrive_at(cx, i) {
            emit_head(cx, slots);
        }
    }
    /// The head's row of `slots`: offered to its relation's fresh rows (or collected).
    fn emit_head(cx: &mut Ctx<'_, '_>, slots: &mut [i64]) {
        let _kind = rerail_prof::work::doing(rerail_prof::work::HEAD);
        let (j, store) = (cx.j, cx.store);
        cx.row.clear();
        for o in &j.out {
            let v = match o { Term::Slot(s) => slots[*s], Term::Const(c) => *c, Term::Cat(a, b) => cat(cx.syms, slots[*a], slots[*b]) };
            cx.row.push(v);
        }
        cx.n += 1;
        if let Some(c) = &mut cx.check { c.walked.extend_from_slice(&cx.row); }
        if let Some(c) = &mut cx.collect { c.extend_from_slice(&cx.row); return; }
        // Decision 0462: no relation past the width cap. Its rows and those this walk made (an upper bound: some
        // may repeat) stop at it; the run stops or cuts the probe (`width`), never fills memory.
        let rel = &store.rels[cx.head];
        if cx.fresh[cx.head].n + rel.n >= cx.cap { cx.error = Some(super::width::too_wide(&rel.table, cx.cap)); return; }
        cx.fresh[cx.head].emitted += 1;
        if (cfg!(debug_assertions) || order_verify()) && let Some(c) = &mut cx.order_check {
            if let Some(last) = &c.last {
                // Its planned run's claim, the head's first order (AD-010) or its leading columns (AD-013); else the
                // plan's order.
                let on: &[usize] = if c.runs { &rel.idx[0].cols[..c.led.unwrap_or(rel.k)] } else { &c.cols };
                if runs::cmp_vals(on, last, &cx.row).is_gt() {
                    order_violated(&rel.table, on, last, &cx.row, &format!("{} | {}", spec_line(cx.j, cx.store), plan_detail(cx.j, cx.store, false, c.first)));
                }
            }
            c.last = Some(cx.row.clone());
            #[cfg(any(test, feature = "test-hooks"))]
            ORDER_CHECKED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        cx.fresh[cx.head].offer(&cx.row, rel);
    }
    fn enter<'a>(cx: &mut Ctx<'a, '_>, i: usize, slots: &mut [i64]) {
        if !arrive_at(cx, i) { return; }
        let (j, store): (&'a JoinRule, &'a Store) = (cx.j, cx.store);
        // Keep exact sums until a predicate, lookup, function, or emitted head
        // observes the binding. A later filter can remove a row before that use.
        if !cx.pending.is_empty()
            && let Some((_,value))=cx.pending.iter().find(|(slot,_)|j.steps.get(i).map_or_else(
                ||j.out.iter().any(|term|matches!(term,Term::Slot(s) if s==slot)||matches!(term,Term::Cat(a,b) if a==slot||b==slot)),
                |step|step.observes(*slot))) {
                cx.error=Some(super::aggregation::sum_value(*value).unwrap_err());return;
            }
        // A node read a batch at a time (decision 0706 E1): the row waits with the step's others. Counted as
        // gone past every step, so no factored step records it as failed while it waits. Not while the walk holds a
        // scratch text (`texts`): a slot may name it, and it is gone when its step returns, before the batch runs (a
        // phase's `@cat("m", x)` of a node's text read `m.`, its tests ordered so the text came before the batched
        // step, ec929805d0). A deferred symbol lives to the morsel's end, past the batches' flush.
        // A view's test of a bound node against a constant whose bits its source built ahead (the filter's prepare):
        // its apply is the node's bit. Not a first step (its rows are a cut's), a delta's, a fused or ranged one, or
        // a screened one.
        if let Some(Step::Atom { src, neg, keys, binds, tests }) = j.steps.get(i)
            && i > 0 && i != cx.only_step && binds.is_empty() && !matches!(cx.vbits[i], Some(None))
            && j.fused[i].is_none() && j.ranges[i].is_none() && cx.screen.is_none_or(|f| f.step != i)
            && let Some(found) = cands::value_bits_test(j, src, keys, tests, slots, &mut cx.vbits[i], &mut cx.hints[i][0])
        {
            if found != *neg { go(cx, i + 1, slots); }
            return;
        }
        // Not a step past the tail's first (`cut_from`): a tail step's loop ends at the first head row made after it
        // was entered, and a batch run inside it makes other bindings' rows, which would end it before its own binding
        // reached the batch (one binding in a batch's rows lost, decision 0724 §9's units found it), as a spanning
        // batch is not past the tail either.
        // A binding entering a batched step past its batch comes out of the batch's order: the plan's order ends.
        if cx.order_check.as_ref().is_some_and(|c| c.batch.is_some()) && i <= cx.cut_from && matches!(cx.batch.get(i), Some(Some(_)))
            && !(cx.pending.is_empty() && cx.texts.is_empty())
        {
            why_unplanned("walk: a binding past its keyed batch");
            leave_order(cx);
        }
        if i <= cx.cut_from && let Some(Some((_, rows))) = cx.batch.get_mut(i) && cx.pending.is_empty() && cx.texts.is_empty() {
            rows.extend_from_slice(slots);
            cx.deep = j.steps.len();
            if rows.len() >= kinds::BATCH * slots.len() { run_batch(cx, i); }
            return;
        }
        let Some(step) = j.steps.get(i) else {
            emit_head(cx, slots);
            return;
        };
        /// The candidates: an input's index on exactly the key columns, a component relation's composite index, or
        /// its shortest posting chain among its key columns (every key is then checked), or every tuple when none is
        /// bound.
        use self::cands::{candidates, scan_within};
        match step {
            Step::Atom { src, neg, keys, binds, tests } => {
                // A screened probe (`join_filter`) whose key the filter refuses has no rows: a negated one holds.
                if let Some(f) = cx.screen && i == f.step && cx.screening.refuses(f, slots) {
                    if f.neg { go(cx, i + 1, slots); }
                    return;
                }
                cx.key.clear();
                cx.key.extend(keys.iter().map(|&(_, k)| val(slots, k)));
                let given = if i == 0 { cx.first.take() } else { None };
                let handed = given.is_some();
                // A test of one bound column of a derived input with a node-keyed index (decision 0694 step 1): one bit
                // read, no candidates. Not a first step (its rows are a cut's), one whose rows are restricted (a delta's,
                // `only`), or one read by a filter.
                if i > 0 && (*neg || binds.is_empty()) && i != cx.only_step && j.fused[i].is_none() && j.ranges[i].is_none()
                    && let Some(found) = cands::node_bits_test(j, src, keys, tests, cx.key.first().copied().unwrap_or(0), &mut cx.hints[i][0])
                {
                    if cx.clock.is_some() { count_match(j, i, u64::from(found), true); }
                    if found != *neg { go(cx, i + 1, slots); }
                    return;
                }
                // A test by several bound columns whose filter rejects its key (decision 0706 E2): no row holds it.
                if i > 0 && (*neg || binds.is_empty()) && i != cx.only_step && j.fused[i].is_none() && j.ranges[i].is_none()
                    && cands::filter_rejects(j, src, keys, tests, &cx.key)
                {
                    if *neg { go(cx, i + 1, slots); }
                    return;
                }
                // The key columns the probe matched exactly, which its rows need not be read or checked for
                // (`cands::exact_cols`). Candidates handed to the step were not found by its probe. A membership probe
                // of a view by several columns, nothing else read, is a test of the source (`View::tests_keys`).
                let membership = binds.is_empty() && tests.is_empty() && j.fused[i].is_none() && j.ranges[i].is_none();
                let exact: u64 = if handed || keys.is_empty() { 0 } else { cands::exact_cols(j, src, membership) };
                let need: u64 = keys.iter().filter(|&&(c, _)| exact >> c & 1 == 0).fold(0u64, |m, &(c, _)| m | 1 << c)
                    | tests.iter().fold(0u64, |m, &(c, c0)| m | 1 << c | 1 << c0)
                    | binds.iter().fold(0u64, |m, &(c, _)| m | 1 << c)
                    | j.fused_at(i).map_or(0, |f| f.gather.iter().fold(0u64, |m, &(_, c)| m | 1 << c));
                let within: Within = j.ranges[i].and_then(|r| r.within(slots, j.cells.as_deref()));
                // The step's probe state, held apart from `cx` while the step runs: its probe is read into the join as
                // found (`Cands::Stream`), inside which the steps after it use `cx`. Put back at the step's end.
                let mut last = cx.last[i].take().expect("the step's probe state, put back after each entry");
                // By source: a syntax view [4, visits 5], a held relation [6, 7], a component's relation [8, 9].
                let class = match src { Src::In(r, _) if j.bound(r).view.is_some() => 4, Src::In(..) => 6, _ => 8 };
                if !handed { cx.tally[0] += 1; cx.tally[class] += 1; }
                let (rows, mut cands) = given.unwrap_or_else(|| candidates(j, src, store, &cx.key, keys, &mut cx.hints[i], &mut last, need, within, true));
                // A scan's rows in the next step's key order: its probes are then one sorted batch (decision 0112).
                // A morsel's rows are in that order already (`morsels`).
                // Decision 0206: the rows still to read, at the step restricted to them (rows of another place, an
                // order that reads the atom elsewhere, are not restricted: read again, they make the same rows); and a
                // first step's candidates as read, so that a cut knows the rows it left. A scan going on from a cut
                // reads the rows it left, in their order where that is the key's (`scan_order`).
                let reads_delta = i == cx.only_step;
                let only = if reads_delta { cx.only.take().filter(|o| o.of == RowsOf::of(j, src)) } else { None };
                // The plan's order of the head from the scan's rows as they lie (`order_check`), asked before the scan
                // is put in its next probe's key order: where it plans the head's runs, whole or led (AD-010, AD-013),
                // the rows are read as they lie, the scan's sort and the settle's both left out (AD-015, the design's
                // "the scan that drives each join so its output arrives in the order its readers need").
                let mut early: Option<Option<OrderCheck>> = None;
                // A screened scan's rows are chosen from the range in its order (`Screening::select`): they lie in its
                // runs still.
                // A morsel's range (`morsels`) is the scan's rows as they lie too: its head rows a planned run each.
                // A morsel's rows listed (`Cands::Slice`) ascending lie in the range's runs as well; listed in another
                // order, they are in its next probe's key order (`scan_order`).
                let handed_slice = match &cands { Cands::Slice(ids) if handed && keys.is_empty() && !ids.is_empty() => Some(*ids), _ => None };
                let handed_range = handed && (matches!(cands, Cands::Range(..)) || handed_slice.is_some());
                // A cut's rows left in the order they lie (`Rows0::left`, read as they lie) are in the range's
                // recorded runs: the range's plan holds for them (its runs start by row id, `order_crosses`).
                if keys.is_empty() && (!handed || handed_range) && !cx.order_entered && cx.collect.is_none()
                    && only.as_ref().is_none_or(|o| o.order.as_ref().is_none_or(|v| v.is_sorted()))
                    && let Cands::Range(lo, hi) = cands
                {
                    early = Some(order_check(j, store, i, rows, lo, hi, &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols, None));
                }
                // A component's scan narrowed by a range, read through its order that leads with the range's column
                // (`Cands::Runs`, one run): its rows in that order (`ranged_order`), planned from it.
                if keys.is_empty() && !handed && only.is_none() && !cx.order_entered && cx.collect.is_none() && j.ranges.get(i).copied().flatten().is_some()
                    && matches!(cands, Cands::Runs(_)) && ranged_order(j, store, i).is_some()
                {
                    early = Some(first_check(j, store, i, ranged_arrives(j, store, false, i, &regroups_of(cx, j)), "ranged scan", &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols));
                }
                let ranged_lies = matches!(cands, Cands::Runs(_)) && early.as_ref().is_some_and(|c| c.as_ref().is_some_and(|c| c.runs && !c.sorted));
                let as_lies = early.as_ref().is_some_and(|c| c.as_ref().is_some_and(|c| c.runs && !c.sorted));
                // The columns the scan was put in order on (`scan_order`), if it was; the range a screen chose its rows
                // from as they lie, if one did.
                let mut screened: Option<(u32, u32)> = None;
                // Why the scan is read in no order its plan derives, where it is not (the profile's).
                let mut scan_why = "walk: its scan reordered or screened";
                // A cut's rows left in place, read as they lie: the range they lie in, planned as it is.
                let mut left_in_place: Option<(u32, u32)> = handed_slice.filter(|v| v.is_sorted()).map(|v| (v[0], v[v.len() - 1] + 1));
                let mut reordered: Option<Vector<usize>> = if handed_slice.is_some_and(|v| !v.is_sorted()) { scan_by(j, store, i, binds) } else { None };
                if as_lies && keys.is_empty() && !handed
                    && let Some((ids, (lo, hi))) = only.as_ref().and_then(|o| o.order.as_deref()).zip(match cands { Cands::Range(lo, hi) => Some((lo, hi)), _ => None })
                {
                    cands = Cands::Owned(ids.iter().copied().filter(|id| (lo..hi).contains(id)).collect());
                    left_in_place = Some((lo, hi));
                }
                // Its plan over the rows as they lie writes the run sorted (`OrderCheck::sorted`), and its next probe
                // names no key order to put the scan in (`scan_by`): read as they lie, under that plan.
                let sorted_lies = !as_lies && keys.is_empty() && !handed && early.as_ref().is_some_and(|c| c.as_ref().is_some_and(|c| c.runs && c.sorted))
                    && scan_by(j, store, i, binds).is_none();
                if sorted_lies && let Some((ids, (lo, hi))) = only.as_ref().and_then(|o| o.order.as_deref()).zip(match cands { Cands::Range(lo, hi) => Some((lo, hi)), _ => None }) {
                    cands = Cands::Owned(ids.iter().copied().filter(|id| (lo..hi).contains(id)).collect());
                    left_in_place = Some((lo, hi));
                }
                if as_lies && crate::code_rule_dsl::prof::on() && let Cands::Range(lo, hi) = cands {
                    crate::code_rule_dsl::prof::count("walk: a scan read as it lies for its plan's order (AD-015)", (hi - lo) as usize);
                }
                if keys.is_empty() && !handed && !as_lies && !sorted_lies {
                    let left = only.as_ref().and_then(|o| o.order.as_deref()).zip(match cands { Cands::Range(lo, hi) => Some((lo, hi)), _ => None });
                    let left_by = only.as_ref().and_then(|o| o.by.clone());
                    if let Some((ids, (lo, hi))) = left && left_by.is_some() {
                        // In the order the cut walk put them in (`Rows0::by`): read so, planned by it.
                        cands = Cands::Owned(ids.iter().copied().filter(|id| (lo..hi).contains(id)).collect());
                        reordered = left_by;
                        scan_why = "walk: a cut's rows in its order";
                    } else if let Some((ids, (lo, hi))) = left {
                        let ids: Vector<u32> = ids.iter().copied().filter(|id| (lo..hi).contains(id)).collect();
                        scan_why = "walk: a cut's rows in its order";
                        if crate::code_rule_dsl::prof::on() {
                            let e = match &early { None => "no early", Some(None) => "early none", Some(Some(c)) if c.sorted => "early sorted", Some(Some(c)) if c.runs => "early runs", Some(Some(_)) => "early no runs" };
                            crate::code_rule_dsl::prof::count_named_args(format_args!("unplanned detail: a cut's rows, no by: sorted {} {e}, scan_by {:?} :: {}", ids.is_sorted(), scan_by(j, store, i, binds), spec_line(j, store)), ids.len());
                        }
                        cands = Cands::Owned(match scan_order(j, store, i, rows, &cands, binds, Some(&ids), None) {
                            Some(order) => {
                                reordered = scan_by(j, store, i, binds);
                                order
                            }
                            None => {
                                // Kept as the cut left them: where they lie in place (ascending), the range's plan holds
                                // for them (`early`).
                                if early.is_some() && ids.is_sorted() {
                                    left_in_place = Some((lo, hi));
                                }
                                ids
                            }
                        });
                    } else if let Some(read) = walked_in_order(j, store, i, rows, &cands, binds, need, &mut reordered) {
                        scan_why = if reordered.is_some() { "walk: its scan read in its probe's order" } else { "walk: its scan read as it lies, no order derived" };
                        cands = read;
                    } else if let Some(order) = scan_order(j, store, i, rows, &cands, binds, None, None) {
                        cands = Cands::Owned(order);
                        reordered = scan_by(j, store, i, binds);
                        scan_why = if reordered.is_some() { "walk: its scan put in its probe's order" } else { "walk: its scan put in an order not known" };
                    }
                }
                // A screened scan (decision 0488): its candidates selected by the screen a block of keys at a time
                // (`Screening::select`), so only the rows it passes go on, and none is tested again at the screened
                // step. A view's rows read as the probe found them (`Cands::Read`) are tested a binding at a time.
                if i == 0 && keys.is_empty() && let Some(f) = cx.screen && let Some(c) = f.scan_col() {
                    let key = |id: u32| rows.row_need(id, 1 << c).at(c);
                    let selected = match &cands {
                        Cands::Range(lo, hi) => Some(cx.screening.select(f, *lo..*hi, key)),
                        Cands::Slice(ids) => Some(cx.screening.select(f, ids.iter().copied(), key)),
                        Cands::Owned(ids) => Some(cx.screening.select(f, ids.iter().copied(), key)),
                        Cands::Shared(ids) => Some(cx.screening.select(f, ids.iter().copied(), key)),
                        _ => None,
                    };
                    if let Some(ids) = selected {
                        if let Cands::Range(lo, hi) = cands && as_lies {
                            screened = Some((lo, hi));
                        }
                        cands = Cands::Owned(ids);
                    }
                }
                if !cx.order_entered && (i == 0 || i == cx.first_atom) {
                    if handed && !handed_range { why_unplanned("walk: a morsel's rows"); } else if !keys.is_empty() { why_unplanned("walk: its first atom probed by a key"); }
                }
                if (!handed || handed_range) && keys.is_empty() && !cx.order_entered && cx.collect.is_none() {
                    cx.order_entered = true;
                    if !matches!(cands, Cands::Range(..)) && screened.is_none() && left_in_place.is_none() && !ranged_lies {
                        // Its candidates' kind where no branch named another reason (the profile's).
                        const KINDS: [&str; 8] = ["walk: its scan's candidates a range", "walk: its scan's candidates a slice", "walk: its scan's candidates a list", "walk: its scan's candidates shared", "walk: its scan's candidates an order's runs", "walk: its scan's candidates pending", "walk: its scan's candidates a view's read", "walk: its scan's candidates streamed"];
                        why_unplanned(if scan_why == "walk: its scan reordered or screened" && cx.screen.is_none() { KINDS[cands_kind(&cands)] } else { scan_why });
                    }
                    if ranged_lies {
                        cx.order_check = early.take().flatten();
                        if let Some(c) = cx.order_check.as_ref().filter(|c| c.runs) {
                            cx.fresh[cx.head].plan_run_led(c.led);
                        }
                    }
                    if let Some((lo, hi)) = screened.or(left_in_place) {
                        cx.order_check = match early.take() {
                            Some(c) => c,
                            None => order_check(j, store, i, rows, lo, hi, &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols, None),
                        };
                        if let Some(c) = cx.order_check.as_ref().filter(|c| c.runs) {
                            cx.fresh[cx.head].plan_run_led(c.led);
                        }
                    }
                    if let (Some(by), Cands::Owned(_) | Cands::Read(_) | Cands::Slice(_)) = (&reordered, &cands) {
                        cx.order_check = reordered_check(j, store, i, by, &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols);
                        if let Some(c) = cx.order_check.as_ref().filter(|c| c.runs) {
                            cx.fresh[cx.head].plan_run_led(c.led);
                        }
                    }
                    if let Cands::Range(lo, hi) = cands {
                        cx.order_check = match early.take() {
                            Some(c) => c,
                            None => order_check(j, store, i, rows, lo, hi, &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols, None),
                        };
                        if let Some(c) = cx.order_check.as_ref().filter(|c| c.runs) {
                            cx.fresh[cx.head].plan_run_led(c.led);
                        }
                    }
                } else if !handed && !keys.is_empty() && !cx.order_entered && cx.collect.is_none() && i == cx.first_atom {
                    // Its first atom probed by a key: the probe's rows in its order, the head's a planned run of
                    // the order its plan derives from it.
                    cx.order_entered = true;
                    cx.order_check = probed_check(j, store, i, &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols);
                    if let Some(c) = cx.order_check.as_ref().filter(|c| c.runs) {
                        cx.fresh[cx.head].plan_run_led(c.led);
                    }
                } else if !handed && !keys.is_empty() && cx.order_entered && i == cx.first_atom {
                    // Probed again (the next binding before the walk): its rows a planned run of their own.
                    if let Some(c) = cx.order_check.as_mut() {
                        c.last = None;
                        if c.runs {
                            let led = c.led;
                            cx.fresh[cx.head].plan_run_led(led);
                        }
                    }
                } else if cx.order_entered && keys.is_empty() && !handed && i == cx.first_atom && cx.order_check.is_some()
                    && only.is_none() && matches!(cands, Cands::Runs(_)) && ranged_order(j, store, i).is_some()
                {
                    // A ranged scan entered again (the next binding's range): its rows a planned run of their own.
                    if let Some(c) = cx.order_check.as_mut() {
                        c.last = None;
                        if c.runs {
                            let led = c.led;
                            cx.fresh[cx.head].plan_run_led(led);
                        }
                    }
                } else if cx.order_entered && keys.is_empty() && !handed && i != cx.first_atom
                    && (probe_order(j, store, false, &j.steps[i]).is_none() || (matches!(cands, Cands::Range(..)) && reordered.is_none()))
                {
                    // A later atom with no key, scanned for each binding: its rows in the order the plan takes them
                    // in (`probe_order`: as they lie in one recorded run, read so; else none known).
                } else if cx.order_entered && keys.is_empty() && !handed {
                    why_unplanned(if i == cx.first_atom { "walk: its first atom scanned again" } else { "walk: a later scan put in another order" });
                    leave_order(cx);
                }
                if i == 0 && cx.budget != u64::MAX {
                    let mut list = rerail_blocks::vector::Vector::new();
                    if cx.clock.is_some() { count_shape(j, i, SITE_LIST0, cands_kind(&cands), 0); }
                    cands.any(|id| { if only.as_ref().is_none_or(|o| o.has(id)) { list.push(id) } false });
                    if cx.clock.is_some() && let Some(s) = j.shapes.get(i) { s[3 + SITE_LIST0].add(list.len() as u64); }
                    cx.list0 = Some((RowsOf::of(j, src), list.clone()));
                    // The order it reads them in: its probe's key (`scan_by`), or a ranged scan's through its order.
                    cx.list0_by = if ranged_lies { ranged_order(j, store, i).map(|c| c.into_iter().collect()) } else { reordered.clone() };
                    cands = Cands::Owned(list);
                }
                // A fused test is asked of its input whole: not one whose rows are restricted (a delta's, `only`), and
                // not past the tail, where the first row made ends the step and a chunk would ask its tests of rows
                // after the witness (the walk asks them row by row, up to it).
                if let Some(f) = j.fused_at(i).filter(|f| f.tests.is_empty() || (i < cx.cut_from && !f.tests.iter().any(|t| i + 1 + t.at == cx.only_step))) {
                    // Fused with the filters after it: the candidates a chunk at a time, the filters one row program
                    // over each chunk, and only its rows go on (`rowcode`).
                    // Its filters run inside the row program, not through `go`: they count as reached (`factored`).
                    if i + f.steps > cx.deep { cx.deep = i + f.steps; }
                    let mut s = std::mem::take(&mut cx.scratch[i]);
                    s.columns.resize_with(f.columns.len(), rerail_blocks::vector::Vector::new);
                    s.params.clear();
                    s.params.extend(f.params.iter().map(|p| { let v = val(slots, p.key); if p.doc { cx.j.document(v) } else { v } }));
                    // Past the tail (`cut_from`), the first row made ends the step's loop, as the row-by-row path
                    // ends it: a chunk's rows after it, and the candidates not yet gathered, would make the same head
                    // row again. Without it a fused step read every candidate past the head's last binding, and a
                    // planner pricing that step as one witness took a cross product there (work queue Q240). Its rows
                    // are gathered 8 at first, then 8 times as many each chunk, so a binding whose first rows hold a
                    // witness reads those alone: a zero count's helper over the lines between a decorator and each
                    // later def (`rr_agg15`) walked 25.4 M lines for 25,426 pairs, each pair's every line to the head.
                    let made = cx.n;
                    let cut = i >= cx.cut_from;
                    let mut limit = if cut { 8 } else { rowcode::CHUNK };
                    fn flush(cx: &mut Ctx<'_, '_>, i: usize, f: &rowcode::Fused, s: &mut rowcode::Scratch, slots: &mut [i64], cut: Option<u64>) {
                        // Each fused step's entries and its passes, as `go` counts them step by step.
                        let bump = |counts: &[[std::cell::Cell<u64>; 2]], m: usize, n: u64| {
                            let c = &counts[i + m][1]; c.set(c.get() + n);
                            let c = &counts[i + 1 + m][0]; c.set(c.get() + n);
                        };
                        bump(&cx.counts, 0, s.rows as u64);
                        let added = std::cell::Cell::new(s.rows as u64);
                        // On the stack (decision 0687): a chunk's words, `CHUNK / 64` at most.
                        if f.tests.iter().any(|t| t.view.is_some()) {
                            run_counts().view_tests.fetch_add(s.rows as u64, AtomicOrdering::Relaxed);
                        }
                        if f.tests.iter().any(|t| t.view.as_ref().is_some_and(|v| !v.looks.is_empty())) {
                            run_counts().view_looks.fetch_add(s.rows as u64, AtomicOrdering::Relaxed);
                        }
                        // The fused tests (`rowcode::Test`): a test of a view read by `Fused::run` a chunk at a time;
                        // another asked of the chunk at once where its input reads so (`cands::ask_chunk`: its input
                        // read by the key column in one loop), else row by row as the walk's test step asks it
                        // (`look`, `holds`), the row's values in the slots its keys read.
                        let mut asked = std::mem::take(&mut s.asked);
                        asked.resize_with(f.tests.len(), Default::default);
                        let asked = std::cell::RefCell::new(asked);
                        let (j, store, profiled) = (cx.j, cx.store, cx.clock.is_some());
                        let ask = |mut a: rowcode::Ask<'_>| {
                            let t = a.test;
                            let (test, at) = (&f.tests[t], i + 1 + f.tests[t].at);
                            let step = &j.steps[at];
                            let Some((none, one)) = cands::ask_chunk(j, step, test, &mut a, &mut asked.borrow_mut()[t]) else {
                                // Asked row by row (`Fused::run`'s `held`): counted by why (`cands::CHUNK_REFUSALS`).
                                if profiled && let Some(c) = j.shapes.get(at) {
                                    let live: u32 = a.alive.iter().map(|w| w.count_ones()).sum();
                                    c[27 + cands::chunk_refusal(j, step)].add(u64::from(live));
                                }
                                return false;
                            };
                            if profiled { count_asks(j, at, none, one); }
                            true
                        };
                        let held = |t: usize, r: usize, columns: &[rerail_blocks::vector::Vector<i64>], params: &[i64], out: &mut [i64]| {
                            let test = &f.tests[t];
                            for &(slot, b) in &test.slots {
                                slots[slot] = match b { rowcode::Bind::Column(k) => columns[k][r], rowcode::Bind::Param(k) => params[k] };
                            }
                            let at = i + 1 + test.at;
                            // A lookup: the one row its key names, its values of the columns it binds in `out`.
                            let found = if j.lookups.get(at).copied().unwrap_or(false) {
                                cands::look(j, &j.steps[at], store, slots, &mut asked.borrow_mut()[t], out)
                            } else {
                                cands::holds(j, &j.steps[at], store, slots, &mut asked.borrow_mut()[t])
                            };
                            if profiled { count_match(j, at, u64::from(found), true); }
                            found
                        };
                        let mark = cx.texts.len();
                        let words: rerail_blocks::frame::InlineVec<u64, { rowcode::CHUNK / 64 }> =
                            {
                                let _kind = rerail_prof::work::doing(rerail_prof::work::CHUNK);
                                f.tests(s, ask, held);
                                s.asked = asked.into_inner();
                                // The fused calls (`rowcode::Word::Call`), each row's as the walk's step evaluates it:
                                // its texts kept until the chunk's rows have run (`mark`).
                                f.calls(s, |c, r, columns, params| {
                                    let call = &f.calls[c];
                                    for &(slot, b) in &call.args {
                                        slots[slot] = match b { rowcode::Bind::Column(k) => columns[k][r], rowcode::Bind::Param(k) => params[k] };
                                    }
                                    match call.part {
                                        None => func_value(cx, i + 1 + call.at, slots),
                                        Some(p) => last_split(cx, i + 1 + call.at, slots).map(|v| v[usize::from(p)]),
                                    }
                                });
                                let counts = &cx.counts;
                                f.program(s, |m, n| if m + 1 < f.steps { bump(counts, m + 1, n); added.set(added.get() + n) })
                            }.iter().copied().collect();
                        // The chunk's filter work is charged after its rows run (below): charged first, a chunk
                        // whose filters alone spend the budget cut before its first row, every run (no progress).
                        'rows: for (w, &word) in words.iter().enumerate() {
                            let mut m = word;
                            while m != 0 {
                                // Cut (decision 0206): the rows from here on are left, so the row the cut stopped at
                                // (`at0`) is the last one run, not one of these never run.
                                if cx.stop { break 'rows; }
                                let r = 64 * w + m.trailing_zeros() as usize;
                                m &= m - 1;
                                for &(slot, b) in &f.binds {
                                    slots[slot] = match b { rowcode::Bind::Column(k) => s.columns[k][r], rowcode::Bind::Param(k) => s.params[k] };
                                }
                                if i == 0 { cx.at0 = s.ids[r]; cx.seen0 = true; }
                                if cx.clock.is_some() && let Some(c) = j.shapes.get(i) {
                                    let next = i + 1 + f.steps;
                                    c[if next >= j.steps.len() { 24 } else if j.lookups.get(next).copied().unwrap_or(false) { 25 } else { 26 }].add(1);
                                }
                                go(cx, i + 1 + f.steps, slots);
                                if cut.is_some_and(|made| cx.n > made) { break 'rows; }
                            }
                        }
                        cx.texts.truncate(mark);
                        cx.work += added.get();
                        if cx.work > cx.budget { cx.stop = true; }
                        s.rows = 0;
                        s.ids.clear();
                        s.columns.iter_mut().for_each(|c| c.clear());
                    }
                    let cut = cut.then_some(made);
                    let witnessed = |cx: &Ctx<'_, '_>| cut.is_some_and(|made| cx.n > made);
                    let shape = cx.clock.is_some().then(|| cands_kind(&cands));
                    let (mut walked, mut matched) = (0u64, 0u64);
                    rows.each(cands, need, &mut last, |id, row| {
                        walked += 1;
                        if cx.stop || witnessed(cx) { return true; }
                        if rows.dead(id) || only.as_ref().is_some_and(|o| !o.has(id)) { return false; }
                        if !keys.iter().all(|&(c, k)| exact >> c & 1 != 0 || row.at(c) == val(slots, k)) || !tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) { return false; }
                        matched += 1;
                        // A row starting the scan's next recorded run: the chunk before it runs first, its head rows
                        // the last run's.
                        if order_crosses(cx, i, id) {
                            if s.rows > 0 { flush(cx, i, f, &mut s, slots, cut); }
                            order_part(cx, i, id);
                        }
                        for &(k, c) in &f.gather { s.columns[k].push(row.at(c)); }
                        if i == 0 { s.ids.push(id); }
                        s.rows += 1;
                        if s.rows == limit {
                            flush(cx, i, f, &mut s, slots, cut);
                            limit = (limit * 8).min(rowcode::CHUNK);
                        }
                        false
                    });
                    if let Some(k) = shape { count_shape(j, i, SITE_GATHER, k, walked); count_match(j, i, matched, false); }
                    if s.rows > 0 && !cx.stop && !witnessed(cx) { flush(cx, i, f, &mut s, slots, cut); }
                    s.rows = 0;
                    s.ids.clear();
                    s.columns.iter_mut().for_each(|c| c.clear());
                    cx.scratch[i] = s;
                    if reads_delta { cx.only = only; }
                    cx.last[i] = Some(last);
                    return;
                }
                // An atom that binds nothing (`ann_root(_)`, a key all bound) is a test: every row it matches leads to
                // the same bindings, so the rest of the body runs once if one does (a semi-join), not once per row.
                let exists = *neg || binds.is_empty();
                // A row whose slots the rest of the body reads are those of a row it already failed for fails too
                // (`factored`): it is passed over, not joined on. `pfn`'s `pcall__ins` by `$o` gave 733,692 rows, each
                // tested against `fv` by `$m` alone and every one rejected, where few distinct `$m` were tested.
                let factor = if exists { None } else { cx.factor[i] };
                if factor.is_some() { cx.failed[i].begin_probe(); }
                let shape = cx.clock.is_some().then(|| cands_kind(&cands));
                let (mut walked, mut matched) = (0u64, 0u64);
                let found = rows.each(cands, need, &mut last, |id, row| {
                    cx.tally[1] += 1;
                    cx.tally[class + 1] += 1;
                    walked += 1;
                    if cx.stop { return true; }
                    if rows.dead(id) || only.as_ref().is_some_and(|o| !o.has(id)) { return false; }
                    if !keys.iter().all(|&(c, k)| exact >> c & 1 != 0 || row.at(c) == val(slots, k)) || !tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) { return false; }
                    matched += 1;
                    if exists { return true; }
                    for &(c, s) in binds { slots[s] = row.at(c); }
                    if i == 0 { cx.at0 = id; cx.seen0 = true; }
                    order_part(cx, i, id);
                    if let Some(Factor { read, n, upto }) = factor {
                        let mut key = [0i64; FACTOR_MAX];
                        for (x, &s) in read[..n].iter().enumerate() { key[x] = slots[s]; }
                        if let Some(added) = cx.failed[i].get(&key) {
                            for (c, d) in cx.counts[i..].iter().flatten().zip(added.iter()) { c.set(c.get() + d); }
                            cx.skipped += 1;
                            if shape.is_some() && let Some(l) = j.step_lookups.get(i) { l[3].add(1); }
                            return false;
                        }
                        let (made, deep) = (cx.n, cx.deep);
                        cx.deep = i;
                        let at = cx.snap.len();
                        cx.snap.extend(cx.counts[i..].iter().flatten().map(std::cell::Cell::get));
                        go(cx, i + 1, slots);
                        // Stopped before `upto`: only `read` of this row's bindings was looked at.
                        if cx.n == made && cx.deep < upto && cx.error.is_none() && !cx.stop {
                            let added = cx.counts[i..].iter().flatten().zip(&cx.snap[at..]).map(|(c, b)| c.get() - b);
                            cx.failed[i].record(&key, cx.snap.len() - at, added);
                        }
                        cx.snap.truncate(at);
                        cx.deep = cx.deep.max(deep);
                        return i >= cx.cut_from && cx.n > made;
                    }
                    let made = cx.n;
                    cx.tally[2] += 1;
                    go(cx, i + 1, slots);
                    // The head's row is made, and nothing from here on binds what it reads: every other row of this
                    // step makes the same one again (`tail`).
                    i >= cx.cut_from && cx.n > made
                });
                if let Some(k) = shape { count_shape(j, i, SITE_WALK, k, walked); count_match(j, i, matched, false); }
                if reads_delta { cx.only = only; }
                cx.last[i] = Some(last);
                if exists && found != *neg { go(cx, i + 1, slots); }
            }
            Step::Scalar { src, keys, tests, col, kind, out, bind, bound: Some((limit, strict)), .. } => {
                // A bounded min or max (decision 0511): the group's values on the bound's side, folded as the group
                // is read. Nothing is made per probe.
                cx.key.clear();
                cx.key.extend(keys.iter().map(|&(_, k)| val(slots, k)));
                let (limit, max) = (val(slots, *limit), *kind == ScalarKind::Max);
                let Some(c) = *col else { return };
                cx.tally[3] += 1;
                let (rows, cands) = candidates(j, src, store, &cx.key, keys, &mut cx.hints[i], cx.last[i].as_deref_mut().expect("the step's probe state"), 0, None, false);
                let mut best: Option<i64> = None;
                let mut inspected = 0;
                // Joined back at the extreme (`back_at_extreme`): the rows at it, kept as they are read.
                let mut at = cx.extreme[i].take();
                if let Some(a) = &mut at { a.clear(); }
                cands.any(|id| {
                    inspected += 1;
                    if rows.dead(id) { return false; }
                    let row = rows.row(id);
                    if keys.iter().all(|&(k, v)| row.at(k) == val(slots, v)) && tests.iter().all(|&(a, b)| row.at(a) == row.at(b)) {
                        let v = row.at(c);
                        let inside = match (max, *strict) {
                            (true, true) => v < limit,
                            (true, false) => v <= limit,
                            (false, true) => v > limit,
                            (false, false) => v >= limit,
                        };
                        if inside && best.is_none_or(|b| if max { v > b } else { v < b }) {
                            best = Some(v);
                            if let Some(a) = &mut at { a.clear(); }
                        }
                        if inside && best == Some(v) && let Some(a) = &mut at { a.push(id); }
                    }
                    false
                });
                charge(Unit::Value, inspected);
                let fused = at.is_some();
                cx.extreme[i] = at;
                let Some(v) = best else { return };
                if *bind { slots[*out] = v } else if slots[*out] != v { return }
                if fused { return at_extreme(cx, i, slots, rows); }
                go(cx, i + 1, slots);
            }
            Step::Scalar { src, keys, tests, col, kind, out, bind, bag, bound: None } => {
                cx.key.clear();
                cx.key.extend(keys.iter().map(|&(_, k)| val(slots, k)));
                // A count from the step's count table, once it has one (`table`, decision 0098 §1).
                let counting = *kind == ScalarKind::Count && col.is_none();
                if counting && let Some(n) = table::count(&j.forms[i], j, src, keys, tests, &cx.key, cx.at0) {
                    if *bind { slots[*out] = n } else if slots[*out] != n { return }
                    go(cx, i + 1, slots);
                    return;
                }
                // Joined back at the extreme (`back_at_extreme`, no memo then): the group read once, its rows at the
                // extreme kept for the next step.
                if let Some(mut at) = cx.extreme[i].take() {
                    let Some(c) = *col else { cx.extreme[i] = Some(at); return };
                    let max = *kind == ScalarKind::Max;
                    at.clear();
                    let (rows, cands) = candidates(j, src, store, &cx.key, keys, &mut cx.hints[i], cx.last[i].as_deref_mut().expect("the step's probe state"), 0, None, false);
                    let (mut best, mut inspected): (Option<i64>, u64) = (None, 0);
                    cands.any(|id| {
                        inspected += 1;
                        if rows.dead(id) { return false; }
                        let row = rows.row(id);
                        if keys.iter().all(|&(k, v)| row.at(k) == val(slots, v)) && tests.iter().all(|&(a, b)| row.at(a) == row.at(b)) {
                            let v = row.at(c);
                            if best.is_none_or(|b| if max { v > b } else { v < b }) { best = Some(v); at.clear(); }
                            if best == Some(v) { at.push(id); }
                        }
                        false
                    });
                    charge(Unit::Value, inspected);
                    cx.extreme[i] = Some(at);
                    let Some(v) = best else { return };
                    if *bind { slots[*out] = v } else if slots[*out] != v { return }
                    return at_extreme(cx, i, slots, rows);
                }
                let walked = std::cell::Cell::new(0u64);
                // A group's fold: no span of its own (the step's CPU is the join's table's), and from where the step's
                // last probe ended (`hints`: the keys come sorted where they can).
                let hints = &mut cx.hints[i];
                let mut build = |value: Option<usize>| {
                    let mut inspected=0;
                    let (rows, cands) = candidates(j, src, store, &cx.key, keys, hints, &mut LastProbe::default(), 0, None, false);
                    let mut summary = scalars::Summary::default();
                    cands.any(|id| {
                        inspected+=1;
                        // A row deleted in place (`Rel::based`) is in no group.
                        if rows.dead(id) { return false; }
                        let row = rows.row(id);
                        if keys.iter().all(|&(c,k)| row.at(c)==val(slots,k)) && tests.iter().all(|&(c,c0)| row.at(c)==row.at(c0)) {
                            summary.add(value.map(|c| row.at(c)));
                        }
                        false
                    });
                    charge(Unit::Value,inspected);
                    walked.set(walked.get() + inspected);
                    summary
                };
                let summary = if let Some(bag) = bag.as_ref().map(|h| j.bound(h)) {
                    let (pool, epoch) = match src {
                        Src::In(rel, _) => { let rel = j.bound(rel); (&rel.summaries, (rel.len(),0,rel.len(),rel.ndead)) }
                        Src::Full(r) | Src::FullMulti(r, _) => {let rel=&store.rels[*r]; (&rel.summaries,(rel.n,0,rel.n,rel.ndead))},
                        Src::Delta(r) => {let rel=&store.rels[*r]; (&rel.summaries,(rel.n,rel.lo,rel.hi,rel.ndead))},
                    };
                    pool.evaluate(bag, &cx.key, epoch, build)
                } else { build(*col) };
                if counting { table::spent(&j.forms[i], j, i, walked.get()); }
                if scalars::trace() {
                    let (name, n) = match src {
                        Src::In(rel, _) => { let r = j.bound(rel); (format!("in {}{}", r.name.get().cloned().unwrap_or_default(), if r.view.is_some() { " (view)" } else { "" }), r.len()) }
                        Src::Full(r) | Src::FullMulti(r, _) => (format!("full #{r}"), store.rels[*r].n),
                        Src::Delta(r) => (format!("delta #{r}"), store.rels[*r].hi - store.rels[*r].lo),
                    };
                    scalars::note(|| format!("{name} {kind:?} keys {} bag {} counted {}", keys.len(), bag.is_some(), counting), 1, u64::from(walked.get() > 0), walked.get(), n as u64);
                }
                if *kind==ScalarKind::Sum && *bind {
                    cx.pending.retain(|(slot,_)|slot!=out);
                    if let Ok(value)=i64::try_from(summary.sum) {slots[*out]=value;}
                    else {slots[*out]=0;cx.pending.push((*out,summary.sum));}
                    go(cx,i+1,slots);return;
                }
                let v = match summary.result(*kind) {
                    Ok(Some(v)) => v,
                    Ok(None) => return,
                    Err(e) => {cx.error=Some(e); return;}
                };
                if *bind { slots[*out] = v } else if slots[*out] != v { return }
                go(cx, i+1, slots);
            }
            Step::StrJoin { src, keys, tests, x, by, sep, out, bind } => {
                // Numbers before symbols, as SQL's `rr_join` sorts them (a column holds one or the other).
                #[derive(PartialEq, Eq, PartialOrd, Ord)]
                enum Sortable { Number(i64), Text(String) }
                cx.key.clear();
                cx.key.extend(keys.iter().map(|&(_, k)| val(slots, k)));
                let (rows, cands) = candidates(j, src, store, &cx.key, keys, &mut cx.hints[i], cx.last[i].as_deref_mut().expect("the step's probe state"), 0, None, false);
                let mut got: Vec<(Vec<Sortable>, String)> = Vec::new();
                let syms = &cx.syms;
                let sortable = |v: i64, sym: bool| if sym { Sortable::Text(syms.name(v).to_string()) } else { Sortable::Number(v) };
                cands.any(|id| {
                    if rows.dead(id) { return false; }
                    let row = rows.row(id);
                    if keys.iter().all(|&(c, k)| row.at(c) == val(slots, k)) && tests.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) {
                        let value = if x.1 { syms.name(row.at(x.0)).to_string() } else { row.at(x.0).to_string() };
                        // Then by x itself: a number by its value, not its digits.
                        got.push((by.iter().chain([x]).map(|&(c, sym)| sortable(row.at(c), sym)).collect(), value));
                    }
                    false
                });
                got.sort();
                got.dedup();
                let sep = cx.syms.name(*sep).to_string();
                let joined = got.into_iter().map(|(_, v)| v).collect::<Vec<_>>().join(&sep);
                let v = cx.syms.id(&joined);
                if *bind { slots[*out] = v } else if slots[*out] != v { return }
                go(cx, i + 1, slots);
            }
            Step::Lt { a, b, or_eq } => {
                let (x, y) = (val(slots, *a), val(slots, *b));
                if x < y || (*or_eq && x == y) { go(cx, i + 1, slots) }
            }
            Step::Cat { out, a, b, bind } if j.probes[i] & TEXT_OUT != 0 || [val(slots, *a), val(slots, *b)].iter().any(|v| scratch(cx, *v).is_some()) => {
                // A part or the whole held as text (`TEXT_OUT`): `@dot` of the texts, as `cat` makes it.
                let (x, y) = (val(slots, *a), val(slots, *b));
                let first = text(cx, x);
                let joined = if first.is_empty() { None } else { Some(format!("{first}.{}", text(cx, y))) };
                let mark = cx.texts.len();
                let v = match joined {
                    None if j.probes[i] & TEXT_OUT != 0 || scratch(cx, y).is_none() => y,
                    None => {
                        let t = text(cx, y);
                        text_value(cx, j.probes[i], *bind, &t)
                    }
                    Some(t) => text_value(cx, j.probes[i], *bind, &t),
                };
                if v == -1 && j.probes[i] & PROBE_OUT != 0 { return }
                if *bind { slots[*out] = v } else if slots[*out] != v { return }
                go(cx, i + 1, slots);
                cx.texts.truncate(mark);
            }
            Step::Cat { out, a, b, bind } => {
                let v = if j.probes[i] & UNREAD_OUT != 0 {
                    0
                } else if j.probes[i] & PROBE_OUT != 0 {
                    // A test of a bound slot (`bind` false) may meet a text this walk deferred (`text_value`).
                    match cat_held(cx.syms, val(slots, *a), val(slots, *b)).and_then(|v| if *bind { cx.syms.before_walk(Some(v)) } else { Some(v) }) { Some(v) => v, None => return }
                } else {
                    cat(cx.syms, val(slots, *a), val(slots, *b))
                };
                if *bind { slots[*out] = v } else if slots[*out] != v { return }
                go(cx, i + 1, slots);
            }
            Step::Split { a, b, last: true, .. } => {
                if let Some([va, vb]) = last_split(cx, i, slots) {
                    if let Some(s) = a { slots[*s] = va; }
                    if let Some(s) = b { slots[*s] = vb; }
                    go(cx, i + 1, slots);
                }
            }
            Step::Split { whole, a, b, ka, kb, last } => {
                // As `cat` makes it: `"" . w`, or at each "." with a part before it; with `last`, only the split whose
                // second part holds no ".".
                let probe = j.probes[i];
                // The whole's text, and each part's atom where the part is only looked up (`PROBE_A`, `PROBE_B`), read
                // under one read of the arena. `Err`: not known in memory, looked up after (`held`). A part not in
                // memory where a miss is final has no atom (`Atoms::misses_are_final`).
                type Part = Result<Option<i64>, ()>;
                let at = |w: &str| -> Vec<Option<usize>> {
                    if *last {
                        return match w.rfind('.') {
                            None => vec![None],
                            Some(0) => Vec::new(),
                            Some(p) => vec![Some(p)],
                        };
                    }
                    std::iter::once(None).chain(w.match_indices('.').filter(|(p, _)| *p > 0).map(|(p, _)| Some(p))).collect()
                };
                let (pa, pb) = (a.is_some() && probe & PROBE_A != 0 && probe & UNREAD_A == 0, b.is_some() && probe & PROBE_B != 0 && probe & UNREAD_B == 0);
                let fin = cx.syms.atoms.misses_are_final();
                let read = crate::content_store::atoms::Sym::try_from(val(slots, *whole)).ok().and_then(|id| cx.syms.atoms.in_memory(|m| {
                    let w = m.str(id)?;
                    let look = |t: &str| -> Part { match m.get(t) { Some(v) => Ok(Some(i64::from(v))), None if fin => Ok(None), None => Err(()) } };
                    let parts: Vec<(Option<usize>, Part, Part)> = at(w).into_iter().map(|p| {
                        let (x, y) = p.map_or(("", w), |p| (&w[..p], &w[p + 1..]));
                        (p, if pa { look(x) } else { Err(()) }, if pb { look(y) } else { Err(()) })
                    }).collect();
                    Some((w.to_owned(), parts))
                }));
                let (w, parts) = read.unwrap_or_else(|| {
                    let w = cx.syms.name(val(slots, *whole));
                    let parts = at(&w).into_iter().map(|p| (p, Err(()), Err(()))).collect();
                    (w, parts)
                });
                for (p, ax, by) in parts {
                    let (x, y) = p.map_or(("", w.as_str()), |p| (&w[..p], &w[p + 1..]));
                    let held = |cx: &mut Ctx<'_, '_>, part: Part, t: &str| match part { Ok(v) => v, Err(()) => cx.syms.before_walk(cx.syms.held(t)) };
                    match a {
                        Some(s) if probe & UNREAD_A != 0 => slots[*s] = 0,
                        Some(s) if probe & PROBE_A != 0 => match held(cx, ax, x) { Some(v) => slots[*s] = v, None => continue },
                        Some(s) => slots[*s] = cx.syms.id(x),
                        None => if !cx.syms.with_name(val(slots, *ka), |t| t == x) { continue },
                    }
                    match b {
                        Some(s) if probe & UNREAD_B != 0 => slots[*s] = 0,
                        Some(s) if probe & PROBE_B != 0 => match held(cx, by, y) { Some(v) => slots[*s] = v, None => continue },
                        Some(s) => slots[*s] = cx.syms.id(y),
                        None => if !cx.syms.with_name(val(slots, *kb), |t| t == y) { continue },
                    }
                    go(cx, i + 1, slots);
                }
            }
            Step::Eq { a, b } => if val(slots, *a) == val(slots, *b) { go(cx, i + 1, slots) },
            Step::Ne { a, b } => if val(slots, *a) != val(slots, *b) { go(cx, i + 1, slots) },
            Step::Func { out, bind, .. } => {
                let mark = cx.texts.len();
                let Some(v) = func_value(cx, i, slots) else { return };
                if *bind { slots[*out] = v } else if slots[*out] != v { return }
                go(cx, i + 1, slots);
                cx.texts.truncate(mark);
            }
            Step::Doc { a, b, eq } => if (cx.j.document(val(slots, *a)) == cx.j.document(val(slots, *b))) == *eq { go(cx, i + 1, slots) },
            Step::DocOf { out, n, bind } => {
                let d = cx.j.document(val(slots, *n));
                if *bind { slots[*out] = d } else if slots[*out] != d { return }
                go(cx, i + 1, slots);
            }
            Step::Test { op, s, p, matcher, test, want } => {
                let v = val(slots, *s);
                let hit = match (matcher.as_ref().map(|h| &**j.bound(h)), test, u32::try_from(v)) {
                    // The verdict kept for the symbol, else made and kept (decision 0478 step 2d).
                    (Some(m), Some(t), Ok(sym)) => {
                        let verdicts = cx.syms.atoms.kept();
                        match verdicts.get(*t, sym) {
                            crate::content_store::atoms::PASSES => true,
                            crate::content_store::atoms::FAILS => false,
                            _ => {
                                let hit = cx.syms.with_name(v, |t| m.is_match(t));
                                verdicts.put(*t, sym, hit);
                                hit
                            }
                        }
                    }
                    (Some(m), ..) => cx.syms.with_name(v, |t| m.is_match(t)),
                    (None, ..) => {
                        // The pattern read into the interner's buffer: a text made a test was 2.7 M on cold PostHog.
                        let mut pattern = std::mem::take(&mut cx.syms.buf);
                        pattern.clear();
                        cx.syms.with_name(val(slots, *p), |t| pattern.push_str(t));
                        let hit = cx.syms.with_name(v, |t| crate::code_rule_dsl::logic::strings::test(op, t, &pattern));
                        cx.syms.buf = pattern;
                        hit
                    }
                };
                if hit == *want { go(cx, i + 1, slots) }
            }
            Step::Unused {..}=>go(cx,i+1,slots),
            Step::Let { a, b } => {
                let pending=if let Key::Slot(source)=b {cx.pending.iter().find(|(slot,_)|slot==source).map(|(_,v)|*v)} else {None};
                cx.pending.retain(|(slot,_)|slot!=a);
                if let Some(value)=pending {cx.pending.push((*a,value));}
                slots[*a] = val(slots, *b); go(cx, i + 1, slots)
            }
            Step::In { a, set, want } => if set.contains(&val(slots, *a)) == *want { go(cx, i + 1, slots) },
        }
    }
    /// A first step that scans many rows, walked in morsels on the pool (MLDB's `parallelMapChunked` over a range,
    /// each chunk with its own accumulator, merged in order): its rows in the next step's key order (`scan_order`),
    /// cut into about `MORSELS_PER_THREAD` ranges a thread, of at least `MORSEL_ROWS` rows each. Each morsel walks
    /// with its own counts, interning cursor and new rows, which it settles (`Fresh::settle`: sorted by the first
    /// order, distinct, not held) before it ends; its rows are taken into the walk's in the morsels' order
    /// (`Fresh::absorb`), and a collecting walk's rows are its morsels' in order, as one walk reads them. Whether it
    /// did: not for a limited walk (its cut is a row of one walk's order), a walk under a test's count tables made at
    /// once (`count_tables_at_once`, this thread's), a step that is not a plain scan, nor on one thread.
    fn morsels(cx: &mut Ctx<'_, '_>, slots: &[i64]) -> bool {
        const MORSEL_ROWS: usize = 4096;
        const MORSELS_PER_THREAD: usize = 4;
        let threads = crate::threads::max();
        // Rows restricted at a later step than the first are read there, by one walk; a walk checked against its
        // class is one walk, its rows all seen.
        if threads < 2 || (cx.only.is_some() && cx.only_step != 0) || table::at_once() || cx.check.is_some() {
            return false;
        }
        let (j, store) = (cx.j, cx.store);
        let Some(Step::Atom { src, neg: false, keys, binds, .. }) = j.steps.first() else { return false };
        if !keys.is_empty() || !morsels_on() {
            return false;
        }
        // A walk that may make atoms defers its new texts in each morsel (`Deferred`), interned at the merge.
        let defer = makes_atoms(j);
        let mut hints = [0; runs::HINTS];
        let (rows, cands) = candidates_of(j, src, store, &mut hints);
        let Cands::Range(lo, hi) = cands else { return false };
        let within: Within = j.ranges[0].and_then(|r| r.within(slots, j.cells.as_deref()));
        // A range of the scan's column read alone (`scan_within`): its rows in morsels where they are a range, else
        // walked as the one walk reads them.
        let (rows, cands) = self::cands::scan_within(rows, lo, hi, within);
        let Cands::Range(lo, hi) = cands else { return false };
        if ((hi - lo) as usize) < 2 * MORSEL_ROWS * MORSELS_PER_THREAD {
            return false;
        }
        if ((hi - lo) as usize) < 2 * MORSEL_ROWS * MORSELS_PER_THREAD {
            return false;
        }
        // The rows in the order one walk reads them, less those a cut's rerun does not read again (decision 0206).
        let only = cx.only.take().filter(|o| o.of == RowsOf::of(j, src));
        let limited = cx.budget != u64::MAX;
        // The rows a cut left, in their order where that is the key's; else the range's in the key's order (then
        // restricted to the rows left).
        let left: Option<Vector<u32>> = only.as_ref().and_then(|o| o.order.as_ref()).map(|ids| ids.iter().copied().filter(|id| (lo..hi).contains(id)).collect());
        // Read as they lie where its plan derives the head's runs from that order (`order_check`, as the walk asks it,
        // AD-015): no scan order made; the rows a cut left then those it left in place.
        let as_lies = cx.collect.is_none() && left.as_ref().is_none_or(|l| l.is_sorted())
            && order_check(j, store, 0, rows, lo, hi, &regroups_of(cx, j), &store.rels[cx.head].idx[0].cols, None).is_some_and(|c| c.runs && !c.sorted);
        let order = if as_lies {
            None
        } else {
            let _s = crate::code_rule_dsl::logic::profile::span(|| "the morsels' scan order (scan_order)".into());
            scan_order(j, store, 0, rows, &Cands::Range(lo, hi), binds, left.as_deref(), None)
        };
        // The columns the list is in order on, where it was put in the probe's key order, or the cut's were.
        let list_by = if order.is_some() { scan_by(j, store, 0, binds) } else if left.is_some() { only.as_ref().and_then(|o| o.by.clone()) } else { None };
        let list: Option<Vector<u32>> = match (order, &only, left) {
            (o, _, Some(left)) => Some(o.unwrap_or(left)),
            (o, Some(only), None) => Some(o.map_or_else(|| (lo..hi).filter(|&id| only.has(id)).collect(), |o| o.into_iter().filter(|&id| only.has(id)).collect())),
            (Some(o), None, None) => Some(o),
            (None, None, None) if limited => Some((lo..hi).collect()),
            (None, None, None) => None,
        };
        let n = list.as_ref().map_or((hi - lo) as usize, |v| v.len());
        // A limited walk's budget is shared out evenly, rounded up: each morsel stops past its share, so a cut walk's
        // work reaches its budget, as one walk's does (the planner checks the line there: short of it by a share's
        // rounding, the line went on with a budget of a few rows, cut again), and where it stops does not depend on
        // the threads' timing.
        let left = cx.budget.saturating_sub(cx.work);
        let parts = (threads * MORSELS_PER_THREAD).min(n / MORSEL_ROWS).min(if limited { (left / MORSEL_ROWS as u64) as usize } else { usize::MAX });
        if parts < 2 {
            if let Some(o) = only { cx.only = Some(o); }
            return false;
        }
        // Each morsel's counts hold its own entry into the first step, the walk's one: a share more each.
        let share = if limited { (left + parts as u64).div_ceil(parts as u64) } else { u64::MAX };
        let cut = |p: usize| p * n / parts;
        let firsts: Vec<Cands<'_>> = (0..parts).map(|p| match &list {
            Some(o) => Cands::Slice(&o[cut(p)..cut(p + 1)]),
            None => Cands::Range(lo + cut(p) as u32, lo + cut(p + 1) as u32),
        }).collect();
        struct Out { n: u64, fresh: Fresh, rows: Vector<i64>, counts: Vector<[u64; 2]>, skipped: u64, work: u64, failed: Option<String>, error: Option<Error>,
                     left: Option<Vector<u32>>, texts: Vec<String>, tally: [u64; 10] }
        let (head, collecting, cut_from, cap) = (cx.head, cx.collect.is_some(), cx.cut_from, cx.cap);
        // Its writer's planned sort holds for each morsel's rows (`JoinRule::write_sorted`).
        let sorting = !collecting && cx.fresh.get(head).is_some_and(|f| f.sorting);
        let screen = cx.screen;
        let atoms = Arc::clone(&cx.syms.atoms);
        let mut outs: Vec<Option<Out>> = (0..parts).map(|_| None).collect();
        crate::threads::scope(|jobs| {
            for (first, out) in firsts.into_iter().zip(outs.iter_mut()) {
                let atoms = Arc::clone(&atoms);
                jobs.spawn("a join's morsel", move |_| {
                    let mut syms = Interner { atoms, buf: String::new(), failed: Mutex::new(None), deferred: defer.then(Default::default) };
                    let mut fresh: Vec<Fresh> = if collecting { Vec::new() } else { vec![Fresh::default(); head + 1] };
                    if sorting {
                        fresh[head].plan_sorted(true);
                    } else if !collecting {
                        fresh[head].plan_open();
                    }
                    let mut rows = rerail_blocks::vector::Vector::new();
                    let factor = factored(j);
                    let failed = factor.iter().map(|_| Default::default()).collect();
                    let mut w = Ctx { j, head, store, syms: &mut syms, fresh: &mut fresh, n: 0, key: rerail_blocks::vector::Vector::new(), row: rerail_blocks::vector::Vector::new(), error: None, cap, pending: Vec::new(),
                                      scratch: j.steps.iter().map(|_| rowcode::Scratch { cells: j.cells.clone(), ..Default::default() }).collect(), texts: Vec::new(),
                                      collect: if collecting { Some(&mut rows) } else { None }, at0: 0, seen0: false, hints: vec![[0; runs::HINTS]; j.steps.len()], vbits: vec![None; j.steps.len()], last: LastProbe::for_steps(j.steps.len()),
                                      factor, screen, batch: kinds::batches(j, share == u64::MAX || !collecting, screen.map(|f| f.step), None), screening: Default::default(), tally: [0; 10], failed, snap: rerail_blocks::vector::Vector::new(), skipped: 0, deep: 0, work: 0, budget: share, stop: false,
                                      only_step: usize::MAX, only: None, list0: None, cut_from,
                                      counts: j.counts.iter().map(|_| Default::default()).collect(), first: Some((rows_of_first(j, src, store), first)),
                                      list0_by: None, left0: None, clock: StepClock::start(j, store.rels.get(head).map_or("?", |r| &*r.table)), extreme: extremes(j), check: None, order_check: None, order_entered: false, first_atom: first_atom(j) };
                    let mut slots = slots.to_vec();
                    go(&mut w, 0, &mut slots);
                    flush_batches(&mut w);
                    let (n, skipped, work, error, tally) = (w.n, w.skipped, w.work, w.error.take(), w.tally);
                    // Cut at its share: its rows from the one it stopped in (that row included), as one walk's cut.
                    let left = w.stop.then(|| w.list0.as_ref().map_or_else(Vector::new, |(_, list)| {
                        let at = if w.seen0 { list.iter().rposition(|&x| x == w.at0).unwrap_or(0) } else { 0 };
                        list[at..].iter().copied().collect::<rerail_blocks::vector::Vector<_>>()
                    }));
                    let counts = w.counts.iter().map(|[a, b]| [a.get(), b.get()]).collect();
                    if let Some(f) = w.screen { f.record(&w.screening); }
                    // Its own thread's CPU, by step: added to the join's as it ends (the counts go by the walk's).
                    if let Some(mut clock) = w.clock.take() { clock.end(j, "walk"); }
                    drop(w);
                    let mut mine = if collecting { Fresh::default() } else { std::mem::take(&mut fresh[head]) };
                    let texts = syms.deferred.take().map_or_else(Vec::new, |d| d.texts);
                    // Rows holding a deferred text are settled once they hold its atom (`settle_deferred`).
                    if !collecting && texts.is_empty() { mine.settle(&store.rels[head]); }
                    *out = Some(Out { n, fresh: mine, rows, counts, skipped, work, failed: syms.failed.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner).take(), error, left, texts, tally });
                });
            }
        });
        if limited {
            cx.list0 = Some((RowsOf::of(j, src), list.unwrap_or_default()));
            cx.list0_by = list_by;
        }
        if outs.iter().flatten().any(|o| !o.texts.is_empty()) {
            settle_deferred(cx, &mut outs.iter_mut().flatten().map(|o| (&mut o.texts, &mut o.fresh, &mut o.rows)).collect::<Vec<_>>());
        }
        let _taken = crate::code_rule_dsl::logic::profile::span(|| "the morsels' rows taken (absorb)".into());
        for out in outs.into_iter().flatten() {
            // Each morsel entered the first step once, the walk once (as its counts, below); one that stopped also
            // counted the step it was refused, a walk that stops once.
            cx.work += out.work.saturating_sub(1 + u64::from(out.left.is_some()));
            for (a, b) in cx.tally.iter_mut().zip(out.tally) { *a += b; }
            if let Some(l) = out.left {
                cx.stop = true;
                cx.left0.get_or_insert_with(rerail_blocks::vector::Vector::new).extend(l);
            }
            cx.n += out.n;
            cx.skipped += out.skipped;
            for (c, [a, b]) in cx.counts.iter().zip(out.counts) { c[0].set(c[0].get() + a); c[1].set(c[1].get() + b); }
            // Each morsel entered the first step once; the walk did, once.
            let c = &cx.counts[0][0];
            c.set(c.get() - 1);
            if let Some(f) = out.failed { cx.syms.failed.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert(f); }
            if cx.error.is_none() { cx.error = out.error; }
            match cx.collect.as_deref_mut() {
                Some(c) => c.extend_from_slice(&out.rows),
                None => {
                    cx.fresh[head].absorb(out.fresh);
                    // Each morsel checked the cap on its own rows (decision 0462): together they are checked again.
                    let rel = &cx.store.rels[head];
                    if cx.error.is_none() && cx.fresh[head].n + rel.n > cx.cap { cx.error = Some(super::width::too_wide(&rel.table, cx.cap)); }
                }
            }
        }
        cx.counts[0][0].set(cx.counts[0][0].get() + 1);
        cx.work += 1 + u64::from(cx.stop);
        IN_MORSELS.with(|m| m.set(m.get() + 1));
        true
    }
    /// A walk in one piece. One that may make atoms defers its new texts, as a morsel does (`Deferred`), and interns
    /// them at its end with one `intern_all` (`settle_deferred`). Interned row by row, each new text took the arena's
    /// write lock, and every thread reading a text (`cat_held`, `with_str`) waited behind it: over PostHog, the run's
    /// most-waited lock once the planner's were gone (decision 0315). The walk's head rows go to a `Fresh` of its own
    /// (its rows hold deferred values until settled), absorbed into the stratum's as a morsel's are.
    fn whole(cx: &mut Ctx<'_, '_>, slots: &mut [i64]) {
        if !makes_atoms(cx.j) || cx.syms.deferred.is_some() {
            go(cx, 0, slots);
            return flush_batches(cx);
        }
        cx.syms.deferred = Some(Default::default());
        let (head, collecting) = (cx.head, cx.collect.is_some());
        let from = cx.collect.as_ref().map_or(0, |c| c.len());
        let before = if collecting { None } else { Some(std::mem::take(&mut cx.fresh[head])) };
        // Its writer's planned sort holds for the walk's own rows too.
        if before.as_ref().is_some_and(|f| f.sorting) {
            cx.fresh[head].plan_sorted(true);
        } else if !collecting {
            cx.fresh[head].plan_open();
        }
        go(cx, 0, slots);
        flush_batches(cx);
        let mut texts = cx.syms.deferred.take().map_or_else(Vec::new, |d| d.texts);
        let mut mine = if collecting { Fresh::default() } else { std::mem::take(&mut cx.fresh[head]) };
        let mut rows = cx.collect.as_deref_mut().map_or_else(Vector::new, |c| c.split_off(from));
        if texts.is_empty() {
            if !collecting { mine.settle(&cx.store.rels[head]); }
        } else {
            run_counts().deferred_walks[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            run_counts().deferred_walks[1].fetch_add(texts.len() as u64, std::sync::atomic::Ordering::Relaxed);
            settle_deferred(cx, &mut [(&mut texts, &mut mine, &mut rows)]);
        }
        match (cx.collect.as_deref_mut(), before) {
            (Some(c), _) => c.extend_from_slice(&rows),
            (None, Some(mut f)) => {
                f.absorb(mine);
                cx.fresh[head] = f;
            }
            (None, None) => unreachable!("a walk not collecting kept its head's rows"),
        }
    }
    /// The morsels' deferred texts interned, in the morsels' order (one `intern_all`), and each morsel's rows read
    /// with their atoms in place of its deferred values, in the head's columns that may hold a made text
    /// (`made_columns`); then each morsel's rows settled, on the pool, as a morsel that made no text settles its own.
    fn settle_deferred(cx: &mut Ctx<'_, '_>, outs: &mut [(&mut Vec<String>, &mut Fresh, &mut Vector<i64>)]) {
        let _kind = rerail_prof::work::doing(rerail_prof::work::HEAD);
        let mut order: Vec<&str> = Vec::new();
        let mut seen: HashMap<&str, usize> = HashMap::default();
        let at: Vec<Vector<usize>> = outs.iter().map(|(texts, _, _)| texts.iter().map(|t| *seen.entry(t.as_str()).or_insert_with(|| { order.push(t.as_str()); order.len() - 1 })).collect()).collect();
        let atoms = match cx.syms.atoms.intern_all(&order) {
            Ok(a) => a,
            Err(e) => {
                cx.syms.failed.get_mut().unwrap_or_else(std::sync::PoisonError::into_inner).get_or_insert_with(|| e.to_string());
                rerail_blocks::vector![0; order.len()]
            }
        };
        drop(seen);
        let (j, store, head, collecting) = (cx.j, cx.store, cx.head, cx.collect.is_some());
        let made = made_columns(j);
        let width = j.out.len();
        crate::threads::scope(|jobs| {
            for ((texts, fresh, rows), at) in outs.iter_mut().zip(&at) {
                if texts.is_empty() {
                    continue;
                }
                let map: Vector<i64> = at.iter().map(|&i| i64::from(atoms[i])).collect();
                let made = &made;
                jobs.spawn("a morsel's made texts", move |_| {
                    let swap_row = |row: &mut [i64]| {
                        for (v, _) in row.iter_mut().zip(made).filter(|(_, m)| **m) {
                            if let Some(&a) = v.checked_sub(DEFERRED).and_then(|i| map.get(usize::try_from(i).ok()?)) {
                                *v = a;
                            }
                        }
                    };
                    if collecting {
                        rows.chunks_exact_mut(width).for_each(swap_row);
                    } else {
                        assert_eq!(store.rels[head].k, width, "a head row is its terms");
                        // In place, where the rows lie; then sorted whole: the atoms' order is not the deferred values'.
                        fresh.map_rows(width, made, &store.rels[head].idx[0].cols, swap_row);
                        fresh.settle(&store.rels[head]);
                    }
                    texts.clear();
                });
            }
        });
    }
    /// Per column of the head, whether it may hold a text the walk makes: a `@cat` of the head, or a slot a `@cat`,
    /// a split, a text function or a joined text binds, or one a `Let` copies from such a slot.
    fn made_columns(j: &JoinRule) -> Vec<bool> {
        use crate::code_rule_dsl::logic::strings::functions::{signature, Kind};
        let mut made = vec![false; j.nslots];
        let mark = |s: usize, made: &mut Vec<bool>| if let Some(m) = made.get_mut(s) { *m = true };
        for step in &j.steps {
            match step {
                Step::Cat { out, .. } | Step::StrJoin { out, .. } => mark(*out, &mut made),
                Step::Func { name, out, .. } if signature(name).is_none_or(|(_, _, k)| matches!(k, Kind::Text)) => mark(*out, &mut made),
                Step::Split { a, b, .. } => {
                    for s in a.iter().chain(b) {
                        mark(*s, &mut made);
                    }
                }
                Step::Let { a, b: Key::Slot(src) } if made.get(*src).copied().unwrap_or(false) => mark(*a, &mut made),
                _ => {}
            }
        }
        j.out.iter().map(|t| match t { Term::Cat(..) => true, Term::Slot(s) => made.get(*s).copied().unwrap_or(false), Term::Const(_) => false }).collect()
    }
    /// Whether the walk may make atoms row by row: a joined head (`@cat` in it), a joined text, or a `@cat`, text
    /// function or split part whose text is interned (neither looked up, unread, nor held as the walk's scratch:
    /// `probes`). In morsels, such a walk defers its new texts (`Deferred`), interned at the merge in the morsels'
    /// order, so their ids are one walk's (decision 0292 §1; 0279 §7 kept such a walk whole). A walk that only
    /// reads texts walks in morsels as it did (0279 §7): the arena's reads take a shard of their own.
    fn makes_atoms(j: &JoinRule) -> bool {
        const KEPT: u8 = PROBE_OUT | UNREAD_OUT | TEXT_OUT;
        j.out.iter().any(|t| matches!(t, Term::Cat(..)))
            || j.steps.iter().zip(&j.probes).any(|(s, &p)| match s {
                Step::Cat { .. } | Step::Func { .. } => p & KEPT == 0,
                Step::Split { a, b, .. } => (a.is_some() && p & (PROBE_A | UNREAD_A) == 0) || (b.is_some() && p & (PROBE_B | UNREAD_B) == 0),
                Step::StrJoin { .. } => true,
                _ => false,
            })
    }
    /// A plain scan's rows and candidates, as `candidates` gives them for a step with no key.
    fn candidates_of<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store, _hints: &mut [u32; runs::HINTS]) -> (Rows<'a>, Cands<'a>) {
        match src {
            Src::In(rel, _) => { let rel = j.bound(rel); (Rows::In(rel), Cands::Range(0, rel.len() as u32)) }
            Src::FullMulti(r, _) => (Rows::Comp(&store.rels[*r]), Cands::Owned(rerail_blocks::vector::Vector::new())),
            Src::Delta(r) => { let rel = &store.rels[*r]; (Rows::Comp(rel), Cands::Range(rel.lo as u32, rel.hi as u32)) }
            Src::Full(r) => { let rel = &store.rels[*r]; (Rows::Comp(rel), Cands::Range(0, rel.n as u32)) }
        }
    }
    fn rows_of_first<'a>(j: &'a JoinRule, src: &'a Src, store: &'a Store) -> Rows<'a> {
        let mut hints = [0; runs::HINTS];
        candidates_of(j, src, store, &mut hints).0
    }
    let scratch = j.steps.iter().map(|_| rowcode::Scratch { cells: j.cells.clone(), ..Default::default() }).collect();
    let factor = factored(j);
    let failed = factor.iter().map(|_| Default::default()).collect();
    let screen = if limit.is_none() && each.is_none() && paired.is_none() && preset.is_empty() {
        join_filter::JoinFilter::choose(j, store)
    } else { None };
    let no_collect = collect.is_none();
    let mut cx = Ctx { j, head, store, syms, fresh, n: 0, key: rerail_blocks::vector::Vector::new(), row: rerail_blocks::vector::Vector::new(), error: None, cap: super::width::Limits::here().cap, pending: Vec::new(), scratch, texts: Vec::new(), collect, at0: 0, seen0: false, hints: vec![[0; runs::HINTS]; j.steps.len()], vbits: vec![None; j.steps.len()], last: LastProbe::for_steps(j.steps.len()),
                       factor, screen: screen.as_ref(), batch: kinds::batches(j, limit.is_none() || no_collect, screen.as_ref().map(|f| f.step), limit.as_ref().and_then(|l| l.only.as_ref()).map(|o| o.0)), screening: Default::default(), tally: [0; 10], failed, snap: rerail_blocks::vector::Vector::new(), skipped: 0, deep: 0,
                       work: 0, budget: limit.as_ref().map_or(u64::MAX, |l| l.budget), stop: false,
                       only_step: limit.as_ref().and_then(|l| l.only.as_ref()).map_or(usize::MAX, |o| o.0), only: limit.and_then(|l| l.only).map(|o| o.1), list0: None,
                       cut_from: usize::MAX, counts: j.counts.iter().map(|_| Default::default()).collect(), first: None, list0_by: None, left0: None,
                       clock: StepClock::start(j, store.rels.get(head).map_or("?", |r| &*r.table)), extreme: extremes(j), check, order_check: None, order_entered: false, first_atom: first_atom(j) };
    if cx.collect.is_none() { cx.cut_from = tail(j); }
    let t_setup = t_call.map(|t| t.elapsed());
    let mut slots = vec![0i64; j.nslots];
    for &(s, v) in preset { slots[s] = v; }
    let mut bindings = 0u64;
    match (each, paired, j.steps.first(), j.steps.get(1)) {
        (Some((ys, next)), ..) => {
            let mut vals = vec![0i64; ys.len()];
            loop {
                let out = cx.collect.as_deref_mut().expect("a join run for each value collects");
                if !next(out, &mut vals) { break }
                out.clear();
                for (&y, &v) in ys.iter().zip(&vals) { slots[y] = v; }
                bindings += 1;
                // Checked, the values taken, and where the binding's rows end (`class_site::Check::each`).
                if let Some(c) = cx.check.as_mut() && let Some(e) = &mut c.each { e.0.extend_from_slice(&vals); e.1 += 1; }
                go(&mut cx, 0, &mut slots);
                flush_batches(&mut cx);
                if let Some(c) = cx.check.as_mut() { let w = c.walked.len(); if let Some(e) = &mut c.each { e.2.push(w); } }
                if cx.error.is_some() || cx.stop { break; }
            }
        }
        // The first two steps' pairs from a level's batch: each left row binds the first atom's slots (its rows
        // passed its tests already), each right row is checked as the walk checks it and binds the second's.
        (None, Some(p), Some(Step::Atom { src: Src::In(r0, _), binds: b0, .. }), Some(Step::Atom { src: Src::In(r1, _), keys: k1, binds: b1, tests: t1, .. })) => {
            let (rows0, rows1) = (Rows::In(j.bound(r0)), Rows::In(j.bound(r1)));
            let bump = |cx: &Ctx<'_, '_>, i: usize, o: usize| { let c = &cx.counts[i][o]; c.set(c.get() + 1); };
            bump(&cx, 0, 0);
            // The pairs are in left row order, then right row order (`Kernel::Join`): left rows ascending are the
            // first atom's as they lie, its recorded runs planning the head's (the right rows for one left row in no
            // order known), a planned run a run of them.
            if cx.collect.is_none() && !p.lids.is_empty() && p.lids.is_sorted() {
                let (lo, hi) = (p.lids[0], p.lids[p.lids.len() - 1] + 1);
                cx.order_entered = true;
                cx.order_check = order_check(j, cx.store, 0, rows0, lo, hi, &regroups_of(&cx, j), &cx.store.rels[cx.head].idx[0].cols, Some(1));
                if let Some(c) = cx.order_check.as_ref().filter(|c| c.runs) {
                    let led = c.led;
                    cx.fresh[cx.head].plan_run_led(led);
                }
            }
            let mut last = u32::MAX;
            for (li, rid) in p.pairs.iter() {
                // At a cut the pairs after it are left: `at0` stays at the row it stopped at.
                if cx.error.is_some() || cx.stop { break; }
                if li != last {
                    last = li;
                    let id0 = p.lids[li as usize];
                    order_part(&mut cx, 0, id0);
                    let row = rows0.row(id0);
                    for &(c, s) in b0 { slots[s] = row.at(c); }
                    cx.at0 = id0;
                    cx.seen0 = true;
                    bump(&cx, 0, 1);
                    bump(&cx, 1, 0);
                }
                if rows1.dead(rid) { continue; }
                let row = rows1.row(rid);
                if !k1.iter().all(|&(c, k)| row.at(c) == val(&slots, k)) || !t1.iter().all(|&(c, c0)| row.at(c) == row.at(c0)) { continue; }
                for &(c, s) in b1 { slots[s] = row.at(c); }
                go(&mut cx, 2, &mut slots);
            }
            flush_batches(&mut cx);
        }
        _ => if !morsels(&mut cx, &slots) { whole(&mut cx, &mut slots) },
    }
    leave_order(&mut cx);
    // The walk's counts, into the join's, and its CPU by step.
    for (c, l) in j.counts.iter().zip(&cx.counts) { c[0].add(l[0].get()); c[1].add(l[1].get()); }
    if cx.clock.is_some() {
        for (l, x) in cx.last.iter_mut().zip(j.step_lookups.iter()) {
            if let Some(l) = l { x[5].add(std::mem::take(&mut l.hits)); }
        }
    }
    if let Some(mut c) = cx.check.take() && cx.error.is_none() && !cx.stop {
        let counts: Vec<[u64; 2]> = cx.counts.iter().map(|l| [l[0].get(), l[1].get()]).collect();
        // For each value, the class over the values the walk took.
        if c.class.is_none() && let Some((vals, n, _)) = &c.each {
            let plan = j.class.get().and_then(|p| p.as_ref().ok()).expect("a checked walk's plan");
            let ys = each_ys.expect("a walk for each value's slots");
            c.class = Some(class_site::run_aside(plan, class_site::Args { j, head: cx.head, store: cx.store, fresh: &mut [], preset, collect: None, paired: None, syms: &mut *cx.syms }, true, None, class_site::Drive::Bindings(ys, vals, *n))?);
        }
        // A class capture (`RERAIL_CLASS_CAPTURE`) of a walk run once, not for each value.
        if c.each.is_none() && let Some(Ok(plan)) = j.class.get() {
            let walk_ns = ((thread_cpu() - c.walk_t0) * 1e9) as u64;
            class_site::capture(plan, j, preset, &cx.syms.atoms, &c.walked, walk_ns, c.class_ns);
        }
        c.compare(j, cx.n, &counts, cx.work);
    }
    if let Some(f) = cx.screen { f.record(&cx.screening); }
    if let Some(mut clock) = cx.clock.take() { clock.end(j, "walk"); }
    scalars::explain(j,store);
    // Each passed-over row was read and tested against a hash set, as a probe is.
    if cx.skipped > 0 { charge(Unit::JoinRow, cx.skipped); j.passed_over.add(cx.skipped); }
    // A limited walk's work, and at a cut its delta rows left: from the first step's row it stopped at (that row
    // included: its rows so far are kept, a set's), in the order read; or, where the first step did not read the
    // delta, every delta row it was to read.
    if cx.budget != u64::MAX {
        let led = cx.list0.is_some();
        let total = cx.list0.as_ref().map_or(0, |l| l.1.len() as u64);
        // Cut: the first step's rows from the one it stopped at; with no rows known, all (`None`).
        let left = cx.stop.then(|| cx.list0.as_ref().map(|(of, list)| {
            if let Some(l) = &cx.left0 { return Rows0::left(*of, l, cx.list0_by.clone()); }
            let at = if cx.seen0 { list.iter().rposition(|&x| x == cx.at0).unwrap_or(0) } else { 0 };
            Rows0::left(*of, &list[at..], cx.list0_by.clone())
        }));
        let done = match &left { Some(Some(l)) => total - l.n.min(total), Some(None) => 0, None => total };
        if let Some(l) = limited {
            l.spent = Some(Spent { work: cx.work, left, done, led });
        }
    }
    if let (Some(t), Some(su)) = (t_call, t_setup) {
        use crate::code_rule_dsl::prof::count_named_args as c;
        let size = match cx.work { 0..=10 => "<=10", 11..=100 => "<=100", 101..=1000 => "<=1k", 1001..=10000 => "<=10k", 10001..=100000 => "<=100k", _ => ">100k" };
        let us = t.elapsed().as_micros() as usize;
        c(format_args!("walk {entry}: calls"), 1);
        c(format_args!("walk {entry}: calls entering {size} steps"), 1);
        c(format_args!("walk {entry}: us in calls entering {size} steps"), us);
        c(format_args!("walk {entry}: us"), us);
        c(format_args!("walk {entry}: us setting up"), su.as_micros() as usize);
        c(format_args!("walk {entry}: steps entered"), cx.work as usize);
        c(format_args!("walk {entry}: bindings given"), bindings as usize);
        c(format_args!("walk {entry}: probes (candidates)"), cx.tally[0] as usize);
        c(format_args!("walk {entry}: candidate rows visited"), cx.tally[1] as usize);
        c(format_args!("walk {entry}: rows an atom passed on"), cx.tally[2] as usize);
        c(format_args!("walk {entry}: scalar probes"), cx.tally[3] as usize);
        c(format_args!("walk {entry}: head rows"), cx.n as usize);
        let name_of = |src: &Src| match src {
            Src::In(r, _) => j.bound(r).name.get().cloned().unwrap_or_else(|| "?".into()).to_string(),
            Src::Full(r) | Src::FullMulti(r, _) => format!("{} (full)", store.rels[*r].table),
            Src::Delta(r) => format!("{} (delta)", store.rels[*r].table),
        };
        let mut key = format!("{entry}: {}", store.rels.get(head).map_or("-", |r| r.table.as_str()));
        // How each step runs, as planned: an atom whose filters run as its chunk's row program (`fuses`) and those
        // filters (`fused`, `rowcode`; a cut or a delta's step walks them), a lookup's one row (`look`), a batch of
        // node reads, keyed probes or pairs (`own`, `keyed`, `pairs`, decision 0706), or the walk's row by row.
        let form = |i: usize| -> &'static str {
            if (0..i).any(|k| j.fused_at(k).is_some_and(|f| i <= k + f.steps)) { return "fused"; }
            if j.fused_at(i).is_some() && matches!(cx.batch.get(i), Some(Some((kinds::Batched::Keyed(_), _)))) { return "span"; }
            if j.fused_at(i).is_some() { return "fuses"; }
            if j.lookups.get(i).copied().unwrap_or(false) { return "look"; }
            match cx.batch.get(i) {
                Some(Some((kinds::Batched::Own(_), _))) => "own",
                Some(Some((kinds::Batched::Keyed(_), _))) => "keyed",
                Some(Some((kinds::Batched::Held(_), _))) => "pairs",
                _ => "walk",
            }
        };
        for (i, st) in j.steps.iter().enumerate() {
            let what = match st { Step::Atom { src, .. } | Step::Scalar { src, .. } | Step::StrJoin { src, .. } => name_of(src), _ => String::new() };
            key.push_str(&format!("\n{} @{} {what}", shape_token(st), form(i)));
        }
        {
            let plans = crate::code_rule_dsl::logic::run::local::<WalkPlans>();
            let mut plans = plans.0.lock().unwrap();
            let e = plans.entry(key).or_insert_with(|| (0, vec![[0, 0]; j.steps.len()]));
            e.0 += 1;
            for (a, l) in e.1.iter_mut().zip(&cx.counts) { a[0] += l[0].get(); a[1] += l[1].get(); }
        }
        for (k, name) in [(4, "a syntax view"), (6, "a held relation"), (8, "a component relation")] {
            c(format_args!("walk {entry}: probes of {name}"), cx.tally[k] as usize);
            c(format_args!("walk {entry}: rows visited of {name}"), cx.tally[k + 1] as usize);
        }
    }
    match cx.error {Some(e)=>Err(e),None=>Ok(cx.n)}
}

/// The slots step `st` binds.
/// A probed atom's range on a column it binds: `col`, after the values `lo` and before `hi` (each with whether it is
/// in the range), which comparisons later in the body test against what is bound before the atom.
/// A probe's range of one column, its ends' values (`Ranged` with its ends read).
type Within = Option<(usize, runs::End, runs::End)>;

#[derive(Clone, Copy, Debug)]
pub struct Ranged {
    pub col: usize,
    pub lo: Option<(Key, bool)>,
    pub hi: Option<(Key, bool)>,
    /// A document's nodes: both ends are its slot `d`, read as the range of its cells (`Cells::range`, decision 0724
    /// §9), from a later `DocOf` test of the column against `d` (`ranges_from`).
    pub doc: bool,
}

impl Ranged {
    /// Its ends' values, read from `slots` (`Within`).
    fn within(&self, slots: &[i64], cells: Option<&dyn crate::code_rule_dsl::facts::vtab::Cells>) -> Within {
        let val = |k: Key| match k { Key::Slot(s) => slots[s], Key::Const(c) => c };
        if self.doc {
            // Its document's cells, as the chunk's batch makes them (`Cells::range`); a cell's key above its low bits
            // where no chunk is bound.
            let d = self.lo.map(|(k, _)| val(k))?;
            let [lo, past] = match cells {
                Some(c) => c.range(d).unwrap_or([0, 0]),
                None => [rerail_blocks::located::Located::of(d, 0).0, rerail_blocks::located::Located::of(d + 1, 0).0],
            };
            return Some((self.col, Some((lo, true)), Some((past, false))));
        }
        Some((self.col, self.lo.map(|(k, eq)| (val(k), eq)), self.hi.map(|(k, eq)| (val(k), eq))))
    }
}

/// Per step, a positive probed atom's range (`Ranged`): `line($p, $l, _)` probed by `$p`, then `$l > $a, $l < $b`
/// with `$a` and `$b` bound before it, reads only the rows of `$p` between them where an order of `line` holds `$l`
/// after `$p` (`Found::within`). The comparisons stay as filters: a range read only narrows the candidates. A zero
/// count's helper over the lines between a decorator and a later def read each pair's file's every line.
fn ranges(steps: &[Step]) -> Vec<Option<Ranged>> {
    ranges_from(steps, &[])
}

/// `ranges`, with the slots in `bound` bound before the first step (a rest whose first step was taken off, its row's).
fn ranges_from(steps: &[Step], bound: &[usize]) -> Vec<Option<Ranged>> {
    let mut before: Vector<usize> = bound.iter().copied().collect();
    steps.iter().enumerate().map(|(i, st)| {
        let r = match st {
            // A first scan of an input (no key) too, where its rows are in the column's order (`scan_within`).
            Step::Atom { neg: false, keys, binds, src, .. } if !keys.is_empty() || matches!(src, Src::In(..) | Src::Full(..) | Src::Delta(..)) => {
                let known = |k: &Key| match *k { Key::Const(_) => true, Key::Slot(s) => before.contains(&s) };
                let mut found: Option<Ranged> = None;
                for later in &steps[i + 1..] {
                    // `docof` of a column this atom binds, tested against a document bound before it: the column's
                    // range is the document's nodes (`Ranged::doc`). A mode line's `docof($n, $d)`, `$d` bound, then
                    // `qn($n, $q)`, read every node of `$d` to probe `qn` by each (433 of a move's 15 reach rows'
                    // documents, for 50 of `qn`'s rows).
                    if let Step::DocOf { out, n: Key::Slot(x), bind: false } = later
                        && before.contains(out)
                        && found.is_none()
                        && let Some(&(col, _)) = binds.iter().find(|&&(_, s)| s == *x)
                    {
                        found = Some(Ranged { col, lo: Some((Key::Slot(*out), true)), hi: Some((Key::Slot(*out), false)), doc: true });
                        continue;
                    }
                    let Step::Lt { a, b, or_eq } = later else { continue };
                    // `a < b`: a bound slot below the column is its lower end, above it its upper end.
                    let (col, end, upper) = match (a, b) {
                        (Key::Slot(x), y) if known(y) => match binds.iter().find(|&&(_, s)| s == *x) { Some(&(c, _)) => (c, *y, true), None => continue },
                        (y, Key::Slot(x)) if known(y) => match binds.iter().find(|&&(_, s)| s == *x) { Some(&(c, _)) => (c, *y, false), None => continue },
                        _ => continue,
                    };
                    let r = found.get_or_insert(Ranged { col, lo: None, hi: None, doc: false });
                    if r.col != col || r.doc { continue; }
                    let slot = if upper { &mut r.hi } else { &mut r.lo };
                    if slot.is_none() { *slot = Some((end, *or_eq)); }
                }
                found
            }
            _ => None,
        };
        before.extend(bound_by(st));
        r
    }).collect()
}

fn bound_by(st: &Step) -> Vector<usize> {
    match st {
        Step::Atom { neg: false, binds, .. } => binds.iter().map(|&(_, s)| s).collect(),
        Step::Cat { out, bind: true, .. } | Step::Scalar { out, bind: true, .. } | Step::Func { out, bind: true, .. }
        | Step::DocOf { out, bind: true, .. } | Step::StrJoin { out, bind: true, .. } => rerail_blocks::vector![*out],
        Step::Split { a, b, .. } => a.iter().chain(b).copied().collect(),
        Step::Let { a, .. } => rerail_blocks::vector![*a],
        _ => rerail_blocks::vector::Vector::new(),
    }
}

/// The first step from which the body binds no slot the head reads: past it, every row a step reads leads to the
/// same head row, so the walk needs one witness, not all of them (a semi-join on the rest of the body). A factorized
/// part's key, `fzk($d) :- demand($d), node($d, $v, …), line($v, $l)`, read every node of each document for one row
/// a document (PostHog: 10.6 M rows for 7,086 keys at one step).
pub fn tail(j: &JoinRule) -> usize {
    let head: Vector<usize> = j.out.iter().flat_map(|t| match *t { Term::Slot(s) => vec![s], Term::Cat(a, b) => vec![a, b], Term::Const(_) => Vec::new() }).collect();
    j.steps.iter().enumerate().filter(|(_, st)| bound_by(st).iter().any(|s| head.contains(s))).map(|(i, _)| i + 1).max().unwrap_or(0)
}

/// The most slots a factored step's failed set is keyed by.
const FACTOR_MAX: usize = 4;

/// A factored step's key (`factored`): the `n` slots of `read`, which the steps before `upto` read of its bindings.
#[derive(Clone, Copy)]
struct Factor { read: [usize; FACTOR_MAX], n: usize, upto: usize }

/// Per step, for an atom (after the first, not fused) that binds slots: `upto`, the first later step that reads
/// every slot it binds (or the head, past the last step), and `read`, the slots it binds that the steps before
/// `upto` read, at most `FACTOR_MAX`. A row's rest of the body that made nothing and entered no step from `upto` on
/// looked only at `read` of the row's bindings (with the slots bound before): every row with the same values fails
/// alike and is passed over. So the order a rule was planned in costs a probe per distinct value of what the
/// failing steps read, not per row: `pfn`'s `pcall__ins($c, $o, $m)` by `$o`, then `fv` by `$m` (which rejected all
/// 733,692 rows), then `!pfn__old($c, …)` (`upto`, the first step to read `$c`).
fn factored(j: &JoinRule) -> Vec<Option<Factor>> {
    j.steps.iter().enumerate().map(|(i, st)| {
        let Step::Atom { neg: false, binds, .. } = st else { return None };
        if i == 0 || binds.is_empty() || j.fused_at(i).is_some() { return None; }
        let reads = |t: &Step, s: usize| t.mentions(s);
        let mut bound: Vector<usize> = binds.iter().map(|&(_, s)| s).collect();
        bound.sort_unstable();
        bound.dedup();
        let mut seen: Vector<usize> = rerail_blocks::vector::Vector::new();
        let mut upto = j.steps.len();
        for (t, step) in j.steps.iter().enumerate().skip(i + 1) {
            let now: Vector<usize> = bound.iter().copied().filter(|&s| !seen.contains(&s) && reads(step, s)).collect();
            if seen.len() + now.len() == bound.len() { upto = t; break; }
            seen.extend(now);
        }
        // Nothing before `upto` to fail in, or too wide a key.
        if upto <= i + 1 || seen.len() > FACTOR_MAX { return None; }
        let mut read = [0usize; FACTOR_MAX];
        read[..seen.len()].copy_from_slice(&seen);
        Some(Factor { read, n: seen.len(), upto })
    }).collect()
}

#[cfg(test)]
pub mod posted_tests {
    use super::*;

    /// Decision 0112's shape: a relation's indexes are sorted orders, only for the key sets its probes bind, the
    /// first holding every column as its dedup test; a wave's rows are one run (its delta); a maintained relation
    /// started from a kept one shares the kept one's runs rather than copying them; an order holds under 4.5 bytes
    /// a row (an id and its fences; the full-row order 6.5, with its tags).
    #[test]
    fn indexes_are_orders_shared_by_a_maintained_relation() {
        let mut rel = Rel::new("t", b"iii", &[0, 1, 2]);
        // (0, 1) and (0) chain into the first order; (1) needs its own.
        rel.want(&[1, 0]);
        rel.want(&[0]);
        assert_eq!(rel.idx.len(), 1);
        rel.want(&[1]);
        assert_eq!(rel.idx.len(), 2);
        for w in 0..6i64 {
            let lo = rel.n;
            for i in 0..2000i64 {
                assert!(rel.push(&[w * 2000 + i, i % 97, (i * 31) % 1000]));
                // The dedup test: the same row again is not pushed, before or after its wave's runs are made.
                assert!(!rel.push(&[w * 2000 + i, i % 97, (i * 31) % 1000]));
            }
            let hi = rel.n;
            rel.set_delta(lo, hi);
            assert!(!rel.push(&[w * 2000 + 3, 3, 93]));
            // The delta reads this wave's rows only; all reads every wave's.
            let per = (0..2000).filter(|i| i % 97 == 5).count();
            assert_eq!(rel.probe(&[1], &[5], true).1, per);
            assert_eq!(rel.probe(&[1], &[5], false).1, per * (w as usize + 1));
            assert_eq!(rel.probe(&[0, 1], &[w * 2000 + 5, 5], false).1, 1);
        }
        let old = InRel::moved(rel);
        assert!(old.chains.iter().all(|ix| ix.runs() <= FROZEN_RUNS), "a frozen order holds a few runs");
        for ix in &old.chains {
            // Each order an id and a print of its lead an id (`Index::led`, t56 step 7 C), and its fences; a hash-led
            // one its rows' hashes too (`Index::hashes`, 4 bytes a row).
            let held = if ix.is_hashed() { 9.5 } else { 5.5 };
            assert!((ix.bytes() as f64) < held * old.n as f64, "{:?}: {} bytes a row", ix.cols, ix.bytes() as f64 / old.n as f64);
        }
        let based = Rel::based("t", b"iii", &old, None).expect("a kept relation to start from");
        for (ix, kept) in based.idx.iter().zip(&old.chains) {
            assert!(ix.shares(kept), "the maintained relation's order {:?} is a copy", ix.cols);
        }
        assert!(based.contains(&[3, 3, 93]) && !based.contains(&[3, 3, 94]));
    }

    /// A wave's derived rows in runs (AD-015): runs its writer planned in the first order, and between them runs its
    /// writer sorts, with repeats and rows held from earlier waves, checked in batches as they come. The relation then
    /// holds the same rows in the same places as when every row was in one run its writer sorts, and an order
    /// re-sorted on other columns (`reorder`, its runs' ranges known sorted) answers as the other's does.
    #[test]
    fn a_waves_planned_runs_are_merged_not_sorted() {
        // The sorted settle's merge (a lattice's, `RERAIL_SETTLE=sorted`).
        set_settle_sorted(Some(true));
        let mut x: u64 = 5;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % m) as i64
        };
        let (mut known, mut plain) = (Rel::new("t", b"iii", &[0, 1, 2]), Rel::new("t", b"iii", &[0, 1, 2]));
        for rel in [&mut known, &mut plain] {
            rel.want(&[2]);
        }
        for w in 0..4 {
            let (mut f, mut g) = (Fresh::default(), Fresh::default());
            g.plan_open();
            let rows = if w == 2 { 2 * FRESH_BATCH + 999 } else { 6000 };
            let mut made = 0;
            while made < rows {
                // A planned run in the first order (the columns in turn), then a few rows its writer sorts.
                let mut stretch: Vec<Vector<i64>> = (0..100 + next(400)).map(|_| rerail_blocks::vector![next(60), next(30), next(25)]).collect();
                let first = known.idx[0].cols.clone();
                stretch.sort_by(|a, b| runs::cmp_vals(&first, a, b));
                let planned = stretch.len();
                stretch.extend((0..next(4)).map(|_| rerail_blocks::vector![next(60), next(30), next(25)]));
                for (i, row) in stretch.into_iter().take(rows - made).enumerate() {
                    if i == 0 {
                        f.plan_run();
                    } else if i == planned {
                        f.plan_open();
                    }
                    f.offer(&row, &known);
                    g.offer(&row, &plain);
                    made += 1;
                }
            }
            assert!(w == 0 || f.n < rows, "wave {w}: rows the relation holds are not written");
            known.push_fresh(f, false);
            plain.push_fresh(g, false);
            assert_eq!((known.n, known.data.to_vec(0, known.n, 3)), (plain.n, plain.data.to_vec(0, plain.n, 3)), "wave {w}: the same rows in the same places");
            for rel in [&mut known, &mut plain] {
                let (lo, hi) = (rel.indexed, rel.n);
                rel.set_delta(lo, hi);
            }
        }
        // An order of a reader's key (led by its hash), its runs over ranges known sorted or not.
        for rel in [&mut known, &mut plain] {
            rel.want(&[2, 1]);
        }
        let ids = |rel: &Rel, key: &[i64]| {
            let ix = rel.idx.iter().find(|ix| ix.key_cols()[..2] == [2, 1] || ix.key_cols()[..2] == [1, 2]).expect("an order on (2, 1)");
            let mut v: Vector<u32> = ix.find(&rel.data, 3, key, None).ids().collect();
            v.sort_unstable();
            v
        };
        assert!(known.idx.iter().zip(&plain.idx).all(|(a, b)| a.bytes() <= b.bytes()));
        for a in 0..25 {
            for b in 0..30 {
                assert_eq!(ids(&known, &[a, b]), ids(&plain, &[a, b]), "key {a} {b}");
            }
        }
    }

    /// A settle's reader of its slots (`SlotRuns`) reads and writes each slot's value where `Slots` does: over a
    /// relation's own tail (lent, its chunks small and many), the room's next regions, and spans across a chunk's end.
    #[test]
    fn a_settles_resolved_slots_are_the_slots_values() {
        for held in [0usize, 3, 700, 5000] {
            let mut rel = Rel::new("t", b"iii", &[0, 1, 2]);
            for i in 0..held as i64 {
                rel.push(&[i, -i, 7]);
            }
            rel.set_delta(0, rel.n);
            let mut f = Fresh::default();
            f.plan_open();
            let n = 3 * rows::WAVE_SPAN as i64 + 517;
            for i in 0..n {
                f.offer(&[n - i, i * 3, i % 5], &rel);
            }
            let slots = f.slots().expect("rows in a room");
            let k = 3;
            let resolved = Slots { room: slots.room, spans: slots.spans }.resolved(k);
            let direct = resolved.runs.iter().filter(|e| e.split > 0).count();
            assert!(direct > 0, "{held} held: no span resolved");
            for q in f.live_from(0) {
                assert_eq!(resolved.row(q, k).to_vec(), slots.row(q, k).to_vec(), "{held} held: slot {q}");
            }
            // A write through it lands where `Slots` reads.
            let q = f.live_from(0)[rows::WAVE_SPAN as usize + 3];
            unsafe { resolved.put(q, &[-1, -2, -3]) };
            assert_eq!(slots.row(q, k).to_vec(), vec![-1, -2, -3], "{held} held");
        }
    }

    /// The dedup test a wave at a time (decision 0112): a wave's derived rows, in any order, repeated, and some
    /// held already (one of them dead), become the wave's new rows once each, whether they are checked at the wave's
    /// end or in batches as they come (`FRESH_BATCH`); the relation holds what a set of its rows would.
    #[test]
    fn a_waves_rows_are_checked_once_as_a_sorted_batch() {
        let mut x: u64 = 11;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % m) as i64
        };
        let mut rel = Rel::new("t", b"iii", &[0, 1, 2]);
        rel.want(&[2]);
        let mut set: std::collections::BTreeSet<Vector<i64>> = Default::default();
        for w in 0..5 {
            let mut f = Fresh::default();
            f.plan_open();
            // Few values a column: many repeats in the wave and many rows held from earlier waves.
            let rows = if w == 3 { 3 * FRESH_BATCH } else { 5000 };
            let mut new = std::collections::BTreeSet::new();
            for _ in 0..rows {
                let row = rerail_blocks::vector![next(40), next(30), next(20)];
                f.offer(&row, &rel);
                if !set.contains(&row) {
                    new.insert(row);
                }
            }
            assert!(w != 3 || f.n < rows, "a large wave is checked in batches as it comes");
            let lo = rel.n;
            assert_eq!(rel.push_fresh(f, false), !new.is_empty());
            let hi = rel.n;
            assert_eq!(hi - lo, new.len(), "wave {w}: each new row once");
            rel.set_delta(lo, hi);
            set.extend(new);
            if w == 1 {
                // A row deleted in place is new again when derived again.
                let id = (0..rel.n as u32).find(|&id| !rel.dead(id)).expect("a row");
                assert!(kill(&mut rel.dead, id));
                rel.ndead += 1;
                set.remove(&*rel.row(id as usize));
            }
        }
        let live: std::collections::BTreeSet<Vector<i64>> = (0..rel.n).filter(|&id| !rel.dead(id as u32)).map(|id| rerail_blocks::vector::Vector::from(&rel.row(id)[..])).collect();
        assert_eq!(live, set);
        assert_eq!((0..rel.n).filter(|&id| !rel.dead(id as u32)).count(), set.len(), "no live row twice");
    }

    /// A column's sorted index is the same whichever way it is built (in order, few values, many): its rows sorted
    /// stably by value.
    #[test]
    fn a_sorted_index_is_its_rows_sorted_stably_by_value() {
        let mut x: u64 = 7;
        let mut next = |m: u64| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % m) as i64
        };
        let columns: Vec<Vector<i64>> = vec![
            rerail_blocks::vector![],
            rerail_blocks::vector![5],
            (0..100).map(|i| i / 3).collect(),
            (0..1000).map(|_| next(7) - 3).collect(),
            (0..1000).map(|_| next(1 << 40)).collect(),
            (0..50).map(|_| next(2)).collect(),
        ];
        for col in columns {
            let got = Sorted::of(&col);
            let mut ids: Vector<u32> = (0..col.len() as u32).collect();
            ids.sort_by_key(|&r| col[r as usize]);
            assert_eq!(got.ids, ids, "{col:?}");
            let mut keys = col.clone();
            keys.sort_unstable();
            keys.dedup();
            assert_eq!(got.keys, keys);
            assert_eq!(got.starts.len(), keys.len() + 1);
            for (i, k) in keys.iter().enumerate() {
                assert!(got.ids[got.starts[i] as usize..got.starts[i + 1] as usize].iter().all(|&r| col[r as usize] == *k));
            }
            assert_eq!(*got.starts.last().unwrap() as usize, col.len());
        }
    }

    /// A view's mark (`InRel::mark`) finds it unchanged while it reads the same source (decision 0488: heavy values
    /// over a view were counted again at every stratum); another source, or another relation, is not known.
    #[test]
    fn a_views_mark_finds_it_unchanged_over_its_source() {
        let source = |rows: i64| {
            let mut input = Rel::new("kind", b"ii", &[0, 1]);
            for i in 0..rows { input.push(&[i, i % 5]); } // copy: not block data (a test's input rows)
            Derived::source(Arc::new(InRel::moved(input)), None)
        };
        let viewing = |src: &Arc<dyn crate::code_rule_dsl::facts::vtab::Source>| {
            // copy: not block data (the test's relation under the view, its source's rows).
            let flat: Vector<i64> = (0..src.len()).flat_map(|r| [0, 1].map(|c| src.value(r, c))).collect();
            let n = flat.len() / 2;
            let mut v = Arc::into_inner(InRel::from_flat(flat, n, vec![b'i'; 2])).expect("a new relation");
            v.view = Some(View { src: Arc::clone(src), cols: rerail_blocks::vector![0, 1], ids: None, eqs: Vec::new(), of: None, orders: OnceLock::new() });
            v
        };
        let a: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = source(40);
        let mut view = Box::new(viewing(&a));
        let mark = view.mark();
        assert_eq!(view.delta_ids_since_mark(&mark).map(|d| d.counts()), Some((0, 0)), "the same view: unchanged");
        assert!(viewing(&a).delta_ids_since_mark(&mark).is_none(), "another relation over the source");
        // The same relation, rows and address, now over another source: its change is not known.
        view.view = Some(View { src: source(40), cols: rerail_blocks::vector![0, 1], ids: None, eqs: Vec::new(), of: None, orders: OnceLock::new() });
        assert!(view.delta_ids_since_mark(&mark).is_none(), "another source");
    }

    /// A source keyed on its node column (`Source::keys_rows`), as a batch's views are: its rows another source's,
    /// a row found by a map of the node column.
    struct NodeKeyed(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>, HashMap<i64, usize>);
    impl crate::code_rule_dsl::facts::vtab::Source for NodeKeyed {
        fn laid(&self) -> rerail_blocks::order::Laid { self.0.laid() }
        fn columns(&self) -> Vec<String> { self.0.columns() }
        fn len(&self) -> usize { self.0.len() }
        fn estimated_matches(&self, column: usize, batch: bool) -> usize { self.0.estimated_matches(column, batch) }
        fn indexed(&self, column: usize) -> bool { self.0.indexed(column) }
        fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> { self.0.lookup(column, values) }
        fn value(&self, row: usize, column: usize) -> i64 { self.0.value(row, column) }
        fn keys_rows(&self, column: usize) -> bool { column == 1 }
        fn key_row(&self, column: usize, value: i64) -> Option<usize> { assert_eq!(column, 1); self.1.get(&value).copied() }
    }

    /// A view held in place (`InRel::viewed`) probed by a column its source keys (`Keyed`) finds no order and finds
    /// what a copy of its rows finds: by the key alone, the key with another column, keys absent, between documents and
    /// past them (a node's ids out of row order, as with definition ids). A source that keys none of the view's
    /// columns gives it no key, and its probes find what the copy's find too.
    #[test]
    fn a_views_probes_by_its_key_are_its_copys() {
        let node = |d: i64, i: i64| (d << 32) | i;
        for by_source in [false, true] {
            let mut input = Rel::new("node", b"iiii", &[0, 1, 2, 3]);
            for d in [3, 2, 1] {
                for i in 0..200 {
                    // Ids out of row order within a document.
                    let id = (i * 7) % 200;
                    input.push(&[d, node(d, id), id % 7, i * 3]);
                }
            }
            let inner = Derived::source(Arc::new(InRel::moved(input)), None);
            let source: Arc<dyn crate::code_rule_dsl::facts::vtab::Source> = if by_source {
                let rows = (0..inner.len()).map(|r| (inner.value(r, 1), r)).collect();
                Arc::new(NodeKeyed(Arc::clone(&inner), rows))
            } else {
                inner
            };
            for (cols, at) in [(vec![1, 2], 0), (vec![2, 1, 3], 1), (vec![0, 2], 0)] {
                let key = (by_source && cols[at] == 1).then_some(at);
                let view = InRel::viewed(Arc::clone(&source), cols.iter().copied().collect(), vec![b'i'; cols.len()]);
                assert_eq!(view.keyed.as_ref().map(|ky| (ky.col, ky.at)), key.map(|c| (c, 1)), "{cols:?}");
                // The test's truth: a copy of the view's rows.
                let mut flat = rerail_blocks::vector::Vector::new();
                source.for_rows(&cols, &mut |_, row| flat.extend_from_slice(row));
                let n = flat.len() / cols.len();
                let copy = InRel::from_flat(flat, n, vec![b'i'; cols.len()]);
                let other = (at + 1) % cols.len();
                for probe in [vec![at], vec![at, other], vec![other, at]] {
                    for nd in [node(1, 0), node(1, 199), node(2, 0), node(2, 77), node(3, 199), node(3, 200), node(4, 0), 0, i64::MAX, i64::MIN] {
                        // The other columns at 0: node(2, 77)'s column 2 is 77 % 7, 0 too.
                        let key_of: Vector<i64> = probe.iter().map(|&c| if c == at { nd } else { 0 }).collect();
                        let rows = |r: &InRel| { let mut out = Vec::new(); r.probe_each(&probe, &key_of, &mut |row| out.push((0..cols.len()).map(row).collect::<Vec<_>>())); out };
                        assert!(probe != [at] || nd != node(2, 77) || cols[at] != 1 || rows(&copy).len() == 1, "a probe that finds a row");
                        assert_eq!(rows(&view), rows(&copy), "{cols:?} {probe:?} {key_of:?}");
                        if key.is_none() {
                            continue;
                        }
                        // Its candidates, before the other keys are checked: the key's row.
                        let held = rows(&copy).len().max(usize::from(copy.probe_size(&[at], &[nd]) > 0.0));
                        assert_eq!(view.probe_size(&probe, &key_of), held as f64, "{cols:?} {probe:?} {key_of:?}");
                        let mut seen = 0;
                        let m = view.probe_sample(&probe, &key_of, 4, &mut || 0, &mut |_| seen += 1);
                        assert_eq!((m, seen), (rows(&copy).len() as f64, rows(&copy).len()), "{cols:?} {probe:?} {key_of:?}");
                    }
                }
                let Some(kc) = key else { continue };
                // The view's index for a probe with its key is the source's key; without it, not.
                for probe in [vec![kc], vec![kc, other]] {
                    assert!(view.index(&probe).keyed, "{cols:?} {probe:?}");
                }
                assert!(!view.index(&[other]).keyed, "{cols:?}");
            }
        }
    }

    /// K-R11 (decision 0456 K7): a relation declared sorted is laid out sorted on column 0 when its component is
    /// done: its live rows (a dead one left out) sorted on that column alone, stably (decision 0678 step 8), known
    /// sorted on it for the whole of them, so an order on it is its rows in place; rows that came in order on another
    /// column are left in it instead.
    #[test]
    fn a_relation_declared_sorted_is_laid_out_in_order() {
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        rel.ordered = true;
        for row in [[5, 1], [2, 9], [5, 0], [1, 1], [2, 3]] {
            assert!(rel.push(&row));
        }
        assert!(kill(&mut rel.dead, 1));
        rel.ndead += 1;
        let r = InRel::moved(rel);
        let rows: Vector<[i64; 2]> = (0..r.n).map(|i| [r.at(i).at(0), r.at(i).at(1)]).collect();
        assert_eq!(rows, [[1, 1], [2, 3], [5, 1], [5, 0]], "on column 0, ties as they came");
        assert_eq!((r.ndead, r.sorted.within(&[0], 0, r.n as u32)), (0, vec![(0, 4)]));
        // Rows that come in order on column 1 (a join's output, in its probe side's order) stay so, known sorted on it.
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        rel.ordered = true;
        for row in [[5, 0], [2, 1], [9, 1], [1, 4]] {
            assert!(rel.push(&row));
        }
        let r = InRel::moved(rel);
        let rows: Vector<[i64; 2]> = (0..r.n).map(|i| [r.at(i).at(0), r.at(i).at(1)]).collect();
        assert_eq!(rows, [[5, 0], [2, 1], [9, 1], [1, 4]], "left in column 1's order");
        assert_eq!(r.sorted.within(&[1], 0, r.n as u32), vec![(0, 4)]);
    }

    /// Decision 0456 K7: a source whose rows lie in an order (`Source::order`, a kept relation read in place) is known
    /// sorted over every row on its order's columns but the last (as a relation laid out in order is), so a scan of
    /// it for the next step's probes is not sorted again; one with no order is known in none.
    #[test]
    fn a_source_in_order_is_known_sorted() {
        struct InOrder(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>);
        impl crate::code_rule_dsl::facts::vtab::Source for InOrder {
            fn columns(&self) -> Vec<String> { self.0.columns() }
            fn len(&self) -> usize { self.0.len() }
            fn estimated_matches(&self, c: usize, batch: bool) -> usize { self.0.estimated_matches(c, batch) }
            fn indexed(&self, _: usize) -> bool { false }
            fn lookup(&self, _: usize, _: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> { None }
            fn value(&self, row: usize, c: usize) -> i64 { self.0.value(row, c) }
            fn laid(&self) -> rerail_blocks::order::Laid { rerail_blocks::order::Laid::one(self.len() as u32, rerail_blocks::order::Order::on(0, &[1])) }
        }
        let cols = vec![Some(rerail_blocks::vector![1, 1, 2, 5]), Some(rerail_blocks::vector![3, 4, 0, 9])];
        let src = super::columns_source(vec!["a".into(), "b".into()], cols, rerail_blocks::order::Order::on(0, &[]));
        let r = InRel::over_source(Arc::new(InOrder(src.clone())), b"ii".to_vec());
        assert_eq!(r.orders().within(&[0], 0, 4), vec![(0, 4)], "a scan by its first column");
        assert_eq!(r.orders().within(&[0, 1], 0, 4), vec![(0, 4)], "in the order on both columns");
        assert!(r.orders().within(&[1], 0, 4).is_empty(), "not by its second alone");
        let first = InRel::over_source(src, b"ii".to_vec());
        assert_eq!(first.orders().within(&[0], 0, 4), vec![(0, 4)], "a source stated in order on its first column");
        assert!(first.orders().within(&[0, 1], 0, 4).is_empty(), "and on that alone");
    }


    /// Statistics read from a kept relation's postings are those measured from its rows, with dead rows left out.
    #[test]
    fn statistics_from_postings_are_the_measured_ones() {
        let node = |d: i64, i: i64| (d << 32) | i;
        let mut rel = Rel::new("t", b"iii", &[0, 1, 2]);
        // Each column's statistics are read from an order leading with it.
        for c in 0..3 { rel.want(&[c]); }
        // Column 0 a node (a key), column 1 a value shared within and across documents, column 2 another document's
        // node (as a reference) or a small number.
        for d in 1..4 {
            for i in 0..20 {
                rel.push(&[node(d, i), i % 3, if i % 2 == 0 { node(4 - d, i % 5) } else { i % 4 }]);
            }
        }
        let old = InRel::moved(rel);
        let mut gone = Rel::new("g", b"iii", &[0, 1, 2]);
        for (d, i) in [(1, 0), (1, 1), (2, 3), (3, 9), (3, 12)] {
            gone.push(&[node(d, i), i % 3, if i % 2 == 0 { node(4 - d, i % 5) } else { i % 4 }]);
        }
        let gone = InRel::moved(gone);
        for rel in [old.clone_rows(), InRel::moved(Rel::based("t", b"iii", &old, Some(&gone)).expect("few rows dead"))] {
            let rel = Arc::new(rel);
            let source = Derived::source(Arc::clone(&rel), None);
            let measured: Vector<[i64; 4]> = crate::code_rule_dsl::facts::vtab::syntax::measured(source.as_ref()).into_iter().map(|(_, a, b, c, d)| [a, b, c, d]).collect();
            assert_eq!(rel.posted().expect("a relation with its postings"), measured);
        }
    }


    /// Statistics counted from a relation's postings are those counted from its live rows.
    #[test]
    fn statistics_counted_from_postings_are_those_of_the_rows() {
        use crate::code_rule_dsl::logic::plan::statkeep::RelStats;
        let node = |d: i64, i: i64| (d << 32) | i;
        let mut rel = Rel::new("t", b"iiii", &[0, 1, 2, 3]);
        // Each column's postings are read from an order leading with it.
        for c in 0..4 { rel.want(&[c]); }
        for i in 0..900 {
            // Documents interleaved; a first column that is sometimes a document key; a few-valued column; a value
            // column past the exact map's size that crosses documents; a reference to another document's node.
            let d = 1 + (i * 7) % 5;
            let first = if i % 11 == 0 { d } else { node(d, i) };
            rel.push(&[first, i % 4, (i * 37) % 300, if i % 3 == 0 { node(6 - d, i % 9) } else { node(d, i % 13) }]);
        }
        let old = InRel::moved(rel);
        let mut gone = Rel::new("g", b"iiii", &[0, 1, 2, 3]);
        for id in [3usize, 40, 41, 300] {
            let r = old.row(id).to_vec();
            gone.push(&r);
        }
        let rel = InRel::moved(Rel::based("t", b"iiii", &old, Some(&InRel::moved(gone))).expect("few dead"));
        let names: Vec<String> = (0..4).map(|c| format!("c{c}")).collect();
        let live = rel.live_rows().expect("flat");
        let mut want = RelStats::paired(names.clone());
        want.documents(&live, 4, 1);
        let got = RelStats::from_postings(names, rel.rows() as i64, &mut |c, visit| rel.each_posting(c, visit)).expect("postings");
        assert_eq!(got, want);
        assert_eq!(got.statistics(&|_| true), want.statistics(&|_| true));
    }

    /// A maintained relation's versions (decision 0364 stage 2): `Old` is its rows at the start, dead rows then
    /// skipped; `Minus` the rows live then and dead now; `Plus` the rows added since and live. Each is read in place:
    /// `Old` shares the relation's rows, `Minus` and `Plus` are views of its ids. A relation made from rows has none.
    #[test]
    fn a_maintained_relations_versions_are_read_where_its_rows_lie() {
        let rows_of = |r: &InRel| {
            let mut out: Vec<Vector<i64>> = (0..r.len()).filter(|&i| r.view.is_some() || !is_dead(&r.dead, i as u32)).map(|i| { let row = r.at(i); (0..r.k).map(|c| row.at(c)).collect() }).collect();
            out.sort();
            out
        };
        let rel_of = |rows: &[[i64; 2]]| {
            let mut r = Rel::new("g", b"ii", &[0, 1]);
            for row in rows {
                r.push(row);
            }
            InRel::moved(r)
        };
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        for i in 0..40 {
            rel.push(&[i, i % 3]);
        }
        // The kept relation has a dead row already (an earlier run's): it is no row of any version.
        let first = Arc::new(InRel::moved(rel));
        let kept = Arc::new(InRel::moved(Rel::based("t", b"ii", &first, Some(&rel_of(&[[7, 1]]))).expect("few dead")));
        assert!(first.version_view(Ver::Old).is_none() && first.version_ids(Ver::Minus).is_none(), "a relation made from rows has no version");
        let mut new = Rel::based("t", b"ii", &kept, Some(&rel_of(&[[2, 2], [5, 2], [30, 0]]))).expect("few dead");
        new.push(&[5, 2]);
        new.push(&[100, 1]);
        let new = Arc::new(InRel::moved(new));
        let old = new.version_view(Ver::Old).expect("a version");
        assert_eq!(rows_of(&old), rows_of(&kept), "old is the kept rows");
        assert!(old.rows.shares(&new.rows), "old shares the relation's rows");
        let minus = new.version_view(Ver::Minus).expect("a version");
        assert_eq!(rows_of(&minus), vec![vec![2, 2], vec![5, 2], vec![30, 0]]);
        let plus = new.version_view(Ver::Plus).expect("a version");
        assert_eq!(rows_of(&plus), vec![vec![5, 2], vec![100, 1]]);
        assert_eq!(new.version_ids(Ver::Plus), Some(rerail_blocks::vector![40, 41]));
        // The version is a bistate (decision 0678): [5, 2] killed and pushed again is gone and added, so its change
        // is not the least one.
        let version = new.version().expect("a version");
        rerail_blocks::bistate::check(&version);
        assert!(!rerail_blocks::bistate::is_least(&version));
        // The delta is the versions' rows.
        let (mut added, mut removed) = new.delta_since(&kept).expect("started as kept");
        let flat = |f: &mut Vector<i64>| { let mut r: Vec<Vector<i64>> = f.as_chunks::<2>().0.iter().map(|r| rerail_blocks::vector::Vector::from(&r[..])).collect(); r.sort(); r };
        assert_eq!(flat(&mut added), rows_of(&plus));
        assert_eq!(flat(&mut removed), rows_of(&minus));
    }

    /// The change operations run on two maintained relations' versions (decision 0678 step 6): each state is a
    /// table answered by the relation's own indexes, and each change keeps L1 against the cold operation on the
    /// states.
    #[test]
    fn a_maintained_relations_versions_join_in_their_change_form() {
        use rerail_blocks::bistate::Read;
        use rerail_blocks::change::{self, Sign};
        use rerail_blocks::table::{self, Access, Agg, Table};
        let c = |i: u16| ColumnIndex::new(i);
        let rel_of = |name: &str, rows: &[[i64; 2]]| {
            let mut r = Rel::new(name, b"ii", &[0, 1]);
            for row in rows {
                r.push(row);
            }
            InRel::moved(r)
        };
        let maintained = |name: &str, first: &[[i64; 2]], gone: &[[i64; 2]], add: &[[i64; 2]]| {
            let mut r = Rel::new(name, b"ii", &[0, 1]);
            for row in first {
                r.push(row);
            }
            let kept = Arc::new(InRel::moved(r));
            let mut new = Rel::based(name, b"ii", &kept, Some(&rel_of("g", gone))).expect("few dead");
            for row in add {
                new.push(row);
            }
            InRel::moved(new)
        };
        let first: Vec<[i64; 2]> = (0..40).map(|i| [i % 7, i]).collect();
        let a = maintained("a", &first, &[[1, 1], [3, 3], [3, 10], [5, 26]], &[[1, 100], [6, 101], [9, 102]]);
        // `b`'s other rows (keys 20 and up) match none of `a`'s and never change.
        let bs: Vec<[i64; 2]> = [[1, 0], [3, 0], [4, 0], [6, 0]].into_iter().chain((20..40).map(|k| [k, 0])).collect();
        let b = maintained("b", &bs, &[[3, 0], [4, 0]], &[[5, 0], [9, 0], [3, 1]]);
        let (va, vb) = (a.version().expect("a version"), b.version().expect("a version"));
        assert_eq!(va.after().access(&[c(0)]), Access::Indexed, "a state is probed by the relation's index");
        let on = [(c(0), c(0))];
        let pair = |ta: &InState, x: RowId, tb: &InState, y: RowId| vec![ta.get(x, c(0)), ta.get(x, c(1)), tb.get(y, c(0)), tb.get(y, c(1))];
        let cold_join = |ta: &InState, tb: &InState| {
            let mut out = Vec::new();
            table::join(ta, tb, &on, &mut |x, y| {
                out.push(pair(ta, x, tb, y));
                true
            });
            out
        };
        let mut ch = Vec::new();
        change::join(&va, &vb, &on, &mut |s, x, y| {
            let (ta, tb) = if s == Sign::Gone { (va.before().unwrap(), vb.before().unwrap()) } else { (va.after(), vb.after()) };
            ch.push((s, pair(ta, x, tb, y)));
        });
        assert!(ch.iter().any(|(s, _)| *s == Sign::Gone) && ch.iter().any(|(s, _)| *s == Sign::Added));
        change::check(Some(cold_join(va.before().unwrap(), vb.before().unwrap())), cold_join(va.after(), vb.after()), ch);
        for neg in [false, true] {
            let cold = |ta: &InState, tb: &InState| {
                let mut out = Vec::new();
                table::semi(ta, tb, &on, neg, &mut |x| {
                    out.push(vec![ta.get(x, c(0)), ta.get(x, c(1))]);
                    true
                });
                out
            };
            let mut ch = Vec::new();
            change::semi(&va, &vb, &on, neg, &mut |s, x| {
                let t = if s == Sign::Gone { va.before().unwrap() } else { va.after() };
                ch.push((s, vec![t.get(x, c(0)), t.get(x, c(1))]));
            });
            change::check(Some(cold(va.before().unwrap(), vb.before().unwrap())), cold(va.after(), vb.after()), ch);
        }
        for agg in [Agg::Count, Agg::Sum(c(1)), Agg::Max(c(1))] {
            let cold = |t: &InState| -> Vec<Vec<i64>> { (0..40).filter(|&k| table::count(t, &[c(0)], &[k]) > 0).map(|k| vec![k, table::fold(t, &[c(0)], &[k], agg).unwrap()]).collect() };
            let mut ch = Vec::new();
            change::group(&va, &[c(0)], agg, &mut |s, k, v| ch.push((s, vec![k[0], v])));
            change::check(Some(cold(va.before().unwrap())), cold(va.after()), ch);
        }
    }

    /// Decision 0678 step 7: a maintained relation's sketches follow its change in the change's size. Its rows gone,
    /// its rows added and those of them killed again leave each column's sketch as one made from its live rows alone.
    #[test]
    fn a_maintained_relations_sketches_are_its_live_rows() {
        let mut r = Rel::new("s", b"ii", &[0, 1]);
        for i in 0..400 {
            r.push(&[i % 50, i]);
        }
        let kept = Arc::new(InRel::moved(r));
        let mut gone = Rel::new("g", b"ii", &[0, 1]);
        for i in (0..400).filter(|i| i % 9 == 0) {
            gone.push(&[i % 50, i]);
        }
        let mut new = Rel::based("s", b"ii", &kept, Some(&InRel::moved(gone))).expect("few dead");
        for i in 400..430 {
            new.push(&[i % 7, i]);
        }
        new.index_rest();
        // Two of the rows it added, and one it kept, killed after they were counted.
        for id in [401u32, 420, 5] {
            assert!(new.kill_row(id));
        }
        let new = InRel::moved(new);
        let mut fresh = Rel::new("f", b"ii", &[0, 1]);
        for id in (0..new.len()).filter(|&id| !is_dead(&new.dead, id as u32)) {
            fresh.push(&[new.value(id, 0), new.value(id, 1)]);
        }
        let fresh = InRel::moved(fresh);
        assert_eq!(new.len() - new.ndead, fresh.len());
        for c in 0..2 {
            let (a, b) = (&new.sketches[c], &fresh.sketches[c]);
            assert_eq!((a.ndv(), a.sq()), (b.ndv(), b.sq()), "column {c}: distinct values and squares are the live rows'");
        }
    }

    /// A relation the maintain mode starts from a kept one read in place (decision 0456 step 6, a view of its
    /// entry: `n` 0, its rows its source's) has its version: its rows then are the view's (ep2's edit runs had none,
    /// "no version after its maintain mode").
    #[test]
    fn a_relation_started_from_a_view_has_its_version() {
        let src = crate::code_rule_dsl::logic::native::component::columns_source(vec!["a".into(), "b".into()], vec![Some(rerail_blocks::vector![1, 2, 3]), Some(rerail_blocks::vector![10, 20, 30])], rerail_blocks::order::Order::on(0, &[]));
        let old = InRel::over_source(src, b"ii".to_vec());
        let mut new = Rel::compacted("t", b"ii", &old, None);
        new.push(&[4, 40]);
        let new = Arc::new(InRel::moved(new));
        assert_eq!(new.start().map(|(n, dead)| (n, dead.len())), Some((3, 0)), "its start: the view's rows");
        assert_eq!(new.version_delta(), Some((rerail_blocks::vector![4, 40], rerail_blocks::vector::Vector::new())));
        assert_eq!(new.delta_since(&old), Some((rerail_blocks::vector![4, 40], rerail_blocks::vector::Vector::new())));
        let mark = old.mark();
        let change = new.delta_ids_since_mark(&mark).expect("started from the view");
        assert_eq!(change.counts(), (0, 1), "since its mark: one row added, none gone");
        let mut added = Vec::new();
        change.each(1, &mut |r| added.extend_from_slice(r)); // copy: not block data (the test's expected rows)
        assert_eq!(added, vec![4, 40]);
    }

    /// A relation derived again past θ is made a version of its kept rows (0364 R2, `InRel::rebased`): the rows it no
    /// longer derives marked dead, those it newly derives added, so its change is its marks, read in place, for its
    /// readers and for the frames alike. A kept relation with too many rows dead is compacted first, and its change
    /// is still marks against its live rows.
    #[test]
    fn a_relation_derived_again_is_a_version_of_its_kept_rows() {
        let rows_at = |rel: &InRel, ids: Vector<u32>| -> Vec<Vector<i64>> {
            let mut out: Vec<Vector<i64>> = ids.into_iter().map(|id| { let r = rel.at(id as usize); (0..2).map(|c| r.at(c)).collect() }).collect();
            out.sort();
            out
        };
        let derived = |rows: &mut dyn Iterator<Item = [i64; 2]>| {
            let mut rel = Rel::new("t", b"ii", &[0, 1]);
            for r in rows {
                rel.push(&r);
            }
            InRel::moved(rel)
        };
        // In place (no row dead), and compacted first (half its rows dead: past `based`'s eighth).
        for dead in [0usize, 20] {
            let mut kept = Rel::new("t", b"ii", &[0, 1]);
            for i in 0..40 {
                kept.push(&[i, i % 3]);
            }
            for id in 0..dead {
                if kill(&mut kept.dead, id as u32) {
                    kept.ndead += 1;
                }
            }
            let old = Arc::new(InRel::moved(kept));
            // Now: the live rows less 25 and 30, with 100 and 101 new.
            let now = derived(&mut (dead as i64..40).filter(|&i| i != 25 && i != 30).map(|i| [i, i % 3]).chain([[100, 1], [101, 2]]));
            let new = InRel::rebased("t", &old, &now).expect("made a version of its kept rows");
            assert_eq!(rows_at(&new, new.version_ids(Ver::Minus).expect("a version")), vec![vec![25, 1], vec![30, 0]], "dead {dead}: its rows gone");
            assert_eq!(rows_at(&new, new.version_ids(Ver::Plus).expect("a version")), vec![vec![100, 1], vec![101, 2]], "dead {dead}: its rows added");
            assert_eq!(new.delta_ids_since(&old).expect("started from old").counts(), (2, 2), "dead {dead}: the frames read the same change");
            rerail_blocks::bistate::check(&new.version().expect("a version"));
            assert_eq!(new.rows(), now.rows());
        }
    }

    /// A maintained relation's delta from the relation it started as: the rows it marked dead, and those it added
    /// (a row deleted and derived again in both); none from a relation it did not start as.
    #[test]
    fn a_maintained_relation_gives_its_delta_from_the_one_it_started_as() {
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        for i in 0..40 {
            rel.push(&[i, i % 3]);
        }
        let old = Arc::new(InRel::moved(rel));
        let mut gone = Rel::new("g", b"ii", &[0, 1]);
        for i in [2, 5, 30] {
            gone.push(&[i, i % 3]);
        }
        let gone = InRel::moved(gone);
        let mut new = Rel::based("t", b"ii", &old, Some(&gone)).expect("few rows dead");
        new.push(&[5, 2]);
        new.push(&[100, 1]);
        let new = InRel::moved(new);
        let (mut added, mut removed) = new.delta_since(&old).expect("started as old");
        let rows = |flat: &mut Vector<i64>| {
            let mut r: Vec<Vector<i64>> = flat.as_chunks::<2>().0.iter().map(|r| rerail_blocks::vector::Vector::from(&r[..])).collect();
            r.sort();
            r
        };
        assert_eq!(rows(&mut added), vec![vec![5, 2], vec![100, 1]]);
        assert_eq!(rows(&mut removed), vec![vec![2, 2], vec![5, 2], vec![30, 0]]);
        assert_eq!(new.live_rows().expect("flat").len(), (40 - 3 + 2) * 2);
        assert!(new.delta_since(&gone).is_none() && old.delta_since(&old) == Some((rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new())));
        // Too many dead to keep in place: made from the survivors, the same delta.
        let mut most = Rel::new("g", b"ii", &[0, 1]);
        for i in 0..20 {
            most.push(&[i, i % 3]);
        }
        let most = Arc::new(InRel::moved(most));
        assert!(Rel::based("t", b"ii", &old, Some(&most)).is_none());
        let mut new = Rel::compacted("t", b"ii", &old, Some(&most));
        new.push(&[3, 0]);
        new.push(&[100, 1]);
        let new = InRel::moved(new);
        let (mut added, mut removed) = new.delta_since(&old).expect("started as old");
        assert_eq!(rows(&mut added), vec![vec![3, 0], vec![100, 1]]);
        assert_eq!(rows(&mut removed), (0..20).map(|i| vec![i, i % 3]).collect::<Vec<_>>());
    }

    /// Every row a component pushes has its level (decision 0090), which a kept relation counts as 4 bytes a row and
    /// keeps through `based` and compaction.
    #[test]
    fn a_kept_relation_keeps_and_counts_its_levels() {
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        for i in 0..40 {
            rel.push(&[i, i % 3]);
        }
        let old = Arc::new(InRel::moved(rel));
        assert!(old.has_levels());
        assert_eq!(old.bytes(), 40 * 2 * 8 + 40 * 4);
        let mut most = Rel::new("g", b"ii", &[0, 1]);
        for i in 0..20 {
            most.push(&[i, i % 3]);
        }
        let most = InRel::moved(most);
        let new = InRel::moved(Rel::compacted("t", b"ii", &old, Some(&most)));
        assert!(new.has_levels());
        let kept: Vector<u32> = (20..40).map(|i| old.level[i]).collect();
        assert_eq!(new.level[..], kept[..]);
        let same = InRel::moved(Rel::based("t", b"ii", &old, None).expect("nothing gone"));
        assert_eq!(*same.level, *old.level);
    }

    /// Rows held (`held`) measure what `syntax::measured` gives, a column held nowhere as a key; and they keep it.
    #[test]
    fn held_columns_measure_from_their_indexes() {
        let node = |d: i64, i: i64| (d << 32) | i;
        let (mut a, mut b, mut c) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
        for i in 0..60 {
            // Documents out of row order, values shared within and across them.
            let d = [2, 1, 3][i as usize % 3];
            a.push(node(d, i));
            b.push(i % 7);
            c.push(if i % 2 == 0 { node(1, i % 5) } else { 3 });
        }
        let names: Vec<String> = ["a", "b", "c", "x"].iter().map(|s| (*s).to_owned()).collect();
        let held = columns_source(names.clone(), vec![Some(a.clone()), Some(b.clone()), Some(c.clone()), None], rerail_blocks::order::Order::on(0, &[]));
        let plain = columns_source(Vec::from(&names[..3][..]), vec![Some(a), Some(b), Some(c)], rerail_blocks::order::Order::on(0, &[]));
        let mut want = crate::code_rule_dsl::facts::vtab::syntax::measured(&Unknown(plain));
        want.push(("x".to_owned(), 60, 60, 60, 60));
        assert_eq!(held.statistics().expect("held rows keep statistics"), want);
    }

    #[test]
    fn omitted_columns_obey_zero_semantics_in_indexed_probes() {
        for values in [rerail_blocks::vector![3], rerail_blocks::vector![3, 1, 3], rerail_blocks::vector![]] {
            let source = columns_source(vec!["key".into(), "omitted".into()], vec![Some(values), None], rerail_blocks::order::Order::on(0, &[]));
            for equal in [vec![], vec![(1, 0)], vec![(1, 7)], vec![(0, 3), (1, 0)], vec![(0, 3), (1, 7)]] {
                let want: Vector<usize> = source.filter_eq(&equal).into_iter().map(|r| r as usize).collect();
                assert_eq!(source.lookup_all(&equal), Some(want), "{equal:?}");
            }
            assert_eq!(source.lookup(1, &[0]), Some((0..source.len()).collect()));
            assert_eq!(source.lookup(1, &[7]), Some(rerail_blocks::vector::Vector::new()));
            assert!(!source.sorts_rows(1));
            assert_eq!(source.sorted_rows(1, 0), None);
        }
    }

    /// A stored table's column in row order is its own index (from django-bugs' 63c36e0c0): a probe of it is a range
    /// of row ids (`sorted_range`), the rows a sorted index gives, and its distinct values are counted along it; no
    /// index is built for it.
    #[test]
    fn a_column_in_row_order_is_probed_as_a_range() {
        use crate::code_rule_dsl::facts::vtab::Source;
        let n = 12_299;
        let mut rows: Vector<[i64; 2]> = (0..n as i64).map(|i| [(7 + i / 500) << 32 | (i % 50), (i * 7919) % 97]).collect();
        rows.sort_unstable();
        let cols: Vec<Vector<i64>> = (0..2).map(|c| rows.iter().map(|r| r[c]).collect()).collect();
        let stored = || {
            let t = Stored::new(vec!["n".into(), "a".into()], cols.iter().map(|c| { let l = std::sync::OnceLock::new(); let _ = l.set(c.clone()); l }).collect());
            let _ = t.n.set(cols[0].len());
            t
        };
        let (fresh, plain) = (stored(), stored());
        let _ = plain.sorted(0);
        for v in [cols[0][0], cols[0][2000], cols[0][cols[0].len() / 2], -5] {
            let range: Vector<u32> = fresh.sorted_range(0, v).expect("in order").collect();
            assert_eq!(range, plain.rows_of(0, v), "range of {v}");
            assert_eq!(fresh.lookup(0, &[v]), plain.lookup(0, &[v]));
        }
        assert_eq!(fresh.distinct(0), plain.sorted(0).keys.len());
        assert!(fresh.sorted_range(1, 40).is_none(), "a column out of order has no range");
        assert!(fresh.index[0].get().is_none(), "no index of the column in order");
    }

    /// A derived input's key is measured once (`Csr::at_most_one`): one live row a key, or more.
    #[test]
    fn a_derived_inputs_key_of_one_row_is_measured() {
        let made = |rows: &[[i64; 3]]| {
            let mut r = Rel::new("r", b"iii", &[0, 1, 2]);
            for row in rows { r.push(row); } // copy: not block data (a test's input rows)
            Arc::new(InRel::moved(r))
        };
        let unique = made(&[[1, 10, 100], [2, 20, 200], [3, 30, 300]]);
        let twice = made(&[[1, 10, 100], [1, 11, 101], [3, 30, 300]]);
        assert!(unique.index(&[0]).at_most_one(&unique));
        assert!(!twice.index(&[0]).at_most_one(&twice), "1 has two rows");
        assert!(twice.index(&[0, 1]).at_most_one(&twice), "(1, 10) and (1, 11) one each");
        assert!(twice.index(&[2]).at_most_one(&twice));
    }

    /// A source with no statistics of its own, so `measured` measures it.
    struct Unknown(Arc<dyn crate::code_rule_dsl::facts::vtab::Source>);
    impl crate::code_rule_dsl::facts::vtab::Source for Unknown {
        fn laid(&self) -> rerail_blocks::order::Laid { self.0.laid() }
        fn columns(&self) -> Vec<String> { self.0.columns() }
        fn len(&self) -> usize { self.0.len() }
        fn estimated_matches(&self, c: usize, batch: bool) -> usize { self.0.estimated_matches(c, batch) }
        fn indexed(&self, _: usize) -> bool { false }
        fn lookup(&self, _: usize, _: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> { None }
        fn value(&self, row: usize, c: usize) -> i64 { self.0.value(row, c) }
    }

    impl InRel {
        fn clone_rows(&self) -> InRel {
            InRel { vers: Default::default(), viewed: false, keyed: self.keyed.clone(), k: self.k, n: self.n, rows: self.rows.clone(), view: None, base: false, types: self.types.clone(), stored: self.stored, idx: Mutex::new(HashMap::default()), chains: self.chains.clone(), sorted: self.sorted.clone(),
                    sketches: self.sketches.clone(), serves: self.serves.clone(), dead: self.dead.clone(), ndead: self.ndead, summaries: Default::default(), measured: Default::default(), ranges: Default::default(), counted: Default::default(), tables: Default::default(), bitmaps: Default::default(), ahead: Default::default(), name: Default::default(), from: None, uid: Default::default(), level: self.level.clone(), stats: self.stats.clone() }
        }
    }
}

#[cfg(test)]
pub mod probe_tests {
    use super::*;
    use crate::code_rule_dsl::logic::strings::functions::Kind;

    /// A slot a later step tests its result against (`bind: false`) is read by that step: a split's part so tested
    /// is no unread part (held as 0, the test would fail on every row), nor only a probe's key. `types.rerail`'s `hexpr`,
    /// planned from `res($t, $d)`: `$t = @cat($d0, $r)` split `"pkg.m.B"`, then `$r = @substr($h, …)` tested the
    /// part, and the dotted annotation resolved to nothing.
    #[test]
    fn a_tested_result_reads_its_slot() {
        use steps::Step as Made;
        // The steps' plan, read as every reader reads it (`steps::Plan`'s view).
        let plan = |steps: Vec<Made>| steps::Plan { steps, out: Vec::new(), nslots: 4, multi: Vec::new(), probes: Vec::new(), fused: Vec::new(), spans: Vec::new(), spec: 0, from: Vector::new(), plan_steps: 0, ranges: Vec::new(), lookups: Vec::new(), one: Vec::new() }.encode();
        // Slots: 0 the whole, 1 and 2 its parts, 3 the text the function reads.
        let split = || Made::Split { whole: Key::Slot(0), a: Some(1), b: Some(2), ka: Key::Slot(1), kb: Key::Slot(2), last: false };
        let tested = |out| Made::Func { name: "substr", kinds: &[Kind::Text, Kind::Number, Kind::Number], args: vec![Key::Slot(3), Key::Const(0), Key::Const(1)], out, bind: false, texts: None, kept: None };
        let made = Made::Func { name: "substr", kinds: &[Kind::Text, Kind::Number, Kind::Number], args: vec![Key::Slot(3), Key::Const(0), Key::Const(1)], out: 2, bind: true, texts: None, kept: None };
        let fns = plan(vec![tested(2), made]);
        assert!(fns.steps[0].mentions(2) && !fns.steps[1].mentions(2));
        let cat = |bind| Made::Cat { out: 2, a: Key::Slot(3), b: Key::Slot(3), bind };
        let cats = plan(vec![cat(false), cat(true)]);
        assert!(cats.steps[0].mentions(2) && !cats.steps[1].mentions(2));
        let s = plan(vec![split(), tested(2)]);
        let p = probes(&s.steps, &[]);
        assert_eq!(p[0] & (UNREAD_B | PROBE_B), 0, "the part a function tests is held as its text's atom");
        assert_eq!(p[0] & UNREAD_A, UNREAD_A, "the part nothing reads is unread");
        let s = plan(vec![split(), cat(false)]);
        let p = probes(&s.steps, &[]);
        assert_eq!(p[0] & (UNREAD_B | PROBE_B), 0, "the part a `@cat` tests");
    }

    /// t50 step 7: `split_dot(p, m, _)`'s split, whose second part only its no-"." test reads, splits at the last "."
    /// alone, its test unused and its part unread (no atom made for it). A part the head holds, or another step reads,
    /// or a test of another text, leaves the split at every ".".
    #[test]
    fn a_split_whose_second_part_holds_no_dot_is_the_last_split() {
        use steps::Step as Made;
        const DOT: i64 = 7;
        let plan = |steps: Vec<Made>, out: Vec<Term>| {
            let mut plan = steps::Plan { steps, out, nslots: 4, multi: Vec::new(), probes: Vec::new(), fused: Vec::new(), spans: Vec::new(), spec: 0, from: Vector::new(), plan_steps: 0, ranges: Vec::new(), lookups: Vec::new(), one: Vec::new() };
            let s = plan.encode();
            plan.edit(last_splits(&s.steps, |c| c == DOT));
            plan.encode()
        };
        let split = || Made::Split { whole: Key::Slot(0), a: Some(1), b: Some(2), ka: Key::Slot(1), kb: Key::Slot(2), last: false };
        let test = |p: i64| Made::Test { op: "contains", s: Key::Slot(2), p: Key::Const(p), matcher: None, test: None, want: false };
        let last = |steps: &[Step]| matches!(steps[0], Step::Split { last: true, .. });
        let s = plan(vec![split(), test(DOT)], vec![Term::Slot(0), Term::Slot(1)]);
        assert!(last(&s.steps) && matches!(s.steps[1], Step::Unused { .. }));
        assert_eq!(probes(&s.steps, &s.out)[0] & UNREAD_B, UNREAD_B, "the second part is unread");
        // Held by the head: the same split, the part made.
        let s = plan(vec![split(), test(DOT)], vec![Term::Slot(2)]);
        assert!(last(&s.steps) && matches!(s.steps[1], Step::Unused { .. }));
        assert_eq!(probes(&s.steps, &s.out)[0] & UNREAD_B, 0, "the head reads the second part");
        // Read again by another step, the test after it: the same split.
        let s = plan(vec![split(), Made::Eq { a: Key::Slot(2), b: Key::Slot(1) }, test(DOT)], Vec::new());
        assert!(last(&s.steps) && matches!(s.steps[2], Step::Unused { .. }));
        assert_eq!(probes(&s.steps, &s.out)[0] & UNREAD_B, 0, "the equality reads the second part");
        // A test of another text.
        let s = plan(vec![split(), test(8)], Vec::new());
        assert!(!last(&s.steps));
    }

    /// A concatenation's inverses reached with their parts bound (`$q = $b ++ "." ++ $f`, then `$b = @str_between($q,
    /// "", "." ++ $f)` and `$f = @str_between($q, $b ++ ".", "")`) hold by construction: unused, and the
    /// concatenations only they read unread. An inverse of another part is kept.
    #[test]
    fn a_concatenations_inverse_of_bound_parts_is_unused() {
        use steps::Step as Made;
        const DOT: i64 = 7;
        const EMPTY: i64 = 0;
        let concat = |a: Key, b: Key, out: usize| Made::Func { name: "str_concat", kinds: &[], args: vec![a, b], out, bind: true, texts: None, kept: None };
        let between = |v: usize, a: Key, b: Key, out: usize| Made::Func { name: "str_between", kinds: &[], args: vec![Key::Slot(v), a, b], out, bind: false, texts: None, kept: None };
        let plan = |steps: Vec<Made>| {
            let mut plan = steps::Plan { steps, out: vec![Term::Slot(3)], nslots: 6, multi: Vec::new(), probes: Vec::new(), fused: Vec::new(), spans: Vec::new(), spec: 0, from: Vector::new(), plan_steps: 0, ranges: Vec::new(), lookups: Vec::new(), one: Vec::new() };
            let s = plan.encode();
            plan.edit(implied_inverses(&s.steps, |c| c == EMPTY));
            let s = plan.encode();
            plan.edit(liveness::sums(&s.steps, &s.out));
            plan.encode()
        };
        let (b, f, dot, empty) = (Key::Slot(0), Key::Slot(1), Key::Const(DOT), Key::Const(EMPTY));
        let s = plan(vec![concat(b, dot, 2), concat(Key::Slot(2), f, 3), concat(dot, f, 4), between(3, empty, Key::Slot(4), 0), concat(b, dot, 5), between(3, Key::Slot(5), empty, 1)]);
        let unused: Vec<bool> = s.steps.iter().map(|st| matches!(st, Step::Unused { .. })).collect();
        assert_eq!(unused, [false, false, true, true, true, true], "the inverses and their parts unused, the text made");
        // The inverse of another part than the one it binds: kept, and its parts read.
        let s = plan(vec![concat(b, dot, 2), concat(Key::Slot(2), f, 3), concat(b, dot, 5), between(3, Key::Slot(5), empty, 0)]);
        assert!(s.steps.iter().all(|st| !matches!(st, Step::Unused { .. })), "a test that need not hold kept");
    }

    /// `rf_method`'s `$q = @concat(@concat($b, "."), $f)` with its inverses (`concat_inverses`) after it: `$b` and `$f`
    /// tested back out of the `$q` made from them hold by construction, unused, and the concatenations only they read
    /// are elided (`liveness`); `$q`'s, which the head reads, stays. An inverse of a `$q` the plan did not make, or one
    /// whose parts are not `$q`'s, is a test still.
    #[test]
    fn a_concatenations_inverse_after_it_is_unused() {
        use steps::Step as Made;
        const DOT: i64 = 7;
        const EMPTY: i64 = 0;
        let plan = |steps: Vec<Made>| {
            let mut plan = steps::Plan { steps, out: vec![Term::Slot(0), Term::Slot(1), Term::Slot(3)], nslots: 6, multi: Vec::new(), probes: Vec::new(), fused: Vec::new(), spans: Vec::new(), spec: 0, from: Vector::new(), plan_steps: 0, ranges: Vec::new(), lookups: Vec::new(), one: Vec::new() };
            let s = plan.encode();
            plan.edit(implied_inverses(&s.steps, |c| c == EMPTY));
            let s = plan.encode();
            plan.edit(liveness::sums(&s.steps, &s.out));
            plan.encode()
        };
        let cat = |a, b, out| Made::Func { name: "str_concat", kinds: &[Kind::Text, Kind::Text], args: vec![a, b], out, bind: true, texts: None, kept: None };
        let between = |v, before, after, out| Made::Func { name: "str_between", kinds: &[Kind::Text, Kind::Text, Kind::Text], args: vec![Key::Slot(v), before, after], out, bind: false, texts: None, kept: None };
        let unused = |s: &Section<steps::Plan>| s.steps.iter().map(|st| matches!(st, Step::Unused { .. })).collect::<Vec<_>>();
        let made = || vec![cat(Key::Slot(0), Key::Const(DOT), 2), cat(Key::Slot(2), Key::Slot(1), 3)];
        let inverses = |after_b: i64| {
            let mut steps = made();
            steps.extend([cat(Key::Const(after_b), Key::Slot(1), 4), between(3, Key::Const(EMPTY), Key::Slot(4), 0), cat(Key::Slot(0), Key::Const(DOT), 5), between(3, Key::Slot(5), Key::Const(EMPTY), 1)]);
            steps
        };
        assert_eq!(unused(&plan(inverses(DOT))), [false, false, true, true, true, true]);
        // `$b`'s inverse strips `"," + $f`, not `"." + $f`: not `$q`'s parts, a test (its `@concat` read by it).
        assert_eq!(unused(&plan(inverses(8))), [false, false, false, false, true, true]);
        // `$q` not made by the plan (an atom's, here the head's slot 3 taken as given): both tests stay.
        let mut given = inverses(DOT);
        given.drain(..2);
        assert_eq!(unused(&plan(given)), [false, false, false, false]);
    }
}

#[cfg(test)]
pub mod scope_tests {
    use super::*;

    /// What a connection left by its address (its path, its symbols, the inputs loaded from its database) is dropped
    /// when it closes, whoever loaded the evaluator: a closed connection's address goes to the next one opened. Only
    /// the engine's set-up installed the drop (`install_languages`), so in this crate's own tests a second test's
    /// connection at the first's address read the first's path, and with it the first's `events` (4 rows for 3,000:
    /// `repeated_native_consumers_fold_each_demanded_bag_once` after `native_join_shares_summaries_…`).
    #[test]
    fn a_closed_connection_leaves_nothing_by_its_address() {
        let path = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&path).unwrap());
        let conn = Connection::open(&path).unwrap();
        assert!(conn_path(&conn).ends_with(path.file_name().unwrap().to_str().unwrap()));
        symbols(&conn).unwrap();
        let kept = std::sync::Arc::downgrade(&on(&conn));
        assert!(kept.upgrade().is_some_and(|o| o.path.lock().is_some() && o.syms.lock().is_some()));
        drop(conn);
        assert!(kept.upgrade().is_none(), "the closed connection's path and symbols are dropped with it");
        // A connection opened after it, at its address or not, starts with none of it.
        let next = Connection::open(&path).unwrap();
        assert!(on(&next).path.lock().is_none() && on(&next).syms.lock().is_none());
    }

    /// A loader's cursor (`Interner::for_loading`, at every component's open) takes no lock: while a writer
    /// (`sym_atom`, `sym_cat`) holds the symbols, one is made at once, over the same arena, and interns into it.
    /// It read the arena under the lock, and waited there (Q203 item 3: 2,004 samples of 2,204 parked).
    #[test]
    fn a_loaders_cursor_is_made_while_the_symbols_are_written() {
        let path = crate::code_rule_dsl::fixtures::temp();
        drop(crate::content_store::ContentStore::open(&path).unwrap());
        let conn = Connection::open(&path).unwrap();
        let shared = symbols(&conn).unwrap();
        let writing = shared.write().unwrap();
        let mut cursor = Interner::for_loading(&shared);
        assert!(Arc::ptr_eq(cursor.atoms(), writing.atoms()));
        let id = cursor.id("a loader's text");
        assert_eq!(writing.get("a loader's text"), Some(id));
        writing.check().unwrap();
    }
}

#[cfg(test)]
pub mod sorted_tests {
    use super::Sorted;

    /// What the sort gives: (value, row) pairs in order.
    fn by_sort(col: &[i64]) -> (rerail_blocks::vector::Vector<u32>, rerail_blocks::vector::Vector<i64>, rerail_blocks::vector::Vector<u32>) {
        let mut pairs: Vec<(i64, u32)> = col.iter().enumerate().map(|(r, &v)| (v, r as u32)).collect();
        pairs.sort_unstable();
        let (mut keys, mut starts) = (rerail_blocks::vector::Vector::new(), rerail_blocks::vector::Vector::new());
        for (i, &(v, _)) in pairs.iter().enumerate() {
            if keys.last() != Some(&v) {
                keys.push(v);
                starts.push(i as u32);
            }
        }
        starts.push(pairs.len() as u32);
        (pairs.into_iter().map(|(_, r)| r).collect(), keys, starts)
    }

    #[test]
    fn a_column_in_order_is_indexed_as_the_sort_would() {
        for col in [vec![], vec![5], vec![1, 1, 2, 3, 3, 3, 9], vec![-4, 0, 0, 7], vec![3, 1, 2, 2, 0]] {
            let s = Sorted::of(&col);
            assert_eq!((s.ids, s.keys, s.starts), by_sort(&col), "{col:?}");
        }
    }
}

/// The run's counts of this module's work (decision 0442: a run's own, `run::local`).
#[derive(Default)]
pub struct SetfixCounts {
    /// Walks in one piece that deferred their new texts and interned them in one batch (`whole`), and those texts: for
    /// the profile.
    pub deferred_walks: [std::sync::atomic::AtomicU64; 2],
    /// Cuts made, cut waves gone on reading only the rows left or all (`restricted`), and trials run (decision 0207),
    /// in this process.
    pub cuts: [std::sync::atomic::AtomicU64; 4],
    /// Derived inputs' orders opened (an index asked for at a join's compile) and made (first probed), decision 0186.
    pub orders_opened: OrderCount,
    pub orders_made: OrderCount,
    /// Rows put in an order, at every site (`runs::note_ordered`): sorted, or merged from runs into one.
    pub rows_ordered: std::sync::atomic::AtomicU64,
    /// Rows a cut left that a walk going on from it read in their order, unsorted (`scan_order`, decision 0294).
    pub left_in_order: std::sync::atomic::AtomicU64,
    /// How a derived input's probes of a column set were answered (`InRel::index`), by path: no key, a block index
    /// found, a kept order, a keyed column, a sorted view, a source's own block index, a source's lookup, a composite
    /// source, a selective lead column, a selective chain, a block index built, a lazily sorted order of its own, a
    /// source's block index (filtered view), a view's index in a home of its own (0478 step 5e), an empty view.
    /// ... and (15) the order its rows are recorded to lie in, read in place (`InRel::lies_on`); (16) value bitmaps the
    /// order planner chose (`serving::planned`).
    pub index_paths: [std::sync::atomic::AtomicU64; 17],
    /// The thread CPU, in ns, `index_paths`' each path took to answer (its build, where it builds).
    pub index_path_ns: [std::sync::atomic::AtomicU64; 17],
    /// Frozen relations' dead rows handed to their block relation (`in_block_dead`), and those not (they lay in
    /// another block, or it had some).
    pub dead_kept: [std::sync::atomic::AtomicU64; 2],
    /// Frozen relations whose known-sorted ranges are read in their block, and those whose are not (a key past the
    /// block's `MAX_KEY`, or no room).
    pub sorted_kept: [std::sync::atomic::AtomicU64; 2],
    /// A frozen relation's orders (`in_block_orders`): put in its block's directory; read in another relation's
    /// directory (a maintained relation's, `Rel::based`); kept as they were, their arrays in another block or the
    /// directory full.
    pub orders_kept: [std::sync::atomic::AtomicU64; 3],
    /// One-column keys of derived inputs whose tests read a node-keyed index (decision 0694 step 1), and those that
    /// have none (a view, dead rows, rows in several parts): counted at a key's first test.
    pub node_bits: [std::sync::atomic::AtomicU64; 2],
    /// Nodes a fused row program tested by a view (t57 E6, `rowcode::Test::view`): a chunk's at once.
    pub view_tests: std::sync::atomic::AtomicU64,
    /// Rows of chunks whose row program read a lookup's values with the chunk's others (`setfix::lookups`,
    /// `rowcode::ViewTest::looks`).
    pub view_looks: std::sync::atomic::AtomicU64,
    /// Rows of chunks whose row program computed calls (`rowcode::Word::Call`).
    pub chunk_calls: std::sync::atomic::AtomicU64,
    /// A fused chunk's rows that looked up a view's one row by keys that name it together (`Source::names_one_row`,
    /// `cands::look`).
    pub keyed_looks: std::sync::atomic::AtomicU64,
    /// A fused chunk's tests of derived inputs asked of it at once (`cands::ask_chunk`): by a node-keyed bit, by value,
    /// by the whole key's hash (`cands::ask_derived_chunk`).
    pub chunk_asks: [std::sync::atomic::AtomicU64; 3],
    /// Join-class runs that read a node's text whole by their `NodeText` part (`class_site`, decision 0724).
    pub class_node_texts: std::sync::atomic::AtomicU64,
    /// Join-class runs that computed a function by their `Func` part (`class_site`, decision 0724).
    pub class_funcs: std::sync::atomic::AtomicU64,
    /// Join-class reads and probes in place (`class_site`, decision 0724), by `CLASS_*`: views read in their source's
    /// block, through their tapes' directory, through their source's values; views' indexes grown; chunks of keys
    /// searched in sorted runs as one merge; chunks of keys read from a block index's buckets; chunks of whole keys
    /// tested by a derived input's sorted hash.
    pub class_in_place: [std::sync::atomic::AtomicU64; 7],
    /// The thread CPU, in ns, of rule joins run by the walk (0) and by their class (1): a join's own measure.
    pub join_ns: [std::sync::atomic::AtomicU64; 2],
}

/// `SetfixCounts::class_in_place`'s places.
pub const CLASS_BLOCK: usize = 0;
pub const CLASS_TAPE: usize = 1;
pub const CLASS_VALUE: usize = 2;
pub const CLASS_GROWN: usize = 3;
pub const CLASS_MERGED: usize = 4;
pub const CLASS_BUCKETS: usize = 5;
pub const CLASS_HASHED: usize = 6;

/// The run's `SetfixCounts`.
#[inline]
pub fn run_counts() -> std::sync::Arc<SetfixCounts> {
    crate::code_rule_dsl::logic::run::local::<SetfixCounts>()
}

/// A `min` lattice relation for another crate's tests (the device's, decision 0384 step 5): folded on the CPU, or
/// given rows another writer folded with their key map, and read back as each live row's key, value and changes.
#[cfg(any(test, feature = "test-hooks"))]
pub struct TestLattice(Rel);
#[cfg(any(test, feature = "test-hooks"))]
impl TestLattice {
    /// A relation of two columns, `min` by its first.
    pub fn min() -> TestLattice {
        let mut rel = Rel::new("t", b"ii", &[0, 1]);
        rel.set_lattice("min", 1, Arc::new(super::Min), None).expect("a lattice");
        TestLattice(rel)
    }
    /// Its fold's code, top and widen count, as the device folds by it.
    pub fn device_lattice(&self) -> (u32, i64, Option<u32>) {
        self.0.device_lattice().expect("a lattice").expect("one the device folds")
    }
    /// `rows` (row-major) folded on the CPU.
    pub fn fold(&mut self, rows: &[i64]) -> bool {
        self.0.fold(rows)
    }
    /// The rows `part` another writer folded through `map`, taken as they lie (`Fresh::place_folded`).
    pub fn take_folded(&mut self, part: crate::code_rule_dsl::facts::rows::Part, map: keys::KeyMap) -> bool {
        let mut fresh = Fresh::default();
        fresh.place_folded(Placed::Part(part), None, map);
        self.0.push_fresh(fresh, false)
    }
    /// Its rows, dead ones too.
    pub fn len(&self) -> usize {
        self.0.n
    }
    /// Each live row's key, value and its key's changes, sorted; each checked to be its key's slot's row.
    pub fn live(&self) -> Vec<(i64, i64, u32)> {
        let (rel, lat) = (&self.0, self.0.lat.as_ref().expect("a lattice"));
        let mut out: Vec<(i64, i64, u32)> = (0..rel.n as u32).filter(|&i| !is_dead(&rel.dead, i)).map(|i| {
            let key = rel.data.value(i, 2, 0);
            let s = lat.map.find(&rel.data, 2, &[key]).expect("each live row's key in the map");
            assert_eq!(lat.map.row(s), i, "the key's slot holds its live row");
            (key, rel.data.value(i, 2, 1), lat.map.changes(s))
        }).collect();
        out.sort_unstable();
        out
    }
}

#[cfg(test)]
pub mod fresh_tests {
    use super::*;

    /// A head's dedup (decision 0747) keeps a wave's rows those of one table: `Proven` (rows each made once, no table
    /// of the wave's rows) and `One` (every row the same: its first alone) hold what `Whole` holds, the relation's
    /// rows dropped. `Proven` trusts its fact (`makes_distinct_rows`), as the device's dedup does: rows each found new
    /// are settled without a check for repeats.
    #[test]
    fn a_heads_dedup_keeps_the_rows_of_one_table() {
        use rerail_join_classes::dedup::DedupMethod;
        let held: Vec<[i64; 2]> = (0..50).map(|i| [i, i * 3]).collect();
        let wave = |rows: &[[i64; 2]], method: DedupMethod| {
            let mut rel = Rel::new("t", b"ii", &[0, 1]);
            let mut f = Fresh::default();
            f.plan_open();
            for r in &held {
                f.offer(r, &rel);
            }
            assert!(rel.push_fresh(f, false));
            rel.set_delta(0, rel.n);
            let mut f = Fresh::default();
            f.plan_open();
            f.set_dedup(method);
            for r in rows {
                f.offer(r, &rel);
            }
            // False where the wave adds no row (each held).
            rel.push_fresh(f, false);
            let mut out: Vec<[i64; 2]> = (0..rel.n).map(|id| { let r = rel.row(id); [r[0], r[1]] }).collect();
            out.sort_unstable();
            out
        };
        // Each made once, some held.
        let once: Vec<[i64; 2]> = (25..200).map(|i| [i, i * 3]).collect();
        assert_eq!(wave(&once, DedupMethod::Proven), wave(&once, DedupMethod::Whole), "proven");
        // One row of constants, offered by each of three rules.
        let one = [[7, 7]; 3];
        assert_eq!(wave(&one, DedupMethod::One), wave(&one, DedupMethod::Whole), "one new row");
        assert_eq!(wave(&[[4, 12]; 3], DedupMethod::One), wave(&[[4, 12]], DedupMethod::Whole), "one held row");
    }

    /// A relation's first order can change while a wave's rows wait in `Fresh` (`Rel::want` chains a new key set
    /// into it: (0, 1, 2, 3) became [1, 0, 2, 3]). The rows settled and the stretches noted in the old order are in
    /// no order known in the new one, so they are sorted whole. Taken as known, the relation was handed rows "said
    /// sorted" that were not (`python/references.rerail`'s `rf_hit` on 1,000 files).
    /// A wave's rows come in an order of their own (here on column 2, not the first order's column 0), with repeats
    /// and rows the relation holds: they are kept as they came, the repeats and the held ones dropped, the order they
    /// lie in recorded (column 2), and the relation holds what the sorted settle gives, its orders answering alike.
    #[test]
    fn a_waves_rows_are_kept_in_the_order_they_came() {
        let row = |i: i64| [(i * 37) % 101, i % 7, i / 5];
        let held: std::collections::BTreeSet<[i64; 3]> = (0..300).step_by(3).map(row).collect();
        let mut sides = Vec::new();
        for sorted in [false, true] {
            set_settle_sorted(Some(sorted));
            let mut rel = Rel::new("t", b"iii", &[0, 1, 2]);
            let mut f = Fresh::default();
            f.plan_open();
            for r in &held {
                f.offer(r, &rel);
            }
            assert!(rel.push_fresh(f, false));
            rel.set_delta(0, rel.n);
            let from = rel.n;
            take_settled_as_came();
            let mut f = Fresh::default();
            f.plan_open();
            for i in 0..1000 {
                f.offer(&row(i), &rel);
                f.offer(&row(i / 2), &rel);
            }
            assert!(rel.push_fresh(f, false));
            let came = take_settled_as_came();
            let rows: Vec<[i64; 3]> = (from..rel.n).map(|id| { let r = rel.row(id); [r[0], r[1], r[2]] }).collect();
            if !sorted {
                assert!(came >= rows.len() as u64, "the wave settled as it came ({came} rows)");
                // As they came: each row's first offer, less those held.
                let mut want = Vec::new();
                let mut seen = held.clone();
                for i in 0..1000 {
                    for r in [row(i), row(i / 2)] {
                        if seen.insert(r) {
                            want.push(r);
                        }
                    }
                }
                assert_eq!(rows, want, "the rows lie as they came");
                assert_eq!(rel.sorted.within(&[2], from as u32, rel.n as u32), vec![(from as u32, rel.n as u32)], "their order recorded: column 2");
                assert_ne!(rel.idx[0].cols[0], 2, "not the first order's");
            }
            rel.set_delta(from, rel.n);
            for i in 0..1000 {
                assert!(rel.contains(&row(i)), "row {i} held");
            }
            assert!(!rel.contains(&[5, 5, 5000]));
            // Its first order the one it was made in (`Rel::new`: column 0 first, AD-015), every row recorded in it from
            // the first wave on.
            assert_eq!(rel.idx[0].rows(), rel.n, "the first order holds every row from the first wave on");
            assert_eq!(rel.idx[0].cols[0], 0, "the first order leads with the column the first rows came in");
            // A probe of every column: the first order answers it; each row found by itself, its delta's only in the
            // delta, and no row of values not held.
            rel.want(&[2, 0, 1]);
            assert_eq!(rel.idx.len(), 1, "a probe of every column builds no order");
            for i in (0..1000).step_by(7) {
                let r = row(i);
                let (key, keys) = ([r[2], r[0], r[1]], [2usize, 0, 1]);
                let mut got = Vec::new();
                let (cands, n) = rel.probe(&keys, &key, false);
                cands.any(|id| { got.push(id); false });
                assert_eq!(n, got.len());
                assert!(got.iter().any(|&id| rel.row(id as usize).iter().eq(r.iter())), "row {i} found by its values");
                let mut delta = Vec::new();
                rel.probe_at(&keys, &key, true, &mut [0; runs::HINTS], None).0.any(|id| { delta.push(id); false });
                assert!(delta.iter().all(|&id| (rel.lo..rel.hi).contains(&(id as usize))), "the delta's rows only");
            }
            let (none, _) = rel.probe(&[0, 1, 2], &[5, 5, 5000], false);
            assert!(!none.any(|id| rel.row(id as usize).iter().eq([5i64, 5, 5000].iter())), "no row of values not held");
            // A probe of columns 1 and 2: another order led by their hash, then them; the first, its rows' order,
            // never changes (AD-015).
            let first = rel.idx[0].cols.clone();
            rel.want(&[1, 2]);
            assert_eq!(rel.idx[0].cols, first, "the first order is the one its rows are stored in");
            assert!(rel.idx[1].is_hashed(), "another order, led by the key's hash");
            let mut lead = rel.idx[1].hash_key().to_vec();
            lead.sort_unstable();
            assert_eq!(lead, [1, 2], "another order hashes the probe's columns");
            rel.want(&[0]);
            assert_eq!(rel.idx.iter().map(|ix| ix.rows()).max(), Some(rel.n), "every row in its runs");
            for i in 0..1000 {
                assert!(rel.contains(&row(i)), "row {i} held, the order built");
            }
            assert!(!rel.contains(&[5, 5, 5000]));
            sides.push(rows.into_iter().collect::<std::collections::BTreeSet<_>>());
        }
        set_settle_sorted(None);
        assert_eq!(sides[0], sides[1], "the same rows as the sorted settle's");
    }

    /// A reader's key wanted while a wave's rows are in hand, settled or not, never reorders the relation's first
    /// order (AD-015): the rows land in it, in the run their writer planned, and the key is another order.
    #[test]
    fn a_readers_key_never_reorders_the_first_order() {
        // The sorted settle (a lattice's, `RERAIL_SETTLE=sorted`): rows kept as they came are not sorted at all.
        set_settle_sorted(Some(true));
        for settle_first in [false, true] {
            let mut rel = Rel::new("t", b"iiii", &[0, 1, 2, 3]);
            let old = rel.idx[0].cols.clone();
            let mut rows: Vector<[i64; 4]> = (0..500i64).map(|i| [i, (i * 7919) % 211, i % 3, 0]).collect();
            rows.sort_by(|a, b| runs::cmp_vals(&old, a, b));
            // Its writer's run planned in the old first order.
            let mut f = Fresh::default();
            f.plan_run();
            for (i, r) in rows.iter().enumerate() {
                f.offer(r, &rel);
                if settle_first && i == 300 {
                    f.settle(&rel);
                }
            }
            rel.want(&[1]);
            let cols = rel.idx[0].cols.clone();
            assert_eq!(cols, old, "the first order never changes");
            assert_eq!(rel.idx[1].hash_key(), [1], "the reader's key another order, led by its hash");
            assert!(rel.push_fresh(f, false));
            assert_eq!(rel.n, 500);
            for id in 1..rel.n as u32 {
                assert!(runs::cmp_ids(&rel.data, 4, &cols, id - 1, id).is_le(), "settle first {settle_first}: rows {} and {id}", id - 1);
            }
        }
    }
}

/// Registers the logic's native functions and virtual tables on `db`: the lattices' (`native::register_lattices`),
/// then the set engine's (`set_fixpoint_*`, the `set_rel` and `set_derived` tables). The logic's
/// `native::register`.
pub fn register(db: &rusqlite::Connection) -> rusqlite::Result<()> {
    use rusqlite::functions::FunctionFlags;
    use rusqlite::vtab::Module;
    super::register_lattices(db)?;
    db.create_scalar_function(c"set_fixpoint_open", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        let spec: String = ctx.get(0)?;
        let conn = unsafe { ctx.get_connection()? };
        open(&conn, &spec)
    })?;
    for n in [1, 2] {
        db.create_scalar_function(c"set_fixpoint_run", n, FunctionFlags::SQLITE_UTF8, |ctx| {
            let name: String = ctx.get(0)?;
            let max_waves: i64 = if ctx.len() > 1 { ctx.get(1)? } else { 0 };
            let conn = unsafe { ctx.get_connection()? };
            run(&conn, &name, max_waves as u32)
        })?;
    }
    db.create_scalar_function(c"set_fixpoint_materialize", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        let table: String = ctx.get(0)?;
        let conn = unsafe { ctx.get_connection()? };
        materialize(&conn, &table)
    })?;
    db.create_scalar_function(c"set_fixpoint_steps", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        let name: String = ctx.get(0)?;
        let conn = unsafe { ctx.get_connection()? };
        steps(&conn, &name)
    })?;
    db.create_scalar_function(c"set_fixpoint_loads", 0, FunctionFlags::SQLITE_UTF8, |_| Ok(loads()))?;
    db.create_scalar_function(c"set_fixpoint_stats", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        let name: String = ctx.get(0)?;
        let conn = unsafe { ctx.get_connection()? };
        stats(&conn, &name)
    })?;
    db.create_scalar_function(c"set_fixpoint_reprobe", 4, FunctionFlags::SQLITE_UTF8, |ctx| {
        let (name, i, kind, body): (String, i64, String, String) = (ctx.get(0)?, ctx.get(1)?, ctx.get(2)?, ctx.get(3)?);
        let conn = unsafe { ctx.get_connection()? };
        reprobe(&conn, &name, i as usize, &kind, &body).map(|_| 1i64)
    })?;
    db.create_scalar_function(c"set_fixpoint_close", 1, FunctionFlags::SQLITE_UTF8, |ctx| {
        let name: String = ctx.get(0)?;
        let conn = unsafe { ctx.get_connection()? };
        close(&conn, &name).map(|_| 1i64)
    })?;
    const SETREL: Module<RelTab> = Module::read_only_module();
    db.create_module(c"set_rel", &SETREL, None)?;
    const DERIVED: Module<DerivedTab> = Module::eponymous_only_module();
    db.create_module(c"set_derived", &DERIVED, None)?;
    Ok(())
}

/// A spike (`RERAIL_SPIKE_INDEX`): `at_most_one`'s walks of an order's groups (walks, rows, ns), printed every 256
/// walks as `O125 one walks`, the last line the run's.
struct SpikeWalk(std::time::Instant, usize, bool);
impl Drop for SpikeWalk {
    fn drop(&mut self) {
        static T: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];
        if !self.2 {
            return;
        }
        let n = T[0].fetch_add(1, AtomicOrdering::Relaxed);
        T[1].fetch_add(self.1 as u64, AtomicOrdering::Relaxed);
        T[2].fetch_add(self.0.elapsed().as_nanos() as u64, AtomicOrdering::Relaxed);
        if n % 256 == 0 {
            eprintln!("O125 one walks (walks rows ns): {} {} {}", n + 1, T[1].load(AtomicOrdering::Relaxed), T[2].load(AtomicOrdering::Relaxed));
        }
    }
}
