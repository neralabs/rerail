//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_key_lowest`, called.
pub(super) unsafe fn i539b50d2b489b221(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v14: i64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v37: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v34: R<2>;
	let mut v45: bool;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<4>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v164: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v166: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<4>;
	let mut v116: R<4>;
	let mut v119: R<2>;
	let mut v120: R<4>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v167: R<2>;
	let mut v121: bool;
	let mut v134: u32;
	let mut v192: R<2>;
	let mut v193: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v123: R<2>;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v198: bool;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v132: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<4>;
	let mut v315: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v241: R<4>;
	let mut v242: R<4>;
	let mut v246: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v272: R<4>;
	let mut v273: R<4>;
	let mut v274: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v283: R<2>;
	let mut v288: R<4>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v268: R<2>;
	let mut v269: bool;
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
		v12 = 0u32;
		v14 = 0i64;
		v27 = ceq_r(a5, splat(4294967295u32 as u32));
		v28 = and_r(v4, v27);
		v29 = bic_r(v4, v28);
		v30 = any(&v29);
		if v30 {
			(v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v29, 0u32, splat(v12 as u32), splat(0u32 as u32), splat(v12 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v45 = any(&v36);
					if v45 {
						v53 = add64(a0, splat64(176u64 as u64));
						v54 = lda_u64(v53, v36);
						v58 = lda_u32(add64(v54, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
						v59 = bsl_r(v36, v58, v38);
						v60 = clt_r(splat(v37 as u32), v59);
						v63 = and_r(v60, clt_r(v39, splat(2u32 as u32)));
						v64 = and_r(v36, v63);
						v65 = any(&v64);
						if v65 {
							'b14: {
								v68 = add64(a0, splat64(184u64 as u64));
								v69 = lda_u64(v68, v64);
								v70 = id34828185720a773(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v64, v69, a2, splat(v37 as u32));
								v71 = ceq_r(v70, splat(4294967295u32 as u32));
								v72 = v71;
								v73 = bic_r(v64, v72);
								v74 = any(&v73);
								if v74 {
									v77 = lda_u64(v53, v73);
									v82 = bsl_r(v73, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v37))) as u32)), v40);
									v85 = lda_u32(add64(v77, cat_w(v82, R([vdupq_n_u32(0); 2]))), v73);
									v87 = bsl_r(v73, cne_r(v85, splat(1u32 as u32)), v71);
									(v90, v91) = (v87, v82);
									break 'b14;
								} else {
									(v90, v91) = (v71, v40);
									break 'b14;
								}
							}
							'b22: {
								v92 = v90;
								v93 = and_r(v64, v92);
								v94 = bic_r(v64, v93);
								v95 = bic_r(v94, v28);
								v96 = any(&v95);
								if v96 {
									'b26: {
										v99 = ceq_r(v39, splat(0u32 as u32));
										v100 = and_r(v95, v99);
										v101 = bic_r(v95, v99);
										v102 = any(&v100);
										if v102 {
											v113 = bsl_r(v100, v70, v41);
											v114 = lda_u64(v68, v100);
											v115 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v100, a0, v114, a2, a3, a4, splat(v37 as u32));
											v116 = bsl_w(v100, v115, v42);
											(v119, v120) = (v113, v116);
											break 'b26;
										} else {
											(v119, v120) = (v41, v42);
											break 'b26;
										}
									}
									'b35: {
										v121 = any(&v101);
										if v121 {
											v123 = bsl_r(v101, v70, v43);
											v124 = lda_u64(v68, v101);
											v125 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v101, a0, v124, a2, a3, a4, splat(v37 as u32));
											v126 = bsl_w(v101, v125, v44);
											(v129, v130) = (v123, v126);
											break 'b35;
										} else {
											(v129, v130) = (v43, v44);
											break 'b35;
										}
									}
									v132 = bsl_r(v95, add_r(v39, splat(1u32 as u32)), v39);
									(v105, v106, v107, v108, v109) = (v132, v119, v120, v129, v130);
									break 'b22;
								} else {
									(v105, v106, v107, v108, v109) = (v39, v41, v42, v43, v44);
									break 'b22;
								}
							}
							v110 = bic_r(v64, v28);
							v111 = any(&v110);
							if v111 {
								v134 = v37.wrapping_add(1u32);
								(v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v110, v134, v59, v105, v91, v106, v107, v108, v109);
								continue 'l3;
							} else {
								(v47, v48, v49, v50, v51) = (v105, v106, v108, v107, v109);
								break 'b9;
							}
						} else {
							(v47, v48, v49, v50, v51) = (v39, v41, v43, v42, v44);
							break 'b9;
						}
					} else {
						(v47, v48, v49, v50, v51) = (v39, v41, v43, v42, v44);
						break 'b9;
					}
				}
				if v30 {
					v137 = fla((cx.fp as u64).wrapping_add(10752), 352);
					v138 = fla((cx.fp as u64).wrapping_add(22016), 352);
					i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v29, a0, a5);
					v140 = fla((cx.fp as u64).wrapping_add(52736), 352);
					cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(52736), &v29, 352);
					cpyb((cx.fp as u64).wrapping_add(10752), (cx.fp as u64).wrapping_add(22016), &v29, 352);
					v143 = fla((cx.fp as u64).wrapping_add(11052), 352);
					{ let i = words2(iota(0)); stj_u32(v29, v47, |j| (((cx.fp as u64).wrapping_add(11052)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v145 = fla((cx.fp as u64).wrapping_add(11032), 352);
					v146 = cat_w(v48, R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u64(v29, orr_r(v146, shl64(cat_w(v49, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((cx.fp as u64).wrapping_add(11032)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v151 = fla((cx.fp as u64).wrapping_add(11016), 352);
					{ let i = words2(iota(0)); stj_u64(v29, v50, |j| (((cx.fp as u64).wrapping_add(11016)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v153 = fla((cx.fp as u64).wrapping_add(11024), 352);
					{ let i = words2(iota(0)); stj_u64(v29, v51, |j| (((cx.fp as u64).wrapping_add(11024)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
					v155 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v29, v137);
					(v158, v159, v160, v161, v162, v163) = (v29, v155, splat(4294967295u32 as u32), splat(v12 as u32), splat(v12 as u32), splat64(v14 as u64));
					'l15: loop {
						'b25: {
							v164 = any(&v158);
							if v164 {
								v170 = cne_r(v159, splat(4294967295u32 as u32));
								v171 = and_r(v158, v170);
								v172 = any(&v171);
								if v172 {
									'b34: {
										v176 = cge_r(v159, v160);
										v177 = and_r(v171, v176);
										v178 = bic_r(v171, v177);
										v179 = bic_r(v178, v28);
										v180 = any(&v179);
										if v180 {
											(v192, v193, v194, v195, v196, v197) = (v179, 0u32, v161, splat(if true { u32::MAX } else { 0 }), v162, v163);
											'l33: loop {
												'b42: {
													v198 = any(&v192);
													if v198 {
														v208 = add64(a0, splat64(176u64 as u64));
														v209 = lda_u64(v208, v192);
														v213 = lda_u32(add64(v209, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v192);
														v214 = bsl_r(v192, v213, v194);
														v217 = and_r(clt_r(splat(v193 as u32), v214), v195);
														v218 = and_r(v192, v217);
														v219 = any(&v218);
														if v219 {
															'b45: {
																v226 = bsl_r(v218, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v193))) as u32)), v196);
																v227 = lda_u64(v208, v218);
																v230 = lda_u32(add64(v227, cat_w(v226, R([vdupq_n_u32(0); 2]))), v218);
																v232 = ceq_r(v230, splat(3u32 as u32));
																v233 = and_r(v218, v232);
																v234 = bic_r(v218, v232);
																v235 = any(&v233);
																if v235 {
																	v238 = add64(a0, splat64(184u64 as u64));
																	v239 = lda_u64(v238, v233);
																	v240 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v233, a0, v239, a2, a5, v159, splat(v193 as u32));
																	v241 = lda_u64(v238, v233);
																	v242 = lda_u64(v208, v233);
																	v246 = lda_u32(add64(v242, cat_w(add_r(v226, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v233);
																	v249 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v233, a0, v241, a2, a5, v159, and_r(R(core::array::from_fn(|r| vshlq_u32(v246.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
																	v251 = bsl_r(v233, eq64(v240, v249), v195);
																	v254 = v251;
																	break 'b45;
																} else {
																	v254 = v195;
																	break 'b45;
																}
															}
															'b50: {
																v255 = any(&v234);
																if v255 {
																	'b51: {
																		v257 = ceq_r(v230, splat(4u32 as u32));
																		v260 = orr_r(v257, ceq_r(v230, splat(5u32 as u32)));
																		v261 = and_r(v234, v260);
																		v262 = bic_r(v234, v260);
																		v263 = any(&v261);
																		if v263 {
																			v272 = lda_u64(add64(a0, splat64(184u64 as u64)), v261);
																			v273 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v261, a0, v272, a2, a5, v159, splat(v193 as u32));
																			v274 = lda_u64(v208, v261);
																			v278 = lda_u32(add64(v274, cat_w(add_r(v226, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v261);
																			v279 = cat_w(v278, R([vdupq_n_u32(0); 2]));
																			v283 = lda_u32(add64(v274, cat_w(add_r(v226, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v261);
																			v288 = bsl_w(v261, orr_r(v279, shl64(cat_w(v283, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v197);
																			v290 = bsl_r(v261, eq64(v273, v288), v254);
																			(v293, v294) = (v290, v288);
																			break 'b51;
																		} else {
																			(v293, v294) = (v254, v197);
																			break 'b51;
																		}
																	}
																	v295 = any(&v262);
																	if v295 {
																		v298 = ceq_r(v230, splat(1u32 as u32));
																		v299 = and_r(v262, v298);
																		v300 = any(&v299);
																		if v300 {
																			v303 = add64(a0, splat64(184u64 as u64));
																			v304 = lda_u64(v303, v299);
																			v305 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v299, a0, v304, a2, a5, v159, splat(v193 as u32));
																			v306 = lda_u64(v303, v299);
																			v307 = i3a5cba25b21e4df1(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v299, a0, v306, a2, a3, a4, splat(v193 as u32));
																			v309 = bsl_r(v299, eq64(v305, v307), v293);
																			(v266, v267) = (v309, v294);
																			break 'b50;
																		} else {
																			(v266, v267) = (v293, v294);
																			break 'b50;
																		}
																	} else {
																		(v266, v267) = (v293, v294);
																		break 'b50;
																	}
																} else {
																	(v266, v267) = (v254, v197);
																	break 'b50;
																}
															}
															v268 = bic_r(v218, v28);
															v269 = any(&v268);
															if v269 {
																v312 = v193.wrapping_add(1u32);
																(v192, v193, v194, v195, v196, v197) = (v268, v312, v214, v266, v226, v267);
																continue 'l33;
															} else {
																(v200, v201, v202, v203) = (v266, v214, v226, v267);
																break 'b42;
															}
														} else {
															(v200, v201, v202, v203) = (v195, v214, v196, v197);
															break 'b42;
														}
													} else {
														(v200, v201, v202, v203) = (v195, v194, v196, v197);
														break 'b42;
													}
												}
												v204 = v200;
												v205 = and_r(v179, v204);
												v206 = bsl_r(v205, v159, v160);
												(v185, v186, v187, v188) = (v206, v201, v202, v203);
												break 'b34;
											}
										} else {
											(v185, v186, v187, v188) = (v160, v161, v162, v163);
											break 'b34;
										}
									}
									v189 = bic_r(v171, v28);
									v190 = any(&v189);
									if v190 {
										v315 = i5013d53410cd66ac(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v189, v137);
										(v158, v159, v160, v161, v162, v163) = (v189, v315, v185, v186, v187, v188);
										continue 'l15;
									} else {
										v166 = v185;
										break 'b25;
									}
								} else {
									v166 = v160;
									break 'b25;
								}
							} else {
								v166 = v160;
								break 'b25;
							}
						}
						v167 = bsl_r(v29, v166, splat(4294967295u32 as u32));
						v34 = v167;
						break 'b4;
					}
				} else {
					v34 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v34 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v34;
}

/// `consolidate_xpasses`'s chunk of every lane.
pub(super) unsafe fn i53f76f13494ed9f3(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i40ec1b2fc0322773(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_stats`, called.
pub(super) unsafe fn i541ef593bb211bfa(cx: Cx, k: R<2>, a0: u64, a1: u32) {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v17: i64;
	let mut v19: u64;
	let mut v23: i64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v35: i64;
	let mut v37: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u32;
	let mut v61: u64;
	let mut v65: u32;
	let mut v67: u64;
	let mut v71: i64;
	let mut v73: u64;
	let mut v77: i64;
	let mut v79: u64;
	let mut v83: i64;
	let mut v85: u64;
	v0 = k;
	v14 = (cx.fp as u64).wrapping_add(512);
	v17 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	(((v14 as u64)) as *mut i64).write_unaligned(v17);
	v19 = (cx.fp as u64).wrapping_add(520);
	v23 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v19 as u64)) as *mut i64).write_unaligned(v23);
	v25 = (cx.fp as u64).wrapping_add(552);
	v29 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v25 as u64)) as *mut u64).write_unaligned(v29);
	v31 = (cx.fp as u64).wrapping_add(560);
	v35 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v31 as u64)) as *mut i64).write_unaligned(v35);
	v37 = (cx.fp as u64).wrapping_add(568);
	v41 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v37 as u64)) as *mut u64).write_unaligned(v41);
	v43 = (cx.fp as u64).wrapping_add(576);
	v47 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v43 as u64)) as *mut i64).write_unaligned(v47);
	v49 = (cx.fp as u64).wrapping_add(584);
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	(((v49 as u64)) as *mut u64).write_unaligned(v53);
	v55 = (cx.fp as u64).wrapping_add(592);
	v59 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v55 as u64)) as *mut u32).write_unaligned(v59);
	v61 = (cx.fp as u64).wrapping_add(596);
	v65 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v61 as u64)) as *mut u32).write_unaligned(v65);
	v67 = (cx.fp as u64).wrapping_add(528);
	v71 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v67 as u64)) as *mut i64).write_unaligned(v71);
	v73 = (cx.fp as u64).wrapping_add(536);
	v77 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v73 as u64)) as *mut i64).write_unaligned(v77);
	v79 = (cx.fp as u64).wrapping_add(544);
	v83 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	(((v79 as u64)) as *mut i64).write_unaligned(v83);
	v85 = (cx.fp as u64).wrapping_add(3584);
	core::ptr::copy((v14 as u64) as *const u8, (v85 as u64) as *mut u8, 88);
	return ;
}

/// `rows_init`, called.
pub(super) unsafe fn i5433e02c68075488(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: u64;
	let mut v30: u32;
	let mut v33: R<2>;
	let mut v35: R<4>;
	let mut v36: u32;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v52: i32;
	let mut v55: i32;
	let mut v57: bool;
	let mut v59: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				'b7: {
					v22 = v21.wrapping_mul(776u32);
					v23 = add_r(a2, splat(v22 as u32));
					v24 = add_r(v23, splat(0u32 as u32));
					v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 2])));
					v29 = a3.wrapping_add((((v21 as u64)).wrapping_mul(4u64)));
					v30 = (((v29 as u64)) as *const u32).read_unaligned();
					{ let i = words2(v24); stj_u32(v0, splat(((v30 & 255u32)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v33 = add_r(v23, splat(4u32 as u32));
					v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 2])));
					v36 = (((v29 as u64)) as *const u32).read_unaligned();
					if ((v36 == 65540u32)) {
						v52 = (2147483648u32 as i32);
						v55 = v52;
						break 'b7;
					} else {
						v55 = (0i64 as i32);
						break 'b7;
					}
				}
				{ let i = words2(v33); stj_u32(v0, splat(v55 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v57 = any(&v0);
				if v57 {
					v59 = v21.wrapping_add(1u32);
					if v57 {
						if ((v59 < a4)) {
							v21 = v59;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v39 = add_r(a1, splat(8u32 as u32));
	{ let i = words2(v39); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v43 = add_r(a1, splat(20u32 as u32));
	{ let i = words2(v43); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `clif_f17_size`, called.
pub(super) unsafe fn i5446b50c181b3baf(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	v1 = k;
	v8 = ia9baab9a11c13eb3(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v12 = i6742f808a9883b62(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<2, 4>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `semi_change_clear_items`'s chunk of every lane.
pub(super) unsafe fn i544799747cc2ea2f(cx: Cx) {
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
	i75d843c971a75ae7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `text_ascii`, called.
pub(super) unsafe fn i54503afd287d6347(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: u32;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v24: R<2>;
	let mut v46: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `change_rows_clear`'s chunk of every lane.
pub(super) unsafe fn i547a602c5dda9e50(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	ie387f561c604e30b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_encplan`, called.
pub(super) unsafe fn i54e850397406fafc(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<2>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v45: u64;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v73: bool;
	let mut v75: u32;
	let mut v85: u32;
	let mut v78: u64;
	let mut v79: u32;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v99: bool;
	let mut v117: u32;
	let mut v120: i64;
	let mut v123: i32;
	let mut v127: u32;
	let mut v130: u32;
	let mut v131: u32;
	let mut v133: i64;
	let mut v136: i32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v143: i64;
	let mut v146: i32;
	let mut v150: u32;
	let mut v101: u32;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v236: R<2>;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v262: R<2>;
	let mut v157: u32;
	let mut v160: i64;
	let mut v163: i32;
	let mut v167: u32;
	let mut v259: u32;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v109: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v207: R<2>;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u64;
	let mut v295: u64;
	let mut v296: u32;
	let mut v297: u64;
	let mut v298: u32;
	let mut v304: u32;
	let mut v305: R<2>;
	let mut v306: u32;
	let mut v307: u64;
	let mut v309: u64;
	let mut v311: u32;
	let mut v313: u32;
	let mut v314: u32;
	let mut v320: u32;
	let mut v321: R<2>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: u64;
	let mut v329: u64;
	let mut v332: u32;
	let mut v333: u32;
	let mut v336: bool;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u64;
	let mut v192: u64;
	let mut v194: u64;
	let mut v196: u64;
	let mut v198: u64;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: bool;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v340: R<2>;
	let mut v359: u64;
	let mut v360: u64;
	let mut v362: u64;
	let mut v363: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u64;
	let mut v378: u64;
	let mut v380: u64;
	let mut v382: u64;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v391: u64;
	let mut v393: u64;
	let mut v395: u64;
	let mut v397: u32;
	let mut v398: u32;
	let mut v404: u32;
	let mut v405: R<2>;
	let mut v406: u32;
	let mut v407: u64;
	let mut v409: u64;
	let mut v412: u32;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<2>;
	let mut v279: R<4>;
	let mut v280: R<4>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v228: u32;
	let mut v343: u32;
	let mut v416: u64;
	let mut v417: i64;
	let mut v418: i64;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<4>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<4>;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v818: R<2>;
	let mut v819: u32;
	let mut v820: R<2>;
	let mut v821: R<2>;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v346: R<2>;
	let mut v350: R<2>;
	let mut v348: R<2>;
	let mut v422: i64;
	let mut v423: u64;
	let mut v424: i64;
	let mut v491: bool;
	let mut v808: u32;
	let mut v825: u32;
	let mut v826: u32;
	let mut v827: u64;
	let mut v829: u64;
	let mut v830: u32;
	let mut v831: u32;
	let mut v834: u32;
	let mut v835: R<2>;
	let mut v836: u32;
	let mut v837: u64;
	let mut v839: u64;
	let mut v841: u64;
	let mut v843: u64;
	let mut v845: u64;
	let mut v847: u64;
	let mut v849: u64;
	let mut v851: u64;
	let mut v853: bool;
	let mut v220: u32;
	let mut v351: u32;
	let mut v352: u32;
	let mut v353: bool;
	let mut v430: u64;
	let mut v433: u64;
	let mut v435: u64;
	let mut v437: u64;
	let mut v440: u64;
	let mut v442: u64;
	let mut v445: u32;
	let mut v446: u32;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v454: u32;
	let mut v455: u64;
	let mut v457: u64;
	let mut v459: u64;
	let mut v461: u64;
	let mut v463: u64;
	let mut v465: u64;
	let mut v467: u64;
	let mut v469: u32;
	let mut v779: u32;
	let mut v780: u32;
	let mut v781: R<2>;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v860: R<2>;
	let mut v864: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v862: bool;
	let mut v356: R<2>;
	let mut v493: R<4>;
	let mut v503: R<4>;
	let mut v495: u64;
	let mut v496: u64;
	let mut v497: u64;
	let mut v498: u64;
	let mut v501: R<4>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v793: bool;
	let mut v867: R<2>;
	let mut v868: bool;
	let mut v870: u32;
	let mut v872: u32;
	let mut v875: u32;
	let mut v876: R<2>;
	let mut v877: u32;
	let mut v885: u64;
	let mut v887: bool;
	let mut v504: R<4>;
	let mut v505: R<4>;
	let mut v506: bool;
	let mut v796: u32;
	let mut v797: u32;
	let mut v798: R<2>;
	let mut v800: R<2>;
	let mut v803: R<2>;
	let mut v926: u32;
	let mut v891: R<2>;
	let mut v508: bool;
	let mut v509: R<2>;
	let mut v512: R<2>;
	let mut v804: R<2>;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v894: u32;
	let mut v896: u32;
	let mut v898: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v901: u32;
	let mut v907: u32;
	let mut v908: R<2>;
	let mut v909: u32;
	let mut v917: u64;
	let mut v919: bool;
	let mut v923: R<2>;
	let mut v514: R<2>;
	let mut v515: u32;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v518: R<4>;
	let mut v519: R<4>;
	let mut v520: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<4>;
	let mut v521: bool;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v533: R<2>;
	let mut v536: R<2>;
	let mut v652: u32;
	let mut v653: u32;
	let mut v659: u32;
	let mut v660: R<2>;
	let mut v661: u32;
	let mut v665: u32;
	let mut v666: bool;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: bool;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v679: u64;
	let mut v682: R<4>;
	let mut v683: R<2>;
	let mut v685: u32;
	let mut v686: u32;
	let mut v693: R<2>;
	let mut v694: u32;
	let mut v702: u64;
	let mut v705: u64;
	let mut v706: R<2>;
	let mut v707: R<2>;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v710: bool;
	let mut v542: R<2>;
	let mut v545: R<2>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v716: u32;
	let mut v717: u32;
	let mut v724: R<2>;
	let mut v725: u32;
	let mut v733: u64;
	let mut v735: R<4>;
	let mut v738: R<4>;
	let mut v739: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v742: bool;
	let mut v743: u64;
	let mut v744: u64;
	let mut v555: u64;
	let mut v557: u32;
	let mut v560: R<2>;
	let mut v561: R<4>;
	let mut v562: R<4>;
	let mut v563: R<4>;
	let mut v564: R<2>;
	let mut v750: R<2>;
	let mut v751: u32;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v758: R<2>;
	let mut v759: u32;
	let mut v760: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v766: R<2>;
	let mut v767: u32;
	let mut v768: R<2>;
	let mut v609: u64;
	let mut v610: u32;
	let mut v598: R<4>;
	let mut v599: R<2>;
	let mut v600: R<4>;
	let mut v601: R<4>;
	let mut v565: R<2>;
	let mut v566: bool;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v573: R<4>;
	let mut v602: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<4>;
	let mut v607: R<2>;
	let mut v643: u32;
	let mut v575: u32;
	let mut v576: u32;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u64;
	let mut v591: u64;
	let mut v595: u32;
	let mut v616: R<4>;
	let mut v626: R<4>;
	let mut v618: u64;
	let mut v619: u64;
	let mut v620: u64;
	let mut v621: u64;
	let mut v624: R<4>;
	let mut v627: R<4>;
	let mut v630: R<4>;
	let mut v631: R<2>;
	let mut v632: bool;
	let mut v634: u32;
	let mut v637: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 2]);
		v45 = 0u64;
		v49 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(240u64);
		v51 = (((v50 as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v57 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v59 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v61 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v63 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v65 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v51.wrapping_add(((v53 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v51.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v73 = (0u32 < v55);
		if v73 {
			v75 = 0u32;
			'l3: loop {
				v85 = 0u32;
				'l5: loop {
					'b16: {
						v86 = (cx.fp as u64).wrapping_add(12544);
						i486d90799ff647f1(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v50, v75, v85);
						v88 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 32);
						v90 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v50 as u64) as *const u8, (v90 as u64) as *mut u8, 104);
						v92 = (cx.fp as u64).wrapping_add(57392);
						v93 = (((v92 as u64)) as *const u32).read_unaligned();
						i00bc7ffad31eddd0(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v86, v93.wrapping_add(2u32.wrapping_mul(v75).wrapping_add(v85).wrapping_mul(128u32)));
						v99 = any(&v9);
						if v99 {
							v101 = v85.wrapping_add(1u32);
							if v99 {
								if ((v101 < 2u32)) {
									v85 = v101;
									continue 'l5;
								} else {
									break 'b16;
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					if v99 {
						v109 = v75.wrapping_add(1u32);
						if v99 {
							if ((v109 < v55)) {
								v75 = v109;
								continue 'l3;
							} else {
								break 'b4;
							}
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				}
			}
		} else {
			break 'b4;
		}
	}
	v78 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v79 = (v78 as u32);
	if ((v57 == 2u32)) {
		v117 = v79.wrapping_add(8u32);
		v120 = (((v117 & ((!3u32)))) as i64);
		v123 = (((a1.wrapping_add(((v117 as u64))) as u64)) as *const i32).read_unaligned();
		v127 = (v120.wrapping_add((((v123 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v59)) {
			(v153, v154) = (0u32, v20);
			'l17: loop {
				'b33: {
					v157 = v127.wrapping_add(v153.wrapping_mul(24u32)).wrapping_add(16u32);
					v160 = (((v157 & ((!7u32)))) as i64);
					v163 = (((a1.wrapping_add(((v157 as u64))) as u64)) as *const i32).read_unaligned();
					v167 = (v160.wrapping_add((((v163 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v61)) {
						(v172, v173) = (0u32, v154);
						'l32: loop {
							'b52: {
								v175 = v167.wrapping_add(v172.wrapping_mul(64u32));
								v176 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v50 as u64) as *const u8, (v176 as u64) as *mut u8, 104);
								v178 = (cx.fp as u64).wrapping_add(57384);
								v179 = (((v178 as u64)) as *const u32).read_unaligned();
								v180 = (cx.fp as u64).wrapping_add(57440);
								v181 = (((v180 as u64)) as *const u32).read_unaligned();
								v187 = v179.wrapping_add(v153.wrapping_mul(v181).wrapping_add(v172).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v188 = (cx.fp as u64).wrapping_add(67840);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v51, v187);
								v190 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 88);
								v192 = (cx.fp as u64).wrapping_add(59904);
								i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v188, 4294967295u32);
								v194 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v194 as u64) as *const u8, (v192 as u64) as *mut u8, 248);
								v196 = (cx.fp as u64).wrapping_add(57856);
								id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v192);
								v198 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v198 as u64) as *const u8, (v196 as u64) as *mut u8, 64);
								v200 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v196 as u64) as *const u8, (v200 as u64) as *mut u8, 64);
								v202 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v200 as u64) as *const u8, (v202 as u64) as *mut u8, 64);
								v204 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v50, v175, v202, 0u32, v153, 0u32, v172, a2);
								if ((!v204)) {
									v213 = orr_r(v173, v9);
									v216 = v213;
									break 'b52;
								} else {
									v216 = v173;
									break 'b52;
								}
							}
							v217 = bic_r(v9, v216);
							v218 = any(&v217);
							if v218 {
								v220 = v172.wrapping_add(1u32);
								if v218 {
									if ((v220 < v61)) {
										(v172, v173) = (v220, v216);
										continue 'l32;
									} else {
										v207 = v216;
										break 'b33;
									}
								} else {
									v207 = v216;
									break 'b33;
								}
							} else {
								v207 = v216;
								break 'b33;
							}
						}
					} else {
						v207 = v154;
						break 'b33;
					}
				}
				v208 = bic_r(v9, v207);
				v209 = any(&v208);
				if v209 {
					v228 = v153.wrapping_add(1u32);
					if v209 {
						if ((v228 < v59)) {
							(v153, v154) = (v228, v207);
							continue 'l17;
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
	} else {
		'b19: {
			v130 = v79.wrapping_add(32u32);
			v131 = (!7u32);
			v133 = (((v130 & v131)) as i64);
			v136 = (((a1.wrapping_add(((v130 as u64))) as u64)) as *const i32).read_unaligned();
			v140 = (v133.wrapping_add((((v136 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v141 = v79.wrapping_add(40u32);
			v143 = (((v141 & v131)) as i64);
			v146 = (((a1.wrapping_add(((v141 as u64))) as u64)) as *const i32).read_unaligned();
			v150 = (v143.wrapping_add((((v146 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v59)) {
				(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat64(v45 as u64), splat64(v45 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v259 = v140.wrapping_add(v237.wrapping_mul(136u32));
						if ((v57 == 3u32)) {
							'b46: {
								v291 = v55.wrapping_add(v237);
								v292 = (cx.fp as u64).wrapping_add(13568);
								v293 = (cx.fp as u64).wrapping_add(57344);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v295 = (cx.fp as u64).wrapping_add(57384);
								v296 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v297 = (cx.fp as u64).wrapping_add(57440);
								v298 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v304 = v296.wrapping_add(v237.wrapping_mul(v298).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v305 = bsl_r(v236, splat(v304 as u32), v238);
								v306 = v304;
								v307 = (cx.fp as u64).wrapping_add(17664);
								i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v306);
								v309 = (cx.fp as u64).wrapping_add(60928);
								if any(&v236) { core::ptr::copy((v309 as u64) as *const u8, (v307 as u64) as *mut u8, 88); }
								v311 = v59.wrapping_add(v291);
								if any(&v236) { core::ptr::copy((v50 as u64) as *const u8, (v293 as u64) as *mut u8, 104); }
								v313 = (((base_on(&v236, (v295 as u64)) as u64)) as *const u32).read_unaligned();
								v314 = (((base_on(&v236, (v297 as u64)) as u64)) as *const u32).read_unaligned();
								v320 = v313.wrapping_add(v311.wrapping_mul(v314).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v321 = bsl_r(v236, splat(v320 as u32), v239);
								v322 = v320;
								v326 = (((base_on(&v236, (v51.wrapping_add(((v322.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v327 = (cx.fp as u64).wrapping_add(15616);
								idcb141faf6e584b5(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v307, v326);
								v329 = (cx.fp as u64).wrapping_add(80896);
								if any(&v236) { core::ptr::copy((v329 as u64) as *const u8, (v327 as u64) as *mut u8, 64); }
								if any(&v236) { core::ptr::copy((v327 as u64) as *const u8, (v292 as u64) as *mut u8, 64); }
								v332 = v259.wrapping_add(8u32);
								v333 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v333 == 5u32)) {
									v338 = bsl_r(v236, splat(2u32 as u32), v240);
									v342 = v338;
									break 'b46;
								} else {
									v340 = bsl_r(v236, splat(0u32 as u32), v240);
									v342 = v340;
									break 'b46;
								}
							}
							'b67: {
								v343 = (((base_on(&v236, (v292 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v343 == 5u32)) {
									v346 = bsl_r(v236, splat(v291 as u32), v241);
									v350 = v346;
									break 'b67;
								} else {
									v348 = bsl_r(v236, splat(0u32 as u32), v241);
									v350 = v348;
									break 'b67;
								}
							}
							v351 = (words2(v342)[first(&v236) & 7] as u32);
							v352 = (words2(v350)[first(&v236) & 7] as u32);
							v353 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a1, v50, v332, v292, v351, v237, v352, 0u32, a2);
							if ((!v353)) {
								v356 = orr_r(v242, v236);
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v356, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v305, v321, v342, v350, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						} else {
							v336 = any(&v236);
							if v336 {
								'b59: {
									v359 = (cx.fp as u64).wrapping_add(13312);
									v360 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v362 = (cx.fp as u64).wrapping_add(57384);
									v363 = (((v362 as u64)) as *const u32).read_unaligned();
									v364 = (cx.fp as u64).wrapping_add(57440);
									v365 = (((v364 as u64)) as *const u32).read_unaligned();
									v371 = v363.wrapping_add(v237.wrapping_mul(v365).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v372 = bsl_r(v236, splat(v371 as u32), v243);
									v373 = v371;
									v374 = (cx.fp as u64).wrapping_add(67840);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v51, v373);
									v376 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
									v378 = (cx.fp as u64).wrapping_add(59904);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v374, 4294967295u32);
									v380 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
									v382 = (cx.fp as u64).wrapping_add(57856);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v236, v378);
									v384 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
									v386 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
									v388 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v386 as u64) as *const u8, (v388 as u64) as *mut u8, 64);
									core::ptr::copy((v388 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									v391 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v359 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
									v393 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v359 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
									v395 = (cx.fp as u64).wrapping_add(22528);
									core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
									v397 = (((v362 as u64)) as *const u32).read_unaligned();
									v398 = (((v364 as u64)) as *const u32).read_unaligned();
									v404 = v397.wrapping_add(v237.wrapping_mul(v398).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v405 = bsl_r(v236, splat(v404 as u32), v244);
									v406 = v404;
									v407 = (cx.fp as u64).wrapping_add(25344);
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v51, v406);
									v409 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v409 as u64) as *const u8, (v407 as u64) as *mut u8, 88);
									core::ptr::copy((v407 as u64) as *const u8, (v395 as u64) as *mut u8, 88);
									v412 = if5e030ff0364c3df(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v49, v59, v237);
									if ((v63 > 16u32)) {
										v416 = (cx.fp as u64).wrapping_add(22536);
										v417 = (((v416 as u64)) as *const i64).read_unaligned();
										v418 = (((v395 as u64)) as *const i64).read_unaligned();
										if ((v417 >= v418)) {
											v422 = (((v416 as u64)) as *const i64).read_unaligned();
											v423 = (v422 as u64);
											v424 = (((v395 as u64)) as *const i64).read_unaligned();
											if ((v423.wrapping_sub(((v424 as u64))) >= 262144u64)) {
												'b91: {
													v430 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v430 as u64) as *mut u8, 0, 12);
													(((v430 as u64)) as *mut u32).write_unaligned(1u32);
													v433 = (cx.fp as u64).wrapping_add(28932);
													(((v433 as u64)) as *mut u32).write_unaligned(3u32);
													v435 = (cx.fp as u64).wrapping_add(28936);
													(((v435 as u64)) as *mut u32).write_unaligned(4u32);
													v437 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v437 as u64) as *mut u8, 0, 12);
													(((v437 as u64)) as *mut u32).write_unaligned(3u32);
													v440 = (cx.fp as u64).wrapping_add(29444);
													(((v440 as u64)) as *mut u32).write_unaligned(4u32);
													v442 = (cx.fp as u64).wrapping_add(29448);
													(((v442 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v445 = (((v362 as u64)) as *const u32).read_unaligned();
													v446 = (((v364 as u64)) as *const u32).read_unaligned();
													v452 = v445.wrapping_add(v237.wrapping_mul(v446).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v453 = bsl_r(v236, splat(v452 as u32), v245);
													v454 = v452;
													v455 = (cx.fp as u64).wrapping_add(40192);
													i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, 0u32, v63, v454);
													v457 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v457 as u64) as *const u8, (v455 as u64) as *mut u8, 88);
													v459 = (cx.fp as u64).wrapping_add(32256);
													i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v455, 4294967295u32);
													v461 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v461 as u64) as *const u8, (v459 as u64) as *mut u8, 248);
													v463 = (cx.fp as u64).wrapping_add(30208);
													id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, v459);
													v465 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v465 as u64) as *const u8, (v463 as u64) as *mut u8, 64);
													v467 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v463 as u64) as *const u8, (v467 as u64) as *mut u8, 64);
													v469 = (((v467 as u64)) as *const u32).read_unaligned();
													if ((v469 == 0u32)) {
														v493 = bsl_w(v236, splat64(0u64 as u64), v246);
														v503 = v493;
														break 'b91;
													} else {
														v495 = (cx.fp as u64).wrapping_add(57392);
														v496 = (((v495 as u64)) as *const u64).read_unaligned();
														v497 = (cx.fp as u64).wrapping_add(57400);
														v498 = (((v497 as u64)) as *const u64).read_unaligned();
														v501 = bsl_w(v236, splat64(8u64.wrapping_mul(v496.wrapping_add(v498)) as u64), v246);
														v503 = v501;
														break 'b91;
													}
												}
												'b105: {
													v504 = bsl_w(v236, v503, v247);
													v505 = add64(v504, splat64(128u64 as u64));
													v506 = (v412 != 0u32);
													if v506 {
														v508 = ib25502631899919f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v236, a0, v237, v63);
														v509 = bsl_r(v236, splat(if v508 { u32::MAX } else { 0 }), splat(if v506 { u32::MAX } else { 0 }));
														v512 = v509;
														break 'b105;
													} else {
														v512 = splat(if v506 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v336 {
														(v514, v515, v516, v517, v518, v519, v520) = (v236, 0u32, v248, v249, v250, v505, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v521 = (v515 > 0u32);
																if v521 {
																	v533 = bsl_r(v514, splat(if ((v412 == 0u32)) { u32::MAX } else { 0 }), splat(if v521 { u32::MAX } else { 0 }));
																	v536 = v533;
																	break 'b118;
																} else {
																	v536 = splat(if v521 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v537 = v536;
																v538 = bic_r(v514, v537);
																v539 = (v515 == 1u32);
																if v539 {
																	v542 = bsl_r(v538, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 }), splat(if v539 { u32::MAX } else { 0 }));
																	v545 = v542;
																	break 'b125;
																} else {
																	v545 = splat(if v539 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v548 = orr_r(v536, and_r(v545, v512));
																v549 = and_r(v514, v548);
																v550 = bic_r(v514, v549);
																v551 = bic_r(v550, v242);
																v552 = any(&v551);
																if v552 {
																	'b136: {
																		v555 = ((v515 as u64)).wrapping_mul(4u64);
																		v557 = (((v430.wrapping_add(v555) as u64)) as *const u32).read_unaligned();
																		if v552 {
																			v609 = v437.wrapping_add(v555);
																			v610 = (((v609 as u64)) as *const u32).read_unaligned();
																			if ((v557 < v610)) {
																				(v568, v569, v570, v571, v572, v573) = (v551, v557, v516, v517, v518, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v568) { core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104); }
																						v575 = (((base_on(&v568, (v362 as u64)) as u64)) as *const u32).read_unaligned();
																						v576 = (((base_on(&v568, (v364 as u64)) as u64)) as *const u32).read_unaligned();
																						v582 = v575.wrapping_add(v237.wrapping_mul(v576).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v569).wrapping_mul(128u32));
																						v583 = bsl_r(v568, splat(v582 as u32), v570);
																						v584 = v582;
																						v585 = (cx.fp as u64).wrapping_add(54016);
																						i78ba07fb23c4591f(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, a0, v237, v569, v63, v584);
																						if any(&v568) { core::ptr::copy((v457 as u64) as *const u8, (v585 as u64) as *mut u8, 88); }
																						v588 = (cx.fp as u64).wrapping_add(46080);
																						i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v585, 4294967295u32);
																						if any(&v568) { core::ptr::copy((v461 as u64) as *const u8, (v588 as u64) as *mut u8, 248); }
																						v591 = (cx.fp as u64).wrapping_add(44032);
																						id989a18959303cec(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v568, v588);
																						if any(&v568) { core::ptr::copy((v465 as u64) as *const u8, (v591 as u64) as *mut u8, 64); }
																						if any(&v568) { core::ptr::copy((v591 as u64) as *const u8, (v467 as u64) as *mut u8, 64); }
																						v595 = (((base_on(&v568, (v467 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v595 == 0u32)) {
																							v616 = bsl_w(v568, splat64(0u64 as u64), v571);
																							v626 = v616;
																							break 'b146;
																						} else {
																							v618 = (cx.fp as u64).wrapping_add(57392);
																							v619 = (((base_on(&v568, (v618 as u64)) as u64)) as *const u64).read_unaligned();
																							v620 = (cx.fp as u64).wrapping_add(57400);
																							v621 = (((base_on(&v568, (v620 as u64)) as u64)) as *const u64).read_unaligned();
																							v624 = bsl_w(v568, splat64(8u64.wrapping_mul(v619.wrapping_add(v621)) as u64), v571);
																							v626 = v624;
																							break 'b146;
																						}
																					}
																					v627 = bsl_w(v568, v626, v572);
																					v630 = bsl_w(v568, add64(v573, add64(v627, splat64(128u64 as u64))), v573);
																					v631 = bic_r(v568, v242);
																					v632 = any(&v631);
																					if v632 {
																						v634 = v569.wrapping_add(1u32);
																						if v632 {
																							v637 = (((v609 as u64)) as *const u32).read_unaligned();
																							if ((v634 < v637)) {
																								(v568, v569, v570, v571, v572, v573) = (v631, v634, v583, v626, v627, v630);
																								continue 'l139;
																							} else {
																								(v598, v599, v600, v601) = (v630, v583, v626, v627);
																								break 'b136;
																							}
																						} else {
																							(v598, v599, v600, v601) = (v630, v583, v626, v627);
																							break 'b136;
																						}
																					} else {
																						(v598, v599, v600, v601) = (v630, v583, v626, v627);
																						break 'b136;
																					}
																				}
																			} else {
																				(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																				break 'b136;
																			}
																		} else {
																			(v598, v599, v600, v601) = (splat64(0u64 as u64), v516, v517, v518);
																			break 'b136;
																		}
																	}
																	v602 = bic_r(v551, v242);
																	v604 = lt64(v598, v519);
																	v605 = and_r(v602, v604);
																	v606 = bsl_w(v605, v598, v519);
																	v607 = bsl_r(v605, splat(v515 as u32), v520);
																	(v560, v561, v562, v563, v564) = (v599, v600, v601, v606, v607);
																	break 'b133;
																} else {
																	(v560, v561, v562, v563, v564) = (v516, v517, v518, v519, v520);
																	break 'b133;
																}
															}
															v565 = bic_r(v514, v242);
															v566 = any(&v565);
															if v566 {
																v643 = v515.wrapping_add(1u32);
																if v566 {
																	if ((v643 < 3u32)) {
																		(v514, v515, v516, v517, v518, v519, v520) = (v565, v643, v560, v561, v562, v563, v564);
																		continue 'l112;
																	} else {
																		(v523, v524, v525, v526) = (v564, v560, v561, v562);
																		break 'b113;
																	}
																} else {
																	(v523, v524, v525, v526) = (v564, v560, v561, v562);
																	break 'b113;
																}
															} else {
																(v523, v524, v525, v526) = (v564, v560, v561, v562);
																break 'b113;
															}
														}
													} else {
														(v523, v524, v525, v526) = (splat(3u32 as u32), v248, v249, v250);
														break 'b113;
													}
												}
												v527 = bic_r(v236, v242);
												v528 = any(&v527);
												if v528 {
													core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
													v652 = (((v362 as u64)) as *const u32).read_unaligned();
													v653 = (((v364 as u64)) as *const u32).read_unaligned();
													v659 = v652.wrapping_add(v237.wrapping_mul(v653).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v660 = bsl_r(v527, splat(v659 as u32), v251);
													v661 = v659;
													v665 = (((v51.wrapping_add(((v661.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v666 = (v665 != 0u32);
													v667 = clt_r(v523, splat(3u32 as u32));
													v668 = ceq_r(v523, splat(1u32 as u32));
													v674 = and_r(v667, ceq_r(and_r(and_r(v668, splat(if ((v412 != 2u32)) { u32::MAX } else { 0 })), splat(if v666 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 2])));
													v675 = and_r(v527, v674);
													v676 = any(&v675);
													if v676 {
														'b126: {
															v679 = (cx.fp as u64).wrapping_add(43520);
															v682 = add64(splat64(v430 as u64), mul64(cat_w(v523, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v683 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
															v685 = (((v362 as u64)) as *const u32).read_unaligned();
															v686 = (((v364 as u64)) as *const u32).read_unaligned();
															v693 = bsl_r(v675, add_r(splat(v685 as u32), mul_r(add_r(splat(v237.wrapping_mul(v686).wrapping_add(0u32).wrapping_mul(6u32) as u32), v683), splat(128u32 as u32))), v252);
															v694 = (words2(v693)[first(&v675) & 7] as u32);
															i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v51, v694);
															core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
															i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v374, 4294967295u32);
															core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
															id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v675, v378);
															core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
															core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
															v702 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v386 as u64) as *const u8, (v702 as u64) as *mut u8, 64);
															core::ptr::copy((v702 as u64) as *const u8, (v679 as u64) as *mut u8, 64);
															v705 = (cx.fp as u64).wrapping_add(47616);
															v706 = v668;
															v707 = and_r(v675, v706);
															v708 = bic_r(v675, v706);
															v709 = bsl_w(v707, splat64(v679 as u64), v253);
															v710 = any(&v708);
															if v710 {
																v713 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v708, v523), 4);
																v714 = add_r(v713, splat(1u32 as u32));
																core::ptr::copy((v50 as u64) as *const u8, (v360 as u64) as *mut u8, 104);
																v716 = (((v362 as u64)) as *const u32).read_unaligned();
																v717 = (((v364 as u64)) as *const u32).read_unaligned();
																v724 = bsl_r(v708, add_r(splat(v716 as u32), mul_r(add_r(splat(v237.wrapping_mul(v717).wrapping_add(0u32).wrapping_mul(6u32) as u32), v714), splat(128u32 as u32))), v254);
																v725 = (words2(v724)[first(&v708) & 7] as u32);
																i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v51, v725);
																core::ptr::copy((v376 as u64) as *const u8, (v374 as u64) as *mut u8, 88);
																i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v374, 4294967295u32);
																core::ptr::copy((v380 as u64) as *const u8, (v378 as u64) as *mut u8, 248);
																id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v708, v378);
																core::ptr::copy((v384 as u64) as *const u8, (v382 as u64) as *mut u8, 64);
																core::ptr::copy((v382 as u64) as *const u8, (v386 as u64) as *mut u8, 64);
																v733 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v386 as u64) as *const u8, (v733 as u64) as *mut u8, 64);
																v735 = bsl_w(v708, splat64(v733 as u64), v709);
																(v738, v739) = (v735, v724);
																break 'b126;
															} else {
																(v738, v739) = (v709, v254);
																break 'b126;
															}
														}
														{ let f = l64(v738); core::ptr::copy(f[first(&v675) & 7] as *const u8, (v705 as u64) as *mut u8, 64); }
														v742 = (words2(cne_r(v523, splat(1u32 as u32)))[first(&v675) & 7] != 0);
														v743 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v679, v705, v742);
														v744 = ib4327c30f88ac589(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v675, v359, v359, false);
														if ((v743 < v744)) {
															core::ptr::copy((v679 as u64) as *const u8, (v391 as u64) as *mut u8, 64);
															core::ptr::copy((v705 as u64) as *const u8, (v393 as u64) as *mut u8, 64);
															v750 = bsl_r(v708, splat(18u32 as u32), bsl_r(v707, splat(0u32 as u32), v255));
															v751 = (words2(v750)[first(&v675) & 7] as u32);
															v752 = bsl_r(v675, splat(v751 as u32), splat(0u32 as u32));
															v754 = ceq_r(v523, splat(0u32 as u32));
															v755 = and_r(v675, v754);
															v756 = bic_r(v675, v754);
															v758 = bsl_r(v756, splat(1u32 as u32), bsl_r(v755, splat(0u32 as u32), v256));
															v759 = (words2(v758)[first(&v675) & 7] as u32);
															v760 = bsl_r(v675, splat(v759 as u32), splat(0u32 as u32));
															v761 = ld_u32((0u64.wrapping_add((v430 as u64))) as *const u8, ix_on(v675, v523), 4);
															v762 = bsl_r(v675, v761, splat(0u32 as u32));
															v763 = bsl_r(v707, splat(0u32 as u32), v257);
															v764 = ld_u32(base_on(&v708, 0u64.wrapping_add((v430 as u64))), ix_on(v708, v523), 4);
															v766 = bsl_r(v708, add_r(v764, splat(1u32 as u32)), v763);
															v767 = (words2(v766)[first(&v675) & 7] as u32);
															v768 = bsl_r(v675, splat(v767 as u32), splat(0u32 as u32));
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, v752, v760, v762, v768, v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v750, v758, v766);
															break 'b59;
														} else {
															(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v693, v738, v739, v255, v256, v257);
															break 'b59;
														}
													} else {
														(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v660, v252, v253, v254, v255, v256, v257);
														break 'b59;
													}
												} else {
													(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v527, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v453, v503, v504, v524, v525, v526, v251, v252, v253, v254, v255, v256, v257);
													break 'b59;
												}
											} else {
												(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
												break 'b59;
											}
										} else {
											(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
											break 'b59;
										}
									} else {
										(v473, v474, v475, v476, v477, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490) = (v236, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
										break 'b59;
									}
								}
								v491 = any(&v473);
								if v491 {
									(((a1.wrapping_add(((v259.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v474)[last(&v473)] as u32));
									(((a1.wrapping_add(((v259.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v475)[last(&v473)] as u32));
									v779 = v259.wrapping_add(8u32);
									v780 = (words2(v476)[first(&v473) & 7] as u32);
									v781 = i019d278870134bf8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v473, a1, v50, v779, v391, 0u32, v237, v780, 0u32, a2);
									v783 = ceq_r(v781, R([vdupq_n_u32(0); 2]));
									v784 = and_r(v473, v783);
									v785 = orr_r(v242, v784);
									v786 = bic_r(v473, v785);
									v787 = any(&v786);
									if v787 {
										'b100: {
											v790 = cne_r(v474, splat(0u32 as u32));
											v791 = v790;
											v792 = and_r(v786, v791);
											v793 = any(&v792);
											if v793 {
												v796 = v259.wrapping_add(72u32);
												v797 = (words2(v477)[first(&v792) & 7] as u32);
												v798 = i019d278870134bf8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v792, a1, v50, v796, v393, 0u32, v237, v797, 0u32, a2);
												v800 = bsl_r(v792, ceq_r(v798, R([vdupq_n_u32(0); 2])), v790);
												v803 = v800;
												break 'b100;
											} else {
												v803 = v790;
												break 'b100;
											}
										}
										v804 = v803;
										v805 = and_r(v786, v804);
										v806 = orr_r(v785, v805);
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v806, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									} else {
										(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v785, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
										break 'b49;
									}
								} else {
									(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v372, v405, v478, v479, v480, v481, v482, v483, v484, v485, v486, v487, v488, v489, v490);
									break 'b49;
								}
							} else {
								(v268, v269, v270, v271, v272, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287) = (v242, v238, v239, v240, v241, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257);
								break 'b49;
							}
						}
					}
					v288 = bic_r(v236, v268);
					v289 = any(&v288);
					if v289 {
						v808 = v237.wrapping_add(1u32);
						if v289 {
							if ((v808 < v59)) {
								(v236, v237, v238, v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257) = (v288, v808, v269, v270, v271, v272, v268, v273, v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287);
								continue 'l18;
							} else {
								v262 = v268;
								break 'b19;
							}
						} else {
							v262 = v268;
							break 'b19;
						}
					} else {
						v262 = v268;
						break 'b19;
					}
				}
			} else {
				v262 = v20;
				break 'b19;
			}
		}
		v263 = bic_r(v9, v262);
		v264 = any(&v263);
		if v264 {
			if v264 {
				if v73 {
					(v818, v819, v820, v821, v822, v823) = (v263, 0u32, splat(v19 as u32), v262, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v825 = v150.wrapping_add(v819.wrapping_mul(200u32));
							v826 = v825.wrapping_add(8u32);
							v827 = (cx.fp as u64).wrapping_add(57344);
							if any(&v818) { core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104); }
							v829 = (cx.fp as u64).wrapping_add(57392);
							v830 = (((base_on(&v818, (v829 as u64)) as u64)) as *const u32).read_unaligned();
							v831 = 2u32.wrapping_mul(v819);
							v834 = v830.wrapping_add(v831.wrapping_add(0u32).wrapping_mul(128u32));
							v835 = bsl_r(v818, splat(v834 as u32), v820);
							v836 = v834;
							v837 = (cx.fp as u64).wrapping_add(67840);
							i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v836);
							v839 = (cx.fp as u64).wrapping_add(76288);
							if any(&v818) { core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88); }
							v841 = (cx.fp as u64).wrapping_add(59904);
							i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
							v843 = (cx.fp as u64).wrapping_add(88064);
							if any(&v818) { core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248); }
							v845 = (cx.fp as u64).wrapping_add(57856);
							id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
							v847 = (cx.fp as u64).wrapping_add(85504);
							if any(&v818) { core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64); }
							v849 = (cx.fp as u64).wrapping_add(70656);
							if any(&v818) { core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64); }
							v851 = (cx.fp as u64).wrapping_add(13312);
							if any(&v818) { core::ptr::copy((v849 as u64) as *const u8, (v851 as u64) as *mut u8, 64); }
							v853 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v826, v851, 1u32, v819, 0u32, 0u32, a2);
							if ((!v853)) {
								v860 = orr_r(v821, v818);
								(v864, v865, v866) = (v860, v822, v823);
								break 'b86;
							} else {
								v862 = any(&v818);
								if v862 {
									v870 = v825.wrapping_add(72u32);
									core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
									v872 = (((v829 as u64)) as *const u32).read_unaligned();
									v875 = v872.wrapping_add(v831.wrapping_add(1u32).wrapping_mul(128u32));
									v876 = bsl_r(v818, splat(v875 as u32), v822);
									v877 = v875;
									i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v877);
									core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
									i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
									core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
									id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
									core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
									core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
									v885 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v849 as u64) as *const u8, (v885 as u64) as *mut u8, 64);
									v887 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v870, v885, 1u32, v819, 1u32, 0u32, a2);
									if ((!v887)) {
										v891 = orr_r(v821, v818);
										(v864, v865, v866) = (v891, v876, v823);
										break 'b86;
									} else {
										if v862 {
											v894 = v825.wrapping_add(136u32);
											v896 = v59.wrapping_add(v65).wrapping_add(v819);
											core::ptr::copy((v50 as u64) as *const u8, (v827 as u64) as *mut u8, 104);
											v898 = (cx.fp as u64).wrapping_add(57384);
											v899 = (((v898 as u64)) as *const u32).read_unaligned();
											v900 = (cx.fp as u64).wrapping_add(57440);
											v901 = (((v900 as u64)) as *const u32).read_unaligned();
											v907 = v899.wrapping_add(v896.wrapping_mul(v901).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v908 = bsl_r(v818, splat(v907 as u32), v823);
											v909 = v907;
											i541ef593bb211bfa(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v51, v909);
											core::ptr::copy((v839 as u64) as *const u8, (v837 as u64) as *mut u8, 88);
											i095b1006f3822e17(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v837, 4294967295u32);
											core::ptr::copy((v843 as u64) as *const u8, (v841 as u64) as *mut u8, 248);
											id989a18959303cec(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v818, v841);
											core::ptr::copy((v847 as u64) as *const u8, (v845 as u64) as *mut u8, 64);
											core::ptr::copy((v845 as u64) as *const u8, (v849 as u64) as *mut u8, 64);
											v917 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v849 as u64) as *const u8, (v917 as u64) as *mut u8, 64);
											v919 = i152e55f8df0b6399(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v818, a1, v50, v894, v917, 0u32, v896, 0u32, 0u32, a2);
											if ((!v919)) {
												v923 = orr_r(v821, v818);
												(v864, v865, v866) = (v923, v876, v908);
												break 'b86;
											} else {
												(v864, v865, v866) = (v821, v876, v908);
												break 'b86;
											}
										} else {
											(v864, v865, v866) = (v821, v876, v823);
											break 'b86;
										}
									}
								} else {
									(v864, v865, v866) = (v821, v822, v823);
									break 'b86;
								}
							}
						}
						v867 = bic_r(v818, v864);
						v868 = any(&v867);
						if v868 {
							v926 = v819.wrapping_add(1u32);
							if v868 {
								if ((v926 < v55)) {
									(v818, v819, v820, v821, v822, v823) = (v867, v926, v835, v864, v865, v866);
									continue 'l62;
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
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe fn i54f2d012f1cfd329(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v112: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v7, v88);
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
		v99 = and_r(v7, v98);
		v100 = bic_r(v7, v99);
		v101 = any(&v100);
		if v101 {
			v112 = (cx.fp as u64).wrapping_add(19968);
			v114 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v53, v114);
			v117 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v118 = (((v70 as u64)) as *const u32).read_unaligned();
			v119 = (cx.fp as u64).wrapping_add(21504);
			i5cb6d132dbf65f77(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v67, v115, 0u64, 2u32, v117, v118);
			v121 = (cx.fp as u64).wrapping_add(27136);
			core::ptr::copy((v121 as u64) as *const u8, (v119 as u64) as *mut u8, 48);
			core::ptr::copy((v119 as u64) as *const u8, (v112 as u64) as *mut u8, 48);
			v124 = ic4e4c259fc1a62b9(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v100, v112, v81);
			v126 = ceq_r(v124, R([vdupq_n_u32(0); 2]));
			v127 = and_r(v100, v126);
			v128 = orr_r(v99, v127);
			v129 = bic_r(v100, v128);
			v130 = any(&v129);
			if v130 {
				v134 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v135 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v129, v53, v134);
				v137 = { let b = bits(&v129); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v135.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
				v139 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v137));
				{ let i = words2(v139); stj_u32(v129, v81, |j| ((0u64.wrapping_add((v135 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wv_outputs`, called.
pub(super) unsafe fn i550019cb4fd77c75(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: u32) -> R<2> {
	let mut v5: R<2>;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v118: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v146: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v147: R<2>;
	let mut v198: bool;
	let mut v164: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v200: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v218: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v247: R<2>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 2]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = if044ac8f2b96b7b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 8], &v69, 176);
					v77 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words2(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words2(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words2(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words2(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 8], &v69, 48);
					v87 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v69, 256);
					v89 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v69, 256);
					v91 = i3b3524b940c7ece0(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v110 = fla((cx.fp as u64).wrapping_add(23808), 168);
					i459eabcde7a20d86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v98, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v181 = i8a4e7c15a46550a3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v182 = lo::<2, 4>(v181);
										v184 = lo::<2, 4>(shr64(v181, (32u64 as u32) % 64));
										v185 = i9691508bad063aeb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v184, v182);
										(v194, v195, v196, v197) = (v98, v185, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v198 = any(&v194);
												if v198 {
													v203 = cne_r(v195, splat(4294967295u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														v208 = i5ef0d9297ef998f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v204, a1, v109, v122, a7, a8, a9, v195);
														v209 = v208;
														v210 = and_r(v204, v209);
														v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v196);
														v212 = orr_r(v197, v210);
														v213 = bic_r(v204, v212);
														v214 = bic_r(v213, v96);
														v215 = any(&v214);
														if v215 {
															v218 = i2171cd4ac7dde55c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v109, v184, v182, v195);
															(v194, v195, v196, v197) = (v214, v218, v211, v212);
															continue 'l29;
														} else {
															v200 = v211;
															break 'b42;
														}
													} else {
														v200 = v196;
														break 'b42;
													}
												} else {
													v200 = v196;
													break 'b42;
												}
											}
											if v99 {
												v221 = and_r(v200, splat(1));
												v222 = add_r(a9, splat(12u32 as u32));
												v225 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v222), 1);
												v231 = cne_r(v221, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v232 = bic_r(v98, v231);
												v233 = bsl_r(v232, splat(0u32 as u32), splat(1u32 as u32));
												v192 = v233;
												break 'b30;
											} else {
												v192 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v187 = ib6cc4af3ea08baae(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v188 = v187;
										v189 = bic_r(v98, v188);
										v190 = bsl_r(v189, splat(0u32 as u32), splat(1u32 as u32));
										v192 = v190;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v236 = ceq_r(v192, splat(1u32 as u32));
										v239 = and_r(v236, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v240 = and_r(v98, v239);
										v241 = any(&v240);
										if v241 {
											id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v240, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v247 = bsl_r(v98, v192, v97);
									v73 = v247;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = i8a4e7c15a46550a3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
				v131 = lo::<2, 4>(v130);
				v133 = lo::<2, 4>(shr64(v130, (32u64 as u32) % 64));
				v134 = i9691508bad063aeb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = i5ef0d9297ef998f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, a1, v109, v122, a7, a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a7, a8, a11, add_r(splat(a12 as u32), v143), splat((1i64 as i32) as u32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = i2171cd4ac7dde55c(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									(v141, v142, v143) = (v165, v175, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `merge_xpasses`'s chunk of every lane.
pub(super) unsafe fn i5562e04c1c375374(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i3c8e9e2f73bebe8e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_atomic_less`, called.
pub(super) unsafe fn i5567cc9354c38ff7(cx: Cx, k: R<2>, a0: u64) {
	let mut v0: R<2>;
	let mut v2: u32;
	let mut v3: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 2]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words2(v9); let ys = words2(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v22 = bsl_r(v16, v21, v10);
				v24 = ceq_r(v22, v9);
				v25 = and_r(v16, v24);
				v26 = orr_r(v11, v25);
				v27 = bic_r(v16, v26);
				v28 = bsl_r(v27, v22, v9);
				(v8, v9, v10, v11) = (v27, v28, v22, v26);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_encruns_inner`, called.
pub(super) unsafe fn i55a78d9bb3de08c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v43: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v61: u64;
	let mut v64: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v104: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v120: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<4>;
	let mut v127: u32;
	let mut v128: u64;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: R<4>;
	let mut v141: R<4>;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v53);
			v61 = a1.wrapping_add((((v53.wrapping_mul(v43) as u64)).wrapping_mul(4u64)));
			v64 = a2.wrapping_add(((v53.wrapping_mul(v45) as u64)));
			v70 = ((v53.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v71 = a4.wrapping_add(v70);
			v72 = a5.wrapping_add(v70);
			v75 = add_r(splat(a27.wrapping_sub(v57).wrapping_mul(8u32) as u32), a28);
			v80 = (((v71.wrapping_add((((0u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v81 = cge_r(v75, splat(v80 as u32));
			v82 = v81;
			v83 = bic_r(v5, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v87 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v88 = (v87 != 0u32);
					if v88 {
						v103 = splat(if v88 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v101 = bsl_r(v83, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v88 { u32::MAX } else { 0 }));
						v103 = v101;
						break 'b8;
					}
				}
				v104 = bsl_r(v83, v103, v81);
				v91 = v104;
				break 'b7;
			} else {
				v91 = v81;
				break 'b7;
			}
		}
		v92 = v91;
		v93 = and_r(v5, v92);
		v94 = bic_r(v5, v93);
		v95 = any(&v94);
		if v95 {
			v106 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v107 = fla((cx.fp as u64).wrapping_add(26624), 208);
			if26dda24640e4ec1(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v61, v64, true);
			v109 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v123);
			v125 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v127 = (((v61.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v128 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v47, v127);
			v129 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v94, 64);
			v131 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v133 = lda_u32(add64(v131, splat64(4u64 as u64)), v94);
			v134 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i7329f8ee1269d304(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v128, v106, v133);
			v136 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v94, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v94, 104);
			v139 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i41e13724f9ecd78b(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v106, v112, v124, v125);
			v141 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v94, 352);
			i325e4c9f11f29eed(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v94, v139, v75);
			return ;
		} else {
			return ;
		}
	}
}

