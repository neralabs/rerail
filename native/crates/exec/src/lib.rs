//! The planning and execution interface below setfix (the Class Executor plan, §3). Setfix is one executor of a
//! component's plan and the join classes another; the planner's `Run::native_stratum_in` asks them in order, once a
//! stratum, and runs the first that prepares. The interface is generic over the run (`R`): a class's executor runs
//! over any run through `RunAt` alone, setfix's over the planner's own run, so nothing of setfix is named here. Both read the same plan (`CompPlan`, its `OrderPlan`), and neither calls
//! the other. Its values are the ones the run already has: the component's spec, the rows' `Laid` and `Arrives`, a
//! read's priced `access::Form` and a reader's `access::Prices`, a class's read `Form`, `Emit` and `Unfit`, a writer's
//! `RelW`, and the run's named counts (`prof`).

/// A component's spec as values (moved from setfix's `native::setfix::spec`).
pub mod spec;
/// The order a relation's rows arrive in, carried from what its writer reads (AD-005; moved from setfix's
/// `plan::arrives`).
pub mod arrives;

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use rerail_blocks::order::{Laid, Order};
use rerail_blocks::relation::{RelW, Relation};
use rerail_blocks::vector::Vector;
use rerail_join_forms::Emit;
use rerail_logic_core::code_rule_dsl::logic::access;
use rerail_logic_core::code_rule_dsl::prof;
use spec::{JoinSpec, Source};

/// A component's plan as both executors read it: plain data, built by the planner.
pub struct CompPlan<'a> {
    /// Its rules' joins, in rule order; each is its join section, whose digest (`level::digest`) names it.
    pub rules: &'a [JoinSpec],
    /// Per head relation: whether it reaches itself.
    pub recursive: &'a [bool],
    /// Its orders (§4).
    pub orders: &'a OrderPlan,
    /// Per head relation: its lattice, where it is one's.
    pub lattice: &'a [Option<Lattice>],
    pub gates: &'a [Gate],
    pub requests: &'a [Request],
}

/// A lattice's relation (decision 0124, the spec's `lattice` line): its last column the value, joined by the lattice
/// `name`'s join, the `keys` columns before it the key; after `widen` changes of a key, widened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lattice {
    pub keys: usize,
    pub name: String,
    pub widen: Option<u32>,
}

/// A gated negation (the spec's `gate` line): its `done` relation, fed from `src` (its demand) once the relations
/// `quiet` are, before those of `after`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gate {
    pub done: usize,
    pub src: Option<usize>,
    pub quiet: Vector<usize>,
    pub after: Vector<usize>,
}

/// A relation whose rows are the component's requests (decision 0114 §3, the spec's `request` line): posted, the run
/// resumed once each is answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub rel: usize,
}

/// The order plan (§4): one value, computed before an executor is chosen, read by both. Empty until the planner
/// fills it (plan step S3).
#[derive(Default)]
pub struct OrderPlan {
    /// Each input's runs and orders, as recorded (`Source::laid`).
    pub laid: Vec<Laid>,
    /// Per rule, its keyed steps' reads.
    pub reads: Vec<Vec<ReadPlan>>,
    /// Per rule, per step: the order its bindings arrive in.
    pub arrives: Vec<Vec<arrives::Arrives>>,
    /// Per head relation, its write.
    pub heads: Vec<HeadWrite>,
    /// The orders a producer writes at its open for later readers (`serving::written`).
    pub writes: Vec<ProducerWrite>,
}

/// A keyed step's read: its key's columns, the form the planner priced cheapest (AD-018, `access::cheapest`), and how
/// a class reads it (a merge or a search of an order, by `arrives` against the order).
pub struct ReadPlan {
    pub step: usize,
    pub cols: Vec<usize>,
    pub form: access::Form,
    pub read: rerail_join_forms::Form,
}

/// A head relation's write: its first order, the run its writer opens (`Emit`), and how its runs are cut (`docof` of
/// the leading node fixed in each, `arrives::Runs::Documents`).
pub struct HeadWrite {
    pub order: Order,
    pub emit: Emit,
    pub runs: arrives::Runs,
}

/// An order a relation's producer writes with its rows for its later readers (`access::Form::WaveOrder` or
/// `WaveHashOrder`), on its columns `cols`.
pub struct ProducerWrite {
    pub rel: usize,
    pub cols: Vec<usize>,
    pub form: access::Form,
}

/// An executor of components over the run `R`: planning (its prices, whether it runs a component as planned) and
/// execution (`Prepared::run`). A class's executor is one of any run (`R: RunAt`); setfix's, of the planner's.
pub trait Executor<R: ?Sized>: Sync {
    fn name(&self) -> &'static str;
    /// Planning: what a read costs this executor, by form (AD-018's "by reader").
    fn prices(&self) -> &dyn access::Prices;
    /// Planning: whether it runs this component as planned. Pure in the plan, cached by its digest.
    fn prepare(&self, c: &CompPlan) -> Result<Box<dyn Prepared<R>>, Unfit>;
}

/// A component an executor prepared: kept, while it waits (on its device wave, on its requests), to run again.
pub trait Prepared<R: ?Sized>: Send {
    /// Execution: one stratum, one chunk. Its state is kept to resume it (`run` again) where it waits.
    fn run(&mut self, at: &mut R) -> anyhow::Result<Ran>;
}

/// A stratum's run, as the planner's `Native` records it.
pub enum Ran {
    Done,
    /// It found, running, that it does not run the component (setfix's: a rule with a literal it has no step for,
    /// found by the order planning it does in its run): nothing ran, and the stratum goes to the next executor.
    Declined,
    /// It waits on its device wave (`lanes::wave`), resumed once the wave ran.
    Waiting,
    /// Its component posted requests (decision 0114 §3): their tickets, resumed once every one is answered.
    Asking(Vector<u64>),
}

/// Why an executor runs no component as planned: the rule, and what it meets that it has nothing for (§5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// Rule `rule`'s step meets a layout no form of its part reads (the step, its part and its layout).
    Form { rule: usize, unfit: rerail_join_forms::Unfit },
    /// Rule `rule`'s signature has no class built: the class's names.
    Unbuilt { rule: usize, names: String },
}

impl std::fmt::Display for Unfit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unfit::Form { rule, unfit } => write!(f, "rule {rule} {unfit}"),
            Unfit::Unbuilt { rule, names } => write!(f, "rule {rule} unbuilt {names}"),
        }
    }
}

/// A keyed read's record over a chunk (AD-018, `serving::note`): relation `rel` of width `k` by key `cols`, its
/// probes and the rows they found, of the `rows` it held; `test`, its step binds nothing (each probe a test of the
/// whole key); `class`, a join class read it (not the walk).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadSeen<'a> {
    pub rel: &'a str,
    pub k: usize,
    pub cols: &'a [usize],
    pub probes: u64,
    pub found: u64,
    pub test: bool,
    pub class: bool,
    pub rows: u64,
}

/// What an executor counts (§5.4): the run's totals, and each by name in the run's named counts (`prof`, as every
/// site of the run counts).
#[derive(Default)]
pub struct Counts {
    /// Strata run, their rules' runs, rounds and rows made, and their thread CPU in ns (`class exec: <stratum>`).
    pub strata: AtomicU64,
    pub rules: AtomicU64,
    pub rounds: AtomicU64,
    pub rows: AtomicU64,
    pub cpu_ns: AtomicU64,
    /// Strata declined: a rule's step no form reads (`class unfit: …`), a signature no class is built of
    /// (`class unbuilt: …`).
    pub unfit: AtomicU64,
    pub unbuilt: AtomicU64,
    /// Probes, by the read's planned form (`access::Form::ALL`'s order).
    pub reads: [AtomicU64; access::Form::ALL.len()],
    /// Runs written, by emit form: `Planned`, `Led`, `WriterSorted`, `Lattice`, `Collect` (the hub's planned-sort
    /// counters' feed).
    pub runs: [AtomicU64; 5],
}

impl Counts {
    /// A stratum run: its rules' runs, rounds, rows made and CPU.
    pub fn exec(&self, stratum: &str, rules: u64, rounds: u64, rows: u64, cpu_ns: u64) {
        self.strata.fetch_add(1, Relaxed);
        self.rules.fetch_add(rules, Relaxed);
        self.rounds.fetch_add(rounds, Relaxed);
        self.rows.fetch_add(rows, Relaxed);
        self.cpu_ns.fetch_add(cpu_ns, Relaxed);
        prof::count_named_args(format_args!("class exec: {stratum}"), rows as usize);
    }

    /// A stratum declined, for `why`.
    pub fn unfit(&self, why: &Unfit) {
        match why {
            Unfit::Form { rule, unfit } => {
                self.unfit.fetch_add(1, Relaxed);
                prof::count_named_args(format_args!("class unfit: rule {rule} {unfit}"), 1);
            }
            Unfit::Unbuilt { names, .. } => {
                self.unbuilt.fetch_add(1, Relaxed);
                prof::count_named_args(format_args!("class unbuilt: {names}"), 1);
            }
        }
    }

    /// `probes` probes read through `form`.
    pub fn read(&self, form: access::Form, probes: u64) {
        let i = access::Form::ALL.iter().position(|f| *f == form).unwrap_or(0);
        self.reads[i].fetch_add(probes, Relaxed);
    }

    /// A run written by `emit`.
    pub fn run(&self, emit: Emit) {
        let i = match emit {
            Emit::Planned => 0,
            Emit::Led(_) => 1,
            Emit::WriterSorted => 2,
            Emit::Lattice => 3,
            Emit::Collect => 4,
        };
        self.runs[i].fetch_add(1, Relaxed);
    }
}

/// The run, as a class's executor sees it (implemented by the planner's `Run`, plan step S5).
pub trait RunAt {
    /// A relation the component reads (`Source::Input`, `Native`, `Version`): its block as it lies, its built forms in
    /// it.
    fn relation(&self, s: Source) -> Option<&Relation>;
    /// Head relation `i`'s writer, the relation made in its planned first order; its producer's orders (`writes`)
    /// written through `rerail_blocks::relation::RelationW` while its rows are in hand.
    fn head(&mut self, i: usize) -> &RelW<'_>;
    /// Head `i` becomes the run's relation of its name.
    fn done(&mut self, i: usize) -> anyhow::Result<()>;
    /// AD-018's per-chunk read records (`serving::note`).
    fn observe(&mut self, read: ReadSeen);
    fn count(&self) -> &Counts;
}
