//! The planning and execution interface below setfix (the Class Executor plan, §3). Setfix is one executor of a
//! component's plan and the join classes another; the planner's `Run::native_stratum_in` asks them in order, once a
//! stratum, and runs the first that prepares. Both read the same plan (`CompPlan`, its `OrderPlan`), and neither calls
//! the other. Its values are the ones the run already has: the component's spec, the rows' `Laid` and `Arrives`, a
//! read's priced `access::Form`, a class's read `Form`, `Emit` and `Unfit`.

/// A component's spec as values (moved from setfix's `native::setfix::spec`).
pub mod spec;
/// The order a relation's rows arrive in, carried from what its writer reads (AD-005; moved from setfix's
/// `plan::arrives`).
pub mod arrives;

use rerail_blocks::order::{Laid, Order};
use rerail_blocks::relation::Relation;
use rerail_blocks::vector::Vector;
use rerail_logic_core::code_rule_dsl::logic::access;

/// A component's plan as both executors read it: plain data, built by the planner. Its rules (each join, the delta
/// it reads where it is recursive), lattices, gates and requests are its spec's lines.
pub struct CompPlan<'a> {
    pub spec: &'a spec::ComponentSpec,
    pub orders: &'a OrderPlan,
}

/// The order plan (§4): one value, computed before an executor is chosen, read by both.
pub struct OrderPlan {
    /// Each input's runs and orders, as recorded.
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
    pub emit: rerail_join_forms::Emit,
    pub runs: arrives::Runs,
}

/// An order a relation's producer writes with its rows for its later readers (`access::Form::WaveOrder` or
/// `WaveHashOrder`), on its columns `cols`.
pub struct ProducerWrite {
    pub rel: usize,
    pub cols: Vec<usize>,
    pub form: access::Form,
}

/// An executor of components: planning (whether it runs a component as planned) and execution (`Prepared::run`).
/// A read's price by its reader is AD-018's (`access::form_ns`, the class's share of a read's probes).
pub trait Executor: Sync {
    fn name(&self) -> &'static str;
    /// Whether it runs this component as planned: pure in the plan. `Err`: the rule and the step no form of it reads.
    fn prepare(&self, c: &CompPlan) -> Result<Box<dyn Prepared>, (usize, rerail_join_forms::Unfit)>;
}

/// A component an executor prepared.
pub trait Prepared: Send {
    /// Execution: one stratum, one chunk. Its state is kept to resume it (`run` again) where it waits.
    fn run(&mut self, at: &mut dyn RunAt) -> Result<Ran, String>;
}

/// A stratum's run, as the planner's `Native` records it.
pub enum Ran {
    Done,
    /// It waits on its device wave (`lanes::wave`), resumed once the wave ran.
    Waiting,
    /// Its component posted requests (decision 0114 §3): their tickets, resumed once every one is answered.
    Asking(Vector<u64>),
}

/// The run, as an executor sees it (implemented by the planner's `Run`). It counts through `rerail_prof`, as every
/// site of the run does.
pub trait RunAt {
    /// A relation the component reads (an input, a lower stratum's, one of its versions): its block as it lies, its
    /// built forms in it.
    fn relation(&self, s: &spec::Source) -> Option<&Relation>;
    /// Head relation `i`, made in its planned first order, written through `rerail_blocks::relation::RelationW`.
    fn head(&mut self, i: usize) -> &Relation;
    /// Head `i` becomes the run's relation of its name.
    fn done(&mut self, i: usize) -> Result<(), String>;
    /// AD-018's record of a keyed read (`serving::note`): relation `rel` of width `k` by key `cols`, its probes and the
    /// rows they found, whether a whole key's test, whether a class's, and the rows it held.
    #[allow(clippy::too_many_arguments)]
    fn observe(&mut self, rel: &str, k: usize, cols: &[usize], probes: u64, found: u64, test: bool, class: bool, rows: u64);
}
