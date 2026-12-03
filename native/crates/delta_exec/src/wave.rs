//! The waves on the host (the join phase's build, J2 and J3): the operators' signatures, their twins registered as
//! references (`rerail_delta_twins::wave`), and the calls that run a program's chains: the single-file wave over
//! documents into the K-form relations' δ runs, and the cross-file wave over the relations a run binds (a cold run, or
//! a delta: its terms, then its candidates rechecked and retracted). The host binds the blocks and queues the
//! launches; it reads nothing between them, and after them only the run's work (P1's counters) and its refusal.

use crate::chains::Chains;
use crate::dir::{BlockId, Directory};
use crate::kform::RELATIONS;
use crate::op::{Across, Bound, Found, Independence, Inside, Output, Over, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table, set_word, word};
use rerail_blocks::layer::{Runs, ShapeW};
use rerail_delta_twins::Params;
use rerail_delta_twins::wave::{self as twin, OUTS, WaveP};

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
/// `head`: `count` (its candidates; a recheck's mark), `size` (the set's table, grown to them), `claim` (each row into
/// the set, a counted row's signs summed), `settle` (a counted row's count before; the gain rule), `scan` (each
/// output's places claimed in its runs, the counts' and the lost rows' among the candidates, grown to them), `write`.
static HEAD_PHASES: [Phase; 6] = [
    ph("count", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("size", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    ph("claim", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("settle", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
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
pub static GATE: Signature = Signature::of(&crate::op::interfaces::WAVE_GATE, ParamsLayout::of::<WaveP>(), &GATE_PHASES, Independence::Along("rounds: one item"), gate_facts);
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
    let [read, probes, written] = twin::work_of(bytes);
    let mut h = vec![twin::cands_len(bytes) as i64, i64::from(word::<u32>(bytes, twin::CD_WHY_AT)), read as i64, probes as i64, written as i64];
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

/// `seed`'s written slots: its frame in order, the ends frame, the candidates' header.
pub fn seed_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::S_CANDS => vec![cands_head(bytes)],
        _ => frame_rows(bytes, true, false),
    }
}

/// A frame operator's written slots, by their words: the input's tags (its counts and places, the scan's, in the
/// frame's order), the output's and the ends' tuples as sets, the candidates' header (the run's work).
pub fn frame_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::F_CANDS => vec![cands_head(bytes)],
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
        _ => runs_rows(bytes),
    }
}

/// `gate`'s: the candidates' header (the rounds' words), and the pick list as a set (its order the device's race).
pub fn gate_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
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

/// The params of a launch at position `p`, the first to write its frame when `open`, of `mode`, writing output group
/// `group`.
pub fn params_of(p: u32, open: bool, mode: u32, group: u32) -> [u8; WaveP::SIZE] {
    let mut b = [0u8; WaveP::SIZE];
    WaveP { p, open: u32::from(open), mode, group }.write(&mut b);
    b
}

/// One launch of a wave: its operation, its slots and its params.
pub struct Launch {
    pub sig: &'static Signature,
    pub slots: Vec<BlockId>,
    pub params: [u8; WaveP::SIZE],
}

/// The blocks a wave runs over: the chain block, the docs block (the cross-file wave's: one of none), the language's
/// table, its two frames and its ends frame, the head's set, the relations bound, the candidates, the outputs' δ
/// runs (`OUTS` a group), and the recursive component's map.
pub struct Blocks {
    pub chains: BlockId,
    pub docs: BlockId,
    pub lang: BlockId,
    pub frames: [BlockId; 2],
    pub ends: BlockId,
    pub set: BlockId,
    pub rels: BlockId,
    pub cands: BlockId,
    pub runs: Vec<BlockId>,
    pub map: BlockId,
    pub pick: BlockId,
}

impl Blocks {
    /// Output group `g`'s runs slots.
    fn group(&self, g: usize) -> impl Iterator<Item = BlockId> + '_ {
        self.runs[OUTS * g..OUTS * (g + 1)].iter().copied()
    }

    fn groups(&self) -> usize {
        self.runs.len() / OUTS
    }
}

/// How a seed starts its pass: the run's first (`First`, its rounds' too when `Some` the component's group), or a
/// later pass of the run (a round past the first, the rechecks).
#[derive(Clone, Copy)]
enum Pass {
    First(Option<u32>),
    Later,
}

/// A seed of `mode`, then for each position before the longest chain's end each frame operator once (`source` opening
/// the next frame), the frames swapped after each position; at that end `filter` once more (the last chains' ends into
/// the ends frame); then `head` once a group of outputs over the ends frame. The frame operators read the runs of the
/// component's group `fix` (a round's rows; group 0's when the run has no rounds).
fn positions(on: &Blocks, longest: u32, mode: u32, pass: Pass, fix: Option<u32>, l: &mut Vec<Launch>) {
    let (open, group) = match pass {
        Pass::First(g) => (true, g.map_or(0, |g| g + 1)),
        Pass::Later => (false, 0),
    };
    l.push(Launch { sig: &SEED, slots: vec![on.chains, on.docs, on.frames[0], on.cands, on.ends, on.pick], params: params_of(0, open, mode, group) });
    let (mut fin, mut fout) = (on.frames[0], on.frames[1]);
    let g = fix.unwrap_or(0);
    let frame = |sig, fin, fout, p, open| Launch {
        sig,
        slots: [on.chains, fin, on.docs, on.lang, fout, on.rels, on.cands, on.ends].into_iter().chain(on.group(g as usize)).chain([on.map]).collect(),
        params: params_of(p, open, mode, g),
    };
    for p in 0..longest {
        for (k, sig) in [&SOURCE, &JOIN, &SEMI, &FILTER].into_iter().enumerate() {
            l.push(frame(sig, fin, fout, p, k == 0));
        }
        core::mem::swap(&mut fin, &mut fout);
    }
    // At the longest chain's end every tuple left is an end.
    l.push(frame(&FILTER, fin, fout, longest, true));
    for g in 0..on.groups() {
        let slots = [on.chains, on.ends, on.docs, on.lang, on.set].into_iter().chain(on.group(g)).chain([on.rels, on.cands, on.map]).collect();
        l.push(Launch { sig: &HEAD, slots, params: params_of(longest, false, mode, g as u32) });
    }
}

/// Δfix's finisher over the component's group `g` (`gate`): a round's start (`MODE_LEVEL`), or its terms'
/// (`MODE_TERMS`).
fn gate(on: &Blocks, g: u32, mode: u32, l: &mut Vec<Launch>) {
    let slots = [on.rels, on.cands].into_iter().chain(on.group(g as usize)).chain([on.pick]).collect();
    l.push(Launch { sig: &GATE, slots, params: params_of(0, false, mode, g) });
}

/// `retract` over output group `g`: 0328's candidates no recheck derived (`MODE_RECHECK`), or a round's settled
/// (`MODE_LEVEL`).
fn retract(on: &Blocks, g: u32, mode: u32, l: &mut Vec<Launch>) {
    let slots = [on.rels, on.cands].into_iter().chain(on.group(g as usize)).chain([on.map]).collect();
    l.push(Launch { sig: &RETRACT, slots, params: params_of(0, false, mode, g) });
}

/// The single-file wave's launches, in order, for a program whose longest chain has `longest` steps.
pub fn launches(on: &Blocks, longest: u32) -> Vec<Launch> {
    let mut l = Vec::new();
    positions(on, longest, twin::MODE_SINGLE, Pass::First(None), None, &mut l);
    l
}

/// The rounds a batch queues (Δfix, the *Δfix by Levels* page's revision 3: the siblings' 32 rounds a launch): the host
/// reads one word after each batch, only to queue the next.
pub const ROUNDS: u32 = 32;
/// The batches a run may take: its rounds past them are refused.
pub const BATCHES: u32 = 64;

/// The cross-file wave's launches: a cold run's (its cold chains), or a delta's (its terms, then its candidates'
/// recheck chains, and `retract` once a group of outputs). With a recursive component (`fix`, its group) they are its
/// first pass, then a batch of rounds.
pub fn cross_launches(on: &Blocks, longest: u32, cold: bool, fix: Option<u32>) -> Vec<Launch> {
    let mut l = Vec::new();
    positions(on, longest, if cold { twin::MODE_COLD } else { twin::MODE_TERMS }, Pass::First(fix), fix, &mut l);
    if !cold {
        rechecks(on, longest, fix, &mut l);
    }
    if let Some(g) = fix {
        for _ in 0..ROUNDS {
            round(on, longest, g, &mut l);
        }
    }
    l
}

/// One round past the first pass (0364's removal by levels, then the adds): its start (`gate`: the level it decides,
/// the phase); its check (the candidates of that level, or the rows gone for now) and their settling (`retract`); its
/// terms' start (`gate`: the source, the rows written since the last); and its terms (each over the component's rows
/// the round's source holds: a removal's rows gone, whose readers are its next candidates; the adds' rows).
fn round(on: &Blocks, longest: u32, g: u32, l: &mut Vec<Launch>) {
    gate(on, g, twin::MODE_LEVEL, l);
    positions(on, longest, twin::MODE_LEVEL, Pass::Later, Some(g), l);
    retract(on, g, twin::MODE_LEVEL, l);
    gate(on, g, twin::MODE_TERMS, l);
    positions(on, longest, twin::MODE_TERMS, Pass::Later, Some(g), l);
}

/// A batch of rounds more (the last batch ended with rounds still to run).
pub fn more_rounds(on: &Blocks, longest: u32, g: u32) -> Vec<Launch> {
    let mut l = Vec::new();
    for _ in 0..ROUNDS {
        round(on, longest, g, &mut l);
    }
    l
}

/// A delta's candidates' recheck chains, and `retract` once a group of outputs: after its first round's terms, which
/// make its candidates.
fn rechecks(on: &Blocks, longest: u32, fix: Option<u32>, l: &mut Vec<Launch>) {
    // A run of rounds picks the candidates outside its component first: its own wait for their level's round.
    if let Some(g) = fix {
        gate(on, g, twin::MODE_RECHECK, l);
    }
    positions(on, longest, twin::MODE_RECHECK, Pass::Later, fix, l);
    for g in 0..on.groups() {
        retract(on, g as u32, twin::MODE_RECHECK, l);
    }
}

/// A wave's scratch blocks, made empty within their reservations: its two frames, its ends frame, the head's set, the
/// candidates and the recursive component's map.
pub struct Scratch {
    pub frames: [BlockId; 2],
    pub ends: BlockId,
    pub set: BlockId,
    pub cands: BlockId,
    pub map: BlockId,
    pub pick: BlockId,
}

impl Scratch {
    pub fn new(dir: &mut Directory) -> Self {
        let [a, b, ends] = [frame_room(); 3].map(|room| dir.make_capped(kind::CONTROL, room, 0, FRAME_RESERVE));
        let set = dir.make_capped(kind::CONTROL, twin::SET_TABLE_AT - BODY_AT + (16 << 10), 0, SET_RESERVE);
        let cands = dir.make_capped(kind::CONTROL, twin::CD_AT - BODY_AT + (16 << 10), 0, CANDS_RESERVE);
        let map = dir.make_capped(kind::CONTROL, 64, 0, SET_RESERVE);
        let pick = dir.make_capped(kind::CONTROL, twin::PK_AT - BODY_AT + 64, 0, CANDS_RESERVE);
        Self { frames: [a, b], ends, set, cands, map, pick }
    }

    fn release(self, dir: &mut Directory) {
        for b in self.frames.into_iter().chain([self.ends, self.set, self.cands, self.map, self.pick]) {
            dir.release(b);
        }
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

/// The relations block binding `rels`, with the shapes of the outputs (`shapes[k]` output `k`'s; the rest of the last
/// group a facts block of none's, never written), each head named by it.
pub fn rels_block(dir: &mut Directory, rels: &[Bind], shapes: &[ShapeW], stratum: Option<u32>) -> Result<BlockId, String> {
    let groups = shapes.len().div_ceil(OUTS).max(1);
    let id = dir.make(kind::CONTROL, twin::rels_bytes(rels.len(), OUTS * groups) - BODY_AT);
    let none = |h: Option<BlockId>| h.map_or(rerail_delta_twins::chains::NONE32, |b| b.0);
    {
        let b = dir.block(id).ok_or("a relations block, held by nothing")?;
        let mut w = rerail_blocks::region::pin_block(&b, "a wave's relations", true)?;
        let b = w.bytes_mut().expect("a write pin");
        set_word::<u32>(b, twin::RL_N_AT, rels.len() as u32);
        set_word::<u32>(b, twin::RL_STRATUM_AT, stratum.unwrap_or(rerail_delta_twins::chains::NONE32));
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
/// refused.
pub fn single_file(ops: &Runner, dir: &mut Directory, chains: &Chains, docs: BlockId, lang: BlockId, runs: &[BlockId; RELATIONS.len()]) -> Result<(), String> {
    if chains.answer.unported != 0 {
        return Err(format!("the single-file wave: {} chains' heads are no K-form relation", chains.answer.unported));
    }
    let shapes: Vec<ShapeW> = (0..RELATIONS.len()).map(|k| crate::kform::shape(k).encode()).collect::<Result<_, _>>()?;
    let rels = rels_block(dir, &[], &shapes, None)?;
    let s = Scratch::new(dir);
    let on = Blocks { chains: chains.block, docs, lang, frames: s.frames, ends: s.ends, set: s.set, rels, cands: s.cands, runs: runs.to_vec(), map: s.map, pick: s.pick };
    let ran = launches(&on, chains.answer.longest).into_iter().try_for_each(|l| ops.run(dir, l.sig, &l.slots, &l.params, Tiling::WHOLE));
    s.release(dir);
    dir.release(rels);
    ran
}

/// The cross-file wave of the program whose chain block is `chains` over the relations `rels` binds (each output's
/// shape in `shapes`, its runs in `runs`), its chains of stratum `stratum` alone (`None`: every chain): a cold run (`cold`: its outputs' rows from ∅, each +1 once), or a delta
/// (each output's change from its before state). Its work is the operators' count of it (P1's counters: the rows its
/// steps read, its probes, the rows it wrote). A refusal names why (the wave's `WHY`).
#[allow(clippy::too_many_arguments)]
pub fn cross_file(ops: &Runner, dir: &mut Directory, chains: &Chains, rels: &[Bind], shapes: &[ShapeW], runs: &[BlockId], stratum: Option<u32>, cold: bool) -> Result<crate::contract::Work, String> {
    let lang = crate::intern::language(ops, dir)?;
    let fix = fix_group(shapes)?;
    let rels_id = rels_block(dir, rels, shapes, stratum)?;
    let docs = crate::k0::empty_docs(dir)?;
    let s = Scratch::new(dir);
    let cands = s.cands;
    // Each group's outputs: the run's, then a facts block of none's for the slots past them.
    let groups = shapes.len().div_ceil(OUTS).max(1);
    let spare: Vec<BlockId> = (runs.len()..OUTS * groups).map(|_| dir.make(kind::FACTS, 8)).collect();
    let on = Blocks { chains: chains.block, docs, lang, frames: s.frames, ends: s.ends, set: s.set, rels: rels_id, cands, runs: runs.iter().copied().chain(spare.iter().copied()).collect(), map: s.map, pick: s.pick };
    let longest = chains.answer.longest;
    let queue = |dir: &mut Directory, l: Vec<Launch>| l.into_iter().try_for_each(|l| ops.run(dir, l.sig, &l.slots, &l.params, Tiling::WHOLE));
    // The candidates' header, the host's one read after a batch of launches: their count and refusal, the run's work,
    // and its rounds' end. A recursive component's rounds (Δfix's adds) run in batches, the next queued only while
    // rounds are left.
    let mut head = Err(String::new());
    let ran = (|| {
        queue(dir, cross_launches(&on, longest, cold, fix))?;
        let mut batches = 1;
        loop {
            head = dir.words::<5>("a wave's candidates", cands, twin::CD_N_AT);
            let done = head.as_ref().map_or(true, |w| (w[4] >> 32) as u32 != 0);
            let Some(g) = fix.filter(|_| !done) else { return Ok(()) };
            if batches == BATCHES {
                return Err(format!("Δfix's rounds ran past {} (a batch's {ROUNDS} rounds, {BATCHES} batches)", ROUNDS * BATCHES));
            }
            queue(dir, more_rounds(&on, longest, g))?;
            batches += 1;
        }
    })();
    if ran.is_err() {
        // A launch that refused: the header says why.
        head = dir.words::<5>("a wave's candidates", cands, twin::CD_N_AT);
    }
    s.release(dir);
    for b in [rels_id, docs].into_iter().chain(spare) {
        dir.release(b);
    }
    match (ran, head) {
        (Err(_), Ok([w, ..])) if w >> 32 != 0 => Err(format!("the cross-file wave refused: {}", twin::WHY[(w >> 32) as usize])),
        (Err(e), _) => Err(e),
        (Ok(()), Ok([_, read, probes, written, _])) => Ok(crate::contract::Work { rows_read: read, probes, rows_written: written, excess: Vec::new() }),
        (Ok(()), Err(e)) => Err(e),
    }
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
    /// The stratum whose chains it runs (Δphase: a wave a stratum, in `k_order`); `None`, every chain.
    pub stratum: Option<u32>,
    pub ports: core::marker::PhantomData<fn() -> P>,
}

impl<P: crate::contract::PortSet> Cross<P> {
    /// Input port `p` bound between `before` and `after`.
    fn input(&self, cx: &crate::contract::Cx<'_>, p: usize, before: Option<BlockId>, after: Option<BlockId>) -> Bind {
        let shape = &P::ports().ins[p].shape;
        Bind { sym: self.ins[p], arity: shape.columns.len(), before, after, out: None, docs: (self.docs == Some(p)).then(|| cx.blobs.head()).flatten(), counts: None }
    }

    /// The outputs bound after the inputs, each from its kept state, and their shapes.
    fn outputs(&self, kept: impl Fn(usize) -> Option<BlockId>) -> Result<(Vec<Bind>, Vec<ShapeW>), String> {
        let ports = P::ports();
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
    type Cache = ();
    const READS_STATES: bool = false;

    fn delta(
        &self,
        cx: &mut crate::contract::Cx<'_>,
        ins: &crate::contract::In<'_, P>,
        _: Option<&rerail_blocks::bistate::Bistate<rerail_blocks::relation::View<'_>>>,
        _: &mut crate::contract::CacheW<()>,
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
        cross_file(cx.ops, cx.dir, &self.chains, &binds, &shapes, &runs, self.stratum, false)
    }

    fn run(&self, cx: &mut crate::contract::Cx<'_>, ins: &crate::contract::At<'_, P>, out: &mut crate::contract::Out<P>) -> Result<(), String> {
        let mut binds: Vec<Bind> = (0..P::INS).map(|p| self.input(cx, p, None, ins.head(crate::contract::PortIn::new(p)))).collect();
        let (outs, shapes) = self.outputs(|_| None)?;
        binds.extend(outs);
        let runs: Vec<BlockId> = (0..P::OUTS).map(|k| out.block(crate::contract::PortOut::new(k))).collect();
        cross_file(cx.ops, cx.dir, &self.chains, &binds, &shapes, &runs, self.stratum, true).map(|_| ())
    }
}

/// A frame's tuples, read where it lies (tests).
pub fn frame_tuples(bytes: &[u8]) -> usize {
    word::<u32>(bytes, twin::FR_N_AT) as usize
}

#[cfg(test)]
#[path = "wave_tests.rs"]
mod tests;
