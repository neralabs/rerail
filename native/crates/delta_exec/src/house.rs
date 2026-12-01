//! `house` (AD-003 B4): a run's new blobs named and housed by one operation. Their places enter through the plan block
//! (A5); the operation names each blob's bytes by their SHA-256 where they lie, probes the blobs' rows for the name,
//! and writes an add pair for each new one into the rows' open runs. The names come back as the run's answer: the
//! host reads them once the launch is done (it keys the store's objects and the documents' rows by them).

use crate::dir::{BlockId, Directory};
use crate::op::{Across, Found, Independence, Inside, Output, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use crate::plan::{Plan, Section, Tag};
use rerail_blocks::blob::{BlobId, Placed};
use rerail_blocks::block::kind;
use rerail_blocks::gens::{BODY_AT, Table};
use rerail_blocks::layer::{ColType, Runs, Shape};
use rerail_delta_twins::house as twin;

pub use rerail_delta_twins::house::HouseP;

static HOUSE_PHASES: [Phase; 2] = [
    Phase { name: "hash", found: Found::Fixed, unit: Unit::Lane, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByIndex, bounds: &[] },
    Phase { name: "probe", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByScan, bounds: &[] },
];

/// `house`: read the plan (its places) · read facts (the blobs' rows) · write δ runs (their add pairs) · write control
/// (the names).
pub static HOUSE: Signature = Signature::of(&crate::op::interfaces::HOUSE, ParamsLayout::of::<HouseP>(), &HOUSE_PHASES, Independence::Along("blobs: a blob's name is its bytes'"), house_facts);

/// The written slots' facts: the rows' runs, their `(row, diff)`s; the names, a row of four words each.
pub fn house_facts(_: &Table<'_>, slot: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    if slot == twin::NAMES {
        let n = (bytes.len().saturating_sub(BODY_AT)) / twin::STRIDE;
        return (0..n).map(|i| twin::words(&twin::name(bytes, i)).into_iter().chain([i64::from(twin::added(bytes, i))]).collect()).collect(); // copy: derived (a check's reading of facts)
    }
    let r = Runs::new(bytes);
    (0..r.len()).map(|i| (0..twin::ARITY).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect() // copy: derived (a check's reading of facts)
}

pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let house = reg.declare(&HOUSE)?;
    reg.register_reference(Version::twin(house, "house twin", twin::HOUSE, &HOUSE_PHASES))?;
    Ok(())
}

/// A plan's places: `(block, at, len)` rows.
pub fn places_shape() -> Shape {
    Shape::run(vec![ColType::I64, ColType::I64, ColType::I64], vec![0, 1, 2], None)
}

/// One launch of `house` over `places` (at most `MAX_BLOCKS` blocks among them): the rows' open runs `runs`, the blobs'
/// rows at `head`. The names, in the places' order, each with whether it added its row, read once the launch is done
/// (host point: the run's answer).
pub fn launch(ops: &Runner, dir: &mut Directory, places: &[Placed], head: Option<BlockId>, runs: BlockId) -> Result<Vec<(BlobId, bool)>, String> {
    let mut blocks: Vec<(u32, u32)> = Vec::new(); // copy: not block data (the blocks the blobs lie in)
    for p in places {
        // Referred to at its furthest blob's place.
        let end = p.at as u32;
        match blocks.iter_mut().find(|b| b.0 == p.block.0) {
            Some(b) => b.1 = b.1.max(end),
            None => blocks.push((p.block.0, end)),
        }
    }
    let rows: Vec<(Vec<i64>, i32)> = places.iter().map(|p| (vec![i64::from(p.block.0), p.at as i64, p.len as i64], 1)).collect(); // copy: not block data (the host's own places)
    let plan = Plan::write(ops, dir, &[Section { tag: Tag::Places, shape: places_shape().encode()?, rows: &rows }])?;
    let (pb, at) = plan.at(Tag::Places).expect("the places' section");
    let names = dir.make(kind::CONTROL, twin::names_bytes(places.len())); // host point: launch (a slot's reservation: the host reserves, the operation writes, AD-003 A4)
    let placeholder = head.is_none().then(|| dir.make(kind::FACTS, 8));
    let ran = (|| {
        for &(b, end) in &blocks {
            dir.refer(names, BlockId(b), end as usize)?;
        }
        let p = HouseP::of(at as u64, head.map_or(rerail_blocks::layer::NONE, |h| h.0), &blocks).ok_or_else(|| format!("a house of blobs in {} blocks, past {}", blocks.len(), twin::MAX_BLOCKS))?;
        ops.run(dir, &HOUSE, &[pb, head.or(placeholder).expect("a head"), runs, names], &p, Tiling::WHOLE)?;
        let l = dir.read("the blobs' names", &[names])?; // host point: the run's answer (AD-003 B4)
        Ok::<_, String>((0..places.len()).map(|i| (BlobId(twin::name(l.block(0), i)), twin::added(l.block(0), i))).collect()) // host point: the run's answer (AD-003 B4)
    })();
    plan.release(dir);
    dir.release(names);
    if let Some(b) = placeholder {
        dir.release(b);
    }
    ran
}
