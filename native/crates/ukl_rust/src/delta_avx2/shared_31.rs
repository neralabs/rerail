//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b34066bfb3c4fce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: u64;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v162: R<2>;
	let mut v166: R<2>;
	let mut v117: bool;
	let mut v149: R<1>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v119: R<2>;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v128: R<1>;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v187: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v189: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v190: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v208: R<1>;
	let mut v215: bool;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v217: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v238: R<1>;
	let mut v239: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v258: R<1>;
	let mut v261: R<2>;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v289: R<1>;
	let mut v290: R<2>;
	let mut v294: R<1>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v304: bool;
	let mut v322: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<1>;
	'b5: {
		v4 = k;
		v20 = 0i64;
		v25 = (l64(a0)[first(&v4) & 7] as u64);
		v27 = eq64(a0, splat64(v25 as u64));
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			v32 = ceq_r(a5, splat(4294967295u32 as u32));
			v33 = and_r(v4, v32);
			v34 = bic_r(v4, v33);
			v35 = any(&v34);
			if v35 {
				(v43, v44, v45, v46, v47, v48, v49) = (v34, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
				'l6: loop {
					'b11: {
						v50 = any(&v43);
						if v50 {
							v58 = add64(a0, splat64(176u64 as u64));
							v59 = lda_u64(v58, v43);
							v63 = lda_u32(add64(v59, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v43);
							v64 = clt_r(v44, v63);
							v67 = and_r(v64, clt_r(v45, splat(2u32 as u32)));
							v68 = and_r(v43, v67);
							v69 = any(&v68);
							if v69 {
								'b18: {
									v72 = add64(a0, splat64(184u64 as u64));
									v73 = lda_u64(v72, v68);
									v74 = i992161e2b8aa0bb2(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v68, v73, a2, v44);
									v75 = lda_u64(v58, v68);
									v79 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44))));
									v82 = lda_u32(add64(v75, cat_w(v79, R([vdupq_n_u32(0); 1]))), v68);
									v83 = ceq_r(v74, splat(4294967295u32 as u32));
									v84 = cne_r(v82, splat(1u32 as u32));
									v86 = and_r(v84, cne_r(v82, splat(4u32 as u32)));
									v90 = orr_r(v83, and_r(v86, cne_r(v82, splat(5u32 as u32))));
									v91 = and_r(v68, v90);
									v92 = bic_r(v68, v91);
									v93 = bic_r(v92, v33);
									v94 = any(&v93);
									if v94 {
										'b21: {
											v98 = ceq_r(v82, splat(1u32 as u32));
											v99 = and_r(v93, v98);
											v100 = bic_r(v93, v98);
											v101 = any(&v99);
											if v101 {
												v112 = lda_u64(v72, v99);
												v113 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v99, a0, v112, a2, a3, a4, v44);
												v116 = v113;
												break 'b21;
											} else {
												v116 = splat64(v20 as u64);
												break 'b21;
											}
										}
										'b28: {
											v117 = any(&v100);
											if v117 {
												v119 = lda_u64(v58, v100);
												v123 = lda_u32(add64(v119, cat_w(add_r(v79, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v100);
												v124 = cat_w(v123, R([vdupq_n_u32(0); 1]));
												v128 = lda_u32(add64(v119, cat_w(add_r(v79, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v100);
												v133 = bsl_w(v100, orr_r(v124, shl64(cat_w(v128, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v116);
												v136 = v133;
												break 'b28;
											} else {
												v136 = v116;
												break 'b28;
											}
										}
										v138 = ceq_r(v45, splat(0u32 as u32));
										v139 = and_r(v93, v138);
										v140 = bic_r(v93, v138);
										v141 = bsl_r(v139, v74, v46);
										v142 = bsl_w(v139, v136, v47);
										v143 = bsl_r(v140, v74, v48);
										v144 = bsl_w(v140, v136, v49);
										v146 = bsl_r(v93, add_r(v45, splat(1u32 as u32)), v45);
										(v104, v105, v106, v107, v108) = (v146, v141, v142, v143, v144);
										break 'b18;
									} else {
										(v104, v105, v106, v107, v108) = (v45, v46, v47, v48, v49);
										break 'b18;
									}
								}
								v109 = bic_r(v68, v33);
								v110 = any(&v109);
								if v110 {
									v149 = bsl_r(v109, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47, v48, v49) = (v109, v149, v104, v105, v106, v107, v108);
									continue 'l6;
								} else {
									(v52, v53, v54, v55, v56) = (v104, v105, v107, v106, v108);
									break 'b11;
								}
							} else {
								(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
								break 'b11;
							}
						} else {
							(v52, v53, v54, v55, v56) = (v45, v46, v48, v47, v49);
							break 'b11;
						}
					}
					if v35 {
						'b24: {
							v152 = fla((cx.fp as u64).wrapping_add(11776), 368);
							v153 = fla((cx.fp as u64).wrapping_add(23552), 368);
							v154 = (l64(a0)[first(&v34) & 7] as u64);
							v156 = eq64(a0, splat64(v154 as u64));
							v157 = bic_r(v34, v156);
							v158 = any(&v157);
							if v158 {
								i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, a0, a5);
								v162 = fla((cx.fp as u64).wrapping_add(55296), 368);
								cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v34, 368);
								break 'b24;
							} else {
								i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v154, a5);
								v166 = fla((cx.fp as u64).wrapping_add(55296), 368);
								cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v34, 368);
								break 'b24;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v34, 368);
						v170 = fla((cx.fp as u64).wrapping_add(12080), 368);
						{ let i = words1(iota(0)); stj_u32(v34, v52, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v172 = fla((cx.fp as u64).wrapping_add(12056), 368);
						v173 = cat_w(v53, R([vdupq_n_u32(0); 1]));
						{ let i = words1(iota(0)); stj_u64(v34, orr_r(v173, shl64(cat_w(v54, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v178 = fla((cx.fp as u64).wrapping_add(12040), 368);
						{ let i = words1(iota(0)); stj_u64(v34, v55, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v180 = fla((cx.fp as u64).wrapping_add(12048), 368);
						{ let i = words1(iota(0)); stj_u64(v34, v56, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
						v182 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v34, v152);
						(v184, v185, v186) = (v34, v182, splat(4294967295u32 as u32));
						'l27: loop {
							'b33: {
								v187 = any(&v184);
								if v187 {
									v193 = cne_r(v185, splat(4294967295u32 as u32));
									v194 = and_r(v184, v193);
									v195 = any(&v194);
									if v195 {
										'b37: {
											v199 = cge_r(v185, v186);
											v200 = and_r(v194, v199);
											v201 = bic_r(v194, v200);
											v202 = bic_r(v201, v33);
											v203 = any(&v202);
											if v203 {
												(v212, v213, v214) = (v202, splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
												'l36: loop {
													'b44: {
														v215 = any(&v212);
														if v215 {
															v222 = add64(a0, splat64(176u64 as u64));
															v223 = lda_u64(v222, v212);
															v227 = lda_u32(add64(v223, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v212);
															v230 = and_r(clt_r(v213, v227), v214);
															v231 = and_r(v212, v230);
															v232 = any(&v231);
															if v232 {
																'b47: {
																	v238 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v213))));
																	v239 = lda_u64(v222, v231);
																	v242 = lda_u32(add64(v239, cat_w(v238, R([vdupq_n_u32(0); 1]))), v231);
																	v244 = ceq_r(v242, splat(3u32 as u32));
																	v245 = and_r(v231, v244);
																	v246 = bic_r(v231, v244);
																	v247 = any(&v245);
																	if v247 {
																		v250 = add64(a0, splat64(184u64 as u64));
																		v251 = lda_u64(v250, v245);
																		v252 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v251, a2, a5, v185, v213);
																		v253 = lda_u64(v250, v245);
																		v254 = lda_u64(v222, v245);
																		v258 = lda_u32(add64(v254, cat_w(add_r(v238, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v245);
																		v261 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v245, a0, v253, a2, a5, v185, and_r(R(core::array::from_fn(|r| vshlq_u32(v258.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																		v263 = bsl_r(v245, eq64(v252, v261), v214);
																		v266 = v263;
																		break 'b47;
																	} else {
																		v266 = v214;
																		break 'b47;
																	}
																}
																'b52: {
																	v267 = any(&v246);
																	if v267 {
																		'b53: {
																			v269 = ceq_r(v242, splat(4u32 as u32));
																			v272 = orr_r(v269, ceq_r(v242, splat(5u32 as u32)));
																			v273 = and_r(v246, v272);
																			v274 = bic_r(v246, v272);
																			v275 = any(&v273);
																			if v275 {
																				v283 = lda_u64(add64(a0, splat64(184u64 as u64)), v273);
																				v284 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v273, a0, v283, a2, a5, v185, v213);
																				v285 = lda_u64(v222, v273);
																				v289 = lda_u32(add64(v285, cat_w(add_r(v238, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
																				v290 = cat_w(v289, R([vdupq_n_u32(0); 1]));
																				v294 = lda_u32(add64(v285, cat_w(add_r(v238, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v273);
																				v300 = bsl_r(v273, eq64(v284, orr_r(v290, shl64(cat_w(v294, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v266);
																				v303 = v300;
																				break 'b53;
																			} else {
																				v303 = v266;
																				break 'b53;
																			}
																		}
																		v304 = any(&v274);
																		if v304 {
																			v307 = ceq_r(v242, splat(1u32 as u32));
																			v308 = and_r(v274, v307);
																			v309 = any(&v308);
																			if v309 {
																				v312 = add64(a0, splat64(184u64 as u64));
																				v313 = lda_u64(v312, v308);
																				v314 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v313, a2, a5, v185, v213);
																				v315 = lda_u64(v312, v308);
																				v316 = i549ad5b78dae6ff1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v308, a0, v315, a2, a3, a4, v213);
																				v318 = bsl_r(v308, eq64(v314, v316), v303);
																				v278 = v318;
																				break 'b52;
																			} else {
																				v278 = v303;
																				break 'b52;
																			}
																		} else {
																			v278 = v303;
																			break 'b52;
																		}
																	} else {
																		v278 = v266;
																		break 'b52;
																	}
																}
																v279 = bic_r(v231, v33);
																v280 = any(&v279);
																if v280 {
																	v322 = bsl_r(v279, add_r(v213, splat(1u32 as u32)), v213);
																	(v212, v213, v214) = (v279, v322, v278);
																	continue 'l36;
																} else {
																	v217 = v278;
																	break 'b44;
																}
															} else {
																v217 = v214;
																break 'b44;
															}
														} else {
															v217 = v214;
															break 'b44;
														}
													}
													v218 = v217;
													v219 = and_r(v202, v218);
													v220 = bsl_r(v219, v185, v186);
													v208 = v220;
													break 'b37;
												}
											} else {
												v208 = v186;
												break 'b37;
											}
										}
										v209 = bic_r(v194, v33);
										v210 = any(&v209);
										if v210 {
											v325 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, v152);
											v326 = bsl_r(v209, v325, v185);
											(v184, v185, v186) = (v209, v326, v208);
											continue 'l27;
										} else {
											v189 = v208;
											break 'b33;
										}
									} else {
										v189 = v186;
										break 'b33;
									}
								} else {
									v189 = v186;
									break 'b33;
								}
							}
							v190 = bsl_r(v34, v189, splat(4294967295u32 as u32));
							v39 = v190;
							break 'b5;
						}
					} else {
						v39 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v39 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v37 = i96b5e8d7b0c7938a(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v25, a1, a2, a3, a4, a5);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b458a862af93e81(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = iee6163a1869e7e0c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = ic756881228b446f3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i83fbe63767af9055(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `wv_xwalk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b5a06ea35253336(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: bool, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u32;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v68: u32;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v282: u64;
	let mut v283: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v315: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v324: R<1>;
	let mut v325: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v139: R<1>;
	let mut v142: R<1>;
	let mut v333: bool;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v410: R<1>;
	let mut v413: R<1>;
	let mut v416: R<1>;
	let mut v419: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v348: u64;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: bool;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v353: R<1>;
	let mut v460: R<2>;
	let mut v461: R<2>;
	let mut v463: R<2>;
	let mut v466: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v457: R<1>;
	let mut v458: bool;
	let mut v181: bool;
	let mut v356: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: bool;
	let mut v474: bool;
	let mut v526: u64;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v365: R<2>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v533: R<1>;
	let mut v536: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v537: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v387: R<1>;
	let mut v496: R<1>;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v544: bool;
	let mut v212: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v274: R<1>;
	let mut v277: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v506: bool;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: bool;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v508: R<1>;
	let mut v509: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v233: R<1>;
	let mut v234: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v515: R<1>;
	let mut v516: bool;
	let mut v562: R<1>;
	let mut v611: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: bool;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v565: R<1>;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v571: R<1>;
	let mut v573: R<1>;
	let mut v576: R<1>;
	let mut v626: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v633: R<1>;
	let mut v636: R<1>;
	let mut v637: R<1>;
	let mut v638: bool;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v581: R<1>;
	let mut v583: R<1>;
	let mut v586: R<1>;
	let mut v641: R<2>;
	let mut v643: R<2>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v629: R<1>;
	let mut v630: R<1>;
	let mut v631: bool;
	let mut v587: R<1>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v651: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v662: R<1>;
	let mut v663: R<1>;
	let mut v664: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v593: R<1>;
	let mut v594: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: R<1>;
	let mut v665: bool;
	let mut v657: R<1>;
	let mut v658: bool;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: bool;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v608: R<1>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v683: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v781: bool;
	let mut v691: bool;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: bool;
	let mut v783: R<1>;
	let mut v784: R<1>;
	let mut v785: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: bool;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v786: R<1>;
	let mut v787: R<1>;
	let mut v696: R<1>;
	let mut v697: R<2>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v799: R<1>;
	let mut v711: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: bool;
	let mut v714: R<1>;
	let mut v715: R<1>;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: bool;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v812: R<1>;
	let mut v722: R<2>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v726: R<1>;
	let mut v729: R<1>;
	let mut v813: R<1>;
	let mut v814: R<1>;
	let mut v815: bool;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v817: R<1>;
	let mut v819: R<1>;
	let mut v822: R<1>;
	let mut v734: R<1>;
	let mut v736: R<1>;
	let mut v739: R<1>;
	let mut v823: R<1>;
	let mut v824: R<1>;
	let mut v825: bool;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v742: bool;
	let mut v827: R<1>;
	let mut v829: R<1>;
	let mut v832: R<1>;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v749: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v835: R<1>;
	let mut v836: R<1>;
	let mut v837: bool;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v752: R<1>;
	let mut v753: R<1>;
	let mut v754: bool;
	let mut v839: R<1>;
	let mut v840: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v756: R<1>;
	let mut v757: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v849: R<1>;
	let mut v850: R<1>;
	let mut v846: R<1>;
	let mut v847: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v763: R<1>;
	let mut v764: bool;
	let mut v854: R<1>;
	let mut v771: R<1>;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v36 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v39 = add_r(a1, splat(4u32 as u32));
		v42 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v3, v39), 1);
		v43 = i73dc7f157f8ff9a4(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v3, v32, v42);
		v45 = ceq_r(v43, splat(4294967295u32 as u32));
		v46 = and_r(v3, v45);
		v47 = bic_r(v3, v46);
		v48 = any(&v47);
		if v48 {
			'b8: {
				v50 = add_r(a1, splat(12u32 as u32));
				v52 = add64(splat64(v34 as u64), cat_w(v50, R([vdupq_n_u32(0); 1])));
				v53 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v47, v50), 1);
				v57 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v53.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(2u32 as u32));
				v58 = and_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					'b11: {
						v64 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v58, v50), 1);
						v66 = and_r(R(core::array::from_fn(|r| vshlq_u32(v64.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32));
						v67 = v36.wrapping_add(324u64);
						v68 = (((v67 as u64)) as *const u32).read_unaligned();
						v75 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v68.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v77 = i2dbf28f81189af90(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v58, a0, v43, v66, ((v75 as i32)));
						v78 = a0.wrapping_add(208u64);
						v79 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v58, v32, v78, v43);
						v81 = ceq_r(v77, splat(4294967295u32 as u32));
						v82 = and_r(v58, v81);
						v83 = any(&v82);
						if v83 {
							'b14: {
								v93 = cne_r(v79, splat(4294967295u32 as u32));
								v94 = and_r(v82, v93);
								v95 = bic_r(v82, v93);
								v96 = any(&v94);
								if v96 {
									v104 = i3981f2b7c72a7d84(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v94, a0, a1, v79, a2, a3, a4, 0u32);
									v107 = v104;
									break 'b14;
								} else {
									v107 = splat(v14 as u32);
									break 'b14;
								}
							}
							v109 = bsl_r(v82, bsl_r(v95, splat(0u32 as u32), v107), splat(0u32 as u32));
							v110 = orr_r(v46, v82);
							(v99, v100) = (v110, v109);
							break 'b11;
						} else {
							(v99, v100) = (v46, splat(0u32 as u32));
							break 'b11;
						}
					}
					v101 = bic_r(v58, v99);
					v102 = any(&v101);
					if v102 {
						v112 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v101, v50), 1);
						v115 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v112.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(4u32 as u32));
						v119 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v43), splat(2u32 as u32))));
						v122 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v101, v119), 1);
						v125 = and_r(v115, ceq_r(v122, splat(4294967295u32 as u32)));
						v126 = and_r(v101, v125);
						v127 = bsl_r(v126, splat(0u32 as u32), v100);
						v128 = orr_r(v99, v126);
						v129 = bic_r(v101, v128);
						v130 = any(&v129);
						if v130 {
							'b29: {
								v133 = v115;
								v134 = and_r(v129, v133);
								v135 = bic_r(v129, v133);
								v136 = any(&v134);
								if v136 {
									v139 = ifc0c15a0162a79e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v134, a0, v122);
									v142 = v139;
									break 'b29;
								} else {
									v142 = splat(v14 as u32);
									break 'b29;
								}
							}
							'b41: {
								v143 = bsl_r(v135, splat(0u32 as u32), v142);
								v144 = i01799f110b9c0336(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, v32, v78, v43);
								v145 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v129, v50), 1);
								v148 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v145.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(255u32 as u32)), splat(3u32 as u32));
								v149 = v148;
								v150 = and_r(v129, v149);
								v151 = any(&v150);
								if v151 {
									v153 = (((v67 as u64)) as *const u32).read_unaligned();
									v160 = (((v36.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v38).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v163 = bsl_r(v150, splat(if ((((v160 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v148);
									v166 = v163;
									break 'b41;
								} else {
									v166 = v148;
									break 'b41;
								}
							}
							v167 = fla((cx.fp as u64).wrapping_add(12544), 368);
							v168 = fla((cx.fp as u64).wrapping_add(24320), 368);
							ifd1affbf6739c015(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, a0, a1, v43, v77);
							v170 = fla((cx.fp as u64).wrapping_add(72192), 368);
							cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(72192), &v129, 368);
							cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(24320), &v129, 368);
							i333f8871fe7b8dd9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, splat64(a0 as u64), v167, v43, v144);
							v174 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v129, v167);
							(v176, v177, v178, v179, v180) = (v129, v174, v128, splat(0u32 as u32), v127);
							'l47: loop {
								'b62: {
									v181 = any(&v176);
									if v181 {
										v190 = cne_r(v177, splat(4294967295u32 as u32));
										v191 = and_r(v176, v190);
										v192 = any(&v191);
										if v192 {
											'b81: {
												v195 = and_r(v191, v133);
												v196 = any(&v195);
												if v196 {
													'b87: {
														v199 = cge_r(v177, v143);
														v200 = v199;
														v201 = bic_r(v195, v200);
														v202 = any(&v201);
														if v202 {
															v212 = i05b415f2a6b9e5bc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v201, a0, v122, v177);
															v214 = bsl_r(v201, ceq_r(v212, R([vdupq_n_u32(0); 1])), v199);
															v217 = v214;
															break 'b87;
														} else {
															v217 = v199;
															break 'b87;
														}
													}
													v218 = bsl_r(v195, v217, v115);
													v205 = v218;
													break 'b81;
												} else {
													v205 = v115;
													break 'b81;
												}
											}
											'b98: {
												v206 = v205;
												v207 = and_r(v191, v206);
												v208 = bic_r(v191, v207);
												v209 = bic_r(v208, v178);
												v210 = any(&v209);
												if v210 {
													v220 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v209, a0, a1, v43, v77, v177);
													v222 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
													v223 = and_r(v209, v222);
													v224 = orr_r(v207, v223);
													v225 = bic_r(v209, v224);
													v226 = bic_r(v225, v178);
													v227 = any(&v226);
													if v227 {
														'b115: {
															v236 = cne_r(v144, splat(4294967295u32 as u32));
															v237 = v236;
															v238 = and_r(v226, v237);
															v239 = any(&v238);
															if v239 {
																v242 = i946c35a37d2e14f8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v238, a0, v32, v78, v43, v144, v77, v177, v166);
																v244 = bsl_r(v238, ceq_r(v242, R([vdupq_n_u32(0); 1])), v236);
																v247 = v244;
																break 'b115;
															} else {
																v247 = v236;
																break 'b115;
															}
														}
														v248 = v247;
														v249 = and_r(v226, v248);
														v250 = orr_r(v224, v249);
														v251 = bic_r(v226, v250);
														v252 = bic_r(v251, v178);
														v253 = any(&v252);
														if v253 {
															v255 = i0632b0a8d97cb4e1(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v252, a0, a1, v177, (1i64 as i32), a3, a4, v179);
															v256 = bsl_r(v252, v255, v179);
															if a2 {
																v259 = bsl_r(v252, v255, v180);
																v260 = orr_r(v178, v252);
																(v230, v231, v232) = (v260, v256, v259);
																break 'b98;
															} else {
																(v230, v231, v232) = (v178, v256, v180);
																break 'b98;
															}
														} else {
															(v230, v231, v232) = (v178, v179, v180);
															break 'b98;
														}
													} else {
														(v230, v231, v232) = (v178, v179, v180);
														break 'b98;
													}
												} else {
													(v230, v231, v232) = (v178, v179, v180);
													break 'b98;
												}
											}
											v233 = bic_r(v191, v230);
											v234 = any(&v233);
											if v234 {
												v263 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v233, v167);
												v264 = bsl_r(v233, v263, v177);
												(v176, v177, v178, v179, v180) = (v233, v264, v230, v231, v232);
												continue 'l47;
											} else {
												(v183, v184, v185) = (v230, v231, v232);
												break 'b62;
											}
										} else {
											(v183, v184, v185) = (v178, v179, v180);
											break 'b62;
										}
									} else {
										(v183, v184, v185) = (v178, v179, v180);
										break 'b62;
									}
								}
								v186 = bic_r(v129, v183);
								v187 = any(&v186);
								if v187 {
									'b90: {
										v268 = cne_r(v144, splat(4294967295u32 as u32));
										v269 = and_r(v186, v268);
										v270 = bic_r(v186, v268);
										v271 = any(&v269);
										if v271 {
											v274 = i7dc5f03ac489e355(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v269, a0, a1, v144, a2, a3, a4, v184);
											v277 = v274;
											break 'b90;
										} else {
											v277 = splat(v14 as u32);
											break 'b90;
										}
									}
									v279 = bsl_r(v186, bsl_r(v270, v184, v277), v185);
									v280 = orr_r(v183, v186);
									(v86, v87, v88) = (v280, v279, v184);
									break 'b8;
								} else {
									(v86, v87, v88) = (v183, v185, v184);
									break 'b8;
								}
							}
						} else {
							(v86, v87, v88) = (v128, v127, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v86, v87, v88) = (v99, v100, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v86, v87, v88) = (v46, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v89 = bic_r(v47, v86);
			v90 = any(&v89);
			if v90 {
				'b23: {
					v282 = a0.wrapping_add(208u64);
					v283 = i2d0e441889a7799d(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v89, v32, v282, v43);
					v285 = cne_r(v283, splat(4294967295u32 as u32));
					v286 = and_r(v89, v285);
					v287 = any(&v286);
					if v287 {
						v290 = fla((cx.fp as u64).wrapping_add(37376), 56);
						cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v282 as u64); 8], &v286, 56);
						v292 = fla((cx.fp as u64).wrapping_add(37384), 56);
						v293 = ld_u64(((cx.fp as u64).wrapping_add(37384)) as *const u8, iota(0), 56);
						v298 = lda_u32(add64(v293, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v283)), R([vdupq_n_u32(0); 1]))), v286);
						v299 = if90499e9e7c45400(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v286, v282, v283);
						v301 = cge_r(v298, v299);
						v302 = and_r(v286, v301);
						v303 = bsl_r(v302, splat(0u32 as u32), v87);
						v304 = orr_r(v86, v302);
						v305 = bic_r(v286, v304);
						v306 = any(&v305);
						if v306 {
							v315 = fla((cx.fp as u64).wrapping_add(43008), 56);
							cpy(at((cx.fp as u64).wrapping_add(43008), iota(0), 56), [(v282 as u64); 8], &v305, 56);
							v317 = ld_u64(((cx.fp as u64).wrapping_add(43008)) as *const u8, iota(0), 56);
							v318 = fla((cx.fp as u64).wrapping_add(43040), 56);
							v319 = ld_u32(((cx.fp as u64).wrapping_add(43040)) as *const u8, iota(0), 56);
							v324 = lda_u32(add64(v317, mul64(cat_w(add_r(v319, v283), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v305);
							v325 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(45568), ..cx }, v305, a0, v324);
							(v328, v329, v330, v331, v332) = (v305, v298, v304, v88, v303);
							'l26: loop {
								'b38: {
									v333 = any(&v328);
									if v333 {
										v343 = clt_r(v329, v299);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											'b48: {
												v348 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v344, a0);
												if ((v348 != 0u64)) {
													{ let b = bits(&v344); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v348.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b65: {
												v356 = i2bc12d26b8ba681e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v344, splat64(a0 as u64), a1, v325, v329);
												v358 = ceq_r(v356, R([vdupq_n_u32(0); 1]));
												v359 = and_r(v344, v358);
												v360 = bic_r(v344, v359);
												v361 = bic_r(v360, v330);
												v362 = any(&v361);
												if v362 {
													v365 = lda_u64(add64(v325, splat64(600u64 as u64)), v361);
													v371 = lda_u32(add64(v325, add64(v365, cat_w(mul_r(splat(4u32 as u32), v329), R([vdupq_n_u32(0); 1])))), v361);
													v372 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v361, a0, a1, v329, v371, a3, a4, v331);
													v373 = bsl_r(v361, v372, v331);
													if a2 {
														v382 = bsl_r(v361, v372, v332);
														v383 = orr_r(v330, v361);
														(v376, v377, v378) = (v383, v373, v382);
														break 'b65;
													} else {
														(v376, v377, v378) = (v330, v373, v332);
														break 'b65;
													}
												} else {
													(v376, v377, v378) = (v330, v331, v332);
													break 'b65;
												}
											}
											v379 = bic_r(v344, v376);
											v380 = any(&v379);
											if v380 {
												v387 = bsl_r(v379, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329, v330, v331, v332) = (v379, v387, v376, v377, v378);
												continue 'l26;
											} else {
												(v335, v336, v337) = (v376, v377, v378);
												break 'b38;
											}
										} else {
											(v335, v336, v337) = (v330, v331, v332);
											break 'b38;
										}
									} else {
										(v335, v336, v337) = (v330, v331, v332);
										break 'b38;
									}
								}
								v338 = bic_r(v305, v335);
								v339 = bsl_r(v338, v336, v337);
								v340 = orr_r(v335, v338);
								(v309, v310, v311) = (v340, v339, v336);
								break 'b23;
							}
						} else {
							(v309, v310, v311) = (v304, v303, v88);
							break 'b23;
						}
					} else {
						(v309, v310, v311) = (v86, v87, v88);
						break 'b23;
					}
				}
				v312 = bic_r(v89, v309);
				v313 = any(&v312);
				if v313 {
					v390 = fla((cx.fp as u64).wrapping_add(37376), 56);
					cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 56), [(v282 as u64); 8], &v312, 56);
					v392 = fla((cx.fp as u64).wrapping_add(37416), 56);
					v393 = ld_u32(((cx.fp as u64).wrapping_add(37416)) as *const u8, iota(0), 56);
					v394 = cle_r(v393, splat(1u32 as u32));
					v395 = v394;
					v396 = bic_r(v312, v395);
					v397 = fla((cx.fp as u64).wrapping_add(37420), 56);
					v398 = ld_u32(((cx.fp as u64).wrapping_add(37420)) as *const u8, iota(0), 56);
					v402 = ceq_r(orr_r(v394, ceq_r(v398, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
					v403 = and_r(v312, v402);
					v404 = bsl_r(v403, splat(0u32 as u32), v310);
					v405 = orr_r(v309, v403);
					v406 = bic_r(v312, v405);
					v407 = any(&v406);
					if v407 {
						'b46: {
							v410 = mul_r(splat(8u32 as u32), v43);
							v413 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(2u32 as u32))));
							v416 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v413), 1);
							v419 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v410, splat(3u32 as u32))));
							v422 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v406, v419), 1);
							v423 = ifc0c15a0162a79e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, a0, v416);
							v424 = ld_u32((0u64.wrapping_add((v34 as u64))) as *const u8, ix_on(v406, v50), 1);
							v428 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v424.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
							v429 = bic_r(v406, v428);
							v431 = bsl_r(v429, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
							v432 = i3c634472b4301852(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, a0);
							v433 = v431;
							v434 = i2ea221656c5735b0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, v282, v433, splat(if v432 { u32::MAX } else { 0 }));
							v435 = sub_r(R([vdupq_n_u32(0); 1]), v433);
							v436 = i2ea221656c5735b0(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v406, v282, v435, splat(if v432 { u32::MAX } else { 0 }));
							v438 = ceq_r(v422, splat(4294967295u32 as u32));
							v439 = and_r(v406, v438);
							v440 = any(&v439);
							if v440 {
								v443 = ceq_r(v416, splat(4294967295u32 as u32));
								v446 = orr_r(v443, ceq_r(v436, R([vdupq_n_u32(0); 1])));
								v447 = and_r(v439, v446);
								v448 = bsl_r(v447, splat(0u32 as u32), v404);
								v449 = orr_r(v405, v447);
								v450 = bic_r(v439, v449);
								v451 = any(&v450);
								if v451 {
									v460 = fla((cx.fp as u64).wrapping_add(12800), 368);
									v461 = fla((cx.fp as u64).wrapping_add(24576), 368);
									i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, a0, v416);
									v463 = fla((cx.fp as u64).wrapping_add(55296), 368);
									cpyb((cx.fp as u64).wrapping_add(24576), (cx.fp as u64).wrapping_add(55296), &v450, 368);
									cpyb((cx.fp as u64).wrapping_add(12800), (cx.fp as u64).wrapping_add(24576), &v450, 368);
									v466 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v450, v460);
									(v469, v470, v471, v472, v473) = (v450, v466, v449, v311, v448);
									'l49: loop {
										'b68: {
											v474 = any(&v469);
											if v474 {
												v484 = cne_r(v470, splat(4294967295u32 as u32));
												v485 = and_r(v469, v484);
												v486 = any(&v485);
												if v486 {
													'b84: {
														v489 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v485, a0, a1, v43, v416, v470);
														v490 = ceq_r(v489, R([vdupq_n_u32(0); 1]));
														v491 = v490;
														v492 = bic_r(v485, v491);
														v493 = any(&v492);
														if v493 {
															v496 = i9db6c7090e1ba5a6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v492, a0, a1, v43, v470, (-1i64 as i32));
															v498 = bsl_r(v492, ceq_r(v496, R([vdupq_n_u32(0); 1])), v490);
															v501 = v498;
															break 'b84;
														} else {
															v501 = v490;
															break 'b84;
														}
													}
													'b101: {
														v502 = v501;
														v503 = and_r(v485, v502);
														v504 = bic_r(v485, v503);
														v505 = bic_r(v504, v471);
														v506 = any(&v505);
														if v506 {
															v508 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v505, a0, a1, v470, v435, a3, a4, v472);
															v509 = bsl_r(v505, v508, v472);
															if a2 {
																v518 = bsl_r(v505, v508, v473);
																v519 = orr_r(v471, v505);
																(v512, v513, v514) = (v519, v509, v518);
																break 'b101;
															} else {
																(v512, v513, v514) = (v471, v509, v473);
																break 'b101;
															}
														} else {
															(v512, v513, v514) = (v471, v472, v473);
															break 'b101;
														}
													}
													v515 = bic_r(v485, v512);
													v516 = any(&v515);
													if v516 {
														v522 = ic1ced8b7caa224dc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v515, v460);
														v523 = bsl_r(v515, v522, v470);
														(v469, v470, v471, v472, v473) = (v515, v523, v512, v513, v514);
														continue 'l49;
													} else {
														(v476, v477, v478) = (v512, v513, v514);
														break 'b68;
													}
												} else {
													(v476, v477, v478) = (v471, v472, v473);
													break 'b68;
												}
											} else {
												(v476, v477, v478) = (v471, v472, v473);
												break 'b68;
											}
										}
										v479 = bic_r(v450, v476);
										v480 = bsl_r(v479, v477, v478);
										v481 = orr_r(v476, v479);
										(v454, v455, v456) = (v481, v477, v480);
										break 'b46;
									}
								} else {
									(v454, v455, v456) = (v449, v311, v448);
									break 'b46;
								}
							} else {
								(v454, v455, v456) = (v405, v311, v404);
								break 'b46;
							}
						}
						v457 = bic_r(v406, v454);
						v458 = any(&v457);
						if v458 {
							'b69: {
								v526 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v457, a0);
								v527 = v434;
								v528 = and_r(v457, v527);
								v529 = bic_r(v457, v527);
								v530 = any(&v528);
								if v530 {
									v533 = ifc0c15a0162a79e8(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v528, a0, v422);
									v536 = v533;
									break 'b69;
								} else {
									v536 = splat(v14 as u32);
									break 'b69;
								}
							}
							v537 = bsl_r(v529, v423, v536);
							(v539, v540, v541, v542, v543) = (v457, v423, v454, v455, v456);
							'l78: loop {
								'b95: {
									v544 = any(&v539);
									if v544 {
										v553 = clt_r(v540, v537);
										v554 = and_r(v539, v553);
										v555 = any(&v554);
										if v555 {
											'b112: {
												if ((v526 != 0u64)) {
													{ let b = bits(&v554); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
													break 'b112;
												} else {
													break 'b112;
												}
											}
											'b121: {
												v565 = i05b415f2a6b9e5bc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v554, a0, v422, v540);
												v566 = ceq_r(v565, R([vdupq_n_u32(0); 1]));
												v567 = v566;
												v568 = bic_r(v554, v567);
												v569 = any(&v568);
												if v569 {
													v571 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v568, a0, a1, v43, v422, v540);
													v573 = bsl_r(v568, ceq_r(v571, R([vdupq_n_u32(0); 1])), v566);
													v576 = v573;
													break 'b121;
												} else {
													v576 = v566;
													break 'b121;
												}
											}
											'b131: {
												v577 = v576;
												v578 = bic_r(v554, v577);
												v579 = any(&v578);
												if v579 {
													v581 = i9db6c7090e1ba5a6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v578, a0, a1, v43, v540, (1i64 as i32));
													v583 = bsl_r(v578, ceq_r(v581, R([vdupq_n_u32(0); 1])), v576);
													v586 = v583;
													break 'b131;
												} else {
													v586 = v576;
													break 'b131;
												}
											}
											'b140: {
												v587 = v586;
												v588 = and_r(v554, v587);
												v589 = bic_r(v554, v588);
												v590 = bic_r(v589, v541);
												v591 = any(&v590);
												if v591 {
													v593 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v590, a0, a1, v540, v433, a3, a4, v542);
													v594 = bsl_r(v590, v593, v542);
													if a2 {
														v603 = bsl_r(v590, v593, v543);
														v604 = orr_r(v541, v590);
														(v597, v598, v599) = (v604, v594, v603);
														break 'b140;
													} else {
														(v597, v598, v599) = (v541, v594, v543);
														break 'b140;
													}
												} else {
													(v597, v598, v599) = (v541, v542, v543);
													break 'b140;
												}
											}
											v600 = bic_r(v554, v597);
											v601 = any(&v600);
											if v601 {
												v608 = bsl_r(v600, add_r(v540, splat(1u32 as u32)), v540);
												(v539, v540, v541, v542, v543) = (v600, v608, v597, v598, v599);
												continue 'l78;
											} else {
												(v546, v547, v548) = (v597, v598, v599);
												break 'b95;
											}
										} else {
											(v546, v547, v548) = (v541, v542, v543);
											break 'b95;
										}
									} else {
										(v546, v547, v548) = (v541, v542, v543);
										break 'b95;
									}
								}
								v549 = bic_r(v457, v546);
								v550 = any(&v549);
								if v550 {
									v611 = ceq_r(v416, splat(4294967295u32 as u32));
									v614 = orr_r(v611, ceq_r(v436, R([vdupq_n_u32(0); 1])));
									v615 = and_r(v549, v614);
									v616 = bsl_r(v615, v547, v548);
									v617 = orr_r(v546, v615);
									v618 = bic_r(v549, v617);
									v619 = any(&v618);
									if v619 {
										(v624, v625) = (v618, v422);
										'l118: loop {
											'b130: {
												v626 = any(&v624);
												if v626 {
													v633 = cne_r(v625, splat(4294967295u32 as u32));
													v636 = and_r(v633, cne_r(v625, v416));
													v637 = and_r(v624, v636);
													v638 = any(&v637);
													if v638 {
														v641 = fla((cx.fp as u64).wrapping_add(13312), 80);
														ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v637, a0, v625);
														v643 = fla((cx.fp as u64).wrapping_add(46080), 80);
														cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(46080), &v637, 80);
														v646 = ld_u32(((cx.fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
														v647 = bsl_r(v637, v646, v625);
														v648 = bic_r(v637, v617);
														(v624, v625) = (v648, v647);
														continue 'l118;
													} else {
														break 'b130;
													}
												} else {
													break 'b130;
												}
											}
											'b137: {
												v629 = ceq_r(v625, v416);
												v630 = and_r(v618, v629);
												v631 = any(&v630);
												if v631 {
													v651 = bsl_r(v630, v422, v625);
													(v660, v661, v662, v663, v664) = (v630, v651, v617, v547, v616);
													'l136: loop {
														'b149: {
															v665 = any(&v660);
															if v665 {
																v672 = cne_r(v661, v416);
																v673 = and_r(v660, v672);
																v674 = any(&v673);
																if v674 {
																	v677 = fla((cx.fp as u64).wrapping_add(13312), 80);
																	v678 = fla((cx.fp as u64).wrapping_add(15872), 80);
																	ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v673, a0, v661);
																	v680 = fla((cx.fp as u64).wrapping_add(46080), 80);
																	cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(46080), &v673, 80);
																	cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(15872), &v673, 80);
																	v683 = i32c571bda306fdb9(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v673, v677);
																	(v686, v687, v688, v689, v690) = (v673, splat(0u32 as u32), v662, v663, v664);
																	'l151: loop {
																		'b161: {
																			v691 = any(&v686);
																			if v691 {
																				v702 = clt_r(v687, v683);
																				v703 = and_r(v686, v702);
																				v704 = any(&v703);
																				if v704 {
																					'b167: {
																						if ((v526 != 0u64)) {
																							{ let b = bits(&v703); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																							break 'b167;
																						} else {
																							break 'b167;
																						}
																					}
																					'b173: {
																						v714 = iee0bb7b62a824bbc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v703, splat64(a0 as u64), v677, v687);
																						v715 = ceq_r(v714, splat(4294967295u32 as u32));
																						v717 = orr_r(v715, cge_r(v714, v423));
																						v718 = v717;
																						v719 = bic_r(v703, v718);
																						v720 = any(&v719);
																						if v720 {
																							v722 = fla((cx.fp as u64).wrapping_add(13364), 80);
																							v723 = ld_u32(((cx.fp as u64).wrapping_add(13364)) as *const u8, iota(0), 80);
																							v724 = i05b415f2a6b9e5bc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v719, a0, v723, v714);
																							v726 = bsl_r(v719, ceq_r(v724, R([vdupq_n_u32(0); 1])), v717);
																							v729 = v726;
																							break 'b173;
																						} else {
																							v729 = v717;
																							break 'b173;
																						}
																					}
																					'b179: {
																						v730 = v729;
																						v731 = bic_r(v703, v730);
																						v732 = any(&v731);
																						if v732 {
																							v734 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v731, a0, a1, v43, v416, v714);
																							v736 = bsl_r(v731, ceq_r(v734, R([vdupq_n_u32(0); 1])), v729);
																							v739 = v736;
																							break 'b179;
																						} else {
																							v739 = v729;
																							break 'b179;
																						}
																					}
																					'b185: {
																						v740 = v739;
																						v741 = bic_r(v703, v740);
																						v742 = any(&v741);
																						if v742 {
																							v744 = i9db6c7090e1ba5a6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v741, a0, a1, v43, v714, (-1i64 as i32));
																							v746 = bsl_r(v741, ceq_r(v744, R([vdupq_n_u32(0); 1])), v739);
																							v749 = v746;
																							break 'b185;
																						} else {
																							v749 = v739;
																							break 'b185;
																						}
																					}
																					'b195: {
																						v750 = v749;
																						v751 = and_r(v703, v750);
																						v752 = bic_r(v703, v751);
																						v753 = bic_r(v752, v688);
																						v754 = any(&v753);
																						if v754 {
																							v756 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v753, a0, a1, v714, v435, a3, a4, v689);
																							v757 = bsl_r(v753, v756, v689);
																							if a2 {
																								v766 = bsl_r(v753, v756, v690);
																								v767 = orr_r(v688, v753);
																								(v760, v761, v762) = (v767, v757, v766);
																								break 'b195;
																							} else {
																								(v760, v761, v762) = (v688, v757, v690);
																								break 'b195;
																							}
																						} else {
																							(v760, v761, v762) = (v688, v689, v690);
																							break 'b195;
																						}
																					}
																					v763 = bic_r(v703, v760);
																					v764 = any(&v763);
																					if v764 {
																						v771 = bsl_r(v763, add_r(v687, splat(1u32 as u32)), v687);
																						(v686, v687, v688, v689, v690) = (v763, v771, v760, v761, v762);
																						continue 'l151;
																					} else {
																						(v693, v694, v695) = (v760, v761, v762);
																						break 'b161;
																					}
																				} else {
																					(v693, v694, v695) = (v688, v689, v690);
																					break 'b161;
																				}
																			} else {
																				(v693, v694, v695) = (v688, v689, v690);
																				break 'b161;
																			}
																		}
																		v696 = bic_r(v673, v693);
																		v697 = fla((cx.fp as u64).wrapping_add(13364), 80);
																		v698 = ld_u32(((cx.fp as u64).wrapping_add(13364)) as *const u8, iota(0), 80);
																		v699 = bsl_r(v696, v698, v661);
																		(v660, v661, v662, v663, v664) = (v696, v699, v693, v694, v695);
																		continue 'l136;
																	}
																} else {
																	break 'b149;
																}
															} else {
																break 'b149;
															}
														}
														v667 = bic_r(v630, v662);
														v668 = bsl_r(v667, v663, v664);
														v669 = orr_r(v662, v667);
														(v654, v655, v656) = (v669, v663, v668);
														break 'b137;
													}
												} else {
													(v654, v655, v656) = (v617, v547, v616);
													break 'b137;
												}
											}
											v657 = bic_r(v618, v654);
											v658 = any(&v657);
											if v658 {
												(v776, v777, v778, v779, v780) = (v657, splat(0u32 as u32), v654, v655, v656);
												'l150: loop {
													'b158: {
														v781 = any(&v776);
														if v781 {
															v790 = clt_r(v777, v423);
															v791 = and_r(v776, v790);
															v792 = any(&v791);
															if v792 {
																'b166: {
																	if ((v526 != 0u64)) {
																		{ let b = bits(&v791); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v526.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																		break 'b166;
																	} else {
																		break 'b166;
																	}
																}
																'b172: {
																	v802 = i05b415f2a6b9e5bc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v791, a0, v416, v777);
																	v803 = ceq_r(v802, R([vdupq_n_u32(0); 1]));
																	v804 = v803;
																	v805 = bic_r(v791, v804);
																	v806 = any(&v805);
																	if v806 {
																		v808 = i05b415f2a6b9e5bc(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v805, a0, v422, v777);
																		v809 = bsl_r(v805, v808, v803);
																		v812 = v809;
																		break 'b172;
																	} else {
																		v812 = v803;
																		break 'b172;
																	}
																}
																'b178: {
																	v813 = v812;
																	v814 = bic_r(v791, v813);
																	v815 = any(&v814);
																	if v815 {
																		v817 = ib466152a1f6ed672(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v814, a0, a1, v43, v416, v777);
																		v819 = bsl_r(v814, ceq_r(v817, R([vdupq_n_u32(0); 1])), v812);
																		v822 = v819;
																		break 'b178;
																	} else {
																		v822 = v812;
																		break 'b178;
																	}
																}
																'b184: {
																	v823 = v822;
																	v824 = bic_r(v791, v823);
																	v825 = any(&v824);
																	if v825 {
																		v827 = i9db6c7090e1ba5a6(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v824, a0, a1, v43, v777, (-1i64 as i32));
																		v829 = bsl_r(v824, ceq_r(v827, R([vdupq_n_u32(0); 1])), v822);
																		v832 = v829;
																		break 'b184;
																	} else {
																		v832 = v822;
																		break 'b184;
																	}
																}
																'b192: {
																	v833 = v832;
																	v834 = and_r(v791, v833);
																	v835 = bic_r(v791, v834);
																	v836 = bic_r(v835, v778);
																	v837 = any(&v836);
																	if v837 {
																		v839 = if2bf76b654d3116e(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v836, a0, a1, v777, v435, a3, a4, v779);
																		v840 = bsl_r(v836, v839, v779);
																		if a2 {
																			v849 = bsl_r(v836, v839, v780);
																			v850 = orr_r(v778, v836);
																			(v843, v844, v845) = (v850, v840, v849);
																			break 'b192;
																		} else {
																			(v843, v844, v845) = (v778, v840, v780);
																			break 'b192;
																		}
																	} else {
																		(v843, v844, v845) = (v778, v779, v780);
																		break 'b192;
																	}
																}
																v846 = bic_r(v791, v843);
																v847 = any(&v846);
																if v847 {
																	v854 = bsl_r(v846, add_r(v777, splat(1u32 as u32)), v777);
																	(v776, v777, v778, v779, v780) = (v846, v854, v843, v844, v845);
																	continue 'l150;
																} else {
																	(v783, v784, v785) = (v843, v844, v845);
																	break 'b158;
																}
															} else {
																(v783, v784, v785) = (v778, v779, v780);
																break 'b158;
															}
														} else {
															(v783, v784, v785) = (v778, v779, v780);
															break 'b158;
														}
													}
													v786 = bic_r(v657, v783);
													v787 = bsl_r(v786, v784, v785);
													v62 = v787;
													break 'b5;
												}
											} else {
												v62 = v656;
												break 'b5;
											}
										}
									} else {
										v62 = v616;
										break 'b5;
									}
								} else {
									v62 = v548;
									break 'b5;
								}
							}
						} else {
							v62 = v456;
							break 'b5;
						}
					} else {
						v62 = v404;
						break 'b5;
					}
				} else {
					v62 = v310;
					break 'b5;
				}
			} else {
				v62 = v87;
				break 'b5;
			}
		} else {
			v62 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v62;
}

/// `probe_of_words`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b6c1d7f777c99a1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<1>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v37: R<2>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v9 = fla((cx.fp as u64).wrapping_add(6656), 368);
		v10 = fla((cx.fp as u64).wrapping_add(18432), 368);
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			i6951f81a3737cc38(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, a0, a1);
			v18 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		} else {
			i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v0, v11, a1);
			v22 = fla((cx.fp as u64).wrapping_add(60416), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(60416), &v0, 368);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v0, 368);
	v26 = fla((cx.fp as u64).wrapping_add(6960), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a4, |j| (((cx.fp as u64).wrapping_add(6960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6832), 368);
	{ let i = words1(iota(0)); stj_u64(v0, a2, |j| (((cx.fp as u64).wrapping_add(6832)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(6956), 368);
	{ let i = words1(iota(0)); stj_u32(v0, a3, |j| (((cx.fp as u64).wrapping_add(6956)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	(v33, v34) = (v0, splat(0u32 as u32));
	'l4: loop {
		'b9: {
			v35 = any(&v33);
			if v35 {
				v41 = clt_r(v34, a4);
				v42 = and_r(v33, v41);
				v43 = any(&v42);
				if v43 {
					v46 = fla((cx.fp as u64).wrapping_add(6936), 368);
					v47 = cat_w(v34, R([vdupq_n_u32(0); 1]));
					v50 = shlv64(v47, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v34), R([vdupq_n_u32(0); 1]))), splat(63)));
					v51 = ld_u64(((cx.fp as u64).wrapping_add(6936)) as *const u8, iota(0), 368);
					{ let i = words1(iota(0)); stj_u64(v42, orr_r(v51, v50), |j| (((cx.fp as u64).wrapping_add(6936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					if v43 {
						v57 = bsl_r(v42, add_r(v34, splat(1u32 as u32)), v34);
						(v33, v34) = (v42, v57);
						continue 'l4;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v37 = fla((cx.fp as u64).wrapping_add(30720), 368);
		cpyb((cx.fp as u64).wrapping_add(30720), (cx.fp as u64).wrapping_add(6656), &v0, 368);
		return ;
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b7275070fe00267(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v69: R<2>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i853c46bf3755eefb(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, a0, splat(0u32 as u32));
				v39 = ife332af4612aac73(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, v38, a1);
				v41 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = ic9f8d201bb0106a8(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 1]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<1, 2>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<1, 2>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<1, 2>(cat_w(v43, R([vdupq_n_u32(0); 1]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = if29691db99f53473(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `phase_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf4e5aa191a7bee(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v43: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v158: R<2>;
	let mut v160: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v168: bool;
	let mut v203: u32;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<1>;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<1>;
	let mut v200: R<1>;
	v3 = k;
	v29 = lda_u64(a1, v3);
	v31 = lda_u32(add64(a1, splat64(28u64 as u64)), v3);
	v32 = 4u32.wrapping_mul(a3);
	v36 = lda_u32(add64(v29, cat_w(add_r(v31, splat(v32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	v37 = lda_u64(a1, v3);
	v39 = lda_u32(add64(a1, splat64(32u64 as u64)), v3);
	v43 = lda_u32(add64(v37, cat_w(add_r(v39, splat(v32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
	(v45, v46, v47) = (0u32, v36, v43);
	'l1: loop {
		'b6: {
			v50 = add_r(splat(a3.wrapping_mul(64u32).wrapping_add(v45) as u32), a4);
			v52 = clt_r(add_r(splat(v45 as u32), a4), splat(64u32 as u32));
			v53 = v52;
			v54 = and_r(v3, v53);
			v56 = lda_u32(add64(a0, splat64(212u64 as u64)), v54);
			v59 = and_r(v52, clt_r(v50, v56));
			v60 = and_r(v3, v59);
			v61 = bic_r(v3, v59);
			v62 = lda_u64(a1, v60);
			v64 = lda_u32(add64(a1, splat64(24u64 as u64)), v60);
			v65 = mul_r(splat(4u32 as u32), v50);
			v69 = lda_u32(add64(v62, cat_w(add_r(v64, v65), R([vdupq_n_u32(0); 1]))), v60);
			v70 = bsl_r(v61, splat((0i64 as i32) as u32), v69);
			v71 = fla((cx.fp as u64).wrapping_add(11520), 8);
			v73 = cne_r(v70, splat((0i64 as i32) as u32));
			v74 = bic_r(v3, v73);
			v75 = bsl_r(v74, splat(0u32 as u32), splat(1u32 as u32));
			v76 = fla((cx.fp as u64).wrapping_add(11776), 8);
			icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v75, a4, a5, a6);
			v78 = fla((cx.fp as u64).wrapping_add(17408), 8);
			cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(11520), (cx.fp as u64).wrapping_add(11776), &v3, 8);
			v81 = fla((cx.fp as u64).wrapping_add(12032), 8);
			v82 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v70.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
			v83 = v82;
			v84 = bic_r(v3, v83);
			v85 = bsl_r(v84, splat(0u32 as u32), splat(1u32 as u32));
			v86 = fla((cx.fp as u64).wrapping_add(12288), 8);
			icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, v85, a4, a5, a6);
			cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(17408), &v3, 8);
			cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(12288), &v3, 8);
			v90 = and_r(v3, v73);
			v91 = any(&v90);
			if v91 {
				'b7: {
					v93 = ld_u32(((cx.fp as u64).wrapping_add(11520)) as *const u8, iota(0), 8);
					v94 = add_r(v46, v93);
					v95 = ld_u32(((cx.fp as u64).wrapping_add(12032)) as *const u8, iota(0), 8);
					v96 = add_r(v47, v95);
					v97 = lda_u64(a1, v90);
					v98 = lda_u64(a1, v90);
					v100 = lda_u32(add64(a1, splat64(16u64 as u64)), v90);
					v102 = lda_u32(add64(a1, splat64(20u64 as u64)), v90);
					v104 = lda_u32(add64(v98, splat64(16u64 as u64)), v90);
					v106 = cne_r(v104, splat(0u32 as u32));
					v107 = bic_r(v90, v106);
					v112 = lda_u32(add64(v97, cat_w(add_r(bsl_r(v107, v100, v102), v65), R([vdupq_n_u32(0); 1]))), v90);
					v113 = lda_u64(a1, v90);
					v115 = lda_u32(add64(a1, splat64(36u64 as u64)), v90);
					v116 = mul_r(splat(4u32 as u32), v94);
					sta_u32(add64(v113, cat_w(add_r(v115, v116), R([vdupq_n_u32(0); 1]))), v90, v112);
					v121 = lda_u64(a1, v90);
					v123 = lda_u32(add64(a1, splat64(40u64 as u64)), v90);
					v126 = add64(v121, cat_w(add_r(v123, v116), R([vdupq_n_u32(0); 1])));
					v127 = bic_r(v90, v83);
					sta_u32(v126, v90, bsl_r(v127, splat(4294967295u32 as u32), splat(1u32 as u32)));
					v130 = lda_u64(a1, v90);
					v132 = lda_u32(add64(a1, splat64(48u64 as u64)), v90);
					sta_u32(add64(v130, cat_w(add_r(v132, v116), R([vdupq_n_u32(0); 1]))), v90, v96);
					v137 = and_r(v90, v83);
					v138 = add64(a0, splat64(184u64 as u64));
					v139 = lda_u64(v138, v137);
					v141 = lda_u32(add64(v139, splat64(12u64 as u64)), v137);
					v144 = and_r(v82, cne_r(v141, splat(0u32 as u32)));
					v145 = and_r(v90, v144);
					v146 = bic_r(v90, v144);
					v147 = any(&v145);
					if v147 {
						v158 = lda_u64(a1, v145);
						v160 = lda_u32(add64(a1, splat64(60u64 as u64)), v145);
						sta_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v145, v112);
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v168 = any(&v146);
				if v168 {
					v170 = and_r(v146, v83);
					v171 = any(&v170);
					if v171 {
						v174 = lda_u64(v138, v170);
						v176 = lda_u32(add64(v174, splat64(0u64 as u64)), v170);
						(v179, v180) = (v170, splat(0u32 as u32));
						'l18: loop {
							v181 = any(&v179);
							if v181 {
								v184 = clt_r(v180, v176);
								v185 = and_r(v179, v184);
								v186 = any(&v185);
								if v186 {
									v190 = lda_u64(add64(a2, splat64(336u64 as u64)), v185);
									v191 = lo::<1, 2>(v190);
									v192 = i5020cd2c0d51f938(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v185, a0, v112, v180);
									v193 = add_r(v191, splat(40u32 as u32));
									v194 = v192;
									v195 = (words1(v180)[first(&v185) & 7] as u32);
									v196 = i6c3a6102de66210b(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v185, a2, v193, v96, v195, v194);
									if v186 {
										v200 = bsl_r(v185, add_r(v180, splat(1u32 as u32)), v180);
										(v179, v180) = (v185, v200);
										continue 'l18;
									} else {
										break 'b6;
									}
								} else {
									break 'b6;
								}
							} else {
								break 'b6;
							}
						}
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v150 = fla((cx.fp as u64).wrapping_add(11524), 8);
		v151 = ld_u32(((cx.fp as u64).wrapping_add(11524)) as *const u8, iota(0), 8);
		v152 = add_r(v46, v151);
		v153 = fla((cx.fp as u64).wrapping_add(12036), 8);
		v154 = ld_u32(((cx.fp as u64).wrapping_add(12036)) as *const u8, iota(0), 8);
		v155 = add_r(v47, v154);
		v156 = any(&v3);
		if v156 {
			v203 = v45.wrapping_add(a5);
			if v156 {
				if ((v203 < 64u32)) {
					(v45, v46, v47) = (v203, v152, v155);
					continue 'l1;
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

/// `phase_segments`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c151fb127c09c74(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v76: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v103: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v121: R<1>;
	let mut v123: R<2>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v137: R<1>;
	'b3: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v16 = lda_u64(a1, v1);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v1);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v1);
		v22 = lda_u32(add64(v16, splat64(16u64 as u64)), v1);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v1, v24);
		v26 = bsl_r(v25, v18, v20);
		v27 = cgt_r(a2, splat(0u32 as u32));
		v28 = v27;
		v29 = and_r(v1, v28);
		v30 = any(&v29);
		if v30 {
			v32 = lda_u64(a1, v29);
			v38 = lda_u32(add64(v32, cat_w(add_r(v26, mul_r(splat(4u32 as u32), sub_r(a2, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v29);
			v39 = lda_u64(a1, v29);
			v44 = lda_u32(add64(v39, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v29);
			v45 = i5ac48c70227e5d27(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v29, a0, v38, v44);
			v47 = bsl_r(v29, ceq_r(v45, splat((0i64 as i32) as u32)), v27);
			v50 = v47;
			break 'b3;
		} else {
			v50 = v27;
			break 'b3;
		}
	}
	'b6: {
		v51 = v50;
		v52 = and_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lda_u64(a1, v52);
			v57 = lda_u32(add64(a1, splat64(24u64 as u64)), v52);
			sta_u32(add64(v55, cat_w(add_r(v57, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v52, splat((0i64 as i32) as u32));
			v65 = v52;
			break 'b6;
		} else {
			v65 = v7;
			break 'b6;
		}
	}
	v66 = bic_r(v1, v65);
	v67 = any(&v66);
	if v67 {
		(v71, v72, v73) = (v66, a2, splat((0i64 as i32) as u32));
		'l9: loop {
			'b14: {
				v74 = any(&v71);
				if v74 {
					'b17: {
						v85 = lda_u32(add64(a0, splat64(212u64 as u64)), v71);
						v86 = clt_r(v72, v85);
						v87 = v86;
						v88 = and_r(v71, v87);
						v89 = any(&v88);
						if v89 {
							'b20: {
								v92 = ceq_r(v72, a2);
								v93 = v92;
								v94 = bic_r(v88, v93);
								v95 = any(&v94);
								if v95 {
									v103 = lda_u64(a1, v94);
									v108 = lda_u32(add64(v103, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v94);
									v109 = lda_u64(a1, v94);
									v114 = lda_u32(add64(v109, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v94);
									v115 = i5ac48c70227e5d27(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v94, a0, v108, v114);
									v117 = bsl_r(v94, ceq_r(v115, splat((0i64 as i32) as u32)), v92);
									v120 = v117;
									break 'b20;
								} else {
									v120 = v92;
									break 'b20;
								}
							}
							v121 = bsl_r(v88, v120, v86);
							v98 = v121;
							break 'b17;
						} else {
							v98 = v86;
							break 'b17;
						}
					}
					v99 = v98;
					v100 = and_r(v71, v99);
					v101 = any(&v100);
					if v101 {
						v123 = lda_u64(a1, v100);
						v128 = lda_u32(add64(v123, cat_w(add_r(v26, mul_r(splat(4u32 as u32), v72)), R([vdupq_n_u32(0); 1]))), v100);
						v129 = i90841d5c9aa3dfb8(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v100, a0, v128);
						v131 = bsl_r(v100, add_r(v73, v129), v73);
						v132 = bic_r(v100, v65);
						v133 = any(&v132);
						if v133 {
							v137 = bsl_r(v132, add_r(v72, splat(1u32 as u32)), v72);
							(v71, v72, v73) = (v132, v137, v131);
							continue 'l9;
						} else {
							v76 = v131;
							break 'b14;
						}
					} else {
						v76 = v73;
						break 'b14;
					}
				} else {
					v76 = v73;
					break 'b14;
				}
			}
			'b23: {
				v77 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((-1i64 as i32) as u32).0[r]))));
				v78 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v76.0[r]), vreinterpretq_s32_u32(splat((1i64 as i32) as u32).0[r]))));
				v80 = orr_r(v77, v78);
				v81 = and_r(v66, v80);
				v82 = any(&v81);
				if v82 {
					v140 = lda_u64(a1, v81);
					{ let a = l64(add64(v140, splat64(8u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(1u32 as u32)); let b = bits(&v81); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					break 'b23;
				} else {
					break 'b23;
				}
			}
			v145 = lda_u64(a1, v66);
			v147 = lda_u32(add64(a1, splat64(24u64 as u64)), v66);
			v151 = add64(v145, cat_w(add_r(v147, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
			v152 = v77;
			v153 = bic_r(v66, v152);
			v154 = v78;
			v155 = bic_r(v153, v154);
			sta_u32(v151, v66, bsl_r(v153, bsl_r(v155, v76, splat((1i64 as i32) as u32)), splat((-1i64 as i32) as u32)));
			return ;
		}
	} else {
		return ;
	}
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1ccd8afc557e80(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, splat(a3 as u32)), splat(1u32 as u32));
			v25 = and_r(v22, splat(((!a3.wrapping_sub(1u32))) as u32));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, splat64(((a2 as u64)) as u64)));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, splat(a2 as u32))); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c37caa8f368747e(cx: Cx) {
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
	i5b4efd8037f4011f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c3a6102de66210b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = id97c161b2936e8f5(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i281b9682fe32e930(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v39); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `intern_made_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c3beed15ad6e98c(cx: Cx) {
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
	i932852663f42a908(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c4aff9ca6a4bf04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: u64;
	let mut v40: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: i64;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: R<1>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<2>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: i64;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v202: R<2>;
	let mut v203: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v212: u64;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<2>;
	let mut v253: u64;
	let mut v255: R<1>;
	let mut v260: R<1>;
	let mut v262: R<2>;
	let mut v263: R<1>;
	let mut v249: R<1>;
	let mut v251: R<2>;
	'b5: {
		v2 = k;
		v31 = ceq_r(a5, splat(0u32 as u32));
		v32 = and_r(v2, v31);
		v33 = bic_r(v2, v32);
		v34 = any(&v33);
		if v34 {
			v37 = ceq_r(a3, splat(6u32 as u32));
			v38 = and_r(v33, v37);
			v39 = a1.wrapping_add(16u64);
			v40 = (((base_on(&v38, (v39 as u64)) as u64)) as *const u64).read_unaligned();
			v41 = ceq_r(a5, splat(1u32 as u32));
			v42 = v41;
			v43 = bic_r(v38, v42);
			v44 = bsl_r(v43, splat(324u32 as u32), splat(320u32 as u32));
			v47 = ld_u32(base_on(&v38, 0u64.wrapping_add((v40 as u64))), ix_on(v38, v44), 1);
			v49 = bsl_w(v38, cat_w(v47, R([vdupq_n_u32(0); 1])), a2);
			v50 = orr_r(v32, v38);
			v51 = bic_r(v33, v50);
			v52 = any(&v51);
			if v52 {
				'b8: {
					v57 = cle_r(a3, splat(1u32 as u32));
					v58 = ceq_r(a5, splat(2u32 as u32));
					v60 = and_r(v57, v58);
					v61 = and_r(v51, v60);
					v62 = any(&v61);
					if v62 {
						v65 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v61, a1, a4);
						v68 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v65, splat(65535u32 as u32))));
						v71 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v68), 1);
						v73 = bsl_w(v61, cat_w(v71, R([vdupq_n_u32(0); 1])), v49);
						v74 = orr_r(v50, v61);
						(v77, v78) = (v74, v73);
						break 'b8;
					} else {
						(v77, v78) = (v50, v49);
						break 'b8;
					}
				}
				v79 = bic_r(v51, v77);
				v80 = any(&v79);
				if v80 {
					'b13: {
						v82 = ceq_r(a3, splat(0u32 as u32));
						v83 = ceq_r(a5, splat(3u32 as u32));
						v85 = and_r(v82, v83);
						v86 = and_r(v79, v85);
						v87 = any(&v86);
						if v87 {
							v90 = a1.wrapping_add(8u64);
							v91 = (((v90 as u64)) as *const u64).read_unaligned();
							v92 = a1.wrapping_add(40u64);
							v93 = (((v90 as u64)) as *const u64).read_unaligned();
							v94 = ie071c19671407830(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v86, v91, v92, v93, a4);
							v96 = bsl_w(v86, cat_w(v94, R([vdupq_n_u32(0); 1])), v78);
							v97 = orr_r(v77, v86);
							(v100, v101) = (v97, v96);
							break 'b13;
						} else {
							(v100, v101) = (v77, v78);
							break 'b13;
						}
					}
					v102 = bic_r(v79, v100);
					v103 = any(&v102);
					if v103 {
						'b18: {
							v107 = and_r(v82, ceq_r(a5, splat(4u32 as u32)));
							v108 = and_r(v102, v107);
							v109 = any(&v108);
							if v109 {
								v112 = a1.wrapping_add(8u64);
								v113 = (((v112 as u64)) as *const u64).read_unaligned();
								v114 = a1.wrapping_add(40u64);
								v115 = (((v112 as u64)) as *const u64).read_unaligned();
								v116 = i20173d7e6929ab06(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v108, v113, v114, v115, a4);
								v118 = bsl_w(v108, cat_w(v116, R([vdupq_n_u32(0); 1])), v101);
								v119 = orr_r(v100, v108);
								(v122, v123) = (v119, v118);
								break 'b18;
							} else {
								(v122, v123) = (v100, v101);
								break 'b18;
							}
						}
						v124 = bic_r(v102, v122);
						v125 = any(&v124);
						if v125 {
							'b23: {
								v127 = ceq_r(a3, splat(2u32 as u32));
								v128 = ceq_r(a3, splat(3u32 as u32));
								v131 = and_r(orr_r(v127, v128), v41);
								v132 = and_r(v124, v131);
								v133 = any(&v132);
								if v133 {
									v136 = ifb0d717f49ab727a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v132, a1, a4);
									v138 = ceq_r(v136, splat(4294967295u32 as u32));
									v139 = bic_r(v132, v138);
									v140 = ((-1i64 as i32) as i64);
									v143 = bsl_w(v132, bsl_w(v139, cat_w(v136, R([vdupq_n_u32(0); 1])), splat64(v140 as u64)), v123);
									v144 = orr_r(v122, v132);
									(v147, v148) = (v144, v143);
									break 'b23;
								} else {
									(v147, v148) = (v122, v123);
									break 'b23;
								}
							}
							v149 = bic_r(v124, v147);
							v150 = any(&v149);
							if v150 {
								'b28: {
									v153 = and_r(v127, v58);
									v154 = and_r(v149, v153);
									v155 = any(&v154);
									if v155 {
										v158 = i739ca91fcaa49d09(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v154, a1, a4);
										v164 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v158, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v167 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v154, v164), 1);
										v169 = bsl_w(v154, cat_w(v167, R([vdupq_n_u32(0); 1])), v148);
										v170 = orr_r(v147, v154);
										(v173, v174) = (v170, v169);
										break 'b28;
									} else {
										(v173, v174) = (v147, v148);
										break 'b28;
									}
								}
								v175 = bic_r(v149, v173);
								v176 = any(&v175);
								if v176 {
									'b35: {
										v179 = and_r(v128, v83);
										v180 = and_r(v175, v179);
										v181 = any(&v180);
										if v181 {
											'b36: {
												v184 = ifb0d717f49ab727a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, a1, a4);
												v186 = ceq_r(v184, splat(4294967295u32 as u32));
												v187 = bic_r(v180, v186);
												v188 = ((-1i64 as i32) as i64);
												v189 = any(&v187);
												if v189 {
													v197 = i6b458a862af93e81(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v187, a1, v184, a4);
													v198 = bsl_w(v187, v197, splat64(v188 as u64));
													v201 = v198;
													break 'b36;
												} else {
													v201 = splat64(v188 as u64);
													break 'b36;
												}
											}
											v202 = bsl_w(v180, v201, v174);
											v203 = orr_r(v173, v180);
											(v192, v193) = (v203, v202);
											break 'b35;
										} else {
											(v192, v193) = (v173, v174);
											break 'b35;
										}
									}
									v194 = bic_r(v175, v192);
									v195 = any(&v194);
									if v195 {
										'b41: {
											v207 = and_r(ceq_r(a3, splat(4u32 as u32)), v58);
											v208 = and_r(v194, v207);
											v209 = any(&v208);
											if v209 {
												v212 = (((v39 as u64)) as *const u64).read_unaligned();
												v214 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
												v217 = ld_u32((0u64.wrapping_add((v212 as u64))) as *const u8, ix_on(v208, v214), 1);
												v219 = bsl_w(v208, cat_w(v217, R([vdupq_n_u32(0); 1])), v193);
												v220 = orr_r(v192, v208);
												(v223, v224) = (v220, v219);
												break 'b41;
											} else {
												(v223, v224) = (v192, v193);
												break 'b41;
											}
										}
										v225 = bic_r(v194, v223);
										v226 = any(&v225);
										if v226 {
											'b48: {
												v230 = and_r(ceq_r(a3, splat(5u32 as u32)), v58);
												v231 = and_r(v225, v230);
												v232 = any(&v231);
												if v232 {
													v235 = fla((cx.fp as u64).wrapping_add(1536), 8);
													{ let i = words1(iota(0)); stj_u64(v231, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(1536)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v237 = ic9f79345acf0fa55(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v231, splat64(a1 as u64), a4, v235);
													v238 = v237;
													v239 = and_r(v231, v238);
													v240 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
													v241 = bsl_w(v239, v240, v224);
													v242 = orr_r(v223, v239);
													v243 = bic_r(v231, v242);
													v244 = any(&v243);
													if v244 {
														v253 = (((v39 as u64)) as *const u64).read_unaligned();
														v255 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4));
														v260 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v253 as u64))) as *const u8, ix_on(v243, v255), 1);
														v262 = bsl_w(v243, cat_w(v260, R([vdupq_n_u32(0); 1])), v241);
														v263 = orr_r(v242, v243);
														(v247, v248) = (v263, v262);
														break 'b48;
													} else {
														(v247, v248) = (v242, v241);
														break 'b48;
													}
												} else {
													(v247, v248) = (v223, v224);
													break 'b48;
												}
											}
											v249 = bic_r(v225, v247);
											v251 = bsl_w(v249, cat_w(a4, R([vdupq_n_u32(0); 1])), v248);
											v55 = v251;
											break 'b5;
										} else {
											v55 = v224;
											break 'b5;
										}
									} else {
										v55 = v193;
										break 'b5;
									}
								} else {
									v55 = v174;
									break 'b5;
								}
							} else {
								v55 = v148;
								break 'b5;
							}
						} else {
							v55 = v123;
							break 'b5;
						}
					} else {
						v55 = v101;
						break 'b5;
					}
				} else {
					v55 = v78;
					break 'b5;
				}
			} else {
				v55 = v49;
				break 'b5;
			}
		} else {
			v55 = a2;
			break 'b5;
		}
	}
	return v55;
}

/// `consolidate_ranges_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c4f1548da62bd31(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v69: R<1>;
	'b3: {
		v2 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 216);
		v11 = fla((cx.fp as u64).wrapping_add(14336), 216);
		i082306e4d07c06b5(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(59904), 216);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(59904), &v2, 216);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
		v16 = fla((cx.fp as u64).wrapping_add(21248), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7636), 216);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
		v22 = fla((cx.fp as u64).wrapping_add(23296), 64);
		i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(43008), 64);
		cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(43008), &v2, 64);
		cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v2, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(39936), 64);
		cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v2, 64);
		v31 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
		v33 = lda_u32(add64(v31, splat64(8u64 as u64)), v2);
		v35 = cne_r(v33, splat(0u32 as u32));
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			v39 = fla((cx.fp as u64).wrapping_add(39936), 216);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(7424), &v36, 216);
			v41 = fla((cx.fp as u64).wrapping_add(40120), 216);
			v42 = ld_u64(((cx.fp as u64).wrapping_add(40120)) as *const u8, iota(0), 216);
			v44 = lda_u32(add64(v42, splat64(0u64 as u64)), v36);
			v45 = add_r(v44, splat(8u32 as u32));
			v46 = fla((cx.fp as u64).wrapping_add(25600), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			v48 = fla((cx.fp as u64).wrapping_add(55808), 216);
			cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v50 = ld_u32(((cx.fp as u64).wrapping_add(25600)) as *const u8, iota(0), 216);
			v51 = fla((cx.fp as u64).wrapping_add(32512), 216);
			if011dfd37fb99d3c(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v36, v10);
			cpyb((cx.fp as u64).wrapping_add(32512), (cx.fp as u64).wrapping_add(55808), &v36, 216);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v56 = add_r(v50, v55);
			cpyb((cx.fp as u64).wrapping_add(39936), (cx.fp as u64).wrapping_add(21248), &v36, 64);
			v58 = ld_u64(((cx.fp as u64).wrapping_add(39936)) as *const u8, iota(0), 64);
			v60 = lda_u32(add64(v58, splat64(4u64 as u64)), v36);
			v61 = mul_r(v56, v60);
			v63 = cgt_r(v45, v61);
			v64 = bic_r(v36, v63);
			v66 = bsl_r(v36, bsl_r(v64, v61, v45), splat(0u32 as u32));
			v69 = v66;
			break 'b3;
		} else {
			v69 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v69;
}

