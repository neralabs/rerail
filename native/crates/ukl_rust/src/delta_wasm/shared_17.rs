//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31b508799c8503e8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v141: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v75: R<2>;
	let mut v149: R<2>;
	let mut v191: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v151: u32;
	let mut v156: u64;
	let mut v157: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v95: R<2>;
	let mut v152: R<4>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v170: u32;
	let mut v213: R<2>;
	let mut v103: R<2>;
	let mut v138: R<2>;
	let mut v219: R<4>;
	let mut v223: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v105: R<2>;
	let mut v106: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v232: bool;
	let mut v303: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v301: u32;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v226: R<2>;
	let mut v130: u32;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v249: R<2>;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v255: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v372: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v257: R<2>;
	let mut v292: R<2>;
	let mut v374: u32;
	let mut v379: R<2>;
	let mut v381: u64;
	let mut v382: R<2>;
	let mut v320: R<2>;
	let mut v259: R<2>;
	let mut v260: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: u64;
	let mut v271: R<2>;
	let mut v375: R<2>;
	let mut v376: R<4>;
	let mut v324: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v395: u32;
	let mut v326: R<2>;
	let mut v361: u32;
	let mut v284: u32;
	let mut v328: R<2>;
	let mut v329: u32;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v339: u64;
	let mut v340: R<2>;
	let mut v330: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v353: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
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
									i8d73ea994e7f7733(cx, fp.wrapping_add(44032), v40, a0, a1, a2, a3, a5);
									v64 = fla((fp as u64).wrapping_add(62976), 368);
									cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(62976), &v40, 368);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(62976), &v40, 368);
									v67 = ica92409c4946d437(cx, fp.wrapping_add(44032), v40, v61);
									(v70, v71, v72) = (v40, v67, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v73 = any(&v70);
											if v73 {
												v81 = cne_r(v71, splat(4294967295u32 as u32));
												v82 = and_r(v70, v81);
												v83 = any(&v82);
												if v83 {
													'b45: {
														v86 = ia927a32df60a1d7d(cx, fp.wrapping_add(44032), v82, a0, a1, v71, a2, a3, a5);
														v87 = v86;
														v88 = and_r(v82, v87);
														v89 = any(&v88);
														if v89 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v89 {
																			if ((0u32 < a4)) {
																				(v105, v106) = (v88, 0u32);
																				'l69: loop {
																					v107 = add_r(a7, v72);
																					v108 = ia4308b50906eeef5(cx, fp.wrapping_add(44032), v105, a0, splat(a1 as u32), v71, splat(v106 as u32));
																					id97c77068fe33fd1(cx, fp.wrapping_add(44032), v105, a6, v107, v106, v108);
																					v110 = bic_r(v105, v29);
																					v111 = any(&v110);
																					if v111 {
																						v130 = v106.wrapping_add(1u32);
																						if v111 {
																							if ((v130 < a4)) {
																								(v105, v106) = (v110, v130);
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
																	v113 = bic_r(v88, v29);
																	v114 = add_r(a7, v72);
																	v116 = (((base_on(&v113, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v117 = mul_r(splat(4u32 as u32), v114);
																	{ let i = words2(v117); stj_u32(v113, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v116 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i9da2114bf5e6a5fc(cx, fp.wrapping_add(45568), v113, a6, v114, (-1i64 as i32));
																	v101 = v113;
																	break 'b54;
																} else {
																	v101 = v88;
																	break 'b54;
																}
															}
															v103 = bsl_r(v101, add_r(v72, splat(1u32 as u32)), v72);
															v95 = v103;
															break 'b45;
														} else {
															v95 = v72;
															break 'b45;
														}
													}
													v96 = bic_r(v82, v29);
													v97 = any(&v96);
													if v97 {
														v138 = ica92409c4946d437(cx, fp.wrapping_add(44032), v96, v61);
														(v70, v71, v72) = (v96, v138, v95);
														continue 'l18;
													} else {
														v75 = v95;
														break 'b31;
													}
												} else {
													v75 = v72;
													break 'b31;
												}
											} else {
												v75 = v72;
												break 'b31;
											}
										}
										v76 = bic_r(v40, v29);
										v77 = bsl_r(v76, v75, splat(0u32 as u32));
										v78 = orr_r(v29, v76);
										(v49, v50) = (v78, v77);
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
				v141 = (a1 == 4294967295u32);
				if v141 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v151 = 0u32;
										'l39: loop {
											v152 = iedd7398fd8dc28ae(cx, fp.wrapping_add(44032), v51, a2, a3, v151);
											id97c77068fe33fd1(cx, fp.wrapping_add(44032), v51, a6, a7, v151, v152);
											if v52 {
												v170 = v151.wrapping_add(1u32);
												if v52 {
													if ((v170 < a4)) {
														v151 = v170;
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
							v156 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v157 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v156 as u64)).wrapping_add((a6 as u64))) as *mut u8, v157, 1, v51, splat((1i64 as i32) as u32));
							i9da2114bf5e6a5fc(cx, fp.wrapping_add(45568), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v149 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v149;
					break 'b5;
				} else {
					if v52 {
						v178 = fla((fp as u64).wrapping_add(7424), 368);
						v179 = fla((fp as u64).wrapping_add(19200), 368);
						i8d73ea994e7f7733(cx, fp.wrapping_add(44032), v51, a0, a1, a2, a3, a5);
						v181 = fla((fp as u64).wrapping_add(62976), 368);
						cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(62976), &v51, 368);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(62976), &v51, 368);
						v184 = ica92409c4946d437(cx, fp.wrapping_add(44032), v51, v178);
						(v187, v188, v189, v190) = (v51, v184, v50, v49);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = ia927a32df60a1d7d(cx, fp.wrapping_add(44032), v200, a0, a1, v188, a2, a3, a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = ica92409c4946d437(cx, fp.wrapping_add(44032), v209, v178);
											(v187, v188, v189, v190) = (v209, v213, v207, v208);
											continue 'l28;
										} else {
											(v193, v194) = (v208, v207);
											break 'b42;
										}
									} else {
										(v193, v194) = (v190, v189);
										break 'b42;
									}
								} else {
									(v193, v194) = (v190, v189);
									break 'b42;
								}
							}
							v195 = bic_r(v51, v193);
							v196 = any(&v195);
							if v196 {
								'b77: {
									if ((a5 > 0u32)) {
										v219 = fla((fp as u64).wrapping_add(31232), 4);
										i8d73ea994e7f7733(cx, fp.wrapping_add(44032), v195, a0, a1, a2, a3, a5);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(62976), &v195, 368);
										v223 = ica92409c4946d437(cx, fp.wrapping_add(44032), v195, v178);
										(v229, v230, v231) = (v195, v223, splat(0u32 as u32));
										'l66: loop {
											v232 = any(&v229);
											if v232 {
												v235 = cne_r(v230, splat(4294967295u32 as u32));
												v236 = and_r(v229, v235);
												v237 = any(&v236);
												if v237 {
													'b92: {
														v240 = ia927a32df60a1d7d(cx, fp.wrapping_add(44032), v236, a0, a1, v230, a2, a3, a5);
														v241 = v240;
														v242 = and_r(v236, v241);
														v243 = any(&v242);
														if v243 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v243 {
																			if ((0u32 < a4)) {
																				(v259, v260) = (v242, 0u32);
																				'l114: loop {
																					v261 = add_r(a7, v231);
																					v262 = ie86b9a480c4ed17b(cx, fp.wrapping_add(44032), v259, a0, a1, v230, v260);
																					id97c77068fe33fd1(cx, fp.wrapping_add(44032), v259, a6, v261, v260, v262);
																					v264 = bic_r(v259, v193);
																					v265 = any(&v264);
																					if v265 {
																						v284 = v260.wrapping_add(1u32);
																						if v265 {
																							if ((v284 < a4)) {
																								(v259, v260) = (v264, v284);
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
																	v267 = bic_r(v242, v193);
																	v268 = add_r(a7, v231);
																	v270 = (((base_on(&v267, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v271 = mul_r(splat(4u32 as u32), v268);
																	{ let i = words2(v271); stj_u32(v267, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v270 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i9da2114bf5e6a5fc(cx, fp.wrapping_add(45568), v267, a6, v268, (-1i64 as i32));
																	v255 = v267;
																	break 'b99;
																} else {
																	v255 = v242;
																	break 'b99;
																}
															}
															v257 = bsl_r(v255, add_r(v231, splat(1u32 as u32)), v231);
															v249 = v257;
															break 'b92;
														} else {
															v249 = v231;
															break 'b92;
														}
													}
													v250 = bic_r(v236, v193);
													v251 = any(&v250);
													if v251 {
														v292 = ica92409c4946d437(cx, fp.wrapping_add(44032), v250, v178);
														(v229, v230, v231) = (v250, v292, v249);
														continue 'l66;
													} else {
														v226 = v249;
														break 'b77;
													}
												} else {
													v226 = v231;
													break 'b77;
												}
											} else {
												v226 = v231;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v141 {
												v303 = 0u32;
												break 'b72;
											} else {
												v296 = (fp as u64).wrapping_add(49920);
												i103490caf0103824(cx, fp.wrapping_add(53248), v195, a0, a1);
												v298 = (fp as u64).wrapping_add(61952);
												core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 80);
												v301 = (((v296.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v303 = v301;
												break 'b72;
											}
										}
										if v196 {
											if ((0u32 < v303)) {
												(v305, v306) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v307 = icc4dd9bfe8c6fe41(cx, fp.wrapping_add(44032), v195, a0, a1, v305);
														v308 = v307;
														v309 = and_r(v195, v308);
														v310 = any(&v309);
														if v310 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v310 {
																			if ((0u32 < a4)) {
																				(v328, v329) = (v309, 0u32);
																				'l135: loop {
																					v330 = add_r(a7, v306);
																					v331 = i901a19da726b1650(cx, fp.wrapping_add(44032), v328, a0, a1, v305, v329);
																					id97c77068fe33fd1(cx, fp.wrapping_add(44032), v328, a6, v330, v329, v331);
																					v333 = bic_r(v328, v193);
																					v334 = any(&v333);
																					if v334 {
																						v353 = v329.wrapping_add(1u32);
																						if v334 {
																							if ((v353 < a4)) {
																								(v328, v329) = (v333, v353);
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
																	v336 = bic_r(v309, v193);
																	v337 = add_r(a7, v306);
																	v339 = (((base_on(&v336, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v340 = mul_r(splat(4u32 as u32), v337);
																	{ let i = words2(v340); stj_u32(v336, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v339 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i9da2114bf5e6a5fc(cx, fp.wrapping_add(45568), v336, a6, v337, (-1i64 as i32));
																	v324 = v336;
																	break 'b119;
																} else {
																	v324 = v309;
																	break 'b119;
																}
															}
															v326 = bsl_r(v324, add_r(v306, splat(1u32 as u32)), v306);
															v320 = v326;
															break 'b113;
														} else {
															v320 = v306;
															break 'b113;
														}
													}
													if v196 {
														v361 = v305.wrapping_add(1u32);
														if v196 {
															if ((v361 < v303)) {
																(v305, v306) = (v361, v320);
																continue 'l96;
															} else {
																v226 = v320;
																break 'b77;
															}
														} else {
															v226 = v320;
															break 'b77;
														}
													} else {
														v226 = v320;
														break 'b77;
													}
												}
											} else {
												v226 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v226 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v196 {
												if ((0u32 < a4)) {
													v374 = 0u32;
													'l110: loop {
														v375 = add_r(a7, v226);
														v376 = iedd7398fd8dc28ae(cx, fp.wrapping_add(44032), v195, a2, a3, v374);
														id97c77068fe33fd1(cx, fp.wrapping_add(44032), v195, a6, v375, v374, v376);
														if v196 {
															v395 = v374.wrapping_add(1u32);
															if v196 {
																if ((v395 < a4)) {
																	v374 = v395;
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
										v379 = add_r(a7, v226);
										v381 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v382 = mul_r(splat(4u32 as u32), v379);
										stg_u32_o((0u64.wrapping_add((v381 as u64)).wrapping_add((a6 as u64))) as *mut u8, v382, 1, v195, splat((1i64 as i32) as u32));
										i9da2114bf5e6a5fc(cx, fp.wrapping_add(45568), v195, a6, v379, (1i64 as i32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v372 = bsl_r(v195, add_r(v226, splat(1u32 as u32)), v194);
								v44 = v372;
								break 'b5;
							} else {
								v44 = v194;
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

/// `wv_own_set_chain`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31ce579125007323(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	'b5: {
		v3 = k;
		v21 = (l64(a0)[first(&v3) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v3, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = add64(a0, splat64(192u64 as u64));
				v28 = lda_u64(v27, v3);
				v29 = lda_u64(v27, v3);
				v31 = lda_u32_o(add64(v29, splat64(324u64 as u64)), v3);
				v38 = lda_u32_o(add64(v28, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v31, a1), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v3);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v41 = lda_u64(v39, v3);
				v42 = lda_u64(v39, v3);
				v44 = lda_u32_o(add64(v42, splat64(488u64 as u64)), v3);
				v49 = lda_u32_o(add64(v42, cat_w(add_r(v44, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 2]))), v3);
				v53 = lda_u32_o(add64(v41, cat_w(add_r(v49, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
				v54 = i6bc3f9aa411e0cec(cx, fp.wrapping_add(10752), v3, v40, v38, v53);
				v55 = lda_u64(v39, v3);
				v58 = lda_u32_o(add64(v55, cat_w(v54, R([vdupq_n_u32(0); 2]))), v3);
				v59 = cne_r(v58, splat(6u32 as u32));
				v60 = v59;
				v61 = bic_r(v3, v60);
				v62 = any(&v61);
				if v62 {
					v68 = lda_u64(v39, v61);
					v72 = lda_u32_o(add64(v68, cat_w(add_r(v54, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v61);
					v75 = bsl_r(v61, cne_r(and_r(v72, splat(16777216u32 as u32)), splat(0u32 as u32)), v59);
					v78 = v75;
					break 'b6;
				} else {
					v78 = v59;
					break 'b6;
				}
			}
			v79 = v78;
			v80 = and_r(v3, v79);
			v81 = bic_r(v3, v80);
			v82 = any(&v81);
			if v82 {
				'b11: {
					v84 = add64(a0, splat64(184u64 as u64));
					v85 = lda_u64(v84, v81);
					v86 = lda_u64(v39, v81);
					v90 = lda_u32_o(add64(v86, cat_w(add_r(v54, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v81);
					v91 = i8096fd2ab1584026(cx, fp.wrapping_add(10752), v81, v85, v90);
					v93 = ceq_r(v91, splat(4294967295u32 as u32));
					v94 = bic_r(v81, v93);
					v95 = any(&v94);
					if v95 {
						v98 = lda_u64(v84, v94);
						v100 = ib9efb548a77ec18c(cx, fp.wrapping_add(10752), v94, v98, add64(a0, splat64(200u64 as u64)), v91);
						v101 = bsl_r(v94, v100, splat(4294967295u32 as u32));
						v104 = v101;
						break 'b11;
					} else {
						v104 = splat(4294967295u32 as u32);
						break 'b11;
					}
				}
				'b14: {
					v105 = cne_r(v104, splat(4294967295u32 as u32));
					v106 = v105;
					v107 = and_r(v81, v106);
					v108 = any(&v107);
					if v108 {
						v110 = lda_u64(v84, v107);
						v112 = lda_u32(add64(a0, splat64(236u64 as u64)), v107);
						v114 = add_r(mul_r(v112, splat(8u32 as u32)), v104);
						v116 = lda_u32_o(add64(v110, splat64(324u64 as u64)), v107);
						v122 = lda_u32_o(add64(v110, cat_w(add_r(add_r(v116, mul_r(splat(128u32 as u32), v114)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v107);
						v124 = bsl_r(v107, cne_r(v122, splat(0u32 as u32)), v105);
						v127 = v124;
						break 'b14;
					} else {
						v127 = v105;
						break 'b14;
					}
				}
				v128 = bsl_r(v81, v127, splat(if false { u32::MAX } else { 0 }));
				v66 = v128;
				break 'b5;
			} else {
				v66 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v64 = iad0407cd213d8566(cx, fp.wrapping_add(0), v3, v21, a1);
			v66 = v64;
			break 'b5;
		}
	}
	return v66;
}

/// `named_blocks_named_blocks_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31cf89404b1d43d0(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	id2cda19a67145539(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31d592e82c463d29(cx: Cx) {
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
	ie5201eb6ce782885(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `k0_is_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31dee4a7cbad7f0d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	'b3: {
		v2 = k;
		v10 = add64(a0, splat64(224u64 as u64));
		v11 = lda_u64(v10, v2);
		v12 = eq64(v11, splat64((0i64 as i64) as u64));
		v13 = v12;
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			v17 = icc069cf089abea8c(cx, fp.wrapping_add(2560), v14, a0, a1);
			v20 = bsl_r(v14, cne_r(and_r(v17, splat(65535u32 as u32)), splat(18u32 as u32)), v12);
			v23 = v20;
			break 'b3;
		} else {
			v23 = v12;
			break 'b3;
		}
	}
	'b8: {
		v24 = v23;
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			'b9: {
				v29 = i63daedeb70e1daea(cx, fp.wrapping_add(1536), v26, a0, a1, 2u32);
				v30 = cne_r(v29, splat(4294967295u32 as u32));
				v31 = v30;
				v32 = and_r(v26, v31);
				v33 = any(&v32);
				if v33 {
					v38 = i3dc966733ac5d69b(cx, fp.wrapping_add(1536), v32, a0, v29);
					v39 = lda_u64(v10, v32);
					v41 = bsl_r(v32, eq64(v38, v39), v30);
					v44 = v41;
					break 'b9;
				} else {
					v44 = v30;
					break 'b9;
				}
			}
			v45 = bsl_r(v26, v44, splat(if false { u32::MAX } else { 0 }));
			v36 = v45;
			break 'b8;
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v36;
}

/// `wave_seed_open_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i31fc7753d94d6266(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v22: R<2>;
	let mut v69: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v79: u32;
	let mut v83: u32;
	let mut v87: u64;
	let mut v90: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v108: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v183: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v178: bool;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v240: bool;
	let mut v203: u32;
	let mut v246: bool;
	let mut v213: u32;
	let mut v221: u32;
	let mut v252: bool;
	let mut v230: u32;
	let mut v259: u32;
	let mut v260: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v266: u64;
	let mut v268: u32;
	let mut v269: u64;
	v22 = k;
	v69 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3 as u64)) as *const u32).read_unaligned();
	v73 = (fp as u64).wrapping_add(7936);
	v74 = (fp as u64).wrapping_add(13568);
	id2cda19a67145539(cx, fp.wrapping_add(23040), v22);
	v76 = (fp as u64).wrapping_add(39936);
	core::ptr::copy((v76 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	v79 = ic2c17aa8155b9af3(cx, fp.wrapping_add(23040), v22, a27);
	if ((v79 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v83 = ib9bd12cf59c960a7(cx, fp.wrapping_add(23040), v22, v79);
			v87 = a1.wrapping_add((((v79.wrapping_mul(v69) as u64)).wrapping_mul(4u64)));
			v90 = a2.wrapping_add(((v79.wrapping_mul(v71) as u64)));
			v96 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v97 = a4.wrapping_add(v96);
			v98 = a5.wrapping_add(v96);
			v100 = (((v98.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v101 = (v100 != 0u32);
			if v101 {
				v108 = v101;
				break 'b5;
			} else {
				v105 = (((v98.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v106 = (v105 != 0u32);
				v108 = v106;
				break 'b5;
			}
		}
		if v108 {
			return ;
		} else {
			v113 = add_r(splat(a27.wrapping_sub(v83).wrapping_mul(8u32) as u32), a28);
			v118 = (((v97.wrapping_add((((0u32.wrapping_add(v72) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v120 = cge_r(v113, splat(v118 as u32));
			v121 = and_r(v22, v120);
			v122 = bic_r(v22, v121);
			v123 = any(&v122);
			if v123 {
				v126 = cne_r(v113, splat(0u32 as u32));
				v127 = and_r(v122, v126);
				v128 = orr_r(v121, v127);
				v129 = bic_r(v122, v128);
				v130 = any(&v129);
				if v130 {
					'b16: {
						v134 = (((v87.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v134);
						v137 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v137 != 0u32)) {
							'b17: {
								(((v135.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v135.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v135.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v135.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v135.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
								(((v135.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
								v153 = v135.wrapping_add(352u64);
								v155 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v155 != 0u32)) {
									v183 = 1u32;
									break 'b17;
								} else {
									v183 = 0u32;
									break 'b17;
								}
							}
							'b24: {
								(((v153 as u64)) as *mut u32).write_unaligned(v183);
								(((v135.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v135.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v189 = v135.wrapping_add(364u64);
								v191 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v191 == 1u32)) {
									v196 = 0u32;
									break 'b24;
								} else {
									v196 = 1u32;
									break 'b24;
								}
							}
							'b32: {
								(((v189 as u64)) as *mut u32).write_unaligned(v196);
								(((v135.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v135.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
								if v130 {
									v203 = 0u32;
									'l31: loop {
										(((v135.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v203)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v130 {
											v213 = v203.wrapping_add(1u32);
											if v130 {
												if ((v213 < 16u32)) {
													v203 = v213;
													continue 'l31;
												} else {
													break 'b32;
												}
											} else {
												break 'b32;
											}
										} else {
											break 'b32;
										}
									}
								} else {
									break 'b32;
								}
							}
							if v130 {
								v221 = 0u32;
								'l43: loop {
									(((v135.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v221)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v130 {
										v230 = v221.wrapping_add(1u32);
										if v130 {
											if ((v230 < 8u32)) {
												v221 = v230;
												continue 'l43;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v160 = (((v87.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v161 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v160);
					v163 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v165 = (((v87.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v166 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v165);
					v168 = (((v87.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v169 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v168);
					v170 = i456806a5fadd36ef(cx, fp.wrapping_add(23040), v129, v161, v166, v135, v169, v163);
					v172 = (((v161.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v173 = 4u32.wrapping_add(v172);
					v178 = i65f176a58fd6c97a(cx, fp.wrapping_add(23040), v129, v98, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v173).wrapping_mul(v170)) as u64)));
					if ((!v178)) {
						return ;
					} else {
						if v130 {
							v240 = i65f176a58fd6c97a(cx, fp.wrapping_add(23040), v129, v98, 4u32, 384u64);
							if ((!v240)) {
								return ;
							} else {
								if v130 {
									v246 = i65f176a58fd6c97a(cx, fp.wrapping_add(23040), v129, v98, 6u32, 384u64);
									if ((!v246)) {
										return ;
									} else {
										if v130 {
											v252 = i65f176a58fd6c97a(cx, fp.wrapping_add(23040), v129, v98, 7u32, 328u64);
											if ((!v252)) {
												return ;
											} else {
												if v130 {
													v259 = (((v87.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
													v260 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v259);
													v262 = (((v87.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
													v263 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v262);
													v265 = (((v87.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
													v266 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v265);
													v268 = (((v87.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v269 = if4efe24dd03617c6(cx, fp.wrapping_add(23040), v129, v73, v268);
													(((v260.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v170);
													(((v260.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v173);
													(((v263.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v263.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v173);
													(((v266.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v266.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v269.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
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
			} else {
				return ;
			}
		}
	}
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i327939212faee45c(cx: Cx) {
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
	i8707588e97d1e79f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rel_end`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i328602bcca479a36(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: u64;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v18: R<2>;
	let mut v16: u32;
	'b3: {
		v2 = k;
		v4 = (l64(a0)[first(&v2) & 7] as u64);
		v6 = eq64(a0, splat64(v4 as u64));
		v7 = bic_r(v2, v6);
		v8 = any(&v7);
		if v8 {
			v11 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
			v13 = lda_u32(add64(a0, splat64(40u64 as u64)), v2);
			v14 = add_r(v11, v13);
			v18 = v14;
			break 'b3;
		} else {
			v16 = ib0cdc86cb028c362(cx, fp.wrapping_add(0), v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

