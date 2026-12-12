//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `blk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84933b8803f657d7(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<4>;
	let mut v131: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<4>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<4>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<4>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<4>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<4>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<4>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<4>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<4>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<4>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<4>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<4>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<4>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<4>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<4>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<4>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v432: R<4>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<4>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<4>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v482: R<4>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<4>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v532: R<4>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<4>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<4>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<4>;
	let mut v574: u32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v582: R<4>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<4>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = ic5eb8dbbc324c151(cx, fp.wrapping_add(6656), v21, v48, a1);
		v93 = lda_u64_o(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<2, 4>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<2, 4>(v93)), R([vdupq_n_u32(0); 2])));
}

/// `merge_enc_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84b247fe680bd7d0(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: R<4>;
	let mut v54: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v102: R<4>;
	let mut v103: u64;
	let mut v104: u64;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(73728);
	ifda0216f638d56dc(cx, fp.wrapping_add(56832), v6, v49.wrapping_sub(v50));
	v53 = fla((fp as u64).wrapping_add(7936), 176);
	v54 = (l64(v53)[first(&v6) & 7] as u64);
	core::ptr::copy((v54 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v47) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v6, v97);
			v99 = bic_r(v6, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(19968), 216);
				v103 = (fp as u64).wrapping_add(19968);
				v104 = (fp as u64).wrapping_add(76800);
				i0e2e9fe770bd96dc(cx, fp.wrapping_add(56832), v99, v49, v64, v67, false, v103.wrapping_sub(v104));
				v108 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = v64.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v110);
				v112 = (fp as u64).wrapping_add(33792);
				v113 = (fp as u64).wrapping_add(59904);
				i7c01ab7a53887ba9(cx, fp.wrapping_add(56832), v99, v111, v108, v112.wrapping_sub(v113));
				v116 = (((v109 as u64)) as *const u32).read_unaligned();
				v117 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v116);
				v119 = (((v64.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v120 = if4efe24dd03617c6(cx, fp.wrapping_add(56832), v99, v49, v119);
				v121 = fla((fp as u64).wrapping_add(33792), 64);
				v122 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v99, 64);
				v124 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v126 = lda_u32_o(add64(v124, splat64(4u64 as u64)), v99);
				v127 = (fp as u64).wrapping_add(38144);
				v128 = (fp as u64).wrapping_add(70656);
				id078272466add6b3(cx, fp.wrapping_add(56832), v99, splat64(v120 as u64), v102, v126, v127.wrapping_sub(v128));
				v131 = fla((fp as u64).wrapping_add(38144), 104);
				v132 = fla((fp as u64).wrapping_add(44800), 360);
				v133 = (fp as u64).wrapping_add(44800);
				v134 = (fp as u64).wrapping_add(89088);
				i1735f9ef814ed48c(cx, fp.wrapping_add(56832), v99, v102, v121, splat64(v117 as u64), v131, v133.wrapping_sub(v134));
				ic7cc2c4f858f8fe5(cx, fp.wrapping_add(56832), v99, v132, v90);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `probe_open_within`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84b45719cea8cd43(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: bool;
	let mut v49: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v59: bool;
	let mut v56: u32;
	let mut v57: bool;
	let mut v68: bool;
	let mut v71: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v81: bool;
	let mut v84: bool;
	let mut v61: u32;
	let mut v65: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v88: bool;
	let mut v91: bool;
	let mut v94: bool;
	let mut v119: u8;
	let mut v120: u32;
	let mut v121: u32;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v243: u32;
	let mut v241: u32;
	let mut v98: u8;
	let mut v99: u32;
	let mut v101: u64;
	let mut v107: bool;
	let mut v110: bool;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v246: R<2>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v155: bool;
	let mut v250: u64;
	let mut v252: u32;
	let mut v253: bool;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v263: u32;
	let mut v265: bool;
	let mut v268: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: bool;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v270: u64;
	let mut v274: u16;
	let mut v275: u32;
	let mut v276: u32;
	let mut v278: bool;
	let mut v281: bool;
	let mut v189: R<2>;
	let mut v190: u32;
	let mut v191: R<4>;
	let mut v193: i64;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v206: bool;
	let mut v282: bool;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v305: bool;
	let mut v225: R<2>;
	let mut v226: u32;
	let mut v227: R<4>;
	let mut v229: i64;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v311: bool;
	let mut v314: bool;
	let mut v306: R<2>;
	let mut v334: R<2>;
	let mut v335: bool;
	let mut v332: bool;
	let mut v284: R<2>;
	let mut v285: u32;
	let mut v286: bool;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v287: u64;
	let mut v291: u16;
	let mut v292: u32;
	let mut v294: u64;
	let mut v301: bool;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v459: u32;
	let mut v346: i64;
	let mut v350: u32;
	let mut v351: u64;
	let mut v352: u32;
	let mut v355: i64;
	let mut v358: i32;
	let mut v366: u64;
	let mut v370: u32;
	let mut v318: u32;
	let mut v373: u64;
	let mut v374: u32;
	let mut v375: u64;
	let mut v376: u32;
	let mut v377: u32;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v321: bool;
	let mut v382: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: bool;
	let mut v394: R<2>;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: R<2>;
	let mut v403: R<2>;
	let mut v404: u32;
	let mut v405: R<4>;
	let mut v407: i64;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: bool;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: bool;
	let mut v435: R<2>;
	let mut v437: u64;
	let mut v439: u32;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: u32;
	let mut v446: R<4>;
	let mut v448: i64;
	let mut v450: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v424: bool;
	let mut v425: R<2>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v38 = false;
		v40 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v44 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v48 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v49 = (((a1 as u64)) as *const u64).read_unaligned();
		v50 = a0.wrapping_add(360u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		if ((v51 == 4294967295u32)) {
			v59 = false;
			break 'b3;
		} else {
			'b6: {
				v56 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v57 = (0u32 < v56);
				if v57 {
					v68 = (0u32 < v40);
					v71 = v68;
					break 'b6;
				} else {
					v71 = v57;
					break 'b6;
				}
			}
			'b9: {
				if v71 {
					v74 = (((v42.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v75 = (v74 as u32);
					v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v81 = (v75 == ((((v77.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v84 = v81;
					break 'b9;
				} else {
					v84 = v71;
					break 'b9;
				}
			}
			'b13: {
				if v84 {
					v61 = 0u32;
					'l12: loop {
						v62 = v61.wrapping_add(1u32);
						v63 = any(&v10);
						if v63 {
							'b23: {
								v88 = (v62 < v56);
								if v88 {
									v91 = (v62 < v40);
									v94 = v91;
									break 'b23;
								} else {
									v94 = v88;
									break 'b23;
								}
							}
							'b32: {
								if v94 {
									v98 = (((v42.wrapping_add(((v62 as u64))) as u64)) as *const u8).read_unaligned();
									v99 = (v98 as u32);
									v101 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v107 = (v99 == ((((v101.wrapping_shr(((4u32.wrapping_mul(v62) as u64)) as u32) as u32)) & 15u32)));
									v110 = v107;
									break 'b32;
								} else {
									v110 = v94;
									break 'b32;
								}
							}
							if v110 {
								v61 = v62;
								continue 'l12;
							} else {
								v65 = v62;
								break 'b13;
							}
						} else {
							v65 = v62;
							break 'b13;
						}
					}
				} else {
					v65 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v65 == v56)) {
					if ((v56 < v40)) {
						v119 = (((v42.wrapping_add(((v56 as u64))) as u64)) as *const u8).read_unaligned();
						v120 = (v119 as u32);
						v121 = (((v50 as u64)) as *const u32).read_unaligned();
						if ((v120 == v121)) {
							(v128, v129, v130) = (v10, splat(v44 as u32), splat(v46 as u32));
							'l30: loop {
								'b41: {
									v131 = any(&v128);
									if v131 {
										v134 = clt_r(v129, v130);
										v135 = and_r(v128, v134);
										v136 = any(&v135);
										if v136 {
											v141 = add_r(v129, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v130, v129).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
											v142 = i10016b5923642eab(cx, fp.wrapping_add(6144), v135, a0, a1, v141, splat(v56 as u32));
											v144 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v142.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
											v145 = and_r(v135, v144);
											v146 = bic_r(v135, v144);
											v148 = bsl_r(v145, add_r(v141, splat(1u32 as u32)), v129);
											v149 = bsl_r(v146, v141, v130);
											(v128, v129, v130) = (v135, v148, v149);
											continue 'l30;
										} else {
											(v152, v153, v154) = (v10, v129, splat(v46 as u32));
											break 'b41;
										}
									} else {
										(v152, v153, v154) = (v10, v129, splat(v46 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v155 = any(&v152);
										if v155 {
											v158 = clt_r(v153, v154);
											v159 = and_r(v152, v158);
											v160 = any(&v159);
											if v160 {
												v165 = add_r(v153, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v154, v153).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
												v166 = i10016b5923642eab(cx, fp.wrapping_add(6144), v159, a0, a1, v165, splat(v56 as u32));
												v168 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v166.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
												v169 = and_r(v159, v168);
												v170 = bic_r(v159, v168);
												v172 = bsl_r(v169, add_r(v165, splat(1u32 as u32)), v153);
												v173 = bsl_r(v170, v165, v154);
												(v152, v153, v154) = (v159, v172, v173);
												continue 'l41;
											} else {
												(v176, v177, v178) = (v10, v129, v153);
												break 'b50;
											}
										} else {
											(v176, v177, v178) = (v10, v129, v153);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v179 = any(&v176);
											if v179 {
												v182 = clt_r(v177, v178);
												v183 = and_r(v176, v182);
												v184 = any(&v183);
												if v184 {
													v189 = add_r(v177, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v178, v177).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v190 = (((v50 as u64)) as *const u32).read_unaligned();
													v191 = i6e1cbdd366889afe(cx, fp.wrapping_add(6144), v183, a1, v189, splat(v190 as u32));
													v193 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v195 = lt64s(v191, splat64(v193 as u64));
													v196 = and_r(v183, v195);
													v197 = bic_r(v183, v195);
													v199 = bsl_r(v196, add_r(v189, splat(1u32 as u32)), v177);
													v200 = bsl_r(v197, v189, v178);
													(v176, v177, v178) = (v183, v199, v200);
													continue 'l50;
												} else {
													(v203, v204, v205) = (v10, v177, v153);
													break 'b58;
												}
											} else {
												(v203, v204, v205) = (v10, v177, v153);
												break 'b58;
											}
										}
										'l58: loop {
											'b66: {
												v206 = any(&v203);
												if v206 {
													v218 = clt_r(v204, v205);
													v219 = and_r(v203, v218);
													v220 = any(&v219);
													if v220 {
														v225 = add_r(v204, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v205, v204).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v226 = (((v50 as u64)) as *const u32).read_unaligned();
														v227 = i6e1cbdd366889afe(cx, fp.wrapping_add(6144), v219, a1, v225, splat(v226 as u32));
														v229 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v231 = ge64s(splat64(v229 as u64), v227);
														v232 = and_r(v219, v231);
														v233 = bic_r(v219, v231);
														v235 = bsl_r(v232, add_r(v225, splat(1u32 as u32)), v204);
														v236 = bsl_r(v233, v225, v205);
														(v203, v204, v205) = (v219, v235, v236);
														continue 'l58;
													} else {
														break 'b66;
													}
												} else {
													break 'b66;
												}
											}
											(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
											(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v56);
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v177)[last(&v10)] as u32));
											(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v204)[last(&v10)] as u32));
											v59 = true;
											break 'b3;
										}
									}
								}
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				} else {
					break 'b22;
				}
			}
			'b31: {
				if v48 {
					v243 = 0u32;
					break 'b31;
				} else {
					v241 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v243 = v241;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v243)) {
					(v246, v247, v248, v249) = (v10, 0u32, v16, v38);
					'l42: loop {
						'b51: {
							v250 = i1e69263c0adb85d7(cx, fp.wrapping_add(6144), v246, a1, v247);
							v252 = (((base_on(&v246, (v250.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v253 = (v252 == 2u32);
							if v253 {
								v263 = (((base_on(&v246, (v250.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v265 = if any(&v246) { ((v263 > v56)) } else { v253 };
								v268 = v265;
								break 'b51;
							} else {
								v268 = v253;
								break 'b51;
							}
						}
						'b59: {
							if v268 {
								v270 = v250.wrapping_add(8u64);
								v274 = (((base_on(&v246, (v270.wrapping_add(((2u32.wrapping_mul(v56) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v275 = (v274 as u32);
								v276 = (((base_on(&v246, (v50 as u64)) as u64)) as *const u32).read_unaligned();
								v278 = if any(&v246) { ((v275 == v276)) } else { v268 };
								v281 = v278;
								break 'b59;
							} else {
								v281 = v268;
								break 'b59;
							}
						}
						'b69: {
							v282 = any(&v246);
							if v282 {
								'b70: {
									if v57 {
										v311 = if any(&v246) { v281 } else { v57 };
										v314 = v311;
										break 'b70;
									} else {
										v314 = v57;
										break 'b70;
									}
								}
								if v314 {
									(v284, v285, v286) = (v246, 0u32, v281);
									'l78: loop {
										v287 = v250.wrapping_add(8u64);
										v291 = (((base_on(&v284, (v287.wrapping_add(((2u32.wrapping_mul(v285) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v292 = (v291 as u32);
										v294 = (((base_on(&v284, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v301 = if any(&v284) { ((v292 == ((((v294.wrapping_shr(((4u32.wrapping_mul(v285) as u64)) as u32) as u32)) & 15u32)))) } else { v286 };
										v302 = bic_r(v284, v248);
										v303 = any(&v302);
										if v303 {
											v318 = v285.wrapping_add(1u32);
											if v303 {
												'b97: {
													v321 = (v318 < v56);
													if v321 {
														v324 = if any(&v302) { v301 } else { v321 };
														v327 = v324;
														break 'b97;
													} else {
														v327 = v321;
														break 'b97;
													}
												}
												if v327 {
													(v284, v285, v286) = (v302, v318, v301);
													continue 'l78;
												} else {
													v305 = v301;
													break 'b69;
												}
											} else {
												v305 = v301;
												break 'b69;
											}
										} else {
											v305 = v301;
											break 'b69;
										}
									}
								} else {
									v305 = v281;
									break 'b69;
								}
							} else {
								v305 = v281;
								break 'b69;
							}
						}
						'b75: {
							v306 = bic_r(v246, v248);
							if ((!v305)) {
								(v334, v335) = (v248, v249);
								break 'b75;
							} else {
								v332 = any(&v306);
								if v332 {
									'b87: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v56 != 0u32)) {
											i9365d35c17e8f036(cx, fp.wrapping_add(6144), v306, a0, v250);
											break 'b87;
										} else {
											v346 = (v250 as i64);
											v350 = (v346.wrapping_sub(((v49 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v351 = a0.wrapping_add(340u64);
											v352 = v350.wrapping_add(40u32);
											v355 = (((v352 & ((!3u32)))) as i64);
											v358 = (((v49.wrapping_add(((v352 as u64))) as u64)) as *const i32).read_unaligned();
											(((v351 as u64)) as *mut u32).write_unaligned(((v355.wrapping_add((((v358 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v366 = a0.wrapping_add(332u64);
											v370 = (((v49.wrapping_add(((v352.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v366 as u64)) as *mut u32).write_unaligned(v370);
											break 'b87;
										}
									}
									v373 = a0.wrapping_add(328u64);
									v374 = (((v373 as u64)) as *const u32).read_unaligned();
									v375 = a0.wrapping_add(332u64);
									v376 = (((v375 as u64)) as *const u32).read_unaligned();
									v377 = (((v375 as u64)) as *const u32).read_unaligned();
									(v379, v380, v381) = (v306, splat(v374 as u32), splat(v376 as u32));
									'l92: loop {
										'b100: {
											v382 = any(&v379);
											if v382 {
												v387 = clt_r(v380, v381);
												v388 = and_r(v379, v387);
												v389 = any(&v388);
												if v389 {
													v394 = add_r(v380, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v381, v380).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
													v396 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v398 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v400 = add_r(splat(v398 as u32), mul_r(splat(4u32 as u32), v394));
													v403 = ld_u32((0u64.wrapping_add((v396 as u64))) as *const u8, ix_on(v388, v400), 1);
													v404 = (((v50 as u64)) as *const u32).read_unaligned();
													v405 = icbf6ec1c7d2d8e2e(cx, fp.wrapping_add(6144), v388, a1, v403, v404);
													v407 = (((a0.wrapping_add(368u64) as u64)) as *const i64).read_unaligned();
													v409 = lt64s(v405, splat64(v407 as u64));
													v410 = and_r(v388, v409);
													v411 = bic_r(v388, v409);
													v413 = bsl_r(v410, add_r(v394, splat(1u32 as u32)), v380);
													v414 = bsl_r(v411, v394, v381);
													v415 = bic_r(v388, v248);
													(v379, v380, v381) = (v415, v413, v414);
													continue 'l92;
												} else {
													break 'b100;
												}
											} else {
												break 'b100;
											}
										}
										(((v373 as u64)) as *mut u32).write_unaligned((words2(v380)[last(&v306)] as u32));
										(v418, v419, v420) = (v306, v380, splat(v377 as u32));
										'l103: loop {
											'b108: {
												v421 = any(&v418);
												if v421 {
													v428 = clt_r(v419, v420);
													v429 = and_r(v418, v428);
													v430 = any(&v429);
													if v430 {
														v435 = add_r(v419, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v420, v419).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
														v437 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
														v439 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
														v441 = add_r(splat(v439 as u32), mul_r(splat(4u32 as u32), v435));
														v444 = ld_u32((0u64.wrapping_add((v437 as u64))) as *const u8, ix_on(v429, v441), 1);
														v445 = (((v50 as u64)) as *const u32).read_unaligned();
														v446 = icbf6ec1c7d2d8e2e(cx, fp.wrapping_add(6144), v429, a1, v444, v445);
														v448 = (((a0.wrapping_add(376u64) as u64)) as *const i64).read_unaligned();
														v450 = ge64s(splat64(v448 as u64), v446);
														v451 = and_r(v429, v450);
														v452 = bic_r(v429, v450);
														v454 = bsl_r(v451, add_r(v435, splat(1u32 as u32)), v419);
														v455 = bsl_r(v452, v435, v420);
														v456 = bic_r(v429, v248);
														(v418, v419, v420) = (v456, v454, v455);
														continue 'l103;
													} else {
														break 'b108;
													}
												} else {
													break 'b108;
												}
											}
											(((v375 as u64)) as *mut u32).write_unaligned((words2(v419)[last(&v306)] as u32));
											v424 = if any(&v306) { true } else { v249 };
											v425 = orr_r(v248, v306);
											(v334, v335) = (v425, v424);
											break 'b75;
										}
									}
								} else {
									(v334, v335) = (v248, v249);
									break 'b75;
								}
							}
						}
						v336 = bic_r(v246, v334);
						v337 = any(&v336);
						if v337 {
							v459 = v247.wrapping_add(1u32);
							if v337 {
								if ((v459 < v243)) {
									(v246, v247, v248, v249) = (v336, v459, v334, v335);
									continue 'l42;
								} else {
									(v255, v256) = (v334, v335);
									break 'b43;
								}
							} else {
								(v255, v256) = (v334, v335);
								break 'b43;
							}
						} else {
							(v255, v256) = (v334, v335);
							break 'b43;
						}
					}
				} else {
					(v255, v256) = (v16, v38);
					break 'b43;
				}
			}
			v257 = bic_r(v10, v255);
			v258 = if any(&v257) { false } else { v256 };
			v59 = v258;
			break 'b3;
		}
	}
	return v59;
}

/// `plan_order_patterns_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i852cd7f751502d5f(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v18: R<2>;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v132: u32;
	let mut v143: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v151: u64;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u32;
	let mut v134: u32;
	let mut v187: R<2>;
	let mut v168: u32;
	let mut v176: R<2>;
	let mut v177: u32;
	let mut v178: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v184: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v234: u32;
	let mut v236: u32;
	let mut v196: R<2>;
	let mut v201: bool;
	let mut v263: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v204: u32;
	let mut v209: u32;
	let mut v213: u32;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v239: R<2>;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v220: u32;
	let mut v242: u32;
	let mut v248: u32;
	let mut v254: u32;
	let mut v260: u32;
	let mut v278: u32;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v285: bool;
	let mut v407: u32;
	let mut v289: R<2>;
	let mut v290: u32;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v298: bool;
	let mut v294: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: bool;
	let mut v311: u32;
	let mut v314: u32;
	let mut v399: R<2>;
	let mut v404: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v327: u32;
	let mut v328: u32;
	let mut v330: u32;
	let mut v390: u32;
	let mut v333: R<2>;
	let mut v334: u32;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v341: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v348: u64;
	let mut v353: R<4>;
	let mut v355: R<2>;
	let mut v358: R<2>;
	let mut v359: R<4>;
	let mut v372: u64;
	let mut v377: R<4>;
	let mut v379: R<2>;
	let mut v382: R<4>;
	let mut v383: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v384: u64;
	let mut v385: u32;
	let mut v386: R<2>;
	let mut v388: R<2>;
	let mut v363: u32;
	v18 = k;
	v64 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(44032);
	ifda0216f638d56dc(cx, fp.wrapping_add(27136), v18, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v18) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = ic2c17aa8155b9af3(cx, fp.wrapping_add(27136), v18, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = ib9bd12cf59c960a7(cx, fp.wrapping_add(27136), v18, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v64) as u64)).wrapping_mul(4u64)));
			v87 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v18, v111);
			v113 = bic_r(v18, v112);
			v114 = any(&v113);
			if v114 {
				'b14: {
					v117 = (((v81.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v118 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v113, v66, v117);
					v120 = (((v81.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v121 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v113, v66, v120);
					v123 = (((v81.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v124 = if4efe24dd03617c6(cx, fp.wrapping_add(27136), v113, v66, v123);
					ie3aa8fcadad06ebf(cx, fp.wrapping_add(27136), v113, v118, v121);
					v127 = (((v118.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v118.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v129)) {
							v132 = 0u32;
							'l15: loop {
								v134 = v127.wrapping_add(8u32.wrapping_mul(v132));
								(((v118.wrapping_add(((v134 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								(((v118.wrapping_add(((v134.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
								if v114 {
									v168 = v132.wrapping_add(1u32);
									if v114 {
										if ((v168 < v129)) {
											v132 = v168;
											continue 'l15;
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
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				'b22: {
					v143 = (fp as u64).wrapping_add(21248);
					(((v143 as u64)) as *mut u64).write_unaligned(v118);
					v145 = (fp as u64).wrapping_add(21256);
					(((v145 as u64)) as *mut u32).write_unaligned(0u32);
					v147 = (fp as u64).wrapping_add(21260);
					(((v147 as u64)) as *mut u32).write_unaligned(0u32);
					v149 = (fp as u64).wrapping_add(21264);
					(((v149 as u64)) as *mut u32).write_unaligned(0u32);
					v151 = (fp as u64).wrapping_add(21268);
					(((v151 as u64)) as *mut u32).write_unaligned(0u32);
					v153 = v118.wrapping_add(508u64);
					v155 = (((v118.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
					v156 = i8fba9dbeeecdfbf6(cx, fp.wrapping_add(27136), v113, v118, v155, false, v143);
					(((v153 as u64)) as *mut u32).write_unaligned((words2(v156)[last(&v113)] as u32));
					v158 = v118.wrapping_add(528u64);
					v159 = (((v158 as u64)) as *const u32).read_unaligned();
					v160 = v118.wrapping_add(484u64);
					v161 = (((v160 as u64)) as *const u32).read_unaligned();
					if v114 {
						if ((0u32 < v161)) {
							(v176, v177, v178) = (v113, 0u32, splat(v159 as u32));
							'l25: loop {
								'b34: {
									v184 = (((base_on(&v176, (v121.wrapping_add(((336u32.wrapping_add(4488u32.wrapping_mul(v177)).wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v184 == 0u32)) {
										v196 = v178;
										break 'b34;
									} else {
										v201 = any(&v176);
										if v201 {
											v204 = (((v118.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
											v209 = (((v118.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v177)) as u64))) as u64)) as *const u32).read_unaligned();
											v213 = (((v118.wrapping_add(((v209.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
											v215 = cgt_r(splat(v213 as u32), v178);
											v216 = and_r(v176, v215);
											v217 = bsl_r(v216, splat(v213 as u32), v178);
											v196 = v217;
											break 'b34;
										} else {
											v196 = v178;
											break 'b34;
										}
									}
								}
								v197 = bic_r(v176, v112);
								v198 = any(&v197);
								if v198 {
									v220 = v177.wrapping_add(1u32);
									if v198 {
										if ((v220 < v161)) {
											(v176, v177, v178) = (v197, v220, v196);
											continue 'l25;
										} else {
											v187 = v196;
											break 'b22;
										}
									} else {
										v187 = v196;
										break 'b22;
									}
								} else {
									v187 = v196;
									break 'b22;
								}
							}
						} else {
							v187 = splat(v159 as u32);
							break 'b22;
						}
					} else {
						v187 = splat(v159 as u32);
						break 'b22;
					}
				}
				v188 = bic_r(v113, v112);
				v189 = any(&v188);
				if v189 {
					'b39: {
						(((v158 as u64)) as *mut u32).write_unaligned((words2(v187)[last(&v188)] as u32));
						v229 = (((v160 as u64)) as *const u32).read_unaligned();
						v231 = 336u32.wrapping_add(4488u32.wrapping_mul(v229));
						v232 = (((v160 as u64)) as *const u32).read_unaligned();
						v234 = v231.wrapping_add(4u32.wrapping_mul(v232));
						v236 = (((v124.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if v189 {
							if ((0u32 < v236)) {
								(v239, v240, v241) = (v188, 0u32, splat(0u32 as u32));
								'l42: loop {
									'b51: {
										v242 = 8u32.wrapping_mul(v240);
										v248 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v254 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(3u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v260 = (((base_on(&v239, (v124.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v242.wrapping_add(2u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v254 != 4294967295u32)) {
											v278 = v254;
											break 'b51;
										} else {
											v278 = v260;
											break 'b51;
										}
									}
									'b54: {
										if ((v248 == 0u32)) {
											v272 = v241;
											break 'b54;
										} else {
											if ((v278 == 4294967295u32)) {
												v272 = v241;
												break 'b54;
											} else {
												v285 = any(&v239);
												if v285 {
													(v289, v290, v291) = (v239, 0u32, splat(if false { u32::MAX } else { 0 }));
													'l63: loop {
														'b70: {
															v292 = any(&v289);
															if v292 {
																'b71: {
																	v298 = (v290 < v129);
																	if v298 {
																		v302 = bsl_r(v289, ceq_r(v291, R([vdupq_n_u32(0); 2])), splat(if v298 { u32::MAX } else { 0 }));
																		v305 = v302;
																		break 'b71;
																	} else {
																		v305 = splat(if v298 { u32::MAX } else { 0 });
																		break 'b71;
																	}
																}
																v306 = v305;
																v307 = and_r(v289, v306);
																v308 = any(&v307);
																if v308 {
																	'b80: {
																		v311 = v127.wrapping_add(8u32.wrapping_mul(v290));
																		v314 = (((v118.wrapping_add(((v311 as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v314 != v248)) {
																			v320 = v291;
																			break 'b80;
																		} else {
																			if v308 {
																				'b88: {
																					v327 = (((v118.wrapping_add(((v311.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v328 = v327.wrapping_shr(16u32 as u32);
																					v330 = (v327.wrapping_shr(8u32 as u32) & 255u32);
																					if v308 {
																						(v333, v334, v335, v336) = (v307, 0u32, splat(0u32 as u32), splat64(0u64 as u64));
																						'l87: loop {
																							'b93: {
																								if ((((v328.wrapping_shr(v334 as u32) & 1u32)) != 0u32)) {
																									v348 = (v334 as u64);
																									v353 = bsl_w(v333, orr_r(v336, shlv64(splat64(v348 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v335), R([vdupq_n_u32(0); 2]))), splat(63)))), v336);
																									v355 = bsl_r(v333, add_r(v335, splat(1u32 as u32)), v335);
																									(v358, v359) = (v355, v353);
																									break 'b93;
																								} else {
																									(v358, v359) = (v335, v336);
																									break 'b93;
																								}
																							}
																							v360 = bic_r(v333, v112);
																							v361 = any(&v360);
																							if v361 {
																								v363 = v334.wrapping_add(1u32);
																								if v361 {
																									if ((v363 < 16u32)) {
																										(v333, v334, v335, v336) = (v360, v363, v358, v359);
																										continue 'l87;
																									} else {
																										(v341, v342) = (v358, v359);
																										break 'b88;
																									}
																								} else {
																									(v341, v342) = (v358, v359);
																									break 'b88;
																								}
																							} else {
																								(v341, v342) = (v358, v359);
																								break 'b88;
																							}
																						}
																					} else {
																						(v341, v342) = (splat(0u32 as u32), splat64(0u64 as u64));
																						break 'b88;
																					}
																				}
																				'b94: {
																					v343 = bic_r(v307, v112);
																					if ((v330 != 0u32)) {
																						v372 = (v330.wrapping_sub(1u32) as u64);
																						v377 = bsl_w(v343, orr_r(v342, shlv64(splat64(v372 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v341), R([vdupq_n_u32(0); 2]))), splat(63)))), v342);
																						v379 = bsl_r(v343, add_r(v341, splat(1u32 as u32)), v341);
																						(v382, v383) = (v377, v379);
																						break 'b94;
																					} else {
																						(v382, v383) = (v342, v341);
																						break 'b94;
																					}
																				}
																				v384 = (l64(v382)[first(&v343) & 7] as u64);
																				v385 = (words2(v383)[first(&v343) & 7] as u32);
																				v386 = i1ffe663f6c22ffe1(cx, fp.wrapping_add(27136), v343, v66, v278, v384, v385);
																				v388 = bsl_r(v343, ceq_r(v386, R([vdupq_n_u32(0); 2])), v291);
																				v320 = v388;
																				break 'b80;
																			} else {
																				v320 = v291;
																				break 'b80;
																			}
																		}
																	}
																	v321 = bic_r(v307, v112);
																	v322 = any(&v321);
																	if v322 {
																		v390 = v290.wrapping_add(1u32);
																		(v289, v290, v291) = (v321, v390, v320);
																		continue 'l63;
																	} else {
																		v294 = v320;
																		break 'b70;
																	}
																} else {
																	v294 = v291;
																	break 'b70;
																}
															} else {
																v294 = v291;
																break 'b70;
															}
														}
														v295 = bic_r(v239, v112);
														v296 = any(&v295);
														if v296 {
															v393 = v294;
															v394 = and_r(v295, v393);
															v395 = any(&v394);
															if v395 {
																v399 = add_r(splat(v234 as u32), mul_r(splat(4u32 as u32), v241));
																{ let i = words2(v399); stj_u32(v394, splat(v248 as u32), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v404 = bsl_r(v394, add_r(v241, splat(1u32 as u32)), v241);
																v272 = v404;
																break 'b54;
															} else {
																v272 = v241;
																break 'b54;
															}
														} else {
															v272 = v241;
															break 'b54;
														}
													}
												} else {
													v272 = v241;
													break 'b54;
												}
											}
										}
									}
									v273 = bic_r(v239, v112);
									v274 = any(&v273);
									if v274 {
										v407 = v240.wrapping_add(1u32);
										if v274 {
											if ((v407 < v236)) {
												(v239, v240, v241) = (v273, v407, v272);
												continue 'l42;
											} else {
												v263 = v272;
												break 'b39;
											}
										} else {
											v263 = v272;
											break 'b39;
										}
									} else {
										v263 = v272;
										break 'b39;
									}
								}
							} else {
								v263 = splat(0u32 as u32);
								break 'b39;
							}
						} else {
							v263 = splat(0u32 as u32);
							break 'b39;
						}
					}
					v264 = bic_r(v188, v112);
					v265 = any(&v264);
					if v265 {
						(((v121.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned((words2(v263)[last(&v264)] as u32));
						return ;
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

/// `own_alive`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8564469d0db1df6e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v18: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v20: i32;
	let mut v21: bool;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v18 = true;
			break 'b3;
		} else {
			v15 = a1.wrapping_sub(v10);
			v16 = ib8f2f14866da8b8e(cx, fp.wrapping_add(3584), v1, v11, v15);
			if v16 {
				v20 = i951f8936caa68913(cx, fp.wrapping_add(3584), v1, v11, v15);
				v21 = (v20 > (0i64 as i32));
				v18 = v21;
				break 'b3;
			} else {
				v18 = v16;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `px_insert`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i85c709c43e848373(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<4>, a4: R<2>) {
	let mut v0: R<2>;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v21: u32;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v78: R<2>;
	let mut v87: u32;
	v0 = k;
	v15 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = lda_u32_o(add64(a0, cat_w(v15, R([vdupq_n_u32(0); 2]))), v0);
	(v20, v21) = (v0, 0u32);
	'l1: loop {
		v22 = any(&v20);
		if v22 {
			v25 = clt_r(splat(v21 as u32), v18);
			v26 = and_r(v20, v25);
			v27 = any(&v26);
			if v27 {
				'b8: {
					v30 = add_r(v15, splat(4u32 as u32));
					v31 = 5u32.wrapping_mul(v21);
					v37 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 2]))), v26);
					v39 = cne_r(v37, a2);
					v40 = and_r(v26, v39);
					v41 = bic_r(v26, v40);
					v42 = any(&v41);
					if v42 {
						v50 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v56 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v62 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						v63 = i9b92e8c9f1148d6d(cx, fp.wrapping_add(3584), v41, a3, a4, a2, v50);
						v70 = add64(a0, cat_w(add_r(v62, mul_r(splat(4u32 as u32), and_r(and_r(v63, sub_r(v56, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 2])));
						v72 = { let mut b = bits(&v41); let mut o = [0; 8]; if b != 0 { let a = l64(v70); let xs = words2(add_r(a4, splat(1u32 as u32)));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
						v78 = lda_u32(add64(a0, cat_w(add_r(v30, splat(4u32.wrapping_mul(v31.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 2]))), v41);
						sta_u32(add64(a0, cat_w(add_r(v78, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v41, v72);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				if v27 {
					v87 = v21.wrapping_add(1u32);
					(v20, v21) = (v26, v87);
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

/// `wv_held_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i863921721ea9f20c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v30: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((fp as u64).wrapping_add(6656), 384);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((fp as u64).wrapping_add(18944), 384);
			v29 = (fp as u64).wrapping_add(18944);
			v30 = (fp as u64).wrapping_add(63488);
			i4566f0998bff297d(cx, fp.wrapping_add(31744), v15, a0, a4, a1, v27, a3, v29.wrapping_sub(v30));
			cpyb((fp as u64).wrapping_add(6656), (fp as u64).wrapping_add(18944), &v15, 384);
			v34 = ib12153af08d061e4(cx, fp.wrapping_add(31744), v15, v18);
			v35 = bsl_r(v15, v34, splat(4294967295u32 as u32));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v38;
}

/// `wv_run_bound`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i863a61972144b1c6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: bool;
	let mut v27: bool;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: bool;
	let mut v34: bool;
	let mut v46: R<2>;
	let mut v37: R<4>;
	let mut v96: u64;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v69: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v70: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	'b3: {
		v0 = k;
		v14 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v15 = a0.wrapping_add(200u64);
		v16 = (fp as u64).wrapping_add(12288);
		core::ptr::copy((v15 as u64) as *const u8, (v16 as u64) as *mut u8, 56);
		v18 = (fp as u64).wrapping_add(12340);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = (v19 == 2u32);
		if v20 {
			v22 = (fp as u64).wrapping_add(12332);
			v23 = (((v22 as u64)) as *const u32).read_unaligned();
			v24 = (v23 == 1u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v20;
			break 'b3;
		}
	}
	'b6: {
		if v27 {
			v29 = (fp as u64).wrapping_add(12328);
			v30 = (((v29 as u64)) as *const u32).read_unaligned();
			v31 = (v30 != 0u32);
			v34 = v31;
			break 'b6;
		} else {
			v34 = v27;
			break 'b6;
		}
	}
	'b9: {
		if v34 {
			v46 = splat(0u32 as u32);
			break 'b9;
		} else {
			v37 = fla((fp as u64).wrapping_add(10240), 4);
			v96 = (fp as u64).wrapping_add(10240);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v39 = i95d9b9b35b809060(cx, fp.wrapping_add(12288), v0, splat64(a0 as u64), a1, a2, a3, v96);
			v41 = ceq_r(v39, splat(4294967295u32 as u32));
			v42 = and_r(v0, v41);
			v43 = bic_r(v0, v42);
			v44 = any(&v43);
			if v44 {
				v48 = (fp as u64).wrapping_add(17920);
				core::ptr::copy((v15 as u64) as *const u8, (v48 as u64) as *mut u8, 56);
				v50 = (((v48 as u64)) as *const u64).read_unaligned();
				v51 = (fp as u64).wrapping_add(17952);
				v52 = (((v51 as u64)) as *const u32).read_unaligned();
				v53 = add_r(splat(v52 as u32), a3);
				v57 = ldg_u32_o((0u64.wrapping_add((v50 as u64))) as *const u8, ix_on(v43, v53), 4);
				v58 = i84933b8803f657d7(cx, fp.wrapping_add(20480), v43, a0, v57);
				v61 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v43, v39), 1);
				(v64, v65, v66) = (v43, v61, splat(0u32 as u32));
				'l12: loop {
					'b17: {
						v67 = any(&v64);
						if v67 {
							v73 = cne_r(v65, splat(0u32 as u32));
							v74 = and_r(v64, v73);
							v75 = any(&v74);
							if v75 {
								v78 = sub_r(v65, splat(1u32 as u32));
								v79 = ib1b34d3358c0d55d(cx, fp.wrapping_add(12288), v74, splat64(a0 as u64), a1, a2, v58, v78);
								v80 = v79;
								v81 = and_r(v74, v80);
								v83 = bsl_r(v81, add_r(v66, splat(1u32 as u32)), v66);
								v84 = bic_r(v74, v42);
								v85 = any(&v84);
								if v85 {
									v88 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v90 = add_r(v88, mul_r(splat(4u32 as u32), v78));
									v93 = ld_u32((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v84, v90), 1);
									(v64, v65, v66) = (v84, v93, v83);
									continue 'l12;
								} else {
									v69 = v83;
									break 'b17;
								}
							} else {
								v69 = v66;
								break 'b17;
							}
						} else {
							v69 = v66;
							break 'b17;
						}
					}
					v70 = bsl_r(v43, v69, splat(0u32 as u32));
					v46 = v70;
					break 'b9;
				}
			} else {
				v46 = splat(0u32 as u32);
				break 'b9;
			}
		}
	}
	return v46;
}

/// `wv_wave`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i863c968f1e7abd2e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: u32;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	v1 = k;
	v7 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v9 = add_r(splat(v7 as u32), mul_r(splat(4u32 as u32), a1));
	v12 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(v12, splat(20u32 as u32));
	v16 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	return v16;
}

/// `wn_vadd`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8653efb6210fb514(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v12: R<4>;
	let mut v25: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	v2 = k;
	v12 = fla((fp as u64).wrapping_add(1792), 4);
	v25 = (fp as u64).wrapping_add(1792);
	v13 = if9936d46048b82e8(cx, fp.wrapping_add(7168), v2, a0, splat64(a1 as u64), a2, a4, true, a5, v25);
	v14 = ib0b8aef7544e1f94(cx, fp.wrapping_add(7168), v2, a0, 1u32, a3, v25, v13);
	v15 = add_r(v14, splat(8u32 as u32));
	v17 = lda_u32_o(add64(a0, splat64(384u64 as u64)), v2);
	sta_u32_o(add64(a0, cat_w(add_r(v15, mul_r(splat(8u32 as u32), add_r(v17, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2, a6);
	return ;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86823ad69596f870(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v37: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v66: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v167: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v168: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v190: R<2>;
	let mut v191: u32;
	let mut v192: R<2>;
	let mut v186: R<2>;
	let mut v193: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v195: R<2>;
	let mut v289: R<2>;
	let mut v213: u32;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v225: R<4>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v232: R<4>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v240: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v249: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<4>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: bool;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v283: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = if1ec7d2038d1db45(cx, fp.wrapping_add(38912), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 2]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(12288), 384);
					v141 = fla((fp as u64).wrapping_add(24576), 384);
					v142 = (fp as u64).wrapping_add(24576);
					v143 = (fp as u64).wrapping_add(57344);
					i5e56dafe18d4ec34(cx, fp.wrapping_add(38912), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(24576), &v32, 384);
					v147 = fla((fp as u64).wrapping_add(12592), 384);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12592)).wrapping_add(j as u64 * 384)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12568), 384);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12568)).wrapping_add(j as u64 * 384)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12552), 384);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12552)).wrapping_add(j as u64 * 384)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12560), 384);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12560)).wrapping_add(j as u64 * 384)) as *mut u8);
					v159 = ib12153af08d061e4(cx, fp.wrapping_add(38912), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i196b4d2c1768f683(cx, fp.wrapping_add(38912), v220, a0, v28, a3, a6, v163, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 2]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i6ab7703b902aa752(cx, fp.wrapping_add(38912), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = ib12153af08d061e4(cx, fp.wrapping_add(38912), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `clif_rows_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i86a6a6838a769a74(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v18 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32_o(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 2]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = i1d5da47a3074f092(cx, fp.wrapping_add(3072), v1, a0, add_r(v28, splat(a3.wrapping_mul(776u32) as u32)), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = icab4fee60f74715e(cx, fp.wrapping_add(0), v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

