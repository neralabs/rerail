//! `refs`: a block's reference table written by an operation (AD-003 A4: "the operation that fills the block writes
//! its header first"), for a block no other operation fills: a holder of references (`k0`'s), a run's pins. Its only
//! phase is the header the runner runs for every operation that declares references (`REFERS`), here all of its
//! params' up to `MAX_REFS`.

use crate::dir::{BlockId, Directory};
use crate::op::{Independence, ParamsLayout, Registry, Runner, Signature, Tiling, Version};
use rerail_blocks::gens::Table;
use rerail_delta_twins::refs::{self as twin, RefsP};

/// `refs`: read and write a block (any kind) · its header, its references from the params.
pub static REFS: Signature = Signature::of(&crate::op::interfaces::REFS, ParamsLayout::of::<RefsP>(), &[], Independence::Along("one block"), header_only);

/// Its slot's facts: none but its header, which `written_facts` reads for every operation that writes one.
pub fn header_only(_: &Table<'_>, _: usize, _: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    Vec::new()
}

pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let op = reg.declare(&REFS)?;
    reg.register_reference(Version::twin(op, "refs twin", twin::REFS, &[]))
}

impl Runner {
    /// Block `from` refers to what lies at each `(block, at)` of `to`, all its references: each held by the directory
    /// (`Directory::refer`: refused for a block not fixed there, or a `from` frozen), then its reference table
    /// written by `refs`, where `from` lies.
    pub fn refer(&self, dir: &mut Directory, from: BlockId, to: &[(BlockId, usize)]) -> Result<(), String> {
        if let Some((b, at)) = to.iter().find(|(_, at)| u32::try_from(*at).is_err()) {
            return Err(format!("a reference from {from} to {b} at {at}, past 32 bits"));
        }
        let max = rerail_blocks::gens::MAX_REFS;
        let p = RefsP::of(to.iter().map(|&(b, at)| (b.0, at as u32))).ok_or_else(|| format!("{from}: {} references; a block refers to at most {max} blocks", to.len()))?;
        for &(b, at) in to {
            dir.refer(from, b, at)?;
        }
        self.run(dir, &REFS, &[from], &p, Tiling::WHOLE)
    }

    /// Each `(from, to)`: block `from` refers to `to`'s body, its one reference (`refer`'s), every table written in one
    /// wide launch of `refs` (a step's pushed deltas, each over the head below it: AD-004).
    pub fn refer_wide(&self, dir: &mut Directory, items: &[(BlockId, BlockId)]) -> Result<(), String> {
        if items.is_empty() {
            return Ok(());
        }
        let mut params = Vec::with_capacity(items.len());
        for &(from, to) in items {
            dir.refer(from, to, rerail_blocks::gens::BODY_AT)?;
            params.push(RefsP::of([(to.0, rerail_blocks::gens::BODY_AT as u32)]).expect("one reference"));
        }
        let slots: Vec<[BlockId; 1]> = items.iter().map(|&(f, _)| [f]).collect();
        let wide: Vec<(&[BlockId], &[u8])> = slots.iter().zip(&params).map(|(s, p)| (&s[..], &p[..])).collect();
        self.run_wide(dir, &REFS, &wide, Tiling::WHOLE)
    }
}
