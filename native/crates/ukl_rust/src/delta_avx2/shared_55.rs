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
pub(super) unsafe fn if2ef9219252f3098(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v8: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v68: R<1>;
	let mut v76: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v91: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v205: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v249: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v258: R<1>;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v278: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v289: bool;
	let mut v460: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v307: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v305: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v317: bool;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: bool;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v367: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v371: bool;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v377: bool;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: i64;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v412: R<1>;
	let mut v410: R<1>;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: bool;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: bool;
	let mut v430: R<2>;
	let mut v431: i64;
	let mut v434: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v447: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v46 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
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
			v65 = i48bb9a365e50e7d7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v58, v62, v63, v64, a2);
			(v70, v71, v72, v73, v74, v75) = (v58, v65, splat(v8 as u32), splat(0u32 as u32), splat(v8 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v76 = any(&v70);
					if v76 {
						v86 = cne_r(v71, splat(4294967295u32 as u32));
						v87 = and_r(v70, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v71);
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
								v112 = ia311d12dacf9d2cc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v108, a0, a2, v71);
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
						v125 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v122, a0, v79, 29u32);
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
							v142 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v139, a0, a2, 28u32);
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
							v160 = ie5424aa9fb4f4255(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v156, a0, v79, v159, a3);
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
									v172 = cat_w(a2, R([vdupq_n_u32(0); 1]));
									v173 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
									iee3b4d12028f72ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a1, 0u32, v171, v172, v173, (0i64 as i64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
									v175 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v166, a0, v79, 30u32);
									v177 = cne_r(v175, splat(4294967295u32 as u32));
									v178 = and_r(v166, v177);
									v179 = any(&v178);
									if v179 {
										v182 = ifc1e24fdeb9796a4(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v178, a0, a1, a2, splat((-1i64 as i32) as u32), v175, a3);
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
									v195 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v192, a0, a2, 27u32);
									v197 = ceq_r(v195, splat(4294967295u32 as u32));
									v198 = and_r(v192, v197);
									v199 = bsl_r(v198, splat(4294967295u32 as u32), v191);
									v200 = orr_r(v190, v198);
									v201 = bic_r(v192, v200);
									v202 = any(&v201);
									if v202 {
										'b41: {
											v205 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v201, a0, v195);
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
											v225 = i48bb9a365e50e7d7(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v220, v223, v63, v224, v195);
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
																v249 = if11e1822f176a64a(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v245, a0, v229);
																v251 = ceq_r(v249, R([vdupq_n_u32(0); 1]));
																v252 = and_r(v245, v251);
																v253 = bic_r(v245, v252);
																v254 = bic_r(v253, v230);
																v255 = any(&v254);
																if v255 {
																	'b55: {
																		v258 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v254, a0, v229);
																		v260 = bsl_r(v254, and_r(v258, splat(65535u32 as u32)), v231);
																		v262 = ceq_r(v260, splat(25u32 as u32));
																		v263 = and_r(v254, v262);
																		v264 = bic_r(v254, v262);
																		v265 = any(&v263);
																		if v265 {
																			v278 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																			v279 = ic32e98d40c21c504(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v263, a0, a1, a2, v232, v278, v229, a3);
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
																						v307 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v293, a0, v229, 33u32);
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
																							v330 = i49a9dc92c136dc0b(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v327, a0, v307);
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
																							v352 = ic32e98d40c21c504(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v347, a0, a1, a2, v232, v351, v307, a3);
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
																							v367 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v362, a0, v229, 35u32);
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
																							v395 = i02b5cc12f12a1e02(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a0, v367);
																							iee3b4d12028f72ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v387, a1, 1u32, v390, v172, v391, v392, v394, v395);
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
																										v413 = (words1(v412)[first(&v399) & 7] as u32);
																										v414 = i54a174786a933f79(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v399, a0, v229, v413);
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
																											iee3b4d12028f72ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a1, 2u32, v430, v172, v391, v392, splat64(v431 as u64), cat_w(v414, R([vdupq_n_u32(0); 1])));
																											v434 = ie8fa7c8dcff905a9(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v427, a0, a1, v414, a3);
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
																v460 = ia311d12dacf9d2cc(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v274, a0, v195, v229);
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

/// `fx_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if33de97233b9c8d7(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v16 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v17 = cne_r(v16, splat(4294967295u32 as u32));
		v18 = v17;
		v19 = and_r(v0, v18);
		v20 = R(core::array::from_fn(|r| vshlq_u32(v16.0[r], vdupq_n_s32(-3))));
		v22 = lda_u32(add64(a1, splat64(28u64 as u64)), v19);
		v25 = and_r(v17, ceq_r(v20, v22));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v16, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v7 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `house_hash_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if34393ae344c4eb5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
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
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v174: bool;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v191: u32;
	let mut v194: u32;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v204: R<1>;
	let mut v206: R<2>;
	let mut v208: u64;
	let mut v210: R<1>;
	let mut v212: u32;
	let mut v219: u32;
	let mut v227: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (cx.fp as u64).wrapping_add(7936);
	v67 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v69 = (cx.fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v7, a5, a3, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v7, v113);
			v115 = bic_r(v7, v114);
			v116 = any(&v115);
			if v116 {
				'b12: {
					v118 = (cx.fp as u64).wrapping_add(23808);
					core::ptr::copy((v66 as u64) as *const u8, (v118 as u64) as *mut u8, 176);
					v121 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v122 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v115, v118, v121);
					v123 = (((v83 as u64)) as *const u64).read_unaligned();
					v125 = v122.wrapping_add(((v123 as u64)));
					v127 = (((v125.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v125.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v127 < v129)) {
						v135 = v127;
						break 'b12;
					} else {
						v135 = v129;
						break 'b12;
					}
				}
				v137 = cge_r(v106, splat(v135 as u32));
				v138 = and_r(v115, v137);
				v139 = orr_r(v114, v138);
				v140 = bic_r(v115, v139);
				v141 = any(&v140);
				if v141 {
					v143 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v140, v125, v106, 0u32);
					v145 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v140, v66, (lo::<1, 2>(v143)));
					v146 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v140, v125, v106, 1u32);
					v147 = lo::<1, 2>(v146);
					v148 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v140, v125, v106, 2u32);
					v149 = lo::<1, 2>(v148);
					v150 = fla((cx.fp as u64).wrapping_add(20992), 32);
					zrob((cx.fp as u64).wrapping_add(20992), &v140, 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(1779033703u32 as u32), |j| (((cx.fp as u64).wrapping_add(20992)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v153 = fla((cx.fp as u64).wrapping_add(20996), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(3144134277u32 as u32), |j| (((cx.fp as u64).wrapping_add(20996)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v155 = fla((cx.fp as u64).wrapping_add(21000), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(1013904242u32 as u32), |j| (((cx.fp as u64).wrapping_add(21000)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v157 = fla((cx.fp as u64).wrapping_add(21004), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(2773480762u32 as u32), |j| (((cx.fp as u64).wrapping_add(21004)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v159 = fla((cx.fp as u64).wrapping_add(21008), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(1359893119u32 as u32), |j| (((cx.fp as u64).wrapping_add(21008)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v161 = fla((cx.fp as u64).wrapping_add(21012), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(2600822924u32 as u32), |j| (((cx.fp as u64).wrapping_add(21012)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v163 = fla((cx.fp as u64).wrapping_add(21016), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(528734635u32 as u32), |j| (((cx.fp as u64).wrapping_add(21016)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v165 = fla((cx.fp as u64).wrapping_add(21020), 32);
					{ let i = words1(iota(0)); stj_u32(v140, splat(1541459225u32 as u32), |j| (((cx.fp as u64).wrapping_add(21020)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v149, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v172, v173) = (v140, 0u32);
					'l15: loop {
						'b20: {
							v174 = any(&v172);
							if v174 {
								v181 = clt_r(splat(v173 as u32), v169);
								v182 = and_r(v172, v181);
								v183 = any(&v182);
								if v183 {
									i3b16096fa3025ef5(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v182, v150, v145, v147, v149, v173);
									v187 = bic_r(v182, v139);
									v188 = any(&v187);
									if v188 {
										v191 = v173.wrapping_add(1u32);
										(v172, v173) = (v187, v191);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v177 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v178 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v140, v66, v177);
						if v141 {
							v194 = 0u32;
							'l25: loop {
								'b29: {
									if v141 {
										v199 = 0u32;
										'l28: loop {
											v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v106));
											v202 = 4u32.wrapping_mul(v194);
											v204 = add_r(add_r(v201, splat(v202 as u32)), splat(v199 as u32));
											v206 = add64(splat64(v178 as u64), cat_w(v204, R([vdupq_n_u32(0); 1])));
											v208 = ((v194 as u64)).wrapping_mul(4u64);
											v210 = ld_u32(((cx.fp as u64).wrapping_add(20992).wrapping_add((v208 as u64))) as *const u8, iota(0), 32);
											v212 = 24u32.wrapping_sub(8u32.wrapping_mul(v199));
											{ let i = words1(v204); stj_u8(v140, and_r(R(core::array::from_fn(|r| vshlq_u32(v210.0[r], vdupq_n_s32(-(((v212 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v141 {
												v219 = v199.wrapping_add(1u32);
												if v141 {
													if ((v219 < 4u32)) {
														v199 = v219;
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
								if v141 {
									v227 = v194.wrapping_add(1u32);
									if v141 {
										if ((v227 < 8u32)) {
											v194 = v227;
											continue 'l25;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if344573cb2a06d5e(cx: Cx, k: R<1>, a0: u64) {
	let mut v0: R<1>;
	let mut v2: u32;
	let mut v3: R<1>;
	let mut v6: u32;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	v0 = k;
	v2 = 0u32;
	v3 = R([vdupq_n_u32(0); 1]);
	v6 = (((a0 as u64)) as *const u32).read_unaligned();
	(v8, v9, v10, v11) = (v0, splat(v6 as u32), splat(v2 as u32), v3);
	'l1: loop {
		v12 = any(&v8);
		if v12 {
			v15 = cne_r(v9, splat(0u32 as u32));
			v16 = and_r(v8, v15);
			v17 = any(&v16);
			if v17 {
				v21 = { let a = [(a0 as u64); 8]; let xs = words1(v9); let ys = words1(sub_r(v9, splat(1u32 as u32))); let b = bits(&v16); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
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

/// `wv_seeds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3b81521031e514c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32) -> u32 {
	let mut v10: R<1>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v49: u32;
	let mut v51: bool;
	let mut v57: u32;
	let mut v62: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v74: u32;
	let mut v77: u32;
	let mut v81: u32;
	let mut v78: u32;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v96: u32;
	let mut v98: u32;
	let mut v99: u32;
	'b10: {
		'b5: {
			v10 = k;
			v21 = a2.wrapping_add(352u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((a4 != 3u32)) {
				if ((v22 != 0u32)) {
					v29 = (((a2.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
					if ((v29 != 0u32)) {
						v37 = 0u32;
						break 'b10;
					} else {
						break 'b5;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if ((a4 == 0u32)) {
			v40 = (((a0.wrapping_add(500u64) as u64)) as *const u32).read_unaligned();
			v42 = (((a1.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v44 = v40.wrapping_mul(((v42 as u32)));
			v37 = v44;
			break 'b10;
		} else {
			if ((a4 == 1u32)) {
				v49 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
				v37 = v49;
				break 'b10;
			} else {
				'b17: {
					v51 = (a4 == 2u32);
					if v51 {
						if ((v22 >= 2u32)) {
							v57 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v57 != 2u32)) {
								v62 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
								v37 = v62;
								break 'b10;
							} else {
								break 'b17;
							}
						} else {
							break 'b17;
						}
					} else {
						break 'b17;
					}
				}
				if v51 {
					'b26: {
						v67 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v21 as u64)) as *const u32).read_unaligned();
						if ((v68 == 1u32)) {
							v74 = (((a0.wrapping_add(536u64) as u64)) as *const u32).read_unaligned();
							v77 = v74;
							break 'b26;
						} else {
							v77 = 0u32;
							break 'b26;
						}
					}
					v78 = v67.wrapping_sub(v77);
					v37 = v78;
					break 'b10;
				} else {
					'b29: {
						if ((a4 == 4u32)) {
							v81 = (((a2.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							if ((v81 == 0u32)) {
								v37 = 0u32;
								break 'b10;
							} else {
								break 'b29;
							}
						} else {
							break 'b29;
						}
					}
					if ((v22 != 0u32)) {
						v90 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v92 = (((a3.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v93 = v90.wrapping_mul(v92);
						v37 = v93;
						break 'b10;
					} else {
						v96 = (((a0.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
						v98 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v99 = v96.wrapping_mul(v98);
						v37 = v99;
						break 'b10;
					}
				}
			}
		}
	}
	return v37;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3b8def34b728fdf(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v23: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v48: u32;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v38: R<1>;
	let mut v77: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v105: u64;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: u32;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v134: R<2>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v148: bool;
	let mut v135: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v174: u32;
	let mut v156: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v150: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v151: R<1>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v171: u32;
	v8 = k;
	v12 = 0u32;
	v13 = R([vdupq_n_u32(0); 1]);
	v23 = false;
	v24 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
	v25 = add64(v24, splat64(432u64 as u64));
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v8);
	(v29, v30, v31, v32, v33) = (v8, 0u32, splat(v12 as u32), v13, splat(if v23 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v34 = any(&v29);
			if v34 {
				v42 = clt_r(splat(v30 as u32), v27);
				v43 = and_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v48 = 64u32.wrapping_add(v30.wrapping_mul(16u32));
					v52 = lda_u32(add64(v25, splat64(((v48.wrapping_add(4u32) as u64)) as u64)), v43);
					v57 = lda_u64(add64(v24, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v30)) as u64)) as u64)), v43);
					v60 = lda_u32(add64(v25, splat64(((v48 as u64)) as u64)), v43);
					v62 = cne_r(and_r(v60, splat(16u32 as u32)), splat(0u32 as u32));
					v63 = v62;
					v64 = and_r(v43, v63);
					v65 = add64(a0, splat64(300u64 as u64));
					v66 = lda_u32(v65, v64);
					v68 = and_r(v62, ceq_r(v52, v66));
					v70 = and_r(v68, ne64(v57, splat64(0u64 as u64)));
					(v73, v74, v75, v76) = (v43, 0u32, v70, v31);
					'l7: loop {
						'b12: {
							v77 = any(&v73);
							if v77 {
								v91 = and_r(clt_r(splat(v74 as u32), v52), v75);
								v92 = and_r(v73, v91);
								v93 = any(&v92);
								if v93 {
									v100 = lda_u8(add64(v25, splat64(((v48.wrapping_add(8u32).wrapping_add(v74) as u64)) as u64)), v92);
									v101 = v100;
									v103 = lda_u64(add64(a0, splat64(280u64 as u64)), v92);
									v105 = (4u32.wrapping_mul(v74) as u64);
									v109 = bsl_r(v92, and_r((lo::<1, 2>(shr64(v103, (v105 as u32) % 64))), splat(15u32 as u32)), v76);
									v111 = bsl_r(v92, ceq_r(v101, v109), v75);
									v112 = bic_r(v92, v32);
									v113 = any(&v112);
									if v113 {
										v116 = v74.wrapping_add(1u32);
										(v73, v74, v75, v76) = (v112, v116, v111, v109);
										continue 'l7;
									} else {
										(v79, v80) = (v111, v109);
										break 'b12;
									}
								} else {
									(v79, v80) = (v75, v76);
									break 'b12;
								}
							} else {
								(v79, v80) = (v75, v76);
								break 'b12;
							}
						}
						'b19: {
							v81 = bic_r(v43, v32);
							v83 = ceq_r(v79, R([vdupq_n_u32(0); 1]));
							v84 = and_r(v81, v83);
							v85 = bic_r(v81, v84);
							v86 = bic_r(v85, v32);
							v87 = any(&v86);
							if v87 {
								'b21: {
									v119 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, a0, 0u32);
									v120 = lda_u32(v65, v86);
									v122 = cgt_r(v120, splat(1u32 as u32));
									v123 = and_r(v86, v122);
									v124 = any(&v123);
									if v124 {
										(v145, v146, v147) = (v123, 0u32, splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v148 = any(&v145);
												if v148 {
													v156 = lda_u32(v65, v145);
													v158 = clt_r(splat(v146 as u32), v156);
													v159 = and_r(v145, v158);
													v160 = any(&v159);
													if v160 {
														v163 = ib4e2293d389bfbd9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v159, a0, v146);
														v165 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v159, 0u64, 0u32, v147, v163);
														v166 = bsl_w(v159, v165, v147);
														v167 = bic_r(v159, v32);
														v168 = any(&v167);
														if v168 {
															v171 = v146.wrapping_add(1u32);
															(v145, v146, v147) = (v167, v171, v166);
															continue 'l20;
														} else {
															v150 = v166;
															break 'b28;
														}
													} else {
														v150 = v147;
														break 'b28;
													}
												} else {
													v150 = v147;
													break 'b28;
												}
											}
											v151 = bic_r(v123, v32);
											v152 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v151, 0u64, 0u32, v150, 24301u64);
											v154 = bsl_w(v151, v152, v119);
											v134 = v154;
											break 'b21;
										}
									} else {
										v134 = v119;
										break 'b21;
									}
								}
								v135 = lo::<1, 2>(v57);
								v137 = i9c29ab97f6da6034(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, 0u64, 0u32, v134);
								v138 = ic05174aa85cc987e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, v24, v135, v137);
								v140 = ceq_r(v138, splat(0u32 as u32));
								v141 = and_r(v86, v140);
								v142 = bsl_r(v141, splat(if false { u32::MAX } else { 0 }), v33);
								v143 = orr_r(v32, v141);
								(v127, v128) = (v143, v142);
								break 'b19;
							} else {
								(v127, v128) = (v32, v33);
								break 'b19;
							}
						}
						v129 = bic_r(v43, v127);
						v130 = any(&v129);
						if v130 {
							v174 = v30.wrapping_add(1u32);
							(v29, v30, v31, v32, v33) = (v129, v174, v80, v127, v128);
							continue 'l1;
						} else {
							(v36, v37) = (v127, v128);
							break 'b6;
						}
					}
				} else {
					(v36, v37) = (v32, v33);
					break 'b6;
				}
			} else {
				(v36, v37) = (v32, v33);
				break 'b6;
			}
		}
		v38 = bic_r(v8, v36);
		return bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v37);
	}
}

/// `k0_pass_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3c7b19a094d2dc5(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i9986767bf5784e74(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if3e236184c4d70a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i42fbd012cc59d9db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = idc66d52ea67899bf(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if44e611a4e55f3ae(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	'b3: {
		v1 = k;
		v11 = if33de97233b9c8d7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, a1, a2);
		v12 = cne_r(v11, splat(4294967295u32 as u32));
		v13 = v12;
		v14 = and_r(v1, v13);
		v16 = lda_u32(add64(a1, splat64(32u64 as u64)), v14);
		v18 = and_r(v12, cne_r(v16, splat(0u32 as u32)));
		v19 = v18;
		v20 = and_r(v1, v19);
		v21 = any(&v20);
		if v21 {
			v24 = lda_u32(add64(a1, splat64(28u64 as u64)), v20);
			v26 = add_r(mul_r(v24, splat(8u32 as u32)), v11);
			v28 = lda_u32(add64(a0, splat64(324u64 as u64)), v20);
			v34 = lda_u32(add64(a0, cat_w(add_r(add_r(v28, mul_r(splat(128u32 as u32), v26)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v20);
			v36 = bsl_r(v20, cne_r(v34, splat(0u32 as u32)), v18);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v18;
			break 'b3;
		}
	}
	v40 = v39;
	v41 = bic_r(v1, v40);
	return bsl_r(v41, splat(4294967295u32 as u32), v11);
}

/// `merge_xpasses_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4738f84e74a54bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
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
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i364385105e38803d(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_label_slot`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if48e2bf030296a06(cx: Cx, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v22: u64;
	let mut v23: i64;
	let mut v24: bool;
	let mut v33: i64;
	let mut v34: bool;
	let mut v37: bool;
	let mut v26: u32;
	let mut v31: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: bool;
	let mut v49: i64;
	let mut v50: bool;
	let mut v53: bool;
	'b3: {
		v1 = k;
		v11 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v13 = ((v11 as u32)).wrapping_sub(1u32);
		v15 = i31ac96214b45afa3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, 0u64, 0u32, ((a1 as u64)));
		v17 = (((v15 as u32)) & v13);
		v18 = a0.wrapping_add(18768u64);
		v22 = v18.wrapping_add((((v17 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
		v23 = (((v22 as u64)) as *const i64).read_unaligned();
		v24 = (v23 != (-1i64 as i64));
		if v24 {
			v33 = (((v22 as u64)) as *const i64).read_unaligned();
			v34 = (v33 != a1);
			v37 = v34;
			break 'b3;
		} else {
			v37 = v24;
			break 'b3;
		}
	}
	'b7: {
		if v37 {
			v26 = v17;
			'l6: loop {
				v28 = (v26.wrapping_add(1u32) & v13);
				v29 = any(&v1);
				if v29 {
					'b12: {
						v44 = v18.wrapping_add((((v28 as u64)).wrapping_mul(16u64))).wrapping_add(0u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						v46 = (v45 != (-1i64 as i64));
						if v46 {
							v49 = (((v44 as u64)) as *const i64).read_unaligned();
							v50 = (v49 != a1);
							v53 = v50;
							break 'b12;
						} else {
							v53 = v46;
							break 'b12;
						}
					}
					if v53 {
						v26 = v28;
						continue 'l6;
					} else {
						v31 = v28;
						break 'b7;
					}
				} else {
					v31 = v28;
					break 'b7;
				}
			}
		} else {
			v31 = v17;
			break 'b7;
		}
	}
	return v31;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if498b3da11db8faf(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = ib5a2e03301e7cc3b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i90bf819ab7ad78fc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if4cd7c8d32ed34cc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = i12a9f70c9feeb5cb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, a2);
			v38 = bsl_w(v36, splat64(v37 as u64), v29);
			v39 = bic_r(v27, v36);
			(v27, v28, v29) = (v39, v36, v38);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `phase_encplan`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if52e371d20050f12(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v14: u64;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v47: i64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v76: bool;
	let mut v78: u32;
	let mut v88: u32;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v95: u64;
	let mut v96: u32;
	let mut v102: bool;
	let mut v120: u32;
	let mut v123: i64;
	let mut v126: i32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v136: i64;
	let mut v139: i32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v146: i64;
	let mut v149: i32;
	let mut v153: u32;
	let mut v104: u32;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v239: R<1>;
	let mut v240: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<1>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v268: R<1>;
	let mut v160: u32;
	let mut v163: i64;
	let mut v166: i32;
	let mut v170: u32;
	let mut v265: u32;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v112: u32;
	let mut v175: u32;
	let mut v176: R<1>;
	let mut v210: R<1>;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u64;
	let mut v304: u64;
	let mut v305: u32;
	let mut v306: u64;
	let mut v307: u32;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v315: u32;
	let mut v316: u64;
	let mut v318: u64;
	let mut v320: u32;
	let mut v322: u32;
	let mut v323: u32;
	let mut v329: u32;
	let mut v330: R<1>;
	let mut v331: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v342: u32;
	let mut v343: R<1>;
	let mut v344: u32;
	let mut v345: u32;
	let mut v346: bool;
	let mut v348: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v190: u32;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: bool;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v350: R<1>;
	let mut v354: R<1>;
	let mut v352: R<1>;
	let mut v369: u64;
	let mut v370: u64;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v375: u32;
	let mut v381: u32;
	let mut v382: R<1>;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u64;
	let mut v390: u64;
	let mut v392: u64;
	let mut v394: u64;
	let mut v396: u64;
	let mut v398: u64;
	let mut v401: u64;
	let mut v403: u64;
	let mut v406: u32;
	let mut v407: u32;
	let mut v413: u32;
	let mut v414: R<1>;
	let mut v415: u32;
	let mut v416: u64;
	let mut v418: u64;
	let mut v421: i64;
	let mut v423: i64;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<1>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v231: u32;
	let mut v431: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v487: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<1>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: R<2>;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v500: R<1>;
	let mut v501: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v829: R<1>;
	let mut v830: u32;
	let mut v831: R<1>;
	let mut v832: R<1>;
	let mut v833: R<1>;
	let mut v834: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v356: R<1>;
	let mut v360: R<1>;
	let mut v358: R<1>;
	let mut v434: R<2>;
	let mut v438: bool;
	let mut v502: bool;
	let mut v819: u32;
	let mut v836: u32;
	let mut v837: u32;
	let mut v838: u64;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u32;
	let mut v845: u32;
	let mut v846: R<1>;
	let mut v847: u32;
	let mut v848: u64;
	let mut v850: u64;
	let mut v852: u64;
	let mut v854: u64;
	let mut v856: u64;
	let mut v858: u64;
	let mut v860: u64;
	let mut v862: u64;
	let mut v864: bool;
	let mut v223: u32;
	let mut v361: u32;
	let mut v362: u32;
	let mut v363: bool;
	let mut v441: u64;
	let mut v444: u64;
	let mut v446: u64;
	let mut v448: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v456: u32;
	let mut v457: u32;
	let mut v463: u32;
	let mut v464: R<1>;
	let mut v465: u32;
	let mut v466: u64;
	let mut v468: u64;
	let mut v470: u64;
	let mut v472: u64;
	let mut v474: u64;
	let mut v476: u64;
	let mut v478: u64;
	let mut v480: u32;
	let mut v790: u32;
	let mut v791: u32;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: bool;
	let mut v871: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v873: bool;
	let mut v366: R<1>;
	let mut v504: R<2>;
	let mut v514: R<2>;
	let mut v506: u64;
	let mut v507: u64;
	let mut v508: u64;
	let mut v509: u64;
	let mut v512: R<2>;
	let mut v801: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v878: R<1>;
	let mut v879: bool;
	let mut v881: u32;
	let mut v883: u32;
	let mut v886: u32;
	let mut v887: R<1>;
	let mut v888: u32;
	let mut v896: u64;
	let mut v898: bool;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: bool;
	let mut v807: u32;
	let mut v808: u32;
	let mut v809: R<1>;
	let mut v811: R<1>;
	let mut v814: R<1>;
	let mut v937: u32;
	let mut v902: R<1>;
	let mut v519: bool;
	let mut v520: R<1>;
	let mut v523: R<1>;
	let mut v815: R<1>;
	let mut v816: R<1>;
	let mut v817: R<1>;
	let mut v905: u32;
	let mut v907: u32;
	let mut v909: u64;
	let mut v910: u32;
	let mut v911: u64;
	let mut v912: u32;
	let mut v918: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v928: u64;
	let mut v930: bool;
	let mut v934: R<1>;
	let mut v525: R<1>;
	let mut v526: u32;
	let mut v527: R<1>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v532: bool;
	let mut v538: R<1>;
	let mut v539: bool;
	let mut v544: R<1>;
	let mut v547: R<1>;
	let mut v663: u32;
	let mut v664: u32;
	let mut v670: u32;
	let mut v671: R<1>;
	let mut v672: u32;
	let mut v676: u32;
	let mut v677: bool;
	let mut v678: R<1>;
	let mut v679: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: bool;
	let mut v690: u64;
	let mut v693: R<2>;
	let mut v694: R<1>;
	let mut v696: u32;
	let mut v697: u32;
	let mut v704: R<1>;
	let mut v705: u32;
	let mut v713: u64;
	let mut v716: u64;
	let mut v717: R<1>;
	let mut v718: R<1>;
	let mut v719: R<1>;
	let mut v720: R<2>;
	let mut v721: bool;
	let mut v553: R<1>;
	let mut v556: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v727: u32;
	let mut v728: u32;
	let mut v735: R<1>;
	let mut v736: u32;
	let mut v744: u64;
	let mut v746: R<2>;
	let mut v749: R<2>;
	let mut v750: R<1>;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v753: bool;
	let mut v754: u64;
	let mut v755: u64;
	let mut v566: u64;
	let mut v568: u32;
	let mut v571: R<1>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<1>;
	let mut v761: R<1>;
	let mut v762: u32;
	let mut v763: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v769: R<1>;
	let mut v770: u32;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v777: R<1>;
	let mut v778: u32;
	let mut v779: R<1>;
	let mut v620: u64;
	let mut v621: u32;
	let mut v609: R<2>;
	let mut v610: R<1>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v576: R<1>;
	let mut v577: bool;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v613: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<2>;
	let mut v618: R<1>;
	let mut v654: u32;
	let mut v586: u32;
	let mut v587: u32;
	let mut v593: u32;
	let mut v594: R<1>;
	let mut v595: u32;
	let mut v596: u64;
	let mut v599: u64;
	let mut v602: u64;
	let mut v606: u32;
	let mut v627: R<2>;
	let mut v637: R<2>;
	let mut v629: u64;
	let mut v630: u64;
	let mut v631: u64;
	let mut v632: u64;
	let mut v635: R<2>;
	let mut v638: R<2>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v643: bool;
	let mut v645: u32;
	let mut v648: u32;
	'b4: {
		v9 = k;
		v14 = 0u64;
		v19 = 0u32;
		v20 = R([vdupq_n_u32(0); 1]);
		v47 = 0i64;
		v48 = 0u64;
		v52 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v53 = a0.wrapping_add(240u64);
		v54 = (((v53 as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v68 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		(((v54.wrapping_add(((v56 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v54.wrapping_add(((v56.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v76 = (0u32 < v58);
		if v76 {
			v78 = 0u32;
			'l3: loop {
				v88 = 0u32;
				'l5: loop {
					'b16: {
						v89 = (cx.fp as u64).wrapping_add(12544);
						icf702d26895f444c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, v53, v78, v88);
						v91 = (cx.fp as u64).wrapping_add(62464);
						core::ptr::copy((v91 as u64) as *const u8, (v89 as u64) as *mut u8, 32);
						v93 = (cx.fp as u64).wrapping_add(57344);
						core::ptr::copy((v53 as u64) as *const u8, (v93 as u64) as *mut u8, 104);
						v95 = (cx.fp as u64).wrapping_add(57392);
						v96 = (((v95 as u64)) as *const u32).read_unaligned();
						ib36cb83d0d37a850(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a0, v89, v96.wrapping_add(2u32.wrapping_mul(v78).wrapping_add(v88).wrapping_mul(128u32)));
						v102 = any(&v9);
						if v102 {
							v104 = v88.wrapping_add(1u32);
							if v102 {
								if ((v104 < 2u32)) {
									v88 = v104;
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
					if v102 {
						v112 = v78.wrapping_add(1u32);
						if v102 {
							if ((v112 < v58)) {
								v78 = v112;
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
	v81 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v82 = (v81 as u32);
	if ((v60 == 2u32)) {
		v120 = v82.wrapping_add(8u32);
		v123 = (((v120 & ((!3u32)))) as i64);
		v126 = (((a1.wrapping_add(((v120 as u64))) as u64)) as *const i32).read_unaligned();
		v130 = (v123.wrapping_add((((v126 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v62)) {
			(v156, v157) = (0u32, v20);
			'l17: loop {
				'b33: {
					v160 = v130.wrapping_add(v156.wrapping_mul(24u32)).wrapping_add(16u32);
					v163 = (((v160 & ((!7u32)))) as i64);
					v166 = (((a1.wrapping_add(((v160 as u64))) as u64)) as *const i32).read_unaligned();
					v170 = (v163.wrapping_add((((v166 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v64)) {
						(v175, v176) = (0u32, v157);
						'l32: loop {
							'b52: {
								v178 = v170.wrapping_add(v175.wrapping_mul(64u32));
								v179 = (cx.fp as u64).wrapping_add(57344);
								core::ptr::copy((v53 as u64) as *const u8, (v179 as u64) as *mut u8, 104);
								v181 = (cx.fp as u64).wrapping_add(57384);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v183 = (cx.fp as u64).wrapping_add(57440);
								v184 = (((v183 as u64)) as *const u32).read_unaligned();
								v190 = v182.wrapping_add(v156.wrapping_mul(v184).wrapping_add(v175).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v191 = (cx.fp as u64).wrapping_add(67840);
								id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v54, v190);
								v193 = (cx.fp as u64).wrapping_add(76288);
								core::ptr::copy((v193 as u64) as *const u8, (v191 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(59904);
								i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v191, 4294967295u32);
								v197 = (cx.fp as u64).wrapping_add(88064);
								core::ptr::copy((v197 as u64) as *const u8, (v195 as u64) as *mut u8, 248);
								v199 = (cx.fp as u64).wrapping_add(57856);
								iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v9, v195);
								v201 = (cx.fp as u64).wrapping_add(85504);
								core::ptr::copy((v201 as u64) as *const u8, (v199 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(70656);
								core::ptr::copy((v199 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(13312);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v9, a1, v53, v178, v205, 0u32, v156, 0u32, v175, a2);
								if ((!v207)) {
									v216 = orr_r(v176, v9);
									v219 = v216;
									break 'b52;
								} else {
									v219 = v176;
									break 'b52;
								}
							}
							v220 = bic_r(v9, v219);
							v221 = any(&v220);
							if v221 {
								v223 = v175.wrapping_add(1u32);
								if v221 {
									if ((v223 < v64)) {
										(v175, v176) = (v223, v219);
										continue 'l32;
									} else {
										v210 = v219;
										break 'b33;
									}
								} else {
									v210 = v219;
									break 'b33;
								}
							} else {
								v210 = v219;
								break 'b33;
							}
						}
					} else {
						v210 = v157;
						break 'b33;
					}
				}
				v211 = bic_r(v9, v210);
				v212 = any(&v211);
				if v212 {
					v231 = v156.wrapping_add(1u32);
					if v212 {
						if ((v231 < v62)) {
							(v156, v157) = (v231, v210);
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
			v133 = v82.wrapping_add(32u32);
			v134 = (!7u32);
			v136 = (((v133 & v134)) as i64);
			v139 = (((a1.wrapping_add(((v133 as u64))) as u64)) as *const i32).read_unaligned();
			v143 = (v136.wrapping_add((((v139 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v144 = v82.wrapping_add(40u32);
			v146 = (((v144 & v134)) as i64);
			v149 = (((a1.wrapping_add(((v144 as u64))) as u64)) as *const i32).read_unaligned();
			v153 = (v146.wrapping_add((((v149 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v62)) {
				(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v9, 0u32, splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), v20, splat(v19 as u32), splat(v19 as u32), splat64(v47 as u64), splat64(v47 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat64(v48 as u64), splat64(v48 as u64), splat(v19 as u32), splat(v19 as u32), splat64(v14 as u64), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32), splat(v19 as u32));
				'l18: loop {
					'b49: {
						v265 = v143.wrapping_add(v240.wrapping_mul(136u32));
						if ((v60 == 3u32)) {
							'b46: {
								v300 = v58.wrapping_add(v240);
								v301 = (cx.fp as u64).wrapping_add(13568);
								v302 = (cx.fp as u64).wrapping_add(57344);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v304 = (cx.fp as u64).wrapping_add(57384);
								v305 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v306 = (cx.fp as u64).wrapping_add(57440);
								v307 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v313 = v305.wrapping_add(v240.wrapping_mul(v307).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v314 = bsl_r(v239, splat(v313 as u32), v241);
								v315 = v313;
								v316 = (cx.fp as u64).wrapping_add(17664);
								id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v54, v315);
								v318 = (cx.fp as u64).wrapping_add(60928);
								if any(&v239) { core::ptr::copy((v318 as u64) as *const u8, (v316 as u64) as *mut u8, 88); }
								v320 = v62.wrapping_add(v300);
								if any(&v239) { core::ptr::copy((v53 as u64) as *const u8, (v302 as u64) as *mut u8, 104); }
								v322 = (((base_on(&v239, (v304 as u64)) as u64)) as *const u32).read_unaligned();
								v323 = (((base_on(&v239, (v306 as u64)) as u64)) as *const u32).read_unaligned();
								v329 = v322.wrapping_add(v320.wrapping_mul(v323).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v330 = bsl_r(v239, splat(v329 as u32), v242);
								v331 = v329;
								v335 = (((base_on(&v239, (v54.wrapping_add(((v331.wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v336 = (cx.fp as u64).wrapping_add(15616);
								ifc74005e0c448dad(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v316, v335);
								v338 = (cx.fp as u64).wrapping_add(80896);
								if any(&v239) { core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 64); }
								if any(&v239) { core::ptr::copy((v336 as u64) as *const u8, (v301 as u64) as *mut u8, 64); }
								v342 = (((base_on(&v239, (v336.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v343 = bsl_r(v239, splat(v342 as u32), v243);
								v344 = v265.wrapping_add(8u32);
								v345 = v342;
								v346 = (v345 == 5u32);
								if v346 {
									v350 = bsl_r(v239, splat(2u32 as u32), v244);
									v354 = v350;
									break 'b46;
								} else {
									v352 = bsl_r(v239, splat(0u32 as u32), v244);
									v354 = v352;
									break 'b46;
								}
							}
							'b67: {
								if v346 {
									v356 = bsl_r(v239, splat(v300 as u32), v245);
									v360 = v356;
									break 'b67;
								} else {
									v358 = bsl_r(v239, splat(0u32 as u32), v245);
									v360 = v358;
									break 'b67;
								}
							}
							v361 = (words1(v354)[first(&v239) & 7] as u32);
							v362 = (words1(v360)[first(&v239) & 7] as u32);
							v363 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a1, v53, v344, v301, v361, v240, v362, 0u32, a2);
							if ((!v363)) {
								v366 = orr_r(v246, v239);
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v366, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v314, v330, v343, v354, v360, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						} else {
							v348 = any(&v239);
							if v348 {
								'b59: {
									v369 = (cx.fp as u64).wrapping_add(13312);
									v370 = (cx.fp as u64).wrapping_add(57344);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v372 = (cx.fp as u64).wrapping_add(57384);
									v373 = (((v372 as u64)) as *const u32).read_unaligned();
									v374 = (cx.fp as u64).wrapping_add(57440);
									v375 = (((v374 as u64)) as *const u32).read_unaligned();
									v381 = v373.wrapping_add(v240.wrapping_mul(v375).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v382 = bsl_r(v239, splat(v381 as u32), v247);
									v383 = v381;
									v384 = (cx.fp as u64).wrapping_add(67840);
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v54, v383);
									v386 = (cx.fp as u64).wrapping_add(76288);
									core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
									v388 = (cx.fp as u64).wrapping_add(59904);
									i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v384, 4294967295u32);
									v390 = (cx.fp as u64).wrapping_add(88064);
									core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
									v392 = (cx.fp as u64).wrapping_add(57856);
									iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v239, v388);
									v394 = (cx.fp as u64).wrapping_add(85504);
									core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
									v396 = (cx.fp as u64).wrapping_add(70656);
									core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
									v398 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v396 as u64) as *const u8, (v398 as u64) as *mut u8, 64);
									core::ptr::copy((v398 as u64) as *const u8, (v369 as u64) as *mut u8, 64);
									v401 = (cx.fp as u64).wrapping_add(17408);
									core::ptr::copy((v369 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
									v403 = (cx.fp as u64).wrapping_add(19456);
									core::ptr::copy((v369 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
									core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
									v406 = (((v372 as u64)) as *const u32).read_unaligned();
									v407 = (((v374 as u64)) as *const u32).read_unaligned();
									v413 = v406.wrapping_add(v240.wrapping_mul(v407).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v414 = bsl_r(v239, splat(v413 as u32), v248);
									v415 = v413;
									v416 = (cx.fp as u64).wrapping_add(25344);
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v54, v415);
									v418 = (cx.fp as u64).wrapping_add(60928);
									core::ptr::copy((v418 as u64) as *const u8, (v416 as u64) as *mut u8, 88);
									v421 = (((v416.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v423 = (((v416.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v424 = bsl_w(v239, splat64(v421 as u64), v249);
									v425 = bsl_w(v239, splat64(v423 as u64), v250);
									v426 = i03f37c1a4e82ebe8(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v52, v62, v240);
									if ((v66 > 16u32)) {
										v431 = (words1(ge64s(v425, v424))[first(&v239) & 7] != 0);
										if v431 {
											v434 = v425;
											v438 = (words1(ge64(sub64(v434, v424), splat64(262144u64 as u64)))[first(&v239) & 7] != 0);
											if v438 {
												'b91: {
													v441 = (cx.fp as u64).wrapping_add(28928);
													core::ptr::write_bytes((v441 as u64) as *mut u8, 0, 12);
													(((v441 as u64)) as *mut u32).write_unaligned(1u32);
													v444 = (cx.fp as u64).wrapping_add(28932);
													(((v444 as u64)) as *mut u32).write_unaligned(3u32);
													v446 = (cx.fp as u64).wrapping_add(28936);
													(((v446 as u64)) as *mut u32).write_unaligned(4u32);
													v448 = (cx.fp as u64).wrapping_add(29440);
													core::ptr::write_bytes((v448 as u64) as *mut u8, 0, 12);
													(((v448 as u64)) as *mut u32).write_unaligned(3u32);
													v451 = (cx.fp as u64).wrapping_add(29444);
													(((v451 as u64)) as *mut u32).write_unaligned(4u32);
													v453 = (cx.fp as u64).wrapping_add(29448);
													(((v453 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v456 = (((v372 as u64)) as *const u32).read_unaligned();
													v457 = (((v374 as u64)) as *const u32).read_unaligned();
													v463 = v456.wrapping_add(v240.wrapping_mul(v457).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v464 = bsl_r(v239, splat(v463 as u32), v251);
													v465 = v463;
													v466 = (cx.fp as u64).wrapping_add(40192);
													i0a4251d2a3182ea4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a0, v240, 0u32, v66, v465);
													v468 = (cx.fp as u64).wrapping_add(80384);
													core::ptr::copy((v468 as u64) as *const u8, (v466 as u64) as *mut u8, 88);
													v470 = (cx.fp as u64).wrapping_add(32256);
													i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v466, 4294967295u32);
													v472 = (cx.fp as u64).wrapping_add(72704);
													core::ptr::copy((v472 as u64) as *const u8, (v470 as u64) as *mut u8, 248);
													v474 = (cx.fp as u64).wrapping_add(30208);
													iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, v470);
													v476 = (cx.fp as u64).wrapping_add(70144);
													core::ptr::copy((v476 as u64) as *const u8, (v474 as u64) as *mut u8, 64);
													v478 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v474 as u64) as *const u8, (v478 as u64) as *mut u8, 64);
													v480 = (((v478 as u64)) as *const u32).read_unaligned();
													if ((v480 == 0u32)) {
														v504 = bsl_w(v239, splat64(0u64 as u64), v252);
														v514 = v504;
														break 'b91;
													} else {
														v506 = (cx.fp as u64).wrapping_add(57392);
														v507 = (((v506 as u64)) as *const u64).read_unaligned();
														v508 = (cx.fp as u64).wrapping_add(57400);
														v509 = (((v508 as u64)) as *const u64).read_unaligned();
														v512 = bsl_w(v239, splat64(8u64.wrapping_mul(v507.wrapping_add(v509)) as u64), v252);
														v514 = v512;
														break 'b91;
													}
												}
												'b105: {
													v515 = bsl_w(v239, v514, v253);
													v516 = add64(v515, splat64(128u64 as u64));
													v517 = (v426 != 0u32);
													if v517 {
														v519 = i9c2169dd34b93450(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v239, a0, v240, v66);
														v520 = bsl_r(v239, splat(if v519 { u32::MAX } else { 0 }), splat(if v517 { u32::MAX } else { 0 }));
														v523 = v520;
														break 'b105;
													} else {
														v523 = splat(if v517 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v348 {
														(v525, v526, v527, v528, v529, v530, v531) = (v239, 0u32, v254, v255, v256, v516, splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v532 = (v526 > 0u32);
																if v532 {
																	v544 = bsl_r(v525, splat(if ((v426 == 0u32)) { u32::MAX } else { 0 }), splat(if v532 { u32::MAX } else { 0 }));
																	v547 = v544;
																	break 'b118;
																} else {
																	v547 = splat(if v532 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v548 = v547;
																v549 = bic_r(v525, v548);
																v550 = (v526 == 1u32);
																if v550 {
																	v553 = bsl_r(v549, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 }), splat(if v550 { u32::MAX } else { 0 }));
																	v556 = v553;
																	break 'b125;
																} else {
																	v556 = splat(if v550 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v559 = orr_r(v547, and_r(v556, v523));
																v560 = and_r(v525, v559);
																v561 = bic_r(v525, v560);
																v562 = bic_r(v561, v246);
																v563 = any(&v562);
																if v563 {
																	'b136: {
																		v566 = ((v526 as u64)).wrapping_mul(4u64);
																		v568 = (((v441.wrapping_add(v566) as u64)) as *const u32).read_unaligned();
																		if v563 {
																			v620 = v448.wrapping_add(v566);
																			v621 = (((v620 as u64)) as *const u32).read_unaligned();
																			if ((v568 < v621)) {
																				(v579, v580, v581, v582, v583, v584) = (v562, v568, v527, v528, v529, splat64(0u64 as u64));
																				'l139: loop {
																					'b146: {
																						if any(&v579) { core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104); }
																						v586 = (((base_on(&v579, (v372 as u64)) as u64)) as *const u32).read_unaligned();
																						v587 = (((base_on(&v579, (v374 as u64)) as u64)) as *const u32).read_unaligned();
																						v593 = v586.wrapping_add(v240.wrapping_mul(v587).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v580).wrapping_mul(128u32));
																						v594 = bsl_r(v579, splat(v593 as u32), v581);
																						v595 = v593;
																						v596 = (cx.fp as u64).wrapping_add(54016);
																						i0a4251d2a3182ea4(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, a0, v240, v580, v66, v595);
																						if any(&v579) { core::ptr::copy((v468 as u64) as *const u8, (v596 as u64) as *mut u8, 88); }
																						v599 = (cx.fp as u64).wrapping_add(46080);
																						i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, v596, 4294967295u32);
																						if any(&v579) { core::ptr::copy((v472 as u64) as *const u8, (v599 as u64) as *mut u8, 248); }
																						v602 = (cx.fp as u64).wrapping_add(44032);
																						iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v579, v599);
																						if any(&v579) { core::ptr::copy((v476 as u64) as *const u8, (v602 as u64) as *mut u8, 64); }
																						if any(&v579) { core::ptr::copy((v602 as u64) as *const u8, (v478 as u64) as *mut u8, 64); }
																						v606 = (((base_on(&v579, (v478 as u64)) as u64)) as *const u32).read_unaligned();
																						if ((v606 == 0u32)) {
																							v627 = bsl_w(v579, splat64(0u64 as u64), v582);
																							v637 = v627;
																							break 'b146;
																						} else {
																							v629 = (cx.fp as u64).wrapping_add(57392);
																							v630 = (((base_on(&v579, (v629 as u64)) as u64)) as *const u64).read_unaligned();
																							v631 = (cx.fp as u64).wrapping_add(57400);
																							v632 = (((base_on(&v579, (v631 as u64)) as u64)) as *const u64).read_unaligned();
																							v635 = bsl_w(v579, splat64(8u64.wrapping_mul(v630.wrapping_add(v632)) as u64), v582);
																							v637 = v635;
																							break 'b146;
																						}
																					}
																					v638 = bsl_w(v579, v637, v583);
																					v641 = bsl_w(v579, add64(v584, add64(v638, splat64(128u64 as u64))), v584);
																					v642 = bic_r(v579, v246);
																					v643 = any(&v642);
																					if v643 {
																						v645 = v580.wrapping_add(1u32);
																						if v643 {
																							v648 = (((v620 as u64)) as *const u32).read_unaligned();
																							if ((v645 < v648)) {
																								(v579, v580, v581, v582, v583, v584) = (v642, v645, v594, v637, v638, v641);
																								continue 'l139;
																							} else {
																								(v609, v610, v611, v612) = (v641, v594, v637, v638);
																								break 'b136;
																							}
																						} else {
																							(v609, v610, v611, v612) = (v641, v594, v637, v638);
																							break 'b136;
																						}
																					} else {
																						(v609, v610, v611, v612) = (v641, v594, v637, v638);
																						break 'b136;
																					}
																				}
																			} else {
																				(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																				break 'b136;
																			}
																		} else {
																			(v609, v610, v611, v612) = (splat64(0u64 as u64), v527, v528, v529);
																			break 'b136;
																		}
																	}
																	v613 = bic_r(v562, v246);
																	v615 = lt64(v609, v530);
																	v616 = and_r(v613, v615);
																	v617 = bsl_w(v616, v609, v530);
																	v618 = bsl_r(v616, splat(v526 as u32), v531);
																	(v571, v572, v573, v574, v575) = (v610, v611, v612, v617, v618);
																	break 'b133;
																} else {
																	(v571, v572, v573, v574, v575) = (v527, v528, v529, v530, v531);
																	break 'b133;
																}
															}
															v576 = bic_r(v525, v246);
															v577 = any(&v576);
															if v577 {
																v654 = v526.wrapping_add(1u32);
																if v577 {
																	if ((v654 < 3u32)) {
																		(v525, v526, v527, v528, v529, v530, v531) = (v576, v654, v571, v572, v573, v574, v575);
																		continue 'l112;
																	} else {
																		(v534, v535, v536, v537) = (v575, v571, v572, v573);
																		break 'b113;
																	}
																} else {
																	(v534, v535, v536, v537) = (v575, v571, v572, v573);
																	break 'b113;
																}
															} else {
																(v534, v535, v536, v537) = (v575, v571, v572, v573);
																break 'b113;
															}
														}
													} else {
														(v534, v535, v536, v537) = (splat(3u32 as u32), v254, v255, v256);
														break 'b113;
													}
												}
												v538 = bic_r(v239, v246);
												v539 = any(&v538);
												if v539 {
													core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
													v663 = (((v372 as u64)) as *const u32).read_unaligned();
													v664 = (((v374 as u64)) as *const u32).read_unaligned();
													v670 = v663.wrapping_add(v240.wrapping_mul(v664).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v671 = bsl_r(v538, splat(v670 as u32), v257);
													v672 = v670;
													v676 = (((v54.wrapping_add(((v672.wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v677 = (v676 != 0u32);
													v678 = clt_r(v534, splat(3u32 as u32));
													v679 = ceq_r(v534, splat(1u32 as u32));
													v685 = and_r(v678, ceq_r(and_r(and_r(v679, splat(if ((v426 != 2u32)) { u32::MAX } else { 0 })), splat(if v677 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v686 = and_r(v538, v685);
													v687 = any(&v686);
													if v687 {
														'b126: {
															v690 = (cx.fp as u64).wrapping_add(43520);
															v693 = add64(splat64(v441 as u64), mul64(cat_w(v534, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v694 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
															v696 = (((v372 as u64)) as *const u32).read_unaligned();
															v697 = (((v374 as u64)) as *const u32).read_unaligned();
															v704 = bsl_r(v686, add_r(splat(v696 as u32), mul_r(add_r(splat(v240.wrapping_mul(v697).wrapping_add(0u32).wrapping_mul(6u32) as u32), v694), splat(128u32 as u32))), v258);
															v705 = (words1(v704)[first(&v686) & 7] as u32);
															id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v54, v705);
															core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
															i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v384, 4294967295u32);
															core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
															iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v686, v388);
															core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
															core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
															v713 = (cx.fp as u64).wrapping_add(45568);
															core::ptr::copy((v396 as u64) as *const u8, (v713 as u64) as *mut u8, 64);
															core::ptr::copy((v713 as u64) as *const u8, (v690 as u64) as *mut u8, 64);
															v716 = (cx.fp as u64).wrapping_add(47616);
															v717 = v679;
															v718 = and_r(v686, v717);
															v719 = bic_r(v686, v717);
															v720 = bsl_w(v718, splat64(v690 as u64), v259);
															v721 = any(&v719);
															if v721 {
																v724 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v719, v534), 4);
																v725 = add_r(v724, splat(1u32 as u32));
																core::ptr::copy((v53 as u64) as *const u8, (v370 as u64) as *mut u8, 104);
																v727 = (((v372 as u64)) as *const u32).read_unaligned();
																v728 = (((v374 as u64)) as *const u32).read_unaligned();
																v735 = bsl_r(v719, add_r(splat(v727 as u32), mul_r(add_r(splat(v240.wrapping_mul(v728).wrapping_add(0u32).wrapping_mul(6u32) as u32), v725), splat(128u32 as u32))), v260);
																v736 = (words1(v735)[first(&v719) & 7] as u32);
																id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v54, v736);
																core::ptr::copy((v386 as u64) as *const u8, (v384 as u64) as *mut u8, 88);
																i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v384, 4294967295u32);
																core::ptr::copy((v390 as u64) as *const u8, (v388 as u64) as *mut u8, 248);
																iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v719, v388);
																core::ptr::copy((v394 as u64) as *const u8, (v392 as u64) as *mut u8, 64);
																core::ptr::copy((v392 as u64) as *const u8, (v396 as u64) as *mut u8, 64);
																v744 = (cx.fp as u64).wrapping_add(49664);
																core::ptr::copy((v396 as u64) as *const u8, (v744 as u64) as *mut u8, 64);
																v746 = bsl_w(v719, splat64(v744 as u64), v720);
																(v749, v750) = (v746, v735);
																break 'b126;
															} else {
																(v749, v750) = (v720, v260);
																break 'b126;
															}
														}
														{ let f = l64(v749); core::ptr::copy(f[first(&v686) & 7] as *const u8, (v716 as u64) as *mut u8, 64); }
														v753 = (words1(cne_r(v534, splat(1u32 as u32)))[first(&v686) & 7] != 0);
														v754 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v690, v716, v753);
														v755 = ia89b205fa986b57c(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v686, v369, v369, false);
														if ((v754 < v755)) {
															core::ptr::copy((v690 as u64) as *const u8, (v401 as u64) as *mut u8, 64);
															core::ptr::copy((v716 as u64) as *const u8, (v403 as u64) as *mut u8, 64);
															v761 = bsl_r(v719, splat(18u32 as u32), bsl_r(v718, splat(0u32 as u32), v261));
															v762 = (words1(v761)[first(&v686) & 7] as u32);
															v763 = bsl_r(v686, splat(v762 as u32), splat(0u32 as u32));
															v765 = ceq_r(v534, splat(0u32 as u32));
															v766 = and_r(v686, v765);
															v767 = bic_r(v686, v765);
															v769 = bsl_r(v767, splat(1u32 as u32), bsl_r(v766, splat(0u32 as u32), v262));
															v770 = (words1(v769)[first(&v686) & 7] as u32);
															v771 = bsl_r(v686, splat(v770 as u32), splat(0u32 as u32));
															v772 = ld_u32((0u64.wrapping_add((v441 as u64))) as *const u8, ix_on(v686, v534), 4);
															v773 = bsl_r(v686, v772, splat(0u32 as u32));
															v774 = bsl_r(v718, splat(0u32 as u32), v263);
															v775 = ld_u32(base_on(&v719, 0u64.wrapping_add((v441 as u64))), ix_on(v719, v534), 4);
															v777 = bsl_r(v719, add_r(v775, splat(1u32 as u32)), v774);
															v778 = (words1(v777)[first(&v686) & 7] as u32);
															v779 = bsl_r(v686, splat(v778 as u32), splat(0u32 as u32));
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, v763, v771, v773, v779, v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v761, v769, v777);
															break 'b59;
														} else {
															(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v704, v749, v750, v261, v262, v263);
															break 'b59;
														}
													} else {
														(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v671, v258, v259, v260, v261, v262, v263);
														break 'b59;
													}
												} else {
													(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v538, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v464, v514, v515, v535, v536, v537, v257, v258, v259, v260, v261, v262, v263);
													break 'b59;
												}
											} else {
												(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
												break 'b59;
											}
										} else {
											(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
											break 'b59;
										}
									} else {
										(v484, v485, v486, v487, v488, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501) = (v239, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
										break 'b59;
									}
								}
								v502 = any(&v484);
								if v502 {
									(((a1.wrapping_add(((v265.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v485)[last(&v484)] as u32));
									(((a1.wrapping_add(((v265.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v486)[last(&v484)] as u32));
									v790 = v265.wrapping_add(8u32);
									v791 = (words1(v487)[first(&v484) & 7] as u32);
									v792 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v484, a1, v53, v790, v401, 0u32, v240, v791, 0u32, a2);
									v794 = ceq_r(v792, R([vdupq_n_u32(0); 1]));
									v795 = and_r(v484, v794);
									v796 = orr_r(v246, v795);
									v797 = bic_r(v484, v796);
									v798 = any(&v797);
									if v798 {
										'b100: {
											v801 = cne_r(v485, splat(0u32 as u32));
											v802 = v801;
											v803 = and_r(v797, v802);
											v804 = any(&v803);
											if v804 {
												v807 = v265.wrapping_add(72u32);
												v808 = (words1(v488)[first(&v803) & 7] as u32);
												v809 = i5c9d70eb2ab2fc5a(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v803, a1, v53, v807, v403, 0u32, v240, v808, 0u32, a2);
												v811 = bsl_r(v803, ceq_r(v809, R([vdupq_n_u32(0); 1])), v801);
												v814 = v811;
												break 'b100;
											} else {
												v814 = v801;
												break 'b100;
											}
										}
										v815 = v814;
										v816 = and_r(v797, v815);
										v817 = orr_r(v796, v816);
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v817, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									} else {
										(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v796, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
										break 'b49;
									}
								} else {
									(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v382, v414, v424, v425, v489, v490, v491, v492, v493, v494, v495, v496, v497, v498, v499, v500, v501);
									break 'b49;
								}
							} else {
								(v274, v275, v276, v277, v278, v279, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296) = (v246, v241, v242, v243, v244, v245, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263);
								break 'b49;
							}
						}
					}
					v297 = bic_r(v239, v274);
					v298 = any(&v297);
					if v298 {
						v819 = v240.wrapping_add(1u32);
						if v298 {
							if ((v819 < v62)) {
								(v239, v240, v241, v242, v243, v244, v245, v246, v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263) = (v297, v819, v275, v276, v277, v278, v279, v274, v280, v281, v282, v283, v284, v285, v286, v287, v288, v289, v290, v291, v292, v293, v294, v295, v296);
								continue 'l18;
							} else {
								v268 = v274;
								break 'b19;
							}
						} else {
							v268 = v274;
							break 'b19;
						}
					} else {
						v268 = v274;
						break 'b19;
					}
				}
			} else {
				v268 = v20;
				break 'b19;
			}
		}
		v269 = bic_r(v9, v268);
		v270 = any(&v269);
		if v270 {
			if v270 {
				if v76 {
					(v829, v830, v831, v832, v833, v834) = (v269, 0u32, splat(v19 as u32), v268, splat(v19 as u32), splat(v19 as u32));
					'l62: loop {
						'b86: {
							v836 = v153.wrapping_add(v830.wrapping_mul(200u32));
							v837 = v836.wrapping_add(8u32);
							v838 = (cx.fp as u64).wrapping_add(57344);
							if any(&v829) { core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104); }
							v840 = (cx.fp as u64).wrapping_add(57392);
							v841 = (((base_on(&v829, (v840 as u64)) as u64)) as *const u32).read_unaligned();
							v842 = 2u32.wrapping_mul(v830);
							v845 = v841.wrapping_add(v842.wrapping_add(0u32).wrapping_mul(128u32));
							v846 = bsl_r(v829, splat(v845 as u32), v831);
							v847 = v845;
							v848 = (cx.fp as u64).wrapping_add(67840);
							id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v847);
							v850 = (cx.fp as u64).wrapping_add(76288);
							if any(&v829) { core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88); }
							v852 = (cx.fp as u64).wrapping_add(59904);
							i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
							v854 = (cx.fp as u64).wrapping_add(88064);
							if any(&v829) { core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248); }
							v856 = (cx.fp as u64).wrapping_add(57856);
							iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
							v858 = (cx.fp as u64).wrapping_add(85504);
							if any(&v829) { core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64); }
							v860 = (cx.fp as u64).wrapping_add(70656);
							if any(&v829) { core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64); }
							v862 = (cx.fp as u64).wrapping_add(13312);
							if any(&v829) { core::ptr::copy((v860 as u64) as *const u8, (v862 as u64) as *mut u8, 64); }
							v864 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v837, v862, 1u32, v830, 0u32, 0u32, a2);
							if ((!v864)) {
								v871 = orr_r(v832, v829);
								(v875, v876, v877) = (v871, v833, v834);
								break 'b86;
							} else {
								v873 = any(&v829);
								if v873 {
									v881 = v836.wrapping_add(72u32);
									core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
									v883 = (((v840 as u64)) as *const u32).read_unaligned();
									v886 = v883.wrapping_add(v842.wrapping_add(1u32).wrapping_mul(128u32));
									v887 = bsl_r(v829, splat(v886 as u32), v833);
									v888 = v886;
									id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v888);
									core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
									i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
									core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
									iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
									core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
									core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
									v896 = (cx.fp as u64).wrapping_add(15360);
									core::ptr::copy((v860 as u64) as *const u8, (v896 as u64) as *mut u8, 64);
									v898 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v881, v896, 1u32, v830, 1u32, 0u32, a2);
									if ((!v898)) {
										v902 = orr_r(v832, v829);
										(v875, v876, v877) = (v902, v887, v834);
										break 'b86;
									} else {
										if v873 {
											v905 = v836.wrapping_add(136u32);
											v907 = v62.wrapping_add(v68).wrapping_add(v830);
											core::ptr::copy((v53 as u64) as *const u8, (v838 as u64) as *mut u8, 104);
											v909 = (cx.fp as u64).wrapping_add(57384);
											v910 = (((v909 as u64)) as *const u32).read_unaligned();
											v911 = (cx.fp as u64).wrapping_add(57440);
											v912 = (((v911 as u64)) as *const u32).read_unaligned();
											v918 = v910.wrapping_add(v907.wrapping_mul(v912).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
											v919 = bsl_r(v829, splat(v918 as u32), v834);
											v920 = v918;
											id84c47f1c32c1ca4(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v54, v920);
											core::ptr::copy((v850 as u64) as *const u8, (v848 as u64) as *mut u8, 88);
											i9b0607b326caf3c6(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v848, 4294967295u32);
											core::ptr::copy((v854 as u64) as *const u8, (v852 as u64) as *mut u8, 248);
											iaf64ce9651cb7e04(Cx { fp: cx.fp.wrapping_add(72704), ..cx }, v829, v852);
											core::ptr::copy((v858 as u64) as *const u8, (v856 as u64) as *mut u8, 64);
											core::ptr::copy((v856 as u64) as *const u8, (v860 as u64) as *mut u8, 64);
											v928 = (cx.fp as u64).wrapping_add(17408);
											core::ptr::copy((v860 as u64) as *const u8, (v928 as u64) as *mut u8, 64);
											v930 = i2b20f2c3f015a00b(Cx { fp: cx.fp.wrapping_add(57344), ..cx }, v829, a1, v53, v905, v928, 0u32, v907, 0u32, 0u32, a2);
											if ((!v930)) {
												v934 = orr_r(v832, v829);
												(v875, v876, v877) = (v934, v887, v919);
												break 'b86;
											} else {
												(v875, v876, v877) = (v832, v887, v919);
												break 'b86;
											}
										} else {
											(v875, v876, v877) = (v832, v887, v834);
											break 'b86;
										}
									}
								} else {
									(v875, v876, v877) = (v832, v833, v834);
									break 'b86;
								}
							}
						}
						v878 = bic_r(v829, v875);
						v879 = any(&v878);
						if v879 {
							v937 = v830.wrapping_add(1u32);
							if v879 {
								if ((v937 < v58)) {
									(v829, v830, v831, v832, v833, v834) = (v878, v937, v846, v875, v876, v877);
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

