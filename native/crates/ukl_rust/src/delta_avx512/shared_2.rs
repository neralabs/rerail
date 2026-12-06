//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `replaced_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i065ace62c1df58ca(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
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
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v160: R<1>;
	let mut v202: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v162: u32;
	let mut v167: u64;
	let mut v168: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v163: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v181: u32;
	let mut v224: R<1>;
	let mut v123: R<2>;
	let mut v106: R<1>;
	let mut v149: R<1>;
	let mut v230: R<2>;
	let mut v234: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v236: u32;
	let mut v108: R<1>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v127: u64;
	let mut v128: R<1>;
	let mut v245: bool;
	let mut v238: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v318: u32;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v141: u32;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v262: R<1>;
	let mut v263: R<2>;
	let mut v334: R<1>;
	let mut v335: R<2>;
	let mut v396: R<1>;
	let mut v269: R<1>;
	let mut v270: R<2>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v339: R<1>;
	let mut v340: R<2>;
	let mut v398: u32;
	let mut v403: R<1>;
	let mut v405: u64;
	let mut v406: R<1>;
	let mut v289: R<2>;
	let mut v272: R<1>;
	let mut v315: R<1>;
	let mut v359: R<2>;
	let mut v342: R<1>;
	let mut v385: u32;
	let mut v399: R<1>;
	let mut v400: R<2>;
	let mut v274: R<1>;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v293: u64;
	let mut v294: R<1>;
	let mut v344: R<1>;
	let mut v345: u32;
	let mut v346: R<2>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: u64;
	let mut v364: R<1>;
	let mut v419: u32;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v307: u32;
	let mut v377: u32;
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
									v61 = fla((fp as u64).wrapping_add(7680), 352);
									v62 = fla((fp as u64).wrapping_add(18944), 352);
									i7fb98ef094247baf(cx, fp.wrapping_add(42496), v40, a0, a1, a2, a3, a5);
									v64 = fla((fp as u64).wrapping_add(60928), 352);
									cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(60928), &v40, 352);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(60928), &v40, 352);
									v67 = ib02f98176f7aa6c2(cx, fp.wrapping_add(42496), v40, v61);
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
														v87 = iab1cf80e90a924a8(cx, fp.wrapping_add(42496), v83, a0, a1, v71, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v108, v109, v110) = (v89, 0u32, v73);
																				'l69: loop {
																					v111 = add_r(a7, v72);
																					v112 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(52224), v108, splat64(a0 as u64), splat(a1 as u32), v71);
																					v113 = fla((fp as u64).wrapping_add(48896), 80);
																					i13449615d9048c8f(cx, fp.wrapping_add(52224), v108, splat64(a0 as u64), v112);
																					v115 = fla((fp as u64).wrapping_add(60928), 80);
																					cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(60928), &v108, 80);
																					v117 = i2d34457fe18b1ecb(cx, fp.wrapping_add(52224), v108, v113, v71, splat(v109 as u32));
																					v118 = bsl_w(v108, v117, v110);
																					ie240f68871c3129d(cx, fp.wrapping_add(42496), v108, a6, v111, v109, v118);
																					v120 = bic_r(v108, v29);
																					v121 = any(&v120);
																					if v121 {
																						v141 = v109.wrapping_add(1u32);
																						if v121 {
																							if ((v141 < a4)) {
																								(v108, v109, v110) = (v120, v141, v118);
																								continue 'l69;
																							} else {
																								v123 = v118;
																								break 'b63;
																							}
																						} else {
																							v123 = v118;
																							break 'b63;
																						}
																					} else {
																						v123 = v118;
																						break 'b63;
																					}
																				}
																			} else {
																				v123 = v73;
																				break 'b63;
																			}
																		} else {
																			v123 = v73;
																			break 'b63;
																		}
																	}
																	v124 = bic_r(v89, v29);
																	v125 = add_r(a7, v72);
																	v127 = (((base_on(&v124, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v128 = mul_r(splat(4u32 as u32), v125);
																	{ let i = words1(v128); stj_u32(v124, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v127 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i8f15ad8e50234a18(cx, fp.wrapping_add(44032), v124, a6, v125, (-1i64 as i32));
																	(v103, v104) = (v124, v123);
																	break 'b54;
																} else {
																	(v103, v104) = (v89, v73);
																	break 'b54;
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
														v149 = ib02f98176f7aa6c2(cx, fp.wrapping_add(42496), v98, v61);
														(v70, v71, v72, v73) = (v98, v149, v96, v97);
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
										v162 = 0u32;
										'l39: loop {
											v163 = ifd25853bdc49a619(cx, fp.wrapping_add(42496), v51, a2, a3, v162);
											ie240f68871c3129d(cx, fp.wrapping_add(42496), v51, a6, a7, v162, v163);
											if v52 {
												v181 = v162.wrapping_add(1u32);
												if v52 {
													if ((v181 < a4)) {
														v162 = v181;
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
							v167 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v168 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v167 as u64)).wrapping_add((a6 as u64))) as *mut u8, v168, 1, v51, splat((1i64 as i32) as u32));
							i8f15ad8e50234a18(cx, fp.wrapping_add(44032), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v160 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v160;
					break 'b5;
				} else {
					if v52 {
						v189 = fla((fp as u64).wrapping_add(7424), 352);
						v190 = fla((fp as u64).wrapping_add(18688), 352);
						i7fb98ef094247baf(cx, fp.wrapping_add(42496), v51, a0, a1, a2, a3, a5);
						v192 = fla((fp as u64).wrapping_add(60928), 352);
						cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(60928), &v51, 352);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(60928), &v51, 352);
						v195 = ib02f98176f7aa6c2(cx, fp.wrapping_add(42496), v51, v189);
						(v198, v199, v200, v201) = (v51, v195, v50, v49);
						'l28: loop {
							'b42: {
								v202 = any(&v198);
								if v202 {
									v210 = cne_r(v199, splat(4294967295u32 as u32));
									v211 = and_r(v198, v210);
									v212 = any(&v211);
									if v212 {
										v215 = iab1cf80e90a924a8(cx, fp.wrapping_add(42496), v211, a0, a1, v199, a2, a3, a4);
										v216 = v215;
										v217 = and_r(v211, v216);
										v218 = bsl_r(v217, splat(0u32 as u32), v200);
										v219 = orr_r(v201, v217);
										v220 = bic_r(v211, v219);
										v221 = any(&v220);
										if v221 {
											v224 = ib02f98176f7aa6c2(cx, fp.wrapping_add(42496), v220, v189);
											(v198, v199, v200, v201) = (v220, v224, v218, v219);
											continue 'l28;
										} else {
											(v204, v205) = (v219, v218);
											break 'b42;
										}
									} else {
										(v204, v205) = (v201, v200);
										break 'b42;
									}
								} else {
									(v204, v205) = (v201, v200);
									break 'b42;
								}
							}
							v206 = bic_r(v51, v204);
							v207 = any(&v206);
							if v207 {
								'b74: {
									if ((a5 > 0u32)) {
										v230 = fla((fp as u64).wrapping_add(30208), 4);
										i7fb98ef094247baf(cx, fp.wrapping_add(42496), v206, a0, a1, a2, a3, a5);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(60928), &v206, 352);
										v234 = ib02f98176f7aa6c2(cx, fp.wrapping_add(42496), v206, v189);
										(v241, v242, v243, v244) = (v206, v234, splat(0u32 as u32), splat64(v17 as u64));
										'l66: loop {
											v245 = any(&v241);
											if v245 {
												v248 = cne_r(v242, splat(4294967295u32 as u32));
												v249 = and_r(v241, v248);
												v250 = any(&v249);
												if v250 {
													'b95: {
														v253 = iab1cf80e90a924a8(cx, fp.wrapping_add(42496), v249, a0, a1, v242, a2, a3, a5);
														v254 = v253;
														v255 = and_r(v249, v254);
														v256 = any(&v255);
														if v256 {
															'b104: {
																if ((a6 != 0u64)) {
																	'b115: {
																		if v256 {
																			if ((0u32 < a4)) {
																				(v274, v275, v276) = (v255, 0u32, v244);
																				'l123: loop {
																					v277 = add_r(a7, v243);
																					v278 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(52224), v274, splat64(a0 as u64), splat(a1 as u32), v242);
																					v279 = fla((fp as u64).wrapping_add(48896), 80);
																					i13449615d9048c8f(cx, fp.wrapping_add(52224), v274, splat64(a0 as u64), v278);
																					v281 = fla((fp as u64).wrapping_add(60928), 80);
																					cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(60928), &v274, 80);
																					v283 = i2d34457fe18b1ecb(cx, fp.wrapping_add(52224), v274, v279, v242, splat(v275 as u32));
																					v284 = bsl_w(v274, v283, v276);
																					ie240f68871c3129d(cx, fp.wrapping_add(42496), v274, a6, v277, v275, v284);
																					v286 = bic_r(v274, v204);
																					v287 = any(&v286);
																					if v287 {
																						v307 = v275.wrapping_add(1u32);
																						if v287 {
																							if ((v307 < a4)) {
																								(v274, v275, v276) = (v286, v307, v284);
																								continue 'l123;
																							} else {
																								v289 = v284;
																								break 'b115;
																							}
																						} else {
																							v289 = v284;
																							break 'b115;
																						}
																					} else {
																						v289 = v284;
																						break 'b115;
																					}
																				}
																			} else {
																				v289 = v244;
																				break 'b115;
																			}
																		} else {
																			v289 = v244;
																			break 'b115;
																		}
																	}
																	v290 = bic_r(v255, v204);
																	v291 = add_r(a7, v243);
																	v293 = (((base_on(&v290, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v294 = mul_r(splat(4u32 as u32), v291);
																	{ let i = words1(v294); stj_u32(v290, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v293 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i8f15ad8e50234a18(cx, fp.wrapping_add(44032), v290, a6, v291, (-1i64 as i32));
																	(v269, v270) = (v290, v289);
																	break 'b104;
																} else {
																	(v269, v270) = (v255, v244);
																	break 'b104;
																}
															}
															v272 = bsl_r(v269, add_r(v243, splat(1u32 as u32)), v243);
															(v262, v263) = (v272, v270);
															break 'b95;
														} else {
															(v262, v263) = (v243, v244);
															break 'b95;
														}
													}
													v264 = bic_r(v249, v204);
													v265 = any(&v264);
													if v265 {
														v315 = ib02f98176f7aa6c2(cx, fp.wrapping_add(42496), v264, v189);
														(v241, v242, v243, v244) = (v264, v315, v262, v263);
														continue 'l66;
													} else {
														v238 = v262;
														break 'b74;
													}
												} else {
													v238 = v243;
													break 'b74;
												}
											} else {
												v238 = v243;
												break 'b74;
											}
										}
									} else {
										v236 = i9571face6fa5f726(cx, fp.wrapping_add(42496), v206, a0, a1);
										if v207 {
											if ((0u32 < v236)) {
												(v318, v319, v320) = (0u32, splat(0u32 as u32), splat64(v17 as u64));
												'l79: loop {
													'b98: {
														v321 = ic4f5ad885fab3d17(cx, fp.wrapping_add(42496), v206, a0, a1, v318);
														v322 = v321;
														v323 = and_r(v206, v322);
														v324 = any(&v323);
														if v324 {
															'b109: {
																if ((a6 != 0u64)) {
																	'b118: {
																		if v324 {
																			if ((0u32 < a4)) {
																				(v344, v345, v346) = (v323, 0u32, v320);
																				'l124: loop {
																					v347 = add_r(a7, v319);
																					v348 = i8a1ebfe65fe2c5bf(cx, fp.wrapping_add(52224), v344, splat64(a0 as u64), splat(a1 as u32), splat(v318 as u32));
																					v349 = fla((fp as u64).wrapping_add(48896), 80);
																					i13449615d9048c8f(cx, fp.wrapping_add(52224), v344, splat64(a0 as u64), v348);
																					v351 = fla((fp as u64).wrapping_add(60928), 80);
																					cpyb((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(60928), &v344, 80);
																					v353 = i2d34457fe18b1ecb(cx, fp.wrapping_add(52224), v344, v349, splat(v318 as u32), splat(v345 as u32));
																					v354 = bsl_w(v344, v353, v346);
																					ie240f68871c3129d(cx, fp.wrapping_add(42496), v344, a6, v347, v345, v354);
																					v356 = bic_r(v344, v204);
																					v357 = any(&v356);
																					if v357 {
																						v377 = v345.wrapping_add(1u32);
																						if v357 {
																							if ((v377 < a4)) {
																								(v344, v345, v346) = (v356, v377, v354);
																								continue 'l124;
																							} else {
																								v359 = v354;
																								break 'b118;
																							}
																						} else {
																							v359 = v354;
																							break 'b118;
																						}
																					} else {
																						v359 = v354;
																						break 'b118;
																					}
																				}
																			} else {
																				v359 = v320;
																				break 'b118;
																			}
																		} else {
																			v359 = v320;
																			break 'b118;
																		}
																	}
																	v360 = bic_r(v323, v204);
																	v361 = add_r(a7, v319);
																	v363 = (((base_on(&v360, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v364 = mul_r(splat(4u32 as u32), v361);
																	{ let i = words1(v364); stj_u32(v360, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v363 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i8f15ad8e50234a18(cx, fp.wrapping_add(44032), v360, a6, v361, (-1i64 as i32));
																	(v339, v340) = (v360, v359);
																	break 'b109;
																} else {
																	(v339, v340) = (v323, v320);
																	break 'b109;
																}
															}
															v342 = bsl_r(v339, add_r(v319, splat(1u32 as u32)), v319);
															(v334, v335) = (v342, v340);
															break 'b98;
														} else {
															(v334, v335) = (v319, v320);
															break 'b98;
														}
													}
													if v207 {
														v385 = v318.wrapping_add(1u32);
														if v207 {
															if ((v385 < v236)) {
																(v318, v319, v320) = (v385, v334, v335);
																continue 'l79;
															} else {
																v238 = v334;
																break 'b74;
															}
														} else {
															v238 = v334;
															break 'b74;
														}
													} else {
														v238 = v334;
														break 'b74;
													}
												}
											} else {
												v238 = splat(0u32 as u32);
												break 'b74;
											}
										} else {
											v238 = splat(0u32 as u32);
											break 'b74;
										}
									}
								}
								'b90: {
									if ((a6 != 0u64)) {
										'b101: {
											if v207 {
												if ((0u32 < a4)) {
													v398 = 0u32;
													'l112: loop {
														v399 = add_r(a7, v238);
														v400 = ifd25853bdc49a619(cx, fp.wrapping_add(42496), v206, a2, a3, v398);
														ie240f68871c3129d(cx, fp.wrapping_add(42496), v206, a6, v399, v398, v400);
														if v207 {
															v419 = v398.wrapping_add(1u32);
															if v207 {
																if ((v419 < a4)) {
																	v398 = v419;
																	continue 'l112;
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
										v403 = add_r(a7, v238);
										v405 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v406 = mul_r(splat(4u32 as u32), v403);
										stg_u32_o((0u64.wrapping_add((v405 as u64)).wrapping_add((a6 as u64))) as *mut u8, v406, 1, v206, splat((1i64 as i32) as u32));
										i8f15ad8e50234a18(cx, fp.wrapping_add(44032), v206, a6, v403, (1i64 as i32));
										break 'b90;
									} else {
										break 'b90;
									}
								}
								v396 = bsl_r(v206, add_r(v238, splat(1u32 as u32)), v205);
								v44 = v396;
								break 'b5;
							} else {
								v44 = v205;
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

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0675d822a57bb391(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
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
			v20 = ifb8ac3a607b61b54(cx, fp.wrapping_add(8704), v4, a0, v19);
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

/// `wv_row_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i068d5456528a736d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v19: u32;
	let mut v22: u64;
	let mut v23: u32;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v39: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v1 = k;
		v19 = (2654435769u32 ^ a9);
		v22 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v23)) {
			(v26, v27) = (0u32, splat(v19 as u32));
			'l3: loop {
				v28 = i94f06a2c1dd87f89(cx, fp.wrapping_add(10752), v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v26);
				v29 = v28;
				v32 = mul_r(eor_r(v27, (lo::<1, 2>(v29))), splat(2246822519u32 as u32));
				v36 = mul_r(eor_r(v32, (lo::<1, 2>(shr64(v29, (32u64 as u32) % 64)))), splat(3266489917u32 as u32));
				v37 = any(&v1);
				if v37 {
					v45 = v26.wrapping_add(1u32);
					if v37 {
						v48 = (((v22 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v26, v27) = (v45, v36);
							continue 'l3;
						} else {
							v39 = v36;
							break 'b4;
						}
					} else {
						v39 = v36;
						break 'b4;
					}
				} else {
					v39 = v36;
					break 'b4;
				}
			}
		} else {
			v39 = splat(v19 as u32);
			break 'b4;
		}
	}
	return eor_r(v39, R(core::array::from_fn(|r| vshlq_u32(v39.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
}

/// `merge_encsum`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06aaa3d2e23793a2(cx: Cx) {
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
	i54ac677e55a8f15a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `rl_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i06b5d958cf7d7fe1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v0 = k;
	v17 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v19 = cne_r(v17, splat(1u32 as u32));
	v20 = and_r(v0, v19);
	v21 = bic_r(v0, v20);
	v23 = ceq_r(a2, splat(0u32 as u32));
	v24 = bic_r(v21, v23);
	v26 = ceq_r(a2, splat(1u32 as u32));
	v27 = bic_r(v24, v26);
	return bsl_r(v21, bsl_r(v24, bsl_r(v27, splat(4294967295u32 as u32), splat(1u32 as u32)), splat(0u32 as u32)), a2);
}

/// `layer_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i073121c9cb2082e7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: i64;
	let mut v36: i64;
	let mut v38: u64;
	let mut v39: i64;
	let mut v44: i64;
	let mut v47: i64;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = ib5053ce2072de78e(cx, fp.wrapping_add(3584), v2, v18, a1.wrapping_sub(v20), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ie541f54b4e4366d6(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = (v38 as i64);
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i86c3221e6ee1f33d(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i2de9965d6213caa5(cx, fp.wrapping_add(3584), v2, v22, a1.wrapping_sub(v20), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `consolidate_open`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0764aa483a8e1a28(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i20cdd7877ec6ae71(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_head_settle_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0795df5e429f3bdd(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i328004bd387bf448(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 15] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v58, v84, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07a370eedd879cec(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	ie275a66dcd6ee1c4(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `enc_sample_wraps`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i07dd786e5b13b676(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> bool {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(240u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `runs_net_at`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0823fd895df0d641(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i32 {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: u64;
	let mut v12: u32;
	v1 = k;
	v6 = (((a0.wrapping_add(624u64) as u64)) as *const u64).read_unaligned();
	v8 = a0.wrapping_add(((v6 as u64)));
	v12 = (if true { AtomicU32::from_ptr((v8.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
	return ((v12 as i32));
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0865082bd708a232(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08d414b5e1abdfa6(cx: Cx) {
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
	if489b0ff1fff0c0a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i08f370430c07995f(cx: Cx) {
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
	i54a16534e65ac517(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09130bed0a103aec(cx: Cx) {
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
	ie480cd43751b9b5b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i091909ed588710a4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v19: u32;
	let mut v20: bool;
	let mut v24: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	'b3: {
		v1 = k;
		v12 = ceq_r(a3, splat(a2 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v12);
		v19 = (((base_on(&v13, (a0.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(a4)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
		v20 = any(&v14);
		if v20 {
			v24 = 400u32.wrapping_add(4u32.wrapping_mul(a1.wrapping_add(1u32)));
			v28 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(a4 as u32))));
			v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v14, v28), 1);
			v32 = bsl_r(v14, v31, splat(v19 as u32));
			v35 = v32;
			break 'b3;
		} else {
			v35 = splat(v19 as u32);
			break 'b3;
		}
	}
	return v35;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0957cfdeca45ca39(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = i77f30f4faa374d8e(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v86, v149);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09c0f56508818f53(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = ie18e8bd154b0b15b(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = id1f6c4404291d42d(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i6f4b73abca4242f9(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = i6c02ca6a3167e134(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09d1d74c7b63b24c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v43: bool;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v101: u32;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v156: u32;
	v7 = k;
	v36 = 0u32;
	v43 = false;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7680);
	v50 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v7);
	v52 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v49 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i328004bd387bf448(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					(v74, v75, v76, v77) = (0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v36 as u32), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v83 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v84 = a4.wrapping_add(v83);
							v85 = a5.wrapping_add(v83);
							v90 = (((v84.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v91 = (v90 != 0u32);
							if v91 {
								'b19: {
									v101 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v102 = (v101 != 0u32);
									if v102 {
										v117 = splat(if v102 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v58, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v118 = bsl_r(v58, v117, v75);
								v119 = (words1(v118)[first(&v58) & 15] != 0);
								v121 = bsl_r(v58, splat(if ((!v119)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
								(v105, v106) = (v121, v118);
								break 'b18;
							} else {
								(v105, v106) = (splat(if v91 { u32::MAX } else { 0 }), v75);
								break 'b18;
							}
						}
						'b22: {
							v107 = v105;
							v108 = and_r(v58, v107);
							v109 = any(&v108);
							if v109 {
								v126 = v84.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v107);
							if v109 {
								v137 = a1.wrapping_add((((v74.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v49 as u64) as *const u8, (v138 as u64) as *mut u8, 176);
								v141 = (((v137.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v142 = ifb8ac3a607b61b54(cx, fp.wrapping_add(28672), v108, v138, v141);
								v144 = (((v142.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = bsl_r(v108, splat(v144 as u32), v76);
								v146 = v144;
								v147 = bsl_r(v108, splat(v146 as u32), v77);
								(v150, v151) = (v147, v145);
								break 'b25;
							} else {
								(v150, v151) = (v77, v76);
								break 'b25;
							}
						}
						v152 = bsl_r(v132, splat(0u32 as u32), v150);
						v153 = (words1(v152)[first(&v58) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v58, v84, v153);
						if v59 {
							v156 = v74.wrapping_add(1u32);
							if v59 {
								if ((v156 < v46)) {
									(v74, v75, v76, v77) = (v156, v106, v151, v152);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09d690cd60b86072(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v116: R<1>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<1>;
	let mut v129: u64;
	let mut v131: R<1>;
	let mut v132: u32;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i328004bd387bf448(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v69, v70, v71, v72) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v78 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v79 = a4.wrapping_add(v78);
							v80 = a5.wrapping_add(v78);
							v85 = (((v79.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v86 = (v85 != 0u32);
							if v86 {
								'b19: {
									v96 = (((v80.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v97 = (v96 != 0u32);
									if v97 {
										v112 = splat(if v97 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v80.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v53, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v97 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v113 = bsl_r(v53, v112, v70);
								v114 = (words1(v113)[first(&v53) & 15] != 0);
								v116 = bsl_r(v53, splat(if ((!v114)) { u32::MAX } else { 0 }), splat(if v86 { u32::MAX } else { 0 }));
								(v100, v101) = (v116, v113);
								break 'b18;
							} else {
								(v100, v101) = (splat(if v86 { u32::MAX } else { 0 }), v70);
								break 'b18;
							}
						}
						'b22: {
							v102 = v100;
							v103 = and_r(v53, v102);
							v104 = any(&v103);
							if v104 {
								v121 = v79.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v122 = (((v121 as u64)) as *const u32).read_unaligned();
								(((v121 as u64)) as *mut u32).write_unaligned(v122.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v127 = bic_r(v53, v102);
							if v104 {
								v129 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v44 as u64) as *const u8, (v129 as u64) as *mut u8, 176);
								v131 = bsl_r(v103, splat(1u32 as u32), v71);
								v132 = 1u32;
								v133 = bsl_r(v103, splat(v132 as u32), v72);
								(v136, v137) = (v133, v131);
								break 'b25;
							} else {
								(v136, v137) = (v72, v71);
								break 'b25;
							}
						}
						v138 = bsl_r(v127, splat(0u32 as u32), v136);
						v139 = (words1(v138)[first(&v53) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v53, v79, v139);
						if v54 {
							v142 = v69.wrapping_add(1u32);
							if v54 {
								if ((v142 < v43)) {
									(v69, v70, v71, v72) = (v142, v101, v137, v138);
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

/// `consolidate_digests_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i09f9f92dd3edbe60(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 15] != 0);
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
								v143 = ia3148bfb3cd4ea02(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v86, v149);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a0a5abda82d1985(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i5f3f1fae608964e9(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a21ec77b25a2f12(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64) -> u64 {
	let mut v9: u32;
	let mut v11: u32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: u64;
	v9 = (a2 as u32);
	v11 = (a2.wrapping_shr(32u64 as u32) as u32);
	v14 = (v9 ^ v11.wrapping_mul(((18446744072069020081u64 as u32))));
	v16 = (v14 ^ v14.wrapping_shr(16u32 as u32));
	v18 = v16.wrapping_mul(((18446744071661406827u64 as u32)));
	v20 = (v18 ^ v18.wrapping_shr(13u32 as u32));
	v22 = v20.wrapping_mul(((18446744072681074229u64 as u32)));
	v24 = (v22 ^ v22.wrapping_shr(16u32 as u32));
	v25 = v24.wrapping_mul(668265263u32);
	v27 = (v25 ^ v25.wrapping_shr(15u32 as u32));
	v28 = (v24 as u64);
	return (((((v27 as u64)).wrapping_shl(32u64 as u32)) | v28));
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0a5836493249aec4(cx: Cx) {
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
	i29c59647ef11135b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_slope`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0adead98e3eed5d4(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v73: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	'b3: {
		v6 = k;
		v16 = clt_r(a2, splat(2u32 as u32));
		v17 = and_r(v6, v16);
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			v21 = fla((fp as u64).wrapping_add(768), 16);
			v22 = fla((fp as u64).wrapping_add(7424), 16);
			stj_u64(v18, a1, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			v25 = fla((fp as u64).wrapping_add(7432), 16);
			stj_u64(v18, sar64(a1, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			v28 = fla((fp as u64).wrapping_add(8192), 16);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v30 = fla((fp as u64).wrapping_add(1792), 16);
			cpyb((fp as u64).wrapping_add(1792), (fp as u64).wrapping_add(7424), &v18, 16);
			stj_u64(v18, a0, |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, sar64(a0, ((63i64 as i64) as u32) % 64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v37 = fla((fp as u64).wrapping_add(2304), 16);
			cpyb((fp as u64).wrapping_add(2304), (fp as u64).wrapping_add(7424), &v18, 16);
			v39 = fla((fp as u64).wrapping_add(1280), 16);
			i8f197767a0091581(cx, fp.wrapping_add(7168), v18, v30, v37);
			v41 = fla((fp as u64).wrapping_add(8704), 16);
			cpyb((fp as u64).wrapping_add(1280), (fp as u64).wrapping_add(8704), &v18, 16);
			cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(8704), &v18, 16);
			v45 = ld_u64(((fp as u64).wrapping_add(1280).wrapping_add(8u64)) as *const u8, iota(0), 16);
			v46 = lt64s(v45, splat64((0i64 as i64) as u64));
			stj_u64(v18, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(7424)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(7432)).wrapping_add(j as u64 * 16)) as *mut u8);
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(7424), &v18, 16);
			v50 = fla((fp as u64).wrapping_add(4096), 16);
			cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(7424), &v18, 16);
			v52 = fla((fp as u64).wrapping_add(3584), 4);
			i8f197767a0091581(cx, fp.wrapping_add(7168), v18, v50, v21);
			cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(8704), &v18, 16);
			v56 = fla((fp as u64).wrapping_add(7936), 16);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(768), &v18, 16);
			v58 = v46;
			v59 = and_r(v18, v58);
			v60 = bic_r(v18, v58);
			v61 = ld_u64(((fp as u64).wrapping_add(7424)) as *const u8, iota(0), 16);
			v62 = ld_u64(((fp as u64).wrapping_add(7936)) as *const u8, iota(0), 16);
			v63 = bsl_w(v60, v62, v61);
			v64 = ld_u64(((fp as u64).wrapping_add(7432)) as *const u8, iota(0), 16);
			v65 = fla((fp as u64).wrapping_add(7944), 16);
			v66 = ld_u64(((fp as u64).wrapping_add(7944)) as *const u8, iota(0), 16);
			v67 = bsl_w(v60, v66, v64);
			v68 = fla((fp as u64).wrapping_add(9216), 16);
			stj_u64(v18, v63, |j| (((fp as u64).wrapping_add(9216).wrapping_add(0u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			stj_u64(v18, v67, |j| (((fp as u64).wrapping_add(9216).wrapping_add(8u64)).wrapping_add(j as u64 * 16)) as *mut u8);
			v73 = fla((fp as u64).wrapping_add(3072), 16);
			cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(9216), &v18, 16);
			cpyb((fp as u64).wrapping_add(768), (fp as u64).wrapping_add(9216), &v18, 16);
			v77 = ld_u64(((fp as u64).wrapping_add(3072).wrapping_add(0u64)) as *const u8, iota(0), 16);
			v79 = cat_w(sub_r(a2, splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
			v80 = shl64(v77, (16u64 as u32) % 64);
			v81 = shr64(v77, (48u64 as u32) % 64);
			v83 = shl64(bsl_w(v18, { let w0 = l64(v81); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v85 = orr_r(v83, shr64(v80, (32u64 as u32) % 64));
			v86 = bsl_w(v18, { let w0 = l64(v85); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2]));
			v88 = shl64(bsl_w(v18, { let w0 = l64(v85); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
			v91 = orr_r(v88, and_r(v80, splat64(((4294967295u32 as u64)) as u64)));
			v92 = shl64(v86, (32u64 as u32) % 64);
			v94 = orr_r(v92, bsl_w(v18, { let w0 = l64(v91); let w1 = l64(v79); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 2])));
			v96 = sub64(splat64(0u64 as u64), v94);
			v99 = bsl_w(v18, bsl_w(v60, v94, v96), splat64((0i64 as i64) as u64));
			v102 = v99;
			break 'b3;
		} else {
			v102 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v102;
}

/// `wv_parent`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0af49d0d82e32919(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	v0 = k;
	v6 = add64(a0, splat64(8u64 as u64));
	v7 = lda_u64(v6, v0);
	v8 = add64(a0, splat64(32u64 as u64));
	v9 = lda_u64(v6, v0);
	v10 = iba1175af9821860c(cx, fp.wrapping_add(1536), v0, v7, v8, v9, a1);
	v12 = ceq_r(v10, splat(4294967295u32 as u32));
	v13 = bic_r(v0, v12);
	return bsl_r(v13, v10, splat(4294967295u32 as u32));
}

