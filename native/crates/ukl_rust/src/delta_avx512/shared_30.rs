//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `semi_change_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c1c36ecf65b3538(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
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
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i3f65ecccb67da39d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i19a216779d8aa95e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4c92c282cde5d128(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v1: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v28: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<2>;
	'b3: {
		v1 = k;
		v10 = fla(cx.fp as u64 + 12288, 352);
		v11 = fla(cx.fp as u64 + 23552, 240);
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a2)[first(&v1)] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			i9f373e2bf202afdc(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
			v24 = fla(cx.fp as u64 + 59392, 240);
			cpy(at((cx.fp as u64 + 23552), iota(0), 240), at((cx.fp as u64 + 59392), iota(0), 240), &v1, 240);
			break 'b3;
		} else {
			idcf40b6cf3cf8ee9(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, v12, v16);
			v28 = (cx.fp as u64 + 59392);
			cpy(at((cx.fp as u64 + 23552), iota(0), 240), [(v28 as u64); 16], &v1, 240);
			break 'b3;
		}
	}
	cpy(at((cx.fp as u64 + 12288), iota(0), 352), at((cx.fp as u64 + 23552), iota(0), 240), &v1, 240);
	cpy(at((cx.fp as u64 + 12288).wrapping_add(240u64), iota(0), 352), l64(a3), &v1, 104);
	v34 = fla(cx.fp as u64 + 12632, 352);
	v35 = lda_u64(a1, v1);
	v37 = lda_u32(add64(a3, splat64(24u64 as u64)), v1);
	v39 = lda_u32(add64(a3, splat64(28u64 as u64)), v1);
	v41 = lda_u32(add64(v35, splat64(36u64 as u64)), v1);
	v43 = cne_r(v41, splat(0u32 as u32));
	v44 = bic_r(v1, v43);
	{ let i = words1(iota(0)); stj_u32(v1, bsl_r(v44, v37, v39), |j| (((cx.fp as u64 + 12632)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v47 = fla(cx.fp as u64 + 31232, 352);
	cpy(at((cx.fp as u64 + 31232), iota(0), 352), at((cx.fp as u64 + 12288), iota(0), 352), &v1, 352);
	return ;
}

/// `docs_of_docs_of_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ccf8dbfa5adcada(cx: Cx) {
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
	ie70e117623c7bd2a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cdcdbddd986c326(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v19: i32;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v111: u32;
	let mut v113: u64;
	let mut v114: R<1>;
	let mut v118: R<2>;
	let mut v119: i32;
	let mut v108: R<2>;
	let mut v128: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v19 = 0i32;
		v21 = ic82c1ff10a3192a4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v23 = ceq_r(v21, R([vdupq_n_u32(0); 1]));
		v24 = and_r(v4, v23);
		v25 = bic_r(v4, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v28 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v25, a0, a1, a2, a5);
				v30 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v32 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v30 < v32)) {
					(v40, v41, v42, v43, v44, v45, v46) = (v25, splat(0u32 as u32), splat(v30 as u32), splat(v19 as u32), splat(0u32 as u32), v24, v13);
					break 'b6;
				} else {
					(v40, v41, v42, v43, v44, v45, v46) = (v25, splat(0u32 as u32), splat(v32 as u32), splat(v19 as u32), splat(0u32 as u32), v24, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v47 = any(&v40);
					if v47 {
						v53 = clt_r(v41, v42);
						v54 = and_r(v40, v53);
						v55 = any(&v54);
						if v55 {
							'b16: {
								v59 = R(core::array::from_fn(|r| vshlq_u32(add_r(v41, v42).0[r], vdupq_n_s32(-1))));
								v60 = ia8bfa33379e58fa8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v54, splat64(a3 as u64), v59, splat(0u32 as u32));
								v62 = eq64(v60, v28);
								v63 = and_r(v54, v62);
								v64 = any(&v63);
								if v64 {
									v68 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v59);
									v74 = ld_u32((0u64.wrapping_add((v68 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v63, v69), 1);
									v75 = bsl_r(v63, v74, v43);
									v77 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v75.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v78 = and_r(v63, v77);
									v79 = bsl_r(v78, splat(0u32 as u32), v44);
									v80 = orr_r(v45, v78);
									v81 = bic_r(v63, v46);
									v82 = bic_r(v81, v80);
									v83 = orr_r(v46, v82);
									(v86, v87, v88, v89) = (v83, v80, v75, v79);
									break 'b16;
								} else {
									(v86, v87, v88, v89) = (v46, v45, v43, v44);
									break 'b16;
								}
							}
							v90 = bic_r(v54, v86);
							v91 = bic_r(v90, v87);
							v93 = lt64s(v60, v28);
							v94 = and_r(v91, v93);
							v95 = bic_r(v91, v93);
							v97 = bsl_r(v94, add_r(v59, splat(1u32 as u32)), v41);
							v98 = bsl_r(v95, v59, v42);
							(v40, v41, v42, v43, v44, v45, v46) = (v91, v97, v98, v88, v89, v87, v86);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v49 = bic_r(v25, v45);
				v50 = any(&v49);
				if v50 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v50 {
									if ((0u32 < a4)) {
										v107 = 0u32;
										'l25: loop {
											v108 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v49, a0, a1, a2, v107);
											i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v49, splat64(a6 as u64), a7, splat(v107 as u32), v108);
											if v50 {
												v128 = v107.wrapping_add(1u32);
												if v50 {
													if ((v128 < a4)) {
														v107 = v128;
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v111 = ((-1i64 as i32) as u32);
							v113 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v114 = mul_r(splat(4u32 as u32), a7);
							v118 = add64(splat64(a6 as u64), add64(splat64(v113 as u64), cat_w(v114, R([vdupq_n_u32(0); 1]))));
							v119 = (v111 as i32);
							{ let i = words1(v114); stj_u32(v49, splat(v119 as u32), |j| ((0u64.wrapping_add((v113 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i0455d095f42686bc(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v49, a6, a7, v119);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v105 = bsl_r(v49, splat(1u32 as u32), v44);
					v36 = v105;
					break 'b5;
				} else {
					v36 = v44;
					break 'b5;
				}
			}
		} else {
			v36 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v36;
}

/// `ix_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ce3f84f7271cf49(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v21: u64;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u64;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: R<1>;
	let mut v64: R<2>;
	'b3: {
		v1 = k;
		v8 = fla(cx.fp as u64 + 6912, 472);
		v9 = fla(cx.fp as u64 + 22016, 216);
		v10 = (l64(a0)[first(&v1)] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0);
			v17 = fla(cx.fp as u64 + 67584, 216);
			cpy(at((cx.fp as u64 + 22016), iota(0), 216), at((cx.fp as u64 + 67584), iota(0), 216), &v1, 216);
			break 'b3;
		} else {
			ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10);
			v21 = (cx.fp as u64 + 67584);
			cpy(at((cx.fp as u64 + 22016), iota(0), 216), [(v21 as u64); 16], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((cx.fp as u64 + 6912), iota(0), 472), at((cx.fp as u64 + 22016), iota(0), 216), &v1, 216);
		v25 = fla(cx.fp as u64 + 7128, 472);
		v27 = lda_u64(add64(a1, splat64(336u64 as u64)), v1);
		{ let i = words1(iota(0)); stj_u32(v1, (lo::<1, 2>(v27)), |j| (((cx.fp as u64 + 7128)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
		v30 = add64(v8, splat64(232u64 as u64));
		v31 = fla(cx.fp as u64 + 28928, 240);
		v32 = (l64(a1)[first(&v1)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v1, v34);
		v36 = orr_r(v13, v35);
		v37 = any(&v36);
		if v37 {
			i9f373e2bf202afdc(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, a0, a1);
			v40 = fla(cx.fp as u64 + 69120, 240);
			cpy(at((cx.fp as u64 + 28928), iota(0), 240), at((cx.fp as u64 + 69120), iota(0), 240), &v1, 240);
			break 'b6;
		} else {
			idcf40b6cf3cf8ee9(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v10, v32);
			v44 = (cx.fp as u64 + 69120);
			cpy(at((cx.fp as u64 + 28928), iota(0), 240), [(v44 as u64); 16], &v1, 240);
			break 'b6;
		}
	}
	cpy(at((cx.fp as u64 + 6912).wrapping_add(232u64), iota(0), 472), at((cx.fp as u64 + 28928), iota(0), 240), &v1, 240);
	v48 = fla(cx.fp as u64 + 7132, 472);
	v49 = ie726af1051036fdd(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v1, v30);
	{ let i = words1(iota(0)); stj_u32(v1, v49, |j| (((cx.fp as u64 + 7132)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v51 = fla(cx.fp as u64 + 7136, 472);
	v52 = ld_u32(((cx.fp as u64 + 7128)) as *const u8, iota(0), 472);
	v56 = lda_u32(add64(a1, cat_w(add_r(v52, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v56, |j| (((cx.fp as u64 + 7136)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v58 = fla(cx.fp as u64 + 7140, 472);
	{ let i = words1(iota(0)); stj_u32(v1, splat(1u32 as u32), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
	v61 = v1;
	'l7: loop {
		'b12: {
			v62 = any(&v61);
			if v62 {
				v67 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
				v68 = ld_u32(((cx.fp as u64 + 7132)) as *const u8, iota(0), 472);
				v70 = clt_r(v67, v68);
				v71 = and_r(v61, v70);
				v72 = any(&v71);
				if v72 {
					v75 = ld_u32(((cx.fp as u64 + 7140)) as *const u8, iota(0), 472);
					{ let i = words1(iota(0)); stj_u32(v71, mul_r(v75, splat(2u32 as u32)), |j| (((cx.fp as u64 + 7140)).wrapping_add(i[j] as u64 * 472)) as *mut u8); }
					v61 = v71;
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v64 = fla(cx.fp as u64 + 36864, 472);
		cpy(at((cx.fp as u64 + 36864), iota(0), 472), at((cx.fp as u64 + 6912), iota(0), 472), &v1, 472);
		return ;
	}
}

/// `kill_less`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4cfd90d907d7be76(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	'b3: {
		v0 = k;
		v7 = (((a0 as u64)) as *const u64).read_unaligned();
		v9 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v12 = mul_r(splat(4u32 as u32), a1);
		v13 = add_r(splat(v9 as u32), v12);
		v16 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v13), 1);
		v17 = mul_r(splat(4u32 as u32), a2);
		v18 = add_r(splat(v9 as u32), v17);
		v21 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v18), 1);
		v23 = cne_r(v16, v21);
		v24 = and_r(v0, v23);
		v25 = clt_r(v16, v21);
		v26 = bic_r(v0, v24);
		v27 = any(&v26);
		if v27 {
			v29 = add_r(splat(v11 as u32), v12);
			v32 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v29), 1);
			v33 = add_r(splat(v11 as u32), v17);
			v36 = ld_u32((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v26, v33), 1);
			v38 = cne_r(v32, v36);
			v39 = and_r(v26, v38);
			v41 = bsl_r(v39, clt_r(v32, v36), v25);
			v42 = orr_r(v24, v39);
			v43 = bic_r(v26, v42);
			v45 = bsl_r(v43, clt_r(a1, a2), v41);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v25;
			break 'b3;
		}
	}
	return v48;
}

/// `merge_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d167b5a0ffcce06(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: u64;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	'b5: {
		v2 = k;
		v12 = (l64(a0)[first(&v2)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = (l64(a3)[first(&v2)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 208);
				v24 = fla(cx.fp as u64 + 14080, 208);
				v25 = any(&v15);
				if v25 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, a1, a2, false);
					v32 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v12, a1, a2, false);
					v36 = fla(cx.fp as u64 + 51712, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 51712), iota(0), 208), &v2, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v2, 208);
				v40 = fla(cx.fp as u64 + 20736, 64);
				v41 = a1.wrapping_add(4u64);
				v42 = (((v41 as u64)) as *const u32).read_unaligned();
				v43 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v42 as u32));
				v44 = fla(cx.fp as u64 + 7628, 208);
				v45 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v46 = fla(cx.fp as u64 + 22784, 64);
				v47 = (l64(v43)[first(&v2)] as u64);
				v49 = eq64(v43, splat64(v47 as u64));
				v50 = bic_r(v2, v49);
				v51 = any(&v50);
				if v51 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v43, v45);
					v54 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v47, v45);
					v58 = fla(cx.fp as u64 + 35328, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 35328), iota(0), 64), &v2, 64);
					break 'b9;
				}
			}
			'b12: {
				cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v2, 64);
				v62 = (((v41 as u64)) as *const u32).read_unaligned();
				v63 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v62 as u32));
				v64 = fla(cx.fp as u64 + 25088, 104);
				v66 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v67 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, splat(v66 as u32));
				v68 = fla(cx.fp as u64 + 32256, 64);
				cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
				v70 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
				v72 = lda_u32(add64(v70, splat64(4u64 as u64)), v2);
				v73 = fla(cx.fp as u64 + 28416, 104);
				v74 = (l64(v67)[first(&v2)] as u64);
				v76 = eq64(v67, splat64(v74 as u64));
				v77 = bic_r(v2, v76);
				v78 = (l64(v23)[first(&v2)] as u64);
				v80 = eq64(v23, splat64(v78 as u64));
				v81 = bic_r(v2, v80);
				v82 = orr_r(v77, v81);
				v83 = any(&v82);
				if v83 {
					ie41ace405800b064(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v67, v23, v72);
					v86 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				} else {
					ie9601eca27612266(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v74, v78, v72);
					v90 = fla(cx.fp as u64 + 57856, 104);
					cpy(at((cx.fp as u64 + 28416), iota(0), 104), at((cx.fp as u64 + 57856), iota(0), 104), &v2, 104);
					break 'b12;
				}
			}
			cpy(at((cx.fp as u64 + 25088), iota(0), 104), at((cx.fp as u64 + 28416), iota(0), 104), &v2, 104);
			cpy(at((cx.fp as u64 + 32256), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v2, 64);
			v95 = ld_u64(((cx.fp as u64 + 32256)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(8u64 as u64)), v2);
			v99 = cne_r(v97, splat(0u32 as u32));
			v100 = bic_r(v2, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla(cx.fp as u64 + 25168, 104);
				v104 = ld_u32(((cx.fp as u64 + 25168)) as *const u8, iota(0), 104);
				v105 = fla(cx.fp as u64 + 25176, 104);
				v106 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v108 = cgt_r(v106, splat(1u32 as u32));
				v109 = and_r(v100, v108);
				v110 = bic_r(v100, v108);
				v111 = ld_u32(((cx.fp as u64 + 25176)) as *const u8, iota(0), 104);
				v114 = bsl_r(v100, mul_r(v104, bsl_r(v110, splat(1u32 as u32), v111)), splat(0u32 as u32));
				v29 = v114;
				break 'b5;
			} else {
				v29 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v27 = ic6daf7e30ca68589(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d41b77645fc83a3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i0ed98e5fa6da1de1(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v0, v11, v12, v13, a1);
	v16 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v14));
	v19 = ld_u32((0u64.wrapping_add((v9 as u64))) as *const u8, ix_on(v0, v16), 1);
	return v19;
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d448c56d1c6c26a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v16: i64;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v43: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v141: R<1>;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v16 = 0i64;
		v17 = (l64(a0)[first(&v1)] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = (l64(a1)[first(&v1)] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v1, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u64(add64(a0, splat64(240u64 as u64)), v1);
			v30 = add64(a1, splat64(20u64 as u64));
			v31 = lda_u32(v30, v1);
			v34 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v31, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
			(v40, v41, v42) = (v1, v34, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v43 = any(&v40);
					if v43 {
						v70 = cgt_r(sub_r(v41, v42), splat(1u32 as u32));
						v71 = and_r(v40, v70);
						v72 = any(&v71);
						if v72 {
							v76 = R(core::array::from_fn(|r| vshlq_u32(add_r(v42, v41).0[r], vdupq_n_s32(-1))));
							v78 = lda_u32(add64(a1, splat64(24u64 as u64)), v71);
							v80 = lda_u32(add64(a1, splat64(28u64 as u64)), v71);
							v86 = lda_u32(add64(v29, cat_w(add_r(add_r(v78, mul_r(v76, v80)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v71);
							v88 = cle_r(v86, a2);
							v89 = and_r(v71, v88);
							v90 = bic_r(v71, v88);
							v91 = bsl_r(v89, v76, v42);
							v92 = bsl_r(v90, v76, v41);
							(v40, v41, v42) = (v71, v92, v91);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v45 = mul_r(v42, splat(128u32 as u32));
					v46 = lda_u32(v30, v1);
					v47 = add_r(v45, splat(128u32 as u32));
					v49 = clt_r(v46, v47);
					v50 = bic_r(v1, v49);
					v51 = bsl_r(v50, v47, v46);
					v53 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
					v55 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
					v61 = lda_u32(add64(v29, cat_w(add_r(add_r(v53, mul_r(v42, v55)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
					v63 = cgt_r(v45, splat(0u32 as u32));
					v64 = and_r(v1, v63);
					v65 = bic_r(v1, v63);
					v66 = any(&v64);
					if v66 {
						v96 = iabab0df28a3e861b(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v64, a0, a1, sub_r(v45, splat(1u32 as u32)));
						v99 = v96;
						break 'b12;
					} else {
						v99 = splat64(v16 as u64);
						break 'b12;
					}
				}
				v100 = bsl_w(v65, splat64((0i64 as i64) as u64), v99);
				(v102, v103, v104, v105, v106, v107) = (v1, v45, v100, v61, splat(v8 as u32), v5);
				'l13: loop {
					'b18: {
						v108 = any(&v102);
						if v108 {
							v116 = clt_r(v103, v51);
							v117 = and_r(v102, v116);
							v118 = any(&v117);
							if v118 {
								v121 = iabab0df28a3e861b(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v117, a0, a1, v103);
								v122 = ceq_r(v103, splat(0u32 as u32));
								v125 = orr_r(v122, ne64(v121, v104));
								v126 = and_r(v117, v125);
								v128 = ceq_r(v105, a2);
								v129 = and_r(v126, v128);
								v130 = bsl_r(v129, v103, v106);
								v131 = orr_r(v107, v129);
								v132 = bic_r(v126, v131);
								v134 = bsl_r(v132, add_r(v105, splat(1u32 as u32)), v105);
								v135 = bic_r(v117, v131);
								v136 = bsl_w(v135, v121, v104);
								v137 = any(&v135);
								if v137 {
									v141 = bsl_r(v135, add_r(v103, splat(1u32 as u32)), v103);
									(v102, v103, v104, v105, v106, v107) = (v135, v141, v136, v134, v130, v131);
									continue 'l13;
								} else {
									(v110, v111) = (v131, v130);
									break 'b18;
								}
							} else {
								(v110, v111) = (v107, v106);
								break 'b18;
							}
						} else {
							(v110, v111) = (v107, v106);
							break 'b18;
						}
					}
					v112 = bic_r(v1, v110);
					v113 = bsl_r(v112, v51, v111);
					v38 = v113;
					break 'b4;
				}
			}
		} else {
			v36 = i266f8041ba20dcec(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v17, v21, a2);
			v38 = v36;
			break 'b4;
		}
	}
	return v38;
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d4cd5c1b069463a(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v6: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: i64;
	let mut v31: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v6 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = i94bf8b222039f229(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, v9, a1, a2);
			v31 = splat64(v14 as u64);
			break 'b3;
		} else {
			'b6: {
				v16 = fla(cx.fp as u64 + 7680, 80);
				v17 = fla(cx.fp as u64 + 7168, 4);
				v18 = fla(cx.fp as u64 + 7424, 1);
				v19 = fla(cx.fp as u64 + 10240, 80);
				v20 = (l64(v17)[first(&v1)] as u64);
				v22 = eq64(v17, splat64(v20 as u64));
				v23 = bic_r(v1, v22);
				v24 = (l64(v18)[first(&v1)] as u64);
				v26 = eq64(v18, splat64(v24 as u64));
				v27 = bic_r(v1, v26);
				v28 = orr_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					i30b573b79b2630b7(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, splat64(a0 as u64), splat(a1 as u32), v17, v18);
					v34 = fla(cx.fp as u64 + 29184, 80);
					cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v1, 80);
					break 'b6;
				} else {
					i4e8588194a49a98d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v1, a0, a1, v20, v24);
					v38 = fla(cx.fp as u64 + 29184, 80);
					cpy(at((cx.fp as u64 + 10240), iota(0), 80), at((cx.fp as u64 + 29184), iota(0), 80), &v1, 80);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7680), iota(0), 80), at((cx.fp as u64 + 10240), iota(0), 80), &v1, 80);
				v42 = cne_r(ld_u8(((cx.fp as u64 + 7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v43 = v42;
				v44 = and_r(v1, v43);
				v45 = bic_r(v1, v43);
				v46 = any(&v44);
				if v46 {
					v48 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(16 * r))));
					v49 = iee015daca26f746d(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v44, a0, v11, v48, a2);
					v52 = v49;
					break 'b9;
				} else {
					v52 = splat64(v6 as u64);
					break 'b9;
				}
			}
			v53 = any(&v45);
			if v53 {
				v55 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 7168)) as *const u32).add(16 * r))));
				v56 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v45, v16, v55, splat(a2 as u32));
				v57 = bsl_w(v45, v56, v52);
				v31 = v57;
				break 'b3;
			} else {
				v31 = v52;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d69cf80c4bc4499(cx: Cx) {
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
	i3c9a00e125863f90(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `intern_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4d9a63af468002a3(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32) {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v29: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: bool;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v78: R<2>;
	let mut v84: u32;
	v2 = k;
	v18 = (l64(a0)[first(&v2)] as u64);
	v20 = eq64(a0, splat64(v18 as u64));
	v21 = bic_r(v2, v20);
	v22 = any(&v21);
	if v22 {
		if ((a3 == 0u32)) {
			return ;
		} else {
			'b8: {
				v29 = a2.wrapping_add(a3);
				if ((a2 < v29)) {
					v32 = a2;
					'l7: loop {
						v33 = a1.wrapping_add(v32);
						v34 = lda_u64(a0, v2);
						v36 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
						v37 = add_r(v36, splat(72u32 as u32));
						v40 = and_r(v37, splat(((!7u32)) as u32));
						v41 = lda_u64(a0, v2);
						v44 = lda_u32(add64(v41, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
						v47 = add_r(v40, mul_r(v44, splat((8i64 as i32) as u32)));
						v52 = lda_u64(add64(v34, cat_w(add_r(v47, splat(8u32.wrapping_mul(v32) as u32)), R([vdupq_n_u32(0); 1]))), v2);
						v53 = (l64(v52)[first(&v2)] as u64);
						if9e08649b5a7cb9c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v33, v53);
						v55 = any(&v2);
						if v55 {
							v84 = v32.wrapping_add(1u32);
							if v55 {
								if ((v84 < v29)) {
									v32 = v84;
									continue 'l7;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						} else {
							break 'b8;
						}
					}
				} else {
					break 'b8;
				}
			}
			v57 = a4.wrapping_add(a3);
			v58 = lda_u64(a0, v2);
			v59 = add64(a0, splat64(8u64 as u64));
			v60 = lda_u32(v59, v2);
			v63 = add64(v58, cat_w(add_r(v60, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v63, v2, splat64(((v57 as u64)) as u64));
			v66 = a5.wrapping_add(a6);
			v67 = lda_u64(a0, v2);
			v68 = lda_u32(v59, v2);
			v71 = add64(v67, cat_w(add_r(v68, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v71, v2, splat64(((v66 as u64)) as u64));
			v74 = lda_u64(a0, v2);
			v75 = lda_u32(v59, v2);
			v78 = add64(v74, cat_w(add_r(v75, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			sta_u64(v78, v2, splat64(((v29 as u64)) as u64));
			return ;
		}
	} else {
		i9db8667517b8b784(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v18, a1, a2, a3, a4, a5, a6);
		return ;
	}
}

/// `chains_finish_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4dc1efe882f56684(cx: Cx) {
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
	ib5088d593c3fb5a1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e3de57421d56ff9(cx: Cx) {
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
	i266bb4f2996d90b4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e45d9e1fabf1809(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = id7833793323fe525(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e8588194a49a98d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v13: i64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = 0i64;
	v15 = (((a0.wrapping_add(192u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(196u64) as u64)) as *const u32).read_unaligned();
	v18 = fla(cx.fp as u64 + 7424, 80);
	v19 = fla(cx.fp as u64 + 9984, 80);
	i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, splat(v15 as u32));
	v21 = fla(cx.fp as u64 + 27136, 80);
	cpy(at((cx.fp as u64 + 9984), iota(0), 80), at((cx.fp as u64 + 27136), iota(0), 80), &v2, 80);
	cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 9984), iota(0), 80), &v2, 80);
	(v25, v26, v27, v28, v29, v30, v31) = (v2, splat(a1 as u32), splat(0u32 as u32), splat(v9 as u32), splat64(v13 as u64), splat(v9 as u32), v10);
	'l1: loop {
		'b6: {
			v32 = fla(cx.fp as u64 + 7472, 80);
			v33 = ld_u32(((cx.fp as u64 + 7472)) as *const u8, iota(0), 80);
			v34 = fla(cx.fp as u64 + 7468, 80);
			v35 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
			v36 = sub_r(v33, v35);
			v37 = ic1966bf68aac5a23(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v25, v18);
			v38 = add_r(v36, v37);
			v39 = clt_r(v26, v38);
			v40 = add_r(v27, splat(1u32 as u32));
			v43 = orr_r(v39, ceq_r(v40, splat(v17 as u32)));
			v44 = and_r(v25, v43);
			v45 = any(&v44);
			if v45 {
				'b7: {
					(((a3 as u64)) as *mut u8).write_unaligned(((words1(cge_r(v26, v36))[last(&v44)] != 0) as u8));
					v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
					if v49 {
						v59 = fla(cx.fp as u64 + 7440, 80);
						v60 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v61 = ld_u64(((cx.fp as u64 + 7440)) as *const u8, iota(0), 80);
						v63 = lda_u32(add64(v61, splat64(8u64 as u64)), v44);
						v64 = bsl_r(v44, v63, v28);
						v67 = i23eddca8be20f964(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v44, v60, 0u32, sub_r(add_r(v64, v26), v36), splat(1u32 as u32), 0u64);
						v69 = bsl_w(v44, v67, v29);
						v71 = bsl_r(v44, (lo::<1, 2>(v69)), v30);
						(v77, v78, v79) = (v71, v64, v69);
						break 'b7;
					} else {
						v73 = ld_u32(((cx.fp as u64 + 7468)) as *const u8, iota(0), 80);
						v75 = bsl_r(v44, add_r(v73, v26), v30);
						(v77, v78, v79) = (v75, v28, v29);
						break 'b7;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words1(v77)[last(&v44)] as u32));
				v81 = fla(cx.fp as u64 + 15872, 80);
				cpy(at((cx.fp as u64 + 15872), iota(0), 80), at((cx.fp as u64 + 7424), iota(0), 80), &v44, 80);
				v83 = orr_r(v31, v44);
				(v52, v53, v54, v55) = (v83, v78, v79, v77);
				break 'b6;
			} else {
				(v52, v53, v54, v55) = (v31, v28, v29, v30);
				break 'b6;
			}
		}
		'b10: {
			v56 = bic_r(v25, v52);
			v57 = any(&v56);
			if v57 {
				v86 = bsl_r(v56, sub_r(v26, v38), v26);
				v87 = fla(cx.fp as u64 + 7476, 80);
				v88 = ld_u32(((cx.fp as u64 + 7476)) as *const u8, iota(0), 80);
				v89 = fla(cx.fp as u64 + 13312, 80);
				i49ce6bbdf664cac9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v56, a0, v88);
				cpy(at((cx.fp as u64 + 13312), iota(0), 80), at((cx.fp as u64 + 27136), iota(0), 80), &v56, 80);
				cpy(at((cx.fp as u64 + 7424), iota(0), 80), at((cx.fp as u64 + 13312), iota(0), 80), &v56, 80);
				v95 = v86;
				break 'b10;
			} else {
				v95 = v26;
				break 'b10;
			}
		}
		if v57 {
			v97 = bsl_r(v56, v40, v27);
			if v57 {
				(v25, v26, v27, v28, v29, v30, v31) = (v56, v95, v97, v53, v54, v55, v52);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4e96aed8c7a151d3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v16: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v60: bool;
	let mut v70: u64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v164: R<2>;
	let mut v166: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v186: R<1>;
	let mut v188: R<1>;
	let mut v189: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v205: R<1>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: u64;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v229: u64;
	let mut v230: u32;
	let mut v232: u64;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: u32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v326: R<2>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v298: u32;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v337: bool;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v356: R<1>;
	let mut v317: R<1>;
	let mut v362: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v482: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v383: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v401: R<1>;
	let mut v404: R<1>;
	let mut v406: R<1>;
	let mut v409: R<1>;
	let mut v402: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v423: R<1>;
	let mut v424: bool;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v479: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: bool;
	let mut v480: R<1>;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<1>;
	let mut v445: R<1>;
	let mut v446: R<2>;
	let mut v448: R<1>;
	let mut v450: R<2>;
	let mut v456: R<1>;
	let mut v458: R<1>;
	let mut v461: R<1>;
	let mut v462: R<1>;
	v16 = k;
	v46 = R([vdupq_n_u32(0); 1]);
	v47 = 0u32;
	v60 = false;
	v70 = (l64(a3)[first(&v16)] as u64);
	v72 = eq64(a3, splat64(v70 as u64));
	v73 = bic_r(v16, v72);
	v74 = any(&v73);
	if v74 {
		v76 = (cx.fp as u64 + 7936);
		v77 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v79 = (cx.fp as u64 + 50176);
		{ let f = [(v79 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v77 as u64) as *mut u8, 176); }
		{ let f = [(v77 as u64); 16]; core::ptr::copy(f[first(&v16)] as *const u8, (v76 as u64) as *mut u8, 176); }
		v82 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v16, a5, a3, a27);
		v84 = ceq_r(v82, splat(4294967295u32 as u32));
		v85 = and_r(v16, v84);
		v86 = bic_r(v16, v85);
		v87 = any(&v86);
		if v87 {
			'b7: {
				v91 = (words1(v82)[first(&v86)] as u32);
				v92 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v86, a5, a3, v91);
				v94 = lda_u32(add64(a3, splat64(12u64 as u64)), v86);
				v99 = bsl_w(v86, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v82, v94), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v101 = lda_u32(add64(a3, splat64(16u64 as u64)), v86);
				v105 = bsl_w(v86, add64(splat64(a2 as u64), cat_w(mul_r(v82, v101), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v111 = mul64(cat_w(mul_r(v82, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v113 = bsl_w(v86, add64(splat64(a4 as u64), v111), splat64(a4 as u64));
				v115 = bsl_w(v86, add64(splat64(a5 as u64), v111), splat64(a5 as u64));
				v118 = add_r(mul_r(sub_r(splat(a27 as u32), v92), splat(16u32 as u32)), a28);
				v119 = lda_u32(a3, v86);
				v124 = lda_u32(add64(v113, mul64(cat_w(add_r(splat(0u32 as u32), v119), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v86);
				v125 = cge_r(v118, v124);
				v126 = v125;
				v127 = bic_r(v86, v126);
				v128 = any(&v127);
				if v128 {
					v132 = lda_u32(add64(v115, splat64(360u64 as u64)), v127);
					v133 = cne_r(v132, splat(0u32 as u32));
					v134 = v133;
					v135 = bic_r(v127, v134);
					v137 = lda_u32(add64(v115, splat64(364u64 as u64)), v135);
					v140 = bsl_r(v127, orr_r(v133, cne_r(v137, splat(0u32 as u32))), v125);
					v143 = v140;
					break 'b7;
				} else {
					v143 = v125;
					break 'b7;
				}
			}
			v144 = v143;
			v145 = and_r(v86, v144);
			v146 = orr_r(v85, v145);
			v147 = bic_r(v86, v146);
			v148 = any(&v147);
			if v148 {
				v151 = lda_u32(add64(v99, splat64(0u64 as u64)), v147);
				v152 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v151);
				v154 = lda_u32(add64(v99, splat64(8u64 as u64)), v147);
				v155 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v154);
				v157 = lda_u32(add64(v99, splat64(12u64 as u64)), v147);
				v158 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v157);
				v160 = lda_u32(add64(v99, splat64(52u64 as u64)), v147);
				v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v160);
				v163 = lda_u32(add64(v99, splat64(4u64 as u64)), v147);
				v164 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v163);
				v166 = lda_u32(add64(v99, splat64(16u64 as u64)), v147);
				v167 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v147, v76, v166);
				v168 = add64(v164, splat64(324u64 as u64));
				v169 = lda_u32(v168, v147);
				v176 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v169, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v147);
				v179 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v176.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
				v180 = and_r(v147, v179);
				v181 = orr_r(v146, v180);
				v182 = bic_r(v147, v181);
				v183 = any(&v182);
				if v183 {
					'b14: {
						v186 = lda_u32(v105, v182);
						v188 = lda_u32(add64(v105, splat64(12u64 as u64)), v182);
						v189 = (words1(v186)[first(&v182)] as u32);
						v190 = i2ddfa4a96a44dd98(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
						v191 = lda_u32(v168, v182);
						v198 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v191, v118), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
						v199 = ia40d695ef8e57a18(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v198, v186);
						v201 = lda_u32(add64(v167, splat64(320u64 as u64)), v182);
						v202 = sub_r(v201, splat(1u32 as u32));
						v203 = fla(cx.fp as u64 + 22784, 48);
						v205 = lda_u32(add64(v99, splat64(56u64 as u64)), v182);
						v206 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v205);
						v208 = lda_u32(add64(v99, splat64(60u64 as u64)), v182);
						v209 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v76, v208);
						v210 = fla(cx.fp as u64 + 24320, 48);
						v211 = (l64(v206)[first(&v182)] as u64);
						v213 = eq64(v206, splat64(v211 as u64));
						v214 = bic_r(v182, v213);
						v215 = (l64(v209)[first(&v182)] as u64);
						v217 = eq64(v209, splat64(v215 as u64));
						v218 = bic_r(v182, v217);
						v219 = orr_r(v214, v218);
						v220 = any(&v219);
						if v220 {
							v223 = (l64(v99)[first(&v182)] as u64);
							v224 = (words1(v188)[first(&v182)] as u32);
							ib92b611d290aa359(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v223, v206, v209, 5u32, v224, 2u32);
							v226 = fla(cx.fp as u64 + 36352, 48);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v182, 48);
							break 'b14;
						} else {
							v229 = (l64(v99)[first(&v182)] as u64);
							v230 = (words1(v188)[first(&v182)] as u32);
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v229, v211, v215, 5u32, v230, 2u32);
							v232 = (cx.fp as u64 + 36352);
							cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v232 as u64); 16], &v182, 48);
							break 'b14;
						}
					}
					cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v182, 48);
					v236 = lda_u32(v168, v182);
					v243 = lda_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v236, v118), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v182);
					v244 = v243;
					v245 = i1fcf6e40e7fdb46c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189);
					v246 = cne_r(v245, splat(4294967295u32 as u32));
					v247 = (words1(v188)[first(&v182)] as u32);
					v248 = i86f2dd5ef38c4d1e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, v152, v161, v164, v118, v189, v247);
					v249 = id4a3fc2a22f186f6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v182, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248);
					v250 = and_r(v249, v202);
					(v252, v253, v254, v255, v256, v257) = (v182, splat(0u32 as u32), v250, splat(v47 as u32), splat(if false { u32::MAX } else { 0 }), v46);
					'l15: loop {
						'b20: {
							v258 = any(&v252);
							if v258 {
								v264 = cle_r(v253, v202);
								v265 = and_r(v252, v264);
								v266 = any(&v265);
								if v266 {
									'b25: {
										v269 = add64(v167, splat64(384u64 as u64));
										v272 = add64(v269, cat_w(mul_r(splat(16u32 as u32), v254), R([vdupq_n_u32(0); 1])));
										v273 = { let a = l64(v272); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v265); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v274 = bsl_r(v265, v273, v255);
										v276 = ceq_r(v274, splat(0u32 as u32));
										v277 = and_r(v265, v276);
										v278 = any(&v277);
										if v278 {
											v282 = { let a = l64(v272); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v118, splat(1u32 as u32))); let b = bits(&v277); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
											v283 = bsl_r(v277, v282, v274);
											v286 = v283;
											break 'b25;
										} else {
											v286 = v274;
											break 'b25;
										}
									}
									'b31: {
										v288 = ceq_r(v286, splat(0u32 as u32));
										v289 = and_r(v265, v288);
										v290 = bsl_r(v289, splat(if true { u32::MAX } else { 0 }), v256);
										v291 = orr_r(v257, v289);
										v292 = bic_r(v265, v291);
										v293 = bic_r(v292, v181);
										v294 = any(&v293);
										if v294 {
											v296 = sub_r(v286, splat(1u32 as u32));
											v297 = (words1(v186)[first(&v293)] as u32);
											v298 = (words1(v188)[first(&v293)] as u32);
											v299 = i5bf798f66e7b08db(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v293, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v248, v296, v297, v298);
											v300 = v299;
											v301 = and_r(v293, v300);
											v302 = orr_r(v291, v301);
											v303 = bic_r(v293, v302);
											v304 = bic_r(v303, v181);
											v307 = bsl_r(v304, and_r(add_r(v254, splat(1u32 as u32)), v202), v254);
											(v310, v311) = (v302, v307);
											break 'b31;
										} else {
											(v310, v311) = (v291, v254);
											break 'b31;
										}
									}
									v312 = bic_r(v265, v310);
									v313 = bic_r(v312, v181);
									v314 = any(&v313);
									if v314 {
										v317 = bsl_r(v313, add_r(v253, splat(1u32 as u32)), v253);
										(v252, v253, v254, v255, v256, v257) = (v313, v317, v311, v274, v290, v310);
										continue 'l15;
									} else {
										(v260, v261) = (v311, v290);
										break 'b20;
									}
								} else {
									(v260, v261) = (v254, v256);
									break 'b20;
								}
							} else {
								(v260, v261) = (v254, v256);
								break 'b20;
							}
						}
						if v183 {
							'b30: {
								v320 = v246;
								v321 = and_r(v182, v320);
								v322 = bic_r(v182, v320);
								v323 = any(&v321);
								if v323 {
									v326 = add64(v167, splat64(384u64 as u64));
									v331 = add64(v326, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v260), splat(1u32 as u32))), R([vdupq_n_u32(0); 1])));
									{ let a = l64(v331); let xs = words1(v244); let ys = [0; 16]; let b = bits(&v321); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
									v336 = v261;
									break 'b30;
								} else {
									v336 = splat(if v60 { u32::MAX } else { 0 });
									break 'b30;
								}
							}
							'b38: {
								v337 = any(&v322);
								if v337 {
									'b39: {
										v339 = and_r(v248, splat(2147483647u32 as u32));
										v341 = add_r(mul_r(v188, splat(8u32 as u32)), v339);
										v343 = lda_u32(add64(v161, splat64(324u64 as u64)), v322);
										v349 = lda_u32(add64(v161, cat_w(add_r(add_r(v343, mul_r(splat(128u32 as u32), v341)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v322);
										v350 = cne_r(v349, splat(0u32 as u32));
										v351 = v350;
										v352 = and_r(v322, v351);
										v353 = any(&v352);
										if v353 {
											v362 = add64(v167, splat64(384u64 as u64));
											v367 = add64(v362, cat_w(mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v260), splat(2u32 as u32))), R([vdupq_n_u32(0); 1])));
											v368 = ie5424634020831ec(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v352, splat64(v76 as u64), v152, v161, v203, v164, v118);
											{ let a = l64(v367); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v368)))); let ys = [0; 16]; let b = bits(&v352); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b39;
										} else {
											break 'b39;
										}
									}
									v375 = ceq_r(v261, R([vdupq_n_u32(0); 1]));
									v376 = and_r(v322, v375);
									v377 = bic_r(v322, v375);
									v378 = bsl_r(v376, splat(if false { u32::MAX } else { 0 }), v336);
									v379 = any(&v377);
									if v379 {
										'b48: {
											v381 = and_r(v377, v351);
											v382 = fla(cx.fp as u64 + 22816, 48);
											v383 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
											v386 = and_r(v350, cne_r(v383, splat(0u32 as u32)));
											v387 = and_r(v377, v386);
											v388 = bic_r(v377, v386);
											v389 = any(&v387);
											if v389 {
												'b49: {
													v392 = fla(cx.fp as u64 + 27904, 128);
													v393 = ibd94dc08f047ef42(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v387, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v392);
													v394 = iadc5b6f0d699f74f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v387, splat64(v76 as u64), v161, v203, v339, v392, v393);
													v395 = cne_r(v190, splat(4294967295u32 as u32));
													v396 = v395;
													v397 = and_r(v387, v396);
													v398 = any(&v397);
													if v398 {
														v404 = i6445761c6da8446d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v397, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v190);
														v406 = bsl_r(v397, cne_r(v404, splat(4294967295u32 as u32)), v395);
														v409 = v406;
														break 'b49;
													} else {
														v409 = v395;
														break 'b49;
													}
												}
												v411 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v412 = and_r(v387, v411);
												v413 = bic_r(v387, v411);
												v414 = ceq_r(v394, splat(0u32 as u32));
												v416 = bsl_r(v412, and_r(v414, v409), v378);
												v417 = any(&v413);
												if v417 {
													v419 = v414;
													v420 = and_r(v413, v419);
													v421 = bic_r(v413, v419);
													v423 = bsl_r(v420, ceq_r(v409, R([vdupq_n_u32(0); 1])), v416);
													v424 = any(&v421);
													if v424 {
														'b61: {
															v428 = ceq_r(and_r(v394, splat(2147483648u32 as u32)), splat(0u32 as u32));
															v429 = v428;
															v430 = and_r(v421, v429);
															v431 = any(&v430);
															if v431 {
																v434 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v76 as u64); 16], &v430, 176);
																v436 = fla(cx.fp as u64 + 38912, 48);
																cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v430, 48);
																v438 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
																v439 = fla(cx.fp as u64 + 38936, 48);
																v440 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
																v445 = lda_u32(add64(v438, mul64(cat_w(add_r(v440, v339), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v430);
																v446 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v430, v434, v445);
																v448 = sub_r(and_r(v394, splat(268435455u32 as u32)), splat(1u32 as u32));
																v450 = lda_u64(add64(v446, splat64(600u64 as u64)), v430);
																v456 = lda_u32(add64(v446, add64(v450, cat_w(mul_r(splat(4u32 as u32), v448), R([vdupq_n_u32(0); 1])))), v430);
																v458 = bsl_r(v430, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v456.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v428);
																v461 = v458;
																break 'b61;
															} else {
																v461 = v428;
																break 'b61;
															}
														}
														v462 = bsl_r(v421, v461, v423);
														v401 = v462;
														break 'b48;
													} else {
														v401 = v423;
														break 'b48;
													}
												} else {
													v401 = v416;
													break 'b48;
												}
											} else {
												v401 = v378;
												break 'b48;
											}
										}
										v402 = any(&v388);
										if v402 {
											'b58: {
												v464 = ceq_r(v190, splat(4294967295u32 as u32));
												v465 = v464;
												v466 = bic_r(v388, v465);
												v467 = any(&v466);
												if v467 {
													v470 = i6445761c6da8446d(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v466, splat64(v76 as u64), v152, v155, v158, v161, v203, v164, v118, v199, v190);
													v471 = cne_r(v470, splat(4294967295u32 as u32));
													v472 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v244.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
													v473 = and_r(v471, splat(1));
													v476 = bsl_r(v466, ceq_r(v473, and_r(v472, splat(1))), v464);
													v479 = v476;
													break 'b58;
												} else {
													v479 = v464;
													break 'b58;
												}
											}
											v480 = bsl_r(v388, v479, v401);
											v356 = v480;
											break 'b38;
										} else {
											v356 = v401;
											break 'b38;
										}
									} else {
										v356 = v378;
										break 'b38;
									}
								} else {
									v356 = v336;
									break 'b38;
								}
							}
							v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
							v359 = and_r(v182, v358);
							v360 = any(&v359);
							if v360 {
								v482 = lda_u32(v168, v359);
								sta_u32(add64(v164, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v482, v118), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v359, splat(1879048191u32 as u32));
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
	} else {
		i341c574e92efca04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v16, a0, a1, a2, v70, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `clif_rows_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4eb79d60e06e8905(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `wave_retract_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4ec49414372975c0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64 + 7680);
	v45 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64 + 37376);
	{ let f = [(v47 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v45 as u64) as *mut u8, 176); }
	{ let f = [(v45 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f0fb550ff069dd5(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v6: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v64: R<2>;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: u64;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v119: u64;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v130: u64;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	'b5: {
		v6 = k;
		v18 = (l64(a0)[first(&v6)] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v6, v20);
		v22 = (l64(a3)[first(&v6)] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v6, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = fla(cx.fp as u64 + 7424, 208);
				v30 = fla(cx.fp as u64 + 14080, 208);
				v31 = any(&v21);
				if v31 {
					i6daeba1c0a4be76b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
					v38 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
					break 'b6;
				} else {
					i5021e769131be813(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v18, a1, a2, false);
					v42 = fla(cx.fp as u64 + 59392, 208);
					cpy(at((cx.fp as u64 + 14080), iota(0), 208), at((cx.fp as u64 + 59392), iota(0), 208), &v6, 208);
					break 'b6;
				}
			}
			'b9: {
				cpy(at((cx.fp as u64 + 7424), iota(0), 208), at((cx.fp as u64 + 14080), iota(0), 208), &v6, 208);
				v46 = fla(cx.fp as u64 + 20736, 64);
				v47 = a1.wrapping_add(4u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				v49 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v48 as u32));
				v50 = fla(cx.fp as u64 + 7628, 208);
				v51 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v52 = fla(cx.fp as u64 + 22784, 64);
				v53 = (l64(v49)[first(&v6)] as u64);
				v55 = eq64(v49, splat64(v53 as u64));
				v56 = bic_r(v6, v55);
				v57 = any(&v56);
				if v57 {
					i50b13ff54919098f(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v49, v51);
					v60 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
					break 'b9;
				} else {
					i93fea3a2f8022e85(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v53, v51);
					v64 = fla(cx.fp as u64 + 43008, 64);
					cpy(at((cx.fp as u64 + 22784), iota(0), 64), at((cx.fp as u64 + 43008), iota(0), 64), &v6, 64);
					break 'b9;
				}
			}
			cpy(at((cx.fp as u64 + 20736), iota(0), 64), at((cx.fp as u64 + 22784), iota(0), 64), &v6, 64);
			v68 = (((v47 as u64)) as *const u32).read_unaligned();
			v69 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, splat(v68 as u32));
			v70 = fla(cx.fp as u64 + 39936, 64);
			cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v6, 64);
			v72 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v74 = lda_u32(add64(v72, splat64(8u64 as u64)), v6);
			v76 = cne_r(v74, splat(0u32 as u32));
			v77 = and_r(v6, v76);
			v78 = bic_r(v6, v77);
			v79 = any(&v78);
			if v79 {
				'b14: {
					v81 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v78, 64);
					v83 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v85 = lda_u32(add64(v83, splat64(0u64 as u64)), v78);
					v86 = add64(v81, splat64(24u64 as u64));
					v87 = lda_u32(v86, v78);
					v89 = cge_r(v87, v85);
					v90 = and_r(v78, v89);
					v91 = bic_r(v78, v90);
					v92 = any(&v91);
					if v92 {
						v95 = mul_r(splat(16u32 as u32), v87);
						sta_u32(v86, v91, v95);
						v97 = add64(v81, splat64(28u64 as u64));
						v98 = lda_u32(v97, v91);
						sta_u32(v97, v91, eor_r(v98, splat(1u32 as u32)));
						v102 = bsl_r(v91, clt_r(v95, v85), splat(if false { u32::MAX } else { 0 }));
						v105 = v102;
						break 'b14;
					} else {
						v105 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v106 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v107 = fla(cx.fp as u64 + 25600, 216);
					v108 = (l64(v29)[first(&v78)] as u64);
					v110 = eq64(v29, splat64(v108 as u64));
					v111 = bic_r(v78, v110);
					v112 = any(&v111);
					if v112 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v29);
						v115 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b17;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v108);
						v119 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), [(v119 as u64); 16], &v78, 216);
						break 'b17;
					}
				}
				'b20: {
					v122 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v123 = fla(cx.fp as u64 + 32512, 216);
					if v112 {
						id6b7b29ada36098a(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v29);
						v126 = fla(cx.fp as u64 + 55296, 216);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 55296), iota(0), 216), &v78, 216);
						break 'b20;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v78, v108);
						v130 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), [(v130 as u64); 16], &v78, 216);
						break 'b20;
					}
				}
				'b23: {
					v134 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v135 = add_r(v122, v134);
					cpy(at((cx.fp as u64 + 39936), iota(0), 64), at((cx.fp as u64 + 20736), iota(0), 64), &v78, 64);
					v137 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v139 = lda_u32(add64(v137, splat64(4u64 as u64)), v78);
					v140 = mul_r(v135, v139);
					v141 = add64(v106, splat64(32u64 as u64));
					v142 = lda_u32(v141, v78);
					v144 = cge_r(v142, v140);
					v145 = and_r(v78, v144);
					v146 = bic_r(v78, v145);
					v147 = any(&v146);
					if v147 {
						v149 = mul_r(splat(16u32 as u32), v142);
						sta_u32(v141, v146, v149);
						v151 = add64(v106, splat64(36u64 as u64));
						v152 = lda_u32(v151, v146);
						sta_u32(v151, v146, eor_r(v152, splat(1u32 as u32)));
						v156 = bsl_r(v146, clt_r(v149, v140), splat(if false { u32::MAX } else { 0 }));
						v159 = v156;
						break 'b23;
					} else {
						v159 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v161 = bsl_r(v78, orr_r(v105, v159), splat(if false { u32::MAX } else { 0 }));
				v35 = v161;
				break 'b5;
			} else {
				v35 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v33 = i37a8ad0074ea24dd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v18, a1, a2, v22, a4, a5);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `anti_rows_anti_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4f45cecae35beec9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v42: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v138: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	v6 = k;
	v36 = 0u32;
	v42 = false;
	v43 = (l64(a3)[first(&v6)] as u64);
	v45 = eq64(a3, splat64(v43 as u64));
	v46 = bic_r(v6, v45);
	v47 = any(&v46);
	if v47 {
		v49 = (cx.fp as u64 + 7680);
		v50 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v52 = (cx.fp as u64 + 37376);
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v50 as u64) as *mut u8, 176); }
		{ let f = [(v50 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
		v56 = cne_r(a27, splat(0u32 as u32));
		v57 = and_r(v6, v56);
		v58 = bic_r(v6, v57);
		v59 = any(&v58);
		if v59 {
			'b9: {
				v63 = lda_u32(a3, v58);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = any(&v66);
				if v67 {
					v70 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v66, 176);
					v72 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v66, v70);
					v74 = ne64(v72, splat64(0u64 as u64));
					v75 = and_r(v66, v74);
					v76 = any(&v75);
					if v76 {
						sta_u32(v72, v75, splat(0u32 as u32));
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v82, v83, v84, v85) = (v58, splat(0u32 as u32), splat(if v42 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v86 = any(&v82);
					if v86 {
						v91 = lda_u32(add64(a3, splat64(8u64 as u64)), v82);
						v93 = clt_r(v83, v91);
						v94 = and_r(v82, v93);
						v95 = any(&v94);
						if v95 {
							'b17: {
								v101 = mul_r(v83, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v103 = mul64(cat_w(v101, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v104 = add64(splat64(a4 as u64), v103);
								v105 = add64(splat64(a5 as u64), v103);
								v106 = lda_u32(a3, v94);
								v111 = lda_u32(add64(v104, mul64(cat_w(add_r(splat(32u32 as u32), v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v94);
								v112 = cne_r(v111, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v94, v113);
								v115 = any(&v114);
								if v115 {
									v119 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v114, v101), 4);
									v120 = cne_r(v119, splat(0u32 as u32));
									v121 = v120;
									v122 = bic_r(v114, v121);
									v124 = ld_u32(base_on(&v122, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v122, v101), 4);
									v127 = bsl_r(v114, orr_r(v120, cne_r(v124, splat(0u32 as u32))), v84);
									v129 = bsl_r(v114, ceq_r(v127, R([vdupq_n_u32(0); 1])), v112);
									(v132, v133) = (v129, v127);
									break 'b17;
								} else {
									(v132, v133) = (v112, v84);
									break 'b17;
								}
							}
							'b20: {
								v134 = v132;
								v135 = and_r(v94, v134);
								v136 = any(&v135);
								if v136 {
									v138 = lda_u32(a3, v135);
									v142 = add64(v104, mul64(cat_w(add_r(splat(160u32 as u32), v138), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v143 = lda_u32(v142, v135);
									sta_u32(v142, v135, add_r(v143, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v148 = bic_r(v94, v134);
								if v136 {
									v150 = fla(cx.fp as u64 + 20480, 176);
									cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v49 as u64); 16], &v135, 176);
									v152 = bsl_r(v135, splat(1u32 as u32), v85);
									v155 = v152;
									break 'b23;
								} else {
									v155 = v85;
									break 'b23;
								}
							}
							v156 = bsl_r(v148, splat(0u32 as u32), v155);
							v157 = (l64(v104)[first(&v94)] as u64);
							v158 = (words1(v156)[first(&v94)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v94, v157, a3, v158);
							v160 = bic_r(v94, v57);
							v161 = any(&v160);
							if v161 {
								v164 = bsl_r(v160, add_r(v83, splat(1u32 as u32)), v83);
								(v82, v83, v84, v85) = (v160, v164, v133, v156);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ic188ccef55593d04(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v43, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `order_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4fbd0485b6af52f4(cx: Cx) {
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
	ic5fb3eab8626de94(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_px_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5020598ddae6ab24(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> bool {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v25: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v27: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v46: bool;
	let mut v50: R<1>;
	let mut v67: bool;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v70: bool;
	let mut v73: bool;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v79: bool;
	let mut v77: bool;
	let mut v115: u32;
	let mut v80: bool;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: bool;
	let mut v58: R<1>;
	let mut v59: u32;
	let mut v84: bool;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: u32;
	let mut v97: bool;
	let mut v100: bool;
	let mut v103: bool;
	let mut v109: bool;
	let mut v107: bool;
	let mut v110: bool;
	'b4: {
		v4 = k;
		v12 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		if ((0u32 <= a3)) {
			(v20, v21, v22, v23, v24, v25) = (v4, 0u32, v12, v12, v17, v13);
			'l3: loop {
				'b9: {
					v27 = (((base_on(&v20, (a0.wrapping_add(524u64) as u64)) as u64)) as *const u32).read_unaligned();
					v32 = (((base_on(&v20, (a0.wrapping_add(((v27.wrapping_add(4u32.wrapping_mul(v21)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v33 = if any(&v20) { v32 } else { v22 };
					v35 = (((base_on(&v20, (a0.wrapping_add(488u64) as u64)) as u64)) as *const u32).read_unaligned();
					v40 = (((base_on(&v20, (a0.wrapping_add(((v35.wrapping_add(4u32.wrapping_mul(v33)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v41 = if any(&v20) { v40 } else { v23 };
					v45 = (((base_on(&v20, (a0.wrapping_add(((v41.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v46 = any(&v20);
					if v46 {
						'b12: {
							v67 = (1u32 < v45);
							if v67 {
								'b15: {
									v70 = (v21 < a3);
									if v70 {
										v79 = v70;
										break 'b15;
									} else {
										v77 = if any(&v20) { ((1u32 < a4)) } else { v70 };
										v79 = v77;
										break 'b15;
									}
								}
								v80 = if any(&v20) { v79 } else { v67 };
								v73 = v80;
								break 'b12;
							} else {
								v73 = v67;
								break 'b12;
							}
						}
						if v73 {
							(v55, v56, v57, v58) = (v20, 1u32, v24, v25);
							'l20: loop {
								'b25: {
									v59 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v55, a0, a1, a2, v21, v56);
									if ((v59 == a5)) {
										v84 = if any(&v55) { false } else { v57 };
										v85 = orr_r(v58, v55);
										(v88, v89) = (v85, v84);
										break 'b25;
									} else {
										(v88, v89) = (v58, v57);
										break 'b25;
									}
								}
								v90 = bic_r(v55, v88);
								v91 = any(&v90);
								if v91 {
									v94 = if any(&v90) { v56.wrapping_add(1u32) } else { v56 };
									if v91 {
										'b34: {
											v97 = (v94 < v45);
											if v97 {
												'b35: {
													v100 = (v21 < a3);
													if v100 {
														v109 = v100;
														break 'b35;
													} else {
														v107 = if any(&v90) { ((v94 < a4)) } else { v100 };
														v109 = v107;
														break 'b35;
													}
												}
												v110 = if any(&v90) { v109 } else { v97 };
												v103 = v110;
												break 'b34;
											} else {
												v103 = v97;
												break 'b34;
											}
										}
										if v103 {
											(v55, v56, v57, v58) = (v90, v94, v89, v88);
											continue 'l20;
										} else {
											(v62, v63) = (v88, v89);
											break 'b9;
										}
									} else {
										(v62, v63) = (v88, v89);
										break 'b9;
									}
								} else {
									(v62, v63) = (v88, v89);
									break 'b9;
								}
							}
						} else {
							(v62, v63) = (v25, v24);
							break 'b9;
						}
					} else {
						(v62, v63) = (v25, v24);
						break 'b9;
					}
				}
				v64 = bic_r(v20, v62);
				v65 = any(&v64);
				if v65 {
					v115 = if any(&v64) { v21.wrapping_add(1u32) } else { v21 };
					if v65 {
						if ((v115 <= a3)) {
							(v20, v21, v22, v23, v24, v25) = (v64, v115, v33, v41, v63, v62);
							continue 'l3;
						} else {
							(v48, v49) = (v62, v63);
							break 'b4;
						}
					} else {
						(v48, v49) = (v62, v63);
						break 'b4;
					}
				} else {
					(v48, v49) = (v62, v63);
					break 'b4;
				}
			}
		} else {
			(v48, v49) = (v13, v17);
			break 'b4;
		}
	}
	v50 = bic_r(v4, v48);
	return (if any(&v50) { true } else { v49 });
}

