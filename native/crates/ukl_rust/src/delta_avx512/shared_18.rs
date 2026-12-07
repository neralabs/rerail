//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c267ffb610cb477(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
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
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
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
	let mut v209: R<1>;
	let mut v205: bool;
	let mut v215: R<1>;
	let mut v216: u32;
	let mut v210: u64;
	let mut v211: u64;
	let mut v237: R<1>;
	let mut v238: u64;
	let mut v239: R<2>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v217: u64;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v225: R<1>;
	let mut v242: bool;
	let mut v308: R<2>;
	let mut v316: R<1>;
	let mut v317: u64;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v229: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v320: bool;
	let mut v314: bool;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v349: u64;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v426: R<1>;
	let mut v427: u64;
	let mut v428: R<2>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v279: R<2>;
	let mut v282: u64;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v369: R<1>;
	let mut v370: u64;
	let mut v409: u32;
	let mut v431: bool;
	let mut v371: bool;
	let mut v410: u64;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v292: u64;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v418: u32;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: i64;
	let mut v383: u64;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v451: R<1>;
	let mut v454: R<1>;
	let mut v389: u64;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v462: bool;
	let mut v464: u64;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v474: u64;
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
		v46 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v11, v37);
		v49 = cne_r(v46, splat(1u32 as u32));
		v50 = and_r(v11, v49);
		v51 = bic_r(v11, v50);
		v52 = any(&v51);
		if v52 {
			'b7: {
				v54 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v51, v37);
				v55 = v54;
				if4da59fd5760bac9(cx, fp.wrapping_add(4608), v51, a0);
				v57 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v51, v37);
				(((a0 as u64)) as *mut u64).write_unaligned((l64(v57)[last(&v51)] as u64));
				if v52 {
					v63 = 0u32;
					'l6: loop {
						v64 = a0.wrapping_add(80u64);
						v66 = v64.wrapping_add(((v63 as u64)));
						v67 = ia3c5a389cfe2a2b9(cx, fp.wrapping_add(4608), v51, v37);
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
						v86 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v51, v37);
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
			v96 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v51, v37);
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
										v151 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v142, v37);
										v153 = shr64(v151, (1u64 as u32) % 64);
										(((v150 as u64)) as *mut i64).write_unaligned((l64(eor_r(v153, sub64(R([vdupq_n_u32(0); 2]), and_r(v151, splat64(1u64 as u64)))))[last(&v142)] as i64));
										v159 = v149.wrapping_add(8u64);
										v160 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v142, v37);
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
								'b48: {
									v191 = a0.wrapping_add(24u64);
									v192 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v175, v37);
									v194 = shr64(v192, (1u64 as u32) % 64);
									(((v191 as u64)) as *mut i64).write_unaligned((l64(eor_r(v194, sub64(R([vdupq_n_u32(0); 2]), and_r(v192, splat64(1u64 as u64)))))[last(&v175)] as i64));
									if ((!a4)) {
										'b52: {
											if v177 {
												(v215, v216) = (v175, 0u32);
												'l51: loop {
													v217 = a0.wrapping_add(2384u64);
													if any(&v215) { (((v217.wrapping_add((((v216 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32); }
													v222 = bic_r(v215, v130);
													v223 = any(&v222);
													if v223 {
														v229 = v216.wrapping_add(1u32);
														if v223 {
															if ((v229 < 4096u32)) {
																(v215, v216) = (v222, v229);
																continue 'l51;
															} else {
																break 'b52;
															}
														} else {
															break 'b52;
														}
													} else {
														break 'b52;
													}
												}
											} else {
												break 'b52;
											}
										}
										v225 = bic_r(v175, v130);
										v209 = v225;
										break 'b48;
									} else {
										v209 = v175;
										break 'b48;
									}
								}
								v210 = a0.wrapping_add(32u64);
								v211 = a0.wrapping_add(40u64);
								if any(&v209) { (((v211 as u64)) as *mut u64).write_unaligned(0u64); }
								if any(&v209) { (((v210 as u64)) as *mut u64).write_unaligned(0u64); }
								(v237, v238, v239, v240, v241) = (v209, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v130);
								'l53: loop {
									'b66: {
										v242 = any(&v237);
										if v242 {
											v250 = lt64(splat64(v238 as u64), v96);
											v251 = and_r(v237, v250);
											v252 = any(&v251);
											if v252 {
												'b82: {
													v255 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v251, v37);
													v257 = bsl_w(v251, add64(v239, v255), v239);
													v258 = (v238 > 0u64);
													if v258 {
														v262 = bsl_r(v251, eq64(v255, splat64(0u64 as u64)), splat(if v258 { u32::MAX } else { 0 }));
														v265 = v262;
														break 'b82;
													} else {
														v265 = splat(if v258 { u32::MAX } else { 0 });
														break 'b82;
													}
												}
												'b97: {
													v268 = orr_r(v265, ge64(v257, splat64(4096u64 as u64)));
													v269 = and_r(v251, v268);
													v270 = bsl_r(v269, splat(if false { u32::MAX } else { 0 }), v240);
													v271 = orr_r(v241, v269);
													v272 = bic_r(v251, v271);
													v273 = any(&v272);
													if v273 {
														v275 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v272, v37);
														v276 = a0.wrapping_add(2384u64);
														v279 = add64(splat64(v276 as u64), mul64(v257, splat64(4u64 as u64)));
														sta_u32(v279, v272, (lo::<1, 2>(v275)));
														v282 = (((v210 as u64)) as *const u64).read_unaligned();
														(((v210 as u64)) as *mut u64).write_unaligned(v282.wrapping_add(1u64));
														v285 = mul64(v275, v275);
														v286 = (((v211 as u64)) as *const u64).read_unaligned();
														(((v211 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v286 as u64), v285))[last(&v272)] as u64));
														break 'b97;
													} else {
														break 'b97;
													}
												}
												if v273 {
													v292 = v238.wrapping_add(1u64);
													(v237, v238, v239, v240, v241) = (v272, v292, v257, v270, v271);
													continue 'l53;
												} else {
													(v244, v245) = (v271, v270);
													break 'b66;
												}
											} else {
												(v244, v245) = (v241, v240);
												break 'b66;
											}
										} else {
											(v244, v245) = (v241, v240);
											break 'b66;
										}
									}
									v246 = bic_r(v209, v244);
									v247 = any(&v246);
									if v247 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v203, v204) = (v245, v244);
										break 'b43;
									} else {
										(v203, v204) = (v245, v244);
										break 'b43;
									}
								}
							} else {
								(v203, v204) = (splat(if false { u32::MAX } else { 0 }), v130);
								break 'b43;
							}
						}
						v205 = any(&v176);
						if v205 {
							'b61: {
								v302 = ceq_r(v55, splat(2u32 as u32));
								v303 = and_r(v176, v302);
								v304 = bic_r(v176, v302);
								v305 = any(&v303);
								if v305 {
									v308 = fla((fp as u64).wrapping_add(2560), 24);
									cpyb((fp as u64).wrapping_add(2560), (fp as u64).wrapping_add(1280), &v303, 24);
									(v316, v317, v318, v319) = (v303, 0u64, v203, v204);
									'l60: loop {
										'b79: {
											v320 = any(&v316);
											if v320 {
												v328 = lt64(splat64(v317 as u64), v96);
												v329 = and_r(v316, v328);
												v330 = any(&v329);
												if v330 {
													v333 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v329, v37);
													v334 = v333;
													v335 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v329, v37);
													v336 = ge64s(v334, splat64((0i64 as i64) as u64));
													v341 = ceq_r(and_r(v336, lt64(v334, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
													v342 = and_r(v329, v341);
													v343 = bsl_r(v342, splat(if false { u32::MAX } else { 0 }), v318);
													v344 = orr_r(v319, v342);
													v345 = bic_r(v329, v344);
													v346 = any(&v345);
													if v346 {
														v349 = v317.wrapping_add(1u64);
														(v316, v317, v318, v319) = (v345, v349, v343, v344);
														continue 'l60;
													} else {
														(v322, v323) = (v344, v343);
														break 'b79;
													}
												} else {
													(v322, v323) = (v319, v318);
													break 'b79;
												}
											} else {
												(v322, v323) = (v319, v318);
												break 'b79;
											}
										}
										v324 = bic_r(v303, v322);
										v325 = any(&v324);
										if v325 {
											v352 = lt64(splat64(1024u64 as u64), v96);
											v353 = v352;
											v354 = bic_r(v324, v353);
											v355 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v358 = orr_r(v352, ceq_r(v355, R([vdupq_n_u32(0); 1])));
											v359 = and_r(v324, v358);
											v360 = bsl_r(v359, splat(if false { u32::MAX } else { 0 }), v323);
											v361 = orr_r(v322, v359);
											v362 = bic_r(v324, v361);
											v363 = any(&v362);
											if v363 {
												ia55b6633c41b03d4(cx, fp.wrapping_add(4608), v362, a0);
												(v369, v370) = (v362, 0u64);
												'l98: loop {
													v371 = any(&v369);
													if v371 {
														v374 = lt64(splat64(v370 as u64), v96);
														v375 = and_r(v369, v374);
														v376 = any(&v375);
														if v376 {
															v379 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v375, v308);
															v380 = v379;
															v381 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v375, v308);
															v382 = (l64(v380)[first(&v375) & 15] as i64);
															v383 = (l64(v381)[first(&v375) & 15] as u64);
															ie9702f4178e61770(cx, fp.wrapping_add(4608), v375, a0, v382, v383);
															v385 = bic_r(v375, v361);
															v386 = any(&v385);
															if v386 {
																v389 = v370.wrapping_add(1u64);
																(v369, v370) = (v385, v389);
																continue 'l98;
															} else {
																(v312, v313) = (v360, v361);
																break 'b61;
															}
														} else {
															(v312, v313) = (v360, v361);
															break 'b61;
														}
													} else {
														(v312, v313) = (v360, v361);
														break 'b61;
													}
												}
											} else {
												(v312, v313) = (v360, v361);
												break 'b61;
											}
										} else {
											(v312, v313) = (v323, v322);
											break 'b61;
										}
									}
								} else {
									(v312, v313) = (v203, v204);
									break 'b61;
								}
							}
							v314 = any(&v304);
							if v314 {
								'b89: {
									v393 = ceq_r(v55, splat(3u32 as u32));
									v394 = and_r(v304, v393);
									v395 = bic_r(v304, v393);
									v396 = any(&v394);
									if v396 {
										'b96: {
											if ((!a4)) {
												if v396 {
													v409 = 0u32;
													'l99: loop {
														v410 = a0.wrapping_add(51536u64);
														(((v410.wrapping_add((((v409 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v396 {
															v418 = v409.wrapping_add(1u32);
															if v396 {
																if ((v418 < 8192u32)) {
																	v409 = v418;
																	continue 'l99;
																} else {
																	(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
																	break 'b96;
																}
															} else {
																(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
																break 'b96;
															}
														} else {
															(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
															break 'b96;
														}
													}
												} else {
													(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
													break 'b96;
												}
											} else {
												(v426, v427, v428, v429, v430) = (v394, 0u64, splat64(0u64 as u64), v312, v313);
												break 'b96;
											}
										}
										'l96: loop {
											'b110: {
												v431 = any(&v426);
												if v431 {
													v439 = lt64(splat64(v427 as u64), v96);
													v440 = and_r(v426, v439);
													v441 = any(&v440);
													if v441 {
														'b123: {
															v444 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v440, v37);
															v446 = bsl_w(v440, add64(v428, v444), v428);
															v447 = (v427 > 0u64);
															if v447 {
																v451 = bsl_r(v440, eq64(v444, splat64(0u64 as u64)), splat(if v447 { u32::MAX } else { 0 }));
																v454 = v451;
																break 'b123;
															} else {
																v454 = splat(if v447 { u32::MAX } else { 0 });
																break 'b123;
															}
														}
														'b126: {
															v457 = orr_r(v454, ge64(v446, splat64(8192u64 as u64)));
															v458 = and_r(v440, v457);
															v459 = bsl_r(v458, splat(if false { u32::MAX } else { 0 }), v429);
															v460 = orr_r(v430, v458);
															v461 = bic_r(v440, v460);
															v462 = any(&v461);
															if v462 {
																v464 = a0.wrapping_add(51536u64);
																v467 = add64(splat64(v464 as u64), mul64(v446, splat64(4u64 as u64)));
																v468 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v461, v37);
																sta_u32(v467, v461, (lo::<1, 2>(v468)));
																break 'b126;
															} else {
																break 'b126;
															}
														}
														if v462 {
															v474 = v427.wrapping_add(1u64);
															(v426, v427, v428, v429, v430) = (v461, v474, v446, v459, v460);
															continue 'l96;
														} else {
															(v433, v434) = (v460, v459);
															break 'b110;
														}
													} else {
														(v433, v434) = (v430, v429);
														break 'b110;
													}
												} else {
													(v433, v434) = (v430, v429);
													break 'b110;
												}
											}
											v435 = bic_r(v394, v433);
											v436 = any(&v435);
											if v436 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v402, v403) = (v434, v433);
												break 'b89;
											} else {
												(v402, v403) = (v434, v433);
												break 'b89;
											}
										}
									} else {
										(v402, v403) = (v312, v313);
										break 'b89;
									}
								}
								v404 = bsl_r(v395, splat(if false { u32::MAX } else { 0 }), v402);
								v405 = orr_r(v403, v395);
								(v180, v181) = (v405, v404);
								break 'b38;
							} else {
								(v180, v181) = (v313, v312);
								break 'b38;
							}
						} else {
							(v180, v181) = (v204, v203);
							break 'b38;
						}
					} else {
						(v180, v181) = (v130, splat(if false { u32::MAX } else { 0 }));
						break 'b38;
					}
				}
				v182 = bic_r(v102, v180);
				v183 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
				v184 = v183;
				v185 = and_r(v182, v184);
				v186 = ld_u32(((fp as u64).wrapping_add(1288)) as *const u8, iota(0), 24);
				v189 = bsl_r(v182, and_r(v183, ceq_r(v186, splat(a3 as u32))), v181);
				v61 = v189;
				break 'b5;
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

/// `wave_source_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c294fdf21f15da0(cx: Cx) {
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
	i9f8f407489109173(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_source_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c322738c6b43436(cx: Cx) {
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
	i7124d998103fa02b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `state_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c5dc869b763598a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v47: u64;
	let mut v48: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23, v24, v25, v26, v27) = (v0, a1, splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), splat(v9 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v21);
					if v28 {
						v34 = cne_r(v22, splat(4294967295u32 as u32));
						v35 = and_r(v21, v34);
						v36 = any(&v35);
						if v36 {
							'b12: {
								v39 = fla((fp as u64).wrapping_add(8960), 80);
								v40 = (l64(a0)[first(&v35) & 15] as u64);
								v42 = eq64(a0, splat64(v40 as u64));
								v43 = bic_r(v35, v42);
								v44 = any(&v43);
								if v44 {
									v47 = (fp as u64).wrapping_add(8960);
									v48 = (fp as u64).wrapping_add(20992);
									i83ee3fcd87a51726(cx, fp.wrapping_add(12288), v35, a0, v22, v47.wrapping_sub(v48));
									break 'b12;
								} else {
									v52 = (fp as u64).wrapping_add(8960);
									v53 = (fp as u64).wrapping_add(20992);
									ife9c4f19459aa930(cx, fp.wrapping_add(12288), v35, v40, v22, v52.wrapping_sub(v53));
									break 'b12;
								}
							}
							v58 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(44u64)) as *const u8, iota(0), 80);
							v60 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(48u64)) as *const u8, iota(0), 80);
							v62 = ld_u32(((fp as u64).wrapping_add(8960).wrapping_add(52u64)) as *const u8, iota(0), 80);
							v63 = bsl_r(v35, v58, v23);
							v64 = bsl_r(v35, v60, v24);
							v65 = bsl_r(v35, v62, v25);
							v67 = cge_r(a2, v63);
							v68 = and_r(v35, v67);
							v70 = clt_r(a2, v64);
							v71 = bic_r(v68, v70);
							v73 = bsl_r(v68, bsl_r(v71, splat(4294967295u32 as u32), v22), v26);
							v74 = orr_r(v27, v68);
							v75 = bic_r(v35, v74);
							v76 = bsl_r(v75, v65, v22);
							(v21, v22, v23, v24, v25, v26, v27) = (v75, v76, v63, v64, v65, v73, v74);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v30 = bic_r(v0, v27);
				v31 = bsl_r(v30, splat(4294967295u32 as u32), v26);
				v19 = v31;
				break 'b4;
			}
		} else {
			v17 = ibb7a9856b295cb8b(cx, fp.wrapping_add(0), v0, v10, a1, a2);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `parts_seal`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c63b59956d276c6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v51: u32;
	let mut v147: bool;
	let mut v144: R<1>;
	let mut v54: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v138: u32;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v203: u64;
	let mut v208: u64;
	let mut v65: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v200: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v87: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v130: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v124: R<1>;
	'b3: {
		v4 = k;
		v17 = ceq_r(a2, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v27 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v27)) {
			v31 = 1u32;
			'l6: loop {
				v32 = v31.wrapping_shl(1u32 as u32);
				v33 = any(&v4);
				if v33 {
					if ((v32 < v27)) {
						v31 = v32;
						continue 'l6;
					} else {
						v35 = v32;
						break 'b7;
					}
				} else {
					v35 = v32;
					break 'b7;
				}
			}
		} else {
			v35 = 1u32;
			break 'b7;
		}
	}
	v44 = 2u32;
	'l10: loop {
		'b17: {
			v45 = any(&v4);
			if v45 {
				v48 = ((v44 <= v35));
				if v48 {
					'b24: {
						v51 = v44.wrapping_shr(1u32 as u32);
						if v45 {
							if ((v51 > 0u32)) {
								v54 = v51;
								'l28: loop {
									(v63, v64) = (v4, a2);
									'l35: loop {
										'b43: {
											v65 = any(&v63);
											if v65 {
												v70 = clt_r(v64, splat(v35.checked_div(2u32).unwrap_or(0) as u32));
												v71 = and_r(v63, v70);
												v72 = any(&v71);
												if v72 {
													'b48: {
														v75 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
														v76 = bsl_r(v71, { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
														v77 = (v54 == v51);
														if v77 {
															v81 = add_r(mul_r(v75, splat(v44 as u32)), v76);
															v87 = v81;
															break 'b48;
														} else {
															v85 = add_r(mul_r(mul_r(v75, splat(2u32 as u32)), splat(v54 as u32)), v76);
															v87 = v85;
															break 'b48;
														}
													}
													'b54: {
														if v77 {
															v92 = sub_r(sub_r(add_r(mul_r(v75, splat(v44 as u32)), splat(v44 as u32)), splat(1u32 as u32)), v76);
															v96 = v92;
															break 'b54;
														} else {
															v94 = add_r(v87, splat(v54 as u32));
															v96 = v94;
															break 'b54;
														}
													}
													'b63: {
														v98 = cge_r(v96, splat(v27 as u32));
														v99 = and_r(v71, v98);
														v100 = bic_r(v71, v99);
														v101 = any(&v100);
														if v101 {
															v104 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v87));
															v106 = add64(splat64(a0 as u64), cat_w(v104, R([vdupq_n_u32(0); 1])));
															v107 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v104), 1);
															v109 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v96));
															v111 = add64(splat64(a0 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
															v112 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v109), 1);
															v114 = lt64s(v112, v107);
															v115 = and_r(v100, v114);
															v116 = any(&v115);
															if v116 {
																{ let i = words1(v104); stj_u64(v115, v112, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words1(v109); stj_u64(v115, v107, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v72 {
														v124 = add_r(v64, splat(a3 as u32));
														(v63, v64) = (v71, v124);
														continue 'l35;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
										'b49: {
											if v45 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v45 {
											v130 = v54.wrapping_shr(1u32 as u32);
											if v45 {
												if ((v130 > 0u32)) {
													v54 = v130;
													continue 'l28;
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										} else {
											break 'b24;
										}
									}
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					if v45 {
						v138 = v44.wrapping_shl(1u32 as u32);
						v44 = v138;
						continue 'l10;
					} else {
						(v141, v142) = (0u32, splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v141, v142) = (0u32, splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v141, v142) = (0u32, splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v45 {
					v147 = ((v141 < v27));
					if v147 {
						'b36: {
							v150 = add_r(splat(v141 as u32), a2);
							v151 = clt_r(v150, splat(v27 as u32));
							v152 = v151;
							v153 = and_r(v4, v152);
							v154 = bic_r(v4, v152);
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v150));
							v159 = ld_u64(base_on(&v153, 0u64.wrapping_add((a0 as u64))), ix_on(v153, v156), 1);
							v160 = bsl_w(v154, splat64((0i64 as i64) as u64), v159);
							v161 = ceq_r(v150, splat(0u32 as u32));
							v162 = v161;
							v163 = bic_r(v153, v162);
							v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v150, splat(1u32 as u32))));
							v169 = ld_u64(base_on(&v163, 0u64.wrapping_add((a0 as u64))), ix_on(v163, v166), 1);
							v173 = and_r(v151, orr_r(v161, ne64(v169, v160)));
							v174 = bic_r(v4, v173);
							v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
							v176 = (fp as u64).wrapping_add(3840);
							v177 = (fp as u64).wrapping_add(8192);
							i9098b59116e3a2de(cx, fp.wrapping_add(5120), v4, v175, a2, a3, a4, v176.wrapping_sub(v177));
							v181 = and_r(v4, v173);
							v182 = any(&v181);
							if v182 {
								v185 = fla((fp as u64).wrapping_add(3840), 8);
								v186 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
								v189 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v142, v186)));
								{ let i = words1(v189); stj_u64(v181, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v195 = fla((fp as u64).wrapping_add(3844), 8);
						v196 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
						v197 = add_r(v142, v196);
						if v45 {
							v200 = v141.wrapping_add(a3);
							(v141, v142) = (v200, v197);
							continue 'l17;
						} else {
							v144 = v197;
							break 'b27;
						}
					} else {
						v144 = v142;
						break 'b27;
					}
				} else {
					v144 = v142;
					break 'b27;
				}
			}
			if v19 {
				v203 = a0.wrapping_add(320u64);
				(((v203 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v144)), R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				v208 = a0.wrapping_add(328u64);
				(((v208 as u64)) as *mut u64).write_unaligned((l64(cat_w(v144, R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				return v144;
			} else {
				return v144;
			}
		}
	}
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c71796d2f89934b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = i1054f4bc82c6f17c(cx, fp.wrapping_add(3584), v2, splat64(a0 as u64), a1, splat64(a2 as u64), a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = i207757caffb87281(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = i207757caffb87281(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<1, 2>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words1(v63)[first(&v58) & 15] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a1)[first(&v67) & 15] as u64);
					v69 = (words1(v38)[first(&v67) & 15] as u32);
					v70 = ie6eebd05aa8ca113(cx, fp.wrapping_add(3584), v67, a0, v68, a2, 4u32, v69);
					v71 = bsl_r(v67, splat(v70 as u32), v60);
					v72 = bic_r(v58, v67);
					(v58, v59, v60) = (v72, v67, v71);
					continue 'l3;
				} else {
					v74 = bsl_r(v44, v60, v41);
					v49 = v74;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `runs_index`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c81e88fbc5eb5a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: i32) {
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v102: u64;
	let mut v104: u64;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v117: bool;
	let mut v119: u32;
	let mut v124: u64;
	let mut v173: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v182: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v203: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v136: u64;
	let mut v137: i64;
	let mut v145: u64;
	let mut v147: R<1>;
	let mut v209: u32;
	let mut v292: u64;
	let mut v294: R<1>;
	let mut v161: u32;
	let mut v210: i64;
	let mut v211: u64;
	let mut v215: u8;
	let mut v217: bool;
	let mut v218: i64;
	let mut v220: u64;
	let mut v298: u64;
	let mut v299: u64;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v307: u64;
	let mut v311: R<1>;
	let mut v228: u32;
	let mut v234: u32;
	let mut v232: u32;
	let mut v237: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u64;
	let mut v245: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v251: R<1>;
	let mut v254: u64;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v261: R<1>;
	let mut v264: u64;
	let mut v265: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v271: R<1>;
	let mut v274: u64;
	let mut v275: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v281: R<1>;
	let mut v284: u32;
	v18 = k;
	v22 = R([vdupq_n_u32(0); 1]);
	v38 = i27eeaca5c3c708df(cx, fp.wrapping_add(4608), v18, a0, a1);
	v40 = (((a0.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v42 = a0.wrapping_add(((v40 as u64)));
	v44 = (((a0.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v46 = (((v38 as u32)) & v44);
	(v48, v49, v50, v51) = (v18, splat(v46 as u32), splat(if false { u32::MAX } else { 0 }), v22);
	'l1: loop {
		'b4: {
			v54 = add64(splat64(v42 as u64), mul64(cat_w(v49, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v55 = { let mut b = bits(&v48); let mut o = [0; 16]; if b != 0 { let _ix = words1(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).load(Relaxed) as _; } } regs1(o) };
			v57 = ceq_r(v55, splat(0u32 as u32));
			v58 = and_r(v48, v57);
			v59 = any(&v58);
			if v59 {
				v62 = { let mut b = bits(&v58); let mut o = [0; 16]; if b != 0 { let _ix = words1(v49); let _ab: u64 = 0u64.wrapping_add((v42 as u64)); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(a1.wrapping_add(1u32) as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v63 = bsl_r(v58, v62, v55);
				v65 = ceq_r(v63, splat(0u32 as u32));
				v66 = and_r(v58, v65);
				v67 = bsl_r(v66, splat(if true { u32::MAX } else { 0 }), v50);
				v68 = orr_r(v51, v66);
				v69 = bic_r(v58, v68);
				v71 = ceq_r(v63, splat(4294967295u32 as u32));
				v72 = and_r(v69, v71);
				(v75, v76, v77, v78) = (v68, v72, v63, v67);
				break 'b4;
			} else {
				(v75, v76, v77, v78) = (v51, v22, v55, v50);
				break 'b4;
			}
		}
		'b7: {
			v79 = bic_r(v48, v75);
			v80 = bic_r(v79, v76);
			v81 = any(&v80);
			if v81 {
				v84 = if04333322ba0243f(cx, fp.wrapping_add(4608), v80, a0, sub_r(v77, splat(1u32 as u32)), a1);
				v85 = v84;
				v86 = and_r(v80, v85);
				v87 = orr_r(v75, v86);
				v88 = bic_r(v80, v87);
				v89 = bic_r(v88, v76);
				v92 = bsl_r(v89, and_r(add_r(v49, splat(1u32 as u32)), splat(v44 as u32)), v49);
				(v95, v96) = (v87, v92);
				break 'b7;
			} else {
				(v95, v96) = (v75, v49);
				break 'b7;
			}
		}
		v97 = bic_r(v48, v95);
		v98 = any(&v97);
		if v98 {
			(v48, v49, v50, v51) = (v97, v96, v78, v95);
			continue 'l1;
		} else {
			'b14: {
				v102 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
				v104 = (4u32.wrapping_mul(a1) as u64);
				(((a0.wrapping_add(((v102.wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v96)[last(&v18)] as u32));
				v109 = v78;
				v110 = and_r(v18, v109);
				v111 = any(&v110);
				if v111 {
					v114 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
					if v111 {
						if ((0u32 < v114)) {
							v119 = 0u32;
							'l19: loop {
								'b27: {
									v124 = (((a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const u64).read_unaligned();
									if ((v124 == 0u64)) {
										break 'b27;
									} else {
										if v111 {
											v136 = a0.wrapping_add(((v124 as u64)));
											v137 = ib5053ce2072de78e(cx, fp.wrapping_add(4608), v110, a0, a1, v119);
											v145 = v136.wrapping_add((((((((((((v137 as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v44)) as u64)).wrapping_mul(4u64)));
											v147 = { let mut b = bits(&v110); let mut o = [0; 16]; if b != 0 { let a = [(v145 as u64); 16]; let xs = words1(splat(a1.wrapping_add(1u32) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											(((a0.wrapping_add(((v124.wrapping_add(4u64.wrapping_mul((((v44 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v104) as u64))) as u64)) as *mut u32).write_unaligned((words1(v147)[last(&v110)] as u32));
											break 'b27;
										} else {
											break 'b27;
										}
									}
								}
								if v111 {
									v161 = v119.wrapping_add(1u32);
									if v111 {
										if ((v161 < v114)) {
											v119 = v161;
											continue 'l19;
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
				} else {
					break 'b14;
				}
			}
			v117 = any(&v18);
			if v117 {
				'b26: {
					if ((a2 > (0i64 as i32))) {
						v173 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
						if v117 {
							if ((0u32 < v173)) {
								v209 = 0u32;
								'l36: loop {
									'b44: {
										v210 = ib5053ce2072de78e(cx, fp.wrapping_add(4608), v18, a0, a1, v209);
										v211 = (v210 as u64);
										v215 = (((a0.wrapping_add(((376u32.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
										v217 = (((v215 as u32)) == 1u32);
										v218 = (v211 as i64);
										v220 = (((v218 as u64)) ^ 9223372036854775808u64);
										if v217 {
											v228 = (v220 as u32);
											v234 = v228;
											break 'b44;
										} else {
											v232 = (((((v218 as i32)) as u32)) ^ 2147483648u32);
											v234 = v232;
											break 'b44;
										}
									}
									'b47: {
										if v217 {
											v237 = (v220.wrapping_shr(32u64 as u32) as u32);
											v240 = v237;
											break 'b47;
										} else {
											v240 = 0u32;
											break 'b47;
										}
									}
									'b50: {
										v241 = a0.wrapping_add(776u64);
										v244 = v241.wrapping_add(((16u32.wrapping_mul(v209) as u64)));
										v245 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let a = [(v244 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v247 = clt_r(splat(v234 as u32), v245);
										v248 = and_r(v18, v247);
										v249 = any(&v248);
										if v249 {
											{ let b = bits(&v248); let xs = words1(splat(v234 as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v244 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b50;
										} else {
											break 'b50;
										}
									}
									'b53: {
										v254 = v244.wrapping_add(4u64);
										v255 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let a = [(v254 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v257 = cgt_r(splat(v234 as u32), v255);
										v258 = and_r(v18, v257);
										v259 = any(&v258);
										if v259 {
											{ let b = bits(&v258); let xs = words1(splat(v234 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v254 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b53;
										} else {
											break 'b53;
										}
									}
									'b56: {
										v264 = v244.wrapping_add(8u64);
										v265 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let a = [(v264 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v267 = clt_r(splat(v240 as u32), v265);
										v268 = and_r(v18, v267);
										v269 = any(&v268);
										if v269 {
											{ let b = bits(&v268); let xs = words1(splat(v240 as u32)); let mut t = u32::MAX; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.min(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v264 as u64) as *mut u32).fetch_min(t, Relaxed) }; }
											break 'b56;
										} else {
											break 'b56;
										}
									}
									'b59: {
										v274 = v244.wrapping_add(12u64);
										v275 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let a = [(v274 as u64); 16];   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
										v277 = cgt_r(splat(v240 as u32), v275);
										v278 = and_r(v18, v277);
										v279 = any(&v278);
										if v279 {
											{ let b = bits(&v278); let xs = words1(splat(v240 as u32)); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v274 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
											break 'b59;
										} else {
											break 'b59;
										}
									}
									if v117 {
										v284 = v209.wrapping_add(1u32);
										if v117 {
											if ((v284 < v173)) {
												v209 = v284;
												continue 'l36;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
				'b37: {
					v177 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
					v179 = a0.wrapping_add(((v177 as u64)));
					v182 = add64(splat64(v179 as u64), mul64(cat_w(v96, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
					v184 = { let mut b = bits(&v18); let mut o = [0; 16]; if b != 0 { let _ix = words1(v96); let _ab: u64 = 0u64.wrapping_add((v179 as u64)); let xs = words1(splat(((a2 as u32)) as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(4)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
					v187 = v184;
					v188 = ceq_r(v187, splat((0i64 as i32) as u32));
					v191 = and_r(v188, splat(if ((a2 != (0i64 as i32))) { u32::MAX } else { 0 }));
					v192 = bic_r(v18, v191);
					v193 = bsl_r(v192, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32));
					v194 = cne_r(v187, splat((0i64 as i32) as u32));
					v198 = and_r(v194, ceq_r(add_r(v187, splat(a2 as u32)), splat((0i64 as i32) as u32)));
					v199 = bic_r(v18, v198);
					v203 = sub_r(v193, bsl_r(v199, splat((0i64 as i32) as u32), splat((1i64 as i32) as u32)));
					v205 = cne_r(v203, splat((0i64 as i32) as u32));
					v206 = and_r(v18, v205);
					v207 = any(&v206);
					if v207 {
						v292 = a0.wrapping_add(644u64);
						{ let mut b = bits(&v206); if b != 0 { let a = [(v292 as u64); 16]; let xs = words1(v203);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
						break 'b37;
					} else {
						break 'b37;
					}
				}
				v298 = v38.wrapping_mul(((a2 as u64)));
				v299 = a0.wrapping_add(636u64);
				v300 = (v298 as u32);
				v301 = { let b = bits(&v18); let x = (v300 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v299 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
				v304 = clt_r(add_r(v301, splat(v300 as u32)), v301);
				v305 = bic_r(v18, v304);
				v306 = bsl_r(v305, splat(0u32 as u32), splat(1u32 as u32));
				v307 = a0.wrapping_add(640u64);
				{ let mut b = bits(&v18); if b != 0 { let a = [(v307 as u64); 16]; let xs = words1(add_r(splat(((v298.wrapping_shr(32u64 as u32) as u32)) as u32), v306));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c8365f84a51e4df(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 15] as u64);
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
				v69 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v61, v67);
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
								v143 = ie85fef5c1850edc9(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3c9b028194e19335(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v31 = fla((fp as u64).wrapping_add(0), 4);
		v32 = (fp as u64).wrapping_add(0);
		v33 = a2.wrapping_sub(v32);
		v34 = add64(v31, splat64(v33 as u64));
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v10 = ie3ccdbd1f9bbf9f1(cx, fp.wrapping_add(2048), v0, a0, a1, 7u32);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			sta_u32_o(a3, v13, a1);
			(v19, v20) = (v13, 3u32);
			break 'b3;
		} else {
			(v19, v20) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v21 = bic_r(v0, v19);
		v22 = any(&v21);
		if v22 {
			v24 = ie40f73ccac6ab2b2(cx, fp.wrapping_add(2048), v21, a0, v10);
			{ let v: R<2> = v24; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v21, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v21, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v33 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
			v26 = bsl_r(v21, splat(4294967295u32 as u32), splat(v20 as u32));
			v29 = v26;
			break 'b6;
		} else {
			v29 = splat(v20 as u32);
			break 'b6;
		}
	}
	return v29;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ca1345d6d0bad49(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v2: R<1>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = fla((fp as u64).wrapping_add(17920), 368);
	v33 = add64(splat64(a2 as u64), v32);
	v34 = add64(v33, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 368), [(v30.wrapping_add(0u64) as u64); 16], &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(a1 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(320u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(324u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(328u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(332u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(336u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(340u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(344u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(352u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(360u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	return ;
}

/// `same_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cb78253deda7bef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v33: u64;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v23: R<1>;
	let mut v48: u32;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v13 = false;
	(v15, v16, v17, v18) = (v3, 0u32, splat(if v13 { u32::MAX } else { 0 }), v10);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v27 = clt_r(splat(v16 as u32), a2);
				v28 = and_r(v15, v27);
				v29 = any(&v28);
				if v29 {
					v33 = (4u32.wrapping_mul(v16) as u64);
					v36 = and_r((lo::<1, 2>(shr64(a1, (v33 as u32) % 64))), splat(15u32 as u32));
					v37 = i9be11fde4535e6dc(cx, fp.wrapping_add(9216), v28, a0, a3, v36);
					v38 = i9be11fde4535e6dc(cx, fp.wrapping_add(9216), v28, a0, a4, v36);
					v40 = ne64(v37, v38);
					v41 = and_r(v28, v40);
					v42 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v17);
					v43 = orr_r(v18, v41);
					v44 = bic_r(v28, v43);
					v45 = any(&v44);
					if v45 {
						v48 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18) = (v44, v48, v42, v43);
						continue 'l1;
					} else {
						(v21, v22) = (v43, v42);
						break 'b6;
					}
				} else {
					(v21, v22) = (v18, v17);
					break 'b6;
				}
			} else {
				(v21, v22) = (v18, v17);
				break 'b6;
			}
		}
		v23 = bic_r(v3, v21);
		return bsl_r(v23, splat(if true { u32::MAX } else { 0 }), v22);
	}
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cbb765dada3bf47(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: R<2>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<1>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v156: R<2>;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v168: R<2>;
	let mut v169: R<1>;
	let mut v170: R<2>;
	let mut v177: R<2>;
	let mut v252: u64;
	let mut v180: R<2>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v191: R<2>;
	let mut v192: u64;
	let mut v193: u64;
	let mut v196: R<1>;
	let mut v197: R<2>;
	let mut v198: u64;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v214: R<2>;
	let mut v215: u64;
	let mut v216: u64;
	let mut v219: R<2>;
	let mut v220: u64;
	let mut v221: u64;
	let mut v224: R<2>;
	let mut v225: u64;
	let mut v228: R<1>;
	let mut v229: R<2>;
	let mut v230: u64;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v237: R<2>;
	let mut v239: R<1>;
	let mut v241: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(115200);
	ic086693179f2f1dc(cx, fp.wrapping_add(98304), v6, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 15] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = if762121b01fc084b(cx, fp.wrapping_add(98304), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = id2ad57e00e046617(cx, fp.wrapping_add(98304), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(16u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				'b12: {
					v106 = fla((fp as u64).wrapping_add(19968), 216);
					v107 = (fp as u64).wrapping_add(19968);
					v108 = (fp as u64).wrapping_add(118272);
					i0ee279d87f083a91(cx, fp.wrapping_add(98304), v103, v53, v68, v71, true, v107.wrapping_sub(v108));
					v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = icf4e1a1928d3c175(cx, fp.wrapping_add(98304), v103, v53, v114);
					v116 = fla((fp as u64).wrapping_add(33792), 64);
					v117 = (fp as u64).wrapping_add(33792);
					v118 = (fp as u64).wrapping_add(101376);
					i861da499a9c61209(cx, fp.wrapping_add(98304), v103, v115, v112, v117.wrapping_sub(v118));
					v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
					v124 = ld_u32(((fp as u64).wrapping_add(33792).wrapping_add(16u64)) as *const u8, iota(0), 64);
					v125 = (((v113 as u64)) as *const u32).read_unaligned();
					v126 = icf4e1a1928d3c175(cx, fp.wrapping_add(98304), v103, v53, v125);
					v128 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v129 = icf4e1a1928d3c175(cx, fp.wrapping_add(98304), v103, v53, v128);
					v130 = fla((fp as u64).wrapping_add(98304), 64);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v103, 64);
					v132 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v134 = lda_u32_o(add64(v132, splat64(4u64 as u64)), v103);
					v135 = fla((fp as u64).wrapping_add(38144), 104);
					v136 = (fp as u64).wrapping_add(38144);
					v137 = (fp as u64).wrapping_add(124416);
					i158d074e7d95cfaa(cx, fp.wrapping_add(98304), v103, splat64(v129 as u64), v106, v134, v136.wrapping_sub(v137));
					v141 = ld_u64(((fp as u64).wrapping_add(38144).wrapping_add(0u64)) as *const u8, iota(0), 104);
					v143 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
					v145 = lda_u32_o(add64(v122, splat64(20u64 as u64)), v103);
					v147 = clt_r(v94, v145);
					v148 = and_r(v103, v147);
					v149 = any(&v148);
					if v149 {
						i56163e9d26997f52(cx, fp.wrapping_add(98304), v148, v106, v116, v135, splat64(v126 as u64), v94);
						break 'b12;
					} else {
						break 'b12;
					}
				}
				'b15: {
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v103, 64);
					v156 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v158 = lda_u32_o(add64(v156, splat64(0u64 as u64)), v103);
					v160 = clt_r(v94, v158);
					v161 = and_r(v103, v160);
					v162 = any(&v161);
					if v162 {
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v161, 64);
						v165 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v166 = fla((fp as u64).wrapping_add(98328), 64);
						v167 = ld_u32(((fp as u64).wrapping_add(98328)) as *const u8, iota(0), 64);
						v168 = fla((fp as u64).wrapping_add(98348), 64);
						v169 = ld_u32(((fp as u64).wrapping_add(98348)) as *const u8, iota(0), 64);
						v170 = fla((fp as u64).wrapping_add(100864), 4);
						{ let v: R<2> = v165; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v161, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v161, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(0u64)).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = v167; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v161, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						{ let v = v169; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v161, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(100864).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v177 = fla((fp as u64).wrapping_add(44800), 4);
						v252 = (fp as u64).wrapping_add(44800);
						cpyw((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(100864), &v161, 16);
						cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v161, 64);
						v180 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
						v182 = lda_u32_o(add64(v180, splat64(0u64 as u64)), v161);
						v183 = ic46da951f017f104(cx, fp.wrapping_add(98304), v161, v252, v182, v94);
						sta_u32_o(add64(v122, cat_w(add_r(v124, mul_r(splat(4u32 as u32), v183)), R([vdupq_n_u32(0); 1]))), v161, v94);
						break 'b15;
					} else {
						break 'b15;
					}
				}
				v191 = fla((fp as u64).wrapping_add(45312), 216);
				v192 = (fp as u64).wrapping_add(45312);
				v193 = (fp as u64).wrapping_add(114176);
				i3c1b79316a637309(cx, fp.wrapping_add(98304), v103, v106, v192.wrapping_sub(v193));
				v196 = ld_u32(((fp as u64).wrapping_add(45312)) as *const u8, iota(0), 216);
				v197 = fla((fp as u64).wrapping_add(52224), 216);
				v198 = (fp as u64).wrapping_add(52224);
				i3c1b79316a637309(cx, fp.wrapping_add(98304), v103, v106, v198.wrapping_sub(v193));
				v202 = ld_u32(((fp as u64).wrapping_add(52224).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v203 = add_r(v196, v202);
				cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v103, 64);
				v205 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
				v207 = lda_u32_o(add64(v205, splat64(4u64 as u64)), v103);
				v210 = clt_r(v94, mul_r(v203, v207));
				v211 = and_r(v103, v210);
				v212 = any(&v211);
				if v212 {
					v214 = fla((fp as u64).wrapping_add(68352), 480);
					v215 = (fp as u64).wrapping_add(68352);
					v216 = (fp as u64).wrapping_add(135680);
					i4bbd02f1cba6c001(cx, fp.wrapping_add(98304), v211, v106, splat64(v126 as u64), v215.wrapping_sub(v216));
					v219 = fla((fp as u64).wrapping_add(59136), 288);
					v220 = (fp as u64).wrapping_add(59136);
					v221 = (fp as u64).wrapping_add(126464);
					ie89681207319f632(cx, fp.wrapping_add(98304), v211, v135, v214, splat64(v126 as u64), v220.wrapping_sub(v221));
					v224 = fla((fp as u64).wrapping_add(83712), 216);
					v225 = (fp as u64).wrapping_add(83712);
					i3c1b79316a637309(cx, fp.wrapping_add(98304), v211, v106, v225.wrapping_sub(v193));
					v228 = ld_u32(((fp as u64).wrapping_add(83712)) as *const u8, iota(0), 216);
					v229 = fla((fp as u64).wrapping_add(90624), 216);
					v230 = (fp as u64).wrapping_add(90624);
					i3c1b79316a637309(cx, fp.wrapping_add(98304), v211, v106, v230.wrapping_sub(v193));
					v234 = ld_u32(((fp as u64).wrapping_add(90624).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v235 = add_r(v228, v234);
					cpyb((fp as u64).wrapping_add(98304), (fp as u64).wrapping_add(33792), &v211, 64);
					v237 = ld_u64(((fp as u64).wrapping_add(98304)) as *const u8, iota(0), 64);
					v239 = lda_u32_o(add64(v237, splat64(4u64 as u64)), v211);
					v241 = i4d3d47712af6aea3(cx, fp.wrapping_add(98304), v211, v219, mul_r(v235, v239), v94);
					sta_u32_o(add64(v141, cat_w(add_r(v143, mul_r(splat(4u32 as u32), v241)), R([vdupq_n_u32(0); 1]))), v211, v94);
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

/// `k0_is_statement`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cc4843919a9014a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v6 = cne_r(a1, splat(0u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = add64(a0, splat64(8u64 as u64));
			v12 = lda_u64(v11, v8);
			v13 = add64(a0, splat64(40u64 as u64));
			v14 = lda_u64(v11, v8);
			v15 = i607752d647370056(cx, fp.wrapping_add(1024), v8, v12, v13, v14, a1);
			v17 = bsl_r(v8, ceq_r(v15, splat(0u32 as u32)), v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	'b6: {
		v21 = v20;
		v22 = and_r(v0, v21);
		v23 = any(&v22);
		if v23 {
			v25 = id779aa00055e454c(cx, fp.wrapping_add(1024), v22, a0, a1);
			v26 = bsl_r(v22, v25, v20);
			v29 = v26;
			break 'b6;
		} else {
			v29 = v20;
			break 'b6;
		}
	}
	return v29;
}

/// `wv_owner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ccee57f7958354a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v11: R<2>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	'b3: {
		v0 = k;
		v11 = add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1])));
		v12 = lda_u32(v11, v0);
		v13 = ceq_r(v12, splat(6u32 as u32));
		v16 = orr_r(v13, ceq_r(v12, splat(8u32 as u32)));
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u32(v11, v17);
			v22 = ceq_r(v20, splat(4u32 as u32));
			v23 = bic_r(v17, v22);
			v25 = ceq_r(v20, splat(7u32 as u32));
			v26 = bic_r(v23, v25);
			v28 = ceq_r(v20, splat(8u32 as u32));
			v29 = bic_r(v26, v28);
			v33 = bsl_r(v17, bsl_r(v23, bsl_r(v26, bsl_r(v29, v20, splat(6u32 as u32)), splat(1u32 as u32)), splat(3u32 as u32)), splat(5u32 as u32));
			v36 = v33;
			break 'b3;
		} else {
			v36 = splat(5u32 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3cd749e3132a98ef(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64) {
	let mut v1: R<1>;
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
		i94fe8d8cb79d5499(cx, fp.wrapping_add(44032), v1, a0, a2, v19.wrapping_sub(v20));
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

/// `rows_init`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ce0eecfa520a7ec(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: u32, a5: u32) {
	let mut v0: R<1>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v28: u64;
	let mut v71: u64;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v43: bool;
	let mut v45: R<1>;
	let mut v49: R<1>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v66 = fla((fp as u64).wrapping_add(0), 4);
		v67 = (fp as u64).wrapping_add(0);
		v68 = a3.wrapping_sub(v67);
		v69 = add64(v66, splat64(v68 as u64));
		if ((0u32 < a4)) {
			v21 = 0u32;
			'l3: loop {
				v22 = v21.wrapping_mul(776u32);
				v23 = add_r(a2, splat(v22 as u32));
				v24 = add_r(v23, splat(0u32 as u32));
				v26 = add64(splat64(a0 as u64), cat_w(v24, R([vdupq_n_u32(0); 1])));
				v28 = ((v21 as u64)).wrapping_mul(4u64);
				v71 = v28.wrapping_shl(5u64 as u32);
				v29 = add64(v69, splat64(v71 as u64));
				v30 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				{ let i = words1(v24); stj_u32(v0, and_r(v30, splat(255u32 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v33 = add_r(v23, splat(4u32 as u32));
				v35 = add64(splat64(a0 as u64), cat_w(v33, R([vdupq_n_u32(0); 1])));
				v36 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v68 as u64)).wrapping_add((v71 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v38 = ceq_r(v36, splat(65540u32 as u32));
				v39 = bic_r(v0, v38);
				{ let i = words1(v33); stj_u32(v0, bsl_r(v39, splat((0i64 as i32) as u32), splat(((2147483648u32 as i32)) as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v43 = any(&v0);
				if v43 {
					v58 = v21.wrapping_add(1u32);
					if v43 {
						if ((v58 < a4)) {
							v21 = v58;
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
	v45 = add_r(a1, splat(8u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v45, 1, v0, splat(a5 as u32));
	v49 = add_r(a1, splat(20u32 as u32));
	stg_u32_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v49, 1, v0, splat(a4 as u32));
	ib066ee683a53d67d(cx, fp.wrapping_add(2560), v0, a0, add_r(a1, splat(24u32 as u32)), a2, a4, 8u32);
	return ;
}

/// `intern_made_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ce339c17d6d7812(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 15] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v54 {
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d28144ebc685b64(cx: Cx) {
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
	i309c1a4f9bef7835(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d53a3bd4f3f55c8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v31: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v57: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: R<1>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v31 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 368);
			v23 = fla((fp as u64).wrapping_add(19968), 368);
			v24 = (fp as u64).wrapping_add(19968);
			v25 = (fp as u64).wrapping_add(63488);
			ia324e76e9192b00f(cx, fp.wrapping_add(32768), v0, a0, v18, 0u32, a1, 1u32, a2, v24.wrapping_sub(v25));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(19968), &v0, 368);
			v29 = ic972d4fdf4d330e0(cx, fp.wrapping_add(32768), v0, v22);
			(v33, v34, v35, v36) = (v0, v29, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v37 = any(&v33);
					if v37 {
						v45 = cne_r(v34, splat(4294967295u32 as u32));
						v46 = and_r(v33, v45);
						v47 = any(&v46);
						if v47 {
							'b12: {
								v50 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(32768), v46, a0, splat(v18 as u32), v34, splat(2u32 as u32));
								v51 = eq64(v50, a3);
								v52 = v51;
								v53 = and_r(v46, v52);
								v54 = any(&v53);
								if v54 {
									v57 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(32768), v53, a0, splat(v18 as u32), v34, splat(3u32 as u32));
									v59 = bsl_r(v53, eq64(v57, a4), v51);
									v62 = v59;
									break 'b12;
								} else {
									v62 = v51;
									break 'b12;
								}
							}
							'b15: {
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = any(&v64);
								if v65 {
									v67 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(32768), v64, a0, splat(v18 as u32), v34, splat(4u32 as u32));
									v69 = bsl_r(v64, eq64(v67, a5), v62);
									v72 = v69;
									break 'b15;
								} else {
									v72 = v62;
									break 'b15;
								}
							}
							'b18: {
								v73 = v72;
								v74 = and_r(v46, v73);
								v75 = any(&v74);
								if v75 {
									v77 = i4a0c317ed7bcc2bd(cx, fp.wrapping_add(32768), v74, a0, splat(v18 as u32), v34, splat(5u32 as u32));
									v79 = bsl_r(v74, (lo::<1, 2>(v77)), v35);
									v80 = orr_r(v36, v74);
									(v83, v84) = (v80, v79);
									break 'b18;
								} else {
									(v83, v84) = (v36, v35);
									break 'b18;
								}
							}
							v85 = bic_r(v46, v83);
							v86 = any(&v85);
							if v86 {
								v88 = ic972d4fdf4d330e0(cx, fp.wrapping_add(32768), v85, v22);
								(v33, v34, v35, v36) = (v85, v88, v84, v83);
								continue 'l4;
							} else {
								(v39, v40) = (v83, v84);
								break 'b9;
							}
						} else {
							(v39, v40) = (v36, v35);
							break 'b9;
						}
					} else {
						(v39, v40) = (v36, v35);
						break 'b9;
					}
				}
				v41 = bic_r(v0, v39);
				v42 = bsl_r(v41, splat(4294967295u32 as u32), v40);
				v31 = v42;
				break 'b3;
			}
		}
	}
	return v31;
}

/// `layer_part`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3d7f2f6ff3b0bdf6(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32_o(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i9e5fb8471b081e7d(cx, fp.wrapping_add(4608), v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R([{ let r = 0usize; vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1)) }]);
							v44 = lda_u64(v15, v38);
							v45 = i7dee85b540141b25(cx, fp.wrapping_add(6144), v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = i7dee85b540141b25(cx, fp.wrapping_add(6144), v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = idd28de8126991cb4(cx, fp.wrapping_add(0), v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

