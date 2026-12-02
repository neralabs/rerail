//! The single-file wave on the host (the join phase's build, J2): the operators' signatures, their twins registered as
//! references (`rerail_delta_twins::wave`), and the call that runs a program's single-file chains over documents into
//! the K-form relations' δ runs: `seed`, then a position at a time each operator once, every chain and document in
//! each launch. The host binds the blocks and queues the launches; it reads nothing between them.

use crate::chains::Chains;
use crate::dir::{BlockId, Directory};
use crate::kform::RELATIONS;
use crate::op::{Across, Bound, Found, Independence, Inside, Output, Over, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table, word};
use rerail_blocks::layer::Runs;
use rerail_delta_twins::Params;
use rerail_delta_twins::wave::{self as twin, WaveP};

/// A frame's reservation: the tuples a position can grow it to (address space, resident as written).
pub const FRAME_RESERVE: usize = 1 << 30;
/// The head's set's reservation.
pub const SET_RESERVE: usize = 256 << 20;

const fn ph(name: &'static str, found: Found, across: Across, output: Output, bounds: &'static [Bound]) -> Phase {
    Phase { name, found, unit: Unit::Lane, inside: Inside::Nothing, across, output, bounds }
}

/// `seed`: `open` (one item: frame 0's header, the frame grown to its tuples), then a lane a (document, single-file
/// chain), its tuple at its own place.
static SEED_PHASES: [Phase; 2] = [
    ph("open", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    ph("seed", Found::Indirect, Across::Nothing, Output::ByIndex, &[]),
];
/// A frame operator: `count` (a lane a tuple), `scan` (one item: the places, the next frame grown to them), `write`
/// (a lane a tuple, at its places).
static FRAME_PHASES: [Phase; 3] = [
    ph("count", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("scan", Found::Fixed, Across::Ordered, Output::ByScan, &[Bound::Capacity(Over::Grow)]),
    ph("write", Found::Indirect, Across::Nothing, Output::ByScan, &[]),
];
/// `head`: `count` (its candidates), `size` (the set's table, grown to them), `claim` (each row into the set), `scan`
/// (each relation's places claimed in its runs), `write`.
static HEAD_PHASES: [Phase; 5] = [
    ph("count", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("size", Found::Fixed, Across::Ordered, Output::InPlace, &[Bound::Capacity(Over::Grow)]),
    ph("claim", Found::Indirect, Across::Nothing, Output::InPlace, &[]),
    ph("scan", Found::Fixed, Across::Ordered, Output::ByScan, &[]),
    ph("write", Found::Indirect, Across::Nothing, Output::ByScan, &[]),
];

const ALONG: Independence = Independence::Along("tuples: a tuple's outputs are its own");

pub static SEED: Signature = Signature::of(&crate::op::interfaces::WAVE_SEED, ParamsLayout::of::<WaveP>(), &SEED_PHASES, ALONG, frame_facts);
pub static SOURCE: Signature = Signature::of(&crate::op::interfaces::WAVE_SOURCE, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static JOIN: Signature = Signature::of(&crate::op::interfaces::WAVE_JOIN, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static SEMI: Signature = Signature::of(&crate::op::interfaces::WAVE_SEMI, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static FILTER: Signature = Signature::of(&crate::op::interfaces::WAVE_FILTER, ParamsLayout::of::<WaveP>(), &FRAME_PHASES, ALONG, frame_facts);
pub static HEAD: Signature = Signature::of(&crate::op::interfaces::WAVE_HEAD, ParamsLayout::of::<WaveP>(), &HEAD_PHASES, ALONG, head_facts);

/// A frame's facts: its tuples and stride, then each tuple's words.
fn frame_rows(bytes: &[u8], tags: bool) -> Vec<Vec<i64>> {
    let (n, stride) = (twin::frame_len(bytes), twin::frame_stride(bytes));
    let mut rows = vec![vec![n as i64, stride as i64]];
    rows.extend((0..n).map(|i| twin::tuple(bytes, i)[..stride].iter().enumerate().filter(|&(w, _)| tags || w != twin::T_TAG).map(|(_, &v)| i64::from(v)).collect()));
    rows
}

/// A frame operator's written frames, by their words (its tags too: its counts and places are the scan's, in the
/// frame's order).
pub fn frame_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    frame_rows(bytes, true)
}

/// `head`'s written slots by meaning: its frame's tuples without their tags (which candidate of a row claimed it
/// first is the device's race), its set (none: a scratch table), and each relation's `(row, diff)` pairs as a set.
pub fn head_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    match slot {
        twin::H_IN => frame_rows(bytes, false),
        twin::H_SET => Vec::new(),
        _ => {
            let r = Runs::new(bytes);
            let arity = RELATIONS[slot - twin::H_RUNS].1;
            let mut rows: Vec<Vec<i64>> = (0..r.len()).map(|i| (0..arity).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect();
            rows.sort();
            rows
        }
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

/// The params of a launch at position `p`, the first to write its frame when `open`.
pub fn params_of(p: u32, open: bool) -> [u8; WaveP::SIZE] {
    let mut b = [0u8; WaveP::SIZE];
    WaveP { p, open: u32::from(open) }.write(&mut b);
    b
}

/// One launch of the wave: its operation, its slots and its params.
pub struct Launch {
    pub sig: &'static Signature,
    pub slots: Vec<BlockId>,
    pub params: [u8; WaveP::SIZE],
}

/// The blocks a wave runs over: the chain block, the docs block, the language's table, its two frames, the head's set
/// and the K-form relations' δ runs.
pub struct Blocks {
    pub chains: BlockId,
    pub docs: BlockId,
    pub lang: BlockId,
    pub frames: [BlockId; 2],
    pub set: BlockId,
    pub runs: [BlockId; RELATIONS.len()],
}

/// The single-file wave's launches, in order, for a program whose longest chain has `longest` steps: `seed`, then for
/// each position from 0 to the longest chain's head each operator once (`source` opening the next frame) and `head`,
/// the frames swapped after each position.
pub fn launches(on: &Blocks, longest: u32) -> Vec<Launch> {
    let mut l = vec![Launch { sig: &SEED, slots: vec![on.chains, on.docs, on.frames[0]], params: params_of(0, true) }];
    let (mut fin, mut fout) = (on.frames[0], on.frames[1]);
    for p in 0..=longest {
        for (k, sig) in [&SOURCE, &JOIN, &SEMI, &FILTER].into_iter().enumerate() {
            l.push(Launch { sig, slots: vec![on.chains, fin, on.docs, on.lang, fout], params: params_of(p, k == 0) });
        }
        let slots = [on.chains, fin, on.docs, on.lang, on.set].into_iter().chain(on.runs).collect();
        l.push(Launch { sig: &HEAD, slots, params: params_of(p, false) });
        core::mem::swap(&mut fin, &mut fout);
    }
    l
}

/// A wave's frames and set, made empty within their reservations.
pub fn scratch(dir: &mut Directory) -> ([BlockId; 2], BlockId) {
    let frames = [frame_room(); 2].map(|room| dir.make_capped(kind::CONTROL, room, 0, FRAME_RESERVE));
    (frames, dir.make_capped(kind::CONTROL, twin::SET_TABLE_AT - BODY_AT + (16 << 10), 0, SET_RESERVE))
}

/// The single-file wave of the program whose chain block is `chains` over the documents of the docs block `docs`:
/// its heads' rows (+1, each once) into the K-form relations' δ runs `runs` (in `kform::RELATIONS`' order), every
/// chain and document in each launch (`launches`). A program with a head no K-form relation names is refused.
pub fn single_file(ops: &Runner, dir: &mut Directory, chains: &Chains, docs: BlockId, lang: BlockId, runs: &[BlockId; RELATIONS.len()]) -> Result<(), String> {
    if chains.answer.unported != 0 {
        return Err(format!("the single-file wave: {} chains' heads are no K-form relation", chains.answer.unported));
    }
    let (frames, set) = scratch(dir);
    let on = Blocks { chains: chains.block, docs, lang, frames, set, runs: *runs };
    let ran = launches(&on, chains.answer.longest).into_iter().try_for_each(|l| ops.run(dir, l.sig, &l.slots, &l.params, Tiling::WHOLE));
    for b in frames.into_iter().chain([set]) {
        dir.release(b);
    }
    ran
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

    fn pass(&self, cx: &mut crate::contract::Cx<'_>, _atoms: BlockId, docs: &crate::k0::DocsIn, _gone: &crate::drop::Parts, runs: &[BlockId; RELATIONS.len()], _cache: Option<BlockId>) -> Result<(), String> {
        if docs.is_empty() {
            return Ok(());
        }
        single_file(cx.ops, cx.dir, &self.chains, docs.first, self.lang, runs)
    }
}

/// A frame's tuples, read where it lies (tests).
pub fn frame_tuples(bytes: &[u8]) -> usize {
    word::<u32>(bytes, twin::FR_N_AT) as usize
}

#[cfg(test)]
#[path = "wave_tests.rs"]
mod tests;
