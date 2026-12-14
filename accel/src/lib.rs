//! Relational kernels on every compute lane, and the executor that batches their launches (decision 0098).
//!
//! The logic engine's planner recognizes a few physical forms in a stratum's joins: a counting table per document,
//! a histogram per document, a bit product (overlap counts of set-valued rows), and a transitive closure. Each form
//! is a [`Kernel`] over plain columns, with one meaning, written once in [`cpu`] as the reference. Each lane runs it
//! its own way:
//!
//! - [`Lane::Cpu`]: the cores (NEON), on the executor's pool;
//! - [`Lane::Sme`]: the CPU's matrix unit, one worker per cluster (`sme`);
//! - [`Lane::Gpu`]: Metal compute, a batch as one command buffer (`gpu`);
//! - [`Lane::Ane`]: the Neural Engine through Core ML, against fixed relations held as 1-bit constants (`ane`).
//!
//! The [`exec::Executor`] takes a [`exec::Batch`] of independent launches (a level's), places each on a lane by
//! price, load and energy ([`price`]), and runs them as jobs: a job a launch on the cores' pool (`RERAIL_THREADS`
//! threads), one submission a batch on each other lane. Every lane runs at the same time, and the [`score`] board
//! counts every job. Every lane's output is the reference's, exactly: the tests compare them.

pub mod blocks;
pub mod budget;
pub mod col;
pub mod cost_model;
pub mod cpu;
pub mod exec;
pub mod forms;
pub mod join_model;
pub mod kernel;
pub mod lanes;
pub mod models;
pub mod policy_model;
pub mod price;
pub mod program_steps;
pub mod rows;
pub mod score;
pub mod sharded;
pub mod stream;
pub mod sql;

#[cfg(sme_lane)]
pub mod sme;

/// The SME lane where this build has it (`sme_lane`: macOS on Apple silicon, with a C compiler that knows the M4)
/// and the CPU has SME2; else none. Crates above read it here, as they cannot read the build's cfg.
pub fn sme_backend() -> Option<std::sync::Arc<dyn exec::Backend>> {
    #[cfg(sme_lane)]
    return sme::backend();
    #[cfg(not(sme_lane))]
    None
}
pub mod upkeep;
/// The kernels' test inputs, shared with the lanes registered above (rerail-accel-gpu's tests).
#[cfg(any(test, feature = "test-hooks"))]
pub mod workloads;

#[cfg(gpu_lane)]
pub mod gpu;

#[cfg(all(feature = "ane", target_os = "macos"))]
pub mod ane;

pub use exec::{Batch, Done, Executor, Job, Launch};
pub use col::{Col, Gate};
pub use kernel::{Bits, Kernel, Output, PairView, Pairs};
pub use lanes::Lane;
