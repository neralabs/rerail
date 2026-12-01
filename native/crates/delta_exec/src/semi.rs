//! `semi_change` and `change_rows` on the host (decision 0736, B6): their signatures, their twins registered as their
//! references (`rerail_delta_twins::semi`), and the calls that write a trace's change, under another trace's
//! (`A ⋉ B`) or alone, into a δ runs block, the partitions it retracts into a parts block, and `B`'s keys' change into
//! a second runs block. L1's selection is one of them: which documents it retracts, which it reads, and its asks.

use crate::dir::{BlockId, Directory};
use crate::drop::Parts;
use crate::op::{Across, Found, Independence, Inside, Output, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::gens::Table;
use rerail_blocks::layer::Runs;
use rerail_delta_twins::Params;
use rerail_delta_twins::drop::parts;
use rerail_delta_twins::semi::{self as twin, L9P, NONE, ReplaceP, SemiP};

/// One phase, one item: walk, count, claim, write (an emit with one writer).
static SEMI_PHASE: [Phase; 1] = [Phase { name: "semi", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByScan, bounds: &[] }];
static CHANGE_PHASE: [Phase; 1] = [Phase { name: "change", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByScan, bounds: &[] }];

/// `semi_change`: read facts (`A`'s head, `B`'s; the layers below each by reference) · write δ runs (the rows) · write
/// control (the parts) · write δ runs (the keys).
pub static SEMI_CHANGE: Signature = Signature::of(
    &crate::op::interfaces::SEMI_CHANGE,
    ParamsLayout::of::<SemiP>(),
    &SEMI_PHASE,
    Independence::Along("keys: a key's rows are its own"),
    semi_facts,
);

/// `change_rows`: read facts (`A`'s head; the layers below by reference) · write δ runs · write control (the parts).
pub static CHANGE_ROWS: Signature = Signature::of(
    &crate::op::interfaces::CHANGE_ROWS,
    ParamsLayout::of::<SemiP>(),
    &CHANGE_PHASE,
    Independence::Along("keys: a key's rows are its own"),
    change_facts,
);

static REPLACE_PHASE: [Phase; 1] = [Phase { name: "replace", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByScan, bounds: &[] }];

static ANTI_PHASE: [Phase; 1] = [Phase { name: "anti", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByScan, bounds: &[] }];

/// `anti_rows` (AD-003 B4): read facts (the state's head) · read the keys given (a plan section) · write δ runs (the
/// state's rows no key holds, gone).
pub static ANTI_ROWS: Signature = Signature::of(&crate::op::interfaces::ANTI_ROWS, ParamsLayout::of::<ReplaceP>(), &ANTI_PHASE, Independence::Along("rows: a row's keep is its own"), replace_facts);

static L9_PHASE: [Phase; 1] = [Phase { name: "l9", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::InPlace, bounds: &[] }];

/// `l9_check` (AD-003 C2): write control (L9's answer) · read the key block (its references reach every side's
/// layers).
pub static L9_CHECK: Signature = Signature::of(&crate::op::interfaces::L9_CHECK, ParamsLayout::of::<L9P>(), &L9_PHASE, Independence::Not("one answer over every side"), l9_facts);

pub fn l9_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    vec![twin::l9_beyond(bytes).map_or(vec![0], |p| vec![1, p])]
}

/// L9, checked in the validation mode by one launch (AD-003 C2): whether the output's change (`sides[0]`) has a row
/// whose partition no other side's change (its inputs', its demand's) has, each side's change read where its layers
/// lie: the least partition beyond, if any. Its answer is the run's (read once).
pub fn l9_check(ops: &Runner, dir: &mut Directory, sides: &[Side]) -> Result<Option<i64>, String> {
    let ids: Vec<[u32; 4]> = sides.iter().map(|s| [s.before.map_or(u32::MAX, |b| b.0), s.after.map_or(u32::MAX, |b| b.0), s.col as u32, s.arity as u32]).collect(); // copy: not block data (the sides' heads)
    let mut p = [0u8; L9P::SIZE];
    L9P::of(&ids).write(&mut p);
    // Each head once, as the sides name them; the output's before its own slot (its commit may have let it go: no
    // block may refer to it, the launch pins it as the old read did).
    let mut heads: Vec<BlockId> = Vec::new(); // copy: not block data (the heads' ids)
    let out_before = sides.first().and_then(|s| s.before);
    for h in sides.iter().flat_map(|s| [s.before, s.after]).flatten().filter(|&h| Some(h) != out_before) {
        if !heads.contains(&h) {
            heads.push(h);
        }
    }
    let key = dir.make(rerail_blocks::block::kind::CONTROL, 8);
    let control = dir.make(rerail_blocks::block::kind::CONTROL, twin::L9_BYTES);
    let ran = (|| {
        let refs: Vec<(BlockId, usize)> = heads.iter().map(|&h| (h, rerail_blocks::gens::BODY_AT)).collect(); // copy: not block data (the heads' ids)
        if !refs.is_empty() {
            ops.refer(dir, key, &refs)?;
        }
        dir.freeze(key)?;
        ops.run(dir, &L9_CHECK, &[control, key, out_before.unwrap_or(key)], &p, Tiling::WHOLE)?;
        let l = dir.read("L9's answer", &[control])?; // host point: the run's answer (L9's refusal, the validation mode's)
        Ok(twin::l9_beyond(l.block(0))) // host point: the run's answer (L9's refusal)
    })();
    dir.release(key);
    dir.release(control);
    ran
}

/// `replace_rows`: read facts (the state's head; the layers below by reference) · read the rows given (a runs block)
/// · write δ runs (the state's change).
pub static REPLACE_ROWS: Signature = Signature::of(
    &crate::op::interfaces::REPLACE_ROWS,
    ParamsLayout::of::<ReplaceP>(),
    &REPLACE_PHASE,
    Independence::Along("keys: a key's rows are its own"),
    replace_facts,
);

pub fn replace_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    runs_facts(bytes)
}

/// A written runs slot's facts by meaning: its `(row, diff)`s, as they lie (compared as `Facts`).
fn runs_facts(bytes: &[u8]) -> Vec<Vec<i64>> {
    let r = Runs::new(bytes);
    let arity = r.head.shape.arity();
    (0..r.len()).map(|i| (0..arity).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect() // copy: derived (a check's reading of facts)
}

/// A parts slot's facts: its partitions, in order.
fn parts_facts(bytes: &[u8]) -> Vec<Vec<i64>> {
    parts(bytes).map(|p| vec![p]).collect() // copy: derived (a check's reading of facts)
}

pub fn semi_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot == twin::PARTS { parts_facts(bytes) } else { runs_facts(bytes) }
}

pub fn change_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot == twin::C_PARTS { parts_facts(bytes) } else { runs_facts(bytes) }
}

/// The module's operations declared, each from its UKL interface, and their twins registered as references: the
/// runner's registry (`Runner::new`), the one place they are registered.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let semi = reg.declare(&SEMI_CHANGE)?;
    reg.register_reference(Version::twin(semi, "semi_change twin", twin::SEMI_CHANGE, &SEMI_PHASE))?;
    let change = reg.declare(&CHANGE_ROWS)?;
    reg.register_reference(Version::twin(change, "change_rows twin", twin::CHANGE_ROWS, &CHANGE_PHASE))?;
    let replace = reg.declare(&REPLACE_ROWS)?;
    reg.register_reference(Version::twin(replace, "replace_rows twin", twin::REPLACE_ROWS, &REPLACE_PHASE))?;
    let anti = reg.declare(&ANTI_ROWS)?;
    reg.register_reference(Version::twin(anti, "anti_rows twin", twin::ANTI_ROWS, &ANTI_PHASE))?;
    let l9 = reg.declare(&L9_CHECK)?;
    reg.register_reference(Version::twin(l9, "l9_check twin", twin::L9_CHECK, &L9_PHASE))?;
    Ok(())
}

/// A trace between two heads (`None`: the empty state), its arity and the column it is joined on.
#[derive(Clone, Copy)]
pub struct Side {
    pub before: Option<BlockId>,
    pub after: Option<BlockId>,
    pub arity: usize,
    pub col: usize,
}

fn head(h: Option<BlockId>) -> u64 {
    h.map_or(NONE, |b| u64::from(b.0))
}

/// How the rows are selected: `A ▷ B` (`neg`) or `A ⋉ B`, and the sign whose rows' keys the parts block lists.
#[derive(Clone, Copy)]
pub struct How {
    pub neg: bool,
    pub parts_sign: i32,
}

impl How {
    /// `A ⋉ B`, the parts the partitions it retracts (L1's).
    pub const RETRACTED: How = How { neg: false, parts_sign: -1 };
    /// `A ▷ B`, the parts the keys of the rows it adds (a cold one's: every row of `A` whose key `B` does not hold).
    pub const UNMATCHED: How = How { neg: true, parts_sign: 1 };
}

fn params(a: &Side, b: Option<&Side>, how: How) -> [u8; SemiP::SIZE] {
    let mut p = [0u8; SemiP::SIZE];
    let b = b.copied().unwrap_or(Side { before: None, after: None, arity: 0, col: 0 });
    SemiP {
        a_before: head(a.before),
        a_after: head(a.after),
        b_before: head(b.before),
        b_after: head(b.after),
        a_arity: a.arity as u32,
        b_arity: b.arity as u32,
        a_col: a.col as u32,
        b_col: b.col as u32,
        neg: u32::from(how.neg),
        parts_sign: how.parts_sign,
    }
    .write(&mut p);
    p
}

/// The change of `A ⋉ B` (`A ▷ B`, `how.neg`; `b`: none, `A`'s change alone) into the open runs block `rows`, the
/// keys of its rows of sign `how.parts_sign` into the open parts block `parts` (`Parts::open`), and `B`'s keys'
/// change into the open runs block `keys` (with `b`). One launch; nothing when `A` is empty, or `B` is and every row
/// must match (`parts` then lists none). With `B` empty under `neg`, every row of `A` is unmatched: `A`'s change alone.
/// Whether it launched: with none, nothing wrote `rows` and `parts`, and neither is read (AD-003 B5).
#[allow(clippy::too_many_arguments)]
pub fn select(ops: &Runner, dir: &mut Directory, a: &Side, b: Option<(&Side, BlockId)>, how: How, rows: BlockId, parts: BlockId) -> Result<bool, String> {
    match (a.after, b) {
        // `B`'s keys' change is written with `A` empty too (the boot's first round asks for l0 of an empty set): an
        // empty `A` binds `B`'s head in its slot, and the launch reads it as `NONE`.
        (ah, Some((b, keys))) if b.after.is_some() => {
            let bh = b.after.expect("a head");
            ops.run(dir, &SEMI_CHANGE, &[ah.unwrap_or(bh), bh, rows, parts, keys], &params(a, Some(b), how), Tiling::WHOLE).map(|()| true)
        }
        (None, _) => Ok(false),
        (Some(_), Some(_)) if !how.neg => Ok(false),
        (Some(ah), _) => ops.run(dir, &CHANGE_ROWS, &[ah, rows, parts], &params(a, None, how), Tiling::WHOLE).map(|()| true),
    }
}

/// `select`'s parts block once it is done: as its launch sealed it, at most its room `cap`, read by the next operation
/// as it lies (AD-003 B1: nothing counted on the host), or none listed where it did not launch.
pub fn parts_of(launched: bool, parts: BlockId, cap: usize) -> Parts {
    Parts::bounded(parts, if launched { cap } else { 0 })
}

/// The change of a trace's state at `head` (`arity` columns, its first `key` the key) by the rows of the runs block
/// `given` (each key once): a given row the state holds as it is changes nothing; else the state's rows of its key go
/// and it comes. Written into the open runs block `runs` by one launch; the block to commit, which is `given` itself
/// when the state is empty (every given row comes, and nothing is read).
#[allow(clippy::too_many_arguments)]
pub fn replace(ops: &Runner, dir: &mut Directory, head: Option<BlockId>, arity: usize, key: usize, given: BlockId, runs: BlockId) -> Result<BlockId, String> {
    let Some(h) = head else { return Ok(given) };
    replace_given(ops, dir, Some(h), arity, key, (given, 0), false, runs)?;
    Ok(runs)
}

/// `replace_rows` of the state at `head` (none: empty) by the rows given at `given` (a block and where in it their runs
/// region starts: a runs block's 0, or a plan block's section, AD-003 A5) into the open runs block `runs`; `whole`: the
/// given rows are the whole state, keyed on their whole row (B6: the want's change, the anti step of each side against
/// the other). One launch.
#[allow(clippy::too_many_arguments)]
pub fn replace_given(ops: &Runner, dir: &mut Directory, head: Option<BlockId>, arity: usize, key: usize, given: (BlockId, usize), whole: bool, runs: BlockId) -> Result<(), String> {
    let mut p = [0u8; ReplaceP::SIZE];
    ReplaceP { head: head.map_or(NONE, |h| u64::from(h.0)), given_at: given.1 as u64, arity: arity as u32, key: key as u32, whole: u32::from(whole), anti: 0 }.write(&mut p);
    // An empty state: its slot a facts block of nothing, which the launch reads as `NONE` and never reads.
    let empty = head.is_none().then(|| dir.make(rerail_blocks::block::kind::FACTS, 8));
    let ran = ops.run(dir, &REPLACE_ROWS, &[head.or(empty).expect("a state or an empty one"), given.0, runs], &p, Tiling::WHOLE);
    if let Some(e) = empty {
        dir.release(e);
    }
    ran
}

/// The anti step of the state at `head` against the keys given at `given` (one column, ascending; a block and where
/// in it their runs region starts) on the state's column `col`: each row whose value there no key holds, gone, into the
/// open runs block `runs` (AD-003 B4's `forget_dead`). One launch; nothing for an empty state.
pub fn anti_given(ops: &Runner, dir: &mut Directory, head: Option<BlockId>, arity: usize, col: usize, given: (BlockId, usize), runs: BlockId) -> Result<(), String> {
    let Some(h) = head else { return Ok(()) };
    let mut p = [0u8; ReplaceP::SIZE];
    ReplaceP { head: u64::from(h.0), given_at: given.1 as u64, arity: arity as u32, key: 0, whole: 0, anti: col as u32 + 1 }.write(&mut p);
    ops.run(dir, &ANTI_ROWS, &[h, given.0, runs], &p, Tiling::WHOLE)
}

#[cfg(test)]
#[path = "semi_tests.rs"]
mod tests;
