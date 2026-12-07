//! Operations over blocks (decision 0736, B1; *0736: Operations* §2–3, §9).
//!
//! An operation is a meaningful quantum of work over at most 30 whole blocks: its **signature** names each slot's
//! mode (read, write, read-write, scratch: UKL's `ROBUFFER`, `WOBUFFER`, `RWBUFFER`) and the kind of block it takes,
//! its params' layout (declared once, by `rerail_delta_twins::params!`, and given to UKL from there) and its work
//! shape as phases (Operations §4). What it writes is a function of its params and the bytes of its slots, and of
//! nothing else.
//!
//! Each operation's shape is a list of phases, each placed on the six axes of Operations §4 (how work is found, an
//! item's unit, what is shared inside it, how units relate, where output goes, its bounds): there is no enum of
//! shapes. The signature also says the axis its items are independent along, and how its written slots' facts are
//! read by meaning.
//!
//! Each operation has registered **versions** (`Version`, Operations §3, E3), chosen by their metadata. Its Rust
//! twin (`rerail_delta_twins`: its phases, each a function of its pinned blocks, its descriptor table and its params)
//! is its reference: registered first (`register_reference`), and the one every other version is checked against. A
//! version is registered only after `Registry::check` has run it against the reference and found the same facts.
//!
//! **Starting** an operation pins every slot from its signature through the blocks' own regions (0491's checks,
//! `rerail_blocks::region::pin_block`), naming the operation, and read-pins every block a slot refers to (a referenced
//! generation, `dir`): a second writer, a writer beside a reader, or a write of a frozen block refuses the start, and
//! nothing stays pinned (E1). The CPU's descriptor table of the reached blocks is written for the launch (E2). The
//! CPU executor (`run_cpu`) then runs the twin's phases on the pinned bytes, in place, each phase cut into tiles of
//! its items, run in any order (`Tiling`). The registry and the executor are host Rust, handles only; the computation
//! is the version's alone.
//!
//! A **UKL version** (`Impl::Ukl`) runs on a device the crate above gives (`Kernels`: this crate compiles and launches
//! nothing, B§7), by the same driver and the same shape: the launch is pinned as a twin's is, its device descriptor
//! table made (E2), both handed to one fence (E1), and each phase's kernels launched by tiles in any order; the fence
//! completes when the last has. So `Registry::check_on` checks it against the twin (Operations, revision 4: "UKL
//! versions after the twins, checked against them on ukl_vec"), and `run_on` runs a device's default version.

use crate::dir::{BlockId, Directory, Launch};
use rerail_blocks::ledger::Fence;
use std::sync::Arc;
use rerail_blocks::gens::Table;
use rerail_delta_twins::{Ctx, Field, Params, Slot, Tile, Twin};
pub use rerail_delta_twins::{Fault, Meter};

/// The most slots an operation binds: the twins' one definition (`rerail_delta_twins::MAX_SLOTS`).
pub use rerail_delta_twins::MAX_SLOTS;

/// The most instances a wide launch runs (`Runner::run_wide`; `<ukl/delta/op.h>`'s `DELTA_MAX_WIDE`).
pub const MAX_WIDE: usize = 32;

/// One instance of a wide launch, as its device binds it: its slots' block ids, in order, and its params' bytes.
pub struct Instance<'a> {
    pub slots: &'a [u32],
    pub params: &'a [u8],
}

/// A wide launch's instances, as the executor takes them: each one's slots and params.
pub type Wide<'a> = [(&'a [BlockId], &'a [u8])];

/// How an operation uses a slot's block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Read,
    Write,
    ReadWrite,
    /// Written and read inside the operation; nothing in it is kept after.
    Scratch,
    /// An UglyCL program's control words (decision 0731's `WORD` row): read and written, the word's place among them
    /// in a params field the program passes (`(at w)`).
    Word,
}

impl Mode {
    /// The UKL argument row of a slot with this mode.
    pub fn ukl(self) -> &'static str {
        match self {
            Mode::Read => "ROBUFFER",
            Mode::Write => "WOBUFFER",
            Mode::ReadWrite | Mode::Scratch | Mode::Word => "RWBUFFER",
        }
    }

    pub fn writes(self) -> bool {
        self != Mode::Read
    }
}

/// One slot of a signature: its name, its mode and the kind of block it takes (`rerail_blocks::block::kind`).
#[derive(Clone, Copy, Debug)]
pub struct SlotSpec {
    pub name: &'static str,
    pub mode: Mode,
    pub kind: u32,
}

// ---- Work shapes (Operations §4): no enum of shapes; a shape is a list of phases, each placed on six axes ---------

/// How a phase's work is found.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Found {
    /// A fixed count.
    Fixed,
    /// A count made on the device by an earlier phase (an indirect size).
    Indirect,
    JobTable,
    /// Spawned by an item.
    Spawned,
    /// Pushed onto a queue.
    Queue,
    /// Taken from a cursor.
    Cursor,
    /// Requested by a reader.
    Requested,
}

/// An item's unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Lane,
    SimdGroup,
    /// A threadgroup: a tile.
    Threadgroup,
    SimdGroups,
    /// A whole partition: a file, a unit, a piece, a component.
    Partition,
}

/// What is shared inside a unit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Inside {
    Nothing,
    /// SIMD-group operations: ballot, shuffle, scan.
    SimdOps,
    /// Group memory and barriers.
    GroupMemory,
    MatrixFragments,
    /// A thread's stacks.
    Stacks,
}

/// How units relate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Across {
    Nothing,
    /// An associative combine.
    Combine,
    /// Phases in order.
    Ordered,
    DependencyCount,
    /// Rounds to a fixpoint.
    Rounds,
    /// Speculation and a check.
    Speculation,
    /// Requests memoized.
    Memoized,
}

/// Where output goes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Output {
    ByIndex,
    /// By a scan of counts.
    ByScan,
    /// By an atomic claim.
    Claim,
    /// In place: CAS, OR, max.
    InPlace,
    WriterState,
    Sketch,
}

/// What a phase past its output capacity does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Over {
    Refuse,
    Grow,
    Rerun,
}

/// A bound on a phase, each held by the executor (`drive`): an item past it fails the launch, or, for capacity, the
/// launch refuses, grows the slot and runs the phase again, or runs again from its first phase.
///
/// The launch budget (0540, 0601) is not a phase's bound: every launch counts in one ledger (`Directory::charge`), each
/// phase's turn one, and one past the evaluation's budget fails.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bound {
    /// Steps an item (`Ctx::steps`).
    Steps(u32),
    /// Turns of a phase that runs again (a queue's, a fixpoint's rounds, a merge's passes): past it, a hard failure.
    Turns(u32),
    /// What an item that finds a written slot too small does (`Ctx::room`): refuse, grow the slot's capacity within its
    /// reservation and run the phase again, or run the launch again from its first phase at the capacity it needs.
    Capacity(Over),
    /// A stack's depth (`Ctx::depth`): a phase whose units hold stacks (`Inside::Stacks`) bounds them.
    StackDepth(u32),
    /// A sample's size (`Ctx::sample`).
    Sample(u32),
}

/// One phase of an operation's work, placed on the six axes (Operations §4), with its bounds.
#[derive(Clone, Copy, Debug)]
pub struct Phase {
    pub name: &'static str,
    pub found: Found,
    pub unit: Unit,
    pub inside: Inside,
    pub across: Across,
    pub output: Output,
    pub bounds: &'static [Bound],
}

impl Phase {
    /// A phase of lanes, each an item, sharing nothing: placed on the other axes by the caller.
    pub const fn lanes(name: &'static str, found: Found, across: Across, output: Output, bounds: &'static [Bound]) -> Phase {
        Phase { name, found, unit: Unit::Lane, inside: Inside::Nothing, across, output, bounds }
    }

    /// The most turns it runs: its `Turns` bound (one turn without one).
    pub fn turns(&self) -> u32 {
        self.bounds.iter().find_map(|b| if let Bound::Turns(n) = b { Some(*n) } else { None }).unwrap_or(1)
    }

    /// Its bound on an item's steps.
    pub fn steps(&self) -> Option<u32> {
        self.bounds.iter().find_map(|b| if let Bound::Steps(n) = b { Some(*n) } else { None })
    }

    /// Its bound on a stack's depth.
    pub fn depth(&self) -> Option<u32> {
        self.bounds.iter().find_map(|b| if let Bound::StackDepth(n) = b { Some(*n) } else { None })
    }

    /// Its sample's size.
    pub fn sample(&self) -> Option<u32> {
        self.bounds.iter().find_map(|b| if let Bound::Sample(n) = b { Some(*n) } else { None })
    }

    /// What it does past a written slot's capacity.
    pub fn capacity(&self) -> Option<Over> {
        self.bounds.iter().find_map(|b| if let Bound::Capacity(o) = b { Some(*o) } else { None })
    }

    /// Whether its bounds fit its axes (Operations §4): each kind of bound once; a unit holding stacks bounds their
    /// depth, and only such a unit does; output by an atomic claim bounds its capacity (claim and rerun, shape 12); a
    /// phase by rounds bounds its turns.
    fn fits_axes(&self) -> Result<(), String> {
        let kind = |b: &Bound| std::mem::discriminant(b);
        if let Some((i, _)) = self.bounds.iter().enumerate().find(|(i, b)| self.bounds[..*i].iter().any(|a| kind(a) == kind(b))) {
            return Err(format!("phase {}: its bound {:?} is given twice", self.name, self.bounds[i]));
        }
        if (self.inside == Inside::Stacks) != self.depth().is_some() {
            return Err(format!(
                "phase {}: {}",
                self.name,
                if self.inside == Inside::Stacks { "its units hold stacks, and it bounds no stack depth" } else { "bounds a stack's depth, and its units hold no stacks" }
            ));
        }
        if self.output == Output::Claim && self.capacity().is_none() {
            return Err(format!("phase {}: its output is claimed, and it bounds no capacity", self.name));
        }
        if self.across == Across::Rounds && self.turns() < 2 {
            return Err(format!("phase {}: relates its units by rounds, and its shape bounds no turns", self.name));
        }
        Ok(())
    }
}

/// The axis an operation's items are independent along, so the executor may batch, cut into morsels, hand off and
/// split it (Operations §4, family G), or why they are not: an operation that is `Not` runs each phase whole and in
/// order. A claim of independence is checked: `Registry::check` runs a version at tilings in shuffled order against
/// the reference run whole, so items that are not independent write other facts there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Independence {
    Along(&'static str),
    Not(&'static str),
}

/// A params struct's layout, from its one declaration (`params!`).
#[derive(Clone, Copy)]
pub struct ParamsLayout {
    pub name: &'static str,
    pub fields: &'static [Field],
    pub size: usize,
}

impl ParamsLayout {
    pub const fn of<P: Params>() -> ParamsLayout {
        ParamsLayout { name: P::NAME, fields: P::FIELDS, size: P::SIZE }
    }

    /// Its UKL declaration: a `typedef`, then its size and each field's offset asserted against the Rust layout.
    pub fn ukl(&self) -> String {
        let mut s = format!("typedef struct {} {{\n", self.name);
        for f in self.fields {
            s += &format!("    {} {};\n", f.c, f.name);
        }
        s += &format!("}} {};\n", self.name);
        s += &format!("UKL_STATIC_ASSERT(sizeof({0}) == {1}, \"{0}: size\");\n", self.name, self.size);
        for f in self.fields {
            s += &format!("UKL_STATIC_ASSERT(UKL_OFFSETOF({0}, {1}) == {2}, \"{0}.{1}\");\n", self.name, f.name, f.at);
        }
        s
    }
}

/// The facts a written slot holds, read by meaning (F1): its rows as they lie, compared as a multiset (`Facts`), so
/// two versions agree when they wrote the same facts, whatever their order or ids. Given the slot's index, its bytes
/// and the launch's table.
pub type FactsFn = fn(&Table<'_>, usize, &[u8], Option<usize>) -> Vec<Vec<i64>>;

/// A slot's facts by meaning (F1): each row, with how many times the slot holds it, in no order. Two versions'
/// facts compare without sorting either (the host sorts nothing).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Facts(std::collections::HashMap<Vec<i64>, u32>);

impl Facts {
    pub fn of(rows: impl IntoIterator<Item = Vec<i64>>) -> Facts {
        rows.into_iter().collect()
    }

    /// The rows held, each as many times as held.
    pub fn len(&self) -> usize {
        self.0.values().map(|&n| n as usize).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// How many times `row` is held.
    pub fn count(&self, row: &[i64]) -> u32 {
        self.0.get(row).copied().unwrap_or(0)
    }

    /// Where `self` and `other` differ, for a refusal: a few rows each holds more times than the other.
    pub fn differ(&self, other: &Facts) -> String {
        let more = |a: &Facts, b: &Facts| a.0.iter().filter(|&(r, &n)| n > b.count(r)).map(|(r, _)| format!("{r:?}")).take(3).collect::<Vec<_>>().join(", ");
        // Each kind (a row's first value) where the two differ: its rows here, there, and those held more here.
        let mut kinds = std::collections::BTreeMap::<i64, (usize, usize, usize)>::new();
        for (r, &n) in &self.0 {
            let k = kinds.entry(r.first().copied().unwrap_or(-1)).or_default();
            k.0 += n as usize;
            k.2 += n.saturating_sub(other.count(r)) as usize;
        }
        for (r, &n) in &other.0 {
            kinds.entry(r.first().copied().unwrap_or(-1)).or_default().1 += n as usize;
        }
        let kinds = kinds.iter().filter(|(_, k)| k.2 > 0 || k.0 != k.1).map(|(c, k)| format!("{c}: {} against {}, {} more here", k.0, k.1, k.2)).collect::<Vec<_>>().join("; ");
        format!("{} rows against {} (by kind: {kinds}); held more here: [{}]; there: [{}]", self.len(), other.len(), more(self, other), more(other, self))
    }
}

/// Where two launches' facts differ, slot by slot (`Facts::differ`).
fn slots_differ(got: &[Facts], want: &[Facts]) -> String {
    if got.len() != want.len() {
        return format!("{} written slots against {}", got.len(), want.len());
    }
    got.iter().zip(want).enumerate().filter(|(_, (g, w))| g != w).map(|(i, (g, w))| format!("slot {i}: {}", g.differ(w))).collect::<Vec<_>>().join("; ")
}

impl FromIterator<Vec<i64>> for Facts {
    fn from_iter<I: IntoIterator<Item = Vec<i64>>>(rows: I) -> Facts {
        let mut held = std::collections::HashMap::new();
        for r in rows {
            *held.entry(r).or_insert(0) += 1;
        }
        Facts(held)
    }
}

impl std::fmt::Debug for Facts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_set().entries(self.0.iter().flat_map(|(r, &n)| std::iter::repeat_n(r, n as usize))).finish()
    }
}

/// An operation's interface, as UKL declares it (`operations.uglykl`, `<ukl/operation.h>`'s `DECLARE_KERNEL2`): its
/// name, its slots (each a buffer row: its access the slot's mode, its type its block's kind) and its params'
/// structure's name. Read into `interfaces` by the build; every version of the operation runs against it.
pub struct Interface {
    pub name: &'static str,
    pub slots: &'static [SlotSpec],
    /// Its slots' references (`REFERS` rows), which the operation writes in its header phase.
    pub refers: &'static [Refers],
    /// Its δ runs slots (`RUNS` rows), each begun in its header phase by the launch that writes it first.
    pub runs: &'static [RunsSlot],
    pub params: &'static str,
}

/// A δ runs slot its operation begins, as its interface declares it (`RUNS, slot, of, "field"` or `RUNS, slot,
/// shape, "name"`: AD-003 A4): the slot, and where its rows' shape comes from. Its header phase writes the header of
/// the slot's block when the launch is its first writer (the directory's record, `Directory::begun`), the room the
/// block's length in the descriptor table (`runs_cap`).
#[derive(Clone, Copy, Debug)]
pub struct RunsSlot {
    pub slot: usize,
    pub shape: RunsShape,
}

/// Where a runs slot's rows' shape comes from.
#[derive(Clone, Copy, Debug)]
pub enum RunsShape {
    /// The shape of the layer a params field names by its block id (the trace the rows change: `semi_change`'s A, the
    /// state `drop_parts` drops from). `NONE` there: no such layer, and the launch writes no rows: it does not begin
    /// the block.
    Of(&'static str),
    /// A shape the operation fixes (`fixed_shape`): a K-form relation's, the asks'.
    Fixed(&'static str),
    /// The shape of the runs region the named slot holds at params field `<slot>_at` (`replace_rows`' given rows: a
    /// runs block, or a plan block's section, AD-003 A5).
    Like(&'static str),
    /// Output `K` of the launch's group (its params' `group`): the shape the relations block (its slot `rels`) binds
    /// for it, in its shapes' table (`rerail_delta_twins::wave::shape_at`): a wave's head and `retract`, whose outputs
    /// are the run's relations.
    Rel(&'static str),
}

/// A `RUNS` row's `rel`: the slot `rels` and the params' `group` field, and output `k` of the group.
pub(crate) fn rel_slot(sig: &Signature, k: &str) -> Option<(usize, &'static Field, usize)> {
    let rels = sig.slots.iter().position(|s| s.name == "rels")?;
    let g = sig.params.fields.iter().find(|x| x.name == "group" && x.c == "uint32_t")?;
    let k: usize = k.parse().ok().filter(|&k| k < rerail_delta_twins::wave::OUTS)?;
    Some((rels, g, k))
}

/// A `RUNS` row's `like` slot and the params field its runs region lies at.
pub(crate) fn like_slot(sig: &Signature, slot: &str) -> Option<(usize, &'static Field)> {
    let k = sig.slots.iter().position(|s| s.name == slot)?;
    let at = format!("{slot}_at");
    let f = sig.params.fields.iter().find(|x| x.name == at && matches!(x.c, "uint32_t" | "uint64_t"))?;
    Some((k, f))
}

/// A shape an operation fixes for a runs slot, by its name in a `RUNS` row: `kform K`, the K-form relation `K`'s
/// (`kform::shape`); `asks`, an operator's asks' (`contract::asks_shape`); `blobs`, the blobs' rows' (`files::blobs_shape`).
pub fn fixed_shape(name: &str) -> Option<rerail_blocks::layer::ShapeW> {
    let shape = match name.split_once(' ') {
        Some(("kform", k)) => crate::kform::shape(k.parse().ok()?),
        None if name == "asks" => crate::contract::asks_shape(),
        None if name == "blobs" => crate::files::blobs_shape(),
        _ => return None,
    };
    shape.encode().ok()
}

/// A slot's references, as its operation's interface declares them (`REFERS, slot, field, "n"`: AD-003 A4): the
/// params' `n` pairs from field `field` on, each a block id then the offset in it, written in the slot's block's
/// reference table in the operation's header phase, the first the runner runs (`header`). A `NONE` id refers to
/// nothing.
#[derive(Clone, Copy, Debug)]
pub struct Refers {
    pub slot: usize,
    pub field: &'static str,
    pub n: usize,
}

/// The table of interfaces: one an operation, read from `operations.uglykl` (`build.rs`).
pub mod interfaces {
    use super::{Interface, Mode, Refers, RunsShape, RunsSlot, SlotSpec};
    use rerail_blocks::block::kind;
    include!(concat!(env!("OUT_DIR"), "/interfaces.rs"));
}

/// Whether two names are the same, in a constant.
const fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// What an operation is: its interface (its name, slots and params), shape, the axis its items are independent along,
/// and how its written slots' facts are read. Declared once, as a constant, from its UKL interface
/// (`Signature::of`); `Registry::declare` takes it.
pub struct Signature {
    pub name: &'static str,
    pub slots: &'static [SlotSpec],
    /// Its slots' references, written in its header phase (`Interface::refers`).
    pub refers: &'static [Refers],
    /// Its δ runs slots, begun in its header phase (`Interface::runs`).
    pub runs: &'static [RunsSlot],
    pub params: ParamsLayout,
    pub shape: &'static [Phase],
    pub independent: Independence,
    pub facts: FactsFn,
}

impl Signature {
    /// The signature of the operation `interface` declares: its params `params`, whose structure must be the one its
    /// `ARGS` row names, and more than `MAX_SLOTS` slots fail where it is declared (at compile time for a constant).
    pub const fn of(interface: &'static Interface, params: ParamsLayout, shape: &'static [Phase], independent: Independence, facts: FactsFn) -> Signature {
        assert!(same_name(interface.params, params.name), "an operation's params are not the structure its UKL interface names");
        Signature::parts(interface.name, interface.slots, interface.refers, interface.runs, params, shape, independent, facts)
    }

    /// A signature not declared in UKL: a test's own operation, or a host-built operation such as `UKL_CONE`.
    pub const fn new(
        name: &'static str,
        slots: &'static [SlotSpec],
        params: ParamsLayout,
        shape: &'static [Phase],
        independent: Independence,
        facts: FactsFn,
    ) -> Signature {
        Signature::parts(name, slots, &[], &[], params, shape, independent, facts)
    }

    #[allow(clippy::too_many_arguments)]
    const fn parts(
        name: &'static str,
        slots: &'static [SlotSpec],
        refers: &'static [Refers],
        runs: &'static [RunsSlot],
        params: ParamsLayout,
        shape: &'static [Phase],
        independent: Independence,
        facts: FactsFn,
    ) -> Signature {
        assert!(slots.len() <= MAX_SLOTS, "an operation binds at most 30 slots");
        Signature { name, slots, refers, runs, params, shape, independent, facts }
    }

    /// Whether the runner adds its header phase (AD-003 A4): it declares references or runs blocks to begin.
    pub const fn has_header(&self) -> bool {
        !self.refers.is_empty() || !self.runs.is_empty()
    }
}

/// An operation, by its place in the registry.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct OpId(u32);

/// A specialized stateful CPU implementation (e.g., Cranelift JIT, AOT monomorphized join class, or SIMD kernel),
/// registered alongside an operation's reference twin and verified against it by `Registry::check`.
pub trait NativeCpu: Send + Sync {
    /// How many items phase `phase` runs.
    fn items(&self, phase: usize, ctx: &Ctx<'_, '_, '_>) -> u32;
    /// Runs tile `tile` of phase `phase`.
    fn run(&self, phase: usize, ctx: &mut Ctx<'_, '_, '_>, tile: Tile);
    /// Whether round phase `phase` runs another turn (default `false`).
    fn again(&self, _phase: usize, _ctx: &mut Ctx<'_, '_, '_>) -> bool {
        false
    }
}

/// How a version runs.
#[derive(Clone)]
pub enum Impl {
    /// The Rust twin (`rerail_delta_twins`): the reference every other version is checked against.
    Twin(Twin),
    /// A host version (*0736: Operations* §10's host work: `answer_load`, the file layer as it is; `parse`, the rr
    /// parser, host for now): its phases run on the CPU over the slots as a twin's do, written in this crate because
    /// they call what the twins may not (the observer, the store's objects, the parser). The reference until a device
    /// version registers, checked against it.
    Host(Twin),
    /// A specialized hardcoded/AOT/JIT CPU version (e.g. Cranelift JIT or monomorphized join class), checked against
    /// the reference twin and dispatched on the CPU by `Runner`.
    NativeCpu(Arc<dyn NativeCpu>),
    /// UKL `source`, its kernels named from `entry` (`Kernels`): phase `p`'s `<entry>_<p>`, a thread an item; its item
    /// count's `<entry>_<p>_items`, and, for a phase by rounds, whether it runs again, `<entry>_<p>_again`.
    Ukl { source: &'static str, entry: &'static str },
    /// Dynamically lowered UKL `source` (e.g. runtime-generated `UklConeProgram`), compiled once per `(entry, digest)`
    /// on any compute backend (`Metal`, `CUDA`, `HIP`, `OpenCL`, or `RERAIL_GPU=cpu` via `ukl_vec` SSA JIT).
    UklDyn { source: Arc<str>, entry: Arc<str> },
    /// Compiled ahead and kept per machine (0395), found by its key.
    Compiled(ArtifactKey),
}

impl Impl {
    /// Whether this implementation runs UKL kernels on a compute device.
    pub fn is_ukl(&self) -> bool {
        matches!(self, Impl::Ukl { .. } | Impl::UklDyn { .. })
    }

    /// Its UKL `(source, entry)` pair, when `is_ukl()`.
    pub fn ukl_parts(&self) -> Option<(&str, &str)> {
        match self {
            Impl::Ukl { source, entry } => Some((source, entry)),
            Impl::UklDyn { source, entry } => Some((source.as_ref(), entry.as_ref())),
            _ => None,
        }
    }
}

/// A compiled artifact's key: the digest of its source, the library's fingerprint and its device.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ArtifactKey(pub [u8; 32]);

/// The processors a version runs on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Devices(pub u32);

impl Devices {
    pub const CPU: Devices = Devices(1);
    pub const METAL: Devices = Devices(2);
    pub const CUDA: Devices = Devices(4);
    pub const HIP: Devices = Devices(8);
    pub const OPENCL: Devices = Devices(16);
    pub const ALL: Devices = Devices(Self::CPU.0 | Self::METAL.0 | Self::CUDA.0 | Self::HIP.0 | Self::OPENCL.0);

    pub fn has(self, d: Devices) -> bool {
        self.0 & d.0 == d.0
    }
}

/// What a version needs of its processor: a SIMD width, matrix units, SVE2, device enqueue, coherent memory, ….
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Features(pub u64);

/// The most a version takes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Limits {
    pub items: u64,
    pub rows: u64,
    pub bytes: u64,
}

impl Limits {
    pub const NONE: Limits = Limits { items: u64::MAX, rows: u64::MAX, bytes: u64::MAX };
}

/// What the planner prices a version by.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CostKey(pub &'static str);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Reference,
    Candidate,
    Default,
}

/// One registered version of an operation, with what the planner and the executor choose it by (Operations §3).
#[derive(Clone)]
pub struct Version {
    pub op: OpId,
    pub name: &'static str,
    pub imp: Impl,
    pub devices: Devices,
    pub needs: Features,
    /// The shape it runs the work as: its phases on the six axes.
    pub shape: &'static [Phase],
    pub limits: Limits,
    pub cost: CostKey,
    pub status: Status,
}

impl Version {
    /// An operation's host version as its reference (`Impl::Host`), running the work as the signature's shape.
    pub fn host(op: OpId, name: &'static str, phases: Twin, shape: &'static [Phase]) -> Version {
        Version { imp: Impl::Host(phases), ..Version::twin(op, name, phases, shape) }
    }

    /// An operation's twin as its reference version, running the work as the signature's shape.
    pub fn twin(op: OpId, name: &'static str, twin: Twin, shape: &'static [Phase]) -> Version {
        Version {
            op,
            name,
            imp: Impl::Twin(twin),
            devices: Devices::CPU,
            needs: Features::default(),
            shape,
            limits: Limits::NONE,
            cost: CostKey(name),
            status: Status::Reference,
        }
    }

    /// A default UKL version running on `devices` (`Impl::Ukl`), checked against the operation's reference before
    /// registration.
    pub fn ukl(op: OpId, name: &'static str, source: &'static str, entry: &'static str, devices: Devices, shape: &'static [Phase]) -> Version {
        Version {
            op,
            name,
            imp: Impl::Ukl { source, entry },
            devices,
            needs: Features::default(),
            shape,
            limits: Limits::NONE,
            cost: CostKey(name),
            status: Status::Default,
        }
    }

    /// A specialized stateful CPU implementation as an operation's reference (for dynamically constructed operations
    /// whose reference carries compiled/lowered state, such as `ukl_cone`).
    pub fn native_reference(op: OpId, name: &'static str, cpu: Arc<dyn NativeCpu>, shape: &'static [Phase]) -> Version {
        Version {
            op,
            name,
            imp: Impl::NativeCpu(cpu),
            devices: Devices::CPU,
            needs: Features::default(),
            shape,
            limits: Limits::NONE,
            cost: CostKey(name),
            status: Status::Reference,
        }
    }

    /// A dynamically lowered UKL version (`Impl::UklDyn`), running on `devices`.
    pub fn ukl_dyn(op: OpId, name: &'static str, source: Arc<str>, entry: Arc<str>, devices: Devices, shape: &'static [Phase]) -> Version {
        Version {
            op,
            name,
            imp: Impl::UklDyn { source, entry },
            devices,
            needs: Features::default(),
            shape,
            limits: Limits::NONE,
            cost: CostKey(name),
            status: Status::Default,
        }
    }

    /// A specialized hardcoded/AOT/JIT CPU version (`Impl::NativeCpu`), checked against the reference before
    /// registration.
    pub fn native_cpu(op: OpId, name: &'static str, native: Arc<dyn NativeCpu>, shape: &'static [Phase]) -> Version {
        Version {
            op,
            name,
            imp: Impl::NativeCpu(native),
            devices: Devices::CPU,
            needs: Features::default(),
            shape,
            limits: Limits::NONE,
            cost: CostKey(name),
            status: Status::Default,
        }
    }
}

/// How the executor cuts a launch's phases: items a tile (0: one tile of every item), and the order the tiles run in
/// (a seed shuffles them; 0 runs them in order). An operation's result is correct at every tiling and order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tiling {
    pub tile: u32,
    pub seed: u64,
}

impl Tiling {
    pub const WHOLE: Tiling = Tiling { tile: 0, seed: 0 };
}

/// A launch to run: the blocks of its slots, in its signature's order, and its params' bytes.
pub struct Case {
    pub slots: Vec<BlockId>,
    pub params: Vec<u8>,
}

/// A version's check against its operation's reference: made only by `Registry::check`, and the only way a version
/// other than the reference is registered.
#[derive(Clone, Copy)]
pub struct Checked {
    op: OpId,
    name: &'static str,
}

impl Checked {
    pub(crate) fn matches(&self, op: OpId, name: &'static str) -> bool {
        self.op == op && self.name == name
    }
}

/// The operations and their versions.
#[derive(Default)]
pub struct Registry {
    ops: Vec<&'static Signature>,
    versions: Vec<Version>,
}

impl Registry {
    /// An operation, by its signature. Refused past `MAX_SLOTS` slots, under a name already declared, or with a phase
    /// that names no bound on its turns.
    pub fn declare(&mut self, sig: &'static Signature) -> Result<OpId, String> {
        if sig.slots.len() > MAX_SLOTS {
            return Err(format!("{}: {} slots; an operation binds at most {MAX_SLOTS}", sig.name, sig.slots.len()));
        }
        if self.ops.iter().any(|s| s.name == sig.name) {
            return Err(format!("{}: declared twice", sig.name));
        }
        // Its header phase is one (AD-003 A4: `refs` has no other).
        if sig.shape.is_empty() && !sig.has_header() {
            return Err(format!("{}: an operation's shape has at least one phase", sig.name));
        }
        for r in sig.refers {
            let field = sig.params.fields.iter().find(|f| f.name == r.field);
            if !sig.slots.get(r.slot).is_some_and(|s| matches!(s.mode, Mode::Write | Mode::ReadWrite)) {
                return Err(format!("{}: REFERS names slot {}, which it does not write and keep", sig.name, r.slot));
            }
            if field.is_none_or(|f| f.at + 8 * r.n > sig.params.size) {
                return Err(format!("{}: REFERS {}: {} pairs from field {} past its params ({})", sig.name, r.slot, r.n, r.field, sig.params.name));
            }
        }
        for r in sig.runs {
            // A run's pairs are its trace's facts (AD-004: a runs block is a member of its trace's chain).
            if !sig.slots.get(r.slot).is_some_and(|s| s.mode.writes() && s.kind == rerail_blocks::block::kind::FACTS) {
                return Err(format!("{}: RUNS names slot {}, which is not a facts block it writes", sig.name, r.slot));
            }
            match r.shape {
                RunsShape::Of(f) if !sig.params.fields.iter().any(|x| x.name == f && matches!(x.c, "uint32_t" | "uint64_t")) => {
                    return Err(format!("{}: RUNS {}: the shape of {f}, which is not a block id among its params ({})", sig.name, r.slot, sig.params.name));
                }
                RunsShape::Fixed(n) if fixed_shape(n).is_none() => return Err(format!("{}: RUNS {}: {n} is not a shape it fixes", sig.name, r.slot)),
                RunsShape::Like(n) if like_slot(sig, n).is_none() => return Err(format!("{}: RUNS {}: like {n}, which is not a slot with a {n}_at field among its params", sig.name, r.slot)),
                RunsShape::Rel(k) if rel_slot(sig, k).is_none() => return Err(format!("{}: RUNS {}: rel {k}, with no slot rels, no params field group, or past a group's outputs", sig.name, r.slot)),
                _ => {}
            }
        }
        Self::fits_bounds(sig, sig.shape)?;
        self.ops.push(sig);
        Ok(OpId(self.ops.len() as u32 - 1))
    }

    /// The operation `sig` declares: the one declared by that signature.
    pub fn find(&self, sig: &'static Signature) -> Option<OpId> {
        self.ops.iter().position(|s| std::ptr::eq(*s, sig)).map(|i| OpId(i as u32))
    }

    pub fn signature(&self, op: OpId) -> &'static Signature {
        self.ops[op.0 as usize]
    }

    /// The `i`-th operation declared, by its place (`None` past the last).
    pub fn signature_at(&self, i: u32) -> Option<&'static Signature> {
        self.ops.get(i as usize).copied()
    }

    /// Whether a twin's phases are its version's shape's (the shape it runs the work as, `Version::shape`): the same
    /// names, in order; a phase that runs again has a bound on its turns.
    fn fits(sig: &Signature, v: &Version, twin: Twin) -> Result<(), String> {
        let names = |p: &mut dyn Iterator<Item = &'static str>| p.collect::<Vec<_>>().join(", ");
        if v.shape.len() != twin.len() || v.shape.iter().zip(twin).any(|(p, t)| p.name != t.name) {
            return Err(format!(
                "{}: {}: the twin's phases ({}) are not its shape's ({})",
                sig.name,
                v.name,
                names(&mut twin.iter().map(|t| t.name)),
                names(&mut v.shape.iter().map(|p| p.name))
            ));
        }
        Self::fits_bounds(sig, v.shape)?;
        if let Some((p, _)) = v.shape.iter().zip(twin).find(|(p, t)| t.again.is_some() && p.turns() < 2) {
            return Err(format!("{}: phase {} runs again, and its shape bounds no turns", sig.name, p.name));
        }
        // A phase runs again exactly when its units relate by rounds (Operations §4: "rounds to a fixpoint").
        if let Some((p, t)) = v.shape.iter().zip(twin).find(|(p, t)| t.again.is_some() != (p.across == Across::Rounds)) {
            return Err(format!(
                "{}: phase {} {}",
                sig.name,
                p.name,
                if t.again.is_some() { "runs again, and its shape's units do not relate by rounds" } else { "relates its units by rounds, and its twin has no finisher" }
            ));
        }
        Ok(())
    }

    /// Whether a shape's bounds fit its axes (`Phase::fits_axes`), and a launch run again from its first phase (a
    /// capacity's `Rerun`) writes no slot it reads: what the first run wrote there would be read by the second.
    fn fits_bounds(sig: &Signature, shape: &[Phase]) -> Result<(), String> {
        for p in shape {
            p.fits_axes().map_err(|e| format!("{}: {e}", sig.name))?;
        }
        if let Some(p) = shape.iter().find(|p| p.capacity() == Some(Over::Rerun))
            && let Some(s) = sig.slots.iter().find(|s| s.mode == Mode::ReadWrite)
        {
            return Err(format!("{}: phase {} runs the launch again past a capacity, and slot {} is read and written", sig.name, p.name, s.name));
        }
        Ok(())
    }

    /// A UKL version's shape: it declares no twin's phases, so its own shape is what it runs by, its bounds fitting its
    /// axes. A kernel reports a slot's room (`OnDevice::run`); a bound on steps, a stack's depth or a sample is metered
    /// for twins only (a kernel's report of it is not built), so a UKL version declaring one is refused.
    fn fits_shape(sig: &Signature, v: &Version) -> Result<(), String> {
        Self::fits_bounds(sig, v.shape)?;
        if let Some(p) = v.shape.iter().find(|p| p.bounds.iter().any(|b| !matches!(b, Bound::Turns(_) | Bound::Capacity(_)))) {
            return Err(format!("{}: {}: phase {} has a bound its items report, metered for twins only", sig.name, v.name, p.name));
        }
        Ok(())
    }

    /// The version `device` runs `op` by: its default UKL version for the device's processors, else none.
    fn device_version(&self, op: OpId, device: &dyn Kernels) -> Option<&Version> {
        self.versions.iter().find(|v| v.op == op && v.status == Status::Default && v.imp.is_ukl() && v.devices.has(device.devices()))
    }

    /// An operation's reference: its twin (or host / stateful native CPU version), registered first and once.
    pub fn register_reference(&mut self, v: Version) -> Result<(), String> {
        let sig = *self.ops.get(v.op.0 as usize).ok_or("a version of an operation not declared")?;
        let twin_opt = match &v.imp {
            Impl::Twin(twin) | Impl::Host(twin) => Some(*twin),
            Impl::NativeCpu(_) => None,
            _ => return Err(format!("{}: {} is a reference but not the twin", sig.name, v.name)),
        };
        if v.status != Status::Reference {
            return Err(format!("{}: {} is registered as a reference with status {:?}", sig.name, v.name, v.status));
        }
        if !self.versions(v.op).is_empty() {
            return Err(format!("{}: a second reference ({})", sig.name, v.name));
        }
        if let Some(twin) = twin_opt {
            Self::fits(sig, &v, twin)?;
        } else {
            Self::fits_bounds(sig, v.shape)?;
        }
        self.versions.push(v);
        Ok(())
    }

    /// A version other than the reference, once a test has run it against the reference and found the same facts
    /// (`check`): `checked` names it.
    pub fn register(&mut self, v: Version, checked: Checked) -> Result<(), String> {
        let sig = *self.ops.get(v.op.0 as usize).ok_or("a version of an operation not declared")?;
        if checked.op != v.op || checked.name != v.name {
            return Err(format!("{}: {} was not the version checked ({})", sig.name, v.name, checked.name));
        }
        if v.status == Status::Reference {
            return Err(format!("{}: a second reference ({})", sig.name, v.name));
        }
        if self.versions(v.op).iter().any(|w| w.name == v.name) {
            return Err(format!("{}: version {} registered twice", sig.name, v.name));
        }
        self.versions.push(v);
        Ok(())
    }

    pub fn versions(&self, op: OpId) -> Vec<&Version> {
        self.versions.iter().filter(|v| v.op == op).collect()
    }

    pub(crate) fn reference(&self, op: OpId) -> Option<&Version> {
        self.versions.iter().find(|v| v.op == op && v.status == Status::Reference)
    }

    /// The version the CPU executor runs: a default native/twin version when one is registered, else the reference.
    fn cpu_version(&self, op: OpId) -> Option<&Version> {
        let cpu = |status| self.versions.iter().find(|v| v.op == op && v.status == status && matches!(v.imp, Impl::NativeCpu(_) | Impl::Twin(_) | Impl::Host(_)));
        cpu(Status::Default).or_else(|| cpu(Status::Reference))
    }

    /// Runs `candidate` and the reference on the launches `case` makes (each in a directory of its own), at each of
    /// `tilings`, and compares the facts every written slot holds after, by meaning (F1). The `Checked` it gives is
    /// what `register` takes. A UKL version runs on a device (`check_on`); a compiled one is not built.
    pub fn check(&self, candidate: &Version, case: &dyn Fn(&mut Directory) -> Case, tilings: &[Tiling]) -> Result<Checked, String> {
        self.check_with(candidate, None, case, tilings)
    }

    /// `check`, a UKL version run on `device` (the reference on the CPU, as ever).
    pub fn check_on(&self, candidate: &Version, device: &dyn Kernels, case: &dyn Fn(&mut Directory) -> Case, tilings: &[Tiling]) -> Result<Checked, String> {
        self.check_with(candidate, Some(device), case, tilings)
    }

    fn check_with(&self, candidate: &Version, device: Option<&dyn Kernels>, case: &dyn Fn(&mut Directory) -> Case, tilings: &[Tiling]) -> Result<Checked, String> {
        let sig = *self.ops.get(candidate.op.0 as usize).ok_or("a version of an operation not declared")?;
        let reference = self.reference(candidate.op).ok_or_else(|| format!("{}: no reference to check against", sig.name))?;
        match &candidate.imp {
            Impl::Twin(twin) | Impl::Host(twin) => Self::fits(sig, candidate, twin)?,
            Impl::NativeCpu(_) => Self::fits_bounds(sig, candidate.shape)?,
            Impl::Ukl { .. } | Impl::UklDyn { .. } => Self::fits_shape(sig, candidate)?,
            Impl::Compiled(_) => return Err(format!("{}: {} is compiled ahead, which is not built", sig.name, candidate.name)),
        }
        // A launch that refused its data (AD-002) is checked by its facts too: its control says why. Whether it raised
        // the stop word is not compared: a device's K0 raises it so a batch's later launches bail, its twin needs none.
        let run = |v: &Version, tiling: Tiling| -> Result<Vec<Facts>, String> {
            // Its small blocks in regions, as a run's are (`Bench::on`; decision 0749 3'a).
            let mut dir = Directory::default().with_regions();
            let c = case(&mut dir);
            execute_outcome(sig, v, &dir, &[(&c.slots, &c.params)], tiling, device, None)?;
            written_facts(sig, &dir, &c.slots)
        };
        let want = run(reference, Tiling::WHOLE)?;
        for &t in tilings {
            let got = run(candidate, t)?;
            if got != want {
                return Err(format!("{}: {} at {t:?} wrote other facts than the reference ({})", sig.name, candidate.name, slots_differ(&got, &want)));
            }
        }
        // Wide: the case made twice, run as one launch of two instances; each writes what the reference wrote when
        // the same two are made the same way (a fact may name a block) and each run alone.
        let two = |wide: bool, v: &Version| -> Result<Vec<Vec<Facts>>, String> {
            // Its small blocks in regions, as a run's are (`Bench::on`; decision 0749 3'a).
            let mut dir = Directory::default().with_regions();
            let (a, b) = (case(&mut dir), case(&mut dir));
            if wide {
                execute_outcome(sig, v, &dir, &[(&a.slots, &a.params), (&b.slots, &b.params)], Tiling::WHOLE, device, None)?;
            } else {
                for c in [&a, &b] {
                    execute_outcome(sig, v, &dir, &[(&c.slots, &c.params)], Tiling::WHOLE, device, None)?;
                }
            }
            [a, b].iter().map(|c| written_facts(sig, &dir, &c.slots)).collect()
        };
        let (want, got) = (two(false, reference)?, two(true, candidate)?);
        if let Some(k) = (0..2).find(|&k| got[k] != want[k]) {
            return Err(format!("{}: {} wrote other facts than the reference as instance {k} of a wide launch ({})", sig.name, candidate.name, slots_differ(&got[k], &want[k])));
        }
        Ok(Checked { op: candidate.op, name: candidate.name })
    }
}

/// The facts each written slot of a launch holds, by meaning (F1).
pub fn written_facts(sig: &Signature, dir: &Directory, slots: &[BlockId]) -> Result<Vec<Facts>, String> {
    let mut out = Vec::new();
    for (i, (spec, &id)) in sig.slots.iter().zip(slots).enumerate() {
        if !matches!(spec.mode, Mode::Write | Mode::ReadWrite) {
            continue;
        }
        // A runs slot its launch did not begin (it wrote no rows: AD-003 A4) has no facts.
        if sig.runs.iter().any(|r| r.slot == i) && !dir.begun(id) {
            out.push(Facts::of(Vec::new()));
            continue;
        }
        let mut l = dir.launch("facts", &[(id, false)])?;
        let (pins, table) = l.parts();
        // The block whole, and the body length its operation sealed (`Ctx::seal`), if it said one.
        let mut facts = (sig.facts)(&table, i, pins[0].bytes(), dir.sealed_len(id));
        // The header its operation wrote (AD-003 A4), word by word: its reference table's mark, count and references.
        if sig.refers.iter().any(|r| r.slot == i) {
            let b = pins[0].bytes();
            let n = rerail_blocks::gens::word::<u32>(b, rerail_blocks::gens::REFS_AT + 4) as usize;
            let words = (0..2 + 2 * n.min(rerail_blocks::gens::MAX_REFS)).map(|k| i64::from(rerail_blocks::gens::word::<u32>(b, rerail_blocks::gens::REFS_AT + 4 * k)));
            facts.push(std::iter::once(i64::MIN).chain(words).collect());
        }
        out.push(Facts::of(facts));
    }
    Ok(out)
}

/// The operations runner (0736, the runner's step 3): the one registry, every operation declared from its UKL interface
/// and its twin registered (`Runner::new`). Nothing runs an operation but the runner: a caller asks it to run one by
/// its signature (`run`), and it takes the operation's implementation from the registry (today the twin, on the
/// CPU; a device's checked UKL version by `run_on`), pins its slots, writes its descriptor table and runs it.
pub struct Runner {
    reg: Registry,
    /// The device it runs on (`Runner::on`), each operation's checked UKL version there; none: the CPU, the twins.
    device: Option<std::rc::Rc<dyn Kernels>>,
    /// A mixed runner's seed (`Runner::mixed`), then each launch's, and its launches on the CPU and on the device.
    mix: Option<Mix>,
    /// Its launches so far (`run`, and each `MAX_WIDE` of a `run_wide`), wherever each ran.
    launched: std::sync::atomic::AtomicU64,
    /// Placement's costs (AD-003 A1): each operation's measured cost per byte on each side, the link's per byte.
    costs: crate::place::Costs,
}

/// Each launch of a mixed runner on the CPU or its device, by a seed (`Runner::mixed`).
struct Mix {
    seed: std::sync::atomic::AtomicU64,
    on: [std::sync::atomic::AtomicU64; 2],
}

impl Runner {
    /// A block of `kind` holding the host's own inputs, `bytes` body bytes filled by `fill`: the values the host
    /// originates (paths it was asked, places it put files at), never one it read from a block. They enter as a
    /// launch's input, written once at binding (AD-003's rule 4); every other block begins in the operation that
    /// fills it (A4).
    pub fn input(&self, dir: &mut Directory, kind: u32, bytes: usize, fill: impl FnOnce(&mut [u8])) -> Result<BlockId, String> {
        let id = dir.make(kind, bytes.max(8));
        self.fill_input(dir, id, fill)
    }

    /// `input`, the block placed at `place` (`dir::PLACE_KEPT`: the run's answer kept across processes, AD-003 A6).
    pub fn input_placed(&self, dir: &mut Directory, place: u32, kind: u32, bytes: usize, fill: impl FnOnce(&mut [u8])) -> Result<BlockId, String> {
        let id = dir.make_placed(place, kind, bytes.max(8), 0)?;
        self.fill_input(dir, id, fill)
    }

    /// Block `id`, just made, filled by `fill` through a write pin; let go when it cannot be pinned.
    pub(crate) fn fill_input(&self, dir: &mut Directory, id: BlockId, fill: impl FnOnce(&mut [u8])) -> Result<BlockId, String> {
        let b = dir.block(id).expect("just made");
        let pinned = rerail_blocks::region::pin_block(&b, "a launch's input", true);
        match pinned {
            Ok(mut w) => {
                fill(w.bytes_mut().expect("a write pin"));
                Ok(id)
            }
            Err(e) => {
                drop(b);
                dir.release(id);
                Err(e)
            }
        }
    }

    /// A runner with no delta operations registered yet, only `uglycl_gate` so UglyCL programs can combine whatever
    /// operations the caller declares and registers (`declare`, `register_reference`, `check_and_register`).
    pub fn empty() -> Result<Runner, String> {
        let mut reg = Registry::default();
        crate::program::register(&mut reg)?;
        Ok(Runner { reg, device: None, mix: None, launched: 0.into(), costs: Default::default() })
    }

    /// `Runner::empty` attached to `device`, with `uglycl_gate`'s UKL version checked and registered on `device`.
    pub fn empty_on(device: Box<dyn Kernels>) -> Result<Runner, String> {
        let mut r = Runner::empty()?;
        crate::ukl::register_gate_on(&mut r.reg, &*device)?;
        r.device = Some(std::rc::Rc::from(device));
        Ok(r)
    }

    /// Declares an operation in this runner's registry.
    pub fn declare(&mut self, sig: &'static Signature) -> Result<OpId, String> {
        self.reg.declare(sig)
    }

    /// Registers an operation's reference version (twin or host) in this runner's registry.
    pub fn register_reference(&mut self, v: Version) -> Result<(), String> {
        self.reg.register_reference(v)
    }

    /// Checks `v` against its operation's reference (on the runner's device when `Impl::Ukl`, else on CPU) across
    /// `cases` and `tilings`, and registers it on success.
    pub fn check_and_register(&mut self, v: Version, cases: &[fn(&mut Directory) -> Case], tilings: &[Tiling]) -> Result<(), String> {
        if cases.is_empty() {
            return Err(format!("{}: no check cases provided", v.name));
        }
        let mut checked = None;
        for case in cases {
            checked = Some(match (&v.imp, &self.device) {
                (Impl::Ukl { .. } | Impl::UklDyn { .. }, Some(d)) => self.reg.check_on(&v, &**d, case, tilings)?,
                (Impl::Ukl { .. } | Impl::UklDyn { .. }, None) => return Err(format!("{}: UKL version requires a device on the runner", v.name)),
                _ => self.reg.check(&v, case, tilings)?,
            });
        }
        self.reg.register(v, checked.expect("at least one case"))
    }

    /// The runner's attached compute device, if any.
    pub fn device(&self) -> Option<&dyn Kernels> {
        self.device.as_deref()
    }

    /// The engine's runner: each module's operations declared and their twins registered as references, here alone.
    pub fn new() -> Result<Runner, String> {
        let mut reg = Registry::default();
        crate::trace::register(&mut reg)?;
        crate::cache::register(&mut reg)?;
        crate::answer::register(&mut reg)?;
        crate::intern::register(&mut reg)?;
        crate::k0::register(&mut reg)?;
        crate::drop::register(&mut reg)?;
        crate::semi::register(&mut reg)?;
        crate::house::register(&mut reg)?;
        crate::refs::register(&mut reg)?;
        crate::chains::register(&mut reg)?;
        crate::wave::register(&mut reg)?;
        crate::program::register(&mut reg)?;
        Ok(Runner { reg, device: None, mix: None, launched: 0.into(), costs: Default::default() })
    }

    /// Where the blocks a run on it makes live (`Kernels::memory`): `None`, the host's memory.
    pub fn memory(&self) -> Option<crate::dir::Slabs> {
        self.device.as_ref().and_then(|d| d.memory())
    }

    /// The bytes its device's domain's copies may hold (`Kernels::budget`).
    pub fn budget(&self) -> Option<u64> {
        self.device.as_ref().and_then(|d| d.budget())
    }

    /// A runner on `device`: every operation's UKL version checked there against its twin and registered
    /// (`crate::ukl::register_on`), so `run` runs it there; an operation with none (a host version's) runs its twin.
    pub fn on(device: Box<dyn Kernels>) -> Result<Runner, String> {
        let mut r = Runner::new()?;
        crate::ukl::register_on(&mut r.reg, &*device)?;
        r.device = Some(std::rc::Rc::from(device));
        Ok(r)
    }

    /// A runner of a test's own registry (its own operations and versions).
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn of(reg: Registry) -> Runner {
        Runner { reg, device: None, mix: None, launched: 0.into(), costs: Default::default() }
    }

    /// A runner on `device` (`Runner::on`) that runs each launch there or on the CPU, picked by `seed`: both read and
    /// write the same blocks where they lie, so a run's result is the same whichever runs each launch.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn mixed(device: Box<dyn Kernels>, seed: u64) -> Result<Runner, String> {
        let mut r = Runner::on(device)?;
        r.mix = Some(Mix { seed: seed.into(), on: [0.into(), 0.into()] });
        Ok(r)
    }

    /// Opens a batch in `dir` on its device (AD-001): its UKL launches queued into one command from now on, flushed
    /// when the host reaches a block one of them uses and at `close_batch`. A runner of the CPU alone opens none.
    pub fn open_batch(&self, dir: &Directory) {
        if let Some(d) = &self.device {
            dir.open_batch(std::rc::Rc::clone(d));
        }
    }

    /// Whether it runs on the CPU alone (its twins): no device, so a read of a block's words costs no flush.
    pub fn on_cpu(&self) -> bool {
        self.device.is_none()
    }

    /// Its launches so far, wherever each ran: what a test counts a run's launches by (L4: an identity run's are its
    /// checks alone).
    pub fn launches(&self) -> u64 {
        self.launched.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// A mixed runner's launches so far, on the CPU and on its device.
    pub fn mixed_launches(&self) -> Option<[u64; 2]> {
        use std::sync::atomic::Ordering::Relaxed;
        self.mix.as_ref().map(|m| [m.on[0].load(Relaxed), m.on[1].load(Relaxed)])
    }

    /// Its registry: what is declared and registered (to check a version against the reference, to list versions).
    pub fn registry(&self) -> &Registry {
        &self.reg
    }

    /// A version other than the reference, checked against it (`Registry::check`), registered in the runner's
    /// registry: a default one is what the runner runs from then on.
    pub fn register(&mut self, v: Version, checked: Checked) -> Result<(), String> {
        self.reg.register(v, checked)
    }

    /// The operation `sig` declares, by its place in the registry (a version of it names it); an operation never
    /// declared is an error.
    pub fn op(&self, sig: &'static Signature) -> Result<OpId, String> {
        self.reg.find(sig).ok_or_else(|| format!("{}: not declared in the runner's registry", sig.name))
    }

    /// Runs the operation `sig` declares on the CPU (`run_cpu`): on the blocks `slots` name, with `params`' bytes,
    /// its phases cut by `tiling`.
    pub fn run(&self, dir: &Directory, sig: &'static Signature, slots: &[BlockId], params: &[u8], tiling: Tiling) -> Result<(), String> {
        self.run_guarded(dir, sig, slots, params, tiling, None)
    }

    /// `run` under `guard`: where its words do not hold, the launch runs no item of any phase. On a device its
    /// command's first kernel reads them there (`delta_guard`), with no wait for the host; on the CPU the host reads
    /// them first.
    pub fn run_guarded(&self, dir: &Directory, sig: &'static Signature, slots: &[BlockId], params: &[u8], tiling: Tiling, guard: Option<&Guard>) -> Result<(), String> {
        if guard.is_some_and(|g| g.words.len() > MAX_GUARD) {
            return Err(format!("{}: a guard of more than {MAX_GUARD} words", sig.name));
        }
        self.launched.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let device = self.device.as_ref().filter(|_| {
            let Some(m) = &self.mix else { return true };
            use std::sync::atomic::Ordering::Relaxed;
            let s = rerail_blocks::layer::mix(m.seed.fetch_add(1, Relaxed));
            m.on[(s & 1) as usize].fetch_add(1, Relaxed);
            s & 1 == 1
        });
        let op = self.op(sig)?;
        let cpu = || self.reg.cpu_version(op).ok_or_else(|| format!("{}: no twin registered", sig.name));
        match device.and_then(|d| self.reg.device_version(op, &**d).map(|v| (d, v))) {
            Some((d, v)) => execute(sig, v, dir, &[(slots, params)], tiling, Some(&**d), guard),
            None => execute(sig, cpu()?, dir, &[(slots, params)], tiling, None, guard),
        }
    }

    /// Runs the operation `sig` declares as one launch over the instances `wide` (each its slots and params, no block
    /// in two), on the device when the runner has one (`Runner::run`): every phase over all their items at once, each
    /// item its instance's. Past `MAX_WIDE` instances, a launch each `MAX_WIDE`.
    pub fn run_wide(&self, dir: &Directory, sig: &'static Signature, wide: &Wide<'_>, tiling: Tiling) -> Result<(), String> {
        let op = self.op(sig)?;
        for part in wide.chunks(MAX_WIDE) {
            self.launched.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let sig_of = self.reg.signature(op);
            let device = self.device.as_ref().filter(|d| {
                let Some(m) = &self.mix else {
                    // Placement (A1): the cheaper side by its measured costs and the inputs' residency.
                    return self.costs.choose(sig_of.name, need_of(dir, sig_of, part, d.domain())) == crate::place::Side::Device;
                };
                use std::sync::atomic::Ordering::Relaxed;
                let s = rerail_blocks::layer::mix(m.seed.fetch_add(1, Relaxed));
                m.on[(s & 1) as usize].fetch_add(1, Relaxed);
                s & 1 == 1
            });
            let sig = self.reg.signature(op);
            let began = std::time::Instant::now();
            let work = need_of(dir, sig, part, 0).work;
            match device.and_then(|d| self.reg.device_version(op, &**d).map(|v| (d, v))) {
                Some((d, v)) => {
                    let queued = dir.batching().is_some();
                    execute(sig, v, dir, part, tiling, Some(&**d), None)?;
                    // A launch run at once is measured; a queued one's time is its batch's.
                    if !queued {
                        self.costs.record(sig.name, crate::place::Side::Device, work, began.elapsed().as_nanos() as u64);
                    }
                }
                None => {
                    execute(sig, self.reg.cpu_version(op).ok_or_else(|| format!("{}: no twin registered", sig.name))?, dir, part, tiling, None, None)?;
                    self.costs.record(sig.name, crate::place::Side::Cpu, work, began.elapsed().as_nanos() as u64);
                }
            }
        }
        Ok(())
    }

    /// Runs an explicit `Version` (such as a dynamically lowered `Impl::UklDyn` cone kernel or a specialized
    /// `Impl::NativeCpu` flavor) through the full executor pipeline: pinning, descriptor table, AD-001 batching when a
    /// batch is open on `dir`, AD-003 residency, and automatic `Over::Rerun` capacity growth.
    pub fn run_version(&self, dir: &Directory, sig: &'static Signature, v: &Version, slots: &[BlockId], params: &[u8], tiling: Tiling) -> Result<(), String> {
        self.launched.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let device = v.imp.is_ukl().then_some(self.device.as_deref()).flatten();
        execute(sig, v, dir, &[(slots, params)], tiling, device, None)
    }

    /// Runs the operation `sig` declares on `device` (`run_on`): its checked UKL version there, else its twin.
    pub fn run_on(&self, dir: &Directory, sig: &'static Signature, device: &dyn Kernels, slots: &[BlockId], params: &[u8], tiling: Tiling) -> Result<(), String> {
        run_on(&self.reg, dir, self.op(sig)?, device, slots, params, tiling)
    }
}

/// Runs `op` on the CPU: its default twin, else its reference, on the blocks `slots` name, with `params`' bytes, its
/// phases cut by `tiling`. The runner's (`Runner::run`): nothing else calls it but the registry's own tests.
///
/// Every slot is pinned first, by its mode, naming the operation, and every block a slot refers to is pinned to read;
/// the CPU's descriptor table of those is written (`Directory::launch`). If any cannot be (a second writer, a writer
/// beside a reader, a write of a frozen block, the wrong kind of block), the operation does not start, every pin
/// taken so far is let go, and the `Err` names the operation, the slot and what holds its block.
pub(crate) fn run_cpu(reg: &Registry, dir: &Directory, op: OpId, slots: &[BlockId], params: &[u8], tiling: Tiling) -> Result<(), String> {
    let sig = reg.signature(op);
    let v = reg.cpu_version(op).ok_or_else(|| format!("{}: no twin registered", sig.name))?;
    execute(sig, v, dir, &[(slots, params)], tiling, None, None)
}

/// Runs `op` on `device`: its default UKL version for the device's processors (a version is registered only once
/// checked against the twin), else its twin on the CPU (`run_cpu`). Its slots pinned and its descriptor table made as
/// `run_cpu`'s, then handed to the device (E1, E2) until its work completes. The runner's (`Runner::run_on`).
pub(crate) fn run_on(reg: &Registry, dir: &Directory, op: OpId, device: &dyn Kernels, slots: &[BlockId], params: &[u8], tiling: Tiling) -> Result<(), String> {
    let sig = reg.signature(op);
    match reg.device_version(op, device) {
        Some(v) => execute(sig, v, dir, &[(slots, params)], tiling, Some(device), None),
        None => run_cpu(reg, dir, op, slots, params, tiling),
    }
}

/// The words a launch runs under (UglyCL's guard of a loop the device ends, decision 0731): control words of block
/// `ctl`'s body, each by its place, that must each be non-zero (or zero, where negated) for the launch to run any item.
#[derive(Clone, Debug)]
pub struct Guard {
    pub ctl: BlockId,
    pub words: Vec<(u32, bool)>,
}

/// The words a guard reads at most (`<ukl/delta/op.h>`'s `GuardP`).
pub const MAX_GUARD: usize = 8;

/// Whether `g` holds, its words read on the host (a twin's launch): the batch a queued launch writes them in flushed
/// first.
fn guard_holds(dir: &Directory, g: &Guard) -> Result<bool, String> {
    let (Some(lo), Some(hi)) = (g.words.iter().map(|w| w.0).min(), g.words.iter().map(|w| w.0).max()) else { return Ok(true) };
    dir.flush_for("a launch's guard", &[g.ctl])?;
    let r = dir.read_range("a launch's guard", g.ctl, rerail_blocks::gens::BODY_AT + 4 * lo as usize, 4 * (hi - lo + 1) as usize)?;
    let b = r.bytes();
    Ok(g.words.iter().all(|&(w, negated)| {
        let at = 4 * (w - lo) as usize;
        (u32::from_le_bytes(b[at..at + 4].try_into().expect("4 bytes")) != 0) != negated
    }))
}

/// A device a UKL version's kernels run on (E3), given by the crate above that holds one (its compiler, its queue):
/// this crate makes the launch and drives its phases, and launches nothing itself (B§7).
pub trait Kernels {
    /// The processors it is: a version runs on it when its `devices` has them.
    fn devices(&self) -> Devices;
    /// The memory domain its kernels read (0: the host's, each block read in place; 1 and up, a discrete GPU's, each
    /// block's replica there, `Directory::replicate`).
    fn domain(&self) -> u32;
    /// Binds `launch` on the device: its descriptor table there (E2, `gens::device_table`), over every block the
    /// launch pins (each instance's slots first, in order), that table's block handed to `fence` (E1); the kernels'
    /// other arguments are each instance of `wide`'s slots (their block ids, in order) and params. Each slot's block is
    /// bound up to its instance's `rooms` capacity at least (its kernels claim past its used bytes within it). The
    /// launch's own pins are handed to `fence` after.
    fn bind(&self, launch: &Launch, fence: &Arc<Fence>, wide: &[Instance<'_>], rooms: &[Meter]) -> Result<Box<dyn OnDevice>, String>;
    /// Whether its open batch (AD-001) takes one more launch of `w` instances of `ns` slots (else it is flushed first).
    fn batch_room(&self, w: usize, ns: usize) -> bool;
    /// A copy of `len` bytes in its memory domain's own memory, for a block a launch there reaches (AD-003's
    /// residency): `None` on a device in the host's domain, which reads blocks where they lie.
    fn replica(&self, _len: usize) -> Option<Box<dyn rerail_blocks::region::Mirror>> {
        None
    }
    /// Where the blocks a run makes should live, when not in the host's own memory (AD-003's residency, R5): a
    /// managed device's memory, which the host addresses and the driver migrates. `None`: the host's.
    fn memory(&self) -> Option<crate::dir::Slabs> {
        None
    }
    /// The bytes its memory domain's copies may hold (0440 §7.3): `None` in the host's domain, or with no bound.
    fn budget(&self) -> Option<u64> {
        None
    }
    /// Commits its open batch's command and waits for it: whether each launch queued (in order) was skipped, an
    /// earlier one of the batch having stopped it (`OnDevice::encode`). No batch open: none.
    fn flush_batch(&self) -> Result<BatchAnswer, String>;
}

/// A batch's answer (AD-003 A3), read once at its end: whether each launch queued (in order) was skipped, the launch
/// whose refusal stopped the batch and how (1 faulted, 2 overflowed: AD-001's stop word, its reason), and the launches
/// run (a counter).
#[derive(Default, Debug)]
pub struct BatchAnswer {
    pub skipped: Vec<bool>,
    pub refused: Option<(u32, u32)>,
    pub launches: u32,
}

/// A launch bound on a device (`Kernels::bind`).
pub trait OnDevice {
    /// Runs the phases `phases` of `source`'s kernels named `{entry}_{phase}` as one command, and waits for it: each
    /// phase's count kernel (`_items`), then its kernel over that many items (a thread an item, or a threadgroup an
    /// item for a `Threadgroup` phase), each turn of a phase that runs again followed by its `_again` kernel, up to its
    /// bound on turns; each phase over every instance's items at once (a wide launch). An instance's slots' capacities
    /// are its `rooms` meter's `capacity` (how far each block's allocations may reach) and their fronts `fronts`, which
    /// its claims move; an item that found one too small wrote nothing past it and recorded what it needs, into
    /// `needs`, and no phase of its instance after it did work (0736 D6: the executor grows the blocks and runs that
    /// instance again). The turns each phase ran, the most of any instance's; and each phase's items, every
    /// instance's (its last turn's, for a phase that runs again).
    /// Under `guard`, its command's first kernel (`delta_guard`) reads the guard's words, and where they do not hold no
    /// phase of any instance runs an item.
    fn program(&mut self, source: &str, entry: &str, phases: &[DevicePhase], rooms: &mut [Meter], guard: Option<&Guard>) -> Result<(Vec<u32>, Vec<u64>), String>;
    /// `program`, queued into the device's open batch (one opened for it when none is: AD-001) and not waited for:
    /// the launch's written slots (`written`, by slot) take their fronts from the batch's launches before it, on the
    /// device; an instance that overflows or faults stops every later launch of the batch (each then skipped).
    fn encode(&mut self, source: &str, entry: &str, phases: &[DevicePhase], rooms: &[Meter], written: &[bool], guard: Option<&Guard>) -> Result<(), String>;
    /// After its batch was flushed, what `program` returns: the meters' needs and fronts read back, each phase's turns
    /// and items.
    fn read_back(&mut self, entry: &str, phases: &[DevicePhase], rooms: &mut [Meter]) -> Result<(Vec<u32>, Vec<u64>), String>;
}

/// A phase as a device queues it (`OnDevice::program`).
#[derive(Clone, Copy, Debug)]
pub struct DevicePhase {
    pub name: &'static str,
    /// An item a threadgroup's (`Unit::Threadgroup`), else a lane's.
    pub group: bool,
    /// Its turns at most: 1, or a round phase's bound.
    pub turns: u32,
    /// Whether it runs again (`Across::Rounds`): its `_again` kernel after each turn.
    pub rounds: bool,
}

impl DevicePhase {
    /// A version's phase as its device runs it.
    pub fn of(p: &Phase) -> DevicePhase {
        let rounds = p.across == Across::Rounds;
        DevicePhase { name: p.name, group: p.unit == Unit::Threadgroup, turns: if rounds { p.turns() } else { 1 }, rounds }
    }
}

/// What runs a version's phases: its twin's calls, or a device's kernels.
trait Runs {
    fn items(&mut self, p: usize) -> Result<u32, String>;
    fn run(&mut self, p: usize, t: Tile) -> Result<(), String>;
    /// Whether phase `p` runs again (a phase by rounds; asked after each turn).
    fn again(&mut self, p: usize) -> Result<bool, String>;
    /// The meter of its items' bounded work, where they report it (a twin's; a kernel's report is not built).
    fn meter(&mut self) -> Option<&mut Meter>;
}

struct TwinRuns<'s, 'p, 't> {
    ctx: Ctx<'s, 'p, 't>,
    twin: Twin,
    /// A twin's, not a host version's: its phases are watched for the heap (in tests, `heap_watch`).
    watched: bool,
    name: &'static str,
}

/// `f`, its heap allocations failing the run when `on` (the crate's tests' `heap_watch`); elsewhere `f`.
#[cfg(test)]
use crate::heap_watch::during as heap_watched;
#[cfg(not(test))]
fn heap_watched<R>(_on: bool, _what: &str, f: impl FnOnce() -> R) -> R {
    f()
}

impl Runs for TwinRuns<'_, '_, '_> {
    fn items(&mut self, p: usize) -> Result<u32, String> {
        let (twin, ctx) = (self.twin, &self.ctx);
        Ok(heap_watched(self.watched, &format!("{} items {p}", self.name), || (twin[p].items)(ctx)))
    }
    fn run(&mut self, p: usize, t: Tile) -> Result<(), String> {
        let (twin, ctx) = (self.twin, &mut self.ctx);
        heap_watched(self.watched, &format!("{} run {p}", self.name), || (twin[p].run)(ctx, t));
        Ok(())
    }
    fn again(&mut self, p: usize) -> Result<bool, String> {
        let (twin, ctx) = (self.twin, &mut self.ctx);
        Ok(heap_watched(self.watched, &format!("{} again {p}", self.name), || twin[p].again.is_some_and(|again| again(ctx))))
    }
    fn meter(&mut self) -> Option<&mut Meter> {
        Some(&mut *self.ctx.meter)
    }
}

struct NativeRuns<'s, 'p, 't, 'n> {
    ctx: Ctx<'s, 'p, 't>,
    native: &'n dyn NativeCpu,
}

impl Runs for NativeRuns<'_, '_, '_, '_> {
    fn items(&mut self, p: usize) -> Result<u32, String> {
        Ok(self.native.items(p, &self.ctx))
    }
    fn run(&mut self, p: usize, t: Tile) -> Result<(), String> {
        self.native.run(p, &mut self.ctx, t);
        Ok(())
    }
    fn again(&mut self, p: usize) -> Result<bool, String> {
        Ok(self.native.again(p, &mut self.ctx))
    }
    fn meter(&mut self) -> Option<&mut Meter> {
        Some(&mut *self.ctx.meter)
    }
}

/// A UKL version's kernels on a bound launch.
/// Item `i` of a shuffle of `0..n` by `seed` (Fisher–Yates, splitmix64): the order tiles run in.
fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut z = seed;
    for i in (1..n).rev() {
        z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let j = (rerail_blocks::layer::mix(z) % (i as u64 + 1)) as usize;
        order.swap(i, j);
    }
    order
}

fn execute(sig: &'static Signature, v: &Version, dir: &Directory, wide: &Wide<'_>, tiling: Tiling, device: Option<&dyn Kernels>, guard: Option<&Guard>) -> Result<(), String> {
    if execute_outcome(sig, v, dir, wide, tiling, device, guard)? { Err(format!("{}: refused its data: its control says how", sig.name)) } else { Ok(()) }
}

/// `execute`'s launch, and whether an instance refused its data (AD-002: over, its control saying why), on the CPU or
/// a device alike; `check` runs a refused case to its facts.
fn execute_outcome(sig: &'static Signature, v: &Version, dir: &Directory, wide: &Wide<'_>, tiling: Tiling, device: Option<&dyn Kernels>, guard: Option<&Guard>) -> Result<bool, String> {
    execute_from(sig, v, dir, wide, tiling, device, guard, false)
}

/// `execute_outcome`, over instances whose params already hold their begins (`begun`: a launch run as two narrower
/// ones, each half's instances begun as the whole launch gave them, decision 0749 rule 2), or not.
#[allow(clippy::too_many_arguments)]
fn execute_from(sig: &'static Signature, v: &Version, dir: &Directory, wide: &Wide<'_>, tiling: Tiling, device: Option<&dyn Kernels>, guard: Option<&Guard>, begun: bool) -> Result<bool, String> {
    // A launch on the CPU, logged as the device's are (`RERAIL_KERNEL_TIMES`), so a run's launches are counted whole.
    if device.is_none() && std::env::var_os("RERAIL_KERNEL_TIMES").is_some() {
        eprintln!("delta-launch {} on the CPU ({} wide)", sig.name, wide.len());
    }
    for &(slots, params) in wide {
        if slots.len() != sig.slots.len() {
            return Err(format!("{}: {} blocks for {} slots", sig.name, slots.len(), sig.slots.len()));
        }
        if params.len() != if begun { begins_at(sig) + 8 } else { sig.params.size } {
            return Err(format!("{}: {} bytes of params for {} ({})", sig.name, params.len(), sig.params.name, sig.params.size));
        }
        for (i, (spec, &id)) in sig.slots.iter().zip(slots).enumerate() {
            let b = dir.block(id).ok_or_else(|| format!("{} could not start: slot {i} ({}): {id} is held by nothing", sig.name, spec.name))?;
            let kind = b.header().kind;
            if kind != spec.kind && spec.kind != rerail_blocks::block::kind::ANY {
                return Err(format!("{} could not start: slot {i} ({}) takes a block of kind {}, given one of kind {kind}", sig.name, spec.name, spec.kind));
            }
        }
    }
    if wide.len() > MAX_WIDE {
        return Err(format!("{}: a launch of {} instances, past {MAX_WIDE}", sig.name, wide.len()));
    }
    // Its runs slots' begins, in each instance's params' tail (AD-003 A4): the header phase writes their headers. A
    // device with a domain of its own runs it over copies there, whose memory may hold earlier bytes.
    let copied = device.is_some_and(|d| d.domain() != 0);
    let tailed: Vec<Vec<u8>> = if sig.runs.is_empty() || begun { Vec::new() } else { wide.iter().map(|&(s, p)| with_begins(sig, dir, s, p, copied)).collect() };
    let with: Vec<(&[BlockId], &[u8])> = wide.iter().zip(tailed.iter().map(|p| &p[..]).chain(std::iter::repeat(&[][..]))).map(|(&(s, p), t)| (s, if sig.runs.is_empty() || begun { p } else { t })).collect();
    let wide = &with[..];
    // Items that are not independent run whole and in order, whatever tiling is asked: only an operation that says
    // the axis its items are independent along is cut into tiles and run in any order.
    let tiling = match sig.independent {
        Independence::Along(_) => tiling,
        Independence::Not(_) => Tiling::WHOLE,
    };
    // A launch under a guard that runs on the CPU: the host reads its words first, and one that fails runs nothing.
    let devices = v.imp.is_ukl() && device.is_some();
    if let Some(g) = guard.filter(|_| !devices)
        && !guard_holds(dir, g)?
    {
        return Ok(false);
    }
    let guard = guard.filter(|_| devices);
    // A UKL launch with a batch open is queued (AD-001): finished, and run again where it needs room, at the flush.
    if let (Some((source, entry)), Some(_)) = (v.imp.ukl_parts(), device)
        && let Some(d) = dir.batching()
    {
        let owned: Vec<(Vec<BlockId>, Vec<u8>)> = wide.iter().map(|&(s, p)| (s.to_vec(), p.to_vec())).collect();
        let (source, entry) = match &v.imp {
            Impl::Ukl { source, entry } => (std::borrow::Cow::Borrowed(*source), std::borrow::Cow::Borrowed(*entry)),
            _ => (std::borrow::Cow::Owned(source.to_owned()), std::borrow::Cow::Owned(entry.to_owned())),
        };
        return queue(dir, Queue { sig, v: v.clone(), wide: owned, source, entry, reran: 0, guard: guard.cloned() }, d).map(|()| false);
    }
    // Its launches count in the open evaluation, or in one of its own (0601).
    let _evaluation = dir.evaluation(crate::dir::LAUNCH_BUDGET);
    // The instances still to run: each runs again, alone among those that ran, while it needs room.
    let mut pending: Vec<usize> = (0..wide.len()).collect();
    let (mut reran, mut refused) = (0, false);
    loop {
        let run: Vec<(&[BlockId], &[u8])> = pending.iter().map(|&j| wide[j]).collect();
        let mut modes: Vec<(BlockId, bool)> = run.iter().flat_map(|(slots, _)| slots.iter().zip(sig.slots).map(|(&id, s)| (id, s.mode.writes()))).collect();
        // The validation mode, on a device: a word its kernels count their state reads into (`kind::WORK`, the
        // table's last row there), pinned past the slots.
        let work = if v.imp.is_ukl() { dir.work_word()? } else { None };
        // A guard's control block, read through the table by its kernel (`delta_guard`): pinned to read unless a slot
        // holds it already.
        if let Some(g) = guard.filter(|g| !modes.iter().any(|m| m.0 == g.ctl)) {
            modes.push((g.ctl, false));
        }
        if let Some(w) = work {
            modes.push((w, true));
        }
        // A device's launch in a memory domain of its own pins its blocks for the device: none comes to the host for it
        // (AD-003's residency). In the host's domain the host's bytes are the device's.
        let on_own = v.imp.is_ukl() && device.is_some_and(|d| d.domain() != 0);
        let launch = if on_own { dir.launch_device(sig.name, &modes)? } else { dir.launch(sig.name, &modes)? };
        let drove: Vec<Drove> = match &v.imp {
            Impl::Twin(twin) | Impl::Host(twin) => {
                let mut launch = launch;
                let ns = sig.slots.len();
                let (pins, table) = launch.parts();
                // The validation mode: every state the twin reads through the table counts its reads.
                let table = if dir.validating() { table.counting(dir.state_reads()).walking(dir.state_walked()).unfolding(dir.state_unfolded()) } else { table };
                let held: Vec<std::sync::Arc<rerail_blocks::block::Block>> = pins.iter().map(|p| std::sync::Arc::clone(p.block())).collect();
                let blocks: Vec<&rerail_blocks::block::Block> = held.iter().map(|b| &**b).collect();
                let mut out = Vec::with_capacity(run.len());
                // Each instance in turn, its own slots' pins and meter, over the launch's one table.
                for (k, (pins, &(slots, params))) in pins.chunks_mut(ns.max(1)).zip(&run).enumerate() {
                    let mut meter = Meter::new(slots.iter().map(|&id| dir.capacity(id)));
                    let mut slot_views: Vec<Slot<'_>> = pins.iter_mut().map(|p| if p.writes() { Slot::Write(p) } else { Slot::Read(p) }).collect();
                    let mut ctx = Ctx { slots: &mut slot_views, blocks: &blocks[k * ns..(k + 1) * ns], table: &table, params, meter: &mut meter };
                    // The header phase first (AD-003 A4): the references the operation declares, the runs it begins.
                    if sig.has_header() {
                        charge_header(sig, dir, reran == 0)?;
                        twin_header(sig, &mut ctx);
                    }
                    crate::dir::turn_params(params);
                    let mut runs = TwinRuns { ctx, twin, watched: matches!(v.imp, Impl::Twin(_)), name: sig.name };
                    let drove = drive(sig, v, tiling, dir, slots, &mut runs, reran == 0)?;
                    // Each written slot's used body bytes, as the operation said them (AD-003 A4: `Ctx::seal`).
                    let sealed = runs.ctx.meter.sealed;
                    for ((spec, &id), &used) in sig.slots.iter().zip(slots).zip(&sealed) {
                        if spec.mode.writes() && used > 0 {
                            dir.sealed_at(id, used);
                        }
                    }
                    out.push(drove);
                }
                drop(launch);
                out
            }
            Impl::NativeCpu(native) => {
                let mut launch = launch;
                let ns = sig.slots.len();
                let (pins, table) = launch.parts();
                let table = if dir.validating() { table.counting(dir.state_reads()).walking(dir.state_walked()).unfolding(dir.state_unfolded()) } else { table };
                let held: Vec<std::sync::Arc<rerail_blocks::block::Block>> = pins.iter().map(|p| std::sync::Arc::clone(p.block())).collect();
                let blocks: Vec<&rerail_blocks::block::Block> = held.iter().map(|b| &**b).collect();
                let mut out = Vec::with_capacity(run.len());
                for (k, (pins, &(slots, params))) in pins.chunks_mut(ns.max(1)).zip(&run).enumerate() {
                    let mut meter = Meter::new(slots.iter().map(|&id| dir.capacity(id)));
                    let mut slot_views: Vec<Slot<'_>> = pins.iter_mut().map(|p| if p.writes() { Slot::Write(p) } else { Slot::Read(p) }).collect();
                    let mut ctx = Ctx { slots: &mut slot_views, blocks: &blocks[k * ns..(k + 1) * ns], table: &table, params, meter: &mut meter };
                    if sig.has_header() {
                        charge_header(sig, dir, reran == 0)?;
                        twin_header(sig, &mut ctx);
                    }
                    crate::dir::turn_params(params);
                    let mut runs = NativeRuns { ctx, native: &**native };
                    let drove = drive(sig, v, tiling, dir, slots, &mut runs, reran == 0)?;
                    let sealed = runs.ctx.meter.sealed;
                    for ((spec, &id), &used) in sig.slots.iter().zip(slots).zip(&sealed) {
                        if spec.mode.writes() && used > 0 {
                            dir.sealed_at(id, used);
                        }
                    }
                    out.push(drove);
                }
                drop(launch);
                out
            }
            // A wide launch whose blocks take more of a kernel's slots than it has runs as two narrower ones, each
            // halved again while it does (decision 0749 rule 2: scheduling, the same kernels over fewer instances).
            Impl::Ukl { .. } | Impl::UklDyn { .. } if run.len() > 1 && launch.slots_taken() > rerail_blocks::descriptor::BLOCK_SLOTS => {
                drop(launch);
                let (a, b) = run.split_at(run.len() / 2);
                let first = execute_from(sig, v, dir, a, tiling, device, guard, !sig.runs.is_empty())?;
                return Ok(execute_from(sig, v, dir, b, tiling, device, guard, !sig.runs.is_empty())? || refused || first);
            }
            // Bound to the device and handed to its fence, the launch is the device's: it ends with the work.
            Impl::Ukl { source, entry } => {
                let drove = on_device(sig, v, dir, &run, device, launch, source, entry, reran == 0, guard).map_err(|e| if e.starts_with(sig.name) { e } else { format!("{}: {e}", sig.name) });
                // The launch's state reads, every phase's (a kernel counts into one word), in the ledger beside its
                // phases' items and turns.
                if let Some(w) = work {
                    let (reads, walked, unfolded) = dir.work_word_reads(w)?;
                    // A launch run again at the capacity it needed: its rows walked the run's that completes (`drive`).
                    let rerun = drove.as_ref().is_ok_and(|d| d.iter().any(|d| matches!(d, Drove::Rerun(_))));
                    dir.account(sig.name, "reads", crate::dir::Turn { first: true, reads, walked: if rerun { 0 } else { walked }, ..Default::default() });
                    dir.account_unfolded(sig.name, "reads", if rerun { 0 } else { unfolded });
                }
                drove?
            }
            Impl::UklDyn { source, entry } => {
                let drove = on_device(sig, v, dir, &run, device, launch, source, entry, reran == 0, guard).map_err(|e| if e.starts_with(sig.name) { e } else { format!("{}: {e}", sig.name) });
                if let Some(w) = work {
                    let (reads, walked, unfolded) = dir.work_word_reads(w)?;
                    let rerun = drove.as_ref().is_ok_and(|d| d.iter().any(|d| matches!(d, Drove::Rerun(_))));
                    dir.account(sig.name, "reads", crate::dir::Turn { first: true, reads, walked: if rerun { 0 } else { walked }, ..Default::default() });
                    dir.account_unfolded(sig.name, "reads", if rerun { 0 } else { unfolded });
                }
                drove?
            }
            Impl::Compiled(_) => return Err(format!("{}: {} is compiled ahead, which is not built", sig.name, v.name)),
        };
        let mut next = Vec::new();
        for (&j, d) in pending.iter().zip(drove) {
            refused |= matches!(d, Drove::Refused);
            if let Drove::Rerun(needs) = d {
                // Run again from the first phase, each slot that needed room grown to what it needs: a twin's once
                // (past that, the need was not the exact size, and the launch fails); a device's command up to 32
                // times (its items stop at the first slot found too small, so a later one's need shows on a later
                // run).
                let most = if v.imp.is_ukl() { 32 } else { 1 };
                if reran >= most {
                    return Err(format!("{}: run again at the capacity its slots needed, and they needed more: {needs:?}", sig.name));
                }
                let slots = wide[j].0;
                for (s, need) in needs {
                    dir.grow(slots[s], need).map_err(|e| format!("{}: slot {} ({}): {e}", sig.name, s, sig.slots[s].name))?;
                }
                next.push(j);
            }
        }
        if next.is_empty() {
            return Ok(refused);
        }
        pending = next;
        reran += 1;
    }
}

/// A UKL version's launch on `device` over the instances `wide`: bound there, handed to its fence, its phases driven:
/// for each instance, done, or to run again at the capacities its slots need (`execute` grows them). `first`: the
/// launch's first run (`settle_launch`).
#[allow(clippy::too_many_arguments)]
fn on_device(sig: &Signature, v: &Version, dir: &Directory, wide: &Wide<'_>, device: Option<&dyn Kernels>, launch: Launch, source: &str, entry: &str, first: bool, guard: Option<&Guard>) -> Result<Vec<Drove>, String> {
    let d = device.ok_or_else(|| format!("{}: {} is a UKL version, and no device was given to run it on", sig.name, v.name))?;
    if !v.devices.has(d.devices()) {
        return Err(format!("{}: {} runs on {:?}, not on the device's {:?}", sig.name, v.name, v.devices, d.devices()));
    }
    place(dir, d, &launch)?;
    let ids: Vec<Vec<u32>> = wide.iter().map(|(slots, _)| slots.iter().map(|s| s.0).collect()).collect();
    let insts: Vec<Instance<'_>> = ids.iter().zip(wide).map(|(ids, &(_, params))| Instance { slots: ids, params }).collect();
    let fence = Fence::new();
    // Every use the launch hands the fence ends with it, whatever the work did.
    let done = |r: Result<Vec<Drove>, String>| {
        fence.mark_committed();
        fence.complete();
        r
    };
    // Each instance's slots' capacities, and their fronts: where its kernels' claims start.
    let mut rooms: Vec<Meter> = wide
        .iter()
        .map(|(slots, _)| {
            let mut room = Meter::new(slots.iter().map(|&id| dir.capacity(id)));
            for (f, &id) in room.fronts.iter_mut().zip(*slots) {
                *f = dir.block(id).map_or(0, |b| b.used());
            }
            room
        })
        .collect();
    let bound = match d.bind(&launch, &fence, &insts, &rooms) {
        Ok(b) => b,
        Err(e) => return done(Err(e)),
    };
    if let Err(b) = launch.to_fence(&fence, sig.name, d.domain()) {
        drop(bound);
        return done(Err(b.1));
    }
    let mut bound = bound;
    let r = program(sig, v, dir, &mut *bound, source, entry, &mut rooms, first, guard);
    // The device's buffers over the launch's blocks (the table's, the blocks it reaches) go before the fence lets
    // the blocks go: a wrap held past its block's memory keeps that memory's registration (CUDA's runs, shared by
    // address), and a block made at the same address then took it over, the device reading the old pages (the
    // V100's illegal accesses with tests concurrent).
    drop(bound);
    let r = done(r);
    // What its kernels claimed is the blocks' from now on.
    for (&(slots, _), room) in wide.iter().zip(&rooms) {
        for (((spec, &id), &front), &used) in sig.slots.iter().zip(slots).zip(&room.fronts).zip(&room.sealed) {
            if let (true, Some(b)) = (spec.mode.writes(), dir.block(id)) {
                b.claimed_to(front);
                if used > 0 {
                    dir.sealed_at(id, used);
                }
            }
        }
    }
    // What the kernels wrote stays in the device's memory (AD-003's residency): a host use brings what it reads.
    r
}

/// The blocks `launch` reaches placed in `d`'s memory domain where the device has one of its own (AD-003's
/// residency): a block with no copy there gets one, its capacity's size (its kernels claim within it). A block a
/// launch there writes is so born in the device's memory, and one it reads goes there once a version.
fn place(dir: &Directory, d: &dyn Kernels, launch: &Launch) -> Result<(), String> {
    let domain = d.domain();
    if domain == 0 {
        return Ok(());
    }
    for &id in launch.ids() {
        if dir.has_copy_in(id, domain) {
            dir.reached(id);
            continue;
        }
        // Its capacity, which its kernels claim within (`Directory::grow` grows the copy with it), within the
        // domain's budget: the copies no launch reached for longest go first.
        let len = dir.capacity(id);
        dir.reserve_room(domain, len, launch.ids())?;
        // A chunk of a region's copy is a range of the region's there (decision 0749 3'a).
        let m = dir.copy_for(id, domain, &|n| d.replica(n)).ok_or_else(|| format!("a launch in memory domain {domain}, on a device that makes no copy there"))?;
        dir.place(id, domain, m)?;
    }
    Ok(())
}

/// A launch to queue (AD-001): its operation, its version, its instances' slots and params, its kernels,
/// and how many times it ran again already.
pub(crate) struct Queue {
    sig: &'static Signature,
    v: Version,
    wide: Vec<(Vec<BlockId>, Vec<u8>)>,
    source: std::borrow::Cow<'static, str>,
    entry: std::borrow::Cow<'static, str>,
    reran: u32,
    /// The guard it runs under (`Runner::run_guarded`), on the device.
    guard: Option<Guard>,
}

/// A launch queued in the directory's open batch (AD-001): what it is, its meters, the launch bound on the device,
/// its fence, and its slots' blocks, held until it is finished (a block the host let go meanwhile lives on, for a run
/// again).
pub(crate) struct Queued {
    what: Queue,
    rooms: Vec<Meter>,
    bound: Box<dyn OnDevice>,
    fence: Arc<Fence>,
    held: Vec<Arc<rerail_blocks::block::Block>>,
}

impl Queued {
    /// The queued launch's operation's name.
    pub(crate) fn name(&self) -> &'static str {
        self.what.sig.name
    }
}

/// Queues `q` on `d` in the directory's open batch (AD-001): pinned behind the batch's launches (`launch_queued`), its
/// meters' capacities the directory's and its fronts the blocks' tops (the device chains a block an earlier launch of
/// the batch wrote), bound, handed to its fence, encoded. A batch without room for it is flushed first.
fn queue(dir: &Directory, q: Queue, d: std::rc::Rc<dyn Kernels>) -> Result<(), String> {
    let sig = q.sig;
    if !q.v.devices.has(d.devices()) {
        return Err(format!("{}: {} runs on {:?}, not on the device's {:?}", sig.name, q.v.name, q.v.devices, d.devices()));
    }
    let ns = sig.slots.len();
    if !d.batch_room(q.wide.len(), ns) {
        flush(dir)?;
    }
    let mut modes: Vec<(BlockId, bool)> = q.wide.iter().flat_map(|(slots, _)| slots.iter().zip(sig.slots).map(|(&id, s)| (id, s.mode.writes()))).collect();
    if let Some(g) = q.guard.as_ref().filter(|g| !modes.iter().any(|m| m.0 == g.ctl)) {
        modes.push((g.ctl, false));
    }
    let launch = dir.launch_queued(sig.name, &modes)?;
    // Past a kernel's slots, two narrower launches queued (decision 0749 rule 2, as `execute` runs them).
    if q.wide.len() > 1 && launch.slots_taken() > rerail_blocks::descriptor::BLOCK_SLOTS {
        drop(launch);
        let mut a = q;
        let b = a.wide.split_off(a.wide.len() / 2);
        let b = Queue { sig: a.sig, v: a.v.clone(), wide: b, source: a.source.clone(), entry: a.entry.clone(), reran: a.reran, guard: a.guard.clone() };
        queue(dir, a, std::rc::Rc::clone(&d))?;
        return queue(dir, b, d);
    }
    place(dir, &*d, &launch)?;
    let held: Vec<Arc<rerail_blocks::block::Block>> = q.wide.iter().flat_map(|(slots, _)| slots.iter().filter_map(|&id| dir.block(id))).collect();
    let rooms: Vec<Meter> = q
        .wide
        .iter()
        .map(|(slots, _)| {
            let mut room = Meter::new(slots.iter().map(|&id| dir.capacity(id)));
            for (f, &id) in room.fronts.iter_mut().zip(slots) {
                *f = dir.block(id).map_or(0, |b| b.used());
            }
            room
        })
        .collect();
    let ids: Vec<Vec<u32>> = q.wide.iter().map(|(slots, _)| slots.iter().map(|s| s.0).collect()).collect();
    let insts: Vec<Instance<'_>> = ids.iter().zip(&q.wide).map(|(ids, (_, params))| Instance { slots: ids, params }).collect();
    // The blocks it reaches, the batch's once it is queued: `place` may have flushed the batch (room in a device
    // domain), which forgets the blocks its launches touched, this one's among them.
    let reached: Vec<BlockId> = launch.ids().to_vec();
    let fence = Fence::new();
    let fail = |e: String| {
        fence.mark_committed();
        fence.complete();
        Err(e)
    };
    let mut bound = match d.bind(&launch, &fence, &insts, &rooms) {
        Ok(b) => b,
        Err(e) => return fail(e),
    };
    if let Err(b) = launch.to_fence(&fence, sig.name, d.domain()) {
        drop(bound);
        return fail(b.1);
    }
    let phases = device_phases(sig, &q.v);
    let written: Vec<bool> = sig.slots.iter().map(|s| s.mode.writes()).collect();
    if let Err(e) = bound.encode(&q.source, &q.entry, &phases, &rooms, &written, q.guard.as_ref()) {
        drop(bound);
        return fail(e);
    }
    dir.queue(Queued { what: q, rooms, bound, fence, held }, &reached);
    Ok(())
}

/// What a launch of `sig` over `wide` needs placed (AD-003 A1): its work, the bytes of the blocks it reads, and those
/// with no copy in memory domain `domain` (0: none to move).
fn need_of(dir: &Directory, sig: &Signature, wide: &Wide<'_>, domain: u32) -> crate::place::Need {
    let mut n = crate::place::Need::default();
    for (slots, _) in wide {
        for (spec, &id) in sig.slots.iter().zip(slots.iter()) {
            if spec.mode == Mode::Write || spec.mode == Mode::Scratch {
                continue;
            }
            let Some(b) = dir.block(id) else { continue };
            let bytes = b.used() as u64;
            n.work += bytes;
            if domain != 0 && !dir.has_copy_in(id, domain) {
                n.to_device += bytes;
            }
        }
    }
    n
}

/// The directory's open batch committed and waited for (AD-001), its launches finished in order as `on_device`
/// finishes one: each one's meters read back, its phases charged, its claims the blocks' (`claimed_to`), its fence
/// completed, a device domain's writes brought back. An instance that needs room, and every launch the device skipped
/// after it, is queued again (its slots grown first, D6) and flushed again; a refusal fails the flush once every
/// launch's fence is completed. Then the batch's checks run, in order (AD-002); a refusal's own reason is the checks'
/// of the launches up to the refused one, in a flush that ran nothing again.
pub(crate) fn flush(dir: &Directory) -> Result<(), String> {
    let mut first = true;
    loop {
        let Some((device, queued)) = dir.take_queued() else { return Ok(()) };
        if queued.is_empty() {
            for check in dir.take_checks(None) {
                check(dir)?;
            }
            return Ok(());
        }
        for q in &queued {
            q.fence.mark_committed();
        }
        let answer = device.flush_batch();
        let mut err: Option<String> = answer.as_ref().err().cloned();
        if let (Ok(a), true) = (&answer, dir.validating()) {
            dir.account("batch", "launches", crate::dir::Turn { items: u64::from(a.launches), ..Default::default() });
        }
        // The launch whose refusal is the flush's (its checks, and those before, say why): its read-back's. The
        // answer's refusal word names the launch that stopped the batch, a fault or an overflow (a rerun, not a
        // refusal), which each launch's read-back then says how.
        let mut refused_at: Option<usize> = None;
        let skipped = answer.map(|a| a.skipped);
        let mut again: Vec<Queue> = Vec::new();
        for (i, mut q) in queued.into_iter().enumerate() {
            let skip = skipped.as_ref().map_or(true, |s| s.get(i).copied().unwrap_or(true));
            let sig = q.what.sig;
            let drove = if skip || err.is_some() {
                None
            } else {
                // Each queued operation run with no outer evaluation open gets its own launch budget (0601),
                // matching unbatched `execute_from`; when an outer evaluation is open, nested `evaluation` joins it.
                let _evaluation = dir.evaluation(crate::dir::LAUNCH_BUDGET);
                let phases = device_phases(sig, &q.what.v);
                Some(q.bound.read_back(&q.what.entry, &phases, &mut q.rooms).and_then(|(turns, items)| settle_launch(sig, &q.what.v, dir, &turns, &items, &mut q.rooms, q.what.reran == 0)))
            };
            // The device's buffers go before the fence lets the blocks go (`on_device`).
            drop(q.bound);
            q.fence.complete();
            if drove.is_some() {
                for ((slots, _), room) in q.what.wide.iter().zip(&q.rooms) {
                    for (k, (((spec, &id), &front), &used)) in sig.slots.iter().zip(slots).zip(&room.fronts).zip(&room.sealed).enumerate() {
                        if let (true, Some(b)) = (spec.mode.writes(), dir.block(id)) {
                            // A runs slot's region is its block's reservation (`open_runs`), its header and its rows
                            // the launch wrote there (its claims are the runs' own counter, not the block's front):
                            // all of it is the block's written bytes, which a host read brings back.
                            let front = if sig.runs.iter().any(|r| r.slot == k) { front.max(b.reserved()) } else { front };
                            b.claimed_to(front);
                            if used > 0 {
                                dir.sealed_at(id, used);
                            }
                        }
                    }
                }
            }
            match drove {
                None if err.is_none() => again.push(Queue { reran: q.what.reran, ..q.what }),
                None => {}
                Some(Err(e)) => {
                    if err.is_none() {
                        refused_at = Some(i);
                    }
                    err = err.or(Some(e));
                }
                Some(Ok(drove)) if drove.iter().any(|d| matches!(d, Drove::Refused)) => {
                    // Its data refused (AD-002): the stop word made every later launch bail, and the flush fails
                    // here; the checks up to this launch say why.
                    if err.is_none() {
                        refused_at = Some(i);
                    }
                    err = err.or(Some(format!("{}: refused its data: its control says how", sig.name)));
                }
                Some(Ok(drove)) => {
                    let mut rerun = Vec::new();
                    for (inst, d) in q.what.wide.iter().zip(drove) {
                        if let Drove::Rerun(needs) = d {
                            for (s, need) in needs {
                                if let Err(e) = dir.grow(inst.0[s], need) {
                                    err = err.or(Some(format!("{}: slot {} ({}): {e}", sig.name, s, sig.slots[s].name)));
                                }
                            }
                            rerun.push(inst.clone());
                        }
                    }
                    if !rerun.is_empty() {
                        if q.what.reran >= 32 {
                            err = err.or(Some(format!("{}: run again at the capacity its slots needed, and they needed more", sig.name)));
                        }
                        again.push(Queue { wide: rerun, reran: q.what.reran + 1, ..q.what });
                    }
                }
            }
            drop(q.held);
        }
        if let Some(e) = err {
            let checks = match refused_at {
                Some(i) if first => dir.take_checks(Some(i + 1)),
                _ => Vec::new(),
            };
            dir.take_checks(None);
            for check in checks {
                check(dir)?;
            }
            return Err(e);
        }
        first = false;
        for q in again {
            queue(dir, q, std::rc::Rc::clone(&device))?;
        }
    }
}

/// A launch's phases charged (each turn, 0601), and each instance's end: done, or to run again at what its slots need
/// (a phase that bounds its capacity by growing or by running again; else refused). `program`'s, after its command.
/// A run again for room (`first` false) is the same launch: its phases' turns are charged, none counted a launch, as
/// a twin's phase grown and run again within the launch is not.
fn settle_launch(sig: &Signature, v: &Version, dir: &Directory, turns: &[u32], items: &[u64], rooms: &mut [Meter], first: bool) -> Result<Vec<Drove>, String> {
    // No phase ran a turn: its guard failed (`delta_guard`), and the launch ran nothing, as a twin's under a failed
    // guard is not run: nothing charged.
    if !turns.is_empty() && turns.iter().all(|&t| t == 0) && rooms.iter().all(|r| r.fault.is_none() && r.no_needs()) {
        return Ok(rooms.iter().map(|_| Drove::Done).collect());
    }
    // The header phase, the runner's, first where the operation has one (`device_phases`).
    let (turns, items) = if !sig.has_header() {
        (turns, items)
    } else {
        charge_header(sig, dir, first)?;
        let n = if sig.runs.is_empty() { 1 } else { 2 };
        (&turns[n..], &items[n..])
    };
    // A launch that stopped at a slot's capacity runs again: its phases' items are its stopped runs' (`drive`).
    let stopped = rooms.iter().any(|r| r.fault.is_none() && !r.no_needs());
    for ((p, &n), &m) in v.shape.iter().zip(turns).zip(items) {
        for t in 0..n.max(1) {
            dir.charge(sig.name, p.name)?;
            if dir.validating() {
                dir.account(sig.name, p.name, crate::dir::Turn { first: first && t == 0, items: if t == 0 && !stopped { m } else { 0 }, stopped: stopped && t == 0, ..Default::default() });
            }
        }
    }
    let regrow = v.shape.iter().any(|p| matches!(p.capacity(), Some(Over::Grow | Over::Rerun)));
    let mut drove = Vec::with_capacity(rooms.len());
    for room in rooms.iter_mut() {
        match room.fault.take() {
            // Its data refused (AD-002): over, its control saying why.
            Some(Fault::Refused(_)) => {
                drove.push(Drove::Refused);
                continue;
            }
            Some(f) => return Err(format!("{}: {f}", sig.name)),
            None => {}
        }
        if room.no_needs() {
            drove.push(Drove::Done);
            continue;
        }
        let needs: Vec<(usize, usize)> = room.take_needs().iter().enumerate().filter(|n| *n.1 > 0).map(|(s, &n)| (s, n)).collect();
        if !regrow {
            let (s, need) = needs[0];
            return Err(format!("{}: slot {s} ({}) needs a capacity of {need} bytes, and has {}: refused", sig.name, sig.slots[s].name, room.capacity[s]));
        }
        drove.push(Drove::Rerun(needs));
    }
    Ok(drove)
}

/// A UKL version's phases run on its device as one command (`OnDevice::program`), each phase's turns charged: done,
/// or, where a slot was found too small, to run again at the capacities its slots need (`execute` grows them and binds
/// the launch again: a phase that bounds its capacity by growing or by running again; else refused).
#[allow(clippy::too_many_arguments)]
fn program(sig: &Signature, v: &Version, dir: &Directory, bound: &mut dyn OnDevice, source: &str, entry: &str, rooms: &mut [Meter], first: bool, guard: Option<&Guard>) -> Result<Vec<Drove>, String> {
    let phases = device_phases(sig, v);
    let (turns, items) = bound.program(source, entry, &phases, rooms, guard)?;
    settle_launch(sig, v, dir, &turns, &items, rooms, first)
}

/// A version's phases as a device queues them: the header phase the runner adds where the operation declares
/// references (AD-003 A4: `<name>_header`, one item), then its own.
fn device_phases(sig: &Signature, v: &Version) -> Vec<DevicePhase> {
    let header = sig.has_header().then_some(DevicePhase { name: HEADER, group: false, turns: 1, rounds: false });
    let clear = (!sig.runs.is_empty()).then_some(DevicePhase { name: CLEAR, group: false, turns: 1, rounds: false });
    header.into_iter().chain(clear).chain(v.shape.iter().map(DevicePhase::of)).collect()
}

/// The header phase's name: its kernels are `<name>_header` and `<name>_header_items` (`ukl::header_kernels`).
pub const HEADER: &str = "header";

/// The clear phase's name, after the header where the operation begins runs blocks: each begun block's index
/// (`runs_index`) cleared, a word an item, where its memory may hold earlier bytes (the begins' second word); no items
/// elsewhere. Counted as the header's (the twin clears in its header, `twin_header`).
pub const CLEAR: &str = "clear";

/// The index phase's name, of an operation that writes runs blocks: where groups of a dispatch do not share plain data
/// (`<ukl/msg.h>`'s `UKL_SHARE` 0), its kernels `<name>_index_items` and `<name>_index` (`ukl::header_kernels`) index
/// the places its blocks claimed since the last (`RunsHead::indexed`), run by the device after each of the operation's
/// dispatches in the last phase slot (`INDEX_PHASE`); elsewhere a pair is indexed as it is written.
pub const INDEX: &str = "index";

/// The phase slot (`PhaseP::k`, the control words' and wide words' index) of the index phase: the device's last.
pub const INDEX_PHASE: u32 = 31;

/// The header phase charged as any phase's turn, and counted in the validation mode (one item; a launch on its first
/// run, `first`).
fn charge_header(sig: &Signature, dir: &Directory, first: bool) -> Result<(), String> {
    dir.charge(sig.name, HEADER)?;
    if dir.validating() {
        dir.account(sig.name, HEADER, crate::dir::Turn { first, items: 1, ..Default::default() });
    }
    Ok(())
}

/// The operation's header phase on the CPU (AD-003 A4: "the operation that fills the block writes its header first"):
/// each slot's references its interface declares (`Refers`), written in its block's reference table from the params'
/// pairs, as the UKL version's `<name>_header` writes them (`delta_refer`).
fn twin_header(sig: &Signature, ctx: &mut Ctx<'_, '_, '_>) {
    let params: &[u8] = ctx.params;
    for r in sig.refers {
        let at = refers_at(sig, r);
        let out = ctx.pin_mut(r.slot).bytes_mut().expect("a REFERS slot is written (Registry::declare)");
        rerail_blocks::gens::write_refs(out, &params[at..at + 8 * r.n]);
    }
    // Each runs block this launch writes first, begun here (`begins_at`): its rows' shape as its `RUNS` row says, its
    // room the block's.
    if sig.runs.is_empty() {
        return;
    }
    let begins = rerail_blocks::gens::word::<u32>(params, begins_at(sig));
    for (k, r) in sig.runs.iter().enumerate() {
        if begins >> k & 1 == 0 {
            continue;
        }
        let shape = match r.shape {
            RunsShape::Fixed(n) => fixed_shape(n).expect("a shape it fixes (Registry::declare)"),
            RunsShape::Like(n) => {
                let (k, f) = like_slot(sig, n).expect("a like slot (Registry::declare)");
                let at = if f.c == "uint64_t" { rerail_blocks::gens::word::<u64>(params, f.at) as usize } else { rerail_blocks::gens::word::<u32>(params, f.at) as usize };
                rerail_blocks::layer::Runs::new(&ctx.read(k)[at..]).head.shape
            }
            RunsShape::Rel(k) => {
                let (rels, g, k) = rel_slot(sig, k).expect("a rel slot (Registry::declare)");
                let out = rerail_blocks::gens::word::<u32>(params, g.at) as usize * rerail_delta_twins::wave::OUTS + k;
                let b = ctx.read(rels);
                rerail_blocks::gens::word::<rerail_blocks::layer::ShapeW>(b, rerail_delta_twins::wave::shape_at(b, out))
            }
            RunsShape::Of(f) => {
                let id = block_id_in(sig, params, f).expect("a layer the launch begins from (`with_begins`)");
                let b = ctx.table.block(id).expect("the chain member a RUNS row names, reached by the launch");
                // A layer's shape, or a delta's (AD-004).
                match rerail_blocks::layer::Runs::of(b) {
                    Some(r) => r.head.shape,
                    None => rerail_blocks::layer::Layer::new(b).expect("a RUNS row names a layer or a delta").head.shape,
                }
            }
        };
        let dirty = ctx.blocks[r.slot].holds_earlier();
        let bytes = ctx.pin_mut(r.slot).bytes_mut().expect("a RUNS slot is written (Registry::declare)");
        rerail_blocks::layer::begin_runs(bytes, &shape);
        // The clear phase's work (`CLEAR`), on the host's bytes where they may hold earlier ones.
        if dirty {
            rerail_blocks::layer::clear_runs_index(bytes);
        }
    }
}

/// Where the runs slots' begins lie in a launch's params (AD-003 A4): a word past the operation's params, at 8 bytes,
/// bit `k` set when the launch writes its `k`th `RUNS` slot's block first; then a word of the begun ones whose index
/// the clear phase clears (`CLEAR`: their memory may hold earlier bytes). The runner's (`with_begins`).
pub const fn begins_at(sig: &Signature) -> usize {
    sig.params.size.next_multiple_of(8)
}

/// The block id params field `field` holds, or none (`NONE`, of its width).
fn block_id_in(sig: &Signature, params: &[u8], field: &str) -> Option<u32> {
    let f = sig.params.fields.iter().find(|x| x.name == field)?;
    let id = if f.c == "uint64_t" { rerail_blocks::gens::word::<u64>(params, f.at) } else { u64::from(rerail_blocks::gens::word::<u32>(params, f.at)) };
    (id != u64::MAX && id != u64::from(u32::MAX)).then_some(id as u32)
}

/// The params of an instance of `sig` over `slots`, with its begins (`begins_at`): each runs slot whose block the
/// directory has not seen begun, and whose shape the launch has (a layer its `RUNS` row names, or a fixed one), is
/// begun by this launch, its first writer; the directory notes it begun.
fn with_begins(sig: &Signature, dir: &Directory, slots: &[BlockId], params: &[u8], copied: bool) -> Vec<u8> {
    let mut p = params.to_vec();
    p.resize(begins_at(sig) + 8, 0);
    let (mut begins, mut clears) = (0u32, 0u32);
    for (k, r) in sig.runs.iter().enumerate() {
        let has = match r.shape {
            RunsShape::Fixed(_) | RunsShape::Like(_) | RunsShape::Rel(_) => true,
            RunsShape::Of(f) => block_id_in(sig, params, f).is_some(),
        };
        if has && !dir.begun(slots[r.slot]) {
            dir.set_begun(slots[r.slot]);
            begins |= 1 << k;
            if copied || dir.block(slots[r.slot]).is_some_and(|b| b.holds_earlier()) {
                clears |= 1 << k;
            }
        }
    }
    rerail_blocks::gens::set_word::<u32>(&mut p, begins_at(sig), begins);
    rerail_blocks::gens::set_word::<u32>(&mut p, begins_at(sig) + 4, clears);
    p
}

/// Where a `REFERS` row's pairs begin in its operation's params: its field's offset.
pub fn refers_at(sig: &Signature, r: &Refers) -> usize {
    sig.params.fields.iter().find(|f| f.name == r.field).map(|f| f.at).expect("a REFERS row names a params field (Registry::declare)")
}

/// How a launch's phases ended: every one ran, or one asked for the launch to run again at the capacities it needs.
enum Drove {
    Done,
    Rerun(Vec<(usize, usize)>),
    /// Its data refused on the device (`DELTA_REFUSED`, AD-002): over, as `Done`; a batch's later launches bailed.
    Refused,
}

/// Runs a version's phases by its shape, axis by axis:
///
/// - how work is found: a phase of a fixed count has the count it had when the launch started (no earlier phase
///   made it); an indirect one's is made by the phases before it;
/// - across units: tiles whose units share nothing, combine associatively or make a round run in any order; units
///   in order (a carry from one to the next), or any other relation, run in order;
/// - its bounds: each turn is a launch, charged to the evaluation (0601); an item past its bound on steps, a stack's
///   depth or a sample fails the launch, as does a report of one its phase does not bound; a slot found too small is
///   refused, grown within its reservation and the phase run again, or the launch run again, as its capacity bound
///   says; a phase that runs again stops at its bound on turns, past which the launch fails.
fn drive(sig: &Signature, v: &Version, tiling: Tiling, dir: &Directory, slots: &[BlockId], r: &mut dyn Runs, first: bool) -> Result<Drove, String> {
    // Each phase's items and rows walked in this run, moved to its stopped runs when it runs again from its first phase.
    let mut walked_here: Vec<(&'static str, u64, u64, u64)> = Vec::new();
    let mut fixed = Vec::with_capacity(v.shape.len());
    for (k, p) in v.shape.iter().enumerate() {
        fixed.push(if p.found == Found::Fixed { Some(r.items(k)?) } else { None });
    }
    for (k, (phase, fixed)) in v.shape.iter().zip(fixed).enumerate() {
        if let Some(m) = r.meter() {
            m.steps = phase.steps();
            m.depth = phase.depth();
            m.sample = phase.sample();
            m.bounded_room = phase.capacity().is_some();
        }
        let (mut turn, mut grown) = (0, 0);
        loop {
            turn += 1;
            dir.charge(sig.name, phase.name)?;
            let n = r.items(k)? as usize;
            if let Some(f) = fixed
                && f as usize != n
            {
                return Err(format!(
                    "{}: phase {} has a fixed count of items, {f} when the launch started, and {n} when it ran: an earlier phase made it (an indirect count)",
                    sig.name, phase.name
                ));
            }
            let t = if tiling.tile == 0 { n.max(1) } else { tiling.tile as usize };
            let tiles = n.div_ceil(t);
            let any_order = matches!(phase.across, Across::Nothing | Across::Combine | Across::Rounds);
            let order = if tiling.seed == 0 || !any_order { (0..tiles).collect() } else { shuffled(tiles, tiling.seed ^ turn as u64) };
            let read0 = dir.state_reads().load(std::sync::atomic::Ordering::Relaxed);
            let walked0 = dir.state_walked().load(std::sync::atomic::Ordering::Relaxed);
            let unfolded0 = dir.state_unfolded().load(std::sync::atomic::Ordering::Relaxed);
            for k2 in order {
                let lo = k2 * t;
                r.run(k, Tile { lo: lo as u32, hi: (lo + t).min(n) as u32 })?;
                match r.meter().and_then(|m| m.fault.take()) {
                    // Its data refused (AD-002): over, its control saying why, as a device's launch reads back.
                    Some(Fault::Refused(_)) => return Ok(Drove::Refused),
                    Some(f) => return Err(format!("{}: phase {}: {f}", sig.name, phase.name)),
                    None => {}
                }
            }
            if dir.validating() {
                let reads = dir.state_reads().load(std::sync::atomic::Ordering::Relaxed) - read0;
                // The items and rows walked are the run's that completes: a turn stopped at a slot's capacity, and run
                // again over it grown (or the launch from its first phase), ran for the room's size (what the runs
                // before it needed), not the program's work; the ledger counts it apart (`PhaseWork::stopped`). A
                // device runs its launch again where a twin grows in place: the count alike wherever it runs.
                let stopped = r.meter().is_some_and(|m| !m.no_needs());
                let (items, walked) = if stopped { (0, 0) } else { (n as u64, dir.state_walked().load(std::sync::atomic::Ordering::Relaxed) - walked0) };
                let unfolded = if stopped { 0 } else { dir.state_unfolded().load(std::sync::atomic::Ordering::Relaxed) - unfolded0 };
                dir.account(sig.name, phase.name, crate::dir::Turn { first: first && turn == 1 && grown == 0, items, reads, walked, stopped });
                dir.account_unfolded(sig.name, phase.name, unfolded);
                walked_here.push((phase.name, items, walked, unfolded));
            }
            if let Some(m) = r.meter()
                && !m.no_needs()
            {
                let taken = m.take_needs();
                let needs: Vec<(usize, usize)> = taken.iter().enumerate().filter(|n| *n.1 > 0).map(|(s, &n)| (s, n)).collect();
                let (s, need) = needs[0];
                match phase.capacity() {
                    Some(Over::Grow) => {
                        grown += 1;
                        if grown > 32 {
                            return Err(format!("{}: phase {}: grown 32 times, and its slots need more: {needs:?}", sig.name, phase.name));
                        }
                        for (s, need) in needs {
                            m.capacity[s] = dir.grow(slots[s], need).map_err(|e| format!("{}: phase {}: slot {s} ({}): {e}", sig.name, phase.name, sig.slots[s].name))?;
                        }
                        // The same turn again, over the grown slots: what its items wrote is found, not written twice.
                        turn -= 1;
                        continue;
                    }
                    Some(Over::Rerun) => {
                        for &(p, items, w, u) in &walked_here {
                            dir.stopped(sig.name, p, items, w, u);
                        }
                        return Ok(Drove::Rerun(needs));
                    }
                    Some(Over::Refuse) | None => {
                        return Err(format!(
                            "{}: phase {}: slot {s} ({}) needs a capacity of {need} bytes, and has {}: refused",
                            sig.name, phase.name, sig.slots[s].name, m.capacity[s]
                        ));
                    }
                }
            }
            if r.again(k)? {
                if turn >= phase.turns() {
                    return Err(format!("{}: phase {} ran past its bound of {} turns", sig.name, phase.name, phase.turns()));
                }
            } else {
                break;
            }
        }
    }
    Ok(Drove::Done)
}

#[cfg(test)]
#[path = "op_tests.rs"]
mod tests;
