//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8862462ffff1cdfd(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v27: i64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v159: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v175: R<1>;
	let mut v176: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v196: R<2>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v27 = 0i64;
		v28 = (l64(a0)[first(&v4)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v4, v30);
		v32 = (l64(a1)[first(&v4)] as u64);
		v34 = eq64(a1, splat64(v32 as u64));
		v35 = bic_r(v4, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(184u64 as u64));
				v40 = lda_u64(v39, v4);
				v41 = add64(a0, splat64(176u64 as u64));
				v42 = lda_u64(v41, v4);
				v46 = lda_u32(add64(v42, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
				v47 = iff679e1f709ab253(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v40, v46);
				v48 = ceq_r(v47, splat(4294967295u32 as u32));
				v49 = v48;
				v50 = bic_r(v4, v49);
				v51 = any(&v50);
				if v51 {
					v57 = add64(a0, splat64(192u64 as u64));
					v58 = lda_u64(v57, v50);
					v59 = lda_u64(v57, v50);
					v61 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
					v63 = lda_u32(add64(v59, splat64(324u64 as u64)), v50);
					v70 = lda_u32(add64(v58, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, v61), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v77 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v70), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
					v79 = bsl_r(v50, cne_r(v77, v47), v48);
					v82 = v79;
					break 'b6;
				} else {
					v82 = v48;
					break 'b6;
				}
			}
			'b9: {
				v83 = v82;
				v84 = bic_r(v4, v83);
				v85 = any(&v84);
				if v85 {
					v87 = add64(a0, splat64(208u64 as u64));
					v88 = add64(a0, splat64(192u64 as u64));
					v89 = lda_u64(v88, v84);
					v90 = lda_u64(v88, v84);
					v92 = lda_u32(add64(a0, splat64(200u64 as u64)), v84);
					v94 = lda_u32(add64(v90, splat64(324u64 as u64)), v84);
					v101 = lda_u32(add64(v89, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v94, v92), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v84);
					v102 = i59a2e3defab41db6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v84, v87, v101);
					v104 = bsl_r(v84, ceq_r(v102, R([vdupq_n_u32(0); 1])), v82);
					v107 = v104;
					break 'b9;
				} else {
					v107 = v82;
					break 'b9;
				}
			}
			v108 = v107;
			v109 = and_r(v4, v108);
			v110 = bic_r(v4, v109);
			v111 = any(&v110);
			if v111 {
				v113 = lda_u64(v39, v110);
				v120 = lda_u32(add64(v113, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v47), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v121 = add64(a0, splat64(192u64 as u64));
				v122 = lda_u64(v121, v110);
				v123 = lda_u64(v121, v110);
				v125 = lda_u32(add64(a0, splat64(200u64 as u64)), v110);
				v127 = lda_u32(add64(v123, splat64(324u64 as u64)), v110);
				v134 = lda_u32(add64(v122, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v127, v125), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v110);
				v136 = ceq_r(v120, splat(4294967295u32 as u32));
				v137 = and_r(v110, v136);
				v138 = orr_r(v109, v137);
				v139 = bic_r(v110, v138);
				v140 = any(&v139);
				if v140 {
					(v145, v146, v147, v148, v149, v150, v151) = (v139, splat(0u32 as u32), splat(v11 as u32), splat(v11 as u32), splat(if false { u32::MAX } else { 0 }), v138, splat64(v27 as u64));
					'l14: loop {
						'b19: {
							v152 = any(&v145);
							if v152 {
								v159 = lda_u64(v41, v145);
								v163 = lda_u32(add64(v159, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v145);
								v164 = bsl_r(v145, v163, v147);
								v166 = clt_r(v146, v164);
								v167 = and_r(v145, v166);
								v168 = any(&v167);
								if v168 {
									'b22: {
										v175 = bsl_r(v167, add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v146)))), v148);
										v176 = lda_u64(v41, v167);
										v179 = lda_u32(add64(v176, cat_w(v175, R([vdupq_n_u32(0); 1]))), v167);
										v180 = ceq_r(v179, splat(3u32 as u32));
										v181 = v180;
										v182 = and_r(v167, v181);
										v183 = any(&v182);
										if v183 {
											v186 = lda_u64(v39, v182);
											v187 = i0f4fb58d71d2573b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v182, a0, v186, v47, v120, v134, v146);
											v188 = lda_u64(v39, v182);
											v189 = lda_u64(v41, v182);
											v193 = lda_u32(add64(v189, cat_w(add_r(v175, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v182);
											v196 = i0f4fb58d71d2573b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v182, a0, v188, v47, v120, v134, and_r(R(core::array::from_fn(|r| vshlq_u32(v193.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v198 = bsl_r(v182, ne64(v187, v196), v180);
											v201 = v198;
											break 'b22;
										} else {
											v201 = v180;
											break 'b22;
										}
									}
									'b27: {
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v149);
										v205 = orr_r(v150, v203);
										v206 = bic_r(v167, v205);
										v207 = any(&v206);
										if v207 {
											'b28: {
												v209 = ceq_r(v179, splat(4u32 as u32));
												v211 = orr_r(v209, ceq_r(v179, splat(5u32 as u32)));
												v212 = v211;
												v213 = and_r(v206, v212);
												v214 = any(&v213);
												if v214 {
													v223 = lda_u64(v39, v213);
													v224 = i0f4fb58d71d2573b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v213, a0, v223, v47, v120, v134, v146);
													v225 = lda_u64(v41, v213);
													v229 = lda_u32(add64(v225, cat_w(add_r(v175, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v230 = cat_w(v229, R([vdupq_n_u32(0); 1]));
													v234 = lda_u32(add64(v225, cat_w(add_r(v175, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v213);
													v239 = bsl_w(v213, orr_r(v230, shl64(cat_w(v234, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v151);
													v241 = bsl_r(v213, ne64(v224, v239), v211);
													(v244, v245) = (v241, v239);
													break 'b28;
												} else {
													(v244, v245) = (v211, v151);
													break 'b28;
												}
											}
											v246 = v244;
											v247 = and_r(v206, v246);
											v248 = bsl_r(v247, splat(if false { u32::MAX } else { 0 }), v204);
											v249 = orr_r(v205, v247);
											(v217, v218, v219) = (v249, v248, v245);
											break 'b27;
										} else {
											(v217, v218, v219) = (v205, v204, v151);
											break 'b27;
										}
									}
									v220 = bic_r(v167, v217);
									v221 = any(&v220);
									if v221 {
										v252 = bsl_r(v220, add_r(v146, splat(1u32 as u32)), v146);
										(v145, v146, v147, v148, v149, v150, v151) = (v220, v252, v164, v175, v218, v217, v219);
										continue 'l14;
									} else {
										(v154, v155) = (v217, v218);
										break 'b19;
									}
								} else {
									(v154, v155) = (v150, v149);
									break 'b19;
								}
							} else {
								(v154, v155) = (v150, v149);
								break 'b19;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = bsl_r(v156, splat(if true { u32::MAX } else { 0 }), v155);
						v55 = v157;
						break 'b5;
					}
				} else {
					v55 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v55 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v53 = i6e0abcb5c87c5cbd(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v28, v32, a2);
			v55 = v53;
			break 'b5;
		}
	}
	return v55;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i888c195f0c684163(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v5: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v15: R<1>;
	v0 = k;
	v4 = 0u32;
	v5 = R([vdupq_n_u32(0); 1]);
	(v8, v9, v10, v11, v12) = (v0, splat(a1 as u32), splat(v4 as u32), splat(v4 as u32), v5);
	'l1: loop {
		'b6: {
			v13 = any(&v8);
			if v13 {
				v19 = cne_r(v9, splat(4294967295u32 as u32));
				v20 = and_r(v8, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla(cx.fp as u64 + 6400, 80);
					v25 = fla(cx.fp as u64 + 8960, 80);
					i0e43eaaa788dc3e8(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v20, a0, v9);
					v27 = fla(cx.fp as u64 + 20992, 80);
					cpy(at((cx.fp as u64 + 8960), iota(0), 80), at((cx.fp as u64 + 20992), iota(0), 80), &v20, 80);
					cpy(at((cx.fp as u64 + 6400), iota(0), 80), at((cx.fp as u64 + 8960), iota(0), 80), &v20, 80);
					v30 = fla(cx.fp as u64 + 6444, 80);
					v31 = ld_u32(((cx.fp as u64 + 6444)) as *const u8, iota(0), 80);
					v33 = cge_r(a2, v31);
					v34 = and_r(v20, v33);
					v35 = fla(cx.fp as u64 + 6448, 80);
					v36 = ld_u32(((cx.fp as u64 + 6448)) as *const u8, iota(0), 80);
					v38 = clt_r(a2, v36);
					v39 = and_r(v34, v38);
					v40 = bic_r(v34, v38);
					v42 = bsl_r(v40, splat(4294967295u32 as u32), bsl_r(v39, v9, v10));
					v43 = bsl_r(v34, v42, v11);
					v44 = orr_r(v12, v34);
					v45 = bic_r(v20, v44);
					v46 = fla(cx.fp as u64 + 6452, 80);
					v47 = ld_u32(((cx.fp as u64 + 6452)) as *const u8, iota(0), 80);
					v48 = bsl_r(v45, v47, v9);
					(v8, v9, v10, v11, v12) = (v45, v48, v42, v43, v44);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v15 = bic_r(v0, v12);
		return bsl_r(v15, splat(4294967295u32 as u32), v11);
	}
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8890422aa9dc5f10(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v74: u32;
	let mut v78: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v182: u32;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: u32;
	let mut v166: u32;
	let mut v167: u32;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v188: u64;
	let mut v190: u32;
	let mut v237: bool;
	let mut v195: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: u64;
	let mut v202: u32;
	let mut v212: u32;
	let mut v220: u32;
	let mut v229: u32;
	v19 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v67 = (((a3 as u64)) as *const u32).read_unaligned();
	v68 = (cx.fp as u64 + 7936);
	v69 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v71 = (cx.fp as u64 + 39424);
	{ let f = [(v71 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v69 as u64) as *mut u8, 176); }
	{ let f = [(v69 as u64); 8]; core::ptr::copy(f[first(&v19)] as *const u8, (v68 as u64) as *mut u8, 176); }
	v74 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a5, a3, a27);
	if ((v74 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v78 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v19, a5, a3, v74);
			v82 = a1.wrapping_add((((v74.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v85 = a2.wrapping_add(((v74.wrapping_mul(v66) as u64)));
			v91 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v92 = a4.wrapping_add(v91);
			v93 = a5.wrapping_add(v91);
			v96 = add_r(splat(a27.wrapping_sub(v78).wrapping_mul(8u32) as u32), a28);
			v101 = (((v92.wrapping_add((((0u32.wrapping_add(v67) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v102 = cge_r(v96, splat(v101 as u32));
			v103 = v102;
			v104 = bic_r(v19, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v108 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v109 = (v108 != 0u32);
					if v109 {
						v124 = splat(if v109 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v122 = bsl_r(v104, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
						v124 = v122;
						break 'b8;
					}
				}
				v125 = bsl_r(v104, v124, v102);
				v112 = v125;
				break 'b7;
			} else {
				v112 = v102;
				break 'b7;
			}
		}
		v113 = v112;
		v114 = and_r(v19, v113);
		v115 = bic_r(v19, v114);
		v116 = any(&v115);
		if v116 {
			'b15: {
				v128 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v128);
				v131 = (((v85.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v131 != 0u32)) {
					'b16: {
						(((v129.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v129.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v129.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
						(((v129.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
						v147 = v129.wrapping_add(352u64);
						v149 = (((v85.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						if ((v149 != 0u32)) {
							v182 = 1u32;
							break 'b16;
						} else {
							v182 = 0u32;
							break 'b16;
						}
					}
					'b23: {
						(((v147 as u64)) as *mut u32).write_unaligned(v182);
						(((v129.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
						v188 = v129.wrapping_add(364u64);
						v190 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v190 == 1u32)) {
							v195 = 0u32;
							break 'b23;
						} else {
							v195 = 1u32;
							break 'b23;
						}
					}
					'b29: {
						(((v188 as u64)) as *mut u32).write_unaligned(v195);
						(((v129.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v129.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
						if v116 {
							v202 = 0u32;
							'l28: loop {
								(((v129.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v116 {
									v212 = v202.wrapping_add(1u32);
									if v116 {
										if ((v212 < 16u32)) {
											v202 = v212;
											continue 'l28;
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
						} else {
							break 'b29;
						}
					}
					if v116 {
						v220 = 0u32;
						'l36: loop {
							(((v129.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v220)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v116 {
								v229 = v220.wrapping_add(1u32);
								if v116 {
									if ((v229 < 8u32)) {
										v220 = v229;
										continue 'l36;
									} else {
										break 'b15;
									}
								} else {
									break 'b15;
								}
							} else {
								break 'b15;
							}
						}
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			}
			v154 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v155 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v154);
			v157 = (((v85.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v159);
			v162 = (((v82.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v163 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v68, v162);
			v164 = i56b29e63f2600dab(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v155, v160, v129, v163, v157);
			v166 = (((v155.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v167 = 4u32.wrapping_add(v166);
			v172 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v115, v93, 2u32, splat64(((384u32.wrapping_add(4u32.wrapping_mul(v167).wrapping_mul(v164)) as u64)) as u64));
			v174 = ceq_r(v172, R([vdupq_n_u32(0); 1]));
			v175 = and_r(v115, v174);
			v176 = orr_r(v114, v175);
			v177 = bic_r(v115, v176);
			v178 = any(&v177);
			if v178 {
				v237 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v177, v93, 4u32, 384u64);
				if ((!v237)) {
					return ;
				} else {
					if v178 {
						v244 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v245 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v177, v68, v244);
						v247 = (((v82.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v248 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v177, v68, v247);
						(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v164);
						(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v167);
						(((v248.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
						(((v248.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v167);
						return ;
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
	}
}

/// `k0_shape`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8894ad7e07319f5f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v9: u32;
	let mut v11: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v49: R<1>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u64;
	let mut v64: u32;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u32;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v88: u32;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v102: R<1>;
	let mut v103: u64;
	let mut v104: u32;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v144: R<1>;
	let mut v160: R<1>;
	let mut v161: u32;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v165: R<2>;
	let mut v166: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<2>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v217: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v291: u64;
	let mut v292: i64;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: i64;
	let mut v298: R<1>;
	let mut v300: R<1>;
	let mut v301: u64;
	let mut v302: i64;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: i64;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v337: bool;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v273: R<2>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v339: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v354: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v285: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v377: R<1>;
	let mut v382: i64;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	v3 = k;
	v9 = 0u32;
	v11 = R([vdupq_n_u32(0); 1]);
	v36 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
	(v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v3, splat(v36 as u32), splat(v9 as u32), splat(v9 as u32), v11, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v47 = any(&v38);
			if v47 {
				v56 = cgt_r(v39, splat(0u32 as u32));
				v57 = and_r(v38, v56);
				v58 = any(&v57);
				if v58 {
					'b13: {
						v61 = a0.wrapping_add(224u64);
						v62 = (((v61 as u64)) as *const u64).read_unaligned();
						v63 = a0.wrapping_add(232u64);
						v64 = (((v63 as u64)) as *const u32).read_unaligned();
						v68 = bsl_r(v57, splat(420u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_add(1u32))) as u32), v40);
						v69 = (((v61 as u64)) as *const u64).read_unaligned();
						v70 = (((v63 as u64)) as *const u32).read_unaligned();
						v75 = (((v69.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v70)) as u64))) as u64)) as *const u32).read_unaligned();
						v76 = bsl_r(v57, splat(v75 as u32), v41);
						v78 = add_r(v68, mul_r(splat(36u32 as u32), v76));
						v79 = sub_r(v39, splat(1u32 as u32));
						v80 = mul_r(splat(2u32 as u32), v79);
						v83 = add_r(v78, mul_r(splat(4u32 as u32), add_r(v80, splat(0u32 as u32))));
						v86 = ld_u32((0u64.wrapping_add((v62 as u64))) as *const u8, ix_on(v57, v83), 1);
						v88 = (((a0.wrapping_add(240u64) as u64)) as *const u32).read_unaligned();
						v90 = cne_r(v86, splat(v88 as u32));
						v91 = and_r(v57, v90);
						v92 = orr_r(v42, v91);
						v93 = bic_r(v57, v92);
						v94 = any(&v93);
						if v94 {
							v97 = (((v61 as u64)) as *const u64).read_unaligned();
							v98 = (((v63 as u64)) as *const u32).read_unaligned();
							v102 = bsl_r(v93, splat(420u32.wrapping_add(4u32.wrapping_mul(v98.wrapping_add(1u32))) as u32), v43);
							v103 = (((v61 as u64)) as *const u64).read_unaligned();
							v104 = (((v63 as u64)) as *const u32).read_unaligned();
							v109 = (((v103.wrapping_add(((420u32.wrapping_add(4u32.wrapping_mul(v104)) as u64))) as u64)) as *const u32).read_unaligned();
							v110 = bsl_r(v93, splat(v109 as u32), v44);
							v112 = add_r(v102, mul_r(splat(36u32 as u32), v110));
							v115 = add_r(v112, mul_r(splat(4u32 as u32), add_r(v80, splat(1u32 as u32))));
							v118 = ld_u32((0u64.wrapping_add((v97 as u64))) as *const u8, ix_on(v93, v115), 1);
							v119 = ifeeef3cd204cee70(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v93, splat64(a0 as u64), v118);
							v120 = v119;
							v121 = and_r(v93, v120);
							v122 = bic_r(v93, v121);
							v123 = any(&v122);
							if v123 {
								v134 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v122, splat64(a0 as u64), v118);
								v136 = bsl_r(v122, and_r(v134, splat(65535u32 as u32)), v45);
								v138 = ceq_r(v136, splat(21u32 as u32));
								v139 = and_r(v122, v138);
								v140 = bsl_r(v139, v118, v46);
								v141 = orr_r(v92, v122);
								(v126, v127, v128, v129, v130) = (v141, v102, v110, v136, v140);
								break 'b13;
							} else {
								(v126, v127, v128, v129, v130) = (v92, v102, v110, v45, v46);
								break 'b13;
							}
						} else {
							(v126, v127, v128, v129, v130) = (v92, v43, v44, v45, v46);
							break 'b13;
						}
					}
					v131 = bic_r(v57, v126);
					v132 = any(&v131);
					if v132 {
						v144 = bsl_r(v131, v79, v39);
						(v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v131, v144, v68, v76, v126, v127, v128, v129, v130);
						continue 'l1;
					} else {
						v49 = v130;
						break 'b6;
					}
				} else {
					v49 = v46;
					break 'b6;
				}
			} else {
				v49 = v46;
				break 'b6;
			}
		}
		'b14: {
			v51 = ceq_r(v49, splat(4294967295u32 as u32));
			v52 = bic_r(v3, v51);
			v53 = any(&v52);
			if v53 {
				v147 = i501e8cab84a03f87(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v52, a0, v49, 26u32);
				v148 = bsl_r(v52, v147, splat(4294967295u32 as u32));
				v151 = v148;
				break 'b14;
			} else {
				v151 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v153 = ceq_r(v151, splat(4294967295u32 as u32));
			v154 = and_r(v3, v153);
			v155 = any(&v154);
			if v155 {
				(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v154)] as u32));
				(v160, v161) = (v154, 14u32);
				break 'b19;
			} else {
				(v160, v161) = (v11, v9);
				break 'b19;
			}
		}
		'b24: {
			v162 = bic_r(v3, v160);
			v163 = any(&v162);
			if v163 {
				v165 = fla(cx.fp as u64 + 1536, 8);
				v166 = ie537adcb54630034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v162, splat64(a0 as u64), v151, v165, splat64(a3 as u64));
				v168 = cne_r(v166, splat(4294967295u32 as u32));
				v169 = and_r(v162, v168);
				v170 = bsl_r(v169, v166, splat(v161 as u32));
				v171 = orr_r(v160, v169);
				v172 = bic_r(v162, v171);
				v173 = any(&v172);
				if v173 {
					v178 = a0.wrapping_add(8u64);
					v179 = (((v178 as u64)) as *const u64).read_unaligned();
					v180 = a0.wrapping_add(32u64);
					v181 = (((v178 as u64)) as *const u64).read_unaligned();
					v182 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v172, v179, v180, v181, a2);
					(v185, v186, v187, v188, v189, v190, v191, v192, v193) = (v172, v182, splat(v9 as u32), v171, splat(v9 as u32), v170, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v194 = any(&v185);
							if v194 {
								v205 = cne_r(v186, splat(4294967295u32 as u32));
								v206 = and_r(v185, v205);
								v207 = any(&v206);
								if v207 {
									'b35: {
										v210 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v206, splat64(a0 as u64), v186);
										v211 = ceq_r(v210, R([vdupq_n_u32(0); 1]));
										v212 = v211;
										v213 = bic_r(v206, v212);
										v214 = any(&v213);
										if v214 {
											v217 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v213, splat64(a0 as u64), v186);
											v221 = bsl_r(v213, R(core::array::from_fn(|r| vshlq_u32(and_r(v217, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v187);
											v223 = bsl_r(v213, cne_r(v221, splat(12u32 as u32)), v211);
											(v226, v227) = (v223, v221);
											break 'b35;
										} else {
											(v226, v227) = (v211, v187);
											break 'b35;
										}
									}
									'b43: {
										v228 = v226;
										v229 = and_r(v206, v228);
										v230 = bic_r(v206, v229);
										v231 = bic_r(v230, v188);
										v232 = any(&v231);
										if v232 {
											'b46: {
												v234 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v231, splat64(a0 as u64), v186);
												v236 = bsl_r(v231, and_r(v234, splat(65535u32 as u32)), v189);
												v238 = cne_r(v236, splat(41u32 as u32));
												v239 = and_r(v231, v238);
												v240 = any(&v239);
												if v240 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v239)] as u32));
													v253 = bsl_r(v239, splat(15u32 as u32), v190);
													v254 = orr_r(v188, v239);
													(v257, v258) = (v254, v253);
													break 'b46;
												} else {
													(v257, v258) = (v188, v190);
													break 'b46;
												}
											}
											v259 = bic_r(v231, v229);
											v260 = bic_r(v259, v257);
											v261 = any(&v260);
											if v261 {
												'b59: {
													v264 = ceq_r(v191, splat(0u32 as u32));
													v265 = and_r(v260, v264);
													v266 = any(&v265);
													if v266 {
														v269 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v265, splat64(a0 as u64), v186);
														v270 = bsl_w(v265, v269, v192);
														v273 = v270;
														break 'b59;
													} else {
														v273 = v192;
														break 'b59;
													}
												}
												'b65: {
													v275 = ceq_r(v191, splat(1u32 as u32));
													v276 = and_r(v260, v275);
													v277 = any(&v276);
													if v277 {
														v279 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v276, splat64(a0 as u64), v186);
														v280 = bsl_w(v276, v279, v193);
														v283 = v280;
														break 'b65;
													} else {
														v283 = v193;
														break 'b65;
													}
												}
												v285 = bsl_r(v260, add_r(v191, splat(1u32 as u32)), v191);
												(v243, v244, v245, v246, v247, v248) = (v257, v236, v258, v285, v273, v283);
												break 'b43;
											} else {
												(v243, v244, v245, v246, v247, v248) = (v257, v236, v258, v191, v192, v193);
												break 'b43;
											}
										} else {
											(v243, v244, v245, v246, v247, v248) = (v188, v189, v190, v191, v192, v193);
											break 'b43;
										}
									}
									v249 = bic_r(v206, v243);
									v250 = any(&v249);
									if v250 {
										v287 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v249, splat64(a0 as u64), a2, v186);
										v288 = bsl_r(v249, v287, v186);
										(v185, v186, v187, v188, v189, v190, v191, v192, v193) = (v249, v288, v227, v243, v244, v245, v246, v247, v248);
										continue 'l25;
									} else {
										(v196, v197, v198, v199, v200) = (v243, v248, v246, v245, v247);
										break 'b30;
									}
								} else {
									(v196, v197, v198, v199, v200) = (v188, v193, v191, v190, v192);
									break 'b30;
								}
							} else {
								(v196, v197, v198, v199, v200) = (v188, v193, v191, v190, v192);
								break 'b30;
							}
						}
						v201 = bic_r(v172, v196);
						v202 = any(&v201);
						if v202 {
							'b40: {
								v291 = a0.wrapping_add(208u64);
								v292 = (((v291 as u64)) as *const i64).read_unaligned();
								v293 = eq64(v197, splat64(v292 as u64));
								v294 = v293;
								v295 = and_r(v201, v294);
								v296 = (((base_on(&v295, (v291 as u64)) as u64)) as *const i64).read_unaligned();
								v298 = and_r(v293, splat(if ((v296 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v300 = and_r(v298, ceq_r(v198, splat(3u32 as u32)));
								v301 = a0.wrapping_add(216u64);
								v302 = (((v301 as u64)) as *const i64).read_unaligned();
								v303 = eq64(v197, splat64(v302 as u64));
								v304 = v303;
								v305 = and_r(v201, v304);
								v306 = (((base_on(&v305, (v301 as u64)) as u64)) as *const i64).read_unaligned();
								v308 = and_r(v303, splat(if ((v306 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v309 = clt_r(v198, splat(3u32 as u32));
								v313 = orr_r(v309, ceq_r(orr_r(v300, v308), R([vdupq_n_u32(0); 1])));
								v314 = and_r(v201, v313);
								v315 = any(&v314);
								if v315 {
									(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v314)] as u32));
									v319 = bsl_r(v314, splat(15u32 as u32), v199);
									v320 = orr_r(v196, v314);
									(v323, v324) = (v320, v319);
									break 'b40;
								} else {
									(v323, v324) = (v196, v199);
									break 'b40;
								}
							}
							v325 = bic_r(v201, v323);
							v326 = any(&v325);
							if v326 {
								v328 = (((v178 as u64)) as *const u64).read_unaligned();
								v329 = (((v178 as u64)) as *const u64).read_unaligned();
								v330 = if8f23ae2602f89d7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v325, v328, v180, v329, a2);
								(v333, v334, v335, v336) = (v325, v330, splat(v9 as u32), splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v337 = any(&v333);
										if v337 {
											v342 = cne_r(v334, splat(4294967295u32 as u32));
											v343 = and_r(v333, v342);
											v344 = any(&v343);
											if v344 {
												'b64: {
													v347 = i518ce7f6fcbfc449(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v343, splat64(a0 as u64), v334);
													v348 = ceq_r(v347, R([vdupq_n_u32(0); 1]));
													v349 = v348;
													v350 = bic_r(v343, v349);
													v351 = any(&v350);
													if v351 {
														v354 = i710352a858027686(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v350, splat64(a0 as u64), v334);
														v358 = bsl_r(v350, R(core::array::from_fn(|r| vshlq_u32(and_r(v354, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v335);
														v360 = bsl_r(v350, cne_r(v358, splat(12u32 as u32)), v348);
														(v363, v364) = (v360, v358);
														break 'b64;
													} else {
														(v363, v364) = (v348, v335);
														break 'b64;
													}
												}
												'b70: {
													v365 = v363;
													v366 = and_r(v343, v365);
													v367 = bic_r(v343, v366);
													v368 = bic_r(v367, v323);
													v369 = any(&v368);
													if v369 {
														'b71: {
															v372 = cge_r(v336, splat(2u32 as u32));
															v373 = and_r(v368, v372);
															v374 = any(&v373);
															if v374 {
																v382 = (((a0.wrapping_add(168u64) as u64)) as *const i64).read_unaligned();
																v383 = ld64n((cx.fp as u64 + 1536) as u64);
																v384 = ib398c505c9a43621(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v373, splat64(a0 as u64), v334);
																i591514659f4efd00(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v373, splat64(a1 as u64), 8u32, splat64(v382 as u64), v383, v200, v197, v384, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v390 = bsl_r(v368, add_r(v336, splat(1u32 as u32)), v336);
														v377 = v390;
														break 'b70;
													} else {
														v377 = v336;
														break 'b70;
													}
												}
												v378 = bic_r(v343, v323);
												v379 = any(&v378);
												if v379 {
													v392 = i5ba93dc96d87832a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v378, splat64(a0 as u64), a2, v334);
													v393 = bsl_r(v378, v392, v334);
													(v333, v334, v335, v336) = (v378, v393, v364, v377);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v339 = bsl_r(v325, splat(4294967295u32 as u32), v324);
									v176 = v339;
									break 'b24;
								}
							} else {
								v176 = v324;
								break 'b24;
							}
						} else {
							v176 = v199;
							break 'b24;
						}
					}
				} else {
					v176 = v170;
					break 'b24;
				}
			} else {
				v176 = splat(v161 as u32);
				break 'b24;
			}
		}
		return v176;
	}
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88aed785b0100f4c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v37: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v168: u32;
	let mut v169: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v206: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v201: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v209: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v235: u32;
	let mut v236: u64;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v264: R<1>;
	v7 = k;
	v37 = 0u32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64 + 7936);
	v59 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64 + 39424);
	{ let f = [(v61 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v59 as u64) as *mut u8, 176); }
	{ let f = [(v59 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v58 as u64) as *mut u8, 176); }
	v64 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v7, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v7, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v7, v103);
		v105 = bic_r(v7, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v119 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v105, v58, v121);
			v123 = (((v75 as u64)) as *const u32).read_unaligned();
			(v126, v127, v128, v129, v130, v131, v132, v133, v134, v135) = (v105, splat(0u32 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(v37 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v136 = any(&v126);
					if v136 {
						v142 = (((v119.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v143 = bsl_r(v126, splat(v142 as u32), v128);
						v145 = clt_r(v127, v143);
						v146 = and_r(v126, v145);
						v147 = any(&v146);
						if v147 {
							'b20: {
								v150 = v119.wrapping_add(324u64);
								v151 = (((v150 as u64)) as *const u32).read_unaligned();
								v152 = bsl_r(v146, splat(v151 as u32), v129);
								v157 = bsl_r(v146, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v152, v127), splat(3u32 as u32)))), v130);
								v160 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v146, v157), 1);
								v163 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(v160.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
								v164 = and_r(v146, v163);
								v165 = any(&v164);
								if v165 {
									v168 = (((v150 as u64)) as *const u32).read_unaligned();
									v169 = bsl_r(v164, splat(v168 as u32), v131);
									v174 = bsl_r(v164, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v169, v127), splat(0u32 as u32)))), v132);
									v177 = ld_u32((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v164, v174), 1);
									v178 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v164, splat64(v122 as u64), v177, splat(v123 as u32));
									v179 = add_r(v178, splat(8u32 as u32));
									v182 = ld_u32((0u64.wrapping_add((v122 as u64))) as *const u8, ix_on(v164, v179), 1);
									v183 = bsl_r(v164, v182, v133);
									v185 = bsl_r(v164, add_r(v134, splat(1u32 as u32)), v134);
									v187 = cgt_r(v183, v135);
									v188 = and_r(v164, v187);
									v189 = bsl_r(v188, v183, v135);
									(v192, v193, v194, v195, v196) = (v169, v174, v183, v185, v189);
									break 'b20;
								} else {
									(v192, v193, v194, v195, v196) = (v131, v132, v133, v134, v135);
									break 'b20;
								}
							}
							v197 = bic_r(v146, v104);
							v198 = any(&v197);
							if v198 {
								v201 = bsl_r(v197, add_r(v127, splat(1u32 as u32)), v127);
								(v126, v127, v128, v129, v130, v131, v132, v133, v134, v135) = (v197, v201, v143, v152, v157, v192, v193, v194, v195, v196);
								continue 'l11;
							} else {
								(v138, v139) = (v195, v196);
								break 'b16;
							}
						} else {
							(v138, v139) = (v134, v135);
							break 'b16;
						}
					} else {
						(v138, v139) = (v134, v135);
						break 'b16;
					}
				}
				(v204, v205) = (v105, splat(16u32 as u32));
				'l19: loop {
					'b27: {
						v206 = any(&v204);
						if v206 {
							v224 = clt_r(v205, mul_r(splat(2u32 as u32), v138));
							v225 = and_r(v204, v224);
							v226 = any(&v225);
							if v226 {
								v230 = bsl_r(v225, mul_r(v205, splat(2u32 as u32)), v205);
								v231 = bic_r(v225, v104);
								(v204, v205) = (v231, v230);
								continue 'l19;
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v209 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v205));
					v214 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v105, v83, 4u32, cat_w(add_r(v209, mul_r(mul_r(splat(8u32 as u32), v139), v205)), R([vdupq_n_u32(0); 1])));
					v216 = ceq_r(v214, R([vdupq_n_u32(0); 1]));
					v217 = and_r(v105, v216);
					v218 = orr_r(v104, v217);
					v219 = bic_r(v105, v218);
					v220 = any(&v219);
					if v220 {
						v235 = (((v72.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v236 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v219, v58, v235);
						(((v236.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v205)[last(&v219)] as u32));
						(((v236.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words1(v139)[last(&v219)] as u32));
						(v243, v244) = (v219, splat(0u32 as u32));
						'l30: loop {
							v245 = any(&v243);
							if v245 {
								v249 = clt_r(v244, mul_r(splat(4u32 as u32), v205));
								v250 = and_r(v243, v249);
								v251 = any(&v250);
								if v251 {
									v255 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v244));
									{ let i = words1(v255); stj_u32(v250, splat(0u32 as u32), |j| ((0u64.wrapping_add((v236 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v259 = bic_r(v250, v218);
									v260 = any(&v259);
									if v260 {
										v264 = bsl_r(v259, add_r(v244, splat(1u32 as u32)), v244);
										(v243, v244) = (v259, v264);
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
		} else {
			return ;
		}
	}
}

/// `order_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i88defa788fcf213b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v37: u32;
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
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v158: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v168: u64;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: u64;
	let mut v179: u32;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	v6 = k;
	v37 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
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
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 8], &v68, 176);
					v74 = i12a34647b03590e1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(add64(v74, splat64(0u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(4u64 as u64)), v77, splat(0u32 as u32));
						sta_u32(add64(v74, splat64(8u64 as u64)), v77, splat(0u32 as u32));
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					} else {
						(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
						break 'b9;
					}
				} else {
					(v89, v90, v91, v92) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v37 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v93 = any(&v89);
					if v93 {
						v98 = lda_u32(add64(a3, splat64(8u64 as u64)), v89);
						v100 = clt_r(v90, v98);
						v101 = and_r(v89, v100);
						v102 = any(&v101);
						if v102 {
							'b17: {
								v108 = mul_r(v90, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v110 = mul64(cat_w(v108, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v111 = add64(splat64(a4 as u64), v110);
								v112 = add64(splat64(a5 as u64), v110);
								v113 = lda_u32(a3, v101);
								v118 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(32u32 as u32), v113), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v101);
								v119 = cne_r(v118, splat(0u32 as u32));
								v120 = v119;
								v121 = and_r(v101, v120);
								v122 = any(&v121);
								if v122 {
									v126 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v121, v108), 4);
									v127 = cne_r(v126, splat(0u32 as u32));
									v128 = v127;
									v129 = bic_r(v121, v128);
									v131 = ld_u32(base_on(&v129, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v129, v108), 4);
									v134 = bsl_r(v121, orr_r(v127, cne_r(v131, splat(0u32 as u32))), v91);
									v136 = bsl_r(v121, ceq_r(v134, R([vdupq_n_u32(0); 1])), v119);
									(v139, v140) = (v136, v134);
									break 'b17;
								} else {
									(v139, v140) = (v119, v91);
									break 'b17;
								}
							}
							'b20: {
								v141 = v139;
								v142 = and_r(v101, v141);
								v143 = any(&v142);
								if v143 {
									v145 = lda_u32(a3, v142);
									v149 = add64(v111, mul64(cat_w(add_r(splat(160u32 as u32), v145), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v150 = lda_u32(v149, v142);
									sta_u32(v149, v142, add_r(v150, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v155 = bic_r(v101, v141);
								if v143 {
									v158 = lda_u32(add64(a3, splat64(12u64 as u64)), v142);
									v162 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v90, v158), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v164 = lda_u32(add64(a3, splat64(16u64 as u64)), v142);
									v167 = add64(splat64(a2 as u64), cat_w(mul_r(v90, v164), R([vdupq_n_u32(0); 1])));
									v168 = (l64(v162)[first(&v142)] as u64);
									v169 = (l64(v167)[first(&v142)] as u64);
									v170 = (l64(v111)[first(&v142)] as u64);
									v171 = (l64(v112)[first(&v142)] as u64);
									v172 = ifdadb66cc1c9e33e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v142, splat64(v51 as u64), v168, v169, a3, v170, v171);
									v173 = bsl_r(v142, v172, v92);
									v176 = v173;
									break 'b23;
								} else {
									v176 = v92;
									break 'b23;
								}
							}
							v177 = bsl_r(v155, splat(0u32 as u32), v176);
							v178 = (l64(v111)[first(&v101)] as u64);
							v179 = (words1(v177)[first(&v101)] as u32);
							i4c32c05c609ba45e(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v101, v178, a3, v179);
							v181 = bic_r(v101, v59);
							v182 = any(&v181);
							if v182 {
								v185 = bsl_r(v181, add_r(v90, splat(1u32 as u32)), v90);
								(v89, v90, v91, v92) = (v181, v185, v140, v177);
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
				i0453f705496e1ec3(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		ia44c22e20f1af8a3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `sk_remove_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8900f7d9b4768069(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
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
			v16 = i2f2354d52fb1eacb(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v1, splat64(a3 as u64), splat(a4.wrapping_add(40u32) as u32), splat(v14 as u32), splat(1u32 as u32));
			v19 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a1, a2, (lo::<1, 2>(v16)), a5);
			i0d5bd59d5e841790(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v19, 1u64);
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

/// `cache_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8909b5d76a2025e5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v35: u32;
	let mut v33: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v77: R<1>;
	'b5: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v7 = 0u32;
		v14 = (l64(a3)[first(&v1)] as u64);
		v16 = eq64(a3, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a0.wrapping_add(360u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				v22 = (v21 as u32);
				if ((v22 == 0u32)) {
					v35 = 0u32;
					break 'b6;
				} else {
					v33 = (((a0.wrapping_add(((v22.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
					v35 = v33;
					break 'b6;
				}
			}
			if ((v35 == 0u32)) {
				v27 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				v39 = (((v20 as u64)) as *const u64).read_unaligned();
				v41 = ((v39 as u32)).wrapping_add(32u32);
				v42 = i9a37bcfdb475c7b6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
				v43 = v35.wrapping_sub(1u32);
				v44 = and_r(v42, splat(v43 as u32));
				(v46, v47, v48, v49) = (v1, v44, splat(v7 as u32), v6);
				'l9: loop {
					'b12: {
						v51 = add_r(splat(v41 as u32), mul_r(splat(4u32 as u32), v47));
						v54 = ld_u32(base_on(&v46, 0u64.wrapping_add((a0 as u64))), ix_on(v46, v51), 1);
						v56 = ceq_r(v54, splat(0u32 as u32));
						v57 = and_r(v46, v56);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v48);
						v59 = orr_r(v49, v57);
						v60 = bic_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							v63 = i32dfb3452aa90059(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v60, a0, v54, a1, a2, a3);
							v64 = v63;
							v65 = and_r(v60, v64);
							v66 = bsl_r(v65, v54, v58);
							v67 = orr_r(v59, v65);
							(v70, v71) = (v67, v66);
							break 'b12;
						} else {
							(v70, v71) = (v59, v58);
							break 'b12;
						}
					}
					v72 = bic_r(v46, v70);
					v73 = any(&v72);
					if v73 {
						v77 = bsl_r(v72, and_r(add_r(v47, splat(1u32 as u32)), splat(v43 as u32)), v47);
						if v73 {
							(v46, v47, v48, v49) = (v72, v77, v71, v70);
							continue 'l9;
						} else {
							v27 = v71;
							break 'b5;
						}
					} else {
						v27 = v71;
						break 'b5;
					}
				}
			}
		} else {
			v25 = if3fbb86de4713342(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, a0, a1, a2, v14);
			v27 = v25;
			break 'b5;
		}
	}
	return v27;
}

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i891898aff42d38e2(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v22: R<1>;
	let mut v48: R<1>;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, splat(0u32 as u32), splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(v15, a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(splat64(a3 as u64), mul64(cat_w(v15, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v34 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v35 = i08917328d2ad1ebf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a1, v34);
					v36 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v27, v15), 4);
					v37 = i08917328d2ad1ebf(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v48 = bsl_r(v43, add_r(v15, splat(1u32 as u32)), v15);
						(v14, v15, v16, v17) = (v43, v48, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8954f6f6fd400fa8(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = fla(cx.fp as u64 + 10240, 48);
				cpy(at((cx.fp as u64 + 10240), iota(0), 48), [(v43 as u64); 8], &v40, 48);
				v46 = fla(cx.fp as u64 + 10272, 48);
				v47 = ld_u32(((cx.fp as u64 + 10272)) as *const u8, iota(0), 48);
				v48 = cle_r(v47, splat(1u32 as u32));
				v49 = v48;
				v50 = bic_r(v40, v49);
				v51 = fla(cx.fp as u64 + 10276, 48);
				v52 = ld_u32(((cx.fp as u64 + 10276)) as *const u8, iota(0), 48);
				v56 = ceq_r(orr_r(v48, ceq_r(v52, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v68 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v57, v65), 1);
					v69 = bsl_r(v57, v68, v39);
					v70 = orr_r(v38, v57);
					(v73, v74) = (v70, v69);
					break 'b9;
				} else {
					(v73, v74) = (v38, v39);
					break 'b9;
				}
			}
			v75 = bic_r(v40, v73);
			v76 = any(&v75);
			if v76 {
				v78 = i90cf8c651967c395(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v75, v17, a1, a2, a3);
				v79 = bsl_r(v75, v78, v74);
				v61 = v79;
				break 'b8;
			} else {
				v61 = v74;
				break 'b8;
			}
		} else {
			v61 = v39;
			break 'b8;
		}
	}
	return v61;
}

/// `ungiven_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8968b7c0de36aa5d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u64, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: i32;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v28: u32;
	let mut v32: R<1>;
	let mut v36: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v57: u64;
	let mut v58: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v92: R<1>;
	let mut v94: u32;
	let mut v98: u32;
	let mut v100: u64;
	let mut v101: R<1>;
	let mut v105: R<2>;
	let mut v106: i32;
	let mut v95: R<2>;
	let mut v115: u32;
	'b5: {
		v4 = k;
		v16 = 0i32;
		v18 = ifa4d937064114542(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v4, a0, a1, a2);
		v20 = ceq_r(v18, R([vdupq_n_u32(0); 1]));
		v21 = and_r(v4, v20);
		v22 = bic_r(v4, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v28 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v26 < v28)) {
					v36 = v26;
					break 'b6;
				} else {
					v36 = v28;
					break 'b6;
				}
			}
			(v38, v39, v40, v41, v42) = (v22, splat(0u32 as u32), splat(v16 as u32), splat(0u32 as u32), v21);
			'l7: loop {
				'b12: {
					v43 = any(&v38);
					if v43 {
						v51 = clt_r(v39, splat(v36 as u32));
						v52 = and_r(v38, v51);
						v53 = any(&v52);
						if v53 {
							'b17: {
								v57 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v58 = mul_r(splat(4u32 as u32), v39);
								v63 = ld_u32((0u64.wrapping_add((v57 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v52, v58), 1);
								v64 = bsl_r(v52, v63, v40);
								v65 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v64.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v66 = v65;
								v67 = and_r(v52, v66);
								v68 = any(&v67);
								if v68 {
									v71 = ide6e963de5a95280(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v67, splat64(a0 as u64), a1, a2, splat64(a3 as u64), v39, a4);
									v72 = bsl_r(v67, v71, v65);
									v75 = v72;
									break 'b17;
								} else {
									v75 = v65;
									break 'b17;
								}
							}
							v76 = v75;
							v77 = and_r(v52, v76);
							v78 = bsl_r(v77, splat(0u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v52, v79);
							v81 = any(&v80);
							if v81 {
								v84 = bsl_r(v80, add_r(v39, splat(1u32 as u32)), v39);
								(v38, v39, v40, v41, v42) = (v80, v84, v64, v78, v79);
								continue 'l7;
							} else {
								(v45, v46) = (v79, v78);
								break 'b12;
							}
						} else {
							(v45, v46) = (v42, v41);
							break 'b12;
						}
					} else {
						(v45, v46) = (v42, v41);
						break 'b12;
					}
				}
				v47 = bic_r(v22, v45);
				v48 = any(&v47);
				if v48 {
					'b24: {
						if ((a5 != 0u64)) {
							'b27: {
								if v48 {
									if ((0u32 < a4)) {
										v94 = 0u32;
										'l28: loop {
											v95 = i96a66d48a6483cc4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, a0, a1, a2, v94);
											ib98a20b211bd23a6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v47, splat64(a5 as u64), a6, splat(v94 as u32), v95);
											if v48 {
												v115 = v94.wrapping_add(1u32);
												if v48 {
													if ((v115 < a4)) {
														v94 = v115;
														continue 'l28;
													} else {
														break 'b27;
													}
												} else {
													break 'b27;
												}
											} else {
												break 'b27;
											}
										}
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v98 = ((-1i64 as i32) as u32);
							v100 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v101 = mul_r(splat(4u32 as u32), a6);
							v105 = add64(splat64(a5 as u64), add64(splat64(v100 as u64), cat_w(v101, R([vdupq_n_u32(0); 1]))));
							v106 = (v98 as i32);
							{ let i = words1(v101); stj_u32(v47, splat(v106 as u32), |j| ((0u64.wrapping_add((v100 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i3714e75390497d69(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v47, a5, a6, v106);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v92 = bsl_r(v47, splat(1u32 as u32), v46);
					v32 = v92;
					break 'b5;
				} else {
					v32 = v46;
					break 'b5;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

