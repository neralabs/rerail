//! `drop_parts` on the host (decision 0736; P§3): its signature, its twin registered as its reference
//! (`rerail_delta_twins::drop`), and the call that retracts a trace state's rows in some partitions into a δ runs
//! block. L1 retracts a changed document's kept rows with it: read in its output trace, where they lie.

use crate::dir::{BlockId, Directory};
use crate::op::{Across, Found, Independence, Inside, Output, ParamsLayout, Phase, Registry, Runner, Signature, Tiling, Unit, Version};
use rerail_blocks::block::kind;
use rerail_blocks::gens::Table;
use rerail_blocks::layer::Runs;
#[cfg(any(test, feature = "test-hooks"))]
use rerail_blocks::region::pin_block;
use rerail_delta_twins::Params;
use rerail_delta_twins::drop::{self as twin, DropP};

/// One phase, one item: count, claim, write (an emit with one writer).
static DROP_PHASE: [Phase; 1] = [Phase { name: "drop", found: Found::Fixed, unit: Unit::Threadgroup, inside: Inside::Nothing, across: Across::Nothing, output: Output::ByScan, bounds: &[] }];

/// `drop_parts`: read facts (the state's head; the layers below by reference) · read the parts · write δ runs.
pub static DROP_PARTS: Signature = Signature::of(
    &crate::op::interfaces::DROP_PARTS,
    ParamsLayout::of::<DropP>(),
    &DROP_PHASE,
    Independence::Along("partitions: a partition's rows are its own"),
    drop_facts,
);

/// The written slot's facts by meaning: its `(row, diff)`s, as they lie (compared as `Facts`).
pub fn drop_facts(_: &Table<'_>, _: usize, bytes: &[u8], _: Option<usize>) -> Vec<Vec<i64>> {
    let r = Runs::new(bytes);
    let arity = r.head.shape.arity();
    (0..r.len()).map(|i| (0..arity).map(|c| r.get(i, c)).chain([i64::from(r.diff(i))]).collect()).collect() // copy: derived (a check's reading of facts)
}

/// The module's operations declared, each from its UKL interface, and their twins registered as references: the
/// runner's registry (`Runner::new`), the one place they are registered.
pub(crate) fn register(reg: &mut Registry) -> Result<(), String> {
    let drop_parts = reg.declare(&DROP_PARTS)?;
    reg.register_reference(Version::twin(drop_parts, "drop_parts twin", twin::DROP_PARTS, &DROP_PHASE))?;
    Ok(())
}

/// A parts block: the partitions a run retracts (L1's documents gone), written where it lies as they are found, then
/// sealed, sorted and each once (`twin::seal_parts`). `drop_parts` and `k0_pass` read it there; its maker lets it go
/// (`release`).
pub struct Parts {
    id: BlockId,
    n: usize,
}

impl Parts {
    #[cfg(any(test, feature = "test-hooks"))]
    /// A parts block with room for `cap` partitions, each `fill` puts written in place, then sealed (tests' and
    /// registry cases' inputs, AD-003 B5).
    pub fn write(dir: &mut Directory, cap: usize, fill: impl FnOnce(&mut dyn FnMut(i64))) -> Result<Parts, String> {
        let id = dir.make(kind::CONTROL, twin::parts_bytes(cap));
        let b = dir.block(id).expect("just made");
        let mut w = match pin_block(&b, "a parts block", true) {
            Ok(w) => w,
            Err(e) => {
                drop(b);
                dir.release(id);
                return Err(e);
            }
        };
        let bytes = w.bytes_mut().expect("a write pin");
        twin::open_parts(bytes);
        let mut n = 0;
        fill(&mut |p| {
            assert!(n < cap, "a parts block's room: {cap} partitions");
            twin::put_part(bytes, n, p);
            n += 1;
        });
        let n = twin::seal_parts(bytes, n);
        Ok(Parts { id, n })
    }

    /// A parts block with room for `cap` partitions, for an operation to write in place and seal (`semi_change`,
    /// `change_rows`, `named_blocks`, `docs_of`: its writer's words, AD-003 B5, nothing written by the host); read back
    /// as written with `sealed` once a launch wrote it, and never read when none did (`bounded` at 0).
    pub fn open(dir: &mut Directory, cap: usize) -> Result<BlockId, String> {
        Ok(dir.make(kind::CONTROL, twin::parts_bytes(cap)))
    }

    /// The parts block `id` an operation sealed, as it lies.
    pub fn sealed(dir: &Directory, id: BlockId) -> Result<Parts, String> {
        let n = twin::parts(dir.read("a parts block", &[id])?.block(0)).count();
        Ok(Parts { id, n })
    }

    /// The parts block `id`, not yet read, as at most `cap` partitions (its room): what a launch queued behind its
    /// writer takes (AD-002); `len` is then the bound.
    pub fn bounded(id: BlockId, cap: usize) -> Parts {
        Parts { id, n: cap }
    }

    pub fn id(&self) -> BlockId {
        self.id
    }

    /// How many partitions it lists.
    pub fn len(&self) -> usize {
        self.n
    }

    pub fn is_empty(&self) -> bool {
        self.n == 0
    }

    /// `f` of each partition it lists, read where the block holds them.
    pub fn each(&self, dir: &Directory, f: &mut dyn FnMut(i64)) -> Result<(), String> {
        // At most none: nothing to read (a block no launch wrote is never read).
        if self.n == 0 {
            return Ok(());
        }
        let l = dir.read("a parts block", &[self.id])?;
        twin::parts(l.block(0)).for_each(f);
        Ok(())
    }

    pub fn release(self, dir: &mut Directory) {
        dir.release(self.id);
    }
}

/// Pushes every live row of the state at `head` in the partitions `parts` lists into `runs` with sign `diff`: how many.
pub fn drop_parts(ops: &Runner, dir: &mut Directory, head: BlockId, parts: &Parts, diff: i32, runs: BlockId) -> Result<u64, String> {
    if parts.is_empty() {
        return Ok(0);
    }
    let before = if dir.begun(runs) { Runs::new(dir.read("drop_parts", &[runs])?.block(0)).head.claimed } else { 0 };
    let mut p = [0u8; DropP::SIZE];
    DropP { head: u64::from(head.0), diff: i64::from(diff) }.write(&mut p);
    ops.run(dir, &DROP_PARTS, &[head, parts.id(), runs], &p, Tiling::WHOLE)?;
    // In an open batch the rows it pushed are not read: its caller counts its runs' rows once the batch is done
    // (AD-002).
    if dir.puts_checks_off() {
        return Ok(0);
    }
    Ok(u64::from(Runs::new(dir.read("drop_parts", &[runs])?.block(0)).head.claimed - before))
}

#[cfg(test)]
#[path = "drop_tests.rs"]
mod tests;
