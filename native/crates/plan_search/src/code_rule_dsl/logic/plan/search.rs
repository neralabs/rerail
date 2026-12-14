//! The planner's search, below its run (`plan.rs`, rerail-planner's): the planner's inputs and statistics
//! (`Inputs`, `Stats`, `LiveRel`), its model of the data (`Model`), the search for a rule's plan and the plans kept
//! across a run's chunks and its strata (`KeptPlans`, `OrderedPlans`, `in_view`), `make_plan` and the SQL of its
//! expressions. rerail-plan-search's `plan` mounts it, with the passes that read the model; `plan.rs` re-exports it.

use rerail_blocks::vector::Vector;
use super::*;

/// Where a run reads its inputs and statistics, and how it holds symbols.
#[derive(Clone, Debug)]
pub struct Inputs {
    /// The schema prefix of the input relations: T's attached facts file (`f.`) or the bound vtabs (`main.`).
    pub facts: String,
    /// The schema prefix of the `stat_*` tables.
    pub stats: String,
    /// Symbols are atoms: the name atoms of `flat_bin`'s operators `+`, `-` and `*`. `None`: symbols are text.
    pub atoms: Option<[i64; 3]>,
    /// T's `RDL_NATIVE` modes (`native_modes`); empty is T's pure SQL mode.
    pub native: BTreeSet<String>,
    /// Batch inputs: relations a wave reads from its chunk's `demand(batch)`, which have no
    /// statistics outside a batch. Each is read from its source and planned from its row estimate.
    pub batch: HashMap<String, (Source, f64)>,
    /// The planner's statistics, measured by the caller from the inputs in memory (`corpus::run`): nothing is read
    /// or counted at plan time.
    pub given: Option<Stats>,
    /// Outputs left in the native engine (`DERIVED`) for the caller: neither written to their tables nor decoded.
    pub kept: BTreeSet<String>,
}

/// T's `NATIVE`: the comma-separated modes, `all` as every one but `direct` and `upsert`, and `program` with the
/// pieces it runs on.
pub fn native_modes(modes: &str) -> BTreeSet<String> {
    let mut native: BTreeSet<String> = modes.split(',').filter(|m| !m.is_empty()).map(str::to_owned).collect();
    if native.remove("all") {
        native.extend(["nearest", "fixpoint", "kseed", "vtab", "setfix", "join"].map(str::to_owned));
    }
    if native.contains("program") {
        native.extend(["nearest", "setfix", "join"].map(str::to_owned));
    }
    native
}


impl Inputs {
    /// T's facts file attached as `f`, statistics in it.
    pub fn file() -> Self {
        Inputs { facts: "f.".to_owned(), stats: "f.".to_owned(), atoms: None, native: BTreeSet::new(), batch: HashMap::new(), given: None, kept: BTreeSet::new() }
    }
}

fn sql_constant(v: &SqlValue) -> Option<Constant> {
    match v {
        SqlValue::Integer(i) => Some(Constant::Int(*i)),
        SqlValue::Text(s) => Some(Constant::Str(s.clone())),
        _ => None,
    }
}

pub fn int(v: &SqlValue) -> i64 {
    match v {
        SqlValue::Integer(i) => *i,
        _ => 0,
    }
}

pub fn text(v: &SqlValue) -> String {
    match v {
        SqlValue::Text(s) => s.clone(),
        SqlValue::Integer(i) => i.to_string(),
        _ => String::new(),
    }
}

/// A plan's rows after each of its steps, every row walked (`StepPlan::all`): what the device sizes its stages' tables
/// by before they have run (`JoinSpec::est`).
pub fn step_estimates(x: &super::super::profile::RulePlan) -> super::super::native::setfix::spec::Est {
    super::super::native::setfix::spec::Est(x.steps.iter().map(|s| s.all).collect())
}

/// Tells each kind-set axis a planned order reads by its `n` how many keys come into that step (the rows the planner
/// expects after the step before): the axis chooses between its batch's solve and lookups per node (decision 0143).
pub fn expect_axis_lookups(db: impl crate::code_rule_dsl::facts::vtab::Scoped, plan: &super::super::profile::RulePlan) {
    let mut into = 1.0;
    for step in &plan.steps {
        let rel = step.literal.split('(').next().unwrap_or("").trim();
        if super::super::front::is_transduced(rel) && (step.access.starts_with("lookup on (n") || step.access.starts_with("membership on (n"))
            && let Some(source) = crate::code_rule_dsl::facts::vtab::bound_source(&db, rel) {
                source.expect_lookups(0, into);
            }
        into = step.rows;
    }
}

/// The positive atoms of a body: a body of one has one order.
pub fn positive_atoms(b: &Body<'_>) -> usize {
    (0..b.len()).filter(|&i| matches!(b.view(i), Lit::Atom(a) if !a.neg())).count()
}

/// Bindings a step must have seen before its observed fanout replaces the estimate.
pub const OBS_MIN: i64 = 32;

/// The corpus statistics the planner prices plans with, read from the tables `stats.py` builds at ingestion
/// A kept relation's statistics, made the first time a run plans with them (decision 0101 §4): its columns'
/// (name, [rows, ndv, sum of squared postings, the same within documents]) and the constants' postings, with what
/// the caller keeps of them (`T`: their form patched by delta, decision 0096 step 4). A session's run binds every
/// kept relation as `r__old`, but most strata it reaches are quiet or join an empty delta, and never plan with it.
pub struct LazyStats<T> {
    made: std::sync::OnceLock<(Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>, T)>,
    make: std::sync::Mutex<Option<LazyMake<T>>>,
}
type LazyMake<T> = Box<dyn FnOnce() -> (Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>, T) + Send>;

impl<T> LazyStats<T> {
    pub fn new(make: impl FnOnce() -> (Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>, T) + Send + 'static) -> std::sync::Arc<Self> {
        std::sync::Arc::new(LazyStats { made: std::sync::OnceLock::new(), make: std::sync::Mutex::new(Some(Box::new(make))) })
    }
    /// Its statistics, made now if they are not yet.
    pub fn get(&self) -> &(Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>, T) {
        self.made.get_or_init(|| (self.make.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take().expect("made once"))())
    }
    /// Its statistics if a run made them.
    pub fn made(&self) -> Option<&(Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>, T)> {
        self.made.get()
    }
}


/// The statistics of a view of a batch's `node` held in place (decision 0329), counted off the batch's documents
/// (`syntax::node_column_counts`) when a plan first reads them (Q332): counting them makes every document's
/// projection, which a run whose plans never read the view (a warm run's, its strata kept) has no need of.
pub struct InPlaceView {
    pub rel: String,
    pub batch: Arc<crate::code_rule_dsl::facts::vtab::syntax::Batch>,
    pub cols: Vec<usize>,
    pub rows: i64,
}
impl InPlaceView {
    fn counted(&self) -> LiveRel {
        let _span = super::super::profile::span(|| format!("statistics of {}, a view held in place, counted when first planned with", self.rel));
        let (mut ndv, mut sq, mut freq) = (Vector::new(), Vector::new(), Vec::new());
        for (j, &c) in self.cols.iter().enumerate() {
            let (d, s, counts) = crate::code_rule_dsl::facts::vtab::syntax::node_column_counts(&self.batch, c).expect("a column node_column_counts counts");
            ndv.push(d);
            sq.push(s);
            if let Some(counts) = counts {
                freq.push((j, std::sync::Arc::new(counts.into_iter().map(|(v, m)| (Constant::Int(v), m)).collect())));
            }
        }
        LiveRel { n: self.rows, delta: self.rows, ndv, sq, freq, keys: Vec::new(), counts: Vec::new() }
    }
}
impl Deferred for InPlaceView {
    fn statistics(&self) -> (Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>) {
        let live = self.counted();
        let cols = (0..self.cols.len()).map(|j| (sql_col(&self.rel, j), [live.n, live.ndv[j], live.sq[j], live.sq[j]])).collect();
        let vals = live.freq.iter().flat_map(|(j, f)| f.iter().filter_map(|(v, m)| match v { Constant::Int(v) => Some((sql_col(&self.rel, *j), v, m)), _ => None })).collect();
        (cols, vals)
    }
    fn live(&self) -> Option<LiveRel> {
        Some(self.counted())
    }
    fn is_live(&self) -> bool {
        true
    }
}
/// The statistics of a view of any other source's columns held in place (`Run::hold_view_in_place`): its columns'
/// counts, the source's own or measured off its rows, when a plan first reads them. Counted at once, a view no plan
/// read (a quiet stratum's reader, a warm run's) made every document of a batch's relation (`string_annotation`).
pub struct SourceView {
    pub rel: String,
    pub src: Arc<dyn crate::code_rule_dsl::facts::vtab::Source>,
    pub cols: Vec<usize>,
    pub rows: i64,
}
impl SourceView {
    fn counted(&self) -> LiveRel {
        let _span = super::super::profile::span(|| format!("statistics of {}, a view held in place, counted when first planned with", self.rel));
        let all = crate::code_rule_dsl::facts::vtab::syntax::statistics(self.src.as_ref());
        let at = |c: usize| all.get(c).map_or((self.rows, self.rows), |s| (s.2, s.3));
        let (ndv, sq) = self.cols.iter().map(|&c| at(c)).unzip();
        LiveRel { n: self.rows, delta: self.rows, ndv, sq, freq: Vec::new(), keys: Vec::new(), counts: Vec::new() }
    }
}
impl Deferred for SourceView {
    fn statistics(&self) -> (Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>) {
        let live = self.counted();
        let cols = (0..self.cols.len()).map(|j| (sql_col(&self.rel, j), [live.n, live.ndv[j], live.sq[j], live.sq[j]])).collect();
        (cols, Vec::new())
    }
    fn live(&self) -> Option<LiveRel> {
        Some(self.counted())
    }
    fn is_live(&self) -> bool {
        true
    }
}
impl<T: Send + Sync> Deferred for LazyStats<T> {
    fn statistics(&self) -> (Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>) {
        let (cols, vals, _) = self.get();
        (cols.clone(), vals.clone())
    }
}

/// A kept relation a maintained run binds where a stratum it reaches first reads it (decision 0117 step 4): until
/// then the planner knows its rows' count only, each column taken as a key.
pub struct Unbound {
    pub rel: String,
    pub width: usize,
    pub rows: usize,
}
impl Deferred for Unbound {
    fn statistics(&self) -> (Vec<(String, [i64; 4])>, Vec<(String, i64, i64)>) {
        let n = self.rows as i64;
        ((0..self.width).map(|c| (sql_col(&self.rel, c), [n, n.max(1), n, n])).collect(), Vec::new())
    }
}

/// `Stats::lazy`'s entries, shown by name only.
#[derive(Clone, Default)]
pub struct LazyMap(pub table::RelMap<std::sync::Arc<dyn Deferred>>);
impl std::fmt::Debug for LazyMap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.iter().map(|(k, _)| k)).finish()
    }
}

/// Per-column statistics (rows, ndv, sq, sqd), by relation and column name (decision 0569 §4): a strand's model
/// shows its relations' (`Model::fork`), without a pass over every relation's (decision 0117 step 3).
pub type ColStats = table::NamedMap<[i64; 4]>;

/// The per-column statistics: one definition, `table::ColMap` (decisions 0209 §3 and 0210 §9).
pub use table::ColMap;


/// (`stat_*` in the facts database) in one statement. Nothing is counted at plan time (SQL index prototype S174, S178).
/// Statistics whose fingerprint (row counts) does not match the facts are refused.
/// The climbs `Stats::steps` priced, by kind and set: each a function of the tree's statistics alone, so a model's
/// plans made on several threads (`keeps::estimate`) share them. A block table keyed by the (kind, set)'s digest.
#[derive(Debug, Default)]
struct StepsCache(parking_lot::Mutex<rerail_blocks::maps::BlockHash<u64, f64>>);

impl Clone for StepsCache {
    fn clone(&self) -> Self {
        StepsCache(parking_lot::Mutex::new(self.0.lock().clone()))
    }
}

/// The tree's fielded edges, counted by (parent kind, field) and (child kind, field), and each field's edges: the
/// share of a field's parents (or children) of a kind, and a kind's nodes' children by a field. Each count in a
/// block table keyed by its names' digest (decision 0569 §4).
#[derive(Clone, Debug, Default)]
pub struct Fielded {
    parent: rerail_blocks::maps::BlockHash<u64, f64>,
    child: rerail_blocks::maps::BlockHash<u64, f64>,
    field: rerail_blocks::maps::BlockHash<u64, f64>,
    /// By (parent kind, child kind, field).
    joint: rerail_blocks::maps::BlockHash<u64, f64>,
}

/// The key of a count of `names`: their digest.
fn fielded_key(names: &[&str]) -> u64 {
    super::super::derived::digest(|d| {
        for n in names {
            d.str(n);
        }
    }) as u64
}

impl Fielded {
    /// The share of field `f`'s edges whose parent is of kind `k`: a node bound as a parent by `field(n, f, _)` is
    /// of kind `k` that often.
    pub fn parent_share(&self, k: &str, f: &str) -> Option<f64> {
        let all = *self.field.get(&fielded_key(&[f]))?;
        (all > 0.0).then(|| self.parent.get(&fielded_key(&[k, f])).copied().unwrap_or(0.0) / all)
    }
    /// The share of the edges by `f` from a `pk` parent to a `ck` child: among those whose child is `ck` when
    /// `of_child` (how often such a child's parent is `pk`), else among those whose parent is `pk`.
    pub fn joint_share(&self, pk: &str, ck: &str, f: &str, of_child: bool) -> Option<f64> {
        let all = if of_child { self.child.get(&fielded_key(&[ck, f])) } else { self.parent.get(&fielded_key(&[pk, f])) }.copied()?;
        (all > 0.0).then(|| self.joint.get(&fielded_key(&[pk, ck, f])).copied().unwrap_or(0.0) / all)
    }
    /// The share of field `f`'s edges whose child is of kind `k`.
    pub fn child_share(&self, k: &str, f: &str) -> Option<f64> {
        let all = *self.field.get(&fielded_key(&[f]))?;
        (all > 0.0).then(|| self.child.get(&fielded_key(&[k, f])).copied().unwrap_or(0.0) / all)
    }
    /// The children by field `f` of the nodes of kind `k`, all told (`parent`), or the nodes of kind `k` that are a
    /// child by `f` (`child`).
    pub fn edges(&self, k: &str, f: &str, parent: bool) -> Option<f64> {
        self.field.contains_key(&fielded_key(&[f])).then(|| if parent { &self.parent } else { &self.child }.get(&fielded_key(&[k, f])).copied().unwrap_or(0.0))
    }
    /// The mean subtree size of the child by field `f` of a node of kind `pk`: its child kinds' sizes (`tree`),
    /// weighed by how often each is that child. `None` without such edges, or without a size for any of their kinds.
    pub fn part_size(&self, pk: &str, f: &str, tree: &tree_stats::TreeStats) -> Option<f64> {
        let (mut edges, mut nodes) = (0.0, 0.0);
        for (c, _, size) in tree.kinds() {
            if let (Some(s), Some(&n)) = (size, self.joint.get(&fielded_key(&[pk, c, f]))) {
                edges += n;
                nodes += n * s;
            }
        }
        (edges > 0.0).then(|| nodes / edges)
    }
    fn is_empty(&self) -> bool {
        self.field.is_empty()
    }
    pub fn of(edges: impl IntoIterator<Item = (String, String, String, f64)>) -> Fielded {
        let mut f = Fielded::default();
        for (p, c, field, n) in edges {
            *f.joint.entry(fielded_key(&[&p, &c, &field])).or_default() += n;
            *f.parent.entry(fielded_key(&[&p, &field])).or_default() += n;
            *f.child.entry(fielded_key(&[&c, &field])).or_default() += n;
            *f.field.entry(fielded_key(&[&field])).or_default() += n;
        }
        f
    }
}

/// A keyed read's work in the search's units (`access::PROBE_NS` a unit, as `plan_inner`'s `order_cost`), the design
/// "The Order Planner", P5: a derived relation's probes priced by the form its open would make for their key, past what
/// the search takes every probe to cost (`serving::read_price`: a block hash index's probe, nothing made). Nothing where
/// the planner is off or has no price.
///
/// Its caller prices a body's probes only where every derived relation the body reads has a shape (`has_shape`):
/// priced where they were known and free where not (a relation its own stratum derives), probes moved onto the free
/// ones. `flowd(o, n) :- flow0(n), dead_traits(n, _, _, _, "method", _, _), ...` was ordered to scan `dead_traits` and
/// probe `flow0`, its stratum's own, to save a block's make on `dead_traits` (6 ms): `flow0`'s stratum ran 0.17 s
/// slower.
fn read_work(rel: &str, k: usize, cols: &[usize], probes: f64, out: f64, derived: bool) -> f64 {
    use rerail_logic_core::code_rule_dsl::logic::access::PROBE_NS;
    if !derived || cols.is_empty() || probes <= 0.0 {
        return 0.0;
    }
    super::super::native::setfix::serving::read_price(rel, k, cols, probes, out).map_or(0.0, |ns| ns / PROBE_NS)
}

/// The column `Stats::lookup` keeps a relation's scan cost under (`Source::scan_cost`): no column's name.
const SCAN: &str = "";

#[derive(Clone, Debug)]
pub struct Stats {
    /// (table, column) → (rows, ndv, sum of squared postings, the same within documents).
    pub col: ColStats,
    // The tree's statistics (`tree`), and those below to `card`, shared by a component's model (`Model::fork`).
    pub tree: tree_stats::TreeStats,
    pub nodes: f64,
    pub card: table::RelMap<f64>,
    /// Current wave cardinalities, distinct from full relation cardinalities.
    pub delta_rows: table::RelMap<f64>,
    /// A line whose delta is read through its own index (a maintain mode's removal or add join, decision 0364): the
    /// delta (`first`) is sized by its rows but need not lead, and a probe of it is the relation's probe at the
    /// delta's share of its rows. A semi-naive probe's delta leads its wave (`false`).
    pub lead_free: bool,
    /// The candidates a maintain mode's recheck (`Body::with_head_bound`) is expected to run over: its stratum's rows
    /// lost from what it reads. A recheck is priced over them, its head bound once for each, as a delta's line is
    /// over its rows (`recheck_start`); an order an input lacks is built once for all of them. 1 elsewhere.
    pub recheck_rows: f64,
    /// (rel, col) → posting-weighted fanout of an equality probe: sq / rows.
    pub fan: ColMap<f64>,
    /// (derived rel, col) → {value: postings}, for a column of few values (native statistics).
    pub dfreq: ColMap<std::sync::Arc<table::Freq>>,
    /// (rel, col) → its heavy values (decision 0209 §4), made for the columns a line raised (`Run::heavy_for`).
    /// Shared, not copied, by a component's model.
    pub heavy: ColMap<std::sync::Arc<table::HeavyCol>>,
    /// (derived rel, col) → its keys (decision 0488: the native relation's sketch's few values, or its filter), read
    /// where the engine keeps them: the keys two columns share price a probe's hits (`atom_rows`).
    pub keys: ColMap<super::super::bloom::Keys>,
    /// (derived rel, col) → its counts for join sizes (decision 0488: the native relation's sketch's counters,
    /// `join_size`): a probe by one atom's column is priced by the rows the two columns join (`atom_rows`).
    pub counts: ColMap<std::sync::Arc<super::super::join_size::JoinCounts>>,
    /// rel → the engine's relation as its heavy values were made or last merged over (`InRel::mark`): its change
    /// since is merged into them, not counted again (O172).
    pub heavy_mark: table::RelMap<std::sync::Arc<super::super::native::component::RelMark>>,
    /// (rel, col) → heavy values a model or any of its forks made, with the engine's relation as they were made
    /// over (`InRel::mark`): shared by a model's forks (`fork`), which plan a wave's components apart and take their
    /// own back only as each retires. A fork takes an entry whose mark finds the relation unchanged (decision 0488:
    /// corpus0's components counted each chunk's `kind` view again, 107 times). Held by the model, not the process.
    pub heavy_shared: std::sync::Arc<parking_lot::Mutex<ColMap<(std::sync::Arc<super::super::native::component::RelMark>, std::sync::Arc<table::HeavyCol>)>>>,
    /// (rule, binding pattern) → [bindings in, bindings out]: fanouts native joins observed, per rule (`obs_rule`).
    /// By rule first: a component's model takes its rules' alone (`Model::fork`).
    pub obs: Obs,
    /// The recursive component being planned (`atom_rows`).
    pub solving: rerail_section::TextSet,
    /// Its columns whose values all come from one column of a relation outside it (`column_sources`, decision 0658):
    /// a probe bound by one is priced by that column's keys, as its own are not measured while it is solved.
    pub sources: Sources,
    /// Members of `solving` that had rows when its component opened (a maintained stratum's survivors, rows SQL
    /// wrote): a first scan of one reads its live rows, which its card holds, not the corpus (`atom_rows`; `sized`).
    pub sized: rerail_section::TextSet,
    /// `solving`'s digest, for plan keys (`plan_key`): set with it (`solve`), not made again at every lookup.
    solving_digest: u128,
    /// Input rel → index column lists.
    pub indexes: rerail_section::TextMap<Vec<Vec<String>>>,
    /// The inputs the run binds as rows it holds, not a view of a source (`setfix::input_of`'s `held_rel`): the
    /// cross part's base relations held and the file-local part's exports. A probe of one reads its sorted order, so a
    /// range of its next column is read as a range (`setfix::ranges`, `Model::plan_rule`'s `range_pass`).
    pub held: rerail_section::TextSet,
    /// Documents (node-id intervals, `stat_docrange`), if the facts have them.
    pub docs: Option<i64>,
    /// Exact postings of the program's constants: table → (column, value) → n. By table first: a relation's are
    /// read without a pass over every table's.
    pub memo: table::NamedMap<Arc<table::Freq>>,
    /// The relations whose constants' postings in `memo` are estimates: counted over a sample of one chunk of a mix
    /// and scaled to the others (`corpus::Own`). A constant missing from them is unknown, not absent: the chunk
    /// measured may lack a value every other chunk holds. Priced as absent (one row), `#f65561` (a comprehension's
    /// field) led `pre_115`'s plan in every chunk of a cold PostHog run: 14.5 M rows into three anti-joins, and 47
    /// slow-plan checks measuring exact pair statistics that the kept plan never used.
    pub estimated: rerail_section::TextSet,
    steps_cache: StepsCache,
    kindsets: rerail_section::TextMap<Vec<String>>,
    /// (relation, column) → a lookup's CPU as a multiple of a derived relation's, where its source says it is not
    /// one (`Source::lookup_cost`, decision 0312): placement prices the step by it.
    pub lookup: rerail_section::TextMap<Vec<(String, f64)>>,
    /// relation → the only columns a lookup of it reads by, where its source makes its rows per value looked up
    /// (`Source::made_on_lookup`, its `indexed` columns), and the work of making a row (a made-on-lookup source's
    /// scan's, `Source::scan_cost`; a view's, one): a step that binds none of the columns reads every row (`setfix`'s
    /// index of them), and is priced so (`Model::plan_rule`'s `scan_cost`, by the relation's `card`). The cross part's
    /// `text` read by node alone (decision 0689): a recheck led by its string read every file's tape.
    pub probed_by: rerail_section::TextMap<(Vec<String>, f64)>,
    /// relation → the columns its source looks up by itself (`Source::indexed`) or holds its rows sorted on, where
    /// it is a view of a chunk's batch whose rows are there to read (`Source::syntax_batch`, not made on lookup): a
    /// step that probes it by none of them makes `setfix`'s index of every row of it (`Rel::index`) for its run, and
    /// is charged those rows once (`Model::plan_rule`'s `index_made`). Unpriced, `rf_class_named`'s plan probed `node`
    /// by `(d, start)` after its 1,118 rows: an index of the chunk's 61,583 nodes in each of its 130 runs, 0.79 s on
    /// `all`, where the program's plan probed `node` by `n` (0.28 s in all).
    /// Each column with the rows a value of it holds (`Source::estimated_matches`): a key of several columns is led by
    /// one of them only where that is at most `LEAD_MATCHES` (`Rel::lead`), else indexed whole too; `node` by
    /// `(d, start)` is (`d` indexed, but thousands of rows a document).
    pub batch_indexed: rerail_section::TextMap<Vec<(String, f64)>>,
    /// The tree's fielded edges by kind (`Own::fields`, `stat_edge`'s field): Q44's correlation of a node's kind with
    /// the fields it has or is.
    pub fields: std::sync::Arc<Fielded>,
    /// The program's relations' layouts (decision 0361 step 4), by name, shared by a component's model: estimates
    /// where they answer a column, and no statistics for a relation they answer whole.
    pub shapes: std::sync::Arc<shapes::Shapes>,
    /// The version's plans made from its layouts (decision 0361 step 5), by line, shared by a component's model: a
    /// line they hold is taken as kept, not searched or priced.
    pub prepared: std::sync::Arc<prepared::Prepared>,
    /// Relations whose statistics are made when first planned with (`lazy`, `Model::resolve`).
    pub lazy: LazyMap,
}

impl Stats {
    /// The recursive component being planned (`solving`), and its digest.
    pub fn solve(&mut self, scc: rerail_section::TextSet) {
        self.solving_digest = super::super::derived::digest(|d| {
            d.u64(scc.len() as u64);
            scc.iter().for_each(|r| d.str(r));
        });
        self.solving = scc;
        self.sources = Default::default();
        self.sized = Default::default();
    }

    /// The component's column sources (`column_sources`), set after `solve` where its rules are at hand.
    pub fn sourced(&mut self, sources: Sources) {
        self.sources = sources;
    }

    /// `rels` of `solving` had rows when its component opened, measured (`live_stats`): the plans made from here
    /// price a first scan of one by its rows. A part of the plans' keys, with `solving`.
    pub fn sized(&mut self, rels: impl IntoIterator<Item = String>) {
        self.sized = self.sized.with(rels);
        self.solving_digest = super::super::derived::digest(|d| {
            d.u64(self.solving.len() as u64);
            self.solving.iter().for_each(|r| d.str(r));
            d.u64(self.sized.len() as u64);
            self.sized.iter().for_each(|r| d.str(r));
        });
    }

    /// What the planner knows of `rel` (`RERAIL_DUMP_STATS`, a debugging aid): each column's (rows, distinct, sum of
    /// squared postings, within documents), its cardinality, and its few-valued columns' value counts.
    pub fn describe(&self, rel: &str) -> String {
        let mut cols: Vec<String> = self.col.iter().filter(|((t, _), _)| t.contains(rel)).map(|((t, c), v)| format!("{t}.{c}={v:?}")).collect();
        cols.sort();
        let mut few: Vec<String> = self.dfreq.iter().filter(|((t, _), _)| t.contains(rel)).map(|((t, c), m)| format!("{t}.c{c}: {} values, {} rows", m.len(), m.values().sum::<i64>())).collect();
        few.sort();
        let mut card: Vec<String> = self.card.iter().filter(|(t, _)| t.contains(rel)).map(|(t, n)| format!("{t}={n}")).collect();
        card.sort();
        let kinds = if rel == "kind" { format!("; {} kinds, {} nodes", self.tree.len(), self.tree.nodes()) } else { String::new() };
        let consts: Vector<i64> = self.memo.of_rel(rel).flat_map(|(_, f)| f.values().collect::<Vector<i64>>()).collect();
        format!("{rel}: card {}; {}; {}{kinds}; {} constants counted, {} rows", card.join(" "), cols.join(" "), few.join(" "), consts.len(), consts.iter().sum::<i64>())
    }
    /// The caller's statistics, taken (a corpus's measured values run to hundreds of MB), else T's.
    pub fn new(db: &Connection, p: &body::Placed, inputs: &mut Inputs) -> Result<Self> {
        if let Some(given) = inputs.given.take() {
            return Ok(given);
        }
        Self::read(db, p, inputs, true)
    }

    /// The statistics in schema `stats` (T's, atomized) for the constants of `p` (a whole version), read once; no
    /// fingerprint (the caller then sets what it measures, `measured`).
    pub fn of_schema(db: &Connection, p: &body::Placed, stats: &str) -> Result<Self> {
        let inputs = Inputs { facts: "main.".to_owned(), stats: format!("{stats}."), atoms: Some([0; 3]), native: BTreeSet::new(), batch: HashMap::new(), given: None, kept: BTreeSet::new() };
        Self::read(db, p, &inputs, false)
    }

    /// No statistics but the program's kindsets: the caller measures every input (`measured`, `tree`), as the
    /// typing programs' own ingestion does (`corpus::run` without T's facts, list step 29).
    /// The mean subtree size of the nodes that have children (by their kinds' mean sizes: `size`, `kfreq`): the
    /// descendants a container of unknown kind has (decision 0299). Weighted by size, module roots set it, and an
    /// annotation's few nodes were priced as a module's (`annotation($n) :- ann_root($t), within($n, $t)` then
    /// scanned all of `within`: 37 M rows for 0.28 M); unweighted, leaves set it.
    pub fn subtree_fan(&self) -> Option<f64> {
        let (mut nodes, mut sizes) = (0.0f64, 0.0f64);
        for (_, n, size) in self.tree.kinds() {
            if let Some(size) = size
                && size >= 2.0
            {
                let n = n as f64;
                nodes += n;
                sizes += n * size;
            }
        }
        (nodes > 0.0).then(|| sizes / nodes)
    }

    /// No statistics, of a lowered program read through its version's fields.
    pub fn empty_of_lowered(l: &lower::Lowered) -> Result<Self> {
        let placed = l.placed()?;
        Ok(Stats::empty_of(&placed.fields()?))
    }
    /// No statistics, of a program read through its fields (`Fields::kindsets`).
    pub fn empty_of(f: &fields::Fields<'_>) -> Self {
        Stats::with_kindsets(f.kindsets().iter().map(|rerail_section::Tuple2(k, ks)| (f.text(*k).to_owned(), ks.iter().map(|&a| f.text(a).to_owned()).collect())).collect())
    }
    fn with_kindsets(kindsets: BTreeMap<String, Vec<String>>) -> Self {
        Stats {
            col: ColStats::default(),
            tree: Default::default(),
            nodes: 0.0,
            card: Default::default(),
            delta_rows: Default::default(),
            lead_free: false,
            recheck_rows: 1.0,
            fan: Default::default(),
            dfreq: Default::default(),
            heavy: Default::default(),
            keys: Default::default(),
            counts: Default::default(),
            heavy_mark: Default::default(),
            heavy_shared: Default::default(),
            obs: Default::default(),
            solving: Default::default(),
            sources: Default::default(),
            held: Default::default(),
            sized: Default::default(),
            solving_digest: 0,
            indexes: Default::default(),
            docs: None,
            memo: Default::default(),
            estimated: Default::default(),
            steps_cache: StepsCache::default(),
            kindsets: kindsets.into_iter().collect(),
            lookup: Default::default(),
            probed_by: Default::default(),
            batch_indexed: Default::default(),
            fields: Default::default(),
            shapes: Default::default(),
            prepared: Default::default(),
            lazy: LazyMap::default(),
        }
    }

    /// The tree's statistics measured in memory, replacing what was read (T's `stat_kind`, `stat_edge` and
    /// `stat_docrange`'s count): per kind atom its nodes and their summed subtree sizes, per (parent kind, child
    /// kind) its edges, and the documents.
    pub fn tree(&mut self, kinds: impl IntoIterator<Item = (i64, i64, i64)>, edges: impl IntoIterator<Item = (i64, i64, i64)>, docs: i64) {
        self.tree = tree_stats::TreeStats::of(kinds.into_iter().map(|(k, n, size)| (k.to_string(), n, Some(size))), edges.into_iter().map(|(p, c, n)| (p.to_string(), c.to_string(), n)));
        self.nodes = self.tree.nodes() as f64;
        self.docs = Some(docs);
        self.steps_cache.0.lock().clear();
    }

    /// The tree's nodes by kind atom, exactly: `node`'s kind column's value counts (decision 0458: kept and patched
    /// by document, as every base relation's are). They replace `tree`'s, whose counts are a sample's, scaled. The
    /// planner reads `kind`'s values against `node`'s statistics (`view_stats_held`), so the two must be counted
    /// together. A kind's mean subtree size stays `tree`'s: it is a mean, not a count.
    pub fn kinds_counted(&mut self, counts: impl IntoIterator<Item = (i64, i64)>) {
        self.tree = self.tree.with_counts(counts.into_iter().map(|(k, n)| (k.to_string(), n)));
        self.nodes = self.tree.nodes() as f64;
        self.steps_cache.0.lock().clear();
    }

    /// Whether any column of `rel` has statistics (read or measured).
    /// The documents and kinds the statistics hold, which a layout's `values` facts are priced by (decision 0361
    /// item 5).
    pub fn counts(&self) -> shapes::Counts {
        shapes::Counts { docs: self.docs.filter(|&d| d > 0).map(|d| d as f64), kinds: (!self.tree.is_empty()).then(|| self.tree.len() as f64) }
    }

    /// Whether `rel`'s columns are measured now, not lazily.
    fn knows_now(&self, rel: &str) -> bool {
        self.col.has(rel)
    }

    pub fn knows(&self, rel: &str) -> bool {
        self.lazy.0.contains_key(rel) || self.col.has(rel)
    }

    /// `rel`'s statistics, to be made by `deferred` when a run first plans with them (`Model::resolve`).
    pub fn lazily(&mut self, rel: &str, rows: usize, deferred: std::sync::Arc<dyn Deferred>) {
        self.card.insert(rel, rows as f64);
        self.lazy.0.insert(rel, deferred);
    }

    /// A relation's statistics measured in memory: its rows and per column (rows, ndv, sq, sqd), replacing what was
    /// read; with `vals`, a value column's exact postings per value (`stat_val`'s `n`).
    pub fn measured(&mut self, rel: &str, cols: impl IntoIterator<Item = (String, [i64; 4])>, vals: impl IntoIterator<Item = (String, i64, i64)>) {
        // Positional names of a relation named like a base one are its base names (`input_column_name`).
        let named = |col: String| crate::code_rule_dsl::facts::core::input_column_name(rel, &col).map_or(col, str::to_owned);
        for (col, m) in cols {
            self.col.insert(rel, &named(col), m);
        }
        for (col, v, n) in vals {
            self.memo.extend(rel, &named(col), [(Constant::Int(v), n)]);
        }
    }

    /// The tree's fielded edges, `(parent kind, child kind, field, edges)`, replacing what was read or measured.
    pub fn fielded(&mut self, edges: impl IntoIterator<Item = (String, String, String, f64)>) {
        let f = Fielded::of(edges);
        if !f.is_empty() {
            self.fields = std::sync::Arc::new(f);
            self.steps_cache.0.lock().clear();
        }
    }

    /// The lookup costs `source` declares for relation `rel`'s columns, those not one (`Source::lookup_cost`), and
    /// its scan's, `scan` (the caller's: `Source::scan_cost`, or a kept measure's), under the column `SCAN`.
    pub fn lookup_costs(&mut self, rel: &str, source: &dyn crate::code_rule_dsl::facts::vtab::Source, scan: f64) {
        let mut costs: Vec<(String, f64)> = self.lookup.decoded(rel).unwrap_or_default();
        if scan != 1.0 {
            costs.retain(|(c, _)| c != SCAN);
            costs.push((SCAN.to_owned(), scan));
        }
        for (c, col) in source.columns().into_iter().enumerate() {
            let cost = source.lookup_cost(c);
            if cost != 1.0 {
                let col = crate::code_rule_dsl::facts::core::input_column_name(rel, &col).map_or(col, str::to_owned);
                costs.retain(|(c, _)| *c != col);
                costs.push((col, cost));
            }
        }
        if !costs.is_empty() {
            self.lookup = self.lookup.with([(rel.to_owned(), costs)]);
        }
        self.probed_by(rel, source, false);
        if !source.made_on_lookup() && source.syntax_batch().is_some() {
            let by: Vec<(String, f64)> = source
                .columns()
                .into_iter()
                .enumerate()
                .filter(|&(c, _)| source.indexed(c) || source.sorts_rows(c))
                .map(|(c, col)| (crate::code_rule_dsl::facts::core::input_column_name(rel, &col).map_or(col, str::to_owned), source.estimated_matches(c, false) as f64))
                .collect();
            self.batch_indexed = self.batch_indexed.with([(rel.to_owned(), by)]);
        }
    }

    /// Whether a step on `rel` whose columns `bound` (in `col`'s names) are bound makes an index of every row of it
    /// (`batch_indexed`): it binds some column and none its source looks up by.
    /// A key of one column is looked up by the source where it indexes it; a key of several, only by a column it
    /// indexes with at most `LEAD_MATCHES` rows a value (`Rel::lead`).
    pub fn index_made(&self, rel: &str, bound: &mut dyn Iterator<Item = String>) -> bool {
        /// `setfix`'s `Rel::lead`'s bound: the most rows a value of the column that leads a key of several.
        const LEAD_MATCHES: f64 = 8.0;
        let Some(by) = self.batch_indexed.get(rel) else { return false };
        let keys: Vec<String> = bound.collect();
        let leads = |c: &String| by.iter().any(|rerail_section::Tuple2(b, m)| b.as_str() == c.as_str() && (keys.len() == 1 || *m <= LEAD_MATCHES));
        !keys.is_empty() && !keys.iter().any(leads)
    }

    /// The columns a lookup of `rel` reads by, where its source makes its rows per value looked up
    /// (`Source::made_on_lookup`), or, `of_batch`, where it is a view of a batch's documents (`Source::syntax_batch`):
    /// its `indexed` or sorted ones (`probed_by`). A cross part's view read by another column is an index of every row,
    /// which makes every document (Q332: a recheck led by a line number made a warm run's every file, decision 0689).
    pub fn probed_by(&mut self, rel: &str, source: &dyn crate::code_rule_dsl::facts::vtab::Source, of_batch: bool) {
        if source.made_on_lookup() || (of_batch && source.syntax_batch().is_some()) {
            let by: Vec<String> = source
                .columns()
                .into_iter()
                .enumerate()
                .filter(|&(c, _)| source.indexed(c) || source.sorts_rows(c))
                .map(|(_, col)| crate::code_rule_dsl::facts::core::input_column_name(rel, &col).map_or(col, str::to_owned))
                .collect();
            // Asked nothing that makes a document: a batch's view's estimate made every document (Q332).
            let per_row = if source.made_on_lookup() { source.scan_cost().max(1.0) } else { 1.0 };
            self.probed_by = self.probed_by.with([(rel.to_owned(), (by, per_row))]);
        }
    }

    /// The work of a step on `rel` whose columns `bound` (in `col`'s names) are bound, where it reads every row of a
    /// source made on lookup (`probed_by`): it binds none of the columns a lookup of it reads by. None: it does not.
    pub fn every_made_row(&self, rel: &str, bound: &mut dyn Iterator<Item = String>) -> Option<f64> {
        let rerail_section::Tuple2(by, per_row) = self.probed_by.get(rel)?;
        for c in bound {
            if by.iter().any(|b| b.as_str() == c.as_str()) {
                return None;
            }
        }
        Some(self.card.get(rel).copied().unwrap_or(1000.0).max(1.0) * per_row)
    }

    /// A scan of `rel`'s work a row out, as a multiple of a derived relation's: one unless its source said.
    pub fn scan_cost(&self, rel: &str) -> f64 {
        self.lookup_cost(rel, SCAN)
    }

    /// A lookup on `rel`'s column `col`, as a multiple of a derived relation's: one unless its source said.
    pub fn lookup_cost(&self, rel: &str, col: &str) -> f64 {
        if self.lookup.is_empty() {
            return 1.0;
        }
        self.lookup.get(rel).and_then(|cs| cs.iter().find(|c| c.0 == col)).map_or(1.0, |c| c.1)
    }

    /// The statistics of `p`'s constants and inputs (a whole version: its rules by handle, its fields).
    pub fn read(db: &Connection, p: &body::Placed, inputs: &Inputs, fingerprint: bool) -> Result<Self> {
        let pf = p.fields()?;
        let mut consts: BTreeSet<Constant> = BTreeSet::new();
        for k in 0..p.len() {
            let b = p.body(k);
            for i in 0..b.len() {
                if let Some(a) = b.plain_atom(i) {
                    consts.extend(a.args().filter_map(|t| b.constant(t)));
                }
            }
        }
        let holes = if consts.is_empty() { "NULL".to_owned() } else { vec!["?"; consts.len()].join(", ") };
        let (f, s) = (&inputs.facts, &inputs.stats);
        let mut sql = format!(
            "SELECT 'meta', k, NULL, v, NULL, NULL, NULL FROM {s}stat_meta \
             UNION ALL SELECT 'col', tbl, col, rows, ndv, sq, sqd FROM {s}stat_col \
             UNION ALL SELECT 'kind', kind, NULL, n, size, NULL, NULL FROM {s}stat_kind \
             UNION ALL SELECT 'edge', pkind, ckind, n, field, NULL, NULL FROM {s}stat_edge"
        );
        sql += &format!(" UNION ALL SELECT 'val', tbl, col, n, val, docs, sqd FROM {s}stat_val WHERE val IN ({holes})");
        for t in pf.inputs().filter(|t| fingerprint && !inputs.batch.contains_key(*t)) {
            sql += &format!(" UNION ALL SELECT 'rows', '{t}', NULL, count(*), NULL, NULL, NULL FROM {f}{}", crate::code_rule_dsl::logic::sql::ident(t));
        }
        let params: Vec<SqlValue> = consts
            .iter()
            .map(|c| match c {
                Constant::Int(i) => SqlValue::Integer(*i),
                Constant::Str(s) => SqlValue::Text(s.clone()),
            })
            .collect();
        // A program over batch inputs alone reads no statistics.
        let only_batch = pf.inputs().all(|t| inputs.batch.contains_key(t));
        let rows: Vec<(String, [SqlValue; 6])> = (|| {
            if only_batch {
                return Ok(Vec::new());
            }
            let mut st = db.prepare(&sql)?;
            let rows = st.query_map(rusqlite::params_from_iter(params), |r| {
                Ok((r.get(0)?, [r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?]))
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        })()
        .map_err(|e| Error::Statistics(format!("the facts have no planner statistics ({e}); build them at ingestion")))?;
        let of = |tag: &'static str| rows.iter().filter(move |(t, _)| t == tag).map(|(_, r)| r);
        let meta: HashMap<String, i64> = of("meta").map(|r| (text(&r[0]), int(&r[2]))).collect();
        let stale: Vec<String> =
            of("rows").filter(|r| meta.get(&format!("rows.{}", text(&r[0]))) != Some(&int(&r[2]))).map(|r| text(&r[0])).collect();
        if !stale.is_empty() {
            return Err(Error::Statistics(format!("planner statistics do not match the facts ({stale:?}); rebuild them")));
        }
        let tree = tree_stats::TreeStats::of(of("kind").map(|r| (text(&r[0]), int(&r[2]), Some(int(&r[3])))), of("edge").map(|r| (text(&r[0]), text(&r[1]), int(&r[2]))));
        Ok(Stats {
            col: of("col").map(|r| ((text(&r[0]), text(&r[1])), [int(&r[2]), int(&r[3]), int(&r[4]), int(&r[5])])).collect(),
            nodes: tree.nodes() as f64,
            tree,
            card: Default::default(),
            delta_rows: Default::default(),
            lead_free: false,
            recheck_rows: 1.0,
            fan: Default::default(),
            dfreq: Default::default(),
            heavy: Default::default(),
            keys: Default::default(),
            counts: Default::default(),
            heavy_mark: Default::default(),
            heavy_shared: Default::default(),
            obs: Default::default(),
            solving: Default::default(),
            sources: Default::default(),
            held: Default::default(),
            sized: Default::default(),
            solving_digest: 0,
            indexes: Default::default(),
            docs: meta.get("docs").copied(),
            estimated: Default::default(),
            memo: of("val").filter_map(|r| Some((text(&r[0]), text(&r[1]), sql_constant(&r[3])?, int(&r[2])))).fold(Default::default(), |mut m: table::NamedMap<Arc<table::Freq>>, (t, c, k, n)| {
                m.extend(&t, &c, [(k, n)]);
                m
            }),
            steps_cache: StepsCache::default(),
            kindsets: pf.kindsets().iter().map(|rerail_section::Tuple2(k, ks)| (pf.text(*k).to_owned(), ks.iter().map(|&a| pf.text(a).to_owned()).collect())).collect(),
            lookup: Default::default(),
            probed_by: Default::default(),
            batch_indexed: Default::default(),
            fields: Arc::new(Fielded::of(of("edge").filter(|r| !matches!(r[3], SqlValue::Null)).map(|r| (text(&r[0]), text(&r[1]), text(&r[3]), int(&r[2]) as f64)))),
            shapes: Default::default(),
            prepared: Default::default(),
            lazy: LazyMap::default(),
        })
    }

    /// Exact postings for a constant probe on an input column; `None` if the column has no statistics, or the value
    /// is missing from postings that are estimates (`estimated`).
    pub fn const_freq(&self, rel: &str, cname: &str, v: &Constant) -> Option<i64> {
        if let Some(&n) = self.memo.get(rel, cname).and_then(|m| m.get(v)) {
            return Some(n);
        }
        if self.estimated.contains(rel) {
            return None;
        }
        self.col.contains(rel, cname).then_some(0)
    }

    /// Posting-weighted fanout of an equality probe on `cname` confined to one document: sqd / rows.
    fn fan_doc(&self, rel: &str, cname: &str) -> f64 {
        let [rows, _, _, sqd] = self.col.get(rel, cname).copied().expect("a column's statistics");
        let skewed = skew(rel, cname.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b as usize)), 2);
        if rows != 0 { (sqd as f64 / rows as f64 * skewed).max(1.0) } else { 1.0 }
    }

    /// Expected parent reads to climb from `kind` to the nearest ancestor in `kset` (an absorbing Markov chain).
    fn steps(&self, kind: Option<&str>, kset: &str) -> f64 {
        let key = super::super::derived::digest(|d| {
            match kind {
                None => d.u64(0),
                Some(k) => {
                    d.u64(1);
                    d.str(k);
                }
            }
            d.str(kset);
        }) as u64;
        if let Some(&s) = self.steps_cache.0.lock().get(&key) {
            return s;
        }
        let members: HashSet<&str> = self.kindsets.get(kset).into_iter().flatten().map(|k| k.as_str()).collect();
        let mut est: IndexMap<&str, f64> = IndexMap::new();
        // Tree depth bound; converges well before.
        for _ in 0..40 {
            let mut nxt = IndexMap::new();
            for (c, ps) in self.tree.parents() {
                let mut s = 0.0;
                for (p, pr) in ps {
                    s += pr * if members.contains(p) { 0.0 } else { est.get(p).copied().unwrap_or(0.0) };
                }
                nxt.insert(c, 1.0 + s);
            }
            est = nxt;
        }
        let mut out = match kind.and_then(|k| est.get(k)) {
            Some(&e) => e,
            None => 1.0 + est.values().sum::<f64>() / est.len().max(1) as f64,
        };
        if kind.is_none() {
            let total = self.tree.nodes() as f64;
            out = 0.0;
            for (k, n, _) in self.tree.kinds() {
                if let Some(e) = est.get(k) {
                    out += n as f64 / total * e;
                }
            }
        }
        self.steps_cache.0.lock().insert(key, out);
        out
    }
}

/// The program's join shape directives (`.shape`), read in its image (`Fields::shapes`): the whole program's
/// version, held. Nothing is decoded from it (decision 0569 §4).
#[derive(Clone, Default)]
pub struct ShapeSource(Option<body::Placed>);

impl ShapeSource {
    /// The directives of `p`, a whole program's version.
    pub fn of(p: &body::Placed) -> ShapeSource {
        ShapeSource(p.whole.then(|| p.clone()))
    }
    /// The directives on `head`'s rules.
    fn on(&self, head: &str) -> Vec<ShapeView<'_>> {
        let Some(f) = self.0.as_ref().and_then(|p| p.fields().ok()) else { return Vec::new() };
        f.shapes()
            .iter()
            .filter(|s| f.text(s.head) == head)
            .map(|s| ShapeView {
                lit: f.text(s.lit),
                wait: match &s.wait {
                    super::super::program_image::ArchivedShapeWaitRef::After(a) => ShapeWaitView::After(f.text(*a)),
                    super::super::program_image::ArchivedShapeWaitRef::Bound(vs) => ShapeWaitView::Bound(vs.iter().map(|&a| f.text(a)).collect()),
                },
                text: f.text(s.text),
            })
            .collect()
    }
}

/// A join shape directive, as its image holds it: its texts read in place.
pub struct ShapeView<'a> {
    pub lit: &'a str,
    pub wait: ShapeWaitView<'a>,
    pub text: &'a str,
}

/// When a shape's literal may join (`front::ShapeWait`), read in place.
pub enum ShapeWaitView<'a> {
    After(&'a str),
    Bound(Vec<&'a str>),
}

/// The planner's model of the data: statistics, distinct counts, and what the views are.
pub struct Model {
    /// The program's logical key and scalar analysis, made once per plan and shared (not made again per stratum),
    /// when first asked (`analysis`): only the SQL executor reads it, so the native set engine's runs never make it.
    pub analysis: std::sync::OnceLock<std::sync::Arc<super::super::analysis::ProgramAnalysis>>,
    pub stats: Stats,
    pub ndv: ColMap<f64>,
    /// rel → (node column, document column) for projections of `node(d, n)`: documents are id intervals.
    pub docof: rerail_section::TextMap<(usize, usize)>,
    /// View over one input atom → (input, the input column behind each view column).
    pub view_src: rerail_section::TextMap<(String, Vec<Option<String>>)>,
    /// Shared, not copied, by a component's model (`Model::fork`): set before the strata run.
    pub inputs: std::sync::Arc<Inputs>,
    /// The run's documents are node-id intervals by their keys (`d << 32` to `d << 32 | 0xffff_ffff`,
    /// `docs_by_shift`): a range read computes its interval, and reads no table of them.
    pub docs_by_shift: bool,
    /// The program's join shape directives, for every form planned with this model.
    pub shapes: ShapeSource,
    /// The relations the program's rules derive or its facts state. Their columns are `c0`, `c1`, … even where an
    /// input of the same name has named columns: `rr::lower`'s projections (`kind`, `docof` over nodes) are rules.
    pub derived: rerail_section::TextSet,
}

/// Bound while a rule is searched without its join shape directives (`Model::plan_inner`).
#[derive(Clone, Copy, Default)]
struct NoShapes(bool);

#[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
pub fn shaped_statistics() -> u64 {
    run_counts().shaped.load(std::sync::atomic::Ordering::Relaxed)
}

impl Model {
    /// Whether `rel` is one of `prog`'s inputs. A program may have thousands, and the planner asks for every atom it
    /// prices: a scan of the list was 40% of `plan_search` in a session step. A long list is hashed once per model;
    /// the programs a model plans are alive while it is, so an address and length name one list.
    /// Makes the lazy statistics (`Stats::lazily`) of the relations `rels` that have them, before a plan reads
    /// them: a stratum's rules, a seed join, a view, the inline choice's cone.
    pub fn resolve<'r>(&mut self, f: Fields<'_>, rels: impl IntoIterator<Item = &'r str>) -> Result<()> {
        if self.stats.lazy.0.is_empty() {
            return Ok(());
        }
        for rel in rels {
            let Some(deferred) = self.stats.lazy.0.remove(rel) else { continue };
            // A view held in place: its exact statistics, as when they were counted at once (`InPlaceView`).
            if let Some(live) = deferred.live() {
                live_stats(self, rel, live);
                continue;
            }
            // Its layout answers it whole: priced from the facts, nothing counted (decision 0361 step 4).
            if let Some(width) = f.arity(rel)
                && self.stats.shapes.answers(rel, self.stats.counts())
            {
                let rows = self.stats.card.get(rel).copied().unwrap_or(1.0).max(1.0);
                for c in 0..width {
                    let n = self.stats.shapes.ndv(rel, c, rows, self.stats.counts()).expect("answered");
                    self.ndv.insert((rel.to_owned(), c), n);
                    self.stats.fan.insert((rel.to_owned(), c), (rows / n).max(1.0));
                }
                run_counts().shaped.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                super::super::profile::decision("statistics answered by a layout (decision 0361)", || rel.to_owned());
                continue;
            }
            let _span = super::super::profile::span(|| format!("statistics of {rel}, made when first planned with"));
            let (cols, vals) = deferred.statistics();
            self.stats.measured(rel, cols, vals);
            if let Some(width) = f.arity(rel) {
                input_stats(&mut self.stats, &mut self.ndv, Some(width), rel)?;
            }
        }
        Ok(())
    }

    /// A component's own model (decision 0113 §4): what its strata plan with, run on any thread. It holds the
    /// statistics of `rels` alone (the relations its rules read, with their views' inputs and their kept `__old`
    /// relations, and its own), copied, and shares the rest (the inputs, the tree's statistics, the views). `rels`
    /// its strata resolve first (`resolve`) are resolved here, and the others' lazy statistics go with it. Its strata only read
    /// relations that are retired, and write their own: `absorb` takes those back when it retires.
    pub fn fork<'r>(&mut self, f: Fields<'_>, rels: &BTreeSet<String>, rules: &[u64], resolve: impl IntoIterator<Item = &'r str>) -> Result<Model> {
        // What its strata would resolve first (`read_by`): the others' lazy statistics go with it, made if asked.
        self.resolve(f, resolve)?;
        Ok(self.fork_with(&|r: &str| f.arity(r).unwrap_or(0), rels, rules))
    }

    /// `fork`, its strata's statistics resolved, with `width` a relation's columns (several programs' relations: a
    /// component of maintained forms, decision 0117).
    fn fork_with(&self, width: &dyn Fn(&str) -> usize, rels: &BTreeSet<String>, rules: &[u64]) -> Model {
        let st = &self.stats;
        let mut stats = Stats {
            col: Default::default(),
            tree: st.tree.clone(),
            nodes: st.nodes,
            card: Default::default(),
            delta_rows: Default::default(),
            lead_free: false,
            recheck_rows: 1.0,
            fan: Default::default(),
            dfreq: Default::default(),
            heavy: Default::default(),
            keys: Default::default(),
            counts: Default::default(),
            heavy_mark: Default::default(),
            heavy_shared: std::sync::Arc::clone(&st.heavy_shared),
            obs: rules.iter().filter_map(|r| Some((*r, st.obs.get(r)?.clone()))).collect(),
            solving: Default::default(),
            sources: Default::default(),
            held: st.held.clone(),
            sized: Default::default(),
            solving_digest: 0,
            indexes: st.indexes.clone(),
            docs: st.docs,
            memo: Default::default(),
            estimated: rels.iter().filter(|r| st.estimated.contains(r)).cloned().collect(),
            steps_cache: StepsCache::default(),
            kindsets: st.kindsets.clone(),
            lookup: st.lookup.clone(),
            probed_by: st.probed_by.clone(),
            batch_indexed: st.batch_indexed.clone(),
            fields: st.fields.clone(),
            shapes: st.shapes.clone(),
            prepared: st.prepared.clone(),
            lazy: LazyMap::default(),
        };
        // Its relations, each with its width: every statistic of them is a layer over the parent's (decision 0569 §1).
        let mut shown = rerail_blocks::maps::BlockHash::default();
        for r in rels {
            shown.insert(table::rel_id(r), width(r) as u32);
        }
        let shown = std::sync::Arc::new(shown);
        stats.card = table::RelMap::shown_of(&st.card, &shown);
        stats.lazy = LazyMap(table::RelMap::shown_of(&st.lazy.0, &shown));
        stats.col = table::NamedMap::shown_of(&st.col, &shown);
        stats.memo = table::NamedMap::shown_of(&st.memo, &shown);
        stats.delta_rows = table::RelMap::shown_of(&st.delta_rows, &shown);
        stats.heavy_mark = table::RelMap::shown_of(&st.heavy_mark, &shown);
        let ndv = ColMap::shown_of(&self.ndv, &shown);
        stats.fan = ColMap::shown_of(&st.fan, &shown);
        stats.dfreq = ColMap::shown_of(&st.dfreq, &shown);
        stats.heavy = ColMap::shown_of(&st.heavy, &shown);
        stats.keys = ColMap::shown_of(&st.keys, &shown);
        stats.counts = ColMap::shown_of(&st.counts, &shown);
        stats.solve(Default::default());
        let analysis = std::sync::OnceLock::new();
        if let Some(a) = self.analysis.get() { let _ = analysis.set(a.clone()); }
        Model { shapes: self.shapes.clone(), analysis, stats, ndv, docof: self.docof.clone(), view_src: self.view_src.clone(), inputs: self.inputs.clone(), docs_by_shift: self.docs_by_shift, derived: self.derived.clone() }
    }

    /// Takes back what a component's model (`fork`) learnt of its own relations `own` and its rules `rules` (their
    /// observed fanouts), as the component retires: the same statistics a serial run would have left.
    pub fn absorb(&mut self, f: Fields<'_>, mut fork: Model, own: &super::super::front::Comp, rules: &[u64]) {
        self.absorb_with(&|r: &str| f.arity(r).unwrap_or(0), &mut fork, own, rules);
    }

    /// `absorb`, with `width` a relation's columns, taking from `fork` what is taken (a component of several forms
    /// takes each form's own in turn).
    fn absorb_with(&mut self, width: &dyn Fn(&str) -> usize, fork: &mut Model, own: &super::super::front::Comp, rules: &[u64]) {
        fn put<V: table::Stat>(to: &mut table::RelMap<V>, from: &mut table::RelMap<V>, k: &str) {
            match from.remove(k) { Some(v) => { to.insert(k, v); } None => { to.remove(k); } }
        }
        // Heavy values a fork made, of any relation it read: made once, kept for the strata after.
        for ((r, c), h) in fork.stats.heavy.iter() {
            if self.stats.heavy.at(&r, c).is_none_or(|m| !std::sync::Arc::ptr_eq(m, h)) {
                self.stats.heavy.insert((&*r, c), h.clone());
            }
        }
        for (r, m) in fork.stats.heavy_mark.iter() {
            self.stats.heavy_mark.insert(&*r, m.clone());
        }
        for r in own {
            put(&mut self.stats.card, &mut fork.stats.card, r);
            put(&mut self.stats.delta_rows, &mut fork.stats.delta_rows, r);
            let w = width(r);
            self.ndv.take_from(&mut fork.ndv, r, w);
            self.stats.fan.take_from(&mut fork.stats.fan, r, w);
            self.stats.dfreq.take_from(&mut fork.stats.dfreq, r, w);
            self.stats.keys.take_from(&mut fork.stats.keys, r, w);
            self.stats.counts.take_from(&mut fork.stats.counts, r, w);
        }
        for rule in rules {
            if let Some(o) = fork.stats.obs.remove(rule) { self.stats.obs.insert(*rule, o); }
        }
    }

    /// The relations `rules` read, for `resolve`. A rule of one positive atom whose arguments are distinct
    /// variables (a survivor, `h :- h__old, !h__del`) has one order, and its estimate is that atom's rows, which a
    /// lazy relation is given when bound (`Stats::lazily`): its relations' columns are not needed.
    /// Each rule is read by its handles in `vs` (`read_by_body`).
    fn read_by<'v>(vs: &'v body::Versions, rules: &[RuleKey]) -> Vec<&'v str> {
        rules.iter().flat_map(|&r| Self::read_by_body(&vs.at(r))).collect()
    }

    /// `read_by` of one rule, read by handles.
    pub fn read_by_body<'v>(b: &Body<'v>) -> Vec<&'v str> {
        let atoms = || (0..b.len()).filter_map(|i| b.atom(i));
        let pos: Vec<AtomRef<'v>> = atoms().filter(|a| !a.neg()).collect();
        let plain = pos.len() == 1 && {
            let mut seen = VarSet::default();
            pos[0].args().all(|t| t.var().is_some_and(|x| seen.insert(x)))
        };
        if plain { Vec::new() } else { atoms().map(|a| b.rel(a)).collect() }
    }

    /// Whether `rel` is one of the program's inputs (`f`, its version's: a set read once per version).
    pub fn is_input(&self, f: Fields<'_>, rel: &str) -> bool {
        f.is_input(rel)
    }

    /// Column `col` of `rel` in SQL: an input's name, or `c{col}` for a relation the program derives.
    pub fn col(&self, rel: &str, col: usize) -> String {
        if self.derived.contains(rel) {
            format!("c{col}")
        } else if let Some((source, _)) = self.inputs.batch.get(rel) {
            if source.positional { format!("c{col}") } else { source.columns.get(col).cloned().unwrap_or_else(|| sql_col(rel, col)) }
        } else {
            sql_col(rel, col)
        }
    }
}

pub use super::super::sql::select::sql_col;

pub const PLAN_CACHE_NAMES: [&str; 12] = ["no cache", "first sight", "kept price", "re-priced", "replanned: cheaper start", "replanned: work grew", "replanned: no longer runs", "taken from the store", "kept: ran below a search", "searched: ran over its price", "started: its line's order", "started: its source rule's order"];
/// `RERAIL_PLAN_FRESH`: every plan searched, none reused (a measurement: what kept orders cost).
fn plan_fresh() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_PLAN_FRESH").is_some())
}
/// Where a plan is being made, for the profile's account of the planning budget's misses (in the run's context).
#[derive(Clone, Copy)]
struct PlanSite(&'static str);
impl Default for PlanSite {
    fn default() -> Self {
        PlanSite("elsewhere")
    }
}
pub fn plan_site(site: &'static str) {
    rerail_prof::code_rule_dsl::logic::profile::bind_here(PlanSite(site));
}
#[cfg_attr(not(any(test, feature = "test-hooks")), allow(dead_code))]
pub fn lazy_probes_counted() -> (u64, u64) {
    (run_counts().lazy[0].load(std::sync::atomic::Ordering::Relaxed), run_counts().lazy[1].load(std::sync::atomic::Ordering::Relaxed))
}

fn plan_cache(outcome: usize) {
    run_counts().plan_cache[outcome].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// A run's quiet strata (decision 0101 §1), counted across its strands (`Run::strand`) and reported in its
/// `Outcome`: the strata passed on unchanged, and the relations held as kept with their rows' count alone, no
/// column measured (`quiet_card`). Each column of those reads as one value, and every probe of one as all its rows.
/// None should be (the guard in `a_session_passes_on_a_quiet_stratum`). Per run, not per process: a process-wide
/// count let one test's runs move another's.
#[derive(Debug, Default)]
pub struct QuietTally {
    pub strata: std::sync::atomic::AtomicUsize,
    pub unmeasured: std::sync::atomic::AtomicUsize,
}

/// CPython's iteration order over a `frozenset` of small ints (the subset in `plan_rule`'s DP, whose ties go to the
/// first): sets of up to four live in eight slots, probed `i = 5i + 1`; larger ones were resized to 32 slots.
fn py_set_order(sorted: &[usize]) -> Vector<usize> {
    if sorted.len() >= 5 || sorted.iter().all(|&v| v < 8) {
        return sorted.iter().copied().collect::<rerail_blocks::vector::Vector<_>>();
    }
    let mut slots = [None; 8];
    for &v in sorted {
        let (mut i, mut perturb) = (v & 7, v);
        while slots[i].is_some() {
            perturb >>= 5;
            i = (i * 5 + 1 + perturb) & 7;
        }
        slots[i] = Some(v);
    }
    slots.into_iter().flatten().collect()
}

/// Above this many join literals a body is ordered greedily, not searched (decision 0038).
const GREEDY: usize = 12;
/// A kept plan is searched again where its work per node grew more than this (decision 0038)...
const REPLAN: f64 = 4.0;
/// ...and by more than this many rows of work: below it, running the kept order costs less than a search (about
/// 1.6 ms for 12 joins, some 10^4 to 10^5 rows of native joins). A plan made where a text test matched nothing
/// prices at a few rows, and any later chunk is 4 times that.
pub const REPLAN_ROWS: f64 = 10_000.0;

/// What a join-order search costs, in rows of join work (O-live-replan item 1): a fixed part and one row a candidate.
/// Measured on the P3 bench (debug): a search costs about 0.3 ms plus 0.7 µs a candidate priced, and a join about
/// 0.8 µs a unit of work. The candidates follow from the joins `j`: with the delta first, `(j-1)·2^(j-2)+1` (`fgp`'s
/// 12 joins 11,265, `lcbind`'s 9 1,025, `lgpar`'s 6 81, as counted); without, `j·2^(j-1)`; past `GREEDY`, `j²`.
const SEARCH_FIXED_ROWS: f64 = 400.0;
/// Decision 0258: a line starts from a kept order only where a search would price at least this many orders. With
/// fewer, the search prices about what the start does, under the same set-up.
const START_CANDIDATES: f64 = 3.0;
/// Decision 0123 §9: a probe with no kept plan is planned when its delta first has rows. `RERAIL_LAZY_PROBES=off`
/// plans every probe when its stratum opens, as before (a measurement aid).
/// Whether a stratum's whole plans are planned when their wave comes (`RERAIL_LAZY_WHOLES=off`: when the stratum is
/// specified, as before): a whole plan runs over its delta's rows from its relation's first, which an edit's strata
/// seeded with kept rows never read so.
pub fn lazy_wholes() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_LAZY_WHOLES").map_or(true, |v| v != "off"))
}

pub fn lazy_probes() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_LAZY_PROBES").map_or(true, |v| v != "off"))
}

/// Decision 0123 §7: a kept order priced at `priced` rows of work, under what a search costs, whose line did `ran` rows,
/// a search's work or more, when it last ran. A search can pay there, and costs less than the line ran.
pub fn mispriced(priced: f64, ran: Option<f64>, b: &Body<'_>, first: Option<usize>) -> bool {
    let search = search_rows(b, first);
    ran.is_some_and(|ran| ran >= search.max(SEARCH_WORK) && priced <= search)
}

pub fn search_rows(b: &Body<'_>, first: Option<usize>) -> f64 {
    let j = (0..b.len()).filter(|&i| b.is_join(i)).count() as f64;
    let candidates = if j > GREEDY as f64 {
        j * j
    } else if first.is_some() {
        (j - 1.0).max(0.0) * 2f64.powf(j - 2.0) + 1.0
    } else {
        j * 2f64.powf(j - 1.0)
    };
    SEARCH_FIXED_ROWS + candidates
}

/// `f` of the run's kept plans (`KeptPlans`, the base's binding of them): this search's (`SharedPlans`), the one
/// kind there is.
pub fn with_plans<R>(f: impl FnOnce(Option<&SharedPlans>) -> R) -> R {
    kept_plans(|p| f(p.map(|p| p.as_any().downcast_ref::<SharedPlans>().expect("the run's kept plans are the search's"))))
}

impl KeptView for SharedPlans {
    fn chunk_memo(&self) -> Option<Arc<joins::ChunkMemo>> {
        self.view.as_ref().map(|v| Arc::clone(&v.memo))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

thread_local! {
    /// The last priced body's cheapest start: the least work of any one join literal read first, from no binding.
    /// Every order costs at least this, so a kept order's work over it measures how far the order is from the best
    /// any start allows.
    static SEED: std::cell::Cell<f64> = const { std::cell::Cell::new(1.0) };
    /// A job's own plans (decision 0113, a strand that entered the run's, `enter_plans`): what it plans or prices is
    /// kept here, read before the run's, and taken into the run's once, as the job ends; the run's are read under a
    /// shared lock, not taken per rule (four strands planning took turns at one lock: 2.9 s of an edit's 7 s on them).
    static OWN_PLANS: std::cell::RefCell<Option<rustc_hash::FxHashMap<PlanKey, Kept>>> = const { std::cell::RefCell::new(None) };
    /// A job's keys planned (profiled, `RunPlans::planned_now`), kept as its plans are and taken into the run's as
    /// it ends: written to the run's, every plan of every job took the run's lock exclusively.
    static OWN_PLANNED: std::cell::RefCell<Option<rustc_hash::FxHashSet<PlanKey>>> = const { std::cell::RefCell::new(None) };
    /// True while planning speculatively (e.g. `try_run_fused_cone`, where downstream cone strata are planned before
    /// upstream cone heads exist): all plan writes stay in a temporary `OWN_PLANS` map and are discarded on exit,
    /// never mutating `RunPlans::kept`, `ChunkView`, or `RunPlans::ran`.
    static SPECULATIVE_PLANS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Speculative plans collected during `with_speculative_plans_capturing`; call `commit()` only when the
/// speculative execution succeeded so kept plans persist across chunks and edits, or drop to discard.
pub struct SpeculativePlans {
    plans: rustc_hash::FxHashMap<PlanKey, Kept>,
    planned: rustc_hash::FxHashSet<PlanKey>,
}

impl SpeculativePlans {
    pub fn commit(self) {
        if self.plans.is_empty() && self.planned.is_empty() {
            return;
        }
        with_plans(|p| {
            let Some(shared) = p.as_ref() else { return };
            for (k, v) in self.plans {
                plans_put(shared, k, v);
            }
            if !self.planned.is_empty() {
                let merged = OWN_PLANNED.with(|o| match o.borrow_mut().as_mut() {
                    Some(m) => {
                        m.extend(self.planned.iter().copied());
                        true
                    }
                    None => false,
                });
                if !merged {
                    shared.planned_now.lock().extend(self.planned);
                }
            }
        });
    }
}

/// Runs `f` with speculative plan isolation: reads see the current run/view plans as usual, while any plan created,
/// re-priced, or cleared stays thread-local and is returned in `SpeculativePlans` (call `commit()` on success, or
/// drop to discard).
pub fn with_speculative_plans_capturing<R>(f: impl FnOnce() -> R) -> (R, SpeculativePlans) {
    struct Guard {
        prev_flag: bool,
        prev_own: Option<rustc_hash::FxHashMap<PlanKey, Kept>>,
        prev_planned: Option<rustc_hash::FxHashSet<PlanKey>>,
    }
    impl Drop for Guard {
        fn drop(&mut self) {
            SPECULATIVE_PLANS.with(|s| s.set(self.prev_flag));
            OWN_PLANS.with(|o| *o.borrow_mut() = self.prev_own.take());
            OWN_PLANNED.with(|o| *o.borrow_mut() = self.prev_planned.take());
        }
    }
    let prev_flag = SPECULATIVE_PLANS.with(|s| s.replace(true));
    let prev_own = OWN_PLANS.with(|o| o.borrow_mut().replace(rustc_hash::FxHashMap::default()));
    let prev_planned = OWN_PLANNED.with(|o| o.borrow_mut().replace(rustc_hash::FxHashSet::default()));
    let guard = Guard { prev_flag, prev_own, prev_planned };
    let res = f();
    let plans = OWN_PLANS.with(|o| o.borrow_mut().take()).unwrap_or_default();
    let planned = OWN_PLANNED.with(|o| o.borrow_mut().take()).unwrap_or_default();
    drop(guard);
    (res, SpeculativePlans { plans, planned })
}

/// Runs `f` with speculative plan isolation: reads see the current run/view plans as usual, while any plan created,
/// re-priced, or cleared stays thread-local and is discarded when `f` returns.
pub fn with_speculative_plans<R>(f: impl FnOnce() -> R) -> R {
    with_speculative_plans_capturing(f).0
}

/// The plan kept for `key` (`RunPlans::find`), this thread's job's first: `None` outside a corpus run.
fn plans_find(key: &PlanKey, len: usize, nodes: f64) -> Option<Option<Kept>> {
    with_plans(|p| {
        let shared = p.as_ref()?;
        if let Some(k) = OWN_PLANS.with(|o| o.borrow().as_ref().and_then(|m| m.get(key).cloned())) {
            return Some(Some(k));
        }
        // The run's plans as last published (decision 0301), or as a chunk's view holds them (Q88): read with no lock.
        if let Some(e) = shared.now().get(key) {
            return Some(Some(e.kept()));
        }
        let found = shared.stored_near(key, len, nodes);
        if let Some(k) = &found {
            plan_cache(7);
            plans_put(shared, *key, k.clone());
        }
        Some(found)
    })
}

/// `kept`, the work its line did when it last ran taken from `old` (its order and work) where it brings none and its
/// order is `old`'s: a put of a plan re-priced, or a job's copy of it, never drops what its line did. On callreal,
/// a job's record of a line's work was put over by another put of the same order without it, so the store kept
/// none, and each edit priced 181 lines again as "never ran" (`plans_forget_ran` is the one clear).
fn with_ran_of(run: &RunPlans, key: &PlanKey, mut kept: Kept, old: Option<(&[Step], Option<f64>)>) -> Kept {
    if kept.5.is_none() && let Some((order, ran)) = old && same_order(order, &kept.0) && !run.forgot(key) {
        kept.5 = ran;
    }
    kept
}

/// Clears what `key`'s line did when it last ran (decision 0123 §7: a kept order mispriced is searched, and the new
/// plan is not held to the old work until its line runs again), in this thread's job's plan and the run's entry.
pub fn plans_forget_ran(shared: &SharedPlans, key: &PlanKey) {
    if SPECULATIVE_PLANS.with(|s| s.get()) {
        OWN_PLANS.with(|o| {
            if let Some(k) = o.borrow_mut().as_mut().and_then(|m| m.get_mut(key)) {
                k.5 = None;
            }
        });
        return;
    }
    shared.run.ran.lock().insert(*key, None);
    OWN_PLANS.with(|o| {
        if let Some(k) = o.borrow_mut().as_mut().and_then(|m| m.get_mut(key)) {
            k.5 = None;
        }
    });
    let kept = shared.now();
    // A view's entry is cleared only where it is the chunk's own: the others are the run's as filed.
    if let Some(e) = kept.get(key) && shared.view.as_ref().is_none_or(|v| v.own.lock().contains(key)) {
        e.ran.store(NOT_RAN, std::sync::atomic::Ordering::Relaxed);
    }
}

/// The plan kept for `key` as it is, this thread's job's first, else the run's (not looked up in the store).
pub fn plans_get(key: &PlanKey) -> Option<Kept> {
    with_plans(|p| {
        let shared = p.as_ref()?;
        OWN_PLANS.with(|o| o.borrow().as_ref().and_then(|m| m.get(key).cloned())).or_else(|| shared.now().get(key).map(|e| e.kept()))
    })
}

/// Keeps `kept` for `key` (decision 0301): where the run holds `key` with the same order, in its entry's cell, seen
/// by every job at once; a new key or a new order in this thread's job's plans (published as it ends), else published
/// now.
pub fn plans_put(shared: &SharedPlans, key: PlanKey, kept: Kept) {
    if SPECULATIVE_PLANS.with(|s| s.get()) {
        OWN_PLANS.with(|o| {
            if let Some(m) = o.borrow_mut().as_mut() {
                m.insert(key, kept);
            }
        });
        return;
    }
    let kept = OWN_PLANS.with(|o| match o.borrow_mut().as_mut() {
        Some(m) if m.contains_key(&key) => {
            let kept = with_ran_of(shared, &key, kept, m.get(&key).map(|k| (&*k.0, k.5)));
            m.insert(key, kept);
            None
        }
        _ => Some(kept),
    });
    let Some(kept) = kept else { return };
    // A chunk's view (Q88) changes no entry it shares with the run's plans: its own go in as new entries.
    if shared.view.is_none() && shared.kept.load().get(&key).is_some_and(|e| e.set(&kept)) {
        return;
    }
    let kept = OWN_PLANS.with(|o| match o.borrow_mut().as_mut() {
        Some(m) => {
            m.insert(key, kept);
            None
        }
        None => Some(kept),
    });
    if let Some(kept) = kept {
        match &shared.view {
            Some(v) => v.put(vec![(key, kept)], shared),
            None => shared.publish(vec![(key, kept)]),
        }
    }
}

/// Sets what a kept plan's runs taught of it (decision 0301): its last price (`Priced`, `Kept`'s 4th) or the work its
/// line did (`ran`, its 5th), in this thread's job's plan where it holds `key`, else in the run's entry's cell for it.
/// Each is a write of its own field, the last writer's: concurrent chunks run the same rules, and one cell for both,
/// changed by compare-and-swap, retried and copied the entry under that contention (2,774 samples of a cold run).
pub fn plans_learnt(key: &PlanKey, learnt: Learnt) {
    if SPECULATIVE_PLANS.with(|s| s.get()) {
        OWN_PLANS.with(|o| {
            if let Some(k) = o.borrow_mut().as_mut().and_then(|m| m.get_mut(key)) {
                match learnt {
                    Learnt::Priced(priced) => k.4 = Some(priced),
                    Learnt::Ran(work) => k.5 = Some(work),
                }
            }
        });
        return;
    }
    with_plans(|p| {
        let Some(shared) = p.as_ref() else { return };
        let ran = matches!(learnt, Learnt::Ran(_));
        // The run notes each line's work where a plan holds it, with that plan's order (`RunPlans::ran`).
        if let Some(order) = learn(shared, key, learnt)
            && ran
        {
            shared.run.ran.lock().insert(*key, Some(order));
        }
    });
}

/// `learnt` into the plan held for `key`: this thread's job's, else its chunk's view's copy, else the run's entry;
/// that plan's order, where one held it.
fn learn(shared: &SharedPlans, key: &PlanKey, learnt: Learnt) -> Option<Arc<[Step]>> {
    let learnt = OWN_PLANS.with(|o| {
        let mut o = o.borrow_mut();
        let Some(k) = o.as_mut().and_then(|m| m.get_mut(key)) else { return Err(learnt) };
        match learnt {
            Learnt::Priced(priced) => k.4 = Some(priced),
            Learnt::Ran(work) => k.5 = Some(work),
        }
        Ok(Arc::clone(&k.0))
    });
    let learnt = match learnt {
        Ok(order) => return Some(order),
        Err(learnt) => learnt,
    };
    // In a chunk's view (Q88), a copy of the entry learns it, as the chunk's own: the view's entries are the
    // run's as filed, shared with the other chunks.
    if let Some(v) = &shared.view {
        let mut k = shared.now().get(key).map(|e| e.kept())?;
        match learnt {
            Learnt::Priced(priced) => k.4 = Some(priced),
            Learnt::Ran(work) => k.5 = Some(work),
        }
        let order = Arc::clone(&k.0);
        let k = OWN_PLANS.with(|o| match o.borrow_mut().as_mut() {
            Some(m) => {
                m.insert(*key, k);
                None
            }
            None => Some(k),
        });
        if let Some(k) = k {
            v.put(vec![(*key, k)], &shared.run);
        }
        return Some(order);
    }
    let kept = shared.kept.load();
    let e = kept.get(key)?;
    match learnt {
        Learnt::Priced(priced) => {
            let old = e.priced.lock().replace(priced);
            drop(old);
        }
        Learnt::Ran(work) => e.ran.store(work.to_bits(), std::sync::atomic::Ordering::Relaxed),
    }
    Some(Arc::clone(&e.order))
}

/// What a kept plan's run taught of it (`plans_learnt`).
pub enum Learnt {
    Priced(Arc<Priced>),
    Ran(f64),
}

/// A kept plan: its order, its work per node when searched, when profiling its EXPLAIN, its work over its body's
/// cheapest start (`SEED`) when searched, its last price with the sizes it was priced at (`Priced`), and the work
/// its rule's line did in the engine when it last ran (`ran`, decision 0122), if it has run.
pub type Kept = (Arc<[Step]>, f64, Option<Arc<super::super::profile::RulePlan>>, f64, Option<Arc<Priced>>, Option<f64>);

/// Decision 0122: planning costs no more than running. A search costs about as much as this many rows of the
/// engine's join work (O125 step 07: 0.16 ms a search, 0.74 µs a row of work), so a rule whose line did less work
/// when it last ran, its inputs grown by no more than that allows, keeps its order with no search and no pricing;
/// in a run, a probe is searched again only once its work has paid for its searches. `RERAIL_PLAN_BUDGET=off`
/// plans as before (a measurement aid).
pub const SEARCH_WORK: f64 = 250.0;

pub fn plan_budget() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| !std::env::var("RERAIL_PLAN_BUDGET").is_ok_and(|v| v == "off"))
}

/// How many times an order's work may have grown from sizes `then` to `now`: the product of each size's growth (each
/// at least one row, a shrinking one counted as 1), since a fixed order's work is bounded by the product of what it
/// reads; unbounded where they do not compare.
fn growth(then: &[f64], now: &[f64]) -> f64 {
    if then.len() != now.len() {
        return f64::INFINITY;
    }
    then.iter().zip(now).map(|(a, b)| if *a < 0.0 || *b < 0.0 { if a == b { 1.0 } else { f64::INFINITY } } else { (b.max(1.0) / a.max(1.0)).max(1.0) }).product()
}

/// A run's kept plans, shared by the threads its strata run on (decision 0113): a stratum's job enters them
/// (`enter_plans`). Each stratum plans its own rules, so no two jobs write one key.
/// Within a chunk (Q88), with its view of them: what it plans and learns goes into the view, and is the run's only
/// as the main thread files the chunk (`OrderedPlans`).
#[derive(Clone)]
pub struct SharedPlans {
    pub run: Arc<RunPlans>,
    pub view: Option<Arc<ChunkView>>,
}

impl std::ops::Deref for SharedPlans {
    type Target = RunPlans;
    fn deref(&self) -> &RunPlans {
        &self.run
    }
}

impl SharedPlans {
    /// The plans a planner reads: its chunk's view, else the run's as last published.
    fn now(&self) -> arc_swap::Guard<Arc<Plans>> {
        match &self.view {
            Some(v) => v.kept.load(),
            None => self.run.kept.load(),
        }
    }
}

/// Q88: a chunk plans from the run's plans as filed up to this many chunks before it, never from what a chunk running
/// beside it published: up to `PLAN_WINDOW` evaluate at once (decision 0254: at most 8), so those are filed when it
/// begins, whatever the threads' timing, and its plans are a function of the run's inputs.
pub const PLAN_WINDOW: usize = 8;

/// A chunk's view of the run's plans (Q88): the run's as filed when it began (`OrderedPlans::next_view`), with what it
/// planned and learnt over them, its own entries (`own`), handed back with it (`in_view`).
pub struct ChunkView {
    kept: arc_swap::ArcSwap<Plans>,
    own: parking_lot::Mutex<rustc_hash::FxHashSet<PlanKey>>,
    observed: Option<keeps::SharedObserved>,
    /// The joins' memo as the run's was filed when it began, with its own writes (Q314, `joins::ChunkMemo`).
    memo: Arc<joins::ChunkMemo>,
    /// The planning choices (inline or store, demand) likewise (Q314, `choices::ChunkChoices`).
    choices: Arc<choices::ChunkChoices>,
    /// The run's records its rows write and its planning reads (broken layout facts, orders probed) likewise
    /// (decision 0742, `filed`).
    filed: Arc<rerail_prof::code_rule_dsl::logic::profile::filed::ChunkFiled>,
    /// What it began from: the run's as filed (a chunk's), or its chunk's with the writes of the strata it reads from
    /// (a stratum's, decision 0742 §2).
    begin: Begin,
    /// A stratum's view (decision 0742 §2): its program and its place among the program's strata, and its chunk's.
    stratum: Option<(StratumAt, std::sync::Weak<ChunkView>)>,
    /// A chunk's: its strata's views, and what was planned ahead for each (`Layer::Ahead`), by stratum, made as each
    /// is first asked for.
    strata: parking_lot::Mutex<std::collections::BTreeMap<(StratumAt, Layer), Arc<ChunkView>>>,
    /// A chunk's lines as its strata ran them (decision 0742 §3, `lines_push`): its own, never a chunk's beside it.
    lines: parking_lot::Mutex<Vec<joins::LineRun>>,
}

/// What a view begins from (Q88): the run's plans, observations, joins' memo, choices and filed records as filed.
type Begin = (Arc<Plans>, Option<Arc<keeps::Observed>>, Arc<joins::Memo>, ChoicesAt, rerail_prof::code_rule_dsl::logic::profile::filed::Snapshot);

/// A stratum of a chunk (decision 0742 §2): its program (a hash of its strata) and its place among them.
pub type StratumAt = (u64, u32);

/// A stratum's views of its chunk (decision 0742 §2): the strata loop's, planning ahead for it (its level's seed
/// joins, from the chunk's as it began: whether the loop plans ahead for a stratum depends on whether it has run yet,
/// so what it writes there is read there alone, and not filed), and its own, as it runs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Layer {
    Ahead,
    Ran,
}

impl ChunkView {
    fn begun(begin: Begin, observing: bool, stratum: Option<(StratumAt, std::sync::Weak<ChunkView>)>) -> ChunkView {
        let (plans, observed, memo, chosen, filed) = begin.clone();
        ChunkView {
            kept: arc_swap::ArcSwap::new(plans),
            own: Default::default(),
            observed: observing.then(|| keeps::chunk_observed(observed)),
            memo: joins::chunk_memo(&memo),
            choices: choices::chunk_choices(&chosen),
            filed: rerail_prof::code_rule_dsl::logic::profile::filed::ChunkFiled::new(filed),
            begin,
            stratum,
            strata: Default::default(),
            lines: Default::default(),
        }
    }

    /// Its own plans, by key.
    fn own_plans(&self) -> Vec<(PlanKey, Arc<Entry>)> {
        let kept = self.kept.load();
        let mut own: Vec<(PlanKey, Arc<Entry>)> = self.own.lock().iter().filter_map(|k| kept.get(k).map(|e| (*k, Arc::clone(e)))).collect();
        own.sort_unstable_by_key(|(k, _)| *k);
        own
    }

    /// Decision 0742 §2: the view of `at`'s layer `layer` of this chunk, made the first time it is asked for. Ahead:
    /// the chunk's as it began. Ran: the chunk's as it began, with the writes of the strata of `ancestors` (the strata
    /// it reads from, transitively, of its program: each ran before it, whatever the threads' timing) filed over it
    /// in their order.
    ///
    /// The view is made outside the chunk's lock, which is held only to find the ancestors' views and to file the
    /// new one: made under it, every other stratum of the chunk starting meanwhile waited for the composing (the
    /// 50-file data layer's most contended lock, 1285 of its samples blocked). The views it composes are its
    /// ancestors', each filed before it, so a view made apart is the one made under the lock; where two threads
    /// make one at once, the first filed is kept.
    fn layer(self: &Arc<Self>, at: StratumAt, layer: Layer, ancestors: &[u64]) -> Arc<ChunkView> {
        let from: Vec<Arc<ChunkView>> = {
            let strata = self.strata.lock();
            if let Some(v) = strata.get(&(at, layer)) {
                return Arc::clone(v);
            }
            match layer {
                Layer::Ahead => Vec::new(),
                // Each ancestor's view looked up, in their order: a scan of every stratum before `at` was the 2,730
                // strata of a 317-program pack's edit each walking every earlier one's entry for its few ancestors.
                Layer::Ran => set_bits(ancestors)
                    .take_while(|&s| s < at.1)
                    .filter_map(|s| strata.get(&((at.0, s), Layer::Ran)).map(Arc::clone))
                    .collect(),
            }
        };
        let begin = if from.is_empty() { self.begin.clone() } else { compose(&self.begin, &from) };
        let v = Arc::new(ChunkView::begun(begin, self.observed.is_some(), Some((at, Arc::downgrade(self)))));
        let mut strata = self.strata.lock();
        let kept = strata.entry((at, layer)).or_insert_with(|| {
            strata_counts().fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            v
        });
        Arc::clone(kept)
    }

    /// What it planned, learnt and observed, and its writes: drained, for its filing.
    fn made(&self) -> ChunkPlans {
        let keys: Vec<PlanKey> = {
            let mut keys: Vec<PlanKey> = self.own.lock().drain().collect();
            keys.sort_unstable();
            keys
        };
        let kept = self.kept.load();
        let plans = keys.into_iter().filter_map(|k| kept.get(&k).map(|e| (k, e.kept()))).collect();
        ChunkPlans(plans, self.observed.as_ref().map(keeps::observed_made), joins::ops_of(&self.memo), choices::made_in(&self.choices), Some(Arc::clone(&self.filed)), Vec::new())
    }
}

/// The set bits of `bits`, ascending.
fn set_bits(bits: &[u64]) -> impl Iterator<Item = u32> + '_ {
    bits.iter().enumerate().flat_map(|(w, &word)| {
        let mut rest = word;
        std::iter::from_fn(move || {
            (rest != 0).then(|| {
                let b = rest.trailing_zeros();
                rest &= rest - 1;
                w as u32 * 64 + b
            })
        })
    })
}

/// How many strata's views were made (decision 0742 §2), for the profile's counts.
fn strata_counts() -> &'static std::sync::atomic::AtomicU64 {
    static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    &MADE
}

/// The strata's views made so far (decision 0742 §2).
pub fn strata_views() -> u64 {
    strata_counts().load(std::sync::atomic::Ordering::Relaxed)
}

/// `begin` with the writes of the views `from` filed over it, in their order (decision 0742 §2). Each part no view
/// wrote is shared.
fn compose(begin: &Begin, from: &[Arc<ChunkView>]) -> Begin {
    let (plans, observed, memo, chosen, filed) = begin;
    let mut composed: Option<Plans> = None;
    for v in from {
        let own = v.own_plans();
        if !own.is_empty() {
            composed.get_or_insert_with(|| Plans::clone(plans)).extend(own);
        }
    }
    let plans = composed.map_or_else(|| Arc::clone(plans), Arc::new);
    let observed = observed.as_ref().map(|o| keeps::observed_with(o, &from.iter().filter_map(|v| v.observed.as_ref()).collect::<Vec<_>>()));
    let memo = joins::memo_with(memo, &from.iter().map(|v| &*v.memo).collect::<Vec<_>>());
    let chosen = choices::with_layers(chosen, &from.iter().map(|v| &*v.choices).collect::<Vec<_>>());
    let filed = filed.with(&from.iter().map(|v| &*v.filed).collect::<Vec<_>>());
    (plans, observed, memo, chosen, filed)
}

impl ChunkView {
    /// Takes `plans` as the chunk's own, new entries over the view's.
    fn put(&self, plans: Vec<(PlanKey, Kept)>, run: &RunPlans) {
        if plans.is_empty() {
            return;
        }
        let entries: Vec<(PlanKey, Arc<Entry>)> = plans.into_iter().map(|(k, v)| (k, Entry::of(v))).collect();
        self.own.lock().extend(entries.iter().map(|(k, _)| *k));
        self.kept.rcu(|m| {
            let mut m = Plans::clone(m);
            keep_ran_over(run, &m, &entries);
            m.extend(entries.iter().map(|(k, e)| (*k, Arc::clone(e))));
            m
        });
    }
}

/// Entries put over `m`'s keep what their line did when it last ran where they bring none and their order is the
/// one put over (`with_ran_of`): two jobs' copies of a plan put in turn, the later's planned and not run, kept the
/// earlier's record only where the later came first. On callreal a chunk's main thread put its copy into the view
/// after the job that ran the line had, and the run stored 181 plans whose lines ran as never run.
fn keep_ran_over(run: &RunPlans, m: &Plans, entries: &[(PlanKey, Arc<Entry>)]) {
    for (k, e) in entries {
        if e.ran.load(std::sync::atomic::Ordering::Relaxed) == NOT_RAN && let Some(old) = m.get(k) && same_order(&old.order, &e.order) && !run.forgot(k) {
            e.ran.store(old.ran.load(std::sync::atomic::Ordering::Relaxed), std::sync::atomic::Ordering::Relaxed);
        }
    }
}

/// What a chunk planned, learnt and observed (`in_view`), for the run's in the chunks' order (`OrderedPlans::file`).
/// Its strata's layers last (decision 0742 §2), each as a chunk's, filed after the chunk's own in their order.
#[derive(Default)]
pub struct ChunkPlans(Vec<(PlanKey, Kept)>, Option<keeps::Observed>, Vec<joins::Op>, Vec<([u8; 32], choices::Chosen, bool)>, Option<Arc<rerail_prof::code_rule_dsl::logic::profile::filed::ChunkFiled>>, Vec<ChunkPlans>);

/// Q88: the run's plans and observations as its chunks are filed, in their order. Chunk `n` (from 0) sees them as they
/// were once chunks `0..=n - window` were filed; what it made is the run's when it is filed.
pub struct OrderedPlans {
    run: SharedPlans,
    observed: Option<keeps::SharedObserved>,
    window: usize,
    /// The run's plans, observations and joins' memo once `first + i` chunks were filed, for those a chunk to begin
    /// may see.
    snapshots: std::collections::VecDeque<Begin>,
    first: usize,
    begun: usize,
    filed: usize,
}

impl OrderedPlans {
    /// Over this thread's run's plans: `None` outside a corpus run.
    pub fn begin(window: usize) -> Option<Self> {
        let run = share_plans()?;
        let observed = keeps::share_observed();
        // Decision 0742 §3: the run's plans as entries of the chunks' own, so that what the run learns of a plan in
        // place outside every chunk (its price, the work its line did) is not read by a chunk at its threads' time.
        let plans: Plans = run.kept.load().iter().map(|(k, e)| (*k, Entry::of(e.kept()))).collect();
        let at = (Arc::new(plans), keeps::observed_now(&observed), joins::snapshot(), choices::snapshot(), rerail_prof::code_rule_dsl::logic::profile::filed::snapshot());
        let observed = at.1.is_some().then_some(observed);
        Some(OrderedPlans { run, observed, window: window.max(1), snapshots: [at].into(), first: 0, begun: 0, filed: 0 })
    }

    /// The next chunk's view.
    pub fn next_view(&mut self) -> Arc<ChunkView> {
        let n = self.begun;
        self.begun += 1;
        let at = (n + 1).saturating_sub(self.window);
        assert!(at <= self.filed, "Q88: chunk {n} begins with {} filed, under {at}", self.filed);
        while self.first < at {
            self.snapshots.pop_front();
            self.first += 1;
        }
        Arc::new(ChunkView::begun(self.snapshots[at - self.first].clone(), self.observed.is_some(), None))
    }

    /// Files the next chunk's plans and observations into the run's, in the chunks' order: its own, then its
    /// strata's layers in their order (decision 0742 §2), the run's plans and observations copied once for them all
    /// (filed a layer at a time, each copied them whole: 2.3 s of the 50-file data layer's main thread). Decision 0742
    /// §3: what the chunks after it begin from is what the chunk before it began from, with its writes filed over it:
    /// the run's as it was when the chunks began and the filed chunks' writes, never what the run wrote outside every
    /// chunk meanwhile (a fixpoint beside the chunks, a phase's own run), which lands at its threads' times.
    pub fn file(&mut self, mut made: ChunkPlans) {
        let mut at = self.snapshots.back().expect("the last filed chunks' snapshot").clone();
        let strata = std::mem::take(&mut made.5);
        let layers: Vec<ChunkPlans> = std::iter::once(made).chain(strata).collect();
        // What the chunks after it begin from: the snapshot's plans copied once, each layer's over it in order.
        if layers.iter().any(|l| !l.0.is_empty()) {
            let mut p = Plans::clone(&at.0);
            for l in &layers {
                p.extend(l.0.iter().map(|(k, v)| (*k, Entry::of(v.clone()))));
            }
            at.0 = Arc::new(p);
        }
        let (mut plans, mut observed) = (Vec::new(), Vec::new());
        for ChunkPlans(p, o, ops, chosen, filed, _) in layers {
            at.2 = joins::memo_filed(&at.2, &ops);
            at.3 = choices::with_filed(&at.3, &chosen);
            if let Some(f) = &filed {
                at.4 = at.4.with(&[&**f]);
            }
            plans.push(p);
            observed.extend(o);
            joins::file_ops(ops);
            choices::file(chosen);
            if let Some(f) = filed {
                f.file();
            }
        }
        if let Some(o) = &at.1 {
            at.1 = Some(keeps::observed_filed(o, &observed));
        }
        self.run.publish_layers(plans);
        if let Some(run) = &self.observed {
            keeps::file_observed(run, observed);
        }
        self.filed += 1;
        self.snapshots.push_back(at);
    }

}

/// `f` planning within a chunk's view (Q88): what it plans, learns and observes stays in the view (and the jobs it
/// starts, which enter it), and is handed back with its result for the run's (`OrderedPlans::file`).
pub fn in_view<R>(view: &Arc<ChunkView>, f: impl FnOnce() -> R) -> (R, ChunkPlans) {
    let Some(run) = share_plans() else { return (f(), ChunkPlans::default()) };
    let r = bound_to(&run.run, view, f);
    let mut made = view.made();
    let strata = std::mem::take(&mut *view.strata.lock());
    made.5 = strata.into_iter().filter(|((_, l), _)| *l == Layer::Ran).map(|(_, s)| s.made()).collect();
    (r, made)
}

/// Decision 0742 §2: `f` as stratum `at` of the chunk whose planning runs here, in the stratum's own view
/// (`ChunkView::layer`): the chunk's as it began, with the writes of the strata `ancestors` holds (those it reads from,
/// transitively, each run before it) and what was planned ahead for it, and its own writes apart, the run's when the
/// chunk is filed. So what a stratum reads of the chunk's writes is fixed by the program, whatever the threads ran
/// first or packed together. Outside a chunk, `f` as it is; `RERAIL_CHUNK_SEEN=off`, every stratum in its chunk's view.
pub fn in_stratum_view<R>(at: StratumAt, ancestors: &[u64], f: impl FnOnce() -> R) -> R {
    in_layer(at, Layer::Ran, ancestors, f)
}

/// Decision 0742 §2: `f`, planning ahead for stratum `at` (the strata loop's seed joins of its level, before the strata
/// it reads from may have run): in a view of the chunk's as it began, read there alone, and not filed.
pub fn ahead_of_stratum<R>(at: StratumAt, f: impl FnOnce() -> R) -> R {
    in_layer(at, Layer::Ahead, &[], f)
}

fn in_layer<R>(at: StratumAt, layer: Layer, ancestors: &[u64], f: impl FnOnce() -> R) -> R {
    if !rerail_prof::code_rule_dsl::logic::profile::setting(|| !matches!(std::env::var("RERAIL_CHUNK_SEEN").as_deref(), Ok("off"))) {
        return f();
    }
    let Some(shared) = share_plans() else { return f() };
    let Some(view) = shared.view.as_ref() else { return f() };
    // In a stratum's view already (its own, resumed, or another's): its chunk's makes the layer's.
    let chunk = match &view.stratum {
        Some((_, chunk)) => match chunk.upgrade() {
            Some(c) => c,
            None => return f(),
        },
        None => Arc::clone(view),
    };
    let v = chunk.layer(at, layer, ancestors);
    if Arc::ptr_eq(&v, view) {
        return f();
    }
    bound_to(&shared.run, &v, f)
}

/// `f` with `view` the plans, memo, choices, records and observations this thread and the jobs it starts read and
/// write; what it plans is put into the view as it ends.
fn bound_to<R>(run: &Arc<RunPlans>, view: &Arc<ChunkView>, f: impl FnOnce() -> R) -> R {
    let shared = SharedPlans { run: Arc::clone(run), view: Some(Arc::clone(view)) };
    // The view is the plans its extent binds (its jobs carry it), and its own (`enter_plans`) go back to it.
    {
        // The chunk's plans are the run's context's while `f` runs (and its jobs', which carry the context), and
        // what it plans is put into the view as the job's own end (`enter_plans`), before the binding goes.
        let _bound = rerail_prof::code_rule_dsl::logic::profile::bind(KeptPlans(Some(Box::new(shared.clone()))));
        let _filed = rerail_prof::code_rule_dsl::logic::profile::filed::bind(&view.filed);
        let _plans = enter_plans(Some(shared));
        let _observed_at = view.observed.clone().map(keeps::bind_observed);
        let _observed = view.observed.clone().map(keeps::enter_observed);
        f()
    }
}

/// The planning choices kept in the process, as a chunk begins from them (`choices::snapshot`).
type ChoicesAt = Arc<std::collections::HashMap<[u8; 32], choices::Chosen>>;

/// The planning choices a chunk's planning reads and makes (Q261): its view's, where the run is in one (`in_view`).
pub fn chunk_choices() -> Option<Arc<choices::ChunkChoices>> {
    with_plans(|p| p.and_then(|s| s.view.as_ref()).map(|v| Arc::clone(&v.choices)))
}

/// A kept plan as the run shares it (decision 0301): its order and what its search found of it (work per node,
/// EXPLAIN, gap), fixed until a put replaces them, and what its runs taught (its last price, the work its line did),
/// each a cell of its own written by the last writer. A run's plans are read 1.9 M times over PostHog and get a new
/// order a few hundred times; what changes all the time is what is learnt, and that changes a cell, not the map.
pub struct Entry {
    order: Arc<[Step]>,
    found: arc_swap::ArcSwap<Found>,
    /// Behind a mutex held to swap a pointer: written at every planning hit (330,000 times over PostHog), where an
    /// `ArcSwapOption`'s store settled every loading thread's debts (942 samples of a cold run).
    priced: parking_lot::Mutex<Option<Arc<Priced>>>,
    /// The work its line did, as f64 bits; `NOT_RAN` is none.
    ran: std::sync::atomic::AtomicU64,
}

/// `Entry::ran`'s none: a NaN's bits no run's work has.
const NOT_RAN: u64 = u64::MAX;

/// What a kept plan's search found of it (`Entry::found`).
struct Found {
    per_node: f64,
    /// The profile's account of its search, shared: every lookup of the plan hands it on (3.65 M on cold PostHog).
    explain: Option<Arc<super::super::profile::RulePlan>>,
    gap: f64,
}

impl Entry {
    pub fn of(k: Kept) -> Arc<Entry> {
        let found = arc_swap::ArcSwap::from_pointee(Found { per_node: k.1, explain: k.2, gap: k.3 });
        Arc::new(Entry { order: k.0, found, priced: parking_lot::Mutex::new(k.4), ran: std::sync::atomic::AtomicU64::new(k.5.map_or(NOT_RAN, f64::to_bits)) })
    }

    /// The plan as `Kept`.
    pub fn kept(&self) -> Kept {
        let found = self.found.load();
        let ran = self.ran.load(std::sync::atomic::Ordering::Relaxed);
        (Arc::clone(&self.order), found.per_node, found.explain.clone(), found.gap, self.priced.lock().clone(), (ran != NOT_RAN).then(|| f64::from_bits(ran)))
    }

    /// Takes `k` as this plan's where its order is this one's (else false: a new order is a new entry).
    fn set(&self, k: &Kept) -> bool {
        let same = Arc::ptr_eq(&self.order, &k.0) || *self.order == *k.0;
        if same {
            self.found.store(Arc::new(Found { per_node: k.1, explain: k.2.clone(), gap: k.3 }));
            let old = std::mem::replace(&mut *self.priced.lock(), k.4.clone());
            drop(old);
            // What its line did when it last ran is the line's, not the price's: a put of the same order that
            // brings none keeps it (`plans_forget_ran` clears it, where a search is to be held to no old work).
            if let Some(r) = k.5 {
                self.ran.store(r.to_bits(), std::sync::atomic::Ordering::Relaxed);
            }
        }
        same
    }
}

/// The run's plans by key, as published (`RunPlans::kept`): in shards by the key's hash, each shared, so a
/// publication copies the shards its plans fall in, not every plan (a run publishes on every stratum's entry that
/// planned anew: on 50 files of 317 programs, copying the whole map each time was the run's largest cost).
#[derive(Clone)]
pub struct Plans {
    shards: [Arc<rustc_hash::FxHashMap<PlanKey, Arc<Entry>>>; PLAN_SHARDS],
}

const PLAN_SHARDS: usize = 64;

impl Default for Plans {
    fn default() -> Self {
        Plans { shards: std::array::from_fn(|_| Arc::default()) }
    }
}

impl Plans {
    fn shard(key: &PlanKey) -> usize {
        use std::hash::BuildHasher;
        (rustc_hash::FxBuildHasher.hash_one(key) % PLAN_SHARDS as u64) as usize
    }
    pub fn get(&self, key: &PlanKey) -> Option<&Arc<Entry>> {
        self.shards[Self::shard(key)].get(key)
    }
    pub fn iter(&self) -> impl Iterator<Item = (&PlanKey, &Arc<Entry>)> {
        self.shards.iter().flat_map(|m| m.iter())
    }
    /// Adds `entries`, copying each shard they fall in once (while an earlier map shares it).
    fn extend(&mut self, entries: impl IntoIterator<Item = (PlanKey, Arc<Entry>)>) {
        for (k, e) in entries {
            Arc::make_mut(&mut self.shards[Self::shard(&k)]).insert(k, e);
        }
    }
}

impl FromIterator<(PlanKey, Arc<Entry>)> for Plans {
    fn from_iter<I: IntoIterator<Item = (PlanKey, Arc<Entry>)>>(entries: I) -> Self {
        let mut plans = Plans::default();
        plans.extend(entries);
        plans
    }
}

/// A run's plans: those it made or took (`kept`), and those the store kept from earlier processes (`stored`,
/// decision 0116 step 2), taken into `kept` when a rule is first planned. Decision 0301: each part shared as it is
/// used. `kept` is read with no lock (RCU: an immutable map, a new one published for new plans), its entries'
/// learning in cells; the lines run and the keys planned are collected apart, under locks no planner reads under.
pub struct RunPlans {
    pub kept: arc_swap::ArcSwap<Plans>,
    stored: arc_swap::ArcSwap<StoredPlans>,
    /// The lines run since the last critical path (decision 0203 §4): each stratum's sent as it ran (no lock),
    /// received only by `lines_take`.
    lines: (std::sync::mpsc::Sender<Vec<joins::LineRun>>, parking_lot::Mutex<std::sync::mpsc::Receiver<Vec<joins::LineRun>>>),
    /// The keys planned in this run (profiled), for the profile's account of the planning budget's misses: the run's,
    /// shared with its jobs as the plans are.
    planned_now: parking_lot::Mutex<rustc_hash::FxHashSet<PlanKey>>,
    /// The lines that ran in this run, by key, with the order their plan held (`plans_learnt`), or none where their
    /// work was cleared since (`plans_forget_ran`): a put that brings no work keeps the work of the order it puts
    /// over unless cleared (`with_ran_of`, `keep_ran_over`), and the plans stored hold the work of each line run
    /// (`plans_to_store` panics where one does not).
    ran: parking_lot::Mutex<rustc_hash::FxHashMap<PlanKey, Option<Arc<[Step]>>>>,
    /// The last order kept for each rule line (its body and delta, `line_key`), whatever component solved it: a line
    /// seen first under another key, or a maintenance rule of a rule planned before, starts from it (decision 0258).
    /// A session's, carried between its runs with its plans.
    pub orders: arc_swap::ArcSwap<rustc_hash::FxHashMap<u128, Arc<[Step]>>>,
    /// The prepared plans of the versions planned (decision 0361 step 5, Q228): the store's, read with the kept
    /// plans, and those this run made, by the version's identity; and whether it made any.
    prepared: arc_swap::ArcSwap<prepared::ByVersion>,
    prepared_new: std::sync::atomic::AtomicBool,
    /// The analyses of the versions the run asked them of (`kept_analyses`, t33 K4): the store's, read with the kept
    /// plans, and those this run made, by key; and whether it made any.
    analyses: arc_swap::ArcSwap<super::kept_analyses::ByVersion>,
    analyses_new: std::sync::atomic::AtomicBool,
    /// The lines this run found heavy while they ran their prepared plan: searched from then on (`prepared_heavy`).
    prepared_searched: parking_lot::Mutex<HashSet<u128>>,
    /// The store's kept plans, prepared plans and analyses (and its join notes), not yet read (t33 K4): read where the
    /// run first asks for one (`settle`), or before its first wave where a wave may plan (decision 0104). A run that
    /// plans nothing (every file a memo hit, its cross part quiet) reads none of them.
    pending: parking_lot::Mutex<Option<Box<dyn FnOnce() -> Stored + Send>>>,
    pending_any: std::sync::atomic::AtomicBool,
    /// The store's analyses, not yet read: apart from the plans, as a run that plans nothing asks for some.
    pending_analyses: parking_lot::Mutex<Option<Box<dyn FnOnce() -> super::kept_analyses::ByVersion + Send>>>,
    pending_analyses_any: std::sync::atomic::AtomicBool,
}

/// What the store kept for a run's planning (`RunPlans::defer`): its plans and the versions' prepared plans.
pub type Stored = (StoredPlans, prepared::ByVersion);
/// The read of the store's analyses (`RunPlans::defer`).
pub type StoredAnalyses = Box<dyn FnOnce() -> super::kept_analyses::ByVersion + Send>;

impl Default for RunPlans {
    fn default() -> Self {
        RunPlans::new(Default::default(), Default::default(), Default::default())
    }
}

/// Decision 0258: a line's key apart from what solves it: its body and its delta.
#[doc(hidden)]
pub fn line_key(b: &Body<'_>, first: Option<usize>) -> u128 {
    super::super::derived::digest(|d| {
        d.str("line");
        d.u64(b.key() as u64);
        d.u64((b.key() >> 64) as u64);
        d.u64(first.map_or(u64::MAX, |f| f as u64));
    })
}

/// The order last kept for line `line` (`RunPlans::orders`).
fn orders_get(line: u128) -> Option<Arc<[Step]>> {
    with_plans(|p| p.and_then(|s| s.orders.load().get(&line).cloned()))
}

/// Keeps `order` as line `line`'s last (`RunPlans::orders`).
fn orders_put(line: u128, order: &[Step]) {
    with_plans(|p| {
        if let Some(s) = p.as_ref() {
            let order: Arc<[Step]> = order.into();
            s.orders.rcu(|o| {
                let mut o = rustc_hash::FxHashMap::clone(o);
                o.insert(line, Arc::clone(&order));
                o
            });
        }
    });
}

/// Decision 0258: a line seen first starts from an order kept before (its own under another key, or its source
/// rule's), under `RERAIL_SOURCE_ORDERS=on`. Off by default: measured, it costs more planning than it saves (finding
/// the order is most of it, and greedy-first already takes a cheap order under a search's cost), for the same plans.
fn source_orders() -> bool {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_SOURCE_ORDERS").is_ok_and(|v| v == "on"))
}

/// Whether `key` was planned in this thread's run (`RunPlans::planned_now`).
fn planned_now(key: &PlanKey) -> bool {
    OWN_PLANNED.with(|o| o.borrow().as_ref().is_some_and(|o| o.contains(key)))
        || with_plans(|p| p.is_some_and(|s| s.planned_now.lock().contains(key)))
}

/// Notes `key` as planned in this run (`planned_now`): in this thread's job's set, else the run's.
fn note_planned(key: PlanKey) {
    let key = OWN_PLANNED.with(|o| match o.borrow_mut().as_mut() {
        Some(o) => {
            o.insert(key);
            None
        }
        None => Some(key),
    });
    if let Some(key) = key {
        with_plans(|p| {
            if let Some(s) = p.as_ref() {
                s.planned_now.lock().insert(key);
            }
        });
    }
}

impl RunPlans {
    /// Whether `key`'s line's work was cleared in this run, and has not run since (`plans_forget_ran`).
    fn forgot(&self, key: &PlanKey) -> bool {
        matches!(self.ran.lock().get(key), Some(None))
    }

    pub fn new(kept: rustc_hash::FxHashMap<PlanKey, Kept>, orders: rustc_hash::FxHashMap<u128, Arc<[Step]>>, stored: Arc<StoredPlans>) -> Self {
        RunPlans {
            kept: arc_swap::ArcSwap::from_pointee(kept.into_iter().map(|(k, v)| (k, Entry::of(v))).collect()),
            stored: arc_swap::ArcSwap::new(stored),
            lines: {
                let (tx, rx) = std::sync::mpsc::channel();
                (tx, parking_lot::Mutex::new(rx))
            },
            planned_now: Default::default(),
            ran: Default::default(),
            orders: arc_swap::ArcSwap::from_pointee(orders),
            prepared: Default::default(),
            prepared_new: Default::default(),
            analyses: Default::default(),
            analyses_new: Default::default(),
            prepared_searched: Default::default(),
            pending: Default::default(),
            pending_any: Default::default(),
            pending_analyses: Default::default(),
            pending_analyses_any: Default::default(),
        }
    }

    /// The store's plans, read by `read` where the run first asks for them (`settle`), and its analyses by `analyses`
    /// where it first asks for one (`settle_analyses`).
    pub fn defer(&self, read: Box<dyn FnOnce() -> Stored + Send>, analyses: StoredAnalyses) {
        *self.pending.lock() = Some(read);
        self.pending_any.store(true, std::sync::atomic::Ordering::Release);
        *self.pending_analyses.lock() = Some(analyses);
        self.pending_analyses_any.store(true, std::sync::atomic::Ordering::Release);
    }

    /// The store's analyses, read now where they are not yet (`defer`).
    pub fn settle_analyses(&self) {
        if !self.pending_analyses_any.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let mut pending = self.pending_analyses.lock();
        if let Some(read) = pending.take() {
            self.analyses.store(Arc::new(read()));
            self.pending_analyses_any.store(false, std::sync::atomic::Ordering::Release);
        }
    }

    /// The store's plans, read now where they are not yet (`defer`): once, under the lock, so a thread that asks while
    /// another reads them waits for them.
    pub fn settle(&self) {
        if !self.pending_any.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        let mut pending = self.pending.lock();
        if let Some(read) = pending.take() {
            // The store's plans live through the run: read into the thread's long-lived room (decision 0342 amended).
            let (plans, ready) = rerail_blocks::maps::long(read);
            self.stored.store(Arc::new(plans));
            self.prepared.store(Arc::new(ready));
            self.pending_any.store(false, std::sync::atomic::Ordering::Release);
        }
    }

    /// Tests: plans with `stored` as the store's.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn with_stored(stored: Arc<StoredPlans>) -> Self {
        RunPlans::new(Default::default(), Default::default(), stored)
    }

    /// Publishes `plans`, new keys or new orders (decision 0301): a new map, the old one's entries shared.
    fn publish(&self, plans: Vec<(PlanKey, Kept)>) {
        self.publish_layers(vec![plans]);
    }

    /// Publishes `layers`' plans, each over the ones before it, as their publishing one at a time would, the run's
    /// copied once.
    fn publish_layers(&self, layers: Vec<Vec<(PlanKey, Kept)>>) {
        let layers: Vec<Vec<(PlanKey, Arc<Entry>)>> = layers.into_iter().filter(|p| !p.is_empty()).map(|p| p.into_iter().map(|(k, v)| (k, Entry::of(v))).collect()).collect();
        if layers.is_empty() {
            return;
        }
        for entries in &layers {
            run_counts().published[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            run_counts().published[1].fetch_add(entries.len() as u64, std::sync::atomic::Ordering::Relaxed);
        }
        self.kept.rcu(|m| {
            let mut m = Plans::clone(m);
            for entries in &layers {
                keep_ran_over(self, &m, entries);
                m.extend(entries.iter().map(|(k, e)| (*k, Arc::clone(e))));
            }
            m
        });
    }

    /// The run's plans as `Kept`, and its orders: a session keeps them for its next run.
    pub fn into_kept(self) -> (rustc_hash::FxHashMap<PlanKey, Kept>, rustc_hash::FxHashMap<u128, Arc<[Step]>>) {
        let kept = self.kept.load().iter().map(|(k, e)| (*k, e.kept())).collect();
        (kept, rustc_hash::FxHashMap::clone(&self.orders.load()))
    }

    /// The plan the store kept for `key` at the scale of `nodes`, else at the nearest scale stored (O-replan-churn:
    /// an edit's chunk and the cross part are a bucket or two apart, and a plan of the other's is re-priced before
    /// it is kept, so a plan from another scale is a better start than a search from nothing).
    fn stored_near(&self, key: &PlanKey, len: usize, nodes: f64) -> Option<Kept> {
        let at = scale(nodes);
        self.settle();
        let stored = self.stored.load();
        let found = (0..=12u8).find_map(|d| {
            [at.checked_sub(d), at.checked_add(d)].into_iter().flatten().find_map(|s| stored.get(&(*key, s)))
        })?;
        found.kept(len)
    }

    /// The plan kept for `key`: the run's, else the store's at the scale of `nodes` or the nearest stored, its steps
    /// taken from `body` by position (the key digests the body, so its literals are the planned ones).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn find(&self, key: &PlanKey, len: usize, nodes: f64) -> Option<Kept> {
        if let Some(e) = self.kept.load().get(key) {
            return Some(e.kept());
        }
        let k = self.stored_near(key, len, nodes)?;
        self.publish(vec![(*key, k.clone())]);
        Some(k)
    }
}

/// A kept plan as the store keeps it across processes (decision 0116 step 2): `Kept` without its literals (they
/// are the body's, by position) or its EXPLAIN. Plans are kept per prepared program, under the engine's build.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredPlan {
    order: Vec<StoredStep>,
    per_node: f64,
    gap: f64,
    /// The last price: the sizes it read, its order, work and rows.
    priced: Option<(Vector<f64>, Vec<StoredStep>, f64, f64)>,
    /// The work its rule's line did when it last ran (decision 0122), kept with a price: a new process's planning
    /// budget reads it as a session's does.
    ran: Option<f64>,
}

/// The plans the store keeps for a prepared program, by plan key and the scale they were priced at (`scale`): an
/// edit's run plans its edited file's part at that file's scale, and a full run at the corpus's, and each keeps its
/// own (a plan priced over 20 files is not near one priced over one, so each would search the other's again).
pub type StoredPlans = rustc_hash::FxHashMap<(PlanKey, u8), StoredPlan>;

/// A scale's bucket: the corpus's nodes, by powers of 4.
pub fn scale(nodes: f64) -> u8 {
    (nodes.max(1.0).log2() / 2.0) as u8
}

impl StoredPlan {
    /// Whether `other` need not be written over this one: the same but for the work its line last ran (`ran`), where
    /// that is within 2x (the budget compares it with a search's cost, so an edit's few rows more or less are the
    /// same answer, and every plan is not written again each run).
    pub fn same(&self, other: &StoredPlan) -> bool {
        let ran = match (self.ran, other.ran) {
            (None, None) => true,
            (Some(a), Some(b)) => a.max(1.0) <= 2.0 * b.max(1.0) && b.max(1.0) <= 2.0 * a.max(1.0),
            _ => false,
        };
        ran && self.order == other.order && self.per_node == other.per_node && self.gap == other.gap && self.priced == other.priced
    }

    pub fn of(k: &Kept) -> Option<StoredPlan> {
        let steps = |order: &[Step]| order.iter().map(|s| Some((u16::try_from(s.at).ok().filter(|&a| a < 1 << 14)?, s.mode))).collect::<Option<Vec<_>>>();
        let priced = match &k.4 {
            Some(p) => Some((p.sizes.clone(), steps(&p.got.0.0)?, p.got.0.1, p.got.0.2)),
            None => None,
        };
        Some(StoredPlan { order: steps(&k.0)?, per_node: k.1, gap: k.3, ran: k.5.filter(|_| priced.is_some()), priced })
    }

    pub fn kept(&self, len: usize) -> Option<Kept> {
        let steps = |order: &[StoredStep]| order.iter().map(|&(at, mode)| (usize::from(at) < len).then_some(Step { at: at.into(), mode })).collect::<Option<Vec<_>>>();
        let priced = match &self.priced {
            Some((sizes, order, work, rows)) => Some(Arc::new(Priced { sizes: sizes.clone(), got: ((steps(order)?, *work, *rows), None) })),
            None => None,
        };
        Some((steps(&self.order)?.into(), self.per_node, None, self.gap, priced, self.ran))
    }

    /// As integers, one row per plan: `[key high, key low, scale, per node, gap, steps, the steps four to an
    /// integer, then when priced: work, rows, sizes, the sizes, steps, the steps, and when it ran: its work]` (floats
    /// by their bits; a row without the last reads as not run).
    pub fn row((key, scale): (PlanKey, u8), p: &StoredPlan) -> Vector<i64> {
        let mut row = rerail_blocks::vector![(key >> 64) as i64, key as i64, i64::from(scale), p.per_node.to_bits() as i64, p.gap.to_bits() as i64];
        let steps = |row: &mut Vector<i64>, order: &[StoredStep]| {
            row.push(order.len() as i64);
            for four in order.chunks(4) {
                let mut x = 0u64;
                for (i, &(at, mode)) in four.iter().enumerate() {
                    let m = match mode { None => 0u64, Some(Mode::Range) => 1, Some(Mode::Climb) => 2, Some(Mode::Descend) => 3 };
                    x |= (u64::from(at) << 2 | m) << (16 * i);
                }
                row.push(x as i64);
            }
        };
        steps(&mut row, &p.order);
        if let Some((sizes, order, work, rows)) = &p.priced {
            row.push(work.to_bits() as i64);
            row.push(rows.to_bits() as i64);
            row.push(sizes.len() as i64);
            row.extend(sizes.iter().map(|s| s.to_bits() as i64));
            steps(&mut row, order);
            if let Some(ran) = p.ran {
                row.push(ran.to_bits() as i64);
            }
        }
        row
    }

    /// A row `row` made, or `None` where it is not one.
    pub fn of_row(row: &[i64]) -> Option<((PlanKey, u8), StoredPlan)> {
        let mut at = row.iter().copied();
        let mut next = || at.next();
        let key = ((next()? as u64 as u128) << 64 | next()? as u64 as u128, u8::try_from(next()?).ok()?);
        let (per_node, gap) = (f64::from_bits(next()? as u64), f64::from_bits(next()? as u64));
        let steps = |next: &mut dyn FnMut() -> Option<i64>| -> Option<Vec<StoredStep>> {
            let n = usize::try_from(next()?).ok()?;
            let mut out = Vec::with_capacity(n.min(1 << 10));
            while out.len() < n {
                let x = next()? as u64;
                for i in 0..4.min(n - out.len()) {
                    let v = (x >> (16 * i)) & 0xffff;
                    let mode = match v & 3 { 0 => None, 1 => Some(Mode::Range), 2 => Some(Mode::Climb), _ => Some(Mode::Descend) };
                    out.push(((v >> 2) as u16, mode));
                }
            }
            Some(out)
        };
        let order = steps(&mut next)?;
        let (priced, ran) = match next() {
            None => (None, None),
            Some(work) => {
                let rows = f64::from_bits(next()? as u64);
                let n = usize::try_from(next()?).ok()?;
                let sizes = (0..n).map(|_| next().map(|b| f64::from_bits(b as u64))).collect::<Option<Vector<_>>>()?;
                let order = steps(&mut next)?;
                (Some((sizes, order, f64::from_bits(work as u64), rows)), next().map(|b| f64::from_bits(b as u64)))
            }
        };
        Some((key, StoredPlan { order, per_node, gap, priced, ran }))
    }
}

/// Gives this thread's run the plans the store kept (`plan::choices`, before the run's first wave).
pub fn take_stored_plans(stored: Arc<StoredPlans>) {
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.stored.store(stored);
        }
    });
}

/// Whether this thread runs with kept plans (`KeptPlans`): only then are prepared plans read from or kept for the store.
#[doc(hidden)]
/// Whether this thread's run searches line `line` rather than take its prepared plan: it ran heavy (`prepared_heavy`).
pub fn prepared_searched(line: u128) -> bool {
    with_plans(|p| p.is_some_and(|p| p.prepared_searched.lock().contains(&line)))
}

pub fn run_holds_plans() -> bool {
    with_plans(|p| p.is_some())
}

/// The prepared plans the store kept of the version whose identity is `id` (Q228).
#[doc(hidden)]
pub fn prepared_stored(id: &[u8; 32]) -> Option<Arc<prepared::Prepared>> {
    with_plans(|p| p.and_then(|p| {
        p.settle();
        p.prepared.load().get(id).cloned()
    }))
}

/// Keeps `made`, the prepared plans this run made of the version whose identity is `id`, for the store. A version
/// with no prepared line is held but not new: the store keeps a row a line (`prepared::store_rows`), so it has none
/// of it, and every run makes it again; counted new, a warm run gathered a write of the kept plans as read
/// (`the_run_after_a_cold_one_writes_nothing`, Q243).
#[doc(hidden)]
pub fn prepared_made(id: [u8; 32], made: Arc<prepared::Prepared>) {
    let new = !made.0.is_empty();
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.settle();
            p.prepared.rcu(|m| {
                let mut m = prepared::ByVersion::clone(m);
                m.insert(id, Arc::clone(&made));
                m
            });
            if new {
                p.prepared_new.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
    });
}

/// This thread's run reads the store's plans with `read` where it first asks for them (`RunPlans::defer`).
pub fn defer_stored(read: Box<dyn FnOnce() -> Stored + Send>, analyses: StoredAnalyses) {
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.defer(read, analyses);
        }
    });
}

/// This thread's run's store plans, read now where they are not yet: before a wave that may plan (decision 0104).
pub fn settle_stored() {
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.settle();
            p.settle_analyses();
        }
    });
}

/// This thread's run's store plans, read now where they are not yet and the run kept a plan: what it writes (its plans,
/// the join notes its lines made) is merged with them.
pub fn settle_if_planned() {
    with_plans(|p| {
        if let Some(p) = p.as_ref()
            && p.kept.load().iter().next().is_some()
        {
            p.settle();
        }
    });
}

/// Gives this thread's run the prepared plans the store kept (with `take_stored_plans`).
pub fn take_stored_prepared(stored: prepared::ByVersion) {
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.prepared.store(Arc::new(stored));
        }
    });
}

/// This thread's run's prepared plans for the store, the stored with the made: `None` where it made none.
pub fn prepared_to_store() -> Option<Arc<prepared::ByVersion>> {
    with_plans(|p| p.filter(|p| p.prepared_new.load(std::sync::atomic::Ordering::Relaxed)).map(|p| p.prepared.load_full()))
}

/// The rows the store kept of the analysis `key` names (`kept_analyses`).
#[doc(hidden)]
pub fn analysis_stored(key: &super::kept_analyses::Key) -> Option<Arc<Vec<super::super::program_image::manager::Row>>> {
    with_plans(|p| p.and_then(|p| {
        p.settle_analyses();
        p.analyses.load().get(key).cloned()
    }))
}

/// Keeps `rows`, the analysis `key` names as this run made it, for the store.
#[doc(hidden)]
pub fn analysis_made(key: super::kept_analyses::Key, rows: Arc<Vec<super::super::program_image::manager::Row>>) {
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.settle_analyses();
            p.analyses.rcu(|m| {
                let mut m = super::kept_analyses::ByVersion::clone(m);
                m.insert(key.clone(), Arc::clone(&rows));
                m
            });
            p.analyses_new.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    });
}

/// Gives this thread's run the analyses the store kept (with `take_stored_plans`).
pub fn take_stored_analyses(stored: super::kept_analyses::ByVersion) {
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            p.analyses.store(Arc::new(stored));
        }
    });
}

/// This thread's run's kept analyses for the store, the stored with the made: `None` where it made none.
pub fn analyses_to_store() -> Option<Arc<super::kept_analyses::ByVersion>> {
    with_plans(|p| p.filter(|p| p.analyses_new.load(std::sync::atomic::Ordering::Relaxed)).map(|p| p.analyses.load_full()))
}

/// The kept analyses held for this thread's run, as read and made.
pub fn analyses_held() -> Arc<super::kept_analyses::ByVersion> {
    with_plans(|p| p.map(|p| {
        p.settle_analyses();
        p.analyses.load_full()
    }).unwrap_or_default())
}

/// The prepared plans held for this thread's run, as read and made.
pub fn prepared_held() -> Arc<prepared::ByVersion> {
    with_plans(|p| p.map(|p| {
        p.settle();
        p.prepared.load_full()
    }).unwrap_or_default())
}

/// This thread's run's plans for the store: the stored ones with the run's over them, or `None` where the run
/// changed none.
pub fn plans_to_store() -> Option<StoredPlans> {
    let plans = with_plans(|p| p.cloned())?;
    // A run that kept no plan changes none: the store's are not read for it.
    plans.kept.load().iter().next()?;
    plans.settle();
    let (kept, stored) = (plans.kept.load(), plans.stored.load());
    // A line that ran in this run has its work in the plan stored, where the plan holds the order it ran (an edit
    // priced each line again as "never ran" where it did not, decision 0122).
    for (key, order) in plans.ran.lock().iter() {
        let Some(order) = order else { continue };
        if let Some(e) = kept.get(key) && e.priced.lock().is_some() && same_order(&e.order, order) {
            assert!(e.ran.load(std::sync::atomic::Ordering::Relaxed) != NOT_RAN, "plan {key:032x}: its line ran in this run, and its plan is stored as never run");
        }
    }
    let mut out: Option<StoredPlans> = None;
    for (key, e) in kept.iter() {
        let k = &e.kept();
        // Its scale is the nodes its last price read (`read_sizes` and `live_sizes` start with them): a plan never
        // priced is not kept.
        let Some(nodes) = k.4.as_ref().and_then(|p| p.sizes.first().copied()) else { continue };
        let Some(s) = StoredPlan::of(k) else { continue };
        let key = (*key, scale(nodes));
        if !stored.get(&key).is_some_and(|t| t.same(&s)) {
            out.get_or_insert_with(|| StoredPlans::clone(&stored)).insert(key, s);
        }
    }
    out
}

/// `RERAIL_JOIN_LINES=FILE` (a measurement aid): each line that ran a search's work or more, appended as it ends,
/// tab-separated: its stratum, its delta, its order (literal positions), its rows of work, its price for the rows it
/// read, its wall seconds, its plan key, each step's bindings in and out (`in/out`, by step, in the order run) and
/// its rule.
/// The run's own (opened once a run, decision 0442).
pub fn line_log() -> Option<std::sync::Arc<parking_lot::Mutex<std::fs::File>>> {
    crate::code_rule_dsl::logic::run::setting(|| {
        let p = std::env::var_os("RERAIL_JOIN_LINES")?;
        std::fs::OpenOptions::new().create(true).append(true).open(p).ok().map(|f| std::sync::Arc::new(parking_lot::Mutex::new(f)))
    })
}

/// The chunk a view is of: a stratum's view's chunk, else the view itself.
fn chunk_of(view: &Arc<ChunkView>) -> Arc<ChunkView> {
    view.stratum.as_ref().and_then(|(_, c)| c.upgrade()).unwrap_or_else(|| Arc::clone(view))
}

/// Adds a stratum's lines as they ran to the run's (decision 0203 §4): sent to its log (decision 0301: a channel,
/// whose sends take no lock, that only `lines_take` reads). Decision 0742 §3: in a chunk, to the chunk's own: one log
/// for the run had a chunk's critical path take the lines of the chunks that ran beside it, by the threads' timing.
pub fn lines_push(runs: Vec<joins::LineRun>) {
    if runs.is_empty() {
        return;
    }
    with_plans(|p| {
        if let Some(p) = p.as_ref() {
            match &p.view {
                Some(v) => chunk_of(v).lines.lock().extend(runs),
                None => {
                    let _ = p.lines.0.send(runs);
                }
            }
        }
    });
}

/// The lines run since the last call: in a chunk, the chunk's.
pub fn lines_take() -> Vec<joins::LineRun> {
    with_plans(|p| {
        p.map(|p| match &p.view {
            Some(v) => std::mem::take(&mut *chunk_of(v).lines.lock()),
            None => p.lines.1.lock().try_iter().flatten().collect(),
        })
        .unwrap_or_default()
    })
}

/// The plans the store kept for this thread's run, as read (the join memo's write, where no plan changed).
pub fn stored_plans() -> Option<StoredPlans> {
    with_plans(|p| p.map(|p| {
        p.settle();
        StoredPlans::clone(&p.stored.load())
    }))
}

/// This thread's kept plans, for a job on another thread to enter.
fn share_plans() -> Option<SharedPlans> {
    with_plans(|p| p.cloned())
}

/// While the guard lives, this thread's job plans into plans of its own (`OWN_PLANS`: new keys and new orders),
/// published into the run's (`plans`, the job's caller's, `share_plans`) as it ends, its keys planned handed on then
/// too. The run's plans themselves are in the run's context, which the job's run carries.
fn enter_plans(plans: Option<SharedPlans>) -> impl Drop {
    type Own = (Option<rustc_hash::FxHashMap<PlanKey, Kept>>, Option<rustc_hash::FxHashSet<PlanKey>>);
    struct Entered(Option<SharedPlans>, Own);
    impl Drop for Entered {
        fn drop(&mut self) {
            let own = OWN_PLANS.with(|o| std::mem::replace(&mut *o.borrow_mut(), self.1.0.take()));
            let planned = OWN_PLANNED.with(|o| std::mem::replace(&mut *o.borrow_mut(), self.1.1.take()));
            let Some(shared) = self.0.take() else { return };
            // In a chunk's view (Q88), the job's plans are the chunk's own, its entries.
            if let Some(v) = &shared.view {
                let mut own: Vec<(PlanKey, Kept)> = own.into_iter().flatten().collect();
                own.sort_unstable_by_key(|(k, _)| *k);
                v.put(own, &shared);
                if let Some(planned) = planned.filter(|p| !p.is_empty()) {
                    shared.planned_now.lock().extend(planned);
                }
                return;
            }
            // Decision 0301: the job's plans whose order the run holds go to their entries' cells; the others, new
            // keys or new orders, are published together.
            let new: Vec<(PlanKey, Kept)> = {
                let kept = shared.kept.load();
                own.into_iter().flatten().filter(|(k, v)| !kept.get(k).is_some_and(|e| e.set(v))).collect()
            };
            shared.publish(new);
            if let Some(planned) = planned.filter(|p| !p.is_empty()) {
                shared.planned_now.lock().extend(planned);
            }
        }
    }
    let own = plans.is_some().then(rustc_hash::FxHashMap::default);
    let planned = plans.is_some().then(rustc_hash::FxHashSet::default);
    Entered(
        plans,
        (
            OWN_PLANS.with(|o| std::mem::replace(&mut *o.borrow_mut(), own)),
            OWN_PLANNED.with(|o| std::mem::replace(&mut *o.borrow_mut(), planned)),
        ),
    )
}

/// A kept plan's last price: the corpus's nodes and the rows of each relation its body reads when priced, and the
/// price. A price reads statistics only; while no size moved over `PRICE_DRIFT` times it is taken as it is, not
/// worked out again (decision 0090 step 5: a session's run re-priced 7,400 kept plans, two thirds of its CPU).
pub struct Priced {
    pub sizes: Vector<f64>,
    pub got: (Plan, Option<super::super::profile::RulePlan>),
}

/// How far a size may move before a kept price is worked out again (the cost model's, which setfix's waves read too).
pub use super::super::costs::PRICE_DRIFT;

/// Whether sizes `now` are within `PRICE_DRIFT` of `then`, each counted as at least one row.
/// Whether a kept plan's distributions (`live_sizes` after its cardinalities) are near this pricing's, at another
/// scale: an entry is near as it was (a column of few values, as `kind`'s) or in proportion to the nodes (a column
/// of node ids, whose distinct values grow with the corpus). The last `literals` entries, a bit per literal, are
/// compared as they are. A rule planned for a chunk of 22,146 nodes and for the cross part's 61,997 compared its
/// distributions as they were, so each scale replanned what the other kept, every run (O-replan-churn).
pub fn near_distributions(then: &[f64], now: &[f64], scale: f64, literals: usize) -> bool {
    let bits = then.len().saturating_sub(literals);
    then.len() == now.len()
        && then.iter().zip(now).enumerate().all(|(i, (a, b))| {
            let one = |a: f64| near(&[a], &[*b]);
            one(*a) || (i < bits && *a > 0.0 && *b > 0.0 && one(a * scale))
        })
}

pub fn near(then: &[f64], now: &[f64]) -> bool {
    then.len() == now.len()
        && then.iter().zip(now).all(|(a, b)| {
            // Negative signatures distinguish unknown and proven-empty constant postings.
            if *a < 0.0 || *b < 0.0 { return a == b; }
            // An empty relation is not near a filled one: a plan priced where it was empty takes any cross product
            // after it as free (`text` crossed after an empty `rr_ast_5_1`: 6,240 -> 115M rows when it held one).
            if (*a == 0.0) != (*b == 0.0) { return false; }
            let (a, b) = (a.max(1.0), b.max(1.0));
            a <= b * PRICE_DRIFT && b <= a * PRICE_DRIFT
        })
}

/// Whether a plan is explained step by step whether or not the run is profiled (`explaining`): the choice of what a
/// relation keeps re-prices each step of its plans (decision 0099).
#[derive(Clone, Copy, Default)]
struct ExplainAlways(bool);

/// Plans explained step by step, `on` or not, while the guard lives.
pub fn explaining(on: bool) -> rerail_prof::code_rule_dsl::logic::profile::Bound {
    rerail_prof::code_rule_dsl::logic::profile::bind(ExplainAlways(on))
}

/// Bound while a plan's record is made for its steps' rows alone (`Model::plan_rule_step_rows`).
#[derive(Clone, Copy, Default)]
struct StepRows(bool);

/// Bound while the planner reads its statistics skewed (`Model::plan_inner`, `RERAIL_STATS_SKEW`).
#[derive(Clone, Copy, Default)]
struct Skewing(bool);

/// Carries the run's kept plans and the planner's settings to a job on another thread (`run_state`): the plans are
/// shared (what the job plans is taken into them as it ends, `enter_plans`), the settings copied.
pub fn carried(c: &mut super::super::run_state::Capture) {
    c.part(&["OWN_PLANS", "OWN_PLANNED"], super::super::run_state::Shared(share_plans(), enter_plans));
}

/// `RERAIL_STATS_SKEW=f[:seed]`: the largest factor a statistic is skewed by, and the seed of the factors.
fn skew_setting() -> Option<(f64, u64)> {
    rerail_prof::code_rule_dsl::logic::profile::setting(|| {
        let v = std::env::var("RERAIL_STATS_SKEW").ok()?;
        let (f, seed) = v.split_once(':').map_or((v.as_str(), "0"), |(a, b)| (a, b));
        Some((f.parse().ok()?, seed.parse().ok()?))
    })
}

/// The factor statistic `what` of column `c` of `rel` is skewed by while skewing: fixed per (seed, rel, c, what),
/// log-uniform in [1/f, f]; 1 otherwise.
fn skew(rel: &str, c: usize, what: u64) -> f64 {
    let Some((f, seed)) = skew_setting().filter(|_| rerail_prof::code_rule_dsl::logic::profile::bound::<Skewing>().0) else { return 1.0 };
    let mut h = seed ^ (what << 56) ^ (c as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for b in rel.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
    }
    h ^= h >> 31;
    h = h.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h ^= h >> 29;
    let u = (h >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0;
    (u * f.ln()).exp()
}

/// A rule body in plan order, its estimated work and its estimated output rows.
pub type Plan = (Vec<Step>, f64, f64);

impl Model {
    /// The logical key and scalar analysis (`analysis`) of `v`, the program this model plans, made the first time
    /// it is asked for.
    pub fn analysis(&self, v: &Version) -> std::sync::Arc<super::super::analysis::ProgramAnalysis> {
        std::sync::Arc::clone(self.analysis.get_or_init(|| {
            let _analysis = super::super::profile::span(|| "logical key and scalar analysis".into());
            let analysis = program_analysis(v);
            let _explain = super::super::profile::span(|| "explain analysis".into());
            analysis.explain();
            analysis
        }))
    }

    /// `analysis` of program `p`.
    pub fn analysis_of(&self, p: &body::Placed) -> Result<std::sync::Arc<super::super::analysis::ProgramAnalysis>> {
        Ok(self.analysis(&p.v))
    }

    pub fn card(&self, rel: &str) -> f64 {
        // `node` is the corpus's nodes, except where a batch binds it: then its estimate is the batch's.
        if rel == "node" && !self.inputs.batch.contains_key(rel) {
            self.stats.nodes
        } else if rel.starts_with(super::super::strings::RELATION) {
            // A text test empty in the chunk that plans is not empty in the chunks that reuse its plans (decision
            // 0038): at least one string.
            self.stats.card.get(rel).copied().unwrap_or(1000.0).max(1.0)
        } else {
            // Any relation empty when it plans is not empty where its plans are reused, for the same reason: at least
            // one row. At 0, every step after it was priced 0 rows and every order was free: annotation demand's
            // `rel_base` planned before its guest round made `rr_ast_1_1`, scanned `pkg` whole and then probed
            // `docof` (10,728 -> 25.8 M -> 10,728 rows); `impmod`, `ruff_qual` and `frag_str` the same.
            self.stats.card.get(rel).copied().unwrap_or(1000.0).max(1.0)
        }
    }

    /// Cardinality of a kind posting in the population currently being planned.
    pub fn kind_frequency(&self, kind: &Constant) -> Option<i64> {
        // A complete current histogram is authoritative, including absent values.
        // Sampled corpus priors describe a different population and are a fallback.
        if let Some(freq) = self.stats.dfreq.at("kind", 1) {
            return Some(freq.get(kind).copied().unwrap_or(0));
        }
        let key = match kind { Constant::Str(s) => s.clone(), Constant::Int(i) => i.to_string() };
        self.stats.tree.freq(&key)
    }

    /// Expected postings for a literal value whose frequency has not been measured.
    pub fn unknown_constant_rows(&self, rel:&str, column:usize)->f64 {
        // A literal key is not sampled from this relation's rows. sq / rows
        // overweights hot keys; the value-uniform prior is rows / distinct.
        self.card(rel)/self.ndv_or_default(rel,column)
    }

    /// Column `c` of `rel`'s heavy values (decision 0209 §4), where they were made over its rows as they are now
    /// (within a tenth): a relation still filling, or changed since, is priced from its sketches.
    pub fn heavy_of(&self, rel: &str, c: usize) -> Option<&table::HeavyCol> {
        let h = self.stats.heavy.at(rel, c)?;
        let card = self.stats.card.get(rel).copied()?;
        ((h.rows - card).abs() <= 0.1 * card.max(1.0)).then_some(&**h)
    }

    /// Column `c` of `rel`'s distinct values: measured, else one; for a relation of the component being solved,
    /// which no statistics have seen yet, PostgreSQL's prior for a column it has not analyzed
    /// (`DEFAULT_NUM_DISTINCT`, 200 values, at most the relation's rows). Taken as one value, a lookup of such a
    /// relation by a column was priced at the whole relation a key: `p188_parsed_within`'s self-join by `$p` on
    /// hogql, 4,877 rows a key planned and none made, its stratum planned at 2.6 G units for 0.7 M done (Q44). Other
    /// relations keep one: what is kept or inlined (`keeps`) is chosen on these estimates, and the prior there
    /// inlined kept `pre_` relations (`rr_ctx282` read one at 0.8 M units, and inlined did 39 M).
    /// A filter's share of rows passed on (decision 0297), where its variables bound before it are known. An equality of
    /// a call and a variable a join bound (`$x = @rr_node_text_any($i)` after `rf_mlatest($m, $x, _, _)`) is a test
    /// that the call's value is the one bound: it passes one value of the variable's in its distinct values, at the
    /// most of the joins that read it. As `filter_pass` alone (0.4, its share as an assignment's or a test's alike), the
    /// inlined `rf_annot_head` in `rf_forward` was priced at 176 rows of work, and ran 15.2 M: its test passed 40,006
    /// rows of 121.8 M.
    pub(crate) fn pass_at(&self, b: &Body<'_>, l: usize, is_bound: &dyn Fn(VarSlot) -> bool) -> f64 {
        if let Lit::Cmp { l: x, op: CmpOp::Eq, r: y } = b.view(l) {
            let tested = match (x, y) {
                (call @ TermRef::Call(..), TermRef::Var(v)) | (TermRef::Var(v), call @ TermRef::Call(..)) => Some((v, call)),
                _ => None,
            };
            // A test only where the call's own variables are bound too: `$r = @cat($x, $f)` with `$x` and `$f` unbound
            // is a split, which binds them (a row or more for each `$r`), not a test of `$r`. Priced as one,
            // `rf_class_field`'s `rf_hit` passed 0.3 rows of 6,209 (1/3,490 for `$r`), and its plan took a cross
            // product with `rf_class_own`'s second part: 46.7 M rows where the run made 3,397.
            fn all_bound(t: TermRef<'_>, is_bound: &dyn Fn(VarSlot) -> bool) -> bool {
                match t {
                    TermRef::Var(v) => is_bound(v),
                    TermRef::Call(_, args) => args.into_iter().all(|a| all_bound(a, is_bound)),
                    _ => true,
                }
            }
            if let Some((v, call)) = tested
                && is_bound(v)
                && all_bound(call, is_bound)
            {
                let ndv = (0..b.len())
                    .filter(|&j| b.is_join(j))
                    .filter_map(|j| b.atom(j).filter(|a| !a.neg()).map(|a| (j, a)))
                    .flat_map(|(j, a)| {
                        let rel = b.rel(a);
                        b.args(j).iter().enumerate().filter(move |(_, t)| matches!(t, TermRef::Var(w) if *w == v)).map(move |(c, _)| self.ndv_or_default(rel, c))
                    })
                    .fold(1.0f64, f64::max);
                return (1.0 / ndv).clamp(1e-6, 1.0);
            }
        }
        b.filter_pass(l)
    }

    pub(crate) fn ndv_or_default(&self, rel: &str, c: usize) -> f64 {
        const DEFAULT_NUM_DISTINCT: f64 = 200.0;
        // Unmeasured: its layout's estimate (decision 0361 step 4), else the prior.
        let unseen = || {
            self.stats.shapes.ndv(rel, c, self.card(rel), self.stats.counts()).unwrap_or_else(|| if self.stats.solving.contains(rel) { DEFAULT_NUM_DISTINCT.min(self.card(rel)) } else { 1.0 })
        };
        let ndv = self.ndv.at(rel, c).copied().unwrap_or_else(unseen);
        (ndv * skew(rel, c, 0)).max(1.0)
    }

    /// Bound a binding's distinct values by measured rows surviving its constant filters. The full column's
    /// domain is too wide after, for example, `kind(n, function_definition)`: those bindings are functions,
    /// not random nodes. Treating them as random misses underprices expansion from each function to its body.
    pub fn binding_domains(&self, b: &Body<'_>, i: usize) -> Vec<Option<f64>> {
        let rel = b.rel(b.atom(i).expect("an atom"));
        let mut cap = self.stats.card.get(rel).copied().unwrap_or(f64::INFINITY);
        for (c, t) in b.args(i).iter().enumerate() {
            let Some(k) = b.constant(*t) else { continue };
            let measured = if rel == "kind" && c == 1 {
                self.kind_frequency(&k).map(|n| n as f64)
            } else if let Some(freq) = self.stats.dfreq.at(rel, c) {
                Some(freq.get(&k).copied().unwrap_or(0) as f64)
            } else {
                self.stats.memo.get(rel, &self.col(rel, c)).and_then(|m| m.get(&k)).map(|n| *n as f64)
            };
            if let Some(n) = measured { cap = cap.min(n); }
        }
        // `kind($s, $k)` with `$k` read by an atom whose values there are counted (`scope($k)`'s four kinds): `$s`
        // ranges over those kinds' nodes (decision 0299). As every node, a probe by `$s` of a relation of scopes
        // (`rr_nearest_ks10($t, $s)`) was priced as if most scopes missed, and `tscope` read every scope's nodes
        // (1.7 M rows for 0.07 M).
        if rel == "kind"
            && let Some(TermRef::Var(k)) = b.args(i).get(1).copied()
            && let Some(n) = (0..b.len()).filter(|&j| j != i).find_map(|j| {
                let o = b.plain_atom(j).filter(|o| !o.neg())?;
                let c = b.args(j).iter().position(|t| matches!(t, TermRef::Var(x) if *x == k))?;
                let values = self.stats.dfreq.at(b.rel(o), c)?;
                values.keys().map(|v| self.kind_frequency(&v).map(|n| n as f64)).sum::<Option<f64>>()
            })
        {
            cap = cap.min(n.max(1.0));
        }
        (0..b.args(i).len()).map(|c| self.ndv.at(rel, c).map(|n| n.min(cap))).collect()
    }

    /// The column outside the component being solved that column `c` of `rel`, a relation of it, takes all its values
    /// from (`Stats::sources`).
    fn source_of(&self, rel: &str, c: usize) -> Option<(&str, usize)> {
        self.stats.sources.get(&(rel.to_owned(), c)).map(|(r, c)| (r.as_str(), *c))
    }

    /// Column `c` of `rel`'s kept keys (decision 0488); for a column of the component being solved, its source's
    /// (decision 0658): its values are among them.
    fn keys_or_source(&self, rel: &str, c: usize) -> Option<&super::super::bloom::Keys> {
        self.stats.keys.at(rel, c).or_else(|| {
            let (r, c) = self.stats.solving.contains(rel).then(|| self.source_of(rel, c)).flatten()?;
            self.stats.keys.at(r, c)
        })
    }

    /// Complete small value sets already in statistics. SQL can load only the constants requested by a rule,
    /// so an absent memo entry proves nothing unless both its distinct count and total cover the column.
    fn small_values(&self, rel: &str, c: usize) -> Option<Vec<Constant>> {
        if let Some(freq) = self.stats.dfreq.at(rel, c) {
            return Some(freq.iter().filter(|(_, n)| *n > 0).map(|(v, _)| v).collect());
        }
        if self.stats.solving.contains(rel) { return None; }
        let col = self.col(rel, c);
        let [rows, ndv, _, _] = *self.stats.col.get(rel, &col)?;
        if ndv > SMALL_NDV { return None; }
        let values: Vec<_> = self.stats.memo.get(rel, &col)?.iter().filter(|(_, n)| *n > 0).collect();
        if values.len() as i64 != ndv || values.iter().map(|(_, n)| *n).sum::<i64>() != rows { return None; }
        Some(values.into_iter().map(|(v, _)| v).collect())
    }

    /// Positive joins whose keys cannot occur in the forced first atom's values. Only that atom is a binding
    /// source: a later predicate whose variables happen to be bound has not yet restricted the demand.
    pub fn delta_misses(&self, b: &Body<'_>, first: Option<usize>) -> Vector<usize> {
        let first = first.or_else(|| b.demand_first());
        let Some(first) = first else { return rerail_blocks::vector::Vector::new() };
        let Some(delta) = b.atom(first) else { return rerail_blocks::vector::Vector::new() };
        let drel = b.rel(delta);
        let dargs = b.args(first);
        // A delta column's values, made only where another atom shares its variable.
        let values: Vec<std::cell::OnceCell<Option<Vec<Constant>>>> = (0..dargs.len()).map(|_| std::cell::OnceCell::new()).collect();
        (0..b.len()).filter_map(|i| {
            let a = b.plain_atom(i)?;
            if i == first || a.neg() { return None; }
            let args = b.args(i);
            // Only an atom sharing a variable with the delta can miss its keys: tested by the terms first, the
            // relation's name after.
            let shares = |v| args.iter().any(|t| matches!(t, TermRef::Var(x) if *x == v));
            if !dargs.iter().any(|t| matches!(*t, TermRef::Var(v) if shares(v))) { return None; }
            dargs.iter().enumerate().any(|(c, t)| {
                let TermRef::Var(v) = *t else { return false };
                if !shares(v) { return false; }
                let Some(from) = values[c].get_or_init(|| self.small_values(drel, c)) else { return false };
                if from.is_empty() { return false; }
                args.iter().enumerate().any(|(at, t)| matches!(t, TermRef::Var(x) if *x == v)
                    && self.small_values(b.rel(a), at).is_some_and(|to| !to.is_empty() && from.iter().all(|v| !to.contains(v))))
            }).then_some(i)
        }).collect()
    }

    /// Orders a rule body (T's `plan_rule`). Dynamic programming over subsets of the join literals (Selinger): the
    /// cheapest order of each subset, with the filters applied as early as they can run. Work counts rows produced per
    /// step plus tape reads for `nearest` (climb: steps per row; descent: mean subtree size per row). With `first`
    /// (a body position), that atom reads its semi-naive delta. A smaller connected changed-input demand may
    /// precede its indexed probe.
    pub fn plan_rule(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>) -> Result<Plan> {
        Ok(self.plan_rule_explained(pf, b, first)?.0)
    }

    /// `plan_rule` for its price alone: no EXPLAIN is made of it, even when profiling (§4's pricing of a stratum's
    /// two forms planned 10,092 rules at O125 step 08 to read their totals, 0.6 s of explain records).
    pub fn plan_rule_priced(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>) -> Result<Plan> {
        Ok(self.plan_inner(pf, b, first, None, false)?.0)
    }

    /// `plan_rule`, and when profiling, the plan as EXPLAIN shows it (`profile::RulePlan`): the search's size, and per
    /// step its access method, source and the rows expected after it.
    /// Decision 0354 (tests): the orders a search priced with a batch pricer on, each with its steps as the search
    /// made them and as the plan record of the same order gives them.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn search_steps_against_records(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>) -> Result<Vec<(Vec<super::super::profile::StepPlan>, Option<super::super::profile::RulePlan>)>> {
        let mut cx = joins::SearchCx::default();
        self.plan_inner_in(pf, b, first, None, false, &mut cx)?;
        Ok(cx.steps_of.into_iter().map(|(order, st)| (st, self.explain_order(pf, b, first, &order))).collect())
    }

    pub fn plan_rule_explained(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        self.plan_inner(pf, b, first, None, true)
    }

    /// `plan_rule_explained` for the rows expected after each step of the plan alone, as what a relation keeps
    /// calibrates them (decision 0099): the record is made without its strings, its steps' bases and the joins each
    /// step passed over, priced again for EXPLAIN.
    pub fn plan_rule_step_rows(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>) -> Result<(Plan, Vector<f64>)> {
        let explain = explaining(true);
        let step_rows = rerail_prof::code_rule_dsl::logic::profile::bind(StepRows(true));
        let got = self.plan_inner(pf, b, first, None, true);
        drop(step_rows);
        drop(explain);
        let (plan, x) = got?;
        let rows = x.map(|x| x.steps.iter().map(|s| s.rows).collect()).unwrap_or_default();
        Ok((plan, rows))
    }

    /// `plan_rule_explained`, reusing this rule's plan from an earlier chunk (decision 0038): the kept order is
    /// re-priced with this chunk's statistics, and searched again only where its work per node grew more than
    /// `REPLAN` times, or it no longer runs (a relation it reads is missing). The planner's cache lives for a
    /// corpus run (`reset_plans`).
    /// The plan a kept one gives as it is under the planning budget (decision 0122), or `None` if it is to be priced:
    /// its line did less work than a search when it last ran, scaled by how much what it reads grew (`sizes`, this
    /// plan's `live_sizes`). It reads the relations' rows only, never their columns' statistics (decision 0123).
    /// Decision 0203 §3: a rule whose exact pair statistics were measured is priced at each plan, never taken as it
    /// was kept: its kept price was made without them. (Q80: not by its plan key, which then changed at the flag that
    /// measured them, and the line forgot what it measured.)
    fn exact_reprices(b: &Body<'_>) -> bool {
        joins::any_exact() && joins::epoch(b.observed_key()) != 0
    }

    fn budget_takes(&self, kept: &Kept, b: &Body<'_>, first: Option<usize>, sizes: &[f64]) -> Option<(Plan, Option<super::super::profile::RulePlan>)> {
        let (order, _, _, _, Some(previous), Some(ran)) = kept else { return None };
        if !plan_budget() || Self::exact_reprices(b) {
            return None;
        }
        // The rows of what it reads (not the corpus's nodes, nor distributions): their product bounds its growth.
        let cards = 1 + usize::from(first.is_some()) + usize::from(b.head_bound()) + b.read_count();
        let grew = match (previous.sizes.get(1..cards), sizes.get(1..cards)) {
            (Some(a), Some(b)) => growth(a, b),
            _ => f64::INFINITY,
        };
        // A literal with a constant reads the constant's rows, not its relation's: `doc_role(d, 7)` with one row
        // for 7 when planned and 2,455 now grew 2,455 times, though `doc_role` grew 9 (smoking gun 10, t34).
        let grew = grew * Self::const_slots(b, first).into_iter().map(|i| match (previous.sizes.get(i), sizes.get(i)) {
            (Some(&a), Some(&b)) if a != -1.0 && b != -1.0 => {
                let n = |x: f64| if x == -2.0 { 0.0 } else { x };
                (n(b).max(1.0) / n(a).max(1.0)).max(1.0)
            }
            _ => 1.0,
        }).product::<f64>();
        // A line that did nothing tells nothing of its order's cost but that one row of input costs about that:
        // counted as one row of work (an order kept from an empty input, with 5,000 rows now, is searched).
        (ran.max(1.0) * grew < SEARCH_WORK && self.valid_live_driver(order, b, first))
            .then(|| if same_order(&previous.got.0.0, order) { previous.got.clone() } else { ((order.to_vec(), *ran, ran.max(1.0)), None) })
    }

    /// Whether planning this line (`plan_rule_reused` of the rule with `first` its delta) reads statistics: every line
    /// but one whose kept order is taken as it is (`budget_takes`). The component the line is
    /// planned in is the one this model is solving (`Stats::solve`): its digest is in the key.
    fn needs_statistics(&self, b: &Body<'_>, first: Option<usize>) -> bool {
        self.priced_why(b, first).is_some()
    }

    /// Why a line will be priced (`needs_statistics`), or `None` where its kept order is taken as it is.
    fn priced_why(&self, b: &Body<'_>, first: Option<usize>) -> Option<&'static str> {
        if plan_fresh() || !plan_budget() {
            return Some("no budget");
        }
        let misses = self.delta_misses(b, first);
        let key = self.plan_key_at("", b, first, &misses);
        // Found as planning finds it (`plan_rule_reused_in`): the run's, else the store's. The run's alone called a
        // plan the last run kept "no kept plan", and made statistics for a line its kept plan would take as it is.
        let Some(kept) = plans_find(&key, b.len(), self.stats.nodes.max(1.0)).flatten() else { return Some("no kept plan") };
        if self.budget_takes(&kept, b, first, &self.live_sizes_at(b, first, &misses)).is_some() {
            return None;
        }
        Some(match (&kept.4, kept.5) {
            (None, _) => "no price",
            (_, None) if planned_now(&key) => "never ran, planned before in this run",
            (_, None) => "never ran",
            (_, Some(r)) if r >= SEARCH_WORK => "ran over a search",
            _ => "inputs grew",
        })
    }

    /// Whether any statistics are still to be made (`deferred`): a round asks nothing where none is.
    pub fn has_deferred(&self) -> bool {
        !self.stats.lazy.0.is_empty()
    }

    /// A relation whose statistics are still to be made: bound lazily (`Stats::lazily`).
    /// A relation its layout answers whole (`shapes::Shapes::answers`) is never one: its statistics are not made. A
    /// view held in place always is (`Deferred::is_live`): its statistics are counted, never a layout's.
    fn deferred(&self, rel: &str) -> bool {
        self.stats.lazy.0.get(rel).is_some_and(|d| d.is_live() || !self.shaped(rel))
    }

    /// Whether `rel`'s layout answers every column's distinct values (decision 0361 step 4).
    fn shaped(&self, rel: &str) -> bool {
        self.stats.shapes.answers(rel, self.stats.counts())
    }

    /// Decision 0123, step 1: the statistics a planning round requests. Of the lines it will plan (a rule and its
    /// delta atom; `None`: its seed or whole plan), those that will be priced (`needs_statistics`) request the
    /// relations they read whose statistics are still to be made. `plain` lines read none (`read_by`).
    pub fn wants<'r, 'v: 'r>(&self, lines: impl IntoIterator<Item = (&'r Body<'v>, Option<usize>)>, into: &mut BTreeSet<String>) {
        if self.stats.lazy.0.is_empty() {
            return;
        }
        for (b, first) in lines {
            let rels = b.reads_statistics();
            if rels.iter().all(|x| !self.deferred(x) || into.contains(*x)) {
                continue;
            }
            if let Some(why) = self.priced_why(b, first) {
                let before = into.len();
                into.extend(rels.into_iter().filter(|x| self.deferred(x)).map(str::to_owned));
                let n = into.len() - before;
                if n > 0 {
                    super::super::profile::decision("statistics requested (decision 0123)", || format!("by a line priced: {why}, {} delta ({} relations)", if first.is_some() { "with a" } else { "no" }, if n > 3 { "4+".to_owned() } else { n.to_string() }));
                }
            }
        }
    }

    /// `wants` for the strata a level or a scoreboard runs next (each a component and its rules), before any of them
    /// runs: each stratum's seeds (a rule with no atom of the component) and probes (each
    /// atom of the component), asked as solving that component, whose digest is in their keys and whose relations
    /// their delta tests read. A stratum's own rounds make what these miss (its whole plans; a line whose rows moved).
    pub fn wants_strata<'r>(&mut self, vs: &body::Versions, strata: impl IntoIterator<Item = (&'r super::super::front::Comp, Vec<RuleKey>)>, into: &mut BTreeSet<String>) -> Result<()> {
        if self.stats.lazy.0.is_empty() {
            return Ok(());
        }
        let was = std::mem::take(&mut self.stats.solving);
        for (scc, rules) in strata {
            let bodies: Vec<Body<'_>> = rules.iter().map(|&r| vs.at(r)).collect();
            let lines: Vec<(&Body<'_>, Option<usize>)> = bodies.iter().flat_map(|b| {
                let rec = recursive(b, scc);
                let seed = rec.is_empty();
                rec.into_iter().map(|(ai, _)| (b, Some(ai))).chain(seed.then_some((b, None))).collect::<Vec<_>>()
            }).collect();
            self.stats.solve(solving_of(vs, scc, &rules).unwrap_or_default());
            self.stats.sourced(column_sources(vs, scc, &rules));
            self.wants(lines, into);
        }
        self.stats.solve(was);
        Ok(())
    }

    /// Whether the line has no kept plan to start from (`plan_rule_reused` would search it: its first sight).
    /// Its key, when so.
    pub fn first_sight(&self, b: &Body<'_>, first: Option<usize>) -> Option<PlanKey> {
        if plan_fresh() {
            return None;
        }
        let key = self.reused_key(b, first);
        matches!(plans_find(&key, b.len(), self.stats.nodes.max(1.0)), Some(None)).then_some(key)
    }

    /// Decision 0123, step 2: a round's requested statistics, made in one batch before any of its plans is made
    /// (step 3). Each is made as a kept relation's are (`resolve`): counted from its postings, or measured. This is
    /// where one batch goes to another maker (a classifier on the device) as a whole.
    pub fn make_statistics(&mut self, f: Fields<'_>, wanted: &BTreeSet<String>) -> Result<()> {
        let wanted: Vec<&str> = wanted.iter().map(String::as_str).filter(|r| self.deferred(r)).collect();
        if wanted.is_empty() {
            return Ok(());
        }
        run_counts().statistics[0].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        run_counts().statistics[1].fetch_add(wanted.len() as u64, std::sync::atomic::Ordering::Relaxed);
        let _span = super::super::profile::span(|| "statistics batch".into());
        super::super::profile::decision("statistics (decision 0123)", || format!("one batch of {} relations: {}", wanted.len(), wanted.join(", ")));
        self.resolve(f, wanted)
    }

    /// A line about to be planned whose statistics no round requested (its key moved once the round's batch was made,
    /// or it was not foreseen): they are made now, one line at a time, and counted (`RERAIL_PLAN_CACHE_COUNTS`:
    /// `late`), as what the rounds should have asked. `priced`: a line that is searched whatever was kept
    /// (`plan_rule_live`).
    pub fn late(&mut self, f: Fields<'_>, b: &Body<'_>, first: Option<usize>, priced: bool) -> Result<()> {
        let _span = super::super::profile::span(|| "late statistics".into());
        let rels: Vec<&str> = b.reads_statistics().into_iter().filter(|x| self.deferred(x)).collect();
        if rels.is_empty() || !priced && !self.needs_statistics(b, first) {
            return Ok(());
        }
        run_counts().statistics[2].fetch_add(rels.len() as u64, std::sync::atomic::Ordering::Relaxed);
        super::super::profile::decision("statistics (decision 0123)", || format!("made late, for one line: {}", rels.join(", ")));
        self.resolve(f, rels)
    }

    pub fn plan_rule_reused(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        self.plan_rule_reused_in(pf, b, first, None)
    }

    /// `plan_rule_reused`; in an open round (decision 0354, `round`), a searched line's choice is recorded there and
    /// the search's best kept, the round's choices made together after and kept in its place (`keep_choice`).
    pub fn plan_rule_reused_in(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        mut round: Option<&mut Vec<joins::Choice>>,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        if plan_fresh() {
            return self.plan_inner(pf, b, first, None, true);
        }
        let misses = self.delta_misses(b, first);
        let key = self.plan_key_at("", b, first, &misses);
        let nodes = self.stats.nodes.max(1.0);
        let Some(kept) = plans_find(&key, b.len(), nodes) else {
            plan_cache(0);
            let mut cx = joins::SearchCx::default();
            return self.plan_inner_in(pf, b, first, None, true, &mut cx).map(|got| self.decide(pf, b, first, key, got, cx.runners_up, cx.steps_of, round.take()));
        };
        // A line with work queued for its next plan (decision 0203: a wider search, a proposal not tried) is searched.
        let pending = joins::pending(&key);
        let kept = if pending { None } else { kept };
        let sizes = {
            let _span = super::super::profile::span(|| "kept plan: its sizes".into());
            self.live_sizes_at(b, first, &misses)
        };
        // Whether it was planned before in this run, read before this planning notes it (noted first, every line
        // read as planned before).
        let again = super::super::profile::on() && planned_now(&key);
        if super::super::profile::on() {
            note_planned(key);
        }
        let remember = |key: &PlanKey, got: &(Plan, Option<super::super::profile::RulePlan>)| {
            plans_learnt(key, Learnt::Priced(Arc::new(Priced { sizes: sizes.clone(), got: got.clone() })));
        };
        // A rule whose line did less work than a search when it last ran (scaled by how much what it reads grew)
        // keeps its order as it is: neither searched nor priced (decision 0122).
        let budget = super::super::profile::span(|| "kept plan: the budget".into());
        if let Some(k) = &kept && let Some(got) = self.budget_takes(k, b, first, &sizes) {
            drop(budget);
            let _span = super::super::profile::span(|| "kept plan: taken, remembered".into());
            plan_cache(8);
            super::super::profile::decision("plan cache (decision 0038)", || format!("a kept plan taken as it is: its rule did {} rows of work when it last ran, less than a search costs (decision 0122)", k.5.unwrap_or(0.0)));
            // Its rows now, against which the next run's growth is measured. It read no distributions (decision 0123:
            // a line not priced requests none, so a relation bound lazily reads as one distinct value), so its price's
            // stay those it was last priced at: else a run that took the plan kept it again with distributions it never
            // read, and the next run, reading them measured, again (decision 0104: a warm run writes nothing).
            let cards = (1 + usize::from(first.is_some()) + b.read_count()).min(sizes.len());
            let misses_at = sizes.len().saturating_sub(b.len()).max(cards);
            match k.4.as_ref().filter(|p| p.sizes.len() == sizes.len()) {
                Some(previous) => {
                    let mut now = sizes.clone();
                    now[cards..misses_at].copy_from_slice(&previous.sizes[cards..misses_at]);
                    plans_learnt(&key, Learnt::Priced(Arc::new(Priced { sizes: now, got: got.clone() })));
                }
                None => remember(&key, &got),
            }
            return Ok(got);
        }
        drop(budget);
        // Why a kept plan was not taken as it is (`RERAIL_PLAN_CACHE_COUNTS`).
        if plan_budget() && let Some(k) = &kept {
            let why = match (&k.4, k.5) {
                (None, _) => 0,
                (_, None) => 1,
                (_, Some(r)) if r >= SEARCH_WORK => 2,
                // Ran under a search's work: its inputs grew past what that allows, or its order is no longer led by
                // its delta.
                _ => 3,
            };
            run_counts().budget_miss[why].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if why == 1 && super::super::profile::on() {
                super::super::profile::decision("planning budget missed: never ran (decision 0122)", || format!("planned by {}, {}", rerail_prof::code_rule_dsl::logic::profile::bound::<PlanSite>().0, if again { "planned before in this run" } else { "kept from an earlier run" }));
                // Which lines (`RERAIL_NEVER_RAN_LINES`): each one's head and delta.
                if std::env::var_os("RERAIL_NEVER_RAN_LINES").is_some() {
                    super::super::profile::decision("planning budget missed: never ran, by line", || format!("{} (delta {first:?}) planned by {}; key {key:032x}; looked up at scale {}, found at {:?}", b.show_head(), rerail_prof::code_rule_dsl::logic::profile::bound::<PlanSite>().0, scale(self.stats.nodes), k.4.as_ref().and_then(|p| p.sizes.first().copied()).map(scale)));
                }
            }
            // What grew, by kind of size and how far (the profile's decisions).
            if why == 3 && super::super::profile::on() && let Some(previous) = &k.4 {
                let cards = 1 + usize::from(first.is_some()) + usize::from(b.head_bound()) + b.read_count();
                let atoms: Vec<&str> = (0..b.len()).filter_map(|i| b.atom(i)).map(|a| b.rel(a)).collect();
                let driver = self.valid_live_driver(&k.0, b, first);
                let (a, b) = (&previous.sizes[1..cards.min(previous.sizes.len())], &sizes[1..cards.min(sizes.len())]);
                let (at, g) = a.iter().zip(b).enumerate().map(|(i, (x, y))| (i, (y.max(1.0) / x.max(1.0)).max(1.0))).fold((0, 1.0), |m, (i, g)| if g > m.1 { (i, g) } else { m });
                let what = if first.is_some() && at == atoms.len() { "the delta".to_owned() } else { atoms.get(at).map_or("?".into(), |r| {
                    let r = *r;
                    if self.stats.solving.contains(r) { "a relation of the component".to_owned() } else if r.contains("__") { format!("a change ({})", r.rsplit_once("__").map_or("", |x| x.1)) } else { "a relation".to_owned() }
                }) };
                let from = a.get(at).copied().unwrap_or(0.0);
                let bucket = |x: f64| if x <= 1.0 { "≤1" } else if x <= 10.0 { "≤10" } else if x <= 100.0 { "≤100" } else if x <= 1e4 { "≤10k" } else { ">10k" };
                let product = if a.len() == b.len() { growth(a, b) } else { f64::INFINITY };
                super::super::profile::decision("planning budget missed: inputs grew (decision 0122)", || format!("{}product ×{}; most by {what}, from {} rows, ×{}; ran {}", if driver { "" } else { "kept order not led by its delta; " }, bucket(product), bucket(from), bucket(g), bucket(k.5.unwrap_or(0.0))));
            }
        }
        // A kept order priced under what a search costs, whose line did a search's work or more when it last ran
        // (decision 0123 §7): its price was wrong by enough that a search can pay, and costs less than the line ran.
        // So an order taken without a search (`greedy first`, where its price is under a search's) is held to what it
        // did. Until the line runs again, the new plan is not held to the old work (`ran` is cleared).
        let mispriced = kept.as_ref().is_some_and(|k| mispriced(k.1 * nodes, k.5, b, first));
        let kept = if mispriced {
            plan_cache(9);
            super::super::profile::decision("plan cache (decision 0038)", || "searched: a kept order priced under a search ran over a search's work (decision 0123 §7)".into());
            None
        } else {
            kept
        };
        // A kept price is a prediction, its line's last run what the order cost: a line that ran far over its kept
        // price (`REPLAN` times it, by over `REPLAN_ROWS` rows) is not reused at that price, however near its sizes
        // (corpus0, 2026-11-21: `open_tuple`'s seed kept at 753 rows, run at 41 M, reused at 753 by 7 strata).
        let ran_over = |priced: &Priced, ran: Option<f64>| ran.is_some_and(|ran| ran > REPLAN * priced.got.0.1 && ran - priced.got.0.1 > REPLAN_ROWS);
        if let Some((_, _, _, _, Some(priced), ran)) = &kept
            && near(&priced.sizes, &sizes)
            && !ran_over(priced, *ran)
            && self.valid_live_driver(&priced.got.0.0, b, first)
        {
            super::super::profile::decision("plan cache (decision 0038)", || format!("a kept plan reused at its kept price: no size it reads moved over {PRICE_DRIFT}x"));
            plan_cache(2);
            return Ok(priced.got.clone());
        }
        // Seen first: no kept plan, nor one dropped as mispriced (that is searched).
        let first_sight = kept.is_none() && !mispriced;
        if let Some((order, per_node, searched, gap, previous, _)) = kept {
            let priced = {
                let _span = super::super::profile::span(|| "re-price".into());
                // The search's EXPLAIN (its steps' rows as the search priced them), with this pricing's work, rows and
                // steps priced: not built again per chunk.
                self.plan_inner(pf, b, first, Some(&order), false).map(|(got, _)| {
                    let x = searched.map(|x| super::super::profile::RulePlan { work: got.1, rows: got.2, subsets: 0, candidates: order.len() as u64, ..Arc::unwrap_or_clone(x) });
                    (got, x)
                })
            };
            // A start much cheaper than when the order was searched (a text test that matched thousands of strings
            // there and dozens here): the kept order may now scan what that start would look up, and pricing the
            // kept order alone never shows it.
            let cheaper_start = |work: f64| work / SEED.with(|c| c.get()).max(1.0) > REPLAN * gap.max(1.0) && work > REPLAN_ROWS;
            match priced {
                Ok(got) if cheaper_start(got.0.1) => {
                    plan_cache(4);
                    super::super::profile::decision("plan cache (decision 0038)", || "replanned: a start much cheaper than when the kept order was searched".into())
                }
                Ok(got) => {
                    // Why the kept order is not kept, if it is not: `None` keeps it.
                    let live = self.valid_live_driver(&got.0.0, b, first);
                    let cards = 1 + usize::from(first.is_some()) + usize::from(b.head_bound()) + b.read_count();
                    let dist_near = previous.as_ref().is_some_and(|p| {
                        let scale = sizes[0] / p.sizes.first().copied().unwrap_or(1.0).max(1.0);
                        p.sizes.len() >= cards && sizes.len() >= cards && near_distributions(&p.sizes[cards..], &sizes[cards..], scale, b.len())
                    });
                    let grew = !(got.0.1 / nodes <= REPLAN * per_node.max(1e-12) || got.0.1 - per_node * nodes <= REPLAN_ROWS);
                    // A re-priced order whose whole work is under `REPLAN_ROWS` is kept whatever its distributions:
                    // a search can save at most that work, and the search costs more than it here (O-replan-churn:
                    // small relations whose distinct values differ between a chunk and the cross part).
                    let why = if !live {
                        Some("the kept order's driver is not live here")
                    } else if got.0.1 <= REPLAN_ROWS {
                        None
                    } else if !dist_near {
                        Some("the distributions it reads moved, in proportion to the nodes")
                    } else if grew {
                        Some("the kept order's work per node grew over 4x, by over 10000 rows")
                    } else {
                        None
                    };
                    let Some(why) = why else {
                        super::super::profile::decision("plan cache (decision 0038)", || "a kept plan reused, re-priced with this chunk's statistics".into());
                        plan_cache(3);
                        remember(&key, &got);
                        return Ok(got);
                    };
                    plan_cache(5);
                    #[derive(Default)]
                    struct CacheMissesShown(std::sync::atomic::AtomicU64);
                    if std::env::var_os("RERAIL_PLAN_CACHE_WHY").is_some() && nodes >= 1000.0 && super::super::profile::local::<CacheMissesShown>().0.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 12 {
                        eprintln!("replanned {} :- {} literals, first {first:?}: {why}: nodes {nodes}, work {} (kept per node {per_node} -> {}), sizes {:?}, kept sizes {:?}", b.show_head(), b.len(), got.0.1, per_node * nodes, sizes, previous.as_ref().map(|p| p.sizes.clone()));
                    }
                    super::super::profile::decision("plan cache (decision 0038)", || format!("replanned: {why}"))
                }
                Err(_) => {
                    plan_cache(6);
                    super::super::profile::decision("plan cache (decision 0038)", || "replanned: the kept order no longer runs".into())
                }
            }
        }
        // A line seen first starts from an order kept before, where a search could not pay (decision 0258). The
        // search tries it first, under its own set-up.
        let start = if first_sight && !pending { self.start_order(b, first) } else { None };
        let mut cx = joins::SearchCx { start: start.as_ref().map(|s| s.0.clone()), ..Default::default() };
        let got = {
            let _span = super::super::profile::span(|| "search".into());
            self.plan_inner_in(pf, b, first, None, true, &mut cx)?
        };
        if cx.started && let Some((_, how)) = start {
            plan_cache(10 + how);
            super::super::profile::decision("plan cache (decision 0038)", || format!("started from {} (decision 0258)", ["its line's order kept under another key", "its source rule's order"][how]));
            with_plans(|p| {
                if let Some(p) = p.as_ref() {
                    plans_put(p, key, (got.0.0.clone().into(), got.0.1 / nodes, None, got.0.1 / SEED.with(|c| c.get()).max(1.0), None, None));
                }
            });
            orders_put(line_key(b, first), &got.0.0);
            remember(&key, &got);
            return Ok(got);
        }
        if start.is_some() {
            super::super::profile::decision("source orders (decision 0258)", || "searched: the order does not run, is not led by its delta, or prices over a search's cost".into());
        }
        if first_sight {
            plan_cache(1);
            super::super::profile::decision("plan cache (decision 0038)", || "planned (first sight of the rule)".into());
        }
        let got = self.decide(pf, b, first, key, got, cx.runners_up, cx.steps_of, round.take());
        with_plans(|p| {
            if let Some(p) = p.as_ref() {
                let gap = got.0.1 / SEED.with(|c| c.get()).max(1.0);
                let ran = if mispriced { None } else { plans_get(&key).and_then(|k| k.5) };
                plans_put(p, key, (got.0.0.clone().into(), got.0.1 / nodes, got.1.clone().map(Arc::new), gap, None, ran));
                if mispriced {
                    plans_forget_ran(p, &key);
                }
            }
        });
        // A lead-free line's order is not its delta-led line's (`line_key` is the body and the delta).
        if source_orders() && !self.stats.lead_free {
            orders_put(line_key(b, first), &got.0.0);
        }
        remember(&key, &got);
        Ok(got)
    }

    /// Decision 0354: a round's choice for a line planned in it (`plan_rule_reused_in`), kept under its key in place
    /// of the search's best, as `plan_rule_reused` keeps a line's plan: the line's next planning takes it.
    fn keep_choice(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, key: PlanKey, order: &[Step]) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        let got = self.plan_inner(pf, b, first, Some(order), true)?;
        let nodes = self.stats.nodes.max(1.0);
        with_plans(|p| {
            if let Some(p) = p.as_ref() {
                let gap = got.0.1 / SEED.with(|c| c.get()).max(1.0);
                let ran = plans_get(&key).and_then(|k| k.5);
                plans_put(p, key, (got.0.0.clone().into(), got.0.1 / nodes, got.1.clone().map(Arc::new), gap, None, ran));
            }
        });
        // A lead-free line's order is not its delta-led line's (`line_key` is the body and the delta).
        if source_orders() && !self.stats.lead_free {
            orders_put(line_key(b, first), &got.0.0);
        }
        // Its sizes now, as `plan_rule_reused` keeps them with its plan.
        let sizes = self.live_sizes_at(b, first, &self.delta_misses(b, first));
        plans_learnt(&key, Learnt::Priced(Arc::new(Priced { sizes, got: got.clone() })));
        Ok(got)
    }

    /// Decision 0354: with a batch pricer, a stratum's lines planned before its loop, their choices made in one
    /// round (one batch prediction for all of them): every line, not only those seen first, since a line with a
    /// kept plan may be searched again (work pending, its sizes grown), and those were two in three of the rounds a
    /// line at a time. Each line's plan is handed to the loop (`Ahead`), which plans only a line missing from it
    /// (its planning failed here: the loop reports it). Without a pricer, or without a kept plans' store, nothing.
    pub fn plan_ahead(&mut self, pf: Fields<'_>, lines: &[(&Body<'_>, Option<usize>)]) -> Ahead {
        let mut ahead = Ahead::default();
        if !joins::pricing() || with_plans(|p| p.is_none()) || lines.is_empty() {
            return ahead;
        }
        let _span = super::super::profile::span(|| "join model: a stratum's plans in one round".into());
        let mut round: Vec<joins::Choice> = Vec::new();
        let mut asked = Vec::new();
        for &(b, first) in lines {
            if self.late(pf, b, first, false).is_err() {
                continue;
            }
            let at = round.len();
            if let Ok(got) = self.plan_rule_reused_in(pf, b, first, Some(&mut round)) {
                if round.len() > at {
                    asked.push((at, b, first));
                }
                ahead.insert(line_id(b, first), got);
            }
        }
        let choices = joins::finish_round(round);
        for (i, b, first) in asked {
            let Some(c) = choices.get(i).filter(|c| c.chosen != 0) else { continue };
            match self.keep_choice(pf, b, first, c.key, &c.candidates[c.chosen].order) {
                Ok(got) => {
                    super::super::profile::decision("join choices (decision 0203)", || format!("{}: {}", b.head_text(), c.why));
                    joins::log(|| format!("choice {} (in a round): {}", b.head_text(), c.why));
                    ahead.insert(line_id(b, first), got);
                }
                // The loop plans it, and takes the kept plan there is.
                Err(_) => {
                    ahead.remove(&line_id(b, first));
                }
            }
        }
        ahead
    }

    /// Decision 0258: an order for a line seen first, kept before, for the search to try first (`SearchCx::start`),
    /// which takes it where it runs, is led by the line's delta and prices under what a search costs (a search could
    /// not pay for itself: decisions 0122, 0123 §7): the line's own order kept under another key (its component
    /// differs), else, for a maintenance rule (`Body::origin`), its source rule's order (`source_order`). Which of the
    /// two (0, 1) with it. None where a search prices fewer than `START_CANDIDATES` orders: it prices the start's.
    fn start_order(&self, b: &Body<'_>, first: Option<usize>) -> Option<(Vec<Step>, usize)> {
        if !source_orders() || self.stats.lead_free {
            return None;
        }
        // Why a line is searched, not started (the profile's decisions).
        let not = |why: &str| {
            super::super::profile::decision("source orders (decision 0258)", || format!("searched: {why}"));
            None
        };
        if search_rows(b, first) - SEARCH_FIXED_ROWS < START_CANDIDATES {
            return not("a search prices as few orders as a start");
        }
        match orders_get(line_key(b, first)) {
            Some(o) => Some((o.to_vec(), 0)),
            None => {
                let Some(src) = b.origin() else { return not(if b.rule.source().is_some() { "a source of another relation" } else { "no source rule" }) };
                let map = b.source_map(&src);
                // The source's line with the same delta, else its line with none.
                let at = first.and_then(|f| map[f]);
                let Some(kept) = orders_get(line_key(&src, at)).or_else(|| at.and_then(|_| orders_get(line_key(&src, None)))) else { return not("its source rule's line has no order kept") };
                let Some(order) = source_order(b, &src, &map, &kept, first) else { return not("a filter of the source's order never runs") };
                Some((order, 1))
            }
        }
    }

    /// A kept plan's key: the rule as text, the delta (`first`) and the component solved, after `kind`.
    fn plan_key(&self, kind: &str, b: &Body<'_>, first: Option<usize>) -> PlanKey {
        self.plan_key_at(kind, b, first, &self.delta_misses(b, first))
    }

    /// `plan_key` with the line's `delta_misses`, which a plan call finds once for its keys and its sizes
    /// (`live_sizes_at`). The rule is written by its digest (`Body::key`), made once per body.
    fn plan_key_at(&self, kind: &str, b: &Body<'_>, first: Option<usize>, misses: &[usize]) -> PlanKey {
        let _span = super::super::profile::span(|| "key".into());
        super::super::derived::digest(|d| {
            d.str(kind);
            d.u64(b.key() as u64);
            d.u64((b.key() >> 64) as u64);
            d.u64(first.map_or(u64::MAX, |f| f as u64));
            // Its delta free to start anywhere: another line than the one its delta leads.
            if self.stats.lead_free {
                d.str("lead free");
            }
            // A recheck is priced at its candidates' scale (`Stats::recheck_rows`), as a part's plans are at its nodes'
            // (`scale`): an order kept from an edit's recheck of none (`pt_modname_t` scanned, a near tie against
            // building its order) was taken for the move's 34, scanning it for each (702 rows of work against 26).
            if b.head_bound() {
                d.str("recheck at");
                d.u64(u64::from(scale(self.stats.recheck_rows)));
            }
            d.u64(self.stats.solving_digest as u64);
            d.u64((self.stats.solving_digest >> 64) as u64);
            // A changed key domain can make another order cheaper while row and distinct counts stay fixed.
            for &i in misses { d.u64(i as u64); }
            // A join shape directive narrows the search: an order kept without it is not this rule's.
            for shape in self.shapes_for(b.rel(b.head())) { d.str(shape.text); }
            // Exact statistics measured for the rule (decision 0203 §3) are not in the key (Q80): they re-key what
            // the line measured, and a slow line's flag, which measures them, forgot its own line. A rule with exact
            // statistics is priced at each plan instead, never taken as it is kept (`exact_reprices`).
        })
    }

    /// The sizes a price reads (`Priced`): the corpus's nodes and the rows of each relation the body reads.
    fn read_sizes(&self, b: &Body<'_>) -> Vector<f64> {
        std::iter::once(self.stats.nodes.max(1.0)).chain((0..b.len()).filter_map(|i| b.atom(i)).map(|a| self.card(b.rel(a)))).collect()
    }

    /// Where `live_sizes` holds the count of each constant the body's atoms test: the planning budget reads them
    /// as growth (`budget_takes`).
    fn const_slots(b: &Body<'_>, first: Option<usize>) -> Vector<usize> {
        // `read_sizes` (the nodes, then each atom's rows), then the delta's rows.
        let mut at = 1 + b.read_count() + usize::from(first.and_then(|f| b.atom(f)).is_some()) + usize::from(b.head_bound());
        let mut slots = rerail_blocks::vector::Vector::new();
        for i in (0..b.len()).filter(|&i| b.atom(i).is_some()) {
            for t in b.args(i) {
                if matches!(t, TermRef::Wild) { continue; }
                at += 2;
                if b.constant(*t).is_some() {
                    slots.push(at);
                    at += 1;
                }
            }
        }
        slots
    }

    /// Live cardinalities followed by the distributions the price reads. A delta's size affects whether a
    /// search pays for itself; its distinct values and fanouts can change the cheapest order even at fixed size.
    pub fn live_sizes(&self, b: &Body<'_>, first: Option<usize>) -> Vector<f64> {
        self.live_sizes_at(b, first, &self.delta_misses(b, first))
    }

    /// `live_sizes` with the line's `delta_misses` (`plan_key_at`'s). Each atom's relation is found once, and its
    /// columns read by its number (decision 0209 §3), not by name a column at a time.
    fn live_sizes_at(&self, b: &Body<'_>, first: Option<usize>, misses: &[usize]) -> Vector<f64> {
        // Kept with the plan it prices (`Priced`) for the run: made in the thread's long-lived room (decision 0342
        // amended 2026-11-24); a clone of it is made where it was. On the stack it held everything taken after it.
        let mut sizes = rerail_blocks::maps::long(|| rerail_blocks::vector::Vector::with_capacity(2 + 4 * b.len()));
        sizes.extend(self.read_sizes(b));
        if let Some(a) = first.and_then(|f| b.atom(f)) {
            sizes.push(self.stats.delta_rows.get(b.rel(a)).copied().unwrap_or(-1.0));
        }
        // A recheck's candidates (`Stats::recheck_rows`) are what it runs over, as a delta is: its work grows with
        // them. A recheck kept from an edit's 4 candidates scanned `pt_modname_t` for each of the move's 34.
        if b.head_bound() {
            sizes.push(self.stats.recheck_rows.max(1.0));
        }
        for i in (0..b.len()).filter(|&i| b.atom(i).is_some()) {
            let rel = b.rel(b.atom(i).expect("an atom"));
            let id = table::find(rel);
            for (c,t) in b.args(i).iter().enumerate() {
                if matches!(t, TermRef::Wild) { continue; }
                sizes.push(id.and_then(|r| self.ndv.at_rel(r, c)).copied().unwrap_or(1.0));
                sizes.push(id.and_then(|r| self.stats.fan.at_rel(r, c)).copied().unwrap_or(1.0));
                if let Some(k) = b.constant(*t) {
                    let n = if rel == "kind" && c == 1 {
                        self.kind_frequency(&k)
                    } else {
                        id.and_then(|r| self.stats.dfreq.at_rel(r, c)).map(|f|f.get(&k).copied().unwrap_or(0))
                            .or_else(||self.stats.const_freq(rel,&self.col(rel,c),&k))
                    };
                    sizes.push(n.map_or(-1.0, |n| if n == 0 { -2.0 } else { n as f64 }));
                }
            }
        }
        // One bit per literal; 1 -> 4 crosses PRICE_DRIFT and also changes the driver's exact signature.
        sizes.extend((0..b.len()).map(|i| if misses.contains(&i) { 4.0 } else { 1.0 }));
        sizes
    }

    /// Whether `order` starts from the line's driver: its delta, else a
    /// demand-restricted aggregate's demand (`Body::demand_first`); and a demanded relation's rule from a lead its
    /// demand bounds (`Body::demand_bounds_lead`), so a kept order led by a scan is searched again (Q59).
    pub fn valid_live_driver(&self, order: &[Step], b: &Body<'_>, first: Option<usize>) -> bool {
        if self.stats.lead_free {
            return true;
        }
        let driven = first.or_else(|| b.demand_first()).is_none_or(|f| order.first().is_some_and(|s| s.at == f));
        driven && (first.is_some() || order.first().is_none_or(|s| b.demand_bounds_lead(s.at)))
    }

    /// Whether `order` reads, past its first step, a relation or a document whole for each row it is given: a positive
    /// atom none of whose variables a step before it binds (a cross product), or an input none of whose indexes
    /// (`Stats::indexes`, the tape views' `vtab_indexes`) starts with a bound column, as `docof(n, d)` read from its
    /// document (every node of it). Under 0090 §4's floor a maintain mode's line is led by its delta and taken as the
    /// program planned it (`Stats::lead_free` off): cheap whatever its order where the delta binds the rest, but not
    /// here. On corpus0's move, `bv(f, x, "inst", s) :- pann(f, x, t), …, uinst(t, c), anc(s, c), docof(f, d9),
    /// docof(s, e9), rr_cx_reach(d9, e9)` led by `rr_cx_reach`'s 156 changed rows read all of `pann` for each (9.96 M
    /// rows of work a line, two such lines 20 M of the move's 42 M); led by `pann`'s 37, it walked each reached
    /// document's nodes for `docof(s, e9)` before `uinst` and `anc` bound `s` (1.32 M a line, eight such 8.3 M).
    /// With `given`, the variables a lead outside `order` binds (a negated driver's, `Body::with_bound`), every step
    /// of `order` is past the lead.
    pub fn reads_whole_past_lead(&self, b: &Body<'_>, given: Option<&VarSet>, order: &[Step]) -> bool {
        let (mut bound, rest) = match given {
            Some(g) => (g.clone(), order),
            None => {
                let Some(lead) = order.first() else { return false };
                (b.vars(lead.at).clone(), &order[1..])
            }
        };
        for s in rest {
            if let Lit::Atom(a) = b.view(s.at)
                && !a.neg()
            {
                let vars = b.vars(s.at);
                if !vars.is_empty() && !vars.iter().any(|v| bound.contains(v)) {
                    return true;
                }
                let (rel, args) = (b.rel(a), b.args(s.at));
                let given = |c: usize| b.constant(args[c]).is_some() || matches!(args[c], TermRef::Var(x) if bound.contains(x));
                if let Some(ixs) = self.stats.indexes.get(rel)
                    && !ixs.is_empty()
                    && !ixs.iter().any(|ix| ix.first().is_some_and(|c0| (0..args.len()).any(|c| given(c) && c0.as_str() == self.col(rel, c))))
                {
                    return true;
                }
            }
            bound.extend(b.vars(s.at));
        }
        false
    }

    /// A maintain mode's line led by `first`'s delta under 0090 §4's floor (`Stats::lead_free` off), and `led` the
    /// order the program planned or kept for it: cheap whatever its order where the delta binds the rest, so taken as
    /// it is. Priced now with the run's sizes over `REPLAN_ROWS` (what a search could save), or reading a relation
    /// whole a delta row (`reads_whole_past_lead`), it is planned free to start as past the floor, and the cheaper of
    /// the two taken: the plan, priced now, and whether it is the free one (its key then `reused_key`'s with
    /// `lead_free` on). Led by `pann`'s 37 changed rows on corpus0's move, eight `bv` lines walked each reached
    /// document's nodes (`docof(s, e9)` from its document, a tape view read by node alone) before `uinst` and `anc`
    /// bound `s`: 1.32 M rows of work a line, 8.3 M of the move's 17.4 M. A line a negated driver leads is planned
    /// so too, its body with the driver's variables bound (`given`, `first` none): led by `!method`'s 18 changed rows,
    /// `pv(a, k, v)` was read whole for each (177,625 rows of work a line) before `cfn` and `posarg` bound `a`.
    pub fn under_floor_line(&mut self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, given: Option<&VarSet>, led: Plan) -> (Plan, bool) {
        let price = if self.reads_whole_past_lead(b, given, &led.0) { f64::INFINITY } else { self.plan_inner(pf, b, first, Some(&led.0), false).map_or(led.1, |p| p.0.1) };
        let led = if price.is_finite() { (led.0, price, led.2) } else { led };
        if price <= REPLAN_ROWS {
            return (led, false);
        }
        self.stats.lead_free = true;
        let free = self.plan_rule_reused(pf, b, first);
        self.stats.lead_free = false;
        match free {
            Ok((p, _)) if p.1 < price => {
                super::super::profile::decision("a maintain mode's line under the floor, planned free to start (decision 0094 §8)", || format!("{}: {price:.0} led by its delta, {:.0} free", b.show_head(), p.1));
                (p, true)
            }
            _ => (led, false),
        }
    }

    /// Whether a maintain mode's line was planned free to start when it last ran (`under_floor_line`): its free
    /// plan, kept, holds the work it did. The line is then planned free again, with no led plan made first: a free
    /// plan may start anywhere, its delta first among them, so planned now it is never dearer than the led one. A line
    /// that went free keeps its work under the free plan's key alone, so its led plan, made first on every run, read
    /// as never run and was priced again.
    pub fn free_taken(&mut self, b: &Body<'_>, first: Option<usize>) -> bool {
        if !plan_budget() || std::env::var("RERAIL_FREE_TAKEN").is_ok_and(|v| v == "off") {
            return false;
        }
        self.stats.lead_free = true;
        let misses = self.delta_misses(b, first);
        let key = self.plan_key_at("", b, first, &misses);
        self.stats.lead_free = false;
        plans_find(&key, b.len(), self.stats.nodes.max(1.0)).flatten().is_some_and(|k| k.5.is_some())
    }

    /// Records the work a rule's line did in the engine (`plan_work`, every order it ran in) on its kept plan, for
    /// the next run's planning budget (decision 0122).
    pub fn ran(key: PlanKey, work: f64) {
        plans_learnt(&key, Learnt::Ran(work));
    }

    /// Tests: `ran`, under the key `plan_rule_reused` keeps the rule's plan under now.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn ran_as_planned(&self, b: &Body<'_>, first: Option<usize>, work: f64) {
        Self::ran(self.plan_key("", b, first), work);
    }

    /// The key `plan_rule_reused` keeps a rule's plan under now (it reads the statistics: taken when planned).
    pub fn reused_key(&self, b: &Body<'_>, first: Option<usize>) -> PlanKey {
        self.plan_key("", b, first)
    }

    /// A stratum's plan searched again from its live counts between waves (`plan_rule_explained`), kept with the
    /// sizes it saw: while no size moved over `PRICE_DRIFT` times, the same search is not made again (decision
    /// 0090 step 5: in a session's run these searches were most of its planning). Outside a corpus run every one
    /// is searched.
    pub fn plan_rule_live(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        self.plan_rule_live_in(pf, b, first, None)
    }

    /// `plan_rule_live`; in an open round (decision 0203 §2, `round`), a searched line's choice is recorded there
    /// and the search's best kept, the round's choices made together after (`joins::finish_round`).
    pub fn plan_rule_live_in(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        round: Option<&mut Vec<joins::Choice>>,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        if with_plans(|p| p.is_none()) {
            return self.plan_inner(pf, b, first, None, true);
        }
        // A line planned with the program (decision 0361 step 5): no key, no cache, no price. Delta-led: not a
        // lead-free line's.
        if !self.stats.lead_free && self.prepared_sizes_hold(line_key(b, first)) && let Some(plan) = self.stats.prepared.take(line_key(b, first), self.stats.nodes, b, &self.stats.shapes) {
            self.log_assumed(line_key(b, first));
            super::super::profile::decision("prepared plans (decision 0361 step 5)", || format!("{}: a live plan taken as prepared, not searched or priced", b.rel(b.head())));
            return Ok((plan, None));
        }
        let misses = self.delta_misses(b, first);
        let key = self.plan_key_at("live ", b, first, &misses);
        // The state kept before the last (O-live-replan item 4): sizes that alternate between waves (a distinct
        // count of 1, then 3, then 1) find their earlier price here instead of searching again.
        let earlier = key ^ (1u128 << 127);
        let sizes = self.live_sizes_at(b, first, &misses);
        let cardinalities = 1 + usize::from(first.is_some()) + b.read_count();
        // The last price, and the work of the order when it was searched.
        let kept = plans_find(&key, b.len(), self.stats.nodes.max(1.0)).flatten().and_then(|k| Some((k.4.clone()?, k.1)));
        // Keeps `got` priced at `sizes` under `key`, the state it replaces under `earlier`.
        let keep = |got: &(Plan, Option<super::super::profile::RulePlan>), sizes: Vector<f64>, searched: Option<f64>| {
            with_plans(|p| {
                if let Some(p) = p.as_ref() {
                    let then = plans_get(&key);
                    // The work its line did when it last ran (decision 0122), kept with the plan.
                    let ran = then.as_ref().and_then(|k| k.5);
                    // A search's order, at its work; or the kept order re-priced, as it was kept.
                    let entry: (Arc<[Step]>, f64, Option<Arc<super::super::profile::RulePlan>>, f64) = match (searched, &then) {
                        (Some(work), _) => (got.0.0.clone().into(), work, None, 0.0),
                        (None, Some(k)) => (k.0.clone(), k.1, k.2.clone(), k.3),
                        (None, None) => return,
                    };
                    if let Some(then) = then {
                        plans_put(p, earlier, then);
                    }
                    plans_put(p, key, (entry.0, entry.1, entry.2, entry.3, Some(Arc::new(Priced { sizes, got: got.clone() })), ran));
                }
            });
        };
        // A line with work queued for its next plan (decision 0203) is searched.
        let line = (joins::any_noted() || joins::pricing()).then(|| self.plan_key_at("", b, first, &misses));
        let kept = if line.is_some_and(|l| joins::pending(&l)) { None } else { kept };
        if let Some((priced, searched)) = &kept {
            let exact = Self::exact_reprices(b);
            if !exact && near(&priced.sizes, &sizes) && self.valid_live_driver(&priced.got.0.0, b, first) {
                super::super::profile::decision("plan cache (decision 0038)", || format!("a live replan kept: no size it reads moved over {PRICE_DRIFT}x"));
                return Ok(priced.got.clone());
            }
            let alternate = plans_get(&earlier).and_then(|k| k.4);
            if let Some(alt) = alternate
                && !exact
                && near(&alt.sizes, &sizes)
                && self.valid_live_driver(&alt.got.0.0, b, first)
            {
                super::super::profile::decision("plan cache (decision 0038)", || format!("a live replan kept: the state before the last, no size moved over {PRICE_DRIFT}x"));
                return Ok(alt.got.clone());
            }
            // A size moved: the kept order is priced again (no search). It is kept:
            // - when its work is under what a search would cost (`search_rows`): a search could save less than it
            //   costs (O-live-replan item 1; 89% of live searches found the order they had);
            // - when the body has one positive atom, whose order is forced (item 5);
            // - otherwise while the distributions it reads are near in proportion to the nodes (item 3) and its work
            //   grew less than `REPLAN` times or by fewer than `REPLAN_ROWS` rows over its work when searched.
            let then = *searched;
            let repriced = {
                let _span = super::super::profile::span(|| "re-price".into());
                self.plan_inner(pf, b, first, Some(&priced.got.0.0), false)
            };
            let positive = (0..b.len()).filter(|&i| matches!(b.view(i), Lit::Atom(a) if !a.neg()) || matches!(b.view(i), Lit::Agg { .. })).count();
            let distributions_near = || {
                let scale = sizes[0] / priced.sizes.first().copied().unwrap_or(1.0).max(1.0);
                priced.sizes.len() >= cardinalities && sizes.len() >= cardinalities && near_distributions(&priced.sizes[cardinalities..], &sizes[cardinalities..], scale, b.len())
            };
            let why = match &repriced {
                Err(_) => Some("the kept order no longer runs"),
                Ok((plan, _)) if !self.valid_live_driver(&plan.0, b, first) => Some("the kept order's driver is not live here"),
                Ok(_) if positive <= 1 => None,
                Ok((plan, _)) if plan.1 <= search_rows(b, first) => None,
                Ok(_) if !distributions_near() => Some("the distributions it reads moved, in proportion to the nodes"),
                Ok((plan, _)) if !(plan.1 <= REPLAN * then.max(1.0) || plan.1 - then <= REPLAN_ROWS) => Some("its work grew over 4x, by over 10000 rows"),
                Ok(_) => None,
            };
            if let Some(why) = why {
                super::super::profile::decision("live replans searched (decision 0038)", || format!("searched again: {why}"));
                #[derive(Default)]
                struct ReplansShown(std::sync::atomic::AtomicU64);
                if std::env::var_os("RERAIL_PLAN_CACHE_WHY").is_some() && super::super::profile::local::<ReplansShown>().0.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 40 {
                    let work = repriced.as_ref().map(|(p, _)| p.1).unwrap_or(-1.0);
                    eprintln!("live searched {} :- {} literals, first {first:?}: {why}: work {work} (searched {then}, a search {}), sizes {sizes:?}, kept sizes {:?}", b.show_head(), b.len(), search_rows(b, first), priced.sizes);
                }
            }
            if let Ok((plan, _)) = repriced
                && why.is_none()
            {
                super::super::profile::decision("plan cache (decision 0038)", || {
                    if positive <= 1 { "a live replan kept, re-priced: one positive atom, its order forced".into() }
                    else if plan.1 <= search_rows(b, first) { "a live replan kept, re-priced: its work is under a search's".into() }
                    else { "a live replan kept, re-priced: its work grew little".into() }
                });
                let got = (plan, priced.got.1.clone());
                keep(&got, sizes, None);
                return Ok(got);
            }
        }
        if kept.is_none() {
            super::super::profile::decision("live replans searched (decision 0038)", || "searched: no plan kept under its key".into());
        }
        // Without its EXPLAIN (item 2): the caller asks for it (`explain_order`) only when it takes a new order.
        let mut cx = joins::SearchCx::default();
        let got = {
            let _span = super::super::profile::span(|| "search".into());
            self.plan_inner_in(pf, b, first, None, false, &mut cx)?
        };
        let got = match line {
            Some(line) => self.decide(pf, b, first, line, got, cx.runners_up, cx.steps_of, round),
            None => got,
        };
        // Its work as searched (for live replans, the second field), against which a re-pricing is judged.
        keep(&got, sizes, Some(got.0.1));
        Ok(got)
    }

    /// Decision 0203 §2: the choice of a searched line's order. `got` is the search's best; its runners-up
    /// (`alternatives`, handed back in its `joins::SearchCx`) and the line's proposals re-priced now are its candidates. Decision 0243: a wider
    /// search is not run here: the line asks for it at its end, and the background serves it. A line with no note and no batch pricer takes
    /// the search's best at once. In an open round (`round`) the choice is recorded and the best kept.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    fn decide(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, key: PlanKey, got: (Plan, Option<super::super::profile::RulePlan>), alternatives: Vec<(Vec<Step>, f64)>, steps_of: Vec<(Vec<Step>, Vec<super::super::profile::StepPlan>)>, round: Option<&mut Vec<joins::Choice>>) -> (Plan, Option<super::super::profile::RulePlan>) {
        if !joins::on() {
            return got;
        }
        if !joins::noted(&key) && !joins::pricing() {
            return got;
        }
        let mut candidates = vec![joins::Candidate { crosses: b.crosses(&got.0.0), order: got.0.0.clone(), est: got.0.1, steps: Vec::new() }];
        candidates.extend(alternatives.into_iter().map(|(order, est)| joins::Candidate { crosses: b.crosses(&order), order, est, steps: Vec::new() }));
        {
            for o in joins::proposals(&key) {
                if let Ok(((order, est, _), _)) = self.plan_inner(pf, b, first, Some(&o), false)
                    && self.valid_live_driver(&order, b, first)
                {
                    candidates.push(joins::Candidate { crosses: b.crosses(&order), order, est, steps: Vec::new() });
                }
            }
        }
        let mut seen: Vec<Vec<Step>> = Vec::new();
        candidates.retain(|c| if seen.contains(&c.order) { false } else { seen.push(c.order.clone()); true });
        // Decision 0354: with a batch pricer (the learned join model), each candidate's steps as its features.
        if joins::pricing() {
            let _span = super::super::profile::span(|| "join model: features".into());
            // A candidate the statistics price over `joins::feature_span` times the best's is not in play (the model's
            // corrections are a few times, not hundreds): it keeps its price, and is not explained.
            let best = candidates.iter().map(|c| c.est).fold(f64::INFINITY, f64::min).max(1.0);
            for (i, c) in candidates.iter_mut().enumerate() {
                if c.est > joins::feature_span() * best {
                    continue;
                }
                // The search's own steps where it priced the order (the best, the runners-up); else the search's best
                // record, or one explained here (a proposal re-priced).
                let made;
                let x = match (steps_of.iter().find(|(o, _)| *o == c.order), i, &got.1) {
                    (Some((_, st)), _, _) => {
                        made = super::super::profile::RulePlan { steps: st.clone(), ..Default::default() };
                        &made
                    }
                    (None, 0, Some(x)) => x,
                    _ => match self.explain_order(pf, b, first, &c.order) {
                        Some(x) => {
                            made = x;
                            &made
                        }
                        None => continue,
                    },
                };
                c.steps = step_samples(self, b, &c.order, x, None, first.is_none(), "model").unwrap_or_default();
            }
        }
        let mut choice = joins::Choice { key, candidates, chosen: 0, why: "" };
        if let Some(round) = round {
            round.push(choice);
            return got;
        }
        joins::choose(std::slice::from_mut(&mut choice));
        if choice.chosen == 0 {
            return got;
        }
        super::super::profile::decision("join choices (decision 0203)", || format!("{}: {}", b.head_text(), choice.why));
        joins::log(|| format!("choice {}: {} ({} candidates)", b.head_text(), choice.why, choice.candidates.len()));
        self.plan_inner(pf, b, first, Some(&choice.candidates[choice.chosen].order), got.1.is_some()).unwrap_or(got)
    }

    /// Decision 0203 §5: a wider search of a line, best first: the exact search up to `joins::WIDE_GREEDY` joins
    /// with its runners-up, and random connected orders (`joins::random_orders`), each priced with the statistics
    /// as they are (the exact pair statistics among them).
    pub fn explore(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>) -> Vec<(Vec<Step>, f64)> {
        let mut out: Vec<(Vec<Step>, f64)> = Vec::new();
        let mut cx = joins::SearchCx { wide: true, ..Default::default() };
        if let Ok(((order, work, _), _)) = self.plan_inner_in(pf, b, first, None, false, &mut cx) {
            out.push((order, work));
            out.extend(cx.runners_up);
        }
        let js: Vector<usize> = (0..b.len()).filter(|&i| b.is_join(i)).collect();
        let vars: Vec<u128> = js.iter().map(|&j| b.vars(j).iter().fold(0u128, |m, v| m | 1u128 << (v.index() % 128))).collect();
        let start = first.and_then(|f| js.iter().position(|&j| j == f));
        let mut rng = joins::Rng::new(b.observed_key());
        for o in joins::random_orders(&vars, start, joins::RANDOM_ORDERS, &mut rng) {
            let Some(order) = Self::with_filters(b, o.iter().map(|&k| js[k])) else { continue };
            if let Ok(((order, work, _), _)) = self.plan_inner(pf, b, first, Some(&order), false)
                && self.valid_live_driver(&order, b, first)
            {
                out.push((order, work));
            }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut seen: Vec<Vec<Step>> = Vec::new();
        out.retain(|(o, _)| if seen.contains(o) { false } else { seen.push(o.clone()); true });
        out
    }

    /// The body's literals in the join order `joins`, each filter placed as soon as it is ready; `None` where one
    /// never is.
    fn with_filters(b: &Body<'_>, joins: impl Iterator<Item = usize>) -> Option<Vec<Step>> {
        let mut filters: Vector<usize> = (0..b.len()).filter(|&i| !b.is_join(i)).collect();
        let (mut out, mut bound) = (Vec::with_capacity(b.len()), VarSet::new());
        let place = |out: &mut Vec<Step>, bound: &mut VarSet, filters: &mut Vector<usize>| {
            let mut progressed = true;
            while progressed {
                progressed = false;
                if let Some(k) = filters.iter().position(|&f| b.ready(f, bound)) {
                    let f = filters.remove(k);
                    out.push(Step { at: f, mode: None });
                    bound.extend(b.vars(f));
                    progressed = true;
                }
            }
        };
        place(&mut out, &mut bound, &mut filters);
        for j in joins {
            out.push(Step { at: j, mode: None });
            bound.extend(b.vars(j));
            place(&mut out, &mut bound, &mut filters);
        }
        filters.is_empty().then_some(out)
    }

    /// Decision 0203 §3: `order`'s price for the `delta` rows its delta atom (`first`) read, the delta's rows set to
    /// them while priced. A seed's (`first` none) is its price.
    /// Decision 0206: the best order of `b` reading `rows` rows of atom `at` (the rows a cut join left), as a delta
    /// is read.
    pub(in crate::code_rule_dsl) fn plan_for_rows(&mut self, pf: Fields<'_>, b: &Body<'_>, at: usize, rows: f64) -> Option<Vec<Step>> {
        self.plan_for_rows_in(pf, b, at, rows, &mut joins::SearchCx::default())
    }

    /// `plan_for_rows` under `cx`: its runners-up handed back there (decision 0207's trials).
    /// Decision 0361 step 5 with 0203: a line running the order prepared for it (planned with the program, from its
    /// layouts' estimates), checked as heavy (`joins::check`: past a search's work, then at each doubling), is searched
    /// from now on in this run: its key returned, for the caller to plan it again with the run's statistics. A prepared
    /// order that is only worse than another is priced right by those statistics and so is never slow (§3); this
    /// finds it at a search's price, once a line, where its work pays for one (decision 0122). The order the search
    /// gives is the one kept (`decide`), so a later run starts from it. Its assumed sizes against the run's, in the
    /// profile: the estimate and what it met.
    /// Whether a line running the order prepared for it has done `work` past `joins::slow_factor` times what that plan
    /// priced it at (at least a search's work, `SEARCH_WORK`: a search is never made for less than it costs). Checked
    /// at every chunk, as it costs a lookup: the prepared price is the plan's, not one worked out again.
    #[doc(hidden)]
    pub fn prepared_horribly_slow(&self, b: &Body<'_>, firsts: &[Option<usize>], running: &[Step], work: f64) -> bool {
        firsts.iter().filter_map(|f| self.stats.prepared.0.get(&line_key(b, *f))).find(|p| same_order(&p.order, running)).is_some_and(|p| {
            work > joins::slow_factor() * (p.work_per_node * self.stats.nodes.max(1.0)).max(SEARCH_WORK)
        })
    }

    /// Whether line `line`'s prepared plan (decision 0361 step 5) still prices what the run holds: each relation it
    /// assumed a size of, past those still being solved, within `REPLAN` times of its size now, or off by under
    /// `REPLAN_ROWS` rows. A plan made before a derived relation had rows took its default size: the data layer's
    /// `modname_rr_dk` assumed `modnode` 1,048,576 rows (a fan of 3,495 a document) where it holds one a document,
    /// looked up every node of each document by `docof` first (158,739 rows), and ran under the slowness that would
    /// search it again (`prepared_horribly_slow`).
    fn prepared_sizes_hold(&self, line: u128) -> bool {
        // `RERAIL_PREPARED_SIZES=off`: every prepared plan taken as it is (the comparison).
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_PREPARED_SIZES").is_ok_and(|v| v == "off")) {
            return true;
        }
        let n = self.stats.nodes.max(1.0);
        self.stats.prepared.assumed(line).iter().all(|(r, per)| {
            if self.stats.solving.contains(r.as_str()) {
                return true;
            }
            let (then, now) = (per * n, self.card(r));
            (then.max(1.0) <= REPLAN * now.max(1.0) && now.max(1.0) <= REPLAN * then.max(1.0)) || (then - now).abs() <= REPLAN_ROWS
        })
    }

    /// Q290's measurement (`prepared::sizes_log`): a prepared plan taken for `line`, each relation it assumed a size of
    /// against what this model holds of it, rows per node. A relation still being solved is left out (its rows so far).
    fn log_assumed(&self, line: u128) {
        let Some(log) = prepared::sizes_log() else { return };
        use std::io::Write as _;
        let n = self.stats.nodes.max(1.0);
        let mut log = log.lock();
        for (r, per) in self.stats.prepared.assumed(line) {
            if !self.stats.solving.contains(r) {
                let _ = writeln!(log, "seen\t{r}\t{per}\t{}\t{n}", self.card(r) / n);
            }
        }
    }

    /// Decision 0361 step 6: a running line's rows step by step (`steps`, the executors' counts, decision 0203) against
    /// the facts its probes were priced by. A probe returning past `shapes::BROKEN_BY` times the most its relation's key
    /// or fan-out lets it, a probe on average, breaks that fact: the run notes it (`shapes::Broken`), names it in the
    /// profile (and on stderr in a strict run), and this model's shapes leave the relation out, as every later model's
    /// do (`Shapes::for_run`): planned from statistics for the rest of the run. Whether a fact broke here.
    #[doc(hidden)]
    pub fn layout_broken(&mut self, b: &Body<'_>, order: &[Step], steps: &[(u64, u64)]) -> bool {
        if self.stats.shapes.is_empty() || order.len() != steps.len() {
            return false;
        }
        let mut bound = VarSet::new();
        let mut broke = false;
        for (k, s) in order.iter().enumerate() {
            if k > 0
                && s.mode.is_none()
                && let Some(a) = b.atom(s.at).filter(|a| !a.neg())
            {
                let rel = b.rel(a);
                let cols: Vector<usize> = b.args(s.at).iter().enumerate().filter(|(_, t)| t.var().is_some_and(|v| bound.contains(v)) || b.constant(**t).is_some()).map(|(c, _)| c).collect();
                let (into, made) = steps[k];
                if let Some(fact) = self.stats.shapes.broken_at(rel, &cols, into, made) {
                    if shapes::note_broken(rel, fact.clone()) {
                        let text = format!("{rel}: {fact} broken: {into} probes made {made} rows, in {}; planned from statistics for the rest of the run", b.head_text());
                        if super::super::profile::strict() {
                            eprintln!("rerail: a layout fact broken (decision 0361 step 6): {text}");
                        }
                        super::super::profile::decision("broken layout facts (decision 0361 step 6)", || text);
                    }
                    broke = true;
                }
            }
            bound.extend(b.vars(s.at));
        }
        if broke {
            self.stats.shapes = shapes::Shapes::for_run(std::sync::Arc::clone(&self.stats.shapes));
        }
        broke
    }

    #[doc(hidden)]
    pub fn prepared_heavy(&self, b: &Body<'_>, firsts: &[Option<usize>], running: &[Step]) -> Option<u128> {
        let (line, p) = firsts.iter().map(|f| line_key(b, *f)).find_map(|k| self.stats.prepared.0.get(&k).filter(|p| same_order(&p.order, running)).map(|p| (k, p)))?;
        let fresh = with_plans(|s| s.is_some_and(|s| s.prepared_searched.lock().insert(line)));
        if !fresh {
            return None;
        }
        prepared::run_counts().searched.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        super::super::profile::decision("prepared plans (decision 0361 step 5)", || {
            let n = self.stats.nodes.max(1.0);
            let met: Vec<String> = p.assumed.iter().map(|(r, per)| format!("{r} assumed {:.0} rows, holds {:.0}", per * n, self.card(r))).collect();
            format!("{}: heavy on its prepared order, searched{}{}", b.head_text(), if met.is_empty() { "" } else { "; " }, met.join(", "))
        });
        Some(line)
    }

    /// The rows after each step of `order`, as the search prices it (`StepRows`): what a running line's counts are
    /// checked against (`joins::step_miss`), its widest step among them. A pricing, not a search.
    pub(in crate::code_rule_dsl) fn order_step_rows(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, order: &[Step]) -> Option<Vector<f64>> {
        let explain = explaining(true);
        let step_rows = rerail_prof::code_rule_dsl::logic::profile::bind(StepRows(true));
        let got = self.plan_inner(pf, b, first, Some(order), true);
        drop(step_rows);
        drop(explain);
        got.ok().and_then(|(_, x)| x).map(|x| x.steps.iter().map(|s| s.rows).collect())
    }

    /// A running line's miss against its order's step rows (`joins::step_miss`), once it has done a few searches'
    /// work and is not flagged in that order. The step rows are priced once an order (`expected`), so a line too
    /// small to matter is never priced (decision 0122). `RERAIL_JOIN_MISSES=off` checks none (a measurement aid).
    #[allow(clippy::too_many_arguments)]
    pub fn line_miss(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, order: &[Step], key: PlanKey, steps: &[(u64, u64)], expected: &mut Option<(Vec<Step>, Vector<f64>)>) -> Option<joins::Miss> {
        let work = super::super::profile::plan_work(steps) as f64;
        if !rerail_prof::code_rule_dsl::logic::profile::setting(|| !std::env::var("RERAIL_JOIN_MISSES").is_ok_and(|v| v == "off")) || work < joins::slow_factor() * SEARCH_WORK || positive_atoms(b) < 2 || joins::flagged(key, order) {
            return None;
        }
        if expected.as_ref().is_none_or(|(o, _)| !same_order(o, order)) {
            *expected = Some((order.to_vec(), self.order_step_rows(pf, b, first, order).unwrap_or_default()));
        }
        expected.as_ref().and_then(|(_, e)| joins::step_miss(e, steps, SEARCH_WORK))
    }

    /// A mispredicted line, step by step (`RERAIL_JOINS_LOG`, decision 0488's measure of what the counters do not
    /// price): each step's literal, the rule it was priced by, its rows priced, and the bindings in and rows out it
    /// made so far (`steps`).
    pub fn describe_miss(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, order: &[Step], steps: &[(u64, u64)]) -> String {
        let explain = explaining(true);
        let got = self.explain_order(pf, b, first, order);
        drop(explain);
        let Some(x) = got else { return "no explain".into() };
        x.steps
            .iter()
            .enumerate()
            .map(|(k, st)| {
                let (i, o) = steps.get(k).copied().unwrap_or_default();
                format!("[{k}] {} by {} ({}): priced {:.1} rows, made {o} of {i} in", st.literal, st.access, if st.basis.is_empty() { "-" } else { &st.basis }, st.rows)
            })
            .chain((0..b.len()).filter_map(|i| b.plain_atom(i).map(|a| b.rel(a))).collect::<std::collections::BTreeSet<_>>().into_iter().map(|r| {
                let w = b.args((0..b.len()).find(|&i| b.plain_atom(i).is_some_and(|a| b.rel(a) == r)).unwrap()).len();
                let ndv: Vec<String> = (0..w).map(|c| self.ndv.at(r, c).map_or("-".into(), |n| format!("{n:.0}"))).collect();
                format!("stats {r}: {:.0} rows (card {:?}), ndv [{}]{}{}", self.card(r), self.stats.card.get(r), ndv.join(", "), if self.stats.solving.contains(r) { ", solving" } else { "" }, if self.stats.counts.at(r, 0).is_some() { ", counted" } else { "" })
            }))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    pub fn plan_for_rows_in(&mut self, pf: Fields<'_>, b: &Body<'_>, at: usize, rows: f64, cx: &mut joins::SearchCx) -> Option<Vec<Step>> {
        let rel = b.atom(at).map(|a| b.rel(a).to_owned())?;
        let was = self.stats.delta_rows.insert(rel.clone(), rows.max(1.0));
        let got = self.plan_inner_in(pf, b, Some(at), None, false, cx).ok().map(|((order, _, _), _)| order);
        match was {
            Some(v) => self.stats.delta_rows.insert(rel, v),
            None => self.stats.delta_rows.remove(&rel),
        };
        got
    }

    pub fn price_for_delta(&mut self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, order: &[Step], delta: f64) -> Option<f64> {
        let rel = first.and_then(|f| b.atom(f)).map(|a| b.rel(a).to_owned());
        let was = rel.as_ref().map(|r| self.stats.delta_rows.insert(r.clone(), delta.max(1.0)));
        let got = self.plan_inner(pf, b, first, Some(order), false).ok().map(|((_, w, _), _)| w);
        if let (Some(r), Some(was)) = (rel, was) {
            match was {
                Some(v) => self.stats.delta_rows.insert(r, v),
                None => self.stats.delta_rows.remove(&r),
            };
        }
        got
    }

    /// A live order's EXPLAIN, priced as the search priced it: made only when a replan takes a new order.
    pub fn explain_order(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, order: &[Step]) -> Option<super::super::profile::RulePlan> {
        let _span = super::super::profile::span(|| "explain order".into());
        self.plan_inner(pf, b, first, Some(order), true).ok().and_then(|(_, x)| x)
    }

    /// `plan_search`, under `RERAIL_STATS_SKEW` (a measurement aid, decision 0096): planned with each column's
    /// fanout and distinct values skewed by a fixed factor in [1/f, f]; a search is also made with the statistics as
    /// they are, and the skewed order priced with them, so `RERAIL_STATS_SKEW_LOG` gets the regret: the skewed
    /// order's work over the best order's, by the true statistics.
    /// The join shape directives on `head`'s rules.
    fn shapes_for(&self, head: &str) -> Vec<ShapeView<'_>> {
        self.shapes.on(head)
    }

    /// The rule's join shape directives as waits of its joins (`.shape`, O-join-shape-directives): `(join, any of the
    /// joins it waits for, the variables it waits for, the directive's text)`. A join is held back until a literal of
    /// the relation it waits for is joined, or the variables it waits for are bound; the delta that drives the rule
    /// (`first`) never is. Each wait is on the subset joined and what it binds, as a gate's is, so the search stays
    /// exact within them. `joins`: the body's join literals, in order.
    fn shape_waits<'s>(&'s self, b: &Body<'_>, first: Option<usize>, joins: &[usize]) -> Vec<(usize, Vector<usize>, Vec<VarSlot>, &'s str)> {
        let mut waits = Vec::new();
        for shape in self.shapes_for(b.rel(b.head())) {
            for (i, &bi) in joins.iter().enumerate() {
                // A literal read as written, or by its existence read (`rr_any_…`, decision 0709 §1): a `.shape`
                // on a relation read with wildcards held nothing back before (Q607).
                let reads = |a, written: &str| rerail_rr_syntax::code_rule_dsl::logic::front::ast::reads_written(b.rel(a), written);
                if first == Some(bi) || !b.atom(bi).is_some_and(|a| reads(a, shape.lit)) {
                    continue;
                }
                match &shape.wait {
                    ShapeWaitView::After(x) => {
                        let any: Vector<usize> = joins.iter().enumerate().filter(|&(j, &bj)| j != i && b.atom(bj).is_some_and(|a| reads(a, x))).map(|(j, _)| j).collect();
                        if !any.is_empty() {
                            waits.push((i, any, Vec::new(), shape.text));
                        }
                    }
                    ShapeWaitView::Bound(vars) => {
                        // The variables this literal reads: a literal of the relation that reads none of them is not
                        // held back (`public_candidate`'s two reads of `declarations`, the method's held back until its
                        // `id` is bound; the class's, which has no `id`, not).
                        let vars: Vec<VarSlot> = vars.iter().filter_map(|v| b.slot(v)).filter(|&s| b.vars(bi).contains(s)).collect();
                        if !vars.is_empty() {
                            waits.push((i, rerail_blocks::vector::Vector::new(), vars, shape.text));
                        }
                    }
                }
            }
        }
        waits
    }

    /// The search within the join shape directives on the rule (`.shape`, O-join-shape-directives). Where they leave no
    /// order, the search without them, said in the profile. Profiled, the search without them too: a directive whose
    /// order is the planner's own is no longer needed (estimates cannot judge it: a directive is written where they
    /// are wrong).
    pub fn plan_inner(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        fixed: Option<&[Step]>,
        explain: bool,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        self.plan_inner_in(pf, b, first, fixed, explain, &mut joins::SearchCx::default())
    }

    /// `plan_inner` under `cx` (decisions 0203, 0104): how wide the search is, and its runners-up, handed back. Its
    /// order's runs of tests in the order they cut rows soonest (`tests_ordered`).
    fn plan_inner_in(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        fixed: Option<&[Step]>,
        explain: bool,
        cx: &mut joins::SearchCx,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        let (mut plan, explained) = self.plan_inner_searched(pf, b, first, fixed, explain, cx)?;
        // A step's priced probes may come below the search's (`read_work`: a form's tests cheaper than a block's
        // probes): its callers read the total as work, 0 or more.
        plan.1 = plan.1.max(0.0);
        let ordered = tests_ordered(b, &mut plan.0);
        let lifted = fixed.is_none() && self.joins_lifted(pf, b, first, &mut plan);
        if !ordered && !lifted {
            return Ok((plan, explained));
        }
        // The order as reordered, explained once: an explanation of a given order (`explain_order`, `fixed`) is
        // made of it as it is, not ordered again. Through `explain_order`, each explanation planned the order again,
        // which `tests_ordered` changed again, without end (a stack overflow: 0729's keyed bodies, a gate beside a
        // policy's findings at nodes).
        let explained = match (explain, fixed) {
            (false, _) => explained,
            (true, None) => self.explain_order(pf, b, first, &plan.0),
            (true, Some(_)) => self.plan_inner_searched(pf, b, first, Some(&plan.0), true, cx)?.1,
        };
        Ok((plan, explained))
    }

    /// The search places each filter as soon as it is ready, so a `let` (a split, a computed value) runs before every
    /// join after it, though a join may need none of what it makes: `rf_via_member`'s `split_dot(q, m, x)` split 22
    /// names and its `!rf_bare_imported(m, x)` tested them before `rf_member_import(q, t)`, which keeps none of them,
    /// read them. A join is lifted over the filters before it, back to where what it reads is bound, where those
    /// filters hold a `let`, none binds what the join reads and none reads what it binds; the order is kept where it is
    /// priced (as a fixed order is, `plan_inner`) as less work than the one before. Whether it changed.
    fn joins_lifted(&self, pf: Fields<'_>, b: &Body<'_>, first: Option<usize>, plan: &mut Plan) -> bool {
        let lets = |order: &[Step]| {
            let mut bound = VarSet::new();
            order.iter().any(|st| {
                let is_let = matches!(b.view(st.at), Lit::Cmp { .. }) && !b.vars(st.at).is_subset(&bound);
                bound.extend(b.vars(st.at));
                is_let
            })
        };
        if !lets(&plan.0) {
            return false;
        }
        // A fixed order's price, in every run (an explained one's is profiled runs' only).
        let price = |order: &[Step]| self.plan_inner(pf, b, first, Some(order), false).ok().map(|(p, _)| (p.1, p.2));
        let Some(mut best) = price(&plan.0) else { return false };
        let mut changed = false;
        let mut j = 1;
        while j < plan.0.len() {
            let order = &plan.0;
            // What is bound before each step.
            let mut before: Vec<VarSet> = Vec::with_capacity(order.len());
            let mut bound = VarSet::new();
            for st in order {
                before.push(bound.clone());
                bound.extend(b.vars(st.at));
            }
            let at = order[j].at;
            if !b.is_join(at) {
                j += 1;
                continue;
            }
            let vars = b.vars(at);
            let reads = vars.minus(&vars.minus(&before[j]));
            let binds = vars.minus(&reads);
            let (mut p, mut over_let) = (j, false);
            // The first step stays first.
            while p > 1 {
                let k = p - 1;
                let kv = b.vars(order[k].at);
                let made = kv.minus(&before[k]);
                if b.is_join(order[k].at) || !made.is_disjoint(&reads) || !kv.is_disjoint(&binds) {
                    break;
                }
                over_let |= matches!(b.view(order[k].at), Lit::Cmp { .. }) && !made.is_empty();
                p = k;
            }
            if over_let && p < j {
                let mut cand = order.clone();
                let st = cand.remove(j);
                cand.insert(p, st);
                // As a fixed order is priced: its runs of tests ordered.
                tests_ordered(b, &mut cand);
                if let Some(x) = price(&cand)
                    && x.0 < best.0
                {
                    best = x;
                    plan.0 = cand;
                    changed = true;
                }
            }
            j += 1;
        }
        if changed {
            (plan.1, plan.2) = best;
        }
        changed
    }

    /// The search `plan_inner_in` makes, its order as the search placed each filter: as soon as it is ready.
    fn plan_inner_searched(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        fixed: Option<&[Step]>,
        explain: bool,
        cx: &mut joins::SearchCx,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        // A line planned with the program from its layouts (decision 0361 step 5): taken as kept, not searched.
        if fixed.is_none()
            && !self.stats.lead_free
            && self.prepared_sizes_hold(line_key(b, first))
            && let Some(plan) = self.stats.prepared.take(line_key(b, first), self.stats.nodes, b, &self.stats.shapes)
        {
            self.log_assumed(line_key(b, first));
            super::super::profile::decision("prepared plans (decision 0361 step 5)", || format!("{}: a line's plan taken as prepared, not searched", b.rel(b.head())));
            if std::env::var("RERAIL_PLAN_SHOW").is_ok_and(|r| r.split(',').any(|name| name == b.rel(b.head()))) {
                eprintln!("plan show {} prepared: work {:.1} rows {:.1}: {}", b.show_head(), plan.1, plan.2, b.shown(&plan.0).join(" , "));
            }
            let explained = if explain { self.explain_order(pf, b, first, &plan.0) } else { None };
            return Ok((plan, explained));
        }
        if self.shapes_for(b.rel(b.head())).is_empty() || rerail_prof::code_rule_dsl::logic::profile::bound::<NoShapes>().0 {
            return self.plan_unshaped(pf, b, first, fixed, explain, cx);
        }
        let free = |this: &Self, explain: bool, cx: &mut joins::SearchCx| {
            let _unshaped = rerail_prof::code_rule_dsl::logic::profile::bind(NoShapes(true));
            this.plan_unshaped(pf, b, first, None, explain, cx)
        };
        match self.plan_unshaped(pf, b, first, fixed, explain, cx) {
            Ok(got) => {
                // The directives that hold back a step of this search: those of the rule's body as searched.
                let joins: Vector<usize> = (0..b.len()).filter(|&i| b.is_join(i)).collect();
                let used: Vec<String> = {
                    let mut t: Vec<String> = self.shape_waits(b, first, &joins).iter().map(|w| w.3.to_owned()).collect();
                    t.dedup();
                    t
                };
                if fixed.is_none()
                    && super::super::profile::on()
                    && !used.is_empty()
                    && let Ok(own) = free(self, false, &mut joins::SearchCx { wide: cx.wide, ..Default::default() })
                {
                    let head = b.head_text();
                    if b.shown(&own.0.0) == b.shown(&got.0.0) {
                        super::super::profile::decision("a join shape directive no longer needed (O-join-shape-directives)", || format!("{head}: the planner's own order is the directive's ({})", used.join("; ")));
                    } else {
                        super::super::profile::decision("join shape directives (O-join-shape-directives)", || format!("{head}: est work {:.0}, the planner's own {:.0} ({})", got.0.1, own.0.1, used.join("; ")));
                    }
                }
                Ok(got)
            }
            // A kept order the directives do not admit is searched again by the caller.
            Err(e) if fixed.is_some() => Err(e),
            Err(e) => {
                let head = b.head_text();
                super::super::profile::decision("a join shape directive that cannot hold (O-join-shape-directives)", || format!("{head}: no order within its directives ({e}); planned without them"));
                free(self, explain, cx)
            }
        }
    }

    fn plan_unshaped(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        fixed: Option<&[Step]>,
        explain: bool,
        cx: &mut joins::SearchCx,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        // A demand-restricted aggregate enumerates witnesses from its requested keys. Statistics
        // must not reorder that boundary into a scan of the global witness universe. A recursive
        // delta, when supplied, remains the driver. The prefix is reserved by RR lowering.
        let first = first.or_else(|| b.demand_first());
        if skew_setting().is_none() {
            let got = self.plan_search(pf, b, first, fixed, explain, cx)?;
            // A demanded relation's rule led by a scan its demand does not bound is searched again from the demand
            // (Q59; `Body::demand_bounds_lead`).
            if first.is_none()
                && fixed.is_none()
                && let Some(d) = b.own_demand()
                && got.0.0.first().is_some_and(|s| !b.demand_bounds_lead(s.at))
            {
                return self.plan_search(pf, b, Some(d), None, explain, cx);
            }
            return Ok(got);
        }
        let skewing = rerail_prof::code_rule_dsl::logic::profile::bind(Skewing(true));
        let got = self.plan_search(pf, b, first, fixed, explain, cx);
        drop(skewing);
        let got = got?;
        if fixed.is_none()
            && std::env::var_os("RERAIL_STATS_SKEW_LOG").is_some()
            && let Ok((truth, _)) = self.plan_search(pf, b, first, None, false, &mut joins::SearchCx::default())
            && let Ok((priced, _)) = self.plan_search(pf, b, first, Some(&got.0.0), false, &mut joins::SearchCx::default())
        {
            use std::io::Write as _;
            // The run's own (opened once a run, decision 0442).
            let log = crate::code_rule_dsl::logic::run::setting(|| std::env::var_os("RERAIL_STATS_SKEW_LOG").and_then(|p| std::fs::OpenOptions::new().create(true).append(true).open(p).ok()).map(|f| std::sync::Arc::new(std::sync::Mutex::new(f))));
            if let Some(f) = log {
                let same = b.shown(&got.0.0) == b.shown(&truth.0);
                let head = b.head_text();
                let _ = writeln!(f.lock().unwrap(), "{:.6}\t{}\t{:.1}\t{:.1}\t{head}", priced.1 / truth.1.max(1e-9), u8::from(same), priced.1, truth.1);
            }
        }
        Ok(got)
    }

    /// The search, or with `fixed`, the pricing of that order (an error where it cannot run).
    fn plan_search(
        &self,
        pf: Fields<'_>,
        b: &Body<'_>,
        first: Option<usize>,
        fixed: Option<&[Step]>,
        explain: bool,
        cx: &mut joins::SearchCx,
    ) -> Result<(Plan, Option<super::super::profile::RulePlan>)> {
        let stats = &self.stats;
        let head = b.head_text();
        let rule = b.observed_key();
        let exact = joins::exact_for(rule);
        if fixed.is_none() {
            cx.runners_up.clear();
            cx.steps_of.clear();
        }
        // var → the constant an equality binds it to (`$k = #k1207`): read as the constant where an atom reads it.
        let mut consts: HashMap<VarSlot, Constant> = HashMap::new();
        for l in 0..b.len() {
            if let Lit::Cmp { l: x, op: CmpOp::Eq, r: y } = b.view(l) {
                match (x, y) {
                    (TermRef::Var(v), t) | (t, TermRef::Var(v)) if b.constant(t).is_some() => {
                        consts.insert(v, b.constant(t).expect("a constant"));
                    }
                    _ => {}
                }
            }
        }
        let constant_of = |t: TermRef<'_>| b.constant(t).or_else(|| t.var().and_then(|v| consts.get(&v).cloned()));
        // Those variables: bound, each is a constant, so it joins nothing. An atom that shares only such a variable
        // with what is joined is a cross product (Q220: `p299_attempt`'s `kind($m, $k)` after `$k = #k1249` read
        // every node of the kind for each of 15 k texts, 1.16 M rows for none kept, where `text($n, $t)` joined).
        let pinned = VarSet::of(consts.keys().copied());
        let joins_with = |t: TermRef<'_>, bound: &VarSet| matches!(t, TermRef::Var(v) if bound.contains(v) && !pinned.contains(v));
        let binds_some = |bound: &VarSet| !bound.minus(&pinned).is_empty();
        // var → constant kind, from kind($v, "k") atoms (the kind a constant, or a variable an equality binds to one).
        let mut kinds: HashMap<VarSlot, String> = HashMap::new();
        for l in 0..b.len() {
            if let Some(a) = b.plain_atom(l)
                && !a.neg()
                && b.rel(a) == "kind"
                && let (TermRef::Var(v), Some(k)) = (b.args(l)[0], constant_of(b.args(l)[1]))
            {
                // Lowered programs' kinds are kind atoms, and their statistics are keyed by the atoms' text.
                kinds.insert(v, match k {
                    Constant::Str(s) => s,
                    Constant::Int(i) => i.to_string(),
                });
            }
        }
        // var → the subtree size of a part: `field($p, f, $c)` or `child($p, $c, i)` with $p's kind known and $c's
        // not. A part's subtree is at most its parent's, so `within($n, $c)` read from $c is priced at the parent's
        // size (t50 step 4: a function's body, `field($g, "body", $b)`, was priced as a node with children, 3 to 5
        // nodes, and the plan enumerated every function's body from it). A field's part is priced closer: the mean
        // size of the kinds that field's children have under a parent of that kind (`Fielded::part_size`). A
        // function's `body` is about the function; its `parameters` are a few nodes, and priced at the function's
        // size they tied with the function's every node by `nearest`, which the plan of `def_outside` then read.
        let mut part_of: HashMap<VarSlot, f64> = HashMap::new();
        for l in 0..b.len() {
            if let Some(a) = b.plain_atom(l)
                && !a.neg()
            {
                let args = b.args(l);
                let (p, c, f) = match (b.rel(a), args.len()) {
                    ("field", 3) => (args[0], args[2], b.constant(args[1])),
                    ("child", 3) => (args[0], args[1], None),
                    _ => continue,
                };
                if let (TermRef::Var(p), TermRef::Var(c)) = (p, c)
                    && !kinds.contains_key(&c)
                    && let Some(k) = kinds.get(&p)
                {
                    let field = f.map(|f| match f { Constant::Str(s) => s, Constant::Int(i) => i.to_string() });
                    let size = field.and_then(|f| self.stats.fields.part_size(k, &f, &self.stats.tree)).or_else(|| self.stats.tree.size(k));
                    if let Some(size) = size {
                        part_of.insert(c, size);
                    }
                }
            }
        }
        // The same binding domains are used by many candidate prefixes. Read the existing statistics once
        // per search, with no input recount and no additional SQL.
        let binding_domains: Vec<_> = (0..b.len()).filter(|&i| b.plain_atom(i).is_some_and(|a| !a.neg()))
            .map(|i| (i, b.vars(i).clone(), self.binding_domains(b, i))).collect();
        let delta_misses = self.delta_misses(b, first);
        let delta_vars = first.and_then(|f| b.atom(f)).map(body::atom_vars);
        let delta_size = first.and_then(|f| b.atom(f)).and_then(|a| self.stats.delta_rows.get(b.rel(a))).copied();
        let starts = |i: usize| self.stats.lead_free || first.is_none_or(|f| f == i);
        // Which rule priced the atom last (`atom_rows`), and the containment share it applied: the explain record
        // names it per step, so a misprediction shows the rule that made it.
        let basis: std::cell::Cell<&'static str> = std::cell::Cell::new("");
        let basis_hit = std::cell::Cell::new(1.0f64);
        // Each body atom's column statistics, read once per search (O-live-replan, bulk planning): the lookups below
        // allocate a key per read (`(String, usize)`, a column's name), and a search reads them once per bound pattern.
        // None depends on what is bound.
        struct Col {
            /// A constant's postings (`dfreq`, the memo, an input's constant frequency), where counted.
            konst: Option<f64>,
            /// The rows a value holds: `fan`, else the relation over its distinct values.
            fan: f64,
            ndv: Option<f64>,
            ndv1: f64,
            /// A constant's rows counted for a column other than the most selective.
            counted: Option<f64>,
            /// Distinct values at least the rows: each row a value of its own.
            distinct: bool,
        }
        struct AtomCols {
            card: f64,
            input: bool,
            /// The relation's number, where it has statistics (`table::find`).
            id: Option<table::RelId>,
            /// Each column's, read when first asked: a re-price reads only the columns its order binds.
            cols: Vec<std::cell::OnceCell<Col>>,
            /// The relation's document column and its columns of nodes (`doc_fixed`), where it has both.
            doc: Option<(usize, Vector<usize>)>,
        }
        impl AtomCols {
            /// The document column, where `cols` binds it and a column of a node too: every node lies in one document,
            /// so the node's binding fixes it, and it is no second key of the binding (look's `wstart_rr_dk($rr_dk, $n,
            /// $s0)` by `$rr_dk` and `$s0` was priced at a scope's reads over the chunk's 58 documents: 1.5 rows a
            /// binding for 22 to 95, and the order from the bindings out at a 58th of what it ran).
            fn doc_fixed(&self, cols: &[usize]) -> Option<usize> {
                let (d, nodes) = self.doc.as_ref()?;
                (cols.contains(d) && nodes.iter().any(|c| cols.contains(c))).then_some(*d)
            }
            fn col(&self, c: usize, b: &Body<'_>, i: usize, m: &Model) -> &Col {
                self.cols[c].get_or_init(|| {
                    let rel = b.rel(b.atom(i).expect("an atom"));
                    let (stats, card) = (&m.stats, self.card);
                    // The relation's number, once an atom (decision 0209 §3): its columns are array slots.
                    let id = self.id;
                    let ndv = id.and_then(|r| m.ndv.at_rel(r, c)).copied();
                    let ndv1 = m.ndv_or_default(rel, c);
                    let fan = id.and_then(|r| stats.fan.at_rel(r, c)).map(|f| (f * skew(rel, c, 1)).max(1.0)).unwrap_or_else(|| card / ndv1);
                    let (mut konst, mut counted) = (None, None);
                    if let Some(k) = b.constant(b.args(i)[c]) {
                        let dfreq = id.and_then(|r| stats.dfreq.at_rel(r, c));
                        let name = m.col(rel, c);
                        let freq = if self.input { stats.const_freq(rel, &name, &k) } else { None };
                        // A count is at least one row, as `card`: a constant absent from the chunk that plans is not
                        // absent from the chunks that reuse the plan (`frag_str`'s `doc_role(d, 17505)` priced 0.01
                        // rows, 2,455 found, each joined with every string: 7.1 M rows, none kept). The memo's count
                        // is exact (a delta's complete constant memo: an absence proof), and stays as it is.
                        konst = if let Some(d) = dfreq {
                            Some((d.get(&k).copied().unwrap_or(0) as f64).max(1.0))
                        } else if let Some(&f) = stats.memo.get(rel, &name).and_then(|m| m.get(&k)) {
                            Some(f as f64)
                        } else {
                            freq.map(|f| (f as f64).max(1.0))
                        };
                        counted = freq.map(|f| f as f64).or_else(|| dfreq.map(|d| d.get(&k).copied().unwrap_or(0) as f64));
                    }
                    Col { konst, fan, ndv, ndv1, counted, distinct: ndv.is_some_and(|n| n >= card) }
                })
            }
        }
        let cols_of = |i: usize| -> AtomCols {
            let a = b.atom(i).expect("an atom");
            let (rel, args) = (b.rel(a), b.args(i));
            if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var_os("RERAIL_PLAN_GREEDY_PROBE").is_some()) {
                // Bulk planning's sharing (a measurement aid): column tables made per search, against the relations
                // and (relation, constants) they are of.
                // The run's own (decision 0442).
                #[derive(Default)]
                struct Seen(parking_lot::Mutex<(u64, Option<std::collections::HashSet<String>>, Option<std::collections::HashSet<String>>)>);
                let seen = crate::code_rule_dsl::logic::run::local::<Seen>();
                let mut g = seen.0.lock();
                g.0 += 1;
                g.1.get_or_insert_default().insert(rel.to_string());
                let with_constants = format!("{}{:?}", rel, args.iter().map(|t| b.constant(*t)).collect::<Vec<_>>());
                g.2.get_or_insert_default().insert(with_constants);
                if g.0.is_power_of_two() || g.0.is_multiple_of(10_000) {
                    eprintln!("column tables: {} made, {} relations, {} relations with their constants", g.0, g.1.as_ref().map_or(0, |s| s.len()), g.2.as_ref().map_or(0, |s| s.len()));
                }
            }
            // A relation's document column (decision 0729 rule 2's keyed forms, `docof`'s, `node`'s) and its declared
            // columns of nodes.
            let doc = crate::code_rule_dsl::logic::front::document_column(rel).and_then(|d| {
                let nodes: Vector<usize> = pf.columns(rel)?.iter().enumerate().filter(|&(c, (_, t))| c != d && *t == "node").map(|(c, _)| c).collect();
                (!nodes.is_empty()).then_some((d, nodes))
            });
            AtomCols { card: self.card(rel), input: self.is_input(pf, rel), id: table::find(rel), cols: (0..args.len()).map(|_| std::cell::OnceCell::new()).collect(), doc }
        };
        let atom_cols: std::cell::RefCell<Vec<Option<std::rc::Rc<AtomCols>>>> = std::cell::RefCell::new(vec![None; b.len()]);
        let cols_at = |i: usize| -> std::rc::Rc<AtomCols> {
            if let Some(t) = &atom_cols.borrow()[i] {
                return t.clone();
            }
            let t = std::rc::Rc::new(cols_of(i));
            atom_cols.borrow_mut()[i] = Some(t.clone());
            t
        };
        let atom_rows_ = |i: usize, bound: &VarSet| -> f64 {
            let a = b.atom(i).expect("an atom");
            let (rel, args) = (b.rel(a), b.args(i));
            basis_hit.set(1.0);
            // The columns whose postings count the bindings that miss (heavy values, a join's size): the share of
            // the bindings that hit is not taken of them again.
            let misses_counted = std::cell::Cell::new(0u64);
            // An atom that shares no bound variable, read after bindings exist, is a cross product: its fanout
            // observed in one wave or chunk is the relation's size then (none before a guest round makes the rows),
            // not a property of the join, so it is priced from the relation's own estimate (below). What was
            // observed comes before any rule that estimates: an absence proof from a snapshot was kept over 733,692
            // rows seen (`pfn`'s `pcall__ins`).
            let crossed = binds_some(bound) && !args.iter().any(|t| joins_with(*t, bound));
            // Exact pair statistics measured for a slow line (decision 0203 §3) come first: they were measured on
            // every row, where an observation is of the bindings one order saw.
            if !crossed
                && let Some(seen) = exact.as_ref().and_then(|e| e.get(&b.sig_key(i, bound)))
                && seen[0] >= OBS_MIN
            {
                basis.set("exact pair");
                return (seen[1] as f64 / seen[0] as f64).max(0.01);
            }
            if !crossed
                && let Some(seen) = stats.obs.get(&rule).and_then(|o| o.get(&b.sig_key(i, bound)))
                && seen[0] >= OBS_MIN
            {
                basis.set("observed");
                return (seen[1] as f64 / seen[0] as f64).max(0.01);
            }
            if delta_vars.as_ref().is_some_and(|v| v.is_subset(bound))
                && delta_misses.iter().any(|&j| j == i || b.same_atom(j, i)) {
                basis.set("absence proof");
                return 0.01;
            }
            // A variable an equality binds to a constant is that constant once bound (`$k = #k1207` placed): the
            // executor reads the atom with it then. Before, a scan reads every kind.
            if rel == "kind"
                && let Some(k) = args.get(1).and_then(|t| b.constant(*t).or_else(|| t.var().filter(|v| bound.contains(*v)).and_then(|_| constant_of(*t))))
            {
                basis.set("kind frequency");
                let key = match &k { Constant::Str(s) => s.clone(), Constant::Int(i) => i.to_string() };
                // A node bound by a field (`field($n, f, _)` its parent, `field(_, f, $n)` its child, placed) is of
                // kind `k` as often as `f`'s parents or children are (Q44: an attribute's `object` field's parent is
                // an attribute every time, where the kinds' shares of the nodes gave it 6%).
                if let TermRef::Var(v) = args[0]
                    && bound.contains(v)
                    && let Some(share) = (0..b.len())
                        .filter(|&j| j != i)
                        .filter_map(|j| {
                            b.plain_atom(j).filter(|o| !o.neg() && b.rel(*o) == "field")?;
                            let a = b.args(j);
                            if a.len() != 3 || !b.vars(j).is_subset(bound) {
                                return None;
                            }
                            let f = match b.constant(a[1])? { Constant::Str(s) => s, Constant::Int(i) => i.to_string() };
                            // With the other end's kind known (a kind atom names it), the share among that kind's
                            // edges by `f`: an aliased import's `name` is an identifier, though most `name`s'
                            // parents are functions and classes, whose names are too.
                            let other = |t: TermRef<'_>| t.var().and_then(|x| kinds.get(&x));
                            match (a[0], a[2]) {
                                (TermRef::Var(x), c) if x == v => other(c).and_then(|ck| stats.fields.joint_share(&key, ck, &f, true)).or_else(|| stats.fields.parent_share(&key, &f)),
                                (p, TermRef::Var(x)) if x == v => other(p).and_then(|pk| stats.fields.joint_share(pk, &key, &f, false)).or_else(|| stats.fields.child_share(&key, &f)),
                                _ => None,
                            }
                        })
                        .reduce(f64::min)
                {
                    basis.set("field statistics");
                    return share.clamp(0.001, 1.0);
                }
                if matches!(args[0], TermRef::Var(v) if bound.contains(v)) {
                    // A bound node's kind check passes the kind's share of the nodes: each node has one kind. At 1.0
                    // no check filtered, and a join's later steps were priced over every binding (decision 0209:
                    // the self-join seed's `kind($k, identifier)` passed 5,526 bindings where it keeps a fifth).
                    let nodes = self.card("kind");
                    return match self.kind_frequency(&k) {
                        Some(n) if nodes >= 1.0 => (n as f64 / nodes).clamp(0.001, 1.0),
                        _ => 1.0,
                    };
                }
                return self.kind_frequency(&k).map_or(0.5, |n| (n as f64).max(0.01));
            }
            // `kind($c, $ck)` with `$ck` bound by an atom whose values in that column are counted (`dfreq`: a
            // relation of facts, or a derived one of few values): the nodes of those kinds, each weighted by how
            // often it binds (decision 0299). `region`'s `comp_kind($ck, $k), kind($c, $ck)` reads four rare kinds,
            // priced at every node over 88 kinds.
            if rel == "kind"
                && !matches!(args[0], TermRef::Var(v) if bound.contains(v))
                && b.constant(args[0]).is_none()
                && let TermRef::Var(k) = args[1]
                && bound.contains(k)
                && let Some(rows) = (0..b.len()).filter(|&j| j != i).find_map(|j| {
                    let o = b.plain_atom(j).filter(|o| !o.neg())?;
                    let c = b.args(j).iter().position(|t| matches!(t, TermRef::Var(x) if *x == k))?;
                    let values = stats.dfreq.at(b.rel(o), c)?;
                    let (mut nodes, mut draws) = (0.0f64, 0.0f64);
                    for (value, count) in values.iter() {
                        nodes += count as f64 * self.kind_frequency(&value)? as f64;
                        draws += count as f64;
                    }
                    (draws > 0.0).then(|| nodes / draws)
                })
            {
                basis.set("kind frequency");
                return rows.max(0.01);
            }
            let cols: Vector<usize> = (0..args.len())
                .filter(|&c| b.constant(args[c]).is_some() || matches!(args[c], TermRef::Var(v) if bound.contains(v)))
                .collect();
            // `within(n, a)` read from its container: `a`'s descendants, its subtree's size (decision 0299). The view
            // is made per node looked up, so its rows' statistics are of the lookups made so far, mostly from a node
            // up to its few ancestors: `pth_deferred` read a scope's descendants priced at 14.5 rows, 30 M rows for
            // 0.24 M priced. The container's kind's mean size where a kind atom names it, else the mean size of a
            // node with children (`Stats::subtree_fan`).
            if rel == "within"
                && cols == [1]
                && stats.nodes > 0.0
                && let Some(size) = match args[1] {
                    TermRef::Var(v) => kinds.get(&v).and_then(|k| stats.tree.size(k)).or_else(|| part_of.get(&v).copied()).or_else(|| stats.subtree_fan()),
                    _ => stats.subtree_fan(),
                }
            {
                basis.set("subtree size");
                return size.max(1.0);
            }
            // `field($p, f, $c)` by its parent, of a kind a kind atom names: that kind's children by `f` a node
            // (Q44: a function's `name`, one each, was priced at `name`'s share of every node, 0.05). By its child:
            // the share of the child's kind that is a child by `f`.
            if rel == "field"
                && args.len() == 3
                && let Some(f) = b.constant(args[1])
                && let Some((at, parent)) = match (args[0], args[2]) {
                    (TermRef::Var(p), TermRef::Var(c)) if bound.contains(p) && !bound.contains(c) => Some((p, true)),
                    (TermRef::Var(p), TermRef::Var(c)) if bound.contains(c) && !bound.contains(p) => Some((c, false)),
                    _ => None,
                }
                && let Some(k) = kinds.get(&at)
                && let Some(nodes) = stats.tree.freq(k)
                && nodes > 0
                && let Some(edges) = stats.fields.edges(k, &match f { Constant::Str(s) => s, Constant::Int(i) => i.to_string() }, parent)
            {
                basis.set("field statistics");
                let per = edges / nodes as f64;
                return if parent { per.max(0.01) } else { per.clamp(0.01, 1.0) };
            }
            if cols.is_empty() {
                basis.set("relation size");
                return self.card(rel);
            }
            basis.set("postings");
            // The most selective bound column gives its expected postings (exact for a constant on an input); the
            // other bound columns divide by their NDV.
            let t = cols_at(i);
            let postings = |c: usize| -> f64 {
                // Retained derived inputs and maintenance deltas have measured postings too (`dfreq`, the memo).
                // A missing entry is not an absence proof unless this is an input's complete constant memo.
                if let Some(f) = t.col(c, b, i, self).konst {
                    return f;
                }
                // A literal whose rows are not counted: one value's share, rows / distinct (`unknown_constant_rows`).
                // Its fanout (rows per value, weighted by rows) overweights hot keys, and a literal is not drawn
                // from the relation's rows (async-family: the embed seed's estimate 141,009 -> 59,625 work).
                if b.constant(args[c]).is_some() {
                    return t.card / t.col(c, b, i, self).ndv1;
                }
                if let TermRef::Var(v) = args[c] {
                    // Decision 0209 §4: where this column and each placed atom's column holding `v` keep their heavy
                    // values, the binding is drawn value by value through those atoms, so a value common in all is
                    // drawn as often as it is. A fanout (sq / rows) is that for one atom placed; a three-way
                    // self-join on a skewed key wants the third moment (0.51 of its size from sq on the fixture).
                    // The placed atoms' columns that hold `v`, the bindings drawn through them; `all`: each draws
                    // `v` by its own rows. Its rows reach `v` weighted by their own counts only where no other of
                    // its variables joins another atom: one reached through another column (`kind($m, return)`,
                    // then `inf($f, $m)`) draws `v` by that join, a few returns a function whatever its size, which
                    // only measured pairs see (0203 §3).
                    let mut by_cols: Vec<(&str, usize)> = Vec::new();
                    let mut all = true;
                    for (d, vars, _) in &binding_domains {
                        if *d == i || !vars.is_subset(bound) { continue; }
                        let dr = b.rel(b.atom(*d).expect("an atom"));
                        let joined_else = b.args(*d).iter().any(|t| matches!(t, TermRef::Var(x) if *x != v
                            && binding_domains.iter().any(|(e, evars, _)| *e != *d && evars.contains(*x))));
                        if joined_else { all = false; }
                        by_cols.extend(b.args(*d).iter().enumerate().filter(|(_, t)| matches!(t, TermRef::Var(x) if *x == v)).map(|(dc, _)| (dr, dc)));
                    }
                    // Drawn through one atom's column where both columns' counts are exact (one of few values, the
                    // other counted by value): the rows they join, exactly, before any estimate. A light value is
                    // not the light values' average: `rr_ann_doc`'s documents, 40 nodes each, were priced by heavy
                    // values at 3,000 a document.
                    if all && let [(dr, dc)] = by_cols[..]
                        && let (Some(mine), Some(theirs)) = (self.stats.counts.at(rel, c), self.stats.counts.at(dr, dc))
                        && theirs.rows >= 1.0
                        && let joined = mine.join(theirs)
                        && joined.err == 0.0
                    {
                        basis.set("join counts");
                        misses_counted.set(misses_counted.get() | 1 << c.min(63));
                        return (joined.rows / theirs.rows).max(0.01);
                    }
                    // This column counted by value, the binding drawn from kept keys: each key's rows, summed, a key,
                    // by the fewest keys of the atoms that hold it (its values are in each).
                    if let Some(mine) = self.stats.counts.at(rel, c)
                        && let Some(theirs) = by_cols.iter().filter_map(|&(dr, dc)| self.stats.keys.at(dr, dc)).filter(|k| k.distinct() >= 1.0).min_by(|a, b| a.distinct().total_cmp(&b.distinct()))
                        && let Some(held) = mine.rows_held(theirs)
                        && let of = theirs.distinct()
                    {
                        basis.set("counts at keys");
                        misses_counted.set(misses_counted.get() | 1 << c.min(63));
                        return (held / of).max(0.01);
                    }
                    // Each column priced with its kept keys (decision 0488), read where the engine keeps them.
                    let priced = |r: &str, c: usize| self.heavy_of(r, c).map(|h| table::PricedCol::new(h, self.stats.keys.at(r, c)));
                    if all && !by_cols.is_empty() && let Some(here) = priced(rel, c)
                        && let Some(by) = by_cols.iter().map(|&(dr, dc)| priced(dr, dc)).collect::<Option<Vec<_>>>()
                        && let Some(f) = table::heavy_fan(here, &by)
                    {
                        basis.set("heavy values");
                        misses_counted.set(misses_counted.get() | 1 << c.min(63));
                        return f.max(0.01);
                    }
                    // Decision 0488: drawn through one atom's column, the rows the two columns join (their sketches'
                    // counters, `join_size`) over that column's rows are this column's rows a binding, the bindings
                    // that miss counted in. Only where the counters tell the join's size.
                    if all && let [(dr, dc)] = by_cols[..]
                        && let (Some(mine), Some(theirs)) = (self.stats.counts.at(rel, c), self.stats.counts.at(dr, dc))
                        && theirs.rows >= 1.0
                        && let joined = mine.join(theirs)
                        && joined.tells()
                    {
                        basis.set("join sketch");
                        misses_counted.set(misses_counted.get() | 1 << c.min(63));
                        return (joined.rows / theirs.rows).max(0.01);
                    }
                    // Decision 0742: a column's fanout (`fan`, sq / rows) is its rows a binding where the bindings are
                    // drawn as this column holds its rows, a common value as often as it is common here. Drawn from a
                    // column that holds each value about once, each value is drawn once, and its rows are the mean a
                    // value (rows / distinct). Between the two by how often the binding's column repeats a value
                    // (`dup`, its rows over its distinct values, the fewest of the atoms that bind `v`): `reach_edges`'s
                    // `class_id($mid, $c)` by the 750 protocols of `structural_protocol($c)`, one row each, was priced
                    // at 24 classes a protocol by the common classes' rows, for 2.6. A binding drawn from this very
                    // column (a self-join, `r(f, a), r(f, b)`) is drawn as it holds its rows: the fanout, exactly (its
                    // rows over its distinct values says nothing of a skew: 100 values of one row and one of 300 were
                    // priced at 169 a binding for 225).
                    let own = t.col(c, b, i, self);
                    // Drawn through this very column (a self-join on it), the binding repeats each value as often as
                    // the column holds it: the fanout is exact, not a blend by the mean repeat (`r(f, a), r(f, b)`
                    // priced at 169 rows a binding by the blend, 225 by its sq / rows).
                    if by_cols.iter().any(|&(dr, dc)| dr == rel && dc == c) {
                        return own.fan;
                    }
                    if own.ndv.is_some() {
                        let dup = by_cols
                            .iter()
                            .filter_map(|&(dr, dc)| {
                                let (n, r) = (*self.ndv.at(dr, dc)?, self.card(dr));
                                (n >= 1.0 && r >= 1.0).then(|| (r / n).max(1.0))
                            })
                            .fold(f64::INFINITY, f64::min);
                        if dup.is_finite() {
                            let mean = (t.card / own.ndv1).clamp(1.0, own.fan);
                            basis.set("postings by value");
                            return mean + (1.0 - 1.0 / dup) * (own.fan - mean);
                        }
                    }
                }
                t.col(c, b, i, self).fan
            };
            // The document column a bound node fixes neither leads nor divides (`doc_fixed`), and symmetrically a
            // `$node -> $doc` FD (`docof($n, $d)` or `_rr_dk` col 0 alongside any `node`-typed column) has selectivity 1.0.
            let fixed_doc = t.doc_fixed(&cols);
            let is_node_col_of = |r: &str, c2: usize| pf.decl(r).and_then(|d| d.cols().nth(c2)).is_some_and(|(_, ty)| pf.v.text(ty) == "node");
            let docof_cols = |r: &str| -> Option<(usize, usize)> {
                if let Some(&rerail_section::Tuple2(nc, dc)) = self.docof.get(r) {
                    Some((nc as usize, dc as usize))
                } else if r == "docof" {
                    Some((0, 1))
                } else {
                    None
                }
            };
            let fd_determined = |c: usize| -> bool {
                let TermRef::Var(vd) = args[c] else { return false };
                cols.iter().any(|&c2| {
                    if c2 == c { return false; }
                    let TermRef::Var(vn) = args[c2] else { return false };
                    if vn == vd { return false; }
                    if c == 0 && rel.ends_with("_rr_dk") && is_node_col_of(rel, c2) {
                        return true;
                    }
                    // Probing `docof($n, $d)` when both `$n` and `$d` are already tied by a `_rr_dk` atom in `b`.
                    if docof_cols(rel) == Some((c2, c))
                        && (0..b.len()).any(|j| {
                            if j == i { return false; }
                            let Some(d) = b.plain_atom(j) else { return false };
                            let drel = b.rel(d);
                            if d.neg() || !drel.ends_with("_rr_dk") { return false; }
                            let dargs = b.args(j);
                            matches!(dargs.first(), Some(TermRef::Var(y)) if *y == vd)
                                && dargs.iter().enumerate().skip(1).any(|(k, t)| matches!(t, TermRef::Var(x) if *x == vn) && is_node_col_of(drel, k))
                        })
                    {
                        return true;
                    }
                    (0..b.len()).any(|j| {
                        if j == i { return false; }
                        let Some(d) = b.plain_atom(j) else { return false };
                        if d.neg() { return false; }
                        let Some((nc, dc)) = docof_cols(b.rel(d)) else { return false };
                        let dargs = b.args(j);
                        matches!(dargs.get(nc), Some(TermRef::Var(x)) if *x == vn)
                            && matches!(dargs.get(dc), Some(TermRef::Var(y)) if *y == vd)
                    })
                })
            };
            let free_cols: Vec<usize> = cols.iter().copied().filter(|&c| Some(c) != fixed_doc && !fd_determined(c)).collect();
            let eff_cols: &[usize] = if free_cols.is_empty() { &cols } else { &free_cols };
            let mut first = eff_cols[0];
            for &c in &eff_cols[1..] {
                if postings(c) < postings(first) {
                    first = c;
                }
            }
            // A node's rows are among its document's: the probe returns at most a document's rows, the fixed column's
            // own postings, whatever the node columns' statistics say. Unmeasured, a derived relation's column has one
            // value (`ndv_or_default`), every row a binding: `rf_top_rr_dk($rr_dk, $g, $t)` by `$g` was priced at all
            // of its estimated 951 K rows, `rf_owner` at 35 M and `rf_bind` at 55 M against 25 K, and `rf_fn_read`
            // was inlined on it. Taken before the lead's, so the basis shown is the lead's.
            let doc_rows = fixed_doc.map(postings);
            let mut rows = postings(first);
            // A constant's share of the rows where its postings are counted, else one value's share: a hot value is
            // not one of `ndv`. `pv($o, 218, $k)` by `$k`, 644 rows a value, was priced at 92 a binding (`218` one
            // of 7 values) where it holds 43% of the rows: 382 were read, and the plan probed it before `icall`.
            let card = t.card;
            for &c in eff_cols {
                if c != first {
                    match t.col(c, b, i, self).counted {
                        Some(f) if card > 0.0 => rows *= (f / card).min(1.0),
                        _ => rows /= t.col(c, b, i, self).ndv1,
                    }
                }
            }
            // Several columns bound by variables, not all: at least the rows of one combination of their values the
            // relation holds (decision 0299), where the containment below says how many bindings hit. Dividing by
            // each column's distinct values takes the columns as independent, and one often determines another:
            // `walk($n, $x, $s)` by `$n` and `$x`, `$x` being `$n`'s name, was priced at 0.0007 rows a binding for
            // about 2 (`annotated_on_chain`: 6.8 M rows of work for 0.03 M priced).
            // Only where the placed atoms join the columns' variables (one reached from another), or a constant fixes one
            // (`pinned`: one value, no product): two variables bound by
            // atoms sharing none are a cross product's pairs, independent, and most pairs are none of the relation's.
            // `open_tuple`'s `child($t, $c, _)` after `kind($t, tuple)` and a scan of `unparen($c, $m)` was priced at a row
            // a pair (10.7 M) for 790, and the tail's witness pricing (Q146) took the cross product as nearly free:
            // 61 M rows, 19.7 s of ep2's cold run.
            let joined_by_placed = || {
                let vars: Vec<_> = cols.iter().filter_map(|&c| args[c].var()).collect();
                let Some(&start) = vars.first() else { return false };
                let mut reached = VarSet::new();
                reached.insert(start);
                let mut grew = true;
                while grew {
                    grew = false;
                    for (d, dvars, _) in &binding_domains {
                        if *d != i && dvars.is_subset(bound) && !dvars.is_disjoint(&reached) && !dvars.is_subset(&reached) {
                            reached.extend(dvars);
                            grew = true;
                        }
                    }
                }
                vars.iter().all(|v| reached.contains(*v) || pinned.contains(*v))
            };
            if eff_cols.len() >= 2 && cols.len() < args.len() && eff_cols.iter().all(|&c| b.constant(args[c]).is_none()) && card > 0.0 && joined_by_placed() {
                let combinations = eff_cols.iter().map(|&c| t.col(c, b, i, self).ndv1).product::<f64>().clamp(1.0, card);
                rows = rows.max(card / combinations);
            }
            if let Some(most) = doc_rows {
                rows = rows.min(most);
            }
            // A relation probed by a value an earlier step bound: a column's fanout
            // is the rows per value it holds (`fan`), so a probe is priced as if it always hits. Most do not where
            // the binding ranges over more values than the column holds: `fbind`'s `fcall($c, $f, $i, $a)` by `$a`,
            // 399 rows, probed by `pv($a, "inst", $k)`'s 280,000, was priced at a row a probe and planned after
            // `tfix` by `$k` (19 M rows of work for 220). The probes that hit are the column's share of the binding's
            // values (containment): its distinct values over the binding's, where both are measured (live counts),
            // the binding's by the fewest distinct values of an atom of bound variables that holds it, capped
            // by its constant filters. This also applies to restrictive inputs outside the recursive component.
            {
                let mut hit = 1.0f64;
                // The document column a bound node fixes hits where the node does (`doc_fixed`).
                for &c in eff_cols {
                    let TermRef::Var(v) = args[c] else { continue };
                    if c == first && misses_counted.get() >> c.min(63) & 1 != 0 { continue }
                    // A column holds no more distinct values than its relation's rows: where its own are not measured,
                    // the rows measured bound them (a relation of the component being solved is still growing). Left
                    // out, a one-row finding probed by a moved line's node kept every binding: ep2's import edit
                    // ordered `p49_ASYNC100($v0, _)` after four old versions' probes of 4,672 rows, in each of 163
                    // rules' lines (`violation` maintained: 34.8 s; read after the delta, under 0.02 s).
                    let measured = || stats.card.get(rel).copied().filter(|_| !stats.solving.contains(rel)).map(|n| n.max(1.0));
                    let Some(here) = t.col(c, b, i, self).ndv.or_else(measured) else { continue };
                    let (from, at) = binding_domains
                        .iter()
                        .filter_map(|(d, vars, domains)| {
                            if *d == i || !vars.is_subset(bound) { return None; }
                            let c2 = b.args(*d).iter().position(|t| matches!(t, TermRef::Var(x) if *x == v))?;
                            // A column of the component being solved, unmeasured, whose values are all its source's
                            // (decision 0658): a sample of that column's, which hits where the source's values do.
                            let sourced = || {
                                let r = b.rel(b.atom(*d)?);
                                let (sr, sc) = stats.solving.contains(r).then(|| self.source_of(r, c2)).flatten()?;
                                self.ndv.at(sr, sc).copied()
                            };
                            Some((domains[c2].or_else(sourced)?, (*d, c2)))
                        })
                        .fold((f64::INFINITY, None), |m, (n, at)| if n < m.0 { (n, Some(at)) } else { m });
                    // Where both columns' keys are kept (decision 0488), the bindings that hit are the share of the
                    // domain's keys this column holds too, whichever has more: two columns of disjoint values
                    // (a node's ids against another kind's) hit nothing, which distinct counts cannot tell.
                    // The bindings are the domain's values as its constant filters leave them (`from`), not every key
                    // of its column: of those, at most the keys both columns hold hit. Against the whole column, a
                    // probe of each node's nearest function by `$g`, a function (`kind($g, function_definition)`),
                    // hit the 2,000 functions among 300,000 nodes' keys (0.7%), where every one hits: `rf_in` read
                    // every node of every function's body, 12.7 M rows for 1.2 M.
                    let kept = at.and_then(|(d, c2)| {
                        let (mine, theirs) = (self.stats.keys.at(rel, c)?, self.keys_or_source(b.rel(b.atom(d)?), c2)?);
                        let of = theirs.distinct().min(from);
                        (of >= 1.0).then(|| Some((mine.shared(theirs)?.min(of) / of).clamp(0.5 / of, 1.0))).flatten()
                    });
                    if let Some(share) = kept {
                        hit = hit.min(share);
                    } else if from.is_finite() && from > here.max(1.0) {
                        hit = hit.min(here.max(1.0) / from);
                    }
                }
                rows *= hit;
                basis_hit.set(hit);
            }
            // Every column bound: a membership test, at most one row of a set.
            // A tree child is also unique by (parent, ordinal). Marginal hot-value
            // frequencies cannot multiply this lookup into several children.
            if rel == "child" && self.is_input(pf, rel) && cols.contains(&0) && cols.contains(&2) {
                rows = rows.min(1.0);
            }
            if cols.len() == args.len() && !pf.lattice(rel) {
                if rows > 1.0 { basis.set("membership"); }
                rows = rows.min(1.0);
                // A text test (decision 0037) probed by a string an input binds keeps the share of that column's
                // distinct strings it holds: both are measured per chunk. Priced at 1, a test of every identifier's
                // text looked free after the scan, and the planner never started from the test (notes T10, P6).
                if rel.starts_with(super::super::strings::RELATION)
                    && let [TermRef::Var(v)] = *args
                {
                    let domain = (0..b.len())
                        .filter_map(|j| match b.plain_atom(j) {
                            Some(o) if !o.neg() && b.rel(o) != rel && self.is_input(pf, b.rel(o)) => {
                                b.args(j).iter().position(|t| matches!(t, TermRef::Var(x) if *x == v)).map(|c| self.ndv_or_default(b.rel(o), c))
                            }
                            _ => None,
                        })
                        .fold(f64::INFINITY, f64::min);
                    if domain.is_finite() {
                        rows = rows.min(self.card(rel) / domain);
                    }
                }
            }
            rows.max(0.01)
        };
        let atom_rows = |i: usize, bound: &VarSet| -> f64 {
            let a = b.atom(i).expect("an atom");
            let (rel, args) = (b.rel(a), b.args(i));
            let mut rows = atom_rows_(i, bound);
            // A delta read through its own index past the lead (`Stats::lead_free`): the relation's probe, at the
            // delta's share of its rows (measured). Led by its delta, a line reads the delta's rows at most.
            let share = (self.stats.lead_free && args.iter().any(|t| joins_with(*t, bound)))
                .then(|| delta_size.zip(stats.card.get(rel).copied().filter(|&c| c > 0.0)))
                .flatten();
            if first == Some(i) && let Some((n, card)) = share {
                rows = (rows * (n / card).min(1.0)).max(1e-6);
                basis.set("delta share");
            } else if first == Some(i)
                && let Some(n) = delta_size && n.max(0.01) < rows { rows = n.max(0.01); basis.set("delta size"); }
            // A cross product never filters a binding: each one reads every matching row, and a relation empty
            // where the plan was priced is not empty where it is reused. At least one row per binding, so a connected
            // atom of fanout one is never ordered after it.
            let delta_atom = first == Some(i) && b.plain_atom(i).is_some();
            if !delta_atom && !a.neg() && binds_some(bound) && !args.iter().any(|t| joins_with(*t, bound)) && rows < 1.0 {
                rows = 1.0;
                basis.set("cross product");
            }
            // No variable bound on a relation of the component being solved: a scan of it per binding, priced as a
            // pass over the corpus (shared among its constants' values) at least.
            // The delta atom of a probe is not such a scan: it reads the last wave's rows, priced by the relation's
            // live size (an upper bound), not the corpus.
            let delta = first == Some(i) && b.plain_atom(i).is_some();
            // A first scan (nothing bound yet) of a member that had rows when the component opened reads those rows
            // once: its card, measured then (`Stats::sized`). A whole plan priced by the floor took `pv` (65 k rows)
            // first, tied with `decfn` (1 k) at the corpus's 180 k, and read it in full (O125 step 07).
            // A whole plan (no delta atom) runs in the wave whose delta is each member's whole relation, its rows the
            // seeds' (`setfix`'s `whole`), and is replanned from their live counts: a first scan reads those rows,
            // its card. Floored, the candidates of a copy (`rr_cand_pt_walk`, 2,635 rows) were priced as the corpus
            // (1.76 M), and the whole plan scanned `rr_nearest_pt_fscope` (1.83 M) to probe them, in each call.
            let sized = bound.is_empty() && (stats.sized.contains(rel) || (first.is_none() && stats.card.contains_key(rel)));
            if !delta && !sized && stats.solving.contains(rel) && !args.iter().any(|t| matches!(t, TermRef::Var(v) if bound.contains(*v))) {
                let mut floor = stats.nodes;
                for (c, t) in args.iter().enumerate() {
                    if b.constant(*t).is_some() {
                        floor /= self.ndv_or_default(rel, c);
                    }
                }
                if floor > rows { rows = floor; basis.set("scan of the component"); }
            }
            rows
        };
        // The rule `atom_rows` priced `a` by, as the explain record prints it.
        let basis_of = |i: usize, bound: &VarSet| -> String {
            let _ = atom_rows(i, bound);
            let hit = basis_hit.get();
            if hit < 1.0 { format!("{}, containment {hit:.3}", basis.get()) } else { basis.get().to_owned() }
        };
        // (column, rows) if `a` can be read as a range inside one document: a body literal `docof($v, $d)` has $d
        // bound and $v unbound, $v is `a`'s column, and an input index on `a` is the bound column then that column.
        let doc_range = |i: usize, bound: &VarSet| -> Option<(usize, f64)> {
            let a = b.atom(i).expect("an atom");
            let (rel, args) = (b.rel(a), b.args(i));
            if stats.docs.is_none() || !self.is_input(pf, rel) {
                return None;
            }
            for j in 0..b.len() {
                let Some(d) = b.plain_atom(j) else { continue };
                if d.neg() {
                    continue;
                }
                let Some(&rerail_section::Tuple2(nc, dc)) = self.docof.get(b.rel(d)) else { continue };
                let (nc, dc) = (nc as usize, dc as usize);
                let (TermRef::Var(v), dv) = (b.args(j)[nc], b.args(j)[dc]) else { continue };
                if bound.contains(v) || !(b.constant(dv).is_some() || matches!(dv, TermRef::Var(x) if bound.contains(x))) {
                    continue;
                }
                let rcols: Vector<usize> = (0..args.len()).filter(|&c| matches!(args[c], TermRef::Var(x) if x == v)).collect();
                let bcols: Vector<usize> = (0..args.len())
                    .filter(|&c| b.constant(args[c]).is_some() || matches!(args[c], TermRef::Var(x) if bound.contains(x)))
                    .collect();
                if rcols.len() != 1 || bcols.len() != 1 {
                    continue;
                }
                let (rname, bname) = (self.col(rel, rcols[0]), self.col(rel, bcols[0]));
                if !stats.indexes.get(rel).into_iter().flatten().any(|ix| ix.len() >= 2 && ix[0].as_str() == bname && ix[1].as_str() == rname) {
                    continue;
                }
                let mut rows = stats.fan_doc(rel, &bname);
                if let Some(k) = b.constant(args[bcols[0]]) {
                    let f = stats.const_freq(rel, &bname, &k).filter(|&f| f != 0).map_or(rows, |f| f as f64);
                    rows = rows.min(f);
                }
                return Some((rcols[0], rows));
            }
            None
        };
        // (work, rows out, mode) of adding join literal `l`, or None if it can't run yet. A step's work is the rows it
        // passes on, as the executor counts a line's (`profile::plan_work`: the rows entering each step, and the last
        // step's out): the rows a join probes with are the step before's (decision 0297).
        let long = (0..b.len()).filter(|&i| b.is_join(i)).count() > joins::greedy_limit(GREEDY, cx.wide);
        // Past the step that binds the head's last variable, the native walk needs one witness (`setfix::tail`): a
        // step there passes on at most the bindings it gets, and reads no further rows of them than it passes on. A
        // factorized part's key, `fzk($d) :- demand($d), node($d, $v, …), col($v, $c)`, was planned from `col` (31,191
        // rows est., 4 M read) where `demand` first reads one node a document.
        let head_vars = body::atom_vars(b.head());
        // The work of an order whose tail (from the first join made with every head variable bound: `tail`, the work
        // and rows then) ends with `rows`: the tail's reads stop at a binding's first witness (`setfix::tail`, a fused
        // step too), so a binding with `rows / h` witnesses reads about that share of them. Every candidate a witness:
        // one read a step a binding (`fzk($d)`, then a document's nodes, 19 M rows read as 14,631, work queue Q240).
        // One in 15,000 a witness (`loaded` by a key every row holds, then `doc_module(p, m)`): read in full, as the
        // walk reads them (443 M rows).
        fn witnessed(raw: f64, tail: Option<(f64, f64)>, rows: f64) -> f64 {
            match tail {
                Some((base, h)) if rows > h && h > 0.0 => base + (raw - base) * h / rows,
                _ => raw,
            }
        }
        // What is bound before the first step: a recheck's head (`Body::with_head_bound`, Q208), one candidate row.
        let pre = b.bound_before();
        // A recheck runs once for each candidate (`Stats::recheck_rows`): priced over them all, an order built once
        // for them is weighed against what it saves each. Priced as one, a 26-row order over `pt_modname_t` (23 rows
        // of work) outweighed the 22 rows a candidate's lookup saved, and the move's recheck scanned `pt_modname_t`
        // for each of 27 (702 rows of work, where `pt_bv` by the bound `k` and `v` first did 26).
        let start_rows = if pre.is_empty() { 1.0 } else { stats.recheck_rows.max(1.0) };
        // A scan's work a row it gives (`Source::scan_cost`): a positive atom with no column bound, of a source whose
        // scan reads more than it gives (a text test of a batch not made: every string of it). One elsewhere.
        // A step on a source made on lookup that binds none of the columns it is looked up by (`Stats::probed_by`)
        // reads every row, which the source makes: each row it gives costs making them all (decision 0689).
        let scan_cost = |l: usize, bound: &VarSet| -> f64 {
            match b.view(l) {
                Lit::Atom(a) if !a.neg() && b.args(l).iter().all(|&t| b.constant(t).is_none() && !matches!(t, TermRef::Var(v) if bound.contains(v))) => stats.scan_cost(b.rel(a)),
                Lit::Atom(a) if !a.neg() => stats
                    .every_made_row(b.rel(a), &mut b.args(l).iter().enumerate().filter(|&(_, &t)| b.constant(t).is_some() || matches!(t, TermRef::Var(v) if bound.contains(v))).map(|(c, _)| self.col(b.rel(a), c)))
                    .unwrap_or(1.0),
                _ => 1.0,
            }
        };
        // A step that probes a view of the chunk's batch by none of the columns its source looks up by makes an index
        // of every row of it for the run (`Stats::batch_indexed`): its rows, once. Its keys are the variables bound
        // before it; a constant filters the view (its `eqs`), and makes no index.
        let index_made = |l: usize, bound: &VarSet| -> f64 {
            match b.view(l) {
                Lit::Atom(a) if stats.index_made(b.rel(a), &mut b.args(l).iter().enumerate().filter(|&(_, &t)| matches!(t, TermRef::Var(v) if bound.contains(v))).map(|(c, _)| self.col(b.rel(a), c))) => self.card(b.rel(a)),
                _ => 0.0,
            }
        };
        // A keyed read's probes, priced by the form serving its key (`serving::read_price`, the design "The Order
        // Planner", P5): the search priced every probe as free, so an order whose probes are in place weighed the same
        // as one whose probes need a form made.
        // Every derived relation the body reads has its shape, or no probe of it is priced (`read_work`).
        let all_shaped = (0..b.len()).all(|l| match b.view(l) {
            Lit::Atom(a) if self.derived.contains(b.rel(a)) => super::super::native::setfix::serving::has_shape(b.rel(a), b.args(l).len()),
            _ => true,
        });
        let probe_work = |l: usize, probes: f64, out: f64, bound: &VarSet| -> f64 {
            let Lit::Atom(a) = b.view(l) else { return 0.0 };
            if !all_shaped {
                return 0.0;
            }
            let args = b.args(l);
            let cols: Vec<usize> = args.iter().enumerate().filter(|&(_, &t)| b.constant(t).is_some() || matches!(t, TermRef::Var(v) if bound.contains(v))).map(|(c, _)| c).collect();
            let rel = b.rel(a);
            read_work(rel, args.len(), &cols, probes, out, self.derived.contains(rel))
        };
        let step_all = |l: usize, rows: f64, bound: &VarSet| -> Option<(f64, f64, Option<Mode>)> {
            // In a long body's greedy order, a step that reads with no bound variable (a scan, a cross product) is
            // priced from at least one binding (Postgres's `clamp_row_est`): an estimate near 0 would make every next
            // step look free (decision 0038). The search keeps T's pricing, which takes a cross product after an
            // unfilled relation (`magic_returns`) on purpose; a kept plan made where a relation was empty is re-priced
            // in the next chunk and replanned where it grew.
            let unbound = matches!(b.view(l), Lit::Atom(_)) && !b.args(l).iter().any(|t| matches!(t, TermRef::Var(v) if bound.contains(*v)));
            let rows = if long && unbound && !bound.is_empty() { rows.max(1.0) } else { rows };
            match b.view(l) {
                Lit::Atom(_) => {
                    let out = rows * atom_rows(l, bound);
                    if let Some((_, r)) = doc_range(l, bound)
                        && rows * r < out
                    {
                        let out = rows * r;
                        return Some((out, out, Some(Mode::Range)));
                    }
                    Some((out * scan_cost(l, bound) + index_made(l, bound) + probe_work(l, rows, out, bound), out, None))
                }
                Lit::Nearest { n, a, kindset } => {
                    if !b.ready(l, bound) {
                        return None;
                    }
                    if bound.contains(n) {
                        // Climb from $n: one parent read per expected step; a bound $a just filters.
                        return Some((rows * stats.steps(kinds.get(&n).map(String::as_str), b.v.text(kindset)), rows, Some(Mode::Climb)));
                    }
                    // Descend from $a: every node walked.
                    let size = kinds.get(&a).and_then(|k| stats.tree.size(k)).unwrap_or(stats.nodes / 1000.0);
                    Some((rows * size, rows * size, Some(Mode::Descend)))
                }
                _ => None,
            }
        };
        // A step as every order prices it: the rows it walks, past the head's binding too. The walk's stop at a
        // binding's first witness is the whole order's (`witnessed`, over its tail), not a step's: priced a step at a
        // time, as one read a binding, the greedy order read a document's every node as one where none of them
        // passed (decision 0431 R9's `exists_10($d) :- demand($d), node($d, $v, …), !placed($v), finding($v)`,
        // 118 rows of work priced, 100 k read a call), and took it unsearched.
        let step = |l: usize, rows: f64, bound: &VarSet| step_all(l, rows, bound);
        // A computed value (`$s = @rr_node_text($n)`) waits while a positive atom still to join reads its arguments
        // and not the value: that atom only narrows the rows, so computing it first computes (and interns) values for
        // rows it drops. `def_name`'s long-text twin seeded every node past the text bound and read each one's text
        // before `field($f, "name", $n)` kept none: 77 MB of module, class and function texts in a posthog store.
        let call_waits = |f: usize, bound: &dyn Fn(VarSlot) -> bool, open: &dyn Fn(usize) -> bool| -> bool {
            let Lit::Cmp { l, op: CmpOp::Eq, r } = b.view(f) else { return false };
            let (out, call) = match (l, r) {
                (TermRef::Var(v), c @ TermRef::Call(..)) | (c @ TermRef::Call(..), TermRef::Var(v)) if !bound(v) => (v, c),
                _ => return false,
            };
            let mut ins = VarSet::new();
            body::term_vars(call, &mut ins);
            (0..b.len()).filter(|&j| b.is_join(j)).any(|j| {
                open(j) && matches!(b.view(j), Lit::Atom(a) if !a.neg()) && {
                    let vs = b.vars(j);
                    !vs.contains(out) && !vs.is_disjoint(&ins)
                }
            })
        };
        // Applies every filter (negation, comparison, aggregate) whose variables are bound: the rows out, and the
        // filters' work, each the rows it passes on (decision 0297).
        let close = |order: &mut Vec<Step>, mut rows: f64, bound: &mut VarSet, rest: &mut Vector<usize>| -> (f64, f64) {
            let mut work = 0.0;
            let mut progressed = true;
            while progressed {
                progressed = false;
                for i in rest.clone() {
                    let l = i;
                    if !b.is_join(l) && b.ready(l, bound) && !call_waits(i, &|v| bound.contains(v), &|j: usize| !order.iter().any(|s| s.at == j)) {
                        order.push(Step { at: i, mode: None });
                        rest.retain(|&j| j != i);
                        rows *= self.pass_at(b, l, &|v| bound.contains(v));
                        bound.extend(b.vars(l));
                        progressed = true;
                        work += rows;
                    }
                }
            }
            (rows, work)
        };
        if let Some(l) = (0..b.len()).find(|&i| matches!(b.view(i), Lit::Ast { .. })) {
            return Err(Error::Plan(format!("rule for {head}: no executor for {} yet", b.show(l))));
        }
        let joins: Vector<usize> = (0..b.len()).filter(|&i| b.is_join(i)).collect();
        SEED.with(|c| c.set(joins.iter().filter_map(|&i| step(i, 1.0, &VarSet::new()).map(|w| w.0)).fold(f64::INFINITY, f64::min).min(1e300)));
        if !joins.is_empty() && !joins.iter().any(|&i| matches!(b.view(i), Lit::Atom(_))) {
            return Err(Error::Plan(format!("rule for {head} has no positive atom")));
        }
        let waits = if rerail_prof::code_rule_dsl::logic::profile::bound::<NoShapes>().0 { Vec::new() } else { self.shape_waits(b, first, &joins) };
        let shaped: Vec<String> = { let mut t: Vec<String> = waits.iter().map(|w| w.3.to_owned()).collect(); t.dedup(); t };
        let shape_waits = |i: usize, placed: u64, bound: &dyn Fn(VarSlot) -> bool| -> bool {
            waits.iter().any(|(k, any, vars, _)| *k == i && ((!any.is_empty() && !any.iter().any(|j| placed & (1 << j) != 0)) || vars.iter().any(|v| !bound(*v))))
        };
        let mut candidates = 0u64;
        // A given order, priced now: each join step as the search prices it, each filter once ready. A kept order
        // (`fixed`), or a start the search tries first (`SearchCx::start`, decision 0258).
        let price = |fixed: &[Step], candidates: &mut u64| -> Result<(f64, f64, Vec<Step>)> {
            let (mut work, mut rows, mut bound, mut order) = (0.0, start_rows, pre.clone(), Vec::new());
            // The work and rows where the head's variables are all bound before a join (`witnessed`).
            let mut tail: Option<(f64, f64)> = None;
            if fixed.len() != b.len() {
                return Err(Error::Plan("a kept plan of another body".into()));
            }
            let mut placed: u64 = 0;
            for s in fixed {
                let l = s.at;
                if l >= b.len() {
                    return Err(Error::Plan("a kept plan of another body".into()));
                }
                if let Some(i) = joins.iter().position(|&j| j == s.at) {
                    if shape_waits(i, placed, &|v: VarSlot| bound.contains(v)) {
                        return Err(Error::Plan("a kept plan its join shape directives do not admit".into()));
                    }
                    placed |= 1 << i;
                }
                if b.is_join(l) {
                    let head_bound = head_vars.is_subset(&bound);
                    let live = bound.minus(&pinned);
                    let crossed = !live.is_empty() && b.vars(l).is_disjoint(&live);
                    let (w, out, mode) = step_all(l, rows, &bound).ok_or_else(|| Error::Plan("a kept step cannot run".into()))?;
                    *candidates += 1;
                    let (prev_work, prev_rows) = (work, rows);
                    work += w;
                    rows = out;
                    if crossed && (tail.is_some() || head_bound) {
                        tail = Some((work, rows));
                    } else if tail.is_none() && head_bound {
                        tail = Some((prev_work, prev_rows));
                    }
                    order.push(Step { at: s.at, mode });
                } else {
                    if !b.ready(l, &bound) {
                        return Err(Error::Plan("a kept filter cannot run".into()));
                    }
                    rows *= self.pass_at(b, l, &|v| bound.contains(v));
                    work += rows;
                    order.push(*s);
                }
                bound.extend(b.vars(l));
            }
            Ok((witnessed(work, tail, rows), rows, order))
        };
        let (work, rows, order, subsets) = if joins.is_empty() {
            // A body of filters and aggregates alone (`n = count : { … }`) runs over the relational unit, one empty
            // binding: ground negations and constant expressions filter it; an unbound variable still fails.
            let (mut order, mut bound, mut rest) = (Vec::new(), pre.clone(), (0..b.len()).collect());
            let (rows, _) = close(&mut order, 1.0, &mut bound, &mut rest);
            if !rest.is_empty() {
                let rest: Vec<String> = rest.iter().map(|&i: &usize| b.show(i)).collect();
                let all: Vec<String> = (0..b.len()).map(|i| b.show(i)).collect();
                return Err(Error::Plan(format!("unbound literals in {head}: {rest:?} (body {all:?})")));
            }
            (1.0, rows, order, 1)
        } else if let Some(fixed) = fixed {
            let (work, rows, order) = price(fixed, &mut candidates)?;
            (work, rows, order, 0)
        } else {
        type Best = (f64, f64, Vec<Step>, VarSet, Vector<usize>);
        let mut subsets_reached = 0u64;
        let mut best_of: HashMap<u64, Best> = HashMap::new();
        best_of.insert(0, {
            let (mut order, mut bound, mut rest) = (Vec::new(), pre.clone(), (0..b.len()).filter(|&i| !b.is_join(i)).collect());
            // A recheck's tests of its head alone run before any join (Q208).
            let (rows, work) = if pre.is_empty() { (1.0, 0.0) } else { close(&mut order, start_rows, &mut bound, &mut rest) };
            (work, rows, order, bound, rest)
        });
        // The greedy order's next step shares a variable with what is joined, while one can (no cross product while a
        // connected step remains, decision 0038). The search prices cross products itself: a cheap one with a tiny
        // relation is T's choice on its programs (`dec1` before `pv`: work 67, not 7,001).
        let connected = |l: usize, bound: &VarSet| { let live = bound.minus(&pinned); live.is_empty() || !b.vars(l).is_disjoint(&live) };
        let full_mask: u64 = (0..joins.len()).map(|i| 1u64 << i).sum();
        // A gate (`answers::gate`'s `done_N_ad(t)` before `!N(t)` or an aggregate) holds only keys its rule's own literals give
        // (its `ask` is the body before the negation), so it never yields a row they would not: it is a test of a
        // bound key, joined once its key is bound and never crossed in to bind it. Its size is the size of what is
        // answered so far, which the stats of an earlier wave do not know. As the delta, it anchors as any atom.
        let gate_waits = |i: usize, bound: &dyn Fn(VarSlot) -> bool| -> bool {
            matches!(b.view(joins[i]), Lit::Atom(a) if super::super::answers::is_gate(b.rel(a)))
                && (0..b.len()).any(|l| matches!(b.view(l), Lit::Atom(n) if n.neg() && n.gated()) || matches!(b.view(l), Lit::Agg { atom: n, .. } if n.gated()))
                && first != Some(joins[i])
                && b.vars(joins[i]).iter().any(|v| !bound(v))
                && (0..joins.len()).any(|j| j != i)
        };
        let disconnected = |i: usize, prev: u64, bound: &VarSet| {
            let is_bound = |v: VarSlot| bound.contains(v);
            !connected(joins[i], bound)
                && (0..joins.len()).any(|j| {
                    j != i
                        && prev & (1 << j) == 0
                        && connected(joins[j], bound)
                        && !gate_waits(j, &is_bound)
                        && !shape_waits(j, prev, &is_bound)
                })
        };
        // The search's variables as bits: a body with more than 128 is ordered greedily, as a long one is.
        let mut var_ids: Vec<Option<usize>> = vec![None; b.rule.var_count()];
        let mut n_vars = 0usize;
        for l in 0..b.len() {
            for v in b.vars(l).iter() {
                if var_ids[v.index()].is_none() {
                    var_ids[v.index()] = Some(n_vars);
                    n_vars += 1;
                }
            }
        }
        // No cross product priced from a default size (O-join-shape-directives, item 4): while a connected step remains,
        // a step sharing no variable with what is joined is not taken where it or a connected step has no size of its
        // own (`card`'s 1,000 rows): `pv__ins` crossed `pv` with `retparam` before an unsized 15-row `posarg__plus`.
        let jmask: Vec<u128> = joins.iter().map(|&j| b.vars(j).iter().filter(|&v| !pinned.contains(v)).filter_map(|v| var_ids[v.index()]).fold(0u128, |m, k| if k < 128 { m | 1u128 << k } else { m })).collect();
        // The head's variables as bits, where each is a body variable numbered under 128 (`step`'s head-bound rule).
        let head_mask: Option<u128> = head_vars.iter().try_fold(0u128, |m, v| var_ids[v.index()].filter(|&k| k < 128).map(|k| m | 1u128 << k));
        // The joins with no size of their own, read from the statistics once per search.
        let no_size: u64 = (0..joins.len()).filter(|&i| matches!(b.view(joins[i]), Lit::Atom(a) if !a.neg() && { let r = b.rel(a); r != "node" && !self.stats.card.contains_key(r) && !self.stats.lazy.0.contains_key(r) && !self.stats.solving.contains(r) })).fold(0, |m, i| m | 1 << i);
        // The joins of a relation with no rows of its own when priced: unsized, or empty (its rows come later, as a
        // guest round's do). Not the delta, whose rows are its wave's. Read once per search, as `no_size` is.
        let no_rows: u64 = (0..joins.len())
            .filter(|&i| {
                first != Some(joins[i])
                    && (no_size >> i & 1 == 1 || matches!(b.view(joins[i]), Lit::Atom(a) if !a.neg() && self.stats.card.get(b.rel(a)).is_some_and(|&n| n <= 0.0)))
            })
            .fold(0, |m, i| m | 1 << i);
        let no_rows_when_priced = |i: usize| no_rows >> i & 1 == 1;
        let unfounded_cross = |i: usize, prev: u64, bound: u128, waiting: u64| -> bool {
            (prev != 0 || bound != 0) && unfounded_cross(i, prev | waiting, bound, &jmask, no_size)
        };
        // The greedy order (Postgres's `geqo_threshold`): the cheapest connected step next. Long bodies take it; under
        // `RERAIL_PLAN_GREEDY_PROBE` (a measurement aid) every searched body is also ordered so, and compared.
        let greedy = |candidates: &mut u64| -> Option<Best> {
            let (mut work, mut rows, mut order, mut bound, mut rest) = best_of.get(&0).cloned().expect("the empty order");
            let mut done: u64 = 0;
            // The work and rows where the head's variables are all bound before a join (`witnessed`), as `price`'s.
            let mut tail: Option<(f64, f64)> = None;
            while done != full_mask {
                let mut best: Option<(usize, f64, f64, Option<Mode>)> = None;
                for (i, &l) in joins.iter().enumerate() {
                    if done & (1 << i) != 0 || order.is_empty() && (!matches!(b.view(l), Lit::Atom(_)) || !starts(l)) {
                        continue;
                    }
                    if disconnected(i, done, &bound) || gate_waits(i, &|v: VarSlot| bound.contains(v)) || shape_waits(i, done, &|v: VarSlot| bound.contains(v)) {
                        continue;
                    }
                    let Some((w, out, mode)) = step(l, rows, &bound) else { continue };
                    *candidates += 1;
                    if best.is_none_or(|b| w < b.1) {
                        best = Some((i, w, out, mode));
                    }
                }
                let Some((i, w, out, mode)) = best else { break };
                let head_bound = head_vars.is_subset(&bound);
                let live = bound.minus(&pinned);
                let crossed = !live.is_empty() && b.vars(joins[i]).is_disjoint(&live);
                let (prev_work, prev_rows) = (work, rows);
                order.push(Step { at: joins[i], mode });
                bound.extend(b.vars(joins[i]));
                let (closed, filtered) = close(&mut order, out, &mut bound, &mut rest);
                rows = closed;
                work += w + filtered;
                if crossed && (tail.is_some() || head_bound) {
                    tail = Some((work, rows));
                } else if tail.is_none() && head_bound {
                    tail = Some((prev_work, prev_rows));
                }
                done |= 1 << i;
            }
            (done == full_mask).then_some((witnessed(work, tail, rows), rows, order, bound, rest))
        };
        // `RERAIL_PLAN_SHOW=<head>` (dev): what the planner knows of each atom where it orders the head's rules: the
        // search's, and a greedy order's taken without a search.
        let shown = rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RERAIL_PLAN_SHOW").ok()).is_some_and(|r| r.split(',').any(|name| name == b.rel(b.head())));
        let show_atoms = |what: &str| {
            eprintln!("plan show {} {what} first {first:?} fixed {} no_size {no_size:b} no_rows {no_rows:b} at {}", b.show_head(), fixed.is_some(), rerail_prof::code_rule_dsl::logic::profile::bound::<PlanSite>().0);
            for &j in &joins {
                let Some(a) = b.atom(j) else { continue };
                let rel = b.rel(a);
                let cols: Vec<String> = (0..b.args(j).len()).map(|c| format!("ndv {:?} fan {:?} counts {} keys {}", self.ndv.get(&(rel.to_owned(), c)), self.stats.fan.get(&(rel.to_owned(), c)), self.stats.counts.at(rel, c).is_some(), self.stats.keys.at(rel, c).is_some())).collect();
                eprintln!(
                    "plan show   atom {}: derived {} held {} view {} card {:?} lazy {} solving {} col {:?} | {}",
                    b.show_atom(a),
                    self.derived.contains(rel),
                    self.stats.held.contains(rel),
                    self.view_src.contains_key(rel),
                    self.stats.card.get(rel),
                    self.stats.lazy.0.contains_key(rel),
                    self.stats.solving.contains(rel),
                    self.stats.col.get(rel, &sql_col(rel, 0)),
                    cols.join("; ")
                );
            }
        };
        let (probe, greedy_first) = rerail_prof::code_rule_dsl::logic::profile::setting(|| (std::env::var_os("RERAIL_PLAN_GREEDY_PROBE").is_some(), std::env::var("RERAIL_PLAN_GREEDY_FIRST").map_or(true, |v| v != "off")));
        let greedy_probe = (probe && joins.len() >= 3).then(|| { let mut c = 0; let g = greedy(&mut c); (g, c) });
        // Greedy first (decision 0123 §7; `RERAIL_PLAN_GREEDY_FIRST=off` searches as before): its order where its work
        // is under what the search would cost (`search_rows`), so the order a search finds could save less than the
        // search costs. An order so taken that ran over a search's work is searched at its next plan
        // (`plan_rule_reused`, `mispriced`).
        // A start (decision 0258): the order it was given, where it runs, is led by the line's delta and prices under
        // what the search would cost. Priced under this search's set-up, so a start refused costs its steps alone.
        let started = cx.start.take().and_then(|o| price(&o, &mut candidates).ok())
            .filter(|(work, _, order)| *work <= search_rows(b, first) && self.valid_live_driver(order, b, first))
            .map(|(work, rows, order)| {
                let mut bound = VarSet::new();
                for l in 0..b.len() { bound.extend(b.vars(l)); }
                (work, rows, order, bound, Vector::new())
            });
        cx.started = started.is_some();
        let cheap_greedy = (started.is_none() && greedy_first && !cx.wide && fixed.is_none() && joins.len() >= 3 && joins.len() <= GREEDY)
            .then(|| greedy(&mut candidates))
            .flatten()
            // Priced as the walk runs it (`price`: `witnessed` over the tail past the bound head), as a start is, not
            // at `step`'s one witness a step: a tail whose rows hold no witness reads every one of them. ep2's hiding
            // bound, `fzk($d) :- demand($d), node($d, $s, …), guest_place(_, $s, …)`, must join `node` before the
            // unconnected `guest_place`; with no guest place, priced at a row a document (80), it read every node of
            // each (400,983 rows a chunk, 131 M in the run's 329 programs).
            .and_then(|g| {
                let (work, rows, _) = price(&g.2, &mut candidates).ok()?;
                Some((work, rows, g.2, g.3, g.4))
            })
            .filter(|g| g.0 <= search_rows(b, first));
        if started.is_none() {
            run_counts().searches[usize::from(cheap_greedy.is_some())].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        if let Some(g) = started {
            best_of.insert(full_mask, g);
        } else if let Some(g) = cheap_greedy {
            super::super::profile::decision("plan cache (decision 0038)", || "greedy first: its work under a search's".into());
            if shown {
                show_atoms("greedy first");
                eprintln!("plan show   greedy work {:.1} rows {:.1}: {}", g.0, g.1, b.shown(&g.2).join(" , "));
            }
            best_of.insert(full_mask, g);
        } else if joins.len() > joins::greedy_limit(GREEDY, cx.wide) || n_vars > 128 {
            if let Some(g) = greedy(&mut candidates) {
                best_of.insert(full_mask, g);
            }
        } else {
        // The search keeps per subset only its best cost and a back pointer (the last join, its mode, the subset
        // before). What a subset binds and which filters it has placed do not depend on the order that reached it
        // (readiness only grows with what is bound), so they are worked out once per subset, not per candidate; the
        // chosen order is rebuilt from the back pointers at the end, its filters placed as `close` places them.
        struct Cell {
            work: f64,
            rows: f64,
            prev: u64,
            last: usize,
            mode: Option<Mode>,
            /// Its rows rest only on relations with no rows of their own when priced (empty, or unsized): a
            /// cross product taken from it is priced from at least a search's rows (`SEARCH_WORK`), not theirs.
            unfounded: bool,
            /// Its last join's rows out a row in, and the rule that priced them (decision 0354's features).
            fan: f64,
            basis: &'static str,
            /// Its work as each step reads (`work` is that past the head's binding scaled by `witnessed`), and,
            /// once the head is bound, the work and rows at that point: the tail (`witnessed`).
            raw: f64,
            tail: Option<(f64, f64)>,
        }
        let filters: Vector<usize> = (0..b.len()).filter(|&i| !b.is_join(i)).collect();
        // Each filter's share of rows passed on (decision 0297); a body's first 128 filters are priced.
        let pass: Vector<f64> = filters.iter().map(|&f| b.filter_pass(f)).collect();
        // The equalities of a call and a variable, priced where they are placed (`pass_at`).
        let tests: u128 = filters.iter().take(128).enumerate().filter(|&(_, &f)| matches!(b.view(f), Lit::Cmp { l: x, op: CmpOp::Eq, r: y } if matches!((x, y), (TermRef::Call(..), TermRef::Var(_)) | (TermRef::Var(_), TermRef::Call(..))))).fold(0u128, |m, (k, _)| m | 1 << k);
        // Variables as bits (`var_ids`): a subset's bound variables are a mask, and a set of names is made only to
        // price a join or test a filter the first time its own variables are bound so.
        let names: Vec<VarSlot> = {
            let mut n: Vec<(usize, VarSlot)> = var_ids.iter().enumerate().filter_map(|(s, k)| k.map(|k| (k, VarSlot(s as u32)))).collect();
            n.sort();
            n.into_iter().map(|(_, v)| v).collect()
        };
        let bits_of = |vs: &VarSet| vs.iter().fold(0u128, |m, v| m | 1u128 << var_ids[v.index()].expect("a body variable"));
        let set_of = |bits: u128| -> VarSet { VarSet::of(names.iter().enumerate().filter(|(k, _)| bits >> k & 1 == 1).map(|(_, v)| *v)) };
        let lit_bits: Vec<u128> = (0..b.len()).map(|l| bits_of(b.vars(l))).collect();
        // Whether a filter is ready reads only its own variables (`ready`, kept by them: `Readiness`).
        let mut readiness = Readiness::new(&lit_bits);
        let mut ready_at = |f: usize, bound: u128| -> bool { readiness.ready(f, bound, |own| b.ready(f, &set_of(own))) };
        // A subset's bound variables and the filters it has placed (bit `k`: `filters[k]`).
        // A recheck's head (`pre`), bound before every subset: its variables that the body reads.
        let pre_bits = pre.iter().filter_map(|v| var_ids[v.index()]).fold(0u128, |m, k| if k < 128 { m | 1u128 << k } else { m });
        let mut closure = |mask: u64| -> (u128, u128) {
            let mut bound = pre_bits;
            if mask == 0 && pre_bits == 0 {
                return (bound, 0);
            }
            for (i, &j) in joins.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    bound |= lit_bits[j];
                }
            }
            let mut placed = vec![false; filters.len()];
            let mut progressed = true;
            while progressed {
                progressed = false;
                for (k, &f) in filters.iter().enumerate() {
                    if !placed[k] && ready_at(f, bound) && !call_waits(f, &|v: VarSlot| var_ids[v.index()].is_some_and(|k| bound >> k & 1 == 1), &|j: usize| joins.iter().position(|&x| x == j).is_none_or(|i| mask & (1 << i) == 0)) {
                        placed[k] = true;
                        bound |= lit_bits[f];
                        progressed = true;
                    }
                }
            }
            let placed = placed.iter().enumerate().take(128).filter(|(_, p)| **p).fold(0u128, |m, (k, _)| m | 1 << k);
            (bound, placed)
        };
        // A join's pricing depends on which of its variables are bound (and, for a range read, those of the body's
        // `docof` atoms), not on the rows coming in: its factors are worked out once per such pattern, and each
        // candidate applies them to its rows exactly as `step` does.
        #[derive(Clone, Copy)]
        enum Price {
            No,
            /// Rows a binding, a range's where it reads one, the rule `atom_rows` priced it by, and a scan's work a
            /// row (`scan_cost`).
            Atom(f64, Option<f64>, &'static str, f64),
            Climb(f64),
            Descend(f64),
        }
        let mut docof_vars = VarSet::new();
        for d in 0..b.len() {
            if let Lit::Atom(a) = b.view(d)
                && !a.neg()
                && self.docof.contains_key(b.rel(a))
            {
                docof_vars.extend(b.vars(d));
            }
        }
        let relevant: Vec<u128> = joins
            .iter()
            .map(|&j| {
                let mut v = b.vars(j).clone();
                if matches!(b.view(j), Lit::Atom(_)) {
                    v.extend(&docof_vars);
                }
                bits_of(&v)
            })
            .collect();
        let mut prices: rustc_hash::FxHashMap<(usize, u128), Price> = Default::default();
        let mut price = |i: usize, bits: u128| -> Price {
            let pattern = bits & relevant[i];
            let compute = || {
                let bound = &set_of(bits);
                let j = joins[i];
                match b.view(j) {
                Lit::Atom(_) => {
                    let rows = atom_rows(j, bound);
                    let by = basis.get();
                    Price::Atom(rows, doc_range(j, bound).map(|(_, r)| r), by, scan_cost(j, bound))
                }
                Lit::Nearest { n, a, kindset } => {
                    if !b.ready(j, bound) {
                        Price::No
                    } else if bound.contains(n) {
                        Price::Climb(stats.steps(kinds.get(&n).map(String::as_str), b.v.text(kindset)))
                    } else {
                        Price::Descend(kinds.get(&a).and_then(|k| stats.tree.size(k)).unwrap_or(stats.nodes / 1000.0))
                    }
                }
                _ => Price::No,
                }
            };
            *prices.entry((i, pattern)).or_insert_with(compute)
        };
        // `step` (outside a long body's greedy order) from a price.
        let priced = |p: Price, rows: f64| -> Option<(f64, f64, Option<Mode>)> {
            match p {
                Price::No => None,
                Price::Atom(ar, range, _, scan) => {
                    let out = rows * ar;
                    if let Some(r) = range
                        && rows * r < out
                    {
                        let out = rows * r;
                        return Some((out, out, Some(Mode::Range)));
                    }
                    Some((out * scan, out, None))
                }
                Price::Climb(steps) => Some((rows * steps, rows, Some(Mode::Climb))),
                Price::Descend(size) => Some((rows * size, rows * size, Some(Mode::Descend))),
            }
        };
        // The share of a join's rows a range read leaves (`setfix::ranges`): a positive atom of a relation rules make,
        // not this component, probed by a bound key, whose new variable later comparisons bound by values bound
        // already, reads only the rows between them, in the order on its key then that column (`index_then`). The
        // comparisons still pass their share on as filters; this prices the rows read. `bcgp_line($p, $l, _)` probed by
        // `$p` with `$l > $a, $l < $b` reads a pair's lines between its decorator and its def, not its file's.
        let range_pass = |i: usize, bound: u128| -> f64 {
            let j = joins[i];
            let Lit::Atom(a) = b.view(j) else { return 1.0 };
            let rel = b.rel(a);
            // Rows a rule made here, or an input the run holds (`Stats::held`): rows with an order to range over. A
            // view of a source reads its own indexes.
            if a.neg() || jmask[i] & bound == 0 || !(self.derived.contains(rel) || self.stats.held.contains(rel)) || self.view_src.contains_key(rel) || self.stats.solving.contains(rel) {
                return 1.0;
            }
            let mut new = jmask[i] & !bound;
            let mut best = 1.0f64;
            while new != 0 {
                let v = new.trailing_zeros();
                new &= new - 1;
                let mut share = 1.0;
                for (k, &f) in filters.iter().enumerate() {
                    if matches!(b.view(f), Lit::Cmp { op: CmpOp::Lt | CmpOp::Le | CmpOp::Gt | CmpOp::Ge, .. }) && lit_bits[f] & !bound == 1u128 << v {
                        share *= pass[k];
                    }
                }
                best = best.min(share);
            }
            best
        };
        // Decision 0706 §3: a probe of an input the run holds reads its order on the probe's columns (E5's), built ahead
        // of its level. The search prices it with what is available: an order the run's readers probed before is
        // scheduled, its build shared by the plans that read it; one never probed is absent, and the first plan to
        // probe it pays its whole build. The price is work (rows, at a probe's ns a row), added once to the step.
        // Per join, where it may read such an order: the absent order's price over its relation's rows, and the orders
        // available of that relation, by their columns as a mask, with their prices (found once a search).
        // `RERAIL_ORDER_PRICES=off` (a measurement aid) prices none: on `all` these prices cost instructions +0.8% to
        // +1.7% for the same rows (decision 0706 step 5's record).
        // Derived inputs' probes are priced separately by AD-018 P5 (`probe_cost` / `read_work`, below), never here,
        // so derived probes are not double-priced.
        let priced_orders = super::super::native::setfix::access::order_prices();
        let orders: Vec<Option<(f64, Vec<(u64, f64)>)>> = joins
            .iter()
            .map(|&j| {
                let Lit::Atom(a) = b.view(j) else { return None };
                let rel = b.rel(a);
                if !priced_orders || a.neg() || !self.stats.held.contains(rel) || self.derived.contains(rel) || self.view_src.contains_key(rel) || self.stats.solving.contains(rel) {
                    return None;
                }
                use rerail_logic_core::code_rule_dsl::logic::access::{Kind, build_ns};
                Some((build_ns(&Kind::Order(Vec::new()), self.card(rel) as u64), super::super::native::setfix::access::orders_of(rel)))
            })
            .collect();
        let order_cost = |i: usize, bound: u128| -> f64 {
            let Some((absent, of)) = &orders[i] else { return 0.0 };
            if jmask[i] & bound == 0 {
                return 0.0;
            }
            let j = joins[i];
            let cols = b.args(j).iter().enumerate().filter(|&(_, &t)| b.constant(t).is_some() || matches!(t, TermRef::Var(v) if pinned.contains(v) || var_ids[v.index()].is_some_and(|k| k < 128 && bound >> k & 1 == 1))).fold(0u64, |m, (c, _)| m | 1 << c.min(63));
            // No column bound, or every one (a membership test, E2's filters and node bits): no order read.
            let all = (1u64 << b.args(j).len().min(63)) - 1;
            if cols == 0 || cols == all {
                return 0.0;
            }
            of.iter().find(|&&(m, _)| m == cols).map_or(*absent, |&(_, c)| c) / rerail_logic_core::code_rule_dsl::logic::access::PROBE_NS
        };
        // A join's probes priced by the form serving its key (`read_work`, P5), as `step_all` prices them.
        let probe_cost = |i: usize, bound: u128, probes: f64, out: f64| -> f64 {
            let j = joins[i];
            let Lit::Atom(a) = b.view(j) else { return 0.0 };
            if !all_shaped {
                return 0.0;
            }
            let args = b.args(j);
            let cols: Vec<usize> = args.iter().enumerate().filter(|&(_, &t)| b.constant(t).is_some() || matches!(t, TermRef::Var(v) if pinned.contains(v) || var_ids[v.index()].is_some_and(|k| k < 128 && bound >> k & 1 == 1))).map(|(c, _)| c).collect();
            let rel = b.rel(a);
            read_work(rel, args.len(), &cols, probes, out, self.derived.contains(rel))
        };
        // By subset mask (at most `GREEDY` joins, so 4,096 subsets).
        let mut cells: Vec<Option<Cell>> = (0..1usize << joins.len()).map(|_| None).collect();
        let mut closed: Vec<(u128, u128)> = vec![(0, 0); 1 << joins.len()];
        closed[0] = closure(0);
        // The filters a recheck's head makes ready before any join (Q208), each passing its share on.
        let (rows0, work0) = {
            let (mut rows, mut work, mut placed) = (start_rows, 0.0, closed[0].1);
            while placed != 0 {
                let k = placed.trailing_zeros() as usize;
                placed &= placed - 1;
                rows *= pass[k];
                work += rows;
            }
            (rows, work)
        };
        cells[0] = Some(Cell { work: work0, rows: rows0, prev: 0, last: usize::MAX, mode: None, unfounded: false, fan: 1.0, basis: "", raw: work0, tail: None });
        // Only the subsets one join more than a subset reached (with the delta first, half of them or fewer): a
        // subset no order reaches has no cell, and its closure is not worked out. Each is solved as before, its last
        // joins tried in the same order, so the plan is the same.
        let mut reached: Vector<u64> = rerail_blocks::vector![0];
        // The candidates of the full subset, each the best order ending in its last join: the search's runners-up
        // (decision 0203 §1), kept for a later choice.
        let mut finals: Vec<(f64, u64, usize, Option<Mode>, f64, &'static str)> = Vec::new();
        // A subset is solved from smaller ones only, so the order its size's subsets are solved in is free: each is
        // taken once (`listed`), not sorted (a sort of each size's subsets was 14% of a cold run's searches).
        let mut listed = vec![false; 1usize << joins.len()];
        for _size in 1..=joins.len() {
            let mut next: Vector<u64> = rerail_blocks::vector::Vector::new();
            for &m in &reached {
                for j in 0..joins.len() {
                    let n = m | 1 << j;
                    if m & (1 << j) == 0 && !listed[n as usize] {
                        listed[n as usize] = true;
                        next.push(n);
                    }
                }
            }
            reached.clear();
            for mask in next {
                let subset: Vector<usize> = (0..joins.len()).filter(|&i| mask & (1 << i) != 0).collect();
                let mut best: Option<Cell> = None;
                let mine = closure(mask);
                for i in py_set_order(&subset) {
                    let prev = mask & !(1 << i);
                    let Some(from) = cells[prev as usize].as_ref() else { continue };
                    if prev == 0 && !matches!(b.view(joins[i]), Lit::Atom(_)) {
                        continue; // an anchor is an atom
                    }
                    if prev == 0 && !starts(joins[i]) {
                        continue; // The delta or a connected, fixed changed-input demand.
                    }
                    let (bound, placed_prev) = &closed[prev as usize];
                    let is_bound = |v: VarSlot| var_ids[v.index()].is_some_and(|k| bound >> k & 1 == 1);
                    if gate_waits(i, &is_bound) || shape_waits(i, prev, &is_bound) {
                        continue;
                    }
                    // A join held back by a gate or `.shape` cannot run yet, so it is not a runnable connected step
                    // that forbids taking a cross product (`c_order_after`'s `done_c_order` gate waits on `$q, $w`).
                    let waiting: u64 = (0..joins.len())
                        .filter(|&j| j != i && prev >> j & 1 == 0 && (gate_waits(j, &is_bound) || shape_waits(j, prev, &is_bound)))
                        .fold(0, |m, j| m | 1 << j);
                    if unfounded_cross(i, prev, *bound, waiting) {
                        continue;
                    }
                    // Smoking gun 10's cold case (t34): `frag_str` planned before the guest round made `doc_role`'s
                    // rows took `doc_role(d, 17505)` (empty, priced at one row) first, then `kind($s, 1255)` crossed
                    // with it (7.1 M rows where 2,455 came), where `kind` first and `doc_role` probed by `@doc` was
                    // as cheap as priced. A cross product multiplies rows no row of the relations it follows vouched
                    // for: priced from a search's rows at least, it is taken only where it is cheap even so.
                    // A recheck (`Body::with_head_bound`, `pre_bits != 0`) already has its head's variables bound at
                    // `prev == 0`: a first join sharing none with them is a cross product over every recheck candidate
                    // and must not be discounted by `witnessed` as if it were a witness of the head.
                    let crossed = (prev != 0 || pre_bits != 0) && jmask[i] & *bound == 0;
                    let left = if crossed && from.unfounded { from.rows.max(SEARCH_WORK) } else { from.rows };
                    let p = price(i, *bound);
                    let by = match p { Price::Atom(_, _, by, _) => by, _ => "" };
                    let Some((w, mut out, mode)) = priced(p, left) else { continue };
                    let w = w * range_pass(i, *bound) + order_cost(i, *bound) + probe_cost(i, *bound, left, out);
                    let fan = if left > 0.0 { out / left } else { 0.0 };
                    let unfounded = (prev == 0 || from.unfounded) && no_rows_when_priced(i);
                    candidates += 1;
                    // The filters this join makes ready, as `close` places them: each passes its share on, and its work
                    // is the rows it passes on (decision 0297).
                    let mut filtered = 0.0;
                    let mut new = mine.1 & !placed_prev;
                    // The variables bound before the new filters: the joins', the head's, and the placed filters'.
                    let joined = *bound | lit_bits[joins[i]];
                    while new != 0 {
                        let k = new.trailing_zeros() as usize;
                        new &= new - 1;
                        out *= if tests >> k & 1 == 1 { self.pass_at(b, filters[k], &|v: VarSlot| var_ids[v.index()].is_some_and(|x| joined >> x & 1 == 1)) } else { pass[k] };
                        filtered += out;
                    }
                    // Past the head's binding, priced as the walk runs it (`witnessed`), as a fixed order is (`price`);
                    // the tail starts at the first join made with every head variable bound before it. The walk passes
                    // on one witness a binding (`setfix::tail`), and a step reads a binding's rows until its first:
                    // all of them where none passes, so `rr_agg15($a, $b, $p) :- rr_ctx16($a, $b, $p),
                    // bcgp_line($p, $l, _), !bcgp_at_line($p, $l), $l > $a, $l < $b` led from the pairs (64.8 K)
                    // read every line of each pair's file (28.6 s against 5.4 s led from the lines). The rows here are
                    // every row walked, as the fixed order's are: a second cut of the rows passed on to the bindings
                    // (Q245 item 5, made apart from this one) left the share of witnesses always all, and Q240's
                    // documents no longer led (1 M rows where 1,200 come, Q411).
                    let raw = from.raw + w + filtered;
                    // A cross product in the tail is not discounted by its witnesses: its rows are not witnesses (no row
                    // of what it follows vouched for them), and a binding with none reads all of them. It is paid in
                    // full, and the tail starts again after it, its rows the bindings. Discounted, RUF007's climb seed
                    // in main's pack crossed `child($p12, $c11, _)` and `child($p8, $c7, _)` after the head was bound
                    // (71 K bindings, 2·10¹⁰ crossed rows, priced as 4,194) and ran past 90 s on one file.
                    let head_bound = head_mask.is_some_and(|h| *bound & h == h);
                    let tail = if crossed && (from.tail.is_some() || head_bound) {
                        Some((raw, out))
                    } else {
                        from.tail.or_else(|| head_bound.then_some((from.raw, left)))
                    };
                    let cand = Cell { work: witnessed(raw, tail, out), rows: out, prev, last: i, mode, unfounded, fan, basis: by, raw, tail };
                    if mask == full_mask {
                        finals.push((cand.work, prev, i, mode, fan, by));
                    }
                    if best.as_ref().is_none_or(|b| cand.work < b.work) {
                        best = Some(cand);
                    }
                }
                if let Some(b) = best {
                    cells[mask as usize] = Some(b);
                    closed[mask as usize] = mine;
                    reached.push(mask);
                }
            }
        }
        // The best orders, rebuilt: the full one, and (for `RDL_EXPLAIN`) the two-join prefixes.
        let rebuild = |mask: u64| -> Option<Best> {
            let cell = cells[mask as usize].as_ref()?;
            let mut path = Vec::new();
            let mut at = mask;
            while at != 0 {
                let c = cells[at as usize].as_ref().expect("a reached subset");
                path.push((c.last, c.mode));
                at = c.prev;
            }
            let (mut order, mut bound, mut rest) = (Vec::new(), pre.clone(), filters.clone());
            if !pre.is_empty() {
                close(&mut order, 1.0, &mut bound, &mut rest);
            }
            for (i, mode) in path.into_iter().rev() {
                order.push(Step { at: joins[i], mode });
                bound.extend(b.vars(joins[i]));
                close(&mut order, 1.0, &mut bound, &mut rest);
            }
            Some((cell.work, cell.rows, order, bound, rest))
        };
        // `RERAIL_PLAN_SHOW=<head>` (dev): the search's cells of one and two joins, and the full order's, as priced.
        if shown {
            show_atoms("search");
            for (m, c) in cells.iter().enumerate().filter_map(|(m, c)| c.as_ref().map(|c| (m as u64, c))) {
                if m.count_ones() <= 5 || m == full_mask {
                    let lits: Vec<String> = (0..joins.len()).filter(|&i| m >> i & 1 == 1).map(|i| b.atom(joins[i]).map_or_else(|| format!("#{}", joins[i]), |a| b.show_atom(a))).collect();
                    eprintln!("plan show   {m:b} last {} work {:.1} rows {:.1} unfounded {} by {}: {}", c.last, c.work, c.rows, c.unfounded, c.basis, lits.join(" , "));
                }
            }
        }
        let explain = rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RDL_EXPLAIN").ok()).is_some_and(|r| r.split(',').any(|name| name == b.rel(b.head())));
        for mask in (0..cells.len() as u64).filter(|&m| cells[m as usize].is_some()) {
            if (mask == full_mask || (explain && mask.count_ones() == 2))
                && let Some(b) = rebuild(mask) {
                    best_of.insert(mask, b);
                }
        }
        subsets_reached = cells.iter().filter(|c| c.is_some()).count() as u64;
        // Decision 0354: an order's steps as this search priced them, for the learned model's features: each join's
        // rows a row in and basis from its cell (`last`: a runner-up's final join, which is not its subset's cell),
        // a filter passing its share; access and source as the plan record names them, their first words.
        let source_of = |rel: &str| -> &'static str {
            if rel.starts_with(super::super::strings::RELATION) {
                "text test"
            } else if self.is_input(pf, rel) {
                "input"
            } else if self.view_src.contains_key(rel) {
                "view of an input"
            } else {
                "derived"
            }
        };
        let planned = |order: &[Step], last: Option<(usize, f64, &'static str)>| -> Option<Vec<super::super::profile::StepPlan>> {
            let (mut mask, mut r, mut bound) = (0u64, 1.0f64, VarSet::new());
            let n = order.iter().filter(|s| joins.contains(&s.at)).count();
            let (mut seen, mut out) = (0, Vec::with_capacity(order.len()));
            for s in order {
                let (access, source, by): (&str, &str, &str) = match joins.iter().position(|&j| j == s.at) {
                    Some(i) => {
                        seen += 1;
                        mask |= 1 << i;
                        let (fan, by) = match last {
                            Some((li, fan, by)) if seen == n && li == i => (fan, by),
                            _ => {
                                let c = cells[mask as usize].as_ref()?;
                                if c.last != i {
                                    return None;
                                }
                                (c.fan, c.basis)
                            }
                        };
                        r *= fan;
                        match b.view(s.at) {
                            Lit::Atom(a) => {
                                let args = b.args(s.at);
                                let c = (0..args.len()).filter(|&c| b.constant(args[c]).is_some() || matches!(args[c], TermRef::Var(v) if bound.contains(v))).count();
                                let access = match s.mode {
                                    Some(Mode::Range) => "range",
                                    _ if c == 0 => "scan",
                                    _ if c == args.len() => "membership",
                                    _ => "lookup",
                                };
                                (access, source_of(b.rel(a)), by)
                            }
                            Lit::Nearest { .. } => (s.mode.map_or("nearest", Mode::name), "tree", ""),
                            _ => ("filter", "", ""),
                        }
                    }
                    None => match b.view(s.at) {
                        Lit::Atom(a) => {
                            r *= b.filter_pass(s.at);
                            ("anti-join", source_of(b.rel(a)), "")
                        }
                        Lit::Cmp { op, .. } => {
                            r *= self.pass_at(b, s.at, &|v| bound.contains(v));
                            (if op == CmpOp::Eq { "assign" } else { "filter" }, "", "")
                        }
                        Lit::Agg { .. } => ("aggregate", "", ""),
                        _ => {
                            r *= b.filter_pass(s.at);
                            ("filter", "", "")
                        }
                    },
                };
                bound.extend(b.vars(s.at));
                out.push(super::super::profile::StepPlan { literal: String::new(), access: access.to_owned(), source: source.to_owned(), rows: r, all: r, passed: Vec::new(), basis: by.to_owned(), vars: Vec::new() });
            }
            Some(out)
        };
        // Made for a batch pricer's features.
        let pricing = joins::pricing();
        if fixed.is_none() && joins::on() && finals.len() > 1 {
            finals.sort_by(|a, b| a.0.total_cmp(&b.0));
            let best_last = cells[full_mask as usize].as_ref().map(|c| c.last);
            let alternatives: Vec<(Vec<Step>, f64)> = finals
                .iter()
                .filter(|f| Some(f.2) != best_last)
                .take(joins::ALTERNATIVES)
                .filter_map(|&(work, prev, last, mode, fan, by)| {
                    let (_, _, mut order, mut bound, mut rest) = rebuild(prev)?;
                    order.push(Step { at: joins[last], mode });
                    bound.extend(b.vars(joins[last]));
                    close(&mut order, 1.0, &mut bound, &mut rest);
                    if pricing && rest.is_empty() && let Some(st) = planned(&order, Some((last, fan, by))) {
                        cx.steps_of.push((order.clone(), st));
                    }
                    rest.is_empty().then_some((order, work))
                })
                .collect();
            cx.runners_up = alternatives;
        }
        if pricing && let Some(best) = best_of.get(&full_mask) && let Some(st) = planned(&best.2, None) {
            cx.steps_of.push((best.2.clone(), st));
        }
        }
        if let Some((g, gc)) = &greedy_probe
            && joins.len() <= GREEDY
            && let Some(best) = best_of.get(&full_mask)
        {
            let same = g.as_ref().is_some_and(|g| g.2.iter().map(|s| (s.at, s.mode)).eq(best.2.iter().map(|s| (s.at, s.mode))));
            let regret = g.as_ref().map_or(f64::INFINITY, |g| g.0 - best.0);
            let ratio = g.as_ref().map_or(f64::INFINITY, |g| g.0 / best.0.max(1e-9));
            let bucket = if same { "same order".to_string() } else if ratio <= 1.01 { "other order, same work".into() } else if regret <= SEARCH_FIXED_ROWS + candidates as f64 { "greedy worse by less than the search costs".into() } else if ratio <= 2.0 { "greedy worse, under 2x".into() } else { "greedy worse, over 2x".into() };
            super::super::profile::decision("greedy against the search (RERAIL_PLAN_GREEDY_PROBE)", || format!("{} joins: {bucket}", joins.len().min(9)));
            // Greedy first: its order taken where its own work is under what the search costs, so a better order
            // could save less than the search would cost.
            let cost = SEARCH_FIXED_ROWS + candidates as f64;
            let taken = g.as_ref().is_some_and(|g| g.0 <= cost);
            // The run's own (decision 0442).
            #[derive(Default)]
            struct Sums(parking_lot::Mutex<[f64; 8]>);
            let sums = crate::code_rule_dsl::logic::run::local::<Sums>();
            let mut s = sums.0.lock();
            let at = if taken { 0 } else { 4 };
            s[at] += 1.0;
            s[at + 1] += candidates as f64;
            s[at + 2] += *gc as f64;
            s[at + 3] += if same { 0.0 } else { regret.clamp(0.0, 1e12) };
            let n = (s[0] + s[4]) as u64;
            if n.is_power_of_two() || n.is_multiple_of(1000) {
                eprintln!("greedy probe: {n} searches; greedy taken {} (candidates {}, greedy {}, regret {} rows); searched {} (candidates {}, greedy {}, regret {} rows)", s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]);
            }
        }
        let full: u64 = (0..joins.len()).map(|i| 1u64 << i).sum();
        if rerail_prof::code_rule_dsl::logic::profile::setting(|| std::env::var("RDL_EXPLAIN").ok()).is_some_and(|r| r.split(',').any(|name| name == b.rel(b.head()))) {
            // The chosen order's estimates step by step, and every two-step prefix's, for this head's rules.
            // Report the provenance of estimates, without recounting inputs. This
            // distinguishes a missing histogram from a bad cost calculation.
            for i in (0..b.len()).filter(|&i| b.atom(i).is_some()) {
                let rel = b.rel(b.atom(i).expect("an atom"));
                let columns:Vec<_>=b.args(i).iter().enumerate().map(|(c,t)| {
                    let key=(rel.to_string(),c);
                    let histogram=stats.dfreq.get(&key);
                    let wanted=b.constant(*t);
                    format!("c{c}: ndv={:?} fan={:?} exact_values={:?} wanted={wanted:?} exact_count={:?} prior={:?}",
                        self.ndv.get(&key),stats.fan.get(&key),histogram.map(|f| f.len()),
                        wanted.as_ref().and_then(|v|histogram.map(|f|f.get(v).copied().unwrap_or(0))),
                        wanted.as_ref().and_then(|v|stats.const_freq(rel,&self.col(rel,c),v)))
                }).collect();
                eprintln!("    statistics {} card={} [{}]",rel,self.card(rel),columns.join("; "));
            }
            if let Some((work, rows, order, _, _)) = best_of.get(&full) {
                eprintln!("EXPLAIN {head} (delta {first:?}): work {work:.0} rows {rows:.1}");
                for &i in &delta_misses { eprintln!("    disjoint delta key domains: {}", b.show(i)); }
                let mut bound = VarSet::new();
                let mut r = 1.0;
                for s in order {
                    if let Lit::Atom(a) = b.view(s.at) && !a.neg() {
                        let per = atom_rows(s.at, &bound);
                        r *= per;
                        // What every positive atom would cost here instead.
                        let others: Vec<String> = (0..b.len())
                            .filter_map(|l| if let Lit::Atom(o) = b.view(l) && !o.neg() && !order.iter().take_while(|t| !std::ptr::eq(*t, s)).any(|t| b.show(t.at) == b.show(l)) { Some(format!("{}={:.2}", b.rel(o), atom_rows(l, &bound))) } else { None })
                            .collect();
                        eprintln!("    {:<40} per binding {per:.2}, rows {r:.1}   [{}]", b.show(s.at), others.join(" "));
                    } else {
                        eprintln!("    {}", b.show(s.at));
                    }
                    bound.extend(b.vars(s.at));
                }
            }
            for (mask, best) in &best_of {
                if mask.count_ones() == 2 {
                    eprintln!("  prefix {:?}: work {:.0} rows {:.1}", b.shown(&best.2), best.0, best.1);
                }
            }
        }
        let subsets = if subsets_reached > 0 { subsets_reached } else { best_of.len() as u64 };
        let Some((work, rows, order, _, rest)) = best_of.remove(&full) else {
            return Err(Error::Plan(format!("cannot order the body of {head}")));
        };
        if !rest.is_empty() {
            let rest: Vec<String> = rest.iter().map(|&i| b.show(i)).collect();
            return Err(Error::Plan(format!("unplaced literals {rest:?} in {head}")));
        }
        (work, rows, order, subsets)
        };
        // The orders priced, charged to the planning span they were priced in (the roofline's candidate work).
        super::super::profile::work(super::super::profile::Unit::Candidate, candidates);
        // Also when the run may use the device: placement prices each join step from these (decision 0095); and when
        // the body reads a kind-set axis, which takes its expected lookups from them (decision 0143).
        let axis = || (0..b.len()).any(|l| matches!(b.view(l), Lit::Atom(a) if !a.neg() && super::super::front::is_transduced(b.rel(a))));
        let explained = (explain && (super::super::profile::on() || placement::device_on() || rerail_prof::code_rule_dsl::logic::profile::bound::<ExplainAlways>().0 || axis())).then(|| {
            let _explain = super::super::profile::span(|| "explain record".into());
            // The chosen order step by step, priced as the search priced it.
            let mut bound = VarSet::new();
            let mut r = 1.0;
            let mut steps = Vec::new();
            let mut placed: BTreeSet<usize> = BTreeSet::new();
            // Each step's rows alone (`plan_rule_step_rows`): as below, with nothing made for EXPLAIN to show.
            if rerail_prof::code_rule_dsl::logic::profile::bound::<StepRows>().0 {
                for s in &order {
                    match b.view(s.at) {
                        Lit::Atom(a) if !a.neg() => {
                            if let Some((_, out, _)) = step(s.at, r, &bound) {
                                r = out;
                            }
                        }
                        Lit::Nearest { .. } => {
                            if let Some((_, out, _)) = step(s.at, r, &bound) {
                                r = out;
                            }
                        }
                        Lit::Agg { .. } => {}
                        // A filter passes its share, as the search priced it (decision 0297).
                        _ => r *= self.pass_at(b, s.at, &|v| bound.contains(v)),
                    }
                    bound.extend(b.vars(s.at));
                    steps.push(super::super::profile::StepPlan { literal: String::new(), access: String::new(), source: String::new(), rows: r, all: r, passed: Vec::new(), basis: String::new(), vars: Vec::new() });
                }
                return super::super::profile::RulePlan { work, rows, subsets, candidates, steps, shaped: shaped.clone(), ..Default::default() };
            }
            // The rows each step makes when every row is walked, past the bound head too (no witness cut, decision
            // 0229): what the device's breadth-first stages make (decision 0277).
            let mut r_all = 1.0;
            for s in &order {
                let before = r;
                // The joins the search could have taken here instead, each priced as it was: rows a binding. A probe's
                // delta comes first by construction, not by choice: nothing was passed over for it.
                let passed: Vec<(String, f64, String)> = if b.is_join(s.at) && first != Some(s.at) {
                    joins
                        .iter()
                        .filter(|&&j| j != s.at && !placed.contains(&j))
                        .filter_map(|&j| match b.view(j) {
                            Lit::Atom(a) if !a.neg() => Some((b.show_atom(a), atom_rows(j, &bound), basis_of(j, &bound))),
                            _ => None,
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                placed.insert(s.at);
                let cols = |i: usize, bound: &VarSet| -> Vec<String> {
                    let (rel, args) = (b.rel(b.atom(i).expect("an atom")), b.args(i));
                    (0..args.len())
                        .filter(|&c| b.constant(args[c]).is_some() || matches!(args[c], TermRef::Var(v) if bound.contains(v)))
                        .map(|c| self.col(rel, c))
                        .collect()
                };
                let source = |rel: &str| -> String {
                    if rel.starts_with(super::super::strings::RELATION) {
                        "text test".into()
                    } else if self.is_input(pf, rel) {
                        "input".into()
                    } else if self.view_src.contains_key(rel) {
                        "view of an input".into()
                    } else {
                        "derived".into()
                    }
                };
                let basis = match b.view(s.at) {
                    Lit::Atom(a) if !a.neg() => basis_of(s.at, &bound),
                    _ => String::new(),
                };
                let (access, src) = match b.view(s.at) {
                    Lit::Atom(a) if !a.neg() => {
                        if let Some((_, out, _)) = step(s.at, r, &bound) {
                            r = out;
                        }
                        let c = cols(s.at, &bound);
                        let access = match s.mode {
                            Some(Mode::Range) => format!("range in document on ({})", c.join(", ")),
                            _ if c.is_empty() => "scan".to_owned(),
                            _ if c.len() == b.args(s.at).len() => format!("membership on ({})", c.join(", ")),
                            _ => format!("lookup on ({})", c.join(", ")),
                        };
                        (access, source(b.rel(a)))
                    }
                    Lit::Atom(a) => {
                        r *= b.filter_pass(s.at);
                        (format!("anti-join on ({})", cols(s.at, &bound).join(", ")), source(b.rel(a)))
                    }
                    Lit::Nearest { .. } => {
                        if let Some((_, out, _)) = step(s.at, r, &bound) {
                            r = out;
                        }
                        (s.mode.map_or("nearest", Mode::name).to_owned() + " the tree", "tree".to_owned())
                    }
                    // A filter passes its share, as the search priced it (decision 0297): a bound of an id's range
                    // nearly every row, an equality that binds every one. The record halved them (Q44).
                    Lit::Cmp { op, .. } => {
                        r *= self.pass_at(b, s.at, &|v| bound.contains(v));
                        (if op == CmpOp::Eq { "assign or test" } else { "filter" }.to_owned(), String::new())
                    }
                    Lit::Agg { .. } => ("aggregate".to_owned(), String::new()),
                    _ => {
                        r *= b.filter_pass(s.at);
                        ("filter".to_owned(), String::new())
                    }
                };
                let walked = match b.view(s.at) {
                    Lit::Atom(a) if !a.neg() => step_all(s.at, r_all, &bound).map(|x| x.1),
                    Lit::Nearest { .. } => step_all(s.at, r_all, &bound).map(|x| x.1),
                    _ => None,
                };
                r_all = walked.unwrap_or(if before > 0.0 { r_all * r / before } else { r_all });
                bound.extend(b.vars(s.at));
                let vars = b.vars(s.at).iter().map(|v| format!("${}", b.var(v))).collect();
                steps.push(super::super::profile::StepPlan { literal: b.show(s.at), access, source: src, rows: r, all: r_all.max(r), passed, basis, vars });
            }
            let mut head_vars = VarSet::new();
            for t in b.head().args() {
                body::term_vars(t, &mut head_vars);
            }
            let head_vars = head_vars.iter().map(|v| format!("${}", b.var(v))).collect();
            super::super::profile::RulePlan { work, rows, subsets, candidates, steps, shaped: shaped.clone(), head: b.show_head(), head_vars }
        });
        Ok(((order, work, rows), explained))
    }

    /// A view over one input atom takes its statistics from the input's: a constant filters by its exact postings
    /// fraction, and each column keeps the input column's NDV (at most the view's rows) and fanout (scaled by the
    /// filter, assuming independence).
    /// `b` the view's rule, of one atom.
    pub fn view_stats(&mut self, rel: &str, b: &Body<'_>) {
        let a = b.plain_atom(0).expect("a view's atom");
        let arel = b.rel(a);
        let args = b.args(0);
        let base = self.stats.card[arel];
        let mut rows = base;
        for (c, t) in args.iter().enumerate() {
            if let Some(k) = b.constant(*t) {
                rows *= self.stats.const_freq(arel, &self.col(arel, c), &k).unwrap_or(0) as f64 / base.max(1.0);
            }
        }
        let card = rows.round_ties_even().max(1.0);
        self.stats.card.insert(rel, card);
        let src = first_columns(args);
        // Exact constant counts survive a projection that retains a measured key and filters no rows.
        // Marginal counts cannot be copied through a filter, or through a projection that deduplicates rows.
        let variables: Vec<VarSlot> = args.iter().filter_map(|t| t.var()).collect();
        let no_filter = args.iter().all(|t| matches!(t, TermRef::Var(_) | TermRef::Wild)) && VarSet::of(variables.iter().copied()).len() == variables.len();
        let preserves_key = b.head().args().any(|t| match t {
            TermRef::Var(v) => src.get(&v).is_some_and(|bc| self.ndv.at(arel, *bc) == Some(&base)),
            _ => false,
        });
        for (c, t) in b.head().args().enumerate() {
            let TermRef::Var(v) = t else { continue };
            let Some(&bc) = src.get(&v) else { continue };
            let n = self.ndv[&(arel.to_owned(), bc)].min(card).max(1.0);
            self.ndv.insert((rel.to_owned(), c), n);
            let fan = (self.stats.fan[&(arel.to_owned(), bc)] * rows / base.max(1.0)).max(1.0);
            self.stats.fan.insert((rel.to_owned(), c), fan);
            if no_filter && preserves_key {
                let from = self.col(arel, bc);
                let to = self.col(rel, c);
                if let Some(f) = self.stats.memo.get(arel, &from).cloned() {
                    self.stats.memo.extend(rel, &to, f.iter());
                }
            }
        }
    }
}

/// Each variable's first column in an atom's arguments.
pub fn first_columns(args: &[TermRef<'_>]) -> HashMap<VarSlot, usize> {
    let mut src = HashMap::new();
    for (c, t) in args.iter().enumerate().rev() {
        if let TermRef::Var(v) = t {
            src.insert(*v, c);
        }
    }
    src
}

/// A digest of what a program's analysis reads: the version's digest (its declarations, inputs, facts and `.about`
/// fields, and its rules as a sum), and the rules in order.
fn program_digest(v: &Version) -> u128 {
    super::super::derived::digest(|d| {
        d.u64(v.digest());
        d.u64(v.rules().count() as u64);
        v.rules().for_each(|r| d.u64(r.hash()));
    })
}

/// `ProgramAnalysis::analyze`'s result for `prog`, kept for the programs analysed last: a session's runs plan the
/// same programs again (its file-local part every run, a maintained part while the same strata change), and the
/// analysis is a function of what the digest reads (each relation's columns and lattice keys, the inputs, the
/// relations with facts, the natives, and the rules in order).
fn program_analysis(prog: &Version) -> std::sync::Arc<super::super::analysis::ProgramAnalysis> {
    type Kept = Vec<(u128, std::sync::Arc<super::super::analysis::ProgramAnalysis>)>;
    /// The programs analysed last, newest at the end: a few, as each holds a result per rule.
    const KEEP: usize = 4;
    #[derive(Default)]
    struct KeptAnalyses(std::sync::Mutex<Kept>);
    let key = program_digest(prog);
    let held_ = crate::code_rule_dsl::logic::profile::shared::<KeptAnalyses>();
    let mut kept = held_.0.lock().unwrap();
    if let Some(at) = kept.iter().position(|(k, _)| *k == key) {
        let hit = kept.remove(at);
        let analysis = std::sync::Arc::clone(&hit.1);
        kept.push(hit);
        super::super::profile::decision("program analysis", || "kept: the same program analysed earlier".into());
        return analysis;
    }
    drop(kept);
    super::super::profile::decision("program analysis", || "analysed".into());
    let analysis = std::sync::Arc::new(super::super::analysis::ProgramAnalysis::analyze(prog));
    let held_ = crate::code_rule_dsl::logic::profile::shared::<KeptAnalyses>();
    let mut kept = held_.0.lock().unwrap();
    if kept.len() >= KEEP {
        kept.remove(0);
    }
    kept.push((key, std::sync::Arc::clone(&analysis)));
    analysis
}

/// An input's cardinality, distinct counts and fanouts, from its measured columns: `width` its declared columns
/// (`None`, not declared).
pub fn input_stats(stats: &mut Stats, ndv: &mut table::ColMap<f64>, width: Option<usize>, rel: &str) -> Result<()> {
    let width = width.ok_or_else(|| Error::Statistics(format!("the input {rel} is not declared")))?;
    for col in 0..width {
        let name = sql_col(rel, col);
        let Some(&[rows, n, sq, _]) = stats.col.get(rel, &name) else {
            return Err(Error::Statistics(format!("no statistics for {rel}.{name}")));
        };
        stats.card.insert(rel, rows as f64);
        ndv.insert((rel.to_owned(), col), if n == 0 { 1.0 } else { n as f64 });
        stats.fan.insert((rel.to_owned(), col), if rows != 0 { sq as f64 / rows as f64 } else { 1.0 });
    }
    Ok(())
}

/// Reads the statistics and the input relations' cardinalities, distinct counts, fanouts and indexes, for the
/// program whose whole version `p` is (its rules by handle, its fields).
pub fn make_plan(p: &body::Placed, db: &Connection, mut inputs: Inputs) -> Result<Model> {
    let analysis = std::sync::OnceLock::new();
    let f = p.fields()?;
    // Each relation's layout, declared or inferred (decision 0361 step 3), for EXPLAIN: a report, so a program the
    // analysis refuses (its strata) plans as it would unprofiled.
    if super::super::profile::on()
        && let Ok(layouts) = super::super::program_image::manager::analysis::<super::super::program_image::layouts::Layouts>(&p.v)
    {
        for line in layouts.show(&p.v).lines() {
            super::super::profile::decision("relation layouts (decision 0361)", || line.to_owned());
        }
    }
    let rules = || (0..p.len()).map(|k| p.body(k));
    // A relation of the program's facts is its table too (`run`: `c0`, `c1`, …), though an input of that name has
    // named columns (the converter's `option_item`, core.rerail's `option_item(name, i, v)`).
    let derived: rerail_section::TextSet = rules()
        .map(|b| b.rel(b.head()).to_owned())
        .chain(f.fact_rels().into_iter().map(|r| f.text(r.name())).filter(|rel| !f.is_input(rel)).map(str::to_owned))
        .collect();
    let mut stats = Stats::new(db, p, &mut inputs)?;
    // Without the relations whose facts the run's rows broke (decision 0361 step 6).
    stats.shapes = shapes::Shapes::for_run(shapes::Shapes::of_version(&p.v));
    stats.prepared = prepared::Prepared::of_version(&p.v);
    let mut ndv = ColMap::default();
    let mut batch_indexes: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    for (rel, (_, rows)) in &inputs.batch {
        let rows = rows.max(1.0);
        stats.card.insert(rel.clone(), rows);
        // A base relation bound as a batch source is its vtab, which answers T's indexes' probes; any other
        // batch source is scanned.
        batch_indexes.push((rel.clone(), vtab_indexes(rel)));
        let names = super::super::sql::select::input_columns(rel);
        for col in 0..f.arity(rel).unwrap_or(0) {
            // A base relation's distinct values by column: from its layout where a fact answers the column
            // (decision 0361 step 4: `child`'s `c` a key, its `p` a few fan-out, its `i` dense within `p`).
            // Otherwise, by the column's name (the columns no fact answers: a chunk's documents, kinds, fields
            // and depths are far fewer than its rows); other columns are taken as keys.
            let distinct = stats.shapes.ndv(rel, col, rows, stats.counts()).unwrap_or_else(|| match names.and_then(|names| names.get(col)).copied() {
                Some("d") => rows.min(300.0),
                Some("kind") => rows.min(200.0),
                Some("idx") => rows.min(20.0),
                Some("f") => rows.min(50.0),
                Some("depth") => rows.min(30.0),
                Some("p" | "par") => (rows / 3.0).max(1.0),
                Some("s") => (rows / 5.0).max(1.0),
                _ => rows,
            });
            ndv.insert((rel.clone(), col), distinct);
            stats.fan.insert((rel.clone(), col), (rows / distinct).max(1.0));
        }
    }
    stats.indexes = stats.indexes.with(batch_indexes);
    // An input no rule reads needs no statistics: a `.rerail` program declares every `core.rerail` relation (its prelude).
    let read: BTreeSet<String> = rules().flat_map(|b| (0..b.len()).filter_map(|i| b.atom(i)).map(|a| b.rel(a).to_owned()).collect::<Vec<_>>()).collect();
    // A column its source counts by value without reading its rows (`docof`'s documents): a probe by it is priced by
    // the rows it joins (`atom_rows`' join sketch), not the column's average. `rr_ann_doc`'s few documents, an
    // annotation's each (40 nodes), were priced at the chunk's 2,192 a document, and the candidates of `pt_ownq`
    // started from `kind`.
    for rel in f.inputs().filter(|rel| read.contains(*rel)) {
        let Some(source) = crate::code_rule_dsl::facts::vtab::bound_source(db, rel) else { continue };
        for col in 0..f.arity(rel).unwrap_or(0) {
            if let Some(counts) = source.column_counts(col) {
                stats.counts.insert((rel.to_owned(), col), Arc::new(super::super::join_size::JoinCounts::of_counts(counts)));
            }
        }
    }
    for rel in f.inputs().filter(|rel| !inputs.batch.contains_key(*rel) && read.contains(*rel)) {
        // A relation whose statistics are made when first planned with (`Model::resolve`).
        if stats.lazy.0.contains_key(rel) {
            continue;
        }
        input_stats(&mut stats, &mut ndv, f.arity(rel), rel)?;
    }
    // A relation of the program's facts alone is known before it is made (decision 0299): its rows, each column's
    // distinct values, fanout and counts. Unsized, it was priced at the default 1,000 rows until its stratum ran:
    // `region`'s four `comp_kind` facts, each joined with every node of a kind, were priced at 10 M rows for 0.17 M.
    let heads: HashSet<String> = rules().map(|b| b.rel(b.head()).to_owned()).collect();
    for fr in f.fact_rels() {
        let rel = f.text(fr.name());
        if f.is_input(rel) || heads.contains(rel) || stats.card.contains_key(rel) || fr.rows().len() == 0 {
            continue;
        }
        let rows: Vec<Vec<Constant>> = fr
            .rows()
            .map(|r| r.map(|c| match c {
                super::super::program_image::Cell::Int(i) => Constant::Int(i),
                super::super::program_image::Cell::Str(a) => Constant::Str(f.text(a).to_owned()),
                // A kind, field or name (decision 0270): its atom, as `constant` reads a branded term.
                super::super::program_image::Cell::Branded(a) => Constant::Int(a.value()),
            }).collect())
            .collect();
        let n = rows.len() as f64;
        stats.card.insert(rel, n);
        for col in 0..rows[0].len() {
            let mut counts: HashMap<Constant, i64> = HashMap::new();
            for r in &rows {
                if let Some(v) = r.get(col) {
                    *counts.entry(v.clone()).or_default() += 1;
                }
            }
            let sq: i64 = counts.values().map(|c| c * c).sum();
            ndv.insert((rel.to_owned(), col), counts.len() as f64);
            stats.fan.insert((rel.to_owned(), col), sq as f64 / n);
            stats.dfreq.insert((rel.to_owned(), col), std::sync::Arc::new(counts.into_iter().collect()));
        }
    }
    let shapes = ShapeSource::of(p);
    // Input indexes as column lists, each ending in the rowid column if the table has one (SQLite appends it). The
    // vtabs answer the same probes as T's tables' indexes (`facts::vtab::syntax`), so they are listed as T's.
    if inputs.atoms.is_some() {
        stats.indexes = stats.indexes.with(f.inputs().filter(|rel| !inputs.batch.contains_key(*rel)).map(|rel| (rel.to_owned(), vtab_indexes(rel))));
        return Ok(Model { shapes, analysis, stats, ndv, docof: Default::default(), view_src: Default::default(), inputs: inputs.into(), docs_by_shift: by_shift(db), derived });
    }
    let mut input_indexes: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    for rel in f.inputs() {
        let mut st = db.prepare(&format!("PRAGMA f.table_info({rel})"))?;
        let rowid: Vec<String> = st
            .query_map([], |r| Ok((r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(5)?)))?
            .filter_map(|r| r.ok())
            .filter(|(_, ty, pk)| *pk == 1 && ty.to_uppercase() == "INTEGER")
            .map(|(n, _, _)| n)
            .collect();
        let mut indexes = if rowid.is_empty() { Vec::new() } else { vec![rowid.clone()] };
        let names: Vec<String> =
            db.prepare(&format!("PRAGMA f.index_list({rel})"))?.query_map([], |r| r.get(1))?.collect::<rusqlite::Result<_>>()?;
        for name in names {
            let mut cols: Vec<String> =
                db.prepare(&format!("PRAGMA f.index_info({name})"))?.query_map([], |r| r.get(2))?.collect::<rusqlite::Result<_>>()?;
            cols.extend(rowid.iter().cloned());
            indexes.push(cols);
        }
        input_indexes.push((rel.to_owned(), indexes));
    }
    stats.indexes = stats.indexes.with(input_indexes);
    Ok(Model { shapes, analysis, stats, ndv, docof: Default::default(), view_src: Default::default(), inputs: inputs.into(), docs_by_shift: by_shift(db), derived })
}

/// T's facts file's indexes, which the base-relation vtabs' lookups mirror.
pub fn vtab_indexes(rel: &str) -> Vec<Vec<String>> {
    // A line's, a match's or a token's read is indexed as its node counterpart is (decision 0724 step 3).
    let lists: &[&[&str]] = match crate::code_rule_dsl::facts::core::counterpart(rel) {
        "node" => &[&["n"], &["kind", "n"]],
        "child" => &[&["c"], &["p", "idx"]],
        "field" => &[&["p", "f"], &["c"]],
        "text" | "name" | "str" | "strprefix" | "node_text" | "comment" | "structural_before" | "structural_after" => &[&["n"], &["s", "n"]],
        // W's values (`facts::vtab::syntax::Extra`).
        "value" | "static_value" | "rr_value_lit" => &[&["n"], &["v", "n"]],
        "value_type_of" | "static_value_type_of" => &[&["n"], &["t", "n"]],
        "value_type" => &[&["v"], &["t", "v"]],
        "fstring_piece" => &[&["n"], &["v", "n"]],
        "fstring_template" => &[&["n"], &["v", "n"]],
        "cpython_syntax_error" => &[&["d"]],
        "string_annotation" => &[&["s"]],
        "parsed" => &[&["s"], &["root"]],
        "literal_json" => &[&["n"], &["v", "n"]],
        "cpython_unparse" | "cpython_ast_dump" => &[&["n"], &["s", "n"]],
        "dump_sha256" => &[&["n"], &["h", "n"]],
        "body_sha256" | "signature_sha256" => &[&["f"], &["h", "f"]],
        "tree_digest" | "def_digest" => &[&["n"], &["s", "n"]],
        "rx_span" => &[&["c"], &["m"]],
        "ast_match" => &[&["n"], &["c"]],
        "intval" | "op" | "op_t" | "tape" | "line" | "end_line" | "col" | "docof" | "visit_index" | "ast_depth" | "spread" | "rr_long_text_node" => &[&["n"]],
        "node_order" => &[&["n"], &["k"]],
        "first_token" | "last_token" => &[&["n"]],
        "token_before" | "token_after" => &[&["x"]],
        "end_point" => &[&["n"], &["p"]],
        "next_sibling" => &[&["a"], &["b"]],
        // A run of counted lines is read by its first and last index (`@window_key`).
        "clone_line" => &[&["d", "i"]],
        "def_unit" => &[&["n"], &["u"]],
        "str_part" | "str_part_start" | "str_part_word" => &[&["lit"]],
        "core_node" => &[&["n"], &["t"], &["d"]],
        // Containment, made per node looked up either way (`facts::vtab::syntax::within`, decision 0050).
        "within" => &[&["n"], &["a"]],
        "span_within" => &[&["inner"], &["outer"]],
        "doc" | "pkg" | "unpackaged" | "tape_error" | "syntax_error" | "source" | "line_count" => &[&["d"]],
        "src_line" => &[&["d", "l"], &["sp"]],
        "op_at" | "prev_token" => &[&["n"], &["s", "n"]],
        "token" | "rr_token_anon" => &[&["p", "i"], &["start"]],
        "rr_token_named" => &[&["p", "i"], &["c"], &["start"]],
        "path_part" | "file_name" => &[&["d"], &["s", "d"]],
        // The transducer's `nearest` rows (`facts::vtab::syntax::with_nearest`), looked up either way.
        // A `nearest` with the child, by its node (one row a node).
        rel if crate::code_rule_dsl::logic::front::near_child(rel).is_some() => &[&["n"]],
        rel if crate::code_rule_dsl::logic::front::is_transduced(rel) => &[&["n"], &["a"]],
        // A text test's symbols (decision 0037, `preparation::text::TextRelations`).
        rel if rel.starts_with(super::super::strings::RELATION) => &[&["s"]],
        // A `match_all` regex's matches, by span and by match (`facts::vtab::syntax::Extra`).
        rel if rel.starts_with(super::super::strings::MATCHES) => &[&["sp"], &["m"]],
        // A `match_group` regex's groups, by span, by match and by group span.
        rel if rel.starts_with(super::super::strings::GROUPS) => &[&["sp"], &["m"], &["gsp"]],
        _ => &[],
    };
    lists.iter().map(|l| l.iter().map(|c| (*c).to_owned()).collect()).collect()
}

// ---- SQL backend -------------------------------------------------------------------------------------------------
//
// A rule body is built as a typed query (`sql::select`), checked against the program's relations and the
// columns in scope, then rendered (list step 20).

pub fn col(alias: &str, column: &str) -> Expr {
    Expr::Qualified { alias: alias.to_owned(), column: column.to_owned() }
}
pub fn bin(operator: Op, left: Expr, right: Expr) -> Expr {
    Expr::Binary { operator, left: Box::new(left), right: Box::new(right) }
}
pub fn eq(left: Expr, right: Expr) -> Expr {
    bin(Op::Equal, left, right)
}
pub fn call(name: &'static str, arguments: Vec<Expr>) -> Expr {
    Expr::Call { name, arguments }
}
pub fn length(e: &Expr) -> Expr {
    call("length", vec![e.clone()])
}
pub fn substr(arguments: Vec<Expr>) -> Expr {
    call("substr", arguments)
}
/// A symbol's text: `sym_text` of it in atoms mode.
pub fn text_of(atoms: Option<[i64; 3]>, e: &Expr) -> Expr {
    if atoms.is_some() { call("sym_text", vec![e.clone()]) } else { e.clone() }
}
/// A text's symbol: `sym_atom` of it in atoms mode.
pub fn symbol_of(atoms: Option<[i64; 3]>, e: Expr) -> Expr {
    if atoms.is_some() { call("sym_atom", vec![e]) } else { e }
}

/// A kind set's members as SQL values: kind atoms, or kind names.
pub fn kinds(members: &[String]) -> Vec<Expr> {
    members.iter().map(|k| k.parse::<i64>().map_or_else(|_| string(k), integer)).collect()
}

impl Inputs {
    /// A symbol expression as text: `sym_text` of it in atoms mode.
    pub fn text_of(&self, e: &Expr) -> Expr {
        if self.atoms.is_some() { call("sym_text", vec![e.clone()]) } else { e.clone() }
    }
    /// `sym_atom` of a text expression in atoms mode.
    pub fn symbol_of(&self, e: Expr) -> Expr {
        if self.atoms.is_some() { call("sym_atom", vec![e]) } else { e }
    }
}

impl Model {
    /// Where a rule reads `rel`: its batch source, the facts' input, or the derived table (or its delta).
    pub fn relation(&self, pf: Fields<'_>, rel: &str, delta: bool) -> Relation {
        if let Some((source, _)) = self.inputs.batch.get(rel) {
            Relation::Batch { rel: rel.to_owned(), source: source.clone() }
        } else if pf.is_input(rel) {
            Relation::Input { schema: self.inputs.facts.clone(), rel: rel.to_owned() }
        } else {
            Relation::Derived { rel: rel.to_owned(), delta }
        }
    }

    /// Whether a statement of `prog` may read `relation`: its inputs, batch inputs and derived relations, and
    /// the tree relations the `nearest` walks read, and views the run planned from.
    pub fn declared(&self, pf: Fields<'_>, relation: &Relation) -> bool {
        match relation {
            Relation::Input { rel, .. } => pf.is_input(rel) || matches!(rel.as_str(), "tape" | "node" | "child" | "node_order"),
            Relation::Batch { rel, .. } => self.inputs.batch.contains_key(rel),
            Relation::Derived { rel, .. } | Relation::Bound { rel, .. } => {
                // Or a view the run made and planned from (`rdl_kinds`: its statistics are the model's).
                pf.declared(rel) || pf.derives(rel) || self.stats.card.contains_key(rel)
            }
            _ => true,
        }
    }
}

/// A rule's chosen plan, as T's `plan.json` lists it.
#[derive(Clone, Debug, PartialEq)]
pub struct Chosen {
    /// The rule's index in the program, and its body positions in plan order with their modes.
    pub rule: usize,
    pub steps: Vec<(usize, Option<Mode>)>,
    pub head: String,
    pub anchor: String,
    pub walks: Vec<(String, &'static str)>,
    pub work: i64,
}
/// Rule `rule` (of version `v`) as a view of an input's columns (Q37), the input bound or not: its body one positive
/// atom of an input (`input`), no constants and each variable once, its head distinct variables of it, and its rows
/// the input's, one each: the head keeps the input's key (`node`'s node, `doc`'s and `tape`'s first column) or every
/// column. The input, and the atom's column of each head column. A run holds such a relation in place
/// (`Run::input_view`); a session neither keeps nor counts it run (`retain::cut`).
pub fn input_view_shape(v: &super::super::program_image::Version, rule: super::super::program_image::RuleRef<'_>, input: impl Fn(&str) -> bool) -> Option<(String, Vector<usize>)> {
    if crate::code_rule_dsl::logic::profile::var_os("RERAIL_COPY_VIEWS").is_some() {
        return None;
    }
    let mut body = rule.body();
    let (Some(only), None) = (body.next(), body.next()) else { return None };
    let Lit::Atom(a) = only.view() else { return None };
    let base = v.rel_name(a.rel());
    if a.neg() || !input(base) {
        return None;
    }
    let args: Vec<TermRef<'_>> = a.args().collect();
    let mut vars = HashSet::new();
    if !args.iter().all(|t| match t {
        TermRef::Var(x) => vars.insert(*x),
        TermRef::Wild => true,
        _ => false,
    }) {
        return None;
    }
    let at: Vector<usize> = rule.head().args().map(|t| t.var().and_then(|x| args.iter().position(|y| y.var() == Some(x)))).collect::<Option<_>>()?;
    if at.iter().collect::<HashSet<_>>().len() != at.len() {
        return None;
    }
    let key = match base {
        "node" if args.len() == 5 => Some(1),
        "doc" | "tape" => Some(0),
        _ => None,
    };
    (key.is_some_and(|k| at.contains(&k)) || at.len() == args.len()).then(|| (base.to_owned(), at))
}

/// Rule `rule` as a plain column projection of a single positive atom (no constants, distinct body variables, distinct
/// head variables): `(base_rel, projected_col_positions, body_arity)`. Used to chain zero-copy views on top of already
/// held in-place views (e.g. `rr_h_cover($n) :- docof($n, _)` over `docof` -> `node`).
pub fn plain_view_shape(v: &super::super::program_image::Version, rule: super::super::program_image::RuleRef<'_>) -> Option<(String, Vector<usize>, usize)> {
    if crate::code_rule_dsl::logic::profile::var_os("RERAIL_COPY_VIEWS").is_some() {
        return None;
    }
    let mut body = rule.body();
    let (Some(only), None) = (body.next(), body.next()) else { return None };
    let Lit::Atom(a) = only.view() else { return None };
    if a.neg() {
        return None;
    }
    let base = v.rel_name(a.rel());
    let args: Vec<TermRef<'_>> = a.args().collect();
    let mut vars = HashSet::new();
    if !args.iter().all(|t| match t {
        TermRef::Var(x) => vars.insert(*x),
        TermRef::Wild => true,
        _ => false,
    }) {
        return None;
    }
    let at: Vector<usize> = rule.head().args().map(|t| t.var().and_then(|x| args.iter().position(|y| y.var() == Some(x)))).collect::<Option<_>>()?;
    if at.iter().collect::<HashSet<_>>().len() != at.len() {
        return None;
    }
    Some((base.to_owned(), at, args.len()))
}


/// Decision 0354: the samples of `order`'s steps after its first, from its plan record `x` and the counts it ran with
/// (`None` where the record is not of this order). A step's bound key is its relation's most distinct values among
/// the columns bound when it reads. Without `counts`, each step's features for a prediction (the model's choice):
/// every step after the first, its rows in and out the statistics'.
/// Decision 0354: a stratum's plans made ahead of its loop (`Model::plan_ahead`), by line (`line_id`).
pub type Ahead = HashMap<(usize, Option<usize>), (Plan, Option<super::super::profile::RulePlan>)>;

/// A line of a stratum's loop: its body (where it lives for the loop) and its delta.
pub fn line_id(b: &Body<'_>, first: Option<usize>) -> (usize, Option<usize>) {
    (std::ptr::from_ref(b) as usize, first)
}

pub fn step_samples(model: &Model, b: &Body<'_>, order: &[Step], x: &super::super::profile::RulePlan, counts: Option<&[(u64, u64)]>, seed: bool, origin: &str) -> Option<Vec<super::super::costs::join_steps::StepSample>> {
    use super::super::costs::join_steps::{StepSample, category};
    if x.steps.len() != order.len() || counts.is_some_and(|c| c.len() != order.len()) {
        return None;
    }
    let planned: Vec<(u64, u64)>;
    let (counts, predicting) = match counts {
        Some(c) => (c, false),
        None => {
            planned = (0..order.len()).map(|i| ((if i == 0 { 1.0 } else { x.steps[i - 1].rows }).max(0.0) as u64, x.steps[i].rows.max(0.0) as u64)).collect();
            (&planned[..], true)
        }
    };
    let rule = b.observed_key();
    let mut bound = VarSet::new();
    let mut out = Vec::new();
    for (i, (s, &(n_in, n_out))) in x.steps.iter().zip(counts).enumerate() {
        let at = order[i].at;
        // A record kept from a run may be of another order than the counts'; one made for a prediction is this
        // order's (and the literal's text is not made again).
        if !predicting && s.literal != b.show(at) {
            return None;
        }
        let before = if i == 0 { 1.0 } else { x.steps[i - 1].rows };
        if i > 0 && (predicting || n_in > 0) && before > 0.0 {
            let rel = b.atom(at).map(|a| b.rel(a));
            let args = if rel.is_some() { b.args(at) } else { &[] };
            let bound_cols: Vector<usize> = (0..args.len()).filter(|&c| b.constant(args[c]).is_some() || matches!(args[c], TermRef::Var(v) if bound.contains(v))).collect();
            let key_ndv = rel.map_or(0.0, |r| bound_cols.iter().filter_map(|&c| model.ndv.at(r, c).copied()).fold(0.0, f64::max));
            // The relation's name, and its bound columns' count, from the body: a record the search makes for a
            // prediction has neither the literal's text nor the columns' names.
            let relation = rel.map_or_else(String::new, str::to_owned);
            out.push(StepSample {
                basis: category(&s.basis, 4),
                access: category(&s.access, 1),
                source: category(&s.source, 4),
                bound: bound_cols.len() as u32,
                step: i as u32,
                steps: order.len() as u32,
                est_in: before,
                est_fan: s.rows / before,
                card: rel.map_or(0.0, |r| model.card(r)),
                solving: rel.is_some_and(|r| model.stats.solving.contains(r)),
                seed,
                literal: format!("{rule:x}:{at}"),
                key_ndv,
                relation,
                bound_mask: bound_cols.iter().filter(|&&c| c < 64).fold(0, |m, &c| m | 1 << c),
                cols: args.len() as u32,
                actual_in: if predicting { before } else { n_in as f64 },
                actual_out: n_out as f64,
                origin: origin.to_owned(),
            });
        }
        if !b.plain_atom(at).is_some_and(|a| a.neg()) {
            bound.extend(b.vars(at));
        }
    }
    Some(out)
}

/// A recursive relation's statistics measured before this run, when the caller gave them under its name
/// (`Stats::measured`: the cross-file rounds give each hop relation's rows of the round before): its rows, and its
/// columns' distinct counts and fanouts, which otherwise start at 1 until the first replan.
pub fn prior_stats(model: &mut Model, f: Fields<'_>, r: &str) -> Option<f64> {
    let width = f.arity(r)?;
    model.resolve(f, [r]).ok()?;
    let cols = (0..width).map(|c| model.stats.col.get(r, &sql_col(r, c)).copied()).collect::<Option<Vector<[i64; 4]>>>()?;
    let rows = cols.first().map_or(0, |m| m[0]);
    for (c, [n, ndv, sq, _]) in cols.into_iter().enumerate() {
        let (ndv, fan) = (ndv.max(1) as f64, if n != 0 { sq as f64 / n as f64 } else { 1.0 });
        model.ndv.insert((r.to_owned(), c), ndv);
        model.stats.fan.insert((r.to_owned(), c), fan);
    }
    Some((rows as f64).max(1.0))
}

pub fn live_stats(model: &mut Model, r: &str, live: LiveRel) -> Vector<usize> {
    let mut changed = rerail_blocks::vector::Vector::new();
    let card = (live.n as f64).max(1.0);
    if model.stats.card.insert(r, card) != Some(card) { changed.push(0); }
    let mut freq = live.freq;
    // Its keys change with its rows, as its distinct values do: a change of them alone replans nothing.
    for (c, keys) in live.keys.into_iter().enumerate().filter(|_| super::super::bloom::kept_keys_read()) {
        model.stats.keys.insert((r.to_owned(), c), keys);
    }
    for (c, counts) in live.counts.into_iter().enumerate().filter(|_| super::super::bloom::kept_keys_read()) {
        model.stats.counts.insert((r.to_owned(), c), counts);
    }
    for (c, (&ndv, &sq)) in live.ndv.iter().zip(&live.sq).enumerate() {
        let key = (r.to_owned(), c);
        let ndv = ndv.max(1) as f64;
        let fan = if live.n != 0 { sq as f64 / live.n as f64 } else { 1.0 };
        let new_freq = freq.iter().position(|(fc, _)| *fc == c).map(|i| freq.swap_remove(i).1);
        let moved = model.ndv.get(&key) != Some(&ndv)
            || model.stats.fan.get(&key) != Some(&fan)
            || model.stats.dfreq.get(&key).map(|f| &**f) != new_freq.as_deref();
        if moved {
            changed.push(c + 1);
            model.ndv.insert(key.clone(), ndv);
            model.stats.fan.insert(key.clone(), fan);
            match new_freq {
                Some(f) => { model.stats.dfreq.insert(key, f); }
                None => { model.stats.dfreq.remove(&key); }
            }
        }
    }
    changed
}

/// Whether two orders of one body are the same: each step's position and mode (what `shown` compared as text,
/// without writing either out).
pub fn same_order(a: &[Step], b: &[Step]) -> bool {
    a == b
}

/// The component a stratum's plans are made as solving (`Stats::solve`, in their keys): itself when a rule reads it,
/// else none. Its seeds planned ahead (`seed_specs`, `Model::wants_strata`) are keyed as the stratum keys them.
pub fn solving_of(vs: &body::Versions, scc: &super::super::front::Comp, rules: &[RuleKey]) -> Option<rerail_section::TextSet> {
    rules.iter().any(|&r| {
        let (v, rule) = vs.rule_at(r);
        rule.body().any(|l| matches!(l.view(), Lit::Atom(a) if !a.neg() && scc.contains(v.rel_name(a.rel()))))
    }).then(|| rerail_section::TextSet::of(scc.iter()))
}

/// A component's columns and the one column of a relation outside it that each takes all its values from.
pub type Sources = BTreeMap<(String, usize), (String, usize)>;

/// Decision 0658: the columns of `scc`'s relations whose values all come from one column of a relation outside it.
/// Each of their rules binds the head's column by a positive atom outside the component (at that column: its values
/// are among that column's), or by the component's own columns that do. `runs_at_import(n)` is made by
/// `run_scope(n, _, "module")` and by `run_scope(n, s, k), runs_at_import(s)`: its values are `run_scope`'s first
/// column's, and a probe of `run_scope`'s second by them hits where that column's keys meet the first's. Priced as
/// every binding hitting, its delta rule was 7.8 M rows a round for a few hundred, and its device tables sized so.
pub fn column_sources(vs: &body::Versions, scc: &super::super::front::Comp, rules: &[RuleKey]) -> Sources {
    type Col = (String, usize);
    // Each column's sources outside the component, and its own columns it takes values from; `None`, a rule that
    // binds it by no positive atom (a computed or constant term).
    let mut from: BTreeMap<Col, Option<(BTreeSet<Col>, BTreeSet<Col>)>> = BTreeMap::new();
    for &r in rules {
        let b = vs.at(r);
        let head = b.rel(b.head());
        if !scc.contains(head) {
            continue;
        }
        for (c, t) in b.head().args().enumerate() {
            let entry = from.entry((head.to_owned(), c)).or_insert_with(|| Some(Default::default()));
            let Some((outside, inside)) = entry else { continue };
            let Some(v) = t.var() else {
                *entry = None;
                continue;
            };
            let (mut out, mut ins) = (None, None);
            for i in 0..b.len() {
                let Some(a) = b.plain_atom(i).filter(|a| !a.neg()) else { continue };
                let Some(c2) = b.args(i).iter().position(|x| x.var() == Some(v)) else { continue };
                let rel = b.rel(a);
                if scc.contains(rel) { ins.get_or_insert((rel.to_owned(), c2)); } else { out.get_or_insert((rel.to_owned(), c2)); }
            }
            match (out, ins) {
                (Some(o), _) => { outside.insert(o); }
                (None, Some(l)) => { inside.insert(l); }
                (None, None) => *entry = None,
            }
        }
    }
    // A column's sources: its own and those of the columns it takes values from, unless any of them is unknown.
    let mut out = Sources::new();
    for col in from.keys() {
        let (mut seen, mut todo, mut srcs) = (BTreeSet::new(), vec![col.clone()], BTreeSet::new());
        let mut known = true;
        while let Some(x) = todo.pop() {
            if !seen.insert(x.clone()) { continue; }
            match from.get(&x) {
                Some(Some((o, i))) => {
                    srcs.extend(o.iter().cloned());
                    todo.extend(i.iter().cloned());
                }
                _ => { known = false; break; }
            }
        }
        if known && srcs.len() == 1 {
            out.insert(col.clone(), srcs.into_iter().next().expect("one source"));
        }
    }
    out
}

/// The positive atoms of `scc` in `b` (its recursive atoms): each one's place in the body and its relation.
pub fn recursive<'v>(b: &Body<'v>, scc: &super::super::front::Comp) -> Vec<(usize, &'v str)> {
    (0..b.len())
        .filter_map(|i| b.plain_atom(i).filter(|a| !a.neg()).map(|a| (i, b.rel(a))))
        .filter(|(_, rel)| scc.contains(rel))
        .collect()
}

/// The most distinct values a column may have for its whole value set to be read from the statistics
/// (`Model::small_values`): the corpus's totals keep every value of such a column, and of others only those tested.
pub const SMALL_NDV: i64 = 64;

pub fn by_shift(db: &Connection) -> bool {
    left_on(db).lock().by_shift
}

/// The DP's guard against a cross product priced from a default size (decision 0137): step `i` shares no variable
/// with what `prev` joined (`bound`), a connected step remains, and `i` or such a step has no size of its own
/// (`no_size`, by join). `jmask`: each join's variables as bits.
pub fn unfounded_cross(i: usize, prev: u64, bound: u128, jmask: &[u128], no_size: u64) -> bool {
    if (prev == 0 && bound == 0) || jmask[i] & bound != 0 {
        return false;
    }
    let mut connected = 0u64;
    for (j, &m) in jmask.iter().enumerate() {
        if j != i && prev >> j & 1 == 0 && m & bound != 0 {
            connected |= 1 << j;
        }
    }
    connected != 0 && (no_size >> i & 1 == 1 || connected & no_size != 0)
}

/// Whether each literal of a body is ready (`ready`), kept by which of its own variables are bound: a table of its
/// variables' patterns, made when the literal is first asked about, or a map for one of more than `Readiness::WIDE`
/// variables.
pub struct Readiness {
    own: Vec<u128>,
    tables: Vec<Option<Vec<u8>>>,
    wide: rustc_hash::FxHashMap<(usize, u128), bool>,
}

impl Readiness {
    const WIDE: u32 = 12;

    /// For literals whose variables are `own` (as bits).
    pub fn new(own: &[u128]) -> Readiness {
        Readiness { own: own.to_vec(), tables: vec![None; own.len()], wide: Default::default() }
    }

    /// Whether literal `f` is ready with `bound` bound: `test` of its own variables bound, run once per pattern.
    pub fn ready(&mut self, f: usize, bound: u128, test: impl FnOnce(u128) -> bool) -> bool {
        let own = self.own[f];
        let pattern = bound & own;
        if own.count_ones() > Self::WIDE {
            return *self.wide.entry((f, pattern)).or_insert_with(|| test(pattern));
        }
        // The pattern's bits packed in the order of the literal's variables.
        let (mut at, mut rest, mut k) = (0usize, own, 0);
        while rest != 0 {
            let low = rest.isolate_lowest_one();
            if pattern & low != 0 {
                at |= 1 << k;
            }
            rest &= rest - 1;
            k += 1;
        }
        let table = self.tables[f].get_or_insert_with(|| vec![0; 1 << own.count_ones()]);
        if table[at] == 0 {
            table[at] = 1 + u8::from(test(pattern));
        }
        table[at] == 2
    }
}

/// Decision 0245: the heavy key a walk or trial from `lead` splits by (`has`: whether a relation's column has heavy
/// values): a variable of the lead at such a column (`None` for the link's route), else the one atom holding both a
/// variable at such a column and a variable of the lead (`inf(f, m)` from `kind(m, return)`): its key's column, and
/// Decision 0258: maintenance rule `b`'s order from its source rule `src`'s kept order `order` (`map`: each literal's
/// literal of the source, `Body::source_map`). Led by the line's delta (`first`) where it has one; else as the source
/// was, each of the rule's literals where its source literal stood (a seed's start is the search's to choose, and the
/// source's was chosen for that body: a change led by itself ran a selective constant probe after it, 5x the work).
/// The source's joins follow in their order, then the rule's other joins, each next the first of them that shares a
/// bound variable while one does (no cross product while a connected join remains, as the search); each filter once
/// it can run, as a search places them. `None` where a filter never can.
pub fn source_order(b: &Body<'_>, src: &Body<'_>, map: &[Option<usize>], order: &[Step], first: Option<usize>) -> Option<Vec<Step>> {
    let mut of = vec![None; src.len()];
    for (i, m) in map.iter().enumerate() {
        if let Some(j) = *m {
            of[j] = Some(i);
        }
    }
    let mut joins: Vector<usize> = rerail_blocks::vector::Vector::with_capacity(b.len());
    for s in order {
        if let Some(i) = of.get(s.at).copied().flatten()
            && b.is_join(i)
            && Some(i) != first
            && !joins.contains(&i)
        {
            joins.push(i);
        }
    }
    joins.extend((0..b.len()).filter(|&i| b.is_join(i) && Some(i) != first).collect::<Vec<_>>().into_iter().filter(|i| !joins.contains(i)).collect::<Vec<_>>());
    let mut out: Vec<Step> = Vec::with_capacity(b.len());
    let mut bound = VarSet::new();
    let mut rest: Vector<usize> = (0..b.len()).filter(|&i| !b.is_join(i)).collect();
    let close = |out: &mut Vec<Step>, bound: &mut VarSet, rest: &mut Vector<usize>| {
        while let Some(p) = rest.iter().position(|&l| b.ready(l, bound)) {
            let l = rest.remove(p);
            out.push(Step { at: l, mode: None });
            bound.extend(b.vars(l));
        }
    };
    close(&mut out, &mut bound, &mut rest);
    let take = |i: usize, out: &mut Vec<Step>, bound: &mut VarSet, rest: &mut Vector<usize>| {
        out.push(Step { at: i, mode: None });
        bound.extend(b.vars(i));
        close(out, bound, rest);
    };
    if let Some(f) = first {
        take(f, &mut out, &mut bound, &mut rest);
    }
    while !joins.is_empty() {
        let next = joins.iter().position(|&i| bound.is_empty() || !b.vars(i).is_disjoint(&bound)).unwrap_or(0);
        let i = joins.remove(next);
        take(i, &mut out, &mut bound, &mut rest);
    }
    rest.is_empty().then_some(out)
}

/// What the runs on a connection left with it, so the next run there asks SQL nothing it knows (decision 0104: no SQL
/// in a run's waves that nothing needs). On the connection (decision 0442, `vtab::ConnData`), dropped as it closes.
#[derive(Clone, Copy, Default)]
pub struct Left {
    /// The last run left tables or views in SQL: the next run asks which, and drops them.
    pub temp: bool,
    /// `temp_store` is set to memory.
    pub configured: bool,
    /// The documents of its runs are node-id intervals by their keys (`docs_by_shift`).
    pub by_shift: bool,
}

/// What the runs on `db` left with it (`Left`).
pub fn left_on(db: &Connection) -> std::sync::Arc<parking_lot::Mutex<Left>> {
    crate::code_rule_dsl::facts::vtab::connection_data(db).get::<parking_lot::Mutex<Left>>()
}


/// t57 §8, E6 and E10: a run of steps that bind nothing (each reads only variables bound before the run) is a run of
/// tests, which may run in any order, and runs best in the order that drops rows soonest for least: comparisons of
/// bound values first, then memberships (a positive atom every variable of which is bound: it passes at most the rows
/// it is given, often few), then negations (an anti-join passes most of its rows), then tests that call a function.
/// The search places each filter as soon as it is ready, so a negation ran on every row a membership after it dropped:
/// `cls_late`'s 192,165 rows went through three anti-joins before `bound_in` kept 15,521 of them, and `rf_builtin`'s
/// 628,398 through `!rf_after_310` before `builtin` kept 44,635. The first step (a seed's or a delta's driver) stays
/// first. Whether the order changed.
/// A `let` (`$x = e`, a computed value or a split, its inputs bound) is of the run too, ranked with the tests that
/// call a function, and a step that reads what a `let` of the run made is a level past that `let`: by level, then
/// rank. The tests ahead of a call run before it, and after an atom inside its row program (`rowcode`, which runs no
/// call): `nameref`'s `rr_ast_7($n), $x = @rr_node_text_any($n), $n < c, !kwpat_key($n), !pat_tail($n)` walked its
/// 1,620 rows through each test a step of its own. A level's own steps keep the ranks' order: `rf_own_fn`'s
/// membership `rr_any_rf_named_fn_0($q)`, which drops its 144 rows, before the calls that check `$q`'s parts.
pub(in crate::code_rule_dsl) fn tests_ordered(b: &Body<'_>, order: &mut [Step]) -> bool {
    let rank = |at: usize| -> Option<u8> {
        match b.view(at) {
            Lit::Cmp { l, r, .. } => Some(if matches!(l, TermRef::Call(..)) || matches!(r, TermRef::Call(..)) { 3 } else { 0 }),
            Lit::Atom(a) => Some(if a.neg() { 2 } else { 1 }),
            _ => None,
        }
    };
    let mut bound = VarSet::new();
    let mut changed = false;
    let mut k = 0;
    while k < order.len() {
        let mut end = k;
        // The run's steps' (level, rank), each slot its `let`s made with its level, and what is bound after it.
        let (mut keys, mut made, mut after): (Vec<(u8, u8)>, Vec<(VarSlot, u8)>, VarSet) = (Vec::new(), Vec::new(), bound.clone());
        let level = |vars: &VarSet, made: &[(VarSlot, u8)]| made.iter().filter(|(s, _)| vars.contains(*s)).map(|&(_, l)| l).max().unwrap_or(0);
        while k > 0 && end < order.len() {
            let at = order[end].at;
            let Some(r) = rank(at) else { break };
            let vars = b.vars(at);
            let key = if vars.is_subset(&after) {
                (level(vars, &made), r)
            } else if matches!(b.view(at), Lit::Cmp { .. }) && b.ready(at, &after) {
                let new = vars.minus(&after);
                let l = level(&vars.minus(&new), &made);
                made.extend(new.iter().map(|s| (s, l + 1)));
                (l, 3)
            } else {
                break;
            };
            after.extend(vars);
            keys.push(key);
            end += 1;
        }
        if end > k + 1 && keys.windows(2).any(|w| w[0] > w[1]) {
            let mut run: Vec<((u8, u8), Step)> = keys.iter().copied().zip(order[k..end].iter().cloned()).collect();
            run.sort_by_key(|(key, _)| *key);
            for (slot, (_, st)) in order[k..end].iter_mut().zip(run) {
                *slot = st;
            }
            changed = true;
        }
        if end > k {
            bound = after;
            k = end;
            continue;
        }
        bound.extend(b.vars(order[k].at));
        k += 1;
    }
    changed
}


#[cfg(test)]
mod tests_ordered_tests {
    use super::super::super::program_image::{Builder, CmpOp, T};
    use super::*;

    /// `tests_ordered` over rule `rule`'s body in its literals' order: the literals as it leaves them.
    fn ordered(rule: impl FnOnce(&mut Builder)) -> Vec<usize> {
        let mut b = Builder::base();
        for (rel, cols) in [("r", &[("n", "number")][..]), ("k", &[("n", "number")]), ("m", &[("n", "number")]), ("h", &[("n", "number"), ("x", "number")])] {
            b.fields().declare(rel, cols);
        }
        rule(&mut b);
        let ver = b.finish().unwrap().0;
        let r = ver.rules().next().unwrap();
        let body = Body::of(&ver, r);
        let mut order: Vec<Step> = (0..body.len()).map(|at| Step { at, mode: None }).collect();
        tests_ordered(&body, &mut order);
        order.iter().map(|s| s.at).collect()
    }

    /// The tests after a call that do not read its value run before it (`nameref`): after the atom, in its row
    /// program, the call on the rows they pass.
    #[test]
    fn a_call_runs_after_the_tests_that_do_not_read_it() {
        let v = |x: &'static str| T::Var(x);
        let order = ordered(|b| {
            b.rule().head("h", &[v("n"), v("x")]).atom("r", &[v("n")]).cmp(v("x"), CmpOp::Eq, T::Call("abs", vec![v("n")])).cmp(v("n"), CmpOp::Lt, T::Int(5)).not("k", &[v("n")]).finish().unwrap();
        });
        assert_eq!(order, [0, 2, 3, 1]);
    }

    /// What reads a call's value stays after it, by rank among itself (`rf_own_fn`): a membership of the value before
    /// a test that calls a function of it.
    #[test]
    fn what_reads_a_calls_value_is_ranked_after_it() {
        let v = |x: &'static str| T::Var(x);
        let order = ordered(|b| {
            b.rule().head("h", &[v("n"), v("x")]).atom("r", &[v("n")]).cmp(v("x"), CmpOp::Eq, T::Call("abs", vec![v("n")])).cmp(T::Call("abs", vec![v("x")]), CmpOp::Lt, T::Int(9)).atom("m", &[v("x")]).finish().unwrap();
        });
        assert_eq!(order, [0, 1, 3, 2]);
    }
}
