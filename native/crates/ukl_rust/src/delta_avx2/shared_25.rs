//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64436a6a3c91a114(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14080);
		ic274448fc5f9cce2(cx, fp.wrapping_add(25600), v3, a0, a1, a2, true);
		v14 = (fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		v17 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(20736);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i66e97e4abdc83e73(cx, fp.wrapping_add(25600), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(22784);
		i2aad52c6f8475174(cx, fp.wrapping_add(25600), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i66e97e4abdc83e73(cx, fp.wrapping_add(25600), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(25600);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
			v38 = (((v29 as u64)) as *const u64).read_unaligned();
			v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v43 = v40.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v45 = v43;
			break 'b3;
		}
	}
	return v45;
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i644ea28a9ae731d3(cx: Cx) {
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
	if30ff8d3f63a3200(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64b59ce40370d7a2(cx: Cx) {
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
	i252803aa6478baaf(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64bc1753a6d8c738(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i41e90ce5e045c235(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i64f98241c5359661(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v16: u32;
	let mut v20: R<1>;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 1]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<1, 2>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 1])));
}

/// `ord_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6529bdad2d42562b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v24: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	v1 = k;
	v7 = 0u32;
	v11 = and_r(a2, splat(((!63u32)) as u32));
	v12 = add_r(v11, splat(64u32 as u32));
	v14 = clt_r(v12, splat(a1 as u32));
	v15 = bic_r(v1, v14);
	v16 = bsl_r(v15, splat(a1 as u32), v12);
	(v18, v19, v20, v21) = (v1, v11, splat(v7 as u32), v11);
	'l1: loop {
		'b6: {
			v22 = any(&v18);
			if v22 {
				v27 = clt_r(v19, v16);
				v28 = and_r(v18, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v32 = cne_r(v19, a2);
						v33 = v32;
						v34 = and_r(v28, v33);
						v35 = any(&v34);
						if v35 {
							v38 = add64(a0, splat64(44u64 as u64));
							v39 = lda_u32(v38, v34);
							v40 = add_r(v39, v19);
							v41 = lda_u32(v38, v34);
							v43 = i877b0660051c0223(cx, fp.wrapping_add(10240), v34, a0, v40, add_r(v41, a2));
							v44 = bsl_r(v34, v43, v32);
							v47 = v44;
							break 'b9;
						} else {
							v47 = v32;
							break 'b9;
						}
					}
					v48 = v47;
					v49 = and_r(v28, v48);
					v50 = bic_r(v28, v48);
					v52 = bsl_r(v50, splat(0u32 as u32), bsl_r(v49, splat(1u32 as u32), v20));
					v54 = bsl_r(v28, add_r(v21, v52), v21);
					if v29 {
						v56 = add_r(v19, splat(1u32 as u32));
						(v18, v19, v20, v21) = (v28, v56, v52, v54);
						continue 'l1;
					} else {
						v24 = v54;
						break 'b6;
					}
				} else {
					v24 = v21;
					break 'b6;
				}
			} else {
				v24 = v21;
				break 'b6;
			}
		}
		return v24;
	}
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i661cd2b7dd5eb06e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(6400), 352);
	v7 = fla((fp as u64).wrapping_add(17664), 352);
	i22f2c1439ddab096(cx, fp.wrapping_add(40448), v0, a0, a1);
	v9 = fla((fp as u64).wrapping_add(57856), 352);
	cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(57856), &v0, 352);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(17664), &v0, 352);
	v12 = fla((fp as u64).wrapping_add(6700), 352);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(6700)).wrapping_add(j as u64 * 352)) as *mut u8);
	v14 = fla((fp as u64).wrapping_add(6680), 352);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(6680)).wrapping_add(j as u64 * 352)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(6664), 352);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(6664)).wrapping_add(j as u64 * 352)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(29184), 352);
	cpyb((fp as u64).wrapping_add(29184), (fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66534e80447491db(cx: Cx) {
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
	i53fb9a8132407d33(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i667fb10184c388a2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v115: u64;
	let mut v116: u32;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u32;
	let mut v129: u32;
	let mut v131: u32;
	let mut v134: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v148: R<1>;
	let mut v154: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v171: u32;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v177: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v185: R<1>;
	let mut v191: u32;
	let mut v197: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v201: u32;
	let mut v203: u32;
	let mut v205: u32;
	let mut v208: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v220: u32;
	let mut v222: R<1>;
	let mut v228: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v238: u32;
	let mut v240: u32;
	let mut v242: u32;
	let mut v245: u32;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v257: u32;
	let mut v259: R<1>;
	let mut v265: u32;
	let mut v271: u32;
	let mut v272: u64;
	let mut v274: u32;
	let mut v275: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v282: u32;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v288: u64;
	let mut v289: u32;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v294: u32;
	let mut v296: R<1>;
	let mut v302: u32;
	let mut v308: u32;
	let mut v309: u64;
	let mut v311: u32;
	let mut v312: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v319: u32;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v325: u64;
	let mut v326: u32;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v331: u32;
	let mut v333: R<1>;
	let mut v339: u32;
	let mut v345: u32;
	let mut v346: u64;
	let mut v348: u32;
	let mut v349: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v356: u32;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v370: R<1>;
	let mut v376: u32;
	let mut v382: u32;
	let mut v383: u64;
	let mut v385: u32;
	let mut v386: u32;
	let mut v388: u32;
	let mut v390: u32;
	let mut v393: u32;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v399: u64;
	let mut v400: u32;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v405: u32;
	let mut v407: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (fp as u64).wrapping_add(7936);
	v64 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v13);
	v66 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	core::ptr::copy((v64 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	v69 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v13, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v13, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v13, v110);
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b12: {
					v115 = v80.wrapping_add(20u64);
					v116 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v116.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v123 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v124 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v123);
						v126 = (((v124.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v127 = 320u32.wrapping_add(v126);
						v129 = (((v124.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v131 = v127.wrapping_sub(v129).checked_div(4u32).unwrap_or(0);
						v134 = v131;
						break 'b12;
					} else {
						v134 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v136 = clt_r(v103, splat(v134 as u32));
					v137 = and_r(v112, v136);
					v138 = any(&v137);
					if v138 {
						v140 = v77.wrapping_add(16u64);
						v141 = (((v140 as u64)) as *const u32).read_unaligned();
						v142 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v137, v63, v141);
						v143 = (((v140 as u64)) as *const u32).read_unaligned();
						v144 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v137, v63, v143);
						v146 = (((v144.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v148 = add_r(splat(v146 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v142 as u64))) as *mut u8, v148, 1, v137, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v154 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v154.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v160 = (((v77.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v161 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v160);
						v163 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v164 = 320u32.wrapping_add(v163);
						v166 = (((v161.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v168 = v164.wrapping_sub(v166).checked_div(4u32).unwrap_or(0);
						v171 = v168;
						break 'b18;
					} else {
						v171 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v173 = clt_r(v103, splat(v171 as u32));
					v174 = and_r(v112, v173);
					v175 = any(&v174);
					if v175 {
						v177 = v77.wrapping_add(20u64);
						v178 = (((v177 as u64)) as *const u32).read_unaligned();
						v179 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v174, v63, v178);
						v180 = (((v177 as u64)) as *const u32).read_unaligned();
						v181 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v174, v63, v180);
						v183 = (((v181.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v185 = add_r(splat(v183 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v179 as u64))) as *mut u8, v185, 1, v174, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v191 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v191.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v197 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v198 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v197);
						v200 = (((v198.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v201 = 320u32.wrapping_add(v200);
						v203 = (((v198.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v205 = v201.wrapping_sub(v203).checked_div(4u32).unwrap_or(0);
						v208 = v205;
						break 'b24;
					} else {
						v208 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v210 = clt_r(v103, splat(v208 as u32));
					v211 = and_r(v112, v210);
					v212 = any(&v211);
					if v212 {
						v214 = v77.wrapping_add(24u64);
						v215 = (((v214 as u64)) as *const u32).read_unaligned();
						v216 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v211, v63, v215);
						v217 = (((v214 as u64)) as *const u32).read_unaligned();
						v218 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v211, v63, v217);
						v220 = (((v218.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v222 = add_r(splat(v220 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v216 as u64))) as *mut u8, v222, 1, v211, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v228 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v228.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v234 = (((v77.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v235 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v234);
						v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v238 = 320u32.wrapping_add(v237);
						v240 = (((v235.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v242 = v238.wrapping_sub(v240).checked_div(4u32).unwrap_or(0);
						v245 = v242;
						break 'b30;
					} else {
						v245 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v247 = clt_r(v103, splat(v245 as u32));
					v248 = and_r(v112, v247);
					v249 = any(&v248);
					if v249 {
						v251 = v77.wrapping_add(28u64);
						v252 = (((v251 as u64)) as *const u32).read_unaligned();
						v253 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v248, v63, v252);
						v254 = (((v251 as u64)) as *const u32).read_unaligned();
						v255 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v248, v63, v254);
						v257 = (((v255.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v259 = add_r(splat(v257 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v253 as u64))) as *mut u8, v259, 1, v248, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v265 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v265.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v271 = (((v77.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v272 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v271);
						v274 = (((v272.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v275 = 320u32.wrapping_add(v274);
						v277 = (((v272.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v279 = v275.wrapping_sub(v277).checked_div(4u32).unwrap_or(0);
						v282 = v279;
						break 'b36;
					} else {
						v282 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v284 = clt_r(v103, splat(v282 as u32));
					v285 = and_r(v112, v284);
					v286 = any(&v285);
					if v286 {
						v288 = v77.wrapping_add(32u64);
						v289 = (((v288 as u64)) as *const u32).read_unaligned();
						v290 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v285, v63, v289);
						v291 = (((v288 as u64)) as *const u32).read_unaligned();
						v292 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v285, v63, v291);
						v294 = (((v292.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v296 = add_r(splat(v294 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v290 as u64))) as *mut u8, v296, 1, v285, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v302 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v302.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v308 = (((v77.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v309 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v308);
						v311 = (((v309.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v312 = 320u32.wrapping_add(v311);
						v314 = (((v309.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v316 = v312.wrapping_sub(v314).checked_div(4u32).unwrap_or(0);
						v319 = v316;
						break 'b42;
					} else {
						v319 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v321 = clt_r(v103, splat(v319 as u32));
					v322 = and_r(v112, v321);
					v323 = any(&v322);
					if v323 {
						v325 = v77.wrapping_add(36u64);
						v326 = (((v325 as u64)) as *const u32).read_unaligned();
						v327 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v322, v63, v326);
						v328 = (((v325 as u64)) as *const u32).read_unaligned();
						v329 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v322, v63, v328);
						v331 = (((v329.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v333 = add_r(splat(v331 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v327 as u64))) as *mut u8, v333, 1, v322, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v339 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v339.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v345 = (((v77.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v346 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v345);
						v348 = (((v346.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v349 = 320u32.wrapping_add(v348);
						v351 = (((v346.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v353 = v349.wrapping_sub(v351).checked_div(4u32).unwrap_or(0);
						v356 = v353;
						break 'b48;
					} else {
						v356 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v358 = clt_r(v103, splat(v356 as u32));
					v359 = and_r(v112, v358);
					v360 = any(&v359);
					if v360 {
						v362 = v77.wrapping_add(40u64);
						v363 = (((v362 as u64)) as *const u32).read_unaligned();
						v364 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v359, v63, v363);
						v365 = (((v362 as u64)) as *const u32).read_unaligned();
						v366 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v359, v63, v365);
						v368 = (((v366.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v370 = add_r(splat(v368 as u32), mul_r(splat(4u32 as u32), v103));
						stg_u32_o((0u64.wrapping_add((v364 as u64))) as *mut u8, v370, 1, v359, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v376 = (((v115 as u64)) as *const u32).read_unaligned();
					if ((((v376.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v382 = (((v77.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v383 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v112, v63, v382);
						v385 = (((v383.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v386 = 320u32.wrapping_add(v385);
						v388 = (((v383.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v390 = v386.wrapping_sub(v388).checked_div(4u32).unwrap_or(0);
						v393 = v390;
						break 'b54;
					} else {
						v393 = 0u32;
						break 'b54;
					}
				}
				v395 = clt_r(v103, splat(v393 as u32));
				v396 = and_r(v112, v395);
				v397 = any(&v396);
				if v397 {
					v399 = v77.wrapping_add(44u64);
					v400 = (((v399 as u64)) as *const u32).read_unaligned();
					v401 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v396, v63, v400);
					v402 = (((v399 as u64)) as *const u32).read_unaligned();
					v403 = i66e97e4abdc83e73(cx, fp.wrapping_add(20480), v396, v63, v402);
					v405 = (((v403.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v407 = add_r(splat(v405 as u32), mul_r(splat(4u32 as u32), v103));
					stg_u32_o((0u64.wrapping_add((v401 as u64))) as *mut u8, v407, 1, v396, splat(0u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `intern_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6687791d297ec124(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v7: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v121: u64;
	let mut v123: u32;
	let mut v125: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v138: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<2>;
	v7 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(36864), v7);
	v59 = (fp as u64).wrapping_add(53760);
	core::ptr::copy((v59 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	core::ptr::copy((v57 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v62 = i1589d6829c219f01(cx, fp.wrapping_add(36864), v7, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i31c96e1c255d59d3(cx, fp.wrapping_add(36864), v7, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v54) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v7, v103);
			v105 = bic_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				'b12: {
					v108 = fla((fp as u64).wrapping_add(19968), 168);
					v109 = fla((fp as u64).wrapping_add(25344), 168);
					i51f499eef17911b4(cx, fp.wrapping_add(36864), v105, v56, v70, v73);
					v111 = fla((fp as u64).wrapping_add(49664), 168);
					cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(49664), &v105, 168);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(25344), &v105, 168);
					v114 = (fp as u64).wrapping_add(30720);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v117 = i66e97e4abdc83e73(cx, fp.wrapping_add(36864), v105, v56, v116);
					v118 = (fp as u64).wrapping_add(37120);
					core::ptr::write_bytes((v118 as u64) as *mut u8, 0, 16);
					(((v118 as u64)) as *mut u64).write_unaligned(v117);
					v121 = (fp as u64).wrapping_add(37128);
					v123 = (((v117.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v121 as u64)) as *mut u32).write_unaligned(v123);
					v125 = (fp as u64).wrapping_add(37888);
					core::ptr::copy((v118 as u64) as *const u8, (v125 as u64) as *mut u8, 16);
					v127 = (fp as u64).wrapping_add(31232);
					core::ptr::copy((v125 as u64) as *const u8, (v127 as u64) as *mut u8, 16);
					core::ptr::copy((v127 as u64) as *const u8, (v114 as u64) as *mut u8, 16);
					v130 = fla((fp as u64).wrapping_add(31744), 56);
					v131 = fla((fp as u64).wrapping_add(33536), 56);
					i7dd1118b725c4925(cx, fp.wrapping_add(36864), v105, v108, v96);
					v133 = fla((fp as u64).wrapping_add(40448), 56);
					cpyb((fp as u64).wrapping_add(33536), (fp as u64).wrapping_add(40448), &v105, 56);
					v135 = add64(v130, splat64(0u64 as u64));
					cpy(at((fp as u64).wrapping_add(31744).wrapping_add(0u64), iota(0), 56), at((fp as u64).wrapping_add(33536).wrapping_add(0u64), iota(0), 56), &v105, 24);
					v138 = add64(v130, splat64(24u64 as u64));
					cpy(at((fp as u64).wrapping_add(31744).wrapping_add(24u64), iota(0), 56), at((fp as u64).wrapping_add(33536).wrapping_add(24u64), iota(0), 56), &v105, 24);
					v142 = cne_r(ld_u8(((fp as u64).wrapping_add(33536).wrapping_add(48u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v144 = cne_r(ld_u8(((fp as u64).wrapping_add(33536).wrapping_add(49u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v146 = cne_r(ld_u8(((fp as u64).wrapping_add(33536).wrapping_add(50u64)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v147 = v142;
					v148 = and_r(v105, v147);
					v149 = any(&v148);
					if v149 {
						v152 = i82a895fca4a70b56(cx, fp.wrapping_add(36864), v148, v130);
						v153 = ifebec4d83412b5cb(cx, fp.wrapping_add(36864), v148, v114, v130, v152);
						v154 = bsl_r(v148, v153, splat(0u32 as u32));
						v156 = ceq_r(v154, splat(4294967295u32 as u32));
						v157 = and_r(v148, v156);
						v158 = v144;
						v159 = bic_r(v157, v158);
						v161 = bsl_r(v157, bsl_r(v159, splat(4294967294u32 as u32), splat(4294967295u32 as u32)), v154);
						v164 = v161;
						break 'b12;
					} else {
						v164 = splat(0u32 as u32);
						break 'b12;
					}
				}
				'b15: {
					v165 = v146;
					v166 = and_r(v105, v165);
					v167 = any(&v166);
					if v167 {
						v169 = i82a895fca4a70b56(cx, fp.wrapping_add(36864), v166, v138);
						v170 = ifebec4d83412b5cb(cx, fp.wrapping_add(36864), v166, v114, v138, v169);
						v171 = bsl_r(v166, v170, splat(0u32 as u32));
						v173 = ceq_r(v171, splat(4294967295u32 as u32));
						v174 = and_r(v166, v173);
						v175 = bsl_r(v174, splat(4294967295u32 as u32), v171);
						v178 = v175;
						break 'b15;
					} else {
						v178 = splat(0u32 as u32);
						break 'b15;
					}
				}
				v180 = (((v70.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v181 = i66e97e4abdc83e73(cx, fp.wrapping_add(36864), v105, v56, v180);
				v183 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v96));
				v184 = cat_w(v183, R([vdupq_n_u32(0); 1]));
				{ let i = words1(v183); stj_u32(v105, v164, |j| ((0u64.wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				{ let i = words1(v183); stj_u32(v105, v178, |j| ((0u64.wrapping_add(4u64).wrapping_add((v181 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `cache_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i668e48b535ad7cf8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) {
	let mut v6: R<1>;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v37: u32;
	let mut v35: u32;
	let mut v42: u64;
	let mut v43: u32;
	let mut v52: u32;
	let mut v50: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v62: u32;
	let mut v64: u64;
	let mut v71: u32;
	let mut v72: u64;
	let mut v77: bool;
	let mut v89: u32;
	let mut v97: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v118: u32;
	let mut v126: u32;
	let mut v130: u32;
	let mut v138: u32;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v160: u32;
	'b3: {
		v6 = k;
		v21 = a0.wrapping_add(368u64);
		v22 = (((v21 as u64)) as *const u64).read_unaligned();
		v25 = 2u32.wrapping_mul((((v22 as u32)).wrapping_add(1u32)));
		v26 = a0.wrapping_add(360u64);
		v27 = (((v26 as u64)) as *const u64).read_unaligned();
		v28 = (v27 as u32);
		if ((v28 == 0u32)) {
			v37 = 0u32;
			break 'b3;
		} else {
			v35 = (((a0.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b3;
		}
	}
	if ((!((v25 > v37)))) {
		return ;
	} else {
		'b8: {
			v42 = (((v26 as u64)) as *const u64).read_unaligned();
			v43 = (v42 as u32);
			if ((v43 == 0u32)) {
				v52 = 0u32;
				break 'b8;
			} else {
				v50 = (((a0.wrapping_add(((v43.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
				v52 = v50;
				break 'b8;
			}
		}
		'b11: {
			v53 = 2u32.wrapping_mul(v52);
			v54 = a0.wrapping_add(352u64);
			v55 = (((v54 as u64)) as *const u64).read_unaligned();
			v57 = 384u32.wrapping_add(((v55 as u32)));
			if ((v53 > 16u32)) {
				v62 = v53;
				break 'b11;
			} else {
				v62 = 16u32;
				break 'b11;
			}
		}
		v64 = a0.wrapping_add(((v57 as u64)));
		(((v64 as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
		v71 = 0u32;
		'l12: loop {
			'b17: {
				v72 = v64.wrapping_add(8u64);
				(((v72.wrapping_add(((2u32.wrapping_mul(v71) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
				v77 = any(&v6);
				if v77 {
					v89 = v71.wrapping_add(1u32);
					if v77 {
						if ((v89 < 4u32)) {
							v71 = v89;
							continue 'l12;
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				} else {
					break 'b17;
				}
			}
			'b23: {
				(((a0.wrapping_add(((v57.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(v62);
				(((a0.wrapping_add(((v57.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				if ((0u32 < v62)) {
					v97 = 0u32;
					'l22: loop {
						v98 = v57.wrapping_add(32u32);
						(((a0.wrapping_add(((v98.wrapping_add(4u32.wrapping_mul(v97)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
						if v77 {
							v118 = v97.wrapping_add(1u32);
							if v77 {
								if ((v118 < v62)) {
									v97 = v118;
									continue 'l22;
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						} else {
							break 'b23;
						}
					}
				} else {
					break 'b23;
				}
			}
			v105 = v57.wrapping_add(32u32);
			(((v54 as u64)) as *mut u64).write_unaligned(((v105.wrapping_add(4u32.wrapping_mul(v62)).wrapping_sub(384u32) as u64)));
			(((v26 as u64)) as *mut u64).write_unaligned(((v57 as u64)));
			(((v21 as u64)) as *mut u64).write_unaligned(0u64);
			if ((384u32 < v57)) {
				v126 = 384u32;
				'l30: loop {
					'b37: {
						v130 = (((a0.wrapping_add(((v126.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v130 <= 4u32)) {
							v138 = (((a0.wrapping_add(((v126 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v138 != 4294967295u32)) {
								i9034cff5125b3161(cx, fp.wrapping_add(1536), v6, a0, v126);
								break 'b37;
							} else {
								break 'b37;
							}
						} else {
							break 'b37;
						}
					}
					if v77 {
						v148 = (((a0.wrapping_add(((v126.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
						v152 = (((a0.wrapping_add(((v126.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
						v153 = v126.wrapping_add(32u32);
						v155 = 4u32.wrapping_mul(v148).wrapping_add(7u32);
						v158 = v153.wrapping_add(((v155 & ((!7u32)))));
						v160 = v158.wrapping_add(8u32.wrapping_mul(v152));
						if v77 {
							if ((v160 < v57)) {
								v126 = v160;
								continue 'l30;
							} else {
								return ;
							}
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

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66b80dbe8b24f4ba(cx: Cx) {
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
	iceb0ee910666ee84(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `blk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i66e97e4abdc83e73(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<1>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(6656), v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `wv_holds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6703f406257a8399(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v2 = k;
		v17 = i47528d2b59e12868(cx, fp.wrapping_add(3072), v2, a0, a1, a2, a3, a4, add_r(a5, splat(32u32 as u32)));
		v19 = i47528d2b59e12868(cx, fp.wrapping_add(3072), v2, a0, a1, a2, a3, a4, add_r(a5, splat(48u32 as u32)));
		v20 = add_r(a5, splat(12u32 as u32));
		v23 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v20), 1);
		v24 = and_r(v23, splat(255u32 as u32));
		v26 = ceq_r(v24, splat(0u32 as u32));
		v27 = and_r(v2, v26);
		v28 = eq64(v17, v19);
		v29 = bic_r(v2, v27);
		v30 = any(&v29);
		if v30 {
			v33 = ceq_r(v24, splat(1u32 as u32));
			v34 = and_r(v29, v33);
			v36 = bsl_r(v34, ne64(v17, v19), v28);
			v37 = orr_r(v27, v34);
			v38 = bic_r(v29, v37);
			v39 = any(&v38);
			if v39 {
				v45 = ceq_r(v24, splat(2u32 as u32));
				v46 = and_r(v38, v45);
				v48 = bsl_r(v46, lt64s(v17, v19), v36);
				v49 = orr_r(v37, v46);
				v50 = bic_r(v38, v49);
				v52 = ceq_r(v24, splat(3u32 as u32));
				v53 = and_r(v50, v52);
				v55 = bsl_r(v53, ge64s(v19, v17), v48);
				v56 = orr_r(v49, v53);
				v57 = bic_r(v50, v56);
				v59 = ceq_r(v24, splat(4u32 as u32));
				v60 = and_r(v57, v59);
				v62 = bsl_r(v60, lt64s(v19, v17), v55);
				v63 = orr_r(v56, v60);
				v64 = bic_r(v57, v63);
				v66 = bsl_r(v64, ge64s(v17, v19), v62);
				v42 = v66;
				break 'b5;
			} else {
				v42 = v36;
				break 'b5;
			}
		} else {
			v42 = v28;
			break 'b5;
		}
	}
	return v42;
}

