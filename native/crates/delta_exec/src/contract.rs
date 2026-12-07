//! The operator contract (decision 0736, B3; P§2, P§12 item 7, P§11.3; *0736: Operations* §6.1).
//!
//! Every stage of a run is a **delta operator** (`DeltaOp`): it takes a bistate for every input port, the demand on
//! its outputs and the cache its last run left, and writes its outputs' change and its asks of its inputs, reporting
//! its work (`Work`, P1). Its plain function (`run`) is its meaning: the **reference** (`reference`) runs it on both
//! sides and diffs, and every law is judged against that:
//!
//! - L1, the square: the output's change is the reference's;
//! - L2, a null start: from ∅, the output is ∅ → op(X);
//! - L3, the chain: through a chain of edits, each run's output is a cold run's on that run's inputs;
//! - L4, identity is free: with every input the identity, the output is the identity, the work is the checks alone,
//!   and the cache is returned unchanged;
//! - L5, the cache changes cost, never answers: a run whose cache was dropped gives the same output.
//!
//! Under demand (P§7.1), the harness checks D1 as well: demand restricts, never changes. A run under a want gives,
//! on each side, the full output restricted to that side's want, and no row the full output lacks. An operator may
//! produce more at its grain, which is over-demand. Asking for more (every output) changes nothing asked. The inputs
//! restricted to what the operator asks of them give the same wanted output. The instance keeps its want and its
//! requests as traces (`Instance::want`, `Instance::asks`): the demand in and the demand out of Figure 7.
//!
//! The operator's cache is an operator cache (`cache`): a block with P§11.3's header, handed to a run as `CacheW`,
//! whose header is marked open before the run's first write (`cache_open`) and committed with the state the run made
//! (`cache_commit`) by the driver (`Instance`); a run that writes nothing leaves it untouched. A cache read as ∅ (open,
//! or naming another state) gives `None`. The state it names is the digest of its operator's inputs, by content
//! (`Trace::digest`).
//!
//! An operator's outputs are traces it owns (`Instance::outs`), each run's change pushed into a δ runs block a port
//! (`Out`) and committed by `consolidate`. One harness (`harness`) checks every law of any `DeltaOp` over a chain of
//! edits.

use crate::cache::{CacheKey, OpCache};
#[cfg(any(test, feature = "test-hooks"))]
use std::marker::PhantomData;
use crate::dir::{BlockId, Directory};
use crate::files::BlobRows;
use crate::op::{Runner, Tiling};
use crate::trace::{RollUp, Trace};
use rerail_blocks::bistate::{Bistate, ColumnIndex, Read};
use rerail_blocks::layer::{ColType, Runs, RunsW, Shape, ShapeW};
use rerail_blocks::region::BlockPin;
use rerail_blocks::relation::View;
use rerail_delta_twins::cache as cache_twin;
#[cfg(any(test, feature = "test-hooks"))]
use std::collections::BTreeSet;

/// P1's counters: the rows an operator's run read, the probes it made and the rows it wrote, and each excess, named
/// (a fallback, a gate violated, levels' returning rows). An identity run's work is the checks alone: none of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Work {
    pub rows_read: u64,
    pub probes: u64,
    pub rows_written: u64,
    pub excess: Vec<(&'static str, u64)>,
}

impl std::ops::AddAssign for Work {
    fn add_assign(&mut self, w: Work) {
        self.rows_read += w.rows_read;
        self.probes += w.probes;
        self.rows_written += w.rows_written;
        for (name, n) in w.excess {
            match self.excess.iter_mut().find(|e| e.0 == name) {
                Some(e) => e.1 += n,
                None => self.excess.push((name, n)),
            }
        }
    }
}

impl Work {
    /// Whether it did nothing past the checks (L4).
    pub fn is_checks_only(&self) -> bool {
        *self == Work::default()
    }
}

/// One port: its name and the shape of the trace it carries.
pub struct Port {
    pub name: &'static str,
    pub shape: Shape,
}

/// An operator's ports, declared: the traces it reads, the program globals it reads as facts in (B§4), and the
/// traces it writes.
pub struct Ports {
    pub ins: Vec<Port>,
    pub globals: Vec<&'static str>,
    pub outs: Vec<Port>,
}

/// An operator's port set (P§12's `type Ports`): its ports, declared, and typed handles on them (`PortIn`,
/// `PortGlobal`, `PortOut`), so an operator reads and writes its own ports only: a handle of one port set is no
/// index of another's `In`, `At` or `Out`.
pub trait PortSet {
    /// Its input ports', globals' and output ports' counts.
    const INS: usize;
    const GLOBALS: usize;
    const OUTS: usize;
    /// Its ports: their names and shapes, `INS`, `GLOBALS` and `OUTS` of them.
    fn ports() -> Ports;
    /// The input ports it writes demand on (P§7.1's demand out, `Asks`): each is asked by key, its partition's, and
    /// the driver answers only what is asked. An input port not listed is wanted whole.
    const ASKED: &'static [usize] = &[];
    /// Whether it is a single-file wave (P§3): each output partition is made from its inputs' same partition alone, so
    /// its ports may carry ids local to a partition (`Shape::local`, L9). An operator across partitions carries none:
    /// what crosses holds symbols, content, paths and values.
    const PER_PARTITION: bool = false;
}

macro_rules! port_handle {
    ($(#[$m:meta])* $name:ident) => {
        $(#[$m])*
        pub struct $name<P>(usize, PhantomData<fn() -> P>);

        impl<P> $name<P> {
            pub const fn new(i: usize) -> Self {
                $name(i, PhantomData)
            }
            pub fn index(self) -> usize {
                self.0
            }
        }

        impl<P> Clone for $name<P> {
            fn clone(&self) -> Self {
                *self
            }
        }

        impl<P> Copy for $name<P> {}
    };
}

port_handle!(
    /// Input port `i` of port set `P`.
    PortIn
);
port_handle!(
    /// Global `i` of port set `P`.
    PortGlobal
);
port_handle!(
    /// Output port `i` of port set `P`.
    PortOut
);

/// Every output port of port set `P`, in order.
pub fn outs<P: PortSet>() -> impl Iterator<Item = PortOut<P>> {
    (0..P::OUTS).map(PortOut::new)
}

/// An operator's cache body (P§12's `type Cache`, `Cache<T>`'s `T`): what it keeps in its cache block, read through
/// its own type (`CacheW::body`). The block and its header are the operator cache's (`cache`); `()` keeps nothing.
pub trait CacheBody {
    type Read<'a>;
    fn read(bytes: &[u8]) -> Self::Read<'_>;
    /// The cache's facts by meaning (L4 compares them): its header's and its body's. A body of the cache's entries
    /// (orders, sizes, or none) has `cache_facts`'.
    fn facts(bytes: &[u8]) -> Vec<Vec<i64>> {
        crate::cache::entries_facts(bytes)
    }
}

impl CacheBody for () {
    type Read<'a> = ();
    fn read(_: &[u8]) -> Self::Read<'_> {}
}

/// A program global at one state (B§4's facts in: "only facts in which are program globals"): a block every level
/// shares, append-only (P§13: the atoms, a trace with no kills), read in place by the operator's operations; its
/// state is the count it holds, its content up to that count fixed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Global {
    pub block: BlockId,
    pub count: u64,
}

/// A global port between two states (`None`: a cold run).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlobalIn {
    pub block: BlockId,
    pub before: Option<u64>,
    pub after: u64,
}

impl GlobalIn {
    pub fn is_identity(&self) -> bool {
        self.before == Some(self.after)
    }

    fn side(&self, after: bool) -> Global {
        Global { block: self.block, count: if after { self.after } else { self.before.unwrap_or(0) } }
    }
}

/// What an operator's run reaches: the operations runner (every operation it runs, by the runner), the directory of
/// their blocks and the blobs (P§11: with traces, the two kinds of stored thing; a row names a blob by its id).
pub struct Cx<'c> {
    pub ops: &'c Runner,
    pub dir: &'c mut Directory,
    pub blobs: &'c BlobRows,
}

/// A bistate per input port of `P`, read where its layers lie, with the heads it is between (a frozen layer's block
/// id), and each global between two states. An operator whose work is all operations (`DeltaOp::READS_STATES`
/// false) is given no bistate: its inputs are not brought to the host, and it sizes its work by `changed`.
pub struct In<'t, P> {
    ports: Vec<Bistate<View<'t>>>,
    heads: Vec<(Option<BlockId>, Option<BlockId>)>,
    /// Each port's bound on its rows after (`Trace::bound`: the host's own record, AD-003 B1).
    bounds: Vec<usize>,
    /// Each port's bound on its rows gone and added between its heads, and the want's (`None`: no want):
    /// `Trace::changed_between`, the host's own record.
    changed: Vec<usize>,
    want_changed: Option<usize>,
    globals: Vec<GlobalIn>,
    want: WantIn,
    of: PhantomData<fn() -> P>,
}

impl<'t, P> In<'t, P> {
    /// Input port `p`'s bound on its rows after: the host's record of its trace (AD-003 B1), no read.
    pub fn bound(&self, p: PortIn<P>) -> usize {
        self.bounds[p.0]
    }

    /// The heads the want's bistate is between (`None`: every output wanted).
    pub fn want_heads(&self) -> WantIn {
        self.want
    }

    /// Input port `p`'s bound on its rows gone and added between its heads: the host's record, no read.
    pub fn changed(&self, p: PortIn<P>) -> usize {
        self.changed[p.0]
    }

    /// The want's bound on its rows gone and added (`None`: no want, every output wanted): the host's record.
    pub fn want_changed(&self) -> Option<usize> {
        self.want_changed
    }

    /// Input port `p`'s bistate (an operator that reads states on the host, `DeltaOp::READS_STATES`).
    pub fn port(&self, p: PortIn<P>) -> &Bistate<View<'t>> {
        self.ports.get(p.0).expect("a port's bistate: its operator reads states (DeltaOp::READS_STATES)")
    }

    /// The heads input port `p`'s bistate is between.
    pub fn heads(&self, p: PortIn<P>) -> (Option<BlockId>, Option<BlockId>) {
        self.heads[p.0]
    }

    /// Global `g` between the run's two states.
    pub fn global(&self, g: PortGlobal<P>) -> GlobalIn {
        self.globals[g.0]
    }

    /// Whether every input is the identity, by the layers' counts and the globals' (L4's check): the bistates'
    /// when they were read, else the host's record of the layers between the heads.
    pub fn is_identity(&self) -> bool {
        let ports = if self.ports.len() == self.changed.len() { self.ports.iter().all(|b| b.is_identity()) } else { self.changed.iter().all(|&c| c == 0) };
        ports && self.globals.iter().all(GlobalIn::is_identity)
    }
}

/// A state per input port of `P` and per global: the plain function's inputs.
pub struct At<'t, P> {
    ports: Vec<View<'t>>,
    heads: Vec<Option<BlockId>>,
    /// Each port's bound on its rows (`Trace::bound`, AD-003 B1).
    bounds: Vec<usize>,
    globals: Vec<Global>,
    of: PhantomData<fn() -> P>,
}

impl<'t, P> At<'t, P> {
    /// Input port `p`'s bound on its rows: the host's record of its trace (AD-003 B1), no read.
    pub fn bound(&self, p: PortIn<P>) -> usize {
        self.bounds[p.0]
    }

    /// Input port `p`'s state.
    pub fn port(&self, p: PortIn<P>) -> &View<'t> {
        &self.ports[p.0]
    }

    /// The head input port `p`'s state is at.
    pub fn head(&self, p: PortIn<P>) -> Option<BlockId> {
        self.heads[p.0]
    }

    /// Global `g` at its state.
    pub fn global(&self, g: PortGlobal<P>) -> Global {
        self.globals[g.0]
    }
}

/// A δ runs block a port (P§12's `LayerW` a port): the run's `(row, ±1)` pushed there, by host writers or by the
/// operations that take the block as a slot; and each port's kept state, the run's before (P§3: "the file's last
/// result is its output trace's before"), read where it lies.
pub struct Out<P> {
    runs: Vec<BlockId>,
    /// Each port's rows' shape: its trace's.
    shapes: Vec<ShapeW>,
    kept: Vec<Option<BlockId>>,
    /// Each port's bound on its kept rows (`Trace::bound`, AD-003 B1).
    kept_rows: Vec<usize>,
    of: PhantomData<fn() -> P>,
}

/// An operator's asks of its inputs (P§12's `asks`, P§7.1's demand out): a δ runs block per input port it asks of
/// (`PortSet::ASKED`), the change of its demand on that port, `(key, ±1)` (`asks_shape`): a key newly needed +1, one
/// no longer needed −1. The driver keeps them as the instance's requests traces (`Instance::asks`) and answers what
/// they hold.
pub struct Asks<P> {
    runs: Vec<Option<BlockId>>,
    of: PhantomData<fn() -> P>,
}

impl<P> Asks<P> {
    /// No asks: an operator run outside a driver that answers them (the reference's).
    pub fn none() -> Asks<P> {
        Asks { runs: Vec::new(), of: PhantomData }
    }

    /// Whether it asks of no port.
    pub fn is_empty(&self) -> bool {
        self.runs.iter().all(Option::is_none)
    }

    /// The runs block of its asks of input port `port`, for an operation to write in place: refused for a port its
    /// port set does not ask of.
    pub fn block(&self, port: PortIn<P>) -> Result<BlockId, String> {
        self.runs.get(port.0).copied().flatten().ok_or_else(|| format!("input port {} is not asked of (PortSet::ASKED)", port.0))
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// A writer of its asks of input port `port`, pinned to write while it lives: refused for a port its port set
    /// does not ask of.
    pub fn writer(&self, dir: &Directory, port: PortIn<P>) -> Result<Writer, String> {
        let r = self.runs.get(port.0).copied().flatten().ok_or_else(|| format!("input port {} is not asked of (PortSet::ASKED)", port.0))?;
        Ok(Writer { pin: dir.runs_pin(r, &asks_shape().encode()?, "an operator's asks")? })
    }
}

/// The want trace's rows (P§7.1's demand in; P§13: "Productions, demand: Trace (wanted relation, key)"): `(port,
/// key)`, output port `port` wanted at `key`, its partition's (a port with no partition is wanted whole by any row of
/// it). Keys are content and symbols, never node ids (P§7.2): a document's is its key from its path's hash, in 32
/// bits as every partition's is.
pub fn want_shape() -> Shape {
    Shape::run(vec![ColType::I32, ColType::I32], vec![1, 0], Some(1))
}

/// A want as its maker names it (P§7.1's demand in: `(port, key)` rows), without gathering it: each of its rows, once,
/// and whether it holds a row. `Instance::set_want` writes its change against the want trace into a runs block.
pub trait WantRows {
    fn each(&self, f: &mut dyn FnMut(usize, i64));
    fn holds(&self, port: usize, key: i64) -> bool;
}

/// A plan block of `rows` as the run's want (AD-003 A5): `(port, key)` rows, each +1.
pub fn want_plan(ops: &Runner, dir: &mut Directory, rows: &dyn WantRows) -> Result<crate::plan::Plan, String> {
    let mut given = Vec::new();
    rows.each(&mut |p, k| given.push((vec![p as i64, k], 1)));
    crate::plan::Plan::write(ops, dir, &[crate::plan::Section { tag: crate::plan::Tag::Want, shape: want_shape().encode()?, rows: &given }])
}

/// Every one of `ports` output ports wanted at `key` (a run's productions: every relation of one document).
#[derive(Clone, Copy, Debug)]
pub struct AtKey {
    pub ports: usize,
    pub key: i64,
}

impl WantRows for AtKey {
    fn each(&self, f: &mut dyn FnMut(usize, i64)) {
        (0..self.ports).for_each(|p| f(p, self.key));
    }

    fn holds(&self, port: usize, key: i64) -> bool {
        port < self.ports && key == self.key
    }
}

/// A test's want, a set of its rows.
#[cfg(any(test, feature = "test-hooks"))]
impl WantRows for BTreeSet<(usize, i64)> {
    fn each(&self, f: &mut dyn FnMut(usize, i64)) {
        self.iter().for_each(|&(p, k)| f(p, k));
    }

    fn holds(&self, port: usize, key: i64) -> bool {
        self.contains(&(port, key))
    }
}

/// An ask's rows on an input port (P§7.1's demand out): `(key)`, the port's partition key it needs.
pub fn asks_shape() -> Shape {
    Shape::run(vec![ColType::I32], vec![0], Some(0))
}

#[cfg(any(test, feature = "test-hooks"))]
/// Rows `rows` of output port `port` (its shape `shape`) restricted to `want` (P§7.1, D1): those whose partition key
/// is wanted on the port; a port with no partition, whole when any key of it is wanted.
pub fn restrict(rows: &BTreeSet<Vec<i64>>, port: usize, shape: &Shape, want: &BTreeSet<(usize, i64)>) -> BTreeSet<Vec<i64>> {
    match shape.partition {
        None if want.iter().any(|w| w.0 == port) => rows.clone(),
        None => BTreeSet::new(),
        Some(c) => rows.iter().filter(|r| want.contains(&(port, r[c as usize]))).cloned().collect(),
    }
}

impl<P> Out<P> {
    /// Output port `port`'s δ runs block.
    pub fn block(&self, port: PortOut<P>) -> BlockId {
        self.runs[port.0]
    }

    /// Output port `port`'s kept state: its trace's head before the run (`None`: ∅, as a cold run's and `run`'s are).
    pub fn kept(&self, port: PortOut<P>) -> Option<BlockId> {
        self.kept[port.0]
    }

    /// Port `port`'s bound on its kept rows: the host's record of its trace (AD-003 B1), no read.
    pub fn kept_rows(&self, port: PortOut<P>) -> usize {
        self.kept_rows[port.0]
    }

    /// Port `port`'s runs with room for `cap` rows: opened again at that room when it has less and nothing is pushed
    /// yet. An operator that knows the room its run needs (its cache's) asks for it before its first write, and the
    /// run does not outgrow its runs and run again.
    pub fn room(&mut self, dir: &mut Directory, port: PortOut<P>, cap: usize) -> Result<(), String> {
        let (port, r) = (port.0, self.runs[port.0]);
        // Nothing has begun it (AD-003 A4), and its room is the host's own note of it: nothing is read.
        if dir.begun(r) {
            return Err(format!("port {port}'s room asked after a write"));
        }
        if dir.noted(r) >= cap {
            return Ok(());
        }
        self.runs[port] = crate::trace::open_runs(dir, &self.shapes[port], cap);
        dir.release(r);
        Ok(())
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// A writer of port `port`, pinned to write while it lives.
    pub fn writer(&self, dir: &Directory, port: PortOut<P>) -> Result<Writer, String> {
        Ok(Writer { pin: dir.runs_pin(self.runs[port.0], &self.shapes[port.0], "an operator's output")? })
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// One output port's writer: pushes `(row, ±1)` into its runs block (tests' operators', AD-003 B5).
pub struct Writer {
    pin: BlockPin,
}

#[cfg(any(test, feature = "test-hooks"))]
impl Writer {
    /// Pushes `row` with `diff`: false past the block's room (counted; the driver runs the operator again at the
    /// size it needed).
    pub fn push(&self, row: &[i64], diff: i32) -> bool {
        RunsW::new(&self.pin).push(row, diff).is_some()
    }
}

/// A run's cache (P§12's `CacheW<T>`), its body `C`: read as ∅ unless it holds the state the run starts from; its
/// header marked open before the run's first write.
pub struct CacheW<C> {
    cache: OpCache,
    from: CacheKey,
    begun: bool,
    of: PhantomData<fn() -> C>,
}

impl<C: CacheBody> CacheW<C> {
    /// The cache `cache` for a run from state `from`.
    pub(crate) fn new(cache: OpCache, from: CacheKey) -> CacheW<C> {
        CacheW { cache, from, begun: false, of: PhantomData }
    }

    /// `f` of its body, read where it lies, when it holds the run's before (or this run has begun writing it):
    /// `None` when it reads as ∅ (a test operator's reading).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn body<R>(&self, cx: &Cx<'_>, f: impl FnOnce(C::Read<'_>) -> R) -> Result<Option<R>, String> {
        let Some(c) = self.read(cx)? else { return Ok(None) };
        let l = cx.dir.read("an operator's cache", &[c])?;
        Ok(Some(f(C::read(l.block(0)))))
    }

    /// The cache block to read, when it holds the run's before (or this run has begun writing it): `None` when it
    /// reads as ∅, open or naming another state (a test operator's reading).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn read(&self, cx: &Cx<'_>) -> Result<Option<BlockId>, String> {
        if self.begun {
            return Ok(Some(self.cache.0));
        }
        let holds = cache_twin::holds(cx.dir.read("cache", &[self.cache.0])?.block(0), self.from.digest(cx.dir)?);
        Ok(holds.then_some(self.cache.0))
    }

    /// The cache block to write: on the first write, its header marked open (`cache_open`), reset to ∅ when it did
    /// not hold the run's before.
    pub fn write(&mut self, cx: &mut Cx<'_>) -> Result<BlockId, String> {
        if !self.begun {
            self.cache.begin(cx.ops, cx.dir, &self.from)?;
            self.begun = true;
        }
        Ok(self.cache.0)
    }

    /// Whether the run wrote it.
    pub fn begun(&self) -> bool {
        self.begun
    }
}

/// A delta operator (P§12 item 7).
pub trait DeltaOp {
    /// Which traces it reads and writes, and which globals it reads (P§12's `type Ports`).
    type Ports: PortSet;
    /// What its cache keeps (P§12's `type Cache`).
    type Cache: CacheBody;

    /// Whether its delta reads its ports' and its want's states on the host (a test's operator, the contract's oracle).
    /// An operator whose work is all operations (L1) reads none: its inputs stay where they lie, and its delta is
    /// given no bistates (`want` `None`; `In::changed` and `In::want_changed` size its work).
    const READS_STATES: bool = true;

    /// Its name in the work ledger (`Directory::account`): its type's, unless it is a generic's instance (L1, a
    /// `FileGrain` of its reader), which names itself.
    const NAME: Option<&'static str> = None;

    /// Its ports: its port set's, unless its program asks more of their shapes (a join program's traces indexed by the
    /// patterns its chains probe, `wave::Cross`). Its input and output traces are made with these shapes.
    fn ports(&self) -> Ports {
        Self::Ports::ports()
    }

    /// The patterns' table its traces' folds read their sorted orders from, and each port's relation in it: a
    /// program's wave's (the *Priced Chain Orders* page, §5). Its output traces are made reading it (`Instance::new`),
    /// and a driver makes its input traces so (`in_patterns`). `None`: each trace folds to its own shape.
    fn patterns(&self) -> Option<Patterns> {
        None
    }

    /// L1: equal to `run` on both sides, diffed. P1: its work follows the deltas. `want` is the demand on its outputs
    /// (`None`: all of them); `asks` its demand on its inputs.
    fn delta(&self, cx: &mut Cx<'_>, ins: &In<'_, Self::Ports>, want: Option<&Bistate<View<'_>>>, cache: &mut CacheW<Self::Cache>, out: &mut Out<Self::Ports>, asks: &mut Asks<Self::Ports>) -> Result<Work, String>;

    /// The plain function: the reference path, and the tests' oracle.
    fn run(&self, cx: &mut Cx<'_>, ins: &At<'_, Self::Ports>, out: &mut Out<Self::Ports>) -> Result<(), String>;
}

/// An operator's patterns' table (a chain block) and each port's relation in it (`DeltaOp::patterns`; `None`, a port
/// whose trace folds to its own shape).
pub struct Patterns {
    pub table: BlockId,
    pub ins: Vec<Option<u32>>,
    pub outs: Vec<Option<u32>>,
}

/// Operator `op`'s input ports' patterns, a port each (`None`: its own shape): what its input traces are made reading.
pub fn in_patterns<O: DeltaOp>(op: &O) -> Vec<Option<(BlockId, u32)>> {
    op.patterns().map_or_else(|| vec![None; O::Ports::INS], |p| p.ins.iter().map(|s| s.map(|s| (p.table, s))).collect())
}

/// Operator `O`'s ports, declared, checked against its port set's counts.
fn ports_of<O: DeltaOp>(op: &O) -> Result<Ports, String> {
    let p = op.ports();
    if (p.ins.len(), p.globals.len(), p.outs.len()) != (O::Ports::INS, O::Ports::GLOBALS, O::Ports::OUTS) {
        return Err("a port set's ports are not its counts".into());
    }
    // L9, by the ports' column types: ids local to a partition stay in it.
    for (side, ports) in [("input", &p.ins), ("output", &p.outs)] {
        for port in ports.iter() {
            port.shape.encode().map_err(|e| format!("{side} port {}: {e}", port.name))?;
            if O::Ports::PER_PARTITION && port.shape.partition.is_none() {
                return Err(format!("{side} port {}: a single-file wave's ports are partitioned (P§3)", port.name));
            }
            if !O::Ports::PER_PARTITION && !port.shape.local.is_empty() {
                return Err(format!(
                    "L9: {side} port {} carries ids local to a partition (columns {:?}) through an operator across partitions: what crosses holds symbols, content, paths and values",
                    port.name, port.shape.local
                ));
            }
        }
    }
    Ok(p)
}

/// An input port's trace and the heads of the run's two states.
pub type InPort<'a> = (&'a Trace, Option<BlockId>, Option<BlockId>);

/// The state a cache names: its operator's inputs' states, by content, port by port (their heads' state digest words,
/// read where they lie, `CacheKey::digest`), then its want's (a cache made under one want reads as ∅
/// under another); and each global's count, the host's own part (an append-only block's content to its count is
/// fixed).
fn inputs_key(ports: &[Option<BlockId>], globals: &[Global], want: Option<Option<BlockId>>) -> CacheKey {
    let mut d = 0u64;
    for (i, g) in globals.iter().enumerate() {
        d = rerail_blocks::layer::mix(d ^ g.count.wrapping_add((ports.len() + i) as u64));
    }
    CacheKey { state: d, heads: ports.iter().copied().chain(want).collect() }
}

/// The room a port's runs block is first opened with; a run past it runs again at the size it needed.
const FIRST_RUNS: usize = 256;

/// The excess of a run whose steps read a relation's state by no key: those rows (`wave::CD_SCANNED_AT`; C8's no growth).
pub const SCANNED: &str = "rows read by no key";

/// The excess of a run that outgrew its runs: its attempts past the first.
pub const OUTGROWN: &str = "attempts past the first, the runs outgrown";

/// An operator's instance: its output traces and its cache, kept across its runs, and its two demand ports' traces
/// (P§7.1, Figure 7): the want on its outputs (demand in, `want_shape`) and its requests of each input it asks of
/// (demand out, the asks it wrote, `asks_shape`).
pub struct Instance {
    pub outs: Vec<Trace>,
    pub cache: OpCache,
    pub want: Trace,
    /// Its want's rows, as the host last gave them (`set_want`): none when resumed from a kept run.
    want_rows: Option<usize>,
    /// The want it last gave and the head that left (`set_want`): the host's own record.
    want_last: Option<WantGiven>,
    pub asks: Vec<Option<Trace>>,
}

/// The want an instance last gave, and the head that left (`Instance::set_want`).
type WantGiven = (Option<BlockId>, Vec<(usize, i64)>);

/// The want a run is under: its want trace between two heads (`Instance::set_want`), or `None`, every output wanted.
pub type WantIn = Option<(Option<BlockId>, Option<BlockId>)>;

impl Instance {
    pub fn new<O: DeltaOp>(op: &O, dir: &mut Directory) -> Result<Instance, String> {
        let ports = ports_of(op)?;
        let mut outs: Vec<Trace> = ports.outs.iter().map(|p| Trace::new(&p.shape)).collect::<Result<_, _>>()?;
        if let Some(p) = op.patterns() {
            for (t, s) in outs.iter_mut().zip(&p.outs) {
                if let Some(s) = *s {
                    t.set_patterns(p.table, s);
                }
            }
        }
        // A requests trace is read as a chain, as the want is: the document set reads its change since it last let
        // documents go (`DocSet::forget_unasked`); rolled up at a run's end (`roll_up_asks`).
        let asks = (0..ports.ins.len()).map(|p| O::Ports::ASKED.contains(&p).then(|| Trace::new(&asks_shape()).map(|t| t.with_roll_up(RollUp::Never))).transpose()).collect::<Result<_, _>>()?;
        Ok(Instance { outs, cache: OpCache::new(dir), want: Self::want_trace()?, want_rows: Some(0), want_last: None, asks })
    }

    /// The want trace: no roll-up while a run reads it (its before is a layer in its chain); rolled up at the run's end
    /// (`roll_up_want`).
    fn want_trace() -> Result<Trace, String> {
        Ok(Trace::new(&want_shape())?.with_roll_up(RollUp::Never))
    }

    /// Its want's folds due (a run's end: its before is no longer read; `Trace::roll_up_run`). A fold is the same
    /// state at a new head: the record of the rows it last gave follows it, so an unchanged want still cuts off.
    pub fn roll_up_want(&mut self, cx: &mut Cx<'_>) -> Result<(), String> {
        let was = self.want.head();
        self.want.roll_up_run(cx.ops, cx.dir, Tiling::WHOLE)?;
        if let Some(w) = self.want_last.as_mut().filter(|w| w.0 == was) {
            w.0 = self.want.head();
        }
        Ok(())
    }

    /// Its requests traces' folds due: a run's end.
    pub fn roll_up_asks(&mut self, cx: &mut Cx<'_>) -> Result<(), String> {
        for t in self.asks.iter_mut().flatten() {
            t.roll_up_run(cx.ops, cx.dir, Tiling::WHOLE)?;
        }
        Ok(())
    }

    /// The instance with its traces' layers placed at `place` (`dir::PLACE_KEPT`: they last across processes), at a
    /// kept run's heads (`[]`, `None`: none). Its cache is in memory: a new process's is ∅ (L5).
    pub fn resumed(mut self, place: u32, outs: &[Option<BlockId>], want: Option<BlockId>, asks: &[Option<BlockId>]) -> Instance {
        self.outs = std::mem::take(&mut self.outs).into_iter().enumerate().map(|(k, t)| t.resumed(place, outs.get(k).copied().flatten())).collect();
        self.want = std::mem::replace(&mut self.want, Self::want_trace().expect("the want's shape")).resumed(place, want);
        self.want_rows = if want.is_some() { None } else { Some(0) };
        self.want_last = None;
        self.asks = std::mem::take(&mut self.asks).into_iter().enumerate().map(|(p, t)| t.map(|t| t.resumed(place, asks.get(p).copied().flatten()))).collect();
        self
    }

    /// Output `o` read by a later operator as a chain (a pipeline's wire, L6): no roll-up while a run reads it, for its
    /// reader's before is a layer of its chain; rolled up at the run's end (`roll_up_outs`), as the document set's tape
    /// is under L1.
    pub fn read_as_chain(&mut self, o: usize) {
        self.outs[o].set_roll_up(RollUp::Never);
    }

    /// A run's end, for the outputs read as chains: each one's layers since `since` (its head at the run's start)
    /// rolled up, then the geometric policy below (`Trace::roll_up_run`).
    pub fn roll_up_outs(&mut self, cx: &mut Cx<'_>, chained: &[usize]) -> Result<(), String> {
        for &o in chained {
            self.outs[o].roll_up_run(cx.ops, cx.dir, Tiling::WHOLE)?;
        }
        Ok(())
    }

    /// Its outputs' heads.
    pub fn heads(&self) -> Vec<Option<BlockId>> {
        self.outs.iter().map(Trace::head).collect()
    }

    /// Its requests traces' heads, a port each (`None` for a port it does not ask of, and for one asked nothing yet).
    pub fn ask_heads(&self) -> Vec<Option<BlockId>> {
        self.asks.iter().map(|t| t.as_ref().and_then(Trace::head)).collect()
    }

    /// Its requests trace of input port `p` (`None`: it asks nothing of it): the keys it asks now, `(key)`, read where
    /// its state lies.
    pub fn asks_of(&self, p: usize) -> Option<&Trace> {
        self.asks.get(p).and_then(Option::as_ref)
    }

    /// Its want moved to `rows` (`(port, key)`): the rows entered as the want of a plan block of their own (AD-003 A5),
    /// then `set_want_planned`.
    /// The rows the same as it last gave, at the head it left: the identity, nothing launched (the host's own record of
    /// its own input).
    pub fn set_want(&mut self, cx: &mut Cx<'_>, rows: &dyn WantRows) -> Result<(Option<BlockId>, Option<BlockId>), String> {
        let mut given = Vec::new();
        rows.each(&mut |p, k| given.push((p, k)));
        if let Some((h, last)) = &self.want_last
            && *h == self.want.head()
            && *last == given
        {
            return Ok((*h, *h));
        }
        let plan = want_plan(cx.ops, cx.dir, rows)?;
        let set = self.set_want_planned(cx, &plan);
        plan.release(cx.dir);
        if let Ok((_, after)) = &set {
            self.want_last = Some((*after, given));
        }
        set
    }

    /// Its want moved to the plan's want (B6): its change is `replace_rows`' over the whole want given, an anti step of
    /// each side against the other (a given row the want lacks comes, a row of the want no given row is goes), written
    /// on the device into a layer of the want trace. The host reads no row: the heads the run's want is between.
    pub fn set_want_planned(&mut self, cx: &mut Cx<'_>, plan: &crate::plan::Plan) -> Result<(Option<BlockId>, Option<BlockId>), String> {
        use crate::plan::Tag;
        let before = self.want.head();
        let given = plan.at(Tag::Want).ok_or("a plan without the run's want")?;
        // Its room: every given row come and every row of the want gone, at most (the host's own counts: it gave both;
        // a want resumed from a kept run has its rows counted where they lie).
        let held = match self.want_rows {
            Some(n) => n,
            None => self.want.bound(cx.dir),
        };
        let runs = self.want.try_open(cx.dir, (plan.rows(Tag::Want) + held).max(1))?;
        let arity = self.want.shape().arity();
        if let Err(e) = crate::semi::replace_given(cx.ops, cx.dir, before, arity, arity, given, true, runs) {
            cx.dir.release(runs);
            return Err(e);
        }
        self.want.push(cx.ops, cx.dir, runs, Tiling::WHOLE)?;
        self.want_rows = Some(plan.rows(Tag::Want));
        Ok((before, self.want.head()))
    }

    /// Empties its outputs, want and requests (a cold run's start).
    pub fn clear(&mut self, dir: &mut Directory) {
        self.outs.iter_mut().for_each(|t| t.clear(dir));
        self.want.clear(dir);
        self.want_rows = Some(0);
        self.want_last = None;
        self.asks.iter_mut().flatten().for_each(|t| t.clear(dir));
    }

    /// Drops its cache: a new one, ∅ (L5: always correct).
    pub fn drop_cache(&mut self, dir: &mut Directory) {
        let old = self.cache;
        self.cache = OpCache::new(dir);
        dir.release(old.0);
    }

    #[cfg(any(test, feature = "test-hooks"))]
    /// A run over `ins` that opened its cache for their before and stopped before its commit: the cache left open
    /// (L5, P§11.3), read as ∅ by the next run.
    pub fn leave_cache_open(&mut self, cx: &mut Cx<'_>, ins: &[InPort<'_>], globals: &[GlobalIn], want: WantIn) -> Result<(), String> {
        let befores: Vec<Option<BlockId>> = ins.iter().map(|p| p.1).collect();
        let gb: Vec<Global> = globals.iter().map(|g| g.side(false)).collect();
        self.cache.begin(cx.ops, cx.dir, &inputs_key(&befores, &gb, want.map(|w| w.0)))
    }

    /// One run of `op` over `ins`, each input port's trace between two heads, under `want` (its want trace between two
    /// heads; `None`: every output wanted): its outputs' change pushed into a runs block a port and its asks' change a
    /// runs block an asked port, each then pushed as its trace's delta (one holding no pair is not: the trace stays
    /// where it was; AD-004), and the cache committed with the state the run made when the run wrote it. A run whose runs outgrew their room runs
    /// again at the size they needed, from a cache read as ∅ (its first attempt's writes may be half done).
    pub fn step<O: DeltaOp>(&mut self, op: &O, cx: &mut Cx<'_>, ins: &[InPort<'_>], globals: &[GlobalIn], want: WantIn) -> Result<Work, String> {
        let befores: Vec<Option<BlockId>> = ins.iter().map(|p| p.1).collect();
        let afters: Vec<Option<BlockId>> = ins.iter().map(|p| p.2).collect();
        let (gb, ga): (Vec<Global>, Vec<Global>) = (globals.iter().map(|g| g.side(false)).collect(), globals.iter().map(|g| g.side(true)).collect());
        let from = inputs_key(&befores, &gb, want.map(|w| w.0));
        let to = inputs_key(&afters, &ga, want.map(|w| w.1));
        let mut cap = vec![FIRST_RUNS; self.outs.len()];
        let mut ask_cap = vec![FIRST_RUNS; self.asks.len()];
        let mut again = 0;
        // The validation mode, for an operator declared per partition (L9): the outputs' befores held as a reader holds
        // them (`Trace::hold`: no fold reaches below them), to read each output's change against its inputs' after.
        let l9 = cx.dir.validating() && <O::Ports as PortSet>::PER_PARTITION;
        let outs_before = self.heads();
        if l9 {
            self.outs.iter_mut().zip(&outs_before).for_each(|(t, b)| t.hold(*b));
        }
        loop {
            let runs: Vec<BlockId> = self.outs.iter().zip(&cap).map(|(t, &c)| t.try_open(cx.dir, c)).collect::<Result<_, _>>()?;
            let mut out = Out::<O::Ports> { runs, shapes: self.outs.iter().map(|t| *t.shape()).collect(), kept: self.heads(), kept_rows: self.outs.iter().map(|t| t.bound(cx.dir)).collect(), of: PhantomData };
            let mut asks = Asks::<O::Ports> { runs: self.asks.iter().zip(&ask_cap).map(|(t, &c)| t.as_ref().map(|t| t.try_open(cx.dir, c)).transpose()).collect::<Result<_, _>>()?, of: PhantomData };
            let release = |dir: &mut Directory, out: &Out<O::Ports>, asks: &Asks<O::Ports>| out.runs.iter().chain(asks.runs.iter().flatten()).for_each(|&r| dir.release(r));
            // After an attempt that outgrew its runs, a cache it wrote is open: it reads as ∅, and its first write
            // resets it.
            let mut cache = CacheW::<O::Cache>::new(self.cache, from.clone());
            // The validation mode: the operator's own reads of its ports' states and its want's (the host's), counted
            // apart from its launches' (each launch accounts its own).
            let host_reads = std::sync::atomic::AtomicU64::new(0);
            let validating = cx.dir.validating();
            let work = {
                let wanted = want.map_or(Vec::new(), |(b, a)| [b, a].into_iter().flatten().collect());
                let heads: Vec<BlockId> = ins.iter().flat_map(|p| [p.1, p.2]).flatten().chain(wanted).collect();
                // An operator whose work is all operations reads no state on the host: its inputs stay where they lie.
                let l = if O::READS_STATES { Some(cx.dir.read("an operator's inputs", &heads)?) } else { None };
                let table = l.as_ref().map(|l| if validating { l.table().counting(&host_reads) } else { l.table() });
                let mut ports = Vec::with_capacity(ins.len());
                let mut w = None;
                if let Some(table) = &table {
                    for (t, b, a) in ins {
                        let after = t.state(table, *a)?;
                        ports.push(match b {
                            None => Bistate::cold(after),
                            Some(_) => Bistate::new(t.state(table, *b)?, after),
                        });
                    }
                    w = match want {
                        None => None,
                        Some((None, a)) => Some(Bistate::cold(self.want.state(table, a)?)),
                        Some((b, a)) => Some(Bistate::new(self.want.state(table, b)?, self.want.state(table, a)?)),
                    };
                }
                let changed = ins.iter().map(|(t, b, a)| t.changed_between(cx.dir, *b, *a)).collect();
                let want_changed = want.map(|(b, a)| self.want.changed_between(cx.dir, b, a));
                let input = In { ports, heads: ins.iter().map(|p| (p.1, p.2)).collect(), bounds: ins.iter().map(|p| p.0.bound(cx.dir)).collect(), changed, want_changed, globals: globals.to_vec(), want, of: PhantomData };
                op.delta(cx, &input, w.as_ref(), &mut cache, &mut out, &mut asks)
            };
            let work = match work {
                Ok(w) => w,
                Err(e) => {
                    release(cx.dir, &out, &asks);
                    return Err(e);
                }
            };
            if validating {
                cx.dir.account(op_name::<O>(), "host", crate::dir::Turn { first: again == 0, items: 1, reads: host_reads.load(std::sync::atomic::Ordering::Relaxed), ..Default::default() });
            }
            // The rows its launches' checks counted once they were done (AD-002). An attempt run again counts none of
            // its own.
            let (late_read, late_written) = cx.dir.take_late();
            // Every output and ask pushed as its runs lie (AD-004: no commit; no room check on the host); a runs block
            // that outgrew its room comes back from its counters with the room its writers needed,
            // and the step runs again at that room.
            let answered: u64 = self.outs.iter().map(Trace::answered).sum();
            enum Port {
                Out(usize),
                Ask(usize),
            }
            let mut ports: Vec<Port> = Vec::new();
            let mut items = Vec::new();
            for (k, (t, &r)) in self.outs.iter_mut().zip(&out.runs).enumerate() {
                items.push((t, r));
                ports.push(Port::Out(k));
            }
            for (p, (t, r)) in self.asks.iter_mut().zip(&asks.runs).enumerate() {
                if let (Some(t), Some(r)) = (t.as_mut(), *r) {
                    items.push((t, r));
                    ports.push(Port::Ask(p));
                }
            }
            if let Err(rooms) = Trace::push_wide(cx.ops, cx.dir, &mut items, Tiling::WHOLE)? {
                for (i, room) in rooms {
                    match ports[i] {
                        Port::Out(k) => cap[k] = room,
                        Port::Ask(p) => ask_cap[p] = room,
                    }
                }
                again += 1;
                continue;
            }
            if cache.begun() {
                self.cache.commit(cx.ops, cx.dir, &to)?;
            }
            if l9 {
                let checked = self.changed_within(cx.dir, ins, want, &outs_before);
                self.outs.iter_mut().zip(&outs_before).for_each(|(t, b)| t.let_go(*b));
                checked?;
            }
            let mut work = work;
            work.rows_read += late_read;
            work.rows_written += late_written;
            // The pairs its outputs' pushes took, their counters' (the producing operation's count, not the host's).
            work.rows_written += self.outs.iter().map(Trace::answered).sum::<u64>() - answered;
            if again > 0 {
                work.excess.push((OUTGROWN, again));
            }
            return Ok(work);
        }
    }
}

/// An operator's name in the validation mode's ledger: its type's, without its path.
fn op_name<O: DeltaOp>() -> &'static str {
    // The type's own name: its path and its generic arguments cut (`L1<rerail::…::Schema>` is `L1`, not `Schema>`).
    let n = std::any::type_name::<O>();
    O::NAME.unwrap_or_else(|| {
        let n = n.split('<').next().unwrap_or(n);
        n.rsplit("::").next().unwrap_or(n)
    })
}

impl Instance {
    /// L9, checked in the validation mode: a per-partition operator's step changed, in every output, only partitions
    /// its inputs' change or its demand's change names (the want's rows' keys, column 1). A cold input changes every
    /// partition: nothing to check. Refused, naming the output and the partitions, where it breaks.
    fn changed_within(&self, dir: &Directory, ins: &[InPort<'_>], want: WantIn, outs_before: &[Option<BlockId>]) -> Result<(), String> {
        if ins.iter().any(|p| p.1.is_none()) {
            return Ok(());
        }
        let mut parts = BTreeSet::new();
        {
            let wanted = want.map_or(Vec::new(), |(b, a)| [b, a].into_iter().flatten().collect());
            let heads: Vec<BlockId> = ins.iter().flat_map(|p| [p.1, p.2]).flatten().chain(wanted).collect();
            let l = dir.read("L9's inputs", &heads)?;
            let table = l.table();
            for (t, b, a) in ins {
                Bistate::new(t.state(&table, *b)?, t.state(&table, *a)?).changed_parts(&mut |p| {
                    parts.insert(p);
                });
            }
            if let Some((b, a)) = want {
                let w = match b {
                    None => Bistate::cold(self.want.state(&table, a)?),
                    Some(_) => Bistate::new(self.want.state(&table, b)?, self.want.state(&table, a)?),
                };
                let key = ColumnIndex::new(1);
                parts.extend(w.added().map(|id| Read::get(w.after(), id, key)));
                if let Some(s) = w.before() {
                    parts.extend(w.gone().map(|id| Read::get(s, id, key)));
                }
            }
        }
        for (k, (t, before)) in self.outs.iter().zip(outs_before).enumerate() {
            let l = t.read(dir, &[*before, t.head()])?;
            let table = l.table();
            let mut beyond = Vec::new();
            t.change(&table, *before, t.head())?.changed_parts(&mut |p| {
                if !parts.contains(&p) {
                    beyond.push(p);
                }
            });
            if !beyond.is_empty() {
                return Err(format!("L9: output {k} changed in partitions {beyond:?}, which neither its inputs' change nor its demand's names ({parts:?})"));
            }
        }
        Ok(())
    }
}

/// The oracle's rows of a port (F1, by meaning): its trace's state at `head`, read where it lies, gathered as a set to
/// compare with the plain function's. Tests and the law harness only: no product build has it.
#[cfg(any(test, feature = "test-hooks"))]
pub fn oracle_rows(dir: &Directory, t: &Trace, head: Option<BlockId>) -> Result<BTreeSet<Vec<i64>>, String> {
    // A recursive relation's rows by their keys: its level (0364) is the run's own, a derivation from below, which a
    // delta and a cold run may give differently. `levelled_rows` reads them whole.
    let key = t.shape().arity() - usize::from(t.shape().level_col().is_some());
    Ok(levelled_rows(dir, t, head)?.into_iter().map(|mut r| {
        r.truncate(key);
        r
    }).collect())
}

/// A trace's live rows at `head`, every column read, a recursive relation's level among them.
pub fn levelled_rows(dir: &Directory, t: &Trace, head: Option<BlockId>) -> Result<BTreeSet<Vec<i64>>, String> {
    t.reading(dir, head, |s| s.live_ids().map(|id| ColumnIndex::all(Read::arity(s)).map(|c| Read::get(s, id, c)).collect()).collect())
}

#[cfg(any(test, feature = "test-hooks"))]
/// A port's change, by its rows (the oracle's form).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Change {
    pub added: BTreeSet<Vec<i64>>,
    pub gone: BTreeSet<Vec<i64>>,
}

#[cfg(any(test, feature = "test-hooks"))]
/// The plain function's output on the inputs' states `heads`: `run` into fresh output traces, pushed, read (a
/// recursive relation's by key: `oracle_rows`).
pub fn apply<O: DeltaOp>(op: &O, cx: &mut Cx<'_>, ins: &[(&Trace, Option<BlockId>)], globals: &[Global]) -> Result<Vec<BTreeSet<Vec<i64>>>, String> {
    apply_read(op, cx, ins, globals, oracle_rows)
}

#[cfg(any(test, feature = "test-hooks"))]
/// `apply`, its outputs read whole (`levelled_rows`: a recursive relation's levels among its columns).
pub fn apply_whole<O: DeltaOp>(op: &O, cx: &mut Cx<'_>, ins: &[(&Trace, Option<BlockId>)], globals: &[Global]) -> Result<Vec<BTreeSet<Vec<i64>>>, String> {
    apply_read(op, cx, ins, globals, levelled_rows)
}

#[cfg(any(test, feature = "test-hooks"))]
type ReadRows = fn(&Directory, &Trace, Option<BlockId>) -> Result<BTreeSet<Vec<i64>>, String>;

#[cfg(any(test, feature = "test-hooks"))]
fn apply_read<O: DeltaOp>(op: &O, cx: &mut Cx<'_>, ins: &[(&Trace, Option<BlockId>)], globals: &[Global], read: ReadRows) -> Result<Vec<BTreeSet<Vec<i64>>>, String> {
    let ports = ports_of(op)?;
    let mut outs: Vec<Trace> = ports.outs.iter().map(|p| Trace::new(&p.shape).map(|t| t.with_roll_up(RollUp::Never))).collect::<Result<_, _>>()?;
    let mut cap = vec![FIRST_RUNS; outs.len()];
    loop {
        let runs: Vec<BlockId> = outs.iter().zip(&cap).map(|(t, &c)| t.try_open(cx.dir, c)).collect::<Result<_, _>>()?;
        let mut out = Out::<O::Ports> { runs, shapes: outs.iter().map(|t| *t.shape()).collect(), kept: vec![None; outs.len()], kept_rows: vec![0; outs.len()], of: PhantomData };
        {
            let heads: Vec<BlockId> = ins.iter().filter_map(|p| p.1).collect();
            let l = cx.dir.read("the reference's inputs", &heads)?;
            let table = l.table();
            let views = ins.iter().map(|(t, h)| t.state(&table, *h)).collect::<Result<Vec<_>, _>>()?;
            op.run(cx, &At { ports: views, heads: ins.iter().map(|p| p.1).collect(), bounds: ins.iter().map(|p| p.0.bound(cx.dir)).collect(), globals: globals.to_vec(), of: PhantomData }, &mut out)?;
        }
        let mut over = false;
        // A port's runs nothing began hold no pair (AD-003 A4).
        for (k, &r) in out.runs.iter().enumerate().filter(|(_, r)| cx.dir.begun(**r)) {
            let l = cx.dir.read("the reference's output", &[r])?;
            let rr = Runs::new(l.block(0));
            if rr.needed() > 0 {
                cap[k] = rr.len() + rr.needed();
                over = true;
            }
        }
        if over {
            out.runs.iter().for_each(|&r| cx.dir.release(r));
            continue;
        }
        let mut rows = Vec::with_capacity(outs.len());
        for (t, &r) in outs.iter_mut().zip(&out.runs) {
            let head = t.push(cx.ops, cx.dir, r, Tiling::WHOLE)?;
            rows.push(read(cx.dir, t, head)?);
        }
        return Ok(rows);
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// The generic reference (P§2, Figure 4): the plain function run on the inputs' before side and on their after side,
/// and the two diffed, port by port.
pub fn reference<O: DeltaOp>(op: &O, cx: &mut Cx<'_>, ins: &[InPort<'_>], globals: &[GlobalIn]) -> Result<Vec<Change>, String> {
    let befores: Vec<(&Trace, Option<BlockId>)> = ins.iter().map(|p| (p.0, p.1)).collect();
    let afters: Vec<(&Trace, Option<BlockId>)> = ins.iter().map(|p| (p.0, p.2)).collect();
    let (gb, ga): (Vec<Global>, Vec<Global>) = (globals.iter().map(|g| g.side(false)).collect(), globals.iter().map(|g| g.side(true)).collect());
    let (b, a) = (apply(op, cx, &befores, &gb)?, apply(op, cx, &afters, &ga)?);
    Ok(b.iter().zip(&a).map(|(b, a)| Change { added: a.difference(b).cloned().collect(), gone: b.difference(a).cloned().collect() }).collect())
}

#[cfg(any(test, feature = "test-hooks"))]
/// A law the harness found broken: which, at which step of the chain, and how.
#[derive(Debug)]
pub struct Broken {
    pub law: &'static str,
    pub step: usize,
    pub what: String,
}

#[cfg(any(test, feature = "test-hooks"))]
/// One edit chain: for each step, each input port's `(row, ±1)` pairs, a set change of the port's state (an empty one
/// leaves the port's state where it was: the identity).
pub type Chain = Vec<Vec<Vec<(Vec<i64>, i32)>>>;

#[cfg(any(test, feature = "test-hooks"))]
/// Checks every law of `op` over `chain` (P§12's "one test harness for every operator"): each step run by a threaded
/// instance (its cache carried), by an instance whose cache is dropped at step `drop_at`, and cold, by a fresh
/// instance from ∅; each against the reference. In order, a step's checks are L2 (the cold run is ∅ → op(X)), L1 (the
/// threaded run's change is the reference's), L4 (with every input the identity: the output too, the work the checks
/// alone, the cache unchanged), L5 (the run whose cache was dropped gives the threaded run's output) and L3 (the
/// threaded run's output is the cold run's). The first that fails is returned.
pub fn harness<O: DeltaOp>(op: &O, chain: &Chain, drop_at: usize) -> Result<(), Broken> {
    harness_under(op, chain, drop_at, None)
}

#[cfg(any(test, feature = "test-hooks"))]
/// `harness` under `wants` (a want a state of the chain, the first the state before it): D1 checked at each step
/// (`harness_on`).
pub fn harness_under<O: DeltaOp>(op: &O, chain: &Chain, drop_at: usize, wants: Option<&Wants>) -> Result<(), Broken> {
    let setup = |e: String| Broken { law: "setup", step: 0, what: e };
    let mut bench = Bench::new().map_err(setup)?;
    let (mut ins, heads) = inputs(op, &mut bench, chain).map_err(setup)?;
    let globals = vec![Vec::new(); heads.len()];
    harness_on(op, &mut bench, &mut ins, &heads, &globals, drop_at, wants)
}

#[cfg(any(test, feature = "test-hooks"))]
/// L7's work, for an operator declared per partition: each input port `parts` partitions of `rows` rows
/// (`row(port, partition, i)`), stepped cold, then an edit of partition 0 alone (each port's row 0 gone and a row
/// `rows` added) stepped in the validation mode: that step's ledger, the operator's own reads (`host`) among it.
/// Compared across `parts` (`laws::work_grows`), an edit's work does not grow with the partitions it leaves alone.
pub fn partition_work<O: DeltaOp>(op: &O, parts: i64, rows: u64, row: &dyn Fn(usize, i64, u64) -> Vec<i64>) -> Result<Vec<crate::dir::PhaseWork>, String> {
    partition_work_on(&mut Bench::new()?, op, parts, rows, row)
}

#[cfg(any(test, feature = "test-hooks"))]
/// `partition_work` on `bench` (a device's runner, a mixed one).
pub fn partition_work_on<O: DeltaOp>(bench: &mut Bench, op: &O, parts: i64, rows: u64, row: &dyn Fn(usize, i64, u64) -> Vec<i64>) -> Result<Vec<crate::dir::PhaseWork>, String> {
    if !<O::Ports as PortSet>::PER_PARTITION {
        return Err("L7's work is of an operator declared per partition".into());
    }
    let shapes: Vec<Shape> = ports_of(op)?.ins.into_iter().map(|p| p.shape).collect();
    let cold: Vec<Vec<(Vec<i64>, i32)>> = (0..shapes.len()).map(|p| (0..parts).flat_map(|q| (0..rows).map(move |i| (row(p, q, i), 1))).collect()).collect();
    let edit: Vec<Vec<(Vec<i64>, i32)>> = (0..shapes.len()).map(|p| vec![(row(p, 0, 0), -1), (row(p, 0, rows), 1)]).collect();
    let (ins, heads) = inputs_of(bench, &shapes, &vec![cold, edit])?;
    let mut inst = Instance::new(op, &mut bench.dir)?;
    let between = |a: usize, b: usize| -> Vec<InPort<'_>> { ins.iter().enumerate().map(|(p, t)| (t, heads[a][p], heads[b][p])).collect() };
    inst.step(op, &mut bench.cx(), &between(0, 1), &[], None)?;
    bench.dir.take_work();
    bench.dir.validate(true);
    let stepped = inst.step(op, &mut bench.cx(), &between(1, 2), &[], None);
    bench.dir.validate(false);
    stepped?;
    Ok(bench.dir.take_work())
}

#[cfg(any(test, feature = "test-hooks"))]
/// Where an input port of a pipeline's stage reads: an input of the pipeline, or output `.1` of an earlier stage `.0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    Input(usize),
    Stage(usize, usize),
}

#[cfg(any(test, feature = "test-hooks"))]
/// A pipeline's stage: an operator and its instance, its port set's type erased, so stages of any operators wire into
/// one pipeline (`pipeline_laws`), its globals the pipeline's.
pub trait Stage {
    fn ports(&self) -> Result<Ports, String>;
    /// The instance's step over its input ports and its globals.
    fn step(&mut self, cx: &mut Cx<'_>, ins: &[InPort<'_>], globals: &[GlobalIn]) -> Result<Work, String>;
    fn instance(&self) -> &Instance;
    fn instance_mut(&mut self) -> &mut Instance;
    /// The plain function on its inputs' states and its globals', its outputs read whole (`apply_whole`).
    fn apply(&self, cx: &mut Cx<'_>, ins: &[(&Trace, Option<BlockId>)], globals: &[Global]) -> Result<Vec<BTreeSet<Vec<i64>>>, String>;
}

#[cfg(any(test, feature = "test-hooks"))]
/// Operator `op` as a pipeline's stage, its instance from ∅.
pub struct Staged<'o, O: DeltaOp> {
    pub op: &'o O,
    pub inst: Instance,
}

#[cfg(any(test, feature = "test-hooks"))]
impl<'o, O: DeltaOp> Staged<'o, O> {
    pub fn new(op: &'o O, dir: &mut Directory) -> Result<Staged<'o, O>, String> {
        Ok(Staged { op, inst: Instance::new(op, dir)? })
    }
}

#[cfg(any(test, feature = "test-hooks"))]
impl<O: DeltaOp> Stage for Staged<'_, O> {
    fn ports(&self) -> Result<Ports, String> {
        ports_of(self.op)
    }

    fn step(&mut self, cx: &mut Cx<'_>, ins: &[InPort<'_>], globals: &[GlobalIn]) -> Result<Work, String> {
        self.inst.step(self.op, cx, ins, globals, None)
    }

    fn instance(&self) -> &Instance {
        &self.inst
    }

    fn instance_mut(&mut self) -> &mut Instance {
        &mut self.inst
    }

    fn apply(&self, cx: &mut Cx<'_>, ins: &[(&Trace, Option<BlockId>)], globals: &[Global]) -> Result<Vec<BTreeSet<Vec<i64>>>, String> {
        apply_whole(self.op, cx, ins, globals)
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// What a pipeline's run saw: its states stepped, and its stages' cutoffs (a step of a stage whose every input was
/// the identity).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Piped {
    pub steps: usize,
    pub cutoffs: usize,
}

#[cfg(any(test, feature = "test-hooks"))]
/// L6 over any wiring of operators: `stages`, in an order where each reads only the pipeline's inputs `feed` and
/// earlier stages (its ports wired by `wires`) and the pipeline's globals `gwires` names (at each state, `globals`'),
/// stepped state by state of `feed` (the first state ∅, each next one's change fed as its step runs), each stage's
/// step over its sources' change. At every state
/// each stage's output is the composed function's: its plain function on its sources' composed outputs, the pipeline
/// run cold from the inputs. A stage whose every input and global is the identity cuts off (L4 of the next): checks
/// only, no launch, its output where it was. The first breach is returned.
#[allow(clippy::too_many_arguments)]
pub fn pipeline_laws(bench: &mut Bench, feed: &mut Feed<'_>, globals: &[Vec<Global>], stages: &mut [Box<dyn Stage + '_>], wires: &[Vec<Wire>], gwires: &[Vec<usize>]) -> Result<Piped, Broken> {
    pipeline_laws_with(bench, feed, globals, stages, wires, gwires, &mut |_, _, _, _| Ok(()), &mut |_, _, _| Ok(()))
}

#[cfg(any(test, feature = "test-hooks"))]
/// A stage's step at a state: its work, its launches, in the validation mode its phases' ledger (`take_work`), and
/// where the turn log is on its turns (`dir::take_turns`).
pub type StageStep = (Work, u64, Vec<crate::dir::PhaseWork>, Vec<crate::dir::TurnWork>);

#[cfg(any(test, feature = "test-hooks"))]
/// A pipeline's work at each step's end (`pipeline_laws_with`), over its inputs and its stages.
pub type StepEnd<'c, 's> = dyn FnMut(&mut Cx<'_>, &mut Feed<'_>, &mut [Box<dyn Stage + 's>]) -> Result<(), String> + 'c;

#[cfg(any(test, feature = "test-hooks"))]
/// A pipeline's check at each state (`pipeline_laws_with`): the state, each stage's composed outputs, each stage's step,
/// and each stage's outputs as the threaded pipeline holds them, read whole (`levelled_rows`: their levels too).
pub type StateCheck<'c> = dyn FnMut(usize, &[Vec<BTreeSet<Vec<i64>>>], &[StageStep], &[Vec<BTreeSet<Vec<i64>>>]) -> Result<(), Broken> + 'c;

#[cfg(any(test, feature = "test-hooks"))]
/// `pipeline_laws`, and at each state `check` given the state, each stage's composed outputs (the cold reference) and
/// each stage's step: a caller's own laws over them (the delta join ladder's oracle, its work over a doubled state).
/// Then, at each step's end (every stage's reader done, its folds due made), `end` over the inputs and the stages: a
/// program's planning for the next step (the *Priced Chain Orders* page: its lines planned, the traces they are to
/// probe by a new pattern folded whole).
#[allow(clippy::too_many_arguments)]
pub fn pipeline_laws_with<'s>(
    bench: &mut Bench,
    feed: &mut Feed<'_>,
    globals: &[Vec<Global>],
    stages: &mut [Box<dyn Stage + 's>],
    wires: &[Vec<Wire>],
    gwires: &[Vec<usize>],
    check: &mut StateCheck<'_>,
    end: &mut StepEnd<'_, 's>,
) -> Result<Piped, Broken> {
    let fail = |law, step, what: String| Broken { law, step, what };
    let ports: Vec<Ports> = stages.iter().map(|s| s.ports()).collect::<Result<_, _>>().map_err(|e| fail("setup", 0, e))?;
    if gwires.len() != stages.len() || globals.len() != feed.states() {
        return Err(fail("setup", 0, "a global wiring a stage, and the globals at each state".into()));
    }
    for (s, g) in gwires.iter().enumerate() {
        if g.len() != ports[s].globals.len() || g.iter().any(|&i| globals.iter().any(|at| i >= at.len())) {
            return Err(fail("setup", 0, format!("stage {s}'s globals {g:?} are not its ports' or the pipeline's")));
        }
    }
    for (s, w) in wires.iter().enumerate() {
        let wrong = w.len() != ports[s].ins.len()
            || w.iter().any(|w| match *w {
                Wire::Input(p) => p >= feed.ins().len(),
                Wire::Stage(t, o) => t >= s || o >= ports[t].outs.len(),
            });
        if wrong {
            return Err(fail("setup", 0, format!("stage {s}'s wires {w:?} name no port, or a later stage")));
        }
    }
    // Each output a later stage reads, read as a chain (`Instance::read_as_chain`): a geometric roll-up at its commit
    // would renumber the rows its reader's before holds.
    let chained: Vec<Vec<usize>> = (0..stages.len()).map(|t| (0..ports[t].outs.len()).filter(|&o| wires.iter().flatten().any(|w| *w == Wire::Stage(t, o))).collect()).collect();
    for (st, c) in stages.iter_mut().zip(&chained) {
        c.iter().for_each(|&o| st.instance_mut().read_as_chain(o));
    }
    let mut seen = Piped::default();
    for k in 0..feed.states() {
        let mut cx = bench.cx();
        // The step's change fed: the inputs' heads before it, and after.
        let before_in = if k == 0 { feed.heads.clone() } else { feed.push(cx.ops, cx.dir, k - 1).map_err(|e| fail("setup", k, e))? };
        let after_in = feed.heads.clone();
        let ins = feed.ins();
        // The composed reference: each stage's plain function on its sources' composed outputs, in traces of its own.
        let mut composed: Vec<Vec<BTreeSet<Vec<i64>>>> = Vec::new();
        let mut built: Vec<(Vec<Trace>, Vec<Option<BlockId>>)> = Vec::new();
        for (s, st) in stages.iter().enumerate() {
            let rows = {
                let srcs: Vec<(&Trace, Option<BlockId>)> = wires[s]
                    .iter()
                    .map(|w| match *w {
                        Wire::Input(p) => (&ins[p], after_in[p]),
                        Wire::Stage(t, o) => (&built[t].0[o], built[t].1[o]),
                    })
                    .collect();
                let gs: Vec<Global> = gwires[s].iter().map(|&i| globals[k][i]).collect();
                st.apply(&mut cx, &srcs, &gs).map_err(|e| fail("reference", k, e))?
            };
            let mut traces = Vec::new();
            let mut at = Vec::new();
            for (o, r) in rows.iter().enumerate() {
                let mut t = Trace::new(&ports[s].outs[o].shape).map_err(|e| fail("reference", k, e))?.with_roll_up(RollUp::Never);
                let pairs: Vec<(&Vec<i64>, i32)> = r.iter().map(|r| (r, 1)).collect();
                at.push(if pairs.is_empty() { None } else { Some(push_layer(cx.ops, cx.dir, &mut t, &pairs).map_err(|e| fail("reference", k, e))?) });
                traces.push(t);
            }
            // Compared by key: a recursive relation's level is the run's own (`oracle_rows`).
            composed.push(rows.into_iter().zip(&ports[s].outs).map(|(r, p)| {
                let key = p.shape.columns.len() - usize::from(p.shape.levels);
                r.into_iter().map(|mut r| {
                    r.truncate(key);
                    r
                }).collect()
            }).collect());
            built.push((traces, at));
        }
        // The threaded pipeline: each stage stepped over its sources' change, its sources' befores held (`Trace::hold`:
        // no fold reaches below them) until every stage has read them.
        let befores: Vec<Vec<Option<BlockId>>> = stages.iter().map(|s| s.instance().heads()).collect();
        let mut steps: Vec<StageStep> = Vec::new();
        for (st, b) in stages.iter_mut().zip(&befores) {
            st.instance_mut().outs.iter_mut().zip(b).for_each(|(t, b)| t.hold(*b));
        }
        for s in 0..stages.len() {
            let (done, rest) = stages.split_at_mut(s);
            let st = &mut rest[0];
            let src: Vec<InPort<'_>> = wires[s]
                .iter()
                .map(|w| match *w {
                    Wire::Input(p) => (&ins[p], if k == 0 { None } else { before_in[p] }, after_in[p]),
                    Wire::Stage(t, o) => (&done[t].instance().outs[o], befores[t][o], done[t].instance().heads()[o]),
                })
                .collect();
            let gs: Vec<GlobalIn> = gwires[s].iter().map(|&i| GlobalIn { block: globals[k][i].block, before: (k > 0).then(|| globals[k - 1][i].count), after: globals[k][i].count }).collect();
            let identity = k > 0 && src.iter().all(|p| p.1 == p.2) && gs.iter().all(GlobalIn::is_identity);
            let launched = cx.ops.launches();
            cx.dir.take_work();
            crate::dir::take_turns();
            let work = st.step(&mut cx, &src, &gs).map_err(|e| fail("L6", k, format!("stage {s}: {e}")))?;
            steps.push((work.clone(), cx.ops.launches() - launched, cx.dir.take_work(), crate::dir::take_turns()));
            if identity {
                seen.cutoffs += 1;
                if !work.is_checks_only() || cx.ops.launches() != launched {
                    return Err(fail("L6", k, format!("stage {s}'s every input the identity, and it did not cut off: {work:?}, {} launches", cx.ops.launches() - launched)));
                }
                if st.instance().heads() != befores[s] {
                    return Err(fail("L6", k, format!("stage {s}'s every input the identity, and its output moved")));
                }
            }
            let got: Vec<BTreeSet<Vec<i64>>> = st.instance().outs.iter().map(|t| oracle_rows(cx.dir, t, t.head())).collect::<Result<_, _>>().map_err(|e| fail("L6", k, e))?;
            if got != composed[s] {
                return Err(fail("L6", k, format!("stage {s}'s output is not the composed function's: {got:?}, want {:?}", composed[s])));
            }
        }
        let whole: Vec<Vec<BTreeSet<Vec<i64>>>> = stages.iter().map(|st| st.instance().outs.iter().map(|t| levelled_rows(cx.dir, t, t.head())).collect::<Result<_, _>>()).collect::<Result<_, _>>().map_err(|e| fail("L6", k, e))?;
        check(k, &composed, &steps, &whole)?;
        // The run's end: the befores let go, and the outputs read as chains folded as due, their readers done.
        for (st, b) in stages.iter_mut().zip(&befores) {
            st.instance_mut().outs.iter_mut().zip(b).for_each(|(t, b)| t.let_go(*b));
        }
        for (s, st) in stages.iter_mut().enumerate() {
            st.instance_mut().roll_up_outs(&mut cx, &chained[s]).map_err(|e| fail("L6", k, format!("stage {s}'s roll-up: {e}")))?;
        }
        end(&mut cx, feed, stages).map_err(|e| fail("L6", k, format!("the step's end: {e}")))?;
        seen.steps += 1;
    }
    Ok(seen)
}

/// What operators run in (a run's, a harness's): the operations runner, a directory and the blobs.
pub struct Bench {
    /// The operations runner: every operation declared, its twin registered.
    pub ops: Runner,
    pub dir: Directory,
    pub blobs: BlobRows,
}

impl Bench {
    /// A bench in the run's memory: nothing lasts past it.
    pub fn new() -> Result<Bench, String> {
        Ok(Bench::on(Runner::new()?))
    }

    /// A bench in the run's memory whose operations `ops` runs (a device's runner, `Runner::on`).
    pub fn on(ops: Runner) -> Bench {
        let dir = match ops.memory() {
            Some(m) => Directory::default().with_memory(m),
            None => Directory::default(),
        };
        // Its small blocks in regions (decision 0749 3'a): a launch binds a few, however many blocks it reaches.
        let dir = match ops.budget() {
            Some(b) => dir.with_device_budget(b),
            None => dir,
        }
        .with_regions();
        Bench { ops, dir, blobs: BlobRows::new() }
    }

    /// A bench over the kept blocks in folder `kept` (a store's, `files::Store::kept`): each mapped where it lies, at
    /// its id (`Directory::open_kept`), and what lasts kept there from now on; the last run's pins (`boot::Pins`) and
    /// their block, when one was kept, and the blobs' rows at the head they name, less those of blocks a process does
    /// not keep (a slab's: its bytes the store's objects hold, loaded again when asked).
    pub fn open(kept: &std::path::Path) -> Result<(Bench, Option<(BlockId, crate::boot::Pins)>), String> {
        let mut bench = Bench::new()?;
        bench.dir = if rerail_blocks::kept::trace_folder::blocks(kept).map_err(|e| format!("{}: {e}", kept.display()))?.is_empty() {
            Directory::default().with_kept(kept)
        } else {
            Directory::open_kept(kept, rerail_blocks::block::kind::FACTS)?
        };
        let pins = crate::boot::Pins::open(&bench.dir)?;
        bench.blobs = BlobRows::new().resumed(bench.dir.lasting(), pins.as_ref().and_then(|p| p.1.blobs));
        // What the newest pins reach, and the blocks their blobs lie in (the symbols blocks, the pure answers kept
        // by key): every other kept block is a state no run reads again (an older run's, a process stopped before
        // letting it go), released, its file removed.
        if let Some((id, _)) = &pins {
            let mut keep = bench.dir.reach(&[*id]);
            // The blocks the blobs' rows name (AD-003 A6, B7): B4's anti step of the rows against nothing, kept, and
            // recorded as the blocks the rows' readers reach.
            let named = bench.blobs.named(&bench.ops, &mut bench.dir)?;
            for b in named {
                if !keep.contains(&b) {
                    keep.push(b);
                }
            }
            for b in bench.dir.owned() {
                if !keep.contains(&b) {
                    bench.dir.release(b);
                }
            }
        }
        let Bench { ops, dir, blobs, .. } = &mut bench;
        blobs.forget_dead(ops, dir)?;
        Ok((bench, pins))
    }

    pub fn cx(&mut self) -> Cx<'_> {
        Cx { ops: &self.ops, dir: &mut self.dir, blobs: &self.blobs }
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// The input traces of a chain of row changes, a trace a port, every state kept (a layer a step, none rolled up), and
/// each step's heads.
#[allow(clippy::type_complexity)]
fn inputs<O: DeltaOp>(op: &O, bench: &mut Bench, chain: &Chain) -> Result<Inputs, String> {
    let shapes: Vec<Shape> = ports_of(op)?.ins.into_iter().map(|p| p.shape).collect();
    inputs_with(bench, &shapes, &in_patterns(op), chain)
}

#[cfg(any(test, feature = "test-hooks"))]
/// A chain's input traces, and their heads at each of its states.
pub type Inputs = (Vec<Trace>, Vec<Vec<Option<BlockId>>>);

#[cfg(any(test, feature = "test-hooks"))]
/// A trace a shape of `shapes`, each state of `chain` a layer on it: the traces, and their heads at each state (the
/// first, ∅).
pub fn inputs_of(bench: &mut Bench, shapes: &[Shape], chain: &Chain) -> Result<Inputs, String> {
    inputs_with(bench, shapes, &[], chain)
}

#[cfg(any(test, feature = "test-hooks"))]
/// The input traces of `shapes`, each reading its patterns of `patterns` (`Trace::set_patterns`; none past its end):
/// unrolled, as a harness's inputs are.
fn input_traces(shapes: &[Shape], patterns: &[Option<(BlockId, u32)>]) -> Result<Vec<Trace>, String> {
    shapes
        .iter()
        .enumerate()
        .map(|(p, s)| {
            let mut t = Trace::new(s)?.with_roll_up(RollUp::Never);
            if let Some(&Some((table, sym))) = patterns.get(p) {
                t.set_patterns(table, sym);
            }
            Ok(t)
        })
        .collect()
}

#[cfg(any(test, feature = "test-hooks"))]
/// `inputs_of`, each trace reading its patterns of `patterns` (`in_patterns`).
pub fn inputs_with(bench: &mut Bench, shapes: &[Shape], patterns: &[Option<(BlockId, u32)>], chain: &Chain) -> Result<Inputs, String> {
    let Bench { ops, dir, .. } = &mut *bench;
    let mut ins = input_traces(shapes, patterns)?;
    let mut heads: Vec<Vec<Option<BlockId>>> = vec![vec![None; ins.len()]];
    for step in chain {
        let mut now = heads.last().cloned().expect("a state");
        for (k, pairs) in step.iter().enumerate() {
            if pairs.is_empty() {
                continue;
            }
            now[k] = Some(push_layer(ops, dir, &mut ins[k], pairs)?);
        }
        heads.push(now);
    }
    Ok((ins, heads))
}

#[cfg(any(test, feature = "test-hooks"))]
/// Input traces fed a step at a time, as a driver feeds them: each step's change pushed on its trace when the step
/// runs, so a trace folded whole between steps (`Feed::fold_whole`) carries the next change on its fold.
pub struct Feed<'c> {
    ins: FeedIns<'c>,
    steps: FeedSteps<'c>,
    /// Each trace's head now.
    pub heads: Vec<Option<BlockId>>,
}

#[cfg(any(test, feature = "test-hooks"))]
/// A feed's traces: its own, or a caller's whose states are already made (`Feed::kept`).
enum FeedIns<'c> {
    Own(Vec<Trace>),
    Lent(&'c [Trace]),
}

#[cfg(any(test, feature = "test-hooks"))]
/// A feed's steps: a chain's changes, pushed as they run, or heads already made, the first state's first.
#[derive(Clone, Copy)]
enum FeedSteps<'c> {
    Chain(&'c Chain),
    Kept(&'c [Vec<Option<BlockId>>]),
}

#[cfg(any(test, feature = "test-hooks"))]
impl<'c> Feed<'c> {
    /// A trace a shape of `shapes`, each reading its patterns of `patterns`, at ∅; `chain`'s steps to feed.
    pub fn new(shapes: &[Shape], patterns: &[Option<(BlockId, u32)>], chain: &'c Chain) -> Result<Feed<'c>, String> {
        Ok(Feed { ins: FeedIns::Own(input_traces(shapes, patterns)?), steps: FeedSteps::Chain(chain), heads: vec![None; shapes.len()] })
    }

    /// Traces `ins` whose states are made, `heads` at each (the first state's first): each step moves to the next.
    pub fn kept(ins: &'c [Trace], heads: &'c [Vec<Option<BlockId>>]) -> Feed<'c> {
        Feed { ins: FeedIns::Lent(ins), steps: FeedSteps::Kept(heads), heads: heads.first().cloned().unwrap_or_else(|| vec![None; ins.len()]) }
    }

    /// Its traces.
    pub fn ins(&self) -> &[Trace] {
        match &self.ins {
            FeedIns::Own(t) => t,
            FeedIns::Lent(t) => t,
        }
    }

    /// Its states: the first, then one a step.
    pub fn states(&self) -> usize {
        match self.steps {
            FeedSteps::Chain(c) => c.len() + 1,
            FeedSteps::Kept(h) => h.len(),
        }
    }

    /// Step `k`'s change pushed, a layer on each trace it changes (or its made state taken): the heads before it.
    pub fn push(&mut self, ops: &Runner, dir: &mut Directory, k: usize) -> Result<Vec<Option<BlockId>>, String> {
        let before = self.heads.clone();
        match (&mut self.ins, self.steps) {
            (FeedIns::Own(ins), FeedSteps::Chain(chain)) => {
                for (p, pairs) in chain[k].iter().enumerate() {
                    if !pairs.is_empty() {
                        self.heads[p] = Some(push_layer(ops, dir, &mut ins[p], pairs)?);
                    }
                }
            }
            (_, FeedSteps::Kept(heads)) => self.heads.clone_from(&heads[k + 1]),
            (FeedIns::Lent(_), FeedSteps::Chain(_)) => return Err("a chain fed on lent traces".into()),
        }
        Ok(before)
    }

    /// Input `p` folded whole (`Trace::fold_whole`): the same state, its head the fold's. Its own traces' alone.
    pub fn fold_whole(&mut self, ops: &Runner, dir: &mut Directory, p: usize) -> Result<(), String> {
        let FeedIns::Own(ins) = &mut self.ins else { return Err("a lent trace folded".into()) };
        if let Some(h) = ins[p].fold_whole(ops, dir, Tiling::WHOLE)? {
            self.heads[p] = Some(h);
        }
        Ok(())
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// Trace `t`'s next layer, of the `(row, ±1)` pairs `pairs`: its new head (tests' and the harness's inputs, AD-003 B5).
pub fn push_layer<R: AsRef<[i64]>>(ops: &Runner, dir: &mut Directory, t: &mut Trace, pairs: &[(R, i32)]) -> Result<BlockId, String> {
    push_with(ops, dir, t, pairs.len(), |_, _, w| {
        for (r, d) in pairs {
            w.push(r.as_ref(), *d).ok_or("room for the pairs")?;
        }
        Ok(())
    })
}

/// A layer of at most `n` pairs on `t`, committed: `fill` pushes them into its runs block, reading what it needs where
/// it lies (a state of `t` itself among them: its layers are other blocks), so no pair is gathered first. The runs
/// block is let go when `fill` fails. Tests' and the harness's (AD-003 B5).
#[cfg(any(test, feature = "test-hooks"))]
pub fn push_with(ops: &Runner, dir: &mut Directory, t: &mut Trace, n: usize, fill: impl FnOnce(&Directory, &Trace, &RunsW<'_>) -> Result<(), String>) -> Result<BlockId, String> {
    let id = t.open(dir, n.max(1));
    let filled = {
        let pin = dir.runs_pin(id, t.shape(), "a layer's pairs")?;
        let w = RunsW::new(&pin);
        fill(dir, t, &w)
    };
    if let Err(e) = filled {
        dir.release(id);
        return Err(e);
    }
    t.consolidate(ops, dir, id, Tiling::WHOLE)?.ok_or_else(|| "a layer's pairs, begun by their write: a head".to_string())
}

#[cfg(any(test, feature = "test-hooks"))]
/// Where the harness takes a run's cache away (L5): dropped at one step; or at each step, and left open at each.
#[derive(Clone, Copy, Debug)]
pub enum Drops {
    At(usize),
    Each,
}

#[cfg(any(test, feature = "test-hooks"))]
impl From<usize> for Drops {
    fn from(k: usize) -> Drops {
        Drops::At(k)
    }
}

#[cfg(any(test, feature = "test-hooks"))]
/// Whether a trace's state at `head` is a set: no key live twice, a recursive relation's at one level at most (S2,
/// 0364); the first key that is not.
pub fn live_twice(dir: &Directory, t: &Trace, head: Option<BlockId>) -> Result<Option<Vec<i64>>, String> {
    let key = t.shape().arity() - usize::from(t.shape().level_col().is_some());
    let rows: Vec<Vec<i64>> = t.reading(dir, head, |s| s.live_ids().map(|id| ColumnIndex::all(Read::arity(s)).take(key).map(|c| Read::get(s, id, c)).collect()).collect())?;
    let mut seen = BTreeSet::new();
    Ok(rows.into_iter().find(|r| !seen.insert(r.clone())))
}

#[cfg(any(test, feature = "test-hooks"))]
/// A chain's wants: the want at each state of the chain (`(port, key)`), the first the state before it (its inputs ∅, so
/// its output is ∅ under any want).
pub type Wants = [BTreeSet<(usize, i64)>];

#[cfg(any(test, feature = "test-hooks"))]
/// `harness`'s laws over input traces `ins` made already, at `heads`, a step's heads each (the first, every port's
/// state before the chain), and its globals' states at each step, `globals`: the traces and the globals an
/// operator's world read writes, as L1's tape port and its atoms are (B6). Under `wants` (a want a state), every
/// instance runs under them, each law is judged on the outputs restricted to the want of its side, and P§7.1's D1 is
/// checked at each step:
///
/// - demand restricts, never changes: the output restricted to the want is the full output restricted, and holds no
///   row the full output lacks (an operator may produce more, over-demand at its grain);
/// - over-demand is sound: an instance under no want (every output) gives the same rows where the want asks;
/// - the asks suffice: the plain function on the inputs restricted to what the operator asks of each asked port gives
///   the same wanted output.
pub fn harness_on<O: DeltaOp>(op: &O, bench: &mut Bench, ins: &mut [Trace], heads: &[Vec<Option<BlockId>>], globals: &[Vec<Global>], drops: impl Into<Drops>, wants: Option<&Wants>) -> Result<(), Broken> {
    let drops = drops.into();
    let fail = |law, step, what: String| Broken { law, step, what };
    let setup = |e: String| fail("setup", 0, e);
    let ports = ports_of(op).map_err(|e| fail("setup", 0, e))?;
    let ins: &[Trace] = ins;
    let mut cx = bench.cx();
    let at = |k: usize| -> Vec<(&Trace, Option<BlockId>)> { ins.iter().zip(&heads[k]).map(|(t, &h)| (t, h)).collect() };
    let between = |a: Option<usize>, b: usize| -> Vec<GlobalIn> {
        globals[b].iter().enumerate().map(|(i, g)| GlobalIn { block: g.block, before: a.map(|a| globals[a][i].count), after: g.count }).collect()
    };
    // Each output's rows at state `k`, restricted to its want (all of them under no want).
    let narrow = |rows: &[BTreeSet<Vec<i64>>], k: usize| -> Vec<BTreeSet<Vec<i64>>> {
        match wants {
            None => rows.to_vec(),
            Some(w) => rows.iter().enumerate().map(|(p, r)| restrict(r, p, &ports.outs[p].shape, &w[k])).collect(),
        }
    };
    let outs_of = |cx: &Cx<'_>, inst: &Instance| -> Result<Vec<BTreeSet<Vec<i64>>>, String> { inst.outs.iter().map(|t| oracle_rows(cx.dir, t, t.head())).collect() };
    let mut full = vec![apply(op, &mut cx, &at(0), &globals[0]).map_err(setup)?];
    let mut threaded = Instance::new(op, cx.dir).map_err(setup)?;
    // L5's: dropped at `Drops::At`'s step, or at each odd step; at each even step; left open before each step.
    let mut dropped = Instance::new(op, cx.dir).map_err(setup)?;
    let mut dropped_even = Instance::new(op, cx.dir).map_err(setup)?;
    let mut opened = Instance::new(op, cx.dir).map_err(setup)?;
    let each = matches!(drops, Drops::Each);
    let mut over = Instance::new(op, cx.dir).map_err(setup)?;
    // Each instance's want moved to state `k`'s: the heads its run is between.
    let move_want = |cx: &mut Cx<'_>, inst: &mut Instance, k: usize| -> Result<WantIn, String> { wants.map(|w| inst.set_want(cx, &w[k])).transpose() };
    // The chain's instances start as any instance does, under no want; the chain's first state is ∅ (its inputs'), so
    // the first step's want is ∅ → the second state's.
    for k in 1..heads.len() {
        let step: Vec<InPort<'_>> = ins.iter().enumerate().map(|(p, t)| (t, heads[k - 1][p], heads[k][p])).collect();
        let cold: Vec<InPort<'_>> = ins.iter().enumerate().map(|(p, t)| (t, None, heads[k][p])).collect();
        let (gstep, gcold) = (between(Some(k - 1), k), between(None, k));
        full.push(apply(op, &mut cx, &at(k), &globals[k]).map_err(|e| fail("reference", k, e))?);
        // L9 by meaning: an operator declared per partition gives each partition's output from that partition's inputs
        // alone.
        if <O::Ports as PortSet>::PER_PARTITION {
            by_partition(op, &mut cx, &ports, ins, &heads[k], &globals[k], &full[k]).map_err(|e| fail("L9", k, e))?;
        }
        // L2: a null start, from ∅ and an empty cache, is ∅ → op(X).
        let mut fresh = Instance::new(op, cx.dir).map_err(setup)?;
        let w = move_want(&mut cx, &mut fresh, k).map_err(|e| fail("L2", k, e))?;
        fresh.step(op, &mut cx, &cold, &gcold, w).map_err(|e| fail("L2", k, e))?;
        let cold_rows = outs_of(&cx, &fresh).map_err(|e| fail("L2", k, e))?;
        if narrow(&cold_rows, k) != narrow(&full[k], k) {
            return Err(fail("L2", k, format!("from ∅, the output is not op(X): {cold_rows:?}, want {:?}", narrow(&full[k], k))));
        }
        // L1: the threaded run's change is the reference's (each side restricted to its want).
        let before = threaded.heads();
        let rows_before = outs_of(&cx, &threaded).map_err(|e| fail("L1", k, e))?;
        let cache_before = {
            let l = cx.dir.read("the harness", &[threaded.cache.0]).map_err(setup)?;
            crate::op::Facts::of(<O::Cache as CacheBody>::facts(l.block(0)))
        };
        let w = move_want(&mut cx, &mut threaded, k).map_err(|e| fail("L1", k, e))?;
        let work = threaded.step(op, &mut cx, &step, &gstep, w).map_err(|e| fail("L1", k, e))?;
        let rows_after = outs_of(&cx, &threaded).map_err(|e| fail("L1", k, e))?;
        // S2: every output's state a set, each key live once (a layer that is no set change leaves a key live twice).
        for (p, t) in threaded.outs.iter().enumerate() {
            if let Some(r) = live_twice(cx.dir, t, t.head()).map_err(|e| fail("S2", k, e))? {
                return Err(fail("S2", k, format!("port {}: row {r:?} is live twice", ports.outs[p].name)));
            }
        }
        let reference: Vec<Change> = if wants.is_none() {
            reference(op, &mut cx, &step, &gstep).map_err(|e| fail("reference", k, e))?
        } else {
            let (b, a) = (narrow(&full[k - 1], k - 1), narrow(&full[k], k));
            b.iter().zip(&a).map(|(b, a)| Change { added: a.difference(b).cloned().collect(), gone: b.difference(a).cloned().collect() }).collect()
        };
        let (nb, na) = (narrow(&rows_before, k - 1), narrow(&rows_after, k));
        for p in 0..threaded.outs.len() {
            let got = Change { added: na[p].difference(&nb[p]).cloned().collect(), gone: nb[p].difference(&na[p]).cloned().collect() };
            if got != reference[p] {
                return Err(fail("L1", k, format!("port {}: the change is {got:?}; the reference's is {:?}", ports.outs[p].name, reference[p])));
            }
        }
        // D1: demand restricts, never changes.
        if wants.is_some() {
            for p in 0..threaded.outs.len() {
                if let Some(r) = rows_after[p].difference(&full[k][p]).next() {
                    return Err(fail("D1", k, format!("port {}: row {r:?} is in no full output", ports.outs[p].name)));
                }
            }
            over.step(op, &mut cx, &step, &gstep, None).map_err(|e| fail("D1", k, e))?;
            if narrow(&outs_of(&cx, &over).map_err(|e| fail("D1", k, e))?, k) != na {
                return Err(fail("D1", k, "over-demand (every output) changed what the want asks".into()));
            }
            // The asks suffice: each asked port restricted to the keys asked of it.
            let mut asked: Vec<Option<BTreeSet<i64>>> = Vec::new();
            for a in &threaded.asks {
                asked.push(match a {
                    None => None,
                    Some(at) => Some(oracle_rows(cx.dir, at, at.head()).map_err(|e| fail("D1", k, e))?.into_iter().map(|r| r[0]).collect()),
                });
            }
            let keep = |p: usize, r: &[i64]| asked[p].as_ref().is_none_or(|a| a.contains(&r[ports.ins[p].shape.partition.map_or(0, |c| c as usize)]));
            let (narrowed, nheads) = inputs_where(&mut cx, &ports, ins, &heads[k], &keep).map_err(|e| fail("D1", k, e))?;
            let restricted: Vec<(&Trace, Option<BlockId>)> = narrowed.iter().zip(nheads).collect();
            let on_asks = apply(op, &mut cx, &restricted, &globals[k]).map_err(|e| fail("D1", k, e))?;
            if narrow(&on_asks, k) != narrow(&full[k], k) {
                return Err(fail("D1", k, format!("on the inputs it asked ({:?}), the wanted output differs", threaded.ask_heads())));
            }
        }
        // L4: identity is free.
        let want_same = wants.is_none_or(|w| w[k] == w[k - 1]);
        // Every input the identity by value: its head unchanged, or its layers between the heads cancel (a module read
        // again whole, its rows equal by value).
        let mut same = true;
        for (p, t) in ins.iter().enumerate() {
            same &= heads[k][p] == heads[k - 1][p] || levelled_rows(cx.dir, t, heads[k][p]).map_err(setup)? == levelled_rows(cx.dir, t, heads[k - 1][p]).map_err(setup)?;
        }
        if want_same && same && gstep.iter().all(GlobalIn::is_identity) {
            if !work.is_checks_only() {
                return Err(fail("L4", k, format!("every input the identity, and its work is {work:?}")));
            }
            if threaded.heads() != before {
                return Err(fail("L4", k, "every input the identity, and its output moved".into()));
            }
            let cache_after = {
                let l = cx.dir.read("the harness", &[threaded.cache.0]).map_err(setup)?;
                crate::op::Facts::of(<O::Cache as CacheBody>::facts(l.block(0)))
            };
            if cache_after != cache_before {
                return Err(fail("L4", k, "every input the identity, and its cache changed".into()));
            }
        }
        // L5: a run whose cache was dropped, or left open, gives the same output. Under `Drops::Each`, one instance
        // drops it at the odd steps and one at the even, so every step runs after a drop, and warm on the cache a drop
        // rebuilt; and one is left open before every step.
        let at = match drops {
            Drops::At(d) => d == k,
            Drops::Each => k % 2 == 1,
        };
        let label = [if each { "dropped at the odd steps".to_string() } else { format!("dropped at step {drops:?}") }, "dropped at the even steps".into(), "left open before each step".into()];
        for ((inst, used, drop, open), how) in [(&mut dropped, true, at, false), (&mut dropped_even, each, k % 2 == 0, false), (&mut opened, each, false, true)].into_iter().zip(&label) {
            if !used {
                continue;
            }
            if drop {
                inst.drop_cache(cx.dir);
            }
            let w = move_want(&mut cx, inst, k).map_err(|e| fail("L5", k, e))?;
            if open {
                inst.leave_cache_open(&mut cx, &step, &gstep, w).map_err(|e| fail("L5", k, e))?;
            }
            inst.step(op, &mut cx, &step, &gstep, w).map_err(|e| fail("L5", k, e))?;
            let rows = outs_of(&cx, inst).map_err(|e| fail("L5", k, e))?;
            if narrow(&rows, k) != na {
                return Err(fail("L5", k, format!("with its cache {how}, step {k}'s output differs")));
            }
        }
        // L3: the chain's output is a cold run's.
        let nc = narrow(&cold_rows, k);
        for p in 0..threaded.outs.len() {
            if na[p] != nc[p] {
                return Err(fail("L3", k, format!("port {}: the chain's output drifted from a cold run's", ports.outs[p].name)));
            }
        }
    }
    Ok(())
}

#[cfg(any(test, feature = "test-hooks"))]
/// The inputs `ins` at `heads`, each port's rows kept where `keep(port, row)` holds, in traces of the harness's own
/// (each a layer of the rows kept, or ∅).
fn inputs_where(cx: &mut Cx<'_>, ports: &Ports, ins: &[Trace], heads: &[Option<BlockId>], keep: &dyn Fn(usize, &[i64]) -> bool) -> Result<(Vec<Trace>, Vec<Option<BlockId>>), String> {
    let mut traces = Vec::with_capacity(ins.len());
    let mut at = Vec::with_capacity(ins.len());
    for (p, t) in ins.iter().enumerate() {
        let rows: Vec<(Vec<i64>, i32)> = levelled_rows(cx.dir, t, heads[p])?.into_iter().filter(|r| keep(p, r)).map(|r| (r, 1)).collect();
        let mut n = Trace::new(&ports.ins[p].shape)?.with_roll_up(RollUp::Never);
        at.push(if rows.is_empty() { None } else { Some(push_layer(cx.ops, cx.dir, &mut n, &rows)?) });
        traces.push(n);
    }
    Ok((traces, at))
}

#[cfg(any(test, feature = "test-hooks"))]
/// L9 by meaning, for an operator declared per partition (`PortSet::PER_PARTITION`): at the inputs' states `heads`,
/// each partition's inputs alone, run by the plain function, give in every output exactly the rows `full` (the plain
/// function's on all of them) holds in that partition, and none in another; and no output holds a row of a partition
/// no input holds. Where it breaks, the operator reads across partitions, whatever its ports' types say.
fn by_partition<O: DeltaOp>(op: &O, cx: &mut Cx<'_>, ports: &Ports, ins: &[Trace], heads: &[Option<BlockId>], globals: &[Global], full: &[BTreeSet<Vec<i64>>]) -> Result<(), String> {
    let col = |s: &Shape| s.partition.map(|c| c as usize).ok_or("a per-partition operator's port with no partition");
    let mut parts = BTreeSet::new();
    for (p, t) in ins.iter().enumerate() {
        let c = col(&ports.ins[p].shape)?;
        parts.extend(oracle_rows(cx.dir, t, heads[p])?.into_iter().map(|r| r[c]));
    }
    for (o, rows) in full.iter().enumerate() {
        let c = col(&ports.outs[o].shape)?;
        if let Some(r) = rows.iter().find(|r| !parts.contains(&r[c])) {
            return Err(format!("output {}'s row {r:?} is in a partition no input holds", ports.outs[o].name));
        }
    }
    for &q in &parts {
        let keep = |p: usize, r: &[i64]| ports.ins[p].shape.partition.is_some_and(|c| r[c as usize] == q);
        let (alone, at) = inputs_where(cx, ports, ins, heads, &keep)?;
        let at: Vec<(&Trace, Option<BlockId>)> = alone.iter().zip(at).collect();
        let got = apply(op, cx, &at, globals)?;
        for (o, rows) in got.iter().enumerate() {
            let c = col(&ports.outs[o].shape)?;
            if let Some(r) = rows.iter().find(|r| r[c] != q) {
                return Err(format!("partition {q}'s inputs alone give output {} a row of another partition: {r:?}", ports.outs[o].name));
            }
            if *rows != full[o].iter().filter(|r| r[c] == q).cloned().collect::<BTreeSet<_>>() {
                return Err(format!("output {}'s partition {q} is not what its inputs alone give: it reads across partitions", ports.outs[o].name));
            }
        }
    }
    Ok(())
}

#[cfg(any(test, feature = "test-hooks"))]
/// A random edit chain of `steps` over `ports` input ports, each a set change of its port's state: some live rows
/// gone, some new rows added (`row` makes one from a random word), and every fourth step the identity.
pub fn random_chain(ports: usize, steps: usize, seed: u64, row: &dyn Fn(u64) -> Vec<i64>) -> Chain {
    let mut z = seed;
    let mut next = move || {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        rerail_blocks::layer::mix(z)
    };
    let mut live: Vec<BTreeSet<Vec<i64>>> = vec![BTreeSet::new(); ports];
    let mut chain = Vec::with_capacity(steps);
    for s in 0..steps {
        let mut step = vec![Vec::new(); ports];
        if s % 4 != 3 {
            for (p, set) in live.iter_mut().enumerate() {
                let gone: Vec<Vec<i64>> = set.iter().filter(|_| next().is_multiple_of(3)).cloned().collect();
                for r in gone {
                    set.remove(&r);
                    step[p].push((r, -1));
                }
                for _ in 0..(next() % 40 + 1) {
                    let r = row(next());
                    if !set.contains(&r) && !step[p].iter().any(|(x, _)| *x == r) {
                        set.insert(r.clone());
                        step[p].push((r, 1));
                    }
                }
            }
        }
        chain.push(step);
    }
    chain
}

#[cfg(test)]
#[path = "contract_tests.rs"]
mod tests;
