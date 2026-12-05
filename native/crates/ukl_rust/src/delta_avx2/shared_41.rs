//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e2f72eaa95c6f04(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: u32;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: bool;
	let mut v58: u64;
	let mut v59: u64;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v65: R<1>;
	let mut v73: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v89: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v158: u64;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v172: i64;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v194: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u64;
	let mut v224: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v277: i64;
	let mut v278: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v288: bool;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v306: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v304: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v316: bool;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v329: R<1>;
	let mut v331: R<1>;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v376: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v350: i64;
	let mut v351: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v389: i64;
	let mut v390: R<2>;
	let mut v391: i64;
	let mut v393: i64;
	let mut v394: R<2>;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: u32;
	let mut v418: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: bool;
	let mut v435: i64;
	let mut v436: R<2>;
	let mut v439: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v453: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = iec1be03a62d0c29b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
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
			v62 = i99a0c3882f22c996(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v53, v59, v60, v61, splat(a2 as u32));
			(v67, v68, v69, v70, v71, v72) = (v53, v62, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v73 = any(&v67);
					if v73 {
						v84 = cne_r(v68, splat(4294967295u32 as u32));
						v85 = and_r(v67, v84);
						v86 = any(&v85);
						if v86 {
							v89 = if0424a87fc2d1c67(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v85, a0, v68);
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
								v110 = i77015e0598430712(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v106, a0, a2, v68);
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
						v124 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v121, a0, v76, 29u32);
						v126 = cne_r(v124, splat(4294967295u32 as u32));
						v127 = and_r(v121, v126);
						v128 = any(&v127);
						if v128 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(v76)[last(&v127)] as u32));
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
							v141 = i51e1c90e855a8c70(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v138, a0, a2, 28u32);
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
							v159 = if754b108c0718046(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v155, a0, v76, v158, a3);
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
									i5f200945348c2e63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a1, 0u32, splat64(v170 as u64), splat64(v171 as u64), splat64(v172 as u64), (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v174 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v165, a0, v76, 30u32);
									v176 = cne_r(v174, splat(4294967295u32 as u32));
									v177 = and_r(v165, v176);
									v178 = any(&v177);
									if v178 {
										v181 = i5db0298ae68ba16b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v177, a0, a1, a2, (-1i64 as i32), v174, a3);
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
									v194 = i51e1c90e855a8c70(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v191, a0, a2, 27u32);
									v196 = ceq_r(v194, splat(4294967295u32 as u32));
									v197 = and_r(v191, v196);
									v198 = bsl_r(v197, splat(4294967295u32 as u32), v190);
									v199 = orr_r(v189, v197);
									v200 = bic_r(v191, v199);
									v201 = any(&v200);
									if v201 {
										'b41: {
											v204 = if0424a87fc2d1c67(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v200, a0, v194);
											v207 = cne_r(and_r(v204, splat(65535u32 as u32)), splat(23u32 as u32));
											v208 = and_r(v200, v207);
											v209 = any(&v208);
											if v209 {
												(((a3 as u64)) as *mut u32).write_unaligned((words1(v194)[last(&v208)] as u32));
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
											v224 = i99a0c3882f22c996(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v219, v222, v60, v223, v194);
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
																v248 = id5bf070a3219545b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v244, a0, v228);
																v250 = ceq_r(v248, R([vdupq_n_u32(0); 1]));
																v251 = and_r(v244, v250);
																v252 = bic_r(v244, v251);
																v253 = bic_r(v252, v229);
																v254 = any(&v253);
																if v254 {
																	'b55: {
																		v257 = if0424a87fc2d1c67(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v253, a0, v228);
																		v259 = bsl_r(v253, and_r(v257, splat(65535u32 as u32)), v230);
																		v261 = ceq_r(v259, splat(25u32 as u32));
																		v262 = and_r(v253, v261);
																		v263 = bic_r(v253, v261);
																		v264 = any(&v262);
																		if v264 {
																			v277 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																			v278 = i28008b91e6d7b1c7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v262, a0, a1, a2, v231, v277, v228, a3);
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
																						v306 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v292, a0, v228, 33u32);
																						v308 = ceq_r(v306, splat(4294967295u32 as u32));
																						v309 = and_r(v292, v308);
																						v310 = any(&v309);
																						if v310 {
																							(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v309)] as u32));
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
																							v329 = if0424a87fc2d1c67(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v326, a0, v306);
																							v331 = bsl_r(v326, and_r(v329, splat(65535u32 as u32)), v233);
																							v333 = cne_r(v331, splat(25u32 as u32));
																							v334 = and_r(v326, v333);
																							v335 = any(&v334);
																							if v335 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v306)[last(&v334)] as u32));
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
																							v351 = i28008b91e6d7b1c7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v346, a0, a1, a2, v231, v350, v306, a3);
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
																							v366 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v361, a0, v228, 35u32);
																							v368 = ceq_r(v366, splat(4294967295u32 as u32));
																							v369 = and_r(v361, v368);
																							v370 = any(&v369);
																							if v370 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v369)] as u32));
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
																							v394 = i596891aac3ee3d8c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a0, v366);
																							i921962ce38d2e610(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v386, a1, 1u32, v389, v171, v390, v391, v393, v394);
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
																											v417 = (words1(v416)[first(&v407) & 7] as u32);
																											v418 = i799c3d3b78c7f4b5(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v407, a0, v228, v417);
																											v420 = ceq_r(v418, splat(4294967295u32 as u32));
																											v421 = and_r(v407, v420);
																											v422 = any(&v421);
																											if v422 {
																												(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v421)] as u32));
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
																												v436 = cat_w(v399, R([vdupq_n_u32(0); 1]));
																												ib37f44ad682fddbd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a1, 2u32, v435, v171, v390, v391, v436, cat_w(v418, R([vdupq_n_u32(0); 1])));
																												v439 = ieddea1abb82da48b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v432, a0, a1, v418, a3);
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
																					(((a3 as u64)) as *mut u32).write_unaligned((words1(v228)[last(&v362)] as u32));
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
																v461 = i816c1fc2881cf562(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v273, a0, v194, v228);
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

/// `px_insert`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e4bd50731ce14f7(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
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
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	v0 = k;
	v7 = 0u32;
	v15 = (l64(a0)[first(&v0) & 7] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0) & 7] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v0);
		(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v0, splat(0u32 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
		'l3: loop {
			v47 = any(&v34);
			if v47 {
				v50 = clt_r(v35, v30);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b10: {
						v55 = bsl_r(v51, v27, v36);
						v56 = add_r(v55, splat(4u32 as u32));
						v57 = mul_r(splat(5u32 as u32), v35);
						v63 = lda_u32(add64(a0, cat_w(add_r(v56, mul_r(splat(4u32 as u32), add_r(v57, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v51);
						v64 = bsl_r(v51, v63, v37);
						v66 = cne_r(v64, a2);
						v67 = and_r(v51, v66);
						v68 = bic_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v72 = bsl_r(v68, v27, v38);
							v73 = add_r(v72, splat(4u32 as u32));
							v79 = lda_u32(add64(a0, cat_w(add_r(v73, mul_r(splat(4u32 as u32), add_r(v57, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v80 = bsl_r(v68, v79, v39);
							v81 = bsl_r(v68, v27, v40);
							v82 = add_r(v81, splat(4u32 as u32));
							v88 = lda_u32(add64(a0, cat_w(add_r(v82, mul_r(splat(4u32 as u32), add_r(v57, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v89 = bsl_r(v68, v88, v41);
							v90 = bsl_r(v68, v27, v42);
							v91 = add_r(v90, splat(4u32 as u32));
							v97 = lda_u32(add64(a0, cat_w(add_r(v91, mul_r(splat(4u32 as u32), add_r(v57, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v98 = bsl_r(v68, v97, v43);
							v99 = if00225b69c0a7aed(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v108 = { let a = l64(v106); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v109 = bsl_r(v68, v108, v44);
							v110 = bsl_r(v68, v27, v45);
							v111 = add_r(v110, splat(4u32 as u32));
							v117 = lda_u32(add64(a0, cat_w(add_r(v111, mul_r(splat(4u32 as u32), add_r(v57, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v68);
							v118 = bsl_r(v68, v117, v46);
							sta_u32(add64(a0, cat_w(add_r(v118, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v68, v109);
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v72, v80, v81, v89, v90, v98, v109, v110, v118);
							break 'b10;
						} else {
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v38, v39, v40, v41, v42, v43, v44, v45, v46);
							break 'b10;
						}
					}
					if v52 {
						v137 = bsl_r(v51, add_r(v35, splat(1u32 as u32)), v35);
						(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v51, v137, v55, v64, v126, v127, v128, v129, v130, v131, v132, v133, v134);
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
		i1a1735c3841dfade(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `enc_forms`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6b8728cba7daaf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	'b5: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = (l64(a0)[first(&v0) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = (l64(a1)[first(&v0) & 7] as u64);
		v20 = eq64(a1, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b8: {
				v25 = add64(a0, splat64(68u64 as u64));
				v26 = lda_u32(v25, v0);
				v28 = clt_r(a2, v26);
				v29 = and_r(v0, v28);
				v30 = any(&v29);
				if v30 {
					v37 = lda_u32(add64(a0, splat64(72u64 as u64)), v29);
					v39 = cne_r(v37, splat(1u32 as u32));
					v40 = bic_r(v29, v39);
					v41 = any(&v40);
					if v41 {
						v49 = lda_u32(v25, v40);
						v50 = ic38a317ea92a0941(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v40, a1, v49, a2);
						v52 = cne_r(v50, splat(0u32 as u32));
						v53 = bic_r(v40, v52);
						v55 = bsl_r(v40, bsl_r(v53, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
						(v44, v45) = (v29, v55);
						break 'b8;
					} else {
						(v44, v45) = (v29, splat(1u32 as u32));
						break 'b8;
					}
				} else {
					(v44, v45) = (v4, splat(v8 as u32));
					break 'b8;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v58 = lda_u32(v25, v46);
				v59 = add64(a0, splat64(80u64 as u64));
				v60 = lda_u32(v59, v46);
				v62 = cge_r(a2, add_r(v58, v60));
				v63 = v62;
				v64 = and_r(v46, v63);
				v65 = lda_u32(v25, v64);
				v66 = sub_r(a2, v65);
				v67 = lda_u32(v59, v64);
				v68 = sub_r(v66, v67);
				v70 = lda_u32(add64(a0, splat64(76u64 as u64)), v64);
				v73 = and_r(v62, cge_r(v68, v70));
				v74 = and_r(v46, v73);
				v75 = bsl_r(v74, splat(0u32 as u32), v45);
				v76 = orr_r(v44, v74);
				v77 = bic_r(v46, v76);
				v78 = bsl_r(v77, splat(1u32 as u32), v75);
				v34 = v78;
				break 'b5;
			} else {
				v34 = v45;
				break 'b5;
			}
		} else {
			v32 = i2b91e206a284762c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v14, v18, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `k0_pass_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e6bdddadab4041e(cx: Cx) {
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
	i08046993c387cef2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e7d2ecb03319ee9(cx: Cx) {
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
	ic1fe54e2240d63be(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e8955a00d9091ad(cx: Cx, k: R<1>, a0: u32, a1: u32, a2: u64) -> u32 {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9e9dcfc9885bd09f(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = i6439c6ce2d3409c7(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `intern_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9ec2ecef7c5e771b(cx: Cx) {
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
	ia5732a7633f40fa4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f239e21bfb7e42d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i36ff9686e0356cbd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i275daf3702b5d194(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			ibf30ac48bd3a5e2a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `phase_gone`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f2d781cc38f5345(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: u32;
	let mut v91: R<1>;
	'b3: {
		v2 = k;
		v15 = lda_u64(a1, v2);
		v16 = lda_u64(a1, v2);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v22 = lda_u32(add64(v16, splat64(28u64 as u64)), v2);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v2, v24);
		v26 = bsl_r(v25, v18, v20);
		v31 = lda_u32(add64(v15, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = fla((cx.fp as u64).wrapping_add(9472), 24);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v31);
		v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
		v41 = fla((cx.fp as u64).wrapping_add(10240), 24);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			i4554cc70ee44f76a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, a1, v40);
			v49 = fla((cx.fp as u64).wrapping_add(14848), 24);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
			break 'b3;
		} else {
			i818014822bf4736d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v2, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(14848), 24);
			cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(14848), &v2, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(10240), &v2, 24);
	v57 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
	v58 = sub_r(a3, v57);
	v59 = fla((cx.fp as u64).wrapping_add(9488), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(9488)) as *const u8, iota(0), 24);
	v62 = cge_r(v58, v60);
	v63 = and_r(v2, v62);
	v64 = bic_r(v2, v63);
	v65 = any(&v64);
	if v65 {
		v67 = a2.wrapping_add(352u64);
		v68 = (((v67 as u64)) as *const u64).read_unaligned();
		v69 = (v68 as u32);
		v70 = fla((cx.fp as u64).wrapping_add(9492), 24);
		v71 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v72 = add_r(v71, v58);
		v73 = ld_u32(((cx.fp as u64).wrapping_add(9472)) as *const u8, iota(0), 24);
		v74 = i84959d1d1a00c21d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v73);
		v75 = v69.wrapping_add(40u32);
		v77 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v64, a2, v75, v72, 0u32, v74);
		v78 = (((v67 as u64)) as *const u64).read_unaligned();
		v79 = (v78 as u32);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(9492)) as *const u8, iota(0), 24);
		v81 = add_r(v80, v58);
		v82 = lda_u64(a1, v64);
		v84 = lda_u32(add64(a1, splat64(44u64 as u64)), v64);
		v88 = lda_u32(add64(v82, cat_w(add_r(v84, v36), R([vdupq_n_u32(0); 1]))), v64);
		v89 = v79.wrapping_add(40u32);
		v91 = i87671ce4b70b7fd3(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v64, a2, v89, v81, 1u32, cat_w(v88, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f4d85f2eb2da109(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v13: R<1>;
	let mut v23: R<2>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v30: R<1>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<2>;
	let mut v139: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v171: R<1>;
	let mut v153: R<2>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v221: R<2>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v13 = R([vdupq_n_u32(0); 1]);
		v23 = cat_w(a3, R([vdupq_n_u32(0); 1]));
		v25 = (((a2 & 63u32)) as u64);
		v27 = add64(shr64(v23, (v25 as u32) % 64), splat64(1u64 as u64));
		v28 = { let w0 = l64(v27); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
		v30 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v28)));
		v36 = sub64(v23, shl64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v30, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), (v25 as u32) % 64));
		v37 = add_r(splat(a2 as u32), v30);
		v38 = (18446744073709551614u64 as u32);
		v39 = add_r(v37, splat(v38 as u32));
		v40 = and_r(v39, splat(63u32 as u32));
		v43 = lo::<1, 2>(shrv64(v36, and_r(lo::<1, 2>(cat_w(v40, R([vdupq_n_u32(0); 1]))), splat(63))));
		v45 = add_r(R(core::array::from_fn(|r| vshlq_u32(v30.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v43);
		v47 = clt_r(v40, splat(32u32 as u32));
		v48 = bic_r(v4, v47);
		v51 = bsl_r(v48, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v39, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
		v53 = add_r(v51, splat(((18446744073709551615u64 as u32)) as u32));
		v55 = and_r((lo::<1, 2>(v36)), v53);
		v58 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v45.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
		v61 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v58), 1);
		v66 = cne_r(and_r(ne64(and_r(v61, splat64(1u64 as u64)), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
		v67 = and_r(v4, v66);
		v68 = bic_r(v4, v66);
		v69 = any(&v67);
		if v69 {
			v74 = i08d805556ce46720(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v67, a0, add_r(a1, and_r((lo::<1, 2>(v61)), splat(v38 as u32))), v55);
			v75 = bsl_w(v67, v74, splat64(0u64 as u64));
			v78 = v75;
			break 'b3;
		} else {
			v78 = splat64(0u64 as u64);
			break 'b3;
		}
	}
	'b8: {
		v79 = any(&v68);
		if v79 {
			'b11: {
				v83 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v68, a1), 1);
				v84 = i4b953f0061a90d1f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v68, a0, a1, a2, a3);
				v85 = bsl_r(v68, v84, splat(0u32 as u32));
				v89 = cne_r(and_r(ceq_r(v83, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v90 = and_r(v68, v89);
				v91 = bic_r(v68, v89);
				v92 = any(&v90);
				if v92 {
					'b14: {
						v99 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v85), 1);
						v100 = bsl_r(v90, v99, splat(0u32 as u32));
						v102 = bsl_w(v90, cat_w(v100, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64));
						v103 = add_r(a1, splat(4u32 as u32));
						v106 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v90, v103), 1);
						v107 = bsl_r(v90, v106, splat(0u32 as u32));
						v111 = cne_r(and_r(ceq_r(v107, splat(0u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
						v112 = and_r(v90, v111);
						v113 = bic_r(v90, v111);
						v114 = bsl_w(v112, v102, splat64(0u64 as u64));
						v115 = any(&v113);
						if v115 {
							'b17: {
								v129 = cne_r(and_r(ceq_r(v107, splat(((18446744071562067968u64 as u32)) as u32)), splat(1)), splat((0i64 as i32) as u32));
								v130 = and_r(v113, v129);
								v131 = bic_r(v113, v129);
								v134 = bsl_w(v130, sx64(v100), splat64(0u64 as u64));
								v135 = any(&v131);
								if v135 {
									'b19: {
										v145 = bsl_r(v131, add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v107.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(0u32 as u32));
										v148 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v145), 1);
										v149 = bsl_r(v131, v148, splat(0u32 as u32));
										if v135 {
											(v155, v156, v157, v158, v159, v160, v161, v162) = (v131, splat(0u32 as u32), v149, splat(v10 as u32), splat(v10 as u32), splat(v10 as u32), splat(0u32 as u32), v13);
											'l18: loop {
												'b24: {
													v166 = cne_r(and_r(clt_r(v156, v157), splat(1)), splat((0i64 as i32) as u32));
													v167 = and_r(v155, v166);
													v168 = bic_r(v155, v166);
													v169 = any(&v167);
													if v169 {
														v177 = add_r(v156, R(core::array::from_fn(|r| vshlq_u32(sub_r(v157, v156).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))));
														v179 = bsl_r(v167, R(core::array::from_fn(|r| vshlq_u32(v177.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32))))), v158);
														v181 = add_r(add_r(v145, v179), splat(8u32 as u32));
														v184 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v167, v181), 1);
														v186 = and_r(cle_r(v184, a3), splat(1));
														v187 = add_r(v177, splat(1u32 as u32));
														v189 = cne_r(v186, splat((0i64 as i32) as u32));
														v190 = and_r(v167, v189);
														v191 = bic_r(v167, v189);
														v193 = bsl_r(v191, v156, bsl_r(v190, v187, v159));
														v195 = bsl_r(v191, v177, bsl_r(v190, v157, v160));
														v196 = bsl_r(v167, v193, v156);
														v197 = bsl_r(v167, v195, v157);
														(v200, v201, v202, v203, v204) = (v196, v197, v179, v193, v195);
														break 'b24;
													} else {
														(v200, v201, v202, v203, v204) = (v156, v157, v158, v159, v160);
														break 'b24;
													}
												}
												v205 = bsl_r(v168, v200, v161);
												v206 = orr_r(v162, v168);
												v207 = bic_r(v155, v206);
												v208 = any(&v207);
												if v208 {
													(v155, v156, v157, v158, v159, v160, v161, v162) = (v207, v200, v201, v202, v203, v204, v205, v206);
													continue 'l18;
												} else {
													v171 = v205;
													break 'b19;
												}
											}
										} else {
											v171 = splat(0u32 as u32);
											break 'b19;
										}
									}
									if v135 {
										v214 = add_r(add_r(v145, R(core::array::from_fn(|r| vshlq_u32(v171.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(4u32 as u32));
										v217 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v131, v214), 1);
										v221 = bsl_w(v131, orr_r(shl64(cat_w(v217, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v102), v134);
										v152 = v221;
										break 'b17;
									} else {
										v152 = v134;
										break 'b17;
									}
								} else {
									v152 = v134;
									break 'b17;
								}
							}
							v153 = bsl_w(v113, v152, v114);
							v138 = v153;
							break 'b14;
						} else {
							v138 = v114;
							break 'b14;
						}
					}
					v139 = bsl_w(v90, v138, splat64(0u64 as u64));
					v118 = v139;
					break 'b11;
				} else {
					v118 = splat64(0u64 as u64);
					break 'b11;
				}
			}
			v121 = ld_u64(base_on(&v91, 0u64.wrapping_add((a0 as u64))), ix_on(v91, v85), 1);
			v123 = bsl_w(v68, bsl_w(v91, v121, v118), v78);
			v95 = v123;
			break 'b8;
		} else {
			v95 = v78;
			break 'b8;
		}
	}
	return v95;
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f6bec60f137705e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = ic6865656214e21a7(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = iec2759bb3446eae4(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i166da527fedb1436(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `merge_segments_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f8c4936ae34df00(cx: Cx) {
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
	i52397275ce76b8d1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ukl_sg_inclusive_sum_ref`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fa451395d682382(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u32;
	let mut v7: R<1>;
	let mut v8: u32;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: u32;
	v0 = k;
	v4 = 0u32;
	(v7, v8, v9) = (a0, 1u32, splat(v4 as u32));
	'l1: loop {
		v10 = { let v = words1(v7); let l = words1(splat(v8 as u32)); let b = bits(&v0); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
		v11 = iota(cx.lid0 % 32);
		v13 = cge_r(v11, splat(v8 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = bsl_r(v15, v7, bsl_r(v14, v10, v9));
		v19 = cge_r(a1, splat(v8 as u32));
		v20 = and_r(v0, v19);
		v22 = bsl_r(v20, add_r(v7, v17), v7);
		v23 = any(&v0);
		if v23 {
			v25 = v8.wrapping_shl(1u32 as u32);
			if v23 {
				if ((v25 < 8u32)) {
					(v7, v8, v9) = (v22, v25, v17);
					continue 'l1;
				} else {
					return v22;
				}
			} else {
				return v22;
			}
		} else {
			return v22;
		}
	}
}

