//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic13696c2ac0417f0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v54: R<1>;
	let mut v50: u32;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: u32;
	let mut v62: bool;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v91: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v168: u64;
	let mut v169: i64;
	let mut v170: i64;
	let mut v171: i64;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v193: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: u64;
	let mut v222: u64;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v269: i64;
	let mut v270: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v280: bool;
	let mut v445: R<1>;
	let mut v446: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v296: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: bool;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v305: bool;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: bool;
	let mut v354: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: bool;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v363: bool;
	let mut v333: R<1>;
	let mut v334: R<1>;
	let mut v335: bool;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v338: i64;
	let mut v339: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v376: i64;
	let mut v377: R<2>;
	let mut v378: i64;
	let mut v380: i64;
	let mut v381: R<2>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: u32;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v419: i64;
	let mut v420: R<2>;
	let mut v423: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v437: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v46 = i4c2f282a26ab9095(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a2);
		if v46 {
			v48 = ib4c0891a3560ce07(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v1, a0, a1, a2, a3);
			v54 = v48;
			break 'b3;
		} else {
			'b6: {
				v50 = ie5623404423c7c66(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v1, a0, a2);
				if ((((v50 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v59, v60, v61) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v59, v60, v61) = (v1, v6, v11);
					break 'b6;
				}
			}
			v62 = any(&v59);
			if v62 {
				v64 = a0.wrapping_add(8u64);
				v65 = (((v64 as u64)) as *const u64).read_unaligned();
				v66 = a0.wrapping_add(32u64);
				v67 = (((v64 as u64)) as *const u64).read_unaligned();
				v68 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v59, v65, v66, v67, splat(a2 as u32));
				(v71, v72, v73, v74) = (v59, v68, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v75 = any(&v71);
						if v75 {
							v86 = cne_r(v72, splat(4294967295u32 as u32));
							v87 = and_r(v71, v86);
							v88 = any(&v87);
							if v88 {
								v91 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v87, a0, v72);
								v96 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v91, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(26u32 as u32));
								v97 = and_r(v87, v96);
								v99 = ceq_r(v73, splat(0u32 as u32));
								v100 = bic_r(v97, v99);
								v102 = bsl_r(v97, bsl_r(v100, v74, v72), v74);
								v104 = bsl_r(v97, add_r(v73, splat(1u32 as u32)), v73);
								v105 = bic_r(v87, v60);
								v106 = any(&v105);
								if v106 {
									v109 = i34b940e67a8794ac(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v105, a0, a2, v72);
									v110 = bsl_r(v105, v109, v72);
									(v71, v72, v73, v74) = (v105, v110, v104, v102);
									continue 'l9;
								} else {
									(v77, v78) = (v104, v102);
									break 'b14;
								}
							} else {
								(v77, v78) = (v73, v74);
								break 'b14;
							}
						} else {
							(v77, v78) = (v73, v74);
							break 'b14;
						}
					}
					'b19: {
						v79 = bic_r(v59, v60);
						v81 = cne_r(v77, splat(1u32 as u32));
						v82 = and_r(v79, v81);
						v83 = any(&v82);
						if v83 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v114 = bsl_r(v82, splat(5u32 as u32), splat(v61 as u32));
							v115 = orr_r(v60, v82);
							(v118, v119) = (v115, v114);
							break 'b19;
						} else {
							(v118, v119) = (v60, splat(v61 as u32));
							break 'b19;
						}
					}
					v120 = bic_r(v79, v118);
					v121 = any(&v120);
					if v121 {
						'b24: {
							v123 = if604afead4244c69(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v120, a0, v78, 29u32);
							v125 = cne_r(v123, splat(4294967295u32 as u32));
							v126 = and_r(v120, v125);
							v127 = any(&v126);
							if v127 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v78)[last(&v126)] as u32));
								v131 = bsl_r(v126, splat(6u32 as u32), v119);
								v132 = orr_r(v118, v126);
								(v135, v136) = (v132, v131);
								break 'b24;
							} else {
								(v135, v136) = (v118, v119);
								break 'b24;
							}
						}
						v137 = bic_r(v120, v135);
						v138 = any(&v137);
						if v138 {
							'b29: {
								v140 = if2d4eadfa67a6470(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v137, a0, a2, 28u32);
								v142 = cne_r(v140, splat(4294967295u32 as u32));
								v143 = and_r(v137, v142);
								v144 = any(&v143);
								if v144 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v148 = bsl_r(v143, splat(7u32 as u32), v136);
									v149 = orr_r(v135, v143);
									(v152, v153) = (v149, v148);
									break 'b29;
								} else {
									(v152, v153) = (v135, v136);
									break 'b29;
								}
							}
							v154 = bic_r(v137, v152);
							v155 = any(&v154);
							if v155 {
								v157 = (cx.fp as u64).wrapping_add(1792);
								v158 = ie10593086cf1a390(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v154, a0, v78, v157, a3);
								v160 = cne_r(v158, splat(4294967295u32 as u32));
								v161 = and_r(v154, v160);
								v162 = bsl_r(v161, v158, v153);
								v163 = orr_r(v152, v161);
								v164 = bic_r(v154, v163);
								v165 = any(&v164);
								if v165 {
									'b36: {
										v168 = a0.wrapping_add(168u64);
										v169 = (((v168 as u64)) as *const i64).read_unaligned();
										v170 = (a2 as i64);
										v171 = (((v157 as u64)) as *const i64).read_unaligned();
										i1bd4e8fce911cd63(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v164, a1, 0u32, splat64(v169 as u64), splat64(v170 as u64), splat64(v171 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v173 = if604afead4244c69(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v164, a0, v78, 30u32);
										v175 = cne_r(v173, splat(4294967295u32 as u32));
										v176 = and_r(v164, v175);
										v177 = any(&v176);
										if v177 {
											v180 = ibc094bfb80a7bd65(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v176, a0, a1, a2, (-1i64 as i32), v173, a3);
											v182 = cne_r(v180, splat(4294967295u32 as u32));
											v183 = and_r(v176, v182);
											v184 = bsl_r(v183, v180, v162);
											v185 = orr_r(v163, v183);
											(v188, v189) = (v185, v184);
											break 'b36;
										} else {
											(v188, v189) = (v163, v162);
											break 'b36;
										}
									}
									v190 = bic_r(v164, v188);
									v191 = any(&v190);
									if v191 {
										v193 = if2d4eadfa67a6470(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v190, a0, a2, 27u32);
										v195 = ceq_r(v193, splat(4294967295u32 as u32));
										v196 = and_r(v190, v195);
										v197 = bsl_r(v196, splat(4294967295u32 as u32), v189);
										v198 = orr_r(v188, v196);
										v199 = bic_r(v190, v198);
										v200 = any(&v199);
										if v200 {
											'b43: {
												v203 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v199, a0, v193);
												v206 = cne_r(and_r(v203, splat(65535u32 as u32)), splat(23u32 as u32));
												v207 = and_r(v199, v206);
												v208 = any(&v207);
												if v208 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v193)[last(&v207)] as u32));
													v212 = bsl_r(v207, splat(8u32 as u32), v197);
													v213 = orr_r(v198, v207);
													(v216, v217) = (v213, v212);
													break 'b43;
												} else {
													(v216, v217) = (v198, v197);
													break 'b43;
												}
											}
											v218 = bic_r(v199, v216);
											v219 = any(&v218);
											if v219 {
												v221 = (((v64 as u64)) as *const u64).read_unaligned();
												v222 = (((v64 as u64)) as *const u64).read_unaligned();
												v223 = i5f337073de601b2c(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v218, v221, v66, v222, v193);
												(v226, v227, v228, v229, v230) = (v218, v223, v216, splat((0i64 as i32) as u32), v217);
												'l46: loop {
													'b51: {
														v231 = any(&v226);
														if v231 {
															v239 = cne_r(v227, splat(4294967295u32 as u32));
															v240 = and_r(v226, v239);
															v241 = any(&v240);
															if v241 {
																'b56: {
																	v244 = ia9d7543333ffe25b(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v240, a0, v227);
																	v246 = ceq_r(v244, R([vdupq_n_u32(0); 1]));
																	v247 = and_r(v240, v246);
																	v248 = bic_r(v240, v247);
																	v249 = bic_r(v248, v228);
																	v250 = any(&v249);
																	if v250 {
																		'b57: {
																			v253 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v249, a0, v227);
																			v254 = and_r(v253, splat(65535u32 as u32));
																			v256 = ceq_r(v254, splat(25u32 as u32));
																			v257 = and_r(v249, v256);
																			v258 = bic_r(v249, v256);
																			v259 = any(&v257);
																			if v259 {
																				v269 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																				v270 = ied983945a8f9e90f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v257, a0, a1, a2, v229, v269, v227, a3);
																				v272 = cne_r(v270, splat(4294967295u32 as u32));
																				v273 = and_r(v257, v272);
																				v274 = bsl_r(v273, v270, v230);
																				v275 = orr_r(v228, v273);
																				(v278, v279) = (v274, v275);
																				break 'b57;
																			} else {
																				(v278, v279) = (v230, v228);
																				break 'b57;
																			}
																		}
																		'b64: {
																			v280 = any(&v258);
																			if v280 {
																				'b67: {
																					v283 = ceq_r(v254, splat(26u32 as u32));
																					v284 = and_r(v258, v283);
																					v285 = bic_r(v258, v283);
																					v286 = any(&v284);
																					if v286 {
																						'b68: {
																							v296 = if604afead4244c69(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v284, a0, v227, 33u32);
																							v298 = ceq_r(v296, splat(4294967295u32 as u32));
																							v299 = and_r(v284, v298);
																							v300 = any(&v299);
																							if v300 {
																								(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v299)] as u32));
																								v308 = bsl_r(v299, splat(9u32 as u32), v278);
																								v309 = orr_r(v279, v299);
																								(v312, v313) = (v309, v308);
																								break 'b68;
																							} else {
																								(v312, v313) = (v279, v278);
																								break 'b68;
																							}
																						}
																						v314 = bic_r(v284, v247);
																						v315 = bic_r(v314, v312);
																						v316 = any(&v315);
																						if v316 {
																							'b80: {
																								v318 = i4500a8633ed0711a(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v315, a0, v296);
																								v321 = cne_r(and_r(v318, splat(65535u32 as u32)), splat(25u32 as u32));
																								v322 = and_r(v315, v321);
																								v323 = any(&v322);
																								if v323 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v296)[last(&v322)] as u32));
																									v327 = bsl_r(v322, splat(10u32 as u32), v313);
																									v328 = orr_r(v312, v322);
																									(v331, v332) = (v328, v327);
																									break 'b80;
																								} else {
																									(v331, v332) = (v312, v313);
																									break 'b80;
																								}
																							}
																							v333 = bic_r(v315, v247);
																							v334 = bic_r(v333, v331);
																							v335 = any(&v334);
																							if v335 {
																								v338 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
																								v339 = ied983945a8f9e90f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v334, a0, a1, a2, v229, v338, v296, a3);
																								v341 = cne_r(v339, splat(4294967295u32 as u32));
																								v342 = and_r(v334, v341);
																								v343 = bsl_r(v342, v339, v332);
																								v344 = orr_r(v331, v342);
																								(v303, v304) = (v343, v344);
																								break 'b67;
																							} else {
																								(v303, v304) = (v332, v331);
																								break 'b67;
																							}
																						} else {
																							(v303, v304) = (v313, v312);
																							break 'b67;
																						}
																					} else {
																						(v303, v304) = (v278, v279);
																						break 'b67;
																					}
																				}
																				v305 = any(&v285);
																				if v305 {
																					'b79: {
																						v348 = ceq_r(v254, splat(27u32 as u32));
																						v349 = and_r(v285, v348);
																						v350 = bic_r(v285, v348);
																						v351 = any(&v349);
																						if v351 {
																							'b81: {
																								v354 = if604afead4244c69(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v349, a0, v227, 35u32);
																								v356 = ceq_r(v354, splat(4294967295u32 as u32));
																								v357 = and_r(v349, v356);
																								v358 = any(&v357);
																								if v358 {
																									(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v357)] as u32));
																									v366 = bsl_r(v357, splat(11u32 as u32), v303);
																									v367 = orr_r(v304, v357);
																									(v370, v371) = (v367, v366);
																									break 'b81;
																								} else {
																									(v370, v371) = (v304, v303);
																									break 'b81;
																								}
																							}
																							v372 = bic_r(v349, v247);
																							v373 = bic_r(v372, v370);
																							v374 = any(&v373);
																							if v374 {
																								v376 = (((v168 as u64)) as *const i64).read_unaligned();
																								v377 = sx64(v229);
																								v378 = ((-1i64 as i32) as i64);
																								v380 = (((a0.wrapping_add(192u64) as u64)) as *const i64).read_unaligned();
																								v381 = i000b632006ceb408(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v373, a0, v354);
																								i8dd132ced3066f56(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v373, a1, 1u32, v376, v170, v377, v378, v380, v381);
																								(v385, v386, v387, v388) = (v373, splat(0u32 as u32), v371, v370);
																								'l88: loop {
																									v389 = any(&v385);
																									if v389 {
																										v392 = clt_r(v386, splat(2u32 as u32));
																										v393 = and_r(v385, v392);
																										v394 = any(&v393);
																										if v394 {
																											'b95: {
																												v398 = ceq_r(v386, splat(0u32 as u32));
																												v399 = bic_r(v393, v398);
																												v401 = (words1(bsl_r(v399, splat(36u32 as u32), splat(34u32 as u32)))[first(&v393) & 15] as u32);
																												v402 = if604afead4244c69(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v393, a0, v227, v401);
																												v404 = ceq_r(v402, splat(4294967295u32 as u32));
																												v405 = and_r(v393, v404);
																												v406 = any(&v405);
																												if v406 {
																													(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v405)] as u32));
																													v410 = bsl_r(v405, splat(12u32 as u32), v387);
																													v411 = orr_r(v388, v405);
																													(v414, v415) = (v411, v410);
																													break 'b95;
																												} else {
																													(v414, v415) = (v388, v387);
																													break 'b95;
																												}
																											}
																											'b98: {
																												v416 = bic_r(v393, v414);
																												v417 = any(&v416);
																												if v417 {
																													v419 = (((v168 as u64)) as *const i64).read_unaligned();
																													v420 = cat_w(v386, R([vdupq_n_u32(0); 1]));
																													id39fc2926bf6a01f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v416, a1, 2u32, v419, v170, v377, v378, v420, cat_w(v402, R([vdupq_n_u32(0); 1])));
																													v423 = i3528d78d41709e38(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v416, a0, a1, v402, a3);
																													v425 = cne_r(v423, splat(4294967295u32 as u32));
																													v426 = and_r(v416, v425);
																													v427 = bsl_r(v426, v423, v415);
																													v428 = orr_r(v414, v426);
																													(v431, v432) = (v428, v427);
																													break 'b98;
																												} else {
																													(v431, v432) = (v414, v415);
																													break 'b98;
																												}
																											}
																											v433 = bic_r(v393, v431);
																											v434 = any(&v433);
																											if v434 {
																												v437 = bsl_r(v433, add_r(v386, splat(1u32 as u32)), v386);
																												(v385, v386, v387, v388) = (v433, v437, v432, v431);
																												continue 'l88;
																											} else {
																												(v361, v362) = (v432, v431);
																												break 'b79;
																											}
																										} else {
																											(v361, v362) = (v387, v388);
																											break 'b79;
																										}
																									} else {
																										(v361, v362) = (v387, v388);
																										break 'b79;
																									}
																								}
																							} else {
																								(v361, v362) = (v371, v370);
																								break 'b79;
																							}
																						} else {
																							(v361, v362) = (v303, v304);
																							break 'b79;
																						}
																					}
																					v363 = any(&v350);
																					if v363 {
																						(((a3 as u64)) as *mut u32).write_unaligned((words1(v227)[last(&v350)] as u32));
																						v441 = bsl_r(v350, splat(13u32 as u32), v361);
																						v442 = orr_r(v362, v350);
																						(v289, v290) = (v442, v441);
																						break 'b64;
																					} else {
																						(v289, v290) = (v362, v361);
																						break 'b64;
																					}
																				} else {
																					(v289, v290) = (v304, v303);
																					break 'b64;
																				}
																			} else {
																				(v289, v290) = (v279, v278);
																				break 'b64;
																			}
																		}
																		v291 = bic_r(v249, v247);
																		v292 = bic_r(v291, v289);
																		v294 = bsl_r(v292, add_r(v229, splat((1i64 as i32) as u32)), v229);
																		(v262, v263, v264) = (v289, v294, v290);
																		break 'b56;
																	} else {
																		(v262, v263, v264) = (v228, v229, v230);
																		break 'b56;
																	}
																}
																v265 = bic_r(v240, v262);
																v266 = any(&v265);
																if v266 {
																	v445 = ib51be9bb061642d8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v265, a0, v193, v227);
																	v446 = bsl_r(v265, v445, v227);
																	(v226, v227, v228, v229, v230) = (v265, v446, v262, v263, v264);
																	continue 'l46;
																} else {
																	(v233, v234) = (v262, v264);
																	break 'b51;
																}
															} else {
																(v233, v234) = (v228, v230);
																break 'b51;
															}
														} else {
															(v233, v234) = (v228, v230);
															break 'b51;
														}
													}
													v235 = bic_r(v218, v233);
													v236 = bsl_r(v235, splat(4294967295u32 as u32), v234);
													v54 = v236;
													break 'b3;
												}
											} else {
												v54 = v217;
												break 'b3;
											}
										} else {
											v54 = v197;
											break 'b3;
										}
									} else {
										v54 = v189;
										break 'b3;
									}
								} else {
									v54 = v162;
									break 'b3;
								}
							} else {
								v54 = v153;
								break 'b3;
							}
						} else {
							v54 = v136;
							break 'b3;
						}
					} else {
						v54 = v119;
						break 'b3;
					}
				}
			} else {
				v54 = splat(v61 as u32);
				break 'b3;
			}
		}
	}
	return v54;
}

/// `chains_place_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic14bd3a22b17f47b(cx: Cx) {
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
	i9ccdde8a34c4fbdc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1575132488067d9(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v44: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v90: R<2>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v138: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v131: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v202: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<2>;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v317: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v319: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: bool;
	let mut v334: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: bool;
	let mut v266: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v352: bool;
	let mut v355: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v368: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(236u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(224u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(232u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 1]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v52);
						v81 = lda_u32(add64(a0, splat64(240u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(420u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 1]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v86);
							v110 = i054a649c2feb8355(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						v131 = bsl_r(v119, v72, v39);
						(v38, v39, v40, v41) = (v119, v131, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v134 = i4a8a2cf354564cdb(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v47, a0, v44, 26u32);
				v135 = bsl_r(v47, v134, splat(4294967295u32 as u32));
				v138 = v135;
				break 'b14;
			} else {
				v138 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v140 = ceq_r(v138, splat(4294967295u32 as u32));
			v141 = and_r(v3, v140);
			v142 = any(&v141);
			if v142 {
				sta_u32(a3, v141, a2);
				(v147, v148) = (v141, 14u32);
				break 'b19;
			} else {
				(v147, v148) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v149 = bic_r(v3, v147);
			v150 = any(&v149);
			if v150 {
				v152 = fla((cx.fp as u64).wrapping_add(1536), 8);
				v153 = i8b554210e986871f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v149, a0, v138, v152, a3);
				v155 = cne_r(v153, splat(4294967295u32 as u32));
				v156 = and_r(v149, v155);
				v157 = bsl_r(v156, v153, splat(v148 as u32));
				v158 = orr_r(v147, v156);
				v159 = bic_r(v149, v158);
				v160 = any(&v159);
				if v160 {
					v165 = add64(a0, splat64(8u64 as u64));
					v166 = lda_u64(v165, v159);
					v167 = add64(a0, splat64(32u64 as u64));
					v168 = lda_u64(v165, v159);
					v169 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v159, v166, v167, v168, a2);
					(v172, v173, v174, v175, v176, v177, v178) = (v159, v169, v158, v157, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v179 = any(&v172);
							if v179 {
								v190 = cne_r(v173, splat(4294967295u32 as u32));
								v191 = and_r(v172, v190);
								v192 = any(&v191);
								if v192 {
									'b35: {
										v195 = i280a5807b4b47951(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v191, a0, v173);
										v196 = ceq_r(v195, R([vdupq_n_u32(0); 1]));
										v197 = v196;
										v198 = bic_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											v202 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v198, a0, v173);
											v207 = bsl_r(v198, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v196);
											v210 = v207;
											break 'b35;
										} else {
											v210 = v196;
											break 'b35;
										}
									}
									'b43: {
										v211 = v210;
										v212 = and_r(v191, v211);
										v213 = bic_r(v191, v212);
										v214 = bic_r(v213, v174);
										v215 = any(&v214);
										if v215 {
											'b46: {
												v217 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v214, a0, v173);
												v220 = cne_r(and_r(v217, splat(65535u32 as u32)), splat(41u32 as u32));
												v221 = and_r(v214, v220);
												v222 = any(&v221);
												if v222 {
													sta_u32(a3, v221, a2);
													v234 = bsl_r(v221, splat(15u32 as u32), v175);
													v235 = orr_r(v174, v221);
													(v238, v239) = (v235, v234);
													break 'b46;
												} else {
													(v238, v239) = (v174, v175);
													break 'b46;
												}
											}
											v240 = bic_r(v214, v212);
											v241 = bic_r(v240, v238);
											v242 = any(&v241);
											if v242 {
												'b59: {
													v245 = ceq_r(v176, splat(0u32 as u32));
													v246 = and_r(v241, v245);
													v247 = any(&v246);
													if v247 {
														v250 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v246, a0, v173);
														v251 = bsl_w(v246, v250, v177);
														v254 = v251;
														break 'b59;
													} else {
														v254 = v177;
														break 'b59;
													}
												}
												'b65: {
													v256 = ceq_r(v176, splat(1u32 as u32));
													v257 = and_r(v241, v256);
													v258 = any(&v257);
													if v258 {
														v260 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v257, a0, v173);
														v261 = bsl_w(v257, v260, v178);
														v264 = v261;
														break 'b65;
													} else {
														v264 = v178;
														break 'b65;
													}
												}
												v266 = bsl_r(v241, add_r(v176, splat(1u32 as u32)), v176);
												(v225, v226, v227, v228, v229) = (v238, v239, v266, v254, v264);
												break 'b43;
											} else {
												(v225, v226, v227, v228, v229) = (v238, v239, v176, v177, v178);
												break 'b43;
											}
										} else {
											(v225, v226, v227, v228, v229) = (v174, v175, v176, v177, v178);
											break 'b43;
										}
									}
									v230 = bic_r(v191, v225);
									v231 = any(&v230);
									if v231 {
										v268 = i2d1ba9bab0c5a08d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v230, a0, a2, v173);
										v269 = bsl_r(v230, v268, v173);
										(v172, v173, v174, v175, v176, v177, v178) = (v230, v269, v225, v226, v227, v228, v229);
										continue 'l25;
									} else {
										(v181, v182, v183, v184, v185) = (v225, v229, v227, v226, v228);
										break 'b30;
									}
								} else {
									(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
									break 'b30;
								}
							} else {
								(v181, v182, v183, v184, v185) = (v174, v178, v176, v175, v177);
								break 'b30;
							}
						}
						v186 = bic_r(v159, v181);
						v187 = any(&v186);
						if v187 {
							'b40: {
								v272 = add64(a0, splat64(208u64 as u64));
								v273 = lda_u64(v272, v186);
								v274 = eq64(v182, v273);
								v275 = v274;
								v276 = and_r(v186, v275);
								v277 = lda_u64(v272, v276);
								v279 = and_r(v274, ne64(v277, splat64((0i64 as i64) as u64)));
								v281 = and_r(v279, ceq_r(v183, splat(3u32 as u32)));
								v282 = add64(a0, splat64(216u64 as u64));
								v283 = lda_u64(v282, v186);
								v284 = eq64(v182, v283);
								v285 = v284;
								v286 = and_r(v186, v285);
								v287 = lda_u64(v282, v286);
								v289 = and_r(v284, ne64(v287, splat64((0i64 as i64) as u64)));
								v290 = clt_r(v183, splat(3u32 as u32));
								v294 = orr_r(v290, ceq_r(orr_r(v281, v289), R([vdupq_n_u32(0); 1])));
								v295 = and_r(v186, v294);
								v296 = any(&v295);
								if v296 {
									sta_u32(a3, v295, a2);
									v300 = bsl_r(v295, splat(15u32 as u32), v184);
									v301 = orr_r(v181, v295);
									(v304, v305) = (v301, v300);
									break 'b40;
								} else {
									(v304, v305) = (v181, v184);
									break 'b40;
								}
							}
							v306 = bic_r(v186, v304);
							v307 = any(&v306);
							if v307 {
								v309 = lda_u64(v165, v306);
								v310 = lda_u64(v165, v306);
								v311 = i0727b201c1cb36d0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v306, v309, v167, v310, a2);
								(v314, v315, v316) = (v306, v311, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v317 = any(&v314);
										if v317 {
											v322 = cne_r(v315, splat(4294967295u32 as u32));
											v323 = and_r(v314, v322);
											v324 = any(&v323);
											if v324 {
												'b64: {
													v327 = i280a5807b4b47951(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v323, a0, v315);
													v328 = ceq_r(v327, R([vdupq_n_u32(0); 1]));
													v329 = v328;
													v330 = bic_r(v323, v329);
													v331 = any(&v330);
													if v331 {
														v334 = if0e058276178d9f7(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v330, a0, v315);
														v339 = bsl_r(v330, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v334, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v328);
														v342 = v339;
														break 'b64;
													} else {
														v342 = v328;
														break 'b64;
													}
												}
												'b70: {
													v343 = v342;
													v344 = and_r(v323, v343);
													v345 = bic_r(v323, v344);
													v346 = bic_r(v345, v304);
													v347 = any(&v346);
													if v347 {
														'b71: {
															v350 = cge_r(v316, splat(2u32 as u32));
															v351 = and_r(v346, v350);
															v352 = any(&v351);
															if v352 {
																v360 = lda_u64(add64(a0, splat64(168u64 as u64)), v351);
																v361 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
																v362 = i9a9401d0a7979684(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, a0, v315);
																i489292cb355794aa(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v351, a1, 8u32, v360, v361, v185, v182, v362, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v368 = bsl_r(v346, add_r(v316, splat(1u32 as u32)), v316);
														v355 = v368;
														break 'b70;
													} else {
														v355 = v316;
														break 'b70;
													}
												}
												v356 = bic_r(v323, v304);
												v357 = any(&v356);
												if v357 {
													v370 = i2d1ba9bab0c5a08d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v356, a0, a2, v315);
													v371 = bsl_r(v356, v370, v315);
													(v314, v315, v316) = (v356, v371, v355);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v319 = bsl_r(v306, splat(4294967295u32 as u32), v305);
									v163 = v319;
									break 'b24;
								}
							} else {
								v163 = v305;
								break 'b24;
							}
						} else {
							v163 = v184;
							break 'b24;
						}
					}
				} else {
					v163 = v157;
					break 'b24;
				}
			} else {
				v163 = splat(v148 as u32);
				break 'b24;
			}
		}
		return v163;
	}
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic19d36c7e4d166d6(cx: Cx) {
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
	if9ac11aa55ef9052(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_runs_cap`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d2aee8a5db0905(cx: Cx, k: R<1>, a0: u64, a1: u64) -> u32 {
	let mut v5: R<1>;
	let mut v9: u32;
	let mut v12: u64;
	let mut v13: u64;
	let mut v23: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v29: u64;
	let mut v33: bool;
	'b4: {
		v5 = k;
		v9 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u64 < a1)) {
			(v12, v13) = (0u64, a1);
			'l3: loop {
				'b7: {
					v17 = v12.wrapping_add(v13.wrapping_sub(v12).wrapping_add(1u64).checked_div(2u64).unwrap_or(0));
					v18 = i73416d4a4770efb4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v5, a0, v9, v17);
					if ((320u64.wrapping_add(v18.wrapping_sub(320u64)) <= a1)) {
						(v31, v32) = (v17, v13);
						break 'b7;
					} else {
						v29 = v17.wrapping_sub(1u64);
						(v31, v32) = (v12, v29);
						break 'b7;
					}
				}
				v33 = any(&v5);
				if v33 {
					if ((v31 < v32)) {
						(v12, v13) = (v31, v32);
						continue 'l3;
					} else {
						v23 = v31;
						break 'b4;
					}
				} else {
					v23 = v31;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return ((v23 as u32));
}

/// `k0_pass_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1d3466b64617e14(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i10ceaea0f7c2b105(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic1ec2768745c4582(cx: Cx, k: R<1>, a0: u64) -> R<2> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v94: R<2>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	v2 = k;
	v12 = 0u32;
	v14 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v15 = fla((cx.fp as u64).wrapping_add(1280), 4);
	{ let i = words1(iota(0)); stj_u32(v2, splat(v14 as u32), |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v12 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = i950717e343e8db35(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, splat64(a0 as u64), v15, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(16 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v94;
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic2133430be5a3726(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v27: R<1>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v15 == 4294967295u32)) {
			v27 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v19 = fla((cx.fp as u64).wrapping_add(8960), 368);
			v20 = (cx.fp as u64).wrapping_add(20736);
			icd497796896c8c85(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, a0, v15, 0u32, a1, 1u32, a2);
			v22 = (cx.fp as u64).wrapping_add(64512);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 368);
			cpy(at((cx.fp as u64).wrapping_add(8960), iota(0), 368), [(v20 as u64); 16], &v1, 368);
			v25 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v1, v19);
			(v29, v30, v31, v32, v33) = (v1, v25, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v34 = any(&v29);
				if v34 {
					v37 = cne_r(v30, splat(4294967295u32 as u32));
					v38 = and_r(v29, v37);
					v39 = any(&v38);
					if v39 {
						'b11: {
							v42 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							v43 = fla((cx.fp as u64).wrapping_add(40192), 80);
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v42);
							v45 = fla((cx.fp as u64).wrapping_add(52224), 80);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v47 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(2u32 as u32));
							v48 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v15, v30);
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, a0, v48);
							cpyb((cx.fp as u64).wrapping_add(40192), (cx.fp as u64).wrapping_add(52224), &v38, 80);
							v51 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(43520), ..cx }, v38, v43, v30, splat(3u32 as u32));
							v52 = (!a3);
							if v52 {
								v55 = lt64s(splat64(a4 as u64), v47);
								v56 = eq64(splat64(a4 as u64), v47);
								v61 = bsl_r(v38, ceq_r(orr_r(v55, and_r(v56, lt64s(splat64(a5 as u64), v51))), R([vdupq_n_u32(0); 1])), splat(if v52 { u32::MAX } else { 0 }));
								v64 = v61;
								break 'b11;
							} else {
								v64 = splat(if v52 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v65 = v64;
							v66 = and_r(v38, v65);
							v67 = bic_r(v38, v66);
							v68 = any(&v67);
							if v68 {
								'b17: {
									v70 = ceq_r(v31, splat(4294967295u32 as u32));
									v71 = v70;
									v72 = bic_r(v67, v71);
									v73 = any(&v72);
									if v73 {
										v80 = lt64s(v47, v32);
										v81 = eq64(v47, v32);
										v85 = bsl_r(v72, orr_r(v80, and_r(v81, lt64s(v51, v33))), v70);
										v88 = v85;
										break 'b17;
									} else {
										v88 = v70;
										break 'b17;
									}
								}
								v89 = v88;
								v90 = and_r(v67, v89);
								v91 = bsl_r(v90, v30, v31);
								v92 = bsl_w(v90, v47, v32);
								v93 = bsl_w(v90, v51, v33);
								(v76, v77, v78) = (v91, v92, v93);
								break 'b16;
							} else {
								(v76, v77, v78) = (v31, v32, v33);
								break 'b16;
							}
						}
						if v39 {
							v95 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v38, v19);
							v96 = bsl_r(v38, v95, v30);
							(v29, v30, v31, v32, v33) = (v38, v96, v76, v77, v78);
							continue 'l4;
						} else {
							v27 = v76;
							break 'b3;
						}
					} else {
						v27 = v31;
						break 'b3;
					}
				} else {
					v27 = v31;
					break 'b3;
				}
			}
		}
	}
	return v27;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic222283f9afbd917(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	v1 = k;
	v8 = icb311cbd66d6183c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = iab052b3f3eb76406(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 0u32, 1u32, a3);
	v14 = clt_r(v12, splat(1u32 as u32));
	v15 = bic_r(v1, v14);
	return bsl_r(v15, v12, splat(1u32 as u32));
}

/// `consolidate_passes`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic234a935dc683b8a(cx: Cx) {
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
	i97a8014c0b4d6268(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_filter_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic26eb3f94772ccc8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_source_write_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic29be1c576dbf9f9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v145: R<1>;
	let mut v148: R<1>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = i73f7070d67a508e5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = ib39937a8f77e561c(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `layer_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic29f372855bdb58c(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v4 = fla((cx.fp as u64).wrapping_add(3072), 4);
		v5 = fla((cx.fp as u64).wrapping_add(3328), 4);
		v6 = ib97cce378f66d69c(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, a0, a1, v4, v5);
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = lda_u64(a0, v8);
			v12 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(3072)) as *const u32).add(16 * r))));
			v13 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(3328)) as *const u32).add(16 * r))));
			v14 = ic3e85c8e05dae73d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, v11, v12, v13, a2);
			v15 = bsl_r(v8, v14, v6);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v6;
			break 'b3;
		}
	}
	return v18;
}

/// `order_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic304350b66ea354d(cx: Cx) {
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
	i97cd9772e5586dd7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_enckeys_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic362a9fb6b5de32a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	v2 = k;
	v9 = fla((cx.fp as u64).wrapping_add(7424), 216);
	v10 = fla((cx.fp as u64).wrapping_add(14336), 216);
	i111e68a4014ebf64(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
	v12 = fla((cx.fp as u64).wrapping_add(52736), 216);
	cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(52736), &v2, 216);
	cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14336), &v2, 216);
	v15 = fla((cx.fp as u64).wrapping_add(21248), 64);
	v16 = a1.wrapping_add(4u64);
	v17 = (((v16 as u64)) as *const u32).read_unaligned();
	v18 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v17);
	v19 = fla((cx.fp as u64).wrapping_add(7636), 216);
	v20 = ld_u32(((cx.fp as u64).wrapping_add(7636)) as *const u8, iota(0), 216);
	v21 = fla((cx.fp as u64).wrapping_add(23296), 64);
	i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v18, v20);
	v23 = fla((cx.fp as u64).wrapping_add(35840), 64);
	cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(35840), &v2, 64);
	cpyb((cx.fp as u64).wrapping_add(21248), (cx.fp as u64).wrapping_add(23296), &v2, 64);
	v26 = (((v16 as u64)) as *const u32).read_unaligned();
	v27 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v26);
	v28 = fla((cx.fp as u64).wrapping_add(25600), 104);
	v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
	v32 = fla((cx.fp as u64).wrapping_add(32768), 64);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v34 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v36 = lda_u32(add64(v34, splat64(4u64 as u64)), v2);
	v37 = fla((cx.fp as u64).wrapping_add(28928), 104);
	i95e8986639c9f3f2(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, splat64(v31 as u64), v9, v36);
	v39 = fla((cx.fp as u64).wrapping_add(58880), 104);
	cpyb((cx.fp as u64).wrapping_add(28928), (cx.fp as u64).wrapping_add(58880), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(28928), &v2, 104);
	cpyb((cx.fp as u64).wrapping_add(32768), (cx.fp as u64).wrapping_add(21248), &v2, 64);
	v43 = ld_u64(((cx.fp as u64).wrapping_add(32768)) as *const u8, iota(0), 64);
	v45 = lda_u32(add64(v43, splat64(8u64 as u64)), v2);
	v47 = cne_r(v45, splat(0u32 as u32));
	v48 = bic_r(v2, v47);
	v49 = fla((cx.fp as u64).wrapping_add(25676), 104);
	v50 = ld_u32(((cx.fp as u64).wrapping_add(25676)) as *const u8, iota(0), 104);
	v51 = mul_r(splat(2u32 as u32), v50);
	v52 = fla((cx.fp as u64).wrapping_add(25692), 104);
	v53 = ld_u32(((cx.fp as u64).wrapping_add(25692)) as *const u8, iota(0), 104);
	return bsl_r(v48, mul_r(v51, v53), splat(0u32 as u32));
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic39a098b853ecdfa(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v21: R<1>;
	let mut v29: u64;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v34: u32;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: u32;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: u64;
	let mut v85: u64;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: u64;
	let mut v96: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v110: R<1>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v147: u32;
	let mut v149: u32;
	let mut v154: u32;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u32;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v172: R<2>;
	v21 = k;
	v29 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
	v30 = fla((cx.fp as u64).wrapping_add(6216), 80);
	v31 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
	{ let i = words1(iota(0)); stj_u64(v21, splat64(v31 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
	v34 = (((v29.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v34 == 810440018u32)) {
		'b5: {
			v37 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v39 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v41 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words1(iota(0)); stj_u64(v21, splat64(v29 as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v47 = (((v29.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v48 = (v47 == 809911634u32);
			if v48 {
				v128 = (((v29.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v129 = (v128 > 0u32);
				v132 = v129;
				break 'b5;
			} else {
				v132 = v48;
				break 'b5;
			}
		}
		'b8: {
			if v132 {
				v135 = (((v29.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v138 = v135;
				break 'b8;
			} else {
				v138 = 4294967295u32;
				break 'b8;
			}
		}
		'b11: {
			{ let i = words1(iota(0)); stj_u32(v21, splat(v138 as u32), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v140 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v141 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v142 = i4340a171175e1645(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, v141);
			{ let i = words1(iota(0)); stj_u32(v21, v142, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v144 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v145 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v147 = (((v29.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v149 = (((v29.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v147 < v149)) {
				v154 = v147;
				break 'b11;
			} else {
				v154 = v149;
				break 'b11;
			}
		}
		{ let i = words1(iota(0)); stj_u32(v21, add_r(v145, splat(v154 as u32)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v157 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v158 = v29.wrapping_add(344u64);
		v159 = (((v158 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v159 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v161 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v163 = (((v29.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v163 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v165 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v158.wrapping_add(48u64) as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6176), 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v170 = fla((cx.fp as u64).wrapping_add(6184), 80);
		{ let i = words1(iota(0)); stj_u32(v21, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v21, 80);
		return ;
	} else {
		v50 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words1(iota(0)); stj_u8(v21, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v52 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v54 = (((v29.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v54 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v58 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v60 = (((v29.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v60 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v64 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v66 = (((v29.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v29.wrapping_add(((v66 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v70 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v71 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v73 = lda_u32(add64(v71, splat64(8u64 as u64)), v21);
		{ let i = words1(iota(0)); stj_u32(v21, v73, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v75 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v77 = (((v29.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v77 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v79 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = and_r(v21, v82);
		v84 = v29.wrapping_add(392u64);
		v85 = (((base_on(&v83, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		v88 = and_r(v81, splat(if ((v85 != 0u64)) { u32::MAX } else { 0 }));
		v89 = and_r(v21, v88);
		v90 = bic_r(v21, v88);
		v91 = (((base_on(&v89, (v84 as u64)) as u64)) as *const u64).read_unaligned();
		{ let i = words1(iota(0)); stj_u64(v21, bsl_w(v90, splat64(0u64 as u64), splat64(v29.wrapping_add(((v91 as u64))) as u64)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v96 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v97 = i2409ab61d1ea4511(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, v29);
		{ let i = words1(iota(0)); stj_u32(v21, splat(v97 as u32), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v99 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v100 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v102 = lda_u32(add64(v100, splat64(4u64 as u64)), v21);
		v105 = cne_r(and_r(v102, splat(64u32 as u32)), splat(0u32 as u32));
		v106 = and_r(v21, v105);
		v107 = bic_r(v21, v105);
		v108 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v110 = lda_u32(add64(v108, splat64(208u64 as u64)), v106);
		{ let i = words1(iota(0)); stj_u32(v21, bsl_r(v107, splat(4294967295u32 as u32), v110), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v114 = v29.wrapping_add(432u64);
		v115 = (((v114 as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v115 as u32), |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v117 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v119 = (((v29.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		{ let i = words1(iota(0)); stj_u32(v21, splat(v119 as u32), |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v121 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v114.wrapping_add(48u64) as u64), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v124 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v21, 80);
		return ;
	}
}

/// `extra_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ac659b6b6397f6(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: u32;
	let mut v22: u32;
	let mut v25: u32;
	let mut v31: R<1>;
	let mut v37: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v44: u8;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: u32;
	let mut v60: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, v8, v5);
			'l3: loop {
				'b9: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					if ((v25 == 32u32)) {
						v37 = if any(&v16) { v18.wrapping_sub(1u32) } else { v18 };
						if ((v18 == 0u32)) {
							v44 = (((base_on(&v16, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
							v46 = if any(&v16) { ((v44 as u32)) } else { v19 };
							v47 = orr_r(v20, v16);
							(v50, v51, v52) = (v47, v37, v46);
							break 'b9;
						} else {
							(v50, v51, v52) = (v20, v37, v19);
							break 'b9;
						}
					} else {
						(v50, v51, v52) = (v20, v18, v19);
						break 'b9;
					}
				}
				v53 = bic_r(v16, v50);
				v54 = any(&v53);
				if v54 {
					v57 = if any(&v53) { v17.wrapping_add(1u32) } else { v17 };
					if v54 {
						v60 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v57 < v60)) {
							(v16, v17, v18, v19, v20) = (v53, v57, v51, v52, v50);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v50, v51, v52);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v50, v51, v52);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v50, v51, v52);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, v8);
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return (if any(&v31) { v29 } else { v30 });
}

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3ad4cab15aa2f66(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<1>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `k0_pass_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic3cccb82a65cc24f(cx: Cx) {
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
	if7091df8616e9ac0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

