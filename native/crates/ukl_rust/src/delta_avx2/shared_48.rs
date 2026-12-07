//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7234b36b9f77d1f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v33: R<1>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v152: u64;
	let mut v153: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v109: bool;
	let mut v140: u32;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v120: R<1>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v180: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v138: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v182: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v183: R<1>;
	let mut v205: R<1>;
	let mut v206: u32;
	let mut v207: R<1>;
	let mut v201: R<1>;
	let mut v208: bool;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v210: R<1>;
	let mut v317: R<1>;
	let mut v231: R<1>;
	let mut v232: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<1>;
	let mut v254: R<2>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v271: R<1>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v282: R<1>;
	let mut v283: R<2>;
	let mut v287: R<1>;
	let mut v293: R<1>;
	let mut v296: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v297: bool;
	let mut v314: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v311: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a6, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = ie1b43c6c3e1c00b1(cx, fp.wrapping_add(37376), v60, v65, a3, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 1]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = if9bdf04b268d2919(cx, fp.wrapping_add(37376), v91, a0, v104, a3, a4, a5, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 1]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 368);
						v144 = fla((fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							v152 = (fp as u64).wrapping_add(23552);
							v153 = (fp as u64).wrapping_add(55296);
							ia388d1c4fd47638b(cx, fp.wrapping_add(37376), v28, a0, a6, v152.wrapping_sub(v153));
							break 'b22;
						} else {
							v157 = (fp as u64).wrapping_add(23552);
							v158 = (fp as u64).wrapping_add(55296);
							ia4566d0e3873dd41(cx, fp.wrapping_add(37376), v28, v145, a6, v157.wrapping_sub(v158));
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v28, 368);
					v163 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v165 = fla((fp as u64).wrapping_add(12056), 368);
					v166 = cat_w(v45, R([vdupq_n_u32(0); 1]));
					stj_u64(v28, orr_r(v166, shl64(cat_w(v46, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v173 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v175 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v28, v143);
					(v177, v178, v179) = (v28, v175, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v180 = any(&v177);
							if v180 {
								v186 = cne_r(v178, splat(4294967295u32 as u32));
								v187 = and_r(v177, v186);
								v188 = any(&v187);
								if v188 {
									'b35: {
										v192 = cge_r(v178, v179);
										v193 = and_r(v187, v192);
										v194 = bic_r(v187, v193);
										v195 = bic_r(v194, v27);
										v196 = any(&v195);
										if v196 {
											(v205, v206, v207) = (v195, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v208 = any(&v205);
													if v208 {
														v215 = add64(a0, splat64(176u64 as u64));
														v216 = lda_u64(v215, v205);
														v220 = lda_u32(add64(v216, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v205);
														v223 = and_r(clt_r(splat(v206 as u32), v220), v207);
														v224 = and_r(v205, v223);
														v225 = any(&v224);
														if v225 {
															'b45: {
																v231 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v206))) as u32));
																v232 = lda_u64(v215, v224);
																v235 = lda_u32(add64(v232, cat_w(v231, R([vdupq_n_u32(0); 1]))), v224);
																v237 = ceq_r(v235, splat(3u32 as u32));
																v238 = and_r(v224, v237);
																v239 = bic_r(v224, v237);
																v240 = any(&v238);
																if v240 {
																	v243 = add64(a0, splat64(184u64 as u64));
																	v244 = lda_u64(v243, v238);
																	v245 = if9bdf04b268d2919(cx, fp.wrapping_add(37376), v238, a0, v244, a3, a6, v178, splat(v206 as u32));
																	v246 = lda_u64(v243, v238);
																	v247 = lda_u64(v215, v238);
																	v251 = lda_u32(add64(v247, cat_w(add_r(v231, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v238);
																	v254 = if9bdf04b268d2919(cx, fp.wrapping_add(37376), v238, a0, v246, a3, a6, v178, and_r(R([{ let r = 0usize; vshlq_u32(v251.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v256 = bsl_r(v238, eq64(v245, v254), v207);
																	v259 = v256;
																	break 'b45;
																} else {
																	v259 = v207;
																	break 'b45;
																}
															}
															'b50: {
																v260 = any(&v239);
																if v260 {
																	'b51: {
																		v262 = ceq_r(v235, splat(4u32 as u32));
																		v265 = orr_r(v262, ceq_r(v235, splat(5u32 as u32)));
																		v266 = and_r(v239, v265);
																		v267 = bic_r(v239, v265);
																		v268 = any(&v266);
																		if v268 {
																			v276 = lda_u64(add64(a0, splat64(184u64 as u64)), v266);
																			v277 = if9bdf04b268d2919(cx, fp.wrapping_add(37376), v266, a0, v276, a3, a6, v178, splat(v206 as u32));
																			v278 = lda_u64(v215, v266);
																			v282 = lda_u32(add64(v278, cat_w(add_r(v231, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
																			v283 = cat_w(v282, R([vdupq_n_u32(0); 1]));
																			v287 = lda_u32(add64(v278, cat_w(add_r(v231, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
																			v293 = bsl_r(v266, eq64(v277, orr_r(v283, shl64(cat_w(v287, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v259);
																			v296 = v293;
																			break 'b51;
																		} else {
																			v296 = v259;
																			break 'b51;
																		}
																	}
																	v297 = any(&v267);
																	if v297 {
																		v300 = ceq_r(v235, splat(1u32 as u32));
																		v301 = and_r(v267, v300);
																		v302 = any(&v301);
																		if v302 {
																			v305 = add64(a0, splat64(184u64 as u64));
																			v306 = lda_u64(v305, v301);
																			v307 = if9bdf04b268d2919(cx, fp.wrapping_add(37376), v301, a0, v306, a3, a6, v178, splat(v206 as u32));
																			v308 = lda_u64(v305, v301);
																			v309 = if9bdf04b268d2919(cx, fp.wrapping_add(37376), v301, a0, v308, a3, a4, a5, splat(v206 as u32));
																			v311 = bsl_r(v301, eq64(v307, v309), v296);
																			v271 = v311;
																			break 'b50;
																		} else {
																			v271 = v296;
																			break 'b50;
																		}
																	} else {
																		v271 = v296;
																		break 'b50;
																	}
																} else {
																	v271 = v259;
																	break 'b50;
																}
															}
															v272 = bic_r(v224, v27);
															v273 = any(&v272);
															if v273 {
																v314 = v206.wrapping_add(1u32);
																(v205, v206, v207) = (v272, v314, v271);
																continue 'l34;
															} else {
																v210 = v271;
																break 'b42;
															}
														} else {
															v210 = v207;
															break 'b42;
														}
													} else {
														v210 = v207;
														break 'b42;
													}
												}
												v211 = v210;
												v212 = and_r(v195, v211);
												v213 = bsl_r(v212, v178, v179);
												v201 = v213;
												break 'b35;
											}
										} else {
											v201 = v179;
											break 'b35;
										}
									}
									v202 = bic_r(v187, v27);
									v203 = any(&v202);
									if v203 {
										v317 = ic5e51a3651354bbb(cx, fp.wrapping_add(37376), v202, v143);
										(v177, v178, v179) = (v202, v317, v201);
										continue 'l25;
									} else {
										v182 = v201;
										break 'b31;
									}
								} else {
									v182 = v179;
									break 'b31;
								}
							} else {
								v182 = v179;
								break 'b31;
							}
						}
						v183 = bsl_r(v28, v182, splat(4294967295u32 as u32));
						v33 = v183;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia7376f62b4dec218(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v119: R<2>;
	let mut v120: u64;
	let mut v121: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(44544);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v107 != 0u64)) {
					v112 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v113 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v112);
					ia55a5d7a8b2c156f(cx, fp.wrapping_add(27648), v103, v113, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v94)));
					return ;
				} else {
					if v104 {
						v119 = fla((fp as u64).wrapping_add(19968), 216);
						v120 = (fp as u64).wrapping_add(19968);
						v121 = (fp as u64).wrapping_add(43008);
						i8b861e7f12807f34(cx, fp.wrapping_add(27648), v103, splat64(v53 as u64), splat64(v71 as u64), v120.wrapping_sub(v121));
						v125 = (((v68.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v126 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v125);
						v128 = (((v68.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v129 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v128);
						v131 = (((v68.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v132 = i3da52405010071fc(cx, fp.wrapping_add(27648), v103, v53, v131);
						i8ddf67892e86e69e(cx, fp.wrapping_add(27648), v103, v119, v126, v129, v132, v94);
						return ;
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

/// `probe_bound`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia74fee31aff3f276(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<1> {
	let mut v11: R<1>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v141: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v247: R<2>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v164: R<1>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v260: R<1>;
	let mut v189: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v191: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v192: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v220: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v226: R<1>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v231: R<1>;
	let mut v234: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v297: bool;
	let mut v236: R<1>;
	let mut v244: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v319: R<2>;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v335: R<1>;
	let mut v348: bool;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v408: R<1>;
	let mut v409: u32;
	let mut v410: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v364: R<1>;
	let mut v365: R<1>;
	let mut v371: bool;
	let mut v411: bool;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: bool;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v413: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v423: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v437: u32;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v493: R<1>;
	let mut v495: R<1>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v448: R<1>;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v441: R<1>;
	let mut v504: R<2>;
	let mut v508: R<2>;
	let mut v510: R<2>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: bool;
	let mut v517: R<1>;
	let mut v456: R<2>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v463: R<2>;
	let mut v465: u64;
	let mut v470: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: R<1>;
	let mut v446: bool;
	let mut v527: R<2>;
	let mut v528: u64;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: bool;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v521: R<1>;
	let mut v522: R<2>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v552: R<1>;
	let mut v553: u32;
	let mut v554: R<1>;
	let mut v473: u32;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v480: R<1>;
	let mut v483: R<1>;
	let mut v535: u64;
	let mut v536: u64;
	let mut v540: u64;
	let mut v541: u64;
	let mut v555: bool;
	let mut v545: R<2>;
	let mut v546: R<1>;
	let mut v547: R<2>;
	let mut v548: R<1>;
	let mut v550: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v570: bool;
	let mut v557: R<1>;
	let mut v485: u32;
	let mut v573: R<2>;
	let mut v575: R<1>;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v580: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v587: u32;
	let mut v588: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v563: R<1>;
	let mut v589: bool;
	let mut v598: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v603: bool;
	let mut v591: R<1>;
	let mut v606: R<2>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v613: R<2>;
	let mut v615: u64;
	let mut v620: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v596: bool;
	let mut v623: u32;
	let mut v630: R<1>;
	let mut v631: u32;
	let mut v632: R<2>;
	let mut v628: R<1>;
	let mut v633: bool;
	let mut v640: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: bool;
	let mut v635: R<2>;
	let mut v656: u32;
	let mut v647: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v636: R<2>;
	let mut v638: R<1>;
	let mut v653: u32;
	v11 = k;
	v32 = 0u32;
	v33 = 0u64;
	v38 = false;
	v43 = 0u64;
	v45 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
	(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v11, v45, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		v59 = any(&v47);
		if v59 {
			v62 = cne_r(v48, splat(4294967295u32 as u32));
			v63 = and_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				'b8: {
					v67 = fla((fp as u64).wrapping_add(768), 80);
					v68 = (l64(a0)[first(&v63) & 7] as u64);
					v70 = eq64(a0, splat64(v68 as u64));
					v71 = bic_r(v63, v70);
					v72 = any(&v71);
					if v72 {
						v75 = (fp as u64).wrapping_add(768);
						v76 = (fp as u64).wrapping_add(18432);
						i65e65f30ed254d82(cx, fp.wrapping_add(9728), v63, a0, v48, v75.wrapping_sub(v76));
						break 'b8;
					} else {
						v80 = (fp as u64).wrapping_add(768);
						v81 = (fp as u64).wrapping_add(18432);
						i74545e635a39fc7e(cx, fp.wrapping_add(9728), v63, v68, v48, v80.wrapping_sub(v81));
						break 'b8;
					}
				}
				v86 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v88 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(24u64)) as *const u8, iota(0), 80);
				v90 = ld_u64(((fp as u64).wrapping_add(768).wrapping_add(32u64)) as *const u8, iota(0), 80);
				v92 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(40u64)) as *const u8, iota(0), 80);
				v94 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v96 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(48u64)) as *const u8, iota(0), 80);
				v98 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(52u64)) as *const u8, iota(0), 80);
				v100 = ld_u32(((fp as u64).wrapping_add(768).wrapping_add(56u64)) as *const u8, iota(0), 80);
				v102 = cne_r(ld_u8(((fp as u64).wrapping_add(768).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
				v103 = bsl_w(v63, v86, v49);
				v104 = bsl_w(v63, v88, v50);
				v105 = bsl_w(v63, v90, v51);
				v106 = bsl_r(v63, v92, v52);
				v107 = bsl_r(v63, v94, v53);
				v108 = bsl_r(v63, v96, v54);
				v109 = bsl_r(v63, v98, v55);
				v110 = bsl_r(v63, v100, v56);
				v111 = bsl_r(v63, v102, v57);
				v112 = sub_r(v108, v107);
				cpy(l64(add64(a0, splat64(184u64 as u64))), at((fp as u64).wrapping_add(768), iota(0), 80), &v63, 80);
				v116 = ceq_r(v112, splat(0u32 as u32));
				v117 = and_r(v63, v116);
				v118 = bic_r(v63, v117);
				v119 = any(&v118);
				if v119 {
					'b15: {
						v121 = v111;
						v122 = and_r(v118, v121);
						v123 = any(&v122);
						if v123 {
							'b16: {
								v126 = add64(a0, splat64(304u64 as u64));
								v127 = lda_u32(v126, v122);
								v129 = cne_r(v127, splat(0u32 as u32));
								v130 = and_r(v122, v129);
								v131 = bic_r(v122, v129);
								v132 = any(&v130);
								if v132 {
									v141 = lda_u64(add64(a0, splat64(280u64 as u64)), v130);
									v149 = lda_u64(add64(v103, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<1, 2>(shr64(v141, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 1]))), v130);
									v152 = v149;
									break 'b16;
								} else {
									v152 = splat64(v33 as u64);
									break 'b16;
								}
							}
							v153 = bsl_w(v131, splat64(0u64 as u64), v152);
							v155 = eq64(v153, splat64(0u64 as u64));
							v156 = and_r(v122, v155);
							v158 = bsl_r(v156, add_r(v58, v112), v58);
							v159 = orr_r(v117, v156);
							v160 = bic_r(v122, v159);
							v161 = any(&v160);
							if v161 {
								v164 = lda_u32(add64(v103, splat64(632u64 as u64)), v160);
								v171 = mul64(shr64(add64(add64(v153, mul64(splat64(4u64 as u64), add64(cat_w(v164, R([vdupq_n_u32(0); 1])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
								v172 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(9728), v160, a0, 0u32);
								v183 = lda_u32(add64(v103, add64(v153, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<1, 2>(shr64(mul64(v172, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v164)), R([vdupq_n_u32(0); 1])))), v160);
								(v186, v187, v188) = (v160, v183, v158);
								'l23: loop {
									'b31: {
										v189 = any(&v186);
										if v189 {
											v195 = cne_r(v187, splat(0u32 as u32));
											v196 = and_r(v186, v195);
											v197 = any(&v196);
											if v197 {
												'b40: {
													v201 = sub_r(add_r(v107, v187), splat(1u32 as u32));
													v202 = lda_u32(v126, v196);
													v203 = i704186f7687b117e(cx, fp.wrapping_add(9728), v196, a0, v67, v201, v202);
													v204 = ceq_r(v203, splat((0i64 as i32) as u32));
													v205 = v204;
													v206 = and_r(v196, v205);
													v207 = any(&v206);
													if v207 {
														'b42: {
															v210 = fla((fp as u64).wrapping_add(9984), 80);
															cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(768), &v206, 80);
															v212 = add64(a0, splat64(352u64 as u64));
															v213 = lda_u32(v212, v206);
															v214 = cne_r(v213, splat(4294967295u32 as u32));
															v215 = v214;
															v216 = and_r(v206, v215);
															v217 = any(&v216);
															if v217 {
																v226 = lda_u32(v212, v216);
																v227 = i2c82e3d3c14eba47(cx, fp.wrapping_add(13312), v216, v210, v201, v226);
																v229 = lda_u64(add64(a0, splat64(360u64 as u64)), v216);
																v231 = bsl_r(v216, ge64s(v227, v229), v214);
																v234 = v231;
																break 'b42;
															} else {
																v234 = v214;
																break 'b42;
															}
														}
														v236 = bsl_r(v206, ceq_r(v234, R([vdupq_n_u32(0); 1])), v204);
														v220 = v236;
														break 'b40;
													} else {
														v220 = v204;
														break 'b40;
													}
												}
												v221 = v220;
												v222 = and_r(v196, v221);
												v224 = bsl_r(v222, add_r(v188, splat(1u32 as u32)), v188);
												if v197 {
													v244 = lda_u32(add64(v103, add64(v171, cat_w(mul_r(splat(4u32 as u32), sub_r(v187, splat(1u32 as u32))), R([vdupq_n_u32(0); 1])))), v196);
													(v186, v187, v188) = (v196, v244, v224);
													continue 'l23;
												} else {
													v191 = v224;
													break 'b31;
												}
											} else {
												v191 = v188;
												break 'b31;
											}
										} else {
											v191 = v188;
											break 'b31;
										}
									}
									v192 = orr_r(v159, v160);
									(v135, v136) = (v192, v191);
									break 'b15;
								}
							} else {
								(v135, v136) = (v159, v158);
								break 'b15;
							}
						} else {
							(v135, v136) = (v117, v58);
							break 'b15;
						}
					}
					v137 = bic_r(v118, v135);
					v138 = any(&v137);
					if v138 {
						'b24: {
							v247 = add64(a0, splat64(304u64 as u64));
							v248 = lda_u32(v247, v137);
							v249 = cne_r(v248, splat(0u32 as u32));
							v250 = v249;
							v251 = and_r(v137, v250);
							v252 = any(&v251);
							if v252 {
								v255 = i7f33381453c12f72(cx, fp.wrapping_add(9728), v251, a0, v48);
								v257 = bsl_r(v251, ceq_r(v255, R([vdupq_n_u32(0); 1])), v249);
								v260 = v257;
								break 'b24;
							} else {
								v260 = v249;
								break 'b24;
							}
						}
						v261 = v260;
						v262 = and_r(v137, v261);
						v263 = orr_r(v135, v262);
						v264 = bic_r(v137, v263);
						v265 = any(&v264);
						if v265 {
							v267 = ied5c341f6ba1f7d2(cx, fp.wrapping_add(9728), v264, a0, v67);
							v268 = v267;
							v269 = and_r(v264, v268);
							v270 = add64(a0, splat64(332u64 as u64));
							v271 = lda_u32(v270, v269);
							v272 = add64(a0, splat64(328u64 as u64));
							v273 = lda_u32(v272, v269);
							v276 = bsl_r(v269, add_r(v136, sub_r(v271, v273)), v136);
							v277 = orr_r(v263, v269);
							v278 = bic_r(v264, v277);
							v279 = any(&v278);
							if v279 {
								v282 = lda_u32(v247, v278);
								v284 = ceq_r(v282, splat(0u32 as u32));
								v285 = and_r(v278, v284);
								v287 = bsl_r(v285, add_r(v276, v112), v276);
								v288 = orr_r(v277, v285);
								v289 = bic_r(v278, v288);
								v290 = any(&v289);
								if v290 {
									(v295, v296) = (v289, splat(0u32 as u32));
									'l41: loop {
										'b49: {
											v297 = any(&v295);
											if v297 {
												'b50: {
													v305 = lda_u32(v247, v295);
													v306 = clt_r(v296, v305);
													v308 = and_r(v306, clt_r(v296, v110));
													v309 = v308;
													v310 = and_r(v295, v309);
													v311 = any(&v310);
													if v311 {
														v316 = lda_u8(add64(v104, cat_w(v296, R([vdupq_n_u32(0); 1]))), v310);
														v317 = v316;
														v319 = lda_u64(add64(a0, splat64(280u64 as u64)), v310);
														v326 = bsl_r(v310, ceq_r(v317, and_r((lo::<1, 2>(shrv64(v319, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v296), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32))), v308);
														v329 = v326;
														break 'b50;
													} else {
														v329 = v308;
														break 'b50;
													}
												}
												v330 = v329;
												v331 = and_r(v295, v330);
												v332 = any(&v331);
												if v332 {
													v335 = bsl_r(v331, add_r(v296, splat(1u32 as u32)), v296);
													(v295, v296) = (v331, v335);
													continue 'l41;
												} else {
													break 'b49;
												}
											} else {
												break 'b49;
											}
										}
										'b56: {
											v299 = lda_u32(v247, v289);
											v301 = ceq_r(v296, v299);
											v302 = and_r(v289, v301);
											v303 = any(&v302);
											if v303 {
												(v345, v346, v347) = (v302, v107, v108);
												'l55: loop {
													'b63: {
														v348 = any(&v345);
														if v348 {
															v351 = clt_r(v346, v347);
															v352 = and_r(v345, v351);
															v353 = any(&v352);
															if v353 {
																v357 = R([{ let r = 0usize; vshlq_u32(add_r(v346, v347).0[r], vdupq_n_s32(-1)) }]);
																v358 = i704186f7687b117e(cx, fp.wrapping_add(9728), v352, a0, v67, v357, v296);
																v360 = R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v358.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																v361 = and_r(v352, v360);
																v362 = bic_r(v352, v360);
																v364 = bsl_r(v361, add_r(v357, splat(1u32 as u32)), v346);
																v365 = bsl_r(v362, v357, v347);
																(v345, v346, v347) = (v352, v364, v365);
																continue 'l55;
															} else {
																(v368, v369, v370) = (v302, v346, v108);
																break 'b63;
															}
														} else {
															(v368, v369, v370) = (v302, v346, v108);
															break 'b63;
														}
													}
													'l63: loop {
														'b71: {
															v371 = any(&v368);
															if v371 {
																v379 = clt_r(v369, v370);
																v380 = and_r(v368, v379);
																v381 = any(&v380);
																if v381 {
																	v385 = R([{ let r = 0usize; vshlq_u32(add_r(v369, v370).0[r], vdupq_n_s32(-1)) }]);
																	v386 = i704186f7687b117e(cx, fp.wrapping_add(9728), v380, a0, v67, v385, v296);
																	v388 = R([{ let r = 0usize; vcleq_s32(vreinterpretq_s32_u32(v386.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
																	v389 = and_r(v380, v388);
																	v390 = bic_r(v380, v388);
																	v392 = bsl_r(v389, add_r(v385, splat(1u32 as u32)), v369);
																	v393 = bsl_r(v390, v385, v370);
																	(v368, v369, v370) = (v380, v392, v393);
																	continue 'l63;
																} else {
																	break 'b71;
																}
															} else {
																break 'b71;
															}
														}
														v375 = bsl_r(v302, add_r(v287, sub_r(v369, v346)), v287);
														v376 = orr_r(v288, v302);
														(v340, v341) = (v376, v375);
														break 'b56;
													}
												}
											} else {
												(v340, v341) = (v288, v287);
												break 'b56;
											}
										}
										v342 = bic_r(v289, v340);
										v343 = any(&v342);
										if v343 {
											v396 = fla((fp as u64).wrapping_add(9728), 80);
											cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v342, 80);
											v398 = fla((fp as u64).wrapping_add(9792), 80);
											v399 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
											v400 = v399;
											v401 = bic_r(v342, v400);
											v402 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
											v404 = lda_u32(add64(v402, splat64(36u64 as u64)), v401);
											v405 = bsl_r(v401, v404, splat(0u32 as u32));
											(v408, v409, v410) = (v342, 0u32, splat(4294967295u32 as u32));
											'l64: loop {
												'b74: {
													v411 = any(&v408);
													if v411 {
														v415 = clt_r(splat(v409 as u32), v405);
														v418 = and_r(v415, ceq_r(v410, splat(4294967295u32 as u32)));
														v419 = and_r(v408, v418);
														v420 = any(&v419);
														if v420 {
															v423 = i649d2490b33c610e(cx, fp.wrapping_add(9728), v419, v67, v409);
															v425 = lda_u32(add64(v423, splat64(4u64 as u64)), v419);
															v426 = ceq_r(v425, splat(2u32 as u32));
															v427 = v426;
															v428 = and_r(v419, v427);
															v430 = lda_u32(add64(v423, splat64(0u64 as u64)), v428);
															v431 = lda_u32(v247, v428);
															v433 = and_r(v426, cge_r(v430, v431));
															(v436, v437, v438) = (v419, 0u32, v433);
															'l75: loop {
																'b84: {
																	v439 = any(&v436);
																	if v439 {
																		v448 = lda_u32(v247, v436);
																		v451 = and_r(clt_r(splat(v437 as u32), v448), v438);
																		v452 = and_r(v436, v451);
																		v453 = any(&v452);
																		if v453 {
																			v456 = add64(v423, splat64(8u64 as u64));
																			v460 = lda_u16(add64(v456, splat64(((2u32.wrapping_mul(v437) as u64)) as u64)), v452);
																			v461 = v460;
																			v463 = lda_u64(add64(a0, splat64(280u64 as u64)), v452);
																			v465 = (4u32.wrapping_mul(v437) as u64);
																			v470 = bsl_r(v452, ceq_r(v461, and_r((lo::<1, 2>(shr64(v463, (v465 as u32) % 64))), splat(15u32 as u32))), v438);
																			if v453 {
																				v473 = v437.wrapping_add(1u32);
																				(v436, v437, v438) = (v452, v473, v470);
																				continue 'l75;
																			} else {
																				v441 = v470;
																				break 'b84;
																			}
																		} else {
																			v441 = v438;
																			break 'b84;
																		}
																	} else {
																		v441 = v438;
																		break 'b84;
																	}
																}
																'b95: {
																	v443 = ceq_r(v441, R([vdupq_n_u32(0); 1]));
																	v444 = and_r(v419, v443);
																	v445 = bic_r(v419, v444);
																	v446 = any(&v445);
																	if v446 {
																		i77b1319e6655d45d(cx, fp.wrapping_add(9728), v445, a0, v423);
																		v477 = lda_u32(v270, v445);
																		v478 = lda_u32(v272, v445);
																		v480 = bsl_r(v445, sub_r(v477, v478), v410);
																		v483 = v480;
																		break 'b95;
																	} else {
																		v483 = v410;
																		break 'b95;
																	}
																}
																if v420 {
																	v485 = v409.wrapping_add(1u32);
																	(v408, v409, v410) = (v419, v485, v483);
																	continue 'l64;
																} else {
																	v413 = v483;
																	break 'b74;
																}
															}
														} else {
															v413 = v410;
															break 'b74;
														}
													} else {
														v413 = v410;
														break 'b74;
													}
												}
												if v343 {
													'b87: {
														v488 = ceq_r(v413, splat(4294967295u32 as u32));
														v489 = v488;
														v490 = and_r(v342, v489);
														v491 = lda_u32(v247, v490);
														v493 = and_r(v488, ceq_r(v491, splat(1u32 as u32)));
														v495 = and_r(v493, ne64(v105, splat64(0u64 as u64)));
														v498 = and_r(v495, cne_r(v106, splat(2u32 as u32)));
														v499 = and_r(v342, v498);
														v500 = any(&v499);
														if v500 {
															v504 = lda_u64(add64(a0, splat64(280u64 as u64)), v499);
															v508 = i5a70367540d01442(cx, fp.wrapping_add(9728), v499, v105, and_r((lo::<1, 2>(shr64(v504, (0u64 as u32) % 64))), splat(15u32 as u32)));
															v510 = v508;
															v512 = ne64(v510, splat64(0u64 as u64));
															v513 = and_r(v499, v512);
															v514 = any(&v513);
															if v514 {
																'b96: {
																	v527 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(9728), v513, a0, 0u32);
																	v528 = (l64(v510)[first(&v513) & 7] as u64);
																	v530 = eq64(v510, splat64(v528 as u64));
																	v531 = bic_r(v513, v530);
																	v532 = any(&v531);
																	if v532 {
																		v535 = (fp as u64).wrapping_add(8192);
																		v536 = (fp as u64).wrapping_add(11264);
																		i6efeb631b02c8474(cx, fp.wrapping_add(9728), v513, v510, v527, v535.wrapping_sub(v536));
																		break 'b96;
																	} else {
																		v540 = (fp as u64).wrapping_add(8192);
																		v541 = (fp as u64).wrapping_add(11264);
																		ie7c733ed2abe4811(cx, fp.wrapping_add(9728), v513, v528, v527, v540.wrapping_sub(v541));
																		break 'b96;
																	}
																}
																v545 = fla((fp as u64).wrapping_add(8196), 8);
																v546 = ld_u32(((fp as u64).wrapping_add(8196)) as *const u8, iota(0), 8);
																v547 = fla((fp as u64).wrapping_add(8192), 8);
																v548 = ld_u32(((fp as u64).wrapping_add(8192)) as *const u8, iota(0), 8);
																v550 = bsl_r(v513, sub_r(v546, v548), v413);
																v517 = v550;
																break 'b87;
															} else {
																v517 = v413;
																break 'b87;
															}
														} else {
															v517 = v413;
															break 'b87;
														}
													}
													cpyb((fp as u64).wrapping_add(9728), (fp as u64).wrapping_add(768), &v342, 80);
													v519 = cne_r(ld_u8(((fp as u64).wrapping_add(9792)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
													v520 = v519;
													v521 = bic_r(v342, v520);
													v522 = ld_u64(((fp as u64).wrapping_add(9728)) as *const u8, iota(0), 80);
													v524 = lda_u32(add64(v522, splat64(36u64 as u64)), v521);
													v525 = bsl_r(v521, v524, splat(0u32 as u32));
													(v552, v553, v554) = (v342, 0u32, v517);
													'l94: loop {
														'b103: {
															v555 = any(&v552);
															if v555 {
																v565 = clt_r(splat(v553 as u32), v525);
																v568 = and_r(v565, ceq_r(v554, splat(4294967295u32 as u32)));
																v569 = and_r(v552, v568);
																v570 = any(&v569);
																if v570 {
																	v573 = i649d2490b33c610e(cx, fp.wrapping_add(9728), v569, v67, v553);
																	v575 = lda_u32(add64(v573, splat64(4u64 as u64)), v569);
																	v576 = ceq_r(v575, splat(0u32 as u32));
																	v577 = v576;
																	v578 = and_r(v569, v577);
																	v580 = lda_u32(add64(v573, splat64(0u64 as u64)), v578);
																	v581 = lda_u32(v247, v578);
																	v583 = and_r(v576, ceq_r(v580, v581));
																	(v586, v587, v588) = (v569, 0u32, v583);
																	'l104: loop {
																		'b109: {
																			v589 = any(&v586);
																			if v589 {
																				v598 = lda_u32(v247, v586);
																				v601 = and_r(clt_r(splat(v587 as u32), v598), v588);
																				v602 = and_r(v586, v601);
																				v603 = any(&v602);
																				if v603 {
																					v606 = add64(v573, splat64(8u64 as u64));
																					v610 = lda_u16(add64(v606, splat64(((2u32.wrapping_mul(v587) as u64)) as u64)), v602);
																					v611 = v610;
																					v613 = lda_u64(add64(a0, splat64(280u64 as u64)), v602);
																					v615 = (4u32.wrapping_mul(v587) as u64);
																					v620 = bsl_r(v602, ceq_r(v611, and_r((lo::<1, 2>(shr64(v613, (v615 as u32) % 64))), splat(15u32 as u32))), v588);
																					if v603 {
																						v623 = v587.wrapping_add(1u32);
																						(v586, v587, v588) = (v602, v623, v620);
																						continue 'l104;
																					} else {
																						v591 = v620;
																						break 'b109;
																					}
																				} else {
																					v591 = v588;
																					break 'b109;
																				}
																			} else {
																				v591 = v588;
																				break 'b109;
																			}
																		}
																		'b115: {
																			v593 = ceq_r(v591, R([vdupq_n_u32(0); 1]));
																			v594 = and_r(v569, v593);
																			v595 = bic_r(v569, v594);
																			v596 = any(&v595);
																			if v596 {
																				(v630, v631, v632) = (v595, 0u32, splat64(2611923443488327891u64 as u64));
																				'l114: loop {
																					'b122: {
																						v633 = any(&v630);
																						if v633 {
																							v640 = lda_u32(v247, v630);
																							v642 = clt_r(splat(v631 as u32), v640);
																							v643 = and_r(v630, v642);
																							v644 = any(&v643);
																							if v644 {
																								v647 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(9728), v643, a0, v631);
																								v649 = i11a3743c438184c4(cx, fp.wrapping_add(9728), v643, v103, 0u32, v632, v647);
																								v650 = bsl_w(v643, v649, v632);
																								if v644 {
																									v653 = v631.wrapping_add(1u32);
																									(v630, v631, v632) = (v643, v653, v650);
																									continue 'l114;
																								} else {
																									v635 = v650;
																									break 'b122;
																								}
																							} else {
																								v635 = v632;
																								break 'b122;
																							}
																						} else {
																							v635 = v632;
																							break 'b122;
																						}
																					}
																					v636 = if23ee77c1f628c2b(cx, fp.wrapping_add(9728), v595, v103, 0u32, v553, v635);
																					v638 = bsl_r(v595, (lo::<1, 2>(v636)), v554);
																					v628 = v638;
																					break 'b115;
																				}
																			} else {
																				v628 = v554;
																				break 'b115;
																			}
																		}
																		if v570 {
																			v656 = v553.wrapping_add(1u32);
																			(v552, v553, v554) = (v569, v656, v628);
																			continue 'l94;
																		} else {
																			v557 = v628;
																			break 'b103;
																		}
																	}
																} else {
																	v557 = v554;
																	break 'b103;
																}
															} else {
																v557 = v554;
																break 'b103;
															}
														}
														v559 = ceq_r(v557, splat(4294967295u32 as u32));
														v560 = bic_r(v342, v559);
														v563 = bsl_r(v342, add_r(v341, bsl_r(v560, v557, v112)), v341);
														(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v563);
														continue 'l1;
													}
												} else {
													(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v341);
													continue 'l1;
												}
											}
										} else {
											(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v341);
											continue 'l1;
										}
									}
								} else {
									(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v287);
									continue 'l1;
								}
							} else {
								(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v276);
								continue 'l1;
							}
						} else {
							(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
							continue 'l1;
						}
					} else {
						(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v136);
						continue 'l1;
					}
				} else {
					(v47, v48, v49, v50, v51, v52, v53, v54, v55, v56, v57, v58) = (v63, v109, v103, v104, v105, v106, v107, v108, v109, v110, v111, v58);
					continue 'l1;
				}
			} else {
				return v58;
			}
		} else {
			return v58;
		}
	}
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia75d465138eaf28c(cx: Cx) {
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
	ife77f9e335bb55ee(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_head_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia782eaa078647f57(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v13: R<1>;
	let mut v20: i64;
	let mut v24: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: u64;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: u64;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: u64;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: u64;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: u64;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	'b5: {
		v2 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = 0i64;
		v24 = (l64(a0)[first(&v2) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v2, v26);
		v28 = (l64(a1)[first(&v2) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v2, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v2) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v2, v35);
		v37 = orr_r(v32, v36);
		v38 = (l64(a3)[first(&v2) & 7] as u64);
		v40 = eq64(a3, splat64(v38 as u64));
		v41 = bic_r(v2, v40);
		v42 = orr_r(v37, v41);
		v43 = (l64(a4)[first(&v2) & 7] as u64);
		v45 = eq64(a4, splat64(v43 as u64));
		v46 = bic_r(v2, v45);
		v47 = orr_r(v42, v46);
		v48 = (l64(a5)[first(&v2) & 7] as u64);
		v50 = eq64(a5, splat64(v48 as u64));
		v51 = bic_r(v2, v50);
		v52 = orr_r(v47, v51);
		v53 = (l64(a6)[first(&v2) & 7] as u64);
		v55 = eq64(a6, splat64(v53 as u64));
		v56 = bic_r(v2, v55);
		v57 = orr_r(v52, v56);
		v58 = any(&v57);
		if v58 {
			'b8: {
				v60 = add64(a6, splat64(324u64 as u64));
				v61 = lda_u32(v60, v2);
				v68 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v2);
				v70 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v2);
				v75 = lda_u32_o(add64(a1, cat_w(add_r(v70, mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v2);
				v79 = lda_u32_o(add64(a1, cat_w(add_r(v75, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
				v81 = cne_r(v79, splat(0u32 as u32));
				v82 = and_r(v2, v81);
				v83 = any(&v82);
				if v83 {
					'b9: {
						v89 = fla((fp as u64).wrapping_add(38912), 280);
						v90 = (l64(a0)[first(&v82) & 7] as u64);
						v92 = eq64(a0, splat64(v90 as u64));
						v93 = bic_r(v82, v92);
						v94 = (l64(a1)[first(&v82) & 7] as u64);
						v96 = eq64(a1, splat64(v94 as u64));
						v97 = bic_r(v82, v96);
						v98 = orr_r(v93, v97);
						v99 = (l64(a4)[first(&v82) & 7] as u64);
						v101 = eq64(a4, splat64(v99 as u64));
						v102 = bic_r(v82, v101);
						v103 = orr_r(v98, v102);
						v104 = (l64(a6)[first(&v82) & 7] as u64);
						v106 = eq64(a6, splat64(v104 as u64));
						v107 = bic_r(v82, v106);
						v108 = orr_r(v103, v107);
						v109 = (l64(a5)[first(&v82) & 7] as u64);
						v111 = eq64(a5, splat64(v109 as u64));
						v112 = bic_r(v82, v111);
						v113 = orr_r(v108, v112);
						v114 = any(&v113);
						if v114 {
							v122 = (fp as u64).wrapping_add(38912);
							v123 = (fp as u64).wrapping_add(76288);
							i290747b49306b5ba(cx, fp.wrapping_add(57344), v82, a0, a1, a4, a6, a5, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32), v122.wrapping_sub(v123));
							break 'b9;
						} else {
							v127 = (fp as u64).wrapping_add(38912);
							v128 = (fp as u64).wrapping_add(76288);
							i1ad986be3ef3ea2c(cx, fp.wrapping_add(57344), v82, v90, v94, v99, v104, v109, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32, v127.wrapping_sub(v128));
							break 'b9;
						}
					}
					v132 = fla((fp as u64).wrapping_add(48128), 4);
					v134 = fla((fp as u64).wrapping_add(9472), 280);
					cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(38912), &v82, 280);
					v140 = i4c51fa14824d8c0a(cx, fp.wrapping_add(30720), v82, v134, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
					(v117, v118) = (v82, v140);
					break 'b8;
				} else {
					(v117, v118) = (v13, splat64(v20 as u64));
					break 'b8;
				}
			}
			v119 = bic_r(v2, v117);
			v120 = any(&v119);
			if v120 {
				'b14: {
					v142 = lda_u32(v60, v119);
					v149 = lda_u32_o(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v142, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
					v150 = fla((fp as u64).wrapping_add(18688), 176);
					v152 = lda_u64_o(add64(a5, splat64(24u64 as u64)), v119);
					v153 = fla((fp as u64).wrapping_add(24320), 176);
					v154 = (l64(a0)[first(&v119) & 7] as u64);
					v156 = eq64(a0, splat64(v154 as u64));
					v157 = bic_r(v119, v156);
					v158 = (l64(a2)[first(&v119) & 7] as u64);
					v160 = eq64(a2, splat64(v158 as u64));
					v161 = bic_r(v119, v160);
					v162 = orr_r(v157, v161);
					v163 = (l64(a3)[first(&v119) & 7] as u64);
					v165 = eq64(a3, splat64(v163 as u64));
					v166 = bic_r(v119, v165);
					v167 = orr_r(v162, v166);
					v168 = (l64(v152)[first(&v119) & 7] as u64);
					v170 = eq64(v152, splat64(v168 as u64));
					v171 = bic_r(v119, v170);
					v172 = orr_r(v167, v171);
					v173 = any(&v172);
					if v173 {
						v176 = (fp as u64).wrapping_add(24320);
						v177 = (fp as u64).wrapping_add(48640);
						ic9c484560956f021(cx, fp.wrapping_add(30720), v119, a0, a2, v149, a3, v152, v176.wrapping_sub(v177));
						break 'b14;
					} else {
						v181 = (fp as u64).wrapping_add(24320);
						v182 = (fp as u64).wrapping_add(48640);
						i3959b3b1f2ef42e8(cx, fp.wrapping_add(30720), v119, v154, v158, v149, v163, v168, v181.wrapping_sub(v182));
						break 'b14;
					}
				}
				cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(24320), &v119, 176);
				v193 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v149), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v119);
				v194 = v193;
				v199 = i4656ce22fd0184e3(cx, fp.wrapping_add(30720), v119, a1, v150, v194, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
				v200 = bsl_w(v119, v199, v118);
				v87 = v200;
				break 'b5;
			} else {
				v87 = v118;
				break 'b5;
			}
		} else {
			v85 = i8d257710c2df28ad(cx, fp.wrapping_add(0), v2, v24, v28, v33, v38, v43, v48, v53, a7, a8, a9);
			v87 = v85;
			break 'b5;
		}
	}
	return v87;
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia785dece079b7405(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_docs_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia832ef476e1c3c63(cx: Cx) {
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
	i4cf7bb0eeeaabca8(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

