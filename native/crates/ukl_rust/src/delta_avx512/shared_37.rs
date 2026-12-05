//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7b620f9cbc21e8c1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v12: R<1>;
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
	let mut v95: R<1>;
	let mut v100: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v123: R<1>;
	let mut v119: u32;
	let mut v121: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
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
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v172: u32;
	let mut v179: u32;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v228: u32;
	let mut v201: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v205: R<1>;
	let mut v196: R<1>;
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
	let mut v212: R<1>;
	let mut v213: u32;
	let mut v220: u32;
	let mut v218: u32;
	let mut v260: u64;
	let mut v261: bool;
	let mut v222: R<1>;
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
	let mut v313: R<1>;
	let mut v314: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v328: bool;
	let mut v334: R<1>;
	let mut v335: R<1>;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v343: R<2>;
	let mut v344: u32;
	let mut v399: bool;
	let mut v386: u32;
	let mut v350: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v352: R<1>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v410: u64;
	let mut v411: u32;
	let mut v418: u32;
	let mut v421: R<1>;
	let mut v422: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v361: u32;
	let mut v359: u32;
	let mut v428: bool;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v366: u32;
	let mut v375: R<1>;
	let mut v376: u32;
	let mut v436: u32;
	let mut v442: u64;
	let mut v448: R<1>;
	let mut v450: u32;
	let mut v456: u64;
	let mut v462: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v382: u32;
	let mut v380: u32;
	let mut v464: u32;
	let mut v384: R<1>;
	v12 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (cx.fp as u64).wrapping_add(7936);
	v68 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v70 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v12, a5, a3, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v12, a5, a3, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v95 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(16u32) as u32), a28);
			v100 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v95, splat(v100 as u32));
			v102 = v101;
			v103 = bic_r(v12, v102);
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
		v113 = and_r(v12, v112);
		v114 = bic_r(v12, v113);
		v115 = any(&v114);
		if v115 {
			v127 = cne_r(v95, splat(0u32 as u32));
			v128 = and_r(v114, v127);
			v129 = orr_r(v113, v128);
			v130 = bic_r(v114, v129);
			v131 = any(&v130);
			if v131 {
				v135 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v135);
				v138 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v138);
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
											v189 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145);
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
										v209 = ibd256bb8e36b0794(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v185, v136, v139, v153, v145, v146, v148);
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
								v235 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v234);
								v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v239 = v237;
								break 'b31;
							}
						}
						v240 = v81.wrapping_add(28u64);
						v241 = (((v240 as u64)) as *const u32).read_unaligned();
						v242 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v241);
						v244 = (((v242.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v245 = 4u32.wrapping_mul(v144);
						v250 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v239 as u32), v160))), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
						v251 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 4u32, v250);
						if ((!v251)) {
							return ;
						} else {
							if v131 {
								v260 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v245 as u32), add_r(splat(v244 as u32), v161))), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
								v261 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 7u32, v260);
								if ((!v261)) {
									return ;
								} else {
									if v131 {
										v267 = v81.wrapping_add(72u64);
										v268 = (((v267 as u64)) as *const u32).read_unaligned();
										v269 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v268);
										v271 = (((v269.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v272 = v81.wrapping_add(76u64);
										v273 = (((v272 as u64)) as *const u32).read_unaligned();
										v274 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v273);
										v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
										v281 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v271 as u32), v162))), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
										v282 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 18u32, v281);
										if ((!v282)) {
											return ;
										} else {
											if v131 {
												v291 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v276) as u32), v163), R([vdupq_n_u32(0); 1])))[first(&v130) & 15] as u64);
												v292 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v92, 19u32, v291);
												if ((!v292)) {
													return ;
												} else {
													if v131 {
														v299 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
														v300 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v299);
														idfc0eb2d7990f518(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v136, v139, v300, v141, v145, 9u32);
														v302 = (((v267 as u64)) as *const u32).read_unaligned();
														v303 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v302);
														v304 = (((v272 as u64)) as *const u32).read_unaligned();
														v305 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v304);
														v307 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
														v308 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v307);
														v309 = (((v240 as u64)) as *const u32).read_unaligned();
														v310 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v130, v67, v309);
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
																			v328 = ibd256bb8e36b0794(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v324, v136, v139, v314, v145, v146, v148);
																			if ((!v328)) {
																				(v334, v335) = (v315, v316);
																				break 'b63;
																			} else {
																				if v325 {
																					'b73: {
																						v340 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v315));
																						v341 = add_r(v340, splat(8u32 as u32));
																						v343 = add64(splat64(v303 as u64), cat_w(v341, R([vdupq_n_u32(0); 1])));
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
																						{ let i = words1(v341); stj_u32(v324, v350, |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v352 = add_r(v340, splat(12u32 as u32));
																						v354 = add64(splat64(v303 as u64), cat_w(v352, R([vdupq_n_u32(0); 1])));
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
																						{ let i = words1(v352); stj_u32(v324, splat(v361 as u32), |j| ((0u64.wrapping_add((v303 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v363 = (((v146 as u64)) as *const u32).read_unaligned();
																						v364 = 4u32.wrapping_add(v363);
																						v366 = (((v139.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						(((v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v366.wrapping_mul(v314).wrapping_add(v364))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v315)[last(&v324)] as u32));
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
																(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v319)[last(&v130)] as u32));
																(((v305.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v320)[last(&v130)] as u32));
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
																						v428 = i83989d6e7c58ca01(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v424, v136, v139, v396, v145);
																						if v428 {
																							v436 = (((v410 as u64)) as *const u32).read_unaligned();
																							v442 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v436.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v442 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v397))[last(&v424)] as u32));
																							v448 = bsl_r(v424, add_r(v397, splat(((v418 & 268435455u32)) as u32)), v397);
																							(v431, v432) = (v448, v398);
																							break 'b86;
																						} else {
																							v450 = (((v410 as u64)) as *const u32).read_unaligned();
																							v456 = v139.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v450.wrapping_mul(v396).wrapping_add(3u32))) as u64)));
																							(((v456 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v398))[last(&v424)] as u32));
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
																		(((v308.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v401)[last(&v130)] as u32));
																		(((v308.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v144);
																		(((v310.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v402)[last(&v130)] as u32));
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

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba4b6e0ce22ac45(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `enc_forms`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ba69dea52244dc6(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v8: u32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0u32;
		v14 = add64(a0, splat64(68u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = clt_r(a2, v15);
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v22 = lda_u32(add64(a0, splat64(72u64 as u64)), v18);
			v24 = cne_r(v22, splat(1u32 as u32));
			v25 = bic_r(v18, v24);
			v26 = any(&v25);
			if v26 {
				v34 = lda_u32(v14, v25);
				v35 = i32f387328a21f81c(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v25, a1, v34, a2);
				v37 = cne_r(v35, splat(0u32 as u32));
				v38 = bic_r(v25, v37);
				v40 = bsl_r(v25, bsl_r(v38, splat(3u32 as u32), splat(6u32 as u32)), splat(1u32 as u32));
				(v29, v30) = (v18, v40);
				break 'b5;
			} else {
				(v29, v30) = (v18, splat(1u32 as u32));
				break 'b5;
			}
		} else {
			(v29, v30) = (v5, splat(v8 as u32));
			break 'b5;
		}
	}
	'b8: {
		v31 = bic_r(v0, v29);
		v32 = any(&v31);
		if v32 {
			v43 = lda_u32(v14, v31);
			v44 = add64(a0, splat64(80u64 as u64));
			v45 = lda_u32(v44, v31);
			v47 = cge_r(a2, add_r(v43, v45));
			v48 = v47;
			v49 = and_r(v31, v48);
			v50 = lda_u32(v14, v49);
			v51 = sub_r(a2, v50);
			v52 = lda_u32(v44, v49);
			v53 = sub_r(v51, v52);
			v55 = lda_u32(add64(a0, splat64(76u64 as u64)), v49);
			v58 = and_r(v47, cge_r(v53, v55));
			v59 = and_r(v31, v58);
			v60 = bsl_r(v59, splat(0u32 as u32), v30);
			v61 = orr_r(v29, v59);
			v62 = bic_r(v31, v61);
			v63 = bsl_r(v62, splat(1u32 as u32), v60);
			v66 = v63;
			break 'b8;
		} else {
			v66 = v30;
			break 'b8;
		}
	}
	return v66;
}

/// `k0_doc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7beb09495e42abcd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = (cx.fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (cx.fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (cx.fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (cx.fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (cx.fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	i20aa398df72222ea(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, v49, v58.wrapping_add(40u64));
	v75 = (cx.fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (cx.fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (cx.fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `anti_rows_anti_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c0285981680f9ab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v6: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v103: R<1>;
	let mut v100: u32;
	let mut v101: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v107: u32;
	let mut v116: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v120: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v117: R<1>;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(8704);
	v52 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v77 = a29.wrapping_sub(v61);
			v79 = ceq_r(a30, splat(0u32 as u32));
			v80 = and_r(v6, v79);
			v81 = any(&v80);
			if v81 {
				'b8: {
					v83 = a27.wrapping_add(0u64);
					v88 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v89 = (v77 >= v88);
					if v89 {
						v103 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v100 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								v116 = splat(if v101 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v112 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v114 = bsl_r(v80, splat(if ((v112 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
								v116 = v114;
								break 'b13;
							}
						}
						v117 = bsl_r(v80, v116, splat(if v89 { u32::MAX } else { 0 }));
						v103 = v117;
						break 'b8;
					}
				}
				v104 = v103;
				v105 = bic_r(v80, v104);
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 15] as u32);
				(((v83 as u64)) as *mut u32).write_unaligned(v107);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v94 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v95 = (v94 != 0u32);
		if v95 {
			return ;
		} else {
			v120 = (cx.fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v123);
			v125 = (cx.fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v130);
			i4763c7d481144446(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `plan_lines_list`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c2b38a59662bd09(cx: Cx) {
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
	i76c6c713de56cc54(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_arg`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c51b1ea873b4b8e(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v43: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v74: R<1>;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<1>;
	let mut v103: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v114: R<1>;
	'b3: {
		v1 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v43 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8192), 368);
			v22 = fla((cx.fp as u64).wrapping_add(39680), 368);
			v23 = fla((cx.fp as u64).wrapping_add(51456), 368);
			ia56d07f47201e4d2(Cx { fp: cx.fp.wrapping_add(75264), ..cx }, v1, a0, splat(v17 as u32));
			v25 = fla((cx.fp as u64).wrapping_add(93184), 368);
			cpyb((cx.fp as u64).wrapping_add(51456), (cx.fp as u64).wrapping_add(93184), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(39680), (cx.fp as u64).wrapping_add(51456), &v1, 368);
			v28 = fla((cx.fp as u64).wrapping_add(39984), 368);
			{ let i = words1(iota(0)); stj_u32(v1, splat(2u32 as u32), |j| (((cx.fp as u64).wrapping_add(39984)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v30 = fla((cx.fp as u64).wrapping_add(39960), 368);
			{ let i = words1(iota(0)); stj_u64(v1, splat64(16u64 as u64), |j| (((cx.fp as u64).wrapping_add(39960)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v32 = fla((cx.fp as u64).wrapping_add(39944), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a1, |j| (((cx.fp as u64).wrapping_add(39944)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v34 = fla((cx.fp as u64).wrapping_add(39952), 368);
			{ let i = words1(iota(0)); stj_u64(v1, a2, |j| (((cx.fp as u64).wrapping_add(39952)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
			v36 = fla((cx.fp as u64).wrapping_add(63488), 368);
			cpyb((cx.fp as u64).wrapping_add(63488), (cx.fp as u64).wrapping_add(39680), &v1, 368);
			v38 = fla((cx.fp as u64).wrapping_add(19968), 368);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(63488), &v1, 368);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(19968), &v1, 368);
			v41 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v45, v46, v47, v48) = (v1, v41, splat(v15 as u32), v10);
			'l4: loop {
				'b9: {
					v49 = any(&v45);
					if v49 {
						v57 = cne_r(v46, splat(4294967295u32 as u32));
						v58 = and_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v62 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v17, v46);
								v63 = fla((cx.fp as u64).wrapping_add(39168), 80);
								i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, a0, v62);
								v65 = fla((cx.fp as u64).wrapping_add(51200), 80);
								cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v58, 80);
								v67 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v58, v63, v46, splat(2u32 as u32));
								v68 = eq64(v67, a3);
								v69 = v68;
								v70 = and_r(v58, v69);
								v71 = any(&v70);
								if v71 {
									v74 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v17, v46);
									i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, a0, v74);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v70, 80);
									v77 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v70, v63, v46, splat(3u32 as u32));
									v79 = bsl_r(v70, eq64(v77, a4), v68);
									v82 = v79;
									break 'b12;
								} else {
									v82 = v68;
									break 'b12;
								}
							}
							'b15: {
								v83 = v82;
								v84 = and_r(v58, v83);
								v85 = any(&v84);
								if v85 {
									v87 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v17, v46);
									i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, a0, v87);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v84, 80);
									v90 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v84, v63, v46, splat(4u32 as u32));
									v92 = bsl_r(v84, eq64(v90, a5), v82);
									v95 = v92;
									break 'b15;
								} else {
									v95 = v82;
									break 'b15;
								}
							}
							'b18: {
								v96 = v95;
								v97 = and_r(v58, v96);
								v98 = any(&v97);
								if v98 {
									v100 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v17, v46);
									i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, a0, v100);
									cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v97, 80);
									v103 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v97, v63, v46, splat(5u32 as u32));
									v105 = bsl_r(v97, (lo::<1, 2>(v103)), v47);
									v106 = orr_r(v48, v97);
									(v109, v110) = (v106, v105);
									break 'b18;
								} else {
									(v109, v110) = (v48, v47);
									break 'b18;
								}
							}
							v111 = bic_r(v58, v109);
							v112 = any(&v111);
							if v112 {
								v114 = ic1a6bd428979fdbc(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v111, v21);
								(v45, v46, v47, v48) = (v111, v114, v110, v109);
								continue 'l4;
							} else {
								(v51, v52) = (v109, v110);
								break 'b9;
							}
						} else {
							(v51, v52) = (v48, v47);
							break 'b9;
						}
					} else {
						(v51, v52) = (v48, v47);
						break 'b9;
					}
				}
				v53 = bic_r(v1, v51);
				v54 = bsl_r(v53, splat(4294967295u32 as u32), v52);
				v43 = v54;
				break 'b3;
			}
		}
	}
	return v43;
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d0dcf931ce977b3(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = i2e66e22528503b37(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v29, a0, v15, v20);
					v34 = fla((cx.fp as u64).wrapping_add(22784), 80);
					i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v29, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(34816), 80);
					cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(34816), &v29, 80);
					v38 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v29, v34, v20, splat(2u32 as u32));
					v39 = i966b5fad17084b58(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v29, a0, v15, v20);
					i3df9b4e76860e29d(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v29, a0, v39);
					cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(34816), &v29, 80);
					v42 = i26e9ce21d8745fce(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v29, v34, v20, splat(3u32 as u32));
					v43 = icc5400e11fcdac8b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v29, a0, a1, a2, false, v38, v42);
					v44 = bsl_r(v29, v43, v20);
					if v30 {
						v47 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v47, v44);
						continue 'l1;
					} else {
						v23 = v44;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `ch_free`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d14693c23330f43(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v6: R<1>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20) = (0u32, v6, v11);
			'l3: loop {
				'b7: {
					v27 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18)))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v27 == 6u32)) {
						v37 = orr_r(v19, v2);
						(v40, v41) = (v37, true);
						break 'b7;
					} else {
						(v40, v41) = (v19, v20);
						break 'b7;
					}
				}
				v42 = bic_r(v2, v40);
				v43 = any(&v42);
				if v43 {
					v45 = v18.wrapping_add(1u32);
					if v43 {
						v48 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v18, v19, v20) = (v45, v40, v41);
							continue 'l3;
						} else {
							(v30, v31) = (v40, v41);
							break 'b4;
						}
					} else {
						(v30, v31) = (v40, v41);
						break 'b4;
					}
				} else {
					(v30, v31) = (v40, v41);
					break 'b4;
				}
			}
		} else {
			(v30, v31) = (v6, v11);
			break 'b4;
		}
	}
	v32 = bic_r(v2, v30);
	return (if any(&v32) { false } else { v31 });
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d51b1de771b419d(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: u32, a3: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v32: u32;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	'b5: {
		v3 = k;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			v24 = lo::<1, 2>(a3);
			v25 = a1.wrapping_add(112u32);
			v28 = lda_u32(add64(a0, splat64(((v25 as u64)) as u64)), v3);
			v30 = v28;
			v32 = (v25 & ((18446744073709551608u64 as u32)));
			v34 = add_r(splat(v32 as u32), mul_r(v30, splat(8u32 as u32)));
			v36 = add_r(v34, splat(a2.wrapping_mul(120u32) as u32));
			v40 = lda_u32(add64(a0, cat_w(add_r(v36, splat(36u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v45 = cne_r(and_r(eq64(cat_w(v40, R([vdupq_n_u32(0); 1])), splat64(0u64 as u64)), splat(1)), splat((0i64 as i32) as u32));
			v46 = bic_r(v3, v45);
			v47 = any(&v46);
			if v47 {
				v56 = lda_u32(add64(a0, cat_w(add_r(v36, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v57 = and_r(v24, v56);
				v58 = add_r(v36, splat(32u32 as u32));
				v61 = lda_u32(add64(a0, cat_w(v58, R([vdupq_n_u32(0); 1]))), v46);
				v63 = v61;
				v65 = and_r(v58, splat(((18446744073709551612u64 as u32)) as u32));
				v67 = add_r(v65, mul_r(v63, splat(4u32 as u32)));
				v69 = add_r(v67, R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))));
				v72 = lda_u32(add64(a0, cat_w(v69, R([vdupq_n_u32(0); 1]))), v46);
				v76 = lda_u32(add64(a0, cat_w(add_r(v69, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v46);
				v77 = sub_r(v76, v72);
				v79 = shl64(cat_w(v72, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64);
				v82 = bsl_w(v46, orr_r(v79, cat_w(v77, R([vdupq_n_u32(0); 1]))), splat64(0u64 as u64));
				v51 = v82;
				break 'b5;
			} else {
				v51 = splat64(0u64 as u64);
				break 'b5;
			}
		} else {
			v49 = i2d129028b4e3d9df(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v18, a1, a2, a3);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `enc_sizes`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7dcfce73faa9e4bc(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v9: R<1>;
	let mut v27: u32;
	let mut v28: i64;
	let mut v30: i64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: i64;
	let mut v36: u32;
	let mut v38: i64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v43: u64;
	let mut v44: bool;
	let mut v49: bool;
	let mut v47: bool;
	let mut v51: u64;
	let mut v55: i64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: bool;
	let mut v63: u64;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: i64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: i64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v90: i64;
	let mut v91: u64;
	let mut v96: u64;
	let mut v99: u64;
	let mut v101: i64;
	let mut v102: i64;
	let mut v104: bool;
	let mut v105: u64;
	let mut v106: u64;
	let mut v108: u64;
	let mut v110: u64;
	let mut v116: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v135: u64;
	let mut v139: u64;
	let mut v140: u64;
	let mut v141: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v153: u64;
	let mut v154: bool;
	let mut v156: u64;
	let mut v166: u64;
	let mut v158: u64;
	let mut v159: u32;
	let mut v164: u64;
	let mut v168: u64;
	let mut v170: u64;
	let mut v180: u64;
	let mut v172: u64;
	let mut v173: u32;
	let mut v178: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u64;
	let mut v192: u64;
	let mut v193: u64;
	let mut v198: u64;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v230: u64;
	let mut v233: u64;
	let mut v236: u64;
	let mut v237: u64;
	let mut v238: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v247: u64;
	let mut v248: u64;
	let mut v250: u64;
	'b3: {
		v9 = k;
		v27 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0 as u64)) as *const i64).read_unaligned();
		v30 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v31 = a0.wrapping_add(40u64);
		v32 = (((v31 as u64)) as *const u64).read_unaligned();
		v34 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v36 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v40 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v41 = (cx.fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v41 as u64) as *mut u8, 88);
		v43 = (cx.fp as u64).wrapping_add(3160);
		v44 = (v27 == 0u32);
		if v44 {
			v49 = v44;
			break 'b3;
		} else {
			v47 = (v28 == v30);
			v49 = v47;
			break 'b3;
		}
	}
	'b6: {
		(((v43 as u64)) as *mut u8).write_unaligned((v49 as u8));
		v51 = v41.wrapping_add(96u64);
		if v44 {
			v55 = (0i64 as i64);
			break 'b6;
		} else {
			v55 = v28;
			break 'b6;
		}
	}
	v56 = (cx.fp as u64).wrapping_add(11008);
	i3c15452bb0c5e081(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v9, v27, v55);
	v58 = (cx.fp as u64).wrapping_add(26112);
	core::ptr::copy((v58 as u64) as *const u8, (v56 as u64) as *mut u8, 64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 64);
	v61 = ((((v43 as u64)) as *const u8).read_unaligned() != 0);
	if v61 {
		v63 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v41 as u64) as *const u8, (v63 as u64) as *mut u8, 248);
		return ;
	} else {
		'b11: {
			v66 = a0.wrapping_add(56u64);
			v67 = (cx.fp as u64).wrapping_add(23552);
			core::ptr::copy((v66 as u64) as *const u8, (v67 as u64) as *mut u8, 16);
			v69 = (cx.fp as u64).wrapping_add(24064);
			core::ptr::copy((v31 as u64) as *const u8, (v69 as u64) as *mut u8, 16);
			v71 = (((v67 as u64)) as *const u64).read_unaligned();
			v72 = (((v69 as u64)) as *const u64).read_unaligned();
			v73 = v71.wrapping_sub(v72);
			v74 = (cx.fp as u64).wrapping_add(23560);
			v75 = (((v74 as u64)) as *const i64).read_unaligned();
			v76 = (v75 as u64);
			v77 = (cx.fp as u64).wrapping_add(24072);
			v78 = (((v77 as u64)) as *const i64).read_unaligned();
			v80 = v76.wrapping_sub(((v78 as u64)));
			v81 = (((v67 as u64)) as *const u64).read_unaligned();
			v82 = (((v69 as u64)) as *const u64).read_unaligned();
			if ((v81 < v82)) {
				v87 = 1u32;
				break 'b11;
			} else {
				v87 = 0u32;
				break 'b11;
			}
		}
		'b16: {
			v90 = (v80.wrapping_sub(((v87 as u64))) as i64);
			v91 = (cx.fp as u64).wrapping_add(25088);
			(((v91.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v73);
			(((v91.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v90);
			v96 = (cx.fp as u64).wrapping_add(13824);
			core::ptr::copy((v91 as u64) as *const u8, (v96 as u64) as *mut u8, 16);
			v99 = (((v96.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v101 = (((v96.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v102 = (v32 as i64);
			v104 = (v102.wrapping_shr((63i64 as i64) as u32) == v34);
			v105 = (cx.fp as u64).wrapping_add(3304);
			v106 = (!0u64);
			(((v105 as u64)) as *mut u64).write_unaligned(v106);
			v108 = (cx.fp as u64).wrapping_add(3248);
			(((v108 as u64)) as *mut u32).write_unaligned(64u32);
			v110 = (cx.fp as u64).wrapping_add(3256);
			(((v110 as u64)) as *mut i64).write_unaligned((0i64 as i64));
			if ((v101 == (0i64 as i64))) {
				if v104 {
					v116 = (v99.leading_zeros() as u64);
					(((v108 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v116 as u32))));
					v120 = (v27 as u64);
					v121 = (((v108 as u64)) as *const u32).read_unaligned();
					(((v105 as u64)) as *mut u64).write_unaligned(v120.wrapping_mul(((v121 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
					(((v110 as u64)) as *mut i64).write_unaligned(v102);
					break 'b16;
				} else {
					break 'b16;
				}
			} else {
				break 'b16;
			}
		}
		'b19: {
			v131 = (cx.fp as u64).wrapping_add(3232);
			v132 = (v30 as u64);
			v133 = (v28 as u64);
			v135 = (v132.wrapping_sub(v133).leading_zeros() as u64);
			(((v131 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v135 as u32))));
			v139 = (cx.fp as u64).wrapping_add(3264);
			v140 = (v27 as u64);
			v141 = (((v131 as u64)) as *const u32).read_unaligned();
			(((v139 as u64)) as *mut u64).write_unaligned(v140.wrapping_mul(((v141 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v148 = (cx.fp as u64).wrapping_add(3236);
			v149 = (v140.leading_zeros() as u64);
			(((v148 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v149 as u32))));
			v153 = (cx.fp as u64).wrapping_add(3272);
			v154 = (v36 > a1);
			if v154 {
				v156 = v106.checked_div(4u64).unwrap_or(0);
				v166 = v156;
				break 'b19;
			} else {
				v158 = (v36 as u64);
				v159 = (((v131 as u64)) as *const u32).read_unaligned();
				v164 = v158.wrapping_mul(((v159 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v166 = v164;
				break 'b19;
			}
		}
		'b22: {
			(((v153 as u64)) as *mut u64).write_unaligned(v166);
			v168 = (cx.fp as u64).wrapping_add(3280);
			if v154 {
				v170 = v106.checked_div(4u64).unwrap_or(0);
				v180 = v170;
				break 'b22;
			} else {
				v172 = (v36 as u64);
				v173 = (((v148 as u64)) as *const u32).read_unaligned();
				v178 = v172.wrapping_mul(((v173 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v180 = v178;
				break 'b22;
			}
		}
		'b25: {
			(((v168 as u64)) as *mut u64).write_unaligned(v180);
			v184 = v27.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v185 = (cx.fp as u64).wrapping_add(3240);
			v188 = ((((v38 as u64)).wrapping_sub(v133)).leading_zeros() as u64);
			(((v185 as u64)) as *mut u32).write_unaligned(64u32.wrapping_sub(((v188 as u32))));
			v192 = (cx.fp as u64).wrapping_add(3244);
			v193 = (v40.leading_zeros() as u64);
			(((v192 as u64)) as *mut u32).write_unaligned(7u32.wrapping_add(64u32.wrapping_sub(((v193 as u32)))));
			v198 = (cx.fp as u64).wrapping_add(3288);
			(((v198 as u64)) as *mut u64).write_unaligned(v40.checked_div(64u64).unwrap_or(0).wrapping_add(2u64));
			v202 = (cx.fp as u64).wrapping_add(3296);
			v203 = (v184 as u64);
			v204 = (((v185 as u64)) as *const u32).read_unaligned();
			v209 = v203.wrapping_mul(((v204 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v210 = (((v192 as u64)) as *const u32).read_unaligned();
			(((v202 as u64)) as *mut u64).write_unaligned(v209.wrapping_add(v203.wrapping_mul(((v210 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64)));
			v218 = (((v139 as u64)) as *const u64).read_unaligned();
			v219 = (((v153 as u64)) as *const u64).read_unaligned();
			v220 = (((v168 as u64)) as *const u64).read_unaligned();
			if ((v219.wrapping_add(v220) < v218)) {
				v224 = (((v153 as u64)) as *const u64).read_unaligned();
				v225 = (((v168 as u64)) as *const u64).read_unaligned();
				v226 = v224.wrapping_add(v225);
				v229 = v226;
				break 'b25;
			} else {
				v229 = v218;
				break 'b25;
			}
		}
		'b28: {
			v230 = (((v105 as u64)) as *const u64).read_unaligned();
			if ((v230 < v229)) {
				v233 = (((v105 as u64)) as *const u64).read_unaligned();
				v236 = v233;
				break 'b28;
			} else {
				v236 = v229;
				break 'b28;
			}
		}
		'b31: {
			v237 = (((v198 as u64)) as *const u64).read_unaligned();
			v238 = (((v202 as u64)) as *const u64).read_unaligned();
			if ((v237.wrapping_add(v238) < v236)) {
				v242 = (((v198 as u64)) as *const u64).read_unaligned();
				v243 = (((v202 as u64)) as *const u64).read_unaligned();
				v244 = v242.wrapping_add(v243);
				v247 = v244;
				break 'b31;
			} else {
				v247 = v236;
				break 'b31;
			}
		}
		v248 = (cx.fp as u64).wrapping_add(3312);
		(((v248 as u64)) as *mut u64).write_unaligned(v247);
		v250 = (cx.fp as u64).wrapping_add(15360);
		core::ptr::copy((v41 as u64) as *const u8, (v250 as u64) as *mut u8, 248);
		return ;
	}
}

/// `clif_f16_side`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e04307194b12901(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v5: R<1>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v66: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v73: u32;
	let mut v79: u32;
	let mut v74: u64;
	let mut v75: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v89: u32;
	let mut v90: u32;
	let mut v94: u32;
	let mut v91: u32;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v113: u32;
	let mut v155: u32;
	let mut v114: u64;
	let mut v115: u64;
	let mut v118: u64;
	let mut v120: u64;
	let mut v122: u64;
	let mut v126: u64;
	let mut v127: u32;
	let mut v156: u64;
	let mut v158: u32;
	let mut v160: u32;
	let mut v137: u64;
	let mut v135: u64;
	let mut v165: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: bool;
	let mut v166: u64;
	let mut v145: u32;
	let mut v169: u64;
	let mut v176: u64;
	let mut v174: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = a4.wrapping_shr(10u32 as u32).wrapping_mul(4u32);
		v38 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = (v38 as u32);
		v41 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37.wrapping_add(4u32), 4u32);
		v42 = (v41 as u32);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = v47.wrapping_add(255u32).wrapping_shr(8u32 as u32).wrapping_sub(v37);
		if ((4u32 < v50)) {
			v55 = 4u32;
			break 'b3;
		} else {
			v55 = v50;
			break 'b3;
		}
	}
	'b6: {
		v57 = (a4.wrapping_shr(8u32 as u32) & 3u32);
		if ((v57 == 0u32)) {
			v66 = 0u32;
			break 'b6;
		} else {
			'b11: {
				v63 = v39.wrapping_add(2u32.wrapping_mul(v57.wrapping_sub(1u32)));
				if ((v63 < v42)) {
					v73 = v63;
					break 'b11;
				} else {
					v73 = v42;
					break 'b11;
				}
			}
			v74 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v73, 2u32);
			v75 = (v74 as u32);
			v66 = v75;
			break 'b6;
		}
	}
	'b12: {
		v68 = v39.wrapping_add(2u32.wrapping_mul(v57));
		if ((v68 < v42)) {
			v79 = v68;
			break 'b12;
		} else {
			v79 = v42;
			break 'b12;
		}
	}
	'b16: {
		v80 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v79, 2u32);
		v81 = (v80 as u32);
		v83 = v39.wrapping_add(2u32.wrapping_mul(v55));
		v86 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
		if ((v66 < v81)) {
			(v89, v90) = (v66, v66);
			'l15: loop {
				'b21: {
					v91 = v83.wrapping_add(v89);
					if ((v91 < v42)) {
						v113 = v91;
						break 'b21;
					} else {
						v113 = v42;
						break 'b21;
					}
				}
				'b27: {
					v114 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v113, 8u32);
					v115 = (v114 | 9259542123273814144u64);
					v118 = v115.wrapping_sub(((v86 & ((!9259542123273814144u64)))));
					v120 = (((!v114)) & v86);
					v122 = (!((v114 ^ v86)));
					v126 = (9259542123273814144u64 & ((v120 | ((v122 & ((!v118)))))));
					v127 = v81.wrapping_sub(v89);
					if ((v127 >= 8u32)) {
						v137 = v126;
						break 'b27;
					} else {
						v135 = (v126 & 1u64.wrapping_shl(((8u32.wrapping_mul(v127) as u64)) as u32).wrapping_sub(1u64));
						v137 = v135;
						break 'b27;
					}
				}
				v140 = (((((v137 as u64)) as u64)).count_ones() as u64);
				v142 = v90.wrapping_add(((v140 as u32)));
				v143 = any(&v5);
				if v143 {
					v145 = v89.wrapping_add(8u32);
					if v143 {
						if ((v145 < v81)) {
							(v89, v90) = (v145, v142);
							continue 'l15;
						} else {
							v94 = v142;
							break 'b16;
						}
					} else {
						v94 = v142;
						break 'b16;
					}
				} else {
					v94 = v142;
					break 'b16;
				}
			}
		} else {
			v94 = v66;
			break 'b16;
		}
	}
	'b22: {
		v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
		v106 = v39.wrapping_add(2u32.wrapping_mul(v55.wrapping_sub(1u32)));
		if ((v106 < v42)) {
			v155 = v106;
			break 'b22;
		} else {
			v155 = v42;
			break 'b22;
		}
	}
	'b28: {
		v156 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v155, 2u32);
		v158 = v83.wrapping_add(((v156 as u32)));
		v160 = v158.wrapping_add(v94.wrapping_mul(v103));
		if ((v160 < v42)) {
			v165 = v160;
			break 'b28;
		} else {
			v165 = v42;
			break 'b28;
		}
	}
	'b35: {
		v166 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, v165, 8u32);
		if ((v103 >= 8u32)) {
			v169 = (!0u64);
			v176 = v169;
			break 'b35;
		} else {
			v174 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v176 = v174;
			break 'b35;
		}
	}
	return ((v166 & v176));
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e6f7a388c7e6d5e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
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
				v32 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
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
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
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

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e87d77e4c728957(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: bool;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v52: u32;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v11 = (l64(a0)[first(&v3) & 15] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v3, v13);
		v15 = any(&v14);
		if v15 {
			v18 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v24, v25, v26, v27) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v7);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), v18);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v41 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a1, splat(v25 as u32));
							v42 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v37, a0, a2, splat(v25 as u32));
							v44 = ne64(v41, v42);
							v45 = and_r(v37, v44);
							v46 = bsl_r(v45, splat(if false { u32::MAX } else { 0 }), v26);
							v47 = orr_r(v27, v45);
							v48 = bic_r(v37, v47);
							v49 = any(&v48);
							if v49 {
								v52 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v48, v52, v46, v47);
								continue 'l3;
							} else {
								(v30, v31) = (v47, v46);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v3, v30);
				v33 = bsl_r(v32, splat(if true { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v20 = i52f74d54cf634409(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v11, a1, a2);
			v22 = v20;
			break 'b4;
		}
	}
	return v22;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9a1fe775a52a1f(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `wave_seed_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f0549948c060b72(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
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
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f178d648c4e3908(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v60: u64;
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
	let mut v128: R<2>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v52, 176);
				v60 = (l64(v58)[first(&v52) & 15] as u64);
				v61 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 16], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_regex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4dd203ec65928b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: R<1>, a5: R<2>, a6: bool, a7: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v17: u32;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v73: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: i64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v59: i64;
	let mut v60: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v107: R<1>;
	let mut v108: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: R<1>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v120: R<2>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: i64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: i64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v157: R<1>;
	let mut v158: u32;
	let mut v159: bool;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u64;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v161: R<1>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: R<1>;
	let mut v198: R<2>;
	let mut v199: u64;
	let mut v200: u64;
	let mut v201: R<1>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v224: R<1>;
	let mut v225: u32;
	let mut v226: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v227: bool;
	let mut v301: u32;
	let mut v235: bool;
	let mut v229: R<1>;
	let mut v239: R<1>;
	let mut v242: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v291: i64;
	let mut v292: i64;
	let mut v293: R<2>;
	let mut v294: i64;
	let mut v296: R<2>;
	let mut v247: u64;
	let mut v248: u64;
	let mut v249: u64;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v255: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v263: u64;
	let mut v264: u64;
	let mut v269: u32;
	let mut v270: i64;
	let mut v271: u64;
	let mut v276: u32;
	let mut v279: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v287: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v35 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v2, a0, a4, 30u32);
		v37 = cne_r(v35, splat(4294967295u32 as u32));
		v38 = and_r(v2, v37);
		v39 = any(&v38);
		if v39 {
			v41 = a0.wrapping_add(8u64);
			v42 = (((v41 as u64)) as *const u64).read_unaligned();
			v43 = a0.wrapping_add(40u64);
			v44 = (((v41 as u64)) as *const u64).read_unaligned();
			v45 = i0a0244a36a5694e4(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v38, v42, v43, v44, v35);
			(v69, v70, v71, v72) = (v38, v45, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l3: loop {
				v73 = any(&v69);
				if v73 {
					v76 = cne_r(v70, splat(4294967295u32 as u32));
					v77 = and_r(v69, v76);
					v78 = any(&v77);
					if v78 {
						v81 = i69873713621c946e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v77, a0, v70);
						v82 = v81;
						v83 = and_r(v77, v82);
						v85 = ceq_r(v71, splat(0u32 as u32));
						v86 = and_r(v83, v85);
						v87 = bsl_r(v86, v70, v72);
						v89 = bsl_r(v83, add_r(v71, splat(1u32 as u32)), v71);
						if v78 {
							v92 = (((v41 as u64)) as *const u64).read_unaligned();
							v93 = (((v41 as u64)) as *const u64).read_unaligned();
							v94 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v77, v92, v43, v93, v70);
							v95 = (((v41 as u64)) as *const u64).read_unaligned();
							v96 = (((v41 as u64)) as *const u64).read_unaligned();
							v97 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v77, v95, v43, v96, v35);
							v99 = clt_r(v94, v97);
							v100 = bic_r(v77, v99);
							v101 = bsl_r(v100, splat(4294967295u32 as u32), v94);
							(v69, v70, v71, v72) = (v77, v101, v89, v87);
							continue 'l3;
						} else {
							(v48, v49) = (v89, v87);
							break 'b4;
						}
					} else {
						(v48, v49) = (v71, v72);
						break 'b4;
					}
				} else {
					(v48, v49) = (v71, v72);
					break 'b4;
				}
			}
		} else {
			(v48, v49) = (splat(0u32 as u32), splat(4294967295u32 as u32));
			break 'b4;
		}
	}
	'b11: {
		v50 = ne64(a5, splat64((0i64 as i64) as u64));
		v51 = v50;
		v52 = and_r(v2, v51);
		v54 = (((base_on(&v52, (a0.wrapping_add(264u64) as u64)) as u64)) as *const i64).read_unaligned();
		v55 = eq64(a5, splat64(v54 as u64));
		v56 = v55;
		v57 = bic_r(v52, v56);
		v58 = a0.wrapping_add(256u64);
		v59 = (((base_on(&v57, (v58 as u64)) as u64)) as *const i64).read_unaligned();
		v60 = eq64(a5, splat64(v59 as u64));
		v65 = and_r(v50, orr_r(v55, and_r(v60, ceq_r(v48, splat(3u32 as u32)))));
		v66 = and_r(v2, v65);
		v67 = any(&v66);
		if v67 {
			(((a7 as u64)) as *mut u32).write_unaligned((words1(a4)[last(&v66)] as u32));
			(v107, v108) = (v66, 19u32);
			break 'b11;
		} else {
			(v107, v108) = (v14, v17);
			break 'b11;
		}
	}
	'b18: {
		v109 = bic_r(v2, v107);
		v110 = any(&v109);
		if v110 {
			'b19: {
				v112 = ceq_r(v49, splat(4294967295u32 as u32));
				v113 = v112;
				v114 = bic_r(v109, v113);
				v115 = any(&v114);
				if v115 {
					v120 = fla((cx.fp as u64).wrapping_add(3072), 24);
					v121 = i8d7bf33629e240aa(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v114, splat64(a0 as u64), v49, v120);
					v123 = bsl_r(v114, ceq_r(v121, R([vdupq_n_u32(0); 1])), v112);
					v126 = v123;
					break 'b19;
				} else {
					v126 = v112;
					break 'b19;
				}
			}
			v128 = orr_r(v126, splat(if ((!a6)) { u32::MAX } else { 0 }));
			v130 = orr_r(v128, eq64(a5, splat64((0i64 as i64) as u64)));
			v131 = v130;
			v132 = bic_r(v109, v131);
			v134 = (((base_on(&v132, (a0.wrapping_add(248u64) as u64)) as u64)) as *const i64).read_unaligned();
			v135 = ne64(a5, splat64(v134 as u64));
			v136 = v135;
			v137 = and_r(v132, v136);
			v138 = (((base_on(&v137, (v58 as u64)) as u64)) as *const i64).read_unaligned();
			v142 = orr_r(v130, and_r(v135, ne64(a5, splat64(v138 as u64))));
			v143 = and_r(v109, v142);
			v144 = bsl_r(v143, splat(4294967295u32 as u32), splat(v108 as u32));
			v145 = orr_r(v107, v143);
			v146 = bic_r(v109, v145);
			v147 = any(&v146);
			if v147 {
				v149 = a0.wrapping_add(8u64);
				v150 = (((v149 as u64)) as *const u64).read_unaligned();
				v151 = a0.wrapping_add(40u64);
				v152 = (((v149 as u64)) as *const u64).read_unaligned();
				v153 = i640497e6ad70e290(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v146, v150, v151, v152, a2);
				v154 = a2.wrapping_add(1u32);
				(v157, v158) = (v146, v154);
				'l22: loop {
					'b27: {
						v159 = any(&v157);
						if v159 {
							v164 = clt_r(splat(v158 as u32), v153);
							v165 = and_r(v157, v164);
							v166 = any(&v165);
							if v166 {
								'b32: {
									v169 = a0.wrapping_add(24u64);
									v170 = (((v169 as u64)) as *const u64).read_unaligned();
									v171 = (((v149 as u64)) as *const u64).read_unaligned();
									v172 = (((v149 as u64)) as *const u64).read_unaligned();
									v173 = i6236719036fb8239(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v165, v171, v151, v172, v158);
									v175 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v173));
									v178 = ld_u32((0u64.wrapping_add((v170 as u64))) as *const u8, ix_on(v165, v175), 1);
									v181 = cne_r(and_r(v178, splat(65535u32 as u32)), splat(42u32 as u32));
									v182 = and_r(v165, v181);
									v183 = bic_r(v165, v182);
									v184 = bic_r(v183, v145);
									v185 = any(&v184);
									if v185 {
										v188 = fla((cx.fp as u64).wrapping_add(3072), 24);
										v189 = fla((cx.fp as u64).wrapping_add(7168), 24);
										zrob((cx.fp as u64).wrapping_add(7168), &v184, 24);
										v191 = (((a0 as u64)) as *const u64).read_unaligned();
										{ let i = words1(iota(0)); stj_u64(v184, splat64(v191 as u64), |j| (((cx.fp as u64).wrapping_add(7168)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v193 = fla((cx.fp as u64).wrapping_add(7176), 24);
										v194 = (((v149 as u64)) as *const u64).read_unaligned();
										v195 = (((v149 as u64)) as *const u64).read_unaligned();
										v196 = i2da948343f087363(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, v194, v151, v195, v158);
										{ let i = words1(iota(0)); stj_u32(v184, v196, |j| (((cx.fp as u64).wrapping_add(7176)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v198 = fla((cx.fp as u64).wrapping_add(7180), 24);
										v199 = (((v149 as u64)) as *const u64).read_unaligned();
										v200 = (((v149 as u64)) as *const u64).read_unaligned();
										v201 = i10e1610848f42977(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v184, v199, v151, v200, v158);
										{ let i = words1(iota(0)); stj_u32(v184, v201, |j| (((cx.fp as u64).wrapping_add(7180)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v203 = fla((cx.fp as u64).wrapping_add(7184), 24);
										{ let i = words1(iota(0)); stj_u8(v184, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(7184)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
										v205 = fla((cx.fp as u64).wrapping_add(8192), 24);
										cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(7168), &v184, 24);
										v207 = fla((cx.fp as u64).wrapping_add(4608), 24);
										cpyb((cx.fp as u64).wrapping_add(4608), (cx.fp as u64).wrapping_add(8192), &v184, 24);
										v209 = i7aa605b433345436(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v184, v188, v207);
										v211 = ceq_r(v209, splat(4294967295u32 as u32));
										v212 = and_r(v184, v211);
										v213 = orr_r(v182, v212);
										v214 = bic_r(v184, v213);
										v215 = bic_r(v214, v145);
										v216 = any(&v215);
										if v216 {
											(v224, v225, v226) = (v215, v154, splat(if false { u32::MAX } else { 0 }));
											'l33: loop {
												'b40: {
													v227 = any(&v224);
													if v227 {
														'b41: {
															v235 = (v225 < v158);
															if v235 {
																v239 = bsl_r(v224, ceq_r(v226, R([vdupq_n_u32(0); 1])), splat(if v235 { u32::MAX } else { 0 }));
																v242 = v239;
																break 'b41;
															} else {
																v242 = splat(if v235 { u32::MAX } else { 0 });
																break 'b41;
															}
														}
														v243 = v242;
														v244 = and_r(v224, v243);
														v245 = any(&v244);
														if v245 {
															'b48: {
																v247 = (((v169 as u64)) as *const u64).read_unaligned();
																v248 = (((v149 as u64)) as *const u64).read_unaligned();
																v249 = (((v149 as u64)) as *const u64).read_unaligned();
																v250 = i6236719036fb8239(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v244, v248, v151, v249, v225);
																v252 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v250));
																v255 = ld_u32((0u64.wrapping_add((v247 as u64))) as *const u8, ix_on(v244, v252), 1);
																v257 = ceq_r(and_r(v255, splat(65535u32 as u32)), splat(42u32 as u32));
																v258 = v257;
																v259 = and_r(v244, v258);
																v260 = any(&v259);
																if v260 {
																	v263 = a0.wrapping_add(16u64);
																	v264 = (((v263 as u64)) as *const u64).read_unaligned();
																	v269 = (((v264.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v225)) as u64))) as u64)) as *const u32).read_unaligned();
																	v270 = (v269 as i64);
																	v271 = (((v263 as u64)) as *const u64).read_unaligned();
																	v276 = (((v271.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v158)) as u64))) as u64)) as *const u32).read_unaligned();
																	v279 = bsl_r(v259, splat(if ((v270 == ((v276 as i64)))) { u32::MAX } else { 0 }), v257);
																	v282 = v279;
																	break 'b48;
																} else {
																	v282 = v257;
																	break 'b48;
																}
															}
															v283 = bsl_r(v244, v282, v226);
															v284 = bic_r(v244, v145);
															v285 = any(&v284);
															if v285 {
																v287 = v225.wrapping_add(1u32);
																(v224, v225, v226) = (v284, v287, v283);
																continue 'l33;
															} else {
																v229 = v283;
																break 'b40;
															}
														} else {
															v229 = v226;
															break 'b40;
														}
													} else {
														v229 = v226;
														break 'b40;
													}
												}
												v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
												v232 = and_r(v215, v231);
												v233 = any(&v232);
												if v233 {
													v291 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
													v292 = (a2 as i64);
													v293 = sx64(a3);
													v294 = ((-1i64 as i32) as i64);
													v296 = cat_w(add_r(v48, v209), R([vdupq_n_u32(0); 1]));
													i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v232, a1, 2u32, splat64(v291 as u64), splat64(v292 as u64), v293, splat64(v294 as u64), v296, splat64(((v158 as i64)) as u64));
													break 'b32;
												} else {
													break 'b32;
												}
											}
										} else {
											break 'b32;
										}
									} else {
										break 'b32;
									}
								}
								v219 = bic_r(v165, v145);
								v220 = any(&v219);
								if v220 {
									v301 = v158.wrapping_add(1u32);
									(v157, v158) = (v219, v301);
									continue 'l22;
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
					v161 = bsl_r(v146, splat(4294967295u32 as u32), v144);
					v118 = v161;
					break 'b18;
				}
			} else {
				v118 = v144;
				break 'b18;
			}
		} else {
			v118 = splat(v108 as u32);
			break 'b18;
		}
	}
	return v118;
}

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f59c429a6857563(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v11: R<1>;
	let mut v55: u64;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v119: R<1>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v195: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: R<1>;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v215: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v238: R<1>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v11, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(16u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v11, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v11, v107);
		v109 = bic_r(v11, v108);
		v110 = any(&v109);
		if v110 {
			v122 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v123 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v122);
			v125 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v126 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v109, v62, v125);
			v128 = (((v126.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v128 as u32), v90), splat(3u32 as u32))));
			v135 = ld_u32((0u64.wrapping_add((v126 as u64))) as *const u8, ix_on(v109, v132), 1);
			v136 = (((v79 as u64)) as *const u32).read_unaligned();
			v139 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v135.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
			v140 = and_r(v109, v139);
			v141 = orr_r(v108, v140);
			v142 = bic_r(v109, v141);
			v143 = any(&v142);
			if v143 {
				v146 = v76.wrapping_add(20u64);
				v147 = (((v146 as u64)) as *const u32).read_unaligned();
				v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v62, v147);
				v149 = i851cf85990411c7e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v142, v123, v148, v126, v90, v136, 3u32);
				v151 = ceq_r(v149, splat(4294967295u32 as u32));
				v152 = and_r(v142, v151);
				v153 = orr_r(v141, v152);
				v154 = bic_r(v142, v153);
				v155 = any(&v154);
				if v155 {
					'b17: {
						v158 = (cx.fp as u64).wrapping_add(21248);
						v159 = v76.wrapping_add(24u64);
						v160 = (((v159 as u64)) as *const u32).read_unaligned();
						v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v160);
						v163 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
						v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v163);
						v166 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v168 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v170 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
						v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v170);
						v172 = (cx.fp as u64).wrapping_add(23040);
						idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v76, v161, v164, 8u32, v166, v168, v171);
						v174 = (cx.fp as u64).wrapping_add(30720);
						core::ptr::copy((v174 as u64) as *const u8, (v172 as u64) as *mut u8, 56);
						core::ptr::copy((v172 as u64) as *const u8, (v158 as u64) as *mut u8, 56);
						v177 = ie5978937455a7d8a(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v123, v126, v90, v136);
						v178 = v177;
						v179 = and_r(v154, v178);
						v180 = bic_r(v154, v178);
						v181 = any(&v179);
						if v181 {
							v185 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
							v186 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v179, v62, v185);
							v189 = v186;
							break 'b17;
						} else {
							v189 = v55;
							break 'b17;
						}
					}
					'b20: {
						v190 = any(&v180);
						if v190 {
							v193 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v194 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v180, v62, v193);
							v195 = bsl_w(v180, splat64(v194 as u64), splat64(v189 as u64));
							v198 = v195;
							break 'b20;
						} else {
							v198 = splat64(v189 as u64);
							break 'b20;
						}
					}
					v199 = and_r(v135, splat(268435455u32 as u32));
					v200 = v76.wrapping_add(8u64);
					v201 = (((v200 as u64)) as *const u32).read_unaligned();
					v202 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v201);
					v203 = v76.wrapping_add(12u64);
					v204 = (((v203 as u64)) as *const u32).read_unaligned();
					v205 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v204);
					v206 = (((v146 as u64)) as *const u32).read_unaligned();
					v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v206);
					v208 = (((v159 as u64)) as *const u32).read_unaligned();
					v209 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v208);
					v210 = i17cac87b851d1a36(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v123, v202, v205, v207, v209, v158, v126, v90, v149, 3u32);
					v211 = (((v200 as u64)) as *const u32).read_unaligned();
					v212 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v211);
					v213 = (((v203 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v213);
					v215 = (((v146 as u64)) as *const u32).read_unaligned();
					v216 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v215);
					v217 = (((v159 as u64)) as *const u32).read_unaligned();
					v218 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, v62, v217);
					v219 = i0719a6fc3a587735(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v154, splat64(v62 as u64), splat64(v123 as u64), splat64(v212 as u64), splat64(v214 as u64), splat64(v216 as u64), splat64(v218 as u64), splat64(v158 as u64), splat64(v126 as u64), v90, v149, 3u32, v198, v199);
					v220 = add_r(v199, v219);
					(v222, v223) = (v154, v220);
					'l21: loop {
						v224 = any(&v222);
						if v224 {
							v228 = clt_r(v223, add_r(v199, v210));
							v229 = and_r(v222, v228);
							v230 = any(&v229);
							if v230 {
								ie5dbecbf21aba421(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v229, v198, v223);
								v234 = bic_r(v229, v153);
								v235 = any(&v234);
								if v235 {
									v238 = add_r(v223, splat(1u32 as u32));
									(v222, v223) = (v234, v238);
									continue 'l21;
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

/// `house_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7cab56413352e6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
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
		v13 = (((a2.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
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

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc0a7b24d08f5f6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (cx.fp as u64).wrapping_add(7424);
		v14 = (cx.fp as u64).wrapping_add(14336);
		iad23a0119a22a972(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, a1, a2, false);
		v16 = (cx.fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (cx.fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(23296);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v24, v20);
		v27 = (cx.fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, a0, v33);
		v35 = (cx.fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (cx.fp as u64).wrapping_add(28928);
		i25a407740b46c3ae(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v2, v34, v13, v39);
		v42 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fd3bdd4325e139a(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v2: R<1>;
	let mut v18: u64;
	let mut v19: i64;
	let mut v42: bool;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v40: bool;
	let mut v45: u64;
	let mut v50: u32;
	let mut v51: i64;
	let mut v52: i64;
	let mut v53: bool;
	'b3: {
		v2 = k;
		v18 = a0.wrapping_add(224u64);
		v19 = (((v18 as u64)) as *const i64).read_unaligned();
		if ((v19 == (0i64 as i64))) {
			v42 = false;
			break 'b3;
		} else {
			v24 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
			v25 = a0.wrapping_add(8u64);
			v26 = (((v25 as u64)) as *const u64).read_unaligned();
			v27 = a0.wrapping_add(40u64);
			v28 = (((v25 as u64)) as *const u64).read_unaligned();
			v29 = id89d31266a2c5596(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, v26, v27, v28, a1);
			v34 = (((v24.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v29)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v34 & 65535u32)) != 18u32)) {
				v42 = false;
				break 'b3;
			} else {
				v39 = ie63efecfe5f38b92(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, a1, 2u32);
				v40 = (v39 != 4294967295u32);
				if v40 {
					v45 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v50 = (((v45.wrapping_add(((328u32.wrapping_add(8u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
					v51 = (v50 as i64);
					v52 = (((v18 as u64)) as *const i64).read_unaligned();
					v53 = (v51 == v52);
					v42 = v53;
					break 'b3;
				} else {
					v42 = v40;
					break 'b3;
				}
			}
		}
	}
	return v42;
}

