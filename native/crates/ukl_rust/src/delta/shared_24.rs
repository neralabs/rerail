//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rel_claim_rows`, called.
pub(super) unsafe fn i632c6b10c470f465(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<2>, a4: u32) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v15: R<2>;
	let mut v26: u64;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: bool;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v82: R<4>;
	let mut v85: R<4>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v107: bool;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v184: R<4>;
	let mut v185: R<4>;
	let mut v157: R<2>;
	let mut v188: R<2>;
	v4 = k;
	v11 = 0u32;
	v15 = R([vdupq_n_u32(0); 2]);
	v26 = 0u64;
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v43 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<2, 4>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v4, v51, splat64(v26 as u64), splat64(v26 as u64), splat64(v26 as u64), splat(v11 as u32), splat(if v27 { u32::MAX } else { 0 }), v15, splat64(v26 as u64), splat64(v26 as u64));
	'l1: loop {
		'b6: {
			v63 = any(&v53);
			if v63 {
				v70 = R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))));
				v73 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v70, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v74 = cat_w(v32, R([vdupq_n_u32(0); 2]));
				v75 = shlv64(v73, and_r(lo::<2, 4>(v74), splat(63)));
				v77 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 2]));
				v82 = bsl_w(v53, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v70), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v55);
				v85 = bsl_w(v53, add64(v75, mul64(v77, v82)), v56);
				v88 = lt64(v85, splat64(((a4 as u64)) as u64));
				v89 = and_r(v53, v88);
				v90 = any(&v89);
				if v90 {
					v98 = bsl_w(v89, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, R(core::array::from_fn(|r| vshlq_u32(v54.0[r], vdupq_n_s32(-2))))), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v57);
					v99 = lo::<2, 4>(v98);
					(v102, v103, v104, v105, v106) = (v89, splat(0u32 as u32), v58, v59, v60);
					'l7: loop {
						'b15: {
							v107 = any(&v102);
							if v107 {
								v116 = clt_r(v103, v36);
								v117 = and_r(v102, v116);
								v118 = any(&v117);
								if v118 {
									'b20: {
										v122 = add_r(v47, mul_r(v103, splat(776u32 as u32)));
										v123 = add_r(v122, splat(0u32 as u32));
										v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v117, v123), 1);
										v127 = mul_r(v99, v126);
										v129 = cge_r(v127, splat(16384u32 as u32));
										v130 = and_r(v117, v129);
										v131 = bic_r(v117, v129);
										v133 = bsl_r(v131, splat(64u32 as u32), bsl_r(v130, splat(16384u32 as u32), v104));
										v134 = i9a723c37ddd13436(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v117, a1, a2, v127, v133);
										v136 = ceq_r(v134, splat(4294967295u32 as u32));
										v137 = and_r(v117, v136);
										v138 = bsl_r(v137, splat(if false { u32::MAX } else { 0 }), v105);
										v139 = orr_r(v106, v137);
										v140 = bic_r(v117, v139);
										v141 = any(&v140);
										if v141 {
											v144 = add_r(v122, splat(8u32 as u32));
											v146 = add_r(v144, mul_r(splat(8u32 as u32), v54));
											v148 = add64(splat64(a0 as u64), cat_w(v146, R([vdupq_n_u32(0); 2])));
											v149 = cat_w(v134, R([vdupq_n_u32(0); 2]));
											{ let i = words2(v146); stj_u64(v140, sub64(v149, cat_w(v122, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											break 'b20;
										} else {
											break 'b20;
										}
									}
									if v141 {
										v157 = bsl_r(v140, add_r(v103, splat(1u32 as u32)), v103);
										(v102, v103, v104, v105, v106) = (v140, v157, v133, v138, v139);
										continue 'l7;
									} else {
										(v109, v110, v111) = (v139, v133, v138);
										break 'b15;
									}
								} else {
									(v109, v110, v111) = (v106, v104, v105);
									break 'b15;
								}
							} else {
								(v109, v110, v111) = (v106, v104, v105);
								break 'b15;
							}
						}
						'b21: {
							v112 = bic_r(v89, v109);
							v113 = any(&v112);
							if v113 {
								v160 = add_r(v54, splat(1u32 as u32));
								{ let i = words2(v48); stj_u32(v112, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v162 = add_r(v28, splat(4u32 as u32));
								v164 = add64(splat64(a0 as u64), cat_w(v162, R([vdupq_n_u32(0); 2])));
								v165 = R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-2))));
								v169 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v165, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v74), splat(63)));
								v171 = cat_w(and_r(v160, splat(3)), R([vdupq_n_u32(0); 2]));
								v176 = bsl_w(v112, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v165), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), v61);
								v179 = bsl_w(v112, add64(v169, mul64(v171, v176)), v62);
								{ let i = words2(v162); stj_u32(v112, (lo::<2, 4>(v179)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v184, v185) = (v176, v179);
								break 'b21;
							} else {
								(v184, v185) = (v61, v62);
								break 'b21;
							}
						}
						if v113 {
							v188 = bsl_r(v112, add_r(v54, splat(1u32 as u32)), v54);
							(v53, v54, v55, v56, v57, v58, v59, v60, v61, v62) = (v112, v188, v82, v85, v98, v110, v111, v109, v184, v185);
							continue 'l1;
						} else {
							(v65, v66) = (v109, v111);
							break 'b6;
						}
					}
				} else {
					(v65, v66) = (v60, v59);
					break 'b6;
				}
			} else {
				(v65, v66) = (v60, v59);
				break 'b6;
			}
		}
		'b12: {
			v67 = bic_r(v4, v65);
			v68 = any(&v67);
			if v68 {
				v191 = add_r(v28, splat(0u32 as u32));
				v193 = add64(splat64(a0 as u64), cat_w(v191, R([vdupq_n_u32(0); 2])));
				v194 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v67, v191), 1);
				{ let i = words2(v191); stj_u32(v67, add_r(v194, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v197 = bsl_r(v67, splat(if true { u32::MAX } else { 0 }), v66);
				v200 = v197;
				break 'b12;
			} else {
				v200 = v66;
				break 'b12;
			}
		}
		return v200;
	}
}

/// `row_is`, called.
pub(super) unsafe fn i637ffe1e4a0cbef6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: bool;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v62: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = false;
		v13 = (l64(a0)[first(&v3) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v3, v15);
		v17 = (l64(a1)[first(&v3) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v3, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v25 = lda_u64(add64(a0, splat64(184u64 as u64)), v3);
			v27 = lda_u32(add64(v25, splat64(0u64 as u64)), v3);
			(v33, v34, v35, v36) = (v3, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = clt_r(v34, v27);
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							v50 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a1, a2, v34);
							v51 = ib032ede969fb31e4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v46, a0, a3, v34);
							v53 = ne64(v50, v51);
							v54 = and_r(v46, v53);
							v55 = bsl_r(v54, splat(if false { u32::MAX } else { 0 }), v35);
							v56 = orr_r(v36, v54);
							v57 = bic_r(v46, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v34, splat(1u32 as u32)), v34);
								(v33, v34, v35, v36) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v39, v40) = (v56, v55);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v3, v39);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v40);
				v31 = v42;
				break 'b4;
			}
		} else {
			v29 = i7a86661533aadff3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v13, v17, a2, a3);
			v31 = v29;
			break 'b4;
		}
	}
	return v31;
}

/// `consolidate_ranks_inner`, called.
pub(super) unsafe fn i63b40e46f05885a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v107: R<2>;
	let mut v103: u32;
	let mut v105: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v108: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v121: R<2>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<2>;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<4>;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v221: R<4>;
	let mut v223: R<4>;
	let mut v225: R<4>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v231: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<4>;
	let mut v240: R<2>;
	let mut v242: R<2>;
	v7 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v7, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			'b13: {
				v110 = fla((cx.fp as u64).wrapping_add(19968), 208);
				v111 = fla((cx.fp as u64).wrapping_add(26624), 208);
				i85360f39225cf793(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v65, v68, true);
				v113 = fla((cx.fp as u64).wrapping_add(116736), 208);
				cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(116736), &v98, 208);
				cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v98, 208);
				v116 = fla((cx.fp as u64).wrapping_add(33280), 64);
				v117 = v65.wrapping_add(4u64);
				v118 = (((v117 as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v118);
				v120 = fla((cx.fp as u64).wrapping_add(20172), 208);
				v121 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
				v122 = fla((cx.fp as u64).wrapping_add(35328), 64);
				if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v119, v121);
				v124 = fla((cx.fp as u64).wrapping_add(100352), 64);
				cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(100352), &v98, 64);
				cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v98, 64);
				v127 = (((v117 as u64)) as *const u32).read_unaligned();
				v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v127);
				v129 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v131 = (((v65.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v132 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v51, v131);
				v133 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v135 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v137 = lda_u32(add64(v135, splat64(4u64 as u64)), v98);
				v138 = fla((cx.fp as u64).wrapping_add(40960), 104);
				i058451c2e0d9d496(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v132, v110, v137);
				v140 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v98, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v98, 104);
				v143 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
				v145 = lda_u32(add64(v143, splat64(20u64 as u64)), v98);
				v147 = clt_r(v79, v145);
				v148 = and_r(v98, v147);
				v149 = any(&v148);
				if v149 {
					iadd9837670790f7e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v148, v110, v116, v129, v128, v79);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
				v156 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v158 = lda_u32(add64(v156, splat64(0u64 as u64)), v98);
				v160 = clt_r(v79, v158);
				v161 = and_r(v98, v160);
				v162 = any(&v161);
				if v162 {
					v164 = ld_u64(((cx.fp as u64).wrapping_add(33280)) as *const u8, iota(0), 64);
					v165 = fla((cx.fp as u64).wrapping_add(33296), 64);
					v166 = ld_u32(((cx.fp as u64).wrapping_add(33296)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v168 = fla((cx.fp as u64).wrapping_add(99328), 16);
					v169 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u64(v161, v169, |j| (((cx.fp as u64).wrapping_add(99328)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(99336), 16);
					v172 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v173 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v161, v173, |j| (((cx.fp as u64).wrapping_add(99336)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v175 = fla((cx.fp as u64).wrapping_add(99340), 16);
					v176 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v177 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					{ let i = words2(iota(0)); stj_u32(v161, v177, |j| (((cx.fp as u64).wrapping_add(99340)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					cpyb((cx.fp as u64).wrapping_add(99840), (cx.fp as u64).wrapping_add(99328), &v161, 16);
					v181 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v161, 16);
					cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v161, 64);
					v184 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v186 = lda_u32(add64(v184, splat64(0u64 as u64)), v161);
					v187 = i59cfbf2aa38f1406(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v161, v181, v186, v79);
					sta_u32(add64(v164, cat_w(add_r(v166, mul_r(splat(4u32 as u32), v187)), R([vdupq_n_u32(0); 2]))), v161, v79);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v195 = fla((cx.fp as u64).wrapping_add(44800), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			v197 = fla((cx.fp as u64).wrapping_add(112640), 216);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v199 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 216);
			v200 = fla((cx.fp as u64).wrapping_add(51712), 216);
			i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v98, v110);
			cpyb((cx.fp as u64).wrapping_add(51712), (cx.fp as u64).wrapping_add(112640), &v98, 216);
			v204 = ld_u32(((cx.fp as u64).wrapping_add(51712).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v205 = add_r(v199, v204);
			cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v98, 64);
			v207 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v209 = lda_u32(add64(v207, splat64(4u64 as u64)), v98);
			v212 = clt_r(v79, mul_r(v205, v209));
			v213 = and_r(v98, v212);
			v214 = any(&v213);
			if v214 {
				v216 = ld_u64(((cx.fp as u64).wrapping_add(37632)) as *const u8, iota(0), 104);
				v217 = fla((cx.fp as u64).wrapping_add(37656), 104);
				v218 = ld_u32(((cx.fp as u64).wrapping_add(37656)) as *const u8, iota(0), 104);
				v219 = fla((cx.fp as u64).wrapping_add(67584), 472);
				i746aacdec006a09b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110, v128);
				v221 = fla((cx.fp as u64).wrapping_add(134144), 472);
				cpyb((cx.fp as u64).wrapping_add(67584), (cx.fp as u64).wrapping_add(134144), &v213, 472);
				v223 = fla((cx.fp as u64).wrapping_add(58624), 280);
				ib3945e45907e1357(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v129, v219, v128);
				v225 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v213, 280);
				v227 = fla((cx.fp as u64).wrapping_add(82688), 216);
				i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(82688), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v230 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v231 = fla((cx.fp as u64).wrapping_add(89600), 216);
				i9bd8a79db1ab179b(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v110);
				cpyb((cx.fp as u64).wrapping_add(89600), (cx.fp as u64).wrapping_add(112640), &v213, 216);
				v235 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v236 = add_r(v230, v235);
				cpyb((cx.fp as u64).wrapping_add(97280), (cx.fp as u64).wrapping_add(33280), &v213, 64);
				v238 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v240 = lda_u32(add64(v238, splat64(4u64 as u64)), v213);
				v242 = i743d7a89cf41bd3d(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v213, v223, mul_r(v236, v240), v79);
				sta_u32(add64(v216, cat_w(add_r(v218, mul_r(splat(4u32 as u32), v242)), R([vdupq_n_u32(0); 2]))), v213, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `probe_open`, called.
pub(super) unsafe fn i6496e71a61f922d9(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v13: R<2>;
	let mut v29: u32;
	let mut v41: i32;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: u64;
	let mut v53: u64;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v57: u64;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v73: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v96: R<2>;
	let mut v100: R<4>;
	let mut v101: u64;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v124: u64;
	let mut v126: R<4>;
	let mut v135: R<4>;
	let mut v136: i64;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v162: u32;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v178: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v191: R<4>;
	let mut v192: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v198: u64;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v229: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v231: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v269: R<4>;
	let mut v271: u64;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v288: R<4>;
	let mut v289: i64;
	let mut v290: R<4>;
	let mut v291: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: R<2>;
	let mut v299: R<4>;
	let mut v303: R<4>;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<4>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v523: bool;
	let mut v308: u64;
	let mut v310: R<4>;
	let mut v311: R<4>;
	let mut v313: R<4>;
	let mut v317: R<2>;
	let mut v319: R<4>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v354: bool;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v505: R<2>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v362: u32;
	let mut v363: R<4>;
	let mut v365: R<2>;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: u32;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v409: u32;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v417: R<4>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v425: u64;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: bool;
	let mut v401: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v446: R<2>;
	let mut v452: R<2>;
	let mut v455: R<2>;
	let mut v447: R<2>;
	let mut v448: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: bool;
	let mut v501: R<2>;
	let mut v485: u32;
	let mut v469: R<4>;
	let mut v462: R<4>;
	let mut v463: u32;
	let mut v470: R<4>;
	let mut v471: u32;
	let mut v472: R<4>;
	let mut v479: u32;
	let mut v483: R<2>;
	let mut v464: R<4>;
	let mut v465: i64;
	let mut v467: R<4>;
	let mut v491: u32;
	let mut v494: u32;
	v13 = k;
	v29 = 0u32;
	v41 = 0i32;
	v43 = fla((cx.fp as u64).wrapping_add(512), 80);
	v44 = fla((cx.fp as u64).wrapping_add(3072), 80);
	i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v13, a0, a1);
	v46 = fla((cx.fp as u64).wrapping_add(17408), 80);
	cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(17408), &v13, 80);
	cpyb((cx.fp as u64).wrapping_add(512), (cx.fp as u64).wrapping_add(3072), &v13, 80);
	v49 = a0.wrapping_add(184u64);
	{ let f = at((cx.fp as u64).wrapping_add(512), iota(0), 80); core::ptr::copy(f[first(&v13) & 7] as *const u8, (v49 as u64) as *mut u8, 80); }
	(((a0.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned((words2(a1)[last(&v13)] as u32));
	v53 = a0.wrapping_add(312u64);
	v54 = fla((cx.fp as u64).wrapping_add(564), 80);
	v55 = ld_u32(((cx.fp as u64).wrapping_add(564)) as *const u8, iota(0), 80);
	(((v53 as u64)) as *mut u32).write_unaligned((words2(v55)[last(&v13)] as u32));
	v57 = a0.wrapping_add(324u64);
	v58 = fla((cx.fp as u64).wrapping_add(556), 80);
	v59 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	(((v57 as u64)) as *mut u32).write_unaligned((words2(v59)[last(&v13)] as u32));
	v61 = a0.wrapping_add(328u64);
	v62 = fla((cx.fp as u64).wrapping_add(560), 80);
	v63 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	(((v61 as u64)) as *mut u32).write_unaligned((words2(v63)[last(&v13)] as u32));
	v65 = a0.wrapping_add(316u64);
	(((v65 as u64)) as *mut u32).write_unaligned(2u32);
	v67 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
	v68 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
	v69 = ceq_r(v67, v68);
	v70 = v69;
	v71 = bic_r(v13, v70);
	v72 = a0.wrapping_add(300u64);
	v73 = (((base_on(&v71, (v72 as u64)) as u64)) as *const u32).read_unaligned();
	v76 = orr_r(v69, splat(if ((v73 == 0u32)) { u32::MAX } else { 0 }));
	v77 = and_r(v13, v76);
	v78 = bic_r(v13, v77);
	v79 = any(&v78);
	if v79 {
		'b7: {
			v81 = fla((cx.fp as u64).wrapping_add(576), 80);
			v82 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(576)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
			v83 = v82;
			v84 = and_r(v78, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = a0.wrapping_add(280u64);
					v89 = (((v88 as u64)) as *const u64).read_unaligned();
					if ((((((v89.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v100 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
						v101 = (((v88 as u64)) as *const u64).read_unaligned();
						v109 = lda_u64(add64(v100, splat64(((648u32.wrapping_add(8u32.wrapping_mul(((((v101.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64)) as u64)), v84);
						v112 = v109;
						break 'b8;
					} else {
						v112 = splat64(0u64 as u64);
						break 'b8;
					}
				}
				v114 = eq64(v112, splat64(0u64 as u64));
				v115 = and_r(v84, v114);
				v116 = orr_r(v77, v115);
				v117 = bic_r(v84, v116);
				v118 = any(&v117);
				if v118 {
					v120 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v122 = lda_u32(add64(v120, splat64(632u64 as u64)), v117);
					(((v65 as u64)) as *mut u32).write_unaligned(3u32);
					v124 = a0.wrapping_add(344u64);
					v126 = v112;
					(((v124 as u64)) as *mut u64).write_unaligned((l64(mul64(shr64(add64(add64(v126, mul64(splat64(4u64 as u64), add64(cat_w(v122, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)))[last(&v117)] as u64));
					v135 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
					v136 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v117, a0, 0u32);
					v149 = lda_u32(add64(v135, add64(v112, cat_w(mul_r(splat(4u32 as u32), and_r(splat(((((((((((v136 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) as u32), v122)), R([vdupq_n_u32(0); 2])))), v117);
					(((v57 as u64)) as *mut u32).write_unaligned((words2(v149)[last(&v117)] as u32));
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
					v152 = orr_r(v116, v117);
					v96 = v152;
					break 'b7;
				} else {
					v96 = v116;
					break 'b7;
				}
			} else {
				v96 = v77;
				break 'b7;
			}
		}
		v97 = bic_r(v78, v96);
		v98 = any(&v97);
		if v98 {
			'b15: {
				v155 = ica8d474f4519b2bd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v97, a0, a1);
				v157 = ceq_r(v155, R([vdupq_n_u32(0); 2]));
				v158 = and_r(v97, v157);
				v159 = any(&v158);
				if v159 {
					v162 = (((v57 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v162);
					v164 = orr_r(v96, v158);
					v167 = v164;
					break 'b15;
				} else {
					v167 = v96;
					break 'b15;
				}
			}
			v168 = bic_r(v97, v167);
			v169 = any(&v168);
			if v169 {
				(v173, v174, v175) = (v168, splat(0u32 as u32), splat(v29 as u32));
				'l18: loop {
					'b23: {
						v176 = any(&v173);
						if v176 {
							'b24: {
								v178 = (((v72 as u64)) as *const u32).read_unaligned();
								v179 = clt_r(v174, splat(v178 as u32));
								v180 = v179;
								v181 = and_r(v173, v180);
								v182 = fla((cx.fp as u64).wrapping_add(568), 80);
								v183 = ld_u32(((cx.fp as u64).wrapping_add(568)) as *const u8, iota(0), 80);
								v185 = and_r(v179, clt_r(v174, v183));
								v186 = v185;
								v187 = and_r(v173, v186);
								v188 = any(&v187);
								if v188 {
									v191 = fla((cx.fp as u64).wrapping_add(536), 80);
									v192 = ld_u64(((cx.fp as u64).wrapping_add(536)) as *const u8, iota(0), 80);
									v195 = lda_u8(add64(v192, cat_w(v174, R([vdupq_n_u32(0); 2]))), v187);
									v196 = v195;
									v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v204 = bsl_r(v187, and_r((lo::<2, 4>(shrv64(splat64(v198 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v174), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v175);
									v206 = bsl_r(v187, ceq_r(v196, v204), v185);
									(v209, v210) = (v206, v204);
									break 'b24;
								} else {
									(v209, v210) = (v185, v175);
									break 'b24;
								}
							}
							v211 = v209;
							v212 = and_r(v173, v211);
							v213 = any(&v212);
							if v213 {
								v216 = bsl_r(v212, add_r(v174, splat(1u32 as u32)), v174);
								v217 = bic_r(v212, v167);
								(v173, v174, v175) = (v217, v216, v210);
								continue 'l18;
							} else {
								(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
								break 'b23;
							}
						} else {
							(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v168, splat(0u32 as u32), splat(v29 as u32), v167, splat(v29 as u32), splat(v29 as u32), splat(v41 as u32), splat(v29 as u32), splat(v29 as u32));
							break 'b23;
						}
					}
					'l23: loop {
						'b31: {
							v229 = any(&v220);
							if v229 {
								v235 = clt_r(v221, splat(2u32 as u32));
								v236 = v235;
								v237 = and_r(v220, v236);
								v238 = (((base_on(&v237, (v72 as u64)) as u64)) as *const u32).read_unaligned();
								v241 = and_r(v235, clt_r(v174, splat(v238 as u32)));
								v242 = and_r(v220, v241);
								v243 = any(&v242);
								if v243 {
									'b38: {
										v246 = ceq_r(v221, splat(1u32 as u32));
										v247 = v246;
										v248 = and_r(v242, v247);
										v249 = (((base_on(&v248, (v72 as u64)) as u64)) as *const u32).read_unaligned();
										v251 = and_r(v246, splat(if ((v249 == 1u32)) { u32::MAX } else { 0 }));
										v252 = v251;
										v253 = and_r(v242, v252);
										v254 = fla((cx.fp as u64).wrapping_add(544), 80);
										v255 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
										v257 = and_r(v251, ne64(v255, splat64(0u64 as u64)));
										v258 = v257;
										v259 = and_r(v242, v258);
										v260 = fla((cx.fp as u64).wrapping_add(552), 80);
										v261 = ld_u32(((cx.fp as u64).wrapping_add(552)) as *const u8, iota(0), 80);
										v264 = and_r(v257, cne_r(v261, splat(2u32 as u32)));
										v265 = and_r(v242, v264);
										v266 = any(&v265);
										if v266 {
											v269 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
											v271 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v275 = bsl_r(v265, splat(((((v271.wrapping_shr(0u64 as u32) as u32)) & 15u32)) as u32), v222);
											v276 = ia73a35286770cc65(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v265, v269, v275);
											v278 = ne64(v276, splat64(0u64 as u64));
											v279 = and_r(v265, v278);
											v280 = any(&v279);
											if v280 {
												'b46: {
													v288 = fla((cx.fp as u64).wrapping_add(6400), 8);
													v289 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, a0, 0u32);
													v290 = fla((cx.fp as u64).wrapping_add(6656), 8);
													v291 = (l64(v276)[first(&v279) & 7] as u64);
													v293 = eq64(v276, splat64(v291 as u64));
													v294 = bic_r(v279, v293);
													v295 = any(&v294);
													if v295 {
														i56a7c04d185a32db(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v276, splat64(v289 as u64));
														v299 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													} else {
														i903bf9093b364dd2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v279, v291, v289);
														v303 = fla((cx.fp as u64).wrapping_add(10240), 8);
														cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(10240), &v279, 8);
														break 'b46;
													}
												}
												cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(6656), &v279, 8);
												(((v65 as u64)) as *mut u32).write_unaligned(5u32);
												v308 = a0.wrapping_add(336u64);
												v310 = add64(v276, splat64(136u64 as u64));
												v311 = ld_u64(((cx.fp as u64).wrapping_add(544)) as *const u8, iota(0), 80);
												v313 = sub64(v310, v311);
												(((v308 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(({ let w0 = l64(v313); let w1 = l64(splat64((1i64 as i64) as u64)); r64(core::array::from_fn(|j| ((((w0[j] as i64)) / ((w1[j] as i64))) as u64))) }))))[last(&v279)] as u32));
												v317 = ld_u32(((cx.fp as u64).wrapping_add(6400)) as *const u8, iota(0), 8);
												(((v57 as u64)) as *mut u32).write_unaligned((words2(v317)[last(&v279)] as u32));
												v319 = fla((cx.fp as u64).wrapping_add(6404), 8);
												v320 = ld_u32(((cx.fp as u64).wrapping_add(6404)) as *const u8, iota(0), 8);
												(((v61 as u64)) as *mut u32).write_unaligned((words2(v320)[last(&v279)] as u32));
												v322 = orr_r(v223, v279);
												(v283, v284) = (v322, v275);
												break 'b38;
											} else {
												(v283, v284) = (v223, v275);
												break 'b38;
											}
										} else {
											(v283, v284) = (v223, v222);
											break 'b38;
										}
									}
									'b48: {
										v285 = bic_r(v242, v283);
										v286 = any(&v285);
										if v286 {
											v324 = fla((cx.fp as u64).wrapping_add(8704), 80);
											cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(512), &v285, 80);
											v326 = fla((cx.fp as u64).wrapping_add(8768), 80);
											v327 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(8768)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
											v328 = v327;
											v329 = and_r(v285, v328);
											v330 = bic_r(v285, v328);
											v331 = bsl_r(v329, splat(0u32 as u32), v224);
											v332 = ld_u64(((cx.fp as u64).wrapping_add(8704)) as *const u8, iota(0), 80);
											v334 = lda_u32(add64(v332, splat64(36u64 as u64)), v330);
											v335 = bsl_r(v330, v334, v331);
											v336 = bsl_r(v285, v335, v225);
											(v348, v349, v350, v351, v352, v353) = (v285, splat(0u32 as u32), v226, v227, v228, v283);
											'l47: loop {
												v354 = any(&v348);
												if v354 {
													v357 = clt_r(v349, v336);
													v358 = and_r(v348, v357);
													v359 = any(&v358);
													if v359 {
														v362 = (words2(v349)[first(&v358) & 7] as u32);
														v363 = i7dbed13d3bc99bc2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v358, v43, v362);
														v365 = lda_u32(add64(v363, splat64(0u64 as u64)), v358);
														v367 = lda_u32(add64(v363, splat64(4u64 as u64)), v358);
														v369 = ceq_r(v221, splat(0u32 as u32));
														v370 = and_r(v358, v369);
														v371 = bic_r(v358, v369);
														v372 = ceq_r(v367, splat(2u32 as u32));
														v373 = v372;
														v374 = and_r(v370, v373);
														v375 = (((base_on(&v374, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v379 = bsl_r(v370, and_r(and_r(v372, cge_r(v365, splat(v375 as u32))), splat(1)), v350);
														v380 = ceq_r(v367, splat(0u32 as u32));
														v381 = v380;
														v382 = and_r(v371, v381);
														v383 = (((base_on(&v382, (v72 as u64)) as u64)) as *const u32).read_unaligned();
														v387 = bsl_r(v371, and_r(and_r(v380, ceq_r(v365, splat(v383 as u32))), splat(1)), v379);
														v388 = cne_r(v387, R([vdupq_n_u32(0); 2]));
														(v391, v392, v393, v394, v395) = (v358, splat(0u32 as u32), v388, v351, v352);
														'l60: loop {
															'b65: {
																v396 = any(&v391);
																if v396 {
																	v409 = (((v72 as u64)) as *const u32).read_unaligned();
																	v412 = and_r(clt_r(v392, splat(v409 as u32)), v393);
																	v413 = and_r(v391, v412);
																	v414 = any(&v413);
																	if v414 {
																		v417 = add64(v363, splat64(8u64 as u64));
																		v421 = lda_u16(add64(v417, cat_w(mul_r(splat(2u32 as u32), v392), R([vdupq_n_u32(0); 2]))), v413);
																		v423 = bsl_r(v413, v421, v394);
																		v425 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
																		v431 = bsl_r(v413, and_r((lo::<2, 4>(shrv64(splat64(v425 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v392), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32)), v395);
																		v433 = bsl_r(v413, ceq_r(v423, v431), v393);
																		v434 = bic_r(v413, v353);
																		v435 = any(&v434);
																		if v435 {
																			v439 = bsl_r(v434, add_r(v392, splat(1u32 as u32)), v392);
																			(v391, v392, v393, v394, v395) = (v434, v439, v433, v423, v431);
																			continue 'l60;
																		} else {
																			(v398, v399, v400) = (v433, v423, v431);
																			break 'b65;
																		}
																	} else {
																		(v398, v399, v400) = (v393, v394, v395);
																		break 'b65;
																	}
																} else {
																	(v398, v399, v400) = (v393, v394, v395);
																	break 'b65;
																}
															}
															'b72: {
																v401 = bic_r(v358, v353);
																v403 = ceq_r(v398, R([vdupq_n_u32(0); 2]));
																v404 = and_r(v401, v403);
																v405 = bic_r(v401, v404);
																v406 = bic_r(v405, v353);
																v407 = any(&v406);
																if v407 {
																	'b73: {
																		v442 = and_r(v406, v369);
																		v443 = any(&v442);
																		if v443 {
																			(((v65 as u64)) as *mut u32).write_unaligned(4u32);
																			i3538b2cd1dbd39cb(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v442, splat64(a0 as u64), v363);
																			v452 = orr_r(v353, v442);
																			v455 = v452;
																			break 'b73;
																		} else {
																			v455 = v353;
																			break 'b73;
																		}
																	}
																	v456 = bic_r(v406, v404);
																	v457 = bic_r(v456, v455);
																	v458 = any(&v457);
																	if v458 {
																		'b82: {
																			if v458 {
																				v485 = (((v72 as u64)) as *const u32).read_unaligned();
																				if ((0u32 < v485)) {
																					(v462, v463) = (splat64(2611923443488327891u64 as u64), 0u32);
																					'l83: loop {
																						v464 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																						v465 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, a0, v463);
																						v467 = i50267f9a89df11ee(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v464, 0u32, v462, splat64(((v465 as u64)) as u64));
																						if v458 {
																							v491 = v463.wrapping_add(1u32);
																							if v458 {
																								v494 = (((v72 as u64)) as *const u32).read_unaligned();
																								if ((v491 < v494)) {
																									(v462, v463) = (v467, v491);
																									continue 'l83;
																								} else {
																									v469 = v467;
																									break 'b82;
																								}
																							} else {
																								v469 = v467;
																								break 'b82;
																							}
																						} else {
																							v469 = v467;
																							break 'b82;
																						}
																					}
																				} else {
																					v469 = splat64(2611923443488327891u64 as u64);
																					break 'b82;
																				}
																			} else {
																				v469 = splat64(2611923443488327891u64 as u64);
																				break 'b82;
																			}
																		}
																		v470 = ld_u64(((cx.fp as u64).wrapping_add(512)) as *const u8, iota(0), 80);
																		v471 = (words2(v349)[first(&v457) & 7] as u32);
																		v472 = idb00dafe7dd0e91e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v457, v470, 0u32, v471, v469);
																		(((v65 as u64)) as *mut u32).write_unaligned(1u32);
																		(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v349)[last(&v457)] as u32));
																		(((v57 as u64)) as *mut u32).write_unaligned((words2((lo::<2, 4>(shr64(v472, (32u64 as u32) % 64))))[last(&v457)] as u32));
																		v479 = (((v57 as u64)) as *const u32).read_unaligned();
																		(((v61 as u64)) as *mut u32).write_unaligned((words2(add_r(splat(v479 as u32), (lo::<2, 4>(v472))))[last(&v457)] as u32));
																		v483 = orr_r(v455, v457);
																		v446 = v483;
																		break 'b72;
																	} else {
																		v446 = v455;
																		break 'b72;
																	}
																} else {
																	v446 = v353;
																	break 'b72;
																}
															}
															v447 = bic_r(v358, v446);
															v448 = any(&v447);
															if v448 {
																v501 = bsl_r(v447, add_r(v349, splat(1u32 as u32)), v349);
																(v348, v349, v350, v351, v352, v353) = (v447, v501, v387, v399, v400, v446);
																continue 'l47;
															} else {
																(v339, v340, v341, v342, v343, v344) = (v446, v335, v336, v387, v399, v400);
																break 'b48;
															}
														}
													} else {
														(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
														break 'b48;
													}
												} else {
													(v339, v340, v341, v342, v343, v344) = (v353, v335, v336, v350, v351, v352);
													break 'b48;
												}
											}
										} else {
											(v339, v340, v341, v342, v343, v344) = (v283, v224, v225, v226, v227, v228);
											break 'b48;
										}
									}
									v345 = bic_r(v242, v339);
									v346 = any(&v345);
									if v346 {
										v505 = bsl_r(v345, add_r(v221, splat(1u32 as u32)), v221);
										(v220, v221, v222, v223, v224, v225, v226, v227, v228) = (v345, v505, v284, v339, v340, v341, v342, v343, v344);
										continue 'l23;
									} else {
										v231 = v339;
										break 'b31;
									}
								} else {
									v231 = v223;
									break 'b31;
								}
							} else {
								v231 = v223;
								break 'b31;
							}
						}
						v232 = bic_r(v168, v231);
						v233 = any(&v232);
						if v233 {
							v509 = ceq_r(v174, splat(0u32 as u32));
							v510 = and_r(v232, v509);
							v511 = orr_r(v231, v510);
							v512 = bic_r(v232, v511);
							v513 = any(&v512);
							if v513 {
								v516 = ld_u32(((cx.fp as u64).wrapping_add(556)) as *const u8, iota(0), 80);
								v517 = ld_u32(((cx.fp as u64).wrapping_add(560)) as *const u8, iota(0), 80);
								(v520, v521, v522) = (v512, v516, v517);
								'l45: loop {
									'b57: {
										v523 = any(&v520);
										if v523 {
											v531 = clt_r(v521, v522);
											v532 = and_r(v520, v531);
											v533 = any(&v532);
											if v533 {
												v537 = R(core::array::from_fn(|r| vshlq_u32(add_r(v521, v522).0[r], vdupq_n_s32(-1))));
												v538 = i664518dfdcce2540(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v532, splat64(a0 as u64), v43, v537, v174);
												v540 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v538.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v541 = and_r(v532, v540);
												v542 = bic_r(v532, v540);
												v544 = bsl_r(v541, add_r(v537, splat(1u32 as u32)), v521);
												v545 = bsl_r(v542, v537, v522);
												v546 = bic_r(v532, v511);
												(v520, v521, v522) = (v546, v544, v545);
												continue 'l45;
											} else {
												break 'b57;
											}
										} else {
											break 'b57;
										}
									}
									(((v65 as u64)) as *mut u32).write_unaligned(0u32);
									(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v174)[last(&v512)] as u32));
									(((v57 as u64)) as *mut u32).write_unaligned((words2(v521)[last(&v512)] as u32));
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

/// `k0_args`, called.
pub(super) unsafe fn i64c1d4a8c31bc678(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v48: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v74: i64;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	'b4: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v11 = 0u32;
		v17 = (l64(a0)[first(&v0) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = (l64(a1)[first(&v0) & 7] as u64);
		v23 = eq64(a1, splat64(v21 as u64));
		v24 = bic_r(v0, v23);
		v25 = orr_r(v20, v24);
		v26 = (l64(a5)[first(&v0) & 7] as u64);
		v28 = eq64(a5, splat64(v26 as u64));
		v29 = bic_r(v0, v28);
		v30 = orr_r(v25, v29);
		v31 = any(&v30);
		if v31 {
			v33 = add64(a0, splat64(8u64 as u64));
			v34 = lda_u64(v33, v0);
			v35 = add64(a0, splat64(32u64 as u64));
			v36 = lda_u64(v33, v0);
			v37 = i0a2cd4c5ec659fee(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, v34, v35, v36, a4);
			(v43, v44, v45, v46, v47) = (v0, v37, v7, splat((0i64 as i32) as u32), splat(v11 as u32));
			'l3: loop {
				'b9: {
					v48 = any(&v43);
					if v48 {
						v56 = cne_r(v44, splat(4294967295u32 as u32));
						v57 = and_r(v43, v56);
						v58 = any(&v57);
						if v58 {
							'b12: {
								v61 = i08c4f15d1d2e9b43(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v57, a0, v44);
								v63 = ceq_r(v61, R([vdupq_n_u32(0); 2]));
								v64 = and_r(v57, v63);
								v65 = bic_r(v57, v64);
								v66 = bic_r(v65, v45);
								v67 = any(&v66);
								if v67 {
									v71 = lda_u64(add64(a0, splat64(168u64 as u64)), v66);
									v72 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v73 = sx64(a3);
									v74 = ((-1i64 as i32) as i64);
									v76 = bsl_r(v66, add_r(v46, splat((1i64 as i32) as u32)), v46);
									v77 = sx64(v46);
									i80e2534fc8fa6bb9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a1, 2u32, v71, v72, v73, v74, v77, cat_w(v44, R([vdupq_n_u32(0); 2])));
									v80 = i512e64e094119286(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v66, a0, a1, v44, a5);
									v82 = cne_r(v80, splat(4294967295u32 as u32));
									v83 = and_r(v66, v82);
									v84 = bsl_r(v83, v80, v47);
									v85 = orr_r(v45, v83);
									(v88, v89, v90) = (v85, v76, v84);
									break 'b12;
								} else {
									(v88, v89, v90) = (v45, v46, v47);
									break 'b12;
								}
							}
							v91 = bic_r(v57, v88);
							v92 = any(&v91);
							if v92 {
								v94 = ide92902c6c4f372d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v91, a0, a4, v44);
								v95 = bsl_r(v91, v94, v44);
								(v43, v44, v45, v46, v47) = (v91, v95, v88, v89, v90);
								continue 'l3;
							} else {
								(v50, v51) = (v88, v90);
								break 'b9;
							}
						} else {
							(v50, v51) = (v45, v47);
							break 'b9;
						}
					} else {
						(v50, v51) = (v45, v47);
						break 'b9;
					}
				}
				v52 = bic_r(v0, v50);
				v53 = bsl_r(v52, splat(4294967295u32 as u32), v51);
				v41 = v53;
				break 'b4;
			}
		} else {
			v39 = ib2ba877f08f066ba(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v17, v21, a2, a3, a4, v26);
			v41 = v39;
			break 'b4;
		}
	}
	return v41;
}

/// `k0_walk`, called.
pub(super) unsafe fn i64d70dbd6632f35f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v65: R<2>;
	let mut v73: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v158: u64;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v172: i64;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v181: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: bool;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v248: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v277: i64;
	let mut v278: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v288: bool;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v316: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v376: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v350: i64;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v389: i64;
	let mut v390: R<4>;
	let mut v391: i64;
	let mut v393: i64;
	let mut v394: R<4>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: u32;
	let mut v418: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v435: i64;
	let mut v436: R<4>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v453: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = i62817cf10fd003df(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		if ((((v46 & 65535u32)) != 21u32)) {
			(((a3 as u64)) as *mut u32).write_unaligned(a2);
			(v53, v54, v55) = (v6, v1, 4u32);
			break 'b3;
		} else {
			(v53, v54, v55) = (v1, v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v56 = any(&v53);
		if v56 {
			v58 = a0.wrapping_add(8u64);
			v59 = (((v58 as u64)) as *const u64).read_unaligned();
			v60 = a0.wrapping_add(32u64);
			v61 = (((v58 as u64)) as *const u64).read_unaligned();
			v62 = i7caff1996d8e4284(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = i62ca4d62ae853976(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
							v93 = bsl_r(v85, R(core::array::from_fn(|r| vshlq_u32(and_r(v89, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v69);
							v95 = ceq_r(v93, splat(26u32 as u32));
							v96 = and_r(v85, v95);
							v98 = ceq_r(v70, splat(0u32 as u32));
							v99 = and_r(v96, v98);
							v100 = bic_r(v96, v98);
							v102 = bsl_r(v100, v72, bsl_r(v99, v68, v71));
							v103 = bsl_r(v96, v102, v72);
							v105 = bsl_r(v96, add_r(v70, splat(1u32 as u32)), v70);
							v106 = bic_r(v85, v54);
							v107 = any(&v106);
							if v107 {
								v110 = i951ad4b6eed708bd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
								v111 = bsl_r(v106, v110, v68);
								(v67, v68, v69, v70, v71, v72) = (v106, v111, v93, v105, v102, v103);
								continue 'l6;
							} else {
								(v75, v76) = (v105, v103);
								break 'b12;
							}
						} else {
							(v75, v76) = (v70, v72);
							break 'b12;
						}
					} else {
						(v75, v76) = (v70, v72);
						break 'b12;
					}
				}
				'b17: {
					v77 = bic_r(v53, v54);
					v79 = cne_r(v75, splat(1u32 as u32));
					v80 = and_r(v77, v79);
					v81 = any(&v80);
					if v81 {
						(((a3 as u64)) as *mut u32).write_unaligned(a2);
						v115 = bsl_r(v80, splat(5u32 as u32), splat(v55 as u32));
						v116 = orr_r(v54, v80);
						(v119, v120) = (v116, v115);
						break 'b17;
					} else {
						(v119, v120) = (v54, splat(v55 as u32));
						break 'b17;
					}
				}
				v121 = bic_r(v77, v119);
				v122 = any(&v121);
				if v122 {
					'b22: {
						v124 = i2df99613bb5a6aed(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v121, a0, v76, 29u32);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v121, v126);
						v128 = any(&v127);
						if v128 {
							(((a3 as u64)) as *mut u32).write_unaligned((words2(v76)[last(&v127)] as u32));
							v132 = bsl_r(v127, splat(6u32 as u32), v120);
							v133 = orr_r(v119, v127);
							(v136, v137) = (v133, v132);
							break 'b22;
						} else {
							(v136, v137) = (v119, v120);
							break 'b22;
						}
					}
					v138 = bic_r(v121, v136);
					v139 = any(&v138);
					if v139 {
						'b27: {
							v141 = ie166b55bb0c22411(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v138, a0, a2, 28u32);
							v143 = cne_r(v141, splat(4294967295u32 as u32));
							v144 = and_r(v138, v143);
							v145 = any(&v144);
							if v145 {
								(((a3 as u64)) as *mut u32).write_unaligned(a2);
								v149 = bsl_r(v144, splat(7u32 as u32), v137);
								v150 = orr_r(v136, v144);
								(v153, v154) = (v150, v149);
								break 'b27;
							} else {
								(v153, v154) = (v136, v137);
								break 'b27;
							}
						}
						v155 = bic_r(v138, v153);
						v156 = any(&v155);
						if v156 {
							v158 = (cx.fp as u64).wrapping_add(1792);
							v159 = i135c5d37c62ad82a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v155, a0, v76, v158, a3);
							v161 = cne_r(v159, splat(4294967295u32 as u32));
							v162 = and_r(v155, v161);
							v163 = bsl_r(v162, v159, v154);
							v164 = orr_r(v153, v162);
							v165 = bic_r(v155, v164);
							v166 = any(&v165);
							if v166 {
								'b34: {
									v169 = a0.wrapping_add(168u64);
									v170 = (((v169 as u64)) as *const i64).read_unaligned();
									v171 = (a2 as i64);
									v172 = (((v158 as u64)) as *const i64).read_unaligned();
									i85dc4cf0dfd209ca(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a1, 0u32, splat64(v170 as u64), splat64(v171 as u64), splat64(v172 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v174 = i2df99613bb5a6aed(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a0, v76, 30u32);
									v176 = cne_r(v174, splat(4294967295u32 as u32));
									v177 = and_r(v165, v176);
									v178 = any(&v177);
									if v178 {
										v181 = iec616e35a8d55bab(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v177, a0, a1, a2, (-1i64 as i32), v174, a3);
										v183 = cne_r(v181, splat(4294967295u32 as u32));
										v184 = and_r(v177, v183);
										v185 = bsl_r(v184, v181, v163);
										v186 = orr_r(v164, v184);
										(v189, v190) = (v186, v185);
										break 'b34;
									} else {
										(v189, v190) = (v164, v163);
										break 'b34;
									}
								}
								v191 = bic_r(v165, v189);
								v192 = any(&v191);
								if v192 {
									v194 = ie166b55bb0c22411(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, a2, 27u32);
									v196 = ceq_r(v194, splat(4294967295u32 as u32));
									v197 = and_r(v191, v196);
									v198 = bsl_r(v197, splat(4294967295u32 as u32), v190);
									v199 = orr_r(v189, v197);
									v200 = bic_r(v191, v199);
									v201 = any(&v200);
									if v201 {
										'b41: {
											v204 = i62ca4d62ae853976(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v194);
											v207 = cne_r(and_r(v204, splat(65535u32 as u32)), splat(23u32 as u32));
											v208 = and_r(v200, v207);
											v209 = any(&v208);
											if v209 {
												(((a3 as u64)) as *mut u32).write_unaligned((words2(v194)[last(&v208)] as u32));
												v213 = bsl_r(v208, splat(8u32 as u32), v198);
												v214 = orr_r(v199, v208);
												(v217, v218) = (v214, v213);
												break 'b41;
											} else {
												(v217, v218) = (v199, v198);
												break 'b41;
											}
										}
										v219 = bic_r(v200, v217);
										v220 = any(&v219);
										if v220 {
											v222 = (((v58 as u64)) as *const u64).read_unaligned();
											v223 = (((v58 as u64)) as *const u64).read_unaligned();
											v224 = i7caff1996d8e4284(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v219, v222, v60, v223, v194);
											(v227, v228, v229, v230, v231, v232, v233, v234) = (v219, v224, v217, splat(v8 as u32), splat((0i64 as i32) as u32), v218, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v235 = any(&v227);
													if v235 {
														v243 = cne_r(v228, splat(4294967295u32 as u32));
														v244 = and_r(v227, v243);
														v245 = any(&v244);
														if v245 {
															'b54: {
																v248 = i9fa45bd6a141822a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v244, a0, v228);
																v250 = ceq_r(v248, R([vdupq_n_u32(0); 2]));
																v251 = and_r(v244, v250);
																v252 = bic_r(v244, v251);
																v253 = bic_r(v252, v229);
																v254 = any(&v253);
																if v254 {
																	'b55: {
																		v257 = i62ca4d62ae853976(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v253, a0, v228);
																		v259 = bsl_r(v253, and_r(v257, splat(65535u32 as u32)), v230);
																		v261 = ceq_r(v259, splat(25u32 as u32));
																		v262 = and_r(v253, v261);
																		v263 = bic_r(v253, v261);
																		v264 = any(&v262);
																		if v264 {
																			v277 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v278 = i0a59a910d40f05da(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v262, a0, a1, a2, v231, v277, v228, a3);
																			v280 = cne_r(v278, splat(4294967295u32 as u32));
																			v281 = and_r(v262, v280);
																			v282 = bsl_r(v281, v278, v232);
																			v283 = orr_r(v229, v281);
																			(v286, v287) = (v282, v283);
																			break 'b55;
																		} else {
																			(v286, v287) = (v232, v229);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v288 = any(&v263);
																		if v288 {
																			'b65: {
																				v291 = ceq_r(v259, splat(26u32 as u32));
																				v292 = and_r(v263, v291);
																				v293 = bic_r(v263, v291);
																				v294 = any(&v292);
																				if v294 {
																					'b66: {
																						v306 = i2df99613bb5a6aed(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v292, a0, v228, 33u32);
																						v308 = ceq_r(v306, splat(4294967295u32 as u32));
																						v309 = and_r(v292, v308);
																						v310 = any(&v309);
																						if v310 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v309)] as u32));
																							v319 = bsl_r(v309, splat(9u32 as u32), v286);
																							v320 = orr_r(v287, v309);
																							(v323, v324) = (v320, v319);
																							break 'b66;
																						} else {
																							(v323, v324) = (v287, v286);
																							break 'b66;
																						}
																					}
																					v325 = bic_r(v292, v251);
																					v326 = bic_r(v325, v323);
																					v327 = any(&v326);
																					if v327 {
																						'b78: {
																							v329 = i62ca4d62ae853976(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v326, a0, v306);
																							v331 = bsl_r(v326, and_r(v329, splat(65535u32 as u32)), v233);
																							v333 = cne_r(v331, splat(25u32 as u32));
																							v334 = and_r(v326, v333);
																							v335 = any(&v334);
																							if v335 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v306)[last(&v334)] as u32));
																								v339 = bsl_r(v334, splat(10u32 as u32), v324);
																								v340 = orr_r(v323, v334);
																								(v343, v344) = (v340, v339);
																								break 'b78;
																							} else {
																								(v343, v344) = (v323, v324);
																								break 'b78;
																							}
																						}
																						v345 = bic_r(v326, v251);
																						v346 = bic_r(v345, v343);
																						v347 = any(&v346);
																						if v347 {
																							v350 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																							v351 = i0a59a910d40f05da(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v346, a0, a1, a2, v231, v350, v306, a3);
																							v353 = cne_r(v351, splat(4294967295u32 as u32));
																							v354 = and_r(v346, v353);
																							v355 = bsl_r(v354, v351, v344);
																							v356 = orr_r(v343, v354);
																							(v313, v314, v315) = (v355, v356, v331);
																							break 'b65;
																						} else {
																							(v313, v314, v315) = (v344, v343, v331);
																							break 'b65;
																						}
																					} else {
																						(v313, v314, v315) = (v324, v323, v233);
																						break 'b65;
																					}
																				} else {
																					(v313, v314, v315) = (v286, v287, v233);
																					break 'b65;
																				}
																			}
																			v316 = any(&v293);
																			if v316 {
																				'b77: {
																					v360 = ceq_r(v259, splat(27u32 as u32));
																					v361 = and_r(v293, v360);
																					v362 = bic_r(v293, v360);
																					v363 = any(&v361);
																					if v363 {
																						'b79: {
																							v366 = i2df99613bb5a6aed(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v361, a0, v228, 35u32);
																							v368 = ceq_r(v366, splat(4294967295u32 as u32));
																							v369 = and_r(v361, v368);
																							v370 = any(&v369);
																							if v370 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v369)] as u32));
																								v379 = bsl_r(v369, splat(11u32 as u32), v313);
																								v380 = orr_r(v314, v369);
																								(v383, v384) = (v380, v379);
																								break 'b79;
																							} else {
																								(v383, v384) = (v314, v313);
																								break 'b79;
																							}
																						}
																						v385 = bic_r(v361, v251);
																						v386 = bic_r(v385, v383);
																						v387 = any(&v386);
																						if v387 {
																							v389 = (((v169 as u64)) as *const i64).read_unaligned();
																							v390 = sx64(v231);
																							v391 = ((-1i64 as i32) as i64);
																							v393 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																							v394 = i51a46d360c94e271(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a0, v366);
																							i0dd70d0af6e1922b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a1, 1u32, v389, v171, v390, v391, v393, v394);
																							(v398, v399, v400, v401, v402) = (v386, splat(0u32 as u32), v234, v384, v383);
																							'l86: loop {
																								v403 = any(&v398);
																								if v403 {
																									v406 = clt_r(v399, splat(2u32 as u32));
																									v407 = and_r(v398, v406);
																									v408 = any(&v407);
																									if v408 {
																										'b93: {
																											v412 = ceq_r(v399, splat(0u32 as u32));
																											v413 = and_r(v407, v412);
																											v414 = bic_r(v407, v412);
																											v416 = bsl_r(v414, splat(36u32 as u32), bsl_r(v413, splat(34u32 as u32), v400));
																											v417 = (words2(v416)[first(&v407) & 7] as u32);
																											v418 = i2df99613bb5a6aed(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, a0, v228, v417);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v407, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v421)] as u32));
																												v426 = bsl_r(v421, splat(12u32 as u32), v401);
																												v427 = orr_r(v402, v421);
																												(v430, v431) = (v427, v426);
																												break 'b93;
																											} else {
																												(v430, v431) = (v402, v401);
																												break 'b93;
																											}
																										}
																										'b96: {
																											v432 = bic_r(v407, v430);
																											v433 = any(&v432);
																											if v433 {
																												v435 = (((v169 as u64)) as *const i64).read_unaligned();
																												v436 = cat_w(v399, R([vdupq_n_u32(0); 2]));
																												ia034a178f342e104(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a1, 2u32, v435, v171, v390, v391, v436, cat_w(v418, R([vdupq_n_u32(0); 2])));
																												v439 = iff6672d1a436534b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a0, a1, v418, a3);
																												v441 = cne_r(v439, splat(4294967295u32 as u32));
																												v442 = and_r(v432, v441);
																												v443 = bsl_r(v442, v439, v431);
																												v444 = orr_r(v430, v442);
																												(v447, v448) = (v444, v443);
																												break 'b96;
																											} else {
																												(v447, v448) = (v430, v431);
																												break 'b96;
																											}
																										}
																										v449 = bic_r(v407, v447);
																										v450 = any(&v449);
																										if v450 {
																											v453 = bsl_r(v449, add_r(v399, splat(1u32 as u32)), v399);
																											(v398, v399, v400, v401, v402) = (v449, v453, v416, v448, v447);
																											continue 'l86;
																										} else {
																											(v373, v374, v375) = (v448, v447, v416);
																											break 'b77;
																										}
																									} else {
																										(v373, v374, v375) = (v401, v402, v400);
																										break 'b77;
																									}
																								} else {
																									(v373, v374, v375) = (v401, v402, v400);
																									break 'b77;
																								}
																							}
																						} else {
																							(v373, v374, v375) = (v384, v383, v234);
																							break 'b77;
																						}
																					} else {
																						(v373, v374, v375) = (v313, v314, v234);
																						break 'b77;
																					}
																				}
																				v376 = any(&v362);
																				if v376 {
																					(((a3 as u64)) as *mut u32).write_unaligned((words2(v228)[last(&v362)] as u32));
																					v457 = bsl_r(v362, splat(13u32 as u32), v373);
																					v458 = orr_r(v374, v362);
																					(v297, v298, v299, v300) = (v458, v457, v315, v375);
																					break 'b62;
																				} else {
																					(v297, v298, v299, v300) = (v374, v373, v315, v375);
																					break 'b62;
																				}
																			} else {
																				(v297, v298, v299, v300) = (v314, v313, v315, v234);
																				break 'b62;
																			}
																		} else {
																			(v297, v298, v299, v300) = (v287, v286, v233, v234);
																			break 'b62;
																		}
																	}
																	v301 = bic_r(v253, v251);
																	v302 = bic_r(v301, v297);
																	v304 = bsl_r(v302, add_r(v231, splat((1i64 as i32) as u32)), v231);
																	(v267, v268, v269, v270, v271, v272) = (v297, v259, v304, v298, v299, v300);
																	break 'b54;
																} else {
																	(v267, v268, v269, v270, v271, v272) = (v229, v230, v231, v232, v233, v234);
																	break 'b54;
																}
															}
															v273 = bic_r(v244, v267);
															v274 = any(&v273);
															if v274 {
																v461 = i392491967a0cc76c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v273, a0, v194, v228);
																v462 = bsl_r(v273, v461, v228);
																(v227, v228, v229, v230, v231, v232, v233, v234) = (v273, v462, v267, v268, v269, v270, v271, v272);
																continue 'l44;
															} else {
																(v237, v238) = (v267, v270);
																break 'b49;
															}
														} else {
															(v237, v238) = (v229, v232);
															break 'b49;
														}
													} else {
														(v237, v238) = (v229, v232);
														break 'b49;
													}
												}
												v239 = bic_r(v219, v237);
												v240 = bsl_r(v239, splat(4294967295u32 as u32), v238);
												v65 = v240;
												break 'b7;
											}
										} else {
											v65 = v218;
											break 'b7;
										}
									} else {
										v65 = v198;
										break 'b7;
									}
								} else {
									v65 = v190;
									break 'b7;
								}
							} else {
								v65 = v163;
								break 'b7;
							}
						} else {
							v65 = v154;
							break 'b7;
						}
					} else {
						v65 = v137;
						break 'b7;
					}
				} else {
					v65 = v120;
					break 'b7;
				}
			}
		} else {
			v65 = splat(v55 as u32);
			break 'b7;
		}
	}
	return v65;
}

/// `pcol_whole`, called.
pub(super) unsafe fn i64e39209107062ef(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: R<4>;
	let mut v23: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v21: R<4>;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = i0e9ed240d766e15b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = v10;
			v15 = (v8 as u64);
			v16 = shl64(v14, (v15 as u32) % 64);
			v18 = i0e9ed240d766e15b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v3, a0.wrapping_add(72u64), a1);
			v21 = orr_r(v16, v18);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_semi_count_items`'s chunk of every lane.
pub(super) unsafe fn i653af637c9d679b9(cx: Cx) {
	let mut v1: R<2>;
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
	let mut v64: R<2>;
	let mut v54: u32;
	let mut v59: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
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
	i33333c0beb39d348(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ch_arg`, called.
pub(super) unsafe fn i653ef732ea760493(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: R<2>;
	let mut v17: i64;
	let mut v19: u32;
	let mut v31: R<2>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v67: R<2>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = 0i64;
		v19 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v19 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v23 = fla((cx.fp as u64).wrapping_add(7936), 352);
			v24 = fla((cx.fp as u64).wrapping_add(19200), 352);
			i6f676b13c71b1f9a(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, a0, v19, 0u32, a1, 1u32, a2);
			v26 = fla((cx.fp as u64).wrapping_add(60928), 352);
			cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(60928), &v0, 352);
			cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(19200), &v0, 352);
			v29 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v0, v23);
			(v33, v34, v35, v36, v37, v38, v39, v40) = (v0, v29, splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat64(v17 as u64), splat(v9 as u32), v10);
			'l4: loop {
				'b9: {
					v41 = any(&v33);
					if v41 {
						v49 = cne_r(v34, splat(4294967295u32 as u32));
						v50 = and_r(v33, v49);
						v51 = any(&v50);
						if v51 {
							'b12: {
								v54 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v19, v34);
								v55 = fla((cx.fp as u64).wrapping_add(37632), 80);
								i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, a0, v54);
								v57 = fla((cx.fp as u64).wrapping_add(49664), 80);
								cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v50, 80);
								v59 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v50, v55, v34, splat(2u32 as u32));
								v60 = bsl_w(v50, v59, v35);
								v61 = eq64(v60, a3);
								v62 = v61;
								v63 = and_r(v50, v62);
								v64 = any(&v63);
								if v64 {
									v67 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v19, v34);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, a0, v67);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v63, 80);
									v70 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v63, v55, v34, splat(3u32 as u32));
									v71 = bsl_w(v63, v70, v36);
									v73 = bsl_r(v63, eq64(v71, a4), v61);
									(v76, v77) = (v73, v71);
									break 'b12;
								} else {
									(v76, v77) = (v61, v36);
									break 'b12;
								}
							}
							'b15: {
								v78 = v76;
								v79 = and_r(v50, v78);
								v80 = any(&v79);
								if v80 {
									v82 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v19, v34);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, a0, v82);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v79, 80);
									v85 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v79, v55, v34, splat(4u32 as u32));
									v86 = bsl_w(v79, v85, v37);
									v89 = bsl_r(v79, eq64(v86, splat64(((a5 as i64)) as u64)), v76);
									(v92, v93) = (v89, v86);
									break 'b15;
								} else {
									(v92, v93) = (v76, v37);
									break 'b15;
								}
							}
							'b18: {
								v94 = v92;
								v95 = and_r(v50, v94);
								v96 = any(&v95);
								if v96 {
									v98 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v19, v34);
									i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, a0, v98);
									cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49664), &v95, 80);
									v101 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v95, v55, v34, splat(5u32 as u32));
									v102 = bsl_w(v95, v101, v38);
									v104 = bsl_r(v95, (lo::<2, 4>(v102)), v39);
									v105 = orr_r(v40, v95);
									(v108, v109, v110) = (v105, v102, v104);
									break 'b18;
								} else {
									(v108, v109, v110) = (v40, v38, v39);
									break 'b18;
								}
							}
							v111 = bic_r(v50, v108);
							v112 = any(&v111);
							if v112 {
								v114 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v111, v23);
								v115 = bsl_r(v111, v114, v34);
								(v33, v34, v35, v36, v37, v38, v39, v40) = (v111, v115, v60, v77, v93, v109, v110, v108);
								continue 'l4;
							} else {
								(v43, v44) = (v108, v110);
								break 'b9;
							}
						} else {
							(v43, v44) = (v40, v39);
							break 'b9;
						}
					} else {
						(v43, v44) = (v40, v39);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v43);
				v46 = bsl_r(v45, splat(4294967295u32 as u32), v44);
				v31 = v46;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `kept_of`, called.
pub(super) unsafe fn i6550692ac01eeefb(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<4>, a5: R<2>, a6: u64, a7: u32, a8: u64, a9: u32, a10: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v21: i64;
	let mut v23: u32;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v38: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v77: R<4>;
	let mut v63: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v65: u32;
	let mut v66: R<4>;
	let mut v78: R<2>;
	let mut v80: u64;
	let mut v81: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v94: u32;
	let mut v114: R<2>;
	let mut v121: R<2>;
	v2 = k;
	v21 = 0i64;
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = fla((cx.fp as u64).wrapping_add(8192), 352);
	v25 = fla((cx.fp as u64).wrapping_add(19456), 352);
	iaf3d3258b61a1ebe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v23, a2, a4);
	v27 = fla((cx.fp as u64).wrapping_add(61440), 352);
	cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(61440), &v2, 352);
	cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19456), &v2, 352);
	v30 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v24);
	(v32, v33, v34, v35) = (v2, v30, splat(0u32 as u32), splat64(v21 as u64));
	'l1: loop {
		'b6: {
			v36 = any(&v32);
			if v36 {
				v41 = cne_r(v33, splat(4294967295u32 as u32));
				v42 = and_r(v32, v41);
				v43 = any(&v42);
				if v43 {
					'b11: {
						v46 = idc3fa68f78001ccd(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, a0, a1, v33);
						v48 = ceq_r(v46, R([vdupq_n_u32(0); 2]));
						v49 = and_r(v42, v48);
						v50 = bic_r(v42, v49);
						v51 = any(&v50);
						if v51 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v51 {
											if ((0u32 < a3)) {
												(v65, v66) = (0u32, v35);
												'l22: loop {
													v67 = add_r(splat(a7 as u32), v34);
													v68 = i7f167b32abf98b23(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v23, v33);
													v69 = fla((cx.fp as u64).wrapping_add(38656), 80);
													i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, a0, v68);
													v71 = fla((cx.fp as u64).wrapping_add(50688), 80);
													cpyb((cx.fp as u64).wrapping_add(38656), (cx.fp as u64).wrapping_add(50688), &v50, 80);
													v73 = i2cbf7ba86d929920(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v50, v69, v33, splat(v65 as u32));
													v74 = bsl_w(v50, v73, v66);
													i38ac87805eb4f2d8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v50, a6, v67, v65, v74);
													if v51 {
														v94 = v65.wrapping_add(1u32);
														if v51 {
															if ((v94 < a3)) {
																(v65, v66) = (v94, v74);
																continue 'l22;
															} else {
																v77 = v74;
																break 'b19;
															}
														} else {
															v77 = v74;
															break 'b19;
														}
													} else {
														v77 = v74;
														break 'b19;
													}
												}
											} else {
												v77 = v35;
												break 'b19;
											}
										} else {
											v77 = v35;
											break 'b19;
										}
									}
									v78 = add_r(splat(a7 as u32), v34);
									v80 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v81 = mul_r(splat(4u32 as u32), v78);
									{ let i = words2(v81); stj_u32(v50, a5, |j| ((0u64.wrapping_add((v80 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									i0270d32068cbfe3b(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v50, a6, v78, a5);
									v62 = v77;
									break 'b14;
								} else {
									v62 = v35;
									break 'b14;
								}
							}
							'b23: {
								v63 = (a8 != 0u64);
								if v63 {
									v104 = bsl_r(v50, ceq_r(a5, splat(a10 as u32)), splat(if v63 { u32::MAX } else { 0 }));
									v107 = v104;
									break 'b23;
								} else {
									v107 = splat(if v63 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v108 = v107;
								v109 = and_r(v50, v108);
								v110 = any(&v109);
								if v110 {
									v114 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(splat(a9 as u32), v34)));
									{ let i = words2(v114); stj_u64(v109, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v121 = bsl_r(v50, add_r(v34, splat(1u32 as u32)), v34);
							(v57, v58) = (v121, v62);
							break 'b11;
						} else {
							(v57, v58) = (v34, v35);
							break 'b11;
						}
					}
					if v43 {
						v123 = i620390b03daf8865(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v42, v24);
						v124 = bsl_r(v42, v123, v33);
						(v32, v33, v34, v35) = (v42, v124, v57, v58);
						continue 'l1;
					} else {
						v38 = v57;
						break 'b6;
					}
				} else {
					v38 = v34;
					break 'b6;
				}
			} else {
				v38 = v34;
				break 'b6;
			}
		}
		return v38;
	}
}

/// `member_kills_n`, called.
pub(super) unsafe fn i656a630378dcdbc5(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	'b3: {
		v1 = k;
		v8 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
		v9 = v8;
		v10 = and_r(v1, v9);
		v11 = bic_r(v1, v9);
		v13 = lda_u32(add64(a0, splat64(48u64 as u64)), v10);
		v15 = lda_u32(add64(a0, splat64(44u64 as u64)), v10);
		v16 = sub_r(v13, v15);
		v17 = any(&v11);
		if v17 {
			v19 = add64(a0, splat64(16u64 as u64));
			v20 = lda_u64(v19, v11);
			v21 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v11, v20);
			v22 = lda_u64(v19, v11);
			v24 = lda_u32(add64(v22, splat64(8u64 as u64)), v11);
			v26 = bsl_r(v11, sub_r(v21, v24), v16);
			v29 = v26;
			break 'b3;
		} else {
			v29 = v16;
			break 'b3;
		}
	}
	return v29;
}

/// `house_clear_inner`, called.
pub(super) unsafe fn i656d007e82081f0e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

