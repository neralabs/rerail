//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7d48509dba6babe(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<2>, a5: u64) -> R<1> {
	let mut v14: R<1>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v183: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: u64;
	let mut v48: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: u64;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v146: R<2>;
	let mut v148: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v167: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v178: R<1>;
	'b3: {
		v14 = k;
		v180 = fla((fp as u64).wrapping_add(0), 4);
		v181 = (fp as u64).wrapping_add(0);
		v182 = a5.wrapping_sub(v181);
		v183 = add64(v180, splat64(v182 as u64));
		v44 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v45 = i1a9b9e697edaab4d(cx, fp.wrapping_add(14336), v14, a0, splat(v44 as u32));
		v46 = (((a2 as u64)) as *const u64).read_unaligned();
		v48 = i1a9b9e697edaab4d(cx, fp.wrapping_add(20992), v14, a0, splat(((v46 as u32)) as u32));
		v50 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v51 = i1a9b9e697edaab4d(cx, fp.wrapping_add(14336), v14, a0, splat(v50 as u32));
		v53 = lda_u64_o(add64(v48, splat64(328u64 as u64)), v14);
		v54 = lo::<1, 2>(v53);
		v57 = add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), add_r(v54, splat(1u32 as u32))));
		v61 = add64(v45, cat_w(add_r(splat(428u32 as u32), mul_r(splat(4u32 as u32), v54)), R([vdupq_n_u32(0); 1])));
		v62 = lda_u32(v61, v14);
		v64 = add_r(v57, mul_r(splat(36u32 as u32), v62));
		v65 = mul_r(splat(2u32 as u32), a3);
		v71 = lda_u32_o(add64(v45, cat_w(add_r(v64, mul_r(splat(4u32 as u32), add_r(v65, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v14);
		{ let v = v71; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v14, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v73 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
		v74 = fla((fp as u64).wrapping_add(7936), 184);
		v75 = (l64(a0)[first(&v14) & 7] as u64);
		v77 = eq64(a0, splat64(v75 as u64));
		v78 = bic_r(v14, v77);
		v79 = (l64(v48)[first(&v14) & 7] as u64);
		v81 = eq64(v48, splat64(v79 as u64));
		v82 = bic_r(v14, v81);
		v83 = orr_r(v78, v82);
		v84 = (l64(v51)[first(&v14) & 7] as u64);
		v86 = eq64(v51, splat64(v84 as u64));
		v87 = bic_r(v14, v86);
		v88 = orr_r(v83, v87);
		v89 = any(&v88);
		if v89 {
			id58624dba6ce57fd(cx, fp.wrapping_add(14336), v14, a0, v48, v51, v73);
			v92 = fla((fp as u64).wrapping_add(26624), 184);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(26624), &v14, 184);
			break 'b3;
		} else {
			ia1d42cf53dee8705(cx, fp.wrapping_add(14336), v14, v75, v79, v84, v73);
			v96 = fla((fp as u64).wrapping_add(26624), 184);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(26624), &v14, 184);
			break 'b3;
		}
	}
	cpy(l64(a4), at((fp as u64).wrapping_add(7936), iota(0), 184), &v14, 184);
	v100 = add64(a4, splat64(184u64 as u64));
	v101 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
	v108 = lda_u64_o(add64(v48, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v101), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v14);
	sta_u64(v100, v14, v108);
	v111 = add64(a4, splat64(192u64 as u64));
	v113 = lda_u32(add64(v45, splat64(388u64 as u64)), v14);
	sta_u64(v111, v14, cat_w(v113, R([vdupq_n_u32(0); 1])));
	v116 = add64(a4, splat64(200u64 as u64));
	v118 = lda_u32(add64(v45, splat64(392u64 as u64)), v14);
	sta_u64(v116, v14, cat_w(v118, R([vdupq_n_u32(0); 1])));
	v121 = add64(a4, splat64(208u64 as u64));
	v123 = lda_u32(add64(v45, splat64(396u64 as u64)), v14);
	sta_u64(v121, v14, cat_w(v123, R([vdupq_n_u32(0); 1])));
	v126 = add64(a4, splat64(216u64 as u64));
	v128 = lda_u32(add64(v45, splat64(412u64 as u64)), v14);
	sta_u64(v126, v14, cat_w(v128, R([vdupq_n_u32(0); 1])));
	v131 = add64(a4, splat64(224u64 as u64));
	v133 = lda_u32(add64(v45, splat64(416u64 as u64)), v14);
	sta_u64(v131, v14, cat_w(v133, R([vdupq_n_u32(0); 1])));
	v136 = add64(a4, splat64(232u64 as u64));
	v138 = lda_u32(add64(v45, splat64(400u64 as u64)), v14);
	sta_u64(v136, v14, cat_w(v138, R([vdupq_n_u32(0); 1])));
	v141 = add64(a4, splat64(240u64 as u64));
	v143 = lda_u32(add64(v45, splat64(404u64 as u64)), v14);
	sta_u64(v141, v14, cat_w(v143, R([vdupq_n_u32(0); 1])));
	v146 = add64(a4, splat64(248u64 as u64));
	v148 = lda_u32(add64(v45, splat64(408u64 as u64)), v14);
	sta_u64(v146, v14, cat_w(v148, R([vdupq_n_u32(0); 1])));
	v151 = add64(a4, splat64(256u64 as u64));
	v153 = lda_u32(add64(v45, splat64(420u64 as u64)), v14);
	sta_u64(v151, v14, cat_w(v153, R([vdupq_n_u32(0); 1])));
	v156 = add64(a4, splat64(264u64 as u64));
	v158 = lda_u32(add64(v45, splat64(424u64 as u64)), v14);
	sta_u64(v156, v14, cat_w(v158, R([vdupq_n_u32(0); 1])));
	sta_u64(add64(a4, splat64(272u64 as u64)), v14, v45);
	sta_u32(add64(a4, splat64(280u64 as u64)), v14, v54);
	sta_u32(add64(a4, splat64(284u64 as u64)), v14, a3);
	v167 = add64(a4, splat64(288u64 as u64));
	v168 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v182 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
	sta_u32(v167, v14, v168);
	v170 = lda_u32(v61, v14);
	v172 = add_r(v57, mul_r(splat(36u32 as u32), v170));
	v178 = lda_u32_o(add64(v45, cat_w(add_r(v172, mul_r(splat(4u32 as u32), add_r(v65, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v14);
	return v178;
}

/// `ch_pv_empty`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7e5954ddc70b626(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	'b5: {
		v0 = k;
		v9 = i6ee8e5f83e7e6523(cx, fp.wrapping_add(10240), v0, a0, a1, a2, a3);
		v10 = cne_r(v9, splat(4294967295u32 as u32));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			'b6: {
				v17 = add64(a1, cat_w(add_r(v9, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				v18 = lda_u32(v17, v12);
				v19 = ceq_r(v18, splat(1u32 as u32));
				v20 = v19;
				v21 = bic_r(v12, v20);
				v22 = any(&v21);
				if v22 {
					v27 = lda_u32(v17, v21);
					v29 = bsl_r(v21, ceq_r(v27, splat(2u32 as u32)), v19);
					v32 = v29;
					break 'b6;
				} else {
					v32 = v19;
					break 'b6;
				}
			}
			v33 = bsl_r(v12, v32, v10);
			v25 = v33;
			break 'b5;
		} else {
			v25 = v10;
			break 'b5;
		}
	}
	return v25;
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7f71005caca73e0(cx: Cx) {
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
	ib813dce59240eaa8(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7fc9ad82a6a7a4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i0057f6743e0fcda8(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i792ed05b71a43481(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia810888d36fce914(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v26: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v37: u32;
	'b3: {
		v0 = k;
		v9 = i5797b6043808caff(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v10 = (words1(v9)[first(&v0) & 7] as u32);
		v14 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v10 < v15)) {
			v20 = v10;
			break 'b3;
		} else {
			v20 = v15;
			break 'b3;
		}
	}
	'b6: {
		v21 = i5797b6043808caff(cx, fp.wrapping_add(3584), v0, a0, a1, a2, a3);
		v22 = (words1(v21)[first(&v0) & 7] as u32);
		v23 = i4803f31364109912(cx, fp.wrapping_add(5120), v0, a0, a1, a2, 2u32, a3);
		v25 = (words1((lo::<1, 2>(v23)))[first(&v0) & 7] as u32);
		v26 = v22.wrapping_add(v25);
		if ((v26 < v20)) {
			v31 = v20;
			break 'b6;
		} else {
			v31 = v26;
			break 'b6;
		}
	}
	'b9: {
		v32 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((v31 < v32)) {
			v37 = v31;
			break 'b9;
		} else {
			v37 = v32;
			break 'b9;
		}
	}
	return v37;
}

/// `consolidate_xpasses_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8377c1ea8584a44(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: u32;
	let mut v65: u32;
	let mut v69: u64;
	let mut v72: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<2>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v147: R<2>;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v182: R<2>;
	let mut v225: u64;
	let mut v185: R<2>;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<1>;
	let mut v207: R<2>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (fp as u64).wrapping_add(7936);
	v56 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(84480), v5);
	v58 = (fp as u64).wrapping_add(101376);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = i1589d6829c219f01(cx, fp.wrapping_add(84480), v5, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v65 = i31c96e1c255d59d3(cx, fp.wrapping_add(84480), v5, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v82 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v83 = (v82 != 0u32);
			if v83 {
				v90 = v83;
				break 'b5;
			} else {
				v87 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v88 = (v87 != 0u32);
				v90 = v88;
				break 'b5;
			}
		}
		if v90 {
			return ;
		} else {
			v95 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v100 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v95, splat(v100 as u32));
			v103 = and_r(v5, v102);
			v104 = bic_r(v5, v103);
			v105 = any(&v104);
			if v105 {
				'b12: {
					v107 = fla((fp as u64).wrapping_add(19968), 216);
					v108 = fla((fp as u64).wrapping_add(26880), 216);
					id2a2c330a1b58875(cx, fp.wrapping_add(84480), v104, v55, v69, v72, true);
					v110 = fla((fp as u64).wrapping_add(104448), 216);
					cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(104448), &v104, 216);
					cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v104, 216);
					v114 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v115 = fla((fp as u64).wrapping_add(33792), 64);
					v116 = v69.wrapping_add(4u64);
					v117 = (((v116 as u64)) as *const u32).read_unaligned();
					v118 = i3da52405010071fc(cx, fp.wrapping_add(84480), v104, v55, v117);
					v119 = fla((fp as u64).wrapping_add(35840), 64);
					id73a473afb4cb312(cx, fp.wrapping_add(84480), v104, v118, v114);
					v121 = fla((fp as u64).wrapping_add(87552), 64);
					cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(87552), &v104, 64);
					cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v104, 64);
					v125 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v127 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v129 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(20u64)) as *const u8, iota(0), 64);
					v130 = (((v116 as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(84480), v104, v55, v130);
					v132 = fla((fp as u64).wrapping_add(38144), 104);
					v134 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v135 = i3da52405010071fc(cx, fp.wrapping_add(84480), v104, v55, v134);
					v136 = fla((fp as u64).wrapping_add(84480), 64);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v138 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v140 = lda_u32_o(add64(v138, splat64(4u64 as u64)), v104);
					v141 = fla((fp as u64).wrapping_add(41472), 104);
					ia9d46fb9902e031a(cx, fp.wrapping_add(84480), v104, splat64(v135 as u64), v107, v140);
					v143 = fla((fp as u64).wrapping_add(110592), 104);
					cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(110592), &v104, 104);
					cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v104, 104);
					v147 = ld_u64(((fp as u64).wrapping_add(41472).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v149 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v151 = ld_u32(((fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v104, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v155 = lda_u32_o(add64(v153, splat64(0u64 as u64)), v104);
					v157 = lda_u32_o(add64(v125, splat64(24u64 as u64)), v104);
					v159 = clt_r(v157, v155);
					v160 = bic_r(v104, v159);
					v161 = bsl_r(v160, splat(0u32 as u32), v155);
					v163 = clt_r(v95, v161);
					v164 = and_r(v104, v163);
					v165 = bic_r(v104, v163);
					v166 = any(&v164);
					if v166 {
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v170 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v171 = fla((fp as u64).wrapping_add(84504), 64);
						v172 = ld_u32(((fp as u64).wrapping_add(84504)) as *const u8, iota(0), 64);
						v173 = fla((fp as u64).wrapping_add(84524), 64);
						v174 = ld_u32(((fp as u64).wrapping_add(84524)) as *const u8, iota(0), 64);
						v175 = fla((fp as u64).wrapping_add(87040), 4);
						{ let v: R<2> = v170; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v172; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						{ let v = v174; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v164, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(87040).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
						v182 = fla((fp as u64).wrapping_add(45056), 4);
						v225 = (fp as u64).wrapping_add(45056);
						cpyw((fp as u64).wrapping_add(45056), (fp as u64).wrapping_add(87040), &v164, 16);
						cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v164, 64);
						v185 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
						v187 = lda_u32_o(add64(v185, splat64(0u64 as u64)), v164);
						v188 = (((fp as u64).wrapping_add(35840).wrapping_add(16u64).wrapping_add(first(&v164) as u64 * 64)) as *const u32).read_unaligned();
						ie9f36804e861ad1e(cx, fp.wrapping_add(84480), v164, v225, v125, 24u32, v125, v188, v129, v187, v95);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				v192 = any(&v165);
				if v192 {
					v194 = fla((fp as u64).wrapping_add(54784), 480);
					ieb1a9c7b20691bf6(cx, fp.wrapping_add(84480), v165, v107, splat64(v131 as u64));
					v196 = fla((fp as u64).wrapping_add(121856), 480);
					cpyb((fp as u64).wrapping_add(54784), (fp as u64).wrapping_add(121856), &v165, 480);
					v198 = fla((fp as u64).wrapping_add(45568), 288);
					i4258ba0c3a6f64cd(cx, fp.wrapping_add(84480), v165, v132, v194, splat64(v131 as u64));
					v200 = fla((fp as u64).wrapping_add(112640), 288);
					cpyb((fp as u64).wrapping_add(45568), (fp as u64).wrapping_add(112640), &v165, 288);
					v202 = fla((fp as u64).wrapping_add(70144), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(84480), v165, v107);
					v204 = fla((fp as u64).wrapping_add(100352), 216);
					cpyb((fp as u64).wrapping_add(70144), (fp as u64).wrapping_add(100352), &v165, 216);
					v206 = ld_u32(((fp as u64).wrapping_add(70144)) as *const u8, iota(0), 216);
					v207 = fla((fp as u64).wrapping_add(77056), 216);
					i538abe46fb2bd718(cx, fp.wrapping_add(84480), v165, v107);
					cpyb((fp as u64).wrapping_add(77056), (fp as u64).wrapping_add(100352), &v165, 216);
					v211 = ld_u32(((fp as u64).wrapping_add(77056).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v212 = add_r(v206, v211);
					cpyb((fp as u64).wrapping_add(84480), (fp as u64).wrapping_add(33792), &v165, 64);
					v214 = ld_u64(((fp as u64).wrapping_add(84480)) as *const u8, iota(0), 64);
					v216 = lda_u32_o(add64(v214, splat64(4u64 as u64)), v165);
					v217 = mul_r(v212, v216);
					i50e2655b772e01e4(cx, fp.wrapping_add(84480), v165, v198, v125, 32u32, v147, v149, v151, v217, sub_r(v95, v161));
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

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8cbbd92156fe3a0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v1: R<1>;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: R<2>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i935a3591db2a4e9b(cx, fp.wrapping_add(9728), v1, a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = i5e26d8fc3071de6e(cx, fp.wrapping_add(8192), v1, a1, splat(a2 as u32), (lo::<1, 2>(v16)), splat(a5 as u32));
			i5a19d0e07cbaa249(cx, fp.wrapping_add(8192), v1, a0, v19, 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
						continue 'l3;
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

/// `rl_head`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8df127440206fec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<1>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8e22944567260cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	v0 = k;
	v7 = add64(a0, splat64(8u64 as u64));
	v8 = lda_u64(v7, v0);
	v9 = add64(a0, splat64(40u64 as u64));
	v10 = lda_u64(v7, v0);
	v11 = id5ef69351d07c041(cx, fp.wrapping_add(1536), v0, v8, v9, v10, a2);
	v12 = lda_u64(v7, v0);
	v13 = lda_u64(v7, v0);
	v14 = id5ef69351d07c041(cx, fp.wrapping_add(1536), v0, v12, v9, v13, a1);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `seq_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8f8a8d58e2aec29(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v49: R<2>;
	let mut v9: i64;
	let mut v10: R<2>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v1 = k;
		v46 = fla((fp as u64).wrapping_add(0), 4);
		v47 = (fp as u64).wrapping_add(0);
		v48 = a1.wrapping_sub(v47);
		v49 = add64(v46, splat64(v48 as u64));
		v9 = 0i64;
		v10 = i276e6dd230dc6b7f(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v11 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
		v13 = ceq_r(v11, splat(0u32 as u32));
		v14 = and_r(v1, v13);
		v15 = bic_r(v1, v13);
		v16 = any(&v14);
		if v16 {
			'b6: {
				v18 = add64(v49, splat64(256u64 as u64));
				v19 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v20 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v21 = cge_r(v20, splat(3u32 as u32));
				v22 = v21;
				v23 = and_r(v14, v22);
				v24 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v27 = and_r(v21, ceq_r(v24, splat(0u32 as u32)));
				v28 = and_r(v14, v27);
				v29 = bic_r(v14, v27);
				v30 = any(&v28);
				if v30 {
					v37 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v48 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v39 = i5d0728b001849c48(cx, fp.wrapping_add(27648), v28, a0, add_r(v37, a2), splat(0u32 as u32));
					v42 = v39;
					break 'b6;
				} else {
					v42 = splat64(v9 as u64);
					break 'b6;
				}
			}
			v44 = i15f8c19732000914(cx, fp.wrapping_add(13824), v14, v19, v10, bsl_w(v29, splat64((0i64 as i64) as u64), v42));
			v33 = v44;
			break 'b5;
		} else {
			v33 = splat64(v9 as u64);
			break 'b5;
		}
	}
	return bsl_w(v15, v10, v33);
}

/// `clif_bloom_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia8fc585a9cc3e313(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a0)[first(&v4) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v23 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
			v28 = cne_r(and_r(eq64(cat_w(v23, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v29 = and_r(v4, v28);
			v30 = bic_r(v4, v28);
			v31 = bsl_r(v29, splat(1u32 as u32), splat(0u32 as u32));
			v32 = any(&v30);
			if v32 {
				v39 = lo::<1, 2>(shr64(a2, (32u64 as u32) % 64));
				v42 = and_r(v39, add_r(v23, splat(((18446744073709551615u64 as u32)) as u32)));
				v45 = lda_u32_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v30);
				v47 = v45;
				v48 = add_r(a1, splat(0u32 as u32));
				v50 = and_r(v48, splat(((18446744073709551608u64 as u32)) as u32));
				v52 = add_r(v50, mul_r(v47, splat(8u32 as u32)));
				v57 = lda_u64_o(add64(a0, cat_w(add_r(v52, R([{ let r = 0usize; vshlq_u32(v42.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))) }])), R([vdupq_n_u32(0); 1]))), v30);
				v58 = i90cc3aab01dcb0d5(cx, fp.wrapping_add(7680), v30, a0, a1, a2);
				v63 = cne_r(and_r(eq64(and_r(v57, v58), v58), splat(1)), splat((0i64 as i32) as u32));
				v64 = bic_r(v30, v63);
				v66 = bsl_r(v30, bsl_r(v64, splat(0u32 as u32), splat(1u32 as u32)), v31);
				v36 = v66;
				break 'b5;
			} else {
				v36 = v31;
				break 'b5;
			}
		} else {
			v34 = i215034cb12c523b3(cx, fp.wrapping_add(0), v4, v14, a1, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia908c71f9efa494e(cx: Cx) {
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
	i5247964409ebd798(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9283a4cec3fbf4a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u64;
	let mut v16: i64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: i64;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: u64;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: u64;
	let mut v75: u64;
	v3 = k;
	v15 = a0.wrapping_add(24u64);
	v16 = (((v15 as u64)) as *const i64).read_unaligned();
	v18 = lt64s(a1, splat64(v16 as u64));
	v19 = and_r(v3, v18);
	v20 = bic_r(v3, v19);
	v21 = a1;
	v22 = (((base_on(&v20, (v15 as u64)) as u64)) as *const i64).read_unaligned();
	v24 = sub64(v21, splat64(((v22 as u64)) as u64));
	v26 = lt64(v24, splat64(4096u64 as u64));
	v27 = bic_r(v20, v26);
	v30 = bsl_r(v20, bsl_r(v27, splat(4294967295u32 as u32), (lo::<1, 2>(v24))), splat(4294967295u32 as u32));
	v32 = ceq_r(v30, splat(4294967295u32 as u32));
	v33 = and_r(v3, v32);
	v34 = bic_r(v3, v33);
	v35 = any(&v34);
	if v35 {
		v37 = a0.wrapping_add(2384u64);
		v40 = add64(splat64(v37 as u64), mul64(cat_w(v30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v41 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v37 as u64))) as *const u32, v30.0[r], v34.0[r]) }]);
		v42 = cat_w(v41, R([vdupq_n_u32(0); 1]));
		v44 = lt64(splat64(a2 as u64), v42);
		v45 = bic_r(v34, v44);
		v46 = bsl_w(v45, v42, splat64(a2 as u64));
		v48 = eq64(v46, splat64(0u64 as u64));
		v49 = and_r(v34, v48);
		v50 = orr_r(v33, v49);
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v55 = a0.wrapping_add(40u64);
			v57 = mul64(mul64(splat64(2u64 as u64), v42), v46);
			v59 = sub64(v57, mul64(v46, v46));
			v60 = (((v55 as u64)) as *const u64).read_unaligned();
			(((v55 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v60 as u64), v59))[last(&v51)] as u64));
			v63 = lo::<1, 2>(v46);
			v64 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v37 as u64))) as *const u32, v30.0[r], v51.0[r]) }]);
			{ let i = words1(v30); stj_u32(v51, sub_r(v64, v63), |j| ((0u64.wrapping_add((v37 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v67 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((v37 as u64))) as *const u32, v30.0[r], v51.0[r]) }]);
			v69 = ceq_r(v67, splat(0u32 as u32));
			v70 = and_r(v51, v69);
			v71 = any(&v70);
			if v71 {
				v74 = a0.wrapping_add(32u64);
				v75 = (((v74 as u64)) as *const u64).read_unaligned();
				(((v74 as u64)) as *mut u64).write_unaligned(v75.wrapping_sub(1u64));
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

/// `wave_join_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia95e558f2e8d14d2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v14: R<1>;
	let mut v56: u32;
	let mut v59: u64;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v183: u32;
	let mut v184: u64;
	let mut v187: u64;
	let mut v188: bool;
	let mut v191: u32;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v243: R<1>;
	let mut v246: u32;
	let mut v247: u64;
	let mut v248: u64;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v288: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v303: u32;
	let mut v304: u64;
	let mut v305: u64;
	let mut v306: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v315: R<1>;
	v14 = k;
	v56 = 0u32;
	v59 = 0u64;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(27136), v14);
	v69 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v14, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v14, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				v119 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v120 = i3da52405010071fc(cx, fp.wrapping_add(27136), v115, v66, v119);
				v122 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v123 = i3da52405010071fc(cx, fp.wrapping_add(27136), v115, v66, v122);
				v125 = (((v123.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v129 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v125 as u32), v106), splat(3u32 as u32))));
				v132 = ldg_u32_o((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v115, v129), 1);
				v133 = (((v83 as u64)) as *const u32).read_unaligned();
				v136 = cne_r(R([{ let r = 0usize; vshlq_u32(v132.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))) }]), splat(2u32 as u32));
				v137 = and_r(v115, v136);
				v138 = orr_r(v114, v137);
				v139 = bic_r(v115, v138);
				v140 = any(&v139);
				if v140 {
					v143 = v80.wrapping_add(20u64);
					v144 = (((v143 as u64)) as *const u32).read_unaligned();
					v145 = i3da52405010071fc(cx, fp.wrapping_add(27136), v139, v66, v144);
					v146 = v83.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = ib27bc6758d45b284(cx, fp.wrapping_add(27136), v139, v120, v145, v123, v106, v133, 2u32, v147);
					v150 = ceq_r(v148, splat(4294967295u32 as u32));
					v151 = and_r(v139, v150);
					v152 = orr_r(v138, v151);
					v153 = bic_r(v139, v152);
					v154 = any(&v153);
					if v154 {
						'b16: {
							v157 = (fp as u64).wrapping_add(21248);
							v158 = v80.wrapping_add(24u64);
							v159 = (((v158 as u64)) as *const u32).read_unaligned();
							v160 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v159);
							v162 = (((v80.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v163 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v162);
							v165 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v166 = (((v146 as u64)) as *const u32).read_unaligned();
							v168 = (((v80.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v169 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v168);
							v170 = (fp as u64).wrapping_add(23040);
							i6ae44a80434143d0(cx, fp.wrapping_add(27136), v153, v80, v160, v163, 8u32, v165, v166, v169);
							v172 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v172 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
							core::ptr::copy((v170 as u64) as *const u8, (v157 as u64) as *mut u8, 56);
							v175 = i1a19615b75f67318(cx, fp.wrapping_add(27136), v153, v120, v123, v106, v133);
							v176 = v175;
							v177 = and_r(v153, v176);
							v178 = bic_r(v153, v176);
							v179 = any(&v177);
							if v179 {
								v183 = (((v80.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v184 = i3da52405010071fc(cx, fp.wrapping_add(27136), v177, v66, v183);
								v187 = v184;
								break 'b16;
							} else {
								v187 = v59;
								break 'b16;
							}
						}
						'b19: {
							v188 = any(&v178);
							if v188 {
								v191 = (((v80.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v192 = i3da52405010071fc(cx, fp.wrapping_add(27136), v178, v66, v191);
								v193 = bsl_w(v178, splat64(v192 as u64), splat64(v187 as u64));
								v196 = v193;
								break 'b19;
							} else {
								v196 = splat64(v187 as u64);
								break 'b19;
							}
						}
						v197 = and_r(v132, splat(268435455u32 as u32));
						v198 = v80.wrapping_add(8u64);
						v199 = (((v198 as u64)) as *const u32).read_unaligned();
						v200 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v199);
						v201 = v80.wrapping_add(12u64);
						v202 = (((v201 as u64)) as *const u32).read_unaligned();
						v203 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v202);
						v204 = (((v143 as u64)) as *const u32).read_unaligned();
						v205 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v204);
						v206 = (((v158 as u64)) as *const u32).read_unaligned();
						v207 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v206);
						v208 = i95e1958fc0baa576(cx, fp.wrapping_add(27136), v153, v66, v120, v200, v203, v205, v207, v157, v123, v106, v148, 2u32);
						v209 = (((v198 as u64)) as *const u32).read_unaligned();
						v210 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v209);
						v211 = (((v201 as u64)) as *const u32).read_unaligned();
						v212 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v211);
						v213 = (((v143 as u64)) as *const u32).read_unaligned();
						v214 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v213);
						v215 = (((v158 as u64)) as *const u32).read_unaligned();
						v216 = i3da52405010071fc(cx, fp.wrapping_add(27136), v153, v66, v215);
						v217 = i12a9f8f35a05e6ec(cx, fp.wrapping_add(27136), v153, splat64(v66 as u64), splat64(v120 as u64), splat64(v210 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v157 as u64), splat64(v123 as u64), v106, v148, 2u32, v196, v197);
						v218 = add_r(v197, v217);
						(v220, v221) = (v153, v218);
						'l20: loop {
							'b25: {
								v222 = any(&v220);
								if v222 {
									v233 = clt_r(v221, add_r(v197, v208));
									v234 = and_r(v220, v233);
									v235 = any(&v234);
									if v235 {
										i761f321b1fe3059d(cx, fp.wrapping_add(27136), v234, v196, v221);
										v239 = bic_r(v234, v152);
										v240 = any(&v239);
										if v240 {
											v243 = add_r(v221, splat(1u32 as u32));
											(v220, v221) = (v239, v243);
											continue 'l20;
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								} else {
									break 'b25;
								}
							}
							'b32: {
								v224 = ceq_r(v175, R([vdupq_n_u32(0); 1]));
								v226 = and_r(v224, cne_r(v217, splat(0u32 as u32)));
								v227 = v226;
								v228 = and_r(v153, v227);
								v229 = any(&v228);
								if v229 {
									v246 = (((v158 as u64)) as *const u32).read_unaligned();
									v247 = i3da52405010071fc(cx, fp.wrapping_add(27136), v228, v66, v246);
									v248 = v247.wrapping_add(328u64);
									v249 = { let mut b = bits(&v228); let mut o = [0; 8]; if b != 0 { let a = [(v248 as u64); 8]; let xs = words1(v217);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v252 = clt_r(add_r(v249, v217), v249);
									v253 = and_r(v228, v252);
									v254 = any(&v253);
									if v254 {
										{ let b = bits(&v253); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v248.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b32;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							}
							'b35: {
								if v229 {
									v262 = iad41b16f0d0acaf4(cx, fp.wrapping_add(27136), v228, v120, v148);
									v263 = bsl_r(v228, v262, v226);
									v266 = v263;
									break 'b35;
								} else {
									v266 = v226;
									break 'b35;
								}
							}
							'b40: {
								v267 = v266;
								v268 = and_r(v153, v267);
								v269 = any(&v268);
								if v269 {
									v271 = (((v158 as u64)) as *const u32).read_unaligned();
									v272 = i3da52405010071fc(cx, fp.wrapping_add(27136), v268, v66, v271);
									v273 = v272.wrapping_add(376u64);
									v274 = { let mut b = bits(&v268); let mut o = [0; 8]; if b != 0 { let a = [(v273 as u64); 8]; let xs = words1(v217);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v277 = clt_r(add_r(v274, v217), v274);
									v278 = and_r(v268, v277);
									v279 = any(&v278);
									if v279 {
										{ let b = bits(&v278); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v273.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										break 'b40;
									} else {
										break 'b40;
									}
								} else {
									break 'b40;
								}
							}
							'b43: {
								v282 = v224;
								v283 = and_r(v153, v282);
								v284 = bic_r(v153, v282);
								v285 = any(&v283);
								if v285 {
									v291 = (((v143 as u64)) as *const u32).read_unaligned();
									v292 = i3da52405010071fc(cx, fp.wrapping_add(27136), v283, v66, v291);
									v293 = id0aada2945b8eab8(cx, fp.wrapping_add(27136), v283, v66, v120, v292, v157, v123, v106, v148);
									v296 = v293;
									break 'b43;
								} else {
									v296 = splat(v56 as u32);
									break 'b43;
								}
							}
							v297 = bsl_r(v284, splat(0u32 as u32), v296);
							v299 = cne_r(v297, splat(0u32 as u32));
							v300 = and_r(v153, v299);
							v301 = any(&v300);
							if v301 {
								v303 = (((v158 as u64)) as *const u32).read_unaligned();
								v304 = i3da52405010071fc(cx, fp.wrapping_add(27136), v300, v66, v303);
								v305 = v304.wrapping_add(336u64);
								v306 = { let mut b = bits(&v300); let mut o = [0; 8]; if b != 0 { let a = [(v305 as u64); 8]; let xs = words1(v297);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v309 = clt_r(add_r(v306, v297), v306);
								v310 = and_r(v300, v309);
								v311 = any(&v310);
								if v311 {
									{ let b = bits(&v310); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9725bc1ac7c70c8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ida9b241ab2da29f3(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `ic_data`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9a5453c250ede59(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i7250e5a171c370d9(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `sw_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9d46fb9902e031a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v7: R<1>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: u64;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: u32;
	let mut v78: u32;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v97: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	'b3: {
		v7 = k;
		v51 = fla((fp as u64).wrapping_add(17664), 216);
		v52 = (l64(a1)[first(&v7) & 7] as u64);
		v54 = eq64(a1, splat64(v52 as u64));
		v55 = bic_r(v7, v54);
		v56 = any(&v55);
		if v56 {
			i538abe46fb2bd718(cx, fp.wrapping_add(29696), v7, a1);
			v59 = fla((fp as u64).wrapping_add(45568), 216);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(45568), &v7, 216);
			break 'b3;
		} else {
			i51982775fbd0472d(cx, fp.wrapping_add(29696), v7, v52);
			v63 = (fp as u64).wrapping_add(45568);
			cpy(at((fp as u64).wrapping_add(17664), iota(0), 216), [(v63 as u64); 8], &v7, 216);
			break 'b3;
		}
	}
	v67 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(0u64)) as *const u8, iota(0), 216);
	v69 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(8u64)) as *const u8, iota(0), 216);
	v71 = ld_u32(((fp as u64).wrapping_add(17664).wrapping_add(12u64)) as *const u8, iota(0), 216);
	v73 = lda_u32(add64(a1, splat64(212u64 as u64)), v7);
	v75 = mul_r(add_r(v67, v69), a2);
	v76 = (!63u32);
	v78 = ((383u32 & v76)).wrapping_add(4194304u32);
	v81 = R([{ let r = 0usize; vshlq_u32(sub_r(add_r(v73, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)) }]);
	v85 = and_r(add_r(add_r(splat(v78 as u32), mul_r(splat(8u32 as u32), v73)), splat(63u32 as u32)), splat(v76 as u32));
	v90 = and_r(add_r(add_r(v85, mul_r(splat(8u32 as u32), add_r(v81, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v97 = and_r(add_r(add_r(v90, mul_r(splat(16u32 as u32), mul_r(splat(24u32 as u32), add_r(R([{ let r = 0usize; vshlq_u32(v73.0[r], vdupq_n_s32(-10)) }]), splat(1u32 as u32))))), splat(63u32 as u32)), splat(v76 as u32));
	v101 = and_r(add_r(add_r(v97, mul_r(splat(8u32 as u32), v75)), splat(63u32 as u32)), splat(v76 as u32));
	v102 = mul_r(splat(4u32 as u32), v75);
	v105 = and_r(add_r(add_r(v101, v102), splat(63u32 as u32)), splat(v76 as u32));
	v108 = and_r(add_r(add_r(v105, v102), splat(63u32 as u32)), splat(v76 as u32));
	v109 = add64(a1, splat64(184u64 as u64));
	v110 = lda_u64(v109, v7);
	v112 = lda_u32_o(add64(v110, splat64(0u64 as u64)), v7);
	v113 = lda_u64(v109, v7);
	v115 = lda_u32_o(add64(v113, splat64(12u64 as u64)), v7);
	v116 = add_r(a2, splat(128u32 as u32));
	v118 = R([{ let r = 0usize; vshlq_u32(sub_r(v116, splat(1u32 as u32)).0[r], vdupq_n_s32(-7)) }]);
	v119 = R([{ let r = 0usize; vshlq_u32(v116.0[r], vdupq_n_s32(-7)) }]);
	v121 = ceq_r(v115, splat(2u32 as u32));
	v122 = bic_r(v7, v121);
	v126 = bsl_r(v122, splat(1u32 as u32), R([{ let r = 0usize; vshlq_u32(sub_r(add_r(a2, splat(4096u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
	v128 = ceq_r(v115, splat(0u32 as u32));
	v129 = bic_r(v7, v128);
	v132 = bsl_r(v129, add_r(v112, mul_r(splat(2u32 as u32), v69)), splat(0u32 as u32));
	v134 = mul_r(mul_r(splat(2u32 as u32), v112), v126);
	v135 = mul_r(splat(4u32 as u32), v112);
	v138 = bsl_r(v122, add_r(v135, mul_r(splat(6u32 as u32), v71)), v134);
	v143 = and_r(add_r(add_r(v108, mul_r(mul_r(splat(384u32 as u32), v132), v118)), splat(63u32 as u32)), splat(v76 as u32));
	v148 = and_r(add_r(add_r(v143, mul_r(mul_r(splat(768u32 as u32), v132), v126)), splat(63u32 as u32)), splat(v76 as u32));
	v153 = and_r(add_r(add_r(v148, mul_r(mul_r(splat(128u32 as u32), v71), v119)), splat(63u32 as u32)), splat(v76 as u32));
	v157 = and_r(add_r(add_r(v153, mul_r(splat(256u32 as u32), v71)), splat(63u32 as u32)), splat(v76 as u32));
	v158 = mul_r(splat(4u32 as u32), v69);
	v163 = and_r(add_r(add_r(v157, mul_r(v158, add_r(a2, splat(1u32 as u32)))), splat(63u32 as u32)), splat(v76 as u32));
	v168 = and_r(add_r(add_r(v163, mul_r(mul_r(splat(8u32 as u32), v69), a2)), splat(63u32 as u32)), splat(v76 as u32));
	v169 = add_r(v168, splat(64u32 as u32));
	v173 = and_r(add_r(add_r(v169, mul_r(splat(32u32 as u32), v138)), splat(63u32 as u32)), splat(v76 as u32));
	v174 = fla((fp as u64).wrapping_add(26112), 104);
	stj_u64(v7, a0, |j| (((fp as u64).wrapping_add(26112).wrapping_add(0u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, splat(v78 as u32), |j| (((fp as u64).wrapping_add(26112).wrapping_add(8u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v85, |j| (((fp as u64).wrapping_add(26112).wrapping_add(12u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v90, |j| (((fp as u64).wrapping_add(26112).wrapping_add(16u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v97, |j| (((fp as u64).wrapping_add(26112).wrapping_add(20u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v101, |j| (((fp as u64).wrapping_add(26112).wrapping_add(24u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v105, |j| (((fp as u64).wrapping_add(26112).wrapping_add(28u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v173, |j| (((fp as u64).wrapping_add(26112).wrapping_add(32u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v108, |j| (((fp as u64).wrapping_add(26112).wrapping_add(36u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v143, |j| (((fp as u64).wrapping_add(26112).wrapping_add(40u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v148, |j| (((fp as u64).wrapping_add(26112).wrapping_add(44u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v153, |j| (((fp as u64).wrapping_add(26112).wrapping_add(48u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v157, |j| (((fp as u64).wrapping_add(26112).wrapping_add(52u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v163, |j| (((fp as u64).wrapping_add(26112).wrapping_add(56u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v168, |j| (((fp as u64).wrapping_add(26112).wrapping_add(60u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, a2, |j| (((fp as u64).wrapping_add(26112).wrapping_add(64u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v112, |j| (((fp as u64).wrapping_add(26112).wrapping_add(68u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v115, |j| (((fp as u64).wrapping_add(26112).wrapping_add(72u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v71, |j| (((fp as u64).wrapping_add(26112).wrapping_add(76u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v69, |j| (((fp as u64).wrapping_add(26112).wrapping_add(80u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v67, |j| (((fp as u64).wrapping_add(26112).wrapping_add(84u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v118, |j| (((fp as u64).wrapping_add(26112).wrapping_add(88u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v119, |j| (((fp as u64).wrapping_add(26112).wrapping_add(92u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v126, |j| (((fp as u64).wrapping_add(26112).wrapping_add(96u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	stj_u32(v7, v132, |j| (((fp as u64).wrapping_add(26112).wrapping_add(100u64)).wrapping_add(j as u64 * 104)) as *mut u8);
	return ;
}

/// `wv_head_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9f30eff93866158(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: u32;
	v0 = k;
	v18 = lda_u32_o(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				v32 = add64(a9, splat64((((v21 as u64)).wrapping_mul(8u64)) as u64));
				v33 = ib758c083f136cce5(cx, fp.wrapping_add(10752), v26, a0, a1, a2, a3, a4, a5, a6, a7, a8, splat(v21 as u32));
				sta_u64(v32, v26, v33);
				if v27 {
					v37 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v37);
					continue 'l1;
				} else {
					return v18;
				}
			} else {
				return v18;
			}
		} else {
			return v18;
		}
	}
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa0c63c7d64ae367(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v63: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v71: u32;
	let mut v75: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v88: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v25 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v26 = a6.wrapping_add(324u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		v31 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v27 as u32), a7), splat(0u32 as u32))));
		v34 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v2, v31), 1);
		v36 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v38 = add_r(splat(v36 as u32), mul_r(splat(4u32 as u32), v34));
		v41 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v38), 1);
		v42 = add_r(v41, splat(20u32 as u32));
		v45 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, v42), 1);
		v47 = cne_r(v45, splat(0u32 as u32));
		v48 = and_r(v2, v47);
		v49 = any(&v48);
		if v49 {
			v51 = fla((fp as u64).wrapping_add(39680), 288);
			i852177f66d222ca2(cx, fp.wrapping_add(58368), v48, a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v53 = fla((fp as u64).wrapping_add(77824), 288);
			cpyb((fp as u64).wrapping_add(39680), (fp as u64).wrapping_add(77824), &v48, 288);
			v55 = fla((fp as u64).wrapping_add(49152), 288);
			cpyb((fp as u64).wrapping_add(49152), (fp as u64).wrapping_add(39680), &v48, 288);
			v57 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(49152), &v48, 288);
			v63 = i71ea807490fb4d31(cx, fp.wrapping_add(31232), v48, v57, add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))));
			(v66, v67) = (v48, v63);
			break 'b3;
		} else {
			(v66, v67) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b6: {
		v68 = bic_r(v2, v66);
		v69 = any(&v68);
		if v69 {
			v71 = (((v26 as u64)) as *const u32).read_unaligned();
			v75 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v71 as u32), a7), splat(1u32 as u32))));
			v78 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v68, v75), 1);
			v79 = fla((fp as u64).wrapping_add(18944), 184);
			v80 = fla((fp as u64).wrapping_add(24832), 184);
			i9c11aabc50359357(cx, fp.wrapping_add(31232), v68, a0, a2, v78, a3, v25);
			v82 = fla((fp as u64).wrapping_add(49664), 184);
			cpyb((fp as u64).wrapping_add(24832), (fp as u64).wrapping_add(49664), &v68, 184);
			cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(24832), &v68, 184);
			v88 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v78), splat(0u32 as u32))));
			v91 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v68, v88), 1);
			v92 = v91;
			v97 = i1d6951db0ef138df(cx, fp.wrapping_add(31232), v68, splat64(a1 as u64), v79, v92, splat64(a6 as u64), a7, add_r(a8, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), a9)))));
			v98 = bsl_w(v68, v97, v67);
			v101 = v98;
			break 'b6;
		} else {
			v101 = v67;
			break 'b6;
		}
	}
	return v101;
}

/// `drop_parts_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa1474435cd9a6da(cx: Cx) {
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
	i76dbfa47eced65c3(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `intern_made_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa39b3c3b843ce18(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v8);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v139 = v136.wrapping_add(0u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v144 = (((v139 as u64)) as *const u32).read_unaligned();
								v145 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v144);
								v147 = (((v145.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v148 = v143.wrapping_sub(v147);
								v151 = v148;
								break 'b25;
							} else {
								v151 = v43;
								break 'b25;
							}
						}
						v153 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v151 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v153);
						if v59 {
							v156 = v79.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									v79 = v156;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa5fa631decf4259(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v101: u32;
	let mut v102: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v5);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v101 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v102 = i3da52405010071fc(cx, fp.wrapping_add(20480), v97, v48, v101);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v97, v102, v65.wrapping_add(0u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_ranks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa986c1540aaccd3(cx: Cx) {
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
	i8d9ccd75eced0103(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

