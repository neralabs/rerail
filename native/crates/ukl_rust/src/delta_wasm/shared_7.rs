//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_key_lowest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i13c4a820338334c1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v33: R<2>;
	let mut v42: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v153: R<4>;
	let mut v157: R<4>;
	let mut v109: bool;
	let mut v140: u32;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v164: R<4>;
	let mut v169: R<4>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<4>;
	let mut v178: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v180: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v181: R<2>;
	let mut v203: R<2>;
	let mut v204: u32;
	let mut v205: R<2>;
	let mut v199: R<2>;
	let mut v206: bool;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v213: R<4>;
	let mut v214: R<4>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v208: R<2>;
	let mut v315: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v260: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v269: R<2>;
	let mut v274: R<4>;
	let mut v275: R<4>;
	let mut v276: R<4>;
	let mut v280: R<2>;
	let mut v281: R<4>;
	let mut v285: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v295: bool;
	let mut v312: u32;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<4>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v309: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a5, splat(4294967295u32 as u32));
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
						v55 = lda_u32(add64(v51, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = idca24a367738dd89(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v60, v65, a2, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 2]))), v60);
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
											v105 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v91, a0, v104, a2, a3, a4, splat(v36 as u32));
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
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 2]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v108);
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
						v143 = fla((cx.fp as u64).wrapping_add(11776), 368);
						v144 = fla((cx.fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							i74770b7ea3e8dfca(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v28, a0, a5);
							v153 = fla((cx.fp as u64).wrapping_add(55296), 368);
							cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						} else {
							i68a880680c5e1fbf(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v28, v145, a5);
							v157 = fla((cx.fp as u64).wrapping_add(55296), 368);
							cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(55296), &v28, 368);
							break 'b22;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(11776), (cx.fp as u64).wrapping_add(23552), &v28, 368);
					v161 = fla((cx.fp as u64).wrapping_add(12080), 368);
					{ let i = words2(iota(0)); stj_u32(v28, v44, |j| (((cx.fp as u64).wrapping_add(12080)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v163 = fla((cx.fp as u64).wrapping_add(12056), 368);
					v164 = cat_w(v45, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v28, orr_r(v164, shl64(cat_w(v46, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(12056)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v169 = fla((cx.fp as u64).wrapping_add(12040), 368);
					{ let i = words2(iota(0)); stj_u64(v28, v47, |j| (((cx.fp as u64).wrapping_add(12040)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v171 = fla((cx.fp as u64).wrapping_add(12048), 368);
					{ let i = words2(iota(0)); stj_u64(v28, v48, |j| (((cx.fp as u64).wrapping_add(12048)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
					v173 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v28, v143);
					(v175, v176, v177) = (v28, v173, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v178 = any(&v175);
							if v178 {
								v184 = cne_r(v176, splat(4294967295u32 as u32));
								v185 = and_r(v175, v184);
								v186 = any(&v185);
								if v186 {
									'b35: {
										v190 = cge_r(v176, v177);
										v191 = and_r(v185, v190);
										v192 = bic_r(v185, v191);
										v193 = bic_r(v192, v27);
										v194 = any(&v193);
										if v194 {
											(v203, v204, v205) = (v193, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v206 = any(&v203);
													if v206 {
														v213 = add64(a0, splat64(176u64 as u64));
														v214 = lda_u64(v213, v203);
														v218 = lda_u32(add64(v214, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v203);
														v221 = and_r(clt_r(splat(v204 as u32), v218), v205);
														v222 = and_r(v203, v221);
														v223 = any(&v222);
														if v223 {
															'b45: {
																v229 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v204))) as u32));
																v230 = lda_u64(v213, v222);
																v233 = lda_u32(add64(v230, cat_w(v229, R([vdupq_n_u32(0); 2]))), v222);
																v235 = ceq_r(v233, splat(3u32 as u32));
																v236 = and_r(v222, v235);
																v237 = bic_r(v222, v235);
																v238 = any(&v236);
																if v238 {
																	v241 = add64(a0, splat64(184u64 as u64));
																	v242 = lda_u64(v241, v236);
																	v243 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v236, a0, v242, a2, a5, v176, splat(v204 as u32));
																	v244 = lda_u64(v241, v236);
																	v245 = lda_u64(v213, v236);
																	v249 = lda_u32(add64(v245, cat_w(add_r(v229, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v236);
																	v252 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v236, a0, v244, a2, a5, v176, and_r(R(core::array::from_fn(|r| vshlq_u32(v249.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v254 = bsl_r(v236, eq64(v243, v252), v205);
																	v257 = v254;
																	break 'b45;
																} else {
																	v257 = v205;
																	break 'b45;
																}
															}
															'b50: {
																v258 = any(&v237);
																if v258 {
																	'b51: {
																		v260 = ceq_r(v233, splat(4u32 as u32));
																		v263 = orr_r(v260, ceq_r(v233, splat(5u32 as u32)));
																		v264 = and_r(v237, v263);
																		v265 = bic_r(v237, v263);
																		v266 = any(&v264);
																		if v266 {
																			v274 = lda_u64(add64(a0, splat64(184u64 as u64)), v264);
																			v275 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v264, a0, v274, a2, a5, v176, splat(v204 as u32));
																			v276 = lda_u64(v213, v264);
																			v280 = lda_u32(add64(v276, cat_w(add_r(v229, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
																			v281 = cat_w(v280, R([vdupq_n_u32(0); 2]));
																			v285 = lda_u32(add64(v276, cat_w(add_r(v229, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v264);
																			v291 = bsl_r(v264, eq64(v275, orr_r(v281, shl64(cat_w(v285, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v257);
																			v294 = v291;
																			break 'b51;
																		} else {
																			v294 = v257;
																			break 'b51;
																		}
																	}
																	v295 = any(&v265);
																	if v295 {
																		v298 = ceq_r(v233, splat(1u32 as u32));
																		v299 = and_r(v265, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v299, a0, v304, a2, a5, v176, splat(v204 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = if6b89ad45525fbae(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v299, a0, v306, a2, a3, a4, splat(v204 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v294);
																			v269 = v309;
																			break 'b50;
																		} else {
																			v269 = v294;
																			break 'b50;
																		}
																	} else {
																		v269 = v294;
																		break 'b50;
																	}
																} else {
																	v269 = v257;
																	break 'b50;
																}
															}
															v270 = bic_r(v222, v27);
															v271 = any(&v270);
															if v271 {
																v312 = v204.wrapping_add(1u32);
																(v203, v204, v205) = (v270, v312, v269);
																continue 'l34;
															} else {
																v208 = v269;
																break 'b42;
															}
														} else {
															v208 = v205;
															break 'b42;
														}
													} else {
														v208 = v205;
														break 'b42;
													}
												}
												v209 = v208;
												v210 = and_r(v193, v209);
												v211 = bsl_r(v210, v176, v177);
												v199 = v211;
												break 'b35;
											}
										} else {
											v199 = v177;
											break 'b35;
										}
									}
									v200 = bic_r(v185, v27);
									v201 = any(&v200);
									if v201 {
										v315 = ib11332b9f9fab027(Cx { fp: cx.fp.wrapping_add(37376), ..cx }, v200, v143);
										(v175, v176, v177) = (v200, v315, v199);
										continue 'l25;
									} else {
										v180 = v199;
										break 'b31;
									}
								} else {
									v180 = v177;
									break 'b31;
								}
							} else {
								v180 = v177;
								break 'b31;
							}
						}
						v181 = bsl_r(v28, v180, splat(4294967295u32 as u32));
						v33 = v181;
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

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i13fa961a76cb4365(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = id979409f0fec9591(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `order_passes_more`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i140fc0a907489e33(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v38: bool;
	let mut v28: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v36: bool;
	'b3: {
		v1 = k;
		v11 = (cx.fp as u64).wrapping_add(12032);
		i059fdcb8effd932c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
		v13 = (cx.fp as u64).wrapping_add(31744);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 144);
		v16 = (((v11.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
		v18 = (((v11.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v21 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, v20);
		v23 = v21.wrapping_add(((v18 as u64)));
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((v24 >= v16)) {
			v38 = false;
			break 'b3;
		} else {
			v28 = 16u32.wrapping_mul(v24);
			(((v23 as u64)) as *mut u32).write_unaligned(v28);
			v32 = v21.wrapping_add(((v18.wrapping_add(4u32) as u64)));
			v33 = (((v32 as u64)) as *const u32).read_unaligned();
			(((v32 as u64)) as *mut u32).write_unaligned(((v33 ^ 1u32)));
			v36 = (v28 < v16);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `probe_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i142329cc87979499(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v11: R<2>;
	let mut v32: u32;
	let mut v33: u64;
	let mut v38: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v87: R<4>;
	let mut v91: R<4>;
	let mut v96: R<4>;
	let mut v98: R<4>;
	let mut v100: R<4>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v151: R<4>;
	let mut v159: R<4>;
	let mut v162: R<4>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v174: R<2>;
	let mut v176: R<4>;
	let mut v183: R<4>;
	let mut v184: R<4>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v203: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v205: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<4>;
	let mut v285: R<2>;
	let mut v286: R<4>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v206: R<2>;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v224: R<4>;
	let mut v226: R<4>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v240: R<2>;
	let mut v241: R<4>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v238: R<2>;
	let mut v311: bool;
	let mut v250: R<2>;
	let mut v258: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v333: R<4>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v313: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v349: R<2>;
	let mut v362: bool;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<4>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v423: u32;
	let mut v424: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v385: bool;
	let mut v425: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v429: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v427: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v437: R<4>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v450: R<2>;
	let mut v451: u32;
	let mut v452: R<2>;
	let mut v453: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v467: bool;
	let mut v455: R<2>;
	let mut v518: R<4>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v531: R<2>;
	let mut v470: R<4>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v477: R<4>;
	let mut v479: u64;
	let mut v484: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v541: R<4>;
	let mut v542: R<4>;
	let mut v543: R<4>;
	let mut v544: u64;
	let mut v546: R<2>;
	let mut v547: R<2>;
	let mut v548: bool;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v566: R<2>;
	let mut v567: u32;
	let mut v568: R<2>;
	let mut v487: u32;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v497: R<2>;
	let mut v552: R<4>;
	let mut v556: R<4>;
	let mut v569: bool;
	let mut v560: R<4>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v579: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: bool;
	let mut v571: R<2>;
	let mut v499: u32;
	let mut v587: R<4>;
	let mut v589: R<2>;
	let mut v590: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v594: R<2>;
	let mut v595: R<2>;
	let mut v597: R<2>;
	let mut v600: R<2>;
	let mut v601: u32;
	let mut v602: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v577: R<2>;
	let mut v603: bool;
	let mut v612: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v605: R<2>;
	let mut v620: R<4>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v627: R<4>;
	let mut v629: u64;
	let mut v634: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v637: u32;
	let mut v644: R<2>;
	let mut v645: u32;
	let mut v646: R<4>;
	let mut v642: R<2>;
	let mut v647: bool;
	let mut v654: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v649: R<4>;
	let mut v670: u32;
	let mut v661: R<4>;
	let mut v663: R<4>;
	let mut v664: R<4>;
	let mut v650: R<4>;
	let mut v652: R<2>;
	let mut v667: u32;
	'b4: {
		v11 = k;
		v32 = 0u32;
		v33 = 0u64;
		v38 = false;
		v43 = 0u64;
		v44 = (l64(a0)[first(&v11) & 7] as u64);
		v46 = eq64(a0, splat64(v44 as u64));
		v47 = bic_r(v11, v46);
		v48 = any(&v47);
		if v48 {
			v51 = lda_u32(add64(a0, splat64(308u64 as u64)), v11);
			(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v11, v51, splat64(v43 as u64), splat64(v43 as u64), splat64(v43 as u64), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(v32 as u32), splat(if v38 { u32::MAX } else { 0 }), splat(0u32 as u32));
			'l3: loop {
				v69 = any(&v57);
				if v69 {
					v72 = cne_r(v58, splat(4294967295u32 as u32));
					v73 = and_r(v57, v72);
					v74 = any(&v73);
					if v74 {
						'b11: {
							v77 = fla((cx.fp as u64).wrapping_add(768), 80);
							v78 = fla((cx.fp as u64).wrapping_add(3328), 80);
							v79 = (l64(a0)[first(&v73) & 7] as u64);
							v81 = eq64(a0, splat64(v79 as u64));
							v82 = bic_r(v73, v81);
							v83 = any(&v82);
							if v83 {
								ibeb20ecd96b814d8(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, a0, v58);
								v87 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v73, 80);
								break 'b11;
							} else {
								i0c5811bb4ff538e0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v73, v79, v58);
								v91 = fla((cx.fp as u64).wrapping_add(17920), 80);
								cpyb((cx.fp as u64).wrapping_add(3328), (cx.fp as u64).wrapping_add(17920), &v73, 80);
								break 'b11;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(3328), &v73, 80);
						v96 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(0u64)) as *const u8, iota(0), 80);
						v98 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(24u64)) as *const u8, iota(0), 80);
						v100 = ld_u64(((cx.fp as u64).wrapping_add(3328).wrapping_add(32u64)) as *const u8, iota(0), 80);
						v102 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(40u64)) as *const u8, iota(0), 80);
						v104 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(44u64)) as *const u8, iota(0), 80);
						v106 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v108 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v110 = ld_u32(((cx.fp as u64).wrapping_add(3328).wrapping_add(56u64)) as *const u8, iota(0), 80);
						v112 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3328).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
						v113 = bsl_w(v73, v96, v59);
						v114 = bsl_w(v73, v98, v60);
						v115 = bsl_w(v73, v100, v61);
						v116 = bsl_r(v73, v102, v62);
						v117 = bsl_r(v73, v104, v63);
						v118 = bsl_r(v73, v106, v64);
						v119 = bsl_r(v73, v108, v65);
						v120 = bsl_r(v73, v110, v66);
						v121 = bsl_r(v73, v112, v67);
						v122 = sub_r(v118, v117);
						cpy(l64(add64(a0, splat64(184u64 as u64))), at((cx.fp as u64).wrapping_add(768), iota(0), 80), &v73, 80);
						v126 = ceq_r(v122, splat(0u32 as u32));
						v127 = and_r(v73, v126);
						v128 = bic_r(v73, v127);
						v129 = any(&v128);
						if v129 {
							'b18: {
								v131 = v121;
								v132 = and_r(v128, v131);
								v133 = any(&v132);
								if v133 {
									'b19: {
										v136 = add64(a0, splat64(304u64 as u64));
										v137 = lda_u32(v136, v132);
										v139 = cne_r(v137, splat(0u32 as u32));
										v140 = and_r(v132, v139);
										v141 = bic_r(v132, v139);
										v142 = any(&v140);
										if v142 {
											v151 = lda_u64(add64(a0, splat64(280u64 as u64)), v140);
											v159 = lda_u64(add64(v113, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), and_r((lo::<2, 4>(shr64(v151, (0u64 as u32) % 64))), splat(15u32 as u32)))), R([vdupq_n_u32(0); 2]))), v140);
											v162 = v159;
											break 'b19;
										} else {
											v162 = splat64(v33 as u64);
											break 'b19;
										}
									}
									v163 = bsl_w(v141, splat64(0u64 as u64), v162);
									v165 = eq64(v163, splat64(0u64 as u64));
									v166 = and_r(v132, v165);
									v168 = bsl_r(v166, add_r(v68, v122), v68);
									v169 = orr_r(v127, v166);
									v170 = bic_r(v132, v169);
									v171 = any(&v170);
									if v171 {
										v174 = lda_u32(add64(v113, splat64(632u64 as u64)), v170);
										v176 = v163;
										v183 = mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v174, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64));
										v184 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v170, a0, 0u32);
										v197 = lda_u32(add64(v113, add64(v163, cat_w(mul_r(splat(4u32 as u32), and_r((lo::<2, 4>(shr64(mul64(v184, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v174)), R([vdupq_n_u32(0); 2])))), v170);
										(v200, v201, v202) = (v170, v197, v168);
										'l26: loop {
											'b34: {
												v203 = any(&v200);
												if v203 {
													v209 = cne_r(v201, splat(0u32 as u32));
													v210 = and_r(v200, v209);
													v211 = any(&v210);
													if v211 {
														'b43: {
															v215 = sub_r(add_r(v117, v201), splat(1u32 as u32));
															v216 = lda_u32(v136, v210);
															v217 = i348df074822073c2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v210, a0, v77, v215, v216);
															v218 = ceq_r(v217, splat((0i64 as i32) as u32));
															v219 = v218;
															v220 = and_r(v210, v219);
															v221 = any(&v220);
															if v221 {
																'b45: {
																	v224 = fla((cx.fp as u64).wrapping_add(9472), 80);
																	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(768), &v220, 80);
																	v226 = add64(a0, splat64(352u64 as u64));
																	v227 = lda_u32(v226, v220);
																	v228 = cne_r(v227, splat(4294967295u32 as u32));
																	v229 = v228;
																	v230 = and_r(v220, v229);
																	v231 = any(&v230);
																	if v231 {
																		v240 = lda_u32(v226, v230);
																		v241 = i30e6471be45d44a5(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v230, v224, v215, v240);
																		v243 = lda_u64(add64(a0, splat64(360u64 as u64)), v230);
																		v245 = bsl_r(v230, ge64s(v241, v243), v228);
																		v248 = v245;
																		break 'b45;
																	} else {
																		v248 = v228;
																		break 'b45;
																	}
																}
																v250 = bsl_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 2])), v218);
																v234 = v250;
																break 'b43;
															} else {
																v234 = v218;
																break 'b43;
															}
														}
														v235 = v234;
														v236 = and_r(v210, v235);
														v238 = bsl_r(v236, add_r(v202, splat(1u32 as u32)), v202);
														if v211 {
															v258 = lda_u32(add64(v113, add64(v183, cat_w(mul_r(splat(4u32 as u32), sub_r(v201, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])))), v210);
															(v200, v201, v202) = (v210, v258, v238);
															continue 'l26;
														} else {
															v205 = v238;
															break 'b34;
														}
													} else {
														v205 = v202;
														break 'b34;
													}
												} else {
													v205 = v202;
													break 'b34;
												}
											}
											v206 = orr_r(v169, v170);
											(v145, v146) = (v206, v205);
											break 'b18;
										}
									} else {
										(v145, v146) = (v169, v168);
										break 'b18;
									}
								} else {
									(v145, v146) = (v127, v68);
									break 'b18;
								}
							}
							v147 = bic_r(v128, v145);
							v148 = any(&v147);
							if v148 {
								'b27: {
									v261 = add64(a0, splat64(304u64 as u64));
									v262 = lda_u32(v261, v147);
									v263 = cne_r(v262, splat(0u32 as u32));
									v264 = v263;
									v265 = and_r(v147, v264);
									v266 = any(&v265);
									if v266 {
										v269 = i22cbd4c4ff7cc2c0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v265, a0, v58);
										v271 = bsl_r(v265, ceq_r(v269, R([vdupq_n_u32(0); 2])), v263);
										v274 = v271;
										break 'b27;
									} else {
										v274 = v263;
										break 'b27;
									}
								}
								v275 = v274;
								v276 = and_r(v147, v275);
								v277 = orr_r(v145, v276);
								v278 = bic_r(v147, v277);
								v279 = any(&v278);
								if v279 {
									v281 = i26b0ae57e1604746(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v278, a0, v77);
									v282 = v281;
									v283 = and_r(v278, v282);
									v284 = add64(a0, splat64(332u64 as u64));
									v285 = lda_u32(v284, v283);
									v286 = add64(a0, splat64(328u64 as u64));
									v287 = lda_u32(v286, v283);
									v290 = bsl_r(v283, add_r(v146, sub_r(v285, v287)), v146);
									v291 = orr_r(v277, v283);
									v292 = bic_r(v278, v291);
									v293 = any(&v292);
									if v293 {
										v296 = lda_u32(v261, v292);
										v298 = ceq_r(v296, splat(0u32 as u32));
										v299 = and_r(v292, v298);
										v301 = bsl_r(v299, add_r(v290, v122), v290);
										v302 = orr_r(v291, v299);
										v303 = bic_r(v292, v302);
										v304 = any(&v303);
										if v304 {
											(v309, v310) = (v303, splat(0u32 as u32));
											'l44: loop {
												'b52: {
													v311 = any(&v309);
													if v311 {
														'b53: {
															v319 = lda_u32(v261, v309);
															v320 = clt_r(v310, v319);
															v322 = and_r(v320, clt_r(v310, v120));
															v323 = v322;
															v324 = and_r(v309, v323);
															v325 = any(&v324);
															if v325 {
																v330 = lda_u8(add64(v114, cat_w(v310, R([vdupq_n_u32(0); 2]))), v324);
																v331 = v330;
																v333 = lda_u64(add64(a0, splat64(280u64 as u64)), v324);
																v340 = bsl_r(v324, ceq_r(v331, and_r((lo::<2, 4>(shrv64(v333, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v310), R([vdupq_n_u32(0); 2]))), splat(63))))), splat(15u32 as u32))), v322);
																v343 = v340;
																break 'b53;
															} else {
																v343 = v322;
																break 'b53;
															}
														}
														v344 = v343;
														v345 = and_r(v309, v344);
														v346 = any(&v345);
														if v346 {
															v349 = bsl_r(v345, add_r(v310, splat(1u32 as u32)), v310);
															(v309, v310) = (v345, v349);
															continue 'l44;
														} else {
															break 'b52;
														}
													} else {
														break 'b52;
													}
												}
												'b59: {
													v313 = lda_u32(v261, v303);
													v315 = ceq_r(v310, v313);
													v316 = and_r(v303, v315);
													v317 = any(&v316);
													if v317 {
														(v359, v360, v361) = (v316, v117, v118);
														'l58: loop {
															'b66: {
																v362 = any(&v359);
																if v362 {
																	v365 = clt_r(v360, v361);
																	v366 = and_r(v359, v365);
																	v367 = any(&v366);
																	if v367 {
																		v371 = R(core::array::from_fn(|r| vshlq_u32(add_r(v360, v361).0[r], vdupq_n_s32(-1))));
																		v372 = i348df074822073c2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v366, a0, v77, v371, v310);
																		v374 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v372.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																		v375 = and_r(v366, v374);
																		v376 = bic_r(v366, v374);
																		v378 = bsl_r(v375, add_r(v371, splat(1u32 as u32)), v360);
																		v379 = bsl_r(v376, v371, v361);
																		(v359, v360, v361) = (v366, v378, v379);
																		continue 'l58;
																	} else {
																		(v382, v383, v384) = (v316, v360, v118);
																		break 'b66;
																	}
																} else {
																	(v382, v383, v384) = (v316, v360, v118);
																	break 'b66;
																}
															}
															'l66: loop {
																'b74: {
																	v385 = any(&v382);
																	if v385 {
																		v393 = clt_r(v383, v384);
																		v394 = and_r(v382, v393);
																		v395 = any(&v394);
																		if v395 {
																			v399 = R(core::array::from_fn(|r| vshlq_u32(add_r(v383, v384).0[r], vdupq_n_s32(-1))));
																			v400 = i348df074822073c2(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v394, a0, v77, v399, v310);
																			v402 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v400.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
																			v403 = and_r(v394, v402);
																			v404 = bic_r(v394, v402);
																			v406 = bsl_r(v403, add_r(v399, splat(1u32 as u32)), v383);
																			v407 = bsl_r(v404, v399, v384);
																			(v382, v383, v384) = (v394, v406, v407);
																			continue 'l66;
																		} else {
																			break 'b74;
																		}
																	} else {
																		break 'b74;
																	}
																}
																v389 = bsl_r(v316, add_r(v301, sub_r(v383, v360)), v301);
																v390 = orr_r(v302, v316);
																(v354, v355) = (v390, v389);
																break 'b59;
															}
														}
													} else {
														(v354, v355) = (v302, v301);
														break 'b59;
													}
												}
												v356 = bic_r(v303, v354);
												v357 = any(&v356);
												if v357 {
													v410 = fla((cx.fp as u64).wrapping_add(9216), 80);
													cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v356, 80);
													v412 = fla((cx.fp as u64).wrapping_add(9280), 80);
													v413 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
													v414 = v413;
													v415 = bic_r(v356, v414);
													v416 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
													v418 = lda_u32(add64(v416, splat64(36u64 as u64)), v415);
													v419 = bsl_r(v415, v418, splat(0u32 as u32));
													(v422, v423, v424) = (v356, 0u32, splat(4294967295u32 as u32));
													'l67: loop {
														'b77: {
															v425 = any(&v422);
															if v425 {
																v429 = clt_r(splat(v423 as u32), v419);
																v432 = and_r(v429, ceq_r(v424, splat(4294967295u32 as u32)));
																v433 = and_r(v422, v432);
																v434 = any(&v433);
																if v434 {
																	v437 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v433, v77, v423);
																	v439 = lda_u32(add64(v437, splat64(4u64 as u64)), v433);
																	v440 = ceq_r(v439, splat(2u32 as u32));
																	v441 = v440;
																	v442 = and_r(v433, v441);
																	v444 = lda_u32(add64(v437, splat64(0u64 as u64)), v442);
																	v445 = lda_u32(v261, v442);
																	v447 = and_r(v440, cge_r(v444, v445));
																	(v450, v451, v452) = (v433, 0u32, v447);
																	'l78: loop {
																		'b87: {
																			v453 = any(&v450);
																			if v453 {
																				v462 = lda_u32(v261, v450);
																				v465 = and_r(clt_r(splat(v451 as u32), v462), v452);
																				v466 = and_r(v450, v465);
																				v467 = any(&v466);
																				if v467 {
																					v470 = add64(v437, splat64(8u64 as u64));
																					v474 = lda_u16(add64(v470, splat64(((2u32.wrapping_mul(v451) as u64)) as u64)), v466);
																					v475 = v474;
																					v477 = lda_u64(add64(a0, splat64(280u64 as u64)), v466);
																					v479 = (4u32.wrapping_mul(v451) as u64);
																					v484 = bsl_r(v466, ceq_r(v475, and_r((lo::<2, 4>(shr64(v477, (v479 as u32) % 64))), splat(15u32 as u32))), v452);
																					if v467 {
																						v487 = v451.wrapping_add(1u32);
																						(v450, v451, v452) = (v466, v487, v484);
																						continue 'l78;
																					} else {
																						v455 = v484;
																						break 'b87;
																					}
																				} else {
																					v455 = v452;
																					break 'b87;
																				}
																			} else {
																				v455 = v452;
																				break 'b87;
																			}
																		}
																		'b98: {
																			v457 = ceq_r(v455, R([vdupq_n_u32(0); 2]));
																			v458 = and_r(v433, v457);
																			v459 = bic_r(v433, v458);
																			v460 = any(&v459);
																			if v460 {
																				ia6e0c29305e126d4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v459, a0, v437);
																				v491 = lda_u32(v284, v459);
																				v492 = lda_u32(v286, v459);
																				v494 = bsl_r(v459, sub_r(v491, v492), v424);
																				v497 = v494;
																				break 'b98;
																			} else {
																				v497 = v424;
																				break 'b98;
																			}
																		}
																		if v434 {
																			v499 = v423.wrapping_add(1u32);
																			(v422, v423, v424) = (v433, v499, v497);
																			continue 'l67;
																		} else {
																			v427 = v497;
																			break 'b77;
																		}
																	}
																} else {
																	v427 = v424;
																	break 'b77;
																}
															} else {
																v427 = v424;
																break 'b77;
															}
														}
														if v357 {
															'b90: {
																v502 = ceq_r(v427, splat(4294967295u32 as u32));
																v503 = v502;
																v504 = and_r(v356, v503);
																v505 = lda_u32(v261, v504);
																v507 = and_r(v502, ceq_r(v505, splat(1u32 as u32)));
																v509 = and_r(v507, ne64(v115, splat64(0u64 as u64)));
																v512 = and_r(v509, cne_r(v116, splat(2u32 as u32)));
																v513 = and_r(v356, v512);
																v514 = any(&v513);
																if v514 {
																	v518 = lda_u64(add64(a0, splat64(280u64 as u64)), v513);
																	v522 = id5857985c94ee1b0(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v513, v115, and_r((lo::<2, 4>(shr64(v518, (0u64 as u32) % 64))), splat(15u32 as u32)));
																	v524 = v522;
																	v526 = ne64(v524, splat64(0u64 as u64));
																	v527 = and_r(v513, v526);
																	v528 = any(&v527);
																	if v528 {
																		'b99: {
																			v541 = fla((cx.fp as u64).wrapping_add(7168), 8);
																			v542 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, a0, 0u32);
																			v543 = fla((cx.fp as u64).wrapping_add(7424), 8);
																			v544 = (l64(v524)[first(&v527) & 7] as u64);
																			v546 = eq64(v524, splat64(v544 as u64));
																			v547 = bic_r(v527, v546);
																			v548 = any(&v547);
																			if v548 {
																				i398580042e012710(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, v524, v542);
																				v552 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v527, 8);
																				break 'b99;
																			} else {
																				ie55896b3758c9146(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v527, v544, v542);
																				v556 = fla((cx.fp as u64).wrapping_add(10752), 8);
																				cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(10752), &v527, 8);
																				break 'b99;
																			}
																		}
																		cpyb((cx.fp as u64).wrapping_add(7168), (cx.fp as u64).wrapping_add(7424), &v527, 8);
																		v560 = fla((cx.fp as u64).wrapping_add(7172), 8);
																		v561 = ld_u32(((cx.fp as u64).wrapping_add(7172)) as *const u8, iota(0), 8);
																		v562 = ld_u32(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 8);
																		v564 = bsl_r(v527, sub_r(v561, v562), v427);
																		v531 = v564;
																		break 'b90;
																	} else {
																		v531 = v427;
																		break 'b90;
																	}
																} else {
																	v531 = v427;
																	break 'b90;
																}
															}
															cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(768), &v356, 80);
															v533 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9280)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
															v534 = v533;
															v535 = bic_r(v356, v534);
															v536 = ld_u64(((cx.fp as u64).wrapping_add(9216)) as *const u8, iota(0), 80);
															v538 = lda_u32(add64(v536, splat64(36u64 as u64)), v535);
															v539 = bsl_r(v535, v538, splat(0u32 as u32));
															(v566, v567, v568) = (v356, 0u32, v531);
															'l97: loop {
																'b106: {
																	v569 = any(&v566);
																	if v569 {
																		v579 = clt_r(splat(v567 as u32), v539);
																		v582 = and_r(v579, ceq_r(v568, splat(4294967295u32 as u32)));
																		v583 = and_r(v566, v582);
																		v584 = any(&v583);
																		if v584 {
																			v587 = i510445097ca77c33(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v583, v77, v567);
																			v589 = lda_u32(add64(v587, splat64(4u64 as u64)), v583);
																			v590 = ceq_r(v589, splat(0u32 as u32));
																			v591 = v590;
																			v592 = and_r(v583, v591);
																			v594 = lda_u32(add64(v587, splat64(0u64 as u64)), v592);
																			v595 = lda_u32(v261, v592);
																			v597 = and_r(v590, ceq_r(v594, v595));
																			(v600, v601, v602) = (v583, 0u32, v597);
																			'l107: loop {
																				'b112: {
																					v603 = any(&v600);
																					if v603 {
																						v612 = lda_u32(v261, v600);
																						v615 = and_r(clt_r(splat(v601 as u32), v612), v602);
																						v616 = and_r(v600, v615);
																						v617 = any(&v616);
																						if v617 {
																							v620 = add64(v587, splat64(8u64 as u64));
																							v624 = lda_u16(add64(v620, splat64(((2u32.wrapping_mul(v601) as u64)) as u64)), v616);
																							v625 = v624;
																							v627 = lda_u64(add64(a0, splat64(280u64 as u64)), v616);
																							v629 = (4u32.wrapping_mul(v601) as u64);
																							v634 = bsl_r(v616, ceq_r(v625, and_r((lo::<2, 4>(shr64(v627, (v629 as u32) % 64))), splat(15u32 as u32))), v602);
																							if v617 {
																								v637 = v601.wrapping_add(1u32);
																								(v600, v601, v602) = (v616, v637, v634);
																								continue 'l107;
																							} else {
																								v605 = v634;
																								break 'b112;
																							}
																						} else {
																							v605 = v602;
																							break 'b112;
																						}
																					} else {
																						v605 = v602;
																						break 'b112;
																					}
																				}
																				'b118: {
																					v607 = ceq_r(v605, R([vdupq_n_u32(0); 2]));
																					v608 = and_r(v583, v607);
																					v609 = bic_r(v583, v608);
																					v610 = any(&v609);
																					if v610 {
																						(v644, v645, v646) = (v609, 0u32, splat64(2611923443488327891u64 as u64));
																						'l117: loop {
																							'b125: {
																								v647 = any(&v644);
																								if v647 {
																									v654 = lda_u32(v261, v644);
																									v656 = clt_r(splat(v645 as u32), v654);
																									v657 = and_r(v644, v656);
																									v658 = any(&v657);
																									if v658 {
																										v661 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v657, a0, v645);
																										v663 = i5a7d6956e4d7ee6c(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v657, v113, 0u32, v646, v661);
																										v664 = bsl_w(v657, v663, v646);
																										if v658 {
																											v667 = v645.wrapping_add(1u32);
																											(v644, v645, v646) = (v657, v667, v664);
																											continue 'l117;
																										} else {
																											v649 = v664;
																											break 'b125;
																										}
																									} else {
																										v649 = v646;
																										break 'b125;
																									}
																								} else {
																									v649 = v646;
																									break 'b125;
																								}
																							}
																							v650 = id76d4e68c49b1dbd(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v609, v113, 0u32, v567, v649);
																							v652 = bsl_r(v609, (lo::<2, 4>(v650)), v568);
																							v642 = v652;
																							break 'b118;
																						}
																					} else {
																						v642 = v568;
																						break 'b118;
																					}
																				}
																				if v584 {
																					v670 = v567.wrapping_add(1u32);
																					(v566, v567, v568) = (v583, v670, v642);
																					continue 'l97;
																				} else {
																					v571 = v642;
																					break 'b106;
																				}
																			}
																		} else {
																			v571 = v568;
																			break 'b106;
																		}
																	} else {
																		v571 = v568;
																		break 'b106;
																	}
																}
																v573 = ceq_r(v571, splat(4294967295u32 as u32));
																v574 = bic_r(v356, v573);
																v577 = bsl_r(v356, add_r(v355, bsl_r(v574, v571, v122)), v355);
																(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v577);
																continue 'l3;
															}
														} else {
															(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v355);
															continue 'l3;
														}
													}
												} else {
													(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v355);
													continue 'l3;
												}
											}
										} else {
											(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v301);
											continue 'l3;
										}
									} else {
										(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v290);
										continue 'l3;
									}
								} else {
									(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
									continue 'l3;
								}
							} else {
								(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v146);
								continue 'l3;
							}
						} else {
							(v57, v58, v59, v60, v61, v62, v63, v64, v65, v66, v67, v68) = (v73, v119, v113, v114, v115, v116, v117, v118, v119, v120, v121, v68);
							continue 'l3;
						}
					} else {
						v55 = v68;
						break 'b4;
					}
				} else {
					v55 = v68;
					break 'b4;
				}
			}
		} else {
			v53 = i49339b5becedeee2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v11, v44);
			v55 = v53;
			break 'b4;
		}
	}
	return v55;
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1473b559399ac7ea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v11: R<2>;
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
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v115: R<2>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: u64;
	let mut v152: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v167: u32;
	let mut v171: R<2>;
	let mut v173: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v11, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(8u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v11, v93);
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
		v104 = and_r(v11, v103);
		v105 = bic_r(v11, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = i0d44c202ff2ec7f0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v105, v119, v125, v122, v86, v126, 5u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = (((v72.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v149 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v148);
				v150 = (cx.fp as u64).wrapping_add(22528);
				i25af0ca7ff695dab(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v72, v139, v142, 8u32, v144, v146, v149);
				v152 = (cx.fp as u64).wrapping_add(28672);
				core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 56);
				core::ptr::copy((v150 as u64) as *const u8, (v136 as u64) as *mut u8, 56);
				v156 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v156);
				v159 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v159);
				v161 = (((v123 as u64)) as *const u32).read_unaligned();
				v162 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v161);
				v163 = (((v137 as u64)) as *const u32).read_unaligned();
				v164 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v163);
				v165 = ibb1f8708c2987725(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v132, v58, v119, v157, v160, v162, v164, v136, v122, v86, v127, 5u32);
				v167 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v171 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v167 as u32), v86), splat(3u32 as u32))));
				v173 = add64(splat64(v122 as u64), cat_w(v171, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v171); stj_u32(v132, orr_r(splat(1342177280u32 as u32), v165), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i148d04fcd96da425(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32) -> R<4> {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v21: R<2>;
	let mut v26: R<4>;
	let mut v36: R<4>;
	let mut v28: R<2>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v21 = mul_r(splat(8u32 as u32), a1);
			v26 = ld_u64((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v21), 1);
			v36 = v26;
			break 'b3;
		} else {
			v28 = mul_r(splat(4u32 as u32), a1);
			v33 = ld_u32((0u64.wrapping_add((v13 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v28), 1);
			v34 = sx64(v33);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `delta_first`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i149bd986a7b181d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14a98ccc2419e779(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = (*cx.argv.add(1) as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = ((*cx.argv.add(3) as *const usize).read_unaligned() as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i799338cdc9dd0b72(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v61);
	return;
}

/// `wv_settled`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i14c70d11f798ef61(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u32, a4: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v18: R<2>;
	let mut v24: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v61: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v86: R<2>;
	let mut v89: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v91: R<2>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v31 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v37 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R(core::array::from_fn(|r| vshlq_u32(v31.0[r], vdupq_n_s32(-3)))), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v81 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v75);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 2]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1541454c9a8ba856(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i32c99b55ab9af2d3(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `kill_less`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i15d3e2ef3ce3d1dd(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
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

/// `clif_rel_group_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i15e823d6cb53f30d(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `k0_pass_docs`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i1606ece9b08faf25(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i611684101e943c1b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `layer_kills`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i16522b049fdaad2f(cx: Cx, k: R<2>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = id250d2798024ba32(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = i53b1e8312d7369ba(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = i53b1e8312d7369ba(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = i53b1e8312d7369ba(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = i53b1e8312d7369ba(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i16775e0d7cb114d1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iac73e35336f06184(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = ia47c42e71257da9d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i16ae62f9e2635924(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v14: R<2>;
	let mut v48: R<2>;
	let mut v57: u32;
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
	let mut v92: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v115: u32;
	let mut v116: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v140: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u64;
	let mut v148: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v132: R<2>;
	let mut v157: bool;
	let mut v163: bool;
	let mut v159: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v212: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: R<4>;
	let mut v221: R<4>;
	let mut v224: R<4>;
	let mut v227: R<4>;
	let mut v229: R<4>;
	let mut v231: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v234: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v238: R<2>;
	let mut v239: u32;
	let mut v242: u64;
	let mut v243: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v247: i64;
	let mut v251: R<2>;
	let mut v210: bool;
	let mut v196: u32;
	let mut v256: R<2>;
	let mut v257: u32;
	let mut v198: u32;
	let mut v258: R<4>;
	let mut v260: u64;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v266: R<2>;
	let mut v278: u32;
	let mut v270: u32;
	let mut v279: bool;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v291: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v366: R<2>;
	let mut v367: u32;
	let mut v368: R<2>;
	let mut v377: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v303: u32;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v359: u32;
	let mut v369: R<4>;
	let mut v371: u64;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v378: R<2>;
	let mut v379: u64;
	let mut v431: bool;
	let mut v314: R<2>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v318: R<4>;
	let mut v396: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v392: R<2>;
	let mut v393: u32;
	let mut v394: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v324: u32;
	let mut v328: R<2>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v333: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v402: u64;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: u32;
	let mut v410: u32;
	let mut v412: R<2>;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: bool;
	let mut v341: R<4>;
	let mut v343: u64;
	let mut v344: R<4>;
	let mut v345: R<4>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v421: u32;
	let mut v441: R<2>;
	let mut v442: u32;
	let mut v351: u32;
	let mut v445: u32;
	let mut v449: R<2>;
	let mut v451: R<4>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v458: R<2>;
	let mut v459: bool;
	let mut v468: R<2>;
	let mut v464: u32;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v481: R<2>;
	let mut v470: R<2>;
	let mut v471: bool;
	let mut v473: u32;
	v14 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v57 = 0u32;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(8704);
	v67 = (cx.fp as u64).wrapping_add(14336);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a5, a3, a29);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v76 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v92 = a29.wrapping_sub(v76);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = and_r(v14, v94);
			v96 = any(&v95);
			if v96 {
				'b8: {
					v98 = a27.wrapping_add(0u64);
					v103 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v104 = (v92 >= v103);
					if v104 {
						v118 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v115 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v116 = (v115 != 0u32);
							if v116 {
								v131 = splat(if v116 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v127 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v129 = bsl_r(v95, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
								v131 = v129;
								break 'b13;
							}
						}
						v132 = bsl_r(v95, v131, splat(if v104 { u32::MAX } else { 0 }));
						v118 = v132;
						break 'b8;
					}
				}
				v119 = v118;
				v120 = bic_r(v95, v119);
				v122 = (words2(bsl_r(v120, splat(0u32 as u32), splat(1u32 as u32)))[first(&v95) & 7] as u32);
				(((v98 as u64)) as *mut u32).write_unaligned(v122);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v109 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v110 = (v109 != 0u32);
		if v110 {
			return ;
		} else {
			v136 = (((v80.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v137 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, v66, v136);
			v138 = (cx.fp as u64).wrapping_add(38400);
			core::ptr::copy((v66 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
			v140 = (((v83 as u64)) as *const u64).read_unaligned();
			v142 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(45056), ..cx }, v14, v138, ((v140 as u32)));
			v144 = (((v80.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v145 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, v66, v144);
			v147 = (((v142.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v148 = (v147 as u32);
			v153 = (((v137.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v148)) as u64))) as u64)) as *const u32).read_unaligned();
			(v155, v156) = (0u32, 4294967295u32);
			'l14: loop {
				'b19: {
					v157 = any(&v14);
					if v157 {
						v163 = ((v155 < v153));
						if v163 {
							'b24: {
								v166 = add_r(splat(v155 as u32), a30);
								v167 = clt_r(v166, splat(v153 as u32));
								v168 = v167;
								v169 = and_r(v14, v168);
								v170 = any(&v169);
								if v170 {
									v175 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
									v179 = add_r(splat(v175 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v166), splat(0u32 as u32))));
									v182 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v169, v179), 1);
									v184 = bsl_r(v169, ceq_r(v182, splat(4294967295u32 as u32)), v167);
									v187 = v184;
									break 'b24;
								} else {
									v187 = v167;
									break 'b24;
								}
							}
							'b32: {
								v188 = v187;
								v189 = bic_r(v14, v188);
								v191 = i34d62c373f4b41d6(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v14, bsl_r(v189, splat(4294967295u32 as u32), v166), a30, a31, a27);
								if ((v191 < v156)) {
									v196 = v191;
									break 'b32;
								} else {
									v196 = v156;
									break 'b32;
								}
							}
							if v157 {
								v198 = v155.wrapping_add(a31);
								(v155, v156) = (v198, v196);
								continue 'l14;
							} else {
								v159 = v196;
								break 'b19;
							}
						} else {
							v159 = v156;
							break 'b19;
						}
					} else {
						v159 = v156;
						break 'b19;
					}
				}
				'b27: {
					if ((v159 != 4294967295u32)) {
						v202 = cne_r(a30, splat(0u32 as u32));
						v203 = and_r(v14, v202);
						v204 = bic_r(v14, v203);
						v205 = any(&v204);
						if v205 {
							v212 = fla((cx.fp as u64).wrapping_add(32256), 4);
							{ let i = words2(iota(0)); stj_u32(v204, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(32256)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v214 = (cx.fp as u64).wrapping_add(22528);
							v215 = (cx.fp as u64).wrapping_add(32000);
							v216 = i7b0ef0a0baa1a820(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v204, v66, v80, v83, v159, v214, v215);
							v217 = fla((cx.fp as u64).wrapping_add(32768), 152);
							zrob((cx.fp as u64).wrapping_add(32768), &v204, 152);
							zro(at((cx.fp as u64).wrapping_add(32768), iota(0), 152), &v204, 36);
							{ let i = words2(iota(0)); stj_u32(v204, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(32768)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v221 = fla((cx.fp as u64).wrapping_add(32804), 152);
							zro(at((cx.fp as u64).wrapping_add(32804), iota(0), 152), &v204, 36);
							{ let i = words2(iota(0)); stj_u32(v204, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(32804)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v224 = fla((cx.fp as u64).wrapping_add(32840), 152);
							zro(at((cx.fp as u64).wrapping_add(32840), iota(0), 152), &v204, 72);
							{ let i = words2(iota(0)); stj_u64(v204, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(32840)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v227 = fla((cx.fp as u64).wrapping_add(32912), 152);
							{ let i = words2(iota(0)); stj_u8(v204, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(32912)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v229 = fla((cx.fp as u64).wrapping_add(32916), 152);
							{ let i = words2(iota(0)); stj_u32(v204, splat((0i64 as i32) as u32), |j| (((cx.fp as u64).wrapping_add(32916)).wrapping_add(i[j] as u64 * 152)) as *mut u8); }
							v231 = v137.wrapping_add(328u64);
							v232 = (l64(v217)[first(&v204) & 7] as u64);
							v233 = (l64(v212)[first(&v204) & 7] as u64);
							v234 = i84e71914c6ab88d3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v204, v214, v232, v216, v233);
							v235 = (words2(v234)[first(&v204) & 7] as u32);
							(((v231 as u64)) as *mut u32).write_unaligned(v235);
							v237 = v137.wrapping_add(320u64);
							v238 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(32256)) as *const u32).add(4 * r))));
							v239 = (((cx.fp as u64).wrapping_add(32256).wrapping_add(first(&v204) as u64 * 4)) as *const u32).read_unaligned();
							(((v237 as u64)) as *mut u64).write_unaligned(((v239 as u64)));
							v242 = v137.wrapping_add(332u64);
							v243 = (((v215 as u64)) as *const u32).read_unaligned();
							(((v242 as u64)) as *mut u32).write_unaligned(v243);
							v245 = v137.wrapping_add(344u64);
							v246 = (cx.fp as u64).wrapping_add(22704);
							v247 = (((v246 as u64)) as *const i64).read_unaligned();
							(((v245 as u64)) as *mut i64).write_unaligned(v247);
							(((v91.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(2147483648u32);
							v251 = orr_r(v203, v204);
							(v208, v209) = (v48, v251);
							break 'b27;
						} else {
							(v208, v209) = (v204, v203);
							break 'b27;
						}
					} else {
						(v208, v209) = (v14, v48);
						break 'b27;
					}
				}
				v210 = any(&v208);
				if v210 {
					'b38: {
						if v210 {
							(v256, v257) = (v208, 0u32);
							'l37: loop {
								v258 = fla((cx.fp as u64).wrapping_add(22528), 36);
								v260 = ((v257 as u64)).wrapping_mul(4u64);
								{ let i = words2(iota(0)); stj_u32(v256, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v260 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
								v263 = bic_r(v256, v209);
								v264 = any(&v263);
								if v264 {
									v270 = v257.wrapping_add(1u32);
									if v264 {
										if ((v270 < 9u32)) {
											(v256, v257) = (v263, v270);
											continue 'l37;
										} else {
											break 'b38;
										}
									} else {
										break 'b38;
									}
								} else {
									break 'b38;
								}
							}
						} else {
							break 'b38;
						}
					}
					v266 = bic_r(v208, v209);
					v278 = 0u32;
					'l41: loop {
						'b50: {
							v279 = any(&v266);
							if v279 {
								v285 = ((v278 < v153));
								if v285 {
									'b56: {
										v288 = add_r(splat(v278 as u32), a30);
										if v279 {
											v291 = 0u32;
											'l55: loop {
												'b67: {
													v293 = clt_r(v288, splat(v153 as u32));
													v294 = and_r(v266, v293);
													v295 = bic_r(v266, v293);
													v296 = any(&v294);
													if v296 {
														v303 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v307 = add_r(splat(v303 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v310 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v294, v307), 1);
														v313 = v310;
														break 'b67;
													} else {
														v313 = splat(v57 as u32);
														break 'b67;
													}
												}
												'b77: {
													v314 = bsl_r(v295, splat(0u32 as u32), v313);
													v315 = fla((cx.fp as u64).wrapping_add(24832), 8);
													v316 = fla((cx.fp as u64).wrapping_add(25088), 8);
													i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v266, v314, a30, a31, a27);
													v318 = fla((cx.fp as u64).wrapping_add(41472), 8);
													cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(41472), &v266, 8);
													cpyb((cx.fp as u64).wrapping_add(24832), (cx.fp as u64).wrapping_add(25088), &v266, 8);
													if v296 {
														v324 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
														v328 = add_r(splat(v324 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v288), splat(v291 as u32))));
														v330 = add64(splat64(v137 as u64), cat_w(v328, R([vdupq_n_u32(0); 2])));
														v331 = fla((cx.fp as u64).wrapping_add(22528), 36);
														v333 = ((v291 as u64)).wrapping_mul(4u64);
														v335 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v333 as u64))) as *const u8, iota(0), 36);
														v336 = ld_u32(((cx.fp as u64).wrapping_add(24832)) as *const u8, iota(0), 8);
														{ let i = words2(v328); stj_u32(v294, add_r(v335, v336), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b77;
													} else {
														break 'b77;
													}
												}
												v341 = fla((cx.fp as u64).wrapping_add(22528), 36);
												v343 = ((v291 as u64)).wrapping_mul(4u64);
												v344 = add64(v341, splat64(v343 as u64));
												v345 = fla((cx.fp as u64).wrapping_add(24836), 8);
												v346 = ld_u32(((cx.fp as u64).wrapping_add(24836)) as *const u8, iota(0), 8);
												v347 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))) as *const u8, iota(0), 36);
												{ let i = words2(iota(0)); stj_u32(v266, add_r(v347, v346), |j| (((cx.fp as u64).wrapping_add(22528).wrapping_add((v343 as u64))).wrapping_add(i[j] as u64 * 36)) as *mut u8); }
												if v279 {
													v351 = v291.wrapping_add(1u32);
													if v279 {
														if ((v351 < 9u32)) {
															v291 = v351;
															continue 'l55;
														} else {
															break 'b56;
														}
													} else {
														break 'b56;
													}
												} else {
													break 'b56;
												}
											}
										} else {
											break 'b56;
										}
									}
									if v279 {
										v359 = v278.wrapping_add(a31);
										v278 = v359;
										continue 'l41;
									} else {
										break 'b50;
									}
								} else {
									break 'b50;
								}
							} else {
								break 'b50;
							}
						}
						'b59: {
							v281 = and_r(v266, v94);
							v282 = any(&v281);
							if v282 {
								'b65: {
									if v282 {
										(v366, v367, v368) = (v281, 0u32, splat(0u32 as u32));
										'l64: loop {
											'b74: {
												v369 = fla((cx.fp as u64).wrapping_add(22528), 36);
												v371 = ((v367 as u64)).wrapping_mul(4u64);
												v372 = add64(v369, splat64(v371 as u64));
												v373 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
												v374 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
												if ((v374 == 0u32)) {
													v396 = 0u32;
													break 'b74;
												} else {
													v390 = (((base_on(&v366, (v80.wrapping_add((((4u32.wrapping_add(v367) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v391 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v366, v66, v390);
													v392 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
													v393 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v366) as u64 * 36)) as *const u32).read_unaligned();
													v394 = ibbe556a4768894cb(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v366, v391, v393);
													v396 = v394;
													break 'b74;
												}
											}
											if any(&v366) { (((a28.wrapping_add(v371) as u64)) as *mut u32).write_unaligned(v396); }
											v402 = v137.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v367)) as u64)));
											v404 = splat(if ((v396 == 4294967295u32)) { u32::MAX } else { 0 });
											v405 = bic_r(v366, v404);
											v406 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v407 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v410 = (words2(bsl_r(v405, splat(v396.wrapping_add(v407) as u32), splat(4294967295u32 as u32)))[first(&v366) & 7] as u32);
											if any(&v366) { (((v402 as u64)) as *mut u32).write_unaligned(v410); }
											v412 = ld_u32(((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64))) as *const u8, iota(0), 36);
											v413 = (((cx.fp as u64).wrapping_add(22528).wrapping_add((v371 as u64)).wrapping_add(first(&v405) as u64 * 36)) as *const u32).read_unaligned();
											v415 = (words2(bsl_r(v405, splat(v413 as u32), splat(0u32 as u32)))[first(&v366) & 7] as u32);
											v417 = bsl_r(v366, add_r(v368, splat(v415 as u32)), v368);
											v418 = bic_r(v366, v209);
											v419 = any(&v418);
											if v419 {
												v421 = v367.wrapping_add(1u32);
												if v419 {
													if ((v421 < 9u32)) {
														(v366, v367, v368) = (v418, v421, v417);
														continue 'l64;
													} else {
														v377 = v417;
														break 'b65;
													}
												} else {
													v377 = v417;
													break 'b65;
												}
											} else {
												v377 = v417;
												break 'b65;
											}
										}
									} else {
										v377 = splat(0u32 as u32);
										break 'b65;
									}
								}
								v378 = bic_r(v281, v209);
								v379 = v137.wrapping_add(336u64);
								if any(&v378) { (((v379 as u64)) as *mut u64).write_unaligned((l64(cat_w(v377, R([vdupq_n_u32(0); 2])))[last(&v378)] as u64)); }
								break 'b59;
							} else {
								break 'b59;
							}
						}
						(v429, v430) = (v266, a30);
						'l66: loop {
							v431 = any(&v429);
							if v431 {
								v434 = clt_r(v430, splat(v153 as u32));
								v435 = and_r(v429, v434);
								v436 = any(&v435);
								if v436 {
									'b87: {
										if v436 {
											(v441, v442) = (v435, 0u32);
											'l86: loop {
												'b98: {
													v445 = 436u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_add(1u32)));
													v449 = add_r(splat(v445 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v430), splat(v442 as u32))));
													v451 = add64(splat64(v137 as u64), cat_w(v449, R([vdupq_n_u32(0); 2])));
													v454 = a28.wrapping_add((((v442 as u64)).wrapping_mul(4u64)));
													v455 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
													if ((v455 == 4294967295u32)) {
														v468 = splat(4294967295u32 as u32);
														break 'b98;
													} else {
														v464 = (((base_on(&v441, (v454 as u64)) as u64)) as *const u32).read_unaligned();
														v465 = ld_u32(base_on(&v441, 0u64.wrapping_add((v137 as u64))), ix_on(v441, v449), 1);
														v466 = add_r(splat(v464 as u32), v465);
														v468 = v466;
														break 'b98;
													}
												}
												{ let i = words2(v449); stj_u32(v441, v468, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v470 = bic_r(v441, v209);
												v471 = any(&v470);
												if v471 {
													v473 = v442.wrapping_add(1u32);
													if v471 {
														if ((v473 < 9u32)) {
															(v441, v442) = (v470, v473);
															continue 'l86;
														} else {
															break 'b87;
														}
													} else {
														break 'b87;
													}
												} else {
													break 'b87;
												}
											}
										} else {
											break 'b87;
										}
									}
									v458 = bic_r(v435, v209);
									v459 = any(&v458);
									if v459 {
										v481 = add_r(v430, splat(a31 as u32));
										(v429, v430) = (v458, v481);
										continue 'l66;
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
				} else {
					return ;
				}
			}
		}
	}
}

