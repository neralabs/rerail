//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_walk`, called.
pub(super) unsafe fn i8ff185400545a801(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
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
		v46 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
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
			v65 = if9a2481b73c3d1aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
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
								v112 = i0f0631f9f90d6877(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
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
						v125 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v122, a0, v79, 29u32);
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
							v142 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v139, a0, a2, 28u32);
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
							v160 = if4d876a1b257ec91(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v156, a0, v79, v159, a3);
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
									v175 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a0, v79, 30u32);
									v177 = cne_r(v175, splat(4294967295u32 as u32));
									v178 = and_r(v166, v177);
									v179 = any(&v178);
									if v179 {
										v182 = iaf54a1a6a75cae04(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, a1, a2, splat((-1i64 as i32) as u32), v175, a3);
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
									v195 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v192, a0, a2, 27u32);
									v197 = ceq_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v192, v197);
									v199 = bsl_r(v198, splat(4294967295u32 as u32), v191);
									v200 = orr_r(v190, v198);
									v201 = bic_r(v192, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v201, a0, v195);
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
											v225 = if9a2481b73c3d1aa(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, v223, v63, v224, v195);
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
																v249 = i7f9c6eaba95f401d(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v245, a0, v229);
																v251 = ceq_r(v249, R([vdupq_n_u32(0); 2]));
																v252 = and_r(v245, v251);
																v253 = bic_r(v245, v252);
																v254 = bic_r(v253, v230);
																v255 = any(&v254);
																if v255 {
																	'b55: {
																		v258 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v254, a0, v229);
																		v260 = bsl_r(v254, and_r(v258, splat(65535u32 as u32)), v231);
																		v262 = ceq_r(v260, splat(25u32 as u32));
																		v263 = and_r(v254, v262);
																		v264 = bic_r(v254, v262);
																		v265 = any(&v263);
																		if v265 {
																			v278 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																			v279 = i88b0fa14e0efab4c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v263, a0, a1, a2, v232, v278, v229, a3);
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
																						v307 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v229, 33u32);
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
																							v330 = i2da5e2e57d710262(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v327, a0, v307);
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
																							v352 = i88b0fa14e0efab4c(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v347, a0, a1, a2, v232, v351, v307, a3);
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
																							v367 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v362, a0, v229, 35u32);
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
																							v395 = ie8a566d047beaa04(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a0, v367);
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
																										v414 = i12522a68005f3038(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v399, a0, v229, v413);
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
																											v434 = i7f1176a0548dd06b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, a1, v414, a3);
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
																v460 = i0f0631f9f90d6877(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v274, a0, v195, v229);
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

/// `consolidate_xpasses_inner`, called.
pub(super) unsafe fn i8ff8891e2ec55bd4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v83: R<2>;
	let mut v88: u32;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v111: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v150: R<4>;
	let mut v154: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v160: R<4>;
	let mut v162: R<2>;
	let mut v164: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v177: R<4>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v189: R<4>;
	let mut v192: R<4>;
	let mut v194: R<2>;
	let mut v198: bool;
	let mut v200: R<4>;
	let mut v202: u64;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<4>;
	let mut v210: u64;
	let mut v212: R<2>;
	let mut v213: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	v5 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3 as u64)) as *const u32).read_unaligned();
	v55 = (cx.fp as u64).wrapping_add(7936);
	v56 = (cx.fp as u64).wrapping_add(13568);
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v58 = (cx.fp as u64).wrapping_add(100352);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	core::ptr::copy((v56 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	v61 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a5, a3, a27);
	if ((v61 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v65 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v5, a5, a3, v61);
			v69 = a1.wrapping_add((((v61.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v72 = a2.wrapping_add(((v61.wrapping_mul(v53) as u64)));
			v78 = ((v61.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v79 = a4.wrapping_add(v78);
			v80 = a5.wrapping_add(v78);
			v83 = add_r(splat(a27.wrapping_sub(v65).wrapping_mul(8u32) as u32), a28);
			v88 = (((v79.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v89 = cge_r(v83, splat(v88 as u32));
			v90 = v89;
			v91 = bic_r(v5, v90);
			v92 = any(&v91);
			if v92 {
				'b8: {
					v95 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v96 = (v95 != 0u32);
					if v96 {
						v111 = splat(if v96 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v107 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v109 = bsl_r(v91, splat(if ((v107 != 0u32)) { u32::MAX } else { 0 }), splat(if v96 { u32::MAX } else { 0 }));
						v111 = v109;
						break 'b8;
					}
				}
				v112 = bsl_r(v91, v111, v89);
				v99 = v112;
				break 'b7;
			} else {
				v99 = v89;
				break 'b7;
			}
		}
		v100 = v99;
		v101 = and_r(v5, v100);
		v102 = bic_r(v5, v101);
		v103 = any(&v102);
		if v103 {
			'b13: {
				v114 = (cx.fp as u64).wrapping_add(19968);
				v115 = (cx.fp as u64).wrapping_add(26624);
				i4807aff813af6269(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v69, v72, true);
				v117 = (cx.fp as u64).wrapping_add(102912);
				core::ptr::copy((v117 as u64) as *const u8, (v115 as u64) as *mut u8, 208);
				core::ptr::copy((v115 as u64) as *const u8, (v114 as u64) as *mut u8, 208);
				v121 = (((v115.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v122 = (cx.fp as u64).wrapping_add(33280);
				v123 = v69.wrapping_add(4u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				v125 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v124);
				v126 = (cx.fp as u64).wrapping_add(35328);
				i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v125, v121);
				v128 = (cx.fp as u64).wrapping_add(86528);
				core::ptr::copy((v128 as u64) as *const u8, (v126 as u64) as *mut u8, 64);
				core::ptr::copy((v126 as u64) as *const u8, (v122 as u64) as *mut u8, 64);
				v132 = (((v126.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v134 = (((v126.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v136 = (((v126.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v137 = (((v123 as u64)) as *const u32).read_unaligned();
				v138 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v137);
				v139 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v141 = (((v69.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v55, v141);
				v143 = fla((cx.fp as u64).wrapping_add(83456), 64);
				cpy(at((cx.fp as u64).wrapping_add(83456), iota(0), 64), [(v122 as u64); 8], &v102, 64);
				v145 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v102);
				v148 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ieb56562c25f510a5(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v102, v142, splat64(v114 as u64), v147);
				v150 = fla((cx.fp as u64).wrapping_add(109056), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(109056), &v102, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v102, 104);
				v154 = ld_u64(((cx.fp as u64).wrapping_add(40960).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v156 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v158 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(28u64)) as *const u8, iota(0), 104);
				cpy(at((cx.fp as u64).wrapping_add(83456), iota(0), 64), [(v122 as u64); 8], &v102, 64);
				v160 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v162 = lda_u32(add64(v160, splat64(0u64 as u64)), v102);
				v164 = (((v132.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				v166 = clt_r(splat(v164 as u32), v162);
				v167 = bic_r(v102, v166);
				v168 = bsl_r(v167, splat(0u32 as u32), v162);
				v170 = clt_r(v83, v168);
				v171 = and_r(v102, v170);
				v172 = bic_r(v102, v170);
				v173 = any(&v171);
				if v173 {
					cpy(at((cx.fp as u64).wrapping_add(83456), iota(0), 64), [(v122 as u64); 8], &v171, 64);
					v177 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					v178 = fla((cx.fp as u64).wrapping_add(83480), 64);
					v179 = ld_u32(((cx.fp as u64).wrapping_add(83480)) as *const u8, iota(0), 64);
					v180 = fla((cx.fp as u64).wrapping_add(83500), 64);
					v181 = ld_u32(((cx.fp as u64).wrapping_add(83500)) as *const u8, iota(0), 64);
					v182 = fla((cx.fp as u64).wrapping_add(86016), 16);
					{ let i = words2(iota(0)); stj_u64(v171, v177, |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v179, |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u32(v171, v181, |j| (((cx.fp as u64).wrapping_add(86016).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v189 = fla((cx.fp as u64).wrapping_add(44544), 16);
					cpyb((cx.fp as u64).wrapping_add(44544), (cx.fp as u64).wrapping_add(86016), &v171, 16);
					cpy(at((cx.fp as u64).wrapping_add(83456), iota(0), 64), [(v122 as u64); 8], &v171, 64);
					v192 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
					v194 = lda_u32(add64(v192, splat64(0u64 as u64)), v171);
					i1afba967c9d8a916(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v171, v189, splat64(v132 as u64), 24u32, splat64(v132 as u64), v134, splat(v136 as u32), v194, v83);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v198 = any(&v172);
			if v198 {
				v200 = fla((cx.fp as u64).wrapping_add(54016), 472);
				i9c558ebff90ee675(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v114, v138);
				v202 = (cx.fp as u64).wrapping_add(120320);
				cpy(at((cx.fp as u64).wrapping_add(54016), iota(0), 472), [(v202 as u64); 8], &v172, 472);
				v204 = fla((cx.fp as u64).wrapping_add(45056), 280);
				i45db29a17947f994(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v139, v200, v138);
				v206 = fla((cx.fp as u64).wrapping_add(111104), 280);
				cpyb((cx.fp as u64).wrapping_add(45056), (cx.fp as u64).wrapping_add(111104), &v172, 280);
				v208 = fla((cx.fp as u64).wrapping_add(69120), 216);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v114);
				v210 = (cx.fp as u64).wrapping_add(98816);
				cpy(at((cx.fp as u64).wrapping_add(69120), iota(0), 216), [(v210 as u64); 8], &v172, 216);
				v212 = ld_u32(((cx.fp as u64).wrapping_add(69120)) as *const u8, iota(0), 216);
				v213 = fla((cx.fp as u64).wrapping_add(76032), 216);
				i1d100d1b2253c253(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v114);
				cpy(at((cx.fp as u64).wrapping_add(76032), iota(0), 216), [(v210 as u64); 8], &v172, 216);
				v217 = ld_u32(((cx.fp as u64).wrapping_add(76032).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v218 = add_r(v212, v217);
				cpy(at((cx.fp as u64).wrapping_add(83456), iota(0), 64), [(v122 as u64); 8], &v172, 64);
				v220 = ld_u64(((cx.fp as u64).wrapping_add(83456)) as *const u8, iota(0), 64);
				v222 = lda_u32(add64(v220, splat64(4u64 as u64)), v172);
				v223 = mul_r(v218, v222);
				i08ac14f8762aabbe(Cx { fp: cx.fp.wrapping_add(83456), ..cx }, v172, v204, splat64(v132 as u64), 32u32, v154, v156, v158, v223, sub_r(v83, v168));
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_parent`, called.
pub(super) unsafe fn i900bc8292518a4a8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<4>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	v3 = k;
	v8 = i793cc238fcf0a0bc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, a2, a3);
	(v10, v11) = (v3, v8);
	'l1: loop {
		'b6: {
			v12 = any(&v10);
			if v12 {
				v19 = ne64(and_r(v11, splat64(1u64.wrapping_shl(32u64 as u32) as u64)), splat64(0u64 as u64));
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v25 = i793cc238fcf0a0bc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v20, a0, a1, a2, (lo::<2, 4>(v11)));
					v26 = bsl_w(v20, v25, v11);
					(v10, v11) = (v20, v26);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		return (lo::<2, 4>(v11));
	}
}

/// `wave_head_count_items_inner`, called.
pub(super) unsafe fn i902717c79c8f7c87(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	i41dbf315086ff448(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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

/// `delta_net_of`, called.
pub(super) unsafe fn i903b0c51d74b84c6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v17: i32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v23: R<4>;
	let mut v24: u32;
	let mut v30: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v31: R<4>;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v43: u32;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v78: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v79: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v86: bool;
	let mut v81: R<2>;
	let mut v115: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	'b4: {
		v4 = k;
		v10 = 0u32;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0i32;
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((0u32 < v19)) {
			(v23, v24) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v25 = i7549bb68e94fe7bf(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, a1, a2, v24);
				v27 = i6b50cbce2504a01b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v23, v25);
				v28 = any(&v4);
				if v28 {
					v43 = v24.wrapping_add(1u32);
					if v28 {
						if ((v43 < v19)) {
							(v23, v24) = (v27, v43);
							continue 'l3;
						} else {
							v30 = v27;
							break 'b4;
						}
					} else {
						v30 = v27;
						break 'b4;
					}
				} else {
					v30 = v27;
					break 'b4;
				}
			}
		} else {
			v30 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v31 = i351dca0ead6e6460(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v4, 0u64, 0u32, v30, 24301u64);
	v33 = (((v20.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v35 = v20.wrapping_add(((v33 as u64)));
	v37 = (((v20.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v39 = and_r((lo::<2, 4>(v31)), splat(v37 as u32));
	(v51, v52, v53, v54, v55) = (v4, v39, splat(v10 as u32), splat(v17 as u32), v11);
	'l7: loop {
		'b15: {
			v59 = { let a = at(0u64.wrapping_add((v35 as u64)), v52, 4); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v51); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v60 = bsl_r(v51, v59, v53);
			v62 = ceq_r(v60, splat(0u32 as u32));
			v63 = and_r(v51, v62);
			v64 = bsl_r(v63, splat((0i64 as i32) as u32), v54);
			v65 = orr_r(v55, v63);
			v66 = bic_r(v51, v65);
			v67 = any(&v66);
			if v67 {
				(v76, v77, v78) = (v66, 0u32, splat(if true { u32::MAX } else { 0 }));
				'l14: loop {
					'b22: {
						v79 = any(&v76);
						if v79 {
							'b25: {
								v86 = (v77 < v19);
								if v86 {
									v89 = bsl_r(v76, v78, splat(if v86 { u32::MAX } else { 0 }));
									v92 = v89;
									break 'b25;
								} else {
									v92 = splat(if v86 { u32::MAX } else { 0 });
									break 'b25;
								}
							}
							v93 = v92;
							v94 = and_r(v76, v93);
							v95 = any(&v94);
							if v95 {
								v98 = i4b9a088fde59c692(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v94, v20, sub_r(v60, splat(1u32 as u32)), splat(v77 as u32));
								v99 = i7549bb68e94fe7bf(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v94, a1, a2, v77);
								v101 = bsl_r(v94, eq64(v98, v99), v78);
								v102 = bic_r(v94, v65);
								v103 = any(&v102);
								if v103 {
									v106 = v77.wrapping_add(1u32);
									(v76, v77, v78) = (v102, v106, v101);
									continue 'l14;
								} else {
									v81 = v101;
									break 'b22;
								}
							} else {
								v81 = v78;
								break 'b22;
							}
						} else {
							v81 = v78;
							break 'b22;
						}
					}
					v82 = v81;
					v83 = and_r(v66, v82);
					v84 = any(&v83);
					if v84 {
						v109 = i608a6bcb7616946d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, v20, v52);
						v110 = bsl_r(v83, v109, v64);
						v111 = orr_r(v65, v83);
						(v71, v72) = (v111, v110);
						break 'b15;
					} else {
						(v71, v72) = (v65, v64);
						break 'b15;
					}
				}
			} else {
				(v71, v72) = (v65, v64);
				break 'b15;
			}
		}
		v73 = bic_r(v51, v71);
		v74 = any(&v73);
		if v74 {
			v115 = and_r(add_r(v52, splat(1u32 as u32)), splat(v37 as u32));
			if v74 {
				(v51, v52, v53, v54, v55) = (v73, v115, v60, v72, v71);
				continue 'l7;
			} else {
				return v72;
			}
		} else {
			return v72;
		}
	}
}

/// `clif_f17_end_of`, called.
pub(super) unsafe fn i90994436457e3cd5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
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
			v21 = i14aa5854e913069e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v22 = i5d8db046ba0dd723(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v21);
			v26 = v22;
			break 'b3;
		} else {
			v24 = iaa9e27404cce2c9c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v5, v9, v14, a3);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `sk_clear`, called.
pub(super) unsafe fn i90c0073134bfc289(cx: Cx, k: R<2>, a0: u64) {
	let mut v2: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `member_kill`, called.
pub(super) unsafe fn i9100a094914e1a37(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v10: u32;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<4>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v114: R<2>;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v117: bool;
	let mut v128: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v119: R<2>;
	let mut v137: R<4>;
	let mut v138: R<4>;
	let mut v139: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v146: u32;
	let mut v149: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v19 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 2]));
		v21 = ceq_r(v19, R([vdupq_n_u32(0); 2]));
		v22 = and_r(v3, v21);
		v23 = any(&v22);
		if v23 {
			v25 = add64(a1, splat64(16u64 as u64));
			v26 = lda_u64(v25, v22);
			v27 = lda_u64(v25, v22);
			v29 = lda_u32(add64(v27, splat64(8u64 as u64)), v22);
			v31 = i6f1b0e5abe37342c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v22, v26, 0u32, add_r(v29, a2), splat(1u32 as u32), 0u64);
			v33 = lo::<2, 4>(v31);
			(v36, v37) = (v22, v33);
			break 'b3;
		} else {
			(v36, v37) = (v8, splat(v10 as u32));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v3, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u64(a1, v38);
				v42 = i4aaca7a011ea7b06(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v38, v41, a2);
				v43 = ceq_r(v42, R([vdupq_n_u32(0); 2]));
				v44 = v43;
				v45 = bic_r(v38, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u64(a1, v45);
					v52 = ic8c40edbe40d4550(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v45, v51, a2);
					v54 = bsl_r(v45, R(core::array::from_fn(|r| vcgeq_s32(vreinterpretq_s32_u32(v52.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v43);
					v57 = v54;
					break 'b9;
				} else {
					v57 = v43;
					break 'b9;
				}
			}
			v58 = v57;
			v59 = and_r(v38, v58);
			v60 = bsl_r(v59, splat(4294967295u32 as u32), v37);
			v61 = orr_r(v36, v59);
			v62 = bic_r(v38, v61);
			v63 = any(&v62);
			if v63 {
				'b14: {
					v65 = fla((cx.fp as u64).wrapping_add(8448), 352);
					v67 = lda_u32(add64(a1, splat64(52u64 as u64)), v62);
					v68 = lda_u64(a1, v62);
					v69 = add64(a1, splat64(56u64 as u64));
					v70 = lda_u32(v69, v62);
					v71 = fla((cx.fp as u64).wrapping_add(19712), 352);
					v72 = (l64(a0)[first(&v62) & 7] as u64);
					v74 = eq64(a0, splat64(v72 as u64));
					v75 = bic_r(v62, v74);
					v76 = (l64(v68)[first(&v62) & 7] as u64);
					v78 = eq64(v68, splat64(v76 as u64));
					v79 = bic_r(v62, v78);
					v80 = orr_r(v75, v79);
					v81 = any(&v80);
					if v81 {
						i07af175a0d92c2ee(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, a0, v67, v68, a2, v70);
						v85 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					} else {
						i078433e1d314cf6f(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v72, v67, v76, a2, v70);
						v89 = fla((cx.fp as u64).wrapping_add(50688), 352);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(50688), &v62, 352);
						break 'b14;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(19712), &v62, 352);
				v93 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v62, v65);
				(v95, v96, v97, v98) = (v62, v93, v61, v60);
				'l15: loop {
					'b20: {
						v99 = any(&v95);
						if v99 {
							v107 = cne_r(v96, splat(4294967295u32 as u32));
							v108 = and_r(v95, v107);
							v109 = any(&v108);
							if v109 {
								(v114, v115, v116) = (v108, 0u32, splat(if true { u32::MAX } else { 0 }));
								'l21: loop {
									'b26: {
										v117 = any(&v114);
										if v117 {
											v128 = lda_u32(v69, v114);
											v131 = and_r(clt_r(splat(v115 as u32), v128), v116);
											v132 = and_r(v114, v131);
											v133 = any(&v132);
											if v133 {
												v137 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v132, add64(v65, splat64(184u64 as u64)), v96, splat(v115 as u32));
												v138 = lda_u64(a1, v132);
												v139 = id0245bb4fa6c4b8d(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v132, v138, a2, splat(v115 as u32));
												v141 = bsl_r(v132, eq64(v137, v139), v116);
												v142 = bic_r(v132, v97);
												v143 = any(&v142);
												if v143 {
													v146 = v115.wrapping_add(1u32);
													(v114, v115, v116) = (v142, v146, v141);
													continue 'l21;
												} else {
													v119 = v141;
													break 'b26;
												}
											} else {
												v119 = v116;
												break 'b26;
											}
										} else {
											v119 = v116;
											break 'b26;
										}
									}
									v120 = bic_r(v108, v97);
									v121 = v119;
									v122 = and_r(v120, v121);
									v123 = bsl_r(v122, v96, v98);
									v124 = orr_r(v97, v122);
									v125 = bic_r(v108, v124);
									v126 = any(&v125);
									if v126 {
										v149 = i31c61a6fdb749c2c(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v65);
										(v95, v96, v97, v98) = (v125, v149, v124, v123);
										continue 'l15;
									} else {
										(v101, v102) = (v124, v123);
										break 'b20;
									}
								}
							} else {
								(v101, v102) = (v97, v98);
								break 'b20;
							}
						} else {
							(v101, v102) = (v97, v98);
							break 'b20;
						}
					}
					v103 = bic_r(v62, v101);
					v104 = bsl_r(v103, splat(4294967295u32 as u32), v102);
					v49 = v104;
					break 'b8;
				}
			} else {
				v49 = v60;
				break 'b8;
			}
		} else {
			v49 = v37;
			break 'b8;
		}
	}
	return v49;
}

/// `span_set`, called.
pub(super) unsafe fn i9138ecd1836eb6b6(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: i32;
	let mut v20: i64;
	let mut v23: i32;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = (0i64 as i32);
			break 'b3;
		} else {
			v20 = ((a2 as i64)).wrapping_sub(v13);
			v23 = (v20.checked_div(((a4 as i64))).unwrap_or(0) as i32);
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned(v25);
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `parts_seal`, called.
pub(super) unsafe fn i9160f37aafa5cfdf(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u64) -> R<2> {
	let mut v4: R<2>;
	let mut v11: u32;
	let mut v16: i64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v29: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v34: u32;
	let mut v35: bool;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: bool;
	let mut v157: u32;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v55: u32;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v165: bool;
	let mut v162: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v177: R<4>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v188: R<4>;
	let mut v191: R<2>;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v204: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v154: u32;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v224: u64;
	let mut v229: u64;
	let mut v75: bool;
	let mut v216: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v221: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v94: R<2>;
	let mut v101: R<2>;
	let mut v99: R<2>;
	let mut v107: R<2>;
	let mut v112: R<2>;
	let mut v110: R<2>;
	let mut v146: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v127: R<4>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v140: R<2>;
	'b3: {
		v4 = k;
		v11 = 0u32;
		v16 = 0i64;
		v19 = ceq_r(a2, splat(0u32 as u32));
		v20 = and_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v29 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v29)) {
			v33 = 1u32;
			'l6: loop {
				v34 = v33.wrapping_shl(1u32 as u32);
				v35 = any(&v4);
				if v35 {
					if ((v34 < v29)) {
						v33 = v34;
						continue 'l6;
					} else {
						v37 = v34;
						break 'b7;
					}
				} else {
					v37 = v34;
					break 'b7;
				}
			}
		} else {
			v37 = 1u32;
			break 'b7;
		}
	}
	(v46, v47, v48) = (2u32, splat(v11 as u32), splat(v11 as u32));
	'l10: loop {
		'b17: {
			v49 = any(&v4);
			if v49 {
				v52 = ((v46 <= v37));
				if v52 {
					'b24: {
						v55 = v46.wrapping_shr(1u32 as u32);
						if v49 {
							if ((v55 > 0u32)) {
								(v58, v59, v60) = (v55, v47, v48);
								'l28: loop {
									(v71, v72, v73, v74) = (v4, a2, v59, v60);
									'l35: loop {
										'b43: {
											v75 = any(&v71);
											if v75 {
												v82 = clt_r(v72, splat(v37.checked_div(2u32).unwrap_or(0) as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b48: {
														v87 = bsl_r(v83, { let w0 = words2(v72); let w1 = words2(splat(v58 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
														v88 = bsl_r(v83, { let w0 = words2(v72); let w1 = words2(splat(v58 as u32)); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
														v89 = (v58 == v55);
														if v89 {
															v94 = bsl_r(v83, add_r(mul_r(v87, splat(v46 as u32)), v88), v73);
															v101 = v94;
															break 'b48;
														} else {
															v99 = bsl_r(v83, add_r(mul_r(mul_r(v87, splat(2u32 as u32)), splat(v58 as u32)), v88), v73);
															v101 = v99;
															break 'b48;
														}
													}
													'b54: {
														if v89 {
															v107 = bsl_r(v83, sub_r(sub_r(add_r(mul_r(v87, splat(v46 as u32)), splat(v46 as u32)), splat(1u32 as u32)), v88), v74);
															v112 = v107;
															break 'b54;
														} else {
															v110 = bsl_r(v83, add_r(v101, splat(v58 as u32)), v74);
															v112 = v110;
															break 'b54;
														}
													}
													'b63: {
														v114 = cge_r(v112, splat(v29 as u32));
														v115 = and_r(v83, v114);
														v116 = bic_r(v83, v115);
														v117 = any(&v116);
														if v117 {
															v120 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v101));
															v122 = add64(splat64(a0 as u64), cat_w(v120, R([vdupq_n_u32(0); 2])));
															v123 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v116, v120), 1);
															v125 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v112));
															v127 = add64(splat64(a0 as u64), cat_w(v125, R([vdupq_n_u32(0); 2])));
															v128 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v116, v125), 1);
															v130 = lt64s(v128, v123);
															v131 = and_r(v116, v130);
															v132 = any(&v131);
															if v132 {
																{ let i = words2(v120); stj_u64(v131, v128, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words2(v125); stj_u64(v131, v123, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v84 {
														v140 = add_r(v72, splat(a3 as u32));
														(v71, v72, v73, v74) = (v83, v140, v101, v112);
														continue 'l35;
													} else {
														(v77, v78) = (v101, v112);
														break 'b43;
													}
												} else {
													(v77, v78) = (v73, v74);
													break 'b43;
												}
											} else {
												(v77, v78) = (v73, v74);
												break 'b43;
											}
										}
										'b49: {
											if v49 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v49 {
											v146 = v58.wrapping_shr(1u32 as u32);
											if v49 {
												if ((v146 > 0u32)) {
													(v58, v59, v60) = (v146, v77, v78);
													continue 'l28;
												} else {
													(v62, v63) = (v77, v78);
													break 'b24;
												}
											} else {
												(v62, v63) = (v77, v78);
												break 'b24;
											}
										} else {
											(v62, v63) = (v77, v78);
											break 'b24;
										}
									}
								}
							} else {
								(v62, v63) = (v47, v48);
								break 'b24;
							}
						} else {
							(v62, v63) = (v47, v48);
							break 'b24;
						}
					}
					if v49 {
						v154 = v46.wrapping_shl(1u32 as u32);
						(v46, v47, v48) = (v154, v62, v63);
						continue 'l10;
					} else {
						(v157, v158, v159, v160) = (0u32, splat64(v16 as u64), splat(v11 as u32), splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v157, v158, v159, v160) = (0u32, splat64(v16 as u64), splat(v11 as u32), splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v157, v158, v159, v160) = (0u32, splat64(v16 as u64), splat(v11 as u32), splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v49 {
					v165 = ((v157 < v29));
					if v165 {
						'b36: {
							v168 = add_r(splat(v157 as u32), a2);
							v169 = clt_r(v168, splat(v29 as u32));
							v170 = v169;
							v171 = and_r(v4, v170);
							v172 = bic_r(v4, v170);
							v174 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v168));
							v177 = ld_u64(base_on(&v171, 0u64.wrapping_add((a0 as u64))), ix_on(v171, v174), 1);
							v179 = bsl_w(v172, splat64((0i64 as i64) as u64), bsl_w(v171, v177, v158));
							v180 = ceq_r(v168, splat(0u32 as u32));
							v181 = v180;
							v182 = bic_r(v171, v181);
							v185 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v168, splat(1u32 as u32))));
							v188 = ld_u64(base_on(&v182, 0u64.wrapping_add((a0 as u64))), ix_on(v182, v185), 1);
							v191 = and_r(v169, orr_r(v180, ne64(v188, v179)));
							v192 = fla((cx.fp as u64).wrapping_add(2816), 8);
							v193 = v191;
							v194 = and_r(v4, v193);
							v195 = bic_r(v4, v193);
							v197 = bsl_r(v195, splat(0u32 as u32), bsl_r(v194, splat(1u32 as u32), v159));
							v198 = fla((cx.fp as u64).wrapping_add(3072), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v4, v197, a2, a3, a4);
							v200 = fla((cx.fp as u64).wrapping_add(7680), 8);
							cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(7680), &v4, 8);
							cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(3072), &v4, 8);
							v204 = any(&v194);
							if v204 {
								v207 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
								v210 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v160, v207)));
								{ let i = words2(v210); stj_u64(v194, v179, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v216 = fla((cx.fp as u64).wrapping_add(2820), 8);
						v217 = ld_u32(((cx.fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
						v218 = add_r(v160, v217);
						if v49 {
							v221 = v157.wrapping_add(a3);
							(v157, v158, v159, v160) = (v221, v179, v197, v218);
							continue 'l17;
						} else {
							v162 = v218;
							break 'b27;
						}
					} else {
						v162 = v160;
						break 'b27;
					}
				} else {
					v162 = v160;
					break 'b27;
				}
			}
			if v21 {
				v224 = a0.wrapping_add(320u64);
				(((v224 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v162)), R([vdupq_n_u32(0); 2])))[last(&v20)] as u64));
				v229 = a0.wrapping_add(328u64);
				(((v229 as u64)) as *mut u64).write_unaligned((l64(cat_w(v162, R([vdupq_n_u32(0); 2])))[last(&v20)] as u64));
				return v162;
			} else {
				return v162;
			}
		}
	}
}

/// `ukl_ld_window`, called.
pub(super) unsafe fn i91d0881b6bd0657c(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v62: R<4>;
	let mut v67: R<4>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 2]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 2]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<2, 4>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 2])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<2, 4>(cat_w(v49, R([vdupq_n_u32(0); 2]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<2, 4>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 2]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `semi_group`, called.
pub(super) unsafe fn i91d0f621850d537f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6: R<2>, a7: u32, a8: u64, a9: u64) {
	let mut v3: R<2>;
	let mut v20: u32;
	let mut v32: i32;
	let mut v33: i64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v60: u64;
	let mut v64: u64;
	let mut v67: u64;
	let mut v68: u32;
	let mut v69: bool;
	let mut v71: bool;
	let mut v74: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v75: bool;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v87: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: u32;
	let mut v97: bool;
	let mut v98: u64;
	let mut v99: u64;
	let mut v104: u32;
	let mut v108: u32;
	let mut v112: bool;
	let mut v116: bool;
	let mut v121: u32;
	let mut v125: bool;
	let mut v127: bool;
	let mut v130: bool;
	let mut v132: i32;
	let mut v133: u32;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v177: bool;
	let mut v154: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	let mut v195: u32;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v181: u32;
	let mut v182: u32;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v169: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v234: u64;
	let mut v213: R<2>;
	let mut v217: R<2>;
	let mut v215: R<2>;
	let mut v246: u32;
	let mut v249: u32;
	let mut v239: u32;
	let mut v240: R<4>;
	let mut v242: u32;
	let mut v219: R<2>;
	let mut v231: R<2>;
	let mut v251: u64;
	let mut v259: u32;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v266: R<2>;
	let mut v267: R<4>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v222: u32;
	let mut v224: u32;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v253: u32;
	let mut v256: u32;
	let mut v268: R<2>;
	let mut v269: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v418: u32;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v450: R<2>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v427: R<4>;
	let mut v429: R<4>;
	let mut v431: u32;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v438: u32;
	let mut v439: bool;
	let mut v440: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v452: u32;
	let mut v453: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v299: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v310: R<4>;
	let mut v313: R<4>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v321: R<2>;
	let mut v322: R<4>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: bool;
	let mut v334: R<4>;
	let mut v468: u32;
	let mut v470: u32;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v366: u64;
	let mut v367: u32;
	let mut v352: R<4>;
	let mut v335: bool;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<4>;
	let mut v337: u32;
	let mut v338: R<4>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: u64;
	let mut v358: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v386: u32;
	let mut v387: R<2>;
	let mut v388: R<4>;
	let mut v390: R<4>;
	let mut v392: R<4>;
	let mut v393: R<4>;
	let mut v395: R<2>;
	let mut v401: R<4>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v486: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<4>;
	let mut v346: R<4>;
	let mut v348: R<4>;
	let mut v349: R<4>;
	let mut v402: R<4>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<4>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: bool;
	let mut v487: R<2>;
	let mut v488: R<2>;
	let mut v489: R<2>;
	let mut v491: R<2>;
	let mut v492: R<4>;
	let mut v494: R<4>;
	let mut v497: R<4>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v503: R<4>;
	let mut v504: R<2>;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v511: R<2>;
	let mut v512: R<4>;
	let mut v373: u32;
	let mut v410: u32;
	let mut v517: R<2>;
	let mut v518: R<2>;
	let mut v521: R<2>;
	let mut v376: u32;
	let mut v522: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<4>;
	let mut v537: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v543: u64;
	let mut v544: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: u32;
	let mut v561: u32;
	let mut v562: R<4>;
	let mut v566: R<4>;
	let mut v578: R<4>;
	let mut v582: R<4>;
	let mut v580: R<4>;
	let mut v567: R<4>;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v570: R<4>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<4>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: u64;
	let mut v589: R<2>;
	let mut v591: u32;
	'b5: {
		v3 = k;
		v20 = 0u32;
		v32 = 0i32;
		v33 = 0i64;
		v36 = 0u64;
		v37 = (cx.fp as u64).wrapping_add(7936);
		v38 = (cx.fp as u64).wrapping_add(19200);
		core::ptr::write_bytes((v38 as u64) as *mut u8, 0, 8);
		v40 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
		v43 = (cx.fp as u64).wrapping_add(19204);
		v45 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v43 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
		v48 = (cx.fp as u64).wrapping_add(19456);
		core::ptr::copy((v38 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		v50 = (cx.fp as u64).wrapping_add(8192);
		core::ptr::copy((v48 as u64) as *const u8, (v50 as u64) as *mut u8, 8);
		core::ptr::copy((v50 as u64) as *const u8, (v37 as u64) as *mut u8, 8);
		v53 = (cx.fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v38 as u64) as *mut u8, 0, 8);
		v56 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v38 as u64)) as *mut u32).write_unaligned(((v56 as u32)));
		v60 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v43 as u64)) as *mut u32).write_unaligned(((v60 as u32)));
		core::ptr::copy((v38 as u64) as *const u8, (v48 as u64) as *mut u8, 8);
		v64 = (cx.fp as u64).wrapping_add(8704);
		core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 8);
		core::ptr::copy((v64 as u64) as *const u8, (v53 as u64) as *mut u8, 8);
		v67 = (cx.fp as u64).wrapping_add(7940);
		v68 = (((v67 as u64)) as *const u32).read_unaligned();
		v69 = (v68 != 4294967295u32);
		if v69 {
			v71 = (!a2);
			if v71 {
				v74 = v71;
				break 'b5;
			} else {
				v78 = (cx.fp as u64).wrapping_add(8452);
				v79 = (((v78 as u64)) as *const u32).read_unaligned();
				v80 = (v79 != 4294967295u32);
				v74 = v80;
				break 'b5;
			}
		} else {
			v74 = v69;
			break 'b5;
		}
	}
	'b8: {
		v75 = (a5 != 0u64);
		if v75 {
			v82 = (cx.fp as u64).wrapping_add(8452);
			v83 = (((v82 as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 4294967295u32);
			v87 = v84;
			break 'b8;
		} else {
			v87 = v75;
			break 'b8;
		}
	}
	'b11: {
		v88 = (cx.fp as u64).wrapping_add(9472);
		v89 = (cx.fp as u64).wrapping_add(10240);
		i5358ecae08eb1ca1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v37);
		v91 = (cx.fp as u64).wrapping_add(31232);
		core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 24);
		core::ptr::copy((v89 as u64) as *const u8, (v88 as u64) as *mut u8, 24);
		v95 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v97 = ((((v89.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v98 = (cx.fp as u64).wrapping_add(11008);
		v99 = (cx.fp as u64).wrapping_add(11776);
		i5358ecae08eb1ca1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v53);
		core::ptr::copy((v91 as u64) as *const u8, (v99 as u64) as *mut u8, 24);
		core::ptr::copy((v99 as u64) as *const u8, (v98 as u64) as *mut u8, 24);
		v104 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v74 {
			v108 = v95;
			break 'b11;
		} else {
			v108 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v87 {
				v112 = v87;
				break 'b16;
			} else {
				if v74 {
					v116 = (!v97);
					v112 = v116;
					break 'b16;
				} else {
					v112 = v74;
					break 'b16;
				}
			}
		} else {
			v112 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v112 {
			v121 = v104;
			break 'b21;
		} else {
			v121 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v74 {
			v125 = a2;
			break 'b24;
		} else {
			v125 = v74;
			break 'b24;
		}
	}
	'b27: {
		if v125 {
			v127 = (!v97);
			v130 = v127;
			break 'b27;
		} else {
			v130 = v125;
			break 'b27;
		}
	}
	v132 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v133 = (v132 as u32);
	(v135, v136, v137, v138) = (v3, a6, splat(v20 as u32), splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v139 = any(&v135);
			if v139 {
				v142 = clt_r(v136, splat(v108 as u32));
				v143 = and_r(v135, v142);
				v144 = any(&v143);
				if v144 {
					'b38: {
						v147 = i7500f7a3a1ed66ae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v143, a0, v88, v136);
						v148 = cne_r(v147, splat(4294967295u32 as u32));
						v149 = v148;
						v150 = and_r(v143, v149);
						v151 = any(&v150);
						if v151 {
							v154 = fla((cx.fp as u64).wrapping_add(14336), 4);
							v155 = i64f20ce4474274bb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v150, a0, a1, a2, v147, v154);
							v157 = bsl_r(v150, cne_r(v155, splat((0i64 as i32) as u32)), v148);
							v160 = v157;
							break 'b38;
						} else {
							v160 = v148;
							break 'b38;
						}
					}
					v161 = v160;
					v162 = and_r(v143, v161);
					v163 = bic_r(v143, v161);
					v165 = bsl_r(v163, splat(0u32 as u32), bsl_r(v162, splat(1u32 as u32), v137));
					v167 = bsl_r(v143, add_r(v138, v165), v138);
					if v144 {
						v169 = add_r(v136, splat(a7 as u32));
						(v135, v136, v137, v138) = (v143, v169, v165, v167);
						continue 'l28;
					} else {
						(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v167);
						break 'b33;
					}
				} else {
					(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v138);
					break 'b33;
				}
			} else {
				(v172, v173, v174, v175, v176) = (v3, a6, splat(v20 as u32), splat(0u32 as u32), v138);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v177 = any(&v172);
				if v177 {
					v189 = clt_r(v173, splat(v121 as u32));
					v190 = and_r(v172, v189);
					v191 = any(&v190);
					if v191 {
						'b50: {
							v195 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v196 = fla((cx.fp as u64).wrapping_add(14336), 8);
							v197 = if833125f54addcc5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v190, a0, v98, v53, v195, v173, v196);
							v201 = ceq_r(v197, splat((0i64 as i32) as u32));
							v202 = and_r(v190, v201);
							v203 = bic_r(v190, v202);
							v204 = any(&v203);
							if v204 {
								'b54: {
									if v87 {
										v213 = bsl_r(v203, splat(1u32 as u32), v174);
										v217 = v213;
										break 'b54;
									} else {
										v215 = bsl_r(v203, splat(0u32 as u32), v174);
										v217 = v215;
										break 'b54;
									}
								}
								v219 = bsl_r(v203, add_r(v175, v217), v175);
								if v130 {
									v222 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v224 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v225 = ld64n((cx.fp as u64).wrapping_add(14336) as u64);
									v226 = icfd647ab62e50025(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v203, a0, v37, v222, v224, v225, splat((0i64 as i32) as u32), 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
									v228 = bsl_r(v203, add_r(v176, v226), v176);
									(v209, v210, v211) = (v217, v219, v228);
									break 'b50;
								} else {
									(v209, v210, v211) = (v217, v219, v176);
									break 'b50;
								}
							} else {
								(v209, v210, v211) = (v174, v175, v176);
								break 'b50;
							}
						}
						if v191 {
							v231 = add_r(v173, splat(a7 as u32));
							(v172, v173, v174, v175, v176) = (v190, v231, v209, v210, v211);
							continue 'l33;
						} else {
							(v179, v180) = (v211, v210);
							break 'b41;
						}
					} else {
						(v179, v180) = (v176, v175);
						break 'b41;
					}
				} else {
					(v179, v180) = (v176, v175);
					break 'b41;
				}
			}
			'b53: {
				v181 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v179, a6, a7, a8);
				v182 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v180, a6, a7, a8);
				v184 = ceq_r(a6, splat(0u32 as u32));
				v185 = and_r(v3, v184);
				v186 = any(&v185);
				if v186 {
					'b57: {
						v234 = a9.wrapping_add(0u64);
						if v74 {
							v246 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v185, a3, v181);
							v249 = v246;
							break 'b57;
						} else {
							v249 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v234 as u64)) as *mut u32).write_unaligned(v249);
						v251 = a9.wrapping_add(4u64);
						if v87 {
							v253 = i58460acb6f53e4a7(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v185, a5, v182);
							v256 = v253;
							break 'b66;
						} else {
							v256 = 4294967295u32;
							break 'b66;
						}
					}
					(((v251 as u64)) as *mut u32).write_unaligned(v256);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v239 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v240 = fla((cx.fp as u64).wrapping_add(14336), 4);
				v242 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let i = words2(iota(0)); stj_u32(v3, splat(v242 as u32), |j| (((cx.fp as u64).wrapping_add(14336)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				if ((0u32 < v108)) {
					(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (0u32, splat(v20 as u32), splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v33 as u64), splat(0u32 as u32), splat64(v33 as u64));
					'l64: loop {
						'b71: {
							v268 = add_r(splat(v259 as u32), a6);
							v269 = fla((cx.fp as u64).wrapping_add(15872), 4);
							{ let i = words2(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v272 = clt_r(v268, splat(v108 as u32));
							v273 = and_r(v3, v272);
							v274 = bic_r(v3, v272);
							v275 = any(&v273);
							if v275 {
								v283 = i7500f7a3a1ed66ae(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v273, a0, v88, v268);
								v284 = bsl_r(v273, v283, v260);
								v287 = v284;
								break 'b71;
							} else {
								v287 = v260;
								break 'b71;
							}
						}
						'b78: {
							v288 = bsl_r(v274, splat(4294967295u32 as u32), v287);
							v290 = cne_r(v288, splat(4294967295u32 as u32));
							v291 = and_r(v3, v290);
							v292 = bic_r(v3, v290);
							v293 = any(&v291);
							if v293 {
								v295 = i64f20ce4474274bb(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v291, a0, a1, a2, v288, v269);
								v296 = bsl_r(v291, v295, v261);
								v299 = v296;
								break 'b78;
							} else {
								v299 = v261;
								break 'b78;
							}
						}
						'b86: {
							v300 = bsl_r(v292, splat((0i64 as i32) as u32), v299);
							v301 = fla((cx.fp as u64).wrapping_add(16640), 8);
							v302 = cne_r(v300, splat((0i64 as i32) as u32));
							v303 = v302;
							v304 = and_r(v3, v303);
							v305 = bic_r(v3, v303);
							v307 = bsl_r(v305, splat(0u32 as u32), bsl_r(v304, splat(1u32 as u32), v262));
							v308 = fla((cx.fp as u64).wrapping_add(16896), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v307, a6, a7, a8);
							v310 = fla((cx.fp as u64).wrapping_add(22016), 8);
							cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v3, 8);
							v313 = fla((cx.fp as u64).wrapping_add(17152), 8);
							v317 = and_r(v302, ceq_r(v300, splat(v133 as u32)));
							v318 = and_r(v3, v317);
							v319 = bic_r(v3, v317);
							v321 = bsl_r(v319, splat(0u32 as u32), bsl_r(v318, splat(1u32 as u32), v263));
							v322 = fla((cx.fp as u64).wrapping_add(17408), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v321, a6, a7, a8);
							cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v3, 8);
							v328 = and_r(v302, splat(if ((v239 != 4294967295u32)) { u32::MAX } else { 0 }));
							v329 = and_r(v3, v328);
							v330 = any(&v329);
							if v330 {
								'b90: {
									if v330 {
										v366 = a1.wrapping_add(32u64);
										v367 = (((v366 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v367)) {
											(v337, v338) = (0u32, v265);
											'l95: loop {
												v339 = add_r(splat(v239 as u32), v264);
												v340 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v341 = add_r(v339, v340);
												v342 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
												v343 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v329, splat64(a0 as u64), v342, v288);
												v344 = fla((cx.fp as u64).wrapping_add(25344), 80);
												i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v329, a0, v343);
												v346 = fla((cx.fp as u64).wrapping_add(37376), 80);
												cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v329, 80);
												v348 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v329, v344, v288, splat(v337 as u32));
												v349 = bsl_w(v329, v348, v338);
												if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v329, a3, v341, splat(v337 as u32), v349);
												if v330 {
													v373 = v337.wrapping_add(1u32);
													if v330 {
														v376 = (((v366 as u64)) as *const u32).read_unaligned();
														if ((v373 < v376)) {
															(v337, v338) = (v373, v349);
															continue 'l95;
														} else {
															v352 = v349;
															break 'b90;
														}
													} else {
														v352 = v349;
														break 'b90;
													}
												} else {
													v352 = v349;
													break 'b90;
												}
											}
										} else {
											v352 = v265;
											break 'b90;
										}
									} else {
										v352 = v265;
										break 'b90;
									}
								}
								v353 = add_r(splat(v239 as u32), v264);
								v354 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v355 = add_r(v353, v354);
								v357 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v358 = mul_r(splat(4u32 as u32), v355);
								{ let i = words2(v358); stj_u32(v329, v300, |j| ((0u64.wrapping_add((v357 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i0b0335eb2a09dad7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v329, a3, v355, v300);
								v334 = v352;
								break 'b86;
							} else {
								v334 = v265;
								break 'b86;
							}
						}
						'b96: {
							v335 = any(&v318);
							if v335 {
								v382 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v383 = add_r(v266, v382);
								v384 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
								v386 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v387 = i76d3ae1b96486d42(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, splat64(a0 as u64), v384, v288);
								v388 = fla((cx.fp as u64).wrapping_add(25344), 80);
								i2be3223efecb339d(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, a0, v387);
								v390 = fla((cx.fp as u64).wrapping_add(37376), 80);
								cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(37376), &v318, 80);
								v392 = i3053bcd8be01b08a(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v318, v388, v288, splat(v386 as u32));
								v393 = bsl_w(v318, v392, v267);
								v395 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v383));
								{ let i = words2(v395); stj_u64(v318, v393, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v401 = v393;
								break 'b96;
							} else {
								v401 = v267;
								break 'b96;
							}
						}
						v402 = fla((cx.fp as u64).wrapping_add(16644), 8);
						v403 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v404 = add_r(v264, v403);
						v405 = fla((cx.fp as u64).wrapping_add(17156), 8);
						v406 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v407 = add_r(v266, v406);
						v408 = any(&v3);
						if v408 {
							v410 = v259.wrapping_add(a7);
							if v408 {
								if ((v410 < v108)) {
									(v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v410, v288, v300, v307, v321, v404, v334, v407, v401);
									continue 'l64;
								} else {
									(v277, v278) = (v404, v407);
									break 'b65;
								}
							} else {
								(v277, v278) = (v404, v407);
								break 'b65;
							}
						} else {
							(v277, v278) = (v404, v407);
							break 'b65;
						}
					}
				} else {
					(v277, v278) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v121)) {
					(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (0u32, splat(v32 as u32), splat(v20 as u32), splat(v20 as u32), splat(v20 as u32), splat(0u32 as u32), splat64(v36 as u64), v277, v278);
					'l72: loop {
						'b79: {
							v427 = fla((cx.fp as u64).wrapping_add(15616), 8);
							{ let i = words2(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(15616)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
							v429 = fla((cx.fp as u64).wrapping_add(15872), 4);
							v431 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v433 = if833125f54addcc5(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a0, v98, v53, v431, add_r(splat(v418 as u32), a6), v427);
							{ let i = words2(iota(0)); stj_u32(v3, v433, |j| (((cx.fp as u64).wrapping_add(15872)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v435 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
							v436 = ceq_r(v435, splat((1i64 as i32) as u32));
							v438 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v439 = (v438 != 0u32);
							v440 = and_r(v436, splat(1));
							v443 = cne_r(v440, splat(((v439 as i32)) as u32));
							v444 = and_r(v3, v443);
							v445 = bic_r(v3, v443);
							v447 = bsl_r(v445, splat((-1i64 as i32) as u32), bsl_r(v444, splat((1i64 as i32) as u32), v419));
							v448 = v447;
							if v130 {
								v457 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
								v458 = cne_r(v457, splat((0i64 as i32) as u32));
								v461 = v458;
								break 'b79;
							} else {
								v461 = splat(if v130 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v462 = v461;
							v463 = and_r(v3, v462);
							v464 = bic_r(v3, v462);
							v465 = any(&v463);
							if v465 {
								v468 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v470 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v471 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
								v473 = icfd647ab62e50025(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v463, a0, v37, v468, v470, v471, v448, 0u64, splat(0u32 as u32), 0u64, splat(0u32 as u32), v133);
								v474 = bsl_r(v463, v473, v420);
								v477 = v474;
								break 'b87;
							} else {
								v477 = v420;
								break 'b87;
							}
						}
						'b97: {
							v478 = bsl_r(v464, splat(0u32 as u32), v477);
							v479 = v478;
							v480 = fla((cx.fp as u64).wrapping_add(16640), 8);
							if v87 {
								v482 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
								v483 = cne_r(v482, splat((0i64 as i32) as u32));
								v486 = v483;
								break 'b97;
							} else {
								v486 = splat(if v87 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v487 = v486;
							v488 = and_r(v3, v487);
							v489 = bic_r(v3, v487);
							v491 = bsl_r(v489, splat(0u32 as u32), bsl_r(v488, splat(1u32 as u32), v421));
							v492 = fla((cx.fp as u64).wrapping_add(16896), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v491, a6, a7, a8);
							v494 = fla((cx.fp as u64).wrapping_add(22016), 8);
							cpyb((cx.fp as u64).wrapping_add(16896), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(16896), &v3, 8);
							v497 = fla((cx.fp as u64).wrapping_add(17152), 8);
							v498 = v479;
							v499 = fla((cx.fp as u64).wrapping_add(17408), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v498, a6, a7, a8);
							cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(17408), &v3, 8);
							v503 = fla((cx.fp as u64).wrapping_add(17664), 8);
							v504 = v448;
							v507 = ceq_r(v504, splat(v133 as u32));
							v508 = and_r(v3, v507);
							v509 = bic_r(v3, v507);
							v511 = bsl_r(v509, splat(0u32 as u32), bsl_r(v508, v498, v422));
							v512 = fla((cx.fp as u64).wrapping_add(17920), 8);
							i7044de532cdd1abe(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, v511, a6, a7, a8);
							cpyb((cx.fp as u64).wrapping_add(17920), (cx.fp as u64).wrapping_add(22016), &v3, 8);
							cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(17920), &v3, 8);
							if v87 {
								v517 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
								v518 = cne_r(v517, splat((0i64 as i32) as u32));
								v521 = v518;
								break 'b108;
							} else {
								v521 = splat(if v87 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v522 = v521;
							v523 = and_r(v3, v522);
							v524 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
							v527 = and_r(v521, cne_r(v524, splat(4294967295u32 as u32)));
							v528 = and_r(v3, v527);
							v529 = any(&v528);
							if v529 {
								v531 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
								v532 = add_r(v531, v423);
								v533 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v534 = add_r(v532, v533);
								v535 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
								if3928362ccaefdd4(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v528, a5, v534, splat(0u32 as u32), v535);
								v537 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(14336)) as *const u32).add(4 * r))));
								v538 = add_r(v537, v423);
								v539 = ld_u32(((cx.fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v540 = add_r(v538, v539);
								v541 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(15872)) as *const u32).add(4 * r))));
								v543 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v544 = mul_r(splat(4u32 as u32), v540);
								{ let i = words2(v544); stj_u32(v528, v541, |j| ((0u64.wrapping_add((v543 as u64)).wrapping_add((a5 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i0b0335eb2a09dad7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v528, a5, v540, v541);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v554 = cne_r(v498, splat(0u32 as u32));
							v555 = and_r(v3, v554);
							v556 = any(&v555);
							if v556 {
								'b121: {
									v559 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v561 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v562 = ld64n((cx.fp as u64).wrapping_add(15616) as u64);
									if ((v239 != 4294967295u32)) {
										v578 = bsl_w(v555, splat64(a3 as u64), v424);
										v582 = v578;
										break 'b121;
									} else {
										v580 = bsl_w(v555, splat64(0u64 as u64), v424);
										v582 = v580;
										break 'b121;
									}
								}
								v583 = add_r(splat(v239 as u32), v425);
								v584 = ld_u32(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v585 = add_r(v583, v584);
								v586 = ld_u32(((cx.fp as u64).wrapping_add(17664)) as *const u8, iota(0), 8);
								v587 = add_r(v426, v586);
								v588 = (l64(v582)[first(&v555) & 7] as u64);
								v589 = icfd647ab62e50025(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v555, a0, v37, v559, v561, v562, v504, v588, v585, a4, v587, v133);
								v566 = v582;
								break 'b120;
							} else {
								v566 = v424;
								break 'b120;
							}
						}
						v567 = fla((cx.fp as u64).wrapping_add(16644), 8);
						v568 = ld_u32(((cx.fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v569 = add_r(v423, v568);
						v570 = fla((cx.fp as u64).wrapping_add(17156), 8);
						v571 = ld_u32(((cx.fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v572 = add_r(v425, v571);
						v573 = fla((cx.fp as u64).wrapping_add(17668), 8);
						v574 = ld_u32(((cx.fp as u64).wrapping_add(17668)) as *const u8, iota(0), 8);
						v575 = add_r(v426, v574);
						v576 = any(&v3);
						if v576 {
							v591 = v418.wrapping_add(a7);
							if v576 {
								if ((v591 < v121)) {
									(v418, v419, v420, v421, v422, v423, v424, v425, v426) = (v591, v447, v478, v491, v511, v569, v566, v572, v575);
									continue 'l72;
								} else {
									v450 = v575;
									break 'b73;
								}
							} else {
								v450 = v575;
								break 'b73;
							}
						} else {
							v450 = v575;
							break 'b73;
						}
					}
				} else {
					v450 = v278;
					break 'b73;
				}
			}
			v452 = (words2(v450)[first(&v3) & 7] as u32);
			v453 = i9160f37aafa5cfdf(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v3, a4, v452, a6, a7, a8);
			return ;
		}
	}
}

/// `wave_semi_count`'s chunk of every lane.
pub(super) unsafe fn i921bc9e690dc848b(cx: Cx) {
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
	i1876a2e7ea8b9838(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_row_hash`, called.
pub(super) unsafe fn i92259f959df0f005(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<2>, a8: R<2>, a9: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v28: R<2>;
	let mut v43: R<4>;
	let mut v44: R<4>;
	let mut v48: R<2>;
	let mut v53: R<2>;
	let mut v56: u32;
	v1 = k;
	v13 = 0u32;
	v20 = eor_r(splat(2654435769u32 as u32), a9);
	(v22, v23, v24, v25) = (v1, 0u32, splat(v13 as u32), v20);
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v32 = add_r(a8, splat(8u32 as u32));
				v35 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v22, v32), 1);
				v36 = bsl_r(v22, v35, v24);
				v38 = clt_r(splat(v23 as u32), v36);
				v39 = and_r(v22, v38);
				v40 = any(&v39);
				if v40 {
					v43 = iab03823d1421fd3d(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v39, a0, a1, a2, a3, a4, a5, a6, a7, a8, v23);
					v44 = v43;
					v48 = bsl_r(v39, mul_r(eor_r(v25, (lo::<2, 4>(v44))), splat(2246822519u32 as u32)), v25);
					v53 = bsl_r(v39, mul_r(eor_r(v48, (lo::<2, 4>(shr64(v44, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v25);
					if v40 {
						v56 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v39, v56, v36, v53);
						continue 'l1;
					} else {
						v28 = v53;
						break 'b6;
					}
				} else {
					v28 = v25;
					break 'b6;
				}
			} else {
				v28 = v25;
				break 'b6;
			}
		}
		return eor_r(v28, R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `merge_place`'s chunk of every lane.
pub(super) unsafe fn i92e76ffeff8c084b(cx: Cx) {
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
	ibe3a9de705356419(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `gone_one`, called.
pub(super) unsafe fn i92e849334c4df467(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: R<2>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = i96c8617004c97fa0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = i4ee3e3fb7b54b542(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

