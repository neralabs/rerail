//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icf5f9f56e25b865c(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v13: R<2>;
	let mut v63: u32;
	let mut v65: u32;
	let mut v66: u32;
	let mut v67: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v100: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v123: R<2>;
	let mut v119: u32;
	let mut v121: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: R<2>;
	let mut v153: u32;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v172: u32;
	let mut v179: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v228: u32;
	let mut v201: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v205: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v239: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v209: bool;
	let mut v224: u32;
	let mut v240: u64;
	let mut v241: u32;
	let mut v242: u64;
	let mut v244: u32;
	let mut v245: u32;
	let mut v250: u64;
	let mut v251: bool;
	let mut v212: R<2>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v218: u32;
	let mut v260: u64;
	let mut v261: bool;
	let mut v222: R<2>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v281: u64;
	let mut v282: bool;
	let mut v291: u64;
	let mut v292: bool;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v304: u32;
	let mut v305: u64;
	let mut v307: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v313: R<2>;
	let mut v314: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v328: bool;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v336: R<2>;
	let mut v337: bool;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v343: R<4>;
	let mut v344: u32;
	let mut v399: bool;
	let mut v386: u32;
	let mut v350: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v352: R<2>;
	let mut v354: R<4>;
	let mut v355: u32;
	let mut v410: u64;
	let mut v411: u32;
	let mut v418: u32;
	let mut v421: R<2>;
	let mut v422: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: bool;
	let mut v361: u32;
	let mut v359: u32;
	let mut v428: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v366: u32;
	let mut v375: R<2>;
	let mut v376: u32;
	let mut v436: u32;
	let mut v442: u64;
	let mut v448: R<2>;
	let mut v450: u32;
	let mut v456: u64;
	let mut v462: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v382: u32;
	let mut v380: u32;
	let mut v464: u32;
	let mut v384: R<2>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v13, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v13, v102);
			v104 = any(&v103);
			if v104 {
				'b8: {
					v107 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v108 = (v107 != 0u32);
					if v108 {
						v123 = splat(if v108 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v119 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v121 = bsl_r(v103, splat(if ((v119 != 0u32)) { u32::MAX } else { 0 }), splat(if v108 { u32::MAX } else { 0 }));
						v123 = v121;
						break 'b8;
					}
				}
				v124 = bsl_r(v103, v123, v101);
				v111 = v124;
				break 'b7;
			} else {
				v111 = v101;
				break 'b7;
			}
		}
		v112 = v111;
		v113 = and_r(v13, v112);
		v114 = bic_r(v13, v113);
		v115 = any(&v114);
		if v115 {
			v127 = cne_r(v95, splat(0u32 as u32));
			v128 = and_r(v114, v127);
			v129 = orr_r(v113, v128);
			v130 = bic_r(v114, v129);
			v131 = any(&v130);
			if v131 {
				v135 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v135);
				v138 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v138);
				v141 = (((v139.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v143 = (((v136.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v144 = 4u32.wrapping_add(v143);
				v145 = (((v84 as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				(((v146 as u64)) as *mut u32).write_unaligned(0u32);
				v148 = (cx.fp as u64).wrapping_add(22528);
				(((v148 as u64)) as *mut u32).write_unaligned(0u32);
				(v152, v153, v154, v155, v156, v157) = (v130, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v158 = any(&v152);
						if v158 {
							v166 = splat(if ((v153 < v141)) { u32::MAX } else { 0 });
							v167 = and_r(v152, v166);
							v168 = any(&v167);
							if v168 {
								'b25: {
									v172 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v179 = (((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v172.wrapping_mul(v153).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v182 = splat(if ((v179.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
									v183 = and_r(v167, v182);
									v184 = bic_r(v167, v183);
									v185 = bic_r(v184, v129);
									v186 = any(&v185);
									if v186 {
										'b28: {
											v189 = i80a15448b62f637f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145);
											if v189 {
												v201 = bsl_r(v185, add_r(v154, splat(((v179 & 268435455u32)) as u32)), v154);
												(v207, v208) = (v201, v155);
												break 'b28;
											} else {
												v205 = bsl_r(v185, add_r(v155, splat(((v179 & 268435455u32)) as u32)), v155);
												(v207, v208) = (v154, v205);
												break 'b28;
											}
										}
										v209 = iee42f078bff880a6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145, v146, v148);
										if v209 {
											'b40: {
												v212 = bsl_r(v185, add_r(v156, splat(1u32 as u32)), v156);
												v213 = (((v148 as u64)) as *const u32).read_unaligned();
												if ((v213 == 4294967295u32)) {
													v220 = 0u32;
													break 'b40;
												} else {
													v218 = (((v148 as u64)) as *const u32).read_unaligned();
													v220 = v218;
													break 'b40;
												}
											}
											v222 = bsl_r(v185, add_r(v157, splat(v220 as u32)), v157);
											(v192, v193, v194, v195) = (v207, v208, v212, v222);
											break 'b25;
										} else {
											(v192, v193, v194, v195) = (v207, v208, v156, v157);
											break 'b25;
										}
									} else {
										(v192, v193, v194, v195) = (v154, v155, v156, v157);
										break 'b25;
									}
								}
								v196 = bic_r(v167, v129);
								v197 = any(&v196);
								if v197 {
									v224 = v153.wrapping_add(1u32);
									(v152, v153, v154, v155, v156, v157) = (v196, v224, v192, v193, v194, v195);
									continue 'l13;
								} else {
									(v160, v161, v162, v163) = (v193, v192, v194, v195);
									break 'b18;
								}
							} else {
								(v160, v161, v162, v163) = (v155, v154, v156, v157);
								break 'b18;
							}
						} else {
							(v160, v161, v162, v163) = (v155, v154, v156, v157);
							break 'b18;
						}
					}
					if v131 {
						'b31: {
							v228 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v228 != 0u32)) {
								v239 = 0u32;
								break 'b31;
							} else {
								v234 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v235 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v234);
								v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v239 = v237;
								break 'b31;
							}
						}
						v240 = v81.wrapping_add(28u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v241);
						v244 = (((v242.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v245 = 4u32.wrapping_mul(v144);
						v250 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v239 as u32), v160))), R([vdupq_n_u32(0); 2])))[first(&v130) & 7] as u64);
						v251 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 4u32, v250);
						if ((!v251)) {
							return ;
						} else {
							if v131 {
								v260 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v244 as u32), v161))), R([vdupq_n_u32(0); 2])))[first(&v130) & 7] as u64);
								v261 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 7u32, v260);
								if ((!v261)) {
									return ;
								} else {
									if v131 {
										v267 = v81.wrapping_add(72u64);
										v268 = (((v267 as u64)) as *const u32).read_unaligned();
										v269 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v268);
										v271 = (((v269.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v272 = v81.wrapping_add(76u64);
										v273 = (((v272 as u64)) as *const u32).read_unaligned();
										v274 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v273);
										v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v281 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v271 as u32), v162))), R([vdupq_n_u32(0); 2])))[first(&v130) & 7] as u64);
										v282 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 18u32, v281);
										if ((!v282)) {
											return ;
										} else {
											if v131 {
												v291 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v276) as u32), v163), R([vdupq_n_u32(0); 2])))[first(&v130) & 7] as u64);
												v292 = id277738aaeb6a4df(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 19u32, v291);
												if ((!v292)) {
													return ;
												} else {
													if v131 {
														v299 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
														v300 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v299);
														i011f41548b026420(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v136, v139, v300, v141, v145, 9u32);
														v302 = (((v267 as u64)) as *const u32).read_unaligned();
														v303 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v302);
														v304 = (((v272 as u64)) as *const u32).read_unaligned();
														v305 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v304);
														v307 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
														v308 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v307);
														v309 = (((v240 as u64)) as *const u32).read_unaligned();
														v310 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v309);
														(v313, v314, v315, v316) = (v130, 0u32, splat(v271 as u32), splat(v276 as u32));
														'l53: loop {
															'b58: {
																v317 = any(&v313);
																if v317 {
																	v323 = splat(if ((v314 < v141)) { u32::MAX } else { 0 });
																	v324 = and_r(v313, v323);
																	v325 = any(&v324);
																	if v325 {
																		'b63: {
																			v328 = iee42f078bff880a6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v324, v136, v139, v314, v145, v146, v148);
																			if ((!v328)) {
																				(v334, v335) = (v315, v316);
																				break 'b63;
																			} else {
																				if v325 {
																					'b73: {
																						v340 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v315));
																						v341 = add_r(v340, splat(8u32 as u32));
																						v343 = add64(splat64(v303 as u64), cat_w(v341, R([vdupq_n_u32(0); 2])));
																						v344 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v344 == 4294967295u32)) {
																							v350 = splat(4294967295u32 as u32);
																							break 'b73;
																						} else {
																							v350 = v316;
																							break 'b73;
																						}
																					}
																					'b83: {
																						{ let i = words2(v341); stj_u32(v324, v350, |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v352 = add_r(v340, splat(12u32 as u32));
																						v354 = add64(splat64(v303 as u64), cat_w(v352, R([vdupq_n_u32(0); 2])));
																						v355 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v355 == 4294967295u32)) {
																							v361 = 0u32;
																							break 'b83;
																						} else {
																							v359 = (((v148 as u64)) as *const u32).read_unaligned();
																							v361 = v359;
																							break 'b83;
																						}
																					}
																					'b91: {
																						{ let i = words2(v352); stj_u32(v324, splat(v361 as u32), |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v363 = (((v146 as u64)) as *const u32).read_unaligned();
																						v364 = 4u32.wrapping_add(v363);
																						v366 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						(((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v366.wrapping_mul(v314).wrapping_add(v364))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v315)[last(&v324)] as u32));
																						v375 = bsl_r(v324, add_r(v315, splat(1u32 as u32)), v315);
																						v376 = (((v148 as u64)) as *const u32).read_unaligned();
																						if ((v376 == 4294967295u32)) {
																							v382 = 0u32;
																							break 'b91;
																						} else {
																							v380 = (((v148 as u64)) as *const u32).read_unaligned();
																							v382 = v380;
																							break 'b91;
																						}
																					}
																					v384 = bsl_r(v324, add_r(v316, splat(v382 as u32)), v316);
																					(v334, v335) = (v375, v384);
																					break 'b63;
																				} else {
																					(v334, v335) = (v315, v316);
																					break 'b63;
																				}
																			}
																		}
																		v336 = bic_r(v324, v129);
																		v337 = any(&v336);
																		if v337 {
																			v386 = v314.wrapping_add(1u32);
																			(v313, v314, v315, v316) = (v336, v386, v334, v335);
																			continue 'l53;
																		} else {
																			(v319, v320) = (v334, v335);
																			break 'b58;
																		}
																	} else {
																		(v319, v320) = (v315, v316);
																		break 'b58;
																	}
																} else {
																	(v319, v320) = (v315, v316);
																	break 'b58;
																}
															}
															if v131 {
																(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v319)[last(&v130)] as u32));
																(((v305.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v320)[last(&v130)] as u32));
																(v395, v396, v397, v398) = (v130, 0u32, splat(v244 as u32), splat(v239 as u32));
																'l66: loop {
																	'b76: {
																		v399 = any(&v395);
																		if v399 {
																			v405 = splat(if ((v396 < v141)) { u32::MAX } else { 0 });
																			v406 = and_r(v395, v405);
																			v407 = any(&v406);
																			if v407 {
																				'b86: {
																					v410 = v139.wrapping_add(324u64);
																					v411 = (((v410 as u64)) as *const u32).read_unaligned();
																					v418 = (((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v411.wrapping_mul(v396).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v421 = splat(if ((v418.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																					v422 = and_r(v406, v421);
																					v423 = bic_r(v406, v422);
																					v424 = bic_r(v423, v129);
																					v425 = any(&v424);
																					if v425 {
																						v428 = i80a15448b62f637f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v424, v136, v139, v396, v145);
																						if v428 {
																							v436 = (((v410 as u64)) as *const u32).read_unaligned();
																							v442 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v436.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v442 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v397))[last(&v424)] as u32));
																							v448 = bsl_r(v424, add_r(v397, splat(((v418 & 268435455u32)) as u32)), v397);
																							(v431, v432) = (v448, v398);
																							break 'b86;
																						} else {
																							v450 = (((v410 as u64)) as *const u32).read_unaligned();
																							v456 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v450.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v456 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v398))[last(&v424)] as u32));
																							v462 = bsl_r(v424, add_r(v398, splat(((v418 & 268435455u32)) as u32)), v398);
																							(v431, v432) = (v397, v462);
																							break 'b86;
																						}
																					} else {
																						(v431, v432) = (v397, v398);
																						break 'b86;
																					}
																				}
																				v433 = bic_r(v406, v129);
																				v434 = any(&v433);
																				if v434 {
																					v464 = v396.wrapping_add(1u32);
																					(v395, v396, v397, v398) = (v433, v464, v431, v432);
																					continue 'l66;
																				} else {
																					(v401, v402) = (v432, v431);
																					break 'b76;
																				}
																			} else {
																				(v401, v402) = (v398, v397);
																				break 'b76;
																			}
																		} else {
																			(v401, v402) = (v398, v397);
																			break 'b76;
																		}
																	}
																	if v131 {
																		(((v308.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v401)[last(&v130)] as u32));
																		(((v308.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
																		(((v310.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v402)[last(&v130)] as u32));
																		(((v310.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
																		return ;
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

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfbd83e49f94e062(cx: Cx) {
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
	ia87cd2ce7db7319e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn icfe9a24a2d8d0968(cx: Cx) {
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
	i88bc5edd1694d2b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `scan_item`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id008e4ae3a109830(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v4: R<2>;
	let mut v11: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: u64;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<4>;
	let mut v62: u32;
	let mut v63: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<4>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v175: R<4>;
	let mut v176: R<4>;
	let mut v177: u64;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v185: R<4>;
	let mut v189: R<4>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<4>;
	let mut v199: R<2>;
	let mut v206: R<4>;
	let mut v210: R<4>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v22 = fla((cx.fp as u64).wrapping_add(1304), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(1305), 32);
		{ let i = words2(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1308), 32);
		{ let i = words2(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(1280), 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla((cx.fp as u64).wrapping_add(2304), 24);
			v37 = (l64(v35)[first(&v30) & 7] as u64);
			i6d6f735215adb952(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla((cx.fp as u64).wrapping_add(11264), 24);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(11264), &v30, 24);
			cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v30, 24);
			v42 = fla((cx.fp as u64).wrapping_add(7680), 32);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v50 = sub_r(a4, a3);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla((cx.fp as u64).wrapping_add(1280), 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla((cx.fp as u64).wrapping_add(9472), 24);
				zrob((cx.fp as u64).wrapping_add(9472), &v57, 24);
				{ let i = words2(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla((cx.fp as u64).wrapping_add(9480), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla((cx.fp as u64).wrapping_add(9484), 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla((cx.fp as u64).wrapping_add(9488), 24);
				{ let i = words2(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla((cx.fp as u64).wrapping_add(10240), 24);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v57, 24);
				v74 = fla((cx.fp as u64).wrapping_add(2816), 24);
				cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v57, 24);
				cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v57, 24);
				{ let i = words2(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla((cx.fp as u64).wrapping_add(7680), 32);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v57, 32);
				v80 = orr_r(v46, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v46;
				break 'b8;
			}
		}
		v84 = bic_r(v47, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla((cx.fp as u64).wrapping_add(1280), 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla((cx.fp as u64).wrapping_add(9472), 24);
					zrob((cx.fp as u64).wrapping_add(9472), &v89, 24);
					{ let i = words2(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla((cx.fp as u64).wrapping_add(9480), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla((cx.fp as u64).wrapping_add(9484), 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(9488), 24);
					{ let i = words2(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla((cx.fp as u64).wrapping_add(10240), 24);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v89, 24);
					v107 = fla((cx.fp as u64).wrapping_add(2816), 24);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v89, 24);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v89, 24);
					{ let i = words2(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words2(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words2(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 2]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla((cx.fp as u64).wrapping_add(1280), 32);
						v152 = fla((cx.fp as u64).wrapping_add(9472), 24);
						zrob((cx.fp as u64).wrapping_add(9472), &v147, 24);
						{ let i = words2(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla((cx.fp as u64).wrapping_add(9480), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla((cx.fp as u64).wrapping_add(9484), 24);
						{ let i = words2(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla((cx.fp as u64).wrapping_add(9488), 24);
						{ let i = words2(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla((cx.fp as u64).wrapping_add(10240), 24);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v147, 24);
						v163 = fla((cx.fp as u64).wrapping_add(3840), 24);
						cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(10240), &v147, 24);
						cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(3840), iota(0), 24), &v147, 24);
						v166 = fla((cx.fp as u64).wrapping_add(7680), 32);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					'b23: {
						v175 = fla((cx.fp as u64).wrapping_add(3840), 56);
						v176 = fla((cx.fp as u64).wrapping_add(5632), 56);
						v177 = (l64(a0)[first(&v172) & 7] as u64);
						v179 = eq64(a0, splat64(v177 as u64));
						v180 = bic_r(v172, v179);
						v181 = any(&v180);
						if v181 {
							i34f6dd54407c8844(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
							v185 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						} else {
							ic3fd450e5aa9dad3(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, v177, v121);
							v189 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(5632), &v172, 56);
					v193 = and_r(v172, v131);
					v194 = bic_r(v172, v131);
					v195 = fla((cx.fp as u64).wrapping_add(3890), 56);
					v196 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					v197 = and_r(v196, splat(1));
					v198 = fla((cx.fp as u64).wrapping_add(3888), 56);
					v199 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 2]));
					{ let i = words2(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v194, and_r(v199, splat(1)), v197), R([vdupq_n_u32(0); 2])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words2(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v206 = fla((cx.fp as u64).wrapping_add(1280), 32);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v194, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v210 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v172, 32);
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
	} else {
		return ;
	}
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id00a1289b5fb515e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v36: R<2>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<2>;
	let mut v90: u32;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v114: R<2>;
	let mut v116: u32;
	let mut v118: u32;
	let mut v120: u32;
	let mut v122: u32;
	let mut v141: R<2>;
	let mut v128: u32;
	let mut v130: u32;
	let mut v135: u32;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v148: bool;
	let mut v383: u64;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v218: bool;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v233: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v240: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v319: R<4>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v317: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v271: R<4>;
	let mut v274: R<4>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v285: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v349: bool;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v364: R<4>;
	let mut v365: R<2>;
	let mut v369: R<2>;
	let mut v370: u32;
	let mut v371: u32;
	let mut v372: u32;
	let mut v373: u32;
	let mut v355: R<2>;
	let mut v356: R<2>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v5, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v5, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v5, v102);
		v104 = bic_r(v5, v103);
		v105 = any(&v104);
		if v105 {
			'b13: {
				v116 = (((v74 as u64)) as *const u32).read_unaligned();
				v118 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = 320u32.wrapping_add(4u32.wrapping_mul(v116));
				v122 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				if ((v120 > v122)) {
					v141 = splat(4u32 as u32);
					break 'b13;
				} else {
					v128 = 320u32.wrapping_add(4u32.wrapping_mul(v118));
					v130 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					if ((v128 > v130)) {
						v141 = splat(4u32 as u32);
						break 'b13;
					} else {
						v135 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v136 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v135);
						v138 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v139 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v104, v57, v138);
						(v143, v144, v145, v146, v147) = (v104, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
						'l18: loop {
							v148 = any(&v143);
							if v148 {
								v151 = clt_r(v144, splat(v116 as u32));
								v152 = and_r(v143, v151);
								v153 = any(&v152);
								if v153 {
									'b29: {
										v157 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v144));
										v160 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v152, v157), 1);
										v161 = ceq_r(v160, splat(1u32 as u32));
										v162 = ceq_r(v160, splat(2u32 as u32));
										v163 = orr_r(v161, v162);
										v164 = ceq_r(v160, splat(3u32 as u32));
										v166 = orr_r(v163, v164);
										v167 = and_r(v152, v166);
										v168 = any(&v167);
										if v168 {
											v171 = add_r(v144, splat(1u32 as u32));
											v173 = cge_r(v171, splat(v116 as u32));
											v174 = and_r(v167, v173);
											v175 = bsl_r(v174, splat(2u32 as u32), v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v167, v176);
											v178 = bic_r(v177, v103);
											v179 = any(&v178);
											if v179 {
												'b36: {
													v193 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v171));
													v196 = ld_u32((0u64.wrapping_add((v136 as u64))) as *const u8, ix_on(v178, v193), 1);
													v198 = bsl_r(v178, add_r(v144, splat(2u32 as u32)), v144);
													v199 = v164;
													v200 = and_r(v178, v199);
													v201 = bic_r(v178, v199);
													v202 = any(&v200);
													if v202 {
														v206 = ceq_r(v147, splat(0u32 as u32));
														v207 = and_r(v200, v206);
														v208 = bsl_r(v207, splat(3u32 as u32), v175);
														v209 = orr_r(v176, v207);
														v210 = bic_r(v200, v209);
														v211 = bic_r(v210, v103);
														v212 = any(&v211);
														if v212 {
															v221 = bsl_r(v211, sub_r(v147, splat(1u32 as u32)), v147);
															v223 = cge_r(v196, splat(v118 as u32));
															v224 = and_r(v211, v223);
															v225 = bsl_r(v224, splat(4u32 as u32), v208);
															v226 = orr_r(v209, v224);
															v227 = bic_r(v211, v226);
															v228 = bic_r(v227, v103);
															v229 = any(&v228);
															if v229 {
																v233 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v235 = add64(splat64(v139 as u64), cat_w(v233, R([vdupq_n_u32(0); 2])));
																v236 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v240 = lda_u32(add64(v236, mul64(cat_w(v221, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v228);
																{ let i = words2(v233); stj_u32(v228, v240, |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															} else {
																(v215, v216, v217) = (v221, v225, v226);
																break 'b36;
															}
														} else {
															(v215, v216, v217) = (v147, v208, v209);
															break 'b36;
														}
													} else {
														(v215, v216, v217) = (v147, v175, v176);
														break 'b36;
													}
												}
												'b49: {
													v218 = any(&v201);
													if v218 {
														v245 = ceq_r(v215, splat(16u32 as u32));
														v246 = and_r(v201, v245);
														v247 = bsl_r(v246, splat(3u32 as u32), v216);
														v248 = orr_r(v217, v246);
														v249 = bic_r(v201, v248);
														v250 = bic_r(v249, v103);
														v251 = any(&v250);
														if v251 {
															v262 = and_r(v162, cge_r(v196, splat(v118 as u32)));
															v263 = and_r(v250, v262);
															v264 = bsl_r(v263, splat(4u32 as u32), v247);
															v265 = orr_r(v248, v263);
															v266 = bic_r(v250, v265);
															v267 = bic_r(v266, v103);
															v268 = any(&v267);
															if v268 {
																v271 = fla((cx.fp as u64).wrapping_add(21248), 64);
																v274 = add64(v271, mul64(cat_w(v215, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
																v275 = v161;
																v276 = bic_r(v267, v275);
																v278 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v196));
																v281 = ld_u32(base_on(&v276, 0u64.wrapping_add((v139 as u64))), ix_on(v276, v278), 1);
																sta_u32(v274, v267, bsl_r(v276, v281, v196));
																v285 = bsl_r(v267, add_r(v215, splat(1u32 as u32)), v215);
																(v254, v255, v256) = (v265, v285, v264);
																break 'b49;
															} else {
																(v254, v255, v256) = (v265, v215, v264);
																break 'b49;
															}
														} else {
															(v254, v255, v256) = (v248, v215, v247);
															break 'b49;
														}
													} else {
														(v254, v255, v256) = (v217, v215, v216);
														break 'b49;
													}
												}
												v257 = bic_r(v178, v254);
												v258 = bic_r(v257, v103);
												(v182, v183, v184, v185, v186) = (v254, v258, v198, v255, v256);
												break 'b29;
											} else {
												(v182, v183, v184, v185, v186) = (v176, v36, v144, v147, v175);
												break 'b29;
											}
										} else {
											(v182, v183, v184, v185, v186) = (v146, v36, v144, v147, v145);
											break 'b29;
										}
									}
									'b39: {
										v187 = bic_r(v152, v182);
										v188 = bic_r(v187, v183);
										v189 = bic_r(v188, v103);
										v190 = any(&v189);
										if v190 {
											'b46: {
												v289 = bsl_r(v189, add_r(v184, splat(1u32 as u32)), v184);
												v291 = ceq_r(v160, splat(19u32 as u32));
												v292 = and_r(v189, v291);
												v293 = bic_r(v189, v291);
												v294 = any(&v292);
												if v294 {
													v305 = ceq_r(v185, splat(0u32 as u32));
													v306 = and_r(v292, v305);
													v307 = bsl_r(v306, splat(3u32 as u32), v186);
													v308 = orr_r(v182, v306);
													v309 = bic_r(v292, v308);
													v310 = bic_r(v309, v183);
													v311 = bic_r(v310, v103);
													v312 = any(&v311);
													if v312 {
														v319 = fla((cx.fp as u64).wrapping_add(21248), 64);
														v323 = add64(v319, mul64(cat_w(sub_r(v185, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
														v324 = lda_u32(v323, v311);
														v326 = ceq_r(v324, splat(0u32 as u32));
														v327 = bic_r(v311, v326);
														sta_u32(v323, v311, bsl_r(v327, splat(0u32 as u32), splat(1u32 as u32)));
														(v315, v316) = (v307, v308);
														break 'b46;
													} else {
														(v315, v316) = (v307, v308);
														break 'b46;
													}
												} else {
													(v315, v316) = (v186, v182);
													break 'b46;
												}
											}
											v317 = any(&v293);
											if v317 {
												'b58: {
													v332 = cge_r(v160, splat(4u32 as u32));
													v335 = and_r(v332, cle_r(v160, splat(18u32 as u32)));
													v336 = and_r(v293, v335);
													v337 = bic_r(v293, v335);
													v338 = any(&v336);
													if v338 {
														v342 = clt_r(v185, splat(2u32 as u32));
														v343 = and_r(v336, v342);
														v344 = bsl_r(v343, splat(3u32 as u32), v315);
														v345 = orr_r(v316, v343);
														v346 = bic_r(v336, v345);
														v347 = bic_r(v346, v183);
														v348 = bic_r(v347, v103);
														v349 = any(&v348);
														if v349 {
															v359 = bsl_r(v348, sub_r(v185, splat(1u32 as u32)), v185);
															v360 = fla((cx.fp as u64).wrapping_add(21248), 64);
															v364 = add64(v360, mul64(cat_w(sub_r(v359, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
															v365 = lda_u32(v364, v348);
															v369 = lda_u32(add64(v360, mul64(cat_w(v359, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v348);
															v370 = (words2(v160)[first(&v348) & 7] as u32);
															v371 = (words2(v365)[first(&v348) & 7] as u32);
															v372 = (words2(v369)[first(&v348) & 7] as u32);
															v373 = i20a9eaa9c5de4c57(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v348, v370, v371, v372);
															sta_u32(v364, v348, splat(v373 as u32));
															(v352, v353, v354) = (v344, v345, v359);
															break 'b58;
														} else {
															(v352, v353, v354) = (v344, v345, v185);
															break 'b58;
														}
													} else {
														(v352, v353, v354) = (v315, v316, v185);
														break 'b58;
													}
												}
												v355 = bsl_r(v337, splat(1u32 as u32), v352);
												v356 = orr_r(v353, v337);
												(v297, v298, v299, v300) = (v356, v289, v355, v354);
												break 'b39;
											} else {
												(v297, v298, v299, v300) = (v316, v289, v315, v185);
												break 'b39;
											}
										} else {
											(v297, v298, v299, v300) = (v182, v184, v186, v185);
											break 'b39;
										}
									}
									v301 = bic_r(v152, v297);
									v302 = bic_r(v301, v103);
									(v143, v144, v145, v146, v147) = (v302, v298, v299, v297, v300);
									continue 'l18;
								} else {
									v141 = v145;
									break 'b13;
								}
							} else {
								v141 = v145;
								break 'b13;
							}
						}
					}
				}
			}
			if v105 {
				v378 = cne_r(v141, splat(0u32 as u32));
				v379 = and_r(v104, v378);
				v380 = any(&v379);
				if v380 {
					v383 = v82.wrapping_add(360u64);
					(((v383 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v141))[last(&v379)] as u32));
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

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0270dfc98723349(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v34: R<4>;
	let mut v36: u64;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v24: R<2>;
	let mut v55: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, 0u32, splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(splat(v17 as u32), a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = lda_u64(add64(a0, splat64(280u64 as u64)), v29);
					v36 = (4u32.wrapping_mul(v17) as u64);
					v40 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a1, a2, and_r((lo::<2, 4>(shr64(v34, (v36 as u32) % 64))), splat(15u32 as u32)));
					v41 = ie36e8aeeb41f4752(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a0, v17);
					v43 = ne64(v40, v41);
					v44 = and_r(v29, v43);
					v46 = lt64s(v40, v41);
					v47 = bic_r(v44, v46);
					v49 = bsl_r(v44, bsl_r(v47, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v50 = orr_r(v19, v44);
					v51 = bic_r(v29, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v17.wrapping_add(1u32);
						(v16, v17, v18, v19) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v22, v23) = (v50, v49);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `runs_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id02abe6c05a9edee(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v13: R<4>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v28: R<4>;
	let mut v34: R<2>;
	v0 = k;
	v10 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
	v13 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v10), 1);
	v14 = add_r(splat(376u32 as u32), a2);
	v17 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v14), 1);
	v20 = cne_r(v17, splat(0u32 as u32));
	v21 = and_r(v0, v20);
	v22 = bic_r(v0, v20);
	v28 = lda_u64(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v21);
	v34 = lda_u32(add64(splat64(a0 as u64), add64(v13, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v22);
	return bsl_w(v22, sx64(v34), v28);
}

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id062af3be5b88fc4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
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
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = ic6879dd2dc1c322f(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i68f35fbfee7c7957(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `cache_index_room`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id06cf60fa616db22(cx: Cx, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v22: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v39: u32;
	let mut v37: u32;
	let mut v45: u32;
	let mut v49: u32;
	let mut v51: u32;
	'b3: {
		v2 = k;
		v11 = a0.wrapping_add(360u64);
		v12 = (((v11 as u64)) as *const u64).read_unaligned();
		v13 = (v12 as u32);
		if ((v13 == 0u32)) {
			v22 = 0u32;
			break 'b3;
		} else {
			v20 = (((a0.wrapping_add(((v13.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v22 = v20;
			break 'b3;
		}
	}
	'b6: {
		v23 = 2u32.wrapping_mul(v22);
		v25 = (((a0.wrapping_add(368u64) as u64)) as *const u64).read_unaligned();
		v28 = 2u32.wrapping_mul((((v25 as u32)).wrapping_add(1u32)));
		v29 = (((v11 as u64)) as *const u64).read_unaligned();
		v30 = (v29 as u32);
		if ((v30 == 0u32)) {
			v39 = 0u32;
			break 'b6;
		} else {
			v37 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v37;
			break 'b6;
		}
	}
	'b11: {
		if ((v28 > v39)) {
			'b12: {
				if ((v23 > 16u32)) {
					v49 = v23;
					break 'b12;
				} else {
					v49 = 16u32;
					break 'b12;
				}
			}
			v51 = 32u32.wrapping_add(4u32.wrapping_mul(v49));
			v45 = v51;
			break 'b11;
		} else {
			v45 = 0u32;
			break 'b11;
		}
	}
	return v45;
}

/// `k0_pass_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0713171ac87b5a3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v11: R<2>;
	let mut v25: u64;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: u64;
	let mut v35: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v63: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v78: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v86: u32;
	let mut v89: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v109: u32;
	let mut v112: u32;
	let mut v117: u32;
	let mut v118: u32;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v132: u32;
	let mut v135: u32;
	let mut v140: u32;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v155: u32;
	let mut v158: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v178: u32;
	let mut v181: u32;
	let mut v186: u32;
	let mut v187: u32;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v204: u32;
	let mut v209: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u32;
	let mut v232: u32;
	'b3: {
		v11 = k;
		v25 = a2.wrapping_add(20u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v26.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v32 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v33 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v32);
			v35 = (((v33.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v36 = 320u32.wrapping_add(v35);
			v38 = (((v33.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v40 = v36.wrapping_sub(v38).checked_div(4u32).unwrap_or(0);
			v43 = v40;
			break 'b3;
		} else {
			v43 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v43 > 0u32)) {
			v48 = v43;
			break 'b6;
		} else {
			v48 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v49 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v49.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v55 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v56 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v55);
			v58 = (((v56.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v59 = 320u32.wrapping_add(v58);
			v61 = (((v56.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v63 = v59.wrapping_sub(v61).checked_div(4u32).unwrap_or(0);
			v66 = v63;
			break 'b9;
		} else {
			v66 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v66 > v48)) {
			v71 = v66;
			break 'b12;
		} else {
			v71 = v48;
			break 'b12;
		}
	}
	'b15: {
		v72 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v72.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v78 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v79 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v78);
			v81 = (((v79.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v82 = 320u32.wrapping_add(v81);
			v84 = (((v79.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v86 = v82.wrapping_sub(v84).checked_div(4u32).unwrap_or(0);
			v89 = v86;
			break 'b15;
		} else {
			v89 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v89 > v71)) {
			v94 = v89;
			break 'b18;
		} else {
			v94 = v71;
			break 'b18;
		}
	}
	'b21: {
		v95 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v95.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v101 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v102 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v101);
			v104 = (((v102.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v105 = 320u32.wrapping_add(v104);
			v107 = (((v102.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v109 = v105.wrapping_sub(v107).checked_div(4u32).unwrap_or(0);
			v112 = v109;
			break 'b21;
		} else {
			v112 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v112 > v94)) {
			v117 = v112;
			break 'b24;
		} else {
			v117 = v94;
			break 'b24;
		}
	}
	'b27: {
		v118 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v118.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v124 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v125 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v124);
			v127 = (((v125.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v128 = 320u32.wrapping_add(v127);
			v130 = (((v125.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v132 = v128.wrapping_sub(v130).checked_div(4u32).unwrap_or(0);
			v135 = v132;
			break 'b27;
		} else {
			v135 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v135 > v117)) {
			v140 = v135;
			break 'b30;
		} else {
			v140 = v117;
			break 'b30;
		}
	}
	'b33: {
		v141 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v141.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v147 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v148 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v147);
			v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v151 = 320u32.wrapping_add(v150);
			v153 = (((v148.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v155 = v151.wrapping_sub(v153).checked_div(4u32).unwrap_or(0);
			v158 = v155;
			break 'b33;
		} else {
			v158 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v158 > v140)) {
			v163 = v158;
			break 'b36;
		} else {
			v163 = v140;
			break 'b36;
		}
	}
	'b39: {
		v164 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v164.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v170 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v171 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v170);
			v173 = (((v171.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v174 = 320u32.wrapping_add(v173);
			v176 = (((v171.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v178 = v174.wrapping_sub(v176).checked_div(4u32).unwrap_or(0);
			v181 = v178;
			break 'b39;
		} else {
			v181 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v181 > v163)) {
			v186 = v181;
			break 'b42;
		} else {
			v186 = v163;
			break 'b42;
		}
	}
	'b45: {
		v187 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v187.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v193 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v194 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v193);
			v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v197 = 320u32.wrapping_add(v196);
			v199 = (((v194.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v201 = v197.wrapping_sub(v199).checked_div(4u32).unwrap_or(0);
			v204 = v201;
			break 'b45;
		} else {
			v204 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v204 > v186)) {
			v209 = v204;
			break 'b48;
		} else {
			v209 = v186;
			break 'b48;
		}
	}
	'b51: {
		v210 = (((v25 as u64)) as *const u32).read_unaligned();
		if ((((v210.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
			v216 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v217 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v11, a0, v216);
			v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v220 = 320u32.wrapping_add(v219);
			v222 = (((v217.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v224 = v220.wrapping_sub(v222).checked_div(4u32).unwrap_or(0);
			v227 = v224;
			break 'b51;
		} else {
			v227 = 0u32;
			break 'b51;
		}
	}
	'b54: {
		if ((v227 > v209)) {
			v232 = v227;
			break 'b54;
		} else {
			v232 = v209;
			break 'b54;
		}
	}
	return v232;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id0c2edaa94d50ca4(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v87: R<4>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v104: i64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: R<2>;
	let mut v188: u32;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v127: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v124: R<2>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v202: u32;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: bool;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v373: u32;
	let mut v138: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v241: u32;
	let mut v242: bool;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v239: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v251: u32;
	let mut v252: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v247: R<2>;
	let mut v248: bool;
	let mut v150: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v262: u32;
	let mut v264: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v273: u32;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<4>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: bool;
	let mut v288: R<2>;
	let mut v293: u32;
	let mut v294: R<4>;
	let mut v296: i64;
	let mut v298: R<2>;
	let mut v301: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v302: R<2>;
	let mut v305: u64;
	let mut v309: R<2>;
	let mut v315: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v318: R<2>;
	let mut v321: u32;
	let mut v323: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v342: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v349: u64;
	let mut v354: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v23 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v23 as u32));
	'l1: loop {
		(v37, v38, v39) = (v33, v34, v35);
		'l2: loop {
			'b7: {
				v40 = any(&v37);
				if v40 {
					'b8: {
						v46 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v47 = (v46 == 3u32);
						if v47 {
							v51 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v53 = bsl_r(v37, splat(if ((v51 != 0u32)) { u32::MAX } else { 0 }), splat(if v47 { u32::MAX } else { 0 }));
							v56 = v53;
							break 'b8;
						} else {
							v56 = splat(if v47 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v57 = v56;
					v58 = and_r(v37, v57);
					v59 = any(&v58);
					if v59 {
						'b25: {
							v61 = a0.wrapping_add(328u64);
							v62 = (((v61 as u64)) as *const u32).read_unaligned();
							v63 = v62.wrapping_sub(1u32);
							v64 = a0.wrapping_add(184u64);
							v66 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v67 = v66.wrapping_add(v63);
							v68 = (((v64 as u64)) as *const u64).read_unaligned();
							v70 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v76 = (((v68.wrapping_add(((v70.wrapping_add(((4u32.wrapping_mul(v63) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v61 as u64)) as *mut u32).write_unaligned(v76);
							v79 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v80 = ie853ab6305f0b8ea(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = fla((cx.fp as u64).wrapping_add(1792), 80);
									cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v64 as u64); 8], &v83, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v83, v87, splat(v67 as u32), splat(v101 as u32));
										v104 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
										v106 = bsl_r(v83, ge64s(v102, splat64(v104 as u64)), splat(if v91 { u32::MAX } else { 0 }));
										v109 = v106;
										break 'b29;
									} else {
										v109 = splat(if v91 { u32::MAX } else { 0 });
										break 'b29;
									}
								}
								v110 = bsl_r(v83, v109, v81);
								v94 = v110;
								break 'b25;
							} else {
								v94 = v81;
								break 'b25;
							}
						}
						'b38: {
							v95 = v94;
							v96 = and_r(v58, v95);
							v97 = bic_r(v58, v96);
							v98 = bic_r(v97, v38);
							v99 = any(&v98);
							if v99 {
								'b46: {
									v113 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v115 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v116 = i0c0ea3d499f78add(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v141 = bsl_r(v118, splat(v67 as u32), v39);
										v142 = orr_r(v38, v118);
										(v131, v132) = (v142, v141);
										break 'b46;
									} else {
										(v131, v132) = (v38, v39);
										break 'b46;
									}
								}
								v133 = bic_r(v98, v96);
								v134 = bic_r(v133, v131);
								v135 = any(&v134);
								if v135 {
									v145 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v145 != 0u64)) {
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v122, v123) = (v131, v132);
										break 'b38;
									} else {
										(v122, v123) = (v131, v132);
										break 'b38;
									}
								} else {
									(v122, v123) = (v131, v132);
									break 'b38;
								}
							} else {
								(v122, v123) = (v38, v39);
								break 'b38;
							}
						}
						v124 = bic_r(v58, v122);
						(v37, v38, v39) = (v124, v122, v123);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v42 = bic_r(v33, v38);
				v43 = any(&v42);
				if v43 {
					'b20: {
						if v43 {
							v172 = a0.wrapping_add(328u64);
							v173 = (((v172 as u64)) as *const u32).read_unaligned();
							v174 = a0.wrapping_add(332u64);
							v175 = (((v174 as u64)) as *const u32).read_unaligned();
							if ((v173 < v175)) {
								(v160, v161, v162) = (v42, v38, v39);
								'l26: loop {
									'b39: {
										v163 = a0.wrapping_add(320u64);
										v164 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v164 == 1u32)) {
											v182 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v184 = (((base_on(&v160, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v185 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
											v186 = i15e823d6cb53f30d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v182, 0u32, v184, v185);
											v191 = splat(v186 as u32);
											break 'b39;
										} else {
											v188 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v188 == 4u32)) {
												v211 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
												v213 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v215 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v220 = (((base_on(&v160, (v213.wrapping_add(((v215.wrapping_add(4u32.wrapping_mul(v211)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v191 = splat(v220 as u32);
												break 'b39;
											} else {
												v222 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v222 == 5u32)) {
													v225 = a0.wrapping_add(184u64);
													v227 = (((base_on(&v160, (v225.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v229 = (((base_on(&v160, (v225.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v231 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v233 = v229.wrapping_add(((v231 as u64)));
													v234 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v235 = id4c560c1ec0cf16e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v233, v234);
													v237 = add_r(splat(v227 as u32), (lo::<2, 4>(v235)));
													v191 = v237;
													break 'b39;
												} else {
													v239 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v191 = splat(v239 as u32);
													break 'b39;
												}
											}
										}
									}
									'b56: {
										v192 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v160) { (((v172 as u64)) as *mut u32).write_unaligned(v192.wrapping_add(1u32)); }
										v195 = a0.wrapping_add(184u64);
										v197 = (((base_on(&v160, (v195.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v198 = clt_r(v191, splat(v197 as u32));
										v199 = v198;
										v200 = bic_r(v160, v199);
										v202 = (((base_on(&v200, (v195.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										v205 = orr_r(v198, cge_r(v191, splat(v202 as u32)));
										v206 = and_r(v160, v205);
										v207 = bic_r(v160, v206);
										v208 = bic_r(v207, v161);
										v209 = any(&v208);
										if v209 {
											'b59: {
												v241 = (((v163 as u64)) as *const u32).read_unaligned();
												v242 = (v241 == 0u32);
												if v242 {
													v251 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v252 = i58d6d72048c9c48b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v208, a0, v195, v191, v251);
													v254 = bsl_r(v208, cne_r(v252, splat((0i64 as i32) as u32)), splat(if v242 { u32::MAX } else { 0 }));
													v257 = v254;
													break 'b59;
												} else {
													v257 = splat(if v242 { u32::MAX } else { 0 });
													break 'b59;
												}
											}
											'b66: {
												v258 = v257;
												v259 = and_r(v208, v258);
												v260 = any(&v259);
												if v260 {
													v262 = (((v174 as u64)) as *const u32).read_unaligned();
													(((v172 as u64)) as *mut u32).write_unaligned(v262);
													v264 = orr_r(v206, v259);
													v267 = v264;
													break 'b66;
												} else {
													v267 = v206;
													break 'b66;
												}
											}
											v268 = bic_r(v208, v267);
											v269 = bic_r(v268, v161);
											v270 = any(&v269);
											if v270 {
												'b73: {
													v273 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v274 = i58d6d72048c9c48b(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v195, v191, v273);
													v275 = cne_r(v274, splat((0i64 as i32) as u32));
													v276 = v275;
													v277 = bic_r(v269, v276);
													v278 = any(&v277);
													if v278 {
														'b74: {
															v281 = fla((cx.fp as u64).wrapping_add(1792), 80);
															cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v195 as u64); 8], &v277, 80);
															v283 = a0.wrapping_add(352u64);
															v284 = (((v283 as u64)) as *const u32).read_unaligned();
															v285 = (v284 != 4294967295u32);
															if v285 {
																v293 = (((v283 as u64)) as *const u32).read_unaligned();
																v294 = i6be8f2d22acb69a0(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v277, v281, v191, splat(v293 as u32));
																v296 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v298 = bsl_r(v277, ge64s(v294, splat64(v296 as u64)), splat(if v285 { u32::MAX } else { 0 }));
																v301 = v298;
																break 'b74;
															} else {
																v301 = splat(if v285 { u32::MAX } else { 0 });
																break 'b74;
															}
														}
														v302 = bsl_r(v277, v301, v275);
														v288 = v302;
														break 'b73;
													} else {
														v288 = v275;
														break 'b73;
													}
												}
												'b79: {
													v289 = v288;
													v290 = and_r(v269, v289);
													v291 = any(&v290);
													if v291 {
														'b80: {
															v305 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v305 != 0u64)) {
																{ let b = bits(&v290); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b80;
															} else {
																break 'b80;
															}
														}
														v318 = orr_r(v267, v290);
														v309 = v318;
														break 'b79;
													} else {
														v309 = v267;
														break 'b79;
													}
												}
												v310 = bic_r(v269, v309);
												v311 = bic_r(v310, v161);
												v312 = any(&v311);
												if v312 {
													'b87: {
														v321 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v323 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v324 = i84f6660a8e9dd440(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v311, a0, v321, v323, v195, v191);
														v325 = v324;
														v326 = and_r(v311, v325);
														v327 = any(&v326);
														if v327 {
															'b88: {
																v331 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v331 != 0u64)) {
																	{ let b = bits(&v326); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v331.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b88;
																} else {
																	break 'b88;
																}
															}
															v345 = bsl_r(v326, v191, v162);
															v346 = orr_r(v161, v326);
															(v335, v336) = (v346, v345);
															break 'b87;
														} else {
															(v335, v336) = (v161, v162);
															break 'b87;
														}
													}
													v337 = bic_r(v311, v309);
													v338 = bic_r(v337, v335);
													v339 = any(&v338);
													if v339 {
														v349 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v349 != 0u64)) {
															{ let b = bits(&v338); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v349.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v245, v246) = (v335, v336);
															break 'b56;
														} else {
															(v245, v246) = (v335, v336);
															break 'b56;
														}
													} else {
														(v245, v246) = (v335, v336);
														break 'b56;
													}
												} else {
													(v245, v246) = (v161, v162);
													break 'b56;
												}
											} else {
												(v245, v246) = (v161, v162);
												break 'b56;
											}
										} else {
											(v245, v246) = (v161, v162);
											break 'b56;
										}
									}
									v247 = bic_r(v160, v245);
									v248 = any(&v247);
									if v248 {
										v357 = (((v172 as u64)) as *const u32).read_unaligned();
										v358 = (((v174 as u64)) as *const u32).read_unaligned();
										if ((v357 < v358)) {
											(v160, v161, v162) = (v247, v245, v246);
											continue 'l26;
										} else {
											(v167, v168) = (v245, v246);
											break 'b20;
										}
									} else {
										(v167, v168) = (v245, v246);
										break 'b20;
									}
								}
							} else {
								(v167, v168) = (v38, v39);
								break 'b20;
							}
						} else {
							(v167, v168) = (v38, v39);
							break 'b20;
						}
					}
					v169 = bic_r(v42, v167);
					v170 = any(&v169);
					if v170 {
						v364 = a0.wrapping_add(316u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						if ((v365 == 4294967295u32)) {
							v369 = bsl_r(v169, splat(4294967295u32 as u32), v168);
							v370 = orr_r(v167, v169);
							(v155, v156) = (v370, v369);
							break 'b15;
						} else {
							if v170 {
								v373 = (((v364 as u64)) as *const u32).read_unaligned();
								i9d06d0b0be4e8d7a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v169, a0, v373);
								(v155, v156) = (v167, v168);
								break 'b15;
							} else {
								(v155, v156) = (v167, v168);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v167, v168);
						break 'b15;
					}
				} else {
					(v155, v156) = (v38, v39);
					break 'b15;
				}
			}
			v157 = bic_r(v33, v155);
			v158 = any(&v157);
			if v158 {
				(v33, v34, v35) = (v157, v155, v156);
				continue 'l1;
			} else {
				return v156;
			}
		}
	}
}

/// `consolidate_enc_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn id118e03cc9bd672a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i31bd9219138ce333(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			ief1b1165bfe1b058(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i84b44fb37cc81e53(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i40009fbc1c20b9dd(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v115, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			i95fb4b78b11e9d60(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

