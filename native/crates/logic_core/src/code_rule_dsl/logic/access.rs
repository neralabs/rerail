//! The indexes the join executors read, described once (decision 0706): what a step needs (`Access`), what the
//! planner has for it (`Available`), what a run saw each one save (`Use`), and whether one pays for its build (`pays`).
//!
//! An executor declares, for a step, the `Access`es it would read and its price with and without each. The driver
//! gathers a level's, made unique by `Access`, builds those that pay into their relations' blocks before the level
//! runs, and the level's readers find them there. No reader builds one.
//!
//! Here because the executors (setfix) and the planner both read it; the planner's base sits above setfix.

use std::collections::BTreeMap;

/// What a step reads of a relation, beside its rows.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// An order on these columns (`runs::Index`).
    Order(Vec<u16>),
    /// A membership filter on these columns, sorted (`blocks::relation::FILTER`): a key it rejects is in no row.
    Filter(Vec<u16>),
    /// A node-keyed index of one column (`blocks::relation::NODE_BITS`, decision 0694): exact membership by node.
    NodeBits(u16),
    /// A value index of one column: its rows by value, for a seed scan with a constant (E4).
    Value(u16),
    /// A view's nodes whose column holds a constant, as node bits in its source's block (`Source::build_value_bits`):
    /// a test of a bound node against the constant (`kind(n, K)`, `!kind(n, K)`) is one bit, no row of it read. The
    /// prepare of a filter whose point query is a view's row by node. The source's node column, the constant's column,
    /// the constant.
    ValueBits(u16, u16, i64),
    /// A group summary of a bag: its group columns and aggregate (E3).
    Summary { group: Vec<u16>, agg: String },
    /// An interval order on (start, end) columns (E5's `within`).
    Interval(u16, u16),
}

/// An index of a relation, by the relation's name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Access {
    pub rel: String,
    pub kind: Kind,
}

impl Access {
    /// A membership test of `rel` by `cols`: node bits for one column, a filter on several (sorted, so a step's key
    /// order does not make another filter).
    pub fn membership(rel: &str, cols: impl IntoIterator<Item = u16>) -> Self {
        let mut cols: Vec<u16> = cols.into_iter().collect();
        cols.sort_unstable();
        cols.dedup();
        let kind = match cols.as_slice() {
            [c] => Kind::NodeBits(*c),
            _ => Kind::Filter(cols),
        };
        Self { rel: rel.to_owned(), kind }
    }
}

/// Whether an index is there for the planner to price with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    /// In its relation's block.
    Built,
    /// To be built before its readers' level: `cost` (ns), shared by `readers`.
    Scheduled { cost: f64, readers: u32 },
}

/// The indexes a search prices with: those not listed are absent, priced at the step's fallback.
#[derive(Clone, Debug, Default)]
pub struct Available(pub BTreeMap<Access, State>);

impl Available {
    /// The ns a step reading `a` pays for it: nothing where it is built, its share where it is scheduled, and its whole
    /// build over `rows` where it is absent (decision 0706 §3).
    pub fn cost(&self, a: &Access, rows: u64) -> f64 {
        self.share(a).unwrap_or_else(|| build_ns(&a.kind, rows))
    }
    pub fn state(&self, a: &Access) -> Option<State> {
        self.0.get(a).copied()
    }
    /// The build cost a reader of `a` pays: none when built, its share when scheduled, `None` when absent.
    pub fn share(&self, a: &Access) -> Option<f64> {
        match self.state(a)? {
            State::Built => Some(0.0),
            State::Scheduled { cost, readers } => Some(cost / f64::from(readers.max(1))),
        }
    }
}

/// What the steps reading an `Access` did over a run's chunks: membership tests made, and those that found a row. For
/// a view's value index (`Kind::Value`): the walks of its column, and the chunks they were in. For
/// a summary (`Kind::Summary`): its probes, and the rows its relation held at each step's count (`found`), so the
/// probes a row is the ratio, whatever a chunk's size.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Use {
    pub tests: u64,
    pub found: u64,
}

impl Use {
    pub fn add(&mut self, o: Use) {
        self.tests += o.tests;
        self.found += o.found;
    }
}

/// Phase identifier bound around each phase/program run (`profile::bind`) so `Observed` index demand from one phase
/// (e.g. Phase 1 walking `field` by column 1) does not trigger wasted index builds ahead (`FieldRows::new`) in other
/// phases that never query that index.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObservedPhase(pub u64);

#[inline]
pub fn current_phase() -> u64 {
    rerail_prof::code_rule_dsl::logic::profile::bound::<ObservedPhase>().0
}

/// What a run's membership steps did, by phase and the index they would read (decision 0706 §7): summed over each
/// phase's chunks, read by each level's build ahead. The run's own (decision 0442). Here, not in an executor: a
/// view's walk is the run's, whoever reads the view first (its binding's rows, `plan_at::held`, or an executor's step).
#[derive(Default)]
pub struct Observed(pub std::sync::Mutex<BTreeMap<u64, BTreeMap<Access, Use>>>);

impl Observed {
    /// Adds `u` to the current phase's observed use of `a`.
    pub fn record(&self, a: Access, u: Use) {
        let phase = current_phase();
        self.0.lock().unwrap().entry(phase).or_default().entry(a).or_default().add(u);
    }

    /// What the current phase's readers of `a` have done so far.
    pub fn use_of(&self, a: &Access) -> Option<Use> {
        let phase = current_phase();
        self.0.lock().unwrap().get(&phase)?.get(a).copied()
    }

    /// Snapshot of all observed uses summed across all phases (for profile reporting / tests).
    pub fn merged(&self) -> BTreeMap<Access, Use> {
        let guard = self.0.lock().unwrap();
        let mut out: BTreeMap<Access, Use> = BTreeMap::new();
        for map in guard.values() {
            for (a, &u) in map {
                out.entry(a.clone()).or_default().add(u);
            }
        }
        out
    }
}

/// The sources whose walks each phase has counted, by `(phase, index, src_ptr)`: a chunk's view is counted once (`Use::found`).
#[derive(Default)]
struct Walked(std::sync::Mutex<std::collections::HashSet<(u64, Access, usize)>>);

/// Decision 0706 E4: a scan of view `of` walked its source's column `col` (no index of it): a walk, and a chunk the
/// first time this source is walked in this phase.
pub fn observe_walk(of: &str, col: usize, src: &std::sync::Arc<dyn crate::code_rule_dsl::facts::vtab::Source>) {
    let phase = current_phase();
    let a = Access { rel: of.to_owned(), kind: Kind::Value(col as u16) };
    let new = rerail_prof::code_rule_dsl::logic::profile::local::<Walked>().0.lock().unwrap().insert((phase, a.clone(), std::sync::Arc::as_ptr(src) as *const u8 as usize));
    let o = rerail_prof::code_rule_dsl::logic::profile::local::<Observed>();
    o.0.lock().unwrap().entry(phase).or_default().entry(a).or_default().add(Use { tests: 1, found: u64::from(new) });
}

/// An exact membership probe of a computed relation, in ns (t57's `probe2-exists` on `all`, 100 to 230 a test).
pub const PROBE_NS: f64 = 100.0;
/// A view's row read by a bound node for a test (its document found, its local id, its row's value read), in ns (0706
/// E1's node reads: `node_hint`, `granule_of_low_near` and the read, about 150 a row on `all`).
pub const VIEW_READ_NS: f64 = 150.0;
/// A filter's test (a key's hash, one load, one compare), in ns.
pub const FILTER_TEST_NS: f64 = 4.0;
/// A filter's build, in ns a row (the row's key read, hashed, and its word's bits set).
pub const FILTER_BUILD_NS: f64 = 6.0;
/// Node bits' build, in ns a row (the column's values sorted and laid out by document).
pub const NODE_BITS_BUILD_NS: f64 = 40.0;
/// Node bits' test (a document found, its slot's entry, one bit), in ns.
pub const NODE_BITS_TEST_NS: f64 = 12.0;
/// A scalar step's probe of a bag folded as asked (its memo missed: two write locks, its candidates found and read),
/// in ns (decision 0706 E3: the step's 1,474 ns a row in on `all`, its probes nearly all misses).
pub const SUMMARY_FOLD_NS: f64 = 1_000.0;
/// A probe of a summary built whole (a read lock, one hash lookup), in ns.
pub const SUMMARY_HIT_NS: f64 = 60.0;
/// A walk of a view's column for one constant, in ns a row (the `field` view's, on `all`: 8 ms over 183 k rows).
pub const VALUE_WALK_NS: f64 = 44.0;
/// A view's value index built, in ns a row: the column walked once, its rows sorted by value.
pub const VALUE_BUILD_NS: f64 = 60.0;
/// A whole summary's build, in ns a row (the row's group key read, hashed, its group's summary updated).
pub const SUMMARY_BUILD_NS: f64 = 30.0;
/// A derived input's sorted order built (`Csr::runs`), in ns a row: on `all`, 116 ms over 1.32 M rows (decision
/// 0706 E5).
pub const ORDER_BUILD_NS: f64 = 88.0;
/// The share of absent keys a filter lets through (`blocks::relation::FILTER_BITS`, 5 bits a key).
pub const FILTER_PASS: f64 = 0.003;

/// The ns `kind` takes to build over `rows`.
pub fn build_ns(kind: &Kind, rows: u64) -> f64 {
    rows as f64
        * match kind {
            Kind::Filter(_) => FILTER_BUILD_NS,
            Kind::NodeBits(_) => NODE_BITS_BUILD_NS,
            Kind::Summary { .. } => SUMMARY_BUILD_NS,
            Kind::Value(_) => VALUE_BUILD_NS,
            Kind::ValueBits(..) => NODE_BITS_BUILD_NS,
            Kind::Order(_) => ORDER_BUILD_NS,
            _ => f64::INFINITY,
        }
}

/// The ns a membership step's tests save with `kind` against its exact probe alone: a rejected test skips the probe,
/// every test pays the index's own.
pub fn saves_ns(kind: &Kind, u: Use) -> f64 {
    let absent = u.tests.saturating_sub(u.found) as f64;
    match kind {
        // Node bits are exact: every test is the bits' alone.
        Kind::NodeBits(_) => u.tests as f64 * (PROBE_NS - NODE_BITS_TEST_NS),
        // A view's bits are exact too: every test is a bit, not its row's read by node.
        Kind::ValueBits(..) => u.tests as f64 * (VIEW_READ_NS - NODE_BITS_TEST_NS),
        Kind::Filter(_) => absent * (1.0 - FILTER_PASS) * PROBE_NS - u.tests as f64 * FILTER_TEST_NS,
        _ => 0.0,
    }
}

/// Whether `kind` over a relation of `rows` pays for its build, its readers having done `u` (decision 0706 §4): its
/// savings past its cost, as `keeps` decides a relation.
pub fn pays(kind: &Kind, rows: u64, u: Use) -> bool {
    match kind {
        // A summary's use is by the rows its relation held: its probes over those rows against a build over them.
        Kind::Summary { .. } => u.tests as f64 * (SUMMARY_FOLD_NS - SUMMARY_HIT_NS) > build_ns(kind, u.found.max(1)),
        // A value index's use is its walks (`tests`) over the chunks they were in (`found`): the walks a chunk makes
        // against one build a chunk, both over the view's rows.
        Kind::Value(_) => u.tests as f64 * VALUE_WALK_NS > u.found.max(1) as f64 * VALUE_BUILD_NS,
        // An order is its probes' only read: a reader without one makes it, at the same cost. Probed at all, it pays.
        Kind::Order(_) => u.tests > 0,
        _ => saves_ns(kind, u) > build_ns(kind, rows),
    }
}

/// A form a keyed read of a derived input is served by (the design "The Order Planner"): each an option the planner
/// prices for the read (`form_ns`), the one it chose today's shape among them. Every form finds the same rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Form {
    /// The relation's rows lie in an order the key leads (its first order, recorded as written): read in place, nothing
    /// made.
    InPlace,
    /// A hash index on the key's columns in the relation's block, made at the reader's open (`made_index`'s path 10).
    Block,
    /// An order led by the key's columns, made from the frozen rows ahead of the reader's walk (path 11, E5).
    Order,
    /// An order led by the key's columns, written by the relation's producer with each wave's rows.
    WaveOrder,
    /// An order led by the key's hash, written by the producer with each wave's rows.
    WaveHashOrder,
    /// Value bitmaps of each key column (`setfix::bitmaps`), made ahead: a probe intersects its values' bitmaps.
    Bitmaps,
}

impl Form {
    pub const ALL: [Form; 6] = [Form::InPlace, Form::Block, Form::Order, Form::WaveOrder, Form::WaveHashOrder, Form::Bitmaps];
    /// Whether the relation's producer writes it (with its rows), not its reader's open.
    pub fn written_by_producer(self) -> bool {
        matches!(self, Form::WaveOrder | Form::WaveHashOrder)
    }
}

/// A keyed read of a derived input, over a chunk (the run's chunks before, averaged): what its forms are priced by.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Read {
    /// The relation's rows.
    pub rows: f64,
    /// The key's columns.
    pub cols: u32,
    /// Its probes, by every reader of the key.
    pub probes: f64,
    /// The rows they found.
    pub found: f64,
    /// Of `probes`, those testing the whole key, binding nothing (a reader tests them by a sorted hash of the key where
    /// its read is an order, `class_site`'s `Form::Hashed`, and by its groups where it is a block hash index).
    pub tests: f64,
    /// The share of `probes` (and of `tests`) a join class made (`class_site`), the rest the walk's: each reader reads a
    /// form at its own prices.
    pub class: f64,
    /// The distinct values of the key's columns, summed (the bitmaps' count; `rows` a column where unknown).
    pub distinct: f64,
    /// Whether the relation's rows lie in an order the key leads (`Form::InPlace` is an option).
    pub lies: bool,
    /// Whether its producer is one of the run's components, so it can write an order with its rows.
    pub produced: bool,
}

// The forms' prices, in CPU ns (setfix's `block_index_tests::every_forms_make_and_probe_costs`, the profiling profile
// on a Linux farm host: 1.1 M rows of 4 columns shaped as `rf_bind_rr_dk`'s, keys of 1 to 3 columns, 1 or 27,500 rows
// a key; probes at random and in key order within 10% of each other, so a read is not priced by its probes' order).
/// A block hash index's make, a row: in the lab 32 ns for one key column, 61 for two, 95 for three; on the all corpus
/// (unprofiled, `RERAIL_SPIKE_INDEX`'s trace of 2,447 makes fitted) 49, 79, 108, 119 for four. The run's figure.
pub const BLOCK_ROW_NS: f64 = 49.0;
pub const BLOCK_COL_NS: f64 = 30.0;
/// An order's make from the frozen rows, a row: on the all corpus (2,629 makes of 21 M rows, unprofiled) 33 ns on one
/// column, 38 to 44 on two or four, 83 on three (6 makes); in the lab, of rows in no order, 32 and 134. The rows a
/// relation holds lie in runs its writer wrote (`add_run_known` merges them), so the run's figure is the price.
pub const ORDER_ONE_NS: f64 = 33.0;
pub const ORDER_ROW_NS: f64 = 42.0;
/// An order the producer writes with each wave's rows, merged as `settle` and `tier` merge: in the lab (64 waves) led
/// by the key's columns 35 to 60 ns a row, by its hash 66 to 98; on the all corpus its write (`set_delta`, `index_rest`)
/// 49 ns a row, but the run's join CPU with the planner's orders written against none (`RERAIL_FORMS=no-waves`) 1.7 s
/// more over 13.6 M rows, five pairs of profiles alike (unprofiled, 1.2 s): 125 ns a row, of which the write is 49 and
/// the rest is not yet explained (AD-018); the lab at the run's shapes (`every_forms_walk_probe_at_the_runs_shapes`, 8
/// waves settled and tiered) writes one for 38 to 45. The run's figure is the price, its whole effect; a hash-led
/// order's, the lab's in proportion.
pub const WAVE_ORDER_NS: f64 = 125.0;
pub const WAVE_HASH_NS: f64 = 210.0;
/// Value bitmaps' make: 31 ns a row a column, and 330 a distinct value (one bitmap each).
pub const BITMAP_ROW_NS: f64 = 31.0;
pub const BITMAP_VALUE_NS: f64 = 330.0;
/// The walk's probe of a key (`cands::candidates`), by form: the run's, the whole probe as the run times it
/// (`RERAIL_SPIKE_INDEX`'s `O125 walk probes`: its search, its candidates checked and its rows printed; the all corpus,
/// a Linux farm host pinned to its big cores, both arms), less the rows past the first (`*_FOUND_NS`). An order a reader
/// made: 504 to 511 ns a probe with about 2 rows past the first, so 475. A first order in place (`Form::InPlace`, a
/// chain: the order printed on its lead, the key's rest found in its runs): 712, so 690. A block hash index: 81 to 87,
/// its candidates checked after. An earlier pricing took the order's search alone (212 ns) for its probe: the planner
/// moved reads from blocks to orders that then cost 2.2 G cycles more in order searches and prints than the blocks
/// saved (1.4 G), and the planned run was 1.2 s slower than today's. The labs at the run's shapes
/// (`block_index_tests::every_forms_walk_probe_at_the_runs_shapes`) time the search alone: an order made 98 to 121
/// warm, 285 to 336 cold; a block 13 to 16 warm, 101 to 155 cold. A producer's order probes as an order made; a
/// hash-led order's in proportion. Bitmaps' from the lab at the run's shapes (no run reads them in a walk): 2 columns
/// 99 to 131 warm, 206 to 511 cold; 3, 147 to 294 and 260 to 757.
pub const ORDER_PROBE_NS: f64 = 475.0;
pub const IN_PLACE_PROBE_NS: f64 = 690.0;
pub const BLOCK_PROBE_NS: f64 = 85.0;
pub const WAVE_PROBE_NS: f64 = ORDER_PROBE_NS;
pub const WAVE_HASH_PROBE_NS: f64 = WAVE_PROBE_NS * 290.0 / 135.0;
pub const BITMAP_PROBE_NS: f64 = 80.0;
pub const BITMAP_COL_PROBE_NS: f64 = 120.0;
/// The walk's row found, read and checked, past a probe's first, by form (a key of 27,500 rows): an order's 10 to 18
/// ns, a block hash index's 31 (its bucket's rows checked), bitmaps' 26 to 44 (roaring's walk under the reader's checks).
pub const ORDER_FOUND_NS: f64 = 14.0;
pub const BLOCK_FOUND_NS: f64 = 31.0;
pub const BITMAP_FOUND_NS: f64 = 35.0;
/// The walk's test of the whole key: by a sorted hash of the key over the rows, made at the first test (25 to 53 ns
/// a row), 181 to 193 ns a test; by a block hash index's group, 228 to 251.
pub const SORTED_HASH_ROW_NS: f64 = 40.0;
pub const SORTED_HASH_TEST_NS: f64 = 190.0;
pub const BLOCK_TEST_NS: f64 = 235.0;
/// A class's probe of a key (`class_site::Ordered::spans`): the run's (`O125 class probes`, by form: a call's keys and
/// the time of the whole call, both arms) and the lab's at the run's shapes (`class_site::form_lab::
/// a_classs_probe_at_the_runs_shapes`: 8,000 and 30,000 rows, 2 to 6 keys a call, warm and cold). An order printed on
/// its key (`Form::Runs`): the run's 511 to 557 ns a key, its rows found a few percent of it, so 508; the lab's 93 to
/// 155 warm, 138 to 230 cold, which miss the run's calls between other reads. A block hash index's groups
/// (`Form::Group`): the run's 60 to 64; the lab's 26 to 69 warm, 35 to 83 cold. Value bitmaps (`Form::Bits`), the
/// lab's (the run reads too few to time): one column 110, two 97 to 157 warm and 162 to 213 cold, three 144 to 234 and
/// 214 to 344. A row found past the first: 14 to 16. A class's whole-key test by a block hash index is its probe (the
/// groups, checked); by an order, the sorted hash's (`Form::Hashed`, as the walk's). The class reads an order the
/// producer writes as any order (its runs); a hash-led one's probe is in proportion to the walk's.
pub const CLASS_ORDER_PROBE_NS: f64 = 508.0;
pub const CLASS_BLOCK_PROBE_NS: f64 = 60.0;
pub const CLASS_WAVE_HASH_PROBE_NS: f64 = CLASS_ORDER_PROBE_NS * WAVE_HASH_PROBE_NS / ORDER_PROBE_NS;
pub const CLASS_BITMAP_PROBE_NS: [f64; 3] = [110.0, 190.0, 260.0];
pub const CLASS_FOUND_NS: f64 = 15.0;

/// What a keyed read costs one reader, by form (AD-018's "by reader"; the Class Executor plan's `Executor::prices`):
/// its probe of a key and its rows found, and its test of a whole key. A form's make is its writer's, the same whoever
/// reads it, so it is not here (`form_ns`).
pub trait Prices: Sync {
    /// Its probe of a key of `cols` columns through `form`, and each row it finds past the first, in ns.
    fn probe(&self, form: Form, cols: u32) -> (f64, f64);
    /// Its test of a whole key through `form` (binding nothing), in ns: where above `probe`'s, the test's own read
    /// (a sorted hash of the key, a block hash index's group).
    fn test(&self, form: Form, cols: u32) -> f64;
}

/// The walk's prices (`cands::candidates`; setfix's).
pub struct WalkPrices;

impl Prices for WalkPrices {
    fn probe(&self, form: Form, cols: u32) -> (f64, f64) {
        let cols = f64::from(cols.max(1));
        match form {
            Form::InPlace => (IN_PLACE_PROBE_NS, ORDER_FOUND_NS),
            Form::Block => (BLOCK_PROBE_NS, BLOCK_FOUND_NS),
            Form::Order => (ORDER_PROBE_NS, ORDER_FOUND_NS),
            Form::WaveOrder => (WAVE_PROBE_NS, ORDER_FOUND_NS),
            Form::WaveHashOrder => (WAVE_HASH_PROBE_NS, ORDER_FOUND_NS),
            Form::Bitmaps => (BITMAP_PROBE_NS + BITMAP_COL_PROBE_NS * cols, BITMAP_FOUND_NS),
        }
    }
    fn test(&self, form: Form, cols: u32) -> f64 {
        match form {
            Form::Block => BLOCK_TEST_NS,
            Form::Bitmaps => self.probe(form, cols).0,
            _ => SORTED_HASH_TEST_NS,
        }
    }
}

/// A join class's prices (`CLASS_*_NS`): an order printed on its key, whoever wrote it; a block hash index's groups,
/// its whole-key test its probe.
pub struct ClassPrices;

impl Prices for ClassPrices {
    fn probe(&self, form: Form, cols: u32) -> (f64, f64) {
        let probe = match form {
            Form::InPlace | Form::Order | Form::WaveOrder => CLASS_ORDER_PROBE_NS,
            Form::Block => CLASS_BLOCK_PROBE_NS,
            Form::WaveHashOrder => CLASS_WAVE_HASH_PROBE_NS,
            Form::Bitmaps => CLASS_BITMAP_PROBE_NS[(cols.max(1) as usize).min(3) - 1],
        };
        (probe, CLASS_FOUND_NS)
    }
    fn test(&self, form: Form, cols: u32) -> f64 {
        match form {
            Form::Block | Form::Bitmaps => self.probe(form, cols).0,
            _ => SORTED_HASH_TEST_NS,
        }
    }
}

/// The ns `form` costs `read` over a chunk: its make (a row, or a value) and its probes, the walk's and a class's at
/// their prices (`WalkPrices`, `ClassPrices`); `None` where it cannot serve the read (in place where the rows lie in
/// no order the key leads, a wave's order where no producer of the run writes the relation).
pub fn form_ns(form: Form, r: &Read) -> Option<f64> {
    form_parts(form, r).map(|p| p.make + p.probes + p.rows + p.tested)
}

/// `form_ns`, the walk's share of the read at `walk`'s prices and a class's at `class`'s.
pub fn form_ns_by(form: Form, r: &Read, walk: &dyn Prices, class: &dyn Prices) -> Option<f64> {
    form_parts_by(form, r, walk, class).map(|p| p.make + p.probes + p.rows + p.tested)
}

/// A form's price of a read (`form_ns`), in its parts, CPU ns: its make; its probes; the rows found past each probe's
/// first; its whole-key tests' price past their probes'. The join search prices a step's read by its probes and tests
/// (it counts the rows out as work already) and by its make where its order would make the form (P5).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FormNs {
    pub make: f64,
    pub probes: f64,
    pub rows: f64,
    pub tested: f64,
}

/// `form_ns`, in its parts.
pub fn form_parts(form: Form, r: &Read) -> Option<FormNs> {
    form_parts_by(form, r, &WalkPrices, &ClassPrices)
}

/// `form_parts`, at `walk`'s prices and a class's at `class`'s.
pub fn form_parts_by(form: Form, r: &Read, walk: &dyn Prices, class: &dyn Prices) -> Option<FormNs> {
    let cols = f64::from(r.cols.max(1));
    let past = (r.found - r.probes).max(0.0);
    // Its make.
    let make = match form {
        Form::InPlace if r.lies => 0.0,
        Form::InPlace => return None,
        Form::Block => r.rows * (BLOCK_ROW_NS + BLOCK_COL_NS * (cols - 1.0)),
        Form::Order => r.rows * if r.cols == 1 { ORDER_ONE_NS } else { ORDER_ROW_NS },
        Form::WaveOrder | Form::WaveHashOrder if !r.produced => return None,
        Form::WaveOrder => r.rows * WAVE_ORDER_NS,
        Form::WaveHashOrder => r.rows * WAVE_HASH_NS,
        Form::Bitmaps => r.rows * BITMAP_ROW_NS * cols + r.distinct * BITMAP_VALUE_NS,
    };
    // The walk's probe and row found; the class's.
    let (w, c) = (walk.probe(form, r.cols), class.probe(form, r.cols));
    let share = r.class.clamp(0.0, 1.0);
    let probes = r.probes * ((1.0 - share) * w.0 + share * c.0);
    let rows = past * ((1.0 - share) * w.1 + share * c.1);
    // Whole-key tests: an order's read by a sorted hash made for them (either reader's), a block hash index's by its
    // groups (the walk's a group a test, the class's its probe), bitmaps' as their probe.
    let tests = r.tests.min(r.probes);
    let (wt, ct) = (walk.test(form, r.cols) - w.0, class.test(form, r.cols) - c.0);
    let tested = match form {
        _ if tests <= 0.0 => 0.0,
        Form::Block => tests * (1.0 - share) * wt + tests * share * ct,
        Form::Bitmaps => 0.0,
        _ => r.rows * SORTED_HASH_ROW_NS + tests * ((1.0 - share) * wt + share * ct),
    };
    Some(FormNs { make, probes, rows, tested })
}

/// The cheapest form of `read`, and its price (ties to the earlier in `Form::ALL`).
pub fn cheapest(read: &Read) -> (Form, f64) {
    Form::ALL
        .into_iter()
        .filter_map(|f| form_ns(f, read).map(|ns| (f, ns)))
        .fold((Form::Block, f64::INFINITY), |best, c| if c.1 < best.1 { c } else { best })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Decision 0706 §1, §4: a membership is one `Access` whatever its key's order; a filter pays when its readers'
    /// tests mostly miss and outnumber the rows, and not when they mostly hit.
    #[test]
    fn a_views_bits_by_a_constant_pay_by_their_tests_against_the_constants_nodes() {
        let k = Kind::ValueBits(1, 2, 7);
        assert!(pays(&k, 50_000, Use { tests: 1_000_000, found: 10 }), "a million tests of 50 k nodes");
        assert!(!pays(&k, 50_000, Use { tests: 1_000, found: 10 }), "a thousand tests of 50 k nodes");
    }

    #[test]
    fn a_membership_is_one_access_and_pays_by_its_use() {
        assert_eq!(Access::membership("r", [2, 0]), Access::membership("r", [0, 2]));
        assert_eq!(Access::membership("r", [3]).kind, Kind::NodeBits(3));
        let f = Access::membership("r", [0, 1]).kind;
        assert!(pays(&f, 1_000, Use { tests: 7_000_000, found: 30_000 }), "nameref's: 7.3 M tests, 0.03 M found");
        assert!(!pays(&f, 1_000, Use { tests: 7_000, found: 6_900 }), "tests that find rows save nothing");
        assert!(!pays(&f, 10_000_000, Use { tests: 1_000, found: 0 }), "a few tests do not pay a big build");
        let mut a = Available::default();
        let k = Access::membership("r", [0, 1]);
        assert_eq!(a.share(&k), None, "absent");
        a.0.insert(k.clone(), State::Scheduled { cost: 900.0, readers: 3 });
        assert_eq!(a.share(&k), Some(300.0), "a scheduled build shared by its readers");
        a.0.insert(k.clone(), State::Built);
        assert_eq!(a.share(&k), Some(0.0));
    }

    /// Decision 0706 E5, §3: an order pays once probed at all (a reader would make it anyway); the search prices one
    /// absent at its whole build over its input's rows, one scheduled at its build's share, one built at nothing.
    #[test]
    fn an_order_is_priced_by_what_is_available() {
        let k = Access { rel: "r".into(), kind: Kind::Order(vec![0]) };
        assert!(pays(&k.kind, 1_000_000, Use { tests: 1, found: 0 }));
        assert!(!pays(&k.kind, 1_000_000, Use { tests: 0, found: 0 }));
        let mut a = Available::default();
        assert_eq!(a.cost(&k, 1_000), 1_000.0 * ORDER_BUILD_NS, "absent: its whole build");
        a.0.insert(k.clone(), State::Scheduled { cost: 4_000.0, readers: 4 });
        assert_eq!(a.cost(&k, 1_000), 1_000.0, "scheduled: its share");
        a.0.insert(k.clone(), State::Built);
        assert_eq!(a.cost(&k, 1_000), 0.0, "built");
    }

    /// The design "The Order Planner", P3: a read's cheapest form by its prices. A key one row a probe, over a million
    /// rows of a relation the run produces, two columns but where said.
    fn read(probes: f64, cols: u32) -> Read {
        Read { rows: 1e6, cols, probes, found: probes, tests: 0.0, class: 0.0, distinct: 1e6, lies: false, produced: true }
    }

    /// Rows lying in the key's order are read in place, nothing made, while their probes (270 ns each) cost less
    /// than a block hash index made (79 ns a row on two columns) and probed (60): to about 0.38 probes a row.
    #[test]
    fn a_reader_of_the_order_its_rows_lie_in_reads_them_in_place_while_its_probes_are_few() {
        for probes in [1e2, 1e5] {
            assert_eq!(cheapest(&Read { lies: true, ..read(probes, 2) }).0, Form::InPlace, "{probes} probes: nothing made, an order's probe");
        }
        assert_eq!(cheapest(&Read { lies: true, ..read(1e7, 2) }).0, Form::Block, "10 M probes: a block hash index made pays");
    }

    /// At the run's prices an order made from the frozen rows ahead of the walk costs less, made and probed, than one
    /// its producer writes each wave (125 ns a row on the all corpus against 33 to 42, a probe of it the same),
    /// led by the key's columns or by its hash: the producer's orders stay options, chosen where the prices make
    /// them cheapest. A read of few probes is an order's.
    #[test]
    fn an_order_made_ahead_costs_less_than_one_its_producer_writes_each_wave() {
        for cols in 1..=4 {
            for probes in [1e2, 1e5, 1.2e6, 1e7] {
                let r = read(probes, cols);
                assert!(form_ns(Form::WaveOrder, &r).unwrap() > form_ns(Form::Order, &r).unwrap());
                assert!(form_ns(Form::WaveHashOrder, &r).unwrap() > form_ns(Form::WaveOrder, &r).unwrap());
            }
            assert_eq!(cheapest(&read(1e4, cols)).0, Form::Order, "10,000 probes of {cols} columns");
        }
    }

    /// A class's whole-key tests of an order-based read build a sorted hash besides (its rows' make and each test's
    /// probe of it); a block hash index's tests read its groups.
    #[test]
    fn a_test_read_prices_the_sorted_hash_its_class_makes() {
        let r = Read { tests: 1e6, ..read(1e6, 2) };
        let order = form_ns(Form::Order, &r).expect("an order");
        assert_eq!(order, form_ns(Form::Order, &read(1e6, 2)).unwrap() + 1e6 * SORTED_HASH_ROW_NS + 1e6 * (SORTED_HASH_TEST_NS - ORDER_PROBE_NS));
        let block = form_ns(Form::Block, &r).expect("a block hash index");
        assert_eq!(block, form_ns(Form::Block, &read(1e6, 2)).unwrap() + 1e6 * (BLOCK_TEST_NS - BLOCK_PROBE_NS));
    }

    /// A class reads a block hash index's groups for less than an order's runs (60 ns a key against 508), and an order
    /// makes for less (42 ns a row on two columns, against 79): a class's read probing more keys than its rows is a
    /// block hash index's, one probing fewer an order's; its whole-key tests, as many as its rows, are a block hash
    /// index's, as an order's would need a sorted hash besides. The walk's read probing more is a block hash index's too.
    #[test]
    fn a_classs_read_probing_more_than_its_rows_is_a_block_hash_index() {
        for cols in 2..=4 {
            assert_eq!(cheapest(&Read { class: 1.0, ..read(1e7, cols) }).0, Form::Block, "a class's 10 M probes of {cols} columns");
            assert_eq!(cheapest(&Read { class: 1.0, ..read(3e4, cols) }).0, Form::Order, "a class's 30,000 probes of {cols} columns");
            assert_eq!(cheapest(&read(1e7, cols)).0, Form::Block, "the walk's 10 M probes of {cols} columns");
            for probes in [1e6, 1.2e6, 1e7] {
                let r = Read { class: 1.0, tests: probes, ..read(probes, cols) };
                assert_eq!(cheapest(&r).0, Form::Block, "a class's {probes} tests of {cols} columns");
            }
        }
    }

    /// The walk probes a block hash index for less than an order (85 ns against 475) and an order makes for less
    /// (42 ns a row on two columns, against 79): a read probing few of its rows has an order made, one probing many a
    /// block hash index (the two even at about 0.095 probes a row on two columns, 0.04 on one).
    #[test]
    fn a_reader_probing_few_of_its_rows_has_an_order_made_and_many_a_block_hash_index() {
        assert_eq!(cheapest(&read(1e4, 2)).0, Form::Order, "0.01 probes a row: an order's make is the cheaper");
        assert_eq!(cheapest(&read(4e6, 2)).0, Form::Block, "4 probes a row: a block hash index's probe is the cheaper");
        assert_eq!(cheapest(&read(1e3, 1)).0, Form::Order, "one key column, few probes: an order");
    }

    /// A relation no producer writes has no producer's order; a one-column key of few values, each probe finding a
    /// row, is read by its value bitmaps (31 ns a row and 330 a value, against an order's 33 a row).
    #[test]
    fn a_relation_no_producer_writes_is_read_by_an_order_or_bitmaps() {
        let r = Read { produced: false, ..read(3e4, 2) };
        assert_eq!(form_ns(Form::WaveOrder, &r), None);
        assert_eq!(cheapest(&r).0, Form::Order);
        let few = Read { produced: false, distinct: 40.0, ..read(1e3, 1) };
        assert_eq!(cheapest(&few).0, Form::Bitmaps);
    }

    /// Today's shape is always an option: the cheapest form costs no more than the form a reader's open made before the
    /// planner (in place where the rows lie so, else a block hash index), over every read.
    #[test]
    fn the_chosen_form_costs_no_more_than_todays() {
        for lies in [false, true] {
            for produced in [false, true] {
                for (cols, class) in (1..=4).flat_map(|c| [(c, 0.0), (c, 0.5), (c, 1.0)]) {
                    for probes in [0.0, 1.0, 1e3, 1e5, 1e6, 1e8] {
                        for per in [1.0, 30.0, 3e4] {
                            for distinct in [10.0, 1e4, 1e6] {
                                let r = Read { rows: 1e6, cols, probes, found: probes * per, tests: probes / 2.0, class, distinct, lies, produced };
                                let today = form_ns(if lies { Form::InPlace } else { Form::Block }, &r).expect("today's form serves every read");
                                assert!(cheapest(&r).1 <= today, "{r:?}");
                            }
                        }
                    }
                }
            }
        }
    }

    /// Decision 0706 E3: a summary pays when its probes are not few against its relation's rows, whatever its size.
    #[test]
    fn a_summary_pays_by_its_probes_a_row() {
        let k = Kind::Summary { group: vec![0, 1], agg: String::new() };
        assert!(pays(&k, 1, Use { tests: 330_631, found: 330_607 }), "public_len's: a probe a row");
        assert!(pays(&k, 1, Use { tests: 481_713, found: 21_473 * 40 }), "rf_fn_at's count: 12 probes a row held");
        assert!(!pays(&k, 1, Use { tests: 36, found: 64_799 }), "rf_owner's: 36 probes of one group, whose fold reads what a build would");
    }

    /// Decision 0706 E4: a view's value index pays when a chunk walks its column for more than one constant.
    #[test]
    fn a_value_index_pays_by_its_walks_a_chunk() {
        let k = Kind::Value(1);
        assert!(pays(&k, 0, Use { tests: 8 * 36, found: 36 }), "field's: 8 fields walked a chunk");
        assert!(pays(&k, 0, Use { tests: 2, found: 1 }), "two walks a chunk");
        assert!(!pays(&k, 0, Use { tests: 36, found: 36 }), "one walk a chunk: the build is that walk");
    }
}
