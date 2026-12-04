//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e8c735320e43d28(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v48: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = (l64(a1)[first(&v1)] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla(cx.fp as u64 + 1536, 40);
			v22 = fla(cx.fp as u64 + 8448, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a0), &v1, 24);
			v24 = fla(cx.fp as u64 + 8472, 40);
			v26 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v26, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v28 = fla(cx.fp as u64 + 8476, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v30 = fla(cx.fp as u64 + 8480, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v32 = fla(cx.fp as u64 + 8484, 40);
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			v34 = fla(cx.fp as u64 + 9728, 40);
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v36 = fla(cx.fp as u64 + 2816, 40);
			cpy(at((cx.fp as u64 + 2816), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 1536), iota(0), 40), at((cx.fp as u64 + 2816), iota(0), 40), &v1, 40);
			v39 = fla(cx.fp as u64 + 4096, 40);
			cpy(at((cx.fp as u64 + 8448), iota(0), 40), l64(a1), &v1, 24);
			v42 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
			{ let i = words1(iota(0)); stj_u32(v1, v42, |j| (((cx.fp as u64 + 8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64 + 8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
			cpy(at((cx.fp as u64 + 9728), iota(0), 40), at((cx.fp as u64 + 8448), iota(0), 40), &v1, 40);
			v48 = fla(cx.fp as u64 + 5376, 40);
			cpy(at((cx.fp as u64 + 5376), iota(0), 40), at((cx.fp as u64 + 9728), iota(0), 40), &v1, 40);
			cpy(at((cx.fp as u64 + 4096), iota(0), 40), at((cx.fp as u64 + 5376), iota(0), 40), &v1, 40);
			(v56, v57, v58) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				v59 = i232cfdfd7a02d244(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v21);
				v60 = i232cfdfd7a02d244(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v56, v39);
				v62 = cne_r(v59, v60);
				v63 = and_r(v56, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v57);
				v65 = orr_r(v58, v63);
				v66 = bic_r(v56, v65);
				v68 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v59.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v69 = and_r(v66, v68);
				v71 = bsl_r(v69, ceq_r(v59, splat((-1i64 as i32) as u32)), v64);
				v72 = orr_r(v65, v69);
				v73 = bic_r(v56, v72);
				v74 = any(&v73);
				if v74 {
					(v56, v57, v58) = (v73, v71, v72);
					continue 'l3;
				} else {
					v54 = v71;
					break 'b4;
				}
			}
		} else {
			v52 = ieaf4c5c319b28db1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v10, v14);
			v54 = v52;
			break 'b4;
		}
	}
	return v54;
}

/// `wave_retract_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ecc924cd89a2a3e(cx: Cx) {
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
	id6e75f7bd17a45fa(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ee2f8e1c0b2a823(cx: Cx) {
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
	i5e9819ada6d07993(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `order_rank_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0eedc2b69e2033d4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v158: u32;
	let mut v171: u32;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v136 = bic_r(v60, v113);
							if v115 {
								'b28: {
									v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
									v144 = a2.wrapping_add(((v84.wrapping_mul(v50) as u64)));
									v145 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v114, 176);
									v147 = fla(cx.fp as u64 + 27904, 144);
									v148 = fla(cx.fp as u64 + 32512, 144);
									v149 = (l64(v145)[first(&v114)] as u64);
									v151 = eq64(v145, splat64(v149 as u64));
									v152 = bic_r(v114, v151);
									v153 = any(&v152);
									if v153 {
										i9d9b11dc78aa477f(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, v141, v144);
										v162 = fla(cx.fp as u64 + 52224, 144);
										cpy(at((cx.fp as u64 + 32512), iota(0), 144), at((cx.fp as u64 + 52224), iota(0), 144), &v114, 144);
										break 'b28;
									} else {
										i1c71540e53d6baf7(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v149, v141, v144);
										v166 = fla(cx.fp as u64 + 52224, 144);
										cpy(at((cx.fp as u64 + 32512), iota(0), 144), at((cx.fp as u64 + 52224), iota(0), 144), &v114, 144);
										break 'b28;
									}
								}
								cpy(at((cx.fp as u64 + 27904), iota(0), 144), at((cx.fp as u64 + 32512), iota(0), 144), &v114, 144);
								v171 = (((v141.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v172 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(37888), ..cx }, v114, v145, splat(v171 as u32));
								v173 = fla(cx.fp as u64 + 28040, 144);
								v174 = cne_r(ld_u8(((cx.fp as u64 + 28040)) as *const u8, iota(0), 144), R([vdupq_n_u32(0); 1]));
								v175 = v174;
								v176 = bic_r(v114, v175);
								v177 = fla(cx.fp as u64 + 28012, 144);
								v178 = ld_u32(((cx.fp as u64 + 28012)) as *const u8, iota(0), 144);
								v179 = bsl_r(v176, v178, splat(0u32 as u32));
								v156 = v179;
								break 'b27;
							} else {
								v156 = splat(v43 as u32);
								break 'b27;
							}
						}
						v158 = (words1(bsl_r(v136, splat(0u32 as u32), v156))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v158);
						if v61 {
							v181 = v84.wrapping_add(1u32);
							if v61 {
								if ((v181 < v46)) {
									v84 = v181;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_search`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ef7da21244e8db7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v13: R<1>;
	let mut v19: bool;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u64;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v63: bool;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v144: bool;
	let mut v119: R<2>;
	let mut v123: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v127: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v177: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v224: R<1>;
	let mut v227: R<2>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v239: R<2>;
	let mut v243: R<2>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v563: R<1>;
	let mut v568: R<2>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: R<1>;
	let mut v575: bool;
	let mut v254: bool;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v256: R<1>;
	let mut v560: R<1>;
	let mut v583: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v590: R<2>;
	let mut v591: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: bool;
	let mut v585: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v301: bool;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<2>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v303: R<1>;
	let mut v604: R<1>;
	let mut v606: R<1>;
	let mut v613: bool;
	let mut v295: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v620: R<2>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v625: bool;
	let mut v615: R<2>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v337: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v628: R<1>;
	let mut v629: R<1>;
	let mut v634: R<1>;
	let mut v636: R<1>;
	let mut v638: R<1>;
	let mut v647: R<2>;
	let mut v648: R<1>;
	let mut v649: bool;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v372: bool;
	let mut v652: R<1>;
	let mut v654: R<1>;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v363: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: bool;
	let mut v659: u64;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v665: bool;
	let mut v667: R<1>;
	let mut v354: R<2>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v388: R<1>;
	let mut v389: R<2>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v672: R<1>;
	let mut v676: R<2>;
	let mut v680: R<1>;
	let mut v683: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v411: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v685: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v556: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v429: R<2>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: u64;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: u64;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v458: R<2>;
	let mut v462: R<2>;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: bool;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v489: R<2>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: bool;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v511: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v517: R<1>;
	let mut v518: bool;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v523: R<1>;
	let mut v524: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: bool;
	let mut v534: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v549: R<2>;
	'b4: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v32 = (l64(a0)[first(&v6)] as u64);
		v34 = eq64(a0, splat64(v32 as u64));
		v35 = bic_r(v6, v34);
		v36 = (l64(a1)[first(&v6)] as u64);
		v38 = eq64(a1, splat64(v36 as u64));
		v39 = bic_r(v6, v38);
		v40 = orr_r(v35, v39);
		v41 = (l64(a3)[first(&v6)] as u64);
		v43 = eq64(a3, splat64(v41 as u64));
		v44 = bic_r(v6, v43);
		v45 = orr_r(v40, v44);
		v46 = (l64(a5)[first(&v6)] as u64);
		v48 = eq64(a5, splat64(v46 as u64));
		v49 = bic_r(v6, v48);
		v50 = orr_r(v45, v49);
		v51 = any(&v50);
		if v51 {
			(v58, v59, v60, v61, v62) = (v6, splat(0u32 as u32), v13, splat(0u32 as u32), splat(if v19 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v63 = any(&v58);
					if v63 {
						v72 = lda_u32(add64(a1, splat64(52u64 as u64)), v58);
						v74 = clt_r(v59, v72);
						v75 = and_r(v58, v74);
						v76 = any(&v75);
						if v76 {
							'b14: {
								v82 = ne64(and_r(shrv64(a2, and_r(lo::<1, 2>(cat_w(v59, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
								v83 = v82;
								v84 = bic_r(v75, v83);
								v85 = any(&v84);
								if v85 {
									v88 = ibfda3fd9cd8cfe9f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v84, a0, a1, v59);
									v90 = bsl_r(v84, ceq_r(v88, R([vdupq_n_u32(0); 1])), v82);
									v93 = v90;
									break 'b14;
								} else {
									v93 = v82;
									break 'b14;
								}
							}
							'b22: {
								v94 = v93;
								v95 = and_r(v75, v94);
								v96 = bic_r(v75, v95);
								v97 = bic_r(v96, v60);
								v98 = any(&v97);
								if v98 {
									v101 = ceq_r(v61, splat(12u32 as u32));
									v102 = and_r(v97, v101);
									v103 = bsl_r(v102, splat(if false { u32::MAX } else { 0 }), v62);
									v104 = orr_r(v60, v102);
									v105 = bic_r(v97, v95);
									v106 = bic_r(v105, v104);
									v107 = any(&v106);
									if v107 {
										v119 = add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v61), R([vdupq_n_u32(0); 1])));
										sta_u8(v119, v106, and_r(v59, splat(0xff)));
										v123 = bsl_r(v106, add_r(v61, splat(1u32 as u32)), v61);
										(v110, v111, v112) = (v104, v123, v103);
										break 'b22;
									} else {
										(v110, v111, v112) = (v104, v61, v103);
										break 'b22;
									}
								} else {
									(v110, v111, v112) = (v60, v61, v62);
									break 'b22;
								}
							}
							v113 = bic_r(v75, v110);
							v114 = any(&v113);
							if v114 {
								v127 = bsl_r(v113, add_r(v59, splat(1u32 as u32)), v59);
								(v58, v59, v60, v61, v62) = (v113, v127, v110, v111, v112);
								continue 'l3;
							} else {
								(v65, v66, v67) = (v110, v111, v112);
								break 'b9;
							}
						} else {
							(v65, v66, v67) = (v60, v61, v62);
							break 'b9;
						}
					} else {
						(v65, v66, v67) = (v60, v61, v62);
						break 'b9;
					}
				}
				v68 = bic_r(v6, v65);
				v69 = any(&v68);
				if v69 {
					v131 = clt_r(v66, splat(2u32 as u32));
					v132 = and_r(v68, v131);
					v133 = bsl_r(v132, splat(if false { u32::MAX } else { 0 }), v67);
					v134 = orr_r(v65, v132);
					v135 = bic_r(v68, v134);
					v136 = any(&v135);
					if v136 {
						v139 = R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v66.0[r], vdupq_n_u32(31))))));
						(v142, v143) = (v135, splat(0u32 as u32));
						'l19: loop {
							'b29: {
								v144 = any(&v142);
								if v144 {
									v162 = clt_r(v143, v139);
									v163 = and_r(v142, v162);
									v164 = any(&v163);
									if v164 {
										sta_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v143)), R([vdupq_n_u32(0); 1]))), v163, splat64(18446744073709551615u64 as u64));
										v172 = bic_r(v163, v134);
										v173 = any(&v172);
										if v173 {
											v177 = bsl_r(v172, add_r(v143, splat(1u32 as u32)), v143);
											(v142, v143) = (v172, v177);
											continue 'l19;
										} else {
											break 'b29;
										}
									} else {
										break 'b29;
									}
								} else {
									break 'b29;
								}
							}
							v146 = fla(cx.fp as u64 + 10496, 8);
							{ let i = words1(iota(0)); stj_u64(v135, a2, |j| (((cx.fp as u64 + 10496)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v148 = fla(cx.fp as u64 + 10752, 8);
							{ let i = words1(iota(0)); stj_u64(v135, splat64(0u64 as u64), |j| (((cx.fp as u64 + 10752)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v150 = fla(cx.fp as u64 + 11008, 8);
							{ let i = words1(iota(0)); stj_u64(v135, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 11008)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v152 = i92fa3ce3e4219db1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v135, a0, a1, v146, v148, v150);
							v154 = ceq_r(v152, R([vdupq_n_u32(0); 1]));
							v155 = and_r(v135, v154);
							v156 = bsl_r(v155, splat(if false { u32::MAX } else { 0 }), v133);
							v157 = orr_r(v134, v155);
							v158 = bic_r(v135, v157);
							v159 = any(&v158);
							if v159 {
								v180 = ld64n((cx.fp as u64 + 10496) as u64);
								v181 = ia8356ccf1305eeca(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v158, a3, a4, v66, v180);
								v183 = add_r(a4, mul_r(splat(24u32 as u32), v181));
								v185 = add64(a3, cat_w(v183, R([vdupq_n_u32(0); 1])));
								v186 = ld64n((cx.fp as u64 + 10752) as u64);
								sta_u64(v185, v158, v186);
								v190 = add64(a3, cat_w(add_r(v183, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v191 = ld64n((cx.fp as u64 + 11008) as u64);
								sta_u64(v190, v158, v191);
								v195 = add64(a3, cat_w(add_r(v183, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v196 = ld64n((cx.fp as u64 + 10496) as u64);
								sta_u64(v195, v158, v196);
								v198 = add_r(a4, splat(98304u32 as u32));
								sta_u32(add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v181)), R([vdupq_n_u32(0); 1]))), v158, splat(4294967295u32 as u32));
								(v206, v207, v208, v209) = (v158, v181, v157, v156);
								'l34: loop {
									'b39: {
										v210 = any(&v206);
										if v210 {
											v218 = clt_r(v207, v139);
											v219 = and_r(v206, v218);
											v220 = any(&v219);
											if v220 {
												'b45: {
													v224 = add_r(a4, mul_r(splat(24u32 as u32), v207));
													v227 = lda_u64(add64(a3, cat_w(v224, R([vdupq_n_u32(0); 1]))), v219);
													v229 = eq64(v227, splat64(18446744073709551615u64 as u64));
													v230 = and_r(v219, v229);
													v231 = bic_r(v219, v230);
													v232 = bic_r(v231, v208);
													v233 = any(&v232);
													if v233 {
														v239 = lda_u64(add64(a3, cat_w(add_r(v224, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v232);
														v243 = lda_u64(add64(a3, cat_w(add_r(v224, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v232);
														(v251, v252, v253) = (v232, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
														'l44: loop {
															'b55: {
																v254 = any(&v251);
																if v254 {
																	v259 = clt_r(v252, v66);
																	v260 = and_r(v251, v259);
																	v261 = any(&v260);
																	if v261 {
																		'b64: {
																			v268 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v252), R([vdupq_n_u32(0); 1]))), v260);
																			v269 = v268;
																			v272 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v252.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																			v277 = and_r(v272, eq64(and_r(shrv64(v243, and_r(lo::<1, 2>(cat_w(v268, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																			v278 = v277;
																			v279 = and_r(v260, v278);
																			v280 = any(&v279);
																			if v280 {
																				v283 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v279, a0, a1, v269, v243);
																				v284 = bsl_r(v279, v283, v277);
																				v287 = v284;
																				break 'b64;
																			} else {
																				v287 = v277;
																				break 'b64;
																			}
																		}
																		v288 = v287;
																		v289 = and_r(v260, v288);
																		v290 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v253);
																		v291 = bic_r(v260, v208);
																		v292 = any(&v291);
																		if v292 {
																			v295 = bsl_r(v291, add_r(v252, splat(1u32 as u32)), v252);
																			(v251, v252, v253) = (v291, v295, v290);
																			continue 'l44;
																		} else {
																			v256 = v290;
																			break 'b55;
																		}
																	} else {
																		v256 = v253;
																		break 'b55;
																	}
																} else {
																	v256 = v253;
																	break 'b55;
																}
															}
															(v298, v299, v300) = (v232, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
															'l60: loop {
																'b74: {
																	v301 = any(&v298);
																	if v301 {
																		v306 = clt_r(v299, v66);
																		v307 = and_r(v298, v306);
																		v308 = any(&v307);
																		if v308 {
																			'b86: {
																				v315 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v299), R([vdupq_n_u32(0); 1]))), v307);
																				v316 = v315;
																				v319 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v299.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																				v325 = orr_r(v319, ne64(and_r(shrv64(v243, and_r(lo::<1, 2>(cat_w(v315, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																				v326 = and_r(v307, v325);
																				v327 = bic_r(v307, v326);
																				v328 = bic_r(v327, v208);
																				v329 = any(&v328);
																				if v329 {
																					'b92: {
																						v332 = v256;
																						v333 = and_r(v328, v332);
																						v334 = any(&v333);
																						if v334 {
																							v341 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v333, a0, a1, v316, v243);
																							v343 = bsl_r(v333, ceq_r(v341, R([vdupq_n_u32(0); 1])), v256);
																							v346 = v343;
																							break 'b92;
																						} else {
																							v346 = v256;
																							break 'b92;
																						}
																					}
																					v347 = v346;
																					v348 = and_r(v328, v347);
																					v349 = orr_r(v326, v348);
																					v350 = bic_r(v328, v349);
																					v351 = bic_r(v350, v208);
																					v352 = any(&v351);
																					if v352 {
																						v354 = fla(cx.fp as u64 + 13824, 4);
																						v355 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v351, a0, a1, v316, v243, v354);
																						v357 = cne_r(v355, splat(0u32 as u32));
																						v358 = and_r(v351, v357);
																						v359 = bsl_r(v358, splat(if true { u32::MAX } else { 0 }), v300);
																						v337 = v359;
																						break 'b86;
																					} else {
																						v337 = v300;
																						break 'b86;
																					}
																				} else {
																					v337 = v300;
																					break 'b86;
																				}
																			}
																			v338 = bic_r(v307, v208);
																			v339 = any(&v338);
																			if v339 {
																				v363 = bsl_r(v338, add_r(v299, splat(1u32 as u32)), v299);
																				(v298, v299, v300) = (v338, v363, v337);
																				continue 'l60;
																			} else {
																				v303 = v337;
																				break 'b74;
																			}
																		} else {
																			v303 = v300;
																			break 'b74;
																		}
																	} else {
																		v303 = v300;
																		break 'b74;
																	}
																}
																if v233 {
																	(v368, v369, v370, v371) = (v232, splat(0u32 as u32), v208, v209);
																	'l87: loop {
																		v372 = any(&v368);
																		if v372 {
																			v375 = clt_r(v369, v66);
																			v376 = and_r(v368, v375);
																			v377 = any(&v376);
																			if v377 {
																				'b110: {
																					v384 = lda_u8(add64(a3, cat_w(add_r(add_r(a4, splat(114688u32 as u32)), v369), R([vdupq_n_u32(0); 1]))), v376);
																					v385 = v384;
																					v388 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v207.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v369.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																					v389 = cat_w(v384, R([vdupq_n_u32(0); 1]));
																					v394 = orr_r(v388, ne64(and_r(shrv64(v243, and_r(lo::<1, 2>(v389), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																					v395 = and_r(v376, v394);
																					v396 = bic_r(v376, v395);
																					v397 = bic_r(v396, v370);
																					v398 = any(&v397);
																					if v398 {
																						'b113: {
																							v401 = v256;
																							v402 = and_r(v397, v401);
																							v403 = any(&v402);
																							if v403 {
																								v411 = i55d0110974efa630(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v402, a0, a1, v385, v243);
																								v413 = bsl_r(v402, ceq_r(v411, R([vdupq_n_u32(0); 1])), v256);
																								v416 = v413;
																								break 'b113;
																							} else {
																								v416 = v256;
																								break 'b113;
																							}
																						}
																						v417 = v416;
																						v418 = and_r(v397, v417);
																						v419 = orr_r(v395, v418);
																						v420 = bic_r(v397, v419);
																						v421 = bic_r(v420, v370);
																						v422 = any(&v421);
																						if v422 {
																							'b124: {
																								v424 = v303;
																								v425 = and_r(v421, v424);
																								v426 = any(&v425);
																								if v426 {
																									v429 = fla(cx.fp as u64 + 13824, 4);
																									v430 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v425, a0, a1, v385, v243, v429);
																									v432 = bsl_r(v425, ceq_r(v430, splat(0u32 as u32)), v303);
																									v435 = v432;
																									break 'b124;
																								} else {
																									v435 = v303;
																									break 'b124;
																								}
																							}
																							v436 = v435;
																							v437 = and_r(v421, v436);
																							v438 = orr_r(v419, v437);
																							v439 = bic_r(v421, v438);
																							v440 = bic_r(v439, v370);
																							v441 = any(&v440);
																							if v441 {
																								'b129: {
																									v443 = fla(cx.fp as u64 + 14080, 48);
																									v444 = fla(cx.fp as u64 + 15616, 48);
																									v445 = (l64(a0)[first(&v440)] as u64);
																									v447 = eq64(a0, splat64(v445 as u64));
																									v448 = bic_r(v440, v447);
																									v449 = (l64(a1)[first(&v440)] as u64);
																									v451 = eq64(a1, splat64(v449 as u64));
																									v452 = bic_r(v440, v451);
																									v453 = orr_r(v448, v452);
																									v454 = any(&v453);
																									if v454 {
																										i8487a996847a1b2f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, a0, a1, v385, v243);
																										v458 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v440, 48);
																										break 'b129;
																									} else {
																										i0fccaa79ad2ae87e(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v440, v445, v449, v385, v243);
																										v462 = fla(cx.fp as u64 + 33280, 48);
																										cpy(at((cx.fp as u64 + 15616), iota(0), 48), at((cx.fp as u64 + 33280), iota(0), 48), &v440, 48);
																										break 'b129;
																									}
																								}
																								cpy(at((cx.fp as u64 + 14080), iota(0), 48), at((cx.fp as u64 + 15616), iota(0), 48), &v440, 48);
																								v466 = fla(cx.fp as u64 + 14124, 48);
																								v467 = ld_u32(((cx.fp as u64 + 14124)) as *const u8, iota(0), 48);
																								v469 = ceq_r(v467, splat(0u32 as u32));
																								v470 = and_r(v440, v469);
																								v471 = bsl_r(v470, splat(if false { u32::MAX } else { 0 }), v371);
																								v472 = orr_r(v370, v470);
																								v473 = bic_r(v440, v438);
																								v474 = bic_r(v473, v472);
																								v475 = any(&v474);
																								if v475 {
																									'b134: {
																										v477 = fla(cx.fp as u64 + 17152, 8);
																										v478 = i16d123a163081518(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v474, v443, v227, v239);
																										{ let i = words1(iota(0)); stj_u64(v474, v478, |j| (((cx.fp as u64 + 17152)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																										v480 = fla(cx.fp as u64 + 17408, 8);
																										v481 = fla(cx.fp as u64 + 14088, 48);
																										v482 = ld_u64(((cx.fp as u64 + 14088)) as *const u8, iota(0), 48);
																										v483 = ge64(splat64(4294967295u64 as u64), v239);
																										v486 = and_r(v483, ge64(splat64(4294967295u64 as u64), v482));
																										v487 = and_r(v474, v486);
																										v489 = shr64(mul64(v239, v482), (16u64 as u32) % 64);
																										v490 = bic_r(v474, v438);
																										v491 = bic_r(v490, v487);
																										v492 = any(&v491);
																										if v492 {
																											v496 = ge64(v239, v482);
																											v497 = bic_r(v491, v496);
																											v498 = bsl_w(v497, v482, v239);
																											v499 = bsl_w(v497, v239, v482);
																											v501 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v491, shr64(v498, (16u64 as u32) % 64), v499);
																											v502 = bsl_w(v491, v501, v489);
																											v505 = v502;
																											break 'b134;
																										} else {
																											v505 = v489;
																											break 'b134;
																										}
																									}
																									{ let i = words1(iota(0)); stj_u64(v474, v505, |j| (((cx.fp as u64 + 17408)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v507 = fla(cx.fp as u64 + 17664, 8);
																									{ let i = words1(iota(0)); stj_u64(v474, orr_r(v243, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v389), splat(63)))), |j| (((cx.fp as u64 + 17664)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																									v511 = i92fa3ce3e4219db1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v474, a0, a1, v507, v477, v480);
																									v513 = ceq_r(v511, R([vdupq_n_u32(0); 1]));
																									v514 = and_r(v474, v513);
																									v515 = bsl_r(v514, splat(if false { u32::MAX } else { 0 }), v471);
																									v516 = orr_r(v472, v514);
																									v517 = bic_r(v490, v516);
																									v518 = any(&v517);
																									if v518 {
																										v520 = ld64n((cx.fp as u64 + 17664) as u64);
																										v521 = ia8356ccf1305eeca(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v517, a3, a4, v66, v520);
																										v523 = add_r(a4, mul_r(splat(24u32 as u32), v521));
																										v524 = ld64n((cx.fp as u64 + 17152) as u64);
																										v526 = add64(a3, cat_w(v523, R([vdupq_n_u32(0); 1])));
																										v527 = lda_u64(v526, v517);
																										v529 = lt64(v524, v527);
																										v530 = and_r(v517, v529);
																										v531 = any(&v530);
																										if v531 {
																											v534 = ld64n((cx.fp as u64 + 17152) as u64);
																											sta_u64(v526, v530, v534);
																											v538 = add64(a3, cat_w(add_r(v523, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v539 = ld64n((cx.fp as u64 + 17408) as u64);
																											sta_u64(v538, v530, v539);
																											v543 = add64(a3, cat_w(add_r(v523, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																											v544 = ld64n((cx.fp as u64 + 17664) as u64);
																											sta_u64(v543, v530, v544);
																											v549 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v521)), R([vdupq_n_u32(0); 1])));
																											sta_u32(v549, v530, orr_r(v207, R(core::array::from_fn(|r| vshlq_u32(v369.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))));
																											(v406, v407) = (v516, v515);
																											break 'b110;
																										} else {
																											(v406, v407) = (v516, v515);
																											break 'b110;
																										}
																									} else {
																										(v406, v407) = (v516, v515);
																										break 'b110;
																									}
																								} else {
																									(v406, v407) = (v472, v471);
																									break 'b110;
																								}
																							} else {
																								(v406, v407) = (v370, v371);
																								break 'b110;
																							}
																						} else {
																							(v406, v407) = (v370, v371);
																							break 'b110;
																						}
																					} else {
																						(v406, v407) = (v370, v371);
																						break 'b110;
																					}
																				}
																				v408 = bic_r(v376, v406);
																				v409 = any(&v408);
																				if v409 {
																					v556 = bsl_r(v408, add_r(v369, splat(1u32 as u32)), v369);
																					(v368, v369, v370, v371) = (v408, v556, v406, v407);
																					continue 'l87;
																				} else {
																					(v246, v247) = (v406, v407);
																					break 'b45;
																				}
																			} else {
																				(v246, v247) = (v370, v371);
																				break 'b45;
																			}
																		} else {
																			(v246, v247) = (v370, v371);
																			break 'b45;
																		}
																	}
																} else {
																	(v246, v247) = (v208, v209);
																	break 'b45;
																}
															}
														}
													} else {
														(v246, v247) = (v208, v209);
														break 'b45;
													}
												}
												v248 = bic_r(v219, v246);
												v249 = any(&v248);
												if v249 {
													v560 = bsl_r(v248, add_r(v207, splat(1u32 as u32)), v207);
													(v206, v207, v208, v209) = (v248, v560, v246, v247);
													continue 'l34;
												} else {
													(v212, v213) = (v246, v247);
													break 'b39;
												}
											} else {
												(v212, v213) = (v208, v209);
												break 'b39;
											}
										} else {
											(v212, v213) = (v208, v209);
											break 'b39;
										}
									}
									v214 = bic_r(v158, v212);
									v215 = any(&v214);
									if v215 {
										v563 = sub_r(v139, splat(1u32 as u32));
										v568 = lda_u64(add64(a3, cat_w(add_r(a4, mul_r(splat(24u32 as u32), v563)), R([vdupq_n_u32(0); 1]))), v214);
										v570 = eq64(v568, splat64(18446744073709551615u64 as u64));
										v571 = and_r(v214, v570);
										v572 = bsl_r(v571, splat(if false { u32::MAX } else { 0 }), v213);
										v573 = orr_r(v212, v571);
										v574 = bic_r(v214, v573);
										v575 = any(&v574);
										if v575 {
											(v580, v581, v582) = (v574, v563, splat(0u32 as u32));
											'l52: loop {
												'b63: {
													v583 = any(&v580);
													if v583 {
														v590 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v581)), R([vdupq_n_u32(0); 1])));
														v591 = lda_u32(v590, v580);
														v593 = cne_r(v591, splat(4294967295u32 as u32));
														v594 = and_r(v580, v593);
														v595 = any(&v594);
														if v595 {
															v599 = bsl_r(v594, add_r(v582, splat(1u32 as u32)), v582);
															v600 = bic_r(v594, v573);
															v601 = any(&v600);
															if v601 {
																v604 = lda_u32(v590, v600);
																v606 = bsl_r(v600, and_r(v604, splat(65535u32 as u32)), v581);
																(v580, v581, v582) = (v600, v606, v599);
																continue 'l52;
															} else {
																v585 = v599;
																break 'b63;
															}
														} else {
															v585 = v582;
															break 'b63;
														}
													} else {
														v585 = v582;
														break 'b63;
													}
												}
												(v609, v610, v611, v612) = (v574, v563, v585, splat64(0u64 as u64));
												'l69: loop {
													'b83: {
														v613 = any(&v609);
														if v613 {
															v620 = add64(a3, cat_w(add_r(v198, mul_r(splat(4u32 as u32), v610)), R([vdupq_n_u32(0); 1])));
															v621 = lda_u32(v620, v609);
															v623 = cne_r(v621, splat(4294967295u32 as u32));
															v624 = and_r(v609, v623);
															v625 = any(&v624);
															if v625 {
																v628 = add_r(a4, splat(114688u32 as u32));
																v629 = lda_u32(v620, v624);
																v634 = lda_u8(add64(a3, cat_w(add_r(v628, R(core::array::from_fn(|r| vshlq_u32(v629.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32)))))), R([vdupq_n_u32(0); 1]))), v624);
																v636 = bsl_r(v624, sub_r(v611, splat(1u32 as u32)), v611);
																v638 = lda_u32(add64(a1, splat64(56u64 as u64)), v624);
																sta_u8(add64(a5, cat_w(add_r(add_r(v638, splat(24u32 as u32)), v636), R([vdupq_n_u32(0); 1]))), v624, v634);
																v647 = bsl_w(v624, orr_r(v612, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(v634, R([vdupq_n_u32(0); 1]))), splat(63)))), v612);
																v648 = bic_r(v624, v573);
																v649 = any(&v648);
																if v649 {
																	v652 = lda_u32(v620, v648);
																	v654 = bsl_r(v648, and_r(v652, splat(65535u32 as u32)), v610);
																	(v609, v610, v611, v612) = (v648, v654, v636, v647);
																	continue 'l69;
																} else {
																	v615 = v647;
																	break 'b83;
																}
															} else {
																v615 = v612;
																break 'b83;
															}
														} else {
															v615 = v612;
															break 'b83;
														}
													}
													'b98: {
														if v575 {
															(v657, v658) = (0u32, v585);
															'l97: loop {
																'b107: {
																	v659 = (v657 as u64);
																	v663 = eq64(and_r(shr64(v615, (v659 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v664 = and_r(v574, v663);
																	v665 = any(&v664);
																	if v665 {
																		v672 = lda_u32(add64(a1, splat64(56u64 as u64)), v664);
																		v676 = add64(a5, cat_w(add_r(add_r(v672, splat(24u32 as u32)), v658), R([vdupq_n_u32(0); 1])));
																		sta_u8(v676, v664, splat(((v657 as u8)) as u32));
																		v680 = bsl_r(v664, add_r(v658, splat(1u32 as u32)), v658);
																		v683 = v680;
																		break 'b107;
																	} else {
																		v683 = v658;
																		break 'b107;
																	}
																}
																if v575 {
																	v685 = v657.wrapping_add(1u32);
																	if v575 {
																		if ((v685 < 64u32)) {
																			(v657, v658) = (v685, v683);
																			continue 'l97;
																		} else {
																			break 'b98;
																		}
																	} else {
																		break 'b98;
																	}
																} else {
																	break 'b98;
																}
															}
														} else {
															break 'b98;
														}
													}
													v667 = bsl_r(v574, splat(if true { u32::MAX } else { 0 }), v572);
													v56 = v667;
													break 'b4;
												}
											}
										} else {
											v56 = v572;
											break 'b4;
										}
									} else {
										v56 = v213;
										break 'b4;
									}
								}
							} else {
								v56 = v156;
								break 'b4;
							}
						}
					} else {
						v56 = v133;
						break 'b4;
					}
				} else {
					v56 = v67;
					break 'b4;
				}
			}
		} else {
			v54 = i7c4298e1499ce654(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v32, v36, a2, v41, a4, v46);
			v56 = v54;
			break 'b4;
		}
	}
	return v56;
}

/// `i128_max`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f127fdee437cd2b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	v0 = k;
	v4 = add64(a0, splat64(8u64 as u64));
	v5 = lda_u64(v4, v0);
	v6 = add64(a1, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = lt64s(v5, v7);
	v9 = v8;
	v10 = bic_r(v0, v9);
	v11 = lda_u64(v4, v10);
	v12 = lda_u64(v6, v10);
	v13 = eq64(v11, v12);
	v14 = v13;
	v15 = and_r(v10, v14);
	v16 = lda_u64(a0, v15);
	v17 = lda_u64(a1, v15);
	v20 = orr_r(v8, and_r(v13, lt64(v16, v17)));
	v21 = fla(cx.fp as u64 + 3328, 16);
	v22 = v20;
	v23 = and_r(v0, v22);
	v24 = bic_r(v0, v22);
	v25 = lda_u64(a1, v23);
	v26 = lda_u64(a0, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v26, v25), |j| (((cx.fp as u64 + 3328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 3336, 16);
	v30 = lda_u64(v6, v23);
	v31 = lda_u64(v4, v24);
	{ let i = words1(iota(0)); stj_u64(v0, bsl_w(v24, v31, v30), |j| (((cx.fp as u64 + 3336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
	v34 = fla(cx.fp as u64 + 4096, 16);
	cpy(at((cx.fp as u64 + 4096), iota(0), 16), at((cx.fp as u64 + 3328), iota(0), 16), &v0, 16);
	v36 = fla(cx.fp as u64 + 1024, 16);
	cpy(at((cx.fp as u64 + 1024), iota(0), 16), at((cx.fp as u64 + 4096), iota(0), 16), &v0, 16);
	v38 = fla(cx.fp as u64 + 1536, 16);
	cpy(at((cx.fp as u64 + 1536), iota(0), 16), at((cx.fp as u64 + 1024), iota(0), 16), &v0, 16);
	return ;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f43869b8a0800c4(cx: Cx, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v94: R<2>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla(cx.fp as u64 + 1280, 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla(cx.fp as u64 + 1536, 4);
				v32 = ia9381834a034c3d2(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 1536)) as *const u32).add(16 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v94;
	}
}

/// `rl_cell`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f50962636ac7bc5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = iab615aa08b383605(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i3e95ce1fd149c335(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla(cx.fp as u64 + 7168, 32);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v42 = add64(v39, splat64(v41 as u64));
						v44 = iddcd5f090e1d6b17(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let i = words1(iota(0)); stj_u64(v31, v44, |j| (((cx.fp as u64 + 7168).wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla(cx.fp as u64 + 7168, 32);
			v55 = fla(cx.fp as u64 + 8192, 12);
			v56 = i83fd2ee25318af44(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v31, splat64(a0 as u64), v53, v54, v55);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = ld_u32(((cx.fp as u64 + 8192)) as *const u8, iota(0), 12);
				v76 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v62, a0, v75);
				v77 = fla(cx.fp as u64 + 8196, 12);
				v78 = ld_u32(((cx.fp as u64 + 8196)) as *const u8, iota(0), 12);
				v82 = lda_u32(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

/// `ch_first2`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f59fbc9b3217bb5(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla(cx.fp as u64 + 6400, 368);
					v22 = fla(cx.fp as u64 + 18176, 368);
					if v12 {
						ia11ebbaf5b63f788(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, a0, a1, 0u32, a2, 1u32, a3);
						v25 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					} else {
						i1969e2bf190b1530(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v8, a1, 0u32, a2, 1u32, a3);
						v29 = fla(cx.fp as u64 + 61440, 368);
						cpy(at((cx.fp as u64 + 18176), iota(0), 368), at((cx.fp as u64 + 61440), iota(0), 368), &v0, 368);
						break 'b8;
					}
				}
				cpy(at((cx.fp as u64 + 6400), iota(0), 368), at((cx.fp as u64 + 18176), iota(0), 368), &v0, 368);
				v33 = i447d44afd9146895(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v0, v21);
				v18 = v33;
				break 'b5;
			}
		} else {
			v16 = i9a3a0a863776163a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `po_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f76094bf4c6f964(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v15: R<1>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v1 = k;
	v8 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(v11, v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 9984, 8);
					{ let i = words1(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = (words1(v11)[first(&v20)] as u32);
					v27 = if34094f45fe0076b(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, splat64(a0 as u64), splat64(a1 as u64), a2, v26, v24);
					v29 = ceq_r(v27, splat(6u32 as u32));
					v30 = and_r(v20, v29);
					v31 = bsl_r(v30, splat(1u32 as u32), v12);
					if v21 {
						v35 = bsl_r(v20, add_r(v11, splat(1u32 as u32)), v11);
						(v10, v11, v12) = (v20, v35, v31);
						continue 'l1;
					} else {
						v15 = v31;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `wv_proposer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f7d4b59e2bc4fe6(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v70: R<1>;
	let mut v76: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v78: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v79: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: u32;
	let mut v120: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: R<1>;
	let mut v133: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v137: R<1>;
	'b3: {
		v0 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v28 = i9dd2241d2247c908(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v0, a0, a1);
		(((a2 as u64)) as *mut u32).write_unaligned((words1(v28)[last(&v0)] as u32));
		(((a3 as u64)) as *mut u32).write_unaligned(0u32);
		v31 = add_r(a1, splat(12u32 as u32));
		v34 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v0, v31), 1);
		v36 = R(core::array::from_fn(|r| vshlq_u32(and_r(v34, splat(33423360u32 as u32)).0[r], vdupq_n_s32(-(((17u32 as u32) % 32) as i32)))));
		v39 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v0, a1), 1);
		v40 = cne_r(v39, splat(2u32 as u32));
		v42 = orr_r(v40, ceq_r(v36, splat(0u32 as u32)));
		v43 = v42;
		v44 = bic_r(v0, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i928bc5b099814c59(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v44, a0, a1);
			v48 = bsl_r(v44, v47, v42);
			v51 = v48;
			break 'b3;
		} else {
			v51 = v42;
			break 'b3;
		}
	}
	'b7: {
		v52 = v51;
		v53 = and_r(v0, v52);
		v54 = bic_r(v0, v53);
		v55 = any(&v54);
		if v55 {
			v57 = fla(cx.fp as u64 + 10496, 280);
			v58 = a0.wrapping_add(208u64);
			v59 = add_r(a1, splat(24u32 as u32));
			v62 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v54, v59), 1);
			v63 = fla(cx.fp as u64 + 19456, 280);
			i7d62b813ba1fcb53(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v54, a0, v21, v23, v25, v27, v58, v62, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v65 = fla(cx.fp as u64 + 48640, 280);
			cpy(at((cx.fp as u64 + 19456), iota(0), 280), at((cx.fp as u64 + 48640), iota(0), 280), &v54, 280);
			cpy(at((cx.fp as u64 + 10496), iota(0), 280), at((cx.fp as u64 + 19456), iota(0), 280), &v54, 280);
			(v72, v73, v74, v75) = (v54, splat(0u32 as u32), a1, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v72);
					if v76 {
						v81 = clt_r(v73, splat(8u32 as u32));
						v82 = R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v73.0[r], vdupq_n_u32(31)))))));
						v85 = and_r(v81, cne_r(v82, splat(0u32 as u32)));
						v86 = and_r(v72, v85);
						v87 = any(&v86);
						if v87 {
							'b15: {
								v90 = add_r(v74, splat(8u32 as u32));
								v93 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v86, v90), 1);
								v98 = bsl_r(v86, add_r(v74, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v93)))), v74);
								v100 = ceq_r(and_r(v82, splat(1u32 as u32)), splat(0u32 as u32));
								v101 = v100;
								v102 = bic_r(v86, v101);
								v103 = any(&v102);
								if v103 {
									v106 = i928bc5b099814c59(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v102, a0, v98);
									v107 = bsl_r(v102, v106, v100);
									v110 = v107;
									break 'b15;
								} else {
									v110 = v100;
									break 'b15;
								}
							}
							'b20: {
								v111 = v110;
								v112 = and_r(v86, v111);
								v113 = bic_r(v86, v112);
								v114 = bic_r(v113, v53);
								v115 = any(&v114);
								if v115 {
									v117 = (((a3 as u64)) as *const u32).read_unaligned();
									(((a3 as u64)) as *mut u32).write_unaligned(v117.wrapping_add(1u32));
									v120 = i8243ef8f425486d7(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v114, v57, v98);
									v121 = (((a2 as u64)) as *const u32).read_unaligned();
									v123 = clt_r(v120, splat(v121 as u32));
									v124 = and_r(v114, v123);
									v125 = any(&v124);
									if v125 {
										(((a2 as u64)) as *mut u32).write_unaligned((words1(v120)[last(&v124)] as u32));
										v133 = bsl_r(v124, v98, v75);
										v128 = v133;
										break 'b20;
									} else {
										v128 = v75;
										break 'b20;
									}
								} else {
									v128 = v75;
									break 'b20;
								}
							}
							v129 = bic_r(v86, v53);
							v130 = any(&v129);
							if v130 {
								v137 = bsl_r(v129, add_r(v73, splat(1u32 as u32)), v73);
								(v72, v73, v74, v75) = (v129, v137, v98, v128);
								continue 'l6;
							} else {
								v78 = v128;
								break 'b12;
							}
						} else {
							v78 = v75;
							break 'b12;
						}
					} else {
						v78 = v75;
						break 'b12;
					}
				}
				v79 = bsl_r(v54, v78, splat(4294967295u32 as u32));
				v70 = v79;
				break 'b7;
			}
		} else {
			v70 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v70;
}

/// `wave_join_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fa5b762b2722ff8(cx: Cx) {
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
	i328b7119fca0c1b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fa944f0d07ab103(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 16], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_pick_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fb445f529560bcf(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v84: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64 + 7680);
	v52 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64 + 37376);
	{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v60, 176);
				v68 = i005c5798a67d6c93(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				v70 = ne64(v68, splat64(0u64 as u64));
				v71 = and_r(v60, v70);
				v72 = any(&v71);
				if v72 {
					sta_u32(add64(v68, splat64(0u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(4u64 as u64)), v71, splat(0u32 as u32));
					sta_u32(add64(v68, splat64(8u64 as u64)), v71, splat(0u32 as u32));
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
					v84 = 0u32;
					'l13: loop {
						'b18: {
							v90 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v91 = a4.wrapping_add(v90);
							v92 = a5.wrapping_add(v90);
							v97 = (((v91.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v98 = (v97 != 0u32);
							if v98 {
								'b19: {
									v108 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v109 = (v108 != 0u32);
									if v109 {
										v123 = splat(if v109 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v121 = bsl_r(v60, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
										v123 = v121;
										break 'b19;
									}
								}
								v125 = bsl_r(v60, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v98 { u32::MAX } else { 0 }));
								v112 = v125;
								break 'b18;
							} else {
								v112 = splat(if v98 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v113 = v112;
							v114 = and_r(v60, v113);
							v115 = any(&v114);
							if v115 {
								v130 = v91.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v60, v113);
							if v115 {
								v141 = a1.wrapping_add((((v84.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v145 = id0b1cf68ddf9145d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v114, v51, v141, a2.wrapping_add(((v84.wrapping_mul(v50) as u64))), a3, v91, v92);
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v136, splat(0u32 as u32), splat(v148 as u32)))[first(&v60)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v91, a3, v150);
						if v61 {
							v153 = v84.wrapping_add(1u32);
							if v61 {
								if ((v153 < v46)) {
									v84 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fccaa79ad2ae87e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>) {
	let mut v3: R<1>;
	let mut v15: R<1>;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v168: R<1>;
	let mut v171: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v200: R<2>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v211: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	'b3: {
		v3 = k;
		v15 = R([vdupq_n_u32(0); 1]);
		v24 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1 as u64)) as *const u64).read_unaligned();
		v28 = fla(cx.fp as u64 + 9472, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla(cx.fp as u64 + 9480, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla(cx.fp as u64 + 9488, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla(cx.fp as u64 + 9496, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = fla(cx.fp as u64 + 9504, 48);
		{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v38 = fla(cx.fp as u64 + 9512, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v40 = fla(cx.fp as u64 + 9516, 48);
		{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v42 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v43 = fla(cx.fp as u64 + 11264, 4);
		v44 = id0034213450905ef(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v43);
		v45 = v26.wrapping_add(1448u32);
		v47 = add_r(splat(v45 as u32), mul_r(splat(4u32 as u32), a2));
		v50 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v47), 1);
		v51 = ceq_r(v50, v44);
		v52 = v26.wrapping_add(936u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(8u32 as u32), a2));
		v57 = ld_u64((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v3, v54), 1);
		v58 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v3, a0, a1, a2);
		v59 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
		v60 = v59;
		v61 = and_r(v3, v60);
		v62 = any(&v61);
		if v62 {
			v64 = if758d4ce117a6d39(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, a0, a1, a2);
			v66 = (((v27.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
			v69 = bsl_r(v61, eq64(v64, splat64(((v66 as i64)) as u64)), v59);
			v72 = v69;
			break 'b3;
		} else {
			v72 = v59;
			break 'b3;
		}
	}
	'b6: {
		v73 = v72;
		v74 = and_r(v3, v73);
		v75 = any(&v74);
		if v75 {
			{ let i = words1(iota(0)); stj_u32(v74, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v78 = v51;
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v78);
			v82 = lt64(v57, splat64(65536u64 as u64));
			v83 = bic_r(v79, v82);
			{ let i = words1(iota(0)); stj_u64(v74, bsl_w(v80, splat64(65536u64 as u64), bsl_w(v83, splat64(65536u64 as u64), v57)), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v74, orr_r(bsl_r(v80, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v90 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v74, v90, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v92 = fla(cx.fp as u64 + 14336, 48);
			cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v74, 48);
			v96 = v74;
			break 'b6;
		} else {
			v96 = v15;
			break 'b6;
		}
	}
	v97 = bic_r(v3, v96);
	v98 = any(&v97);
	if v98 {
		'b11: {
			v100 = fla(cx.fp as u64 + 12544, 4);
			v101 = fla(cx.fp as u64 + 12800, 4);
			v102 = i8c8d62d33648623e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v97, splat64(a0 as u64), splat64(a1 as u64), a2, v100, v101);
			v103 = ceq_r(v102, splat(4294967295u32 as u32));
			v104 = v103;
			v105 = and_r(v97, v104);
			v106 = any(&v105);
			if v106 {
				v109 = ie38cfe7fd1d35617(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v110 = i47ffe7b05cb43e34(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, a0, a1, a2);
				v111 = i5faacd85f1ce78de(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v105, v27, v109, v110);
				v113 = bsl_r(v105, cne_r(v111, splat(4294967295u32 as u32)), v103);
				v116 = v113;
				break 'b11;
			} else {
				v116 = v103;
				break 'b11;
			}
		}
		v117 = v116;
		v118 = and_r(v97, v117);
		v119 = fla(cx.fp as u64 + 14336, 48);
		cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v118, 48);
		v121 = orr_r(v96, v118);
		v122 = bic_r(v97, v121);
		v123 = any(&v122);
		if v123 {
			'b18: {
				v125 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v127 = cne_r(v125, splat(4294967295u32 as u32));
				v128 = and_r(v122, v127);
				v129 = bic_r(v122, v127);
				v130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(16 * r))));
				v131 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12544)) as *const u32).add(16 * r))));
				v132 = bsl_r(v129, v131, v130);
				v133 = fla(cx.fp as u64 + 11520, 4);
				v134 = ic540a76b22ef250e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, v42, v44, v133);
				{ let i = words1(iota(0)); stj_u32(v122, splat(1u32 as u32), |j| (((cx.fp as u64 + 9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v136 = i99f8a8699d73d14e(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, a0, v132, 0u64, 0u32);
				{ let i = words1(iota(0)); stj_u64(v122, v136, |j| (((cx.fp as u64 + 9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v138 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(16 * r))));
				v140 = id87c3e4dc6f87ae5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, splat64(a0 as u64), v132, v134, v138, add64(v28, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v122, v140, |j| (((cx.fp as u64 + 9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v142 = i35fd4b14a465bd68(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v122, a0, a1, a2);
				v144 = ceq_r(v142, R([vdupq_n_u32(0); 1]));
				v145 = and_r(v122, v144);
				v146 = any(&v145);
				if v146 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v145, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v145, splat(5u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v151 = v51;
						v152 = and_r(v145, v151);
						v153 = any(&v152);
						if v153 {
							v161 = lt64(v57, splat64(65536u64 as u64));
							v162 = bic_r(v152, v161);
							{ let i = words1(iota(0)); stj_u64(v152, bsl_w(v162, splat64(65536u64 as u64), v57), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v152, splat(7u32 as u32), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v168 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v145, orr_r(v168, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v171 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v145, v171, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v145, 48);
					v174 = orr_r(v121, v145);
					v156 = v174;
					break 'b18;
				} else {
					v156 = v121;
					break 'b18;
				}
			}
			v157 = bic_r(v122, v156);
			v158 = any(&v157);
			if v158 {
				'b26: {
					v176 = ld_u64(((cx.fp as u64 + 9496)) as *const u8, iota(0), 48);
					v177 = fla(cx.fp as u64 + 13568, 4);
					v178 = ia419b438d294804d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v157, splat64(a0 as u64), splat64(a1 as u64), a2, v132, v44, v176, v177);
					v179 = v51;
					v180 = bic_r(v157, v179);
					{ let i = words1(iota(0)); stj_u64(v157, bsl_w(v180, v178, v57), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v183 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 13568)) as *const u32).add(16 * r))));
					{ let i = words1(iota(0)); stj_u32(v157, bsl_r(v180, v183, splat(7u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v188 = cne_r(v186, splat(0u32 as u32));
					v189 = and_r(v157, v188);
					v190 = any(&v189);
					if v190 {
						'b27: {
							v193 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
							v195 = lt64(splat64(65536u64 as u64), v193);
							v196 = and_r(v189, v195);
							v197 = any(&v196);
							if v197 {
								{ let i = words1(iota(0)); stj_u64(v196, splat64(65536u64 as u64), |j| (((cx.fp as u64 + 9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v211 = ld_u32(((cx.fp as u64 + 9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v189, orr_r(v211, splat(128u32 as u32)), |j| (((cx.fp as u64 + 9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v200 = ld_u64(((cx.fp as u64 + 9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v157, v200, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v202 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(16 * r))));
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = bic_r(v157, v204);
					v206 = any(&v205);
					if v206 {
						v215 = ic747e601b0dc39b9(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v205, a0, a1, a2, a3, v178);
						v216 = bsl_w(v205, v215, splat64(18446744073709551615u64 as u64));
						v219 = v216;
						break 'b30;
					} else {
						v219 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v221 = ne64(v219, splat64(18446744073709551615u64 as u64));
					v222 = and_r(v157, v221);
					v223 = any(&v222);
					if v223 {
						{ let i = words1(iota(0)); stj_u64(v222, v219, |j| (((cx.fp as u64 + 9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpy(at((cx.fp as u64 + 14336), iota(0), 48), at((cx.fp as u64 + 9472), iota(0), 48), &v157, 48);
				return ;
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

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0fd7b0dc4b7c3014(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	v3 = k;
	v9 = fla(cx.fp as u64 + 5888, 368);
	cpy(at((cx.fp as u64 + 5888), iota(0), 368), l64(a0), &v3, 176);
	v11 = fla(cx.fp as u64 + 6196, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6196)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v13 = fla(cx.fp as u64 + 6200, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6200)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v15 = fla(cx.fp as u64 + 6204, 368);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64 + 6204)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 6192, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6192)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v19 = fla(cx.fp as u64 + 6208, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64 + 6208)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v21 = fla(cx.fp as u64 + 6212, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6212)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v23 = fla(cx.fp as u64 + 6216, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6216)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v25 = fla(cx.fp as u64 + 6220, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6220)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v27 = fla(cx.fp as u64 + 6224, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6224)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v29 = fla(cx.fp as u64 + 6228, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6228)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v31 = fla(cx.fp as u64 + 6232, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6232)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v33 = fla(cx.fp as u64 + 6240, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6240)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v35 = fla(cx.fp as u64 + 6248, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6248)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v37 = fla(cx.fp as u64 + 6064, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6064)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v39 = fla(cx.fp as u64 + 6184, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64 + 6184)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v41 = fla(cx.fp as u64 + 6188, 368);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 6188)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v43 = fla(cx.fp as u64 + 6152, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6152)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v45 = fla(cx.fp as u64 + 6160, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 6160)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 6168, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6168)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v49 = fla(cx.fp as u64 + 6176, 368);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64 + 6176)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 17920, 368);
	cpy(at((cx.fp as u64 + 17920), iota(0), 368), at((cx.fp as u64 + 5888), iota(0), 368), &v3, 368);
	return ;
}

/// `merge_enc_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i100f023bfe9d49a9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 216);
		v9 = fla(cx.fp as u64 + 14336, 216);
		if1e0436c498d59a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 52736, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 52736), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v14 = fla(cx.fp as u64 + 21248, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7636, 216);
		v19 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v20 = fla(cx.fp as u64 + 23296, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 35840, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 25600, 104);
		v39 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v40 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v39);
		v41 = fla(cx.fp as u64 + 32768, 64);
		cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v43 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
		v45 = lda_u32(add64(v43, splat64(4u64 as u64)), v2);
		v46 = fla(cx.fp as u64 + 28928, 104);
		v48 = splat(if ((v40 == v40)) { u32::MAX } else { 0 });
		v49 = bic_r(v2, v48);
		v50 = (l64(v8)[first(&v2)] as u64);
		v52 = eq64(v8, splat64(v50 as u64));
		v53 = bic_r(v2, v52);
		v54 = orr_r(v49, v53);
		v55 = any(&v54);
		if v55 {
			ie359246c3897969b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v40 as u64), v8, v45);
			v58 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		} else {
			id0e6d2572c3ac151(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v40, v50, v45);
			v62 = fla(cx.fp as u64 + 58880, 104);
			cpy(at((cx.fp as u64 + 28928), iota(0), 104), at((cx.fp as u64 + 58880), iota(0), 104), &v2, 104);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 25600), iota(0), 104), at((cx.fp as u64 + 28928), iota(0), 104), &v2, 104);
	cpy(at((cx.fp as u64 + 32768), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
	v67 = ld_u64(((cx.fp as u64 + 32768)) as *const u8, iota(0), 64);
	v69 = lda_u32(add64(v67, splat64(8u64 as u64)), v2);
	v71 = cne_r(v69, splat(0u32 as u32));
	v72 = bic_r(v2, v71);
	v73 = fla(cx.fp as u64 + 25700, 104);
	v74 = ld_u32(((cx.fp as u64 + 25700)) as *const u8, iota(0), 104);
	v75 = fla(cx.fp as u64 + 25688, 104);
	v76 = ld_u32(((cx.fp as u64 + 25688)) as *const u8, iota(0), 104);
	return bsl_r(v72, mul_r(v74, v76), splat(0u32 as u32));
}

/// `k0_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i102a1965e6580372(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v1: R<1>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v70: u64;
	let mut v71: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: u64;
	let mut v86: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: i32;
	let mut v98: u64;
	let mut v106: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(144u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(36u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (cx.fp as u64 + 3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 36);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (cx.fp as u64 + 3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (cx.fp as u64 + 3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (cx.fp as u64 + 3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (cx.fp as u64 + 3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (cx.fp as u64 + 3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (cx.fp as u64 + 3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (cx.fp as u64 + 3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v52 = (cx.fp as u64 + 3360);
					(((v52 as u64)) as *mut u32).write_unaligned(6u32);
					v55 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v56 = a0.wrapping_add(72u64);
					v58 = v56.wrapping_add(v28.wrapping_mul(8u64));
					v59 = (((v58 as u64)) as *const u64).read_unaligned();
					v60 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v59, v60, 0u32, a2);
					v62 = (((v58 as u64)) as *const u64).read_unaligned();
					v63 = (((v30 as u64)) as *const u32).read_unaligned();
					i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v62, v63, 1u32, a3);
					if ((v55 > 2u32)) {
						v75 = (((v58 as u64)) as *const u64).read_unaligned();
						v76 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v75, v76, 2u32, a4);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v55 > 3u32)) {
						v82 = (((v58 as u64)) as *const u64).read_unaligned();
						v83 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v82, v83, 3u32, a5);
						v85 = (((v58 as u64)) as *const u64).read_unaligned();
						v86 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v85, v86, 4u32, a6);
						v88 = (((v58 as u64)) as *const u64).read_unaligned();
						v89 = (((v30 as u64)) as *const u32).read_unaligned();
						i72744d8e944deeac(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v88, v89, 5u32, a7);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v93 = (((v58 as u64)) as *const u64).read_unaligned();
				v94 = (((v30 as u64)) as *const u32).read_unaligned();
				v96 = (((a0.wrapping_add(148u64) as u64)) as *const i32).read_unaligned();
				v98 = (((v93.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v93.wrapping_add(((v98.wrapping_add(((4u32.wrapping_mul(v94) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v96);
				i64e9502459b143dd(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v1, v93, v94, v96);
				v106 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v106.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v70 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v71 = (((v70 as u64)) as *const u32).read_unaligned();
	(((v70 as u64)) as *mut u32).write_unaligned(v71.wrapping_add(1u32));
	return ;
}

