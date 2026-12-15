//! Containment read off the tree, made per looked-up node (decision 0050), in two modes:
//!
//! - **`within(n, a)`** (`Mode::Tree`, the language's built-in, `core.rerail`): `n` is strictly below `a`. The
//!   containers of `n` are its ancestors; the nodes `a` holds are its subtree, a preorder interval.
//! - **`span_within(inner, outer)`** (`Mode::Span`, what `simplify::SpanContainment` makes of two span
//!   comparisons): `outer`'s span holds `inner`'s, in one document. Exactly the pairs of `node(d, inner, _, s, e), node(d, outer, _, s2, e2),
//! s2 <= s, e <= e2`, read off the tree instead of compared for every pair of a file's nodes:
//!
//! - **The containers of a node** (`inner` bound): the node, its ancestors, and its descendants with the
//!   same span. Spans of a syntax tree nest or are disjoint (siblings never overlap), so no other node of
//!   positive width holds it. A node of zero width at `p` is held by every node whose span touches `p`,
//!   siblings included: those are found by reading the document's nodes.
//! - **The nodes it holds** (`outer` bound): its subtree, its ancestors with the same span, and the
//!   document's nodes of zero width inside its span.
//!
//! - **The kind-set axes** (`Mode::Axis`, `core.rerail`'s `nearest`, `inside` and `has`; decisions 0036 and 0057): `rr_nearest_<set>(n, a)`, `a` the nearest strict ancestor of `n` of a kind in
//!   the set; `rr_inside_<set>(n, a)`, every such ancestor; `rr_has_<set>(n, a)`, `n` of a kind in the set and `a`
//!   each of its strict ancestors. The same climbs and subtree intervals, filtered by the set.
//!
//! - **The batch's solve** (`Nearest` and `Inside`, decision 0143): where the planner expects more `n` lookups than
//!   one solve of every node costs, the `n` side is made for the whole batch at once by the transducer's file-local
//!   FIX (`typing::file_local::nearest`: pointer jumping on Metal, one pass in preorder on the CPU). Its rows are ids
//!   `0..`; the rows made per looked-up `n` are then ids from `LOOKED_UP` on. A scan of these axes solves.
//!
//! - **On the tape** (decision 0293, step 3): where a document's facts hold the tape they were read off
//!   (`Facts::tape`), the kind-set axes and the tree's containment read it in place, in the run's format
//!   (`RERAIL_TAPE`): membership is the code's (the set as the tape's code numbers, made once a document), climbs are
//!   the tape's parents, subtrees its intervals, and the batch's CPU solve one pass of the set's matches (`nearest_all`:
//!   no parent read). The projection's nodes are the tape's, kept where `Projected::local` has them. Spans, the
//!   statistics' sizes and depths, and the solve on Metal read the facts until steps 4 and 5.
//!
//! Rows are made per node a join looks up (nothing for a node never bound), kept for the batch, and
//! never moved: a row's id is stable, and reading it takes no lock. The two sides keep their rows apart:
//! rows made from `inner` are ids `0..`, rows made from `outer` ids from `OUTER` on. A scan makes every
//! node's containers and reads ids `0..len`, so it sees each pair once. The planner's statistics come from the tree (depths and subtree sizes), not the rows.
use super::{Batch, NONE, Projected, View};
use crate::code_rule_dsl::facts::vtab::Source;
use crate::code_rule_dsl::tape::formats::DocTape;
use rerail_tape_format::tape::{CodeSet, CodeSetBuf, Tape, nearest_all};
use rerail_tape_format::with_tape;
use parking_lot::Mutex;
use crate::code_rule_dsl::facts::rows::source_room;
use rerail_blocks::frame::{FrameVec, InlineVec};
use rerail_blocks::vector::Vector;
use rerail_blocks::maps::{BlockArray, BlockHash};
use rustc_hash::FxHashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use crate::code_rule_dsl::facts::nearest::Binding;

/// Which containment the rows are.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Strictly below in the tree.
    Tree,
    /// Span inside span, equal spans included.
    Span,
    /// Strictly below an ancestor of a kind in a set (`Within::axis`).
    Axis(Axis),
}

/// A kind-set axis: which ancestors of `n` are its rows' `a`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    /// The nearest one in the set.
    Nearest,
    /// Every one in the set.
    Inside,
    /// Every one, where `n` is in the set.
    Has,
}

/// Rows live in chunks of doubling size: chunk `k` holds `BASE << k` rows.
const BASE: usize = 1024;
const CHUNKS: usize = 22;
/// The first id of the rows made from `outer`.
const OUTER: usize = 1 << 31;
/// The first id of the rows made per looked-up `n` of an axis the batch's solve answers (`Within::solvable`).
const LOOKED_UP: usize = 1 << 30;
/// What one `n` made on lookup costs, in nanoseconds: the climb, its rows stored and the run kept under the lock.
const LOOKUP_NS: f64 = 150.0;
/// What the batch's solve costs per node, in nanoseconds: the parents and memberships copied, the FIX's pass,
/// and the rows written.
const SOLVE_NS: f64 = 12.0;

/// A chunk of the rows made on lookup, in a block of the run's (decision 0353): an axis's answer written once where it
/// is computed. On the heap before (a 300-file run's peak held 13 MB of them under one stratum's joins, on the M3).
/// Written and read as atomics: a row is written under the lock, and read by any thread once its run is handed out.
struct Pairs(rerail_blocks::vector::Vector<u64>);

impl Pairs {
    fn new(n: usize) -> Self {
        let mut v = crate::code_rule_dsl::facts::rows::vector_in(None, n);
        v.resize(n, 0);
        Pairs(v)
    }

    /// Its row `i`.
    fn at(&self, i: usize) -> &AtomicU64 {
        assert!(i < self.0.len());
        // SAFETY: `i` is within the vector, whose `u64`s lie aligned in its block for as long as it lives, and are
        // only ever reached through this, as atomics.
        unsafe { &*self.0.as_ptr().add(i).cast::<AtomicU64>() }
    }
}

/// The run of `row`'s rows made on a side, if it is: its slot holds `(start + 1) << 32 | len`, 0 where none is made.
fn made_run(slots: &Pairs, row: u32) -> Option<(u32, u32)> {
    let slot = slots.at(row as usize).load(Ordering::Acquire);
    (slot != 0).then(|| (((slot >> 32) - 1) as u32, slot as u32)) // bits: a run's start and length
}

pub struct Within {
    batch: Arc<Batch>,
    mode: Mode,
    /// Per side, each row: inner node row << 32 | outer node row (rows of the batch's `node`).
    chunks: [[OnceLock<Pairs>; CHUNKS]; 2],
    /// Per side, the rows made: taken under the lock when a node's run is first made.
    made: Mutex<[usize; 2]>,
    /// Per side, per node row, the run of its rows as inner (`0`) or outer (`1`) (`made_run`), read without a lock: a
    /// lookup that took `made`'s lock to read a run made already queued every thread's probes on it (corpus0 × B-now:
    /// `within` 12 µs a lookup). In the run's blocks, one slot a node row, made whole at the first lookup (decision
    /// 0353: a scan of every node's containers held a map of them on the heap, 13 MB at the M3's 300-file peak, ab175).
    runs: [OnceLock<Pairs>; 2],
    /// Every node's containers made (a scan): the rows they span.
    all: OnceLock<usize>,
    /// Its nodes of zero width (locals), by document: document `d`'s are `locals[starts[d]..starts[d + 1]]`.
    zero: OnceLock<(Vector<u32>, Vector<u32>)>,
    /// The rows' count and per column its distinct values and the sum of its postings' squares, from the tree.
    shape: OnceLock<Shape>,
    /// Each document's rows, exact, from the same walk as `shape` (with it): a solvable axis's runs (`laid`) before its
    /// solve is made, which the planner's asking how its rows lie must not make.
    doc_rows: OnceLock<Vec<u32>>,
    len: AtomicUsize,
    /// An axis's set: a bit per dialect tag and kind slot (`tag * KIND_STRIDE + slot`), the bits the device's solve
    /// reads too; empty for the tree's containment.
    members: Vector<u32>,
    /// The set's kind atoms, ascending: what the device tests a node's kind against (`has_walk`).
    kinds: Arc<[i64]>,
    /// SPIKE (S3): a member's parent must be a member of this axis's set too (`RERAIL_SPIKE_PARENT_SET`).
    parent: Option<Arc<Within>>,
    /// Where the batch's solve runs.
    binding: crate::code_rule_dsl::facts::nearest::Binding,
    /// The `n` lookups the planner expects, summed over its plans (`expect_lookups`).
    expected: Mutex<f64>,
    /// The batch's solve chosen: the next `n` lookup reads it.
    chosen: std::sync::atomic::AtomicBool,
    /// The `n` side of every node, made once (`solved`): its own, or another axis's over the same set (`solves`).
    solved: OnceLock<Arc<Solved>>,
    /// The solves of the batch's axes over its set (`Solves`), where it shares them.
    solves: Option<Arc<Solves>>,
    /// Per document, the axis's set as its tape's code numbers (all of them for the tree's containment).
    sets: Box<[OnceLock<CodeSetBuf>]>,
    /// The sets made, by language and table: format 16's documents share their language's table (decision 0336 §7),
    /// so the set is made once for all of them, not once per document over the whole table.
    shared: Mutex<FxHashMap<(u16, usize), CodeSetBuf>>,
}

/// An axis's `n` side for every node of the batch, a derived relation written once where the solve computes it
/// (decision 0353 step 5): its rows, the ids of `n` and `a`, and per node row its run of them (`start[row]..start[row +
/// 1]`). Made on the host, or on the device off the tape (decision 0353 step 4, its starts in the batch's block); both
/// the host and the device read the relation where it lies.
struct Solved {
    start: Vector<u32>,
    rows: crate::code_rule_dsl::facts::rows::Part,
    /// Its rows by their outer node (`a`): per node row, its rows as the outer, `by_outer.1[by_outer.0[row] as usize..
    /// by_outer.0[row + 1] as usize]`, ascending. Made once, at the first lookup by `a` (`Within::by_outer`).
    by_outer: OnceLock<(Vector<u32>, Vector<u32>)>,
    /// The starts' offset in the batch's block, when the device made them.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    start_in_block: Option<usize>,
}

/// The solves of a batch's axes over one set of kinds, each mode's made once for all of them (decision 0494 step 7):
/// an `inside` whose set nests nowhere is its `nearest`, the same rows.
#[derive(Default)]
pub struct Solves {
    nearest: OnceLock<Arc<Solved>>,
    inside: OnceLock<Arc<Solved>>,
}

/// Statistics from the tree (`Within::shape`): rows, and per column (`n`, `a`) distinct values and the sum of
/// squared postings.
#[derive(Clone, Copy)]
struct Shape {
    rows: i64,
    ndv: [i64; 2],
    sq: [i64; 2],
}

/// Whether a node's nearest member ancestor (`found`, node rows) has one itself: an `inside`'s chains are longer than
/// its `nearest`'s.
fn nests(found: &[u32]) -> bool {
    use crate::code_rule_dsl::facts::nearest::NONE;
    found.iter().any(|&a| a != NONE && found[a as usize] != NONE)
}

/// A document's rows as a run's length: past 4 G rows a document, a run of a `Laid` holds no more.
fn doc_count(rows: i64) -> u32 {
    u32::try_from(rows).unwrap_or_else(|_| panic!("within: a document's {rows} rows"))
}

fn slot(row: usize) -> (usize, usize) {
    let x = row / BASE + 1;
    let k = (usize::BITS - 1 - x.leading_zeros()) as usize;
    (k, row - BASE * ((1 << k) - 1))
}

impl Within {
    pub fn new(batch: Arc<Batch>, mode: Mode) -> Self {
        Within {
            mode,
            chunks: std::array::from_fn(|_| std::array::from_fn(|_| OnceLock::new())),
            made: Mutex::new([0, 0]),
            runs: [OnceLock::new(), OnceLock::new()],
            all: OnceLock::new(),
            zero: OnceLock::new(),
            shape: OnceLock::new(),
            doc_rows: OnceLock::new(),
            len: AtomicUsize::new(0),
            members: Vector::new(),
            kinds: Arc::from(Vec::new()),
            parent: None,
            binding: crate::code_rule_dsl::facts::nearest::Binding::Cpu,
            expected: Mutex::new(0.0),
            chosen: std::sync::atomic::AtomicBool::new(false),
            solved: OnceLock::new(),
            solves: None,
            sets: (0..batch.docs.len()).map(|_| OnceLock::new()).collect(),
            shared: Mutex::new(FxHashMap::default()),
            batch,
        }
    }

    /// The same, its solve shared with the batch's other axes over its set (`Solves`).
    /// SPIKE (S3): a member's parent must be in `parent`'s set.
    pub fn parent_in(self, parent: Arc<Within>) -> Self {
        Within { parent: Some(parent), ..self }
    }

    /// Whether tape node `id` is a member: its code in the set, and its parent's in `parent`'s where given.
    fn is_member<T: Tape>(&self, set: &CodeSet<'_>, doc: usize, t: &T, id: usize) -> bool {
        set.contains(t.code(id)) && self.parent.as_ref().is_none_or(|q| t.parent(id).is_some_and(|up| q.set(doc, t).contains(t.code(up))))
    }

    pub fn sharing(self, solves: Arc<Solves>) -> Self {
        Within { solves: Some(solves), ..self }
    }

    /// The same, solved where `binding` places it (`solved`).
    pub fn bound(self, binding: crate::code_rule_dsl::facts::nearest::Binding) -> Self {
        Within { binding, ..self }
    }

    /// `dt`'s tape, as held: a 16z tape's blocks decoded into the batch's cache.
    fn tape_of<'d>(&'d self, dt: &'d DocTape) -> rerail_tape_format::tape::AnyTape<'d> {
        dt.tape_with(self.batch.docs.cache().map(|c| &**c))
    }

    /// Document `doc`'s tape, which the tree's containment and the kind-set axes read (not spans).
    fn doc_tape(&self, doc: usize) -> Option<&DocTape> {
        if self.mode == Mode::Span {
            return None;
        }
        self.batch.docs[doc].facts.tape.as_deref()
    }

    /// The axis's set as the code numbers of `t`, document `doc`'s tape: the codes of a kind in it (every code for the
    /// tree's containment).
    fn set<T: Tape>(&self, doc: usize, t: &T) -> CodeSet<'_> {
        self.sets[doc].get_or_init(|| {
            let tag = self.batch.docs[doc].tag();
            let key = (if self.mode == Mode::Tree { u16::MAX } else { u16::from(tag) }, std::ptr::from_ref(t.table()) as usize);
            let mut shared = self.shared.lock();
            shared
                .entry(key)
                .or_insert_with(|| {
                    // Its bits in the batch's blocks (decision 0628 §2).
                    let mut bits = rerail_blocks::vector::Vector::with_capacity_in(source_room(), t.table().set_words());
                    bits.resize(t.table().set_words(), 0u32);
                    let held = |bits: rerail_blocks::vector::Vector<u32>| CodeSetBuf::over(Arc::new(bits), true, t.table().len() as u32);
                    if self.mode == Mode::Tree {
                        t.table().set_into(|_| true, &mut bits);
                        return held(bits);
                    }
                    // An ERROR node's kind is `ERROR_SYMBOL` (`Facts::kind`), slot 0 of its tag's stride whatever kind
                    // its entry holds: a member where the set names ERROR, as `member` and the device's bits read it
                    // (0289).
                    t.table().set_into(
                        |e| {
                            let slot = if e.flags & rerail_tape_format::CODE_ERROR != 0 { 0 } else { u32::from(e.kind) };
                            self.has_slot(tag, slot)
                        },
                        &mut bits,
                    );
                    held(bits)
                })
                .clone()
        })
        .view()
    }

    /// Each node of document `doc`, in order, and whether it is in the set: off its tape, opened once.
    fn each_member(&self, doc: usize, mut f: impl FnMut(u32, bool)) {
        let p = &self.batch.docs[doc];
        match self.doc_tape(doc) {
            Some(dt) => with_tape!(self.tape_of(dt), |t| {
                let set = self.set(doc, &t);
                for (l, id) in p.nodes().map(|(l, x)| (l as usize, x)) {
                    f(l as u32, self.is_member(&set, doc, &t, id as usize));
                }
            }),
            None => (0..p.len()).for_each(|l| f(l, self.member(doc, l))),
        }
    }

    /// `containers` on document `doc`'s tape `t`: the climb is the tape's parents, kept where the projection has them.
    fn containers_on<T: Tape>(&self, t: &T, doc: usize, p: &Projected, local: u32, out: &mut FrameVec<'_, u32>) {
        let set = self.set(doc, t);
        let axis = match self.mode {
            Mode::Axis(axis) => Some(axis),
            _ => None,
        };
        let id = p.node(local) as usize;
        if axis == Some(Axis::Has) && !self.is_member(&set, doc, t, id) {
            return;
        }
        let mut up = t.parent(id);
        while let Some(a) = up {
            let l = p.local_of_node(a as u32);
            if l != NONE && (matches!(axis, None | Some(Axis::Has)) || self.is_member(&set, doc, t, a)) {
                out.push(l);
                if axis == Some(Axis::Nearest) {
                    break;
                }
            }
            up = t.parent(a);
        }
    }

    /// `contained` on document `doc`'s tape `t`: the subtree is the tape's interval, kept where the projection has it.
    fn contained_on<T: Tape>(&self, t: &T, doc: usize, p: &Projected, local: u32, out: &mut FrameVec<'_, u32>) {
        let set = self.set(doc, t);
        let axis = match self.mode {
            Mode::Axis(axis) => Some(axis),
            _ => None,
        };
        let id = p.node(local) as usize;
        if matches!(axis, Some(Axis::Nearest | Axis::Inside)) && !self.is_member(&set, doc, t, id) {
            return;
        }
        let (mut n, end) = (id + 1, t.subtree_end(id));
        while n < end {
            let l = p.local_of_node(n as u32);
            if l != NONE {
                match axis {
                    None | Some(Axis::Inside) => out.push(l),
                    Some(Axis::Has) if self.is_member(&set, doc, t, n) => out.push(l),
                    Some(Axis::Has) => {}
                    // The subtree, less what lies below a nearer member: its nearest is that member or lower.
                    Some(Axis::Nearest) => {
                        out.push(l);
                        if self.is_member(&set, doc, t, n) {
                            n = t.subtree_end(n);
                            continue;
                        }
                    }
                }
            }
            n += 1;
        }
    }

    /// The axis `axis` over the set of kind atoms `kinds`, its batch's solve run on `binding`. Nothing is made until
    /// a join reads it.
    pub fn axis(batch: Arc<Batch>, axis: Axis, kinds: &[i64], binding: crate::code_rule_dsl::facts::nearest::Binding) -> Self {
        use crate::code_rule_dsl::facts::core::{KIND_STRIDE, kind_atom};
        let mut kinds: Vector<i64> = Vector::from_iter(kinds.iter().copied());
        kinds.sort_unstable();
        let mut members: Vector<u32> = Vector::with_capacity(256 * KIND_STRIDE as usize / 32);
        members.resize(256 * KIND_STRIDE as usize / 32, 0);
        for (tag, d) in batch.dialects.iter() {
            for code in 0..KIND_STRIDE as usize {
                if kinds.binary_search(&i64::from(kind_atom(tag, d.canonical.get(code).copied().unwrap_or(code as u16)))).is_ok() {
                    let at = usize::from(tag) * KIND_STRIDE as usize + code;
                    members[at / 32] |= 1 << (at % 32);
                }
            }
        }
        let mut sorted: Vec<i64> = kinds.into_iter().collect();
        sorted.sort_unstable();
        Within { members, kinds: Arc::from(sorted), binding, ..Within::new(batch, Mode::Axis(axis)) }
    }

    /// The batch whose nodes it reads.
    pub(super) fn batch(&self) -> &Arc<Batch> {
        &self.batch
    }

    /// Whether the batch's solve answers the `n` side: an axis of ancestors in the set (`has` reads every ancestor),
    /// or containment in the tree, the ancestors of every kind (`inside` of the set of all kinds; decision 0277).
    fn solvable(&self) -> bool {
        matches!(self.mode, Mode::Axis(Axis::Nearest | Axis::Inside) | Mode::Tree)
    }

    /// Tests: whether the batch's solve has been made.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn is_solved(&self) -> bool {
        self.solved.get().is_some()
    }

    /// Tests: the rows made per looked-up node so far, both sides.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn made_rows(&self) -> usize {
        let made = self.made.lock();
        made[0] + made[1]
    }

    /// The first id of the rows made per looked-up `n`.
    fn looked_up(&self) -> usize {
        if self.solvable() { LOOKED_UP } else { 0 }
    }

    /// The batch's solve: every node's nearest strict ancestor in the set by the transducer's FIX, then per node its
    /// rows (that ancestor, or for `inside` the chain of them). Shared with the batch's other axes over its set
    /// (`Solves`): an `inside` whose set nests nowhere reads its `nearest`'s rows.
    fn solved(&self) -> &Solved {
        crate::code_rule_dsl::logic::profile::once::<Arc<Solved>>(&self.solved, "axis: solved", || {
            let Some(solves) = &self.solves else { return self.solve(None) };
            let slot = if matches!(self.mode, Mode::Axis(Axis::Inside)) { &solves.inside } else { &solves.nearest };
            Arc::clone(crate::code_rule_dsl::logic::profile::once(slot, "axis: solved (shared)", || self.solve(Some(&solves.nearest))))
        })
    }

    /// The solve made: for an `inside` given its set's `nearest` (`Solves`), that one where no member's nearest member
    /// ancestor has one (the chains are single), so both read one relation.
    fn solve(&self, nearest: Option<&OnceLock<Arc<Solved>>>) -> Arc<Solved> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
        let inside = matches!(self.mode, Mode::Axis(Axis::Inside) | Mode::Tree);
        let nearest = nearest.filter(|_| matches!(self.mode, Mode::Axis(Axis::Inside)));
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if let Some(s) = self.solved_on_device() {
            // The device writes the rows, not the chains: an `inside`'s rows hold its `nearest`'s, so as many rows are
            // the same rows.
            if let Some(n) = nearest.and_then(|n| n.get()).filter(|n| n.rows.len() == s.rows.len()) {
                return Arc::clone(n);
            }
            return Arc::new(s);
        }
        let found = self.found();
        if let Some(slot) = nearest
            && !nests(&found)
        {
            return Arc::clone(slot.get_or_init(|| Arc::new(self.solved_from(&found, false))));
        }
        Arc::new(self.solved_from(&found, inside))
    }

    /// Per node row its nearest strict ancestor in the set, a node row (`nearest::NONE` for none): on each document's
    /// tape, or by the transducer's FIX over the batch's parents.
    fn found(&self) -> Vector<u32> {
        use crate::code_rule_dsl::logic::profile;
        use crate::code_rule_dsl::facts::nearest::{self as file_local, Trees};
        let _span = profile::span(|| "kind-set axis solved for the batch".into());
        let n = self.batch.nodes().total();
        if self.binding == Binding::Cpu && (0..self.batch.docs.len()).all(|doc| self.doc_tape(doc).is_some()) {
            profile::work(profile::Unit::Node, n as u64);
            return self.found_on_tapes(n);
        }
        let (mut parent, mut kind): (Vector<u32>, Vector<i64>) = (Vector::with_capacity(n), Vector::with_capacity(n));
        for (doc, p) in self.batch.docs.iter().enumerate() {
            let base = self.batch.nodes().at(doc) as u32;
            for l in 0..p.len() {
                let up = p.parent(l as usize);
                parent.push(if up == NONE { file_local::NONE } else { base + up });
            }
            self.each_member(doc, |_, m| kind.push(i64::from(m)));
        }
        profile::work(profile::Unit::Node, n as u64);
        // Membership is the kind: the set is `{1}`.
        let trees = Trees { parent: &parent, kind: &kind };
        file_local::nearest(&trees, &[rerail_blocks::vector![1]], self.binding)
            .or_else(|_| file_local::nearest(&trees, &[rerail_blocks::vector![1]], Binding::Cpu))
            .expect("the CPU's nearest pass")
            .pop()
            .unwrap_or_default()
    }

    /// Per node row its rows: its nearest member ancestor (`found`, a node row), or for `inside` the chain of them;
    /// counted, then written once as ids into the axis's relation (decision 0353 step 5).
    fn solved_from(&self, found: &[u32], inside: bool) -> Solved {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        use crate::code_rule_dsl::facts::nearest as file_local;
        use crate::code_rule_dsl::facts::rows::Part;
        let n = found.len();
        let chain = |v: usize, each: &mut dyn FnMut(u32)| {
            let mut a = found[v];
            while a != file_local::NONE {
                each(a);
                a = if inside { found[a as usize] } else { file_local::NONE };
            }
        };
        let mut start = Vector::with_capacity(n + 1);
        let mut len = 0u32;
        for v in 0..n {
            start.push(len);
            chain(v, &mut |_| len += 1);
        }
        start.push(len);
        // A derived fact like a rule's head, in a run's block alone, with room for an index at every entry of its
        // directory (`Part::over_key_runs`), as the device's solve writes it. Each column holds its node cells, below
        // `1 << 32` (decision 0724 §9): one run, of high bits 0.
        let (rows, keys) = Part::over_key_runs(crate::code_rule_dsl::facts::rows::Life::Run, 2, len as usize, usize::from(len > 0));
        if len > 0 {
            keys.put(0, 0, 0);
        }
        let ids = node_ids(&self.batch);
        debug_assert!(ids.len() == n && (0..n).step_by(n / 64 + 1).all(|v| i64::from(ids[v]) == self.batch.id(v, &mut memo)), "a node row's id read in order is its id");
        // Both columns made apart, then each written where it lies a chunk at a time (`Part::put_column4`), not a
        // `put` a value (its chunk found and its run's high bits checked each time).
        let (mut outer, mut inner): (Vec<u32>, Vec<u32>) = (Vec::with_capacity(len as usize), Vec::with_capacity(len as usize));
        for v in 0..n {
            chain(v, &mut |a| {
                outer.push(ids[v]);
                inner.push(ids[a as usize]);
            });
        }
        for (c, vals) in [&outer, &inner].into_iter().enumerate() {
            // SAFETY: rows `0..len` are reserved and nothing reads them before `written`; the columns are 4 bytes
            // wide, new (unsealed), ids below `1 << 32` under the one run of high bits 0 (`keys.put(0, 0, 0)`).
            unsafe { rows.put_column4(c, 0, vals) };
        }
        // SAFETY: rows `0..len` are written.
        unsafe { rows.written(len) };
        Solved {
            start,
            rows,
            by_outer: OnceLock::new(),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            start_in_block: None,
        }
    }

    /// Each node row's nearest member ancestor on its document's tape: one pass of the set's matches (`nearest_all`),
    /// kept where the projection has them, mapped to node rows.
    fn found_on_tapes(&self, n: usize) -> Vector<u32> {
        use crate::code_rule_dsl::facts::nearest as file_local;
        let mut found = Vector::with_capacity(n);
        let mut near = Vector::new();
        for (doc, p) in self.batch.docs.iter().enumerate() {
            let base = self.batch.nodes().at(doc) as u32;
            let dt = self.doc_tape(doc).expect("every document holds its tape");
            with_tape!(self.tape_of(dt), |t| {
                near.resize(t.len(), 0);
                let set = self.set(doc, &t);
                nearest_all(&t, &set, |id| p.local_of_node(id as u32) != NONE && self.is_member(&set, doc, &t, id), &mut near);
            });
            found.extend(p.nodes().map(|(_, id)| match near[id as usize] {
                rerail_tape_format::tape::NONE => file_local::NONE,
                a => base + p.local_of_node(a),
            }));
        }
        found
    }

    /// The solve's first row per node row (`nodes + 1` values).
    fn starts(&self) -> &[u32] {
        let s = self.solved();
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if let Some(at) = s.start_in_block {
            let n = self.batch.nodes().total() + 1;
            // SAFETY: the device wrote `n` values there, in the batch's block, which lives as long as the batch this
            // axis holds.
            return unsafe { std::slice::from_raw_parts(self.batch.block.ptr::<u32>(at), n) };
        }
        &s.start
    }

    /// Whether the axis is solved on the device: the binding is the device's and a solve is registered.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn on_device(&self) -> bool {
        self.binding == Binding::Metal && crate::code_rule_dsl::facts::nearest::axis_solve().is_some()
    }

    /// The solve's rows by their outer node (`Solved::by_outer`): each row's outer id found as a node row once, then
    /// counted and placed. A lookup by `a` walked `a`'s subtree and searched each node's run for `a` (`nearest` by its
    /// definition in `rf_qn`: 885 k rows in 9.7 s on all, where a scan's rows by `a` take one read each).
    fn by_outer(&self) -> (&[u32], &[u32]) {
        let s = self.solved();
        let (starts, rows) = s.by_outer.get_or_init(|| {
            let _span = crate::code_rule_dsl::logic::profile::span(|| "kind-set axis: its rows by the outer node".into());
            let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
            let solved = &s.rows;
            let n = self.batch.nodes().total();
            let outer: Vector<u32> = (0..solved.len())
                .map(|r| match self.batch.node(solved.get(r, 1), &mut memo) {
                    Some((doc, local)) => (self.batch.nodes().at(doc) + local as usize) as u32,
                    None => u32::MAX,
                })
                .collect();
            let mut starts: Vector<u32> = (0..n + 1).map(|_| 0).collect();
            for &o in outer.iter().filter(|&&o| o != u32::MAX) {
                starts[o as usize + 1] += 1;
            }
            for i in 0..n {
                starts[i + 1] += starts[i];
            }
            let mut at: Vector<u32> = starts.iter().copied().collect();
            let mut rows: Vector<u32> = (0..starts[n]).map(|_| 0).collect();
            for (r, &o) in outer.iter().enumerate().filter(|(_, o)| **o != u32::MAX) {
                rows[at[o as usize] as usize] = r as u32;
                at[o as usize] += 1;
            }
            (starts, rows)
        });
        (starts, rows)
    }

    /// The solve's rows: the axis's relation.
    fn solved_rows(&self) -> &crate::code_rule_dsl::facts::rows::Part {
        &self.solved().rows
    }

    /// Its solve and those of `more` on the host, in one relation as the device writes it (`solved_with`): its rows,
    /// then each one's of `more`, each batch's written as `solved_from` writes it (its documents' key runs, per node
    /// row its nearest member ancestor, or for `inside` the chain of them).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn solved_on_host_with(&self, more: &[&Within]) -> crate::code_rule_dsl::facts::rows::Part {
        use crate::code_rule_dsl::facts::nearest as file_local;
        use crate::code_rule_dsl::facts::rows::{Life, Part};
        let inside = matches!(self.mode, Mode::Axis(Axis::Inside) | Mode::Tree);
        let all: Vec<&Within> = std::iter::once(self).chain(more.iter().copied()).collect();
        let found: Vec<Vector<u32>> = all.iter().map(|w| w.found()).collect();
        let chain = |found: &[u32], v: usize, each: &mut dyn FnMut(u32)| {
            let mut a = found[v];
            while a != file_local::NONE {
                each(a);
                a = if inside { found[a as usize] } else { file_local::NONE };
            }
        };
        // Per batch, per node row its first row in the relation (past the batches' before).
        let (mut starts, mut len) = (Vec::with_capacity(all.len()), 0u32);
        for f in found.iter().take(all.len()) {
            let mut start = Vector::with_capacity(f.len() + 1);
            for v in 0..f.len() {
                start.push(len);
                chain(f, v, &mut |_| len += 1);
            }
            start.push(len);
            starts.push(start);
        }
        // Each column its node cells, below `1 << 32` (decision 0724 §9): one run, of high bits 0.
        let (rows, keys) = Part::over_key_runs(Life::Run, 2, len as usize, usize::from(len > 0));
        if len > 0 {
            keys.put(0, 0, 0);
        }
        let mut at = 0u32;
        for (w, f) in all.iter().zip(&found) {
            // Each node row's id read once, in order (`node_ids`), not searched for each pair's two ends.
            let ids = node_ids(&w.batch);
            for v in 0..f.len() {
                let id = i64::from(ids[v]);
                chain(f, v, &mut |a| {
                    // SAFETY: row `at` is below the `len` rows reserved, and nothing reads it before `written`.
                    unsafe {
                        rows.put(at, 0, id);
                        rows.put(at, 1, i64::from(ids[a as usize]));
                    }
                    at += 1;
                });
            }
        }
        // SAFETY: rows `0..len` are written.
        unsafe { rows.written(len) };
        rows
    }

    /// The solve made on the device off the batch's tapes (decision 0353 step 4), when the binding is the device's
    /// and one is registered: `None` sends it to the host's.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn solved_on_device(&self) -> Option<Solved> {
        // The binding first: the views' directory is the device's alone, and made for a run on the CPU it was most of
        // an edit's within solve (every document's views made, then dropped for the host's solve).
        if !self.on_device() {
            return None;
        }
        let views = super::device_chunk::views_in_place(&self.batch)?;
        let keep = Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync>;
        self.solved_over(views, keep).map(|c| Solved { start: Vector::new(), rows: c.rows, by_outer: OnceLock::new(), start_in_block: Some(c.start) })
    }

    /// The walk of `has_walk` over `views` (the batch's views, or a layered source's over the batch and its values:
    /// `values::Layered`), of `nodes` node rows, `keep` keeping them: for containment and every kind-set axis.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(super) fn walk_over(&self, views: &super::device_chunk::ViewsInPlace, nodes: usize, keep: Arc<dyn std::any::Any + Send + Sync>) -> Option<crate::code_rule_dsl::facts::vtab::HasWalk> {
        use crate::code_rule_dsl::facts::vtab::HasWalk;
        let axis = match self.mode {
            Mode::Axis(Axis::Has) => HasWalk::HAS,
            Mode::Axis(Axis::Inside) => HasWalk::INSIDE,
            Mode::Axis(Axis::Nearest) => HasWalk::NEAREST,
            Mode::Tree => HasWalk::EVERY,
            Mode::Span => return None,
        };
        // The node view as the device reads it.
        let view = views.read_of(super::device_chunk::VIEW_NODE, keep)?;
        Some(HasWalk { nodes, view, kinds: Arc::clone(&self.kinds), axis })
    }

    /// Whether `other`'s walk is this one's (the same mode and set), so one walk reads both batches' nodes.
    pub(super) fn walks_as(&self, other: &Within) -> bool {
        self.mode == other.mode && self.kinds == other.kinds
    }

    /// Its solve and those of the tape values `more` (decision 0431 §8), made on the device in one relation over
    /// `views`, the layered source's directory of the batch and its values (`values::Layered`, kept by `keep`): its
    /// rows, then each value's, as the device binds a layered source's.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub(super) fn solved_with(&self, more: &[&Within], views: &super::device_chunk::ViewsInPlace, keep: Arc<dyn std::any::Any + Send + Sync>) -> Option<crate::code_rule_dsl::facts::rows::Part> {
        if !self.solvable() || more.iter().any(|w| w.mode != self.mode) {
            return None;
        }
        // Solved on the host where the device does not solve it: the rows are the same relation's, in its block, so
        // its readers read it there and keep its indexes, not each a copy of its rows (1 GB of uploads a run over
        // 50 files, each stratum's copy indexed again: decision 0707).
        if !self.on_device() {
            return Some(self.solved_on_host_with(more));
        }
        self.solved_over(views, keep).map(|c| c.rows)
    }

    /// The axis solved on the device over `views`' `node` rows, in one relation (`nearest::AxisSolve`).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn solved_over(&self, views: &super::device_chunk::ViewsInPlace, keep: Arc<dyn std::any::Any + Send + Sync>) -> Option<crate::code_rule_dsl::facts::nearest::SolvedOnDevice> {
        use crate::code_rule_dsl::facts::nearest::AxisRows;
        let rows = if matches!(self.mode, Mode::Axis(Axis::Inside) | Mode::Tree) { AxisRows::Inside } else { AxisRows::Nearest };
        self.solved_as(views, keep, rows)
    }

    /// The axis solved on the device over `views`' `node` rows as `rows` asks (`nearest::AxisSolve`).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn solved_as(&self, views: &super::device_chunk::ViewsInPlace, keep: Arc<dyn std::any::Any + Send + Sync>, rows: crate::code_rule_dsl::facts::nearest::AxisRows) -> Option<crate::code_rule_dsl::facts::nearest::SolvedOnDevice> {
        use crate::code_rule_dsl::facts::core::KIND_STRIDE;
        use crate::code_rule_dsl::facts::nearest::axis_solve;
        let solve = axis_solve().filter(|_| self.binding == Binding::Metal)?;
        let Some((node, nodes)) = views.node_view(&self.batch.block, keep) else {
            crate::code_rule_dsl::logic::profile::decision("kind-set axes (decision 0289)", || "solved on the host: the device reads no tape of the batch".to_owned());
            return None;
        };
        let _span = crate::code_rule_dsl::logic::profile::span(|| "kind-set axis solved on the device off the tape".into());
        // Per tag and slot a bit: the host's `member`, ERROR at slot 0 (`kind_atom`), as the kernel reads an atom.
        let bits = (self.mode != Mode::Tree).then_some(&self.members[..]).filter(|b| b.len() == 256 * KIND_STRIDE as usize / 32);
        match solve(&node, nodes, &self.batch.block, bits, rows) {
            Ok(c) => Some(c),
            Err(why) => {
                crate::code_rule_dsl::logic::profile::decision("kind-set axes (decision 0289)", || format!("solved on the host: {why}"));
                None
            }
        }
    }

    /// The planner expects `keys` more lookups of `n`: the batch's solve is chosen once they cost more than it.
    pub(super) fn expect(&self, keys: f64) {
        // Containment's solve is every ancestor of every node: only a reader of the whole relation chooses it.
        if !self.solvable() || self.mode == Mode::Tree || self.chosen.load(Ordering::Relaxed) {
            return;
        }
        let mut expected = self.expected.lock();
        *expected += keys.max(0.0);
        let nodes = self.batch.nodes().total() as f64;
        if *expected * LOOKUP_NS > nodes * SOLVE_NS {
            self.chosen.store(true, Ordering::Relaxed);
            crate::code_rule_dsl::logic::profile::decision("kind-set axes (decision 0143)", || {
                format!("solved for the batch: the planner expects at least {:.0} lookups over {nodes:.0} nodes", *expected)
            });
        }
    }

    /// Whether `n` lookups read the batch's solve.
    fn reads_solved(&self) -> bool {
        self.solvable() && (self.chosen.load(Ordering::Relaxed) || self.solved.get().is_some())
    }

    /// Whether node `local` of document `doc` is of a kind in the axis's set.
    fn member(&self, doc: usize, local: u32) -> bool {
        if self.mode == Mode::Tree {
            return true;
        }
        let p = &self.batch.docs[doc];
        // The table's slot is the atom's place in its stride: ERROR's atom is slot 0 (`kind_atom`), as on the tape and
        // in the device's bits. `kind_code` gives ERROR as `u16::MAX`, past the table, which left it out of every set.
        let slot = p.f().kind(p.node(local)) % crate::code_rule_dsl::facts::core::KIND_STRIDE;
        self.has_slot(p.tag(), slot)
    }

    /// Whether kind slot `slot` of tag `tag` is in the axis's set (its bit in `members`).
    fn has_slot(&self, tag: u8, slot: u32) -> bool {
        let at = usize::from(tag) * crate::code_rule_dsl::facts::core::KIND_STRIDE as usize + slot as usize;
        self.members.get(at / 32).is_some_and(|w| w >> (at % 32) & 1 == 1)
    }

    /// The document and local node of node row `row`.
    fn at(&self, row: u32) -> (usize, u32) {
        let doc = self.batch.nodes().doc_of(row as usize, rerail_clif::view_reads::NO_DOC);
        (doc, row - self.batch.nodes().at(doc) as u32)
    }

    fn span(&self, doc: usize, local: u32) -> (u32, u32) {
        let p = &self.batch.docs[doc];
        let id = p.node(local) as usize;
        (p.f().start(id as u32), p.f().end(id as u32))
    }

    /// Document `doc`'s nodes of zero width (locals).
    fn zero(&self, doc: usize) -> &[u32] {
        let (starts, locals) = self.zero.get_or_init(|| {
            let (mut starts, mut locals) = (Vector::with_capacity(self.batch.docs.len() + 1), Vector::new());
            for doc in 0..self.batch.docs.len() {
                starts.push(locals.len() as u32);
                for l in 0..self.batch.docs[doc].len() {
                    let (s, e) = self.span(doc, l);
                    if s == e {
                        locals.push(l);
                    }
                }
            }
            starts.push(locals.len() as u32);
            (starts, locals)
        });
        &locals[starts[doc] as usize..starts[doc + 1] as usize]
    }

    /// The nodes (locals) that hold `local`, added to `out`.
    fn containers(&self, doc: usize, local: u32, out: &mut FrameVec<'_, u32>) {
        let p = &self.batch.docs[doc];
        if let Some(dt) = self.doc_tape(doc) {
            return with_tape!(self.tape_of(dt), |t| self.containers_on(&t, doc, p, local, out));
        }
        if let Mode::Axis(axis) = self.mode {
            if axis == Axis::Has && !self.member(doc, local) {
                return;
            }
            let mut up = p.parent(local as usize);
            while up != NONE {
                if axis == Axis::Has || self.member(doc, up) {
                    out.push(up);
                    if axis == Axis::Nearest {
                        break;
                    }
                }
                up = p.parent(up as usize);
            }
            return;
        }
        if self.mode == Mode::Tree {
            let mut up = p.parent(local as usize);
            while up != NONE {
                out.push(up);
                up = p.parent(up as usize);
            }
            return;
        }
        let (s, e) = self.span(doc, local);
        let holds = |b: u32| {
            let (bs, be) = self.span(doc, b);
            bs <= s && e <= be
        };
        if s == e {
            out.extend((0..p.len()).filter(|&b| holds(b)));
            return;
        }
        out.push(local);
        let mut up = p.parent(local as usize);
        while up != NONE {
            if holds(up) {
                out.push(up);
            }
            up = p.parent(up as usize);
        }
        // Descendants with the same span: down through children of that span.
        let mut stack = InlineVec::<u32, 16>::new();
        stack.push(local);
        while let Some(n) = stack.pop() {
            for c in p.children(n) {
                if self.span(doc, c) == (s, e) {
                    out.push(c);
                    stack.push(c);
                }
            }
        }
    }

    /// The nodes (locals) that `local` holds, added to `out`.
    fn contained(&self, doc: usize, local: u32, out: &mut FrameVec<'_, u32>) {
        let p = &self.batch.docs[doc];
        if let Some(dt) = self.doc_tape(doc) {
            return with_tape!(self.tape_of(dt), |t| self.contained_on(&t, doc, p, local, out));
        }
        if let Mode::Axis(axis) = self.mode {
            let end = local + p.size(local as usize);
            match axis {
                _ if axis != Axis::Has && !self.member(doc, local) => {}
                Axis::Inside => out.extend(local + 1..=end),
                Axis::Has => out.extend((local + 1..=end).filter(|&n| self.member(doc, n))),
                Axis::Nearest => {
                    // The subtree, less what lies below a nearer member: its nearest is that member or lower.
                    let mut n = local + 1;
                    while n <= end {
                        out.push(n);
                        n += if self.member(doc, n) { p.size(n as usize) + 1 } else { 1 };
                    }
                }
            }
            return;
        }
        if self.mode == Mode::Tree {
            out.extend(local + 1..=local + p.size(local as usize));
            return;
        }
        let (s, e) = self.span(doc, local);
        let end = local + p.size(local as usize);
        let from = out.len();
        out.extend(local..=end);
        let mut up = p.parent(local as usize);
        while up != NONE && self.span(doc, up) == (s, e) {
            out.push(up);
            up = p.parent(up as usize);
        }
        let (subtree, held) = (from + (end - local + 1) as usize, out.len());
        for &z in self.zero(doc) {
            let (zs, _) = self.span(doc, z);
            if s <= zs && zs <= e && !(local..=end).contains(&z) && !out[subtree..held].contains(&z) {
                out.push(z);
            }
        }
    }

    /// Whether node `n` is strictly below node `a` (ids): in one document, `n` in `a`'s preorder interval of the
    /// projection (`size`, a rank of the held tape's subtree end), the interval the made rows are (`contained`).
    /// Nothing is made, and no tape reader is opened: a reader a call (`tape_of`) cost more than the rows it saved
    /// in strata that check the same nodes again (t50 step 4).
    fn below(&self, n: i64, a: i64) -> bool {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        let (Some((dn, ln)), Some((da, la))) = (self.batch.node(n, &mut memo), self.batch.node(a, &mut memo)) else { return false };
        dn == da && la < ln && ln <= la + self.batch.docs[da].size(la as usize)
    }

    /// The rows of node row `row` as inner (`side` 0) or outer (1), made on the first lookup.
    fn rows(&self, side: usize, row: u32) -> (u32, u32) {
        let runs = self.runs[side].get_or_init(|| Pairs::new(self.batch.nodes().total().max(1)));
        if let Some(run) = made_run(runs, row) {
            return run;
        }
        let (doc, local) = self.at(row);
        self.rows_in(runs, side, doc, local, row)
    }

    /// `rows` when the caller already located `(doc, local)` from `batch.node`: avoids a redundant `doc_of_row` search.
    fn rows_at(&self, side: usize, doc: usize, local: u32, row: u32) -> (u32, u32) {
        let runs = self.runs[side].get_or_init(|| Pairs::new(self.batch.nodes().total().max(1)));
        if let Some(run) = made_run(runs, row) {
            return run;
        }
        self.rows_in(runs, side, doc, local, row)
    }

    fn rows_in(&self, runs: &Pairs, side: usize, doc: usize, local: u32, row: u32) -> (u32, u32) {
        let base = self.batch.nodes().at(doc) as u32;
        rerail_blocks::frame::op(|f| {
            let mut others = f.vec::<u32>();
            if side == 0 { self.containers(doc, local, &mut others) } else { self.contained(doc, local, &mut others) };
            let mut made = self.made.lock();
            if let Some(run) = made_run(runs, row) {
                return run;
            }
            let start = made[side];
            assert!(start + others.len() <= if side == 0 && self.solvable() { OUTER - LOOKED_UP } else { OUTER }, "within: more rows than ids");
            for (i, other) in others.iter().enumerate() {
                let (inner, outer) = if side == 0 { (row, base + other) } else { (base + other, row) };
                let (k, at) = slot(start + i);
                let chunk = self.chunks[side][k].get_or_init(|| Pairs::new(BASE << k));
                chunk.at(at).store(u64::from(inner) << 32 | u64::from(outer), Ordering::Relaxed); // bits: two node rows
            }
            made[side] += others.len();
            if side == 0 {
                self.len.store(made[0], Ordering::Release);
            }
            let run = ((start + if side == 0 { self.looked_up() } else { OUTER }) as u32, others.len() as u32);
            // After its rows: a reader that finds the run reads them.
            runs.at(row as usize).store((u64::from(run.0) + 1) << 32 | u64::from(run.1), Ordering::Release); // bits: a run's start and length
            run
        })
    }

    /// What column `column` holds: both the batch's nodes, in every mode.
    pub(super) fn col_kind(&self, column: usize) -> Option<super::made::ColKind> {
        (column < 2).then_some(super::made::ColKind::Node)
    }

    fn names(&self) -> [&'static str; 2] {
        match self.mode {
            Mode::Tree | Mode::Axis(_) => ["n", "a"],
            Mode::Span => ["inner", "outer"],
        }
    }

    /// `Source::value` with the directory's searches' memo `memo`, a reader's of many rows (`lookup_read`).
    fn value_memo(&self, row: usize, column: usize, memo: &mut u32) -> i64 {
        if self.solvable() && row < LOOKED_UP {
            return self.solved_rows().get(row as u32, column.min(1));
        }
        let pair = self.pair(row);
        self.batch.id(if column == 0 { (pair >> 32) as usize } else { (pair & 0xffff_ffff) as usize }, memo) // bits: two node rows
    }
    /// A row made per looked-up node (not the solve's): inner node row << 32 | outer node row.
    fn pair(&self, row: usize) -> u64 {
        debug_assert!(!(self.solvable() && row < LOOKED_UP), "a solved row is the relation's");
        let side = usize::from(row >= OUTER);
        let (k, at) = slot(row - if side == 0 { self.looked_up() } else { OUTER });
        self.chunks[side][k].get().unwrap_or_else(|| panic!("within: row {row} not made (mode {:?}, solvable {}, solved {}, {} made)", self.mode, self.solvable(), self.solved.get().is_some(), self.made.lock()[side])).at(at).load(Ordering::Relaxed)
    }

    fn shape(&self) -> Shape {
        *self.shape.get_or_init(|| {
            if let Mode::Axis(axis) = self.mode {
                return self.axis_shape(axis);
            }
            let (mut rows, mut nodes, mut ancestors, mut sq_inner) = (0i64, 0i64, 0i64, 0i64);
            let mut per = Vec::with_capacity(self.batch.docs.len());
            for p in &self.batch.docs {
                let before = rows;
                for (l, _, depth) in p.places() {
                    // Span mode counts the node itself on both sides.
                    let own = i64::from(self.mode == Mode::Span);
                    let (d, s) = (i64::from(depth) + own, i64::from(p.size(l as usize)) + own);
                    rows += d;
                    nodes += 1;
                    ancestors += i64::from(s > 0);
                    sq_inner += d * d;
                }
                per.push(doc_count(rows - before));
            }
            let _ = self.doc_rows.set(per);
            // The ancestor side is priced by its mean subtree size, as the planner prices `nearest`'s descent: the
            // size-weighted mean (the sum of squared subtree sizes over rows) is the subtree of a pair's ancestor,
            // which a document's root and its largest classes make about a thousand nodes, while the ancestors a
            // rule binds (its functions, blocks, statements) hold tens. Priced so, a rule from a function's nodes
            // scanned every containment pair rather than look up each function's subtree.
            let ancestors = ancestors.max(1);
            let sq_outer = rows.saturating_mul(rows) / ancestors;
            Shape { rows, ndv: [nodes, ancestors], sq: [sq_inner, sq_outer] }
        })
    }

    /// An axis's statistics, from one pass over each document's nodes in preorder: its members, the nodes below
    /// one (`covered`), the members' subtree sizes and depths. Exact rows; postings of the side that holds several
    /// rows per value are spread evenly where the tree does not give them.
    fn axis_shape(&self, axis: Axis) -> Shape {
        let mut c = AxisCounts::default();
        let mut per = Vec::with_capacity(self.batch.docs.len());
        for doc in 0..self.batch.docs.len() {
            let d = self.axis_counts(doc);
            per.push(doc_count(match axis {
                Axis::Nearest => d.covered,
                Axis::Inside => d.below,
                Axis::Has => d.above,
            }));
            c.add(d);
        }
        let _ = self.doc_rows.set(per);
        let AxisCounts { members, covered, below, below_sq, above, above_sq, nodes } = c;
        let spread = |rows: i64, ndv: i64| rows * rows / ndv.max(1);
        match axis {
            // A member that is a leaf holds no row: at most one value per row.
            Axis::Nearest => Shape { rows: covered, ndv: [covered, members.min(covered)], sq: [covered, spread(covered, members.min(covered))] },
            Axis::Inside => Shape { rows: below, ndv: [covered, members.min(below)], sq: [spread(below, covered), below_sq] },
            Axis::Has => {
                let ancestors = above.min(nodes);
                Shape { rows: above, ndv: [members, ancestors], sq: [above_sq, spread(above, ancestors)] }
            }
        }
    }

    /// Document `doc`'s part of `axis_shape`'s counts: one walk of its nodes.
    fn axis_counts(&self, doc: usize) -> AxisCounts {
        let p = &self.batch.docs[doc];
        let mut c = AxisCounts::default();
        // The end of the outermost member's subtree the walk is in.
        let mut until: Option<u32> = None;
        self.each_member(doc, |l, member| {
            c.nodes += 1;
            if until.is_some_and(|u| l <= u) {
                c.covered += 1;
            }
            if !member {
                return;
            }
            let size = p.size(l as usize);
            if !until.is_some_and(|u| l <= u) {
                until = Some(l + size);
            }
            let (s, d) = (i64::from(size), i64::from(p.depth(l as usize)));
            c.members += 1;
            c.below += s;
            c.below_sq += s * s;
            c.above += d;
            c.above_sq += d * d;
        });
        c
    }

    /// Whether the relation has no row, found without counting them all: an axis's documents are walked until one
    /// holds a row (a native stratum asks this of each relation its rules join, and counted, every document's every
    /// containment pair was walked; 14 ms of a warm run that ran no rule).
    fn holds_no_row(&self) -> bool {
        if self.solvable() {
            if self.solved.get().is_some() {
                return self.solved_rows().len() == 0;
            }
            if let Some(shape) = self.shape.get() {
                return shape.rows == 0;
            }
            if let Mode::Axis(axis) = self.mode {
                return (0..self.batch.docs.len()).all(|doc| self.axis_counts(doc).rows(axis) == 0);
            }
            return self.shape().rows == 0;
        }
        self.len() == 0
    }
}

/// An axis's counts over documents (`Within::axis_counts`): its members, the nodes inside a member's subtree, the
/// members' subtree sizes and depths (and their squares), and the nodes walked.
#[derive(Clone, Copy, Default)]
struct AxisCounts {
    members: i64,
    covered: i64,
    below: i64,
    below_sq: i64,
    above: i64,
    above_sq: i64,
    nodes: i64,
}

impl AxisCounts {
    fn add(&mut self, o: AxisCounts) {
        self.members += o.members;
        self.covered += o.covered;
        self.below += o.below;
        self.below_sq += o.below_sq;
        self.above += o.above;
        self.above_sq += o.above_sq;
        self.nodes += o.nodes;
    }
    /// The axis's rows of these counts (`axis_shape`'s `rows`).
    fn rows(&self, axis: Axis) -> i64 {
        match axis {
            Axis::Nearest => self.covered,
            Axis::Inside => self.below,
            Axis::Has => self.above,
        }
    }
}

impl Source for Within {
    /// A document's rows are its nodes' (an axis never leaves its document), in the row space `value` reads: the
    /// batch's solve, where each node row's pairs are its run (decision 0494). The span mode's rows are made by lookup
    /// and have no such space: `None`.
    fn rows_of_documents(&self, docs: &std::collections::BTreeSet<u32>) -> Option<rerail_blocks::vector::Vector<usize>> {
        if !self.solvable() {
            return None;
        }
        let (start, nodes) = (self.starts(), self.batch.nodes());
        Some(docs.iter().filter_map(|&k| self.batch.docs.position(k)).flat_map(|i| start[nodes.at(i)] as usize..start[nodes.at(i + 1)] as usize).collect())
    }
    fn as_any(&self) -> Option<&dyn std::any::Any> {
        Some(self)
    }
    /// The batch's solve, the relation it was written into, where it lies (decision 0353 step 5), once a read made it:
    /// asked by a reader that probes (the CPU's join classes, an index of a whole view), the solve is not made for it,
    /// and its lookups walk the tree per looked-up node. An axis with no solve has none.
    fn in_block(&self) -> Option<crate::code_rule_dsl::facts::rows::InBlock> {
        (self.solvable() && self.solved.get().is_some()).then(|| self.solved_rows().in_block(self.solved_rows().len()))
    }
    /// Read whole (the device's stage over the whole axis, on every target): the batch's solve, made now.
    fn in_block_whole(&self) -> Option<crate::code_rule_dsl::facts::rows::InBlock> {
        self.solvable().then(|| self.solved_rows().in_block(self.solved_rows().len()))
    }
    /// The batch's solve where something made it; else `None`: a probe by a few nodes reads the rows its lookups make
    /// (`value`), as the program's walk did, not every node's solved.
    fn in_block_made(&self) -> Option<crate::code_rule_dsl::facts::rows::InBlock> {
        self.solved.get().and_then(|_| self.in_block())
    }
    /// A solvable axis's solve is a relation in a block (`in_block`), not made by the asking.
    fn whole_in_block(&self) -> bool {
        self.solvable()
    }
    fn columns(&self) -> Vec<String> {
        self.names().iter().map(|&c| c.to_owned()).collect()
    }
    /// By the inner node (column 0). A solvable axis's rows are its solve's, each node row's run in node row order: a
    /// document's rows a run, its nodes' ids rising with their rows. An axis made by lookup holds each node's run
    /// where it was made: every node's made (a scan), its runs in the order of their rows, each one node's, joined
    /// where a node's id follows the last run's.
    fn laid(&self) -> rerail_blocks::order::Laid {
        use rerail_blocks::order::{Laid, Order};
        let mut laid = Laid::no_rows();
        // Unsolved, each document's rows counted from the tree (`doc_rows`): asking how they lie makes no solve.
        if self.solvable() && self.solved.get().is_none() {
            self.shape();
            for &n in self.doc_rows.get().expect("shape counts each document's rows") {
                laid.push(n, Order::on(0, &[]));
            }
            return laid;
        }
        if self.solvable() {
            if self.solved.get().is_some() {
                let (start, nodes) = (self.starts(), self.batch.nodes());
                for i in 0..self.batch.docs.len() {
                    laid.push(start[nodes.at(i + 1)] - start[nodes.at(i)], Order::on(0, &[]));
                }
                return laid;
            }
            // Count each document's pairs from its tree without materializing `self.solved()` (as `len()` avoids
            // solving for a count alone; forcing `solved` also switches `by_outer` on later lookups by `a`).
            for doc in 0..self.batch.docs.len() {
                let n = match self.mode {
                    Mode::Tree => self.batch.docs[doc].places().map(|(_, _, depth)| depth).sum::<u32>(),
                    Mode::Axis(Axis::Nearest) => self.axis_counts(doc).covered as u32,
                    Mode::Axis(Axis::Inside) => self.axis_counts(doc).below as u32,
                    _ => unreachable!(),
                };
                laid.push(n, Order::on(0, &[]));
            }
            return laid;
        }
        let n = Source::len(self);
        let runs = self.runs[0].get_or_init(|| Pairs::new(self.batch.nodes().total().max(1)));
        let mut made: Vec<(u32, u32)> = (0..self.batch.nodes().total() as u32).filter_map(|row| made_run(runs, row)).filter(|r| r.1 > 0).collect();
        made.sort_unstable();
        let mut last: Option<i64> = None;
        for (at, len) in made {
            debug_assert_eq!(at, laid.len(), "within: a node's run where the last ends");
            let first = self.value(at as usize, 0);
            laid.push_joined(len, &Order::on(0, &[]), last.is_some_and(|l| l <= first));
            last = Some(first);
        }
        debug_assert_eq!(laid.len() as usize, n, "within: every row in a node's run");
        laid
    }
    fn col_bounds(&self, column: usize) -> Option<[i64; 2]> {
        self.col_kind(column).map(|k| self.batch.bounds_of(k))
    }
    /// Every pair once: a scan makes each node's containers, ids `0..len`. A solvable axis's are its solve's pairs,
    /// counted exactly from the tree (`shape`) until something reads them: a guest round digests each input by its
    /// length, and the solve made for that count alone held 780 MB of a PostHog run's 2.5 GB peak.
    fn len(&self) -> usize {
        if self.solvable() {
            if self.solved.get().is_some() {
                return self.solved_rows().len() as usize;
            }
            return self.shape().rows as usize;
        }
        *self.all.get_or_init(|| {
            for row in 0..self.batch.nodes().total() as u32 {
                self.rows(0, row);
            }
            self.len.load(Ordering::Acquire)
        })
    }
    fn estimated_len(&self) -> usize {
        self.shape().rows as usize
    }
    fn holds_none(&self) -> bool {
        self.holds_no_row()
    }
    /// By `n`: its containers listed up the tree, 5.5 derived lookups; a kind-set axis's, 3 (decision 0312). By
    /// `a`: the solved pairs searched, one.
    fn lookup_cost(&self, column: usize) -> f64 {
        match (self.mode, column) {
            (Mode::Axis(_), 0) => 3.0,
            (Mode::Tree | Mode::Span, 0) => 5.5,
            _ => 1.0,
        }
    }
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        let shape = self.shape();
        let per = (shape.rows / shape.ndv[column.min(1)].max(1)).max(1) as usize;
        if batch { per * 8 } else { per }
    }
    fn indexed(&self, column: usize) -> bool {
        column < 2
    }
    fn made_on_lookup(&self) -> bool {
        true
    }
    /// `has`, read by the device off the tape (decision 0353 step 5): where the batch's views are read in place, its
    /// `node` view, which a stage's walk reads a node's kind, ancestors and subtree through, and the set's atoms.
    /// Containment (`within`, `Mode::Tree`) is `has` of every kind, and `inside` and `nearest` the same walks with
    /// the set tested elsewhere: by `n` its numbered ancestors (nearest's first member), by `a` its subtree (nearest's
    /// less what lies below a nearer member), no pair made.
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    fn has_walk(&self) -> Option<crate::code_rule_dsl::facts::vtab::HasWalk> {
        let v = super::device_chunk::views_in_place(&self.batch)?;
        self.walk_over(v, self.batch.nodes().total(), Arc::clone(&self.batch) as Arc<dyn std::any::Any + Send + Sync>)
    }
    /// A kind-set axis or containment read whole (the device's keyed read, decision 0277): the batch's solve
    /// (decision 0143), one pass over the nodes, chosen from here on, so its `n` lookups read the same rows. Spans
    /// have no such solve.
    fn can_complete_rows(&self) -> bool {
        self.solvable()
    }
    fn complete_rows(&self) -> bool {
        if !self.solvable() {
            return false;
        }
        if !self.chosen.swap(true, Ordering::Relaxed) {
            crate::code_rule_dsl::logic::profile::decision("kind-set axes (decision 0143)", || "solved for the batch: a stratum on the device reads the axis whole (decision 0277)".into());
        }
        true
    }
    /// By `n`, a document's nodes looked up: a node's pairs are its own document's (none crosses documents), so
    /// the rows of the documents `owned` names are found without the batch's solve or a scan.
    fn rows_owned(&self, g: usize, owned: &dyn Fn(i64) -> bool) -> Option<rerail_blocks::vector::Vector<usize>> {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        if g != 0 {
            return None;
        }
        let mut out = rerail_blocks::vector::Vector::new();
        for doc in 0..self.batch.docs.len() {
            let (from, to) = (self.batch.nodes().at(doc), self.batch.nodes().at(doc + 1));
            if from == to || !owned(self.batch.id(from, &mut memo)) {
                continue;
            }
            let ids: Vector<i64> = (from..to).map(|r| self.batch.id(r, &mut memo)).collect();
            out.extend(self.lookup(0, &ids)?);
        }
        Some(out)
    }
    fn expect_lookups(&self, column: usize, keys: f64) {
        if column == 0 {
            self.expect(keys);
        }
    }
    /// `within(n, a)` with both given is a test, not a join (t50 step 4): `lookup_all` reads `n`'s rows (made, or the
    /// batch's solve) for the one of them that is `a`, and `holds` reads the projection's interval of `a` (`below`).
    fn composite(&self) -> bool {
        self.mode == Mode::Tree
    }
    fn lookup_all(&self, equal: &[(usize, i64)]) -> Option<rerail_blocks::vector::Vector<usize>> {
        let (Some(&(_, n)), Some(&(_, a))) = (equal.iter().find(|e| e.0 == 0), equal.iter().find(|e| e.0 == 1)) else { return None };
        if self.mode != Mode::Tree || equal.iter().any(|&(c, v)| v != if c == 0 { n } else { a }) {
            return None;
        }
        Some(self.lookup(0, &[n])?.into_iter().filter(|&r| self.value(r, 1) == a).collect())
    }
    fn holds(&self, equal: &[(usize, i64)]) -> Option<bool> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        if self.mode != Mode::Tree {
            return None;
        }
        let (Some(&(_, n)), Some(&(_, a))) = (equal.iter().find(|e| e.0 == 0), equal.iter().find(|e| e.0 == 1)) else { return None };
        if equal.iter().any(|&(c, v)| v != if c == 0 { n } else { a }) {
            return Some(false);
        }
        Some(self.below(n, a))
    }
    /// The nearest axis's rows by `n` (decision A's one read of a row by its own id): a node has at most one nearest
    /// ancestor in the set, so at most one row (`within`'s climb stops at the first). Read from the batch's solve
    /// (`lookup_read`'s rows): its starts and rows taken once, each value's node found with the search's hint carried
    /// from value to value. Where the axis is not solved for the batch (its rows made per lookup), each value is
    /// `found` 2: the caller probes it as one row. The other axes have a row an ancestor: no such read.
    fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], cursor: &mut super::super::ProbeCursor) -> bool {
        if !matches!(self.mode, Mode::Axis(Axis::Nearest)) || column != 0 {
            return false;
        }
        if values.is_empty() {
            return true;
        }
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        if !self.reads_solved() {
            found[..values.len()].fill(2);
            return true;
        }
        let (nodes, start, rows) = (self.batch.nodes(), self.starts(), self.solved_rows());
        let k = reads.len();
        let memo = &mut cursor.hint[0];
        for (r, &v) in values.iter().enumerate() {
            let at = self.batch.node(v, memo).map(|(doc, local)| nodes.at(doc) + local as usize);
            found[r] = match at {
                Some(row) if start[row] != start[row + 1] => {
                    for (o, &c) in out[r * k..(r + 1) * k].iter_mut().zip(reads) {
                        *o = rows.get(start[row], c.min(1));
                    }
                    1
                }
                _ => 0,
            };
        }
        true
    }
    /// `holds` of a batch of pairs (decision 0706 E5, `within`'s interval walk): the pairs taken in their outer
    /// node's order, each outer node found once with its preorder interval (`below`'s), and each inner node found
    /// from the last one's document (one memo for the batch); a pair holds where the inner node lies in the interval.
    fn holds_batch(&self, cols: [usize; 2], pairs: &[i64], out: &mut [u8]) -> bool {
        if self.mode != Mode::Tree {
            return false;
        }
        let (inner, outer) = match cols {
            [0, 1] => (0, 1),
            [1, 0] => (1, 0),
            _ => return false,
        };
        let n = pairs.len() / 2;
        let mut order: Vec<(i64, i64, u32)> = (0..n).map(|r| (pairs[2 * r + outer], pairs[2 * r + inner], r as u32)).collect();
        order.sort_unstable();
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        let mut last: Option<(i64, Option<(usize, u32, u32)>)> = None;
        for (a, v, r) in order {
            let held = match last {
                Some((x, h)) if x == a => h,
                _ => {
                    let h = self.batch.node(a, &mut memo).map(|(d, l)| (d, l, self.batch.docs[d].size(l as usize)));
                    last = Some((a, h));
                    h
                }
            };
            out[r as usize] = match (held, held.and_then(|_| self.batch.node(v, &mut memo))) {
                (Some((da, la, size)), Some((dn, ln))) => u8::from(dn == da && la < ln && ln <= la + size),
                _ => 0,
            };
        }
        true
    }
    /// By `n` on the batch's solve: each of the node's rows with its values, read from the solve's rows as they are
    /// found. No list of rows is made, and no row's value is read again (`lookup` then `value`). An axis not solved
    /// for the batch gives nothing here (`false`), and its rows are made per lookup as before.
    fn lookup_read(&self, column: usize, value: i64, columns: &[usize], each: &mut dyn FnMut(usize, &[i64])) -> bool {
        // By `a`: `lookup_each`'s rows, `a` the key itself and each `n` read through one memo of the directory's
        // searches (a value read a row searched it afresh: `tp_ref`'s 1.1 M matches by `a`, both columns so read).
        if column == 1 && columns.len() <= 2 {
            let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
            let mut got = [0i64; 2];
            return self.lookup_each(1, &[value], &mut |r| {
                for (j, &c) in columns.iter().enumerate() {
                    got[j] = if c >= 1 { value } else { self.value_memo(r, 0, &mut memo) };
                }
                each(r, &got[..columns.len()]);
            });
        }
        if column != 0 || !self.reads_solved() || columns.len() > 2 {
            return false;
        }
        let Some((doc, local)) = self.batch.node(value, &mut 0) else { return true };
        let row = self.batch.nodes().at(doc) + local as usize;
        let start = self.starts();
        let rows = self.solved_rows();
        let mut got = [0i64; 2];
        for r in start[row]..start[row + 1] {
            for (j, &c) in columns.iter().enumerate() {
                got[j] = rows.get(r, c.min(1));
            }
            each(r as usize, &got[..columns.len()]);
        }
        true
    }
    /// Streams matching column values directly without materializing synthetic row IDs (`rows_at` / `Mutex` /
    /// `chunks`): uses the batch's solve when already built (with `cursor.hint[0]`), and for `Mode::Tree` walks
    /// `Projected::parent` / `Projected::size` directly with zero tape-reader opens, locks, or allocations.
    /// Unsolved `Mode::Axis` / `Mode::Span` return `false` so repeated probes keep using `rows_at`'s per-node cache.
    fn lookup_values_at(
        &self,
        column: usize,
        value: i64,
        columns: &[usize],
        cursor: &mut super::super::ProbeCursor,
        each: &mut dyn FnMut(&[i64]),
    ) -> bool {
        if column >= 2 || columns.len() > 2 {
            return false;
        }
        let fast_solved_0 = column == 0 && self.reads_solved();
        let fast_solved_1 = column == 1 && self.solved.get().is_some();
        let fast_tree = self.mode == Mode::Tree;
        if !fast_solved_0 && !fast_solved_1 && !fast_tree {
            return false;
        }
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let Some((doc, local)) = self.batch.node(value, &mut cursor.hint[0]) else { return true };
        let mut got = [0i64; 2];
        let k = columns.len();
        if fast_solved_0 {
            let row = self.batch.nodes().at(doc) + local as usize;
            let start = self.starts();
            let rows = self.solved_rows();
            for r in start[row]..start[row + 1] {
                for (j, &c) in columns.iter().enumerate() {
                    got[j] = rows.get(r, c.min(1));
                }
                let _caller = _kind.paused();
                each(&got[..k]);
            }
            return true;
        }
        if fast_solved_1 {
            let row = self.batch.nodes().at(doc) + local as usize;
            let (starts, by_out) = self.by_outer();
            let rows = self.solved_rows();
            for &r in &by_out[starts[row] as usize..starts[row + 1] as usize] {
                for (j, &c) in columns.iter().enumerate() {
                    got[j] = if c >= 1 { value } else { rows.get(r, 0) };
                }
                let _caller = _kind.paused();
                each(&got[..k]);
            }
            return true;
        }
        let p = &self.batch.docs[doc];
        if column == 0 {
            let mut up = p.parent(local as usize);
            while up != NONE {
                let other_id = p.global(up);
                for (j, &c) in columns.iter().enumerate() {
                    got[j] = if c == 0 { value } else { other_id };
                }
                let _caller = _kind.paused();
                each(&got[..k]);
                up = p.parent(up as usize);
            }
        } else {
            let end = local + p.size(local as usize);
            for other in local + 1..=end {
                let other_id = p.global(other);
                for (j, &c) in columns.iter().enumerate() {
                    got[j] = if c == 0 { other_id } else { value };
                }
                let _caller = _kind.paused();
                each(&got[..k]);
            }
        }
        true
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<rerail_blocks::vector::Vector<usize>> {
        let mut out = rerail_blocks::vector::Vector::new();
        self.lookup_each(column, values, &mut |r| out.push(r));
        Some(out)
    }
    fn lookup_each(&self, column: usize, values: &[i64], each: &mut dyn FnMut(usize)) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let outer = each;
        let each: &mut dyn FnMut(usize) = &mut |r| { let _caller = _kind.paused(); outer(r) };
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        for &v in values {
            let Some((doc, local)) = self.batch.node(v, &mut memo) else { continue };
            let row = self.batch.nodes().at(doc) + local as usize;
            if column == 0 && self.reads_solved() {
                let start = self.starts();
                (start[row] as usize..start[row + 1] as usize).for_each(&mut *each);
                continue;
            }
            // By `a`, where the rows a scan reads are made (the batch's solve, or every node's containers), its
            // rows are those: in each contained node's run, the pair whose outer node is `a`. A lookup's rows are
            // then the scan's, as a reader of both (a relation's version, `Before`) takes them.
            // Solved: its rows by `a` (`by_outer`), each a read.
            if column == 1 && self.solved.get().is_some() {
                let (starts, rows) = self.by_outer();
                rows[starts[row] as usize..starts[row + 1] as usize].iter().for_each(|&r| each(r as usize));
                continue;
            }
            // Every node's containers made (a scan): in each contained node's run, the pair whose outer node is `a`.
            if column == 1 && self.all.get().is_some() {
                let base = self.batch.nodes().at(doc);
                rerail_blocks::frame::op(|f| {
                    let mut held = f.vec::<u32>();
                    self.contained(doc, local, &mut held);
                    for &c in held.iter() {
                        let (from, n) = self.rows_at(0, doc, c, (base + c as usize) as u32);
                        (from as usize..(from + n) as usize).filter(|&r| self.pair(r) & 0xffff_ffff == row as u64).for_each(&mut *each);
                    }
                });
                continue;
            }
            let (start, n) = self.rows_at(column.min(1), doc, local, row as u32);
            (start as usize..(start + n) as usize).for_each(&mut *each);
        }
        true
    }
    /// A pair's node's document: the key of the document its row is in (`Batch::locate`), no id read.
    fn documents_of(&self, column: usize, each: &mut dyn FnMut(usize, i64)) {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        // A node cell is its document's whatever its key (decision 0724 §9): its document is its key, 0 too.
        if self.solvable() {
            // The solve's rows are ids: each one's document is its node's.
            let rows = self.solved_rows();
            for r in 0..rows.len() {
                let id = rows.get(r, column.min(1));
                let key = self.batch.node(id, &mut memo).map_or(0, |(doc, _)| self.batch.docs[doc].key());
                each(r as usize, i64::from(key));
            }
            return;
        }
        for r in 0..self.len() {
            let pair = self.pair(r);
            let node = if column == 0 { (pair >> 32) as usize } else { (pair & 0xffff_ffff) as usize }; // bits: two node rows
            let p = self.batch.locate(View::Node, node, &mut memo).0;
            each(r, i64::from(p.key()));
        }
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        // The directory's searches' memo, this read's (decision 0353 step 3 on the CPU).
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        self.value_memo(row, column, &mut memo)
    }
    /// From the tree (`shape`): for containment, as many rows as nodes have containers (their depth + 1), per
    /// inner node its depth + 1, per outer node its subtree. Values never cross documents.
    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        let Shape { rows, ndv, sq } = self.shape();
        let [inner, outer] = self.names();
        Some(vec![(inner.to_owned(), rows, ndv[0], sq[0], sq[0]), (outer.to_owned(), rows, ndv[1], sq[1], sq[1])])
    }
}

/// Each node row's id of `batch`, in row order: read once a document in order (`global_near`, its tape read on from
/// the last node's), not its document searched and its tape position selected for each id (`Batch::id`: 5.8 G of dead
/// code's 8 G solves of `nearest` on `all`). A node's id is a cell below `1 << 32` (decision 0724 §9).
/// A document's ids are its one walk of its nodes (`Projected::node_ids`, `granules::ids`), not a search from a hint
/// for each (`global_near`: 0.10 s of `rr_near_child_fdef`'s 0.44 s of solves on `all`).
fn node_ids(batch: &Batch) -> Vector<u32> {
    let nodes = batch.nodes();
    let mut ids: Vector<u32> = Vector::with_capacity(nodes.total());
    for (doc, p) in batch.docs.iter().enumerate() {
        let n = (nodes.at(doc + 1) - nodes.at(doc)) as u32;
        let from = ids.len();
        if n == p.len() {
            ids.extend(p.node_ids().map(|(_, _, id)| {
                debug_assert!(rerail_blocks::located::is_based_cell(id), "a node's id is a based cell");
                id as u32
            }));
        }
        if ids.len() - from != n as usize {
            ids.truncate(from);
            let mut hint = 0u32;
            for l in 0..n {
                let id = p.global_near(l, &mut hint);
                debug_assert!(rerail_blocks::located::is_based_cell(id), "a node's id is a based cell");
                ids.push(id as u32);
            }
        }
        debug_assert!({
            let mut hint = 0u32;
            (0..n).step_by(n as usize / 32 + 1).all(|l| i64::from(ids[from + l as usize]) == p.global_near(l, &mut hint))
        }, "a document's walk of its ids gives each node's id");
    }
    ids
}

/// `nearest(n, a, set, c)` (`front::NEAREST_CHILD`, `rr_near_child_<set>(n, a, c)`): `a` the nearest strict ancestor
/// of `n` in the set, `c` the child of `a` that holds `n` strictly below it. A node that is `a`'s child itself, or has
/// no ancestor in the set, has no row; every other node has one. `nearest(n, a, S), field(a, F, p), within(n, p)` is
/// `nearest(n, a, S, p), field(a, F, p)`: one row read by `n`, where the chain listed every node under `p` (`rf_in`'s
/// `within` by its body, `def_outside`'s by its parameters: 3 s of the joins' CPU of `all`, the sampler's w5).
///
/// By `n`, as the axis's (decision 0143): a looked-up node's row is made by climbing from it to its nearest member
/// (`climbed`), the CPU join program's read, ids from `LOOKED_UP` on; the batch is solved where the planner expects
/// more lookups than a solve costs (the axis's `expect`), or a reader reads it whole. The solve is a derived relation
/// written where it is computed (decision 0353): each tape's one sweep (`nearest_child_all`), or the batch's parents
/// climbed where a document has no tape. Its rows are the ids of `n`, `a` and `c`, and per node row its run of them,
/// zero rows or one (`Solved`, as the axis's).
pub struct NearestChild {
    /// The set's `nearest` axis: its per-document set of codes and tapes, its statistics, its choice of the solve.
    axis: Within,
    solved: OnceLock<Solved>,
    /// Per node row its looked-up row, made on the first lookup: `MADE_NONE` for none, else `a`'s node row + 1 above
    /// 32 bits and `c`'s below; 0 not yet made. And its field atom, written before it.
    made: OnceLock<[Pairs; 2]>,
}

/// A looked-up node that has no row (`NearestChild::made`).
const MADE_NONE: u64 = u64::MAX;

impl NearestChild {
    /// The relation over the set of kind atoms `kinds`. Nothing is made until a join reads it.
    pub fn new(batch: Arc<Batch>, kinds: &[i64], binding: Binding) -> Self {
        NearestChild { axis: Within::axis(batch, Axis::Nearest, kinds, binding), solved: OnceLock::new(), made: OnceLock::new() }
    }

    fn solved(&self) -> &Solved {
        crate::code_rule_dsl::logic::profile::once(&self.solved, "axis: nearest with the child solved", || self.solve())
    }

    /// Per node row its nearest member, the member's child that holds it (node rows, `nearest::NONE` for none), and
    /// the child's field atom (`field_atom`, its field 0 where it hangs by none).
    fn found(&self) -> (Vector<u32>, Vector<u32>, Vector<u32>) {
        use crate::code_rule_dsl::facts::nearest::NONE as NO;
        use rerail_tape_format::tape::{NONE as TAPE_NONE, nearest_child_all};
        let w = &self.axis;
        let total = w.batch.nodes().total();
        let (mut near, mut child, mut field) = (Vector::with_capacity(total), Vector::with_capacity(total), Vector::with_capacity(total));
        let (mut tn, mut tc) = (Vector::new(), Vector::new());
        for (doc, p) in w.batch.docs.iter().enumerate() {
            let base = w.batch.nodes().at(doc) as u32;
            let row = |id: u32| match id {
                TAPE_NONE => NO,
                id => match p.local_of_node(id) {
                    NONE => NO,
                    l => base + l,
                },
            };
            match w.doc_tape(doc) {
                Some(dt) => with_tape!(w.tape_of(dt), |t| {
                    tn.resize(t.len(), 0);
                    tc.resize(t.len(), 0);
                    nearest_child_all(&t, &w.set(doc, &t), |id| p.local_of_node(id as u32) != NONE, &mut tn, &mut tc);
                    for (_, id) in p.nodes() {
                        let c = tc[id as usize];
                        near.push(row(tn[id as usize]));
                        child.push(row(c));
                        field.push(if c == TAPE_NONE { 0 } else { super::field_atom(p.tag(), t.table().entry(t.code(c as usize)).field) });
                    }
                }),
                None => {
                    for l in 0..p.len() {
                        let (mut below, mut q) = (l, p.parent(l as usize));
                        while q != NONE && !w.member(doc, q) {
                            (below, q) = (q, p.parent(q as usize));
                        }
                        near.push(if q == NONE { NO } else { base + q });
                        child.push(if q == NONE || below == l { NO } else { base + below });
                        field.push(if q == NONE || below == l { 0 } else { super::field_atom(p.tag(), p.f().field(p.node(below))) });
                    }
                }
            }
        }
        (near, child, field)
    }

    fn solve(&self) -> Solved {
        let _kind = rerail_prof::work::doing(rerail_prof::work::BUILD);
        use crate::code_rule_dsl::facts::nearest::NONE as NO;
        use crate::code_rule_dsl::facts::rows::Part;
        let batch = &self.axis.batch;
        // On the device where the axis is bound to it (Plan A step 2): its climb's last hop is the child, its field
        // read off the tape (`view_label`); the same rows as the sweep's, its starts in the batch's block.
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if self.axis.on_device()
            && let Some(views) = super::device_chunk::views_in_place(batch)
            && let Some(c) = self.axis.solved_as(views, Arc::clone(batch) as Arc<dyn std::any::Any + Send + Sync>, crate::code_rule_dsl::facts::nearest::AxisRows::NearestChild)
        {
            return Solved { start: Vector::new(), rows: c.rows, by_outer: OnceLock::new(), start_in_block: Some(c.start) };
        }
        let (near, child, field) = self.found();
        let n = near.len();
        let mut start = Vector::with_capacity(n + 1);
        let mut len = 0u32;
        for &c in child.iter() {
            start.push(len);
            len += u32::from(c != NO);
        }
        start.push(len);
        // As the axis's: its three id columns hold node cells, below `1 << 32` (decision 0724 §9): one run, of high
        // bits 0; the field atom not keyed.
        let (rows, keys) = Part::over_key_runs_of(crate::code_rule_dsl::facts::rows::Life::Run, 4, 3, len as usize, usize::from(len > 0));
        if len > 0 {
            keys.put(0, 0, 0);
        }
        // Each node row's id read once, in order (`node_ids`), not searched for each row's three ends. The four
        // columns made apart, then each written where it lies a chunk at a time (`Part::put_column4`): a `put` a value
        // found its chunk and checked its run's high bits, 0.22 s of the solve's 0.44 on `all`'s 65 chunks.
        let ids = node_ids(batch);
        let mut cols: [Vec<u32>; 4] = std::array::from_fn(|_| Vec::with_capacity(len as usize));
        for v in 0..n {
            if child[v] == NO {
                continue;
            }
            cols[0].push(ids[v]);
            cols[1].push(ids[near[v] as usize]);
            cols[2].push(ids[child[v] as usize]);
            cols[3].push(field[v]);
        }
        for (c, vals) in cols.iter().enumerate() {
            // SAFETY: rows `0..len` are reserved and nothing reads them before `written`; the columns are 4 bytes
            // wide, new (unsealed), ids below `1 << 32` under the one run of high bits 0 (`keys.put(0, 0, 0)`), the
            // field atom a plain 4-byte value.
            unsafe { rows.put_column4(c, 0, vals) };
        }
        // SAFETY: rows `0..len` are written.
        unsafe { rows.written(len) };
        Solved {
            start,
            rows,
            by_outer: OnceLock::new(),
            #[cfg(any(target_os = "macos", target_os = "linux", windows))]
            start_in_block: None,
        }
    }

    /// Whether its solve was made on the device (its starts in the batch's block).
    #[cfg(any(target_os = "macos", target_os = "linux", windows))]
    pub fn solved_on_device(&self) -> bool {
        self.solved().start_in_block.is_some()
    }

    /// The solve's first row per node row (`nodes + 1` values): the host's, or where the device wrote them.
    fn starts(&self) -> &[u32] {
        let s = self.solved();
        #[cfg(any(target_os = "macos", target_os = "linux", windows))]
        if let Some(at) = s.start_in_block {
            let n = self.axis.batch.nodes().total() + 1;
            // SAFETY: the device wrote `n` values there, in the batch's block, which lives as long as the batch the
            // axis holds.
            return unsafe { std::slice::from_raw_parts(self.axis.batch.block.ptr::<u32>(at), n) };
        }
        &s.start
    }

    /// Node id `value`'s row, if it has one: the batch's solve's where it reads it, else made by the climb.
    fn row_of(&self, value: i64, memo: &mut u32) -> Option<usize> {
        let (doc, local) = self.axis.batch.node(value, memo)?;
        let r = self.axis.batch.nodes().at(doc) + local as usize;
        if !self.reads_solved() {
            return self.made_row_at(doc, local, r as u32).map(|_| LOOKED_UP + r);
        }
        let s = self.starts();
        (s[r] != s[r + 1]).then_some(s[r] as usize)
    }

    /// Tests: whether the batch's solve has been made.
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn is_solved(&self) -> bool {
        self.solved.get().is_some()
    }

    /// Whether `n` lookups read the batch's solve: chosen by the axis (`expect`, `complete_rows`) or made.
    fn reads_solved(&self) -> bool {
        self.solved.get().is_some() || self.axis.reads_solved()
    }

    /// Node row `row`'s looked-up row, made by `climbed` on its first lookup: `a`'s and `c`'s node rows and the field
    /// atom; None where it has none.
    fn made_row(&self, row: u32) -> Option<(u32, u32, u32)> {
        let [pairs, fields] = self.made_pairs();
        let at = pairs.at(row as usize);
        // bits: `a`'s node row + 1 above `c`'s, two rows in one word (`MADE_NONE`)
        let read = |v: u64| (v != MADE_NONE).then(|| ((v >> 32) as u32 - 1, v as u32, fields.at(row as usize).load(Ordering::Relaxed) as u32));
        match at.load(Ordering::Acquire) {
            0 => {}
            v => return read(v),
        }
        let (doc, local) = self.axis.at(row);
        let made = self.climbed_at(doc, local);
        self.keep_made(row, made);
        made
    }

    /// `made_row` when the caller already located `(doc, local)`: avoids a redundant `doc_of_row` search.
    fn made_row_at(&self, doc: usize, local: u32, row: u32) -> Option<(u32, u32, u32)> {
        let [pairs, fields] = self.made_pairs();
        let at = pairs.at(row as usize);
        // bits: `a`'s node row + 1 above `c`'s, two rows in one word (`MADE_NONE`)
        let read = |v: u64| (v != MADE_NONE).then(|| ((v >> 32) as u32 - 1, v as u32, fields.at(row as usize).load(Ordering::Relaxed) as u32));
        match at.load(Ordering::Acquire) {
            0 => {}
            v => return read(v),
        }
        let made = self.climbed_at(doc, local);
        self.keep_made(row, made);
        made
    }

    /// The per-node store of looked-up rows (`made`), made at the first lookup.
    fn made_pairs(&self) -> &[Pairs; 2] {
        self.made.get_or_init(|| {
            let n = self.axis.batch.nodes().total().max(1);
            [Pairs::new(n), Pairs::new(n)]
        })
    }

    /// Node row `row`'s looked-up row kept (`made`): by its climb, or found under its member (`below_member`), the same.
    fn keep_made(&self, row: u32, made: Option<(u32, u32, u32)>) {
        let [pairs, fields] = self.made_pairs();
        let v = match made {
            Some((a, c, f)) => {
                fields.at(row as usize).store(u64::from(f), Ordering::Relaxed);
                (u64::from(a) + 1) << 32 | u64::from(c) // bits: `a`'s node row + 1 and `c`'s
            }
            None => MADE_NONE,
        };
        // After its field: a reader that finds the pair reads it. Two makers of one row write the same values.
        pairs.at(row as usize).store(v, Ordering::Release);
    }

    /// By `a`: the node rows whose nearest member is node row `a`, below a child of it hung by `field` (any field
    /// for None), as the solve finds them (`found`): on its tape, a child the projection keeps and that is no member
    /// kept, then every kept node strictly below it, a kept member's subtree passed over below the member. Each one's
    /// row kept (`keep_made`) and given. The CPU join program's descent from `a`, not the batch's solve.
    fn below_member_at(&self, doc: usize, la: u32, a: u32, field: Option<i64>, each: &mut dyn FnMut(u32)) {
        let w = &self.axis;
        let p = &w.batch.docs[doc];
        let base = w.batch.nodes().at(doc) as u32;
        let tag = p.tag();
        if let Some(dt) = w.doc_tape(doc) {
            return with_tape!(w.tape_of(dt), |t| {
                let set = w.set(doc, &t);
                let ia = p.node(la) as usize;
                if !set.contains(t.code(ia)) {
                    return;
                }
                let kept_member = |x: usize| set.contains(t.code(x)) && p.local_of_node(x as u32) != NONE;
                let (mut c, end) = (ia + 1, t.subtree_end(ia));
                while c < end {
                    let next = t.subtree_end(c);
                    let fc = super::field_atom(tag, t.table().entry(t.code(c)).field);
                    let lc = p.local_of_node(c as u32);
                    if field.is_none_or(|f| f == i64::from(fc)) && lc != NONE && !kept_member(c) {
                        let mut x = c + 1;
                        while x < next {
                            let lx = p.local_of_node(x as u32);
                            if lx != NONE {
                                self.keep_made(base + lx, Some((a, base + lc, fc)));
                                each(base + lx);
                                if set.contains(t.code(x)) {
                                    x = t.subtree_end(x);
                                    continue;
                                }
                            }
                            x += 1;
                        }
                    }
                    c = next;
                }
            });
        }
        if !w.member(doc, la) {
            return;
        }
        let end = la + p.size(la as usize);
        let mut c = la + 1;
        while c <= end {
            let next = c + p.size(c as usize) + 1;
            let fc = super::field_atom(tag, p.f().field(p.node(c)));
            if field.is_none_or(|f| f == i64::from(fc)) && !w.member(doc, c) {
                let mut x = c + 1;
                while x < next {
                    self.keep_made(base + x, Some((a, base + c, fc)));
                    each(base + x);
                    x += if w.member(doc, x) { p.size(x as usize) + 1 } else { 1 };
                }
            }
            c = next;
        }
    }

    /// `lookup` by `a` (column 1) of `values`, each one's rows found under it (`below_member`) and filtered by `eqs`
    /// (its field, column 3, chooses the children walked).
    fn by_member(&self, values: &[i64], eqs: &[(usize, i64)]) -> Vector<usize> {
        let field = eqs.iter().find(|&&(c, _)| c == 3).map(|&(_, v)| v);
        let rest: Vec<(usize, i64)> = eqs.iter().copied().filter(|&(c, _)| c != 3).collect();
        let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
        let mut out = Vector::new();
        for &v in values {
            let Some((doc, local)) = self.axis.batch.node(v, &mut memo) else { continue };
            let a = (self.axis.batch.nodes().at(doc) + local as usize) as u32;
            self.below_member_at(doc, local, a, field, &mut |n| {
                let row = LOOKED_UP + n as usize;
                if rest.iter().all(|&(c, x)| self.made_value(row, c, &mut memo) == x) {
                    out.push(row);
                }
            });
        }
        out
    }

    /// Node row `row`'s nearest member `a`, the child of `a` that holds it and that child's field atom (node rows),
    /// climbed from it as the solve finds them (`found`): on its tape `a` is the nearest strict ancestor of the set
    /// the projection keeps, `c` the tape's child of `a` on the way, kept too. None where `row` is `a`'s child or
    /// has no member above it.
    fn climbed_at(&self, doc: usize, local: u32) -> Option<(u32, u32, u32)> {
        let w = &self.axis;
        let p = &w.batch.docs[doc];
        let base = w.batch.nodes().at(doc) as u32;
        if let Some(dt) = w.doc_tape(doc) {
            return with_tape!(w.tape_of(dt), |t| {
                let set = w.set(doc, &t);
                let id = p.node(local) as usize;
                let (mut below, mut up) = (id, t.parent(id));
                while let Some(a) = up {
                    let la = p.local_of_node(a as u32);
                    if la != NONE && set.contains(t.code(a)) {
                        let lc = p.local_of_node(below as u32);
                        return (below != id && lc != NONE).then(|| (base + la, base + lc, super::field_atom(p.tag(), t.table().entry(t.code(below)).field)));
                    }
                    (below, up) = (a, t.parent(a));
                }
                None
            });
        }
        let (mut below, mut q) = (local, p.parent(local as usize));
        while q != NONE && !w.member(doc, q) {
            (below, q) = (q, p.parent(q as usize));
        }
        (q != NONE && below != local).then(|| (base + q, base + below, super::field_atom(p.tag(), p.f().field(p.node(below)))))
    }

    /// Looked-up row `row`'s (from `LOOKED_UP`) column `column`.
    fn made_value(&self, row: usize, column: usize, memo: &mut u32) -> i64 {
        let n = (row - LOOKED_UP) as u32;
        let (a, c, f) = self.made_row(n).expect("a looked-up row is made");
        match column {
            0 => self.axis.batch.id(n as usize, memo),
            1 => self.axis.batch.id(a as usize, memo),
            2 => self.axis.batch.id(c as usize, memo),
            _ => i64::from(f),
        }
    }
}

impl Source for NearestChild {
    fn columns(&self) -> Vec<String> {
        vec!["n".into(), "a".into(), "c".into(), "f".into()]
    }
    /// A row a node at most, in node row order: a document's rows a run by `n`, its nodes' ids rising with their rows.
    fn laid(&self) -> rerail_blocks::order::Laid {
        let (s, nodes) = (self.starts(), self.axis.batch.nodes());
        let mut laid = rerail_blocks::order::Laid::no_rows();
        for i in 0..self.axis.batch.docs.len() {
            laid.push(s[nodes.at(i + 1)] - s[nodes.at(i)], rerail_blocks::order::Order::on(0, &[]));
        }
        laid
    }
    fn len(&self) -> usize {
        let s = self.starts();
        s[s.len() - 1] as usize
    }
    /// As the axis's `nearest`: about a row a node.
    fn estimated_len(&self) -> usize {
        self.axis.estimated_len()
    }
    /// By `n`: its one row. By `a` or `c`: as the axis's `a`, the nodes below a member.
    fn estimated_matches(&self, column: usize, batch: bool) -> usize {
        if column == 0 { 1 } else { self.axis.estimated_matches(1, batch) }
    }
    /// By `n` (its climb) and by `a` (the descent from it, `below_member`).
    fn indexed(&self, column: usize) -> bool {
        column < 2
    }
    /// By `n`: the axis's climb to its nearest member; by `a`, its descent.
    fn lookup_cost(&self, column: usize) -> f64 {
        if column < 2 { 3.0 } else { 1.0 }
    }
    /// A probe by `n` makes its node's row (`climbed`); a read of every row solves the batch.
    fn made_on_lookup(&self) -> bool {
        true
    }
    fn expect_lookups(&self, column: usize, keys: f64) {
        if column == 0 {
            self.axis.expect(keys);
        }
    }
    fn can_complete_rows(&self) -> bool {
        true
    }
    fn complete_rows(&self) -> bool {
        self.axis.complete_rows()
    }
    fn statistics(&self) -> Option<Vec<(String, i64, i64, i64, i64)>> {
        let v = self.axis.statistics()?;
        let (rows, (ndv, sq)) = (v[0].1, (v[1].2, v[1].3));
        // A field's rows: the few fields a member's children hang by.
        let fields = 8i64.min(rows.max(1));
        let fsq = rows.saturating_mul(rows) / fields;
        Some(vec![("n".into(), rows, rows, rows, rows), ("a".into(), rows, ndv, sq, sq), ("c".into(), rows, rows.min(ndv.saturating_mul(4)), sq, sq), ("f".into(), rows, fields, fsq, fsq)])
    }
    fn col_bounds(&self, column: usize) -> Option<[i64; 2]> {
        if column == 3 { None } else { self.axis.col_bounds(column.min(1)) }
    }
    fn lookup(&self, column: usize, values: &[i64]) -> Option<Vector<usize>> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        match column {
            0 => {
                let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
                Some(values.iter().filter_map(|&v| self.row_of(v, &mut memo)).collect())
            }
            1 => Some(self.by_member(values, &[])),
            _ => None,
        }
    }
    /// A node's one row, its solve's or its climb's (`row_of`), whenever it is read.
    fn reads_own_whenever(&self) -> bool {
        true
    }
    /// By `a` with its field given (`nearest(n, a, S, c), field(a, F, c)` read as `WHERE f = F`): only the children
    /// hung by it walked.
    fn lookup_eq(&self, column: usize, value: i64, eqs: &[(usize, i64)]) -> Option<Vector<usize>> {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        (column == 1).then(|| self.by_member(&[value], eqs))
    }
    /// A batch of keys with columns given: by `n` (`rf_in`'s `rr_near_child_fdef(n, g, _, #f)`, a class's probe of a
    /// chunk's sites) each node's one row (`row_of`, one memo for the batch, its documents in order) where it holds
    /// `eqs`; by `a`, each member's (`by_member`).
    fn lookup_eq_each(&self, column: usize, values: &[i64], eqs: &[(usize, i64)], each: &mut dyn FnMut(usize, usize)) -> bool {
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        match column {
            0 => {
                let mut memo = crate::code_rule_dsl::facts::vtab::NO_MEMO;
                for (i, &v) in values.iter().enumerate() {
                    if let Some(r) = self.row_of(v, &mut memo)
                        && eqs.iter().all(|&(c, x)| self.value_memo(r, c, &mut memo) == x)
                    {
                        each(i, r);
                    }
                }
                true
            }
            1 => {
                for (i, &v) in values.iter().enumerate() {
                    for &r in self.by_member(&[v], eqs).iter() {
                        each(i, r);
                    }
                }
                true
            }
            _ => false,
        }
    }
    /// A batch of nodes by `n`, each one's row (at most one, solved for the batch) read: `rf_in`'s
    /// `rr_near_child_fdef(n, g, _, body)` of each site read inside `rf_site`'s scan program, not a step of its own.
    fn read_own_batch(&self, column: usize, values: &[i64], reads: &[usize], out: &mut [i64], found: &mut [u8], cursor: &mut crate::code_rule_dsl::facts::vtab::ProbeCursor) -> bool {
        if column != 0 {
            return false;
        }
        let _kind = rerail_prof::work::doing(rerail_prof::work::VIEW);
        let k = reads.len();
        let memo = &mut cursor.hint[0];
        for (i, &v) in values.iter().enumerate() {
            match self.row_of(v, memo) {
                Some(row) => {
                    found[i] = 1;
                    self.row_at_memo(row, reads, &mut out[i * k..(i + 1) * k], memo);
                }
                None => found[i] = 0,
            }
        }
        true
    }
    fn value(&self, row: usize, column: usize) -> i64 {
        self.value_memo(row, column, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO })
    }
    fn value_memo(&self, row: usize, column: usize, memo: &mut u32) -> i64 {
        if row >= LOOKED_UP {
            return self.made_value(row, column, memo);
        }
        self.solved().rows.get(row as u32, column)
    }
    fn row_at(&self, row: usize, columns: &[usize], out: &mut [i64]) {
        self.row_at_memo(row, columns, out, &mut { crate::code_rule_dsl::facts::vtab::NO_MEMO });
    }
    fn row_at_memo(&self, row: usize, columns: &[usize], out: &mut [i64], memo: &mut u32) {
        if row >= LOOKED_UP {
            for (o, &c) in out.iter_mut().zip(columns) {
                *o = self.made_value(row, c, memo);
            }
            return;
        }
        let rows = &self.solved().rows;
        for (o, &c) in out.iter_mut().zip(columns) {
            *o = rows.get(row as u32, c);
        }
    }
}
