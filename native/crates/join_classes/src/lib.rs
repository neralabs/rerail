//! Join shapes' classes (the join lab's design, 2026-11-27, §4): a shape's join as a chain of parts over chunks.
//!
//! A class is a type built from parts, `Join<(Source, Step, …, Emit)>`. Its source makes chunks of `CHUNK` rows, each
//! a column a slot and a live mask; each step takes a chunk, works on its live rows and gives what it makes to the
//! next step (`Step::run`'s `next`): a test clears live bits and passes the chunk on, a probe fills chunks of its own
//! with each live row's matches. The chain is generic all the way down, so the compiler inlines it into one loop a
//! step: no record read at run time, no row materialized between steps, no pass that counts before one that writes.
//!
//! A class is generic over its site (`site::Site`): the data its parts read and where its rows go, as the kernel it
//! replaces holds them ("Drop-in Join Classes", 2026-11-29). `site::ProgramSite` is the join program's.
//!
//! Parts read where the data lies (a relation's sealed columns a chunk at a time, `Rows::read_range`), and what a part
//! is set up with (its columns, slots, constants) is its `Setup`, read from its stage's record where it lies and held
//! in place (`few::Few`: nothing on the heap); what it writes while it runs is its `Room`, on its run's stack.

pub mod chunk;
pub mod class;
pub mod classes;
pub mod few;
pub mod item;
pub mod parts;
pub mod rowprog;
pub mod site;
pub mod text;
pub mod view;

pub use chunk::{CHUNK, Chunk};
pub use site::{ProgramSite, Site};
pub use parts::{Anti, Cmp, Emit, Filter, Map, Pass, Join, Op, Probe, ProbeSetup, STEPS_MOST, Scan, Semi, Source, Step, TextLen, Val};
pub use text::{SubText, TextIs, TextSite, TextTester};
