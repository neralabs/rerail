//! WebAssembly's operations of the generator's vector Rust (rerail-ukl-vec's `rs.rs`), named as NEON's operations:
//! `simd128` holds a register of 4 lanes of 32 bits (a `v128`), NEON's own shape, so a kernel's Rust at a width is
//! NEON's with these operations. The generator's text names the register `Reg`, its signed view `RegI`, a pair `Reg2`.
//!
//! Every operation is `#[inline(always)]` with no target feature of its own: the kernel's functions carry
//! `simd128` (`rs::for_target`). A module with them does not validate on an engine without 128-bit SIMD (every
//! browser of the last years has it); wasm has no run-time test of it.
//!
//! # Safety
//!
//! The operations are `unsafe` as NEON's are: the loads and stores read and write what their pointers name.

pub mod simd128;

// The kernels' preludes at each width (rerail-ukl-vec's `rs::prelude`, checked in), as `neon::w{w}`.
pub mod w16;
pub mod w32;
pub mod w4;
pub mod w8;

#[cfg(test)]
mod tests;
