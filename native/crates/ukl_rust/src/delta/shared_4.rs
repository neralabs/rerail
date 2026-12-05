//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_walk`, called.
pub(super) unsafe fn i0d38a3b47f254450(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v8: u32;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v56: R<2>;
	let mut v57: u32;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v68: R<2>;
	let mut v76: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v91: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v112: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v170: R<4>;
	let mut v171: R<4>;
	let mut v172: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v289: bool;
	let mut v460: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v317: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v377: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v388: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: i64;
	let mut v394: R<4>;
	let mut v395: R<4>;
	let mut v399: R<2>;
	let mut v400: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v408: R<2>;
	let mut v412: R<2>;
	let mut v410: R<2>;
	let mut v413: u32;
	let mut v414: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: bool;
	let mut v430: R<4>;
	let mut v431: i64;
	let mut v434: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: bool;
	let mut v447: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v46 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
		v49 = cne_r(and_r(v46, splat(65535u32 as u32)), splat(21u32 as u32));
		v50 = and_r(v1, v49);
		v51 = any(&v50);
		if v51 {
			sta_u32(a3, v50, a2);
			(v56, v57) = (v50, 4u32);
			break 'b3;
		} else {
			(v56, v57) = (v6, v8);
			break 'b3;
		}
	}
	'b7: {
		v58 = bic_r(v1, v56);
		v59 = any(&v58);
		if v59 {
			v61 = add64(a0, splat64(8u64 as u64));
			v62 = lda_u64(v61, v58);
			v63 = add64(a0, splat64(32u64 as u64));
			v64 = lda_u64(v61, v58);
			v65 = ied46d479c2b36bfb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
							v95 = bsl_r(v87, R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), v72);
							v97 = ceq_r(v95, splat(26u32 as u32));
							v98 = and_r(v87, v97);
							v100 = ceq_r(v73, splat(0u32 as u32));
							v101 = and_r(v98, v100);
							v102 = bic_r(v98, v100);
							v104 = bsl_r(v102, v75, bsl_r(v101, v71, v74));
							v105 = bsl_r(v98, v104, v75);
							v107 = bsl_r(v98, add_r(v73, splat(1u32 as u32)), v73);
							v108 = bic_r(v87, v56);
							v109 = any(&v108);
							if v109 {
								v112 = i669e499634972d1b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
								(v70, v71, v72, v73, v74, v75) = (v108, v112, v95, v107, v104, v105);
								continue 'l6;
							} else {
								(v78, v79) = (v107, v105);
								break 'b12;
							}
						} else {
							(v78, v79) = (v73, v75);
							break 'b12;
						}
					} else {
						(v78, v79) = (v73, v75);
						break 'b12;
					}
				}
				'b17: {
					v81 = cne_r(v78, splat(1u32 as u32));
					v82 = and_r(v58, v81);
					v83 = any(&v82);
					if v83 {
						sta_u32(a3, v82, a2);
						v116 = bsl_r(v82, splat(5u32 as u32), splat(v57 as u32));
						v117 = orr_r(v56, v82);
						(v120, v121) = (v117, v116);
						break 'b17;
					} else {
						(v120, v121) = (v56, splat(v57 as u32));
						break 'b17;
					}
				}
				v122 = bic_r(v58, v120);
				v123 = any(&v122);
				if v123 {
					'b22: {
						v125 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v122, a0, v79, 29u32);
						v127 = cne_r(v125, splat(4294967295u32 as u32));
						v128 = and_r(v122, v127);
						v129 = any(&v128);
						if v129 {
							sta_u32(a3, v128, v79);
							v133 = bsl_r(v128, splat(6u32 as u32), v121);
							v134 = orr_r(v120, v128);
							(v137, v138) = (v134, v133);
							break 'b22;
						} else {
							(v137, v138) = (v120, v121);
							break 'b22;
						}
					}
					v139 = bic_r(v122, v137);
					v140 = any(&v139);
					if v140 {
						'b27: {
							v142 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v139, a0, a2, 28u32);
							v144 = cne_r(v142, splat(4294967295u32 as u32));
							v145 = and_r(v139, v144);
							v146 = any(&v145);
							if v146 {
								sta_u32(a3, v145, a2);
								v150 = bsl_r(v145, splat(7u32 as u32), v138);
								v151 = orr_r(v137, v145);
								(v154, v155) = (v151, v150);
								break 'b27;
							} else {
								(v154, v155) = (v137, v138);
								break 'b27;
							}
						}
						v156 = bic_r(v139, v154);
						v157 = any(&v156);
						if v157 {
							v159 = fla((cx.fp as u64).wrapping_add(1792), 8);
							v160 = id5b20ff2b0333cb0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v156, a0, v79, v159, a3);
							v162 = cne_r(v160, splat(4294967295u32 as u32));
							v163 = and_r(v156, v162);
							v164 = bsl_r(v163, v160, v155);
							v165 = orr_r(v154, v163);
							v166 = bic_r(v156, v165);
							v167 = any(&v166);
							if v167 {
								'b34: {
									v170 = add64(a0, splat64(168u64 as u64));
									v171 = lda_u64(v170, v166);
									v172 = cat_w(a2, R([vdupq_n_u32(0); 2]));
									v173 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
									i493875c09848d51e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a1, 0u32, v171, v172, v173, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v175 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a0, v79, 30u32);
									v177 = cne_r(v175, splat(4294967295u32 as u32));
									v178 = and_r(v166, v177);
									v179 = any(&v178);
									if v179 {
										v182 = i3ccd269600d65096(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, a1, a2, splat((-1i64 as i32) as u32), v175, a3);
										v184 = cne_r(v182, splat(4294967295u32 as u32));
										v185 = and_r(v178, v184);
										v186 = bsl_r(v185, v182, v164);
										v187 = orr_r(v165, v185);
										(v190, v191) = (v187, v186);
										break 'b34;
									} else {
										(v190, v191) = (v165, v164);
										break 'b34;
									}
								}
								v192 = bic_r(v166, v190);
								v193 = any(&v192);
								if v193 {
									v195 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v192, a0, a2, 27u32);
									v197 = ceq_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v192, v197);
									v199 = bsl_r(v198, splat(4294967295u32 as u32), v191);
									v200 = orr_r(v190, v198);
									v201 = bic_r(v192, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v201, a0, v195);
											v208 = cne_r(and_r(v205, splat(65535u32 as u32)), splat(23u32 as u32));
											v209 = and_r(v201, v208);
											v210 = any(&v209);
											if v210 {
												sta_u32(a3, v209, v195);
												v214 = bsl_r(v209, splat(8u32 as u32), v199);
												v215 = orr_r(v200, v209);
												(v218, v219) = (v215, v214);
												break 'b41;
											} else {
												(v218, v219) = (v200, v199);
												break 'b41;
											}
										}
										v220 = bic_r(v201, v218);
										v221 = any(&v220);
										if v221 {
											v223 = lda_u64(v61, v220);
											v224 = lda_u64(v61, v220);
											v225 = ied46d479c2b36bfb(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, v223, v63, v224, v195);
											(v228, v229, v230, v231, v232, v233, v234, v235) = (v220, v225, v218, splat(v8 as u32), splat((0i64 as i32) as u32), v219, splat(v8 as u32), splat(v8 as u32));
											'l44: loop {
												'b49: {
													v236 = any(&v228);
													if v236 {
														v244 = cne_r(v229, splat(4294967295u32 as u32));
														v245 = and_r(v228, v244);
														v246 = any(&v245);
														if v246 {
															'b54: {
																v249 = i0ee3070baf76c6b1(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v245, a0, v229);
																v251 = ceq_r(v249, R([vdupq_n_u32(0); 2]));
																v252 = and_r(v245, v251);
																v253 = bic_r(v245, v252);
																v254 = bic_r(v253, v230);
																v255 = any(&v254);
																if v255 {
																	'b55: {
																		v258 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v254, a0, v229);
																		v260 = bsl_r(v254, and_r(v258, splat(65535u32 as u32)), v231);
																		v262 = ceq_r(v260, splat(25u32 as u32));
																		v263 = and_r(v254, v262);
																		v264 = bic_r(v254, v262);
																		v265 = any(&v263);
																		if v265 {
																			v278 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																			v279 = i922f94cbf032fa24(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v263, a0, a1, a2, v232, v278, v229, a3);
																			v281 = cne_r(v279, splat(4294967295u32 as u32));
																			v282 = and_r(v263, v281);
																			v283 = bsl_r(v282, v279, v233);
																			v284 = orr_r(v230, v282);
																			(v287, v288) = (v283, v284);
																			break 'b55;
																		} else {
																			(v287, v288) = (v233, v230);
																			break 'b55;
																		}
																	}
																	'b62: {
																		v289 = any(&v264);
																		if v289 {
																			'b65: {
																				v292 = ceq_r(v260, splat(26u32 as u32));
																				v293 = and_r(v264, v292);
																				v294 = bic_r(v264, v292);
																				v295 = any(&v293);
																				if v295 {
																					'b66: {
																						v307 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v229, 33u32);
																						v309 = ceq_r(v307, splat(4294967295u32 as u32));
																						v310 = and_r(v293, v309);
																						v311 = any(&v310);
																						if v311 {
																							sta_u32(a3, v310, v229);
																							v320 = bsl_r(v310, splat(9u32 as u32), v287);
																							v321 = orr_r(v288, v310);
																							(v324, v325) = (v321, v320);
																							break 'b66;
																						} else {
																							(v324, v325) = (v288, v287);
																							break 'b66;
																						}
																					}
																					v326 = bic_r(v293, v252);
																					v327 = bic_r(v326, v324);
																					v328 = any(&v327);
																					if v328 {
																						'b78: {
																							v330 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v327, a0, v307);
																							v332 = bsl_r(v327, and_r(v330, splat(65535u32 as u32)), v234);
																							v334 = cne_r(v332, splat(25u32 as u32));
																							v335 = and_r(v327, v334);
																							v336 = any(&v335);
																							if v336 {
																								sta_u32(a3, v335, v307);
																								v340 = bsl_r(v335, splat(10u32 as u32), v325);
																								v341 = orr_r(v324, v335);
																								(v344, v345) = (v341, v340);
																								break 'b78;
																							} else {
																								(v344, v345) = (v324, v325);
																								break 'b78;
																							}
																						}
																						v346 = bic_r(v327, v252);
																						v347 = bic_r(v346, v344);
																						v348 = any(&v347);
																						if v348 {
																							v351 = lda_u64(add64(a0, splat64(184u64 as u64)), v347);
																							v352 = i922f94cbf032fa24(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v347, a0, a1, a2, v232, v351, v307, a3);
																							v354 = cne_r(v352, splat(4294967295u32 as u32));
																							v355 = and_r(v347, v354);
																							v356 = bsl_r(v355, v352, v345);
																							v357 = orr_r(v344, v355);
																							(v314, v315, v316) = (v356, v357, v332);
																							break 'b65;
																						} else {
																							(v314, v315, v316) = (v345, v344, v332);
																							break 'b65;
																						}
																					} else {
																						(v314, v315, v316) = (v325, v324, v234);
																						break 'b65;
																					}
																				} else {
																					(v314, v315, v316) = (v287, v288, v234);
																					break 'b65;
																				}
																			}
																			v317 = any(&v294);
																			if v317 {
																				'b77: {
																					v361 = ceq_r(v260, splat(27u32 as u32));
																					v362 = and_r(v294, v361);
																					v363 = bic_r(v294, v361);
																					v364 = any(&v362);
																					if v364 {
																						'b79: {
																							v367 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v362, a0, v229, 35u32);
																							v369 = ceq_r(v367, splat(4294967295u32 as u32));
																							v370 = and_r(v362, v369);
																							v371 = any(&v370);
																							if v371 {
																								sta_u32(a3, v370, v229);
																								v380 = bsl_r(v370, splat(11u32 as u32), v314);
																								v381 = orr_r(v315, v370);
																								(v384, v385) = (v381, v380);
																								break 'b79;
																							} else {
																								(v384, v385) = (v315, v314);
																								break 'b79;
																							}
																						}
																						v386 = bic_r(v362, v252);
																						v387 = bic_r(v386, v384);
																						v388 = any(&v387);
																						if v388 {
																							v390 = lda_u64(v170, v387);
																							v391 = sx64(v232);
																							v392 = ((-1i64 as i32) as i64);
																							v394 = lda_u64(add64(a0, splat64(192u64 as u64)), v387);
																							v395 = i2cea1161e338385f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a0, v367);
																							i493875c09848d51e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a1, 1u32, v390, v172, v391, v392, v394, v395);
																							if v388 {
																								(v399, v400, v401, v402, v403) = (v387, 0u32, v235, v385, v384);
																								'l88: loop {
																									'b91: {
																										if ((v400 == 0u32)) {
																											v408 = bsl_r(v399, splat(34u32 as u32), v401);
																											v412 = v408;
																											break 'b91;
																										} else {
																											v410 = bsl_r(v399, splat(36u32 as u32), v401);
																											v412 = v410;
																											break 'b91;
																										}
																									}
																									'b94: {
																										v413 = (words2(v412)[first(&v399) & 7] as u32);
																										v414 = i612cab47dd777918(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v399, a0, v229, v413);
																										v416 = ceq_r(v414, splat(4294967295u32 as u32));
																										v417 = and_r(v399, v416);
																										v418 = any(&v417);
																										if v418 {
																											sta_u32(a3, v417, v229);
																											v421 = bsl_r(v417, splat(12u32 as u32), v402);
																											v422 = orr_r(v403, v417);
																											(v425, v426) = (v422, v421);
																											break 'b94;
																										} else {
																											(v425, v426) = (v403, v402);
																											break 'b94;
																										}
																									}
																									'b97: {
																										v427 = bic_r(v399, v425);
																										v428 = any(&v427);
																										if v428 {
																											v430 = lda_u64(v170, v427);
																											v431 = (v400 as i64);
																											i493875c09848d51e(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a1, 2u32, v430, v172, v391, v392, splat64(v431 as u64), cat_w(v414, R([vdupq_n_u32(0); 2])));
																											v434 = i56fa7b6d439ab3cd(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, a1, v414, a3);
																											v436 = cne_r(v434, splat(4294967295u32 as u32));
																											v437 = and_r(v427, v436);
																											v438 = bsl_r(v437, v434, v426);
																											v439 = orr_r(v425, v437);
																											(v442, v443) = (v439, v438);
																											break 'b97;
																										} else {
																											(v442, v443) = (v425, v426);
																											break 'b97;
																										}
																									}
																									v444 = bic_r(v399, v442);
																									v445 = any(&v444);
																									if v445 {
																										v447 = v400.wrapping_add(1u32);
																										if v445 {
																											if ((v447 < 2u32)) {
																												(v399, v400, v401, v402, v403) = (v444, v447, v412, v443, v442);
																												continue 'l88;
																											} else {
																												(v374, v375, v376) = (v443, v442, v412);
																												break 'b77;
																											}
																										} else {
																											(v374, v375, v376) = (v443, v442, v412);
																											break 'b77;
																										}
																									} else {
																										(v374, v375, v376) = (v443, v442, v412);
																										break 'b77;
																									}
																								}
																							} else {
																								(v374, v375, v376) = (v385, v384, v235);
																								break 'b77;
																							}
																						} else {
																							(v374, v375, v376) = (v385, v384, v235);
																							break 'b77;
																						}
																					} else {
																						(v374, v375, v376) = (v314, v315, v235);
																						break 'b77;
																					}
																				}
																				v377 = any(&v363);
																				if v377 {
																					sta_u32(a3, v363, v229);
																					v456 = bsl_r(v363, splat(13u32 as u32), v374);
																					v457 = orr_r(v375, v363);
																					(v298, v299, v300, v301) = (v457, v456, v316, v376);
																					break 'b62;
																				} else {
																					(v298, v299, v300, v301) = (v375, v374, v316, v376);
																					break 'b62;
																				}
																			} else {
																				(v298, v299, v300, v301) = (v315, v314, v316, v235);
																				break 'b62;
																			}
																		} else {
																			(v298, v299, v300, v301) = (v288, v287, v234, v235);
																			break 'b62;
																		}
																	}
																	v302 = bic_r(v254, v252);
																	v303 = bic_r(v302, v298);
																	v305 = bsl_r(v303, add_r(v232, splat((1i64 as i32) as u32)), v232);
																	(v268, v269, v270, v271, v272, v273) = (v298, v260, v305, v299, v300, v301);
																	break 'b54;
																} else {
																	(v268, v269, v270, v271, v272, v273) = (v230, v231, v232, v233, v234, v235);
																	break 'b54;
																}
															}
															v274 = bic_r(v245, v268);
															v275 = any(&v274);
															if v275 {
																v460 = i669e499634972d1b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v274, a0, v195, v229);
																(v228, v229, v230, v231, v232, v233, v234, v235) = (v274, v460, v268, v269, v270, v271, v272, v273);
																continue 'l44;
															} else {
																(v238, v239) = (v268, v271);
																break 'b49;
															}
														} else {
															(v238, v239) = (v230, v233);
															break 'b49;
														}
													} else {
														(v238, v239) = (v230, v233);
														break 'b49;
													}
												}
												v240 = bic_r(v220, v238);
												v241 = bsl_r(v240, splat(4294967295u32 as u32), v239);
												v68 = v241;
												break 'b7;
											}
										} else {
											v68 = v219;
											break 'b7;
										}
									} else {
										v68 = v199;
										break 'b7;
									}
								} else {
									v68 = v191;
									break 'b7;
								}
							} else {
								v68 = v164;
								break 'b7;
							}
						} else {
							v68 = v155;
							break 'b7;
						}
					} else {
						v68 = v138;
						break 'b7;
					}
				} else {
					v68 = v121;
					break 'b7;
				}
			}
		} else {
			v68 = splat(v57 as u32);
			break 'b7;
		}
	}
	return v68;
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn i0d49b9622033e867(cx: Cx) {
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
	i0546065d5d46d545(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_flips`, called.
pub(super) unsafe fn i0d6a7af58485b608(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32, a4: i32) -> R<2> {
	let mut v1: R<2>;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	'b5: {
		v1 = k;
		v21 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
		v25 = lda_u32(add64(v21, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
		v30 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v31 = and_r(v1, v30);
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			'b6: {
				v35 = add64(a0, splat64(184u64 as u64));
				v36 = lda_u64(v35, v32);
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v51 = lda_u32(add64(v36, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v52 = lda_u64(v35, v32);
				if v37 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v62 = lda_u32(add64(v52, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v56 as u32)))), R([vdupq_n_u32(0); 2]))), v32);
				v63 = ia1187cf876d54026(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v32, a0, a1, a2, v51, a3, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v32, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ia1187cf876d54026(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v66, a0, a1, a2, v51, a3, v51);
					v71 = bsl_r(v66, ceq_r(v69, splat(a3 as u32)), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v32, v74, splat(if true { u32::MAX } else { 0 }));
			v40 = v75;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `anti_rows_header`'s chunk of every lane.
pub(super) unsafe fn i0d6b618a2de1eae5(cx: Cx) {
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
	ic91a653f0c5110b7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `probe_of_key`, called.
pub(super) unsafe fn i0d6dfb25069023c5(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: u32) {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v31: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v31 = v12.wrapping_add(1u32);
					if v19 {
						if ((v31 < a4)) {
							(v12, v13) = (v31, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(6912), 352);
	ie0404b981a7b6f17(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, splat64(v21 as u64), splat(a4 as u32));
	v24 = fla((cx.fp as u64).wrapping_add(59392), 352);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
	v26 = fla((cx.fp as u64).wrapping_add(18432), 352);
	cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
	return ;
}

/// `scan_marked`, called.
pub(super) unsafe fn i0d7c037d2865e04b(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b3: {
		v1 = k;
		v12 = add_r(a2, splat(2u32 as u32));
		v14 = clt_r(a3, v12);
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, v12);
			v22 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v19.0[r], vdupq_n_s32(-1))))));
			v23 = and_r(v19, splat(1));
			v25 = add_r(v22, mul_r(splat(4u32 as u32), v23));
			v28 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v16, v25), 1);
			v30 = ceq_r(v23, splat(1u32 as u32));
			v31 = bic_r(v16, v30);
			v32 = ceq_r(v28, splat(4294967295u32 as u32));
			v33 = and_r(v32, splat(1));
			v39 = bsl_r(v16, cne_r(bsl_r(v31, and_r(orr_r(v32, ceq_r(v28, splat(4294967294u32 as u32))), splat(1)), v33), R([vdupq_n_u32(0); 2])), splat(if true { u32::MAX } else { 0 }));
			v42 = v39;
			break 'b3;
		} else {
			v42 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v42;
}

/// `order_passes_items_inner`, called.
pub(super) unsafe fn i0d8b1f764332ac20(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = iedf525788b3c7c23(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `delta_set_grid`, called.
pub(super) unsafe fn i0dbac3a01379c123(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) {
	let mut v1: R<2>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v20: u32;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	'b3: {
		v1 = k;
		v11 = (((a1 as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		(((a0.wrapping_add((((0u32.wrapping_add(v11) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(a2);
		v20 = 64u32.wrapping_add(3u32.wrapping_mul(v11));
		v23 = a0.wrapping_add((((v20 as u64)).wrapping_mul(4u64)));
		if ((v13 != 0u32)) {
			v31 = a2;
			break 'b3;
		} else {
			v29 = a2.wrapping_add(8u32).wrapping_sub(1u32).checked_div(8u32).unwrap_or(0);
			v31 = v29;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v31);
	(((a0.wrapping_add((((v20.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	(((a0.wrapping_add((((v20.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `replace_rows_clear_inner`, called.
pub(super) unsafe fn i0dd91b156a77710c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
				v113 = (((v70.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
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

/// `k0_pass_stmts_items_inner`, called.
pub(super) unsafe fn i0de2f00da90167f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i854a91b821b38e0f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_index`, called.
pub(super) unsafe fn i0e316599d7cb4fef(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) {
	let mut v18: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v40: u64;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<4>;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v134: R<2>;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<4>;
	let mut v139: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v199: R<2>;
	let mut v235: R<2>;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v151: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v243: bool;
	let mut v203: R<4>;
	let mut v205: R<4>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v159: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v169: R<2>;
	let mut v172: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v184: R<4>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<4>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v327: R<4>;
	let mut v329: R<2>;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v256: R<2>;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v270: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v278: R<4>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v333: R<4>;
	let mut v334: R<4>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v346: R<2>;
	let mut v195: u32;
	let mut v287: R<2>;
	let mut v290: R<4>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v298: R<2>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v309: R<2>;
	let mut v312: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v320: R<2>;
	let mut v324: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 2]);
	v23 = 0u64;
	v24 = 0u32;
	v40 = (l64(a0)[first(&v18) & 7] as u64);
	v42 = eq64(a0, splat64(v40 as u64));
	v43 = bic_r(v18, v42);
	v44 = any(&v43);
	if v44 {
		v46 = i3d8ee48b959592fa(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v18, a0, a1);
		v48 = lda_u64(add64(a0, splat64(616u64 as u64)), v18);
		v50 = add64(a0, v48);
		v52 = lda_u32(add64(a0, splat64(632u64 as u64)), v18);
		v54 = and_r((lo::<2, 4>(v46)), v52);
		(v58, v59, v60, v61, v62) = (v18, v54, splat(v24 as u32), splat(if false { u32::MAX } else { 0 }), v22);
		'l3: loop {
			'b6: {
				v65 = add64(v50, mul64(cat_w(v59, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v66 = { let a = l64(v65); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v58); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
				v67 = bsl_r(v58, v66, v60);
				v69 = ceq_r(v67, splat(0u32 as u32));
				v70 = and_r(v58, v69);
				v71 = any(&v70);
				if v71 {
					v74 = { let a = l64(v65); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(a1, splat(1u32 as u32))); let b = bits(&v70); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
					v75 = bsl_r(v70, v74, v67);
					v77 = ceq_r(v75, splat(0u32 as u32));
					v78 = and_r(v70, v77);
					v79 = bsl_r(v78, splat(if true { u32::MAX } else { 0 }), v61);
					v80 = orr_r(v62, v78);
					v81 = bic_r(v70, v80);
					v83 = ceq_r(v75, splat(4294967295u32 as u32));
					v84 = and_r(v81, v83);
					(v87, v88, v89, v90) = (v80, v84, v75, v79);
					break 'b6;
				} else {
					(v87, v88, v89, v90) = (v62, v22, v67, v61);
					break 'b6;
				}
			}
			'b9: {
				v91 = bic_r(v58, v87);
				v92 = bic_r(v91, v88);
				v93 = any(&v92);
				if v93 {
					v96 = if531ae44144dd979(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v92, a0, sub_r(v89, splat(1u32 as u32)), a1);
					v97 = v96;
					v98 = and_r(v92, v97);
					v99 = orr_r(v87, v98);
					v100 = bic_r(v92, v99);
					v101 = bic_r(v100, v88);
					v104 = bsl_r(v101, and_r(add_r(v59, splat(1u32 as u32)), v52), v59);
					(v107, v108) = (v99, v104);
					break 'b9;
				} else {
					(v107, v108) = (v87, v59);
					break 'b9;
				}
			}
			v109 = bic_r(v58, v107);
			v110 = any(&v109);
			if v110 {
				(v58, v59, v60, v61, v62) = (v109, v108, v67, v90, v107);
				continue 'l3;
			} else {
				'b15: {
					v114 = lda_u64(add64(a0, splat64(608u64 as u64)), v18);
					v116 = cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2]));
					sta_u32(add64(a0, add64(v114, v116)), v18, v108);
					v121 = v90;
					v122 = and_r(v18, v121);
					v123 = any(&v122);
					if v123 {
						v126 = lda_u32(add64(a0, splat64(344u64 as u64)), v122);
						(v134, v135, v136, v137, v138) = (v122, 0u32, splat(v24 as u32), splat(v24 as u32), splat64(v23 as u64));
						'l14: loop {
							v139 = any(&v134);
							if v139 {
								v142 = clt_r(splat(v135 as u32), v126);
								v143 = and_r(v134, v142);
								v144 = any(&v143);
								if v144 {
									'b30: {
										v151 = lda_u64(add64(a0, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v135)) as u64)) as u64)), v143);
										v153 = eq64(v151, splat64(0u64 as u64));
										v154 = and_r(v143, v153);
										v155 = bic_r(v143, v154);
										v156 = any(&v155);
										if v156 {
											v159 = v151;
											v160 = add64(a0, v159);
											v161 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v155, a0, a1, splat(v135 as u32));
											v169 = bsl_r(v155, and_r((lo::<2, 4>(shr64(mul64(v161, splat64(11400714819323198485u64 as u64)), (32u64 as u32) % 64))), v52), v136);
											v172 = add64(v160, mul64(cat_w(v169, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
											v174 = { let a = l64(v172); let xs = words2(add_r(a1, splat(1u32 as u32))); let ys = [0; 8]; let b = bits(&v155); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											v175 = bsl_r(v155, v174, v137);
											v176 = v159;
											v184 = bsl_w(v155, mul64(shr64(add64(add64(v176, mul64(splat64(4u64 as u64), add64(cat_w(v52, R([vdupq_n_u32(0); 2])), splat64(1u64 as u64)))), splat64(63u64 as u64)), 6), splat64(64u64 as u64)), v138);
											sta_u32(add64(a0, add64(v184, v116)), v155, v175);
											(v191, v192, v193) = (v169, v175, v184);
											break 'b30;
										} else {
											(v191, v192, v193) = (v136, v137, v138);
											break 'b30;
										}
									}
									if v144 {
										v195 = v135.wrapping_add(1u32);
										(v134, v135, v136, v137, v138) = (v143, v195, v191, v192, v193);
										continue 'l14;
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
				}
				'b23: {
					v130 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a2.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v131 = and_r(v18, v130);
					v132 = any(&v131);
					if v132 {
						v199 = lda_u32(add64(a0, splat64(344u64 as u64)), v131);
						(v235, v236, v237, v238, v239, v240, v241, v242) = (v131, 0u32, splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32), splat(v24 as u32));
						'l22: loop {
							v243 = any(&v235);
							if v243 {
								v246 = clt_r(splat(v236 as u32), v199);
								v247 = and_r(v235, v246);
								v248 = any(&v247);
								if v248 {
									'b38: {
										v251 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v247, a0, a1, splat(v236 as u32));
										v252 = v251;
										v256 = lda_u8(add64(a0, splat64(((376u32.wrapping_add(v236) as u64)) as u64)), v247);
										v258 = ceq_r(v256, splat(1u32 as u32));
										v259 = v252;
										v261 = eor_r(v259, splat64(9223372036854775808u64 as u64));
										v262 = v258;
										v263 = and_r(v247, v262);
										v264 = bic_r(v247, v262);
										v266 = bsl_r(v263, (lo::<2, 4>(v261)), v237);
										v270 = bsl_r(v264, eor_r(((lo::<2, 4>(v259))), splat(2147483648u32 as u32)), v266);
										v274 = bsl_r(v264, splat(0u32 as u32), bsl_r(v263, (lo::<2, 4>(shr64(v261, (32u64 as u32) % 64))), v238));
										v275 = add64(a0, splat64(776u64 as u64));
										v278 = add64(v275, splat64(((16u32.wrapping_mul(v236) as u64)) as u64));
										v279 = { let a = l64(v278); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v280 = bsl_r(v247, v279, v239);
										v282 = clt_r(v270, v280);
										v283 = and_r(v247, v282);
										v284 = any(&v283);
										if v284 {
											{ let a = l64(v278); let xs = words2(v270); let ys = [0; 8]; let b = bits(&v283); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b38;
										} else {
											break 'b38;
										}
									}
									'b41: {
										v290 = add64(v278, splat64(4u64 as u64));
										v291 = { let a = l64(v290); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v292 = bsl_r(v247, v291, v240);
										v294 = cgt_r(v270, v292);
										v295 = and_r(v247, v294);
										v296 = any(&v295);
										if v296 {
											{ let a = l64(v290); let xs = words2(v270); let ys = [0; 8]; let b = bits(&v295); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b41;
										} else {
											break 'b41;
										}
									}
									'b44: {
										v301 = add64(v278, splat64(8u64 as u64));
										v302 = { let a = l64(v301); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v303 = bsl_r(v247, v302, v241);
										v305 = clt_r(v274, v303);
										v306 = and_r(v247, v305);
										v307 = any(&v306);
										if v307 {
											{ let a = l64(v301); let xs = words2(v274); let ys = [0; 8]; let b = bits(&v306); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_min((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b44;
										} else {
											break 'b44;
										}
									}
									'b47: {
										v312 = add64(v278, splat64(12u64 as u64));
										v313 = { let a = l64(v312); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v247); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
										v314 = bsl_r(v247, v313, v242);
										v316 = cgt_r(v274, v314);
										v317 = and_r(v247, v316);
										v318 = any(&v317);
										if v318 {
											{ let a = l64(v312); let xs = words2(v274); let ys = [0; 8]; let b = bits(&v317); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
											break 'b47;
										} else {
											break 'b47;
										}
									}
									if v248 {
										v324 = v236.wrapping_add(1u32);
										(v235, v236, v237, v238, v239, v240, v241, v242) = (v247, v324, v270, v274, v280, v292, v303, v314);
										continue 'l22;
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							} else {
								break 'b23;
							}
						}
					} else {
						break 'b23;
					}
				}
				'b33: {
					v203 = lda_u64(add64(a0, splat64(624u64 as u64)), v18);
					v205 = add64(a0, v203);
					v208 = add64(v205, mul64(cat_w(v108, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
					v210 = { let a = l64(v208); let xs = words2(a2); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
					v213 = v210;
					v214 = ceq_r(v213, splat((0i64 as i32) as u32));
					v217 = and_r(v214, cne_r(a2, splat((0i64 as i32) as u32)));
					v218 = bic_r(v18, v217);
					v219 = bsl_r(v218, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v220 = cne_r(v213, splat((0i64 as i32) as u32));
					v224 = and_r(v220, ceq_r(add_r(v213, a2), splat((0i64 as i32) as u32)));
					v225 = bic_r(v18, v224);
					v229 = sub_r(v219, bsl_r(v225, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v231 = cne_r(v229, splat((0i64 as i32) as u32));
					v232 = and_r(v18, v231);
					v233 = any(&v232);
					if v233 {
						v327 = add64(a0, splat64(644u64 as u64));
						{ let a = l64(v327); let xs = words2(v229); let ys = [0; 8]; let b = bits(&v232); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						break 'b33;
					} else {
						break 'b33;
					}
				}
				v333 = mul64(v46, sx64(a2));
				v334 = add64(a0, splat64(636u64 as u64));
				v335 = lo::<2, 4>(v333);
				v336 = { let a = l64(v334); let xs = words2(v335); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v339 = clt_r(add_r(v336, v335), v336);
				v340 = bic_r(v18, v339);
				v341 = bsl_r(v340, splat(0u32 as u32), splat(1u32 as u32));
				v342 = add64(a0, splat64(640u64 as u64));
				{ let a = l64(v342); let xs = words2(add_r((lo::<2, 4>(shr64(v333, (32u64 as u32) % 64))), v341)); let ys = [0; 8]; let b = bits(&v18); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				return ;
			}
		}
	} else {
		i0b0335eb2a09dad7(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v18, v40, a1, a2);
		return ;
	}
}

/// `clif_f16_end`, called.
pub(super) unsafe fn i0e429897ae7617bf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = i807b8a123d77ad62(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i074a679cf3dcb3bb(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = lda_u32(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
	v20 = clt_r(v13, v18);
	v21 = bic_r(v0, v20);
	return bsl_r(v21, v18, v13);
}

/// `own_live`, called.
pub(super) unsafe fn i0e62d03ae6a30e67(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<4>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	'b5: {
		v3 = k;
		v11 = ia48004150b2f0934(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v13 = ceq_r(v11, R([vdupq_n_u32(0); 2]));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = add64(a3, splat64(60u64 as u64));
				v19 = lda_u32(v18, v15);
				v21 = ceq_r(v19, splat(4294967295u32 as u32));
				v22 = bic_r(v15, v21);
				v23 = any(&v22);
				if v23 {
					v28 = lda_u32(v18, v22);
					v29 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v22, a3, a4, v28);
					v30 = bsl_w(v22, v29, splat64((0i64 as i64) as u64));
					v33 = v30;
					break 'b6;
				} else {
					v33 = splat64((0i64 as i64) as u64);
					break 'b6;
				}
			}
			(v35, v36, v37, v38) = (v15, splat(a1 as u32), splat(if false { u32::MAX } else { 0 }), v14);
			'l7: loop {
				'b12: {
					v39 = any(&v35);
					if v39 {
						v45 = cne_r(v36, a2);
						v46 = and_r(v35, v45);
						v47 = any(&v46);
						if v47 {
							v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
							i4a8e4ebed3bc8a4c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v36);
							v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
							v56 = i57db89c0318b6b44(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, v50, a3, v33, a4);
							v57 = v56;
							v58 = and_r(v46, v57);
							v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v37);
							v60 = orr_r(v38, v58);
							v61 = bic_r(v46, v60);
							v62 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v63 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v64 = bsl_r(v61, v63, v36);
							(v35, v36, v37, v38) = (v61, v64, v59, v60);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v15, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v26 = v42;
				break 'b5;
			}
		} else {
			v26 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v26;
}

/// `wave_head_size_items`'s chunk of every lane.
pub(super) unsafe fn i0e6fe41bf4ad9944(cx: Cx) {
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
	id61019ac67587287(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `ic_get`, called.
pub(super) unsafe fn i0e9ed240d766e15b(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v17: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: i64;
	let mut v42: R<4>;
	let mut v44: u64;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: R<4>;
	let mut v55: u64;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v77: R<4>;
	let mut v79: u64;
	let mut v82: u64;
	let mut v92: bool;
	let mut v150: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v160: R<4>;
	let mut v155: u64;
	let mut v156: R<4>;
	let mut v157: u64;
	let mut v158: R<4>;
	let mut v214: u64;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v218: u32;
	let mut v219: u64;
	let mut v220: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: u64;
	let mut v232: R<4>;
	let mut v233: u64;
	let mut v234: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v94: u64;
	let mut v95: R<4>;
	let mut v96: u64;
	let mut v97: R<4>;
	let mut v162: i64;
	let mut v163: u64;
	let mut v164: R<4>;
	let mut v165: i64;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v173: R<4>;
	let mut v177: R<4>;
	let mut v179: i64;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v187: u64;
	let mut v240: u64;
	let mut v348: u64;
	let mut v121: u64;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v202: R<4>;
	let mut v207: R<4>;
	let mut v209: u64;
	let mut v212: u64;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<4>;
	let mut v249: R<2>;
	let mut v252: R<4>;
	let mut v254: R<4>;
	let mut v255: R<4>;
	let mut v260: R<4>;
	let mut v261: u64;
	let mut v263: R<4>;
	let mut v266: u64;
	let mut v269: u64;
	let mut v350: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v356: R<4>;
	let mut v357: R<2>;
	let mut v360: R<4>;
	let mut v362: R<4>;
	let mut v363: R<4>;
	let mut v368: R<4>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v371: R<4>;
	let mut v374: u64;
	let mut v377: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v143: R<4>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v274: u64;
	let mut v382: u64;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v282: R<4>;
	let mut v283: R<2>;
	let mut v286: R<4>;
	let mut v288: R<4>;
	let mut v289: R<4>;
	let mut v294: R<4>;
	let mut v296: R<2>;
	let mut v297: u64;
	let mut v298: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v303: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: u64;
	let mut v314: R<4>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v322: R<4>;
	let mut v323: R<2>;
	let mut v326: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v334: R<4>;
	let mut v336: R<4>;
	let mut v338: R<4>;
	let mut v340: u64;
	let mut v343: u64;
	let mut v384: R<2>;
	let mut v386: R<2>;
	let mut v387: R<2>;
	let mut v390: R<4>;
	let mut v391: R<2>;
	let mut v394: R<4>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v404: R<4>;
	let mut v406: u64;
	let mut v409: u64;
	'b3: {
		v17 = k;
		v30 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		if ((v30 == 0u32)) {
			v42 = splat64(v36 as u64);
			break 'b3;
		} else {
			if ((v30 == 1u32)) {
				'b10: {
					v44 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
					v45 = cat_w(a1, R([vdupq_n_u32(0); 2]));
					v46 = (v32 as u64);
					v47 = mul64(v45, splat64(v46 as u64));
					if ((v32 == 0u32)) {
						v55 = 0u64;
						break 'b10;
					} else {
						if ((v32 >= 64u32)) {
							v79 = (!0u64);
							v55 = v79;
							break 'b10;
						} else {
							v82 = 1u64.wrapping_shl(v46 as u32).wrapping_sub(1u64);
							v55 = v82;
							break 'b10;
						}
					}
				}
				v57 = lo::<2, 4>(shr64(v47, (6u64 as u32) % 64));
				v59 = lo::<2, 4>(and_r(v47, splat64(63u64 as u64)));
				v60 = mul_r(splat(8u32 as u32), v57);
				v63 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v60), 1);
				v64 = add_r(v60, splat(8u32 as u32));
				v67 = ld_u64((0u64.wrapping_add((v44 as u64))) as *const u8, ix_on(v17, v64), 1);
				v69 = shrv64(v63, and_r(lo::<2, 4>(cat_w(v59, R([vdupq_n_u32(0); 2]))), splat(63)));
				v70 = shl64(v67, (1u64 as u32) % 64);
				v77 = add64(splat64(v36 as u64), and_r(orr_r(v69, shlv64(v70, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v59), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v55 as u64)));
				v42 = v77;
				break 'b3;
			} else {
				if ((v30 == 2u32)) {
					v85 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					(v89, v90, v91) = (v17, splat(v85 as u32), splat(0u32 as u32));
					'l13: loop {
						'b24: {
							v92 = any(&v89);
							if v92 {
								v102 = cgt_r(sub_r(v90, v91), splat(1u32 as u32));
								v103 = and_r(v89, v102);
								v104 = any(&v103);
								if v104 {
									v108 = R(core::array::from_fn(|r| vshlq_u32(add_r(v91, v90).0[r], vdupq_n_s32(-1))));
									v109 = i62adf992a8539d31(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v103, a0, v108);
									v111 = cle_r(v109, a1);
									v112 = and_r(v103, v111);
									v113 = bic_r(v103, v111);
									v114 = bsl_r(v112, v108, v91);
									v115 = bsl_r(v113, v108, v90);
									(v89, v90, v91) = (v103, v115, v114);
									continue 'l13;
								} else {
									break 'b24;
								}
							} else {
								break 'b24;
							}
						}
						'b43: {
							v94 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v95 = cat_w(v91, R([vdupq_n_u32(0); 2]));
							v96 = (v32 as u64);
							v97 = mul64(v95, splat64(v96 as u64));
							if ((v32 == 0u32)) {
								v121 = 0u64;
								break 'b43;
							} else {
								if ((v32 >= 64u32)) {
									v145 = (!0u64);
									v121 = v145;
									break 'b43;
								} else {
									v148 = 1u64.wrapping_shl(v96 as u32).wrapping_sub(1u64);
									v121 = v148;
									break 'b43;
								}
							}
						}
						v123 = lo::<2, 4>(shr64(v97, (6u64 as u32) % 64));
						v125 = lo::<2, 4>(and_r(v97, splat64(63u64 as u64)));
						v126 = mul_r(splat(8u32 as u32), v123);
						v129 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v126), 1);
						v130 = add_r(v126, splat(8u32 as u32));
						v133 = ld_u64((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v17, v130), 1);
						v135 = shrv64(v129, and_r(lo::<2, 4>(cat_w(v125, R([vdupq_n_u32(0); 2]))), splat(63)));
						v136 = shl64(v133, (1u64 as u32) % 64);
						v143 = add64(splat64(v36 as u64), and_r(orr_r(v135, shlv64(v136, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v125), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v121 as u64)));
						v42 = v143;
						break 'b3;
					}
				} else {
					if ((v30 == 3u32)) {
						'b25: {
							v150 = (v32 == 0u32);
							if v150 {
								v160 = splat64(0u64 as u64);
								break 'b25;
							} else {
								'b34: {
									v155 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
									v156 = cat_w(a1, R([vdupq_n_u32(0); 2]));
									v157 = (v32 as u64);
									v158 = mul64(v156, splat64(v157 as u64));
									if v150 {
										v187 = 0u64;
										break 'b34;
									} else {
										if ((v32 >= 64u32)) {
											v209 = (!0u64);
											v187 = v209;
											break 'b34;
										} else {
											v212 = 1u64.wrapping_shl(v157 as u32).wrapping_sub(1u64);
											v187 = v212;
											break 'b34;
										}
									}
								}
								v189 = lo::<2, 4>(shr64(v158, (6u64 as u32) % 64));
								v191 = lo::<2, 4>(and_r(v158, splat64(63u64 as u64)));
								v192 = mul_r(splat(8u32 as u32), v189);
								v195 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v192), 1);
								v196 = add_r(v192, splat(8u32 as u32));
								v199 = ld_u64((0u64.wrapping_add((v155 as u64))) as *const u8, ix_on(v17, v196), 1);
								v201 = shrv64(v195, and_r(lo::<2, 4>(cat_w(v191, R([vdupq_n_u32(0); 2]))), splat(63)));
								v202 = shl64(v199, (1u64 as u32) % 64);
								v207 = and_r(orr_r(v201, shlv64(v202, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v191), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v187 as u64));
								v160 = v207;
								break 'b25;
							}
						}
						v162 = (((a0.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
						v163 = (v162 as u64);
						v164 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v165 = (v163 as i64);
						v168 = mul64(v164, splat64(((((v165 as u32)) as u64)) as u64));
						v169 = cat_w(a1, R([vdupq_n_u32(0); 2]));
						v173 = shl64(mul64(v169, splat64(v165.wrapping_shr((32i64 as i64) as u32) as u64)), (16u64 as u32) % 64);
						v177 = add64(splat64(v36 as u64), add64(v173, shr64(v168, (16u64 as u32) % 64)));
						v179 = (((a0.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
						v180 = add64(v177, splat64(v179 as u64));
						v182 = add64(v180, v160);
						v42 = v182;
						break 'b3;
					} else {
						if ((v30 == 4u32)) {
							'b37: {
								v214 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v215 = (v214 as u64);
								v216 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
								v218 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v219 = (v218 as u64);
								v220 = (v32 as u64);
								v225 = v219.wrapping_mul(v220).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64).wrapping_mul(64u64);
								v226 = (v215 as u64);
								v227 = cat_w(v216, R([vdupq_n_u32(0); 2]));
								v228 = mul64(v227, splat64(v220 as u64));
								if ((v32 == 0u32)) {
									v240 = 0u64;
									break 'b37;
								} else {
									if ((v32 >= 64u32)) {
										v266 = (!0u64);
										v240 = v266;
										break 'b37;
									} else {
										v269 = 1u64.wrapping_shl(v220 as u32).wrapping_sub(1u64);
										v240 = v269;
										break 'b37;
									}
								}
							}
							'b50: {
								v242 = lo::<2, 4>(shr64(v228, (6u64 as u32) % 64));
								v244 = lo::<2, 4>(and_r(v228, splat64(63u64 as u64)));
								v245 = mul_r(splat(8u32 as u32), v242);
								v248 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v245), 1);
								v249 = add_r(v245, splat(8u32 as u32));
								v252 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v249), 1);
								v254 = shrv64(v248, and_r(lo::<2, 4>(cat_w(v244, R([vdupq_n_u32(0); 2]))), splat(63)));
								v255 = shl64(v252, (1u64 as u32) % 64);
								v260 = and_r(orr_r(v254, shlv64(v255, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v244), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v240 as u64));
								v261 = (v34 as u64);
								v263 = add64(splat64(v225 as u64), mul64(v227, splat64(v261 as u64)));
								if ((v34 == 0u32)) {
									v274 = 0u64;
									break 'b50;
								} else {
									if ((v34 >= 64u32)) {
										v340 = (!0u64);
										v274 = v340;
										break 'b50;
									} else {
										v343 = 1u64.wrapping_shl(v261 as u32).wrapping_sub(1u64);
										v274 = v343;
										break 'b50;
									}
								}
							}
							v276 = lo::<2, 4>(shr64(v263, (6u64 as u32) % 64));
							v278 = lo::<2, 4>(and_r(v263, splat64(63u64 as u64)));
							v279 = mul_r(splat(8u32 as u32), v276);
							v282 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v279), 1);
							v283 = add_r(v279, splat(8u32 as u32));
							v286 = ld_u64((0u64.wrapping_add((v226 as u64))) as *const u8, ix_on(v17, v283), 1);
							v288 = shrv64(v282, and_r(lo::<2, 4>(cat_w(v278, R([vdupq_n_u32(0); 2]))), splat(63)));
							v289 = shl64(v286, (1u64 as u32) % 64);
							v294 = and_r(orr_r(v288, shlv64(v289, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v278), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v274 as u64));
							v296 = lo::<2, 4>(and_r(v294, splat64(127u64 as u64)));
							v297 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
							v298 = shr64(v294, (7u64 as u32) % 64);
							v300 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 2]));
							v301 = cat_w(v296, R([vdupq_n_u32(0); 2]));
							v303 = add64(v298, mul64(v300, v301));
							v305 = ceq_r(v296, splat(0u32 as u32));
							v306 = bic_r(v17, v305);
							v308 = cge_r(v296, splat(64u32 as u32));
							v309 = bic_r(v306, v308);
							v310 = (!0u64);
							v314 = bsl_w(v306, bsl_w(v309, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(v301), splat(63))), splat64(1u64 as u64)), splat64(v310 as u64)), splat64(0u64 as u64));
							v316 = lo::<2, 4>(shr64(v303, (6u64 as u32) % 64));
							v318 = lo::<2, 4>(and_r(v303, splat64(63u64 as u64)));
							v319 = mul_r(splat(8u32 as u32), v316);
							v322 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v319), 1);
							v323 = add_r(v319, splat(8u32 as u32));
							v326 = ld_u64((0u64.wrapping_add((v297 as u64))) as *const u8, ix_on(v17, v323), 1);
							v328 = shrv64(v322, and_r(lo::<2, 4>(cat_w(v318, R([vdupq_n_u32(0); 2]))), splat(63)));
							v329 = shl64(v326, (1u64 as u32) % 64);
							v334 = and_r(orr_r(v328, shlv64(v329, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v318), R([vdupq_n_u32(0); 2]))), splat(63)))), v314);
							v336 = add64(splat64(v36 as u64), v260);
							v338 = add64(v336, v334);
							v42 = v338;
							break 'b3;
						} else {
							'b40: {
								v231 = i0b9b152169375139(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v232 = cat_w(a1, R([vdupq_n_u32(0); 2]));
								v233 = (v34 as u64);
								v234 = mul64(v232, splat64(v233 as u64));
								if ((v34 == 0u32)) {
									v348 = 0u64;
									break 'b40;
								} else {
									if ((v34 >= 64u32)) {
										v374 = (!0u64);
										v348 = v374;
										break 'b40;
									} else {
										v377 = 1u64.wrapping_shl(v233 as u32).wrapping_sub(1u64);
										v348 = v377;
										break 'b40;
									}
								}
							}
							'b53: {
								v350 = lo::<2, 4>(shr64(v234, (6u64 as u32) % 64));
								v352 = lo::<2, 4>(and_r(v234, splat64(63u64 as u64)));
								v353 = mul_r(splat(8u32 as u32), v350);
								v356 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v353), 1);
								v357 = add_r(v353, splat(8u32 as u32));
								v360 = ld_u64((0u64.wrapping_add((v231 as u64))) as *const u8, ix_on(v17, v357), 1);
								v362 = shrv64(v356, and_r(lo::<2, 4>(cat_w(v352, R([vdupq_n_u32(0); 2]))), splat(63)));
								v363 = shl64(v360, (1u64 as u32) % 64);
								v368 = and_r(orr_r(v362, shlv64(v363, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v352), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v348 as u64));
								v369 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v17, a0);
								v370 = (v32 as u64);
								v371 = mul64(v368, splat64(v370 as u64));
								if ((v32 == 0u32)) {
									v382 = 0u64;
									break 'b53;
								} else {
									if ((v32 >= 64u32)) {
										v406 = (!0u64);
										v382 = v406;
										break 'b53;
									} else {
										v409 = 1u64.wrapping_shl(v370 as u32).wrapping_sub(1u64);
										v382 = v409;
										break 'b53;
									}
								}
							}
							v384 = lo::<2, 4>(shr64(v371, (6u64 as u32) % 64));
							v386 = lo::<2, 4>(and_r(v371, splat64(63u64 as u64)));
							v387 = mul_r(splat(8u32 as u32), v384);
							v390 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v387), 1);
							v391 = add_r(v387, splat(8u32 as u32));
							v394 = ld_u64((0u64.wrapping_add((v369 as u64))) as *const u8, ix_on(v17, v391), 1);
							v396 = shrv64(v390, and_r(lo::<2, 4>(cat_w(v386, R([vdupq_n_u32(0); 2]))), splat(63)));
							v397 = shl64(v394, (1u64 as u32) % 64);
							v404 = add64(splat64(v36 as u64), and_r(orr_r(v396, shlv64(v397, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v386), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v382 as u64)));
							v42 = v404;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v42;
}

/// `ukl_blocks`, called.
pub(super) unsafe fn i0ea07549cc44b5a5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64) {
	let mut v0: R<2>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	v0 = k;
	v22 = (cx.fp as u64).wrapping_add(5376);
	(((v22 as u64)) as *mut u64).write_unaligned(a0);
	v24 = (cx.fp as u64).wrapping_add(5384);
	(((v24 as u64)) as *mut u64).write_unaligned(a1);
	v26 = (cx.fp as u64).wrapping_add(5392);
	(((v26 as u64)) as *mut u64).write_unaligned(a2);
	v28 = (cx.fp as u64).wrapping_add(5400);
	(((v28 as u64)) as *mut u64).write_unaligned(a3);
	v30 = (cx.fp as u64).wrapping_add(5408);
	(((v30 as u64)) as *mut u64).write_unaligned(a4);
	v32 = (cx.fp as u64).wrapping_add(5416);
	(((v32 as u64)) as *mut u64).write_unaligned(a5);
	v34 = (cx.fp as u64).wrapping_add(5424);
	(((v34 as u64)) as *mut u64).write_unaligned(a6);
	v36 = (cx.fp as u64).wrapping_add(5432);
	(((v36 as u64)) as *mut u64).write_unaligned(a7);
	v38 = (cx.fp as u64).wrapping_add(5440);
	(((v38 as u64)) as *mut u64).write_unaligned(a8);
	v40 = (cx.fp as u64).wrapping_add(5448);
	(((v40 as u64)) as *mut u64).write_unaligned(a9);
	v42 = (cx.fp as u64).wrapping_add(5456);
	(((v42 as u64)) as *mut u64).write_unaligned(a10);
	v44 = (cx.fp as u64).wrapping_add(5464);
	(((v44 as u64)) as *mut u64).write_unaligned(a11);
	v46 = (cx.fp as u64).wrapping_add(5472);
	(((v46 as u64)) as *mut u64).write_unaligned(a12);
	v48 = (cx.fp as u64).wrapping_add(5480);
	(((v48 as u64)) as *mut u64).write_unaligned(a13);
	v50 = (cx.fp as u64).wrapping_add(5488);
	(((v50 as u64)) as *mut u64).write_unaligned(a14);
	v52 = (cx.fp as u64).wrapping_add(5496);
	(((v52 as u64)) as *mut u64).write_unaligned(a15);
	v54 = (cx.fp as u64).wrapping_add(5504);
	(((v54 as u64)) as *mut u64).write_unaligned(a16);
	v56 = (cx.fp as u64).wrapping_add(5512);
	(((v56 as u64)) as *mut u64).write_unaligned(a17);
	v58 = (cx.fp as u64).wrapping_add(5520);
	(((v58 as u64)) as *mut u64).write_unaligned(a18);
	v60 = (cx.fp as u64).wrapping_add(5528);
	(((v60 as u64)) as *mut u64).write_unaligned(a19);
	v62 = (cx.fp as u64).wrapping_add(5536);
	(((v62 as u64)) as *mut u64).write_unaligned(a20);
	v64 = (cx.fp as u64).wrapping_add(10752);
	core::ptr::copy((v22 as u64) as *const u8, (v64 as u64) as *mut u8, 168);
	return ;
}

/// `consolidate_enckeys_items`'s chunk of every lane.
pub(super) unsafe fn i0ec4028c5dc9d98d(cx: Cx) {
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
	ibb75eaab78770a30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_counted`, called.
pub(super) unsafe fn i0ee3070baf76c6b1(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v7 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i6132aa9f2709f16b(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `merge_rowsout_items_inner`, called.
pub(super) unsafe fn i0eeb4d5ea40f02db(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v62 {
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words2(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i59855a1a62da45e6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words2(v148)[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `one_chunk`, called.
pub(super) unsafe fn i0eef6a9b760dde19(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `cache_find`, called.
pub(super) unsafe fn i0fa46a676141b4e9(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v7: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v7 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v7 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = i2c6689ffd4222938(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wave_join_write_items_inner`, called.
pub(super) unsafe fn i0fad62146a799e7f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v75: u32;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: u32;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u32;
	let mut v158: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 7] as u64);
				v67 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v75, v76, v77, v78) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v84 = ((v75.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v118 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v119 = bsl_r(v58, v118, v76);
								v120 = (words2(v119)[first(&v58) & 7] != 0);
								v122 = bsl_r(v58, splat(if ((!v120)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
								(v106, v107) = (v122, v119);
								break 'b18;
							} else {
								(v106, v107) = (splat(if v92 { u32::MAX } else { 0 }), v76);
								break 'b18;
							}
						}
						'b22: {
							v108 = v106;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v127 = v85.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v58, v108);
							if v110 {
								v138 = a1.wrapping_add((((v75.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 8], &v109, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = (l64(v139)[first(&v109) & 7] as u64);
								v144 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v109, v143, v142);
								v146 = (((v144.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v147 = bsl_r(v109, splat(v146 as u32), v77);
								v148 = v146;
								v149 = bsl_r(v109, splat(v148 as u32), v78);
								(v152, v153) = (v149, v147);
								break 'b25;
							} else {
								(v152, v153) = (v78, v77);
								break 'b25;
							}
						}
						v154 = bsl_r(v133, splat(0u32 as u32), v152);
						v155 = (words2(v154)[first(&v58) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v85, a3, v155);
						if v59 {
							v158 = v75.wrapping_add(1u32);
							if v59 {
								if ((v158 < v46)) {
									(v75, v76, v77, v78) = (v158, v107, v153, v154);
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

