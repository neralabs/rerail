//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe extern "C" fn ifff614a880728ab9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	v1 = k;
	v8 = i427126a955b2d47f(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = i876a113f88796471(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, v10, ((v8 as u32)), 2u32, 3u32, a3);
	return v12;
}

