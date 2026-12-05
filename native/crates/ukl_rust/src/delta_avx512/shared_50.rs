//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `blk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1359be1ffbf473e(cx: Cx, k: R<1>, a0: u64, a1: u32) -> R<2> {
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
		v91 = i6a63324b6036d8cc(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v48, splat(a1 as u32));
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

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia13b1022ec0b00ac(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v29: u64;
	let mut v35: u64;
	let mut v33: u64;
	let mut v36: R<2>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = any(&v12);
		if v13 {
			v15 = cat_w(a1, R([vdupq_n_u32(0); 1]));
			v18 = i60bb183acc81a06d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v15, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
			if ((a3 >= 8u32)) {
				v23 = v18;
				break 'b5;
			} else {
				'b8: {
					v26 = 8u32.wrapping_mul(a3);
					if ((v26 >= 64u32)) {
						v29 = (!0u64);
						v35 = v29;
						break 'b8;
					} else {
						v33 = 1u64.wrapping_shl(((v26 as u64)) as u32).wrapping_sub(1u64);
						v35 = v33;
						break 'b8;
					}
				}
				v36 = and_r(v18, splat64(v35 as u64));
				v23 = v36;
				break 'b5;
			}
		} else {
			v21 = i8f193332f0a24b37(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v9, a1, a2, a3);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia154aa1f877f39f0(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v34: R<1>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: u32;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v72: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v77: bool;
	let mut v132: bool;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v79: R<1>;
	let mut v121: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v172: bool;
	let mut v104: R<1>;
	let mut v107: R<2>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v88: R<2>;
	let mut v89: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v117: R<1>;
	let mut v167: R<1>;
	let mut v183: R<2>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v174: R<2>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v213: R<2>;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v229: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v224: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v242: R<2>;
	let mut v260: R<2>;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v279: R<1>;
	v4 = k;
	v19 = fla((cx.fp as u64).wrapping_add(6912), 216);
	{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
	v21 = add64(a0, splat64(184u64 as u64));
	v22 = lda_u64(v21, v4);
	v24 = lda_u32(add64(v22, splat64(0u64 as u64)), v4);
	v25 = lda_u64(v21, v4);
	v27 = lda_u32(add64(v25, splat64(24u64 as u64)), v4);
	(v29, v30, v31) = (v4, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v43 = clt_r(v30, v27);
				v44 = and_r(v29, v43);
				v45 = any(&v44);
				if v45 {
					'b12: {
						v48 = lda_u64(v21, v44);
						v53 = lda_u32(add64(v48, cat_w(add_r(splat(64u32 as u32), mul_r(v30, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v44);
						v55 = cne_r(v53, splat(8u32 as u32));
						v56 = and_r(v44, v55);
						v57 = bic_r(v44, v56);
						v58 = any(&v57);
						if v58 {
							v61 = lda_u64(v21, v57);
							v62 = add64(v19, splat64(56u64 as u64));
							v63 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
							v66 = add64(v62, mul64(cat_w(v63, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
							v67 = (words1(v30)[first(&v57) & 15] as u32);
							v68 = i180b8efdca611c93(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v57, v61, v67, v66);
							v69 = ceq_r(v68, v24);
							(v74, v75, v76) = (v57, splat(0u32 as u32), v69);
							'l11: loop {
								'b24: {
									v77 = any(&v74);
									if v77 {
										v99 = and_r(clt_r(v75, v68), v76);
										v100 = and_r(v74, v99);
										v101 = any(&v100);
										if v101 {
											v104 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
											v107 = add64(v62, mul64(cat_w(v104, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
											v111 = lda_u32(add64(v107, mul64(cat_w(v75, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v100);
											v113 = bsl_r(v100, ceq_r(v111, v75), v76);
											if v101 {
												v117 = bsl_r(v100, add_r(v75, splat(1u32 as u32)), v75);
												(v74, v75, v76) = (v100, v117, v113);
												continue 'l11;
											} else {
												v79 = v113;
												break 'b24;
											}
										} else {
											v79 = v76;
											break 'b24;
										}
									} else {
										v79 = v76;
										break 'b24;
									}
								}
								v81 = bsl_r(v57, orr_r(v31, v79), v31);
								v82 = add64(v19, splat64(36u64 as u64));
								v83 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v82, mul64(cat_w(v83, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, splat(8u32 as u32));
								v88 = add64(v19, splat64(16u64 as u64));
								v89 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v57, add_r(v89, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								sta_u32(add64(v88, mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v57, v68);
								v72 = v81;
								break 'b12;
							}
						} else {
							v72 = v31;
							break 'b12;
						}
					}
					if v45 {
						v121 = bsl_r(v44, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31) = (v44, v121, v72);
						continue 'l1;
					} else {
						v34 = v72;
						break 'b6;
					}
				} else {
					v34 = v31;
					break 'b6;
				}
			} else {
				v34 = v31;
				break 'b6;
			}
		}
		'b14: {
			v35 = cle_r(v24, splat(8u32 as u32));
			v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 1])));
			v39 = and_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v130, v131) = (v39, splat(0u32 as u32));
				'l13: loop {
					'b27: {
						v132 = any(&v130);
						if v132 {
							v150 = clt_r(v131, v24);
							v151 = and_r(v130, v150);
							v152 = any(&v151);
							if v152 {
								v155 = add64(v19, splat64(56u64 as u64));
								v156 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v159 = add64(v155, mul64(cat_w(v156, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								sta_u32(add64(v159, mul64(cat_w(v131, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v151, v131);
								if v152 {
									v167 = bsl_r(v151, add_r(v131, splat(1u32 as u32)), v131);
									(v130, v131) = (v151, v167);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v134 = add64(v19, splat64(36u64 as u64));
					v135 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					sta_u32(add64(v134, mul64(cat_w(v135, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, splat(8u32 as u32));
					v140 = add64(v19, splat64(16u64 as u64));
					v141 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
					{ let i = words1(iota(0)); stj_u32(v39, add_r(v141, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
					sta_u32(add64(v140, mul64(cat_w(v141, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v39, v24);
					break 'b14;
				}
			} else {
				break 'b14;
			}
		}
		v126 = fla((cx.fp as u64).wrapping_add(6916), 216);
		v127 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
		{ let i = words1(iota(0)); stj_u32(v4, v127, |j| (((cx.fp as u64).wrapping_add(6916)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
		(v170, v171) = (v4, splat(0u32 as u32));
		'l21: loop {
			'b36: {
				v172 = any(&v170);
				if v172 {
					v178 = clt_r(v171, v27);
					v179 = and_r(v170, v178);
					v180 = any(&v179);
					if v180 {
						'b40: {
							v183 = lda_u64(v21, v179);
							v188 = lda_u32(add64(v183, cat_w(add_r(splat(64u32 as u32), mul_r(v171, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v179);
							v191 = ceq_r(and_r(v188, splat(1u32 as u32)), splat(0u32 as u32));
							v192 = and_r(v179, v191);
							v193 = bic_r(v179, v192);
							v194 = any(&v193);
							if v194 {
								v197 = add64(v19, splat64(36u64 as u64));
								v198 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								sta_u32(add64(v197, mul64(cat_w(v198, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v193, v188);
								v203 = add64(v19, splat64(16u64 as u64));
								v204 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v207 = add64(v203, mul64(cat_w(v204, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
								v208 = lda_u64(v21, v193);
								v209 = add64(v19, splat64(56u64 as u64));
								v210 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								v213 = add64(v209, mul64(cat_w(v210, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
								v214 = (words1(v171)[first(&v193) & 15] as u32);
								v215 = i180b8efdca611c93(Cx { fp: cx.fp.wrapping_add(23040), ..cx }, v193, v208, v214, v213);
								sta_u32(v207, v193, v215);
								v217 = ld_u32(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 216);
								{ let i = words1(iota(0)); stj_u32(v193, add_r(v217, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(6912)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
								break 'b40;
							} else {
								break 'b40;
							}
						}
						if v180 {
							v224 = bsl_r(v179, add_r(v171, splat(1u32 as u32)), v171);
							(v170, v171) = (v179, v224);
							continue 'l21;
						} else {
							break 'b36;
						}
					} else {
						break 'b36;
					}
				} else {
					break 'b36;
				}
			}
			v174 = fla((cx.fp as u64).wrapping_add(6924), 216);
			{ let i = words1(iota(0)); stj_u32(v4, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
			(v227, v228) = (v4, splat(0u32 as u32));
			'l39: loop {
				'b47: {
					v229 = any(&v227);
					if v229 {
						v246 = clt_r(v228, v27);
						v247 = and_r(v227, v246);
						v248 = any(&v247);
						if v248 {
							'b50: {
								v251 = lda_u64(v21, v247);
								v253 = lda_u32(add64(v251, splat64(12u64 as u64)), v247);
								v254 = cne_r(v253, splat(0u32 as u32));
								v255 = v254;
								v256 = and_r(v247, v255);
								v257 = any(&v256);
								if v257 {
									v260 = lda_u64(v21, v256);
									v265 = lda_u32(add64(v260, cat_w(add_r(splat(64u32 as u32), mul_r(v228, splat(16u32 as u32))), R([vdupq_n_u32(0); 1]))), v256);
									v267 = bsl_r(v256, ceq_r(v265, splat(32u32 as u32)), v254);
									v270 = v267;
									break 'b50;
								} else {
									v270 = v254;
									break 'b50;
								}
							}
							v271 = v270;
							v272 = bic_r(v247, v271);
							v273 = bsl_r(v272, splat(0u32 as u32), splat(1u32 as u32));
							v274 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
							{ let i = words1(iota(0)); stj_u32(v247, add_r(v274, v273), |j| (((cx.fp as u64).wrapping_add(6924)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
							if v248 {
								v279 = bsl_r(v247, add_r(v228, splat(1u32 as u32)), v228);
								(v227, v228) = (v247, v279);
								continue 'l39;
							} else {
								break 'b47;
							}
						} else {
							break 'b47;
						}
					} else {
						break 'b47;
					}
				}
				v231 = fla((cx.fp as u64).wrapping_add(6920), 216);
				v232 = ld_u32(((cx.fp as u64).wrapping_add(6924)) as *const u8, iota(0), 216);
				v233 = lda_u64(v21, v4);
				v235 = lda_u32(add64(v233, splat64(12u64 as u64)), v4);
				v237 = ceq_r(v235, splat(3u32 as u32));
				v238 = bic_r(v4, v237);
				{ let i = words1(iota(0)); stj_u32(v4, add_r(v232, bsl_r(v238, splat(0u32 as u32), v24)), |j| (((cx.fp as u64).wrapping_add(6920)).wrapping_add(i[j] as u64 * 216)) as *mut u8); }
				v242 = fla((cx.fp as u64).wrapping_add(15872), 216);
				cpyb((cx.fp as u64).wrapping_add(15872), (cx.fp as u64).wrapping_add(6912), &v4, 216);
				return ;
			}
		}
	}
}

/// `kill_place`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia18ae618ad66cc6b(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v71: R<1>;
	let mut v76: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v105: R<1>;
	let mut v89: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v80: R<1>;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 15] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			v22 = mul_r(a4, splat(16u32 as u32));
			v24 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(v22); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), v22);
			v26 = mul_r(bsl_r(v0, { let w0 = words1(a5); let w1 = words1(a4); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), a4);
			v31 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 1]))), v0);
			v33 = add_r(v24, sub_r(a5, v26));
			v36 = clt_r(sub_r(a3, v24), v22);
			v37 = bic_r(v0, v36);
			v39 = bsl_r(v37, add_r(v24, v22), a3);
			(v45, v46, v47) = (v0, v24, v33);
			'l3: loop {
				v48 = any(&v45);
				if v48 {
					v51 = clt_r(v46, v39);
					v52 = and_r(v45, v51);
					v53 = any(&v52);
					if v53 {
						'b12: {
							v57 = ceq_r(v46, v26);
							v58 = and_r(v52, v57);
							v59 = bic_r(v52, v58);
							v60 = any(&v59);
							if v60 {
								v65 = clt_r(sub_r(v39, v46), a4);
								v66 = bic_r(v59, v65);
								v68 = bsl_r(v66, add_r(v46, a4), v39);
								(v73, v74, v75) = (v59, v46, v68);
								'l11: loop {
									'b19: {
										v76 = any(&v73);
										if v76 {
											v83 = clt_r(v74, v75);
											v84 = and_r(v73, v83);
											v85 = any(&v84);
											if v85 {
												v89 = R(core::array::from_fn(|r| vshlq_u32(add_r(v74, v75).0[r], vdupq_n_s32(-1))));
												v94 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1]))), v84);
												v95 = i05d9677596ca2477(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v84, a0, v94, v31);
												v96 = v95;
												v97 = and_r(v84, v96);
												v98 = bic_r(v84, v96);
												v100 = bsl_r(v97, add_r(v89, splat(1u32 as u32)), v74);
												v101 = bsl_r(v98, v89, v75);
												(v73, v74, v75) = (v84, v100, v101);
												continue 'l11;
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v80 = bsl_r(v59, add_r(v47, sub_r(v74, v46)), v47);
									v71 = v80;
									break 'b12;
								}
							} else {
								v71 = v47;
								break 'b12;
							}
						}
						if v53 {
							v105 = bsl_r(v52, add_r(v46, a4), v46);
							(v45, v46, v47) = (v52, v105, v71);
							continue 'l3;
						} else {
							v43 = v71;
							break 'b4;
						}
					} else {
						v43 = v47;
						break 'b4;
					}
				} else {
					v43 = v47;
					break 'b4;
				}
			}
		} else {
			v41 = if971911c796d63e1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, a3, a4, a5);
			v43 = v41;
			break 'b4;
		}
	}
	return v43;
}

/// `po_estimate`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1ab5842b86e3cec(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v14: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: u64;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v182: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v173: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v184: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v185: R<2>;
	let mut v133: bool;
	let mut v207: R<2>;
	let mut v208: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v220: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v144: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v225: R<1>;
	let mut v161: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	'b5: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v14 = 0u64;
		v21 = 0u32;
		v22 = (l64(a0)[first(&v3) & 15] as u64);
		v24 = eq64(a0, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = (l64(a1)[first(&v3) & 15] as u64);
		v28 = eq64(a1, splat64(v26 as u64));
		v29 = bic_r(v3, v28);
		v30 = orr_r(v25, v29);
		v31 = (l64(a6)[first(&v3) & 15] as u64);
		v33 = eq64(a6, splat64(v31 as u64));
		v34 = bic_r(v3, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v3, a0, a1, a2);
				sta_u32(a6, v3, splat(3u32 as u32));
				v41 = ceq_r(a4, splat(0u32 as u32));
				v42 = and_r(v3, v41);
				v43 = any(&v42);
				if v43 {
					v49 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v42, a5, 65536u64);
					(v52, v53) = (v42, v49);
					break 'b6;
				} else {
					(v52, v53) = (v11, splat64(v14 as u64));
					break 'b6;
				}
			}
			v54 = bic_r(v3, v52);
			v55 = any(&v54);
			if v55 {
				(v59, v60, v61, v62, v63, v64, v65) = (v54, splat(0u32 as u32), splat64(v14 as u64), splat(v21 as u32), splat(4294967295u32 as u32), splat64(0u64 as u64), splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v66 = any(&v59);
						if v66 {
							v72 = clt_r(v60, v38);
							v75 = and_r(v72, clt_r(v60, splat(16u32 as u32)));
							v76 = and_r(v59, v75);
							v77 = any(&v76);
							if v77 {
								'b21: {
									v83 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v60.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
									v84 = and_r(v76, v83);
									v85 = bic_r(v76, v84);
									v86 = bic_r(v85, v52);
									v87 = any(&v86);
									if v87 {
										'b23: {
											v90 = fla((cx.fp as u64).wrapping_add(11776), 8);
											v91 = (words1(v60)[first(&v86) & 15] as u32);
											v92 = ic41500adf8cdab4a(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a1, a2, v91, v90);
											v93 = fla((cx.fp as u64).wrapping_add(13056), 24);
											ia3844869ea5d2404(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v86, a0, a3, v91, v93);
											v95 = ceq_r(v92, splat(4u32 as u32));
											v97 = orr_r(v95, ceq_r(v92, splat(5u32 as u32)));
											v98 = v97;
											v99 = and_r(v86, v98);
											v100 = any(&v99);
											if v100 {
												v111 = ld64n((cx.fp as u64).wrapping_add(11776) as u64);
												v112 = fla((cx.fp as u64).wrapping_add(12288), 8);
												v113 = (words1(v60)[first(&v99) & 15] as u32);
												v114 = i119eb22b05a55e12(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v99, a0, a3, v113, v111, v112);
												v115 = bsl_r(v99, v114, v97);
												v118 = v115;
												break 'b23;
											} else {
												v118 = v97;
												break 'b23;
											}
										}
										'b33: {
											v119 = v118;
											v120 = and_r(v86, v119);
											v121 = bic_r(v86, v119);
											v122 = any(&v120);
											if v122 {
												v124 = fla((cx.fp as u64).wrapping_add(12288), 8);
												v125 = ld64n((cx.fp as u64).wrapping_add(12288) as u64);
												v126 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v120, v125, 65536u64);
												v127 = bsl_w(v120, v126, v61);
												v128 = bsl_r(v120, splat(1u32 as u32), v62);
												(v131, v132) = (v127, v128);
												break 'b33;
											} else {
												(v131, v132) = (v61, v62);
												break 'b33;
											}
										}
										'b41: {
											v133 = any(&v121);
											if v133 {
												'b44: {
													v135 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
													v137 = eq64(v135, splat64(0u64 as u64));
													v138 = and_r(v121, v137);
													v139 = bic_r(v121, v137);
													v140 = any(&v138);
													if v140 {
														v154 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v138, a5, 65536u64);
														v155 = bsl_w(v138, v154, v131);
														v156 = bsl_r(v138, splat(4u32 as u32), v132);
														(v159, v160) = (v155, v156);
														break 'b44;
													} else {
														(v159, v160) = (v131, v132);
														break 'b44;
													}
												}
												v161 = any(&v139);
												if v161 {
													v163 = fla((cx.fp as u64).wrapping_add(13072), 24);
													v164 = ld_u64(((cx.fp as u64).wrapping_add(13072)) as *const u8, iota(0), 24);
													v165 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v139, v164, 65536u64);
													v166 = ld_u64(((cx.fp as u64).wrapping_add(13056)) as *const u8, iota(0), 24);
													v168 = bsl_w(v139, bsl_w(v139, { let w0 = l64(v165); let w1 = l64(v166); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v159);
													v169 = bsl_r(v139, splat(2u32 as u32), v160);
													(v143, v144) = (v168, v169);
													break 'b41;
												} else {
													(v143, v144) = (v159, v160);
													break 'b41;
												}
											} else {
												(v143, v144) = (v131, v132);
												break 'b41;
											}
										}
										v145 = ceq_r(v63, splat(4294967295u32 as u32));
										v148 = orr_r(v145, lt64(v143, v64));
										v149 = and_r(v86, v148);
										v150 = bsl_w(v149, v143, v64);
										v151 = bsl_r(v149, v144, v65);
										v152 = bsl_r(v149, v60, v63);
										(v103, v104, v105, v106, v107) = (v143, v144, v152, v150, v151);
										break 'b21;
									} else {
										(v103, v104, v105, v106, v107) = (v61, v62, v63, v64, v65);
										break 'b21;
									}
								}
								v108 = bic_r(v76, v52);
								v109 = any(&v108);
								if v109 {
									v173 = bsl_r(v108, add_r(v60, splat(1u32 as u32)), v60);
									(v59, v60, v61, v62, v63, v64, v65) = (v108, v173, v103, v104, v105, v106, v107);
									continue 'l9;
								} else {
									(v68, v69, v70) = (v106, v107, v105);
									break 'b14;
								}
							} else {
								(v68, v69, v70) = (v64, v65, v63);
								break 'b14;
							}
						} else {
							(v68, v69, v70) = (v64, v65, v63);
							break 'b14;
						}
					}
					if v55 {
						sta_u32(a6, v54, v69);
						(v179, v180, v181) = (v54, splat(0u32 as u32), v68);
						'l22: loop {
							'b32: {
								v182 = any(&v179);
								if v182 {
									v187 = clt_r(v180, v38);
									v190 = and_r(v187, clt_r(v180, splat(16u32 as u32)));
									v191 = and_r(v179, v190);
									v192 = any(&v191);
									if v192 {
										'b38: {
											v197 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v180.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
											v200 = orr_r(v197, ceq_r(v180, v70));
											v201 = and_r(v191, v200);
											v202 = bic_r(v191, v201);
											v203 = bic_r(v202, v52);
											v204 = any(&v203);
											if v204 {
												v207 = fla((cx.fp as u64).wrapping_add(11776), 24);
												v208 = (words1(v180)[first(&v203) & 15] as u32);
												ia3844869ea5d2404(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v203, a0, a3, v208, v207);
												v210 = fla((cx.fp as u64).wrapping_add(11784), 24);
												v211 = ld_u64(((cx.fp as u64).wrapping_add(11784)) as *const u8, iota(0), 24);
												v213 = lt64(splat64(1u64 as u64), v211);
												v214 = bic_r(v203, v213);
												v215 = bsl_w(v214, splat64(1u64 as u64), v211);
												v217 = bsl_w(v203, bsl_w(v203, { let w0 = l64(v181); let w1 = l64(v215); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), v181);
												v220 = v217;
												break 'b38;
											} else {
												v220 = v181;
												break 'b38;
											}
										}
										v221 = bic_r(v191, v52);
										v222 = any(&v221);
										if v222 {
											v225 = bsl_r(v221, add_r(v180, splat(1u32 as u32)), v180);
											(v179, v180, v181) = (v221, v225, v220);
											continue 'l22;
										} else {
											v184 = v220;
											break 'b32;
										}
									} else {
										v184 = v181;
										break 'b32;
									}
								} else {
									v184 = v181;
									break 'b32;
								}
							}
							v185 = bsl_w(v54, v184, v53);
							v47 = v185;
							break 'b5;
						}
					} else {
						v47 = v53;
						break 'b5;
					}
				}
			} else {
				v47 = v53;
				break 'b5;
			}
		} else {
			v45 = i9f6efebc50576385(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v22, v26, a2, a3, a4, a5, v31);
			v47 = v45;
			break 'b5;
		}
	}
	return v47;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1b6742f84a6585c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: u32, a11: R<2>, a12: R<1>) -> R<1> {
	let mut v6: R<1>;
	let mut v20: R<1>;
	let mut v27: u32;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: u64;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: u64;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: u64;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: R<1>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<2>;
	let mut v139: u64;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: u64;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u64;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u64;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v172: R<2>;
	let mut v176: R<2>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: u64;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: u64;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v218: R<2>;
	let mut v222: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v239: R<1>;
	let mut v240: R<2>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v256: R<1>;
	let mut v295: R<2>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v257: R<1>;
	let mut v312: bool;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v277: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v314: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<1>;
	let mut v340: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v362: R<1>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 1]);
		v27 = 0u32;
		v38 = (l64(a0)[first(&v6) & 15] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v6, v40);
		v42 = (l64(a1)[first(&v6) & 15] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a2)[first(&v6) & 15] as u64);
		v49 = eq64(a2, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = (l64(a3)[first(&v6) & 15] as u64);
		v54 = eq64(a3, splat64(v52 as u64));
		v55 = bic_r(v6, v54);
		v56 = orr_r(v51, v55);
		v57 = (l64(a4)[first(&v6) & 15] as u64);
		v59 = eq64(a4, splat64(v57 as u64));
		v60 = bic_r(v6, v59);
		v61 = orr_r(v56, v60);
		v62 = (l64(a5)[first(&v6) & 15] as u64);
		v64 = eq64(a5, splat64(v62 as u64));
		v65 = bic_r(v6, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(a6)[first(&v6) & 15] as u64);
		v69 = eq64(a6, splat64(v67 as u64));
		v70 = bic_r(v6, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a7)[first(&v6) & 15] as u64);
		v74 = eq64(a7, splat64(v72 as u64));
		v75 = bic_r(v6, v74);
		v76 = orr_r(v71, v75);
		v77 = (l64(a11)[first(&v6) & 15] as u64);
		v79 = eq64(a11, splat64(v77 as u64));
		v80 = bic_r(v6, v79);
		v81 = orr_r(v76, v80);
		v82 = any(&v81);
		if v82 {
			'b8: {
				v86 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 1]))), v6);
				v87 = ceq_r(v86, splat(6u32 as u32));
				v90 = orr_r(v87, ceq_r(v86, splat(8u32 as u32)));
				v91 = and_r(v6, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ne64(a11, splat64(0u64 as u64));
					v100 = and_r(v91, v99);
					v101 = any(&v100);
					if v101 {
						i04f1fd60992acbad(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v100, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						(v104, v105) = (v91, 1u32);
						break 'b8;
					} else {
						(v104, v105) = (v91, 1u32);
						break 'b8;
					}
				} else {
					(v104, v105) = (v20, v27);
					break 'b8;
				}
			}
			v106 = bic_r(v6, v104);
			v107 = any(&v106);
			if v107 {
				'b15: {
					v112 = add64(a7, splat64(324u64 as u64));
					v113 = lda_u32(v112, v106);
					v120 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v113, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v106);
					v122 = lda_u32(add64(a1, splat64(488u64 as u64)), v106);
					v127 = lda_u32(add64(a1, cat_w(add_r(v122, mul_r(splat(4u32 as u32), v120)), R([vdupq_n_u32(0); 1]))), v106);
					v131 = lda_u32(add64(a1, cat_w(add_r(v127, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v106);
					v133 = cne_r(v131, splat(0u32 as u32));
					v134 = and_r(v106, v133);
					v135 = any(&v134);
					if v135 {
						'b16: {
							v138 = fla((cx.fp as u64).wrapping_add(10240), 288);
							v139 = (l64(a0)[first(&v134) & 15] as u64);
							v141 = eq64(a0, splat64(v139 as u64));
							v142 = bic_r(v134, v141);
							v143 = (l64(a1)[first(&v134) & 15] as u64);
							v145 = eq64(a1, splat64(v143 as u64));
							v146 = bic_r(v134, v145);
							v147 = orr_r(v142, v146);
							v148 = (l64(a4)[first(&v134) & 15] as u64);
							v150 = eq64(a4, splat64(v148 as u64));
							v151 = bic_r(v134, v150);
							v152 = orr_r(v147, v151);
							v153 = (l64(a7)[first(&v134) & 15] as u64);
							v155 = eq64(a7, splat64(v153 as u64));
							v156 = bic_r(v134, v155);
							v157 = orr_r(v152, v156);
							v158 = (l64(a6)[first(&v134) & 15] as u64);
							v160 = eq64(a6, splat64(v158 as u64));
							v161 = bic_r(v134, v160);
							v162 = orr_r(v157, v161);
							v163 = any(&v162);
							if v163 {
								idb9556d98cd15a71(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v134, a0, a1, a4, a7, a8, a6);
								v172 = fla((cx.fp as u64).wrapping_add(51200), 288);
								cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v134, 288);
								break 'b16;
							} else {
								i011241ba9cba4933(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v134, v139, v143, v148, v153, a8, v158);
								v176 = fla((cx.fp as u64).wrapping_add(51200), 288);
								cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v134, 288);
								break 'b16;
							}
						}
						v179 = i581265d3df0b4d60(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v134, v138, a5, a9, a11, a12);
						v180 = bsl_r(v134, v179, splat(v105 as u32));
						v181 = orr_r(v104, v134);
						(v166, v167) = (v181, v180);
						break 'b15;
					} else {
						(v166, v167) = (v104, splat(v105 as u32));
						break 'b15;
					}
				}
				v168 = bic_r(v106, v166);
				v169 = any(&v168);
				if v169 {
					'b21: {
						v183 = lda_u32(v112, v168);
						v190 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v183, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v168);
						v191 = fla((cx.fp as u64).wrapping_add(19712), 176);
						v193 = lda_u64(add64(a6, splat64(24u64 as u64)), v168);
						v194 = fla((cx.fp as u64).wrapping_add(25344), 176);
						v195 = (l64(a0)[first(&v168) & 15] as u64);
						v197 = eq64(a0, splat64(v195 as u64));
						v198 = bic_r(v168, v197);
						v199 = (l64(a2)[first(&v168) & 15] as u64);
						v201 = eq64(a2, splat64(v199 as u64));
						v202 = bic_r(v168, v201);
						v203 = orr_r(v198, v202);
						v204 = (l64(a3)[first(&v168) & 15] as u64);
						v206 = eq64(a3, splat64(v204 as u64));
						v207 = bic_r(v168, v206);
						v208 = orr_r(v203, v207);
						v209 = (l64(v193)[first(&v168) & 15] as u64);
						v211 = eq64(v193, splat64(v209 as u64));
						v212 = bic_r(v168, v211);
						v213 = orr_r(v208, v212);
						v214 = any(&v213);
						if v214 {
							i883df7fcfe24e1bd(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a0, a2, v190, a3, v193);
							v218 = fla((cx.fp as u64).wrapping_add(51200), 176);
							cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						} else {
							i873f3ea4b0bae80a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v195, v199, v190, v204, v209);
							v222 = fla((cx.fp as u64).wrapping_add(51200), 176);
							cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						}
					}
					'b24: {
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v168, 176);
						v232 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v190), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v168);
						v233 = v232;
						if ((a10 == 1u32)) {
							break 'b24;
						} else {
							if ((a10 == 2u32)) {
								break 'b24;
							} else {
								if v169 {
									'b38: {
										if ((a10 == 3u32)) {
											v295 = i26d4399e81b8a43b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a1, v191, v233, a7, a8, a9);
											v296 = lo::<1, 2>(v295);
											v298 = lo::<1, 2>(shr64(v295, (32u64 as u32) % 64));
											v299 = i78aac075b115c8ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v191, v298, v296);
											(v308, v309, v310, v311) = (v168, v299, splat(if false { u32::MAX } else { 0 }), v20);
											'l37: loop {
												'b50: {
													v312 = any(&v308);
													if v312 {
														v317 = cne_r(v309, splat(4294967295u32 as u32));
														v318 = and_r(v308, v317);
														v319 = any(&v318);
														if v319 {
															v322 = ib91a203d0bb3e8e1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v318, a1, v191, v233, a7, a8, a9, v309);
															v323 = v322;
															v324 = and_r(v318, v323);
															v325 = bsl_r(v324, splat(if true { u32::MAX } else { 0 }), v310);
															v326 = orr_r(v311, v324);
															v327 = bic_r(v318, v326);
															v328 = bic_r(v327, v166);
															v329 = any(&v328);
															if v329 {
																v332 = if93147525b71a89c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v328, v191, v298, v296, v309);
																v333 = bsl_r(v328, v332, v309);
																(v308, v309, v310, v311) = (v328, v333, v325, v326);
																continue 'l37;
															} else {
																v314 = v325;
																break 'b50;
															}
														} else {
															v314 = v310;
															break 'b50;
														}
													} else {
														v314 = v310;
														break 'b50;
													}
												}
												if v169 {
													v336 = and_r(v314, splat(1));
													v340 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v168);
													v346 = cne_r(v336, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v340.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v347 = bic_r(v168, v346);
													v348 = bsl_r(v347, splat(0u32 as u32), splat(1u32 as u32));
													v306 = v348;
													break 'b38;
												} else {
													v306 = splat(0u32 as u32);
													break 'b38;
												}
											}
										} else {
											v301 = i9b2b0f80220f7a69(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a1, v191, v233, a7, a8, a9);
											v302 = v301;
											v303 = bic_r(v168, v302);
											v304 = bsl_r(v303, splat(0u32 as u32), splat(1u32 as u32));
											v306 = v304;
											break 'b38;
										}
									}
									if v169 {
										'b60: {
											v351 = ceq_r(v306, splat(1u32 as u32));
											v354 = and_r(v351, ne64(a11, splat64(0u64 as u64)));
											v355 = and_r(v168, v354);
											v356 = any(&v355);
											if v356 {
												i04f1fd60992acbad(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v355, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
												break 'b60;
											} else {
												break 'b60;
											}
										}
										v362 = bsl_r(v168, v306, v167);
										v96 = v362;
										break 'b5;
									} else {
										v96 = v167;
										break 'b5;
									}
								} else {
									v96 = v167;
									break 'b5;
								}
							}
						}
					}
					v239 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v168);
					v240 = i26d4399e81b8a43b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, a1, v191, v233, a7, a8, a9);
					v241 = lo::<1, 2>(v240);
					v243 = lo::<1, 2>(shr64(v240, (32u64 as u32) % 64));
					v244 = i78aac075b115c8ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v168, v191, v243, v241);
					(v251, v252, v253) = (v168, v244, splat(0u32 as u32));
					'l27: loop {
						'b36: {
							v254 = any(&v251);
							if v254 {
								v260 = cne_r(v252, splat(4294967295u32 as u32));
								v261 = and_r(v251, v260);
								v262 = any(&v261);
								if v262 {
									'b47: {
										v265 = ib91a203d0bb3e8e1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v261, a1, v191, v233, a7, a8, a9, v252);
										v266 = v265;
										v267 = and_r(v261, v266);
										v268 = any(&v267);
										if v268 {
											'b53: {
												v272 = ne64(a11, splat64(0u64 as u64));
												v273 = and_r(v267, v272);
												v274 = any(&v273);
												if v274 {
													i04f1fd60992acbad(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, a7, a8, a11, add_r(a12, v253), splat((1i64 as i32) as u32), v239, v252);
													break 'b53;
												} else {
													break 'b53;
												}
											}
											v286 = bsl_r(v267, add_r(v253, splat(1u32 as u32)), v253);
											v277 = v286;
											break 'b47;
										} else {
											v277 = v253;
											break 'b47;
										}
									}
									v278 = bic_r(v261, v166);
									v279 = any(&v278);
									if v279 {
										v288 = if93147525b71a89c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v278, v191, v243, v241, v252);
										v289 = bsl_r(v278, v288, v252);
										(v251, v252, v253) = (v278, v289, v277);
										continue 'l27;
									} else {
										v256 = v277;
										break 'b36;
									}
								} else {
									v256 = v253;
									break 'b36;
								}
							} else {
								v256 = v253;
								break 'b36;
							}
						}
						v257 = bsl_r(v168, v256, v167);
						v96 = v257;
						break 'b5;
					}
				} else {
					v96 = v167;
					break 'b5;
				}
			} else {
				v96 = splat(v105 as u32);
				break 'b5;
			}
		} else {
			v94 = ie9dfdf9b4b5a9256(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v38, v42, v47, v52, v57, v62, v67, v72, a8, a9, a10, v77, a12);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `po_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1c2b2fbd41d99d5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v155: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v199: R<2>;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v210: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v22 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v28 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v30 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words1(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v32 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v34 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v36 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v37 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v38 = i3f400fffd833e768(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2, a3, v37);
		v39 = add64(a1, splat64(16u64 as u64));
		v40 = lda_u64(v39, v2);
		v41 = add64(a1, splat64(56u64 as u64));
		v42 = lda_u32(v41, v2);
		v43 = add_r(v42, splat(1448u32 as u32));
		v48 = lda_u32(add64(v40, cat_w(add_r(v43, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v49 = ceq_r(v48, v38);
		v50 = lda_u64(v39, v2);
		v51 = lda_u32(v41, v2);
		v52 = add_r(v51, splat(936u32 as u32));
		v57 = lda_u64(add64(v50, cat_w(add_r(v52, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v2);
		v58 = i3caa99f4683335a0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v59 = ceq_r(v58, R([vdupq_n_u32(0); 1]));
		v60 = v59;
		v61 = and_r(v2, v60);
		v62 = any(&v61);
		if v62 {
			v64 = lda_u64(a1, v61);
			v65 = i17e54486b832e718(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, a0, a1, a2);
			v66 = i96648e0ebe123a3c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v61, v64, v65);
			v67 = bsl_r(v61, v66, v59);
			v70 = v67;
			break 'b3;
		} else {
			v70 = v59;
			break 'b3;
		}
	}
	'b6: {
		v71 = v70;
		v72 = and_r(v2, v71);
		v73 = any(&v72);
		if v73 {
			{ let i = words1(iota(0)); stj_u32(v72, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v76 = v49;
			v77 = and_r(v72, v76);
			v78 = bic_r(v72, v76);
			v80 = lt64(v57, splat64(65536u64 as u64));
			v81 = bic_r(v77, v80);
			{ let i = words1(iota(0)); stj_u64(v72, bsl_w(v78, splat64(65536u64 as u64), bsl_w(v81, splat64(65536u64 as u64), v57)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words1(iota(0)); stj_u32(v72, orr_r(bsl_r(v78, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v88 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words1(iota(0)); stj_u64(v72, v88, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v72, 48);
			v94 = v72;
			break 'b6;
		} else {
			v94 = v14;
			break 'b6;
		}
	}
	v95 = bic_r(v2, v94);
	v96 = any(&v95);
	if v96 {
		'b11: {
			v98 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v99 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v100 = i4bc98379e60d031c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v95, a0, a1, a2, v98, v99);
			v101 = ceq_r(v100, splat(4294967295u32 as u32));
			v102 = v101;
			v103 = and_r(v95, v102);
			v104 = any(&v103);
			if v104 {
				v107 = lda_u64(a1, v103);
				v108 = i715339d3c62b8b7a(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v103, a0, a1, a2);
				v109 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v103, a0, a1, a2);
				v110 = i3ac762cdb779275b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v103, v107, v108, v109);
				v112 = bsl_r(v103, cne_r(v110, splat(4294967295u32 as u32)), v101);
				v115 = v112;
				break 'b11;
			} else {
				v115 = v101;
				break 'b11;
			}
		}
		v116 = v115;
		v117 = and_r(v95, v116);
		v118 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v117, 48);
		v120 = orr_r(v94, v117);
		v121 = bic_r(v95, v120);
		v122 = any(&v121);
		if v122 {
			'b18: {
				v124 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
				v126 = cne_r(v124, splat(4294967295u32 as u32));
				v127 = and_r(v121, v126);
				v128 = bic_r(v121, v126);
				v129 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
				v130 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(16 * r))));
				v131 = bsl_r(v128, v130, v129);
				v132 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v133 = i43e8cbbd9d1e1d49(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, v36, v38, v132);
				{ let i = words1(iota(0)); stj_u32(v121, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v135 = ie52affabfe7f9d26(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, a0, v131, splat64(0u64 as u64), splat(0u32 as u32));
				{ let i = words1(iota(0)); stj_u64(v121, v135, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v137 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(16 * r))));
				v139 = if8d728138d21e80d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, a0, v131, v133, v137, add64(v22, splat64(32u64 as u64)));
				{ let i = words1(iota(0)); stj_u64(v121, v139, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v141 = i3caa99f4683335a0(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v121, a0, a1, a2);
				v143 = ceq_r(v141, R([vdupq_n_u32(0); 1]));
				v144 = and_r(v121, v143);
				v145 = any(&v144);
				if v145 {
					'b19: {
						{ let i = words1(iota(0)); stj_u64(v144, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words1(iota(0)); stj_u32(v144, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v150 = v49;
						v151 = and_r(v144, v150);
						v152 = any(&v151);
						if v152 {
							v160 = lt64(v57, splat64(65536u64 as u64));
							v161 = bic_r(v151, v160);
							{ let i = words1(iota(0)); stj_u64(v151, bsl_w(v161, splat64(65536u64 as u64), v57), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words1(iota(0)); stj_u32(v151, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v167 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u32(v144, orr_r(v167, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v170 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v144, v170, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v144, 48);
					v173 = orr_r(v120, v144);
					v155 = v173;
					break 'b18;
				} else {
					v155 = v120;
					break 'b18;
				}
			}
			v156 = bic_r(v121, v155);
			v157 = any(&v156);
			if v157 {
				'b26: {
					v175 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v176 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v177 = ia1ab5842b86e3cec(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v156, a0, a1, a2, v131, v38, v175, v176);
					v178 = v49;
					v179 = bic_r(v156, v178);
					{ let i = words1(iota(0)); stj_u64(v156, bsl_w(v179, v177, v57), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v182 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(16 * r))));
					{ let i = words1(iota(0)); stj_u32(v156, bsl_r(v179, v182, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v185 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v187 = cne_r(v185, splat(0u32 as u32));
					v188 = and_r(v156, v187);
					v189 = any(&v188);
					if v189 {
						'b27: {
							v192 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v194 = lt64(splat64(65536u64 as u64), v192);
							v195 = and_r(v188, v194);
							v196 = any(&v195);
							if v196 {
								{ let i = words1(iota(0)); stj_u64(v195, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v210 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words1(iota(0)); stj_u32(v188, orr_r(v210, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v199 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words1(iota(0)); stj_u64(v156, v199, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v201 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
					v203 = cne_r(v201, splat(0u32 as u32));
					v204 = bic_r(v156, v203);
					v205 = any(&v204);
					if v205 {
						v214 = i024a2269c62b4091(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v204, a0, a1, a2, a3, v177);
						v215 = bsl_w(v204, v214, splat64(18446744073709551615u64 as u64));
						v218 = v215;
						break 'b30;
					} else {
						v218 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v220 = ne64(v218, splat64(18446744073709551615u64 as u64));
					v221 = and_r(v156, v220);
					v222 = any(&v221);
					if v222 {
						{ let i = words1(iota(0)); stj_u64(v221, v218, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v156, 48);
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

/// `plan_order_order`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia1fef788e44894ec(cx: Cx) {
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
	i93f054b8e37a2099(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia202b989bfcd82fc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: i64;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<2>;
	let mut v98: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<2>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v200: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v124: R<1>;
	let mut v125: R<2>;
	let mut v129: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v212: R<1>;
	'b3: {
		v3 = k;
		v14 = 0i64;
		v22 = add64(a0, splat64(340u64 as u64));
		v23 = lda_u32(v22, v3);
		v24 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v23); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v25 = lda_u32(v22, v3);
		v27 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v25); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
		v28 = lda_u32(v22, v3);
		v30 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v28); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
		v31 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v32 = add64(a0, splat64(248u64 as u64));
		v33 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v34 = (l64(v32)[first(&v3) & 15] as u64);
		v36 = eq64(v32, splat64(v34 as u64));
		v37 = bic_r(v3, v36);
		v38 = any(&v37);
		if v38 {
			i239ec118486d7ffc(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v32, v30, v27);
			v41 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		} else {
			i06d1c4855d57ac1e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v3, v34, v30, v27);
			v45 = fla((cx.fp as u64).wrapping_add(27136), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(27136), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v3, 32);
	v49 = mul_r(v24, splat(128u32 as u32));
	v50 = fla((cx.fp as u64).wrapping_add(12564), 32);
	v51 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
	v52 = add_r(v49, splat(128u32 as u32));
	v54 = clt_r(v51, v52);
	v55 = bic_r(v3, v54);
	v56 = bsl_r(v55, v52, v51);
	v58 = cge_r(v49, v56);
	v59 = and_r(v3, v58);
	v60 = bic_r(v3, v59);
	v61 = any(&v60);
	if v61 {
		'b8: {
			v63 = i52edb60c1ad7c5b5(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, a0, v31, splat(0u32 as u32));
			v64 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v66 = i52edb60c1ad7c5b5(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, a0, v31, sub_r(v64, splat(1u32 as u32)));
			v67 = ld_u32(((cx.fp as u64).wrapping_add(12564)) as *const u8, iota(0), 32);
			v68 = iba2cacf2db2db59c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v60, v63, v66, v67);
			v69 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v71 = cgt_r(v49, splat(0u32 as u32));
			v72 = and_r(v60, v71);
			v73 = bic_r(v60, v71);
			v74 = any(&v72);
			if v74 {
				v78 = i52edb60c1ad7c5b5(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v72, a0, v31, sub_r(v49, splat(1u32 as u32)));
				v81 = v78;
				break 'b8;
			} else {
				v81 = splat64(v14 as u64);
				break 'b8;
			}
		}
		v82 = bsl_w(v73, splat64((0i64 as i64) as u64), v81);
		v83 = fla((cx.fp as u64).wrapping_add(16384), 16);
		v84 = (cx.fp as u64).wrapping_add(22016);
		(((v84 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v87 = (cx.fp as u64).wrapping_add(22024);
		(((v87 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v89 = (cx.fp as u64).wrapping_add(22528);
		core::ptr::copy((v84 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		v91 = (cx.fp as u64).wrapping_add(16896);
		core::ptr::copy((v89 as u64) as *const u8, (v91 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16384), iota(0), 16), [(v91 as u64); 16], &v60, 16);
		v94 = fla((cx.fp as u64).wrapping_add(17408), 16);
		(((v84 as u64)) as *mut u64).write_unaligned(0u64);
		(((v87 as u64)) as *mut i64).write_unaligned(v69);
		core::ptr::copy((v84 as u64) as *const u8, (v89 as u64) as *mut u8, 16);
		v98 = (cx.fp as u64).wrapping_add(17920);
		core::ptr::copy((v89 as u64) as *const u8, (v98 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 16), [(v98 as u64); 16], &v60, 16);
		(v102, v103, v104, v105, v106, v107) = (v60, v49, splat64((9223372036854775807i64 as i64) as u64), splat64(v69 as u64), v82, splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v108 = any(&v102);
				if v108 {
					v167 = clt_r(v103, v56);
					v168 = and_r(v102, v167);
					v169 = any(&v168);
					if v169 {
						v172 = i52edb60c1ad7c5b5(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, a0, v31, v103);
						v174 = lt64s(v172, v104);
						v175 = bic_r(v168, v174);
						v177 = bsl_w(v168, bsl_w(v175, v104, v172), v104);
						v179 = lt64s(v105, v172);
						v180 = bic_r(v168, v179);
						v182 = bsl_w(v168, bsl_w(v180, v105, v172), v105);
						v183 = ceq_r(v103, splat(0u32 as u32));
						v186 = orr_r(v183, ne64(v172, v106));
						v187 = bic_r(v168, v186);
						v190 = bsl_r(v168, add_r(v107, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32))), v107);
						v191 = bsl_w(v168, v172, v106);
						v192 = fla((cx.fp as u64).wrapping_add(19200), 16);
						v193 = fla((cx.fp as u64).wrapping_add(19712), 16);
						i49ccfd954a235c8d(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v172, v63, v103, v68);
						v195 = fla((cx.fp as u64).wrapping_add(26624), 16);
						cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(26624), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(19712), &v168, 16);
						v198 = fla((cx.fp as u64).wrapping_add(20224), 16);
						if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v83, v192);
						v200 = fla((cx.fp as u64).wrapping_add(23552), 16);
						cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(23552), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(16384), (cx.fp as u64).wrapping_add(20224), &v168, 16);
						v203 = fla((cx.fp as u64).wrapping_add(20736), 16);
						i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v168, v94, v192);
						cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(23552), &v168, 16);
						cpyb((cx.fp as u64).wrapping_add(17408), (cx.fp as u64).wrapping_add(20736), &v168, 16);
						v207 = bic_r(v168, v59);
						v208 = any(&v207);
						if v208 {
							v212 = bsl_r(v207, add_r(v103, splat(1u32 as u32)), v103);
							(v102, v103, v104, v105, v106, v107) = (v207, v212, v177, v182, v191, v190);
							continue 'l9;
						} else {
							(v110, v111, v112) = (v177, v182, v190);
							break 'b14;
						}
					} else {
						(v110, v111, v112) = (v104, v105, v107);
						break 'b14;
					}
				} else {
					(v110, v111, v112) = (v104, v105, v107);
					break 'b14;
				}
			}
			v113 = fla((cx.fp as u64).wrapping_add(22016), 104);
			cpy(at((cx.fp as u64).wrapping_add(22016), iota(0), 104), l64(v32), &v60, 104);
			v115 = fla((cx.fp as u64).wrapping_add(22060), 104);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(22060)) as *const u8, iota(0), 104);
			v118 = add_r(mul_r(splat(2u32 as u32), v30), v27);
			v119 = fla((cx.fp as u64).wrapping_add(22108), 104);
			v120 = ld_u32(((cx.fp as u64).wrapping_add(22108)) as *const u8, iota(0), 104);
			v124 = add_r(v116, mul_r(add_r(mul_r(v118, v120), v24), splat(64u32 as u32)));
			v125 = lda_u64(v32, v60);
			sta_u64(add64(v125, cat_w(v124, R([vdupq_n_u32(0); 1]))), v60, v110);
			v129 = lda_u64(v32, v60);
			sta_u64(add64(v129, cat_w(add_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v60, v111);
			v134 = lda_u64(v32, v60);
			v137 = add64(v134, cat_w(add_r(v124, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v138 = ld_u64(((cx.fp as u64).wrapping_add(16384)) as *const u8, iota(0), 16);
			sta_u64(v137, v60, v138);
			v140 = lda_u64(v32, v60);
			v143 = add64(v140, cat_w(add_r(v124, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v144 = fla((cx.fp as u64).wrapping_add(16392), 16);
			v145 = ld_u64(((cx.fp as u64).wrapping_add(16392)) as *const u8, iota(0), 16);
			sta_u64(v143, v60, v145);
			v147 = lda_u64(v32, v60);
			v150 = add64(v147, cat_w(add_r(v124, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v151 = ld_u64(((cx.fp as u64).wrapping_add(17408)) as *const u8, iota(0), 16);
			sta_u64(v150, v60, v151);
			v153 = lda_u64(v32, v60);
			v156 = add64(v153, cat_w(add_r(v124, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v157 = fla((cx.fp as u64).wrapping_add(17416), 16);
			v158 = ld_u64(((cx.fp as u64).wrapping_add(17416)) as *const u8, iota(0), 16);
			sta_u64(v156, v60, v158);
			v160 = lda_u64(v32, v60);
			sta_u32(add64(v160, cat_w(add_r(v124, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v60, v112);
			return ;
		}
	} else {
		return ;
	}
}

/// `state_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia215297ac1212f2b(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v16: u32;
	let mut v9: u64;
	let mut v11: u64;
	let mut v14: u32;
	'b3: {
		v0 = k;
		if ((a1 == 4294967295u32)) {
			v16 = 0u32;
			break 'b3;
		} else {
			v9 = (cx.fp as u64).wrapping_add(5888);
			ifba72bcd2d8424bb(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v0, a0, a1);
			v11 = (cx.fp as u64).wrapping_add(17920);
			core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 80);
			v14 = (((v9.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v16 = v14;
			break 'b3;
		}
	}
	return v16;
}

