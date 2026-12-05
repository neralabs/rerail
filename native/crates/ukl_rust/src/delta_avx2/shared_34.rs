//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `blk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i834c34a4ef6d9443(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v21: R<1>;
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
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<2>;
	let mut v131: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<2>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<2>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<2>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v207: R<2>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<2>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v232: R<2>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<2>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<2>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<2>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v282: R<2>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<2>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v307: R<2>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<2>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<2>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<2>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: R<2>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<2>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: R<1>;
	let mut v379: bool;
	let mut v382: R<2>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<2>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: bool;
	let mut v407: R<2>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<2>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v432: R<2>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<2>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: bool;
	let mut v457: R<2>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<2>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<1>;
	let mut v477: R<1>;
	let mut v478: R<1>;
	let mut v479: bool;
	let mut v482: R<2>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<2>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<1>;
	let mut v502: R<1>;
	let mut v503: R<1>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<2>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v529: bool;
	let mut v532: R<2>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<2>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: bool;
	let mut v557: R<2>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<2>;
	let mut v574: u32;
	let mut v576: R<1>;
	let mut v577: R<1>;
	let mut v578: R<1>;
	let mut v579: bool;
	let mut v582: R<2>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<2>;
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
		v91 = i1989f9e95840fcda(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, a1);
		v93 = lda_u64(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<1, 2>(shr64(v93, (32u64 as u32) % 64));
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
	return add64(v117, cat_w((lo::<1, 2>(v93)), R([vdupq_n_u32(0); 1])));
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83719a26ad0df7f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v75: R<1>;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	v5 = k;
	v43 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (cx.fp as u64).wrapping_add(7936);
	v48 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v50 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v50 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	core::ptr::copy((v48 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v53 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v53 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v57 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v53);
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
			ib238c912bb945566(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v61, v64, false);
			v109 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v94, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v94, 208);
			v112 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v113 = v61.wrapping_add(4u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v114);
			v116 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v118 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v115, v117);
			v120 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v94, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v94, 64);
			v123 = (((v113 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v47, v123);
			i0aecc973eb6310df(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v94, v106, v112, v75);
			return ;
		} else {
			return ;
		}
	}
}

/// `sk_atomic_less`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838255062e3e950c(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v0: R<1>;
	let mut v2: R<1>;
	let mut v3: u32;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 1]);
	v3 = 0u32;
	v6 = (l64(a0)[first(&v0) & 7] as u64);
	v8 = eq64(a0, splat64(v6 as u64));
	v9 = bic_r(v0, v8);
	v10 = any(&v9);
	if v10 {
		v12 = lda_u32(a0, v0);
		(v16, v17, v18, v19) = (v0, v12, splat(v3 as u32), v2);
		'l3: loop {
			v20 = any(&v16);
			if v20 {
				v23 = cne_r(v17, splat(0u32 as u32));
				v24 = and_r(v16, v23);
				v25 = any(&v24);
				if v25 {
					v29 = { let a = l64(a0); let xs = words1(v17); let ys = words1(sub_r(v17, splat(1u32 as u32))); let b = bits(&v24); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v30 = bsl_r(v24, v29, v18);
					v32 = ceq_r(v30, v17);
					v33 = and_r(v24, v32);
					v34 = orr_r(v19, v33);
					v35 = bic_r(v24, v34);
					v36 = bsl_r(v35, v30, v17);
					(v16, v17, v18, v19) = (v35, v36, v30, v34);
					continue 'l3;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	} else {
		if344573cb2a06d5e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v6);
		return ;
	}
}

/// `ch_measure`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i838c21593ca6ca63(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) {
	let mut v4: R<1>;
	let mut v16: i64;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v162: i64;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	v4 = k;
	v16 = 0i64;
	v26 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v30 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), a2));
	v32 = add64(splat64(a1 as u64), cat_w(v30, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v30); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v34 = add_r(v30, splat(4u32 as u32));
	v36 = add64(splat64(a1 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v34); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v38 = add_r(v30, splat(8u32 as u32));
	v40 = add64(splat64(a1 as u64), cat_w(v38, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v38); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v42 = add_r(v30, splat(12u32 as u32));
	v44 = add64(splat64(a1 as u64), cat_w(v42, R([vdupq_n_u32(0); 1])));
	{ let i = words1(v42); stj_u32(v4, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v46 = id56c0e4a5904293c(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, a0, a2);
	v48 = ceq_r(v46, splat(4294967295u32 as u32));
	v49 = and_r(v4, v48);
	v50 = bic_r(v4, v49);
	v51 = any(&v50);
	if v51 {
		v53 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		v54 = fla((cx.fp as u64).wrapping_add(18176), 80);
		i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v53);
		v56 = fla((cx.fp as u64).wrapping_add(30208), 80);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v58 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(0u32 as u32));
		v59 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v26, a2);
		i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, a0, v59);
		cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v50, 80);
		v62 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v50, v54, a2, splat(1u32 as u32));
		v63 = i7b1240d831b6b543(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, a1, v58, v62);
		v64 = i622d92d1502e1e4f(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, true, (0i64 as i64), (0i64 as i64));
		(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v50, v64, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat64(v16 as u64), splat64(v16 as u64), splat(0u32 as u32), splat64(v16 as u64), splat(0u32 as u32));
		'l3: loop {
			'b8: {
				v80 = any(&v67);
				if v80 {
					v89 = cne_r(v68, splat(4294967295u32 as u32));
					v90 = and_r(v67, v89);
					v91 = any(&v90);
					if v91 {
						'b13: {
							v94 = i98200f4412e5bff6(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v95 = bsl_w(v90, v94, v69);
							v96 = i99331b2c6cf5d770(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v68);
							v97 = bsl_w(v90, v96, v70);
							v98 = bsl_r(v90, splat(if false { u32::MAX } else { 0 }), v71);
							v99 = i14224009b78b8c43(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v90, a0, v58, v62, v95, v97);
							v101 = bsl_r(v90, add_r(v72, splat(1u32 as u32)), v72);
							v103 = bsl_r(v90, add_r(v73, v99), v73);
							v104 = cgt_r(v99, splat(16u32 as u32));
							v107 = and_r(v104, ceq_r(v74, splat(0u32 as u32)));
							v108 = and_r(v90, v107);
							v109 = bsl_r(v108, splat(2u32 as u32), v74);
							v110 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v28, v68);
							i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, a0, v110);
							cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v90, 80);
							v113 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v90, v54, v68, splat(4u32 as u32));
							v114 = bsl_w(v90, v113, v75);
							v116 = (((a1.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
							v118 = bsl_w(v90, splat64(((v116 as i64)) as u64), v76);
							v120 = eq64(v114, v118);
							v121 = and_r(v90, v120);
							v122 = bic_r(v90, v121);
							v123 = bic_r(v122, v49);
							v124 = any(&v123);
							if v124 {
								v128 = bsl_r(v123, add_r(v77, splat(1u32 as u32)), v77);
								v129 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v28, v68);
								i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, a0, v129);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(30208), &v123, 80);
								v132 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v123, v54, v68, splat(5u32 as u32));
								v133 = bsl_w(v123, v132, v78);
								v134 = i25a200a96d9dc73d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v123, splat64(a1 as u64), v133, v99);
								v136 = ceq_r(v134, splat(4294967295u32 as u32));
								v137 = and_r(v123, v136);
								v138 = bic_r(v123, v136);
								v140 = bsl_r(v137, add_r(v79, splat(1u32 as u32)), v79);
								v141 = ceq_r(v63, R([vdupq_n_u32(0); 1]));
								v143 = and_r(v141, cne_r(v134, splat(6u32 as u32)));
								v146 = and_r(v143, ceq_r(v109, splat(0u32 as u32)));
								v147 = and_r(v138, v146);
								v148 = bsl_r(v147, splat(3u32 as u32), v109);
								(v151, v152, v153, v154) = (v148, v128, v133, v140);
								break 'b13;
							} else {
								(v151, v152, v153, v154) = (v109, v77, v78, v79);
								break 'b13;
							}
						}
						v155 = bic_r(v90, v49);
						v156 = any(&v155);
						if v156 {
							v158 = i92cebf77aa1b2187(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v155, a0, v58, v62, v98, v95, v97);
							v159 = bsl_r(v155, v158, v68);
							(v67, v68, v69, v70, v71, v72, v73, v74, v75, v76, v77, v78, v79) = (v155, v159, v95, v97, v98, v101, v103, v151, v114, v118, v152, v153, v154);
							continue 'l3;
						} else {
							(v82, v83, v84, v85, v86) = (v101, v151, v103, v152, v154);
							break 'b8;
						}
					} else {
						(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
						break 'b8;
					}
				} else {
					(v82, v83, v84, v85, v86) = (v72, v74, v73, v77, v79);
					break 'b8;
				}
			}
			if v51 {
				'b18: {
					v162 = ((-1i64 as i32) as i64);
					v163 = i0fa6110631b5caef(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v50, a0, v58, v62, v162, v162);
					v165 = cgt_r(v82, splat(64u32 as u32));
					v166 = and_r(v50, v165);
					v167 = bic_r(v50, v165);
					v168 = bsl_r(v166, splat(1u32 as u32), v83);
					v169 = cgt_r(v163, splat(16u32 as u32));
					v172 = and_r(v169, ceq_r(v168, splat(0u32 as u32)));
					v173 = and_r(v167, v172);
					v174 = bsl_r(v173, splat(2u32 as u32), v168);
					v176 = cne_r(v174, splat(0u32 as u32));
					v177 = and_r(v50, v176);
					v178 = any(&v177);
					if v178 {
						{ let i = words1(v42); stj_u32(v177, v174, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v182 = orr_r(v49, v177);
						v185 = v182;
						break 'b18;
					} else {
						v185 = v49;
						break 'b18;
					}
				}
				v186 = bic_r(v50, v185);
				v187 = any(&v186);
				if v187 {
					v189 = v63;
					v190 = bic_r(v186, v189);
					v192 = add_r(v82, bsl_r(v190, splat(1u32 as u32), splat(0u32 as u32)));
					v195 = add_r(splat(12u32 as u32), mul_r(splat(8u32 as u32), add_r(v192, splat(1u32 as u32))));
					{ let i = words1(v30); stj_u32(v186, add_r(v195, mul_r(splat(4u32 as u32), add_r(v84, v163))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v34); stj_u32(v186, bsl_r(v190, add_r(splat(2u32 as u32), v85), splat(1u32 as u32)), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					{ let i = words1(v38); stj_u32(v186, orr_r(v192, R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))))), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					return ;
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d1bfdc4def6900(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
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
			v18 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v19 = add_r(a1, splat(24u32 as u32));
			v22 = lda_u32(add64(a0, cat_w(v19, R([vdupq_n_u32(0); 1]))), v1);
			v24 = v22;
			v26 = and_r(v19, splat(((18446744073709551608u64 as u32)) as u32));
			v28 = add_r(v26, mul_r(v24, splat(8u32 as u32)));
			v31 = ia3bccf28f43abfb5(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v28, mul_r(a3, splat(776u32 as u32))), v18, a2);
			v35 = v31;
			break 'b3;
		} else {
			v33 = ic2892f349fd69630(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2, a3);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83d29c0f9b7c21cc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u32;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v24: u8;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = a1.wrapping_add(a3);
		if ((v10 < a2)) {
			v15 = v10;
			break 'b3;
		} else {
			v15 = a2;
			break 'b3;
		}
	}
	'b7: {
		if ((a1 < v15)) {
			(v18, v19, v20, v21) = (v0, a1, v6, v5);
			'l6: loop {
				'b10: {
					v24 = (((base_on(&v18, (a0.wrapping_add(((v19 as u64))) as u64)) as u64)) as *const u8).read_unaligned();
					if ((((v24 as u32)) >= 128u32)) {
						v35 = if any(&v18) { 4294967295u32 } else { v20 };
						v36 = orr_r(v21, v18);
						(v39, v40) = (v36, v35);
						break 'b10;
					} else {
						(v39, v40) = (v21, v20);
						break 'b10;
					}
				}
				v41 = bic_r(v18, v39);
				v42 = any(&v41);
				if v42 {
					v45 = if any(&v41) { v19.wrapping_add(1u32) } else { v19 };
					if v42 {
						if ((v45 < v15)) {
							(v18, v19, v20, v21) = (v41, v45, v40, v39);
							continue 'l6;
						} else {
							(v28, v29) = (v39, v40);
							break 'b7;
						}
					} else {
						(v28, v29) = (v39, v40);
						break 'b7;
					}
				} else {
					(v28, v29) = (v39, v40);
					break 'b7;
				}
			}
		} else {
			(v28, v29) = (v5, v6);
			break 'b7;
		}
	}
	v30 = bic_r(v0, v28);
	return (if any(&v30) { v15 } else { v29 });
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83e57be9f9e7460f(cx: Cx) {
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
	id0e5f3fa83dbe047(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83f8c8d0a3e5ac16(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
			i1a00e0ec928fc01a(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			ic19ae50e9b3e852c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i6c6a29e7c082becd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, splat64(v125 as u64), v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_none`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fa060f6a16bf69(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	v3 = k;
	v9 = fla((cx.fp as u64).wrapping_add(5888), 352);
	cpy(at((cx.fp as u64).wrapping_add(5888), iota(0), 352), l64(a0), &v3, 176);
	v11 = fla((cx.fp as u64).wrapping_add(6192), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v13 = fla((cx.fp as u64).wrapping_add(6196), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v15 = fla((cx.fp as u64).wrapping_add(6200), 352);
	{ let i = words1(iota(0)); stj_u32(v3, a1, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(6188), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(6204), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(6208), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(6212), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6212)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6216), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v27 = fla((cx.fp as u64).wrapping_add(6220), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6220)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v29 = fla((cx.fp as u64).wrapping_add(6224), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6224)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v31 = fla((cx.fp as u64).wrapping_add(6232), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6232)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v33 = fla((cx.fp as u64).wrapping_add(6064), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6064)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v35 = fla((cx.fp as u64).wrapping_add(6184), 352);
	{ let i = words1(iota(0)); stj_u32(v3, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v37 = fla((cx.fp as u64).wrapping_add(6152), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v39 = fla((cx.fp as u64).wrapping_add(6160), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v41 = fla((cx.fp as u64).wrapping_add(6168), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v43 = fla((cx.fp as u64).wrapping_add(6176), 352);
	{ let i = words1(iota(0)); stj_u64(v3, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v45 = fla((cx.fp as u64).wrapping_add(17408), 352);
	cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(5888), &v3, 352);
	return ;
}

/// `replaced_one`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i83fdc341d2f0414e(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v17: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v161: R<1>;
	let mut v203: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v163: u32;
	let mut v168: u64;
	let mut v169: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v164: R<2>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v182: u32;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v111: bool;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v232: R<2>;
	let mut v236: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<2>;
	let mut v238: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v113: R<2>;
	let mut v247: bool;
	let mut v325: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v118: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v240: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v146: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v342: R<1>;
	let mut v343: R<2>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v271: R<1>;
	let mut v272: R<2>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v402: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v279: bool;
	let mut v274: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v404: u32;
	let mut v409: R<1>;
	let mut v411: u64;
	let mut v412: R<1>;
	let mut v357: bool;
	let mut v352: R<1>;
	let mut v396: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v281: R<2>;
	let mut v405: R<1>;
	let mut v406: R<2>;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v359: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: u64;
	let mut v286: R<1>;
	let mut v425: u32;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v314: R<1>;
	let mut v392: R<1>;
	'b5: {
		v2 = k;
		v17 = 0i64;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 1]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
				v39 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((cx.fp as u64).wrapping_add(7680), 352);
									v62 = fla((cx.fp as u64).wrapping_add(18944), 352);
									ib75b6fbf6b5b5143(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, a0, a1, a2, a3, a5);
									v64 = fla((cx.fp as u64).wrapping_add(60928), 352);
									cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(18944), &v40, 352);
									v67 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v40, v61);
									(v70, v71, v72, v73) = (v40, v67, splat(0u32 as u32), splat64(v17 as u64));
									'l18: loop {
										'b31: {
											v74 = any(&v70);
											if v74 {
												v82 = cne_r(v71, splat(4294967295u32 as u32));
												v83 = and_r(v70, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = ic013be912ed8e24f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v83, splat64(a0 as u64), a1, v71, splat64(a2 as u64), a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b53: {
																if ((a6 != 0u64)) {
																	(v108, v109, v110) = (v89, splat(0u32 as u32), v73);
																	'l52: loop {
																		'b68: {
																			v111 = any(&v108);
																			if v111 {
																				v127 = clt_r(v109, splat(a4 as u32));
																				v128 = and_r(v108, v127);
																				v129 = any(&v128);
																				if v129 {
																					v132 = add_r(a7, v72);
																					v133 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, a1, v71);
																					v134 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, a0, v133);
																					v136 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v128, 80);
																					v138 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v128, v134, v71, v109);
																					v139 = bsl_w(v128, v138, v110);
																					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v128, splat64(a6 as u64), v132, v109, v139);
																					v141 = bic_r(v128, v29);
																					v142 = any(&v141);
																					if v142 {
																						v146 = bsl_r(v141, add_r(v109, splat(1u32 as u32)), v109);
																						(v108, v109, v110) = (v141, v146, v139);
																						continue 'l52;
																					} else {
																						v113 = v139;
																						break 'b68;
																					}
																				} else {
																					v113 = v110;
																					break 'b68;
																				}
																			} else {
																				v113 = v110;
																				break 'b68;
																			}
																		}
																		v114 = bic_r(v89, v29);
																		v115 = add_r(a7, v72);
																		v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v118 = mul_r(splat(4u32 as u32), v115);
																		{ let i = words1(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if99257bc265765b5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v114, splat64(a6 as u64), v115, splat((-1i64 as i32) as u32));
																		(v103, v104) = (v114, v113);
																		break 'b53;
																	}
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b53;
																}
															}
															v106 = bsl_r(v103, add_r(v72, splat(1u32 as u32)), v72);
															(v96, v97) = (v106, v104);
															break 'b45;
														} else {
															(v96, v97) = (v72, v73);
															break 'b45;
														}
													}
													v98 = bic_r(v83, v29);
													v99 = any(&v98);
													if v99 {
														v149 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v98, v61);
														v150 = bsl_r(v98, v149, v71);
														(v70, v71, v72, v73) = (v98, v150, v96, v97);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v72;
													break 'b31;
												}
											} else {
												v76 = v72;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				if ((a1 == 4294967295u32)) {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v163 = 0u32;
										'l39: loop {
											v164 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, splat64(a2 as u64), a3, splat(v163 as u32));
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, splat64(a6 as u64), a7, splat(v163 as u32), v164);
											if v52 {
												v182 = v163.wrapping_add(1u32);
												if v52 {
													if ((v182 < a4)) {
														v163 = v182;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v168 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v169 = mul_r(splat(4u32 as u32), a7);
							{ let i = words1(v169); stj_u32(v51, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v168 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							i9a439e4c79bd41c1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v161 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v161;
					break 'b5;
				} else {
					if v52 {
						v190 = fla((cx.fp as u64).wrapping_add(7424), 352);
						v191 = fla((cx.fp as u64).wrapping_add(18688), 352);
						ib75b6fbf6b5b5143(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, a0, a1, a2, a3, a5);
						v193 = fla((cx.fp as u64).wrapping_add(60928), 352);
						cpyb((cx.fp as u64).wrapping_add(18688), (cx.fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(18688), &v51, 352);
						v196 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v51, v190);
						(v199, v200, v201, v202) = (v51, v196, v50, v49);
						'l28: loop {
							'b42: {
								v203 = any(&v199);
								if v203 {
									v211 = cne_r(v200, splat(4294967295u32 as u32));
									v212 = and_r(v199, v211);
									v213 = any(&v212);
									if v213 {
										v216 = ic013be912ed8e24f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v212, splat64(a0 as u64), a1, v200, splat64(a2 as u64), a3, a4);
										v217 = v216;
										v218 = and_r(v212, v217);
										v219 = bsl_r(v218, splat(0u32 as u32), v201);
										v220 = orr_r(v202, v218);
										v221 = bic_r(v212, v220);
										v222 = any(&v221);
										if v222 {
											v225 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v221, v190);
											v226 = bsl_r(v221, v225, v200);
											(v199, v200, v201, v202) = (v221, v226, v219, v220);
											continue 'l28;
										} else {
											(v205, v206) = (v220, v219);
											break 'b42;
										}
									} else {
										(v205, v206) = (v202, v201);
										break 'b42;
									}
								} else {
									(v205, v206) = (v202, v201);
									break 'b42;
								}
							}
							v207 = bic_r(v51, v205);
							v208 = any(&v207);
							if v208 {
								'b77: {
									if ((a5 > 0u32)) {
										v232 = fla((cx.fp as u64).wrapping_add(30208), 352);
										ib75b6fbf6b5b5143(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1, a2, a3, a5);
										cpyb((cx.fp as u64).wrapping_add(30208), (cx.fp as u64).wrapping_add(60928), &v207, 352);
										cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(30208), &v207, 352);
										v236 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, v190);
										(v243, v244, v245, v246) = (v207, v236, splat(0u32 as u32), splat64(v17 as u64));
										'l64: loop {
											v247 = any(&v243);
											if v247 {
												v250 = cne_r(v244, splat(4294967295u32 as u32));
												v251 = and_r(v243, v250);
												v252 = any(&v251);
												if v252 {
													'b88: {
														v255 = ic013be912ed8e24f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v251, splat64(a0 as u64), a1, v244, splat64(a2 as u64), a3, a5);
														v256 = v255;
														v257 = and_r(v251, v256);
														v258 = any(&v257);
														if v258 {
															'b96: {
																if ((a6 != 0u64)) {
																	(v276, v277, v278) = (v257, splat(0u32 as u32), v246);
																	'l95: loop {
																		'b113: {
																			v279 = any(&v276);
																			if v279 {
																				v295 = clt_r(v277, splat(a4 as u32));
																				v296 = and_r(v276, v295);
																				v297 = any(&v296);
																				if v297 {
																					v300 = add_r(a7, v245);
																					v301 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, a1, v244);
																					v302 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, a0, v301);
																					v304 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v296, 80);
																					v306 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v296, v302, v244, v277);
																					v307 = bsl_w(v296, v306, v278);
																					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v296, splat64(a6 as u64), v300, v277, v307);
																					v309 = bic_r(v296, v205);
																					v310 = any(&v309);
																					if v310 {
																						v314 = bsl_r(v309, add_r(v277, splat(1u32 as u32)), v277);
																						(v276, v277, v278) = (v309, v314, v307);
																						continue 'l95;
																					} else {
																						v281 = v307;
																						break 'b113;
																					}
																				} else {
																					v281 = v278;
																					break 'b113;
																				}
																			} else {
																				v281 = v278;
																				break 'b113;
																			}
																		}
																		v282 = bic_r(v257, v205);
																		v283 = add_r(a7, v245);
																		v285 = (((base_on(&v282, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v286 = mul_r(splat(4u32 as u32), v283);
																		{ let i = words1(v286); stj_u32(v282, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v285 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if99257bc265765b5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v282, splat64(a6 as u64), v283, splat((-1i64 as i32) as u32));
																		(v271, v272) = (v282, v281);
																		break 'b96;
																	}
																} else {
																	(v271, v272) = (v257, v246);
																	break 'b96;
																}
															}
															v274 = bsl_r(v271, add_r(v245, splat(1u32 as u32)), v245);
															(v264, v265) = (v274, v272);
															break 'b88;
														} else {
															(v264, v265) = (v245, v246);
															break 'b88;
														}
													}
													v266 = bic_r(v251, v205);
													v267 = any(&v266);
													if v267 {
														v317 = i17a8c6c6975d4ed0(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v266, v190);
														v318 = bsl_r(v266, v317, v244);
														(v243, v244, v245, v246) = (v266, v318, v264, v265);
														continue 'l64;
													} else {
														v240 = v264;
														break 'b77;
													}
												} else {
													v240 = v245;
													break 'b77;
												}
											} else {
												v240 = v245;
												break 'b77;
											}
										}
									} else {
										v238 = i1248549565a8f12d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, a0, a1);
										(v321, v322, v323, v324) = (v207, splat(0u32 as u32), splat(0u32 as u32), splat64(v17 as u64));
										'l65: loop {
											v325 = any(&v321);
											if v325 {
												v328 = clt_r(v322, v238);
												v329 = and_r(v321, v328);
												v330 = any(&v329);
												if v330 {
													'b94: {
														v333 = i1507d44a448b60f3(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v329, a0, a1, v322);
														v334 = v333;
														v335 = and_r(v329, v334);
														v336 = any(&v335);
														if v336 {
															'b103: {
																if ((a6 != 0u64)) {
																	(v354, v355, v356) = (v335, splat(0u32 as u32), v324);
																	'l102: loop {
																		'b118: {
																			v357 = any(&v354);
																			if v357 {
																				v373 = clt_r(v355, splat(a4 as u32));
																				v374 = and_r(v354, v373);
																				v375 = any(&v374);
																				if v375 {
																					v378 = add_r(a7, v323);
																					v379 = idc3e5007d0a12a60(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, a1, v322);
																					v380 = fla((cx.fp as u64).wrapping_add(48896), 80);
																					i9a7145941ae2da36(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, a0, v379);
																					v382 = fla((cx.fp as u64).wrapping_add(60928), 80);
																					cpyb((cx.fp as u64).wrapping_add(48896), (cx.fp as u64).wrapping_add(60928), &v374, 80);
																					v384 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v374, v380, v322, v355);
																					v385 = bsl_w(v374, v384, v356);
																					id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v374, splat64(a6 as u64), v378, v355, v385);
																					v387 = bic_r(v374, v205);
																					v388 = any(&v387);
																					if v388 {
																						v392 = bsl_r(v387, add_r(v355, splat(1u32 as u32)), v355);
																						(v354, v355, v356) = (v387, v392, v385);
																						continue 'l102;
																					} else {
																						v359 = v385;
																						break 'b118;
																					}
																				} else {
																					v359 = v356;
																					break 'b118;
																				}
																			} else {
																				v359 = v356;
																				break 'b118;
																			}
																		}
																		v360 = bic_r(v335, v205);
																		v361 = add_r(a7, v323);
																		v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																		v364 = mul_r(splat(4u32 as u32), v361);
																		{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if99257bc265765b5(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v360, splat64(a6 as u64), v361, splat((-1i64 as i32) as u32));
																		(v349, v350) = (v360, v359);
																		break 'b103;
																	}
																} else {
																	(v349, v350) = (v335, v324);
																	break 'b103;
																}
															}
															v352 = bsl_r(v349, add_r(v323, splat(1u32 as u32)), v323);
															(v342, v343) = (v352, v350);
															break 'b94;
														} else {
															(v342, v343) = (v323, v324);
															break 'b94;
														}
													}
													v344 = bic_r(v329, v205);
													v345 = any(&v344);
													if v345 {
														v396 = bsl_r(v344, add_r(v322, splat(1u32 as u32)), v322);
														(v321, v322, v323, v324) = (v344, v396, v342, v343);
														continue 'l65;
													} else {
														v240 = v342;
														break 'b77;
													}
												} else {
													v240 = v323;
													break 'b77;
												}
											} else {
												v240 = v323;
												break 'b77;
											}
										}
									}
								}
								'b91: {
									if ((a6 != 0u64)) {
										'b101: {
											if v208 {
												if ((0u32 < a4)) {
													v404 = 0u32;
													'l108: loop {
														v405 = add_r(a7, v240);
														v406 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, splat64(a2 as u64), a3, splat(v404 as u32));
														id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v207, splat64(a6 as u64), v405, splat(v404 as u32), v406);
														if v208 {
															v425 = v404.wrapping_add(1u32);
															if v208 {
																if ((v425 < a4)) {
																	v404 = v425;
																	continue 'l108;
																} else {
																	break 'b101;
																}
															} else {
																break 'b101;
															}
														} else {
															break 'b101;
														}
													}
												} else {
													break 'b101;
												}
											} else {
												break 'b101;
											}
										}
										v409 = add_r(a7, v240);
										v411 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v412 = mul_r(splat(4u32 as u32), v409);
										{ let i = words1(v412); stj_u32(v207, splat((1i64 as i32) as u32), |j| ((0u64.wrapping_add((v411 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										i9a439e4c79bd41c1(Cx { fp: cx.fp.wrapping_add(44032), ..cx }, v207, a6, v409, (1i64 as i32));
										break 'b91;
									} else {
										break 'b91;
									}
								}
								v402 = bsl_r(v207, add_r(v240, splat(1u32 as u32)), v206);
								v44 = v402;
								break 'b5;
							} else {
								v44 = v206;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i841f2dcf1ed82052(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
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
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i313b1fc21a82c7df(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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

/// `by_cols`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i842a5b260094ed06(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v62: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = false;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = fla((cx.fp as u64).wrapping_add(0), 104);
			cpy(at((cx.fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
			(v23, v24, v25, v26) = (v0, splat(0u32 as u32), splat(if v9 { u32::MAX } else { 0 }), v4);
			'l3: loop {
				'b9: {
					v27 = any(&v23);
					if v27 {
						v35 = fla((cx.fp as u64).wrapping_add(96), 104);
						v36 = ld_u32(((cx.fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
						v38 = clt_r(v24, v36);
						v39 = and_r(v23, v38);
						v40 = any(&v39);
						if v40 {
							v43 = add64(v16, splat64(80u64 as u64));
							v46 = add64(v43, mul64(cat_w(v24, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v47 = lda_u32(v46, v39);
							v48 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a1, v47);
							v49 = lda_u32(v46, v39);
							v50 = i15600c017aadda72(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v39, v16, a2, v49);
							v52 = ne64(v48, v50);
							v53 = and_r(v39, v52);
							v55 = bsl_r(v53, lt64s(v48, v50), v25);
							v56 = orr_r(v26, v53);
							v57 = bic_r(v39, v56);
							v58 = any(&v57);
							if v58 {
								v62 = bsl_r(v57, add_r(v24, splat(1u32 as u32)), v24);
								(v23, v24, v25, v26) = (v57, v62, v55, v56);
								continue 'l3;
							} else {
								(v29, v30) = (v56, v55);
								break 'b9;
							}
						} else {
							(v29, v30) = (v26, v25);
							break 'b9;
						}
					} else {
						(v29, v30) = (v26, v25);
						break 'b9;
					}
				}
				v31 = bic_r(v0, v29);
				v33 = bsl_r(v31, clt_r(a1, a2), v30);
				v21 = v33;
				break 'b4;
			}
		} else {
			v19 = ib3f563ae09caba9c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `rows_init`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8435b9809cc59341(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v16: i32;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v30: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: bool;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v70: u32;
	v0 = k;
	v16 = 0i32;
	v20 = (l64(a3)[first(&v0) & 7] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = any(&v23);
	if v24 {
		'b6: {
			if ((0u32 < a4)) {
				(v30, v31) = (0u32, splat(v16 as u32));
				'l5: loop {
					v32 = v30.wrapping_mul(776u32);
					v33 = add_r(a2, splat(v32 as u32));
					v34 = add_r(v33, splat(0u32 as u32));
					v36 = add64(splat64(a0 as u64), cat_w(v34, R([vdupq_n_u32(0); 1])));
					v39 = add64(a3, splat64((((v30 as u64)).wrapping_mul(4u64)) as u64));
					v40 = lda_u32(v39, v0);
					{ let i = words1(v34); stj_u32(v0, and_r(v40, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v43 = add_r(v33, splat(4u32 as u32));
					v45 = add64(splat64(a0 as u64), cat_w(v43, R([vdupq_n_u32(0); 1])));
					v46 = lda_u32(v39, v0);
					v48 = ceq_r(v46, splat(65540u32 as u32));
					v49 = and_r(v0, v48);
					v50 = bic_r(v0, v48);
					v53 = bsl_r(v50, splat((0i64 as i32) as u32), bsl_r(v49, splat(((2147483648u32 as i32)) as u32), v31));
					{ let i = words1(v43); stj_u32(v0, v53, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					v55 = any(&v0);
					if v55 {
						v70 = v30.wrapping_add(1u32);
						if v55 {
							if ((v70 < a4)) {
								(v30, v31) = (v70, v53);
								continue 'l5;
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
		}
		v57 = add_r(a1, splat(8u32 as u32));
		{ let i = words1(v57); stj_u32(v0, splat(a5 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v61 = add_r(a1, splat(20u32 as u32));
		{ let i = words1(v61); stj_u32(v0, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		ia73195ae9b9a53b5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
		return ;
	} else {
		i618fc63274832862(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, a0, a1, a2, v20, a4, a5);
		return ;
	}
}

