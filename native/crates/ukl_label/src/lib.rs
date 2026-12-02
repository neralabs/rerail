//! The label passes' kernel Rust over format 16's documents (decision 0567): the batch it is launched over
//! (`label`), real documents and the host's parent read they are held to (`parent`), and the calling thread's
//! instruction counter (`counts`). Its tests keep the kernel's instructions a node within their bound; they are here,
//! apart from rerail-ukl-aot's kernels, so that checking them compiles only these.

pub mod counts;
pub mod label;
pub mod parent;
#[cfg(test)]
mod tests;

/// The engine's kernels as Rust (`rerail-ukl-rust`): the label passes' parents, and the launch they take.
pub use rerail_ukl_rust::label_parents_w8;
pub use rerail_ukl_rust::{Kernel, launch};
