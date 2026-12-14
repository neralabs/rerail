//! A trace's state, read where its layers lie (P§12's `Version`, "its View generalized from a base and one delta to n
//! layers"; moved from `rerail_blocks::layer`'s `View::chain`): its newest layer's block id, its layers reached through
//! the launch's descriptor table (`Reach`), each by a reference (a block id and an offset) to the one below.
//!
//! A row is live when it is an own row of a layer at or below the state's and no layer above that one, up to the
//! state's, kills it. Every read here is in place, and keeps its own state in fixed arrays bounded by `MAX_LAYERS`: a
//! commit's kill search reads at most `MAX_BELOW` layers below it (consolidate's kills phase's bound), so a trace has
//! at most one more, whatever its roll-up (the geometric one keeps far fewer: each layer at most half the one below it,
//! O(log n) of them); a chain past the bound is refused when its state is made (the bounds axis's "refuse"). Nothing
//! here allocates, so nothing reads a trace's rows into a structure of its own.
//!
//! A chain's newest members may be deltas (AD-004, `Delta`): runs blocks as their writers left them, above every
//! layer, each naming the member below it. A delta's ids continue the member below; its pair `k` is a row when it is
//! its value's first and its value's net is positive, and it kills a row below whose value's net in it is negative.
//! Nothing in a delta lies in order: a probe scans it, its kills come in its pairs' order (after the layers', which are
//! ascending), and a scan gives its rows after the layers' merge.

use crate::block::{BODY_AT, Id, Ref, refs};
use crate::col::Dec;
use crate::hash::key_hash;
use crate::ids::{ColumnIndex, RowId, WordIndex};
use crate::layer::{Layer, partition_point};
use crate::relation::Relation;
use crate::runs::{MAX_COLS, Runs};
use crate::table::Reach;
use core::cmp::Ordering;
use core::fmt;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The layers below it a commit's kill search reads at most: consolidate's kills phase's bound on an item's steps
/// (`Bound::Steps`), past which the commit fails.
pub const MAX_BELOW: usize = 64;

/// A trace's layers at most (`MAX_BELOW` and the newest): a state of more is refused (`ChainError::TooDeep`).
pub const MAX_LAYERS: usize = MAX_BELOW + 1;

/// What a state records of its change since its version (decision 0678 step 4): the version's end, and the
/// version's ids whose liveness may differ now, ascending, each once (a superset is allowed: each is checked). Ids
/// from `end` on are rows new since.
#[derive(Clone, Copy, Debug)]
pub struct Since<'s> {
    pub end: RowId,
    pub flips: &'s [u32],
}

/// A column's statistics (P§12 `stats`; P§11.2: "per column min, max and counts"): its live rows' bounds (a trace's
/// are an estimate: the bounds of every row added, gone ones included), and its sketch's reading (rows, distinct
/// values, the sum of each value's rows squared).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColStats {
    pub min: i64,
    pub max: i64,
    pub rows: u64,
    pub ndv: u64,
    pub sq: u64,
}

/// A delta on a chain (AD-004): a runs block as its writers left it, read in place by its value index, its ids from
/// `start` (the end of the member below it).
#[derive(Clone, Copy)]
pub struct Delta<'a> {
    pub runs: Runs<'a>,
    pub start: u32,
}

impl<'a> Delta<'a> {
    /// The member below it: its reference table's first entry.
    pub fn below(&self) -> Option<Id> {
        refs(self.runs.bytes()).and_then(|r| r.first()).map(|r| r.id)
    }

    pub fn n(&self) -> usize {
        self.runs.len()
    }

    pub fn end(&self) -> u32 {
        self.start + self.n() as u32
    }

    /// Own id `id`'s value in column `c`.
    pub fn get(&self, id: u32, c: usize) -> i64 {
        self.runs.get((id - self.start) as usize, c)
    }

    /// Whether own id `id` is a row: its value's first pair, the value's net positive.
    pub fn alive(&self, id: u32) -> bool {
        let k = (id - self.start) as usize;
        self.runs.first(k) && self.runs.net(k) > 0
    }

    /// The net in it of the row `get` gives (0: no pair holds it).
    pub fn net_of(&self, get: impl Fn(usize) -> i64) -> i32 {
        let a = self.runs.head.shape.arity();
        self.runs.net_of(crate::hash::row_digest((0..a).map(&get)), get)
    }
}

/// A chain's member: a layer, or a delta (AD-004).
#[derive(Clone, Copy)]
#[allow(clippy::large_enum_variant)] // `Copy` value passed by value on hot probe paths; cannot box.
pub enum Member<'a> {
    Layer(Layer<'a>),
    Delta(Delta<'a>),
}

impl<'a> Member<'a> {
    pub fn start(&self) -> u32 {
        match self {
            Member::Layer(l) => l.start(),
            Member::Delta(d) => d.start,
        }
    }

    pub fn end(&self) -> u32 {
        match self {
            Member::Layer(l) => l.end(),
            Member::Delta(d) => d.end(),
        }
    }

    pub fn n(&self) -> usize {
        (self.end() - self.start()) as usize
    }

    /// The member below it.
    pub fn below(&self) -> Option<Id> {
        match self {
            Member::Layer(l) => l.below().map(|(b, _)| b),
            Member::Delta(d) => d.below(),
        }
    }

    /// Its block's bytes.
    pub fn bytes(&self) -> &'a [u8] {
        match self {
            Member::Layer(l) => l.bytes,
            Member::Delta(d) => d.runs.bytes(),
        }
    }

    pub fn shape(&self) -> crate::runs::ShapeW {
        match self {
            Member::Layer(l) => l.head.shape,
            Member::Delta(d) => d.runs.head.shape,
        }
    }

    pub fn layer(&self) -> Option<&Layer<'a>> {
        match self {
            Member::Layer(l) => Some(l),
            Member::Delta(_) => None,
        }
    }

    /// Own row `id`'s value in column `c`.
    pub fn get(&self, id: u32, c: usize) -> i64 {
        match self {
            Member::Layer(l) => l.get(id, c),
            Member::Delta(d) => d.get(id, c),
        }
    }

    /// Whether own id `id` is a row of it: every layer's own id is.
    pub fn alive(&self, id: u32) -> bool {
        match self {
            Member::Layer(_) => true,
            Member::Delta(d) => d.alive(id),
        }
    }

    pub fn part_of(&self, id: u32) -> i64 {
        self.shape().partition().map_or(0, |c| self.get(id, c))
    }

    pub fn cmp_key(&self, id: u32, cols: &[u16], key: &[i64]) -> Ordering {
        cols.iter().zip(key).map(|(&c, &k)| self.get(id, c as usize).cmp(&k)).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
    }

    /// Whether it is the same member as `o`.
    fn is(&self, o: &Member<'_>) -> bool {
        core::ptr::eq(self.bytes().as_ptr(), o.bytes().as_ptr())
    }
}

/// Why a chain of layers is not a state: each check `State::chain` makes once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChainError {
    /// The launch's table does not reach the block.
    Unreachable(Id),
    /// The block is not a committed layer.
    NotALayer(Id, &'static str),
    /// A layer lies above a delta (AD-004: deltas are a chain's newest members).
    LayerOnDelta(Id),
    /// Its relation is not where the layer above refers.
    Misplaced(Id),
    Arity { id: Id, has: usize, want: usize },
    /// It continues a layer it does not refer to (O§2: a reference is in the block's reference table).
    Unreferenced { id: Id, below: Id },
    /// More layers than `MAX_LAYERS`.
    TooDeep,
}

impl fmt::Display for ChainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            ChainError::Unreachable(id) => write!(f, "layer #{id} is not reachable from the launch"),
            ChainError::NotALayer(id, e) => write!(f, "block #{id}: {e}"),
            ChainError::LayerOnDelta(id) => write!(f, "layer #{id} lies above a delta"),
            ChainError::Misplaced(id) => write!(f, "layer #{id}'s relation is not where the layer above refers"),
            ChainError::Arity { id, has, want } => write!(f, "layer #{id} has {has} columns, not {want}"),
            ChainError::Unreferenced { id, below } => write!(f, "layer #{id} continues #{below} and does not refer to it"),
            ChainError::TooDeep => write!(f, "a trace of more than {MAX_LAYERS} layers"),
        }
    }
}

/// A trace's state: its layers, from `head` down, read through `reach`; restricted to a partition (`restrict`), its
/// reads counted (`counted`).
#[derive(Clone, Copy)]
pub struct State<'a> {
    reach: &'a dyn Reach,
    head: Option<Id>,
    arity: u32,
    part: Option<i64>,
    reads: Option<&'a AtomicU64>,
    walked: Option<&'a AtomicU64>,
    unfolded: Option<&'a AtomicU64>,
}

/// Block ids of a chain's layers, newest first: as many as it has, at most `MAX_LAYERS`.
#[derive(Clone, Copy)]
pub struct Ids {
    ids: [Id; MAX_LAYERS],
    n: usize,
}

impl Ids {
    pub fn as_slice(&self) -> &[Id] {
        &self.ids[..self.n]
    }
}

/// Whether member `m` answers a key on `cols` by an index: a delta's key index on the first column, a layer's
/// (`Layer::serves`).
fn member_serves(m: &Member<'_>, cols: &[u16]) -> bool {
    match m {
        Member::Delta(d) => cols.first().is_some_and(|&c| d.runs.keyed(c as usize)),
        Member::Layer(l) => l.serves(cols),
    }
}

impl<'a> State<'a> {
    /// The state at layer `head` (`None`: the empty state, of `arity` columns), its layers reached through `reach`.
    /// Each layer is checked once: reached, committed, of `arity` columns, where the layer above refers to it, and
    /// referred to by it (O§2: a reference is a block id and an offset, the layer's header); at most `MAX_LAYERS`.
    pub fn chain(reach: &'a dyn Reach, head: Option<Id>, arity: usize) -> Result<State<'a>, ChainError> {
        let s = State { reach, head, arity: arity as u32, part: None, reads: reach.reads(), walked: reach.walked(), unfolded: reach.unfolded() };
        let (mut at, mut depth, mut layers) = (head.map(|h| (h, None)), 0usize, false);
        while let Some((id, off)) = at {
            depth += 1;
            if depth > MAX_LAYERS {
                return Err(ChainError::TooDeep);
            }
            let b = s.reach.block(id).ok_or(ChainError::Unreachable(id))?;
            if let Some(runs) = Runs::of(b) {
                if layers {
                    return Err(ChainError::LayerOnDelta(id));
                }
                let d = Delta { runs, start: 0 };
                if runs.head.shape.arity() != arity {
                    return Err(ChainError::Arity { id, has: runs.head.shape.arity(), want: arity });
                }
                at = d.below().map(|b| (b, None));
                continue;
            }
            layers = true;
            let l = s.try_layer(id)?;
            if off.is_some_and(|o: usize| o != l.head.rows as usize) {
                return Err(ChainError::Misplaced(id));
            }
            if l.head.shape.arity() != arity || l.rows.arity as usize != arity {
                return Err(ChainError::Arity { id, has: l.head.shape.arity(), want: arity });
            }
            if let Some((b, _)) = l.below()
                && !refs(l.bytes).is_some_and(|r| r.contains(&Ref { id: b, at: BODY_AT as u32 }))
            {
                return Err(ChainError::Unreferenced { id, below: b });
            }
            at = l.below().map(|(b, o)| (b, Some(o)));
        }
        Ok(s)
    }

    fn try_layer(&self, id: Id) -> Result<Layer<'a>, ChainError> {
        let b = self.reach.block(id).ok_or(ChainError::Unreachable(id))?;
        Layer::new(b).map_err(|e| ChainError::NotALayer(id, e))
    }

    /// How its layers are reached.
    pub fn reach(&self) -> &'a dyn Reach {
        self.reach
    }

    /// Its top layer's block: `None` for the empty state.
    pub fn head(&self) -> Option<Id> {
        self.head
    }

    /// The partition it is restricted to.
    pub fn part(&self) -> Option<i64> {
        self.part
    }

    pub fn arity(&self) -> usize {
        self.arity as usize
    }

    /// The same state, its reads counted into `reads` (a search's steps, each a read of a row or a kill).
    pub fn counted(self, reads: &'a AtomicU64) -> State<'a> {
        State { reads: Some(reads), ..self }
    }

    /// Partition `p`'s rows alone, by each layer's partition index.
    pub fn restrict(self, p: i64) -> State<'a> {
        assert!(self.part.is_none_or(|q| q == p), "a restriction of another partition's");
        State { part: Some(p), ..self }
    }

    /// The empty state of the same trace.
    pub fn empty(self) -> State<'a> {
        State { head: None, ..self }
    }

    /// Whether two states of one trace are the same state.
    pub fn same(&self, other: &State<'_>) -> bool {
        self.head == other.head && self.part == other.part && self.arity == other.arity
    }

    /// `n` rows a probe walked (its candidates, each examined: P1's touched rows), where the reach counts them.
    #[inline]
    pub fn walk(&self, n: usize) {
        if let Some(r) = self.walked {
            r.fetch_add(n as u64, Relaxed);
        }
    }

    /// `n` versions a probe read that no fold has removed yet (a row of the key killed above), where the reach counts
    /// them (`Reach::unfolded`): the trace's log-structured work, not the edit's.
    #[inline]
    pub fn unfold(&self, n: usize) {
        if let Some(r) = self.unfolded {
            r.fetch_add(n as u64, Relaxed);
        }
    }

    #[inline]
    pub fn touch(&self, n: usize) {
        if let Some(r) = self.reads {
            r.fetch_add(n as u64, Relaxed);
        }
    }

    /// Layer `id`, checked when the state was made.
    pub fn layer(&self, id: Id) -> Layer<'a> {
        self.try_layer(id).expect("a chain's layers were checked when it was made")
    }

    /// Member `id` as its block says, a delta's start not yet known (0).
    fn raw(&self, id: Id) -> Member<'a> {
        let b = self.reach.block(id).expect("a chain's members were checked when it was made");
        match Runs::of(b) {
            Some(runs) => Member::Delta(Delta { runs, start: 0 }),
            None => Member::Layer(self.layer(id)),
        }
    }

    /// Its members, newest first, with their block ids: each delta's start the end of the member below it.
    pub fn members(&self) -> impl Iterator<Item = (Id, Member<'a>)> + use<'a> {
        let s = *self;
        let mut id = s.head;
        let mut end = s.end();
        core::iter::from_fn(move || {
            let i = id?;
            let mut m = s.raw(i);
            if let Member::Delta(d) = &mut m {
                d.start = end - d.n() as u32;
            }
            end = m.start();
            id = m.below();
            Some((i, m))
        })
    }

    /// Member `id`, with its start.
    pub fn member(&self, id: Id) -> Member<'a> {
        self.members().find(|&(i, _)| i == id).map(|(_, m)| m).expect("a member of the chain")
    }

    /// Its layers, newest first, with their block ids: its deltas left out.
    pub fn layers(&self) -> impl Iterator<Item = (Id, Layer<'a>)> + use<'a> {
        self.members().filter_map(|(i, m)| m.layer().map(|l| (i, *l)))
    }

    /// Its members' block ids, newest first.
    pub fn ids(&self) -> Ids {
        let mut out = Ids { ids: [0; MAX_LAYERS], n: 0 };
        for (id, _) in self.members() {
            out.ids[out.n] = id;
            out.n += 1;
        }
        out
    }

    /// The first id past the state's (0 for the empty state): its newest layer's end, and each delta's pairs above
    /// it.
    pub fn end(&self) -> u32 {
        let (mut id, mut pairs) = (self.head, 0u32);
        while let Some(i) = id {
            match self.raw(i) {
                Member::Layer(l) => return l.end() + pairs,
                Member::Delta(d) => {
                    pairs += d.n() as u32;
                    id = d.below();
                }
            }
        }
        pairs
    }

    /// Its digest as a set (the sum of its rows' digests): its newest layer's, and each delta's pairs' moves.
    pub fn digest(&self) -> u64 {
        let (mut id, mut sum) = (self.head, 0u64);
        while let Some(i) = id {
            match self.raw(i) {
                Member::Layer(l) => return l.head.state_digest.wrapping_add(sum),
                Member::Delta(d) => {
                    sum = sum.wrapping_add(d.runs.digest());
                    id = d.below();
                }
            }
        }
        sum
    }

    /// Whether member `m`'s own id `id` is in its span, and of its partition when restricted.
    fn holds(&self, m: &Member<'a>, id: u32) -> bool {
        self.span(m).contains(&id) && (matches!(m, Member::Layer(_)) || self.part.is_none_or(|p| m.part_of(id) == p))
    }

    /// The layers above the state `before` ends (all of them for `None`), newest first: `None` when `before` is not
    /// one of this state's.
    pub fn above(&self, before: Option<&State<'_>>) -> Option<Ids> {
        let stop = before.and_then(|b| b.head);
        let mut out = Ids { ids: [0; MAX_LAYERS], n: 0 };
        for (id, _) in self.members() {
            if Some(id) == stop {
                return Some(out);
            }
            out.ids[out.n] = id;
            out.n += 1;
        }
        stop.is_none().then_some(out)
    }

    /// The member holding id `id`.
    fn locate(&self, id: u32) -> Option<Member<'a>> {
        self.members().map(|(_, l)| l).find(|l| l.start() <= id && id < l.end())
    }

    /// Partition `p`'s own rows of member `l`: all of them without a restriction; a delta's every pair (they lie in no
    /// order: `holds` takes those of the partition).
    pub fn span(&self, l: &Member<'a>) -> core::ops::Range<u32> {
        match (self.part, l) {
            (Some(p), Member::Layer(l)) => l.part_rows(p),
            _ => l.start()..l.end(),
        }
    }

    /// Whether row `id`, of member `l`, is not a row of it, or is killed by a member above `l`, up to this state's: a
    /// layer by a search of its kills (its partition's, when restricted: a row of one is killed only by a kill of
    /// it), each step a counted read; a delta by its value's net.
    pub fn killed_above(&self, l: &Member<'a>, id: u32) -> bool {
        if !l.alive(id) {
            return true;
        }
        let p = self.part.unwrap_or_else(|| l.part_of(id));
        self.members().map(|(_, k)| k).take_while(|k| !k.is(l)).any(|k| match k {
            Member::Layer(k) => {
                let ks = k.part_kills(p);
                let at = partition_point(ks.len(), |i| {
                    self.touch(1);
                    ks[i] < id
                });
                ks.get(at) == Some(&id)
            }
            Member::Delta(d) => {
                self.touch(1);
                d.net_of(|c| l.get(id, c)) < 0
            }
        })
    }

    pub fn get(&self, id: u32, c: usize) -> i64 {
        self.touch(1);
        self.locate(id).unwrap_or_else(|| panic!("row {id} is not in the state")).get(id, c)
    }

    pub fn live(&self, id: u32) -> bool {
        self.locate(id).is_some_and(|l| self.holds(&l, id) && !self.killed_above(&l, id))
    }

    /// The live bits of word `w`: each layer's own rows in the word (its partition's, when restricted), less every
    /// kill of one of them by a layer above it. A layer kills only rows below its own, so a kill names a live row of
    /// the state it was made over, and a row killed is never live again (a row added again is a new row): the kills
    /// are taken after every layer's rows are in.
    pub fn live_word(&self, w: WordIndex) -> u64 {
        self.touch(1);
        let (first, end) = (w.first().get(), self.end());
        let last = first.saturating_add(64).min(end);
        if first >= last {
            return 0;
        }
        let (mut live, mut killed) = (0u64, 0u64);
        // The word's rows, a run a layer (at most a few: a word is 64 ids), each with its partitions: a layer's own rows
        // lie in the canonical order, its partition first, so its rows in the word are a range of partitions (the
        // restriction's alone, when restricted).
        let mut runs: [(u32, u32, i64, i64); 4] = [(0, 0, 0, 0); 4];
        let mut nruns = 0;
        for (_, m) in self.members() {
            if m.end() <= first {
                break;
            }
            let s = self.span(&m);
            let (lo, hi) = (s.start.max(first), s.end.min(last));
            // A delta's rows in the word: each pair a row of it, of the restriction's partition (a layer lies above no
            // delta, so no layer kills them).
            let l = match m {
                Member::Layer(l) => l,
                Member::Delta(_) => {
                    for id in lo..hi {
                        self.touch(1);
                        if self.holds(&m, id) && m.alive(id) {
                            live |= 1u64 << (id - first);
                        }
                    }
                    continue;
                }
            };
            if lo < hi {
                live |= if hi - lo == 64 { u64::MAX } else { ((1u64 << (hi - lo)) - 1) << (lo - first) };
                let (a, b) = self.part.map_or_else(|| (l.part_of(lo), l.part_of(hi - 1)), |p| (p, p));
                if nruns < runs.len() {
                    runs[nruns] = (lo, hi, a, b);
                } else {
                    // More layers in one word than room: the last run covers them all.
                    let r = &mut runs[runs.len() - 1];
                    *r = (lo.min(r.0), hi.max(r.1), a.min(r.2), b.max(r.3));
                }
                nruns = (nruns + 1).min(runs.len());
            }
        }
        // Each run's kills by the layers above its own (a layer kills only rows below it), by its partitions; each live
        // row's by the deltas above it, by its value's net.
        for (_, k) in self.members() {
            if k.start() <= first {
                break;
            }
            match k {
                Member::Layer(k) => {
                    for &(lo, hi, a, b) in runs[..nruns].iter().filter(|r| r.0 < k.start()) {
                        k.kills_within(a..=b, lo..hi, |x| killed |= 1u64 << (x - first));
                    }
                }
                Member::Delta(d) => {
                    let mut bits = live & !killed;
                    while bits != 0 {
                        let id = first + bits.trailing_zeros();
                        bits &= bits - 1;
                        if id < d.start {
                            self.touch(1);
                            let own = self.locate(id).expect("a live row's member");
                            if d.net_of(|c| own.get(id, c)) < 0 {
                                killed |= 1u64 << (id - first);
                            }
                        }
                    }
                }
            }
        }
        live & !killed
    }

    /// Its top layer's kills as one ascending run: restricted, its partition's; else when it changed one partition
    /// at most. Otherwise none (`flips_since` gives them).
    pub fn since(&self) -> Option<Since<'a>> {
        let Member::Layer(l) = self.raw(self.head?) else { return None };
        let flips = match self.part {
            Some(p) => l.part_kills(p),
            None if l.parts.rows.len() <= 1 => l.kills(),
            None => return None,
        };
        Some(Since { end: RowId::new(l.start()), flips })
    }

    /// The ids the layers above `before` killed, ascending, each once (`ChainFlips`); `None` when `before` is not one
    /// of this state's.
    pub fn flips_since(&self, before: Option<&State<'_>>) -> Option<ChainFlips<'a>> {
        let above = self.above(before)?;
        let all = self.ids();
        let mut f = ChainFlips { spans: [(0, 0); MAX_LAYERS], n: all.n, up: [None; MAX_LAYERS], nup: 0, last: None, deltas: [None; MAX_LAYERS], nd: 0 };
        for (k, (_, m)) in self.members().enumerate() {
            f.spans[k] = (m.start(), m.end());
            let l = match m {
                Member::Layer(l) => l,
                Member::Delta(d) => {
                    if k < above.n {
                        let below = State { head: d.below(), ..*self };
                        f.deltas[f.nd] = Some(DeltaKills { d, below, k: 0 });
                        f.nd += 1;
                    }
                    continue;
                }
            };
            if k < above.n {
                let (kills, runs, restricted) = match self.part {
                    Some(p) => (l.part_kills(p), 1, true),
                    None => (l.kills(), l.parts.rows.len(), false),
                };
                f.up[f.nup] = Some(Upper { parts: l.parts, kills, runs, restricted, stop: k, lower: all.n, e: 0, cur: (0, 0) });
                f.nup += 1;
            }
        }
        Some(f)
    }

    /// The ids past `before`'s end live in some layer above it: a range a layer, ascending; `None` when `before` is not
    /// one of this state's.
    pub fn new_ranges(&self, before: Option<&State<'_>>) -> Option<Ranges> {
        let above = self.above(before)?;
        let mut r = Ranges { r: [(RowId::ZERO, RowId::ZERO); MAX_LAYERS], n: 0, at: 0 };
        for &id in above.as_slice().iter().rev() {
            let s = self.span(&self.member(id));
            if !s.is_empty() {
                r.r[r.n] = (RowId::new(s.start), RowId::new(s.end));
                r.n += 1;
            }
        }
        Some(r)
    }

    /// Rows gone and added since `before`, when one layer lies above it (its header's counts, or its partition's).
    pub fn exact_counts_since(&self, before: Option<&State<'_>>) -> Option<(usize, usize)> {
        let above = self.above(before)?;
        let [id] = above.as_slice() else { return None };
        let Member::Layer(l) = self.raw(*id) else { return None };
        match self.part {
            None => Some((l.head.ngone as usize, l.head.added as usize)),
            Some(p) => Some(l.part_entry(p).map_or((0, 0), |(_, added, gone)| (gone as usize, added as usize))),
        }
    }

    pub fn partition(&self) -> Option<ColumnIndex> {
        self.raw(self.head?).shape().partition().map(|c| ColumnIndex::new(c as u16))
    }

    /// The whole state's statistics on column `c`, from its layers: the bounds of every row added (an estimate: rows
    /// since gone included), and its last layer's sketch's reading. `None` restricted or empty: a partition's are its
    /// rows'.
    pub fn stats(&self, c: ColumnIndex) -> Option<ColStats> {
        if self.part.is_some() {
            return None;
        }
        self.head?;
        let (mut min, mut max) = (i64::MAX, i64::MIN);
        for (_, m) in self.members() {
            match m {
                Member::Layer(l) => {
                    if let Some(s) = l.rows.stats.as_slice().get(c.get()).filter(|_| l.n() > 0) {
                        min = min.min(s.min);
                        max = max.max(s.max);
                    }
                }
                // A delta's: the bounds its writers kept of the rows it added (`RunsHead::bounds`).
                Member::Delta(d) => {
                    if let Some((lo, hi)) = d.runs.bounds(c.get()) {
                        min = min.min(lo);
                        max = max.max(hi);
                    }
                }
            }
        }
        let r = self.reading(c.get());
        Some(ColStats { min, max, rows: r.rows, ndv: r.ndv, sq: r.sq })
    }

    /// Its rows whose `cols` equal `key`, by each layer's indexes (`ProbeIter`).
    pub fn matching(&self, cols: &[ColumnIndex], key: &[i64]) -> ProbeIter<'a> {
        self.matching_within(cols, key, None)
    }

    /// `matching`, where `within` (a column and an inclusive range of it: a removal check's level cap, 0364, `MIN..=`
    /// the level; a range probe's comparison, R14) narrows each layer whose canonical order or an order sorts the key's
    /// rows by that column next to those in the range (`Layer::range_prefix_range`, `Layer::range_order_range`; the
    /// joins design pass's §4.8): O(log + the rows in range) a layer. Its other members' rows outside the range are
    /// still given: the reader's test drops them.
    pub fn matching_within(&self, cols: &[ColumnIndex], key: &[i64], within: Option<(ColumnIndex, i64, i64)>) -> ProbeIter<'a> {
        assert!(cols.len() <= MAX_COLS && cols.len() == key.len(), "a key of at most MAX_COLS columns");
        let cs: [u16; MAX_COLS] = core::array::from_fn(|i| cols.get(i).map_or(0, |c| c.get() as u16));
        let k: [i64; MAX_COLS] = core::array::from_fn(|i| key.get(i).copied().unwrap_or(0));
        let within = within.map(|(c, lo, hi)| (c.get() as u16, lo, hi));
        ProbeIter { chain: *self, cs, k, n: cols.len(), within, inner: None, layer: self.head }
    }

    /// Column `c`'s reading (`stats`' rows, ndv and sq; `ukl/delta/price.h`'s `state_reading`): its newest layer's
    /// sketch, a delta's rows not in it (an estimate); all 0 when it keeps none.
    pub fn reading(&self, c: usize) -> crate::sketch::Reading {
        let top = self.members().find_map(|(_, m)| if let Member::Layer(l) = m { Some(l) } else { None });
        top.and_then(|l| l.reading(c)).unwrap_or_default()
    }

    /// Value `v`'s rows in column `c` by its newest layer's sketch's exact counts (`ukl/delta/price.h`'s
    /// `state_count`): `None` when it keeps none.
    pub fn count(&self, c: usize, v: i64) -> Option<u64> {
        let top = self.members().find_map(|(_, m)| if let Member::Layer(l) = m { Some(l) } else { None });
        top.and_then(|l| l.count(c, v))
    }

    /// What a probe by the columns `cols` costs, from its members' indexes alone (the *Priced Chain Orders* page, §4;
    /// `ukl/delta/trace.h`'s `probe_price`): 1 a member whose index answers the key (a delta's key index on its first
    /// column; a layer's, `Layer::serves`), else each of its rows, walked. Of no key, every row.
    pub fn probe_price(&self, cols: &[u16]) -> u64 {
        self.members()
            .map(|(_, m)| match m {
                Member::Delta(d) if cols.first().is_some_and(|&c| d.runs.keyed(c as usize)) => 1,
                Member::Layer(l) if l.serves(cols) => 1,
                m => m.n() as u64,
            })
            .sum()
    }

    /// What a probe by the columns `cols` costs once its index is built, and the build (the *Priced Chain Orders* page,
    /// §5; `ukl/delta/price.h`'s `probe_built`): 1 a member, and each row of a member no index answers, built once (a
    /// whole fold, which takes every delta). Of no key, every row and no build.
    pub fn probe_built(&self, cols: &[u16]) -> (u64, u64) {
        if cols.is_empty() {
            return (self.probe_price(cols), 0);
        }
        self.members().fold((0, 0), |(p, b), (_, m)| (p + 1, b + if member_serves(&m, cols) { 0 } else { m.n() as u64 }))
    }

    /// Whether every member's index answers a key on `cols` (a probe that reads only its key's rows): the trace needs
    /// no whole fold for it.
    pub fn serves(&self, cols: &[u16]) -> bool {
        !cols.is_empty() && self.members().all(|(_, m)| member_serves(&m, cols))
    }

    /// An upper bound on the rows `matching(cols, key)` gives, from its indexes alone (the joins design pass's F6: a
    /// count phase counts a run's length, found through the index, and visits no row): each layer's candidates as the
    /// probe takes them (a prefix range's length, an order's or a permutation's run, a hash group's), every row of a
    /// layer no index answers; a delta's key bucket's places of the key (its links followed and its keys compared, each
    /// a read, as a hash index's lookup) or all its pairs. Candidates not live, or not of the key past what the index
    /// keys on, are the bound's slack.
    pub fn matching_bound(&self, cols: &[ColumnIndex], key: &[i64]) -> u32 {
        self.matching_bound_within(cols, key, None)
    }

    /// `matching_bound` of `matching_within`: a layer it narrows, its narrowed run's length.
    pub fn matching_bound_within(&self, cols: &[ColumnIndex], key: &[i64], within: Option<(ColumnIndex, i64, i64)>) -> u32 {
        assert!(cols.len() <= MAX_COLS && cols.len() == key.len(), "a key of at most MAX_COLS columns");
        let within = within.map(|(c, lo, hi)| (c.get() as u16, lo, hi));
        let cs: [u16; MAX_COLS] = core::array::from_fn(|i| cols.get(i).map_or(0, |c| c.get() as u16));
        let (cs, ks) = (&cs[..cols.len()], key);
        let mut total = 0usize;
        let mut at = self.head;
        while let Some(id) = at {
            let m = self.member(id);
            at = m.below();
            total += match m {
                Member::Delta(d) => match (!cs.is_empty()).then(|| d.runs.key_first(cs[0] as usize, ks[0])).flatten() {
                    // The bucket's places of the key: its keys compared, as a hash index's lookup compares them, and
                    // within the range (`within`), on the row the compare reads.
                    Some(mut next) => {
                        let mut n = 0;
                        let mut left = if crate::TRUST_MAPPED { u32::MAX } else { d.runs.head.cap };
                        while left > 0 {
                            let Some(i) = next.checked_sub(1) else { break };
                            left -= 1;
                            self.touch(1);
                            n += usize::from(m.cmp_key(d.start + i, cs, ks) == Ordering::Equal && within.is_none_or(|(c, lo, hi)| (lo..=hi).contains(&m.get(d.start + i, c as usize))));
                            next = d.runs.key_next(cs[0] as usize, i);
                        }
                        n
                    }
                    None => self.span(&m).len(),
                },
                Member::Layer(l) if !l.may_hold(cs, ks) => 0,
                Member::Layer(l) => {
                    if let Some(r) = within.and_then(|(c, lo, hi)| l.range_prefix_range(cs, ks, c, (lo, hi), self.span(&m), &|| self.touch(1))) {
                        r.len()
                    } else if let Some(p) = within.and_then(|(c, lo, hi)| l.range_order_range(cs, ks, c, (lo, hi))) {
                        p.len()
                    } else if let Some(r) = l.prefix_range_counted(cs, ks, self.span(&m), &|| self.touch(1)) {
                        r.len()
                    } else if let Some(p) = l.order_range(cs, ks) {
                        p.len()
                    } else if let Some((_, at)) = l.perm_range(cs, ks) {
                        at.len()
                    } else if let Some(x) = l.rows.find_index(cs, l.n() as u32) {
                        l.rows.group(x, key_hash(ks)).len()
                    } else {
                        self.span(&m).len()
                    }
                }
            };
        }
        u32::try_from(total).expect("a state's rows within u32")
    }

    /// Its live rows in canonical order (`Scan`).
    pub fn scan(&self) -> Scan<'a> {
        Scan::new(self)
    }

    /// Gives `out` each partition changed since `before`: the layers above it, their `parts` merged on the partition,
    /// digests summed. False when `before` is not one of this state's.
    pub fn changed_parts_since(&self, before: Option<&State<'_>>, out: &mut dyn FnMut(i64)) -> bool {
        let Some(above) = self.above(before) else { return false };
        let n = above.n;
        let mut parts: [Option<&Relation>; MAX_LAYERS] = [None; MAX_LAYERS];
        for (k, &id) in above.as_slice().iter().enumerate() {
            // A delta records no partitions: the change is read from its rows (`Bistate::changed_parts`).
            let Member::Layer(l) = self.raw(id) else { return false };
            parts[k] = Some(l.parts);
        }
        let p = |k: usize| parts[k].expect("a layer above");
        let mut at = [0u32; MAX_LAYERS];
        loop {
            let key = (0..n).filter(|&k| at[k] < p(k).rows.len()).map(|k| p(k).own(at[k], 0)).min();
            let Some(key) = key else { return true };
            let (mut digest, mut moved) = (0u64, 0u64);
            for (k, a) in at.iter_mut().enumerate().take(n) {
                let r = p(k);
                if *a < r.rows.len() && r.own(*a, 0) == key {
                    digest = digest.wrapping_add(r.own(*a, 1) as u64);
                    moved += (r.own(*a, 2) + r.own(*a, 3)) as u64;
                    *a += 1;
                }
            }
            // One layer's partition changed when it holds a row of it; across layers, when their digests do not
            // cancel (an add and its undo sum to zero).
            if ((n == 1 && moved > 0) || digest != 0) && self.part.is_none_or(|q| q == key) {
                out(key);
            }
        }
    }
}

/// The new ids of a state since another (`State::new_ranges`): a range a layer above, ascending.
#[derive(Clone, Copy)]
pub struct Ranges {
    r: [(RowId, RowId); MAX_LAYERS],
    n: usize,
    at: usize,
}

impl Iterator for Ranges {
    type Item = (RowId, RowId);

    fn next(&mut self) -> Option<(RowId, RowId)> {
        let r = self.r[..self.n].get(self.at).copied()?;
        self.at += 1;
        Some(r)
    }
}

/// One layer above a state's version, as its kills are read in id order: its kills by partition (`gone`'s id column,
/// or its restriction's run), read a layer below at a time, oldest first, each of its partitions' kills of that layer's
/// rows in turn. A layer's own rows lie in its canonical order, the partition first, and the layers below lie in id
/// order, oldest first: so (lower layer, partition, id) is id order, with a cursor of a few words.
#[derive(Clone, Copy)]
struct Upper<'a> {
    parts: &'a Relation,
    kills: &'a [u32],
    /// Its partition entries (one, its run, when restricted).
    runs: u32,
    restricted: bool,
    /// Its own place in the chain (newest first): the layers below it are those past it.
    stop: usize,
    /// The chain place of the layer below being read (from the oldest, `n - 1`, toward `stop + 1`); `n` before the
    /// first.
    lower: usize,
    /// The next entry to read of the layer below.
    e: u32,
    /// The kills being read: `kills[cur.0..cur.1]`.
    cur: (usize, usize),
}

impl Upper<'_> {
    /// Its next kill, in id order, moved to it.
    fn peek(&mut self, spans: &[(u32, u32)]) -> Option<u32> {
        loop {
            if self.cur.0 < self.cur.1 {
                return Some(self.kills[self.cur.0]);
            }
            // The oldest layer below first; then, its entries read, the next layer below, toward this one.
            if self.lower == spans.len() {
                self.lower = spans.len().checked_sub(1)?;
                self.e = 0;
            } else if self.e >= self.runs {
                self.lower = self.lower.checked_sub(1)?;
                self.e = 0;
            }
            if self.lower <= self.stop {
                return None;
            }
            if self.e >= self.runs {
                continue;
            }
            let (at, n) = if self.restricted {
                (0, self.kills.len())
            } else {
                let base = self.parts.base_rows;
                (self.parts.own(base + self.e, 5) as usize, self.parts.own(base + self.e, 3) as usize)
            };
            self.e += 1;
            let run = &self.kills[at..at + n];
            let (lo, hi) = spans[self.lower];
            self.cur = (at + partition_point(n, |i| run[i] < lo), at + partition_point(n, |i| run[i] < hi));
        }
    }
}

/// One delta above a state's version, as its kills are read: each pair that is its value's first with a negative net
/// kills the live row of the state below it that holds the value, found by a probe on every column.
#[derive(Clone, Copy)]
struct DeltaKills<'a> {
    d: Delta<'a>,
    below: State<'a>,
    /// Its next pair.
    k: usize,
}

impl DeltaKills<'_> {
    fn next(&mut self) -> Option<u32> {
        let a = self.d.runs.head.shape.arity();
        while self.k < self.d.n() {
            let k = self.k;
            self.k += 1;
            if !self.d.runs.first(k) || self.d.runs.net(k) >= 0 {
                continue;
            }
            let id = self.d.start + k as u32;
            if self.below.part.is_some_and(|p| Member::Delta(self.d).part_of(id) != p) {
                continue;
            }
            let cols: [ColumnIndex; MAX_COLS] = core::array::from_fn(|c| ColumnIndex::new(c as u16));
            let key: [i64; MAX_COLS] = core::array::from_fn(|c| if c < a { self.d.get(id, c) } else { 0 });
            if let Some(x) = self.below.matching(&cols[..a], &key[..a]).next() {
                return Some(x.get());
            }
        }
        None
    }
}

/// A state's recorded change over the members above its version (`State::flips_since`): each layer's kills, merged
/// ascending, then each delta's in its pairs' order; each once (a row killed is live nowhere above, so no two
/// members kill it). The ids are read where they lie; it holds a cursor a member above, and each member's span.
#[derive(Clone, Copy)]
pub struct ChainFlips<'a> {
    spans: [(u32, u32); MAX_LAYERS],
    n: usize,
    up: [Option<Upper<'a>>; MAX_LAYERS],
    nup: usize,
    last: Option<u32>,
    deltas: [Option<DeltaKills<'a>>; MAX_LAYERS],
    nd: usize,
}

impl ChainFlips<'_> {
    /// Whether no id flipped.
    pub fn is_empty(&self) -> bool {
        let mut f = *self;
        f.next().is_none()
    }
}

impl Iterator for ChainFlips<'_> {
    type Item = RowId;

    fn next(&mut self) -> Option<RowId> {
        let spans = &self.spans[..self.n];
        loop {
            let mut best: Option<(u32, usize)> = None;
            for (k, u) in self.up[..self.nup].iter_mut().enumerate() {
                if let Some(id) = u.as_mut().and_then(|u| u.peek(spans))
                    && best.is_none_or(|(b, _)| id < b)
                {
                    best = Some((id, k));
                }
            }
            let Some((id, k)) = best else {
                return self.deltas[..self.nd].iter_mut().flatten().find_map(|d| d.next()).map(RowId::new);
            };
            self.up[k].as_mut().expect("a layer above").cur.0 += 1;
            if self.last != Some(id) {
                self.last = Some(id);
                return Some(RowId::new(id));
            }
        }
    }
}

/// A probe of a trace's state: each layer's matches in turn, newest first, by the layer's indexes: a range of the
/// canonical order when the key is a prefix of it, a sorted order (`Order`), a packed layer's permutation index, a
/// hashed index (`Hash`, or the row index), else its rows; a Bloom index skips a layer that cannot hold the key.
pub struct ProbeIter<'a> {
    chain: State<'a>,
    cs: [u16; MAX_COLS],
    k: [i64; MAX_COLS],
    n: usize,
    /// A column and an inclusive range a layer's run is narrowed to (`State::matching_within`).
    within: Option<(u16, i64, i64)>,
    inner: Option<(Member<'a>, Candidates<'a>)>,
    layer: Option<Id>,
}

/// A layer's candidates for a probe: a range of ids, or a list of them.
#[allow(clippy::large_enum_variant)] // Stack-only iterator state on hot probe paths; avoid per-probe boxing.
enum Candidates<'a> {
    Range(core::ops::Range<u32>),
    Listed(core::slice::Iter<'a, u32>),
    /// A packed layer's permutation index: positions `at` of its `perm`, each an own row from `start`.
    Perm { perm: Dec<'a>, at: core::ops::Range<usize>, start: u32 },
    /// A delta's key index on column `c`: a bucket's values' first places, each from `start` (the next plus one, 0
    /// at the end), bounded by `left` steps so a corrupted cyclic `key_next` chain cannot loop forever.
    Keyed { runs: crate::runs::Runs<'a>, c: usize, next: u32, start: u32, left: u32 },
}

impl Iterator for Candidates<'_> {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        match self {
            Candidates::Range(r) => r.next(),
            Candidates::Perm { perm, at, start } => at.next().map(|i| *start + perm.get(i) as u32),
            Candidates::Listed(s) => s.next().copied(),
            Candidates::Keyed { runs, c, next, start, left } => {
                if !crate::TRUST_MAPPED {
                    if *left == 0 {
                        *next = 0;
                        return None;
                    }
                    *left -= 1;
                }
                let i = next.checked_sub(1)?;
                *next = runs.key_next(*c, i);
                Some(*start + i)
            }
        }
    }
}

impl Iterator for ProbeIter<'_> {
    type Item = RowId;

    fn next(&mut self) -> Option<RowId> {
        loop {
            if let Some((l, ids)) = &mut self.inner {
                let (cs, ks) = (&self.cs[..self.n], &self.k[..self.n]);
                let span = self.chain.span(l);
                // Walked (P1's touched rows, C8's measure): each candidate not of the key (a scan's rows, past what an
                // index excludes), and each live row of it. A delta's key bucket holds other keys too (its table's load,
                // not the state's rows): its key's alone. A row of the key killed above is a version no fold has removed
                // yet: read (`touch`), not walked, and counted as the trace's log-structured work (`unfold`), which the
                // run's total amortizes. A row of the key outside the range (`within`) is none of the probe's key, as
                // a layer that narrows to the range never gives it: a scan's row, walked; a key bucket's, read alone.
                let keyed = matches!(ids, Candidates::Keyed { .. });
                let within = self.within;
                for id in ids.by_ref() {
                    self.chain.touch(1);
                    if !span.contains(&id) {
                        continue;
                    }
                    let hit = l.cmp_key(id, cs, ks) == Ordering::Equal && within.is_none_or(|(c, lo, hi)| (lo..=hi).contains(&l.get(id, c as usize)));
                    let live = hit && self.chain.holds(l, id) && !self.chain.killed_above(l, id);
                    if live || (!hit && !keyed) {
                        self.chain.walk(1);
                    } else if hit {
                        self.chain.unfold(1);
                    }
                    if live {
                        return Some(RowId::new(id));
                    }
                }
                self.inner = None;
            }
            let m = self.chain.member(self.layer?);
            self.layer = m.below();
            // A delta's pairs: its key index's bucket, on a key column (`runs::key_cols`), else a scan.
            let l = match m {
                Member::Layer(l) => l,
                Member::Delta(d) => {
                    let (c, v) = (self.cs[0] as usize, self.k[0]);
                    let ids = match (self.n > 0).then(|| d.runs.key_first(c, v)).flatten() {
                        Some(next) => Candidates::Keyed { runs: d.runs, c, next, start: d.start, left: d.runs.head.cap },
                        None => Candidates::Range(self.chain.span(&m)),
                    };
                    self.inner = Some((m, ids));
                    continue;
                }
            };
            let (cs, ks) = (&self.cs[..self.n], &self.k[..self.n]);
            if !l.may_hold(cs, ks) {
                continue;
            }
            let chain = self.chain;
            let within = self.within;
            let ids = if let Some(r) = within.and_then(|(c, lo, hi)| l.range_prefix_range(cs, ks, c, (lo, hi), chain.span(&m), &|| chain.touch(1))) {
                Candidates::Range(r)
            } else if let Some(p) = within.and_then(|(c, lo, hi)| l.range_order_range(cs, ks, c, (lo, hi))) {
                Candidates::Listed(p.iter())
            } else if let Some(r) = l.prefix_range_counted(cs, ks, chain.span(&m), &|| chain.touch(1)) {
                Candidates::Range(r)
            } else if let Some(p) = l.order_range(cs, ks) {
                Candidates::Listed(p.iter())
            } else if let Some((perm, at)) = l.perm_range(cs, ks) {
                Candidates::Perm { perm, at, start: l.start() }
            } else if let Some(x) = l.rows.find_index(cs, l.n() as u32) {
                Candidates::Listed(l.rows.group(x, key_hash(ks)).iter())
            } else {
                Candidates::Range(self.chain.span(&m))
            };
            self.inner = Some((m, ids));
        }
    }
}

/// Layer k's cursor into the kills of layer j above it: the partition it reads (of k's last row asked), that
/// partition's kills in layer j (up to `to` of j's kills by partition), and its place in them.
#[derive(Clone, Copy)]
struct KillCursor {
    set: bool,
    p: i64,
    to: u32,
    at: u32,
}

/// The cursors a scan keeps, one a pair of layers (j above k): `MAX_LAYERS` choose 2.
const PAIRS: usize = MAX_LAYERS * (MAX_LAYERS - 1) / 2;

/// A trace's state's live rows in canonical order: a merge of its layers' runs (each layer lies in the order), as many
/// as it has. A layer's ids come in ascending order, its partitions too (the canonical order leads with the
/// partition), so whether one is killed above is a merge too: a cursor a layer above into the kills of the row's
/// partition (`gone(part, id)`, ascending within a partition), each moving forward only, and placed again by one
/// search when the layer's rows reach the next partition. A scan reads its rows and the kills above them once each.
/// Then its deltas' rows, in their pairs' order (AD-004: a delta lies in no order); a layer's row killed by a delta is
/// found by its value's net.
pub struct Scan<'a> {
    chain: State<'a>,
    /// A cursor a layer, newest first: its handle, its next id and its end.
    heads: [Option<(Layer<'a>, u32, u32)>; MAX_LAYERS],
    n: usize,
    at: [KillCursor; PAIRS],
    /// Its deltas, newest first, and the next id of the oldest not yet read.
    deltas: [Option<Delta<'a>>; MAX_LAYERS],
    nd: usize,
    next: u32,
}

/// Pair `(k, j)`'s cursor's place, `j < k`.
fn pair(k: usize, j: usize) -> usize {
    k * (k - 1) / 2 + j
}

impl<'a> Scan<'a> {
    fn new(chain: &State<'a>) -> Scan<'a> {
        let mut s = Scan {
            chain: *chain,
            heads: [None; MAX_LAYERS],
            n: 0,
            at: [KillCursor { set: false, p: 0, to: 0, at: 0 }; PAIRS],
            deltas: [None; MAX_LAYERS],
            nd: 0,
            // Past the end until a delta is found: a chain of layers has no delta phase.
            next: chain.end(),
        };
        for (_, m) in chain.members() {
            match m {
                Member::Layer(l) => {
                    let r = chain.span(&m);
                    s.heads[s.n] = Some((l, r.start, r.end));
                    s.n += 1;
                }
                Member::Delta(d) => {
                    s.deltas[s.nd] = Some(d);
                    s.nd += 1;
                    s.next = d.start;
                }
            }
        }
        s
    }

    fn head(&self, k: usize) -> (Layer<'a>, u32, u32) {
        self.heads[k].expect("a layer's cursor")
    }

    /// Whether layer `k`'s row `id` is killed above it, its cursors moved to `id` (placed again, by a search, in the
    /// kills of `id`'s partition when it is not the last row's).
    fn killed(&mut self, k: usize, id: u32) -> bool {
        let p = self.chain.part.unwrap_or_else(|| self.head(k).0.part_of(id));
        let mut gone = false;
        for j in 0..k {
            let x = pair(k, j);
            let all = self.head(j).0.kills();
            if !self.at[x].set || self.at[x].p != p {
                let ks = self.head(j).0.part_kills(p);
                // `part_kills` is a slice of the layer's kills by partition: its place there.
                let from = if ks.is_empty() { 0 } else { (ks.as_ptr() as usize - all.as_ptr() as usize) / size_of::<u32>() };
                let chain = &self.chain;
                let at = partition_point(ks.len(), |i| {
                    chain.touch(1);
                    ks[i] < id
                });
                self.at[x] = KillCursor { set: true, p, to: (from + ks.len()) as u32, at: (from + at) as u32 };
            }
            let c = &mut self.at[x];
            while c.at < c.to && all[c.at as usize] < id {
                self.chain.touch(1);
                c.at += 1;
            }
            gone |= c.at < c.to && all[c.at as usize] == id;
        }
        let l = Member::Layer(self.head(k).0);
        gone || self.deltas[..self.nd].iter().flatten().any(|d| {
            self.chain.touch(1);
            d.net_of(|c| l.get(id, c)) < 0
        })
    }
}

impl Iterator for Scan<'_> {
    type Item = RowId;

    fn next(&mut self) -> Option<RowId> {
        loop {
            let mut best: Option<usize> = None;
            for k in 0..self.n {
                let (lk, ik, hi) = self.head(k);
                if ik >= hi {
                    continue;
                }
                best = match best {
                    Some(b) => {
                        let (lb, ib, _) = self.head(b);
                        let o = lb.head.shape.order().iter().map(|&c| lk.get(ik, c as usize).cmp(&lb.get(ib, c as usize))).find(|o| o.is_ne());
                        if o == Some(Ordering::Less) { Some(k) } else { Some(b) }
                    }
                    None => Some(k),
                };
            }
            let Some(k) = best else {
                // The deltas' rows, oldest first: each a row of its delta, killed by none above it.
                let end = self.chain.end();
                while self.next < end {
                    let id = self.next;
                    self.next += 1;
                    self.chain.touch(1);
                    let m = self.chain.locate(id).expect("a delta's id");
                    if self.chain.holds(&m, id) && !self.chain.killed_above(&m, id) {
                        return Some(RowId::new(id));
                    }
                    // A version killed above, no fold has removed yet: log-structured work.
                    self.chain.unfold(usize::from(self.chain.holds(&m, id)));
                }
                return None;
            };
            let h = self.heads[k].as_mut().expect("a layer's cursor");
            let id = h.1;
            h.1 += 1;
            self.chain.touch(1);
            if !self.killed(k, id) {
                return Some(RowId::new(id));
            }
            self.chain.unfold(1);
        }
    }
}
