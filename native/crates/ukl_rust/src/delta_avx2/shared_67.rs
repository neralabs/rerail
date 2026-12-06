//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc5687477880e308(cx: Cx) {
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
	ie8098316ec5b1719(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6efa43e6681cd7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = i5be878d00adbe6a3(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = i4340669c4a25ad1d(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `wave_map_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idca059d75dc1088f(cx: Cx) {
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
	i49278e3d219269d5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idca81a58b2743811(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = ia49072bc4a784a84(cx, fp.wrapping_add(2560), v2, a0, a1, a2, 0u32, R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
			v32 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(4608), v2, a0, v30, and_r(a3, splat(1023u32 as u32)), 1u32);
			v33 = lo::<1, 2>(v32);
			v38 = lda_u32(add64(a1, splat64((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
			v40 = clt_r(v33, v38);
			v41 = and_r(v2, v40);
			v42 = bic_r(v2, v41);
			v43 = any(&v42);
			if v43 {
				v49 = id6bbeac3580de244(cx, fp.wrapping_add(2560), v42, a0, a1, a2, 0u32, a3);
				v50 = lo::<1, 2>(v49);
				v51 = sub_r(v33, v38);
				v56 = lda_u32(add64(a1, splat64((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v42);
				v60 = bsl_r(v42, add_r(add_r(v38, mul_r(v51, v56)), v50), v33);
				v47 = v60;
				break 'b5;
			} else {
				v47 = v33;
				break 'b5;
			}
		} else {
			v45 = ib65636a7936849d2(cx, fp.wrapping_add(0), v2, v13, v17, v22, a3);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `change_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcafe6979f9ea162(cx: Cx) {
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
	i5ad7722f61056787(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcdbb000e0c9ee5c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<1>;
	let mut v110: u32;
	'b5: {
		v1 = k;
		v20 = (l64(a0)[first(&v1) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v1, v22);
		v24 = (l64(a1)[first(&v1) & 7] as u64);
		v26 = eq64(a1, splat64(v24 as u64));
		v27 = bic_r(v1, v26);
		v28 = orr_r(v23, v27);
		v29 = (l64(a2)[first(&v1) & 7] as u64);
		v31 = eq64(a2, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = orr_r(v28, v32);
		v34 = (l64(a3)[first(&v1) & 7] as u64);
		v36 = eq64(a3, splat64(v34 as u64));
		v37 = bic_r(v1, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a4)[first(&v1) & 7] as u64);
		v41 = eq64(a4, splat64(v39 as u64));
		v42 = bic_r(v1, v41);
		v43 = orr_r(v38, v42);
		v44 = (l64(a5)[first(&v1) & 7] as u64);
		v46 = eq64(a5, splat64(v44 as u64));
		v47 = bic_r(v1, v46);
		v48 = orr_r(v43, v47);
		v49 = (l64(a6)[first(&v1) & 7] as u64);
		v51 = eq64(a6, splat64(v49 as u64));
		v52 = bic_r(v1, v51);
		v53 = orr_r(v48, v52);
		v54 = any(&v53);
		if v54 {
			'b6: {
				v57 = lda_u32_o(add64(a6, splat64(324u64 as u64)), v1);
				v64 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v57, a10), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v65 = i175e70350fa30a40(cx, fp.wrapping_add(11776), v1, a1, v64, splat(a11 as u32));
				v66 = ic5ecb271d1cd43c0(cx, fp.wrapping_add(11776), v1, a1, a4, a6, a10, a11, a12);
				v67 = ceq_r(v66, a9);
				v68 = v67;
				v69 = and_r(v1, v68);
				v70 = any(&v69);
				if v70 {
					v79 = lda_u32_o(add64(a1, cat_w(add_r(v65, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v83 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v69);
					v85 = bsl_r(v69, ceq_r(v79, v83), v67);
					(v88, v89, v90) = (v1, 0u32, v85);
					break 'b6;
				} else {
					(v88, v89, v90) = (v1, 0u32, v67);
					break 'b6;
				}
			}
			'l6: loop {
				v91 = any(&v88);
				if v91 {
					v96 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v88);
					v99 = and_r(clt_r(splat(v89 as u32), v96), v90);
					v100 = and_r(v88, v99);
					v101 = any(&v100);
					if v101 {
						v104 = i9670c7e374b91670(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a7, a8, v89);
						v105 = i9670c7e374b91670(cx, fp.wrapping_add(11776), v100, a0, a1, a2, a3, a4, a5, a6, a10, v65, v89);
						v107 = bsl_r(v100, eq64(v104, v105), v90);
						if v101 {
							v110 = v89.wrapping_add(1u32);
							(v88, v89, v90) = (v100, v110, v107);
							continue 'l6;
						} else {
							v74 = v107;
							break 'b5;
						}
					} else {
						v74 = v90;
						break 'b5;
					}
				} else {
					v74 = v90;
					break 'b5;
				}
			}
		} else {
			v72 = iecc7245c6d26d2e8(cx, fp.wrapping_add(0), v1, v20, v24, v29, v34, v39, v44, v49, a7, a8, a9, a10, a11, a12);
			v74 = v72;
			break 'b5;
		}
	}
	return v74;
}

/// `clif_f16_first_child`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd169977f2cbe0d9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = ia2a84a3e26916700(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd2dc76a7ca67d91(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26880);
					i7031be93a97dc2ea(cx, fp.wrapping_add(56832), v105, v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					core::ptr::copy((v110 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v116 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33792);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = i66e97e4abdc83e73(cx, fp.wrapping_add(56832), v105, v49, v119);
					v121 = (fp as u64).wrapping_add(35840);
					i2aad52c6f8475174(cx, fp.wrapping_add(56832), v105, v120, v116);
					v123 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
					core::ptr::copy((v121 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = i66e97e4abdc83e73(cx, fp.wrapping_add(56832), v105, v49, v126);
					v128 = (fp as u64).wrapping_add(38144);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i66e97e4abdc83e73(cx, fp.wrapping_add(56832), v105, v49, v130);
					v132 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(41472);
					i336bede90e51d071(cx, fp.wrapping_add(56832), v105, v131, v109, v136);
					v139 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44800);
					i5b77baf22a18927a(cx, fp.wrapping_add(56832), v105, v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 360);
					i318eb2933515971c(cx, fp.wrapping_add(56832), v105, v142, v127, v74);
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

/// `merge_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd551cd5570b43c3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v5: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<1>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v131: R<1>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v123: R<1>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v179: u32;
	let mut v180: u32;
	let mut v181: bool;
	let mut v184: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v194: u32;
	let mut v199: u32;
	v5 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(8704);
	v58 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(40960), v5);
	v60 = (fp as u64).wrapping_add(57856);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(40960), v5, a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(40960), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v5, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words1(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			v126 = fla((fp as u64).wrapping_add(27904), 216);
			i96fa3e764ea88003(cx, fp.wrapping_add(40960), v5, v57, v71, v74, false);
			v128 = fla((fp as u64).wrapping_add(60928), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(60928), &v5, 216);
			v131 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v132 = v71.wrapping_add(4u64);
			v133 = (((v132 as u64)) as *const u32).read_unaligned();
			v134 = i66e97e4abdc83e73(cx, fp.wrapping_add(40960), v5, v57, v133);
			v135 = fla((fp as u64).wrapping_add(36864), 64);
			id73a473afb4cb312(cx, fp.wrapping_add(40960), v5, v134, v131);
			v137 = fla((fp as u64).wrapping_add(44032), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(44032), &v5, 64);
			v140 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v142 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v144 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v147 = (((v132 as u64)) as *const u32).read_unaligned();
			v148 = i66e97e4abdc83e73(cx, fp.wrapping_add(40960), v5, v57, v147);
			(v150, v151, v152) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v155 = add_r(splat(v83.wrapping_mul(64u32).wrapping_add(v150) as u32), a30);
					v157 = clt_r(add_r(splat(v150 as u32), a30), splat(64u32 as u32));
					v160 = and_r(v157, clt_r(v155, v131));
					v161 = and_r(v5, v160);
					v162 = bic_r(v5, v160);
					v167 = lda_u32(add64(v140, cat_w(add_r(v142, mul_r(splat(4u32 as u32), v155)), R([vdupq_n_u32(0); 1]))), v161);
					v168 = bsl_r(v162, splat((0i64 as i32) as u32), v167);
					v170 = cne_r(v168, splat((0i64 as i32) as u32));
					v171 = bic_r(v5, v170);
					v173 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v171, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v174 = v151.wrapping_add(v173);
					v176 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v168.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
					v177 = bic_r(v5, v176);
					v179 = i8e40625a592b06d0(cx, fp.wrapping_add(40960), v5, bsl_r(v177, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v180 = v152.wrapping_add(v179);
					v181 = any(&v5);
					if v181 {
						v184 = v150.wrapping_add(a31);
						if v181 {
							if ((v184 < 64u32)) {
								(v150, v151, v152) = (v184, v174, v180);
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v87 {
					v192 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v86) as u64 * 64)) as *const u64).read_unaligned();
					v193 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					v194 = 4u32.wrapping_mul(v83);
					(((v192.wrapping_add(((v193.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v174);
					v199 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v86) as u64 * 64)) as *const u32).read_unaligned();
					(((v192.wrapping_add(((v199.wrapping_add(v194) as u64))) as u64)) as *mut u32).write_unaligned(v180);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `enc_word`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd8410d249ed0af2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u64, a4: R<1>, a5: R<1>, a6: R<1>) -> R<2> {
	let mut v7: R<1>;
	let mut v883: R<2>;
	let mut v884: u64;
	let mut v885: u64;
	let mut v886: R<2>;
	let mut v24: R<1>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v111: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v206: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v209: R<1>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v218: bool;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v138: R<2>;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v220: R<2>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: bool;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v178: R<1>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v298: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v249: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v262: R<2>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v310: bool;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v685: bool;
	let mut v274: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: bool;
	let mut v689: R<2>;
	let mut v691: R<1>;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: R<1>;
	let mut v699: R<2>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v706: R<1>;
	let mut v707: R<2>;
	let mut v322: R<1>;
	let mut v324: R<1>;
	let mut v326: R<1>;
	let mut v332: R<2>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v312: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v506: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<2>;
	let mut v509: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v715: R<1>;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v721: R<1>;
	let mut v722: R<1>;
	let mut v724: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: R<2>;
	let mut v727: R<1>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v708: R<1>;
	let mut v709: R<2>;
	let mut v346: bool;
	let mut v531: bool;
	let mut v510: R<2>;
	let mut v516: R<2>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v523: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: bool;
	let mut v736: bool;
	let mut v730: R<1>;
	let mut v731: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v348: R<2>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: bool;
	let mut v744: R<1>;
	let mut v745: R<1>;
	let mut v746: bool;
	let mut v738: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v792: R<1>;
	let mut v793: R<2>;
	let mut v795: R<2>;
	let mut v798: R<1>;
	let mut v799: R<1>;
	let mut v801: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: R<2>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v540: R<2>;
	let mut v542: R<1>;
	let mut v544: R<1>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v552: R<2>;
	let mut v554: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v562: R<1>;
	let mut v563: R<1>;
	let mut v567: R<2>;
	let mut v575: R<2>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v593: R<1>;
	let mut v596: R<1>;
	let mut v750: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v757: R<2>;
	let mut v759: R<1>;
	let mut v763: R<1>;
	let mut v764: R<1>;
	let mut v765: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v772: R<2>;
	let mut v780: R<2>;
	let mut v781: R<1>;
	let mut v782: bool;
	let mut v739: R<1>;
	let mut v740: R<2>;
	let mut v741: R<1>;
	let mut v807: bool;
	let mut v380: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v580: R<1>;
	let mut v597: R<1>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v603: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v785: R<1>;
	let mut v814: R<1>;
	let mut v815: R<1>;
	let mut v816: bool;
	let mut v809: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v612: bool;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v810: R<2>;
	let mut v811: R<1>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<1>;
	let mut v421: R<1>;
	let mut v484: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: bool;
	let mut v614: R<2>;
	let mut v826: bool;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v427: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<2>;
	let mut v625: R<1>;
	let mut v627: R<1>;
	let mut v629: R<1>;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v637: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v642: R<1>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v652: R<2>;
	let mut v653: R<1>;
	let mut v657: R<1>;
	let mut v658: R<1>;
	let mut v659: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v666: R<2>;
	let mut v674: R<2>;
	let mut v675: R<1>;
	let mut v676: bool;
	let mut v615: R<2>;
	let mut v616: R<1>;
	let mut v858: R<1>;
	let mut v859: R<1>;
	let mut v860: bool;
	let mut v440: bool;
	let mut v679: R<1>;
	let mut v864: R<1>;
	let mut v868: R<2>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v828: R<1>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v833: R<1>;
	let mut v837: R<1>;
	let mut v838: R<1>;
	let mut v839: R<1>;
	let mut v841: R<1>;
	let mut v842: R<1>;
	let mut v846: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v880: R<1>;
	let mut v449: R<2>;
	let mut v451: R<2>;
	let mut v454: R<2>;
	let mut v455: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v468: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v481: R<1>;
	'b5: {
		v7 = k;
		v883 = fla((fp as u64).wrapping_add(0), 4);
		v884 = (fp as u64).wrapping_add(0);
		v885 = a3.wrapping_sub(v884);
		v886 = add64(v883, splat64(v885 as u64));
		v24 = R([vdupq_n_u32(0); 1]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 1]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 1]));
				v94 = lo::<1, 2>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 1])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<1, 2>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = id8f89a85a376848f(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v133 = mul64(v130, cat_w((lo::<1, 2>(v65)), R([vdupq_n_u32(0); 1])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 1]));
										v138 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v143 = sub64(v124, add64(v138, shr64(v133, (16u64 as u32) % 64)));
										v146 = bsl_w(v126, sub64(v143, v69), v124);
										v149 = v146;
										break 'b25;
									} else {
										v149 = v124;
										break 'b25;
									}
								}
								v151 = mul64(cat_w(v107, R([vdupq_n_u32(0); 1])), v92);
								v153 = ge64(v151, add64(v91, splat64(64u64 as u64)));
								v157 = orr_r(v153, ge64(v91, add64(v151, v92)));
								v158 = and_r(v117, v157);
								v159 = bic_r(v117, v158);
								v161 = ge64(v151, v91);
								v162 = bic_r(v159, v161);
								v166 = shlv64(v149, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v151, v91))), R([vdupq_n_u32(0); 1]))), splat(63)));
								v174 = bsl_w(v117, orr_r(v108, bsl_w(v159, bsl_w(v162, shrv64(v149, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v91, v151))), R([vdupq_n_u32(0); 1]))), splat(63))), v166), splat64(0u64 as u64))), v108);
								v175 = bic_r(v117, v79);
								v176 = any(&v175);
								if v176 {
									v178 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v175, v178, v174);
									continue 'l6;
								} else {
									v111 = v174;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v182 = ceq_r(v41, splat(2u32 as u32));
				v183 = and_r(v87, v182);
				v184 = any(&v183);
				if v184 {
					v190 = ceq_r(a4, splat(0u32 as u32));
					v191 = bic_r(v183, v190);
					v192 = bsl_r(v191, v53, v45);
					v194 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
					v195 = cat_w(v192, R([vdupq_n_u32(0); 1]));
					v197 = lo::<1, 2>(bsl_w(v183, { let w0 = l64(v194); let w1 = l64(v195); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
					v198 = add64(v194, splat64(63u64 as u64));
					v200 = add64(bsl_w(v183, { let w0 = l64(v198); let w1 = l64(v195); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
					v203 = lt64(v200, cat_w(v57, R([vdupq_n_u32(0); 1])));
					v204 = bic_r(v183, v203);
					v206 = bsl_r(v204, v57, (lo::<1, 2>(v200)));
					(v215, v216, v217) = (v183, v197, v85);
					'l17: loop {
						'b28: {
							v218 = any(&v215);
							if v218 {
								v226 = clt_r(v216, v206);
								v227 = and_r(v215, v226);
								v228 = any(&v227);
								if v228 {
									'b38: {
										v231 = i4e6ca216fde53ab2(cx, fp.wrapping_add(20480), v227, a0, a3, v216);
										v232 = and_r(v227, v190);
										v233 = bic_r(v227, v190);
										v234 = any(&v232);
										if v234 {
											v237 = id8f89a85a376848f(cx, fp.wrapping_add(20480), v232, a0, a3, v231);
											v238 = v237;
											v240 = sub64(v238, v61);
											v243 = v240;
											break 'b38;
										} else {
											v243 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v245 = bsl_w(v233, cat_w(v231, R([vdupq_n_u32(0); 1])), v243);
									v247 = mul64(cat_w(v216, R([vdupq_n_u32(0); 1])), v195);
									v249 = ge64(v247, add64(v194, splat64(64u64 as u64)));
									v253 = orr_r(v249, ge64(v194, add64(v247, v195)));
									v254 = and_r(v227, v253);
									v255 = bic_r(v227, v254);
									v257 = ge64(v247, v194);
									v258 = bic_r(v255, v257);
									v262 = shlv64(v245, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v247, v194))), R([vdupq_n_u32(0); 1]))), splat(63)));
									v270 = bsl_w(v227, orr_r(v217, bsl_w(v255, bsl_w(v258, shrv64(v245, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v194, v247))), R([vdupq_n_u32(0); 1]))), splat(63))), v262), splat64(0u64 as u64))), v217);
									v271 = bic_r(v227, v84);
									v272 = any(&v271);
									if v272 {
										v274 = add_r(v216, splat(1u32 as u32));
										(v215, v216, v217) = (v271, v274, v270);
										continue 'l17;
									} else {
										v220 = v270;
										break 'b28;
									}
								} else {
									v220 = v217;
									break 'b28;
								}
							} else {
								v220 = v217;
								break 'b28;
							}
						}
						v221 = bic_r(v183, v84);
						v222 = bsl_w(v221, v220, v86);
						v223 = orr_r(v84, v221);
						(v209, v210, v211) = (v223, v220, v222);
						break 'b18;
					}
				} else {
					(v209, v210, v211) = (v84, v85, v86);
					break 'b18;
				}
			}
			v212 = bic_r(v87, v209);
			v213 = any(&v212);
			if v213 {
				'b37: {
					v278 = ceq_r(v41, splat(4u32 as u32));
					v279 = and_r(v212, v278);
					v280 = any(&v279);
					if v280 {
						'b40: {
							v284 = lda_u64(add64(a0, splat64(248u64 as u64)), v279);
							v286 = ceq_r(a4, splat(0u32 as u32));
							v287 = and_r(v279, v286);
							v288 = any(&v287);
							if v288 {
								v298 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								(v307, v308, v309) = (v287, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v310 = any(&v307);
										if v310 {
											v316 = cgt_r(sub_r(v308, v309), splat(1u32 as u32));
											v317 = and_r(v307, v316);
											v318 = any(&v317);
											if v318 {
												v322 = R([{ let r = 0usize; vshlq_u32(add_r(v309, v308).0[r], vdupq_n_s32(-1)) }]);
												v324 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v326 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v332 = lda_u64(add64(v284, cat_w(add_r(add_r(v324, mul_r(v322, v326)), splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v317);
												v334 = ge64(v298, v332);
												v335 = and_r(v317, v334);
												v336 = bic_r(v317, v334);
												v337 = bsl_r(v335, v322, v309);
												v338 = bsl_r(v336, v322, v308);
												v339 = bic_r(v317, v209);
												(v307, v308, v309) = (v339, v338, v337);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v312 = bic_r(v287, v209);
									(v342, v343, v344, v345) = (v312, v309, v24, v210);
									'l59: loop {
										'b76: {
											v346 = any(&v342);
											if v346 {
												v353 = clt_r(v343, v57);
												v354 = and_r(v342, v353);
												v355 = any(&v354);
												if v355 {
													'b96: {
														v359 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														v361 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
														v363 = add_r(v359, mul_r(v343, v361));
														v367 = lda_u64(add64(v284, cat_w(add_r(v363, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v354);
														v368 = add64(v298, splat64(64u64 as u64));
														v370 = ge64(v367, v368);
														v371 = and_r(v354, v370);
														v372 = orr_r(v344, v371);
														v373 = bic_r(v354, v372);
														v374 = bic_r(v373, v209);
														v375 = any(&v374);
														if v375 {
															v380 = lda_u64(add64(v284, cat_w(v363, R([vdupq_n_u32(0); 1]))), v374);
															v384 = lda_u64(add64(v284, cat_w(add_r(v363, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v374);
															v385 = v384;
															v386 = v380;
															v387 = sub64(v385, v386);
															v388 = { let w0 = l64(v387); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
															v390 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v388)));
															v391 = mul_r(v343, splat(128u32 as u32));
															v392 = sub_r(v49, v391);
															v394 = clt_r(splat(128u32 as u32), v392);
															v395 = bic_r(v374, v394);
															v396 = bsl_r(v395, v392, splat(128u32 as u32));
															v398 = ceq_r(v390, splat(0u32 as u32));
															v399 = and_r(v374, v398);
															v400 = bic_r(v374, v372);
															v401 = bic_r(v400, v399);
															v402 = bic_r(v401, v209);
															v403 = any(&v402);
															if v403 {
																'b108: {
																	v409 = ge64(v367, v298);
																	v410 = bic_r(v402, v409);
																	v411 = any(&v410);
																	if v411 {
																		v414 = sub64(v298, v367);
																		v415 = cat_w(v390, R([vdupq_n_u32(0); 1]));
																		v418 = bsl_r(v410, (lo::<1, 2>(bsl_w(v410, { let w0 = l64(v414); let w1 = l64(v415); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])))), splat(0u32 as u32));
																		v421 = v418;
																		break 'b108;
																	} else {
																		v421 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v422 = add64(v298, splat64(63u64 as u64));
																v423 = sub64(v422, v367);
																v424 = cat_w(v390, R([vdupq_n_u32(0); 1]));
																v427 = add_r((lo::<1, 2>(bsl_w(v402, { let w0 = l64(v423); let w1 = l64(v424); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
																v429 = clt_r(v396, v427);
																v430 = bic_r(v402, v429);
																v431 = bsl_r(v430, v427, v396);
																v433 = lt64(v422, v367);
																v434 = and_r(v402, v433);
																v435 = bsl_r(v434, splat(0u32 as u32), v431);
																(v437, v438, v439) = (v402, v421, v345);
																'l114: loop {
																	v440 = any(&v437);
																	if v440 {
																		v443 = clt_r(v438, v435);
																		v444 = and_r(v437, v443);
																		v445 = any(&v444);
																		if v445 {
																			v449 = id8f89a85a376848f(cx, fp.wrapping_add(20480), v444, a0, a3, add_r(v391, v438));
																			v451 = sub64(v449, v386);
																			v454 = add64(v367, mul64(cat_w(v438, R([vdupq_n_u32(0); 1])), v424));
																			v455 = ge64(v454, v368);
																			v459 = orr_r(v455, ge64(v298, add64(v454, v424)));
																			v460 = and_r(v444, v459);
																			v461 = bic_r(v444, v460);
																			v463 = ge64(v454, v298);
																			v464 = bic_r(v461, v463);
																			v468 = shlv64(v451, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v454, v298))), R([vdupq_n_u32(0); 1]))), splat(63)));
																			v476 = bsl_w(v444, orr_r(v439, bsl_w(v461, bsl_w(v464, shrv64(v451, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v298, v454))), R([vdupq_n_u32(0); 1]))), splat(63))), v468), splat64(0u64 as u64))), v439);
																			v477 = bic_r(v444, v209);
																			v478 = any(&v477);
																			if v478 {
																				v481 = add_r(v438, splat(1u32 as u32));
																				(v437, v438, v439) = (v477, v481, v476);
																				continue 'l114;
																			} else {
																				v406 = v476;
																				break 'b96;
																			}
																		} else {
																			v406 = v439;
																			break 'b96;
																		}
																	} else {
																		v406 = v439;
																		break 'b96;
																	}
																}
															} else {
																v406 = v345;
																break 'b96;
															}
														} else {
															v406 = v345;
															break 'b96;
														}
													}
													if v375 {
														v484 = add_r(v343, splat(1u32 as u32));
														(v342, v343, v344, v345) = (v374, v484, v372, v406);
														continue 'l59;
													} else {
														v348 = v406;
														break 'b76;
													}
												} else {
													v348 = v345;
													break 'b76;
												}
											} else {
												v348 = v345;
												break 'b76;
											}
										}
										v349 = bsl_w(v312, v348, v211);
										v350 = orr_r(v209, v312);
										(v301, v302, v303) = (v350, v348, v349);
										break 'b40;
									}
								}
							} else {
								(v301, v302, v303) = (v209, v210, v211);
								break 'b40;
							}
						}
						v304 = bic_r(v279, v301);
						v305 = any(&v304);
						if v305 {
							'b61: {
								v488 = cgt_r(v45, splat(0u32 as u32));
								v489 = and_r(v304, v488);
								v490 = any(&v489);
								if v490 {
									v494 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v495 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v497 = lo::<1, 2>(bsl_w(v489, { let w0 = l64(v494); let w1 = l64(v495); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
									v498 = add64(v494, splat64(63u64 as u64));
									v500 = add64(bsl_w(v489, { let w0 = l64(v498); let w1 = l64(v495); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v503 = lt64(v500, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v504 = bic_r(v489, v503);
									v506 = bsl_r(v504, v57, (lo::<1, 2>(v500)));
									(v528, v529, v530) = (v489, v497, v302);
									'l60: loop {
										v531 = any(&v528);
										if v531 {
											v534 = clt_r(v529, v506);
											v535 = and_r(v528, v534);
											v536 = any(&v535);
											if v536 {
												v540 = mul64(cat_w(v529, R([vdupq_n_u32(0); 1])), v495);
												v542 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v544 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v549 = lda_u64(add64(v284, cat_w(add_r(v542, mul_r(v529, v544)), R([vdupq_n_u32(0); 1]))), v535);
												v550 = v549;
												v552 = sub64(v550, v61);
												v554 = ge64(v540, add64(v494, splat64(64u64 as u64)));
												v558 = orr_r(v554, ge64(v494, add64(v540, v495)));
												v559 = and_r(v535, v558);
												v560 = bic_r(v535, v559);
												v562 = ge64(v540, v494);
												v563 = bic_r(v560, v562);
												v567 = shlv64(v552, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v540, v494))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v575 = bsl_w(v535, orr_r(v530, bsl_w(v560, bsl_w(v563, shrv64(v552, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v494, v540))), R([vdupq_n_u32(0); 1]))), splat(63))), v567), splat64(0u64 as u64))), v530);
												v576 = bic_r(v535, v301);
												v577 = any(&v576);
												if v577 {
													v580 = add_r(v529, splat(1u32 as u32));
													(v528, v529, v530) = (v576, v580, v575);
													continue 'l60;
												} else {
													v509 = v575;
													break 'b61;
												}
											} else {
												v509 = v530;
												break 'b61;
											}
										} else {
											v509 = v530;
											break 'b61;
										}
									}
								} else {
									v509 = v302;
									break 'b61;
								}
							}
							v510 = cat_w(v57, R([vdupq_n_u32(0); 1]));
							v516 = mul64(add64(shr64(add64(mul64(v510, cat_w(v45, R([vdupq_n_u32(0); 1]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v518 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
							v519 = add64(v518, splat64(64u64 as u64));
							v521 = ge64(v516, v519);
							v522 = and_r(v304, v521);
							v523 = bsl_w(v522, v509, v303);
							v524 = orr_r(v301, v522);
							v525 = bic_r(v304, v524);
							v526 = any(&v525);
							if v526 {
								'b89: {
									v584 = lt64(v516, v518);
									v585 = and_r(v525, v584);
									v586 = bic_r(v525, v584);
									v587 = any(&v585);
									if v587 {
										v590 = sub64(v518, v516);
										v591 = cat_w(v53, R([vdupq_n_u32(0); 1]));
										v593 = lo::<1, 2>(bsl_w(v585, { let w0 = l64(v590); let w1 = l64(v591); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
										v596 = v593;
										break 'b89;
									} else {
										v596 = splat(v28 as u32);
										break 'b89;
									}
								}
								v597 = bsl_r(v586, splat(0u32 as u32), v596);
								v599 = sub64(add64(v518, splat64(63u64 as u64)), v516);
								v600 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v603 = add_r((lo::<1, 2>(bsl_w(v525, { let w0 = l64(v599); let w1 = l64(v600); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])))), splat(1u32 as u32));
								v605 = clt_r(v57, v603);
								v606 = bic_r(v525, v605);
								v607 = bsl_r(v606, v603, v57);
								(v609, v610, v611) = (v525, v597, v509);
								'l97: loop {
									'b111: {
										v612 = any(&v609);
										if v612 {
											v619 = clt_r(v610, v607);
											v620 = and_r(v609, v619);
											v621 = any(&v620);
											if v621 {
												v625 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v627 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v885 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
												v629 = add_r(v625, mul_r(v610, v627));
												v633 = lda_u64(add64(v284, cat_w(add_r(v629, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v620);
												v634 = v633;
												v637 = lda_u64(add64(v284, cat_w(v629, R([vdupq_n_u32(0); 1]))), v620);
												v639 = sub64(v634, v637);
												v640 = { let w0 = l64(v639); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
												v642 = sub_r(splat(64u32 as u32), (lo::<1, 2>(v640)));
												v646 = lda_u64(add64(v284, cat_w(add_r(v629, splat(48u32 as u32)), R([vdupq_n_u32(0); 1]))), v620);
												v647 = shl64(v646, (7u64 as u32) % 64);
												v649 = orr_r(v647, cat_w(v642, R([vdupq_n_u32(0); 1])));
												v652 = add64(v516, mul64(cat_w(v610, R([vdupq_n_u32(0); 1])), v600));
												v653 = ge64(v652, v519);
												v657 = orr_r(v653, ge64(v518, add64(v652, v600)));
												v658 = and_r(v620, v657);
												v659 = bic_r(v620, v658);
												v661 = ge64(v652, v518);
												v662 = bic_r(v659, v661);
												v666 = shlv64(v649, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v652, v518))), R([vdupq_n_u32(0); 1]))), splat(63)));
												v674 = bsl_w(v620, orr_r(v611, bsl_w(v659, bsl_w(v662, shrv64(v649, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v518, v652))), R([vdupq_n_u32(0); 1]))), splat(63))), v666), splat64(0u64 as u64))), v611);
												v675 = bic_r(v620, v524);
												v676 = any(&v675);
												if v676 {
													v679 = add_r(v610, splat(1u32 as u32));
													(v609, v610, v611) = (v675, v679, v674);
													continue 'l97;
												} else {
													v614 = v674;
													break 'b111;
												}
											} else {
												v614 = v611;
												break 'b111;
											}
										} else {
											v614 = v611;
											break 'b111;
										}
									}
									v615 = bsl_w(v525, v614, v523);
									v616 = orr_r(v524, v525);
									(v291, v292, v293) = (v616, v614, v615);
									break 'b37;
								}
							} else {
								(v291, v292, v293) = (v524, v509, v523);
								break 'b37;
							}
						} else {
							(v291, v292, v293) = (v301, v302, v303);
							break 'b37;
						}
					} else {
						(v291, v292, v293) = (v209, v210, v211);
						break 'b37;
					}
				}
				v294 = bic_r(v212, v291);
				v295 = any(&v294);
				if v295 {
					'b58: {
						v683 = ceq_r(v41, splat(5u32 as u32));
						v684 = and_r(v294, v683);
						v685 = any(&v684);
						if v685 {
							'b63: {
								v689 = lda_u64(add64(a0, splat64(248u64 as u64)), v684);
								v691 = lda_u32(add64(a0, splat64(304u64 as u64)), v684);
								v693 = add64(v689, cat_w(v691, R([vdupq_n_u32(0); 1])));
								v694 = mul_r(splat(8u32 as u32), a5);
								v696 = lda_u32(add64(a0, splat64(312u64 as u64)), v684);
								v699 = add64(v693, cat_w(mul_r(v694, v696), R([vdupq_n_u32(0); 1])));
								v701 = ceq_r(a4, splat(1u32 as u32));
								v702 = and_r(v684, v701);
								v703 = any(&v702);
								if v703 {
									v712 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
									v713 = cat_w(v45, R([vdupq_n_u32(0); 1]));
									v715 = lo::<1, 2>(bsl_w(v702, { let w0 = l64(v712); let w1 = l64(v713); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
									v716 = add64(v712, splat64(63u64 as u64));
									v718 = add64(bsl_w(v702, { let w0 = l64(v716); let w1 = l64(v713); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
									v721 = lt64(v718, cat_w(v57, R([vdupq_n_u32(0); 1])));
									v722 = bic_r(v702, v721);
									v724 = bsl_r(v722, v57, (lo::<1, 2>(v718)));
									(v733, v734, v735) = (v702, v715, v292);
									'l62: loop {
										'b83: {
											v736 = any(&v733);
											if v736 {
												v744 = clt_r(v734, v724);
												v745 = and_r(v733, v744);
												v746 = any(&v745);
												if v746 {
													v750 = mul64(cat_w(v734, R([vdupq_n_u32(0); 1])), v713);
													v754 = lda_u64(add64(v699, cat_w(mul_r(splat(8u32 as u32), v734), R([vdupq_n_u32(0); 1]))), v745);
													v755 = v754;
													v757 = sub64(v755, v61);
													v759 = ge64(v750, add64(v712, splat64(64u64 as u64)));
													v763 = orr_r(v759, ge64(v712, add64(v750, v713)));
													v764 = and_r(v745, v763);
													v765 = bic_r(v745, v764);
													v767 = ge64(v750, v712);
													v768 = bic_r(v765, v767);
													v772 = shlv64(v757, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v750, v712))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v780 = bsl_w(v745, orr_r(v735, bsl_w(v765, bsl_w(v768, shrv64(v757, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v712, v750))), R([vdupq_n_u32(0); 1]))), splat(63))), v772), splat64(0u64 as u64))), v735);
													v781 = bic_r(v745, v291);
													v782 = any(&v781);
													if v782 {
														v785 = add_r(v734, splat(1u32 as u32));
														(v733, v734, v735) = (v781, v785, v780);
														continue 'l62;
													} else {
														v738 = v780;
														break 'b83;
													}
												} else {
													v738 = v735;
													break 'b83;
												}
											} else {
												v738 = v735;
												break 'b83;
											}
										}
										v739 = bic_r(v702, v291);
										v740 = bsl_w(v739, v738, v293);
										v741 = orr_r(v291, v739);
										(v727, v728, v729) = (v741, v738, v740);
										break 'b63;
									}
								} else {
									(v727, v728, v729) = (v291, v292, v293);
									break 'b63;
								}
							}
							v730 = bic_r(v684, v727);
							v731 = any(&v730);
							if v731 {
								v789 = mul64(cat_w(a6, R([vdupq_n_u32(0); 1])), splat64(64u64 as u64));
								v790 = cat_w(v53, R([vdupq_n_u32(0); 1]));
								v792 = lo::<1, 2>(bsl_w(v730, { let w0 = l64(v789); let w1 = l64(v790); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])));
								v793 = add64(v789, splat64(63u64 as u64));
								v795 = add64(bsl_w(v730, { let w0 = l64(v793); let w1 = l64(v790); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64));
								v798 = lt64(v795, cat_w(v49, R([vdupq_n_u32(0); 1])));
								v799 = bic_r(v730, v798);
								v801 = bsl_r(v799, v49, (lo::<1, 2>(v795)));
								(v804, v805, v806) = (v730, v792, v728);
								'l84: loop {
									'b100: {
										v807 = any(&v804);
										if v807 {
											v814 = clt_r(v805, v801);
											v815 = and_r(v804, v814);
											v816 = any(&v815);
											if v816 {
												v819 = id8f89a85a376848f(cx, fp.wrapping_add(20480), v815, a0, a3, v805);
												v820 = v819;
												(v823, v824, v825) = (v815, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v826 = any(&v823);
														if v826 {
															v858 = clt_r(v824, v825);
															v859 = and_r(v823, v858);
															v860 = any(&v859);
															if v860 {
																v864 = R([{ let r = 0usize; vshlq_u32(add_r(v824, v825).0[r], vdupq_n_s32(-1)) }]);
																v868 = lda_u64(add64(v699, cat_w(mul_r(splat(8u32 as u32), v864), R([vdupq_n_u32(0); 1]))), v859);
																v871 = lt64s(v868, v820);
																v872 = and_r(v859, v871);
																v873 = bic_r(v859, v871);
																v875 = bsl_r(v872, add_r(v864, splat(1u32 as u32)), v824);
																v876 = bsl_r(v873, v864, v825);
																v877 = bic_r(v859, v727);
																(v823, v824, v825) = (v877, v875, v876);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v828 = bic_r(v815, v727);
													v830 = mul64(cat_w(v805, R([vdupq_n_u32(0); 1])), v790);
													v831 = cat_w(v824, R([vdupq_n_u32(0); 1]));
													v833 = ge64(v830, add64(v789, splat64(64u64 as u64)));
													v837 = orr_r(v833, ge64(v789, add64(v830, v790)));
													v838 = and_r(v828, v837);
													v839 = bic_r(v828, v838);
													v841 = ge64(v830, v789);
													v842 = bic_r(v839, v841);
													v846 = shlv64(v831, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v830, v789))), R([vdupq_n_u32(0); 1]))), splat(63)));
													v854 = bsl_w(v828, orr_r(v806, bsl_w(v839, bsl_w(v842, shrv64(v831, and_r(lo::<1, 2>(cat_w((lo::<1, 2>(sub64(v789, v830))), R([vdupq_n_u32(0); 1]))), splat(63))), v846), splat64(0u64 as u64))), v806);
													v855 = any(&v828);
													if v855 {
														v880 = add_r(v805, splat(1u32 as u32));
														(v804, v805, v806) = (v828, v880, v854);
														continue 'l84;
													} else {
														v809 = v854;
														break 'b100;
													}
												}
											} else {
												v809 = v806;
												break 'b100;
											}
										} else {
											v809 = v806;
											break 'b100;
										}
									}
									v810 = bsl_w(v730, v809, v729);
									v811 = orr_r(v727, v730);
									(v706, v707) = (v811, v810);
									break 'b58;
								}
							} else {
								(v706, v707) = (v727, v729);
								break 'b58;
							}
						} else {
							(v706, v707) = (v291, v293);
							break 'b58;
						}
					}
					v708 = bic_r(v294, v706);
					v709 = bsl_w(v708, splat64(0u64 as u64), v707);
					v187 = v709;
					break 'b13;
				} else {
					v187 = v293;
					break 'b13;
				}
			} else {
				v187 = v211;
				break 'b13;
			}
		} else {
			v187 = v86;
			break 'b13;
		}
	}
	return v187;
}

/// `sk_byte`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd97c26678181554(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v8: u8;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v23: R<1>;
	let mut v24: u8;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u8;
		v10 = add64(a0, splat64(8u64 as u64));
		v11 = lda_u32(v10, v2);
		v13 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
		v15 = cge_r(v11, v13);
		v16 = and_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			sta_u8(add64(a0, splat64(16u64 as u64)), v16, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
			(v23, v24) = (v16, 0u8);
			break 'b3;
		} else {
			(v23, v24) = (v6, v8);
			break 'b3;
		}
	}
	'b6: {
		v25 = bic_r(v2, v23);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(a0, v25);
			v29 = lda_u32(v10, v25);
			sta_u32(v10, v25, add_r(v29, splat(1u32 as u32)));
			v34 = lda_u8_o(add64(v28, cat_w(v29, R([vdupq_n_u32(0); 1]))), v25);
			v35 = bsl_r(v25, v34, splat(v24 as u32));
			v38 = v35;
			break 'b6;
		} else {
			v38 = splat(v24 as u32);
			break 'b6;
		}
	}
	return v38;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iddcfbe23988fd108(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = id8df326d953993b2(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idebbd5fad8a1e61e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v63: u32;
	'b5: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = ceq_r(a1, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v18);
			v20 = any(&v19);
			if v20 {
				(v28, v29, v30, v31) = (v19, 0u32, splat(4294967295u32 as u32), v18);
				'l6: loop {
					'b11: {
						v32 = any(&v28);
						if v32 {
							v40 = lda_u32(add64(a0, splat64(320u64 as u64)), v28);
							v42 = clt_r(splat(v29 as u32), v40);
							v43 = and_r(v28, v42);
							v44 = any(&v43);
							if v44 {
								v53 = lda_u32(add64(a0, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v29).wrapping_add(0u32))) as u64)) as u64)), v43);
								v55 = ceq_r(v53, a1);
								v56 = and_r(v43, v55);
								v57 = bsl_r(v56, splat(v29 as u32), v30);
								v58 = orr_r(v31, v56);
								v59 = bic_r(v43, v58);
								v60 = any(&v59);
								if v60 {
									v63 = v29.wrapping_add(1u32);
									(v28, v29, v30, v31) = (v59, v63, v57, v58);
									continue 'l6;
								} else {
									(v34, v35) = (v58, v57);
									break 'b11;
								}
							} else {
								(v34, v35) = (v31, v30);
								break 'b11;
							}
						} else {
							(v34, v35) = (v31, v30);
							break 'b11;
						}
					}
					v36 = bic_r(v19, v34);
					v37 = bsl_r(v36, splat(4294967295u32 as u32), v35);
					v24 = v37;
					break 'b5;
				}
			} else {
				v24 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v22 = i66bf22d8191d49a1(cx, fp.wrapping_add(0), v1, v10, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf5c6ce3bc8ebad0(cx: Cx) {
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
	i9ba325b696654241(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idf65dcbd64ad9abe(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = id8df326d953993b2(cx, fp.wrapping_add(27136), v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = i1bcb16b22f3a2057(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

