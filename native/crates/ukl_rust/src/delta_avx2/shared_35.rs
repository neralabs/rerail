//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `sk_decode_in`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67ba527df8271db0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
	let mut v11: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u64;
	let mut v67: R<1>;
	let mut v73: u32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v85: u64;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v131: bool;
	let mut v137: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v185: u64;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v146: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v163: u64;
	let mut v164: u32;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v203: R<1>;
	let mut v199: bool;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v487: R<1>;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v204: u64;
	let mut v205: u64;
	let mut v231: R<1>;
	let mut v232: u64;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: bool;
	let mut v211: u64;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v219: R<1>;
	let mut v236: bool;
	let mut v304: R<2>;
	let mut v312: R<1>;
	let mut v313: u64;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v223: u32;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v316: bool;
	let mut v310: bool;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: bool;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v392: bool;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v320: R<1>;
	let mut v321: bool;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v345: u64;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v422: R<1>;
	let mut v423: u64;
	let mut v424: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: u64;
	let mut v274: R<2>;
	let mut v277: u64;
	let mut v280: R<2>;
	let mut v281: u64;
	let mut v286: R<2>;
	let mut v365: R<1>;
	let mut v366: u64;
	let mut v405: u32;
	let mut v427: bool;
	let mut v367: bool;
	let mut v406: u64;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v288: u64;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v372: bool;
	let mut v414: u32;
	let mut v440: R<2>;
	let mut v441: bool;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: i64;
	let mut v379: u64;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v445: R<1>;
	let mut v448: R<1>;
	let mut v385: u64;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v460: R<2>;
	let mut v461: u64;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v470: R<2>;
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
		v46 = ic0eee471cd76d712(cx, fp.wrapping_add(4608), v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = ic0eee471cd76d712(cx, fp.wrapping_add(4608), v51, v37);
				v55 = v54;
				icea522d4621e4407(cx, fp.wrapping_add(4608), v51, a0);
				v57 = i919159514861af8d(cx, fp.wrapping_add(4608), v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = ic0eee471cd76d712(cx, fp.wrapping_add(4608), v51, v37);
						(((v66 as u64)) as *mut u8).write_unaligned((words1(v67)[last(&v51)] as u8));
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
						v86 = i919159514861af8d(cx, fp.wrapping_add(4608), v51, v37);
						v88 = shr64(v86, (1u64 as u32) % 64);
						(((v85 as u64)) as *mut i32).write_unaligned((words1((lo::<1, 2>(eor_r(v88, sub64(R([vdupq_n_u32(0); 2]), and_r(v86, splat64(1u64 as u64)))))))[last(&v51)] as i32));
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
			v96 = i919159514861af8d(cx, fp.wrapping_add(4608), v51, v37);
			v97 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
			v99 = ceq_r(v97, R([vdupq_n_u32(0); 1]));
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
										v151 = i919159514861af8d(cx, fp.wrapping_add(4608), v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										(((v150 as u64)) as *mut i64).write_unaligned((l64(eor_r(v153, sub64(R([vdupq_n_u32(0); 2]), and_r(v151, splat64(1u64 as u64)))))[last(&v142)] as i64));
										v159 = v149.wrapping_add(8u64);
										v160 = i919159514861af8d(cx, fp.wrapping_add(4608), v142, v37);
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
									v186 = i919159514861af8d(cx, fp.wrapping_add(4608), v175, v37);
									v188 = shr64(v186, (1u64 as u32) % 64);
									(((v185 as u64)) as *mut i64).write_unaligned((l64(eor_r(v188, sub64(R([vdupq_n_u32(0); 2]), and_r(v186, splat64(1u64 as u64)))))[last(&v175)] as i64));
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
													v249 = i919159514861af8d(cx, fp.wrapping_add(4608), v245, v37);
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
														v270 = i919159514861af8d(cx, fp.wrapping_add(4608), v265, v37);
														v271 = a0.wrapping_add(2384u64);
														v274 = add64(splat64(v271 as u64), mul64(v269, splat64(4u64 as u64)));
														sta_u32(v274, v265, (lo::<1, 2>(v270)));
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
													v329 = i919159514861af8d(cx, fp.wrapping_add(4608), v325, v37);
													v330 = v329;
													v331 = i919159514861af8d(cx, fp.wrapping_add(4608), v325, v37);
													v332 = ge64s(v330, splat64((0i64 as i64) as u64));
													v337 = ceq_r(and_r(v332, lt64(v330, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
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
											v351 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v354 = orr_r(v348, ceq_r(v351, R([vdupq_n_u32(0); 1])));
											v355 = and_r(v320, v354);
											v356 = bsl_r(v355, splat(if false { u32::MAX } else { 0 }), v319);
											v357 = orr_r(v318, v355);
											v358 = bic_r(v320, v357);
											v359 = any(&v358);
											if v359 {
												i04c34db089ef8fd6(cx, fp.wrapping_add(4608), v358, a0);
												(v365, v366) = (v358, 0u64);
												'l100: loop {
													v367 = any(&v365);
													if v367 {
														v370 = lt64(splat64(v366 as u64), v96);
														v371 = and_r(v365, v370);
														v372 = any(&v371);
														if v372 {
															v375 = i919159514861af8d(cx, fp.wrapping_add(4608), v371, v304);
															v376 = v375;
															v377 = i919159514861af8d(cx, fp.wrapping_add(4608), v371, v304);
															v378 = (l64(v376)[first(&v371) & 7] as i64);
															v379 = (l64(v377)[first(&v371) & 7] as u64);
															i40a2cc387650efb4(cx, fp.wrapping_add(4608), v371, a0, v378, v379);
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
															v440 = i919159514861af8d(cx, fp.wrapping_add(4608), v436, v37);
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
																v465 = i919159514861af8d(cx, fp.wrapping_add(4608), v456, v37);
																sta_u32(v464, v456, (lo::<1, 2>(v465)));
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
					v481 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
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

/// `wv_xbound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67e23ff50890d97f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i14e25ccbd9ac2186(cx, fp.wrapping_add(10752), v0, a0, a1, a2);
			v19 = add64(a0, splat64(176u64 as u64));
			v20 = lda_u64(v19, v0);
			v22 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
			v24 = lda_u32_o(add64(v20, v22), v0);
			v27 = ceq_r(and_r(v24, splat(536870912u32 as u32)), splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v28);
			v30 = any(&v29);
			if v30 {
				v36 = lda_u64(v19, v29);
				v38 = lda_u32_o(add64(v36, v22), v29);
				v42 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(2u32 as u32));
				v43 = bic_r(v29, v42);
				v44 = mul_r(splat(2u32 as u32), v18);
				v47 = bsl_r(v29, bsl_r(v43, add_r(v18, splat(1u32 as u32)), v44), v18);
				v34 = v47;
				break 'b5;
			} else {
				v34 = v18;
				break 'b5;
			}
		} else {
			v32 = i749708992565974f(cx, fp.wrapping_add(0), v0, v12, a1, a2);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `po_price_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67ed1a2b62f9b232(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<2>, a4: u64) {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v21: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v321: u64;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v55: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: u32;
	let mut v69: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: R<2>;
	let mut v322: u64;
	let mut v114: R<2>;
	let mut v323: u64;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v139: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v324: u64;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v167: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<1>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v181: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v194: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v206: R<1>;
	let mut v209: R<2>;
	let mut v212: R<1>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v325: u64;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v244: R<1>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v264: R<2>;
	let mut v277: R<1>;
	let mut v280: R<2>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v285: R<2>;
	let mut v265: R<2>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v272: R<2>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	'b3: {
		v4 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v21 = 0u64;
		v29 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1 as u64)) as *const u64).read_unaligned();
		v33 = fla((fp as u64).wrapping_add(11520), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
		v35 = fla((fp as u64).wrapping_add(11528), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
		v37 = fla((fp as u64).wrapping_add(11536), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
		v39 = fla((fp as u64).wrapping_add(11544), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
		v41 = fla((fp as u64).wrapping_add(11552), 48);
		stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(11552)).wrapping_add(j as u64 * 48)) as *mut u8);
		v43 = fla((fp as u64).wrapping_add(11560), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
		v45 = fla((fp as u64).wrapping_add(11564), 48);
		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
		v47 = i362132405211aff3(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v48 = fla((fp as u64).wrapping_add(13312), 4);
		v49 = i0e28cc999b01852b(cx, fp.wrapping_add(19456), v4, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v48);
		v50 = fla((fp as u64).wrapping_add(14080), 4);
		v321 = (fp as u64).wrapping_add(14080);
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v4, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v52 = i189862586d90ed5d(cx, fp.wrapping_add(19456), v4, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v321);
		v53 = v31.wrapping_add(1448u32);
		v55 = add_r(splat(v53 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = add64(splat64(v29 as u64), cat_w(v55, R([vdupq_n_u32(0); 1])));
		v58 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v55), 1);
		v59 = ceq_r(v58, v49);
		v60 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v55), 1);
		v62 = cne_r(v52, splat(4294967295u32 as u32));
		v63 = bic_r(v4, v62);
		v66 = ceq_r(v60, orr_r(v49, bsl_r(v63, splat(0u32 as u32), splat(2147483648u32 as u32))));
		v67 = v31.wrapping_add(936u32);
		v69 = add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), a2));
		v72 = ldg_u64_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v69), 1);
		v73 = iafd0467da8c50381(cx, fp.wrapping_add(19456), v4, a0, a1, a2);
		v74 = ceq_r(v73, R([vdupq_n_u32(0); 1]));
		v75 = v74;
		v76 = and_r(v4, v75);
		v77 = any(&v76);
		if v77 {
			v79 = i5c39e21fd4902646(cx, fp.wrapping_add(19456), v76, a0, a1, a2);
			v80 = i882deb46eed78ebe(cx, fp.wrapping_add(19456), v76, v32, v79);
			v81 = bsl_r(v76, v80, v74);
			v84 = v81;
			break 'b3;
		} else {
			v84 = v74;
			break 'b3;
		}
	}
	'b6: {
		v85 = v84;
		v86 = and_r(v4, v85);
		v87 = any(&v86);
		if v87 {
			stj_u32(v86, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
			v90 = v59;
			v91 = and_r(v86, v90);
			v92 = bic_r(v86, v90);
			v94 = lt64(v72, splat64(65536u64 as u64));
			v95 = bic_r(v91, v94);
			stj_u64(v86, bsl_w(v92, splat64(65536u64 as u64), bsl_w(v95, splat64(65536u64 as u64), v72)), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
			stj_u32(v86, orr_r(bsl_r(v92, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
			v102 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
			stj_u64(v86, v102, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
			v104 = fla((fp as u64).wrapping_add(17920), 48);
			cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v86, 48);
			v109 = v86;
			break 'b6;
		} else {
			v109 = v16;
			break 'b6;
		}
	}
	v110 = bic_r(v4, v109);
	v111 = any(&v110);
	if v111 {
		'b11: {
			v113 = fla((fp as u64).wrapping_add(15360), 4);
			v322 = (fp as u64).wrapping_add(15360);
			v114 = fla((fp as u64).wrapping_add(15616), 4);
			v323 = (fp as u64).wrapping_add(15616);
			v115 = i220a849bbb286dfd(cx, fp.wrapping_add(19456), v110, splat64(a0 as u64), splat64(a1 as u64), a2, v322, v323);
			v116 = ceq_r(v115, splat(4294967295u32 as u32));
			v117 = v116;
			v118 = and_r(v110, v117);
			v119 = any(&v118);
			if v119 {
				v122 = icedd406fc9a1b792(cx, fp.wrapping_add(19456), v118, a0, a1, a2);
				v123 = i362132405211aff3(cx, fp.wrapping_add(19456), v118, a0, a1, a2);
				v124 = i067df48eef16ca5c(cx, fp.wrapping_add(19456), v118, v32, v122, v123);
				v126 = bsl_r(v118, cne_r(v124, splat(4294967295u32 as u32)), v116);
				v129 = v126;
				break 'b11;
			} else {
				v129 = v116;
				break 'b11;
			}
		}
		v130 = v129;
		v131 = and_r(v110, v130);
		v132 = fla((fp as u64).wrapping_add(17920), 48);
		v133 = add64(splat64(a4 as u64), v132);
		cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v131, 48);
		v135 = orr_r(v109, v131);
		v136 = bic_r(v110, v135);
		v137 = any(&v136);
		if v137 {
			'b16: {
				v139 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v141 = cne_r(v139, splat(4294967295u32 as u32));
				v142 = and_r(v136, v141);
				v143 = bic_r(v136, v141);
				v144 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v145 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v146 = bsl_r(v143, v145, v144);
				v147 = fla((fp as u64).wrapping_add(13568), 4);
				v324 = (fp as u64).wrapping_add(13568);
				v148 = i5751fe95cb6ed622(cx, fp.wrapping_add(19456), v136, v47, v49, v324);
				stj_u32(v136, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(11564)).wrapping_add(j as u64 * 48)) as *mut u8);
				v150 = ief4121b25f04d29d(cx, fp.wrapping_add(19456), v136, a0, v146, 0u64, 0u32);
				stj_u64(v136, v150, |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 48)) as *mut u8);
				v152 = and_r(v136, v62);
				v153 = bic_r(v136, v62);
				v154 = any(&v152);
				if v154 {
					v157 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(14080)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v158 = cat_w(v157, R([vdupq_n_u32(0); 1]));
					v159 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v163 = orr_r(v148, shlv64(v158, and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v159), R([vdupq_n_u32(0); 1]))), splat(63))));
					v164 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v165 = add_r(v164, splat(1u32 as u32));
					v167 = i27d7adf8b37408c2(cx, fp.wrapping_add(19456), v152, splat64(a0 as u64), v146, v163, v165, add64(v33, splat64(32u64 as u64)));
					v170 = v167;
					break 'b16;
				} else {
					v170 = splat64(v21 as u64);
					break 'b16;
				}
			}
			'b19: {
				v171 = any(&v153);
				if v171 {
					v173 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					v175 = i27d7adf8b37408c2(cx, fp.wrapping_add(19456), v153, splat64(a0 as u64), v146, v148, v173, add64(v33, splat64(32u64 as u64)));
					v176 = bsl_w(v153, v175, v170);
					v179 = v176;
					break 'b19;
				} else {
					v179 = v170;
					break 'b19;
				}
			}
			'b24: {
				stj_u64(v136, v179, |j| (((fp as u64).wrapping_add(11520)).wrapping_add(j as u64 * 48)) as *mut u8);
				v181 = iafd0467da8c50381(cx, fp.wrapping_add(19456), v136, a0, a1, a2);
				v183 = ceq_r(v181, R([vdupq_n_u32(0); 1]));
				v184 = and_r(v136, v183);
				v185 = any(&v184);
				if v185 {
					'b25: {
						stj_u64(v184, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
						stj_u32(v184, splat(5u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						v189 = v59;
						v190 = and_r(v184, v189);
						v191 = any(&v190);
						if v191 {
							v199 = lt64(v72, splat64(65536u64 as u64));
							v200 = bic_r(v190, v199);
							stj_u64(v190, bsl_w(v200, splat64(65536u64 as u64), v72), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
							stj_u32(v190, splat(7u32 as u32), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
							break 'b25;
						} else {
							break 'b25;
						}
					}
					v206 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
					stj_u32(v184, orr_r(v206, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v209 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					stj_u64(v184, v209, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v184, 48);
					v212 = orr_r(v135, v184);
					v194 = v212;
					break 'b24;
				} else {
					v194 = v135;
					break 'b24;
				}
			}
			v195 = bic_r(v136, v194);
			v196 = any(&v195);
			if v196 {
				'b32: {
					v214 = ld_u64(((fp as u64).wrapping_add(11544)) as *const u8, iota(0), 48);
					v215 = fla((fp as u64).wrapping_add(16384), 4);
					v325 = (fp as u64).wrapping_add(16384);
					v216 = i66744b85479b5583(cx, fp.wrapping_add(19456), v195, splat64(a0 as u64), splat64(a1 as u64), a2, v146, v49, v214, v325);
					v217 = v66;
					v218 = bic_r(v195, v217);
					stj_u64(v195, bsl_w(v218, v216, v72), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
					v221 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16384)).wrapping_add(0) as *const u32).add(8 * r)) }]);
					stj_u32(v195, bsl_r(v218, v221, splat(7u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
					v224 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(8 * r)) }]);
					v226 = cne_r(v224, splat(0u32 as u32));
					v227 = and_r(v195, v226);
					v228 = any(&v227);
					if v228 {
						'b33: {
							v231 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
							v233 = lt64(splat64(65536u64 as u64), v231);
							v234 = and_r(v227, v233);
							v235 = any(&v234);
							if v235 {
								stj_u64(v234, splat64(65536u64 as u64), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 48)) as *mut u8);
								break 'b33;
							} else {
								break 'b33;
							}
						}
						v244 = ld_u32(((fp as u64).wrapping_add(11560)) as *const u8, iota(0), 48);
						stj_u32(v227, orr_r(v244, splat(128u32 as u32)), |j| (((fp as u64).wrapping_add(11560)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b32;
					} else {
						break 'b32;
					}
				}
				'b38: {
					v238 = and_r(v195, v62);
					v239 = any(&v238);
					if v239 {
						v250 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
						v251 = fla((fp as u64).wrapping_add(17152), 4);
						v252 = i0e28cc999b01852b(cx, fp.wrapping_add(19456), v238, splat64(a0 as u64), splat64(a1 as u64), v52, v250, v251);
						v254 = add_r(splat(v53 as u32), mul_r(splat(4u32 as u32), v52));
						v257 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v238, v254), 1);
						v259 = ceq_r(v257, v252);
						v260 = and_r(v238, v259);
						v261 = any(&v260);
						if v261 {
							v277 = add_r(splat(v67 as u32), mul_r(splat(8u32 as u32), v52));
							v280 = ldg_u64_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v260, v277), 1);
							v282 = lt64(v280, splat64(65536u64 as u64));
							v283 = bic_r(v260, v282);
							v285 = bsl_w(v260, bsl_w(v283, splat64(65536u64 as u64), v280), splat64(65536u64 as u64));
							v264 = v285;
							break 'b38;
						} else {
							v264 = splat64(65536u64 as u64);
							break 'b38;
						}
					} else {
						v264 = splat64(65536u64 as u64);
						break 'b38;
					}
				}
				'b41: {
					v265 = ld_u64(((fp as u64).wrapping_add(11528)) as *const u8, iota(0), 48);
					v266 = ge64(splat64(4294967295u64 as u64), v265);
					v269 = and_r(v266, ge64(splat64(4294967295u64 as u64), v264));
					v270 = and_r(v195, v269);
					v272 = shr64(mul64(v265, v264), (16u64 as u32) % 64);
					v273 = bic_r(v195, v270);
					v274 = any(&v273);
					if v274 {
						v289 = ge64(v265, v264);
						v290 = bic_r(v273, v289);
						v291 = bsl_w(v290, v264, v265);
						v292 = bsl_w(v290, v265, v264);
						v294 = ia85e6cf51a4b2785(cx, fp.wrapping_add(20992), v273, shr64(v291, (16u64 as u32) % 64), v292);
						v295 = bsl_w(v273, v294, v272);
						v298 = v295;
						break 'b41;
					} else {
						v298 = v272;
						break 'b41;
					}
				}
				'b44: {
					stj_u64(v195, v298, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
					v300 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13312)) as *const u32).add(8 * r)) }]);
					v302 = cne_r(v300, splat(0u32 as u32));
					v303 = bic_r(v195, v302);
					v304 = any(&v303);
					if v304 {
						v306 = ib69df30147762773(cx, fp.wrapping_add(19456), v303, a0, a1, a2, a3, v216);
						v307 = bsl_w(v303, v306, splat64(18446744073709551615u64 as u64));
						v310 = v307;
						break 'b44;
					} else {
						v310 = splat64(18446744073709551615u64 as u64);
						break 'b44;
					}
				}
				'b47: {
					v312 = ne64(v310, splat64(18446744073709551615u64 as u64));
					v313 = and_r(v195, v312);
					v314 = any(&v313);
					if v314 {
						stj_u64(v313, v310, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 48)) as *mut u8);
						break 'b47;
					} else {
						break 'b47;
					}
				}
				cpyb((fp as u64).wrapping_add(17920).wrapping_add((a4 as u64)), (fp as u64).wrapping_add(11520), &v195, 48);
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

/// `k0_pass_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685146222b43c0d4(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v10: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v188: u64;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v148: u32;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v156: u64;
	let mut v158: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v168: u32;
	let mut v178: u32;
	let mut v182: R<1>;
	v10 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(54272);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(37376), v10, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v10) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(37376), v10, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(37376), v10, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v84 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v10, v104);
			v106 = bic_r(v10, v105);
			v107 = any(&v106);
			if v107 {
				'b13: {
					v109 = fla((fp as u64).wrapping_add(29696), 4);
					{ let p = ((fp as u64).wrapping_add(29696)) as *mut u32; let v: R<1> = splat(4294967295u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(8 * r)); vst1q_u32(p.add(8 * r), vbslq_u32(v106.0[r], v.0[r], o)); } }
					v111 = fla((fp as u64).wrapping_add(19968), 296);
					v112 = fla((fp as u64).wrapping_add(29440), 4);
					v188 = (fp as u64).wrapping_add(29440);
					v113 = i12a0272704051751(cx, fp.wrapping_add(37376), v106, splat64(v56 as u64), v71, v74, v97, v111, v188);
					v114 = fla((fp as u64).wrapping_add(30208), 152);
					zrob((fp as u64).wrapping_add(30208), &v106, 152);
					zro(at((fp as u64).wrapping_add(30208), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30208)).wrapping_add(j as u64 * 152)) as *mut u8);
					v118 = fla((fp as u64).wrapping_add(30244), 152);
					zro(at((fp as u64).wrapping_add(30244), iota(0), 152), &v106, 36);
					stj_u32(v106, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(30244)).wrapping_add(j as u64 * 152)) as *mut u8);
					v121 = fla((fp as u64).wrapping_add(30280), 152);
					zro(at((fp as u64).wrapping_add(30280), iota(0), 152), &v106, 72);
					stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(30280)).wrapping_add(j as u64 * 152)) as *mut u8);
					v124 = fla((fp as u64).wrapping_add(30352), 152);
					stj_u8(v106, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(30352)).wrapping_add(j as u64 * 152)) as *mut u8);
					v126 = fla((fp as u64).wrapping_add(30356), 152);
					stj_u32(v106, splat((0i64 as i32) as u32), |j| (((fp as u64).wrapping_add(30356)).wrapping_add(j as u64 * 152)) as *mut u8);
					v128 = i528545a8aeb70cb8(cx, fp.wrapping_add(37376), v106, v111, v114, v113, v109);
					v130 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i3da52405010071fc(cx, fp.wrapping_add(37376), v106, v56, v130);
					v132 = (fp as u64).wrapping_add(37376);
					core::ptr::copy((v56 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
					v134 = (((v74 as u64)) as *const u64).read_unaligned();
					v136 = i3da52405010071fc(cx, fp.wrapping_add(44032), v106, v132, ((v134 as u32)));
					v138 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v139 = i3da52405010071fc(cx, fp.wrapping_add(37376), v106, v56, v138);
					v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
					v142 = (v141 as u32);
					if v107 {
						v145 = 0u32;
						'l12: loop {
							v148 = 428u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
							v152 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(v145 as u32))));
							v154 = add64(splat64(v131 as u64), cat_w(v152, R([vdupq_n_u32(0); 1])));
							v156 = ((v145 as u64)).wrapping_mul(4u64);
							v158 = ld_u32(((fp as u64).wrapping_add(30208).wrapping_add((v156 as u64))) as *const u8, iota(0), 152);
							{ let i = words1(v152); stj_u32(v106, v158, |j| ((0u64.wrapping_add((v131 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v107 {
								v168 = v145.wrapping_add(1u32);
								if v107 {
									if ((v168 < 9u32)) {
										v145 = v168;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				v162 = cne_r(v128, splat(4294967295u32 as u32));
				v163 = and_r(v106, v162);
				v164 = any(&v163);
				if v164 {
					v178 = 428u32.wrapping_add(4u32.wrapping_mul(v142.wrapping_add(1u32)));
					v182 = add_r(splat(v178 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(9u32 as u32), v97), splat(0u32 as u32))));
					stg_u32_o((0u64.wrapping_add((v131 as u64))) as *mut u8, v182, 1, v163, splat(4294967295u32 as u32));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `k0_agg`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i685e65beb1695d44(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v13: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: i64;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v124: R<2>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v153: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v222: R<2>;
	let mut v261: u64;
	let mut v223: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v236: R<1>;
	let mut v237: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v256: R<1>;
	'b3: {
		v1 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v35 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v1, a0, a4, 34u32);
		v36 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v1, a0, a4, 36u32);
		v37 = cne_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = ibfcda8ec9cdcbb41(cx, fp.wrapping_add(6656), v39, a0, v36);
			v45 = bsl_r(v39, ceq_r(and_r(v42, splat(65535u32 as u32)), splat(35u32 as u32)), v37);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v37;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = bic_r(v1, v49);
		v51 = bsl_r(v50, v35, v36);
		v52 = bsl_r(v50, v36, v35);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			sta_u32(a5, v55, a4);
			(v61, v62) = (v55, 12u32);
			break 'b6;
		} else {
			(v61, v62) = (v11, v13);
			break 'b6;
		}
	}
	'b11: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b12: {
				v66 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v63, a0, v51, 41u32);
				v67 = cne_r(v66, splat(4294967295u32 as u32));
				v68 = v67;
				v69 = bic_r(v63, v68);
				v70 = any(&v69);
				if v70 {
					v75 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v69, a0, v51, 42u32);
					v77 = bsl_r(v69, cne_r(v75, splat(4294967295u32 as u32)), v67);
					v80 = v77;
					break 'b12;
				} else {
					v80 = v67;
					break 'b12;
				}
			}
			'b15: {
				v81 = v80;
				v82 = and_r(v63, v81);
				v83 = any(&v82);
				if v83 {
					sta_u32(a5, v82, v51);
					v86 = bsl_r(v82, splat(21u32 as u32), splat(v62 as u32));
					v87 = orr_r(v61, v82);
					(v90, v91) = (v87, v86);
					break 'b15;
				} else {
					(v90, v91) = (v61, splat(v62 as u32));
					break 'b15;
				}
			}
			v92 = bic_r(v63, v90);
			v93 = any(&v92);
			if v93 {
				'b20: {
					v95 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v92, a0, v51, 35u32);
					v96 = add64(a0, splat64(184u64 as u64));
					v97 = lda_u64(v96, v92);
					v98 = cat_w(a2, R([vdupq_n_u32(0); 1]));
					v99 = sx64(a3);
					v100 = ((-1i64 as i32) as i64);
					v102 = lda_u64(add64(a0, splat64(256u64 as u64)), v92);
					v104 = ceq_r(v95, splat(4294967295u32 as u32));
					v105 = and_r(v92, v104);
					v106 = bic_r(v92, v104);
					v108 = lda_u64(add64(a0, splat64(264u64 as u64)), v105);
					v109 = any(&v106);
					if v109 {
						v112 = i48086aa906f8b2d4(cx, fp.wrapping_add(5632), v106, a0, v95);
						v113 = bsl_w(v106, v112, v108);
						v116 = v113;
						break 'b20;
					} else {
						v116 = v108;
						break 'b20;
					}
				}
				'b23: {
					i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v92, a1, 1u32, v97, v98, v99, splat64(v100 as u64), v102, v116);
					v118 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v92, a0, v51, 11u32);
					v120 = cne_r(v118, splat(4294967295u32 as u32));
					v121 = and_r(v92, v120);
					v122 = any(&v121);
					if v122 {
						v124 = lda_u64(v96, v121);
						i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v121, a1, 2u32, v124, v98, v99, splat64(v100 as u64), splat64((0i64 as i64) as u64), cat_w(v118, R([vdupq_n_u32(0); 1])));
						v127 = iaf13ab3fd4d27a7c(cx, fp.wrapping_add(5632), v121, a0, a1, v118, a5);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v121, v129);
						v131 = bsl_r(v130, v127, v91);
						v132 = orr_r(v90, v130);
						(v135, v136) = (v132, v131);
						break 'b23;
					} else {
						(v135, v136) = (v90, v91);
						break 'b23;
					}
				}
				v137 = bic_r(v92, v135);
				v138 = any(&v137);
				if v138 {
					v140 = lda_u64(v96, v137);
					i3fbcf534a378aaee(cx, fp.wrapping_add(5632), v137, a1, 2u32, v140, v98, v99, splat64(v100 as u64), splat64(v100 as u64), cat_w(v52, R([vdupq_n_u32(0); 1])));
					v143 = iaf13ab3fd4d27a7c(cx, fp.wrapping_add(5632), v137, a0, a1, v52, a5);
					v145 = cne_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bsl_r(v146, v143, v136);
					v148 = orr_r(v135, v146);
					v149 = bic_r(v137, v148);
					v150 = any(&v149);
					if v150 {
						'b30: {
							v153 = i188ce4a39a32b093(cx, fp.wrapping_add(5632), v149, a0, v51, 27u32);
							v155 = ceq_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v149, v155);
							v157 = any(&v156);
							if v157 {
								sta_u32(a5, v156, v51);
								v161 = bsl_r(v156, splat(22u32 as u32), v147);
								v162 = orr_r(v148, v156);
								(v165, v166) = (v162, v161);
								break 'b30;
							} else {
								(v165, v166) = (v148, v147);
								break 'b30;
							}
						}
						v167 = bic_r(v149, v165);
						v168 = any(&v167);
						if v168 {
							'b35: {
								v170 = ibfcda8ec9cdcbb41(cx, fp.wrapping_add(6656), v167, a0, v153);
								v173 = cne_r(and_r(v170, splat(65535u32 as u32)), splat(23u32 as u32));
								v174 = and_r(v167, v173);
								v175 = any(&v174);
								if v175 {
									sta_u32(a5, v174, v153);
									v179 = bsl_r(v174, splat(8u32 as u32), v166);
									v180 = orr_r(v165, v174);
									(v183, v184) = (v180, v179);
									break 'b35;
								} else {
									(v183, v184) = (v165, v166);
									break 'b35;
								}
							}
							v185 = bic_r(v167, v183);
							v186 = any(&v185);
							if v186 {
								v188 = add64(a0, splat64(8u64 as u64));
								v189 = lda_u64(v188, v185);
								v190 = add64(a0, splat64(40u64 as u64));
								v191 = lda_u64(v188, v185);
								v192 = i9e8849058cc88756(cx, fp.wrapping_add(6656), v185, v189, v190, v191, v153);
								(v195, v196, v197, v198, v199) = (v185, v192, v183, splat((0i64 as i32) as u32), v184);
								'l38: loop {
									'b43: {
										v200 = any(&v195);
										if v200 {
											v208 = cne_r(v196, splat(4294967295u32 as u32));
											v209 = and_r(v195, v208);
											v210 = any(&v209);
											if v210 {
												'b48: {
													v213 = ic040827c30589f7b(cx, fp.wrapping_add(5632), v209, a0, v196);
													v215 = ceq_r(v213, R([vdupq_n_u32(0); 1]));
													v216 = and_r(v209, v215);
													v217 = bic_r(v209, v216);
													v218 = bic_r(v217, v197);
													v219 = any(&v218);
													if v219 {
														v222 = fla((fp as u64).wrapping_add(4352), 4);
														v261 = (fp as u64).wrapping_add(4352);
														v223 = i9ffb3a4ff157d71f(cx, fp.wrapping_add(5632), v218, a0, a1, a2, a3, v198, v196, v261, a5);
														v225 = cne_r(v223, splat(4294967295u32 as u32));
														v226 = and_r(v218, v225);
														v227 = bsl_r(v226, v223, v199);
														v228 = orr_r(v197, v226);
														v229 = bic_r(v218, v228);
														v230 = any(&v229);
														if v230 {
															'b53: {
																v239 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(8 * r)) }]);
																v241 = cne_r(v239, splat(4294967295u32 as u32));
																v242 = and_r(v229, v241);
																v243 = any(&v242);
																if v243 {
																	sta_u32(a5, v242, v196);
																	v247 = bsl_r(v242, splat(19u32 as u32), v227);
																	v248 = orr_r(v228, v242);
																	(v251, v252) = (v248, v247);
																	break 'b53;
																} else {
																	(v251, v252) = (v228, v227);
																	break 'b53;
																}
															}
															v253 = bic_r(v229, v216);
															v254 = bic_r(v253, v251);
															v256 = bsl_r(v254, add_r(v198, splat((1i64 as i32) as u32)), v198);
															(v233, v234, v235) = (v251, v256, v252);
															break 'b48;
														} else {
															(v233, v234, v235) = (v228, v198, v227);
															break 'b48;
														}
													} else {
														(v233, v234, v235) = (v197, v198, v199);
														break 'b48;
													}
												}
												v236 = bic_r(v209, v233);
												v237 = any(&v236);
												if v237 {
													v258 = id3b736931ddcb76b(cx, fp.wrapping_add(5632), v236, a0, v153, v196);
													(v195, v196, v197, v198, v199) = (v236, v258, v233, v234, v235);
													continue 'l38;
												} else {
													(v202, v203) = (v233, v235);
													break 'b43;
												}
											} else {
												(v202, v203) = (v197, v199);
												break 'b43;
											}
										} else {
											(v202, v203) = (v197, v199);
											break 'b43;
										}
									}
									v204 = bic_r(v185, v202);
									v205 = bsl_r(v204, splat(4294967295u32 as u32), v203);
									v73 = v205;
									break 'b11;
								}
							} else {
								v73 = v184;
								break 'b11;
							}
						} else {
							v73 = v166;
							break 'b11;
						}
					} else {
						v73 = v147;
						break 'b11;
					}
				} else {
					v73 = v136;
					break 'b11;
				}
			} else {
				v73 = v91;
				break 'b11;
			}
		} else {
			v73 = splat(v62 as u32);
			break 'b11;
		}
	}
	return v73;
}

/// `k0_reindex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68d2eb5fd941d187(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) {
	let mut v6: R<1>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v52: R<1>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words1(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
						continue 'l1;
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
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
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
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										i8911a6304681a46d(cx, fp.wrapping_add(2048), v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		return ;
	}
}

/// `wv_gw_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68f4b0d507fe160d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v19: u32;
	v3 = k;
	v10 = a0.wrapping_add(320u64);
	v11 = (((v10 as u64)) as *const u32).read_unaligned();
	v12 = (((v10 as u64)) as *const u32).read_unaligned();
	v14 = 384u32.wrapping_add(16u32.wrapping_mul(v12));
	v16 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
	v19 = v14.wrapping_add(8u32.wrapping_mul(v16).wrapping_mul(v11));
	return v19.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(a1).wrapping_add(a2)));
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68f6e01449374a32(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u32;
	let mut v10: u32;
	let mut v11: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v7)) {
			(v10, v11) = (0u32, v7);
			'l3: loop {
				'b7: {
					v14 = v10.wrapping_add(v11.wrapping_sub(v10).wrapping_shr(1u32 as u32));
					v15 = i0447c146b5ae6d6f(cx, fp.wrapping_add(2048), v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v11);
						break 'b7;
					} else {
						(v25, v26) = (v10, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v10, v11) = (v25, v26);
						continue 'l3;
					} else {
						v18 = v25;
						break 'b4;
					}
				} else {
					v18 = v25;
					break 'b4;
				}
			}
		} else {
			v18 = 0u32;
			break 'b4;
		}
	}
	return v18;
}

/// `enc_cost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i690f108a04510f03(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `consolidate_encsum_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6920a50d83af026f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v108: u64;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v125: R<1>;
	let mut v126: u64;
	let mut v127: u64;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: u64;
	let mut v133: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(56832), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(56832), v5, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(76800);
				ied5c6e6c618b82ff(cx, fp.wrapping_add(56832), v98, v48, v63, v66, true, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = v63.wrapping_add(4u64);
				v109 = (((v108 as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v109);
				v111 = (fp as u64).wrapping_add(33792);
				v112 = (fp as u64).wrapping_add(59904);
				i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v98, v110, v107, v111.wrapping_sub(v112));
				v115 = (((v108 as u64)) as *const u32).read_unaligned();
				v116 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v115);
				v118 = (((v63.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v119 = i3da52405010071fc(cx, fp.wrapping_add(56832), v98, v48, v118);
				v120 = fla((fp as u64).wrapping_add(33792), 64);
				v121 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v123 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v125 = lda_u32_o(add64(v123, splat64(4u64 as u64)), v98);
				v126 = (fp as u64).wrapping_add(38144);
				v127 = (fp as u64).wrapping_add(70656);
				ib3774b2d662f427b(cx, fp.wrapping_add(56832), v98, splat64(v119 as u64), v101, v125, v126.wrapping_sub(v127));
				v130 = fla((fp as u64).wrapping_add(38144), 104);
				v131 = fla((fp as u64).wrapping_add(44800), 360);
				v132 = (fp as u64).wrapping_add(44800);
				v133 = (fp as u64).wrapping_add(89088);
				ic77230b1a267c3bd(cx, fp.wrapping_add(56832), v98, v101, v120, splat64(v116 as u64), v130, v132.wrapping_sub(v133));
				iad37b921a7f2ae35(cx, fp.wrapping_add(56832), v98, v131, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6927c0f58bf46db0(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	if1531bbd79603eff(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6976dec6477a6ec6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v17: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v49: u8;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: u32;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19, v20) = (v1, 0u32, a1, splat(v8 as u32), v5);
			'l3: loop {
				'b7: {
					v22 = 64u32.wrapping_add(v17.wrapping_mul(16u32));
					v25 = (((base_on(&v16, (a0.wrapping_add(((v22 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
					v26 = (v25 == 32u32);
					if v26 {
						v37 = bsl_r(v16, sub_r(v18, splat(1u32 as u32)), v18);
						v39 = bsl_r(v16, ceq_r(v18, splat(0u32 as u32)), splat(if v26 { u32::MAX } else { 0 }));
						(v42, v43) = (v39, v37);
						break 'b7;
					} else {
						(v42, v43) = (splat(if v26 { u32::MAX } else { 0 }), v18);
						break 'b7;
					}
				}
				v44 = v42;
				v45 = and_r(v16, v44);
				v49 = (((base_on(&v45, (a0.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u8).read_unaligned();
				v51 = bsl_r(v45, splat(((v49 as u32)) as u32), v19);
				v52 = orr_r(v20, v45);
				v53 = bic_r(v16, v52);
				v54 = any(&v53);
				if v54 {
					v56 = v17.wrapping_add(1u32);
					if v54 {
						v59 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v56 < v59)) {
							(v16, v17, v18, v19, v20) = (v53, v56, v43, v51, v52);
							continue 'l3;
						} else {
							(v28, v29, v30) = (v52, v43, v51);
							break 'b4;
						}
					} else {
						(v28, v29, v30) = (v52, v43, v51);
						break 'b4;
					}
				} else {
					(v28, v29, v30) = (v52, v43, v51);
					break 'b4;
				}
			}
		} else {
			(v28, v29, v30) = (v5, a1, splat(v8 as u32));
			break 'b4;
		}
	}
	v31 = bic_r(v1, v28);
	return bsl_r(v31, v29, v30);
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69a82cfbbd4c2525(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ic5b53cc0ad0d0d7d(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69caaf4cae58f2c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v11: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v35: R<2>;
	let mut v39: R<1>;
	let mut v44: u64;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v11 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i366e7bb7bec26e91(cx, fp.wrapping_add(1536), v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 1]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<1, 2>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<1, 2>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ldg_u64_o((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<1, 2>(cat_w(v48, R([vdupq_n_u32(0); 1]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<1, 2>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 1]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69e0a47983dc34d2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v14 = add64(a0, splat64(8u64 as u64));
			v15 = lda_u64(v14, v1);
			v17 = lda_u32_o(add64(v15, splat64(8u64 as u64)), v1);
			v18 = lda_u64(v14, v1);
			v19 = i9312600e2c3a4a18(cx, fp.wrapping_add(4608), v1, v18);
			(v25, v26, v27) = (v1, v17, v19);
			'l3: loop {
				'b9: {
					v28 = any(&v25);
					if v28 {
						v36 = clt_r(v26, v27);
						v37 = and_r(v25, v36);
						v38 = any(&v37);
						if v38 {
							v43 = add_r(v26, R([{ let r = 0usize; vshlq_u32(sub_r(v27, v26).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))) }]));
							v44 = lda_u64(v14, v37);
							v45 = i35979185d866a8a7(cx, fp.wrapping_add(6144), v37, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v37, v48);
							v50 = bic_r(v37, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v26);
							v53 = bsl_r(v50, v43, v27);
							(v25, v26, v27) = (v37, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v30 = clt_r(v26, v19);
					v31 = v30;
					v32 = and_r(v1, v31);
					v33 = any(&v32);
					if v33 {
						v56 = lda_u64(v14, v32);
						v57 = i35979185d866a8a7(cx, fp.wrapping_add(6144), v32, v56, 0u32, v26, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v32, eq64(v57, a1), v30);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v30;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v26);
				v23 = v66;
				break 'b4;
			}
		} else {
			v21 = ieffb2881003a196f(cx, fp.wrapping_add(0), v1, v8, a1);
			v23 = v21;
			break 'b4;
		}
	}
	return v23;
}

/// `merge_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69eca130303040b5(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i217f4b5fd603d284(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_write_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69ed39ed826aaf1d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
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
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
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
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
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
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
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
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `replace_rows_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a01b440135f6770(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	ic081c19549160bb8(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a1c265e82d19c8b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v36: R<2>;
	let mut v38: u32;
	let mut v39: R<2>;
	let mut v41: u64;
	let mut v88: u64;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v89: u64;
	let mut v55: R<2>;
	let mut v90: u64;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v67: u32;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<1>;
	let mut v82: R<1>;
	let mut v84: R<2>;
	'b3: {
		v1 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v10 = 0i64;
		v20 = id7ac07b92e2cca31(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		v22 = cne_r(v20, splat(4294967295u32 as u32));
		v23 = and_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = id7b56c5e5dc85408(cx, fp.wrapping_add(9216), v23, a0, a3, a4, v20);
			(v29, v30) = (v23, v26);
			break 'b3;
		} else {
			(v29, v30) = (v9, splat64(v10 as u64));
			break 'b3;
		}
	}
	'b8: {
		v31 = bic_r(v1, v29);
		v32 = any(&v31);
		if v32 {
			'b10: {
				if v32 {
					v38 = 0u32;
					'l9: loop {
						v39 = fla((fp as u64).wrapping_add(7168), 4);
						v41 = ((v38 as u64)).wrapping_mul(8u64);
						v88 = v41.wrapping_shl(5u64 as u32);
						v42 = add64(v39, splat64(v88 as u64));
						v44 = idd92afabcba509be(cx, fp.wrapping_add(9216), v31, a0, a3, a4, 11u32.wrapping_add(v38));
						{ let v: R<2> = v44; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v31, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v31, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v88 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						if v32 {
							v67 = v38.wrapping_add(1u32);
							if v32 {
								if ((v67 < 4u32)) {
									v38 = v67;
									continue 'l9;
								} else {
									break 'b10;
								}
							} else {
								break 'b10;
							}
						} else {
							break 'b10;
						}
					}
				} else {
					break 'b10;
				}
			}
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(6u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v31, v50), 1);
			v54 = fla((fp as u64).wrapping_add(7168), 4);
			v89 = (fp as u64).wrapping_add(7168);
			v55 = fla((fp as u64).wrapping_add(8192), 4);
			v90 = (fp as u64).wrapping_add(8192);
			v56 = i60e4abae1200018a(cx, fp.wrapping_add(9216), v31, splat64(a0 as u64), v53, v89, v90);
			v58 = ceq_r(v56, R([vdupq_n_u32(0); 1]));
			v59 = and_r(v31, v58);
			v60 = bsl_w(v59, splat64((0i64 as i64) as u64), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = any(&v62);
			if v63 {
				v75 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v76 = i6c2029adf23c09f0(cx, fp.wrapping_add(9216), v62, a0, v75);
				v77 = fla((fp as u64).wrapping_add(8320), 4);
				v78 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(8 * r)) }]);
				v82 = lda_u32_o(add64(v76, cat_w(add_r(v78, splat(324u32 as u32)), R([vdupq_n_u32(0); 1]))), v62);
				v84 = bsl_w(v62, cat_w(v82, R([vdupq_n_u32(0); 1])), v60);
				v36 = v84;
				break 'b8;
			} else {
				v36 = v60;
				break 'b8;
			}
		} else {
			v36 = v30;
			break 'b8;
		}
	}
	return v36;
}

