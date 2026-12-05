//! What the delta operations' kernels (`mod.rs`) share, each once: their prelude, and their functions' instances,
//! each named by its text (rerail-ukl-vec's `rs::share`). Written by rerail-delta-device's tests: do not edit;
//! `UKL_RS_WRITE=1 cargo test -p rerail-delta-device the_cpu_programs_rust` writes it again.
#![allow(unused, unused_mut, unused_parens, unused_unsafe, unreachable_code, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
/// `BatchP`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BatchP {
	pub w: u32,
	pub ns: u32,
	pub launch: u32,
	pub map_at: u32,
}
const _: () = assert!(size_of::<BatchP>() == 16 && core::mem::offset_of!(BatchP, w) == 0 && core::mem::offset_of!(BatchP, ns) == 4 && core::mem::offset_of!(BatchP, launch) == 8 && core::mem::offset_of!(BatchP, map_at) == 12);

/// `GuardP`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GuardP {
	pub ctl: u32,
	pub n: u32,
	pub negated: u32,
	pub w: u32,
	pub w0: u32,
	pub w1: u32,
	pub w2: u32,
	pub w3: u32,
	pub w4: u32,
	pub w5: u32,
	pub w6: u32,
	pub w7: u32,
}
const _: () = assert!(size_of::<GuardP>() == 48 && core::mem::offset_of!(GuardP, ctl) == 0 && core::mem::offset_of!(GuardP, n) == 4 && core::mem::offset_of!(GuardP, negated) == 8 && core::mem::offset_of!(GuardP, w) == 12 && core::mem::offset_of!(GuardP, w0) == 16 && core::mem::offset_of!(GuardP, w1) == 20 && core::mem::offset_of!(GuardP, w2) == 24 && core::mem::offset_of!(GuardP, w3) == 28 && core::mem::offset_of!(GuardP, w4) == 32 && core::mem::offset_of!(GuardP, w5) == 36 && core::mem::offset_of!(GuardP, w6) == 40 && core::mem::offset_of!(GuardP, w7) == 44);

/// `PhaseP`, as C lays it out.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhaseP {
	pub k: u32,
	pub group: u32,
	pub w: u32,
	pub ns: u32,
	pub ps: u32,
	pub pad: u32,
}
const _: () = assert!(size_of::<PhaseP>() == 24 && core::mem::offset_of!(PhaseP, k) == 0 && core::mem::offset_of!(PhaseP, group) == 4 && core::mem::offset_of!(PhaseP, w) == 8 && core::mem::offset_of!(PhaseP, ns) == 12 && core::mem::offset_of!(PhaseP, ps) == 16 && core::mem::offset_of!(PhaseP, pad) == 20);


pub(super) use super::shared_1::*;
pub(super) use super::shared_2::*;
pub(super) use super::shared_3::*;
pub(super) use super::shared_4::*;
pub(super) use super::shared_5::*;
pub(super) use super::shared_6::*;
pub(super) use super::shared_7::*;
pub(super) use super::shared_8::*;
pub(super) use super::shared_9::*;
pub(super) use super::shared_10::*;
pub(super) use super::shared_11::*;
pub(super) use super::shared_12::*;
pub(super) use super::shared_13::*;
pub(super) use super::shared_14::*;
pub(super) use super::shared_15::*;
pub(super) use super::shared_16::*;
pub(super) use super::shared_17::*;
pub(super) use super::shared_18::*;
pub(super) use super::shared_19::*;
pub(super) use super::shared_20::*;
pub(super) use super::shared_21::*;
pub(super) use super::shared_22::*;
pub(super) use super::shared_23::*;
pub(super) use super::shared_24::*;
pub(super) use super::shared_25::*;
pub(super) use super::shared_26::*;
pub(super) use super::shared_27::*;
pub(super) use super::shared_28::*;
pub(super) use super::shared_29::*;
pub(super) use super::shared_30::*;
pub(super) use super::shared_31::*;
pub(super) use super::shared_32::*;
pub(super) use super::shared_33::*;
pub(super) use super::shared_34::*;
pub(super) use super::shared_35::*;
pub(super) use super::shared_36::*;
pub(super) use super::shared_37::*;
pub(super) use super::shared_38::*;
pub(super) use super::shared_39::*;
pub(super) use super::shared_40::*;
pub(super) use super::shared_41::*;
pub(super) use super::shared_42::*;
pub(super) use super::shared_43::*;
pub(super) use super::shared_44::*;
pub(super) use super::shared_45::*;
pub(super) use super::shared_46::*;
pub(super) use super::shared_47::*;
pub(super) use super::shared_48::*;
pub(super) use super::shared_49::*;
pub(super) use super::shared_50::*;
pub(super) use super::shared_51::*;
pub(super) use super::shared_52::*;
