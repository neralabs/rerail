//! The waves on the host (the join phase's build, J2 and J3): the operators' signatures, their twins registered as
//! references (`rerail_delta_twins::wave`), and the calls that run a program's chains: the single-file wave over
//! documents into the K-form relations' δ runs, and the cross-file wave over the relations a run binds (a cold run, or
//! a delta: its terms, then its candidates rechecked and retracted). The host binds the blocks and queues the
//! launches; it reads nothing between them, and after them only the run's work (P1's counters) and its refusal.

use crate::chains::Chains;
use crate::dir::{BlockId, Directory};
use crate::kform::RELATIONS;
use crate::op::{Across, Bound, Found, Independence, Inside, Output, Over, ParamsLayout, Phase, Registry, Runner, Signature, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table, set_word, word};
use rerail_blocks::layer::{Runs, ShapeW};
use rerail_delta_twins::wave::{self as twin, OUTS, WaveP};
use std::rc::Rc;

/// A frame's reservation: the tuples a position can grow it to (address space, resident as written).
pub const FRAME_RESERVE: usize = 1 << 30;
/// The head's set's reservation, and the candidates'.
pub const SET_RESERVE: usize = 256 << 20;
pub const CANDS_RESERVE: usize = 256 << 20;

const fn ph(name: &'static str, found: Found, across: Across, output: Output, bounds: &'static [Bound]) -> Phase {
    Phase { name, found, unit: Unit::Lane, inside: Inside::Nothing, across, output, bounds }
}

/// `seed`: `open` (one item: frame 0's header, the frame grown to its tuples; the ends frame emptied; the run's work
/// started), then a lane a tuple, at its own place.
static SEED_PHASES: [Phase; 2] = [
    ph("open", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    ph("seed", Found::Indirect, Across::Nothing, Output::ByIndex, &[]),
];
/// A frame operator: `count` (a lane a tuple), `scan` (one item: the places, the next frame and the ends frame grown to
/// them; the run's work), `write` (a lane a tuple, at its places).
static FRAME_PHASES: [Phase; 3] = [
    ph("count", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("scan", Found::Fixed, Across::Ordered, Output::ByScan, &[Bound::Capacity(Over::Grow)]),
    ph("write", Found::Indirect, Across::Nothing, Output::ByScan, &[]),
];
/// `map`, a frame operator; then `intern_made` (`crate::intern::INTERN_MADE`) over the texts it made.
pub static MAP: Signature = Signature::of(&crate::op::interfaces::WAVE_MAP, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
/// `head`: `count` (its candidates; a recheck's mark), `size` (the set's table, grown to them), `claim` (each row into
/// the set, a counted row's signs summed), `settle` (a counted row's count before; the gain rule), `scan` (each
/// output's places claimed in its runs, the counts' and the lost rows' among the candidates, grown to them), `write`.
static HEAD_PHASES: [Phase; 9] = [
    ph("count", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("size", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    ph("claim", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    // A windowed group's state before (R14, S4c), from the stage's cache.
    ph("groups", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("settle", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    // One item: the window laid out again when the step's groups and values need it, the cache grown to it.
    ph("room", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    // A lane a group: its window's heap, in place in the room `room` laid out; its entries claimed in the cache's
    // tables by atomic claims, their counts atomic adds.
    ph("window", Found::Indirect, Across::Combine, Output::InPlace, &[]),
    ph("scan", Found::Fixed, Across::Ordered, Output::ByScan, &[Bound::Capacity(Over::Grow)]),
    ph("write", Found::Indirect, Across::Nothing, Output::ByScan, &[]),
];
/// `retract`: `scan` (one item: a round's decisions; each output's candidates settled, placed in its runs), `write`.
static RETRACT_PHASES: [Phase; 2] = [ph("scan", Found::Fixed, Across::Ordered, Output::ByScan, &[]), ph("write", Found::Indirect, Across::Nothing, Output::ByScan, &[])];
/// `gate`: `lowest` (a lane a candidate: the lowest pending level, by an atomic max), then one item, Δfix's finisher
/// (the component's words moved on, the rounds ended; the pick list grown to the candidates), then `pick` (a lane a
/// candidate: the round's into the list, by an atomic count).
static GATE_PHASES: [Phase; 3] = [
    ph("lowest", Found::Indirect, Across::Combine, Output::InPlace, &[]),
    ph("gate", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    ph("pick", Found::Indirect, Across::Combine, Output::InPlace, &[]),
];

const ALONG: Independence = Independence::Along("tuples: a tuple's outputs are its own");

pub static SEED: Signature = Signature::of(&crate::op::interfaces::WAVE_SEED, ParamsLayout::of::<WaveP>(), &SEED_PHASES, ALONG, seed_facts);
pub static SOURCE: Signature = Signature::of(&crate::op::interfaces::WAVE_SOURCE, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static JOIN: Signature = Signature::of(&crate::op::interfaces::WAVE_JOIN, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static SEMI: Signature = Signature::of(&crate::op::interfaces::WAVE_SEMI, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static FILTER: Signature = Signature::of(&crate::op::interfaces::WAVE_FILTER, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static HEAD: Signature = Signature::of(&crate::op::interfaces::WAVE_HEAD, ParamsLayout::of::<WaveP>(), &HEAD_PHASES, ALONG, head_facts);
pub static GATE: Signature = Signature::of(&crate::op::interfaces::WAVE_GATE, ParamsLayout::of::<twin::WaveGateP>(), &GATE_PHASES, Independence::Along("rounds: one item"), gate_facts);
pub static RETRACT: Signature = Signature::of(&crate::op::interfaces::WAVE_RETRACT, ParamsLayout::of::<WaveP>(), &RETRACT_PHASES, Independence::Along("candidates: a candidate's row is its own"), retract_facts);

/// A frame's facts: its tuples and stride, then each tuple's words (`sorted`: as a set, the order a tuple's matches
/// are walked in being the device's own).
fn frame_rows(bytes: &[u8], tags: bool, sorted: bool) -> Vec<Vec<i64>> {
    let (n, stride) = (twin::frame_len(bytes), twin::frame_stride(bytes));
    let mut rows: Vec<Vec<i64>> = (0..n).map(|i| twin::tuple(bytes, i)[..stride].iter().enumerate().filter(|&(w, _)| tags || w != twin::T_TAG).map(|(_, &v)| i64::from(v)).collect()).collect();
    if sorted {
        rows.sort();
    }
    let mut out = vec![vec![n as i64, stride as i64]];
    out.extend(rows);
    out
}

/// A candidates block's header: its count and refusal, the run's work so far, and its rounds' words (the round, their
/// end, the map's entries, Δfix's phase, the level it decides and the lowest pending, each output's source).
fn cands_head(bytes: &[u8]) -> Vec<i64> {
    let [read, probes, written, scanned] = twin::work_of(bytes);
    let mut h = vec![twin::cands_len(bytes) as i64, i64::from(word::<u32>(bytes, twin::CD_WHY_AT)), read as i64, probes as i64, written as i64, scanned as i64];
    h.extend([twin::CD_ROUND_AT, twin::CD_DONE_AT, twin::CD_MAPCAP_AT, twin::CD_PHASE_AT, twin::CD_LEVEL_AT, twin::CD_LOWEST_AT].map(|at| i64::from(word::<u32>(bytes, at))));
    h.extend((0..2 * OUTS).map(|k| i64::from(word::<u32>(bytes, twin::CD_FIX_AT + 4 * k))));
    h
}

/// A candidates block's facts: its header, then its entries as a set (`places`: with their places).
fn cands_rows(bytes: &[u8], places: bool) -> Vec<Vec<i64>> {
    let n = twin::cands_len(bytes);
    let words: &[usize] = if places { &[0, 1, 2, 3, 4, 5, 6, 7] } else { &[twin::CW_REL, twin::CW_ROW, twin::CW_DERIVED, twin::CW_LEVEL, twin::CW_STATE] };
    let mut rows: Vec<Vec<i64>> = (0..n).map(|k| words.iter().map(|&w| i64::from(twin::cand(bytes, k, w))).collect()).collect();
    rows.sort();
    let mut out = vec![cands_head(bytes)];
    out.extend(rows);
    out
}

/// A runs block's `(row, diff)` pairs as a set, its arity its shape's.
fn runs_rows(bytes: &[u8]) -> Vec<Vec<i64>> {
    let Some(r) = Runs::of(bytes) else { return Vec::new() };
    let arity = r.head.shape.arity as usize;
    let mut rows: Vec<Vec<i64>> = (0..r.len()).map(|i| (0..arity).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect();
    rows.sort();
    rows
}

/// `seed`'s written slots: its frame in order, the ends frame, the candidates' header, the value room and its texts.
pub fn seed_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::S_CANDS => vec![cands_head(bytes)],
        twin::S_VALS => twin::vals_facts(bytes),
        twin::S_TEXTS => twin::texts_facts(bytes),
        _ => frame_rows(bytes, true, false),
    }
}

/// A frame operator's written slots, by their words: the input's tags (its counts and places, the scan's, in the
/// frame's order), the output's and the ends' tuples as sets, the candidates' header (the run's work), `map`'s value
/// room and texts.
pub fn frame_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::F_CANDS => vec![cands_head(bytes)],
        twin::F_MEMO => crate::chains::memo_facts(bytes),
        // `map`'s alone: the value room (its entries in its input's order, the scan's) and its texts.
        twin::F_VALS => twin::vals_facts(bytes),
        twin::F_TEXTS => twin::texts_facts(bytes),
        _ => frame_rows(bytes, true, slot == twin::F_OUT || slot == twin::F_ENDS),
    }
}

/// `head`'s written slots by meaning: its frame's tuples without their tags (which candidate of a row claimed it
/// first is the device's race), its set (none: a scratch table), the component's map (`map_facts`), the candidates as a set (without their places: the
/// claimants' order), and each output's `(row, diff)` pairs as a set.
pub fn head_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::H_IN => frame_rows(bytes, false, false),
        twin::H_SET => Vec::new(),
        twin::H_MAP => twin::map_facts(bytes),
        twin::H_CANDS => cands_rows(bytes, false),
        // The stage's cache: its windows (R14, S4c), by their facts (its tables' layout its claims' order's).
        twin::H_CACHE => rerail_delta_twins::window::facts(bytes),
        _ => runs_rows(bytes),
    }
}

/// `gate`'s: the candidates' header (the rounds' words), and the pick list as a set (its order the device's race).
pub fn gate_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot == twin::G_MORE {
        return crate::program::control_words(bytes);
    }
    if slot != twin::G_PICK {
        return vec![cands_head(bytes)];
    }
    let n = word::<u32>(bytes, twin::PK_N_AT) as usize;
    let mut picks: Vec<i64> = (0..n).map(|k| i64::from(word::<u32>(bytes, twin::PK_AT + 4 * k))).collect();
    picks.sort_unstable();
    vec![vec![n as i64], picks]
}

/// `retract`'s: the candidates with their places, the component's map (`map_facts`), and each output's pairs as a set.
pub fn retract_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::R_CANDS => cands_rows(bytes, true),
        twin::R_MAP => twin::map_facts(bytes),
        _ => runs_rows(bytes),
    }
}

/// The module's operations declared from their UKL interfaces, and their twins registered as references.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    for (sig, name, phases, own) in [
        (&SEED, "wave_seed twin", twin::SEED_PHASES, &SEED_PHASES[..]),
        (&SOURCE, "wave_source twin", twin::SOURCE_PHASES, &FRAME_PHASES[..]),
        (&JOIN, "wave_join twin", twin::JOIN_PHASES, &FRAME_PHASES[..]),
        (&SEMI, "wave_semi twin", twin::SEMI_PHASES, &FRAME_PHASES[..]),
        (&FILTER, "wave_filter twin", twin::FILTER_PHASES, &FRAME_PHASES[..]),
        (&MAP, "wave_map twin", twin::MAP_PHASES, &FRAME_PHASES[..]),
        (&HEAD, "wave_head twin", twin::HEAD_PHASES, &HEAD_PHASES[..]),
        (&RETRACT, "wave_retract twin", twin::RETRACT_PHASES, &RETRACT_PHASES[..]),
        (&GATE, "wave_gate twin", twin::GATE_PHASES, &GATE_PHASES[..]),
    ] {
        let op = reg.declare(sig)?;
        reg.register_reference(Version::twin(op, name, phases, own))?;
    }
    Ok(())
}

/// A frame's first room: its header, and a guess of a position's tuples (`scan` grows it to what it needs).
pub fn frame_room() -> usize {
    twin::FR_TUPLES_AT - BODY_AT + (64 << 10)
}

/// A wave's scratch blocks, made empty within their reservations: its two frames, its ends frame, the head's set, the
/// candidates and the recursive component's map. A run takes the directory's (`kept`) and gives them back (`keep`):
/// made once, at their first rooms, each grown within its reservation to what a run needed, so the next run starts at
/// the capacity the runs before it needed (the joins design pass §4.7), not mapped and unmapped a run. A run empties
/// what it reads itself (its `open` seed, the set's and map's sizing).
#[derive(Clone, Copy)]
pub struct Scratch {
    pub frames: [BlockId; 2],
    pub ends: BlockId,
    pub set: BlockId,
    pub cands: BlockId,
    pub map: BlockId,
    pub pick: BlockId,
    /// The value room and its texts (R13: the values a run's functions made).
    pub vals: BlockId,
    pub texts: BlockId,
    /// A cache for a run that keeps no window (R14, S4c): a cold run's, a single-file wave's, a delta's with no `min`
    /// or `max` body (its head's cache slot, which none of them writes).
    pub window: BlockId,
}

impl Scratch {
    pub fn new(dir: &mut Directory) -> Self {
        let [a, b, ends] = [frame_room(); 3].map(|room| dir.make_capped(kind::CONTROL, room, 0, FRAME_RESERVE));
        let set = dir.make_capped(kind::CONTROL, twin::SET_TABLE_AT - BODY_AT + (16 << 10), 0, SET_RESERVE);
        let cands = dir.make_capped(kind::CONTROL, twin::CD_AT - BODY_AT + (16 << 10), 0, CANDS_RESERVE);
        let map = dir.make_capped(kind::CONTROL, 64, 0, SET_RESERVE);
        let pick = dir.make_capped(kind::CONTROL, twin::PK_AT - BODY_AT + 64, 0, CANDS_RESERVE);
        let vals = dir.make_capped(kind::CONTROL, twin::VL_AT - BODY_AT + (4 << 10), 0, FRAME_RESERVE);
        let texts = dir.make_capped(kind::CONTROL, twin::VT_AT - BODY_AT + (4 << 10), 0, FRAME_RESERVE);
        let window = crate::cache::OpCache::new(dir).0;
        Self { frames: [a, b], ends, set, cands, map, pick, vals, texts, window }
    }

    /// The directory's kept scratch blocks, taken for a run; made on the first.
    pub(crate) fn kept(dir: &mut Directory) -> Self {
        match dir.wave_scratch.take() {
            Some(s) => s,
            None => Self::new(dir),
        }
    }

    /// Given back to the directory at a run's end, at the capacity the run grew them to.
    fn keep(self, dir: &mut Directory) {
        dir.wave_scratch = Some(self);
    }

    /// The wave's blocks by its program's parameters' names: the chain block, the docs block, the language's table,
    /// these scratch blocks, the relations bound, the atoms (a made text's interned there), and the outputs' runs
    /// (`r<group>-<k>`, `OUTS` a group).
    pub(crate) fn named(&self, chains: &crate::chains::Chains, docs: BlockId, lang: BlockId, rels: BlockId, runs: &[BlockId]) -> Vec<(String, BlockId)> {
        let mut named: Vec<(String, BlockId)> = [
            ("chains", chains.block),
            ("memo", chains.memo),
            ("docs", docs),
            ("lang", lang),
            ("f0", self.frames[0]),
            ("f1", self.frames[1]),
            ("ends", self.ends),
            ("set", self.set),
            ("rels", rels),
            ("cands", self.cands),
            ("map", self.map),
            ("pick", self.pick),
            ("vals", self.vals),
            ("texts", self.texts),
            ("atoms", chains.atoms),
            ("cache", self.window),
        ]
                .into_iter()
                .map(|(n, b)| (n.to_string(), b))
                .collect();
        named.extend(runs.iter().enumerate().map(|(i, &b)| (format!("r{}-{}", i / OUTS, i % OUTS), b)));
        named
    }

}

/// A relation a cross-file wave binds: its name's symbol, its trace's arity, its two heads (`None`: the empty state),
/// its output (its place among the wave's outputs; `None`: an input), for the document set the blobs' rows' head, and
/// for a counted head its counts' entry among the relations bound.
#[derive(Clone, Copy, Debug)]
pub struct Bind {
    pub sym: u32,
    pub arity: usize,
    pub before: Option<BlockId>,
    pub after: Option<BlockId>,
    pub out: Option<usize>,
    pub docs: Option<BlockId>,
    pub counts: Option<usize>,
}

/// The chains a cross-file wave runs: those of a stratum (`None`: every chain's), and of a part of it (R14, S4: its rules'
/// own, its aggregates' contexts' or their bodies', `chains::PART_*`; each a stage of its own).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Select {
    pub stratum: Option<u32>,
    pub part: u32,
}

impl Select {
    /// Every rule's own chains.
    pub const ALL: Select = Select { stratum: None, part: rerail_delta_twins::chains::PART_RULE };

    /// Stratum `k`'s rules' own chains.
    pub const fn stratum(k: u32) -> Select {
        Select { stratum: Some(k), part: rerail_delta_twins::chains::PART_RULE }
    }
}

/// The relations block binding `rels`, with the shapes of the outputs (`shapes[k]` output `k`'s; the rest of the last
/// group a facts block of none's, never written), each head named by it, the run's chains `select`'s.
pub fn rels_block(dir: &mut Directory, rels: &[Bind], shapes: &[ShapeW], select: Select) -> Result<BlockId, String> {
    let groups = shapes.len().div_ceil(OUTS).max(1);
    let id = dir.make(kind::CONTROL, twin::rels_bytes(rels.len(), OUTS * groups) - BODY_AT);
    let none = |h: Option<BlockId>| h.map_or(rerail_delta_twins::chains::NONE32, |b| b.0);
    {
        let b = dir.block(id).ok_or("a relations block, held by nothing")?;
        let mut w = rerail_blocks::region::pin_block(&b, "a wave's relations", true)?;
        let b = w.bytes_mut().expect("a write pin");
        set_word::<u32>(b, twin::RL_N_AT, rels.len() as u32);
        set_word::<u32>(b, twin::RL_STRATUM_AT, select.stratum.unwrap_or(rerail_delta_twins::chains::NONE32));
        set_word::<u32>(b, twin::RL_PART_AT, select.part);
        let place = twin::shapes_place(rels.len());
        set_word::<u32>(b, twin::RL_SHAPES_AT, place as u32);
        for (e, r) in rels.iter().enumerate() {
            let kind = if r.docs.is_some() { twin::KIND_DOCS } else { twin::KIND_TRACE };
            let out = r.out.map_or(rerail_delta_twins::chains::NONE32, |o| o as u32);
            let counts = r.counts.map_or(rerail_delta_twins::chains::NONE32, |c| c as u32);
            twin::put_rel(b, e, [r.sym, r.arity as u32, none(r.before), none(r.after), out, kind, none(r.docs), counts]);
        }
        for k in 0..OUTS * groups {
            if let Some(s) = shapes.get(k).or(shapes.last()) {
                set_word::<ShapeW>(b, place + twin::SHAPE_BYTES * k, *s);
            }
        }
    }
    let named = (|| {
        for r in rels {
            for h in [r.before, r.after, r.docs].into_iter().flatten() {
                dir.name(id, h)?;
            }
        }
        dir.freeze(id)
    })();
    match named {
        Ok(()) => Ok(id),
        Err(e) => {
            dir.release(id);
            Err(e)
        }
    }
}

/// The single-file wave of the program whose chain block is `chains` over the documents of the docs block `docs`:
/// its heads' rows (+1, each once) into the K-form relations' δ runs `runs` (in `kform::RELATIONS`' order), every
/// chain and document in each launch (`launches`). A program with a single-file head no K-form relation names is
/// refused. Its ports are the relations a rule derives (`chains::KFORM`, the first eight): `k_shape`, a hint's, is
/// `k0_pass`'s alone, and its runs are left as they are. Its rules' aggregates (R14, S4d) run first, a pass a part:
/// the contexts write each `C`, the bodies each `G`, into scratch traces of the run, each folded (sorted in the
/// operation) before the next pass reads it; all let go at its end, never kept (the document is the grain).
pub fn single_file(ops: &Runner, dir: &mut Directory, chains: &Chains, docs: BlockId, lang: BlockId, runs: &[BlockId; RELATIONS.len()]) -> Result<(), String> {
    let mut to_end = |ops: &Runner, dir: &mut Directory, p: &crate::program::Program, named: &[(&str, BlockId)], _: Select| crate::program::run(ops, dir, p, named, &[]).map(|_| false);
    single_file_with(ops, dir, chains, docs, lang, runs, &mut to_end).map(|_| ())
}

/// How a single-file pass's program runs, given the pass's selection: to its end (`program::run`; false), or a test's
/// case's stopped before a launch (true: its blocks kept, the passes after it not run).
pub type PassRun<'r> = &'r mut dyn FnMut(&Runner, &mut Directory, &crate::program::Program, &[(&str, BlockId)], Select) -> Result<bool, String>;

/// `single_file`, each pass's program run by `run`: whether one stopped (its scratch traces then kept, the case's).
pub fn single_file_with(ops: &Runner, dir: &mut Directory, chains: &Chains, docs: BlockId, lang: BlockId, runs: &[BlockId; RELATIONS.len()], run: PassRun<'_>) -> Result<bool, String> {
    if chains.answer.unported != 0 {
        return Err(format!("the single-file wave: {} chains' heads are no K-form relation", chains.answer.unported));
    }
    let mut scratch: Vec<(Bind, crate::trace::Trace)> = Vec::new();
    let ran = single_parts(ops, dir, chains, docs, lang, &mut scratch, run).and_then(|stopped| {
        if stopped {
            return Ok(true);
        }
        let ports = rerail_delta_twins::chains::KFORM;
        let shapes: Vec<ShapeW> = (0..ports).map(|k| crate::kform::shape(k).encode()).collect::<Result<_, _>>()?;
        let ins: Vec<Bind> = scratch.iter().map(|(b, _)| *b).collect();
        single_pass(ops, dir, chains, docs, lang, &ins, &shapes, &runs[..ports], Select::ALL, run)
    });
    if ran != Ok(true) {
        for (_, mut t) in scratch {
            t.clear(dir);
        }
    }
    ran
}

/// A single-file wave's aggregates' parts (R14, S4d): the contexts' pass, then the bodies', then the ranks' count
/// chains' (S5: the bodies' pass wrote their `K`), each over the documents, its heads' relations (`C`, `G`, `K`) written
/// into scratch traces and folded, each pushed to `scratch` as an input of the passes after it (its after state the
/// fold's layer). A rank's body's own chain is none of them (its form is the rank's: `twin::formed`).
fn single_parts(ops: &Runner, dir: &mut Directory, chains: &Chains, docs: BlockId, lang: BlockId, scratch: &mut Vec<(Bind, crate::trace::Trace)>, run: PassRun<'_>) -> Result<bool, String> {
    use rerail_delta_twins::chains as ch;
    // Each part's heads' relations, by symbol, with their arity: its chains' ends (a `min` or `max` body's, `M(X, x)`,
    // writes its aggregate's `G(X, v)`, S4c).
    let heads: Vec<(u32, u32, usize)> = {
        let l = dir.read("the chain block", &[chains.block])?;
        let chb = l.block(0);
        let mut v: Vec<(u32, u32, usize)> = ch::list(chb, ch::CH_SAGGS_AT)
            .filter(|&x| twin::formed(chb, x))
            .filter_map(|x| twin::step_of(chb, x, u32::MAX).map(|st| (twin::chain_part(chb, x), if twin::windowed(&st) { st.rel - ch::AGG_M + ch::AGG_G } else { st.rel }, st.arity)))
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    for part in [ch::PART_CONTEXT, ch::PART_BODY, ch::PART_RANK] {
        let outs: Vec<(u32, usize)> = heads.iter().filter(|h| h.0 == part).map(|h| (h.1, h.2)).collect();
        if outs.is_empty() {
            continue;
        }
        let mut traces = Vec::new();
        let mut shapes = Vec::new();
        for &(sym, arity) in &outs {
            let shape = scratch_shape(arity);
            let mut t = crate::trace::Trace::new(&shape)?;
            t.set_patterns(chains.block, sym);
            shapes.push(shape.encode()?);
            traces.push(t);
        }
        let blocks: Vec<BlockId> = traces.iter().zip(&shapes).map(|(_, s)| crate::trace::open_runs(dir, s, 1)).collect();
        let mut binds: Vec<Bind> = scratch.iter().map(|(b, _)| *b).collect();
        binds.extend(outs.iter().enumerate().map(|(k, &(sym, arity))| Bind { sym, arity, before: None, after: None, out: Some(k), docs: None, counts: None }));
        let ran = single_pass(ops, dir, chains, docs, lang, &binds, &shapes, &blocks, Select { stratum: None, part }, run);
        if ran == Ok(true) {
            return Ok(true);
        }
        // Each part's rows folded into its trace's layer (sorted in the operation), the next passes' input.
        let mut folded = Ok(());
        for ((t, &(sym, arity)), b) in traces.into_iter().zip(&outs).zip(blocks) {
            let mut t = t;
            let layer = match (&ran, &folded) {
                (Ok(_), Ok(())) => {
                    let empty = !dir.begun(b)
                        || dir
                            .flush_for("a scratch runs block's claims", &[b])
                            .and_then(|()| dir.words::<1>("a scratch runs block's claims", b, rerail_blocks::layer::CLAIMED_AT))
                            .is_ok_and(|[w]| w == 0);
                    if empty {
                        dir.release(b);
                        None
                    } else {
                        match t.consolidate(ops, dir, b, crate::op::Tiling::WHOLE) {
                            Ok(l) => l,
                            Err(e) => {
                                folded = Err(e);
                                None
                            }
                        }
                    }
                }
                _ => {
                    dir.release(b);
                    None
                }
            };
            scratch.push((Bind { sym, arity, before: None, after: layer, out: None, docs: None, counts: None }, t));
        }
        ran?;
        folded?;
    }
    Ok(false)
}

/// A scratch trace's shape (R14, S4d): `arity` columns of 64 bits, sorted in column order.
pub(crate) fn scratch_shape(arity: usize) -> rerail_blocks::layer::Shape {
    rerail_blocks::layer::Shape::run(vec![rerail_blocks::layer::ColType::I64; arity], (0..arity as u16).collect(), None)
}

/// One single-file pass (`MODE_SINGLE`) over the documents of `docs`, its chains `select`'s, over the relations `binds`
/// binds (its outputs' shapes `shapes`), into the runs `runs`, its program run by `run` (true: stopped, its blocks kept).
#[allow(clippy::too_many_arguments)]
fn single_pass(ops: &Runner, dir: &mut Directory, chains: &Chains, docs: BlockId, lang: BlockId, binds: &[Bind], shapes: &[ShapeW], runs: &[BlockId], select: Select, run: PassRun<'_>) -> Result<bool, String> {
    let rels = rels_block(dir, binds, shapes, select)?;
    let groups = runs.len().div_ceil(OUTS).max(1);
    let spare: Vec<BlockId> = (runs.len()..OUTS * groups).map(|_| dir.make(kind::FACTS, 8)).collect();
    let s = Scratch::kept(dir);
    let ran = program(chains.answer.longest, groups, None, Pass::Single, chains.answer.maps != 0, false).and_then(|p| {
        let all: Vec<BlockId> = runs.iter().chain(&spare).copied().collect();
        let named = s.named(chains, docs, lang, rels, &all);
        let named: Vec<(&str, BlockId)> = named.iter().map(|(n, b)| (n.as_str(), *b)).collect();
        run(ops, dir, &p, &named, select)
    });
    if ran == Ok(true) {
        return Ok(true);
    }
    // Its refusal, from the candidates' header (the wave's `WHY`).
    let head = dir.words::<8>("a wave's candidates", s.cands, twin::CD_N_AT);
    s.keep(dir);
    dir.release(rels);
    for b in spare {
        dir.release(b);
    }
    match (ran, head) {
        (Err(_), Ok([w, ..])) if w >> 32 != 0 => Err(format!("the single-file wave refused: {}", twin::WHY[(w >> 32) as usize])),
        (r, _) => r,
    }
}

/// The relations block of a delta's rebuild (R14, S4c; `MODE_BUILD`): each input at its before state on both sides.
pub fn before_rels(dir: &mut Directory, rels: &[Bind], shapes: &[ShapeW], select: Select) -> Result<BlockId, String> {
    let before: Vec<Bind> = rels.iter().map(|b| if b.out.is_none() { Bind { after: b.before, ..*b } } else { *b }).collect();
    rels_block(dir, &before, shapes, select)
}

/// A delta whose chains have `min` or `max` bodies keeps their windows in `cache`, the stage's operator cache (opened:
/// `CacheW::write`), and rebuilds them first from its inputs' before states when the cache did not hold the run's before
/// (R14, S4c; `MODE_BUILD`). A cold run of a bodies' stage whose ranks take the rank form (R14, S5): its rank chains
/// write each rank's `K` beside the stage's outputs, into a scratch trace of the run; then, `K` folded (sorted in the
/// operation), a pass of the count chains (`PART_RANK`) over the inputs and `K`'s layer writes their `G`; `K` let go.
#[allow(clippy::too_many_arguments)]
pub fn cross_file(ops: &Runner, dir: &mut Directory, chains: &Chains, rels: &[Bind], shapes: &[ShapeW], runs: &[BlockId], select: Select, cold: bool, cache: Option<BlockId>) -> Result<crate::contract::Work, String> {
    let ks = if cold && select.part == rerail_delta_twins::chains::PART_BODY { rank_heads(dir, chains, select)? } else { Vec::new() };
    if ks.is_empty() {
        return cross_pass(ops, dir, chains, rels, shapes, runs, select, if cold { Pass::Cold } else { Pass::Delta }, cache);
    }
    let mut traces = Vec::new();
    let (mut binds, mut shapes1, mut runs1) = (rels.to_vec(), shapes.to_vec(), runs.to_vec());
    for &(sym, arity) in &ks {
        let shape = scratch_shape(arity);
        let mut t = crate::trace::Trace::new(&shape)?;
        t.set_patterns(chains.block, sym);
        let sw = shape.encode()?;
        binds.push(Bind { sym, arity, before: None, after: None, out: Some(shapes1.len()), docs: None, counts: None });
        runs1.push(crate::trace::open_runs(dir, &sw, 1));
        shapes1.push(sw);
        traces.push(t);
    }
    let first = cross_pass(ops, dir, chains, &binds, &shapes1, &runs1, select, Pass::Cold, None);
    // Each `K` folded into its trace's layer, the count chains' input.
    let mut folded: Result<Vec<Bind>, String> = Ok(Vec::new());
    for ((t, &(sym, arity)), &b) in traces.iter_mut().zip(&ks).zip(&runs1[runs.len()..]) {
        match (&first, &mut folded) {
            (Ok(_), Ok(v)) => {
                let empty = !dir.begun(b)
                    || dir
                        .flush_for("a rank scratch runs block's claims", &[b])
                        .and_then(|()| dir.words::<1>("a rank scratch runs block's claims", b, rerail_blocks::layer::CLAIMED_AT))
                        .is_ok_and(|[w]| w == 0);
                if empty {
                    dir.release(b);
                    v.push(Bind { sym, arity, before: None, after: None, out: None, docs: None, counts: None });
                } else {
                    match t.consolidate(ops, dir, b, crate::op::Tiling::WHOLE) {
                        Ok(layer) => v.push(Bind { sym, arity, before: None, after: layer, out: None, docs: None, counts: None }),
                        Err(e) => folded = Err(e),
                    }
                }
            }
            _ => dir.release(b),
        }
    }
    let ran = first.and(folded).and_then(|ins| {
        let mut binds: Vec<Bind> = rels.to_vec();
        binds.extend(ins);
        cross_pass(ops, dir, chains, &binds, shapes, runs, Select { part: rerail_delta_twins::chains::PART_RANK, ..select }, Pass::Ranks, None)
    });
    for mut t in traces {
        t.clear(dir);
    }
    ran
}

/// The ranks' `K` (R14, S5) whose rank chains a cold run of `select`'s bodies runs (the rank form's), each its symbol
/// and its arity (its rank chain's head's), once.
fn rank_heads(dir: &mut Directory, chains: &Chains, select: Select) -> Result<Vec<(u32, usize)>, String> {
    use rerail_delta_twins::chains as ch;
    let l = dir.read("the chain block", &[chains.block])?;
    let chb = l.block(0);
    let mut v: Vec<(u32, usize)> = ch::list(chb, ch::CH_AGGS_AT)
        .filter(|&x| twin::wave_of(chb, x) == ch::WAVE_RANK_BODY && twin::formed(chb, x))
        .filter(|&x| select.stratum.is_none_or(|s| word::<u32>(chb, ch::chain_at(chb, x as usize) + 12) == s))
        .filter_map(|x| twin::step_of(chb, x, u32::MAX).map(|st| (st.rel, st.arity)))
        .collect();
    v.sort_unstable();
    v.dedup();
    Ok(v)
}

/// One program of the cross-file wave (`cross_file`'s): its cold run (`Pass::Cold`), a cold run's ranks' count chains
/// after it (`Pass::Ranks`: its work kept), or its delta.
#[allow(clippy::too_many_arguments)]
fn cross_pass(ops: &Runner, dir: &mut Directory, chains: &Chains, rels: &[Bind], shapes: &[ShapeW], runs: &[BlockId], select: Select, pass: Pass, cache: Option<BlockId>) -> Result<crate::contract::Work, String> {
    let cold = pass != Pass::Delta;
    let lang = crate::intern::language(ops, dir)?;
    let fix = fix_group(shapes)?;
    let rels_id = rels_block(dir, rels, shapes, select)?;
    let derives = !cold && cache.is_some();
    let rels0 = if derives { Some(before_rels(dir, rels, shapes, select)?) } else { None };
    let docs = crate::k0::empty_docs(dir)?;
    let s = Scratch::kept(dir);
    let cands = s.cands;
    // Each group's outputs: the run's, then a facts block of none's for the slots past them.
    let groups = shapes.len().div_ceil(OUTS).max(1);
    let spare: Vec<BlockId> = (runs.len()..OUTS * groups).map(|_| dir.make(kind::FACTS, 8)).collect();
    let ran = program(chains.answer.longest, groups, fix, pass, chains.answer.maps != 0, derives).and_then(|p| {
        let all: Vec<BlockId> = runs.iter().chain(&spare).copied().collect();
        let mut named = s.named(chains, docs, lang, rels_id, &all);
        if let (Some(c), Some(r0)) = (cache, rels0) {
            named.retain(|(n, _)| n != "cache");
            named.extend([("cache".to_string(), c), ("rels0".to_string(), r0)]);
        }
        let named: Vec<(&str, BlockId)> = named.iter().map(|(n, b)| (n.as_str(), *b)).collect();
        crate::program::run(ops, dir, &p, &named, &[])
    });
    // The candidates' header, the host's one read after the run: its refusal, and the run's work.
    let head = dir.words::<8>("a wave's candidates", cands, twin::CD_N_AT);
    s.keep(dir);
    for b in [rels_id, docs].into_iter().chain(rels0).chain(spare) {
        dir.release(b);
    }
    match (ran, head) {
        (Err(_), Ok([w, ..])) if w >> 32 != 0 => Err(format!("the cross-file wave refused: {}", twin::WHY[(w >> 32) as usize])),
        (Err(e), _) => Err(e),
        (Ok(_), Ok([_, read, probes, written, _, _, _, scanned])) => {
            let excess = if scanned > 0 { vec![(crate::contract::SCANNED, scanned)] } else { Vec::new() };
            Ok(crate::contract::Work { rows_read: read, probes, rows_written: written, excess })
        }
        (Ok(_), Err(e)) => Err(e),
    }
}

/// The operations a wave's program calls, and their declarations to UglyCL (made once).
fn wave_ops() -> (&'static [&'static Signature], &'static crate::program::Declarations) {
    static SIGS: [&Signature; 10] = [&SEED, &SOURCE, &JOIN, &SEMI, &FILTER, &MAP, &crate::intern::INTERN_MADE, &HEAD, &RETRACT, &GATE];
    static DECL: std::sync::OnceLock<crate::program::Declarations> = std::sync::OnceLock::new();
    (&SIGS, DECL.get_or_init(|| crate::program::declarations(&SIGS)))
}

/// What a wave's program runs: the single-file wave's pass over documents; the cross-file wave's cold run; or its
/// delta (its terms, its candidates rechecked and retracted), with its rounds where it has a recursive component.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pass {
    Single,
    Cold,
    /// A cold run's second program (R14, S5): its ranks' count chains, its work kept.
    Ranks,
    Delta,
}

/// A wave's program's shape: its longest chain, its groups of outputs, its component's group, its pass, whether its
/// chains have map steps and whether they have seeded body chains (a delta's rederive pass).
type Shape = (u32, usize, Option<u32>, Pass, bool, bool);

thread_local! {
    /// Each wave's program made, by its shape.
    static PROGRAMS: std::cell::RefCell<std::collections::HashMap<Shape, Rc<crate::program::Program>>> = Default::default();
}

/// A wave's program (UglyCL, decision 0731; the *Δwave on UglyCL* page), made once for each shape (`text`) and
/// checked against the wave's operations.
pub fn program(longest: u32, groups: usize, fix: Option<u32>, pass: Pass, maps: bool, derives: bool) -> Result<Rc<crate::program::Program>, String> {
    let key = (longest, groups, fix, pass, maps, derives);
    if let Some(p) = PROGRAMS.with(|m| m.borrow().get(&key).cloned()) {
        return Ok(p);
    }
    let (sigs, decl) = wave_ops();
    let p = Rc::new(crate::program::Program::new(&text(longest, groups, fix, pass, maps, derives), "wave", sigs, decl).map_err(|e| format!("the wave's program: {e}"))?);
    PROGRAMS.with(|m| m.borrow_mut().insert(key, Rc::clone(&p)));
    Ok(p)
}

/// One call of `sig`, each slot passed the program's parameter named in `slots` (the slots' order), each params field
/// its value.
fn call(out: &mut String, indent: usize, sig: &Signature, slots: &[&str], params: &[(&str, String)]) {
    assert_eq!(slots.len(), sig.slots.len(), "{}: a parameter for each slot", sig.name);
    out.push_str(&" ".repeat(indent));
    out.push('(');
    out.push_str(sig.name);
    for (spec, p) in sig.slots.iter().zip(slots) {
        out.push_str(&format!(" #:{} {p}", spec.name));
    }
    for (f, v) in params {
        out.push_str(&format!(" #:{f} {v}"));
    }
    out.push_str(")\n");
}

/// A wave's program text. A pass: a seed of its mode, then for each position before the longest chain's end each
/// frame operator once (`source` opening the next frame), the frames swapped after each position; at that end
/// `filter` once more (the last chains' ends into the ends frame); then `head` once a group of outputs over the ends
/// frame; the frame operators read the runs of the component's group `fix` (a round's rows; group 0's when the run
/// has no rounds). The single-file wave is one pass over its documents. The cross-file wave is a cold run's chains or
/// a delta's terms (its first pass), a delta's rechecks and retractions, then, with a recursive component in group
/// `fix`, its rounds (Δfix): a loop the device ends (the word `more`, which each `gate` writes), at most
/// `MAX_ROUNDS` and one more, its last the gate's refusal past the depth limit. A program whose chains have map steps
/// (`maps`) runs `map` at each position after the other frame operators, then `intern_made` over the texts it made.
/// A delta whose chains have seeded body chains (`derives`: `min` or `max` aggregates, R14 S4c) keeps their windows in
/// its stage's cache: it runs their rebuild first (`MODE_BUILD`, over `rels0`, the inputs' before states: nothing when
/// the cache held the run's before), and its rederive pass after its rechecks (those chains over its rederive
/// candidates, each group built again). A cold run's ranks' count chains (`Pass::Ranks`, R14 S5) are a cold run's pass
/// of their own, its work kept (`open` 2).
pub fn text(longest: u32, groups: usize, fix: Option<u32>, run: Pass, maps: bool, derives: bool) -> String {
    let cold = matches!(run, Pass::Cold | Pass::Ranks);
    let runs = |g: usize| -> Vec<String> { (0..OUTS).map(|k| format!("r{g}-{k}")).collect() };
    let mut params: Vec<String> = ["chains", "memo", "docs", "lang", "f0", "f1", "ends", "set", "rels", "cands", "map", "pick", "vals", "texts", "atoms", "cache"].map(String::from).into();
    let build = derives && run == Pass::Delta;
    if build {
        params.push("rels0".into());
    }
    params.extend((0..groups).flat_map(runs));
    let mut t = format!("(define (wave {})\n", params.join(" "));
    if fix.is_some() {
        t.push_str("  (word more uint32_t #:init 1)\n");
    }
    let wave = |p: u32, open: u32, mode: u32, group: u32| -> Vec<(&'static str, String)> {
        vec![("p", p.to_string()), ("open", open.to_string()), ("mode", mode.to_string()), ("group", group.to_string())]
    };
    // `positions`, as text: its relations block `rels` (a rebuild's, `rels0`), its seed's `open` (1: the run's first
    // pass; 2: a pass after a rebuild, the run's work kept).
    let pass = |t: &mut String, indent: usize, mode: u32, first: Option<Option<u32>>, rels: &str, open1: u32| {
        let (open, group) = match first {
            Some(g) => (open1, g.map_or(0, |g| g + 1)),
            None => (0, 0),
        };
        call(t, indent, &SEED, &["chains", "docs", "f0", "cands", "ends", "pick", "vals", "texts", "cache"], &wave(0, open, mode, group));
        let g = fix.unwrap_or(0) as usize;
        let rg = runs(g);
        let frame = |t: &mut String, sig: &Signature, fin: &str, fout: &str, p: u32, open: bool| {
            let mut slots: Vec<&str> = vec!["chains", fin, "docs", "lang", fout, rels, "cands", "ends"];
            slots.extend(rg.iter().map(String::as_str));
            slots.extend(["map", "memo", "vals"]);
            if core::ptr::eq(sig, &MAP) {
                slots.extend(["texts", "atoms"]);
            }
            call(t, indent, sig, &slots, &wave(p, u32::from(open), mode, g as u32));
        };
        let (mut fin, mut fout) = ("f0", "f1");
        for p in 0..longest {
            for (k, sig) in [&SOURCE, &JOIN, &SEMI, &FILTER].into_iter().enumerate() {
                frame(t, sig, fin, fout, p, k == 0);
            }
            if maps {
                frame(t, &MAP, fin, fout, p, false);
                call(t, indent, &crate::intern::INTERN_MADE, &["vals", "texts", "atoms"], &[]);
            }
            core::mem::swap(&mut fin, &mut fout);
        }
        // At the longest chain's end every tuple left is an end.
        frame(t, &FILTER, fin, fout, longest, true);
        for h in 0..groups {
            let rh = runs(h);
            let mut slots: Vec<&str> = vec!["chains", "ends", "docs", "lang", "set"];
            slots.extend(rh.iter().map(String::as_str));
            slots.extend([rels, "cands", "map", "vals", "cache"]);
            call(t, indent, &HEAD, &slots, &wave(longest, 0, mode, h as u32));
        }
    };
    let gate = |t: &mut String, indent: usize, g: u32, mode: u32| {
        let rg = runs(g as usize);
        let mut slots: Vec<&str> = vec!["rels", "cands"];
        slots.extend(rg.iter().map(String::as_str));
        slots.extend(["pick", "more"]);
        call(t, indent, &GATE, &slots, &[("mode", mode.to_string()), ("group", g.to_string()), ("more_at", "(at more)".into())]);
    };
    let retract = |t: &mut String, indent: usize, g: u32, mode: u32| {
        let rg = runs(g as usize);
        let mut slots: Vec<&str> = vec!["rels", "cands"];
        slots.extend(rg.iter().map(String::as_str));
        slots.push("map");
        call(t, indent, &RETRACT, &slots, &wave(0, 0, mode, g));
    };
    if run == Pass::Single {
        pass(&mut t, 2, twin::MODE_SINGLE, Some(None), "rels", 1);
        t.push_str(")\n");
        return t;
    }
    // A delta that keeps windows: their rebuild first, over the before states (nothing when its cache held them).
    if build {
        pass(&mut t, 2, twin::MODE_BUILD, Some(None), "rels0", 1);
    }
    pass(&mut t, 2, if cold { twin::MODE_COLD } else { twin::MODE_TERMS }, Some(fix), "rels", if build || run == Pass::Ranks { 2 } else { 1 });
    if !cold {
        // A delta's candidates rechecked (a run of rounds picks those outside its component first), then retracted.
        if let Some(g) = fix {
            gate(&mut t, 2, g, twin::MODE_RECHECK);
        }
        pass(&mut t, 2, twin::MODE_RECHECK, None, "rels", 0);
        for g in 0..groups {
            retract(&mut t, 2, g as u32, twin::MODE_RECHECK);
        }
        if build {
            pass(&mut t, 2, twin::MODE_REDERIVE, None, "rels", 0);
        }
    }
    if let Some(g) = fix {
        // Each round past the first pass (0364's removal by levels, then the adds): its start (the level it decides,
        // the phase), its check and its settling, its terms' start, its terms.
        t.push_str(&format!("  (loop #:most {} #:until (= more 0)\n", twin::MAX_ROUNDS + 1));
        gate(&mut t, 4, g, twin::MODE_LEVEL);
        pass(&mut t, 4, twin::MODE_LEVEL, None, "rels", 0);
        retract(&mut t, 4, g, twin::MODE_LEVEL);
        gate(&mut t, 4, g, twin::MODE_TERMS);
        pass(&mut t, 4, twin::MODE_TERMS, None, "rels", 0);
        t.push_str("  )\n");
    }
    t.push_str(")\n");
    t
}

/// The group of a run's recursive component: the group of its outputs whose shapes keep a level column (0364), all in
/// one (a round's frame operators read one group's runs); `None` when it has none.
fn fix_group(shapes: &[ShapeW]) -> Result<Option<u32>, String> {
    let groups: std::collections::BTreeSet<usize> = shapes.iter().enumerate().filter(|(_, s)| s.level_col().is_some()).map(|(k, _)| k / OUTS).collect();
    match groups.len() {
        0 => Ok(None),
        1 => Ok(groups.first().map(|&g| g as u32)),
        _ => Err(format!("a recursive component's outputs in {} groups of {OUTS}: its rounds read one group's runs", groups.len())),
    }
}

/// A program's single-file wave as a file-grain operator's reader (`l1::Reader`): its chain block and the language's
/// table. It keeps no sizes: its runs' room is its documents' nodes and the kept rows (`l1`'s bound).
pub struct Wave {
    pub chains: Chains,
    pub lang: BlockId,
}

impl crate::l1::Reader for Wave {
    type Cache = ();
    const SIZES: bool = false;
    const OP: &'static str = "Wave";

    fn pass(&self, cx: &mut crate::contract::Cx<'_>, _atoms: BlockId, docs: &crate::k0::DocsIn, _gone: &crate::drop::Parts, runs: &[BlockId; RELATIONS.len()], _cache: Option<BlockId>) -> Result<(), String> {
        if docs.is_empty() {
            return Ok(());
        }
        single_file(cx.ops, cx.dir, &self.chains, docs.first, self.lang, runs)
    }
}

/// A cross-file wave's cache body (R14, S4c): its `min` and `max` bodies' windows (`rerail_delta_twins::window`), read
/// by its head alone; none for a wave with no such body.
pub struct Windows;

impl crate::contract::CacheBody for Windows {
    type Read<'a> = &'a [u8];
    fn read(bytes: &[u8]) -> &[u8] {
        bytes
    }
    /// Its header's facts, then its windows' (their tables' layout their claims' order's).
    fn facts(bytes: &[u8]) -> Vec<Vec<i64>> {
        let mut out = vec![crate::cache::header_facts(bytes)];
        out.extend(rerail_delta_twins::window::facts(bytes));
        out
    }
}

/// A program's cross-file wave as a delta operator over the port set `P`: its chain block, and each port's relation by
/// its name's symbol (`ins` the input ports', `outs` the output ports'); `docs`, the input port that is the document
/// set (`doc(d, path, module)`, its module read where the blobs' rows place its symbols); `counts[k]`, a counted output
/// `k`'s counts (an output port of its own, of its columns and a count, in its group of `OUTS`). Its work is all
/// operations (it reads no state on the host): a cold run is its cold chains over every input's state; a delta is its
/// terms over each input's change, a counted head's counts settled, a set head's lost rows rechecked over the after
/// side and retracted (0328).
pub struct Cross<P> {
    pub chains: Chains,
    pub ins: Vec<u32>,
    pub outs: Vec<u32>,
    pub docs: Option<usize>,
    pub counts: Vec<Option<usize>>,
    /// The chains it runs: a stratum's (Δphase: a wave a stratum, in `k_order`; `None`, every chain's), and a part of it
    /// (R14, S4: an aggregate's parts are stages of their own before their rule's).
    pub select: Select,
    pub ports: core::marker::PhantomData<fn() -> P>,
}

/// A program's planning at a step's end, for the next (the *Priced Chain Orders* page; decided 2026-12-04: plan after
/// the wave, whose probes read the before states too): its lines' measures folded and those due listed
/// (`chains::plan_lines`), each listed line priced and put in its cheapest order and the patterns' table rebuilt
/// (`chains::plan_order`), over `rels`, each relation the program's waves read or write (its symbol, arity, and its
/// heads before and after the step). The relations to fold whole, by symbol: those a pattern of the table finds a
/// member of their state no index answers it by, so the next step's line probes none by a scan.
pub fn plan_step(ops: &Runner, dir: &mut Directory, chains: &Chains, rels: &[(u32, usize, Option<BlockId>, Option<BlockId>)]) -> Result<Vec<u32>, String> {
    use rerail_delta_twins::chains as ch;
    let binds: Vec<Bind> = rels.iter().map(|&(sym, arity, before, after)| Bind { sym, arity, before, after, out: None, docs: None, counts: None }).collect();
    let id = rels_block(dir, &binds, &[], crate::wave::Select::ALL)?;
    let ran = crate::chains::plan_lines(ops, dir, chains, id, false).and_then(|()| crate::chains::plan_order(ops, dir, chains, id, 0, true));
    dir.release(id);
    ran?;
    let l = dir.read("the fold list", &[chains.block, chains.memo])?;
    let (b, memo) = (l.block(0), l.block(1));
    let at = ch::memo_folds_at(ch::answer(b).chains as usize);
    Ok((0..word::<u32>(memo, ch::MH_FOLDS_AT) as usize).map(|i| word::<u32>(memo, at + 4 * i)).collect())
}

impl<P: crate::contract::PortSet> Cross<P> {
    /// Input port `p` bound between `before` and `after`.
    fn input(&self, cx: &crate::contract::Cx<'_>, p: usize, before: Option<BlockId>, after: Option<BlockId>) -> Bind {
        let ports = crate::contract::DeltaOp::ports(self);
        let shape = &ports.ins[p].shape;
        Bind { sym: self.ins[p], arity: shape.columns.len(), before, after, out: None, docs: (self.docs == Some(p)).then(|| cx.blobs.head()).flatten(), counts: None }
    }

    /// The outputs bound after the inputs, each from its kept state, and their shapes.
    fn outputs(&self, kept: impl Fn(usize) -> Option<BlockId>) -> Result<(Vec<Bind>, Vec<ShapeW>), String> {
        let ports = crate::contract::DeltaOp::ports(self);
        let mut binds = Vec::new();
        let mut shapes = Vec::new();
        for (k, port) in ports.outs.iter().enumerate() {
            let counts = self.counts.get(k).copied().flatten().map(|c| P::INS + c);
            binds.push(Bind { sym: self.outs[k], arity: port.shape.columns.len(), before: kept(k), after: None, out: Some(k), docs: None, counts });
            shapes.push(port.shape.encode()?);
        }
        Ok((binds, shapes))
    }
}

impl<P: crate::contract::PortSet> crate::contract::DeltaOp for Cross<P> {
    type Ports = P;
    type Cache = Windows;
    const READS_STATES: bool = false;

    /// Its traces' patterns: its chain block's table, each port's relation by its symbol (the document set's port its
    /// own shape: its columns are not the rule's). Each fold of a trace builds the orders its lines probe it by.
    fn patterns(&self) -> Option<crate::contract::Patterns> {
        let ins = self.ins.iter().enumerate().map(|(k, &s)| (self.docs != Some(k)).then_some(s)).collect();
        Some(crate::contract::Patterns { table: self.chains.block, ins, outs: self.outs.iter().map(|&s| Some(s)).collect() })
    }

    fn delta(
        &self,
        cx: &mut crate::contract::Cx<'_>,
        ins: &crate::contract::In<'_, P>,
        _: Option<&rerail_blocks::bistate::Bistate<rerail_blocks::relation::View<'_>>>,
        cache: &mut crate::contract::CacheW<Windows>,
        out: &mut crate::contract::Out<P>,
        _: &mut crate::contract::Asks<P>,
    ) -> Result<crate::contract::Work, String> {
        if ins.is_identity() {
            return Ok(crate::contract::Work::default());
        }
        let mut binds: Vec<Bind> = (0..P::INS).map(|p| {
            let (b, a) = ins.heads(crate::contract::PortIn::new(p));
            self.input(cx, p, b, a)
        }).collect();
        let (outs, shapes) = self.outputs(|k| out.kept(crate::contract::PortOut::new(k)))?;
        binds.extend(outs);
        let runs: Vec<BlockId> = (0..P::OUTS).map(|k| out.block(crate::contract::PortOut::new(k))).collect();
        // `min` and `max` bodies' windows: the stage's cache (R14, S4c), opened.
        let cache = if self.chains.answer.derives != 0 { Some(cache.write(cx)?) } else { None };
        cross_file(cx.ops, cx.dir, &self.chains, &binds, &shapes, &runs, self.select, false, cache)
    }

    fn run(&self, cx: &mut crate::contract::Cx<'_>, ins: &crate::contract::At<'_, P>, out: &mut crate::contract::Out<P>) -> Result<(), String> {
        let mut binds: Vec<Bind> = (0..P::INS).map(|p| self.input(cx, p, None, ins.head(crate::contract::PortIn::new(p)))).collect();
        let (outs, shapes) = self.outputs(|_| None)?;
        binds.extend(outs);
        let runs: Vec<BlockId> = (0..P::OUTS).map(|k| out.block(crate::contract::PortOut::new(k))).collect();
        cross_file(cx.ops, cx.dir, &self.chains, &binds, &shapes, &runs, self.select, true, None).map(|_| ())
    }
}

/// A frame's tuples, read where it lies (tests).
pub fn frame_tuples(bytes: &[u8]) -> usize {
    word::<u32>(bytes, twin::FR_N_AT) as usize
}

#[cfg(test)]
#[path = "wave_tests.rs"]
mod tests;
