//! Portable 1-lane scalar operations for UglyKL's AOT Rust generator (`rerail_ukl_vec::rs::Target::Scalar`).
//!
//! Used for pointer-chasing / divergent kernels (such as decision-tree walks) where executing 1 lane at a time
//! eliminates SIMD lockstep depth divergence and scalar-gather pack/unpack overhead across all CPU architectures.

pub mod ops;
pub mod w1;
