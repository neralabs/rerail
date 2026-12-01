//! A run's plan block (AD-003 A5): what the host originates, entered once, at binding (`host point: launch`). The
//! paths and stats asked, the asks and the want, the tiling: values the host did not read from a block. Each is a
//! relation, a section of the block laid out as a runs region (its block start at the section's offset, its header
//! at `BODY_AT` past it), read by the operations that take it as an input port like any other relation
//! (`replace_rows`' given rows at `given_at`). A row the host computed from a block is a finding, not a plan input.

use crate::dir::{BlockId, Directory};
use crate::op::Runner;
use rerail_blocks::block::kind;
use rerail_blocks::gens::BODY_AT;
use rerail_blocks::layer::{ShapeW, begin_runs, runs_bytes};

/// A plan's relations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    /// The run's want: `(port, key)` rows, the whole want (B6: its change is `replace_rows`' whole mode).
    Want,
    /// The documents asked of the world by path: `(key, path symbol)` rows.
    Asked,
    /// The leaves read: the world's `(path, stat …)` rows.
    Leaves,
    /// A trace's keyed rows the host gives a run (`Trace::give`): their change is `replace_rows`'.
    Given,
    /// The blobs a run houses, where they lie: `(block, at, len)` rows (`house`, B4).
    Places,
    /// The directory's live blocks, in id order: `(block)` rows (`forget_dead`'s anti step, B4).
    Live,
    /// Names the host has (B9): each one's length, a `(len)` row each.
    NameLens,
    /// Their bytes, back to back, eight a `(word)` row (a column's cells lie back to back: the names read in place).
    NameBytes,
}

/// One relation of a plan: its shape and its rows, each with its sign.
pub struct Section<'a> {
    pub tag: Tag,
    pub shape: ShapeW,
    pub rows: &'a [(Vec<i64>, i32)],
}

/// A run's plan block, and where each relation lies in it: its tag, its section's offset and its rows' count (the
/// host's own: it wrote them).
pub struct Plan {
    pub block: BlockId,
    sections: Vec<(Tag, usize, usize)>,
}

/// A section's bytes: a runs region of `n` rows from its block start.
fn section_bytes(shape: &ShapeW, n: usize) -> usize {
    BODY_AT + runs_bytes(shape, n.max(1))
}

impl Plan {
    /// The plan block of `sections`, written once at binding: each section begun as a runs region of its shape and its
    /// rows pushed, in order.
    pub fn write(ops: &Runner, dir: &mut Directory, sections: &[Section<'_>]) -> Result<Plan, String> {
        let mut at = Vec::with_capacity(sections.len()); // copy: not block data (the sections' offsets)
        let mut end = BODY_AT;
        for s in sections {
            // Each section's header past the last one's rows, 64-aligned.
            let o = end.next_multiple_of(64) - BODY_AT;
            at.push(o);
            end = o + section_bytes(&s.shape, s.rows.len());
        }
        let block = ops.input(dir, kind::SCRATCH, end - BODY_AT, |b| {
            for (s, &o) in sections.iter().zip(&at) {
                let region = &mut b[o..o + section_bytes(&s.shape, s.rows.len())];
                begin_runs(region, &s.shape); // host point: launch (the host's own inputs, AD-003 A5)
                let first = rerail_blocks::layer::runs_claim_in(region, s.rows.len() as u32).expect("a section's room: its rows"); // host point: launch (the host's own inputs, AD-003 A5)
                for (i, (row, diff)) in s.rows.iter().enumerate() {
                    rerail_blocks::layer::runs_set_in(region, first + i as u32, row, *diff); // host point: launch (the host's own inputs, AD-003 A5)
                }
            }
        })?;
        Ok(Plan { block, sections: sections.iter().zip(at).map(|(s, o)| (s.tag, o, s.rows.len())).collect() })
    }

    /// Where relation `tag` lies: the plan block and its section's offset (the runs region's block start).
    pub fn at(&self, tag: Tag) -> Option<(BlockId, usize)> {
        self.sections.iter().find(|s| s.0 == tag).map(|s| (self.block, s.1))
    }

    /// The `k`th section: its tag and its offset.
    pub fn section(&self, k: usize) -> (Tag, usize) {
        (self.sections[k].0, self.sections[k].1)
    }

    /// How many rows relation `tag` holds (the host's own count: it wrote them); 0 for one it lacks.
    pub fn rows(&self, tag: Tag) -> usize {
        self.sections.iter().find(|s| s.0 == tag).map_or(0, |s| s.2)
    }

    pub fn release(self, dir: &mut Directory) {
        dir.release(self.block);
    }
}
