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
pub(super) unsafe fn i388290716faae800(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v2: R<1>;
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
	let mut v142: bool;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v76: R<1>;
	let mut v150: R<1>;
	let mut v193: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v152: u32;
	let mut v157: u64;
	let mut v158: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v96: R<1>;
	let mut v153: R<2>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v197: R<1>;
	let mut v198: bool;
	let mut v102: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v171: u32;
	let mut v215: R<1>;
	let mut v104: R<1>;
	let mut v139: R<1>;
	let mut v221: R<2>;
	let mut v222: u64;
	let mut v226: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v106: R<1>;
	let mut v107: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v117: u64;
	let mut v118: R<1>;
	let mut v235: bool;
	let mut v309: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v303: R<2>;
	let mut v304: u64;
	let mut v307: u32;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v229: R<1>;
	let mut v131: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v252: R<1>;
	let mut v311: u32;
	let mut v312: R<1>;
	let mut v258: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v378: R<1>;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v260: R<1>;
	let mut v295: R<1>;
	let mut v380: u32;
	let mut v385: R<1>;
	let mut v387: u64;
	let mut v388: R<1>;
	let mut v326: R<1>;
	let mut v262: R<1>;
	let mut v263: u32;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: u64;
	let mut v274: R<1>;
	let mut v381: R<1>;
	let mut v382: R<2>;
	let mut v330: R<1>;
	let mut v264: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v401: u32;
	let mut v332: R<1>;
	let mut v367: u32;
	let mut v287: u32;
	let mut v334: R<1>;
	let mut v335: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v345: u64;
	let mut v346: R<1>;
	let mut v336: R<1>;
	let mut v337: R<2>;
	let mut v339: R<1>;
	let mut v340: bool;
	let mut v359: u32;
	'b5: {
		v2 = k;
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
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									v63 = (fp as u64).wrapping_add(19456);
									v64 = (fp as u64).wrapping_add(62976);
									i10a8f2cceb55d52d(cx, fp.wrapping_add(44032), v40, a0, a1, a2, a3, a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v68 = i6762f5695dc5b91b(cx, fp.wrapping_add(44032), v40, v61);
									(v71, v72, v73) = (v40, v68, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v74 = any(&v71);
											if v74 {
												v82 = cne_r(v72, splat(4294967295u32 as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = ie41e00a7a3a448d4(cx, fp.wrapping_add(44032), v83, a0, a1, v72, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v106, v107) = (v89, 0u32);
																				'l69: loop {
																					v108 = add_r(a7, v73);
																					v109 = i13f4098c0e7fe519(cx, fp.wrapping_add(44032), v106, a0, splat(a1 as u32), v72, splat(v107 as u32));
																					ie240f68871c3129d(cx, fp.wrapping_add(44032), v106, a6, v108, v107, v109);
																					v111 = bic_r(v106, v29);
																					v112 = any(&v111);
																					if v112 {
																						v131 = v107.wrapping_add(1u32);
																						if v112 {
																							if ((v131 < a4)) {
																								(v106, v107) = (v111, v131);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v114 = bic_r(v89, v29);
																	v115 = add_r(a7, v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v118 = mul_r(splat(4u32 as u32), v115);
																	{ let i = words1(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	icf39a6dbb1dff9f0(cx, fp.wrapping_add(45568), v114, a6, v115, (-1i64 as i32));
																	v102 = v114;
																	break 'b54;
																} else {
																	v102 = v89;
																	break 'b54;
																}
															}
															v104 = bsl_r(v102, add_r(v73, splat(1u32 as u32)), v73);
															v96 = v104;
															break 'b45;
														} else {
															v96 = v73;
															break 'b45;
														}
													}
													v97 = bic_r(v83, v29);
													v98 = any(&v97);
													if v98 {
														v139 = i6762f5695dc5b91b(cx, fp.wrapping_add(44032), v97, v61);
														(v71, v72, v73) = (v97, v139, v96);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v73;
													break 'b31;
												}
											} else {
												v76 = v73;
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
				v142 = (a1 == 4294967295u32);
				if v142 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v152 = 0u32;
										'l39: loop {
											v153 = ifd25853bdc49a619(cx, fp.wrapping_add(44032), v51, a2, a3, v152);
											ie240f68871c3129d(cx, fp.wrapping_add(44032), v51, a6, a7, v152, v153);
											if v52 {
												v171 = v152.wrapping_add(1u32);
												if v52 {
													if ((v171 < a4)) {
														v152 = v171;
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
							v157 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v158 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v157 as u64)).wrapping_add((a6 as u64))) as *mut u8, v158, 1, v51, splat((1i64 as i32) as u32));
							icf39a6dbb1dff9f0(cx, fp.wrapping_add(45568), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v150 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v150;
					break 'b5;
				} else {
					if v52 {
						v179 = fla((fp as u64).wrapping_add(7424), 368);
						v180 = fla((fp as u64).wrapping_add(19200), 368);
						v181 = (fp as u64).wrapping_add(19200);
						v182 = (fp as u64).wrapping_add(62976);
						i10a8f2cceb55d52d(cx, fp.wrapping_add(44032), v51, a0, a1, a2, a3, a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v186 = i6762f5695dc5b91b(cx, fp.wrapping_add(44032), v51, v179);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = ie41e00a7a3a448d4(cx, fp.wrapping_add(44032), v202, a0, a1, v190, a2, a3, a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = i6762f5695dc5b91b(cx, fp.wrapping_add(44032), v211, v179);
											(v189, v190, v191, v192) = (v211, v215, v209, v210);
											continue 'l28;
										} else {
											(v195, v196) = (v210, v209);
											break 'b42;
										}
									} else {
										(v195, v196) = (v192, v191);
										break 'b42;
									}
								} else {
									(v195, v196) = (v192, v191);
									break 'b42;
								}
							}
							v197 = bic_r(v51, v195);
							v198 = any(&v197);
							if v198 {
								'b77: {
									if ((a5 > 0u32)) {
										v221 = fla((fp as u64).wrapping_add(31232), 368);
										v222 = (fp as u64).wrapping_add(31232);
										i10a8f2cceb55d52d(cx, fp.wrapping_add(44032), v197, a0, a1, a2, a3, a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v197, 368);
										v226 = i6762f5695dc5b91b(cx, fp.wrapping_add(44032), v197, v179);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = ie41e00a7a3a448d4(cx, fp.wrapping_add(44032), v239, a0, a1, v233, a2, a3, a5);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = any(&v245);
														if v246 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v246 {
																			if ((0u32 < a4)) {
																				(v262, v263) = (v245, 0u32);
																				'l114: loop {
																					v264 = add_r(a7, v234);
																					v265 = i93d4b83cbc554c13(cx, fp.wrapping_add(44032), v262, a0, a1, v233, v263);
																					ie240f68871c3129d(cx, fp.wrapping_add(44032), v262, a6, v264, v263, v265);
																					v267 = bic_r(v262, v195);
																					v268 = any(&v267);
																					if v268 {
																						v287 = v263.wrapping_add(1u32);
																						if v268 {
																							if ((v287 < a4)) {
																								(v262, v263) = (v267, v287);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v270 = bic_r(v245, v195);
																	v271 = add_r(a7, v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v274 = mul_r(splat(4u32 as u32), v271);
																	{ let i = words1(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	icf39a6dbb1dff9f0(cx, fp.wrapping_add(45568), v270, a6, v271, (-1i64 as i32));
																	v258 = v270;
																	break 'b99;
																} else {
																	v258 = v245;
																	break 'b99;
																}
															}
															v260 = bsl_r(v258, add_r(v234, splat(1u32 as u32)), v234);
															v252 = v260;
															break 'b92;
														} else {
															v252 = v234;
															break 'b92;
														}
													}
													v253 = bic_r(v239, v195);
													v254 = any(&v253);
													if v254 {
														v295 = i6762f5695dc5b91b(cx, fp.wrapping_add(44032), v253, v179);
														(v232, v233, v234) = (v253, v295, v252);
														continue 'l66;
													} else {
														v229 = v252;
														break 'b77;
													}
												} else {
													v229 = v234;
													break 'b77;
												}
											} else {
												v229 = v234;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v142 {
												v309 = 0u32;
												break 'b72;
											} else {
												v299 = (fp as u64).wrapping_add(49920);
												v300 = (fp as u64).wrapping_add(61952);
												i5276a6ec48bf910f(cx, fp.wrapping_add(53248), v197, a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(49920), 80);
												v304 = (l64(v303)[first(&v197) & 15] as u64);
												core::ptr::copy((v304 as u64) as *const u8, (v299 as u64) as *mut u8, 80);
												v307 = (((v299.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v309 = v307;
												break 'b72;
											}
										}
										if v198 {
											if ((0u32 < v309)) {
												(v311, v312) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v313 = i3b6a71cf05bcb05c(cx, fp.wrapping_add(44032), v197, a0, a1, v311);
														v314 = v313;
														v315 = and_r(v197, v314);
														v316 = any(&v315);
														if v316 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v316 {
																			if ((0u32 < a4)) {
																				(v334, v335) = (v315, 0u32);
																				'l135: loop {
																					v336 = add_r(a7, v312);
																					v337 = i737cf8d330d85fba(cx, fp.wrapping_add(44032), v334, a0, a1, v311, v335);
																					ie240f68871c3129d(cx, fp.wrapping_add(44032), v334, a6, v336, v335, v337);
																					v339 = bic_r(v334, v195);
																					v340 = any(&v339);
																					if v340 {
																						v359 = v335.wrapping_add(1u32);
																						if v340 {
																							if ((v359 < a4)) {
																								(v334, v335) = (v339, v359);
																								continue 'l135;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v342 = bic_r(v315, v195);
																	v343 = add_r(a7, v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v346 = mul_r(splat(4u32 as u32), v343);
																	{ let i = words1(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	icf39a6dbb1dff9f0(cx, fp.wrapping_add(45568), v342, a6, v343, (-1i64 as i32));
																	v330 = v342;
																	break 'b119;
																} else {
																	v330 = v315;
																	break 'b119;
																}
															}
															v332 = bsl_r(v330, add_r(v312, splat(1u32 as u32)), v312);
															v326 = v332;
															break 'b113;
														} else {
															v326 = v312;
															break 'b113;
														}
													}
													if v198 {
														v367 = v311.wrapping_add(1u32);
														if v198 {
															if ((v367 < v309)) {
																(v311, v312) = (v367, v326);
																continue 'l96;
															} else {
																v229 = v326;
																break 'b77;
															}
														} else {
															v229 = v326;
															break 'b77;
														}
													} else {
														v229 = v326;
														break 'b77;
													}
												}
											} else {
												v229 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v229 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v198 {
												if ((0u32 < a4)) {
													v380 = 0u32;
													'l110: loop {
														v381 = add_r(a7, v229);
														v382 = ifd25853bdc49a619(cx, fp.wrapping_add(44032), v197, a2, a3, v380);
														ie240f68871c3129d(cx, fp.wrapping_add(44032), v197, a6, v381, v380, v382);
														if v198 {
															v401 = v380.wrapping_add(1u32);
															if v198 {
																if ((v401 < a4)) {
																	v380 = v401;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v385 = add_r(a7, v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v388 = mul_r(splat(4u32 as u32), v385);
										stg_u32_o((0u64.wrapping_add((v387 as u64)).wrapping_add((a6 as u64))) as *mut u8, v388, 1, v197, splat((1i64 as i32) as u32));
										icf39a6dbb1dff9f0(cx, fp.wrapping_add(45568), v197, a6, v385, (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v378 = bsl_r(v197, add_r(v229, splat(1u32 as u32)), v196);
								v44 = v378;
								break 'b5;
							} else {
								v44 = v196;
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

/// `consolidate_pscan_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38a4d42f7e0b6b40(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = i3b8c84495466f607(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `rl_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i38eb2617c2b822c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v11: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v30: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: u32;
	let mut v51: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23) = (0u32, v6, v11);
					'l6: loop {
						'b10: {
							v30 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v21).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
							if ((v30 == a1)) {
								v40 = orr_r(v22, v1);
								(v43, v44) = (v40, v21);
								break 'b10;
							} else {
								(v43, v44) = (v22, v23);
								break 'b10;
							}
						}
						v45 = bic_r(v1, v43);
						v46 = any(&v45);
						if v46 {
							v48 = v21.wrapping_add(1u32);
							if v46 {
								v51 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v48 < v51)) {
									(v21, v22, v23) = (v48, v43, v44);
									continue 'l6;
								} else {
									(v33, v34) = (v43, v44);
									break 'b7;
								}
							} else {
								(v33, v34) = (v43, v44);
								break 'b7;
							}
						} else {
							(v33, v34) = (v43, v44);
							break 'b7;
						}
					}
				} else {
					(v33, v34) = (v6, v11);
					break 'b7;
				}
			}
			v35 = bic_r(v1, v33);
			v36 = if any(&v35) { 4294967295u32 } else { v34 };
			v19 = v36;
			break 'b3;
		}
	}
	return v19;
}

/// `wv_xvalue`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3900501e898cbda2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v1: R<1>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v47: u32;
	let mut v52: u64;
	let mut v53: i64;
	let mut v78: i64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v72: u64;
	let mut v73: u32;
	let mut v81: u32;
	let mut v84: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v97: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u32;
	let mut v107: u32;
	let mut v108: i64;
	let mut v110: u32;
	let mut v117: u32;
	let mut v118: i32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v133: i32;
	let mut v130: i32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v151: i64;
	let mut v154: u32;
	let mut v157: u32;
	let mut v158: i64;
	'b3: {
		v1 = k;
		v24 = (((a0.wrapping_add(224u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (a2 & 255u32);
		v33 = (a2.wrapping_shr(16u32 as u32) & 255u32);
		if ((((a2.wrapping_shr(8u32 as u32) & 255u32)) == 253u32)) {
			v38 = 4u32.wrapping_add(v31);
			v40 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v47 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v40.wrapping_mul(a1).wrapping_add(v38))) as u64))) as u64)) as *const u32).read_unaligned();
			v52 = (((v24.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v47)) as u64))) as u64)) as *const u64).read_unaligned();
			v53 = (v52 as i64);
			v78 = v53;
			break 'b3;
		} else {
			'b6: {
				v55 = v26.wrapping_add(324u64);
				v56 = (((v55 as u64)) as *const u32).read_unaligned();
				v63 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v56.wrapping_mul(a1).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v64 = i2e09a30bfcaf8af5(cx, fp.wrapping_add(12288), v1, v28, v63, v31);
				v68 = (((v28.wrapping_add(((v64.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v69 = i38eb2617c2b822c3(cx, fp.wrapping_add(12288), v1, v30, v68);
				v72 = v28.wrapping_add(((v64.wrapping_add(12u32) as u64)));
				v73 = (((v72 as u64)) as *const u32).read_unaligned();
				if ((((v73.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v81 = if2984c72de460a80(cx, fp.wrapping_add(12288), v1, v30, a0.wrapping_add(200u64), v69);
					v84 = v81;
					break 'b6;
				} else {
					v84 = 4294967295u32;
					break 'b6;
				}
			}
			if ((v84 != 4294967295u32)) {
				v87 = a0.wrapping_add(200u64);
				v88 = (fp as u64).wrapping_add(17920);
				core::ptr::copy((v87 as u64) as *const u8, (v88 as u64) as *mut u8, 56);
				v90 = (((v88 as u64)) as *const u64).read_unaligned();
				v91 = (fp as u64).wrapping_add(17952);
				v92 = (((v91 as u64)) as *const u32).read_unaligned();
				v97 = (((v90.wrapping_add((((v92.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v98 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v1, a0, v97);
				v99 = 4u32.wrapping_add(v31);
				v100 = (((v55 as u64)) as *const u32).read_unaligned();
				v107 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v100.wrapping_mul(a1).wrapping_add(v99))) as u64))) as u64)) as *const u32).read_unaligned();
				v108 = ib5053ce2072de78e(cx, fp.wrapping_add(12288), v1, v98, v107, v33);
				v78 = v108;
				break 'b3;
			} else {
				'b13: {
					v110 = (((v55 as u64)) as *const u32).read_unaligned();
					v117 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v110.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v118 = (v117 as i32);
					v119 = (((v72 as u64)) as *const u32).read_unaligned();
					if ((((v119.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v124 = (((v72 as u64)) as *const u32).read_unaligned();
						if ((((v124.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							v130 = v118.wrapping_neg();
							v133 = v130;
							break 'b13;
						} else {
							v133 = v118;
							break 'b13;
						}
					} else {
						v133 = v118;
						break 'b13;
					}
				}
				'b18: {
					v134 = 4u32.wrapping_add(v31);
					v135 = (((v55 as u64)) as *const u32).read_unaligned();
					v142 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v135.wrapping_mul(a1).wrapping_add(v134))) as u64))) as u64)) as *const u32).read_unaligned();
					v143 = a0.wrapping_add(200u64);
					v144 = i6a0703213ff0e457(cx, fp.wrapping_add(12288), v1, v30, v143, v69);
					if ((((v142 & 2147483648u32)) != 0u32)) {
						if ((v144 != 4294967295u32)) {
							v151 = i593c16182eb71fb5(cx, fp.wrapping_add(12288), v1, a0, v143, v144, v142, v33);
							v78 = v151;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v154 = (((v72 as u64)) as *const u32).read_unaligned();
				v157 = i14fbb0d46f82e67f(cx, fp.wrapping_add(12288), v1, a0, a1, v69, ((v154.wrapping_shr(8u32 as u32) & 255u32)), v133);
				v158 = if27a1598cf9db5d5(cx, fp.wrapping_add(12288), v1, a0, v30, v69, v157, v142, v33);
				v78 = v158;
				break 'b3;
			}
		}
	}
	return v78;
}

/// `chains_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39037198aaa1e02c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: u64;
	let mut v65: u64;
	let mut v78: u32;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v117: R<1>;
	let mut v113: u32;
	let mut v115: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<1>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: u32;
	let mut v145: u32;
	v6 = k;
	v41 = 0u32;
	v42 = (((a3 as u64)) as *const u32).read_unaligned();
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (fp as u64).wrapping_add(7680);
	v48 = (fp as u64).wrapping_add(37376);
	ic086693179f2f1dc(cx, fp.wrapping_add(20480), v6, v47.wrapping_sub(v48));
	v51 = fla((fp as u64).wrapping_add(7680), 176);
	v52 = (l64(v51)[first(&v6) & 15] as u64);
	core::ptr::copy((v52 as u64) as *const u8, (v47 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v6, v55);
	v57 = bic_r(v6, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v42 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v47 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v57, v63);
				if ((v65 != 0u64)) {
					(((v65.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v65.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v44)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v42) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v92 = (v91 != 0u32);
							if v92 {
								'b19: {
									v102 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v103 = (v102 != 0u32);
									if v103 {
										v117 = splat(if v103 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v113 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v115 = bsl_r(v57, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
										v117 = v115;
										break 'b19;
									}
								}
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 1])), splat(if v92 { u32::MAX } else { 0 }));
								v106 = v119;
								break 'b18;
							} else {
								v106 = splat(if v92 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v107 = v106;
							v108 = and_r(v57, v107);
							v109 = any(&v108);
							if v109 {
								v124 = v85.wrapping_add((((160u32.wrapping_add(v42) as u64)).wrapping_mul(4u64)));
								v125 = (((v124 as u64)) as *const u32).read_unaligned();
								(((v124 as u64)) as *mut u32).write_unaligned(v125.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v130 = bic_r(v57, v107);
							if v109 {
								v134 = a2.wrapping_add(((v78.wrapping_mul(v46) as u64)));
								v135 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v47 as u64) as *const u8, (v135 as u64) as *mut u8, 176);
								v137 = id8e6cd37c12444da(cx, fp.wrapping_add(28672), v108, v135, v134);
								v140 = v137;
								break 'b25;
							} else {
								v140 = v41;
								break 'b25;
							}
						}
						v142 = (words1(bsl_r(v130, splat(0u32 as u32), splat(v140 as u32)))[first(&v57) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v57, v85, v142);
						if v58 {
							v145 = v78.wrapping_add(1u32);
							if v58 {
								if ((v145 < v44)) {
									v78 = v145;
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `merge_passes_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39a75eb41d0a554b(cx: Cx) {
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
	id3cb48769f2f94f7(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39ae2c9c65ee00fd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(40u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = ied1b0d6b6ba39404(cx, fp.wrapping_add(2560), v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i39d6aae5bdb6e912(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = i922f5364bad5fde4(cx, fp.wrapping_add(2048), v2, a0, add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `atoms_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a1006a7309882cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v33: u32;
	let mut v34: u32;
	let mut v37: i32;
	let mut v40: i32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: R<1>;
	let mut v51: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v68: R<1>;
	let mut v69: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v87: u32;
	let mut v80: bool;
	let mut v83: R<1>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v18 = (((a0 as u64)) as *const u64).read_unaligned();
	v20 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v24 = (((v18.wrapping_add(((v20.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	v28 = (((v18.wrapping_add(((v20.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
	v29 = v24.wrapping_add(v28);
	v33 = (((v18.wrapping_add(((v20.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = v20.wrapping_add(80u32);
	v37 = (((v34 & ((!7u32)))) as i32);
	v40 = (((v18.wrapping_add(((v34 as u64))) as u64)) as *const i32).read_unaligned();
	v43 = (v37.wrapping_add(v40.wrapping_mul((8i64 as i32))) as u32);
	v45 = (a2.wrapping_shr(32u64 as u32) as u32);
	v47 = (((a2 as u32)) & v33);
	(v49, v50, v51) = (v47, v8, v17);
	'l1: loop {
		'b4: {
			v53 = v43.wrapping_add(8u32.wrapping_mul(v49));
			v56 = (((v18.wrapping_add(((v53 as u64))) as u64)) as *const u32).read_unaligned();
			if ((v56 == 0u32)) {
				v59 = orr_r(v50, v3);
				(v68, v69) = (v59, 4294967295u32);
				break 'b4;
			} else {
				v61 = v56.wrapping_sub(1u32);
				v65 = (((v18.wrapping_add(((v53.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				if ((v65 == v45)) {
					if ((v61 >= v24)) {
						if ((v61 < v29)) {
							v80 = i6195ee3d2ff6955c(cx, fp.wrapping_add(4096), v3, a0, v61.wrapping_sub(v24), a1);
							if v80 {
								v83 = orr_r(v50, v3);
								(v68, v69) = (v83, v61);
								break 'b4;
							} else {
								(v68, v69) = (v50, v51);
								break 'b4;
							}
						} else {
							(v68, v69) = (v50, v51);
							break 'b4;
						}
					} else {
						(v68, v69) = (v50, v51);
						break 'b4;
					}
				} else {
					(v68, v69) = (v50, v51);
					break 'b4;
				}
			}
		}
		v70 = bic_r(v3, v68);
		v71 = any(&v70);
		if v71 {
			v87 = (v49.wrapping_add(1u32) & v33);
			if v71 {
				(v49, v50, v51) = (v87, v68, v69);
				continue 'l1;
			} else {
				return v69;
			}
		} else {
			return v69;
		}
	}
}

/// `sk_decode_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3a16bd292d586933(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> R<1> {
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
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: R<1>;
	let mut v398: bool;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: bool;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v351: u64;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v409: u64;
	let mut v430: R<1>;
	let mut v431: u64;
	let mut v432: R<2>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v275: R<2>;
	let mut v276: u64;
	let mut v279: R<2>;
	let mut v282: u64;
	let mut v285: R<2>;
	let mut v286: u64;
	let mut v371: R<1>;
	let mut v372: u64;
	let mut v412: u32;
	let mut v435: bool;
	let mut v373: bool;
	let mut v414: u64;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v445: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v292: u64;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v422: u32;
	let mut v448: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v439: R<1>;
	let mut v440: bool;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: i64;
	let mut v385: u64;
	let mut v387: R<1>;
	let mut v388: bool;
	let mut v455: R<1>;
	let mut v458: R<1>;
	let mut v391: u64;
	let mut v461: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v466: bool;
	let mut v468: u64;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v478: u64;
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
													v337 = v334;
													v338 = ge64s(v337, splat64((0i64 as i64) as u64));
													v343 = ceq_r(and_r(v338, lt64(v337, splat64(4294967296u64 as u64))), R([vdupq_n_u32(0); 1]));
													v344 = and_r(v329, v343);
													v345 = bsl_r(v344, splat(if false { u32::MAX } else { 0 }), v318);
													v346 = orr_r(v319, v344);
													v347 = bic_r(v329, v346);
													v348 = any(&v347);
													if v348 {
														v351 = v317.wrapping_add(1u64);
														(v316, v317, v318, v319) = (v347, v351, v345, v346);
														continue 'l60;
													} else {
														(v322, v323) = (v346, v345);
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
											v354 = lt64(splat64(1024u64 as u64), v96);
											v355 = v354;
											v356 = bic_r(v324, v355);
											v357 = cne_r(ld_u8(((fp as u64).wrapping_add(1296)) as *const u8, iota(0), 24), R([vdupq_n_u32(0); 1]));
											v360 = orr_r(v354, ceq_r(v357, R([vdupq_n_u32(0); 1])));
											v361 = and_r(v324, v360);
											v362 = bsl_r(v361, splat(if false { u32::MAX } else { 0 }), v323);
											v363 = orr_r(v322, v361);
											v364 = bic_r(v324, v363);
											v365 = any(&v364);
											if v365 {
												ia55b6633c41b03d4(cx, fp.wrapping_add(4608), v364, a0);
												(v371, v372) = (v364, 0u64);
												'l98: loop {
													v373 = any(&v371);
													if v373 {
														v376 = lt64(splat64(v372 as u64), v96);
														v377 = and_r(v371, v376);
														v378 = any(&v377);
														if v378 {
															v381 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v377, v308);
															v382 = v381;
															v383 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v377, v308);
															v384 = (l64(v382)[first(&v377) & 15] as i64);
															v385 = (l64(v383)[first(&v377) & 15] as u64);
															ie9702f4178e61770(cx, fp.wrapping_add(4608), v377, a0, v384, v385);
															v387 = bic_r(v377, v363);
															v388 = any(&v387);
															if v388 {
																v391 = v372.wrapping_add(1u64);
																(v371, v372) = (v387, v391);
																continue 'l98;
															} else {
																(v312, v313) = (v362, v363);
																break 'b61;
															}
														} else {
															(v312, v313) = (v362, v363);
															break 'b61;
														}
													} else {
														(v312, v313) = (v362, v363);
														break 'b61;
													}
												}
											} else {
												(v312, v313) = (v362, v363);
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
									v395 = ceq_r(v55, splat(3u32 as u32));
									v396 = and_r(v304, v395);
									v397 = bic_r(v304, v395);
									v398 = any(&v396);
									if v398 {
										'b96: {
											if ((!a4)) {
												v409 = (a0 as u64);
												if v398 {
													v412 = 0u32;
													'l99: loop {
														v414 = ((v409 as u64)).wrapping_add(51536u64);
														(((v414.wrapping_add((((v412 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v398 {
															v422 = v412.wrapping_add(1u32);
															if v398 {
																if ((v422 < 8192u32)) {
																	v412 = v422;
																	continue 'l99;
																} else {
																	(v430, v431, v432, v433, v434) = (v396, 0u64, splat64(0u64 as u64), v312, v313);
																	break 'b96;
																}
															} else {
																(v430, v431, v432, v433, v434) = (v396, 0u64, splat64(0u64 as u64), v312, v313);
																break 'b96;
															}
														} else {
															(v430, v431, v432, v433, v434) = (v396, 0u64, splat64(0u64 as u64), v312, v313);
															break 'b96;
														}
													}
												} else {
													(v430, v431, v432, v433, v434) = (v396, 0u64, splat64(0u64 as u64), v312, v313);
													break 'b96;
												}
											} else {
												(v430, v431, v432, v433, v434) = (v396, 0u64, splat64(0u64 as u64), v312, v313);
												break 'b96;
											}
										}
										'l96: loop {
											'b110: {
												v435 = any(&v430);
												if v435 {
													v443 = lt64(splat64(v431 as u64), v96);
													v444 = and_r(v430, v443);
													v445 = any(&v444);
													if v445 {
														'b123: {
															v448 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v444, v37);
															v450 = bsl_w(v444, add64(v432, v448), v432);
															v451 = (v431 > 0u64);
															if v451 {
																v455 = bsl_r(v444, eq64(v448, splat64(0u64 as u64)), splat(if v451 { u32::MAX } else { 0 }));
																v458 = v455;
																break 'b123;
															} else {
																v458 = splat(if v451 { u32::MAX } else { 0 });
																break 'b123;
															}
														}
														'b126: {
															v461 = orr_r(v458, ge64(v450, splat64(8192u64 as u64)));
															v462 = and_r(v444, v461);
															v463 = bsl_r(v462, splat(if false { u32::MAX } else { 0 }), v433);
															v464 = orr_r(v434, v462);
															v465 = bic_r(v444, v464);
															v466 = any(&v465);
															if v466 {
																v468 = a0.wrapping_add(51536u64);
																v471 = add64(splat64(v468 as u64), mul64(v450, splat64(4u64 as u64)));
																v472 = i2ba80b0c0ddb15ea(cx, fp.wrapping_add(4608), v465, v37);
																sta_u32(v471, v465, (lo::<1, 2>(v472)));
																break 'b126;
															} else {
																break 'b126;
															}
														}
														if v466 {
															v478 = v431.wrapping_add(1u64);
															(v430, v431, v432, v433, v434) = (v465, v478, v450, v463, v464);
															continue 'l96;
														} else {
															(v437, v438) = (v464, v463);
															break 'b110;
														}
													} else {
														(v437, v438) = (v434, v433);
														break 'b110;
													}
												} else {
													(v437, v438) = (v434, v433);
													break 'b110;
												}
											}
											v439 = bic_r(v396, v437);
											v440 = any(&v439);
											if v440 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v404, v405) = (v438, v437);
												break 'b89;
											} else {
												(v404, v405) = (v438, v437);
												break 'b89;
											}
										}
									} else {
										(v404, v405) = (v312, v313);
										break 'b89;
									}
								}
								v406 = bsl_r(v397, splat(if false { u32::MAX } else { 0 }), v404);
								v407 = orr_r(v405, v397);
								(v180, v181) = (v407, v406);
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

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3ac9682f227bf7b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<1>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 15] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = ic0019b3334e21890(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
				v12 = fla((fp as u64).wrapping_add(6400), 80);
				if v9 {
					v18 = (fp as u64).wrapping_add(6400);
					v19 = (fp as u64).wrapping_add(18432);
					icc402c2985a8e6cf(cx, fp.wrapping_add(9728), v0, a0, v11, v18.wrapping_sub(v19));
					break 'b6;
				} else {
					v23 = (fp as u64).wrapping_add(6400);
					v24 = (fp as u64).wrapping_add(18432);
					i93a0aee9a71cb20b(cx, fp.wrapping_add(9728), v0, v5, v11, v23.wrapping_sub(v24));
					break 'b6;
				}
			}
			v28 = i48914bcf376cec16(cx, fp.wrapping_add(9728), v0, v12, a2, a3);
			v16 = v28;
			break 'b5;
		} else {
			v14 = i13f4098c0e7fe519(cx, fp.wrapping_add(0), v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `merge_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b22ad816fcc4f7b(cx: Cx) {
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
	if10105f1a903e02f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b2f0d61074fb132(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v35: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 15] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 15] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i2bbfd1140d65d528(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v29 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = i1b3d88c1feae8145(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `probe_none`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b611f36f0ac92ab(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) {
	let mut v2: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	v2 = k;
	v30 = fla((fp as u64).wrapping_add(5888), 368);
	cpy(at((fp as u64).wrapping_add(5888), iota(0), 368), l64(a0), &v2, 176);
	v32 = fla((fp as u64).wrapping_add(17920), 368);
	v33 = add64(splat64(a2 as u64), v32);
	v34 = add64(v33, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(0u64), iota(0), 368), at((fp as u64).wrapping_add(5888).wrapping_add(0u64), iota(0), 368), &v2, 176);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64((0i64 as i64) as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u64(v2, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(296u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(300u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(304u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(308u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, splat(4294967295u32 as u32), |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(312u64)).wrapping_add(j as u64 * 368)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(17920).wrapping_add((a2 as u64)).wrapping_add(316u64)).wrapping_add(j as u64 * 368)) as *mut u8);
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

/// `state_live`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b6a71cf05bcb05c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v9: u64;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v5 = i26f021085be8040f(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			v9 = (fp as u64).wrapping_add(18432);
			i5276a6ec48bf910f(cx, fp.wrapping_add(9728), v0, a0, v5, v8.wrapping_sub(v9));
			v12 = fla((fp as u64).wrapping_add(6400), 80);
			v13 = (l64(v12)[first(&v0) & 15] as u64);
			core::ptr::copy((v13 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v15 = if09e793032b49e3d(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v18 = v15;
			break 'b3;
		} else {
			v18 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v18;
}

/// `one_level`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b749383e63136f7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v14: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: u64;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v71: bool;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v66: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v103: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v96: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v161: R<1>;
	let mut v167: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v180: R<2>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v186: bool;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v188: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v217: R<1>;
	let mut v220: R<1>;
	let mut v221: R<2>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v234: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v231: R<1>;
	v3 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a0.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
	v28 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v30 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v31 = v30.wrapping_sub(1u32);
	v33 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), a2));
	v36 = ldg_u32_o((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v3, v33), 1);
	v37 = add_r(a2, splat(1u32 as u32));
	v38 = idf2d98631ff72a4c(cx, fp.wrapping_add(35840), v3, v19, v31);
	(v40, v41) = (v3, a2);
	'l1: loop {
		'b6: {
			v42 = any(&v40);
			if v42 {
				'b7: {
					v44 = cgt_r(v41, splat(0u32 as u32));
					v45 = v44;
					v46 = and_r(v40, v45);
					v47 = any(&v46);
					if v47 {
						v52 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), sub_r(v41, splat(1u32 as u32))));
						v55 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v46, v52), 1);
						v56 = ifc0db1b73941bf31(cx, fp.wrapping_add(35840), v46, a0, splat64(v38 as u64), splat(v31 as u32), v55, v36);
						v57 = bsl_r(v46, v56, v44);
						v60 = v57;
						break 'b7;
					} else {
						v60 = v44;
						break 'b7;
					}
				}
				v61 = v60;
				v62 = and_r(v40, v61);
				v63 = any(&v62);
				if v63 {
					v66 = bsl_r(v62, sub_r(v41, splat(1u32 as u32)), v41);
					(v40, v41) = (v62, v66);
					continue 'l1;
				} else {
					(v69, v70) = (v3, v37);
					break 'b6;
				}
			} else {
				(v69, v70) = (v3, v37);
				break 'b6;
			}
		}
		'l6: loop {
			'b14: {
				v71 = any(&v69);
				if v71 {
					'b15: {
						v74 = (((v20.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v75 = clt_r(v70, splat(v74 as u32));
						v76 = v75;
						v77 = and_r(v69, v76);
						v78 = any(&v77);
						if v78 {
							v82 = add_r(splat(v22 as u32), mul_r(splat(4u32 as u32), v70));
							v85 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v77, v82), 1);
							v86 = ifc0db1b73941bf31(cx, fp.wrapping_add(35840), v77, a0, splat64(v38 as u64), splat(v31 as u32), v85, v36);
							v87 = bsl_r(v77, v86, v75);
							v90 = v87;
							break 'b15;
						} else {
							v90 = v75;
							break 'b15;
						}
					}
					v91 = v90;
					v92 = and_r(v69, v91);
					v93 = any(&v92);
					if v93 {
						v96 = bsl_r(v92, add_r(v70, splat(1u32 as u32)), v70);
						(v69, v70) = (v92, v96);
						continue 'l6;
					} else {
						(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
						break 'b14;
					}
				} else {
					(v99, v100, v101, v102) = (v3, v41, splat(if v14 { u32::MAX } else { 0 }), v7);
					break 'b14;
				}
			}
			'l14: loop {
				'b22: {
					v103 = any(&v99);
					if v103 {
						v111 = clt_r(v100, v70);
						v112 = and_r(v99, v111);
						v113 = any(&v112);
						if v113 {
							v116 = cne_r(v100, a2);
							v117 = v116;
							v118 = and_r(v112, v117);
							v120 = add_r(splat(v24 as u32), mul_r(splat(4u32 as u32), v100));
							v123 = ld_u32(base_on(&v118, 0u64.wrapping_add((v20 as u64))), ix_on(v118, v120), 1);
							v126 = and_r(v116, ceq_r(v123, splat(1u32 as u32)));
							v127 = and_r(v112, v126);
							v128 = bsl_r(v127, splat(if false { u32::MAX } else { 0 }), v101);
							v129 = orr_r(v102, v127);
							v130 = bic_r(v112, v129);
							v131 = any(&v130);
							if v131 {
								v134 = add_r(v100, splat(1u32 as u32));
								(v99, v100, v101, v102) = (v130, v134, v128, v129);
								continue 'l14;
							} else {
								(v105, v106) = (v129, v128);
								break 'b22;
							}
						} else {
							(v105, v106) = (v102, v101);
							break 'b22;
						}
					} else {
						(v105, v106) = (v102, v101);
						break 'b22;
					}
				}
				'b28: {
					v107 = bic_r(v3, v105);
					v108 = any(&v107);
					if v108 {
						v137 = fla((fp as u64).wrapping_add(10496), 368);
						v138 = (fp as u64).wrapping_add(42752);
						v139 = (fp as u64).wrapping_add(96256);
						i3ca1345d6d0bad49(cx, fp.wrapping_add(78336), v107, a0, v26, v138.wrapping_sub(v139));
						v142 = fla((fp as u64).wrapping_add(43056), 368);
						stj_u32(v107, splat(v31 as u32), |j| (((fp as u64).wrapping_add(43056)).wrapping_add(j as u64 * 368)) as *mut u8);
						v144 = fla((fp as u64).wrapping_add(42928), 368);
						stj_u64(v107, splat64(v28 as u64), |j| (((fp as u64).wrapping_add(42928)).wrapping_add(j as u64 * 368)) as *mut u8);
						v146 = fla((fp as u64).wrapping_add(43048), 368);
						stj_u32(v107, v36, |j| (((fp as u64).wrapping_add(43048)).wrapping_add(j as u64 * 368)) as *mut u8);
						v148 = fla((fp as u64).wrapping_add(43032), 368);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(43032)).wrapping_add(j as u64 * 368)) as *mut u8);
						v150 = fla((fp as u64).wrapping_add(43040), 368);
						stj_u64(v107, splat64(v38 as u64), |j| (((fp as u64).wrapping_add(43040)).wrapping_add(j as u64 * 368)) as *mut u8);
						v152 = fla((fp as u64).wrapping_add(42752), 368);
						v153 = fla((fp as u64).wrapping_add(66560), 4);
						v155 = fla((fp as u64).wrapping_add(22272), 4);
						cpyb((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(42752), &v107, 368);
						v158 = i6762f5695dc5b91b(cx, fp.wrapping_add(35840), v107, v137);
						(v163, v164, v165, v166) = (v107, v158, v105, v106);
						'l27: loop {
							'b33: {
								v167 = any(&v163);
								if v167 {
									v175 = cne_r(v164, splat(4294967295u32 as u32));
									v176 = and_r(v163, v175);
									v177 = any(&v176);
									if v177 {
										v180 = i93d4b83cbc554c13(cx, fp.wrapping_add(35840), v176, a0, v26, v164, v31);
										(v183, v184, v185) = (v176, v41, splat(if false { u32::MAX } else { 0 }));
										'l34: loop {
											'b39: {
												v186 = any(&v183);
												if v186 {
													v198 = clt_r(v184, v70);
													v201 = and_r(v198, ceq_r(v185, R([vdupq_n_u32(0); 1])));
													v202 = and_r(v183, v201);
													v203 = any(&v202);
													if v203 {
														'b44: {
															v206 = mul_r(splat(4u32 as u32), v184);
															v207 = add_r(splat(v24 as u32), v206);
															v210 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v202, v207), 1);
															v211 = cne_r(v210, splat(1u32 as u32));
															v212 = v211;
															v213 = and_r(v202, v212);
															v214 = any(&v213);
															if v214 {
																v217 = add_r(splat(v22 as u32), v206);
																v220 = ld_u32((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v213, v217), 1);
																v221 = i1ae97f9ab6068a2b(cx, fp.wrapping_add(35840), v213, a0, v220, v31);
																v223 = bsl_r(v213, eq64(v221, v180), v211);
																v226 = v223;
																break 'b44;
															} else {
																v226 = v211;
																break 'b44;
															}
														}
														v227 = bsl_r(v202, v226, v185);
														v228 = bic_r(v202, v165);
														v229 = any(&v228);
														if v229 {
															v231 = add_r(v184, splat(1u32 as u32));
															(v183, v184, v185) = (v228, v231, v227);
															continue 'l34;
														} else {
															v188 = v227;
															break 'b39;
														}
													} else {
														v188 = v185;
														break 'b39;
													}
												} else {
													v188 = v185;
													break 'b39;
												}
											}
											v189 = bic_r(v176, v165);
											v191 = ceq_r(v188, R([vdupq_n_u32(0); 1]));
											v192 = and_r(v189, v191);
											v193 = bsl_r(v192, splat(if false { u32::MAX } else { 0 }), v166);
											v194 = orr_r(v165, v192);
											v195 = bic_r(v176, v194);
											v196 = any(&v195);
											if v196 {
												v234 = i6762f5695dc5b91b(cx, fp.wrapping_add(35840), v195, v137);
												(v163, v164, v165, v166) = (v195, v234, v194, v193);
												continue 'l27;
											} else {
												(v169, v170) = (v194, v193);
												break 'b33;
											}
										}
									} else {
										(v169, v170) = (v165, v166);
										break 'b33;
									}
								} else {
									(v169, v170) = (v165, v166);
									break 'b33;
								}
							}
							v171 = bic_r(v107, v169);
							v172 = bsl_r(v171, splat(if true { u32::MAX } else { 0 }), v170);
							v161 = v172;
							break 'b28;
						}
					} else {
						v161 = v106;
						break 'b28;
					}
				}
				return v161;
			}
		}
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b7c4ec97c48ba47(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: u32;
	let mut v87: u32;
	let mut v91: u64;
	let mut v94: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v112: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v117: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: u32;
	let mut v139: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: bool;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v166: u32;
	let mut v167: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u32;
	let mut v180: u64;
	let mut v181: u64;
	let mut v182: u32;
	let mut v363: u32;
	let mut v364: u64;
	let mut v366: u32;
	let mut v368: u32;
	let mut v369: u32;
	let mut v371: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v376: u32;
	let mut v377: u64;
	let mut v379: u64;
	let mut v381: u32;
	let mut v382: bool;
	let mut v386: u32;
	let mut v387: bool;
	let mut v390: bool;
	let mut v193: u64;
	let mut v194: u32;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v394: u32;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v208: u32;
	let mut v210: u32;
	let mut v216: u32;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v233: bool;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v239: u32;
	let mut v240: u64;
	let mut v242: u32;
	let mut v243: bool;
	let mut v288: u32;
	let mut v247: u32;
	let mut v249: u32;
	let mut v253: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v309: R<1>;
	let mut v258: u32;
	let mut v261: u32;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v263: u32;
	let mut v266: u64;
	let mut v267: u32;
	let mut v314: u64;
	let mut v315: u32;
	let mut v270: R<1>;
	let mut v273: R<1>;
	let mut v319: u64;
	let mut v320: u32;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v333: u64;
	let mut v330: R<1>;
	let mut v340: R<1>;
	let mut v343: R<1>;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v331: bool;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v347: u32;
	let mut v352: R<1>;
	let mut v357: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(40960);
	ic086693179f2f1dc(cx, fp.wrapping_add(24064), v19, v76.wrapping_sub(v77));
	v80 = fla((fp as u64).wrapping_add(7936), 176);
	v81 = (l64(v80)[first(&v19) & 15] as u64);
	core::ptr::copy((v81 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v83 = if762121b01fc084b(cx, fp.wrapping_add(24064), v19, a27);
	if ((v83 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v87 = id2ad57e00e046617(cx, fp.wrapping_add(24064), v19, v83);
			v91 = a1.wrapping_add((((v83.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v94 = a2.wrapping_add(((v83.wrapping_mul(v74) as u64)));
			v100 = ((v83.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v101 = a4.wrapping_add(v100);
			v102 = a5.wrapping_add(v100);
			v103 = v102.wrapping_add(360u64);
			v104 = (((v103 as u64)) as *const u32).read_unaligned();
			v105 = (v104 != 0u32);
			if v105 {
				v112 = v105;
				break 'b5;
			} else {
				v109 = (((v102.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v110 = (v109 != 0u32);
				v112 = v110;
				break 'b5;
			}
		}
		if v112 {
			return ;
		} else {
			v117 = add_r(splat(a27.wrapping_sub(v87).wrapping_mul(16u32) as u32), a28);
			v122 = (((v101.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v124 = cge_r(v117, splat(v122 as u32));
			v125 = and_r(v19, v124);
			v126 = bic_r(v19, v125);
			v127 = any(&v126);
			if v127 {
				v130 = cne_r(v117, splat(0u32 as u32));
				v131 = and_r(v126, v130);
				v132 = orr_r(v125, v131);
				v133 = bic_r(v126, v132);
				v134 = any(&v133);
				if v134 {
					'b20: {
						'b19: {
							'b14: {
								v138 = (((v94.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v139 = (((v94 as u64)) as *const u32).read_unaligned();
								if ((v139 == 4u32)) {
									break 'b14;
								} else {
									if ((v139 == 3u32)) {
										break 'b14;
									} else {
										break 'b19;
									}
								}
							}
							v147 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v148 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v133, v76, v147);
							v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v154 = i26bf367cc1e72c2e(cx, fp.wrapping_add(24064), v133, v102, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v150)) as u64)));
							if ((!v154)) {
								break 'b20;
							} else {
								if v134 {
									v166 = (((v91.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v167 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v133, v76, v166);
									(((v167.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
									if ((v139 == 3u32)) {
										break 'b20;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						}
						if v134 {
							v176 = (((v91.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v177 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v133, v76, v176);
							v179 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v180 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v133, v76, v179);
							v181 = v180.wrapping_add(352u64);
							v182 = (((v181 as u64)) as *const u32).read_unaligned();
							if ((v182 == 0u32)) {
								break 'b20;
							} else {
								v187 = v180.wrapping_add(356u64);
								v188 = (((v187 as u64)) as *const u32).read_unaligned();
								if ((v188 != 0u32)) {
									break 'b20;
								} else {
									if v134 {
										v193 = v180.wrapping_add(324u64);
										v194 = (((v193 as u64)) as *const u32).read_unaligned();
										if ((v194 != 0u32)) {
											(((v187 as u64)) as *mut u32).write_unaligned(1u32);
											break 'b20;
										} else {
											if v134 {
												'b47: {
													if v134 {
														(v203, v204, v205, v206) = (v133, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														'l46: loop {
															'b52: {
																v208 = v138.wrapping_mul(8u32).wrapping_add(v204);
																v210 = (((base_on(&v203, (v177.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v216 = (((base_on(&v203, (v177.wrapping_add(((v210.wrapping_add(128u32.wrapping_mul(v208)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((!((v216 != 0u32)))) {
																	(v227, v228) = (v205, v206);
																	break 'b52;
																} else {
																	v233 = any(&v203);
																	if v233 {
																		'b67: {
																			v239 = (((v91.wrapping_add((((2u32.wrapping_add(v204) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v240 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v203, v76, v239);
																			v242 = (((v240.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																			v243 = (v242 == 810440018u32);
																			if v243 {
																				v247 = (((v240.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																				v249 = (((v240.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																				if ((v247 < v249)) {
																					v253 = v247;
																					break 'b67;
																				} else {
																					v253 = v249;
																					break 'b67;
																				}
																			} else {
																				v253 = 0u32;
																				break 'b67;
																			}
																		}
																		'b75: {
																			if v243 {
																				v258 = (((v240.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																				v261 = v258;
																				break 'b75;
																			} else {
																				v261 = 0u32;
																				break 'b75;
																			}
																		}
																		'b82: {
																			v263 = 384u32.wrapping_add(8u32.wrapping_mul(v204));
																			v266 = v180.wrapping_add(((v263.wrapping_add(4u32) as u64)));
																			v267 = (((v266 as u64)) as *const u32).read_unaligned();
																			if ((v261 > 0u32)) {
																				v270 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v205);
																				v273 = v270;
																				break 'b82;
																			} else {
																				v273 = v205;
																				break 'b82;
																			}
																		}
																		'b91: {
																			if ((v253 > v267)) {
																				v276 = bsl_r(v203, splat(if true { u32::MAX } else { 0 }), v206);
																				v279 = v276;
																				break 'b91;
																			} else {
																				v279 = v206;
																				break 'b91;
																			}
																		}
																		if ((v139 == 2u32)) {
																			(((v180.wrapping_add(((v263 as u64))) as u64)) as *mut u32).write_unaligned(v267);
																			(((v266 as u64)) as *mut u32).write_unaligned(v253);
																			(v227, v228) = (v273, v279);
																			break 'b52;
																		} else {
																			(v227, v228) = (v273, v279);
																			break 'b52;
																		}
																	} else {
																		(v227, v228) = (v205, v206);
																		break 'b52;
																	}
																}
															}
															v229 = bic_r(v203, v132);
															v230 = any(&v229);
															if v230 {
																v288 = v204.wrapping_add(1u32);
																if v230 {
																	if ((v288 < 8u32)) {
																		(v203, v204, v205, v206) = (v229, v288, v227, v228);
																		continue 'l46;
																	} else {
																		(v220, v221) = (v227, v228);
																		break 'b47;
																	}
																} else {
																	(v220, v221) = (v227, v228);
																	break 'b47;
																}
															} else {
																(v220, v221) = (v227, v228);
																break 'b47;
															}
														}
													} else {
														(v220, v221) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														break 'b47;
													}
												}
												v222 = bic_r(v133, v132);
												v223 = any(&v222);
												if v223 {
													if ((v139 == 2u32)) {
														break 'b20;
													} else {
														if v223 {
															'b74: {
																v301 = v220;
																v302 = and_r(v222, v301);
																v303 = any(&v302);
																if v303 {
																	(((v187 as u64)) as *mut u32).write_unaligned(2u32);
																	v309 = v302;
																	break 'b74;
																} else {
																	v309 = v50;
																	break 'b74;
																}
															}
															v310 = bic_r(v222, v309);
															v311 = bic_r(v310, v132);
															v312 = any(&v311);
															if v312 {
																'b89: {
																	v314 = v180.wrapping_add(364u64);
																	v315 = (((v314 as u64)) as *const u32).read_unaligned();
																	if ((v315 == 1u32)) {
																		v319 = v180.wrapping_add(372u64);
																		v320 = (((v319 as u64)) as *const u32).read_unaligned();
																		(((v319 as u64)) as *mut u32).write_unaligned(0u32);
																		if ((v320 != 0u32)) {
																			v333 = v180.wrapping_add(368u64);
																			(((v333 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v320));
																			v330 = v311;
																			break 'b89;
																		} else {
																			(((v314 as u64)) as *mut u32).write_unaligned(2u32);
																			v330 = v311;
																			break 'b89;
																		}
																	} else {
																		'b90: {
																			(((v314 as u64)) as *mut u32).write_unaligned(0u32);
																			v326 = ceq_r(v221, R([vdupq_n_u32(0); 1]));
																			v327 = and_r(v311, v326);
																			v328 = any(&v327);
																			if v328 {
																				(((v187 as u64)) as *mut u32).write_unaligned(1u32);
																				v340 = orr_r(v309, v327);
																				v343 = v340;
																				break 'b90;
																			} else {
																				v343 = v309;
																				break 'b90;
																			}
																		}
																		v344 = bic_r(v311, v343);
																		v345 = bic_r(v344, v132);
																		v330 = v345;
																		break 'b89;
																	}
																}
																v331 = any(&v330);
																if v331 {
																	v347 = (((v181 as u64)) as *const u32).read_unaligned();
																	if ((v347 >= 1024u32)) {
																		(((v187 as u64)) as *mut u32).write_unaligned(1u32);
																		{ let a = [(v193 as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v330); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																		(((v103 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																		break 'b20;
																	} else {
																		if v331 {
																			v357 = (((v181 as u64)) as *const u32).read_unaligned();
																			(((v181 as u64)) as *mut u32).write_unaligned(v357.wrapping_add(1u32));
																			break 'b20;
																		} else {
																			break 'b20;
																		}
																	}
																} else {
																	break 'b20;
																}
															} else {
																break 'b20;
															}
														} else {
															break 'b20;
														}
													}
												} else {
													break 'b20;
												}
											} else {
												break 'b20;
											}
										}
									} else {
										break 'b20;
									}
								}
							}
						} else {
							break 'b20;
						}
					}
					v143 = bic_r(v133, v132);
					v144 = any(&v143);
					if v144 {
						v363 = (((v91.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v364 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v143, v76, v363);
						v366 = (((v94.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v368 = 320u32.wrapping_add(4u32.wrapping_mul(v366));
						v369 = v368.wrapping_add(4u32);
						v371 = (((v102.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						if ((v369 <= v371)) {
							'b39: {
								v376 = (((v91.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v377 = icf4e1a1928d3c175(cx, fp.wrapping_add(24064), v143, v76, v376);
								v379 = v377.wrapping_add(((v368 as u64)));
								v381 = (((v364.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v382 = (v381 != 0u32);
								if v382 {
									v386 = (((v364.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									v387 = (v386 == 0u32);
									v390 = v387;
									break 'b39;
								} else {
									v390 = v382;
									break 'b39;
								}
							}
							v391 = splat(if v390 { u32::MAX } else { 0 });
							v392 = bic_r(v143, v391);
							v394 = (words1(bsl_r(v392, splat(0u32 as u32), splat(1u32 as u32)))[first(&v143) & 15] as u32);
							(((v379 as u64)) as *mut u32).write_unaligned(v394);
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
	}
}

/// `consolidate_pscan_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3b8c84495466f607(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v34: u32;
	'b3: {
		v2 = k;
		v10 = (fp as u64).wrapping_add(14336);
		v11 = (fp as u64).wrapping_add(46080);
		i4d5034dab9246b1a(cx, fp.wrapping_add(26112), v2, a0, a1, a2, true, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i46e847efe76c9464(cx, fp.wrapping_add(26112), v2, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = icf4e1a1928d3c175(cx, fp.wrapping_add(26112), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v34 = 0u32;
			break 'b3;
		} else {
			v34 = 1u32;
			break 'b3;
		}
	}
	return v34;
}

