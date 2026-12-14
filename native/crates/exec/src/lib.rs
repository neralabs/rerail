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
/// The order planner: the component's orders planned from data (§4, S3).
pub mod orders;
/// The planning facts through the run (S4d1): `PlanAt`, a relation's facts read off its block, the functions' catalogue.
pub mod plan_at;
/// A rule's steps as plain data and the chain of parts a join class runs them as (S4b).
pub mod rule;
/// Cone-local and head working relations (`LocalRel`, `LocalRels`), zero-copy over `facts_base::Rows`.
pub mod local;
/// JIT-compatible chunk pipeline and cone execution IR (`ConePlan`, `PipelinePlan`, `FlatChunk`, `JitRegistry`).
pub mod pipeline;
/// Multi-stratum convex cone discovery and spec fusion (`ConeGraph`, `fuse_specs`) for non-specialized cones.
pub mod cones;
/// Shared-block GPU planning data plane (`PlanBlock`, `RelPlanStats`, `JoinAtomDesc`, `GpuPlanResult`),
/// GPU-ready flat-state join-order DP planner (`PlanBatchBlock`, B1/B2), `StepKey` memoization (C2), and fused forest DP kernel (C3).
pub mod gpu_plan;

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use rerail_blocks::order::Laid;
use rerail_blocks::vector::Vector;
use rerail_join_forms::Emit;
use rerail_logic_core::code_rule_dsl::logic::access;
use rerail_logic_core::code_rule_dsl::prof;
use spec::Source;

/// How a component/cone head relation is consumed outside its producers (Class Executor S4d6b + cone execution).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeadRole {
    /// Published to the run (`RunAt::done`): read outside this component/cone, or leaves the program.
    Exit,
    /// Cone-local working relation: materialized inside the cone (multi-reader diamond or internal recursion),
    /// never published to the run or sketched.
    Local,
    /// Single-consumer acyclic internal relation: streamed chunk-to-chunk directly into its consumer without
    /// materializing rows.
    Streamed,
}

/// Metadata for one head relation in a planned component or cone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadInfo {
    pub name: String,
    pub k: usize,
    pub types: Vec<u8>,
    pub role: HeadRole,
    pub ordered: bool,
    pub kept: bool,
    pub lattice: Option<Lattice>,
}

/// One writer's compiled, analysed and chained plan over the run (plain data, ready for class execution, generic
/// chunk pipelines, or step/cone JIT).
pub struct RulePlan {
    /// Index of the head relation in `CompPlan::heads`.
    pub head: usize,
    /// Recursive delta relation index (`None` for a seed / non-recursive rule).
    pub delta: Option<usize>,
    /// Whether this writer is the whole-relation plan paired with a recursive delta probe.
    pub is_whole: bool,
    /// Index of the join section in `CompPlan::rules`.
    pub rule: usize,
    /// Index of this writer in `OrderPlan::writers`.
    pub writer: usize,
    /// Compiled plain steps, output terms, slot count, and item map.
    pub compiled: rule::compile::Compiled,
    /// Each input's source by its number (`Src::In(n)`).
    pub srcs: Vec<Option<Source>>,
    /// Analysed steps, ranges, ordered reads, bags, probes, single-row flags, lookups, and component key sets.
    pub analysed: plan_at::Analysed,
    /// Chain of parts for CPU class / pipeline execution (`Err` where a rule cannot be chained, with reason).
    pub chain: Result<rule::Chain<Box<plan_at::Fused>>, rule::Refused>,
}

/// A component's (or cone's) plan as both executors read it: plain data, built by the planner before asking.
pub struct CompPlan<'a> {
    /// Its joins, as its spec holds them (each a join section, read in place, whose digest, `level::digest`, names it):
    /// each seed's, then each probe's and its whole's, in its spec's line order.
    pub rules: &'a [spec::Join],
    /// Each head relation's schema and role (`Exit`, `Local`, or `Streamed`).
    pub heads: &'a [HeadInfo],
    /// Each writer's compiled, analysed and chained plan, in `OrderPlan::writers` order.
    pub planned: &'a [RulePlan],
    /// Per head relation: whether it reaches itself.
    pub recursive: &'a [bool],
    /// Its orders (§4).
    pub orders: &'a OrderPlan,
    /// Per head relation: its lattice, where it is one's.
    pub lattice: &'a [Option<Lattice>],
    pub gates: &'a [Gate],
    pub requests: &'a [Request],
    /// Non-empty when the component spec contains a feature the class executor does not yet execute (`Start::Base`,
    /// `Start::From`, `Start::Rows`, `Unplanned`, SQL `Probe`, maintain-mode lines, etc.): `ClassExecutor::prepare`
    /// declines cleanly to setfix rather than silently skipping it.
    pub unsupported: Option<&'static str>,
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

/// The order plan (§4): one value, computed by the order planner (`orders`) before the component runs, read by both
/// executors.
#[derive(Clone, Debug, Default, PartialEq, Hash)]
pub struct OrderPlan {
    /// Each input the component's joins read, by name: its runs and orders, as recorded (`Source::laid`).
    pub laid: Vec<(String, Laid)>,
    /// Each component relation's first order (`orders::heads`).
    pub heads: Vec<Vec<usize>>,
    /// Each writer of a component relation (a rule's join as its executor plans it, per delta, and its whole).
    pub writers: Vec<WriterPlan>,
    /// Each keyed read of a derived input the component's joins make, and its form.
    pub reads: Vec<ReadPlan>,
    /// The orders a producer writes at its open for later readers (`orders::writes`).
    pub writes: Vec<ProducerWrite>,
}

impl OrderPlan {
    /// Its digest: every field hashed in order (stable run to run, as the plan is).
    pub fn digest(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        self.hash(&mut h);
        h.finish()
    }
}

/// A writer's plan: its head relation, each step that reads rows and its read's listing (`orders::Listing`), its
/// head rows' order (`None`: they carry no head column, `why`), and its write (the planner's: `Planned`, `Led(m)` or
/// `WriterSorted`).
/// Its `layouts`: each step that reads rows (an atom, an aggregate), its read as a join class's part reads it
/// (`StepRead`), from which a class's signature is made (`rule::sig`).
#[derive(Clone, Debug, PartialEq, Hash)]
pub struct WriterPlan {
    pub head: usize,
    pub steps: Vec<(usize, orders::Listing)>,
    pub arrives: Option<arrives::Arrives>,
    pub why: Option<String>,
    pub emit: Emit,
    pub layouts: Vec<(usize, StepRead)>,
}

/// A step's read as the plan plans it (the Class Executor plan, S4c-r1, §5.2): the form a join class's part reads it
/// by, the planner's choice from the facts at the open, nothing made (whether a form is built yet never enters it).
/// Each `Err` is why no form reads it, counted with its step (§6, item 1).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct StepRead {
    /// Its rows read where they lie: `Err` for a view's (no form reads a view until the node forms, S7).
    pub rows: Result<(), &'static str>,
    /// Its keyed read's planned form: `ByValue` (a base input's, where its open decided it), `Search<KeyLed>` (an
    /// order planned leading with every key column: a component relation's, a derived input's made ahead, laid in
    /// place or written by its producer, a base input's recorded one), `Search<HashLed>` (a producer's hash-led
    /// order) or `Group` (a block hash index). `Err` for a read of no key, or one no planned form reads.
    pub form: Result<rerail_join_forms::Form, &'static str>,
    /// The planned order's column after the key's, where it has one (a range on it reads `Ranged`).
    pub next: Option<usize>,
    /// The key's columns as its planned order leads with them, in turn (a key-led read's: where its bindings arrive in
    /// that order it merges).
    pub key: Vec<usize>,
    /// A key-led read whose bindings arrive led by its key, in `key`'s order, one run (`orders::Writer::merges`):
    /// `Merge<KeyLed>` where its run walks its own bindings (the order planner sets it, S4c-r2).
    pub merge: bool,
    /// A first scan under its range: through a planned order led by the range's column (`Ranged`); else every row.
    pub ranged: bool,
}

/// A keyed read of a derived input: the input (its name and width), its key set, and the form it is made by: the one
/// the planner priced cheapest over the run's record (AD-018, `orders::read_form`), or today's shape where the record
/// holds no read of it (`planned` false).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReadPlan {
    pub input: String,
    pub k: usize,
    pub cols: Vec<usize>,
    pub form: Option<access::Form>,
    pub planned: bool,
}

/// An order a relation's producer writes with its rows for its later readers (`access::Form::WaveOrder` or
/// `WaveHashOrder`), on its columns `cols`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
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

/// The run, as a class or cone executor sees it (implemented by the planner's `Run`, zero setfix code).
pub trait RunAt {
    /// Resolves and returns an input relation record (`Source::Input`, `Native`, `Version`) as it lies in the run
    /// (multi-part `Rows`, `HeldView`, dead bits, lying runs, kept orders, sketches).
    fn held(&mut self, s: &Source) -> Result<Arc<plan_at::held::HeldRel>, String>;
    /// Interns a symbol text in the run's atom arena.
    fn atom(&mut self, x: &str) -> i64;
    /// Reads the text of atom `c`.
    fn text(&self, c: i64) -> String;
    /// Publishes a finished `HeadRole::Exit` relation into the run under its name, zero-copy.
    fn publish_exit(&mut self, head: usize, rel: plan_at::held::HeldRel) -> anyhow::Result<()>;
    /// Posts rows produced into request relation `rel` (`Line::Request`, S8) and returns the ticket ids to wait on.
    fn post_requests(&mut self, _rel: usize, _rows: &local::LocalRel) -> anyhow::Result<Vector<u64>> {
        Ok(Vector::new())
    }
    /// Drains any arrived request answers targeting head relation `rel` (`Ran::Asking` resume or synchronous answer).
    fn take_answers(&mut self, _rel: &str) -> Vec<Vec<i64>> {
        Vec::new()
    }
    /// Evaluates a node-reading function (`catalogue::node_read`: `node_text`, `node_line`, etc.) over
    /// `LONG_TEXT_NODES`.
    fn node_read(&self, _name: &str, _n: i64, _more: &[i64]) -> Option<plan_at::catalogue::EvalVal> {
        None
    }
    /// Pre-reads a batch of nodes for a node-reading function (e.g. `node_path`, batch-interning base paths via
    /// `Source::node_reads_ahead`).
    fn node_reads_ahead(&self, _name: &str, _ns: &[i64]) {}
    /// Records join work (scanned + emitted rows) executed by `class_exec` for `run::shape::join_work`.
    fn note_join_work(&self, _rows: usize) {}
    /// Resolves a zero-copy shared-block tape handle (`TapeView` + tape bytes + code metadata) for first-class
    /// `OpPlan::TapeAxis` and `OpPlan::AstMatch` operators (shared across Rust, Cranelift CLIF JIT, and GPU UKL).
    fn tape_handle(&self, _tape_id: usize) -> Option<pipeline::TapeHandle> {
        None
    }
    /// Run width cap and cut mode (`(cap, cut)`, decision 0462; default uncapped).
    fn width_limits(&self) -> (usize, bool) {
        (usize::MAX, false)
    }
    /// Called when head relation `table` reaches `cap` rows (returns `Err` when `!cut`, or records the cut and
    /// returns `Ok(())` when `cut`).
    fn on_width_cap(&mut self, table: &str, cap: usize, cut: bool) -> anyhow::Result<()> {
        if cut {
            Ok(())
        } else {
            Err(anyhow::anyhow!("`{table}` reached {cap} rows"))
        }
    }
    /// True when the current run uses dense cell node IDs (`< 1 << 32`, decision 0724 §9), where `@doc(n)` cannot be
    /// computed as `n >> 32` without consulting the run's cell map.
    fn has_cells(&self) -> bool {
        false
    }
    /// Cell-aware `@doc(n)` resolver for runs with dense cell node IDs (`< 1 << 32`, decision 0724 §9).
    /// Returns `(doc_key, range_lo, range_hi)` where every based cell in `[range_lo, range_hi)` belongs to `doc_key`
    /// (or `(-1, i64::MAX, i64::MIN)` when `v` is in no page), enabling O(1) inline range caching across chunk lanes.
    fn cell_doc(&self) -> Option<CellDocFn> {
        None
    }
    /// Upper bound on document keys present in dense cells (`None` when the run has no dense cells).
    fn cell_max_doc(&self) -> Option<i64> {
        self.has_cells().then_some(i64::MAX)
    }
    /// AD-018's per-chunk read records (`serving::note`).
    fn observe(&mut self, read: ReadSeen);
    fn count(&self) -> Arc<Counts>;
}

/// Cell-aware `@doc(n)` resolver returning `(doc_key, range_lo, range_hi)`.
pub type CellDocFn = Arc<dyn Fn(i64) -> (i64, i64, i64) + Send + Sync>;
