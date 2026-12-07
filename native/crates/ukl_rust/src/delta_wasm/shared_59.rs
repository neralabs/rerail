//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `sk_decode_in`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7b7d7c745fd2210(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<2> {
	let mut v11: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<2>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<4>;
	let mut v88: R<4>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v131: bool;
	let mut v137: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v185: u64;
	let mut v186: R<4>;
	let mut v188: R<4>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v146: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v159: u64;
	let mut v160: R<4>;
	let mut v163: u64;
	let mut v164: u32;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v203: R<2>;
	let mut v199: bool;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: R<2>;
	let mut v484: R<2>;
	let mut v487: R<2>;
	let mut v209: R<2>;
	let mut v210: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v231: R<2>;
	let mut v232: u64;
	let mut v233: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v211: u64;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v219: R<2>;
	let mut v236: bool;
	let mut v304: R<4>;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v223: u32;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v316: bool;
	let mut v310: bool;
	let mut v249: R<4>;
	let mut v250: bool;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v329: R<4>;
	let mut v330: R<4>;
	let mut v331: R<4>;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v345: u64;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v422: R<2>;
	let mut v423: u64;
	let mut v424: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v269: R<4>;
	let mut v270: R<4>;
	let mut v271: u64;
	let mut v274: R<4>;
	let mut v277: u64;
	let mut v280: R<4>;
	let mut v281: u64;
	let mut v286: R<4>;
	let mut v365: R<2>;
	let mut v366: u64;
	let mut v405: u32;
	let mut v427: bool;
	let mut v367: bool;
	let mut v406: u64;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: bool;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v288: u64;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: bool;
	let mut v414: u32;
	let mut v440: R<4>;
	let mut v441: bool;
	let mut v431: R<2>;
	let mut v432: bool;
	let mut v375: R<4>;
	let mut v376: R<4>;
	let mut v377: R<4>;
	let mut v378: i64;
	let mut v379: u64;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v445: R<2>;
	let mut v448: R<2>;
	let mut v385: u64;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: bool;
	let mut v460: R<4>;
	let mut v461: u64;
	let mut v464: R<4>;
	let mut v465: R<4>;
	let mut v470: R<4>;
	let mut v472: u64;
	'b5: {
		v11 = k;
		v37 = fla((fp as u64).wrapping_add(1280), 24);
		zrob((fp as u64).wrapping_add(1280), &v11, 24);
		stj_u64(v11, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(1280)).wrapping_add(j as u64 * 24)) as *mut u8);
		v40 = fla((fp as u64).wrapping_add(1288), 24);
		stj_u32(v11, splat(a2 as u32), |j| (((fp as u64).wrapping_add(1288)).wrapping_add(j as u64 * 24)) as *mut u8);
		v42 = fla((fp as u64).wrapping_add(1292), 24);
		stj_u32(v11, splat(a3 as u32), |j| (((fp as u64).wrapping_add(1292)).wrapping_add(j as u64 * 24)) as *mut u8);
		v44 = fla((fp as u64).wrapping_add(1296), 24);
		stj_u8(v11, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(1296)).wrapping_add(j as u64 * 24)) as *mut u8);
		v46 = i026cdd93d259765b(cx, fp.wrapping_add(4608), v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = i026cdd93d259765b(cx, fp.wrapping_add(4608), v51, v37);
				v55 = v54;
				ia044eaf466229b48(cx, fp.wrapping_add(4608), v51, a0);
				v57 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = i026cdd93d259765b(cx, fp.wrapping_add(4608), v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words2(v67)[last(&v51)] as u8));
						if v52 {
							v73 = v63.wrapping_add(1u32);
							if v52 {
								if ((v73 < 256u32)) {
									v63 = v73;
									continue 'l6;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				if v52 {
					v81 = 0u32;
					'l14: loop {
						v82 = a0.wrapping_add(336u64);
						v85 = v82.wrapping_add((((v81 as u64)).wrapping_mul(4u64)));
						v86 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words2((lo::<2, 4>(eor_r(v88, sub64(R([vdupq_n_u32(0); 4]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
						if v52 {
							v107 = v81.wrapping_add(1u32);
							if v52 {
								if ((v107 < 256u32)) {
									v81 = v107;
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
			v96 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v51, v37);
			v97 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
			v100 = and_r(v51, v99);
			v101 = orr_r(v50, v100);
			v102 = bic_r(v51, v101);
			v103 = any(&v102);
			if v103 {
				'b30: {
					v116 = ceq_r(v55, splat(0u32 as u32));
					v117 = and_r(v102, v116);
					v118 = bic_r(v102, v116);
					v119 = any(&v117);
					if v119 {
						v123 = lt64(splat64(64u64 as u64), v96);
						v124 = and_r(v117, v123);
						v125 = orr_r(v101, v124);
						v126 = bic_r(v117, v125);
						v127 = any(&v126);
						if v127 {
							(v135, v136) = (v126, 0u32);
							'l31: loop {
								v137 = any(&v135);
								if v137 {
									v141 = lt64(splat64(((v136 as u64)) as u64), v96);
									v142 = and_r(v135, v141);
									v143 = any(&v142);
									if v143 {
										v146 = a0.wrapping_add(1360u64);
										v149 = v146.wrapping_add((((v136 as u64)).wrapping_mul(16u64)));
										v150 = v149.wrapping_add(0u64);
										v151 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										(((v150 as u64)) as *mut i64).write_unaligned((l64(eor_r(v153, sub64(R([vdupq_n_u32(0); 4]), and_r(v151, splat64(1u64 as u64)))))[last(&v142)] as i64));
										v159 = v149.wrapping_add(8u64);
										v160 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v142, v37);
										(((v159 as u64)) as *mut i64).write_unaligned((l64(v160)[last(&v142)] as i64));
										v163 = a0.wrapping_add(16u64);
										v164 = v136.wrapping_add(1u32);
										(((v163 as u64)) as *mut u64).write_unaligned(((v164 as u64)));
										v167 = bic_r(v142, v125);
										v168 = any(&v167);
										if v168 {
											(v135, v136) = (v167, v164);
											continue 'l31;
										} else {
											v130 = v125;
											break 'b30;
										}
									} else {
										v130 = v125;
										break 'b30;
									}
								} else {
									v130 = v125;
									break 'b30;
								}
							}
						} else {
							v130 = v125;
							break 'b30;
						}
					} else {
						v130 = v101;
						break 'b30;
					}
				}
				'b38: {
					v131 = any(&v118);
					if v131 {
						'b43: {
							v174 = ceq_r(v55, splat(1u32 as u32));
							v175 = and_r(v118, v174);
							v176 = bic_r(v118, v174);
							v177 = any(&v175);
							if v177 {
								'b50: {
									v185 = a0.wrapping_add(24u64);
									v186 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v175, v37);
									v188 = shr64(v186, (1u64 as u32) % 64);
									(((v185 as u64)) as *mut i64).write_unaligned((l64(eor_r(v188, sub64(R([vdupq_n_u32(0); 4]), and_r(v186, splat64(1u64 as u64)))))[last(&v175)] as i64));
									if ((!a4)) {
										'b54: {
											if v177 {
												(v209, v210) = (v175, 0u32);
												'l53: loop {
													v211 = a0.wrapping_add(2384u64);
													if any(&v209) { (((v211.wrapping_add((((v210 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32); }
													v216 = bic_r(v209, v130);
													v217 = any(&v216);
													if v217 {
														v223 = v210.wrapping_add(1u32);
														if v217 {
															if ((v223 < 4096u32)) {
																(v209, v210) = (v216, v223);
																continue 'l53;
															} else {
																break 'b54;
															}
														} else {
															break 'b54;
														}
													} else {
														break 'b54;
													}
												}
											} else {
												break 'b54;
											}
										}
										v219 = bic_r(v175, v130);
										v203 = v219;
										break 'b50;
									} else {
										v203 = v175;
										break 'b50;
									}
								}
								v204 = a0.wrapping_add(32u64);
								v205 = a0.wrapping_add(40u64);
								if any(&v203) { (((v205 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v203) { (((v204 as u64)) as *mut u64).write_unaligned(0u64); }
								(v231, v232, v233, v234, v235) = (v203, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l55: loop {
									'b68: {
										v236 = any(&v231);
										if v236 {
											v244 = lt64(splat64(v232 as u64), v96);
											v245 = and_r(v231, v244);
											v246 = any(&v245);
											if v246 {
												'b84: {
													v249 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v245, v37);
													v250 = (v232 > 0u64);
													if v250 {
														v254 = bsl_r(v245, eq64(v249, splat64(0u64 as u64)), splat(if v250 { u32::MAX } else { 0 }));
														v257 = v254;
														break 'b84;
													} else {
														v257 = splat(if v250 { u32::MAX } else { 0 });
														break 'b84;
													}
												}
												'b99: {
													v261 = orr_r(v257, ge64(v249, sub64(splat64(4096u64 as u64), v233)));
													v262 = and_r(v245, v261);
													v263 = bsl_r(v262, splat(if false { u32::MAX } else { 0 }), v234);
													v264 = orr_r(v235, v262);
													v265 = bic_r(v245, v264);
													v266 = any(&v265);
													if v266 {
														v269 = bsl_w(v265, add64(v233, v249), v233);
														v270 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v265, v37);
														v271 = a0.wrapping_add(2384u64);
														v274 = add64(splat64(v271 as u64), mul64(v269, splat64(4u64 as u64)));
														sta_u32(v274, v265, (lo::<2, 4>(v270)));
														v277 = (((v204 as u64)) as *const u64).read_unaligned();
														(((v204 as u64)) as *mut u64).write_unaligned(v277.wrapping_add(1u64));
														v280 = mul64(v270, v270);
														v281 = (((v205 as u64)) as *const u64).read_unaligned();
														(((v205 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v281 as u64), v280))[last(&v265)] as u64));
														v286 = v269;
														break 'b99;
													} else {
														v286 = v233;
														break 'b99;
													}
												}
												if v266 {
													v288 = v232.wrapping_add(1u64);
													(v231, v232, v233, v234, v235) = (v265, v288, v286, v263, v264);
													continue 'l55;
												} else {
													(v238, v239) = (v264, v263);
													break 'b68;
												}
											} else {
												(v238, v239) = (v235, v234);
												break 'b68;
											}
										} else {
											(v238, v239) = (v235, v234);
											break 'b68;
										}
									}
									v240 = bic_r(v203, v238);
									v241 = any(&v240);
									if v241 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v197, v198) = (v239, v238);
										break 'b43;
									} else {
										(v197, v198) = (v239, v238);
										break 'b43;
									}
								}
							} else {
								(v197, v198) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v199 = any(&v176);
						if v199 {
							'b63: {
								v298 = ceq_r(v55, splat(2u32 as u32));
								v299 = and_r(v176, v298);
								v300 = bic_r(v176, v298);
								v301 = any(&v299);
								if v301 {
									v304 = fla((fp as u64).wrapping_add(2560), 24);
									cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(1280), &v299, 24);
									(v312, v313, v314, v315) = (v299, 0u64, v197, v198);
									'l62: loop {
										'b81: {
											v316 = any(&v312);
											if v316 {
												v324 = lt64(splat64(v313 as u64), v96);
												v325 = and_r(v312, v324);
												v326 = any(&v325);
												if v326 {
													v329 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v325, v37);
													v330 = v329;
													v331 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v325, v37);
													v332 = ge64s(v330, splat64((0i64 as i64) as u64));
													v337 = ceq_r(and_r(v332, lt64(v330, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 2]));
													v338 = and_r(v325, v337);
													v339 = bsl_r(v338, splat(if false { u32::MAX } else { 0 }), v314);
													v340 = orr_r(v315, v338);
													v341 = bic_r(v325, v340);
													v342 = any(&v341);
													if v342 {
														v345 = v313.wrapping_add(1u64);
														(v312, v313, v314, v315) = (v341, v345, v339, v340);
														continue 'l62;
													} else {
														(v318, v319) = (v340, v339);
														break 'b81;
													}
												} else {
													(v318, v319) = (v315, v314);
													break 'b81;
												}
											} else {
												(v318, v319) = (v315, v314);
												break 'b81;
											}
										}
										v320 = bic_r(v299, v318);
										v321 = any(&v320);
										if v321 {
											v348 = lt64(splat64(1024u64 as u64), v96);
											v349 = v348;
											v350 = bic_r(v320, v349);
											v351 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
											v354 = orr_r(v348, ceq_r(v351, R([vdupq_n_u32(0); 2])));
											v355 = and_r(v320, v354);
											v356 = bsl_r(v355, splat(if false { u32::MAX } else { 0 }), v319);
											v357 = orr_r(v318, v355);
											v358 = bic_r(v320, v357);
											v359 = any(&v358);
											if v359 {
												ie4f57b4c7c9eb137(cx, fp.wrapping_add(4608), v358, a0);
												(v365, v366) = (v358, 0u64);
												'l100: loop {
													v367 = any(&v365);
													if v367 {
														v370 = lt64(splat64(v366 as u64), v96);
														v371 = and_r(v365, v370);
														v372 = any(&v371);
														if v372 {
															v375 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v371, v304);
															v376 = v375;
															v377 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v371, v304);
															v378 = (l64(v376)[first(&v371) & 7] as i64);
															v379 = (l64(v377)[first(&v371) & 7] as u64);
															i0ca0d278053a0189(cx, fp.wrapping_add(4608), v371, a0, v378, v379);
															v381 = bic_r(v371, v357);
															v382 = any(&v381);
															if v382 {
																v385 = v366.wrapping_add(1u64);
																(v365, v366) = (v381, v385);
																continue 'l100;
															} else {
																(v308, v309) = (v356, v357);
																break 'b63;
															}
														} else {
															(v308, v309) = (v356, v357);
															break 'b63;
														}
													} else {
														(v308, v309) = (v356, v357);
														break 'b63;
													}
												}
											} else {
												(v308, v309) = (v356, v357);
												break 'b63;
											}
										} else {
											(v308, v309) = (v319, v318);
											break 'b63;
										}
									}
								} else {
									(v308, v309) = (v197, v198);
									break 'b63;
								}
							}
							v310 = any(&v300);
							if v310 {
								'b91: {
									v389 = ceq_r(v55, splat(3u32 as u32));
									v390 = and_r(v300, v389);
									v391 = bic_r(v300, v389);
									v392 = any(&v390);
									if v392 {
										'b98: {
											if ((!a4)) {
												if v392 {
													v405 = 0u32;
													'l101: loop {
														v406 = a0.wrapping_add(51536u64);
														(((v406.wrapping_add((((v405 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v392 {
															v414 = v405.wrapping_add(1u32);
															if v392 {
																if ((v414 < 8192u32)) {
																	v405 = v414;
																	continue 'l101;
																} else {
																	(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
																	break 'b98;
																}
															} else {
																(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
																break 'b98;
															}
														} else {
															(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
															break 'b98;
														}
													}
												} else {
													(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
													break 'b98;
												}
											} else {
												(v422, v423, v424, v425, v426) = (v390, 0u64, splat64(0u64 as u64), v308, v309);
												break 'b98;
											}
										}
										'l98: loop {
											'b112: {
												v427 = any(&v422);
												if v427 {
													v435 = lt64(splat64(v423 as u64), v96);
													v436 = and_r(v422, v435);
													v437 = any(&v436);
													if v437 {
														'b125: {
															v440 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v436, v37);
															v441 = (v423 > 0u64);
															if v441 {
																v445 = bsl_r(v436, eq64(v440, splat64(0u64 as u64)), splat(if v441 { u32::MAX } else { 0 }));
																v448 = v445;
																break 'b125;
															} else {
																v448 = splat(if v441 { u32::MAX } else { 0 });
																break 'b125;
															}
														}
														'b128: {
															v452 = orr_r(v448, ge64(v440, sub64(splat64(8192u64 as u64), v424)));
															v453 = and_r(v436, v452);
															v454 = bsl_r(v453, splat(if false { u32::MAX } else { 0 }), v425);
															v455 = orr_r(v426, v453);
															v456 = bic_r(v436, v455);
															v457 = any(&v456);
															if v457 {
																v460 = bsl_w(v456, add64(v424, v440), v424);
																v461 = a0.wrapping_add(51536u64);
																v464 = add64(splat64(v461 as u64), mul64(v460, splat64(4u64 as u64)));
																v465 = ibc35766ef2689546(cx, fp.wrapping_add(4608), v456, v37);
																sta_u32(v464, v456, (lo::<2, 4>(v465)));
																v470 = v460;
																break 'b128;
															} else {
																v470 = v424;
																break 'b128;
															}
														}
														if v457 {
															v472 = v423.wrapping_add(1u64);
															(v422, v423, v424, v425, v426) = (v456, v472, v470, v454, v455);
															continue 'l98;
														} else {
															(v429, v430) = (v455, v454);
															break 'b112;
														}
													} else {
														(v429, v430) = (v426, v425);
														break 'b112;
													}
												} else {
													(v429, v430) = (v426, v425);
													break 'b112;
												}
											}
											v431 = bic_r(v390, v429);
											v432 = any(&v431);
											if v432 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v398, v399) = (v430, v429);
												break 'b91;
											} else {
												(v398, v399) = (v430, v429);
												break 'b91;
											}
										}
									} else {
										(v398, v399) = (v308, v309);
										break 'b91;
									}
								}
								v400 = bsl_r(v391, splat(if false { u32::MAX } else { 0 }), v398);
								v401 = orr_r(v399, v391);
								(v180, v181) = (v401, v400);
								break 'b38;
							} else {
								(v180, v181) = (v309, v308);
								break 'b38;
							}
						} else {
							(v180, v181) = (v198, v197);
							break 'b38;
						}
					} else {
						(v180, v181) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v182 = bic_r(v102, v180);
				v183 = any(&v182);
				if v183 {
					v481 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 2]));
					v482 = v481;
					v483 = and_r(v182, v482);
					v484 = ld_u32(((fp as u64).wrapping_add(1288)) as *const u8, iota(0), 24);
					v487 = bsl_r(v182, and_r(v481, ceq_r(v484, splat(a3 as u32))), v181);
					v61 = v487;
					break 'b5;
				} else {
					v61 = v181;
					break 'b5;
				}
			} else {
				v61 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v61 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v61;
}

/// `chains_scan_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7bb0160f506a01b(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i430d2c608c83f97e(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `house_adds`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7db5bcce6728723(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: u32;
	let mut v49: R<2>;
	let mut v97: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v61: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v67: i64;
	let mut v70: R<2>;
	let mut v73: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v92: u32;
	let mut v99: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v104: u64;
	let mut v110: i32;
	let mut v111: bool;
	let mut v112: bool;
	let mut v84: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v179: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v182: R<4>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: u64;
	let mut v191: u64;
	let mut v194: R<4>;
	let mut v196: R<4>;
	let mut v198: R<4>;
	let mut v200: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v142: i64;
	let mut v144: R<2>;
	let mut v145: u32;
	let mut v146: R<2>;
	let mut v149: R<4>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v168: u32;
	let mut v213: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v160: u32;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: u32;
	let mut v235: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: R<4>;
	let mut v247: u32;
	let mut v248: R<2>;
	let mut v251: R<4>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v270: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v262: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v23, v24, v25, v26) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v27 = any(&v23);
			if v27 {
				v35 = clt_r(splat(v24 as u32), a5);
				v36 = and_r(v23, v35);
				v37 = any(&v36);
				if v37 {
					'b12: {
						if v37 {
							(v42, v43, v44) = (v36, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b23: {
									v45 = v43;
									v46 = and_r(v42, v45);
									v47 = any(&v46);
									if v47 {
										v61 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v62 = 8u32.wrapping_mul(v44);
										v66 = (((a1.wrapping_add(((v61.wrapping_add(v62) as u64))) as u64)) as *const u64).read_unaligned();
										v67 = (v66 as i64);
										v70 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v62 as u32));
										v73 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v46, v70), 1);
										v76 = bsl_r(v46, eq64(splat64(v67 as u64), v73), v43);
										v79 = v76;
										break 'b23;
									} else {
										v79 = v43;
										break 'b23;
									}
								}
								v80 = bsl_r(v42, v79, v43);
								v81 = bic_r(v42, v25);
								v82 = any(&v81);
								if v82 {
									v84 = v44.wrapping_add(1u32);
									if v82 {
										if ((v84 < 4u32)) {
											(v42, v43, v44) = (v81, v80, v84);
											continue 'l11;
										} else {
											v49 = v80;
											break 'b12;
										}
									} else {
										v49 = v80;
										break 'b12;
									}
								} else {
									v49 = v80;
									break 'b12;
								}
							}
						} else {
							v49 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v50 = bic_r(v36, v25);
					v51 = v49;
					v52 = and_r(v50, v51);
					v53 = bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v26);
					v54 = orr_r(v25, v52);
					v55 = bic_r(v36, v54);
					v56 = any(&v55);
					if v56 {
						v92 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26) = (v55, v92, v54, v53);
						continue 'l1;
					} else {
						(v29, v30) = (v54, v53);
						break 'b6;
					}
				} else {
					(v29, v30) = (v25, v26);
					break 'b6;
				}
			} else {
				(v29, v30) = (v25, v26);
				break 'b6;
			}
		}
		'b15: {
			v31 = bic_r(v4, v29);
			v32 = any(&v31);
			if v32 {
				'b22: {
					if v32 {
						if ((0u32 < a3)) {
							(v99, v100, v101, v102) = (v31, 0u32, v29, v30);
							'l24: loop {
								'b36: {
									v104 = (((base_on(&v99, (a2.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
									v110 = (((base_on(&v99, (a2.wrapping_add(((v104.wrapping_add(4u64.wrapping_mul(((v100 as u64)))) as u64))) as u64)) as u64)) as *const i32).read_unaligned();
									v111 = (v110 > (0i64 as i32));
									v112 = any(&v99);
									if v112 {
										(v124, v125, v126) = (v99, splat(if v111 { u32::MAX } else { 0 }), 0u32);
										'l35: loop {
											'b46: {
												v127 = v125;
												v128 = and_r(v124, v127);
												v129 = any(&v128);
												if v129 {
													v142 = i682f4450f41c3e7d(cx, fp.wrapping_add(32768), v128, a2, v100, v126);
													v144 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v145 = 8u32.wrapping_mul(v126);
													v146 = add_r(v144, splat(v145 as u32));
													v149 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v128, v146), 1);
													v152 = bsl_r(v128, eq64(splat64(v142 as u64), v149), v125);
													v155 = v152;
													break 'b46;
												} else {
													v155 = v125;
													break 'b46;
												}
											}
											v156 = bsl_r(v124, v155, v125);
											v157 = bic_r(v124, v101);
											v158 = any(&v157);
											if v158 {
												v160 = v126.wrapping_add(1u32);
												if v158 {
													if ((v160 < 4u32)) {
														(v124, v125, v126) = (v157, v156, v160);
														continue 'l35;
													} else {
														v131 = v156;
														break 'b36;
													}
												} else {
													v131 = v156;
													break 'b36;
												}
											} else {
												v131 = v156;
												break 'b36;
											}
										}
									} else {
										v131 = splat(if v111 { u32::MAX } else { 0 });
										break 'b36;
									}
								}
								v132 = bic_r(v99, v101);
								v133 = v131;
								v134 = and_r(v132, v133);
								v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v102);
								v136 = orr_r(v101, v134);
								v137 = bic_r(v99, v136);
								v138 = any(&v137);
								if v138 {
									v168 = v100.wrapping_add(1u32);
									if v138 {
										if ((v168 < a3)) {
											(v99, v100, v101, v102) = (v137, v168, v136, v135);
											continue 'l24;
										} else {
											(v114, v115) = (v136, v135);
											break 'b22;
										}
									} else {
										(v114, v115) = (v136, v135);
										break 'b22;
									}
								} else {
									(v114, v115) = (v136, v135);
									break 'b22;
								}
							}
						} else {
							(v114, v115) = (v29, v30);
							break 'b22;
						}
					} else {
						(v114, v115) = (v29, v30);
						break 'b22;
					}
				}
				v116 = bic_r(v31, v114);
				v117 = any(&v116);
				if v117 {
					if ((a4 == 4294967295u32)) {
						v179 = bsl_r(v116, splat(if true { u32::MAX } else { 0 }), v115);
						v97 = v179;
						break 'b15;
					} else {
						if v117 {
							v182 = fla((fp as u64).wrapping_add(6912), 384);
							v184 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
							v185 = add_r(v184, splat(0u32 as u32));
							v188 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v116, v185), 1);
							v189 = v188;
							v190 = (fp as u64).wrapping_add(39168);
							v191 = (fp as u64).wrapping_add(94720);
							id46468b534d96366(cx, fp.wrapping_add(76288), v116, a0, a4, v190.wrapping_sub(v191));
							v194 = fla((fp as u64).wrapping_add(39472), 384);
							stj_u32(v116, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(39472)).wrapping_add(j as u64 * 384)) as *mut u8);
							v196 = fla((fp as u64).wrapping_add(39448), 384);
							stj_u64(v116, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(39448)).wrapping_add(j as u64 * 384)) as *mut u8);
							v198 = fla((fp as u64).wrapping_add(39432), 384);
							stj_u64(v116, v189, |j| (((fp as u64).wrapping_add(39432)).wrapping_add(j as u64 * 384)) as *mut u8);
							v200 = fla((fp as u64).wrapping_add(39168), 384);
							v201 = fla((fp as u64).wrapping_add(64000), 4);
							v203 = fla((fp as u64).wrapping_add(19200), 4);
							cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(39168), &v116, 384);
							v206 = ib12153af08d061e4(cx, fp.wrapping_add(32768), v116, v182);
							(v209, v210, v211, v212) = (v116, v206, v114, v115);
							'l45: loop {
								'b57: {
									v213 = any(&v209);
									if v213 {
										v221 = cne_r(v210, splat(4294967295u32 as u32));
										v222 = and_r(v209, v221);
										v223 = any(&v222);
										if v223 {
											'b65: {
												if v223 {
													(v228, v229, v230) = (v222, splat(if true { u32::MAX } else { 0 }), 1u32);
													'l64: loop {
														'b70: {
															v231 = v229;
															v232 = and_r(v228, v231);
															v233 = any(&v232);
															if v233 {
																v246 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(32768), v232, a0, a4, v210, v230);
																v247 = 8u32.wrapping_mul(v230);
																v248 = add_r(v184, splat(v247 as u32));
																v251 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v232, v248), 1);
																v254 = bsl_r(v232, eq64(v246, v251), v229);
																v257 = v254;
																break 'b70;
															} else {
																v257 = v229;
																break 'b70;
															}
														}
														v258 = bsl_r(v228, v257, v229);
														v259 = bic_r(v228, v211);
														v260 = any(&v259);
														if v260 {
															v262 = v230.wrapping_add(1u32);
															if v260 {
																if ((v262 < 4u32)) {
																	(v228, v229, v230) = (v259, v258, v262);
																	continue 'l64;
																} else {
																	v235 = v258;
																	break 'b65;
																}
															} else {
																v235 = v258;
																break 'b65;
															}
														} else {
															v235 = v258;
															break 'b65;
														}
													}
												} else {
													v235 = splat(if true { u32::MAX } else { 0 });
													break 'b65;
												}
											}
											v236 = bic_r(v222, v211);
											v237 = v235;
											v238 = and_r(v236, v237);
											v239 = bsl_r(v238, splat(if false { u32::MAX } else { 0 }), v212);
											v240 = orr_r(v211, v238);
											v241 = bic_r(v222, v240);
											v242 = any(&v241);
											if v242 {
												v270 = ib12153af08d061e4(cx, fp.wrapping_add(32768), v241, v182);
												(v209, v210, v211, v212) = (v241, v270, v240, v239);
												continue 'l45;
											} else {
												(v215, v216) = (v240, v239);
												break 'b57;
											}
										} else {
											(v215, v216) = (v211, v212);
											break 'b57;
										}
									} else {
										(v215, v216) = (v211, v212);
										break 'b57;
									}
								}
								v217 = bic_r(v116, v215);
								v218 = bsl_r(v217, splat(if true { u32::MAX } else { 0 }), v216);
								v97 = v218;
								break 'b15;
							}
						} else {
							v97 = v115;
							break 'b15;
						}
					}
				} else {
					v97 = v115;
					break 'b15;
				}
			} else {
				v97 = v30;
				break 'b15;
			}
		}
		return v97;
	}
}

/// `drop_parts_clear`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia7df33e975798dcb(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id687f2acfa893c7f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia84b22cd7130f0bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v20: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v35: R<4>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v46: R<4>;
	let mut v44: R<4>;
	'b3: {
		v0 = k;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v20 = lda_u64_o(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v0);
			v24 = lda_u8_o(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 2]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = cat_w(a1, R([vdupq_n_u32(0); 2]));
			v35 = lda_u64_o(add64(a0, add64(v20, mul64(splat64(8u64 as u64), v30))), v28);
			v40 = lda_u32_o(add64(a0, add64(v20, mul64(splat64(4u64 as u64), v30))), v29);
			v42 = bsl_w(v29, sx64(v40), v35);
			v46 = v42;
			break 'b3;
		} else {
			v44 = i8329aa5c57e8e540(cx, fp.wrapping_add(0), v0, v10, a1, a2);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `wn_vremove`, called.
#[inline]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia893b7740f86dcd3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	v2 = k;
	{ let mut b = bits(&v2); if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words2(splat(2u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).swap((xs[j] as u32), Relaxed); } } }
	{ let b = bits(&v2); if b != 0 { let x = (4294967295u32 as u32); let _ = AtomicU32::from_ptr((a0.wrapping_add(384u64).wrapping_add(24u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
	return ;
}

/// `chg_reaches`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia8992e41303f5b3f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: bool) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v19: bool;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: u32;
	let mut v72: R<2>;
	let mut v35: u32;
	let mut v37: u32;
	let mut v43: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v63: u32;
	let mut v69: u32;
	let mut v81: u32;
	let mut v83: bool;
	let mut v92: u32;
	let mut v101: bool;
	let mut v104: u32;
	let mut v112: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v122: u32;
	let mut v134: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v153: R<4>;
	let mut v219: u64;
	let mut v155: R<4>;
	let mut v220: u64;
	let mut v157: R<4>;
	let mut v221: u64;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v167: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v172: R<2>;
	let mut v191: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v203: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v216: R<2>;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v19 = false;
		v20 = (((a0 as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = ic40fb5c4c07cf007(cx, fp.wrapping_add(4608), v2, a0, a1);
		v28 = ic40fb5c4c07cf007(cx, fp.wrapping_add(4608), v2, a0, a2);
		if ((v27 == 4294967295u32)) {
			v72 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v28 == 4294967295u32)) {
				v72 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			} else {
				v35 = 2u32.wrapping_mul(v22);
				v37 = v35.wrapping_add(v24.wrapping_mul(2u32));
				v43 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v37.wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v43 == 0u32)) {
					v72 = splat(if false { u32::MAX } else { 0 });
					break 'b3;
				} else {
					v52 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v37.wrapping_add(v28))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v52 == 0u32)) {
						v72 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					} else {
						v57 = v35.wrapping_add(v24.wrapping_mul(5u32));
						v63 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(v27))) as u64))) as u64)) as *const u32).read_unaligned();
						v69 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v57.wrapping_add(v28))) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v27 == v28)) {
							v81 = (((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v35.wrapping_add(v24.wrapping_mul(6u32)).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
							v83 = (((v81 & 4u32)) != 0u32);
							v72 = splat(if v83 { u32::MAX } else { 0 });
							break 'b3;
						} else {
							if ((v63 == v69)) {
								v72 = splat(if true { u32::MAX } else { 0 });
								break 'b3;
							} else {
								if a3 {
									v72 = splat(if false { u32::MAX } else { 0 });
									break 'b3;
								} else {
									'b19: {
										if ((0u32 < v24)) {
											v92 = 0u32;
											'l18: loop {
												(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v35.wrapping_add(v24.wrapping_mul(4u32)).wrapping_add(v92))) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
												v101 = any(&v2);
												if v101 {
													v122 = v92.wrapping_add(1u32);
													if v101 {
														if ((v122 < v24)) {
															v92 = v122;
															continue 'l18;
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												} else {
													break 'b19;
												}
											}
										} else {
											break 'b19;
										}
									}
									v104 = v35.wrapping_add(v24.wrapping_mul(7u32));
									(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v104.wrapping_add(0u32))) as u64))) as u64)) as *mut u32).write_unaligned(v27);
									v112 = v35.wrapping_add(v24.wrapping_mul(4u32));
									(((v20.wrapping_add(((v26.wrapping_add(4u32.wrapping_mul(v112.wrapping_add(v27))) as u64))) as u64)) as *mut u32).write_unaligned(1u32);
									(v130, v131, v132, v133) = (v2, splat(1u32 as u32), splat(if v19 { u32::MAX } else { 0 }), v8);
									'l22: loop {
										'b31: {
											v134 = any(&v130);
											if v134 {
												v140 = cgt_r(v131, splat(0u32 as u32));
												v141 = and_r(v130, v140);
												v142 = any(&v141);
												if v142 {
													v145 = sub_r(v131, splat(1u32 as u32));
													v146 = bsl_r(v141, v145, v131);
													v149 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), add_r(splat(v104 as u32), v145)));
													v152 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v141, v149), 1);
													v153 = fla((fp as u64).wrapping_add(3072), 4);
													v219 = (fp as u64).wrapping_add(3072);
													{ let v = v152; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v155 = fla((fp as u64).wrapping_add(3328), 4);
													v220 = (fp as u64).wrapping_add(3328);
													{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3328)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v157 = fla((fp as u64).wrapping_add(3584), 4);
													v221 = (fp as u64).wrapping_add(3584);
													{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3584)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
													v159 = ic7edad54b3ee8c23(cx, fp.wrapping_add(4608), v141, splat64(a0 as u64), v219, v220, v221);
													(v162, v163, v164, v165, v166) = (v141, v159, v132, v133, v146);
													'l32: loop {
														'b37: {
															v167 = any(&v162);
															if v167 {
																v175 = cne_r(v163, splat(4294967295u32 as u32));
																v176 = and_r(v162, v175);
																v177 = any(&v176);
																if v177 {
																	'b42: {
																		v181 = ceq_r(v163, splat(v28 as u32));
																		v182 = and_r(v176, v181);
																		v183 = bsl_r(v182, splat(if true { u32::MAX } else { 0 }), v164);
																		v184 = orr_r(v165, v182);
																		v185 = bic_r(v176, v184);
																		v186 = any(&v185);
																		if v186 {
																			v191 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), add_r(splat(v112 as u32), v163)));
																			v193 = add64(splat64(v20 as u64), cat_w(v191, R([vdupq_n_u32(0); 2])));
																			v194 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v185, v191), 1);
																			v196 = cne_r(v194, splat(0u32 as u32));
																			v197 = and_r(v185, v196);
																			v198 = bic_r(v185, v197);
																			v199 = bic_r(v198, v184);
																			v200 = any(&v199);
																			if v200 {
																				{ let i = words2(v191); stj_u32(v199, splat(1u32 as u32), |j| ((0u64.wrapping_add((v20 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v207 = bsl_r(v199, add_r(v166, splat(1u32 as u32)), v166);
																				v210 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), add_r(splat(v104 as u32), v166)));
																				{ let i = words2(v210); stj_u32(v199, v163, |j| ((0u64.wrapping_add((v20 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				v203 = v207;
																				break 'b42;
																			} else {
																				v203 = v166;
																				break 'b42;
																			}
																		} else {
																			v203 = v166;
																			break 'b42;
																		}
																	}
																	if v186 {
																		v216 = ic7edad54b3ee8c23(cx, fp.wrapping_add(4608), v185, splat64(a0 as u64), v219, v220, v221);
																		(v162, v163, v164, v165, v166) = (v185, v216, v183, v184, v203);
																		continue 'l32;
																	} else {
																		(v169, v170, v171) = (v184, v203, v183);
																		break 'b37;
																	}
																} else {
																	(v169, v170, v171) = (v165, v166, v164);
																	break 'b37;
																}
															} else {
																(v169, v170, v171) = (v165, v166, v164);
																break 'b37;
															}
														}
														v172 = bic_r(v141, v169);
														(v130, v131, v132, v133) = (v172, v170, v171, v169);
														continue 'l22;
													}
												} else {
													break 'b31;
												}
											} else {
												break 'b31;
											}
										}
										v136 = bic_r(v2, v133);
										v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v132);
										v72 = v137;
										break 'b3;
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v72;
}

/// `wave_semi_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia953fce296f80d9c(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v120: R<2>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 2])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `k0_term`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia977c71015f7f0c8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v148: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: R<4>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = i9f07df18b1ab11c1(cx, fp.wrapping_add(3072), v3, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v29);
		v32 = any(&v30);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(184u64 as u64)), v30);
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = if01de79757b1be61(cx, fp.wrapping_add(2048), v30, a0, a2);
			i06ec1dbd0b643370(cx, fp.wrapping_add(2048), v30, a1, 3u32, v35, v36, v37, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = add64(a0, splat64(16u64 as u64));
						v56 = lda_u64(v55, v45);
						v61 = add64(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a2, R([vdupq_n_u32(0); 2])))), splat64(4u64 as u64));
						v63 = lda_u32_o(add64(v56, v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							sta_u32(a3, v66, a2);
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v8, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v79);
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = lda_u64(v55, v79);
						v87 = lda_u32_o(add64(v85, v61), v79);
						i06ec1dbd0b643370(cx, fp.wrapping_add(2048), v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v8);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((fp as u64).wrapping_add(1280), 4);
							v148 = (fp as u64).wrapping_add(1280);
							v100 = iddce083d438788f5(cx, fp.wrapping_add(2048), v94, a0, a2, v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								sta_u32(a3, v103, a2);
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = lda_u64(add64(a0, splat64(184u64 as u64)), v118);
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							i06ec1dbd0b643370(cx, fp.wrapping_add(2048), v118, a1, 5u32, v122, v123, v124, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = lda_u64(add64(a0, splat64(184u64 as u64)), v130);
							i06ec1dbd0b643370(cx, fp.wrapping_add(2048), v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						sta_u32(a3, v131, a2);
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v8, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v3, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia99038bb45791aa8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ldg_u32_o((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i10016b5923642eab(cx, fp.wrapping_add(1536), v0, a0, v7, v15, a2);
	return v16;
}

/// `clif_f17_number`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia99726c2af61ff8f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<2>;
	let mut v19: u32;
	let mut v24: u32;
	let mut v25: u64;
	let mut v28: u64;
	let mut v46: u32;
	let mut v37: u64;
	let mut v38: u32;
	let mut v43: u32;
	let mut v49: u32;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u32;
	'b6: {
		'b5: {
			v1 = k;
			v19 = (((a1.wrapping_add((((28u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v24 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v25 = (v24 as u64);
			if ((v25 != 0u64)) {
				v28 = (v19 as u64);
				if ((v28.wrapping_add(((a3 as u64))).wrapping_add(1u64) > v25)) {
					v46 = 0u32;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		v37 = ice07057a28c3e1de(cx, fp.wrapping_add(2560), v1, a0, v19, a3, 1u32);
		v38 = (v37 as u32);
		v43 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v38 < v43)) {
			v46 = v38;
			break 'b6;
		} else {
			v49 = v38.wrapping_sub(v43);
			v54 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v56 = v43.wrapping_add(v49.wrapping_mul(v54));
			v57 = i2c6f17293f0d4ba4(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32, a3);
			v58 = v56.wrapping_add(v57);
			v46 = v58;
			break 'b6;
		}
	}
	return v46;
}

/// `po_arity`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia9d60010e4a0e29f(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	'b3: {
		v0 = k;
		v8 = 0u32;
		v12 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v15 = (((a1 as u64)) as *const u64).read_unaligned();
		v17 = clt_r(a2, splat(64u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v17);
		v20 = any(&v18);
		if v20 {
			v22 = v14.wrapping_add(1968u32);
			v23 = add_r(splat(v22 as u32), a2);
			v26 = ldg_u8_o((0u64.wrapping_add((v12 as u64))) as *const u8, ix_on(v18, v23), 1);
			v27 = v26;
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v8 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = bsl_r(v19, splat(255u32 as u32), v30);
		v33 = cne_r(v31, splat(255u32 as u32));
		v34 = and_r(v0, v33);
		v35 = bic_r(v0, v34);
		v36 = any(&v35);
		if v36 {
			v38 = a1.wrapping_add(72u64);
			v39 = ic178b44e5cff8453(cx, fp.wrapping_add(12288), v35, a0, a1, a2);
			v40 = i6b40fe0dac88fb21(cx, fp.wrapping_add(12288), v35, a0, v15, v38, v39);
			v41 = bsl_r(v35, v40, v31);
			v44 = v41;
			break 'b6;
		} else {
			v44 = v31;
			break 'b6;
		}
	}
	return v44;
}

/// `ch_pv_step`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ia9da2eb509384b3e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v17: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: i64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v41: u32;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v72: u32;
	let mut v75: i64;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v124: R<4>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<4>;
	let mut v134: R<2>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2 as u64)) as *const i64).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v26 == 2u32)) {
			v41 = (((a1.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v41 != 0u32)) {
				if ((v30 != 1u32)) {
					v49 = ceq_r(a3, splat(0u32 as u32));
					v50 = and_r(v3, v49);
					v51 = bic_r(v3, v50);
					v52 = sub_r(a3, splat(1u32 as u32));
					(v55, v56, v57, v58) = (v51, 4294967294u32, v50, v52);
					break 'b5;
				} else {
					(v55, v56, v57, v58) = (v3, v17, v12, a3);
					break 'b5;
				}
			} else {
				(v55, v56, v57, v58) = (v3, v17, v12, a3);
				break 'b5;
			}
		} else {
			(v55, v56, v57, v58) = (v3, v17, v12, a3);
			break 'b5;
		}
	}
	'b12: {
		v59 = any(&v55);
		if v59 {
			if ((v30 == 2u32)) {
				v66 = bsl_r(v55, splat(4294967295u32 as u32), splat(v56 as u32));
				v64 = v66;
				break 'b12;
			} else {
				if v59 {
					v72 = (((a1.wrapping_add(((v28.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
					v75 = ((((v72 & 1008u32)).wrapping_shr(4u32 as u32)) as i64);
					v76 = i649bb6a043170dc2(cx, fp.wrapping_add(10752), v55, a0, v31, v33, true, (0i64 as i64), (0i64 as i64));
					(v79, v80, v81, v82, v83) = (v55, v76, v57, v58, splat(v56 as u32));
					'l15: loop {
						'b20: {
							v84 = any(&v79);
							if v84 {
								v92 = cne_r(v80, splat(4294967295u32 as u32));
								v93 = and_r(v79, v92);
								v94 = any(&v93);
								if v94 {
									'b25: {
										v97 = iffb22864493bab36(cx, fp.wrapping_add(10752), v93, a0, a1, v26, v28, v80);
										v98 = ceq_r(v97, R([vdupq_n_u32(0); 2]));
										v99 = v98;
										v100 = bic_r(v93, v99);
										v101 = any(&v100);
										if v101 {
											'b26: {
												v104 = (v30 == 1u32);
												if v104 {
													v124 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(18432), v100, a0, v35, v80, 3u32);
													v126 = bsl_r(v100, eq64(v124, splat64(v75 as u64)), splat(if v104 { u32::MAX } else { 0 }));
													v129 = v126;
													break 'b26;
												} else {
													v129 = splat(if v104 { u32::MAX } else { 0 });
													break 'b26;
												}
											}
											v130 = bsl_r(v100, v129, v98);
											v107 = v130;
											break 'b25;
										} else {
											v107 = v98;
											break 'b25;
										}
									}
									v108 = v107;
									v109 = and_r(v93, v108);
									v110 = bic_r(v93, v109);
									v111 = bic_r(v110, v81);
									v113 = ceq_r(v82, splat(0u32 as u32));
									v114 = and_r(v111, v113);
									v115 = bsl_r(v114, v80, v83);
									v116 = orr_r(v81, v114);
									v117 = bic_r(v111, v109);
									v118 = bic_r(v117, v116);
									v120 = bsl_r(v118, sub_r(v82, splat(1u32 as u32)), v82);
									v121 = bic_r(v93, v116);
									v122 = any(&v121);
									if v122 {
										v132 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(18432), v121, a0, v35, v80, 2u32);
										v133 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(18432), v121, a0, v35, v80, 3u32);
										v134 = i78cbf48cb9688446(cx, fp.wrapping_add(10752), v121, a0, v31, v33, false, v132, v133);
										(v79, v80, v81, v82, v83) = (v121, v134, v116, v120, v115);
										continue 'l15;
									} else {
										(v86, v87) = (v116, v115);
										break 'b20;
									}
								} else {
									(v86, v87) = (v81, v83);
									break 'b20;
								}
							} else {
								(v86, v87) = (v81, v83);
								break 'b20;
							}
						}
						v88 = bic_r(v55, v86);
						v89 = bsl_r(v88, splat(4294967295u32 as u32), v87);
						v64 = v89;
						break 'b12;
					}
				} else {
					v64 = splat(v56 as u32);
					break 'b12;
				}
			}
		} else {
			v64 = splat(v56 as u32);
			break 'b12;
		}
	}
	return v64;
}

/// `rows_init`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaa1498c0d7aae424(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64, a4: u32, a5: u32) {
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
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v39, 1, v0, splat(a5 as u32));
	v43 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v43, 1, v0, splat(a4 as u32));
	iab3e8a88dffab29a(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `enc_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iaa284cb850b8f339(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64) {
	let mut v1: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u64;
	'b3: {
		v1 = k;
		v13 = (((a1 as u64)) as *const u64).read_unaligned();
		v15 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(12544);
		v19 = (fp as u64).wrapping_add(24064);
		v20 = (fp as u64).wrapping_add(61440);
		ic276bb1c1788e68b(cx, fp.wrapping_add(44032), v1, a0, a2, v19.wrapping_sub(v20));
		core::ptr::copy((v19 as u64) as *const u8, (v18 as u64) as *mut u8, 248);
		v24 = v18.wrapping_add(248u64);
		core::ptr::copy((a3 as u64) as *const u8, (v24 as u64) as *mut u8, 104);
		v27 = (((v13.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v27 != 0u32)) {
			v32 = v17;
			break 'b3;
		} else {
			v32 = v15;
			break 'b3;
		}
	}
	v33 = (fp as u64).wrapping_add(32256);
	v34 = a4.wrapping_add(v33);
	v35 = v34.wrapping_add(0u64);
	v36 = v18.wrapping_add(0u64);
	core::ptr::copy((v36 as u64) as *const u8, (v35 as u64) as *mut u8, 248);
	v38 = v34.wrapping_add(248u64);
	core::ptr::copy((v24 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
	(((v34.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(v32);
	return ;
}

