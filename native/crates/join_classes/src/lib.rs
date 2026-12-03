//! Join shapes' classes (the join lab's design, 2026-11-27, §4): a shape's join as a chain of parts over chunks.
//!
//! A class is a type built from parts, `Join<(Source, Step, …, Emit)>`. Its source makes chunks of `CHUNK` rows, each
//! a column a slot and a live mask; each step takes a chunk, works on its live rows and gives what it makes to the
//! next step (`Step::run`'s `next`): a test clears live bits and passes the chunk on, a probe fills chunks of its own
//! with each live row's matches. The chain is generic all the way down, so the compiler inlines it into one loop a
//! step: no record read at run time, no row materialized between steps, no pass that counts before one that writes.
//!
//! Parts read where the data lies (a relation's sealed columns a chunk at a time, `Rows::read_range`), and what a part
//! is set up with (its columns, slots, constants) is its `Setup`, made once a run.

pub mod capture;
/// The chunk (`rerail-join-chunk`), at its old path.
pub mod chunk {
    pub use rerail_join_chunk::*;
}
pub mod class;
mod classes;
pub mod dedup;
pub mod device;
pub mod parts;
pub mod replay;
/// The row program (`rerail-jp-rowprog`), at its old path.
pub mod rowprog {
    pub use rerail_jp_rowprog::*;
}
/// The text parts (`rerail-jp-text`), at their old path.
pub mod text {
    pub use rerail_jp_text::*;
}
/// The view parts (`rerail-jp-nodes`), at their old path.
pub mod view {
    pub use rerail_jp_nodes::*;
}

pub use chunk::{CHUNK, Chunk};
pub use parts::{Anti, At, Emit, Filter, InPlace, Map, Pass, Join, Probe, ProbeSetup, Probed, Program, STEPS_MOST, Scan, Semi, Site, Source, Step, TextLen, Val};
pub use text::{SubText, TextIs};
