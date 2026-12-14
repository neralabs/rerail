//! The prelude of kernels' Rust on NEON at each width (`w{w}`: `w` lanes, `w / 4` registers a value): the lanes'
//! indexes, the registers' type `R` and its operators, and the functions of masks, of lanes and of their words that
//! every kernel's module at that width reads (`use rerail_ukl_lanes::neon::w8::*`). Each is written by rerail-ukl-vec's
//! `rs::neon_prelude`, checked in.

pub mod w16;
pub mod w32;
pub mod w4;
pub mod w8;
