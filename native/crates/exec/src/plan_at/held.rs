//! The run's held relations as plain records, and the run's planning facts read off them (the Class Executor plan,
//! S4d6a): what a component's plan reads of its inputs, read with no executor's code. A record is filed where its
//! relation is made or bound (setfix's derived and input maps, as they change: `Held::sync`), and read through
//! `RunFacts`, a `PlanAt` over the records. Its rows are the relation's own, shared where they lie (a `Rows` clone
//! shares its parts); its other facts are values taken when it was filed, which do not change while it is held.
//! An input or a version is bound here (`Held::bind`, S4d6a2), as a compile reads it, with no executor's code.

mod bind;
pub mod stored;

pub use bind::{HeldRows, view};

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash};
use std::sync::{Arc, Mutex, OnceLock, RwLock};


use rerail_blocks::order::{Laid, Order};
use rerail_blocks::vector::Vector;
use rerail_logic_core::code_rule_dsl::facts::rows::Rows;
use rerail_logic_core::code_rule_dsl::facts::vtab;

use super::{ColumnSketch, InputAt, KeptOrder, Part, PlanAt, ReadFacts, Switches, ViewAt};
use crate::orders::{Lying, Seen};
use crate::rule::DeviceFn;
use crate::spec::{InputKey, Source, Ver};

/// Single-flight slot for a lazily-built shared `LocalOrder` over an immutable `HeldRel` prefix `0..upto`.
pub struct SharedOrderSlot {
    pub cols: Vec<usize>,
    pub key_len: usize,
    pub hashed: usize,
    pub upto: u32,
    pub cell: Arc<OnceLock<Arc<crate::local::LocalOrder>>>,
}

impl SharedOrderSlot {
    #[inline]
    fn matches(&self, key_cols: &[usize], range_col: Option<usize>, hashed: bool, n: u32) -> bool {
        self.upto == n
            && (self.hashed > 0) == hashed
            && !key_cols.is_empty()
            && key_cols.len() <= self.cols.len()
            && self.cols[..self.hashed].iter().all(|c| key_cols.contains(c))
            && key_cols.iter().all(|c| self.cols[..key_cols.len()].contains(c))
            && range_col.is_none_or(|rc| self.cols.get(key_cols.len()) == Some(&rc))
    }
}

/// Shared cache of lazily-built `LocalOrder`s over an immutable `HeldRel`.
pub type SharedOrders = Arc<RwLock<Vec<SharedOrderSlot>>>;

/// A relation the run holds, as its planning reads it.
#[derive(Clone)]
pub struct HeldRel {
    /// The name the run holds it by (`None`: a load no name was given), its width, whether it is a base input, and
    /// its columns' types (`i` an integer, `s` a symbol).
    pub name: Option<String>,
    pub k: usize,
    pub base: bool,
    pub types: Vec<u8>,
    /// Its rows where they lie (none for a view: its view's, `HeldRel::len`), how many, how many of them are dead,
    /// and which (a bit a row).
    pub rows: Rows,
    pub n: usize,
    pub ndead: usize,
    pub dead: Vector<u64>,
    /// How its rows lie, as its writers recorded them: each range of rows in an order, in row order (none for a view:
    /// its view's, `HeldView::lying`).
    pub lying: Vec<(u32, u32, Vec<usize>)>,
    /// The orders it keeps of its rows (handles to orders in its block's directory).
    pub kept: Vec<KeptOrder>,
    /// Each column's sketch, where it was measured (empty: none).
    pub sketches: Vec<ColumnSketch>,
    /// Its view of an input's source, where it is one, and the column of it whose value names a row (a view held in
    /// place, of a column its source keys).
    pub view: Option<Arc<HeldView>>,
    pub keyed: Option<usize>,
    /// The held relation's source it was bound from, under another name (`vtab::Source::held`): its maker reads its
    /// own caches of the relation through it.
    pub from: Option<Arc<dyn vtab::Source>>,
    /// Its rows at the run's start, where it started from a kept relation: what its versions are read from.
    pub start: Option<HeldStart>,
    /// Lazily-built `LocalOrder` indexes shared across all chunks/cones reading this immutable `HeldRel`.
    pub shared_orders: SharedOrders,
}

/// A held relation's rows at the run's start (decision 0364 stage 2): its first `n` rows, the rows of them dead then,
/// and every row killed since, ascending and each once.
#[derive(Clone)]
pub struct HeldStart {
    pub n: usize,
    pub dead: Arc<Vector<u64>>,
    pub kills: Vector<u32>,
}

impl HeldRel {
    /// Its rows: its view's, or its own.
    pub fn len(&self) -> usize {
        self.view.as_ref().map_or(self.n, |v| v.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether its view's source has grown since it was bound (e.g. tape values admitted into a `values::Layered`
    /// source), making cached filtered row indices or layouts stale.
    pub fn stale(&self) -> bool {
        self.view.as_ref().is_some_and(|v| v.stale())
    }

    /// How its rows lie as ranges by value: its view's, or as its writers recorded them.
    pub fn lying(&self) -> Lying {
        match &self.view {
            Some(v) => v.lying(),
            None => Lying { runs: self.lying.clone(), len: self.n as u32 },
        }
    }

    /// Returns a shared `LocalOrder` over `0..self.n` answering `key_cols` (and optional `range_col`), building it
    /// once across all concurrent chunks/cones via a per-order single-flight `OnceLock`.
    pub fn get_or_build_order(
        &self,
        key_cols: &[usize],
        range_col: Option<usize>,
        hashed: bool,
    ) -> Option<Arc<crate::local::LocalOrder>> {
        if self.k == 0 || key_cols.is_empty() {
            return None;
        }
        let n = self.n as u32;
        let hit = {
            let guard = self.shared_orders.read().unwrap_or_else(std::sync::PoisonError::into_inner);
            guard
                .iter()
                .find(|s| s.matches(key_cols, range_col, hashed, n))
                .map(|s| (s.cols.clone(), s.key_len, s.hashed, Arc::clone(&s.cell)))
        };
        let (slot_cols, slot_key_len, slot_hashed, cell) = if let Some(h) = hit {
            h
        } else {
            let mut cols = key_cols.to_vec();
            if let Some(rc) = range_col {
                if !cols.contains(&rc) {
                    cols.push(rc);
                } else {
                    return None;
                }
            }
            for c in 0..self.k {
                if !cols.contains(&c) {
                    cols.push(c);
                }
            }
            let hashed_len = if hashed { key_cols.len() } else { 0 };
            let mut guard = self.shared_orders.write().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(s) = guard.iter().find(|s| s.matches(key_cols, range_col, hashed, n)) {
                (s.cols.clone(), s.key_len, s.hashed, Arc::clone(&s.cell))
            } else {
                let cell = Arc::new(OnceLock::new());
                guard.push(SharedOrderSlot {
                    cols: cols.clone(),
                    key_len: key_cols.len(),
                    hashed: hashed_len,
                    upto: n,
                    cell: Arc::clone(&cell),
                });
                (cols, key_cols.len(), hashed_len, cell)
            }
        };
        let ord = cell.get_or_init(|| {
            let mut o = if slot_hashed > 0 {
                crate::local::LocalOrder::hash_led(slot_cols, slot_hashed)
            } else {
                crate::local::LocalOrder::key_led_with_keys(slot_cols, slot_key_len)
            };
            o.sync(&self.rows, self.k, n);
            Arc::new(o)
        });
        Some(Arc::clone(ord))
    }

    /// Returns `(order, built_new)` for an exact-prefix unhashed `LocalOrder` over `0..self.n` answering
    /// `key_cols` (in exact order) and optional `range_col`. Shares the same `shared_orders` cache as
    /// [`Self::get_or_build_order`], so CPU (`runner`/`aot`) and GPU (`ukl_cone`) reuse the exact same
    /// `LocalOrderBlock` zero-copy.
    pub fn get_or_build_order_exact(
        &self,
        key_cols: &[usize],
        range_col: Option<usize>,
    ) -> Option<(Arc<crate::local::LocalOrder>, bool)> {
        if self.k == 0 || key_cols.is_empty() {
            return None;
        }
        let n = self.n as u32;
        let exact_match = |s: &SharedOrderSlot| {
            s.upto == n
                && s.hashed == 0
                && s.cols.starts_with(key_cols)
                && range_col.is_none_or(|rc| s.cols.get(key_cols.len()) == Some(&rc))
        };
        let hit = {
            let guard = self.shared_orders.read().unwrap_or_else(std::sync::PoisonError::into_inner);
            guard
                .iter()
                .find(|s| exact_match(s))
                .map(|s| (s.cols.clone(), s.key_len, Arc::clone(&s.cell)))
        };
        let (slot_cols, slot_key_len, cell) = if let Some(h) = hit {
            h
        } else {
            let mut cols = key_cols.to_vec();
            if let Some(rc) = range_col {
                if !cols.contains(&rc) {
                    cols.push(rc);
                } else {
                    return None;
                }
            }
            for c in 0..self.k {
                if !cols.contains(&c) {
                    cols.push(c);
                }
            }
            let mut guard = self.shared_orders.write().unwrap_or_else(std::sync::PoisonError::into_inner);
            if let Some(s) = guard.iter().find(|s| exact_match(s)) {
                (s.cols.clone(), s.key_len, Arc::clone(&s.cell))
            } else {
                let cell = Arc::new(OnceLock::new());
                guard.push(SharedOrderSlot {
                    cols: cols.clone(),
                    key_len: key_cols.len(),
                    hashed: 0,
                    upto: n,
                    cell: Arc::clone(&cell),
                });
                (cols, key_cols.len(), cell)
            }
        };
        let mut built = false;
        let ord = cell.get_or_init(|| {
            built = true;
            let mut o = crate::local::LocalOrder::key_led_with_keys(slot_cols, slot_key_len);
            o.sync(&self.rows, self.k, n);
            Arc::new(o)
        });
        Some((Arc::clone(ord), built))
    }
}

/// A view of a source's rows, read in place (a base input over a bound source, a version's rows by their ids, a
/// relation held over a source): the source, the source column each of its columns reads, the columns it holds to a
/// constant, the source's rows it reads where they are chosen (found on first ask where its constants choose them),
/// and the relation it reads, by name, where it was found by one. The run's: an executor reads its rows through it.
pub struct HeldView {
    pub src: Arc<dyn vtab::Source>,
    pub cols: Vector<usize>,
    pub eqs: Vec<(usize, i64)>,
    pub ids: Option<OnceLock<Vector<u32>>>,
    pub of: Option<Arc<str>>,
    seen_gen: usize,
    laid: OnceLock<Laid>,
    lying_fast: OnceLock<Lying>,
}

impl HeldView {
    /// A view of `src`'s columns `cols`: every row (`ids` none), the rows `ids` names (made), or those its
    /// constants `eqs` choose (`OnceLock::new()`: found on first ask).
    pub fn new(src: Arc<dyn vtab::Source>, cols: Vector<usize>, ids: Option<OnceLock<Vector<u32>>>, eqs: Vec<(usize, i64)>, of: Option<Arc<str>>) -> HeldView {
        let seen_gen = src.generation();
        HeldView { src, cols, eqs, ids, of, seen_gen, laid: OnceLock::new(), lying_fast: OnceLock::new() }
    }

    /// Whether the underlying source has grown since this view was constructed (e.g. a `values::Layered` source after
    /// tape value admission), invalidating cached filtered row ids (`ids`) and layout (`laid`).
    pub fn stale(&self) -> bool {
        self.src.generation() != self.seen_gen
    }

    /// Its rows' places in the source, a view of some rows': found when first asked, for a filtered one.
    pub fn ids(&self) -> Option<&[u32]> {
        self.ids.as_ref().map(|ids| ids.get_or_init(|| self.filtered()).as_slice())
    }

    /// Whether it is a view of some rows whose rows were found, none.
    pub fn known_empty(&self) -> bool {
        self.ids.as_ref().and_then(OnceLock::get).is_some_and(|v| v.is_empty())
    }

    /// Its rows: every row of its source, or those `ids` names.
    pub fn len(&self) -> usize {
        self.ids().map_or(self.src.len(), <[u32]>::len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether it has no row: of a whole source, asked of the source (`Source::holds_none`), which need not count.
    pub fn holds_none(&self) -> bool {
        match &self.ids {
            None => self.src.holds_none(),
            Some(_) => self.is_empty(),
        }
    }

    /// Whether the view reads every row of its source (no constant filters chose its rows).
    pub fn whole(&self) -> bool {
        self.ids.is_none()
    }

    /// The source's rows that pass every filter, through the source's index of one filtered column where it has one;
    /// a walk of a column it keeps none of is the run's (`access::observe_walk`).
    fn filtered(&self) -> Vector<u32> {
        use rerail_prof::code_rule_dsl::logic::profile::{Unit, work as charge};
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
                    rerail_logic_core::code_rule_dsl::logic::access::observe_walk(of, c, src);
                }
                src.filter_eq(eqs)
            }
        }
    }

    /// How its rows lie (the design "Planned Row Orders", step 4): each in its source's run, in that run's order as
    /// the view's columns read it (`order_through`), rows of one run joined while their places in the source rise. A
    /// run whose order the view's columns do not carry is its rows in order on every view column, split where a row
    /// falls below the last: a comparison a row, counted (`view: rows compared for an order its source's does not
    /// carry`). Made once.
    pub fn laid(&self) -> &Laid {
        self.laid.get_or_init(|| self.laid_made())
    }

    fn laid_made(&self) -> Laid {
        let src = self.src.laid();
        let const_cols = self.src.run_constant_cols();
        let runs: Vec<(u32, u32, Option<Order>)> = src.runs().map(|(a, b, o)| (a, b, order_through_with_consts(o, &self.cols, &self.eqs, const_cols))).collect();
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
                Some(o) => out.push_joined(1, o, goes_on),
                None => {
                    *compared += 1;
                    let joins = goes_on && last.is_some_and(|(_, lid)| every.le(&val(lid), &val(id)));
                    out.push_joined(1, &every, joins);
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
            rerail_prof::count("view: rows compared for an order its source's does not carry", compared);
        }
        out
    }

    /// How its rows lie as ranges by value (`Lying`): each run of `laid` in an order by values, its value columns.
    pub fn lying(&self) -> Lying {
        let n = self.len() as u32;
        let mut runs: Vec<(u32, u32, Vec<usize>)> = self.laid().runs().filter(|(_, _, o)| o.by_values()).filter_map(|(a, b, o)| {
            let (a, b) = (a, b.min(n));
            (a < b).then(|| (a, b, o.value_cols().collect()))
        }).collect();
        runs.sort_unstable_by_key(|r| r.0);
        Lying { runs, len: n }
    }

    /// Cached O(runs) projection of `src.laid()` without running `laid_made`'s O(N) row-by-row scan on unordered
    /// runs or forcing `ids` (e.g. `TextTest::whole`). Built at most once per `HeldView`.
    pub fn lying_fast(&self) -> Lying {
        self.lying_fast
            .get_or_init(|| {
                if self.ids.is_some() || self.src.made_on_lookup() {
                    return Lying::default();
                }
                let src_laid = self.src.laid();
                let const_cols = self.src.run_constant_cols();
                let mut runs: Vec<(u32, u32, Vec<usize>)> = Vec::new();
                let mut len = 0u32;
                for (a, b, o) in src_laid.runs() {
                    len = len.max(b);
                    if let Some(vo) = order_through_with_consts(o, &self.cols, &self.eqs, const_cols)
                        && vo.by_values()
                        && a < b
                    {
                        runs.push((a, b, vo.value_cols().collect()));
                    }
                }
                Lying { runs, len }
            })
            .clone()
    }
}

/// `order`, an order of a source's columns, as one of a view's (`cols`, the source's column each view column reads):
/// its value columns each where the view reads it, a column the view holds to one value (`eqs`) passed over, cut at
/// the first it does not read; a hashed lead's columns all read. `None` where the view reads none of what leads it.
pub fn order_through(order: &Order, cols: &[usize], eqs: &[(usize, i64)]) -> Option<Order> {
    order_through_with_consts(order, cols, eqs, &[])
}

pub(super) fn order_through_with_consts(order: &Order, cols: &[usize], eqs: &[(usize, i64)], const_cols: &[usize]) -> Option<Order> {
    let at = |c: usize| cols.iter().position(|&x| x == c);
    let held = |c: &usize| eqs.iter().any(|e| e.0 == *c);
    let mut then: Vec<usize> = Vec::new();
    for c in order.value_cols() {
        if held(&c) {
            continue;
        }
        if let Some(pos) = at(c) {
            then.push(pos);
        } else if const_cols.contains(&c) {
            continue;
        } else {
            break;
        }
    }
    match order.hash_cols() {
        Some(hs) => {
            let hs: Vec<usize> = hs.map(at).collect::<Option<_>>()?;
            Some(Order::hashed(hs[0], &hs[1..], &then))
        }
        None => Order::of_cols(&then),
    }
}

/// The records of a connection's held relations: its native relations by table, its inputs by key. Each record with
/// the identity of the relation it was filed from, so a map's change files only the relations it changed.
#[derive(Default)]
pub struct Held {
    derived: RwLock<HashMap<String, (usize, Arc<HeldRel>)>>,
    inputs: Mutex<HashMap<InputKey, (usize, Arc<HeldRel>)>>,
    /// The versions given for a batch (`give_versions`), by table: old, minus, plus, now.
    given: RwLock<HashMap<String, [Arc<HeldRel>; 4]>>,
    /// A held relation's versions made from its start (`bind`), each with the record it was made from.
    versions: Mutex<VersionMap>,
    /// The path of the connection's main database (`""` in memory), found once: the stored tables' key.
    path: OnceLock<Arc<str>>,
}

type VersionMap = HashMap<(String, Ver), (usize, Arc<HeldRel>)>;

impl Held {
    /// The connection's records.
    pub fn of(data: &vtab::ConnData) -> Arc<Held> {
        data.get::<Held>()
    }

    /// Native relation `table`'s record.
    pub fn derived(&self, table: &str) -> Option<Arc<HeldRel>> {
        self.derived.read().unwrap_or_else(|e| e.into_inner()).get(table).map(|(_, r)| Arc::clone(r))
    }

    /// Input `key`'s record.
    pub fn input(&self, key: &InputKey) -> Option<Arc<HeldRel>> {
        self.inputs.lock().unwrap_or_else(|e| e.into_inner()).get(key).map(|(_, r)| Arc::clone(r))
    }

    /// The native relations' records made the map `now` (by table): a relation filed again where it is another
    /// than the one filed (`Arc` identity), dropped where the map holds none by its table.
    pub fn sync_derived<T, S: BuildHasher>(&self, now: &HashMap<String, Arc<T>, S>, record: impl Fn(&T) -> Arc<HeldRel>) {
        sync(&mut self.derived.write().unwrap_or_else(|e| e.into_inner()), now, record);
    }

    /// The inputs' records made the map `now` (by key), as `sync_derived`.
    pub fn sync_inputs<T, S: BuildHasher>(&self, now: &HashMap<InputKey, Arc<T>, S>, record: impl Fn(&T) -> Arc<HeldRel>) {
        sync(&mut self.inputs.lock().unwrap_or_else(|e| e.into_inner()), now, record);
    }

    /// Native relation `table` filed again as `rel`: changed in place (its kept orders dropped, setfix's `unindex`).
    pub fn refile<T>(&self, table: &str, rel: &Arc<T>, record: impl Fn(&T) -> Arc<HeldRel>) {
        self.derived.write().unwrap_or_else(|e| e.into_inner()).insert(table.to_owned(), (Arc::as_ptr(rel) as *const () as usize, record(rel)));
    }

    /// Publishes an exit relation produced directly by a class or cone executor (no setfix `InRel` wrapper).
    pub fn publish_derived(&self, table: &str, rel: Arc<HeldRel>) {
        let id = Arc::as_ptr(&rel) as *const () as usize;
        self.derived.write().unwrap_or_else(|e| e.into_inner()).insert(table.to_owned(), (id, rel));
    }
}

fn sync<K: Eq + Hash + Clone, T, S: BuildHasher>(held: &mut HashMap<K, (usize, Arc<HeldRel>)>, now: &HashMap<K, Arc<T>, S>, record: impl Fn(&T) -> Arc<HeldRel>) {
    held.retain(|k, (at, _)| now.get(k).is_some_and(|r| Arc::as_ptr(r) as *const () as usize == *at));
    for (k, r) in now {
        if !held.contains_key(k) {
            held.insert(k.clone(), (Arc::as_ptr(r) as *const () as usize, record(r)));
        }
    }
}

/// The run's facts a plan reads that are no relation's: its symbols, the device's functions and the run's switches.
pub trait RunCtx {
    fn atom(&mut self, x: &str) -> i64;
    fn text(&self, c: i64) -> String;
    fn is_text(&self, c: i64, x: &str) -> bool;
    fn device_fn(&self, name: &str) -> Option<DeviceFn>;
    fn device_text(&self, name: &str) -> bool;
    fn switches(&self) -> Switches;
}

/// The run's planning facts over its records (`Held`): each input a plan reads, bound as its compile reads it
/// (`PlanAt::bind`, `Held::bind` over the run's connection, `db`; none: only what is filed), and the rest from `ctx`.
pub struct RunFacts<'c, C: ?Sized> {
    held: Arc<Held>,
    db: Option<vtab::Db<'c>>,
    rels: Vec<(Source, Arc<HeldRel>)>,
    ctx: &'c mut C,
}

impl<'c, C: RunCtx + ?Sized> RunFacts<'c, C> {
    pub fn new(held: Arc<Held>, db: Option<vtab::Db<'c>>, ctx: &'c mut C) -> Self {
        RunFacts { held, db, rels: Vec::new(), ctx }
    }

    /// Source `s`'s record, bound.
    pub fn record(&self, s: &Source) -> Option<&HeldRel> {
        self.rels.iter().find(|(x, _)| x == s).map(|(_, r)| &**r)
    }

    /// Its record, where it holds rows of its own (no view).
    fn held(&self, s: &Source) -> Option<&HeldRel> {
        self.record(s).filter(|r| r.view.is_none())
    }
}

impl<C: RunCtx + ?Sized> PlanAt for RunFacts<'_, C> {
    fn relation(&self, s: &Source) -> Option<Vec<Part<'_>>> {
        Some(self.held(s)?.rows.parts().map(|p| Part { rel: p.rel(), skip: p.skip(), len: p.len() }).collect())
    }
    /// A native relation by its table, an input by its key, a version by its table: as the run binds it
    /// (`Held::bind`), its texts interned as the run's atoms.
    fn bind(&mut self, s: &Source) -> Result<(), String> {
        if self.rels.iter().any(|(x, _)| x == s) {
            return Ok(());
        }
        let held = Arc::clone(&self.held);
        let ctx = &mut *self.ctx;
        let rec = held.bind(self.db, s, &mut |x| ctx.atom(x))?;
        self.rels.push((s.clone(), rec));
        Ok(())
    }
    fn ensure_by_value(&self, s: &Source, col: usize) {
        if !self.ctx.switches().by_value {
            return;
        }
        let Some(r) = self.held(s) else { return };
        if r.k == 0 || r.ndead != 0 || col >= r.k {
            return;
        }
        if let Some(ib) = r.rows.in_one_block_unlinked().filter(|b| b.rows as usize == r.n) {
            let _ = ib.own_node_rows(col as u16);
        }
    }
    fn view(&self, s: &Source) -> Option<ViewAt> {
        let r = self.record(s)?;
        let v = r.view.as_ref()?;
        Some(ViewAt { src: Arc::clone(&v.src), cols: v.cols.to_vec(), eqs: v.eqs.clone(), ids: v.ids.is_some(), dead: r.ndead > 0, keyed: r.keyed })
    }
    fn lying(&self, s: &Source) -> Option<Lying> {
        let r = self.record(s)?;
        Some(r.lying())
    }
    fn lying_fast(&self, s: &Source) -> Option<Lying> {
        let r = self.record(s)?;
        Some(match &r.view {
            Some(v) => v.lying_fast(),
            None => Lying { runs: r.lying.clone(), len: r.n as u32 },
        })
    }
    fn dead(&self, s: &Source) -> bool {
        self.held(s).is_some_and(|r| r.ndead > 0)
    }
    fn sketch(&self, s: &Source, c: usize) -> Option<ColumnSketch> {
        self.held(s)?.sketches.get(c).copied()
    }
    fn atom(&mut self, x: &str) -> i64 {
        self.ctx.atom(x)
    }
    fn text(&self, c: i64) -> String {
        self.ctx.text(c)
    }
    fn is_text(&self, c: i64, x: &str) -> bool {
        self.ctx.is_text(c, x)
    }
    /// A relation of one row or none; else the record of a key measured where its rows lie (`Rows::key_one_of`, every
    /// part's), or, its rows in one part, a key its maker checked, or a one-column key's node-keyed index of as many
    /// values as rows (read where its rows lie as one block, never through links a reader made), or a single lying run
    /// ordered on the key's columns (`measure_one_in_lying`).
    fn one_row(&self, s: &Source, cols: &[usize]) -> bool {
        let Some(r) = self.held(s) else { return false };
        if cols.is_empty() {
            return false;
        }
        if r.len() <= 1 {
            return true;
        }
        let Ok(c16) = cols.iter().map(|&c| u16::try_from(c)).collect::<Result<Vec<u16>, _>>() else { return false };
        if let Some(one) = r.rows.key_one_of(&c16, r.ndead as u32) {
            return one;
        }
        let mut parts = r.rows.parts();
        if let (Some(p), None) = (parts.next(), parts.next()) {
            if p.key_held(&c16, r.n as u32) {
                return true;
            }
            if cols.len() == 1 && node_rows(r, cols[0]).is_some_and(|(values, rows)| values == rows && rows as usize == r.n) {
                return true;
            }
        }
        measure_one_in_lying(&r.rows, r.n, r.ndead, &r.dead, &r.lying, cols).unwrap_or(false)
    }
    fn input(&self, s: &Source) -> Option<InputAt> {
        let r = self.record(s)?;
        Some(InputAt { name: r.name.clone(), k: r.k, base: r.base })
    }
    fn read_facts(&self, s: &Source, cols: &[usize]) -> Option<ReadFacts> {
        let r = self.held(s)?;
        let distinct = cols.iter().map(|&c| r.sketches.get(c).map_or(r.len() as f64, |k| k.ndv as f64)).sum();
        Some(ReadFacts { distinct, produced: !r.base })
    }
    fn kept(&self, s: &Source) -> Vec<KeptOrder> {
        self.held(s).map_or_else(Vec::new, |r| r.kept.clone())
    }
    fn recorded(&self, name: &str, k: usize, cols: &[usize]) -> Option<Seen> {
        crate::orders::seen(name, k, cols)
    }
    fn device_fn(&self, name: &str) -> Option<DeviceFn> {
        self.ctx.device_fn(name)
    }
    fn device_text(&self, name: &str) -> bool {
        self.ctx.device_text(name)
    }
    fn switches(&self) -> Switches {
        self.ctx.switches()
    }
}

/// Measures whether `cols` has at most one live row per key when `rows` lies in a single sorted run covering `0..n`
/// whose leading columns are `cols` (in any order). Files the result via `Rows::note_key_one` so subsequent asks
/// return in O(1) without rescanning.
pub fn measure_one_in_lying(
    rows: &Rows,
    n: usize,
    ndead: usize,
    dead: &[u64],
    lying: &[(u32, u32, Vec<usize>)],
    cols: &[usize],
) -> Option<bool> {
    if cols.is_empty() || n <= 1 {
        return None;
    }
    let mut uniq: Vec<usize> = Vec::with_capacity(cols.len());
    for &c in cols {
        if !uniq.contains(&c) {
            uniq.push(c);
        }
    }
    let covered = lying.iter().any(|(lo, hi, run_cols)| {
        *lo == 0
            && *hi as usize == n
            && run_cols.len() >= uniq.len()
            && uniq.iter().all(|c| run_cols[..uniq.len()].contains(c))
    });
    if !covered {
        return None;
    }
    let c16: Vec<u16> = cols.iter().map(|&c| u16::try_from(c)).collect::<Result<_, _>>().ok()?;
    let mut prev: Option<Vec<i64>> = None;
    let mut one = true;
    rows.for_rows_in(0..n, &uniq, &mut |id, vals| {
        if dead.get(id >> 6).is_some_and(|w| w >> (id & 63) & 1 != 0) {
            return true;
        }
        match &mut prev {
            Some(p) if p.as_slice() == vals => {
                one = false;
                false
            }
            Some(p) => {
                p.copy_from_slice(vals);
                true
            }
            None => {
                prev = Some(vals.to_vec());
                true
            }
        }
    });
    if rows.parts().map(|p| p.len() as usize).sum::<usize>() == n {
        rows.note_key_one(&c16, ndead as u32, one);
    }
    Some(one)
}

/// Column `col`'s node-keyed index (`NODE_ROWS`) in the block that holds every row of `r` as one relation, none dead:
/// its values and rows.
fn node_rows(r: &HeldRel, col: usize) -> Option<(u32, u32)> {
    if r.view.is_some() || r.k == 0 || r.ndead != 0 || col >= r.k {
        return None;
    }
    let ib = r.rows.in_one_block_unlinked().filter(|b| b.rows as usize == r.n)?;
    let i = ib.relation().find_node_index(rerail_blocks::relation::NODE_ROWS, col as u16, ib.rows)?;
    let h = ib.relation().node_index(i).head;
    Some((h.values, h.rows))
}
