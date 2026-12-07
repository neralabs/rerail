//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i10f59703cba978ae(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie0c400e70837d0e1(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i113ea35dac10a989(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	if4f35218676996aa(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_source_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i114ca51cd276dc05(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i3bb72580ac48e99c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_seed_seed_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i116728b535cddfbb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i198ed3497d2ca2cf(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11bbed4a5313de43(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = id17fc799fd676bf4(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11d65065709ea9ed(cx: &Cx, fp: *mut u8, k: R<1>, a1: R<2>, a2: u32) -> R<1> {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v37: u32;
	'b3: {
		v4 = k;
		v11 = (l64(a1)[first(&v4) & 15] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a1, splat64(8u64 as u64)), v4);
			v25 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v18, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v26 = lda_u32(a1, v4);
			v31 = add64(add64(v25, mul64(cat_w(mul_r(v26, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32_o(add64(v31, splat64((((a2 as u64)).wrapping_mul(4u64)) as u64)), v4);
			v39 = v35;
			break 'b3;
		} else {
			v37 = i95fd05e84998c9d9(cx, fp.wrapping_add(0), v4, v11, a2);
			v39 = splat(v37 as u32);
			break 'b3;
		}
	}
	return v39;
}

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i11e9c61a341a591c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i32390647eda288aa(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i093add83cddae7ae(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `fx_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i123aacb1d92135e6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: u32, a5: u32, a6: R<2>, a7: u64) {
	let mut v3: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	v3 = k;
	v23 = lda_u32(add64(a1, splat64(352u64 as u64)), v3);
	v25 = lda_u32(add64(a1, splat64(364u64 as u64)), v3);
	v27 = lda_u32(add64(a1, splat64(368u64 as u64)), v3);
	v28 = fla((fp as u64).wrapping_add(3584), 56);
	v29 = add64(splat64(a7 as u64), v28);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a2, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a6, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a3 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a4 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v23, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v25, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v27, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a5 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	return ;
}

/// `wv_xval`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1248f387af40e92f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v11 = (l64(a0)[first(&v1) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v1);
				v21 = lda_u32_o(add64(v18, cat_w(a2, R([vdupq_n_u32(0); 1]))), v1);
				v23 = ceq_r(v21, splat(2u32 as u32));
				v24 = and_r(v1, v23);
				v25 = bic_r(v1, v23);
				v26 = any(&v24);
				if v26 {
					v32 = lda_u64(v17, v24);
					v36 = lda_u32_o(add64(v32, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v24);
					v37 = ia0a5e8b1d2dd8f39(cx, fp.wrapping_add(10240), v24, a0, a1, v36);
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = any(&v25);
			if v41 {
				v43 = lda_u64(v17, v25);
				v47 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v25);
				v48 = cat_w(v47, R([vdupq_n_u32(0); 1]));
				v52 = lda_u32_o(add64(v43, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v25);
				v57 = bsl_w(v25, orr_r(v48, shl64(cat_w(v52, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v40);
				v30 = v57;
				break 'b5;
			} else {
				v30 = v40;
				break 'b5;
			}
		} else {
			v28 = i9a8195e367761452(cx, fp.wrapping_add(0), v1, v11, a1, a2);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i124a139328cf806b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `merge_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1252d9b0b22cca52(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `ch_fn_swap`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i127265e136b787bb(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v10 = add_r(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a1)), splat(4u32 as u32));
	v13 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	return cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v13.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
}

/// `member_kills`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12dc80e6063f4e22(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: bool;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v17: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = i336d5b7d0b746f8d(cx, fp.wrapping_add(6144), v0, a0, a1, a3);
			v12 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i7681f8d06a8ecc60(cx, fp.wrapping_add(6144), v0, a0, a2, a3);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 1]));
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12e8bda26b5308b7(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v27: R<1>;
	let mut v58: R<1>;
	let mut v84: u32;
	let mut v86: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v93: u64;
	let mut v95: u32;
	let mut v99: u32;
	let mut v103: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: bool;
	let mut v124: bool;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: R<1>;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v165: R<1>;
	let mut v166: u32;
	let mut v167: bool;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v237: R<1>;
	let mut v238: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v183: u32;
	let mut v187: u32;
	let mut v188: bool;
	let mut v239: bool;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v248: u32;
	let mut v251: u64;
	let mut v252: u32;
	let mut v254: bool;
	let mut v291: bool;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v215: R<1>;
	let mut v259: u32;
	let mut v264: u32;
	let mut v268: u32;
	let mut v269: bool;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v339: R<1>;
	let mut v340: u32;
	let mut v227: bool;
	let mut v228: R<1>;
	let mut v231: R<1>;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: u32;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v300: u32;
	let mut v304: u32;
	let mut v305: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v311: u32;
	let mut v313: bool;
	let mut v341: bool;
	let mut v232: R<1>;
	let mut v234: u32;
	let mut v278: u32;
	let mut v316: bool;
	let mut v317: R<1>;
	let mut v320: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v374: R<1>;
	let mut v375: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v350: u32;
	let mut v354: u32;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v381: bool;
	let mut v286: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v396: u32;
	let mut v399: u32;
	let mut v403: u32;
	let mut v407: u32;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: bool;
	let mut v336: u32;
	let mut v371: u32;
	let mut v416: bool;
	let mut v427: R<1>;
	let mut v428: u32;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v552: R<1>;
	let mut v555: R<1>;
	let mut v556: u32;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v434: bool;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v569: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v544: u32;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: bool;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v447: u32;
	let mut v451: u32;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v465: u32;
	let mut v467: R<1>;
	let mut v468: R<1>;
	let mut v471: u32;
	let mut v586: u32;
	let mut v589: u32;
	let mut v593: u32;
	let mut v597: u32;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v605: R<1>;
	let mut v606: i64;
	let mut v607: i32;
	let mut v608: i64;
	let mut v609: u32;
	let mut v610: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: R<1>;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v914: u64;
	let mut v915: u32;
	let mut v943: R<1>;
	let mut v944: R<1>;
	let mut v945: bool;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v633: bool;
	let mut v647: R<1>;
	let mut v648: u32;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v956: u64;
	let mut v958: u32;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v541: u32;
	let mut v492: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v657: bool;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v500: bool;
	let mut v503: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: bool;
	let mut v911: u32;
	let mut v517: u32;
	let mut v521: u32;
	let mut v522: bool;
	let mut v523: R<1>;
	let mut v524: R<1>;
	let mut v525: bool;
	let mut v528: R<1>;
	let mut v508: R<1>;
	let mut v511: R<1>;
	let mut v665: u32;
	let mut v670: u32;
	let mut v674: u32;
	let mut v675: u32;
	let mut v679: u32;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v693: u32;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v699: u32;
	let mut v534: bool;
	let mut v535: R<1>;
	let mut v538: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v532: R<1>;
	let mut v539: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v716: R<1>;
	let mut v717: bool;
	let mut v721: u64;
	let mut v722: u32;
	let mut v725: R<1>;
	let mut v726: u32;
	let mut v727: R<1>;
	let mut v908: u32;
	let mut v728: bool;
	let mut v756: bool;
	let mut v730: R<1>;
	let mut v760: R<1>;
	let mut v763: R<1>;
	let mut v731: R<1>;
	let mut v736: R<1>;
	let mut v737: bool;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v742: R<1>;
	let mut v745: u64;
	let mut v746: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v750: u32;
	let mut v751: R<1>;
	let mut v752: u32;
	let mut v754: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v766: bool;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v768: bool;
	let mut v871: R<1>;
	let mut v872: u32;
	let mut v873: R<1>;
	let mut v808: R<1>;
	let mut v810: R<1>;
	let mut v815: bool;
	let mut v776: u32;
	let mut v778: R<1>;
	let mut v781: R<1>;
	let mut v874: bool;
	let mut v820: u32;
	let mut v821: u32;
	let mut v822: bool;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v828: R<1>;
	let mut v782: R<1>;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v786: bool;
	let mut v879: R<1>;
	let mut v880: R<1>;
	let mut v881: bool;
	let mut v876: R<1>;
	let mut v834: bool;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v829: R<1>;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v788: u32;
	let mut v884: R<1>;
	let mut v887: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v894: bool;
	let mut v839: R<1>;
	let mut v842: R<1>;
	let mut v844: R<1>;
	let mut v850: R<1>;
	let mut v897: u32;
	let mut v900: R<1>;
	let mut v902: R<2>;
	let mut v903: R<1>;
	let mut v851: bool;
	let mut v856: R<1>;
	let mut v858: R<1>;
	let mut v864: R<1>;
	let mut v866: R<1>;
	v27 = k;
	v58 = R([vdupq_n_u32(0); 1]);
	v84 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v87 = (((a3 as u64)) as *const u32).read_unaligned();
	v88 = (fp as u64).wrapping_add(7936);
	v89 = (fp as u64).wrapping_add(61440);
	ic086693179f2f1dc(cx, fp.wrapping_add(44544), v27, v88.wrapping_sub(v89));
	v92 = fla((fp as u64).wrapping_add(7936), 176);
	v93 = (l64(v92)[first(&v27) & 15] as u64);
	core::ptr::copy((v93 as u64) as *const u8, (v88 as u64) as *mut u8, 176);
	v95 = if762121b01fc084b(cx, fp.wrapping_add(44544), v27, a27);
	if ((v95 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v99 = id2ad57e00e046617(cx, fp.wrapping_add(44544), v27, v95);
			v103 = a1.wrapping_add((((v95.wrapping_mul(v84) as u64)).wrapping_mul(4u64)));
			v106 = a2.wrapping_add(((v95.wrapping_mul(v86) as u64)));
			v112 = ((v95.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v113 = a4.wrapping_add(v112);
			v114 = a5.wrapping_add(v112);
			v115 = v114.wrapping_add(360u64);
			v116 = (((v115 as u64)) as *const u32).read_unaligned();
			v117 = (v116 != 0u32);
			if v117 {
				v124 = v117;
				break 'b5;
			} else {
				v121 = (((v114.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v122 = (v121 != 0u32);
				v124 = v122;
				break 'b5;
			}
		}
		if v124 {
			return ;
		} else {
			v129 = add_r(splat(a27.wrapping_sub(v99).wrapping_mul(16u32) as u32), a28);
			v134 = (((v113.wrapping_add((((0u32.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v136 = cge_r(v129, splat(v134 as u32));
			v137 = and_r(v27, v136);
			v138 = bic_r(v27, v137);
			v139 = any(&v138);
			if v139 {
				v142 = cne_r(v129, splat(0u32 as u32));
				v143 = and_r(v138, v142);
				v144 = orr_r(v137, v143);
				v145 = bic_r(v138, v144);
				v146 = any(&v145);
				if v146 {
					v149 = (fp as u64).wrapping_add(26880);
					v150 = (fp as u64).wrapping_add(59392);
					i2db81584aa3714a2(cx, fp.wrapping_add(44544), v145, v88, v106, v149.wrapping_sub(v150));
					v154 = (((v149.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
					v156 = (((v103.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v157 = icf4e1a1928d3c175(cx, fp.wrapping_add(44544), v145, v88, v156);
					v158 = id8e6cd37c12444da(cx, fp.wrapping_add(44544), v145, v88, v106);
					v160 = (((v157.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v161 = v157.wrapping_add(504u64);
					v162 = (((v161 as u64)) as *const u32).read_unaligned();
					(v165, v166) = (v145, 0u32);
					'l12: loop {
						'b17: {
							v167 = any(&v165);
							if v167 {
								v170 = splat(if ((v166 < v158)) { u32::MAX } else { 0 });
								v171 = and_r(v165, v170);
								v172 = any(&v171);
								if v172 {
									'b22: {
										v176 = 2784u32.wrapping_add(16u32.wrapping_mul(v166));
										v179 = (((v157.wrapping_add(((v176 as u64))) as u64)) as *const u32).read_unaligned();
										v183 = (((v157.wrapping_add(((v176.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v187 = (((v157.wrapping_add(((v176.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (v187 == 0u32);
										if v188 {
											v192 = bsl_r(v171, splat(if ((v183 > 0u32)) { u32::MAX } else { 0 }), splat(if v188 { u32::MAX } else { 0 }));
											v195 = v192;
											break 'b22;
										} else {
											v195 = splat(if v188 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									'b34: {
										v196 = v195;
										v197 = and_r(v171, v196);
										v198 = any(&v197);
										if v198 {
											'b39: {
												v204 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v179)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v157.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												v210 = splat(if v209 { u32::MAX } else { 0 });
												v211 = and_r(v197, v210);
												v212 = any(&v211);
												if v212 {
													v227 = if2e464d386ad9d37(cx, fp.wrapping_add(44544), v211, v157, v204);
													v228 = bsl_r(v211, splat(if v227 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v231 = v228;
													break 'b39;
												} else {
													v231 = splat(if v209 { u32::MAX } else { 0 });
													break 'b39;
												}
											}
											v232 = bsl_r(v197, v231, splat(if false { u32::MAX } else { 0 }));
											v215 = v232;
											break 'b34;
										} else {
											v215 = splat(if false { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v218 = v157.wrapping_add(((v176.wrapping_add(8u32) as u64)));
									v219 = v215;
									v220 = bic_r(v171, v219);
									v222 = (words1(bsl_r(v220, splat(0u32 as u32), splat(1u32 as u32)))[first(&v171) & 15] as u32);
									(((v218 as u64)) as *mut u32).write_unaligned(v222);
									v224 = bic_r(v171, v144);
									v225 = any(&v224);
									if v225 {
										v234 = v166.wrapping_add(1u32);
										(v165, v166) = (v224, v234);
										continue 'l12;
									} else {
										(v237, v238) = (v145, 0u32);
										break 'b17;
									}
								} else {
									(v237, v238) = (v145, 0u32);
									break 'b17;
								}
							} else {
								(v237, v238) = (v145, 0u32);
								break 'b17;
							}
						}
						'l17: loop {
							'b25: {
								v239 = any(&v237);
								if v239 {
									v242 = splat(if ((v238 < v158)) { u32::MAX } else { 0 });
									v243 = and_r(v237, v242);
									v244 = any(&v243);
									if v244 {
										'b35: {
											v248 = 2784u32.wrapping_add(16u32.wrapping_mul(v238));
											v251 = v157.wrapping_add(((v248.wrapping_add(8u32) as u64)));
											v252 = (((v251 as u64)) as *const u32).read_unaligned();
											v254 = (((v252 & 1u32)) != 0u32);
											if v254 {
												v259 = (((v157.wrapping_add(((v248 as u64))) as u64)) as *const u32).read_unaligned();
												v264 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v259)) as u64))) as u64)) as *const u32).read_unaligned();
												v268 = (((v157.wrapping_add(((v264.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v269 = id01adf3c515e9a5b(cx, fp.wrapping_add(46592), v243, v157, v158, v160, v268, v268);
												v270 = bsl_r(v243, splat(if v269 { u32::MAX } else { 0 }), splat(if v254 { u32::MAX } else { 0 }));
												v273 = v270;
												break 'b35;
											} else {
												v273 = splat(if v254 { u32::MAX } else { 0 });
												break 'b35;
											}
										}
										'b48: {
											v274 = v273;
											v275 = and_r(v243, v274);
											v276 = any(&v275);
											if v276 {
												v278 = (((v251 as u64)) as *const u32).read_unaligned();
												(((v251 as u64)) as *mut u32).write_unaligned(((v278 | 2u32)));
												break 'b48;
											} else {
												break 'b48;
											}
										}
										v283 = bic_r(v243, v144);
										v284 = any(&v283);
										if v284 {
											v286 = v238.wrapping_add(1u32);
											(v237, v238) = (v283, v286);
											continue 'l17;
										} else {
											(v289, v290) = (v145, 0u32);
											break 'b25;
										}
									} else {
										(v289, v290) = (v145, 0u32);
										break 'b25;
									}
								} else {
									(v289, v290) = (v145, 0u32);
									break 'b25;
								}
							}
							'l25: loop {
								'b38: {
									v291 = any(&v289);
									if v291 {
										v294 = splat(if ((v290 < v158)) { u32::MAX } else { 0 });
										v295 = and_r(v289, v294);
										v296 = any(&v295);
										if v296 {
											'b49: {
												v300 = 2784u32.wrapping_add(16u32.wrapping_mul(v290));
												v304 = (((v157.wrapping_add(((v300.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v305 = (v304 == 0u32);
												v306 = splat(if v305 { u32::MAX } else { 0 });
												v307 = and_r(v295, v306);
												v311 = (((base_on(&v307, (v157.wrapping_add(((v300.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v313 = (v305 & ((v311 > 0u32)));
												if v313 {
													v316 = i4171421778da960e(cx, fp.wrapping_add(44544), v295, v157, v158, v160, v290);
													v317 = bsl_r(v295, splat(if v316 { u32::MAX } else { 0 }), splat(if v313 { u32::MAX } else { 0 }));
													v320 = v317;
													break 'b49;
												} else {
													v320 = splat(if v313 { u32::MAX } else { 0 });
													break 'b49;
												}
											}
											'b61: {
												v321 = v320;
												v322 = and_r(v295, v321);
												v323 = any(&v322);
												if v323 {
													v327 = v157.wrapping_add(((v300.wrapping_add(8u32) as u64)));
													v328 = (((v327 as u64)) as *const u32).read_unaligned();
													(((v327 as u64)) as *mut u32).write_unaligned(((v328 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v333 = bic_r(v295, v144);
											v334 = any(&v333);
											if v334 {
												v336 = v290.wrapping_add(1u32);
												(v289, v290) = (v333, v336);
												continue 'l25;
											} else {
												(v339, v340) = (v145, 0u32);
												break 'b38;
											}
										} else {
											(v339, v340) = (v145, 0u32);
											break 'b38;
										}
									} else {
										(v339, v340) = (v145, 0u32);
										break 'b38;
									}
								}
								'l38: loop {
									'b52: {
										v341 = any(&v339);
										if v341 {
											v344 = splat(if ((v340 < v158)) { u32::MAX } else { 0 });
											v345 = and_r(v339, v344);
											v346 = any(&v345);
											if v346 {
												'b62: {
													v350 = 2784u32.wrapping_add(16u32.wrapping_mul(v340));
													v354 = (((v157.wrapping_add(((v350.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v357 = splat(if ((((v354 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v358 = and_r(v345, v357);
													v359 = any(&v358);
													if v359 {
														(((v157.wrapping_add(((v350.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v368 = bic_r(v345, v144);
												v369 = any(&v368);
												if v369 {
													v371 = v340.wrapping_add(1u32);
													(v339, v340) = (v368, v371);
													continue 'l38;
												} else {
													(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b52;
												}
											} else {
												(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b52;
											}
										} else {
											(v374, v375, v376, v377, v378, v379, v380) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b52;
										}
									}
									'l52: loop {
										'b65: {
											v381 = any(&v374);
											if v381 {
												v390 = splat(if ((v375 < v158)) { u32::MAX } else { 0 });
												v391 = and_r(v374, v390);
												v392 = any(&v391);
												if v392 {
													'b75: {
														v396 = 2784u32.wrapping_add(16u32.wrapping_mul(v375));
														v399 = (((v157.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
														v403 = (((v157.wrapping_add(((v396.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v407 = (((v157.wrapping_add(((v396.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v409 = splat(if ((v407 != 0u32)) { u32::MAX } else { 0 });
														v410 = and_r(v391, v409);
														v411 = bic_r(v391, v410);
														v412 = bic_r(v411, v144);
														v413 = any(&v412);
														if v413 {
															v416 = ibaa39831924aa0e7(cx, fp.wrapping_add(44544), v412, v157, v158, v160, v375);
															(v427, v428, v429, v430, v431, v432, v433) = (v412, 0u32, v376, v377, v378, v379, v380);
															'l74: loop {
																v434 = any(&v427);
																if v434 {
																	v437 = splat(if ((v428 < v403)) { u32::MAX } else { 0 });
																	v438 = and_r(v427, v437);
																	v439 = any(&v438);
																	if v439 {
																		'b100: {
																			'b96: {
																				v447 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v399.wrapping_add(v428))) as u64))) as u64)) as *const u32).read_unaligned();
																				v451 = (((v157.wrapping_add(((v447.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v453 = splat(if ((v451 == 0u32)) { u32::MAX } else { 0 });
																				v454 = and_r(v438, v453);
																				v455 = bic_r(v438, v454);
																				v457 = splat(if ((v451 == 2u32)) { u32::MAX } else { 0 });
																				v458 = and_r(v455, v457);
																				v459 = bsl_r(v458, splat(3u32 as u32), splat(0u32 as u32));
																				v460 = orr_r(v454, v458);
																				v461 = bic_r(v455, v460);
																				v465 = (((base_on(&v461, (v157.wrapping_add(((v447.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v467 = splat(if ((v465 == 4294967295u32)) { u32::MAX } else { 0 });
																				v468 = bic_r(v461, v467);
																				v471 = (words1(bsl_r(v461, bsl_r(v468, splat(2u32 as u32), splat(1u32 as u32)), v459))[first(&v438) & 15] as u32);
																				if v416 {
																					if ((v471 == 3u32)) {
																						(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																						break 'b100;
																					} else {
																						break 'b96;
																					}
																				} else {
																					break 'b96;
																				}
																			}
																			if v439 {
																				'b114: {
																					if ((v471 == 0u32)) {
																						v492 = bsl_r(v438, add_r(v429, splat(1u32 as u32)), v429);
																						(v496, v497, v498, v499) = (v492, v430, v431, v432);
																						break 'b114;
																					} else {
																						if ((v471 == 1u32)) {
																							v503 = bsl_r(v438, add_r(v430, splat(1u32 as u32)), v430);
																							(v496, v497, v498, v499) = (v429, v503, v431, v432);
																							break 'b114;
																						} else {
																							if ((v471 == 2u32)) {
																								v508 = bsl_r(v438, add_r(v431, splat(1u32 as u32)), v431);
																								(v496, v497, v498, v499) = (v429, v430, v508, v432);
																								break 'b114;
																							} else {
																								v511 = bsl_r(v438, add_r(v432, splat(1u32 as u32)), v432);
																								(v496, v497, v498, v499) = (v429, v430, v431, v511);
																								break 'b114;
																							}
																						}
																					}
																				}
																				'b129: {
																					v500 = (v471 == 2u32);
																					if v500 {
																						'b132: {
																							v517 = (((v157.wrapping_add(((v447.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v521 = (((v157.wrapping_add(((v447.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v522 = (v517 == v521);
																							v523 = splat(if v522 { u32::MAX } else { 0 });
																							v524 = bic_r(v438, v523);
																							v525 = any(&v524);
																							if v525 {
																								v534 = id01adf3c515e9a5b(cx, fp.wrapping_add(46592), v524, v157, v158, v160, v517, v521);
																								v535 = bsl_r(v524, splat(if v534 { u32::MAX } else { 0 }), splat(if v522 { u32::MAX } else { 0 }));
																								v538 = v535;
																								break 'b132;
																							} else {
																								v538 = splat(if v522 { u32::MAX } else { 0 });
																								break 'b132;
																							}
																						}
																						v539 = bsl_r(v438, v538, splat(if v500 { u32::MAX } else { 0 }));
																						v528 = v539;
																						break 'b129;
																					} else {
																						v528 = splat(if v500 { u32::MAX } else { 0 });
																						break 'b129;
																					}
																				}
																				v529 = v528;
																				v530 = and_r(v438, v529);
																				v532 = bsl_r(v530, add_r(v433, splat(1u32 as u32)), v433);
																				(v480, v481, v482, v483, v484) = (v496, v497, v498, v499, v532);
																				break 'b100;
																			} else {
																				(v480, v481, v482, v483, v484) = (v429, v430, v431, v432, v433);
																				break 'b100;
																			}
																		}
																		v485 = bic_r(v438, v144);
																		v486 = any(&v485);
																		if v486 {
																			v541 = v428.wrapping_add(1u32);
																			(v427, v428, v429, v430, v431, v432, v433) = (v485, v541, v480, v481, v482, v483, v484);
																			continue 'l74;
																		} else {
																			(v419, v420, v421, v422, v423) = (v480, v481, v482, v483, v484);
																			break 'b75;
																		}
																	} else {
																		(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																		break 'b75;
																	}
																} else {
																	(v419, v420, v421, v422, v423) = (v429, v430, v431, v432, v433);
																	break 'b75;
																}
															}
														} else {
															(v419, v420, v421, v422, v423) = (v376, v377, v378, v379, v380);
															break 'b75;
														}
													}
													v424 = bic_r(v391, v144);
													v425 = any(&v424);
													if v425 {
														v544 = v375.wrapping_add(1u32);
														(v374, v375, v376, v377, v378, v379, v380) = (v424, v544, v419, v420, v421, v422, v423);
														continue 'l52;
													} else {
														(v383, v384, v385, v386, v387) = (v419, v420, v421, v423, v422);
														break 'b65;
													}
												} else {
													(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
													break 'b65;
												}
											} else {
												(v383, v384, v385, v386, v387) = (v376, v377, v378, v380, v379);
												break 'b65;
											}
										}
										if v146 {
											v548 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v383));
											v550 = add_r(v548, mul_r(splat(4u32 as u32), v384));
											v552 = add_r(v550, mul_r(splat(4u32 as u32), v385));
											(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v145, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v386, splat(0u32 as u32));
											'l76: loop {
												'b87: {
													v569 = any(&v555);
													if v569 {
														v580 = splat(if ((v556 < v158)) { u32::MAX } else { 0 });
														v581 = and_r(v555, v580);
														v582 = any(&v581);
														if v582 {
															'b97: {
																v586 = 2784u32.wrapping_add(16u32.wrapping_mul(v556));
																v589 = (((v157.wrapping_add(((v586 as u64))) as u64)) as *const u32).read_unaligned();
																v593 = (((v157.wrapping_add(((v586.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v597 = (((v157.wrapping_add(((v586.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v599 = splat(if ((v597 != 0u32)) { u32::MAX } else { 0 });
																v600 = and_r(v581, v599);
																v601 = any(&v600);
																if v601 {
																	v605 = bsl_r(v600, add_r(v557, splat(1u32 as u32)), v557);
																	v606 = i49c8a6a7470739b9(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 0u32);
																	v607 = (v606 as i32);
																	v608 = i49c8a6a7470739b9(cx, fp.wrapping_add(44544), v600, v88, v154, v556, 1u32);
																	v609 = (v608 as u32);
																	v610 = ceq_r(v558, splat(0u32 as u32));
																	v612 = orr_r(v610, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(splat(v607 as u32).0[r]), vreinterpretq_s32_u32(v559.0[r])) }]));
																	v613 = ceq_r(splat(v607 as u32), v559);
																	v617 = orr_r(v612, and_r(v613, clt_r(splat(v609 as u32), v560)));
																	v618 = and_r(v600, v617);
																	v619 = bsl_r(v618, splat(v607 as u32), v559);
																	v620 = bsl_r(v618, splat(v609 as u32), v560);
																	v621 = bsl_r(v618, splat(v597 as u32), v558);
																	(v624, v625, v626, v627, v628) = (v600, v605, v621, v619, v620);
																	break 'b97;
																} else {
																	(v624, v625, v626, v627, v628) = (v58, v557, v558, v559, v560);
																	break 'b97;
																}
															}
															'b111: {
																v629 = bic_r(v581, v624);
																v630 = bic_r(v629, v144);
																v631 = any(&v630);
																if v631 {
																	v633 = ibaa39831924aa0e7(cx, fp.wrapping_add(44544), v630, v157, v158, v160, v556);
																	(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v630, 0u32, v561, v562, v563, v564, v565, v566, v567, v568);
																	'l110: loop {
																		v657 = any(&v647);
																		if v657 {
																			v660 = splat(if ((v648 < v593)) { u32::MAX } else { 0 });
																			v661 = and_r(v647, v660);
																			v662 = any(&v661);
																			if v662 {
																				'b136: {
																					'b135: {
																						v665 = v589.wrapping_add(v648);
																						v670 = (((v157.wrapping_add(((v160.wrapping_add(4u32.wrapping_mul(v665)) as u64))) as u64)) as *const u32).read_unaligned();
																						v674 = (((v157.wrapping_add(((v670.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v675 = v670.wrapping_add(48u32);
																						v679 = (((v157.wrapping_add(((v670.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																						v681 = splat(if ((v679 == 0u32)) { u32::MAX } else { 0 });
																						v682 = and_r(v661, v681);
																						v683 = bic_r(v661, v682);
																						v685 = splat(if ((v679 == 2u32)) { u32::MAX } else { 0 });
																						v686 = and_r(v683, v685);
																						v687 = bsl_r(v686, splat(3u32 as u32), splat(0u32 as u32));
																						v688 = orr_r(v682, v686);
																						v689 = bic_r(v683, v688);
																						v693 = (((base_on(&v689, (v157.wrapping_add(((v670.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v695 = splat(if ((v693 == 4294967295u32)) { u32::MAX } else { 0 });
																						v696 = bic_r(v689, v695);
																						v699 = (words1(bsl_r(v689, bsl_r(v696, splat(2u32 as u32), splat(1u32 as u32)), v687))[first(&v661) & 15] as u32);
																						if v633 {
																							if ((v699 == 3u32)) {
																								(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																								break 'b136;
																							} else {
																								break 'b135;
																							}
																						} else {
																							break 'b135;
																						}
																					}
																					if v662 {
																						v721 = v157.wrapping_add(((v670.wrapping_add(8u32) as u64)));
																						v722 = (((v721 as u64)) as *const u32).read_unaligned();
																						(v725, v726, v727) = (v661, 0u32, splat(4294967295u32 as u32));
																						'l141: loop {
																							'b146: {
																								v728 = any(&v725);
																								if v728 {
																									'b147: {
																										v756 = (v726 < 8u32);
																										if v756 {
																											v760 = bsl_r(v725, ceq_r(v727, splat(4294967295u32 as u32)), splat(if v756 { u32::MAX } else { 0 }));
																											v763 = v760;
																											break 'b147;
																										} else {
																											v763 = splat(if v756 { u32::MAX } else { 0 });
																											break 'b147;
																										}
																									}
																									v764 = v763;
																									v765 = and_r(v725, v764);
																									v766 = any(&v765);
																									if v766 {
																										'b160: {
																											v768 = (v722 != 0u32);
																											if v768 {
																												v776 = (((v157.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v726))) as u64))) as u64)) as *const u32).read_unaligned();
																												v778 = bsl_r(v765, splat(if ((v776 == v722)) { u32::MAX } else { 0 }), splat(if v768 { u32::MAX } else { 0 }));
																												v781 = v778;
																												break 'b160;
																											} else {
																												v781 = splat(if v768 { u32::MAX } else { 0 });
																												break 'b160;
																											}
																										}
																										v782 = v781;
																										v783 = and_r(v765, v782);
																										v784 = bsl_r(v783, splat(v726 as u32), v727);
																										v785 = bic_r(v765, v144);
																										v786 = any(&v785);
																										if v786 {
																											v788 = v726.wrapping_add(1u32);
																											(v725, v726, v727) = (v785, v788, v784);
																											continue 'l141;
																										} else {
																											v730 = v784;
																											break 'b146;
																										}
																									} else {
																										v730 = v727;
																										break 'b146;
																									}
																								} else {
																									v730 = v727;
																									break 'b146;
																								}
																							}
																							'b152: {
																								v731 = bic_r(v661, v144);
																								if any(&v731) { (((v157.wrapping_add(((v670.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v730)[last(&v731)] as u32)); }
																								v736 = ceq_r(v730, splat(4294967295u32 as u32));
																								v737 = (v699 == 0u32);
																								v739 = and_r(v736, splat(if v737 { u32::MAX } else { 0 }));
																								v740 = and_r(v731, v739);
																								v742 = bsl_r(v740, add_r(v649, splat(1u32 as u32)), v649);
																								v745 = v157.wrapping_add(((v670.wrapping_add(28u32) as u64)));
																								v746 = (((base_on(&v731, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v748 = cgt_r(splat(v746 as u32), v650);
																								v749 = and_r(v731, v748);
																								v750 = (((base_on(&v749, (v745 as u64)) as u64)) as *const u32).read_unaligned();
																								v751 = bsl_r(v749, splat(v750 as u32), v650);
																								v752 = i1db8fb321c4dd022(cx, fp.wrapping_add(44544), v731, v157, v670);
																								v754 = bsl_r(v731, add_r(v651, splat(v752 as u32)), v651);
																								if v737 {
																									v792 = bsl_r(v731, add_r(v652, splat(1u32 as u32)), v652);
																									v794 = add_r(splat(v162 as u32), mul_r(splat(4u32 as u32), v652));
																									{ let i = words1(v794); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v801, v802, v803, v804, v805) = (v792, v653, v654, v655, v656);
																									break 'b152;
																								} else {
																									if ((v699 == 1u32)) {
																										v808 = bsl_r(v731, add_r(v653, splat(1u32 as u32)), v653);
																										v810 = add_r(v548, mul_r(splat(4u32 as u32), v653));
																										{ let i = words1(v810); stj_u32(v731, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																										(v801, v802, v803, v804, v805) = (v652, v808, v654, v655, v656);
																										break 'b152;
																									} else {
																										'b165: {
																											v815 = (v699 == 2u32);
																											if v815 {
																												'b171: {
																													v820 = (((base_on(&v731, (v157.wrapping_add(((v675.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																													v821 = (((base_on(&v731, (v721 as u64)) as u64)) as *const u32).read_unaligned();
																													v822 = (v820 == v821);
																													v823 = splat(if v822 { u32::MAX } else { 0 });
																													v824 = bic_r(v731, v823);
																													v825 = any(&v824);
																													if v825 {
																														v834 = id01adf3c515e9a5b(cx, fp.wrapping_add(46592), v824, v157, v158, v160, v820, v821);
																														v835 = bsl_r(v824, splat(if v834 { u32::MAX } else { 0 }), splat(if v822 { u32::MAX } else { 0 }));
																														v838 = v835;
																														break 'b171;
																													} else {
																														v838 = splat(if v822 { u32::MAX } else { 0 });
																														break 'b171;
																													}
																												}
																												v839 = bsl_r(v731, v838, splat(if v815 { u32::MAX } else { 0 }));
																												v828 = v839;
																												break 'b165;
																											} else {
																												v828 = splat(if v815 { u32::MAX } else { 0 });
																												break 'b165;
																											}
																										}
																										'b178: {
																											v829 = v828;
																											v830 = and_r(v731, v829);
																											v831 = bic_r(v731, v829);
																											v832 = any(&v830);
																											if v832 {
																												v842 = bsl_r(v830, add_r(v654, splat(1u32 as u32)), v654);
																												v844 = add_r(v550, mul_r(splat(4u32 as u32), v654));
																												{ let i = words1(v844); stj_u32(v830, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v850 = v842;
																												break 'b178;
																											} else {
																												v850 = v654;
																												break 'b178;
																											}
																										}
																										v851 = any(&v831);
																										if v851 {
																											if v815 {
																												v856 = bsl_r(v831, add_r(v655, splat(1u32 as u32)), v655);
																												v858 = add_r(v550, mul_r(splat(4u32 as u32), v655));
																												{ let i = words1(v858); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v856, v656);
																												break 'b152;
																											} else {
																												v864 = bsl_r(v831, add_r(v656, splat(1u32 as u32)), v656);
																												v866 = add_r(v552, mul_r(splat(4u32 as u32), v656));
																												{ let i = words1(v866); stj_u32(v831, splat(v665 as u32), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v864);
																												break 'b152;
																											}
																										} else {
																											(v801, v802, v803, v804, v805) = (v652, v653, v850, v655, v656);
																											break 'b152;
																										}
																									}
																								}
																							}
																							(v871, v872, v873) = (v731, 0u32, splat(v675 as u32));
																							'l157: loop {
																								'b170: {
																									v874 = any(&v871);
																									if v874 {
																										v879 = splat(if ((v872 < v674)) { u32::MAX } else { 0 });
																										v880 = and_r(v871, v879);
																										v881 = any(&v880);
																										if v881 {
																											v884 = add_r(v873, splat(8u32 as u32));
																											v887 = ld_u32((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v880, v884), 1);
																											v892 = bsl_r(v880, add_r(v873, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v887)))), v873);
																											v893 = bic_r(v880, v144);
																											v894 = any(&v893);
																											if v894 {
																												v897 = v872.wrapping_add(1u32);
																												(v871, v872, v873) = (v893, v897, v892);
																												continue 'l157;
																											} else {
																												v876 = v892;
																												break 'b170;
																											}
																										} else {
																											v876 = v873;
																											break 'b170;
																										}
																									} else {
																										v876 = v873;
																										break 'b170;
																									}
																								}
																								if v633 {
																									v900 = add_r(v876, splat(12u32 as u32));
																									v902 = add64(splat64(v157 as u64), cat_w(v900, R([vdupq_n_u32(0); 1])));
																									v903 = ld_u32(base_on(&v731, 0u64.wrapping_add((v157 as u64))), ix_on(v731, v900), 1);
																									{ let i = words1(v900); stj_u32(v731, orr_r(v903, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v157 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								} else {
																									(v708, v709, v710, v711, v712, v713, v714, v715) = (v742, v751, v754, v801, v802, v803, v804, v805);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v708, v709, v710, v711, v712, v713, v714, v715) = (v649, v650, v651, v652, v653, v654, v655, v656);
																						break 'b136;
																					}
																				}
																				v716 = bic_r(v661, v144);
																				v717 = any(&v716);
																				if v717 {
																					v908 = v648.wrapping_add(1u32);
																					(v647, v648, v649, v650, v651, v652, v653, v654, v655, v656) = (v716, v908, v708, v709, v710, v711, v712, v713, v714, v715);
																					continue 'l110;
																				} else {
																					(v636, v637, v638, v639, v640, v641, v642, v643) = (v708, v709, v710, v711, v712, v713, v714, v715);
																					break 'b111;
																				}
																			} else {
																				(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																				break 'b111;
																			}
																		} else {
																			(v636, v637, v638, v639, v640, v641, v642, v643) = (v649, v650, v651, v652, v653, v654, v655, v656);
																			break 'b111;
																		}
																	}
																} else {
																	(v636, v637, v638, v639, v640, v641, v642, v643) = (v561, v562, v563, v564, v565, v566, v567, v568);
																	break 'b111;
																}
															}
															v644 = bic_r(v581, v144);
															v645 = any(&v644);
															if v645 {
																v911 = v556.wrapping_add(1u32);
																(v555, v556, v557, v558, v559, v560, v561, v562, v563, v564, v565, v566, v567, v568) = (v644, v911, v625, v626, v627, v628, v636, v637, v638, v639, v640, v641, v642, v643);
																continue 'l76;
															} else {
																(v571, v572, v573, v574, v575, v576, v577) = (v625, v637, v636, v638, v626, v627, v628);
																break 'b87;
															}
														} else {
															(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
															break 'b87;
														}
													} else {
														(v571, v572, v573, v574, v575, v576, v577) = (v557, v562, v561, v563, v558, v559, v560);
														break 'b87;
													}
												}
												if v146 {
													'b105: {
														v914 = v157.wrapping_add(476u64);
														v915 = i165189c2a8d57ede(cx, fp.wrapping_add(44544), v145, v157, v158);
														(((v914 as u64)) as *mut u32).write_unaligned(v915);
														(((v157.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v571)[last(&v145)] as u32));
														(((v157.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v572)[last(&v145)] as u32));
														(((v157.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v383)[last(&v145)] as u32));
														(((v161 as u64)) as *mut u32).write_unaligned(v162);
														(((v157.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v384)[last(&v145)] as u32));
														(((v157.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v548)[last(&v145)] as u32));
														(((v157.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v385)[last(&v145)] as u32));
														(((v157.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v550)[last(&v145)] as u32));
														(((v157.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v387)[last(&v145)] as u32));
														(((v157.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v552)[last(&v145)] as u32));
														(((v157.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v573)[last(&v145)] as u32));
														(((v157.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v386)[last(&v145)] as u32));
														(((v157.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v574)[last(&v145)] as u32));
														v943 = cne_r(v575, splat(0u32 as u32));
														v944 = and_r(v145, v943);
														v945 = any(&v944);
														if v945 {
															(((v157.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v575)[last(&v944)] as u32));
															(((v157.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v576)[last(&v944)] as i32));
															(((v157.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v577)[last(&v944)] as u32));
															break 'b105;
														} else {
															break 'b105;
														}
													}
													v956 = v114.wrapping_add(412u64);
													v958 = (((v157.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
													(((v956 as u64)) as *mut u32).write_unaligned(v958.wrapping_sub(320u32));
													v962 = cne_r(v571, splat(0u32 as u32));
													v963 = and_r(v145, v962);
													v964 = any(&v963);
													if v964 {
														(((v115 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v575))[last(&v963)] as u32));
														return ;
													} else {
														return ;
													}
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								}
							}
						}
					}
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i12f18d3a4d918b86(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v40: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(46080);
		i4d5034dab9246b1a(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v3, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i46e847efe76c9464(cx, fp.wrapping_add(26112), v3, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v40 = 0u32;
			break 'b3;
		} else {
			v33 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v33 as u64) as *mut u8, 216);
			v35 = (fp as u64).wrapping_add(26296);
			v36 = (((v35 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

/// `wv_flips`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1344785592b77c14(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = add_r(a2, splat(12u32 as u32));
		v28 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v1, v25), 1);
		v33 = ceq_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = (a5 > (0i64 as i32));
				if v38 {
					v45 = 3u32;
					break 'b6;
				} else {
					v45 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v46 = mul_r(splat(8u32 as u32), a3);
				v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v45 as u32))));
				v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v49), 1);
				if v38 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v59 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v56 as u32))));
				v62 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v59), 1);
				v63 = ife6b7f69054762cf(cx, fp.wrapping_add(11264), v35, a0, a1, a2, a3, v52, a4, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v35, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ife6b7f69054762cf(cx, fp.wrapping_add(11264), v66, a0, a1, a2, a3, v52, a4, v52);
					v71 = bsl_r(v66, ceq_r(v69, a4), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v35, v74, splat(if true { u32::MAX } else { 0 }));
			v41 = v75;
			break 'b5;
		} else {
			v41 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `uglycl_gate_run`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i134683c24e0faa1a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<1>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u64;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v50: u32;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 1]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as u64);
		v6 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v7 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v8 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v9 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v13 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(28) as *const u32).read_unaligned();
		if ((v29 != 0)) {
			v36 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v40 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v36 >= v40)) {
				return;
			} else {
				v45 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v50 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v45 >= v50)) {
					return;
				} else {
					v54 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v59 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v54 >= v59)) {
						return;
					} else {
						break 'b5;
					}
				}
			}
		} else {
			break 'b5;
		}
	}
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id3e5dd0bdd3f964a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13557746bfa76764(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u32;
	let mut v30: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u64;
	let mut v47: u32;
	let mut v54: u32;
	let mut v52: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(52736);
		i4d5034dab9246b1a(cx, fp.wrapping_add(32768), v3, a0, a1, a2, true, v13.wrapping_sub(v14));
		v18 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(21248);
		v23 = (fp as u64).wrapping_add(35840);
		i46e847efe76c9464(cx, fp.wrapping_add(32768), v3, v21, v18, v22.wrapping_sub(v23));
		v26 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v26);
		v29 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v30 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v3, a0, v29);
		v31 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v33 = (((v31 as u64)) as *const u64).read_unaligned();
		v35 = (((v33.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v36 = (fp as u64).wrapping_add(28928);
		v37 = (fp as u64).wrapping_add(58880);
		id775736b67063a49(cx, fp.wrapping_add(32768), v3, v30, v13, v35, v36.wrapping_sub(v37));
		v41 = (((v36.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v43 = (((v36.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v22 as u64) as *const u8, (v31 as u64) as *mut u8, 64);
		v45 = (((v31 as u64)) as *const u64).read_unaligned();
		v47 = (((v45.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v52 = v43.wrapping_mul(v41).wrapping_mul(6u32);
			v54 = v52;
			break 'b3;
		}
	}
	return v54;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i136836fde09329c2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v60: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v61: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 15] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla((fp as u64).wrapping_add(8192), 368);
					v31 = lda_u32(v18, v23);
					v32 = fla((fp as u64).wrapping_add(19968), 368);
					v33 = (l64(a0)[first(&v23) & 15] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words1(v31)[first(&v23) & 15] as u32);
						v41 = (fp as u64).wrapping_add(19968);
						v42 = (fp as u64).wrapping_add(63488);
						i44eb531afe46a780(cx, fp.wrapping_add(32768), v23, a0, v40, 0u32, a1, 1u32, a2, v41.wrapping_sub(v42));
						break 'b8;
					} else {
						v46 = (words1(v31)[first(&v23) & 15] as u32);
						v47 = (fp as u64).wrapping_add(19968);
						v48 = (fp as u64).wrapping_add(63488);
						ia324e76e9192b00f(cx, fp.wrapping_add(32768), v23, v33, v46, 0u32, a1, 1u32, a2, v47.wrapping_sub(v48));
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v23, 368);
				v53 = ic972d4fdf4d330e0(cx, fp.wrapping_add(32768), v23, v30);
				(v55, v56, v57) = (v23, v53, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v58 = any(&v55);
						if v58 {
							v64 = cne_r(v56, splat(4294967295u32 as u32));
							v65 = and_r(v55, v64);
							v66 = any(&v65);
							if v66 {
								'b17: {
									v69 = lda_u32(v18, v65);
									v70 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(32768), v65, a0, v69, v56, splat(2u32 as u32));
									v71 = eq64(v70, a3);
									v72 = v71;
									v73 = and_r(v65, v72);
									v74 = any(&v73);
									if v74 {
										v77 = lda_u32(v18, v73);
										v78 = i8f02bbde5cd7cbc5(cx, fp.wrapping_add(32768), v73, a0, v77, v56, splat(3u32 as u32));
										v80 = bsl_r(v73, eq64(v78, a4), v71);
										v83 = v80;
										break 'b17;
									} else {
										v83 = v71;
										break 'b17;
									}
								}
								v84 = v83;
								v85 = and_r(v65, v84);
								v87 = bsl_r(v85, add_r(v57, splat(1u32 as u32)), v57);
								v88 = bic_r(v65, v22);
								v89 = any(&v88);
								if v89 {
									v91 = ic972d4fdf4d330e0(cx, fp.wrapping_add(32768), v88, v30);
									(v55, v56, v57) = (v88, v91, v87);
									continue 'l9;
								} else {
									v60 = v87;
									break 'b14;
								}
							} else {
								v60 = v57;
								break 'b14;
							}
						} else {
							v60 = v57;
							break 'b14;
						}
					}
					v61 = bsl_r(v23, v60, splat(0u32 as u32));
					v28 = v61;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = ic0fe57799108006e(cx, fp.wrapping_add(0), v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13745cc73fe0f9eb(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i21f359ba28265193(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
									continue 'l13;
								} else {
									break 'b12;
								}
							} else {
								break 'b12;
							}
						} else {
							break 'b12;
						}
					}
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1383421e7af1d1f0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = ia461d7c55ebe86a3(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1388bd71e9c74a47(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v18: R<1>;
	let mut v44: u64;
	let mut v45: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b5: {
		v1 = k;
		v11 = ceq_r(a1, splat(0u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b8: {
				if v14 {
					v44 = a0.wrapping_add(320u64);
					v45 = (((v44 as u64)) as *const u32).read_unaligned();
					if ((0u32 < v45)) {
						(v20, v21, v22, v23) = (v13, 0u32, splat(4294967295u32 as u32), v12);
						'l9: loop {
							v30 = (((base_on(&v20, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v32 = ceq_r(splat(v30 as u32), a1);
							v33 = and_r(v20, v32);
							v34 = bsl_r(v33, splat(v21 as u32), v22);
							v35 = orr_r(v23, v33);
							v36 = bic_r(v20, v35);
							v37 = any(&v36);
							if v37 {
								v51 = v21.wrapping_add(1u32);
								if v37 {
									v54 = (((v44 as u64)) as *const u32).read_unaligned();
									if ((v51 < v54)) {
										(v20, v21, v22, v23) = (v36, v51, v34, v35);
										continue 'l9;
									} else {
										(v39, v40) = (v35, v34);
										break 'b8;
									}
								} else {
									(v39, v40) = (v35, v34);
									break 'b8;
								}
							} else {
								(v39, v40) = (v35, v34);
								break 'b8;
							}
						}
					} else {
						(v39, v40) = (v12, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v39, v40) = (v12, splat(4294967295u32 as u32));
					break 'b8;
				}
			}
			v41 = bic_r(v13, v39);
			v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
			v18 = v42;
			break 'b5;
		} else {
			v18 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v18;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i13980549bf2d8a3c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v31: u64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v20: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = 0u32;
	(v11, v12, v13, v14, v15, v16, v17) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
	'l1: loop {
		'b6: {
			v18 = any(&v11);
			if v18 {
				v24 = cne_r(v12, splat(4294967295u32 as u32));
				v25 = and_r(v11, v24);
				v26 = any(&v25);
				if v26 {
					v29 = fla((fp as u64).wrapping_add(8960), 80);
					v30 = (fp as u64).wrapping_add(8960);
					v31 = (fp as u64).wrapping_add(20992);
					ife9c4f19459aa930(cx, fp.wrapping_add(12288), v25, a0, v12, v30.wrapping_sub(v31));
					v35 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v37 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v39 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v40 = bsl_r(v25, v35, v13);
					v41 = bsl_r(v25, v37, v14);
					v42 = bsl_r(v25, v39, v15);
					v44 = cge_r(splat(a2 as u32), v40);
					v45 = and_r(v25, v44);
					v47 = clt_r(splat(a2 as u32), v41);
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat(4294967295u32 as u32), v12), v16);
					v51 = orr_r(v17, v45);
					v52 = bic_r(v25, v51);
					v53 = bsl_r(v52, v42, v12);
					(v11, v12, v13, v14, v15, v16, v17) = (v52, v53, v40, v41, v42, v50, v51);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v20 = bic_r(v0, v17);
		return bsl_r(v20, splat(4294967295u32 as u32), v16);
	}
}

