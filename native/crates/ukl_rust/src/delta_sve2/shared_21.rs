//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `replaced_one`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i3f5cabb7ca895b96(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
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
				v39 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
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
									v61 = fla((fp as u64).wrapping_add(7680), 376);
									v62 = fla((fp as u64).wrapping_add(19712), 376);
									i5f8e1c2dfaa714bd(cx, fp.wrapping_add(45056), v40, a0, a1, a2, a3, a5);
									v64 = fla((fp as u64).wrapping_add(64000), 376);
									cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(64000), &v40, 376);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19712), &v40, 376);
									v67 = ifff6daba2cbe9df9(cx, fp.wrapping_add(45056), v40, v61);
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
														v86 = i9eccfae39e95ba61(cx, fp.wrapping_add(45056), v82, a0, a1, v71, a2, a3, a5);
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
																					v107 = add_r(splat(a7 as u32), v72);
																					v108 = i8a7470ca59e482e1(cx, fp.wrapping_add(45056), v105, a0, splat(a1 as u32), v71, splat(v106 as u32));
																					if92ce824dacedc6d(cx, fp.wrapping_add(45056), v105, a6, v107, splat(v106 as u32), v108);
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
																	v114 = add_r(splat(a7 as u32), v72);
																	v116 = (((base_on(&v113, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v117 = mul_r(splat(4u32 as u32), v114);
																	{ let i = words2(v117); stj_u32(v113, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v116 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i8ee22d1ef5b4b91f(cx, fp.wrapping_add(46592), v113, a6, v114, splat((-1i64 as i32) as u32));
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
														v138 = ifff6daba2cbe9df9(cx, fp.wrapping_add(45056), v96, v61);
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
											v152 = i16ac204cdd657e7e(cx, fp.wrapping_add(45056), v51, a2, a3, v151);
											ia4787643d3486212(cx, fp.wrapping_add(45056), v51, a6, a7, v151, v152);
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
							(((a6.wrapping_add(((v156.wrapping_add(((4u32.wrapping_mul(a7) as u64))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i8ee22d1ef5b4b91f(cx, fp.wrapping_add(46592), v51, a6, splat(a7 as u32), splat((1i64 as i32) as u32));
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
						v178 = fla((fp as u64).wrapping_add(7424), 376);
						v179 = fla((fp as u64).wrapping_add(19456), 376);
						i5f8e1c2dfaa714bd(cx, fp.wrapping_add(45056), v51, a0, a1, a2, a3, a5);
						v181 = fla((fp as u64).wrapping_add(64000), 376);
						cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(64000), &v51, 376);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19456), &v51, 376);
						v184 = ifff6daba2cbe9df9(cx, fp.wrapping_add(45056), v51, v178);
						(v187, v188, v189, v190) = (v51, v184, v50, v49);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = i9eccfae39e95ba61(cx, fp.wrapping_add(45056), v200, a0, a1, v188, a2, a3, a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = ifff6daba2cbe9df9(cx, fp.wrapping_add(45056), v209, v178);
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
										v219 = fla((fp as u64).wrapping_add(31744), 376);
										i5f8e1c2dfaa714bd(cx, fp.wrapping_add(45056), v195, a0, a1, a2, a3, a5);
										cpyb((fp as u64).wrapping_add(31744), (fp as u64).wrapping_add(64000), &v195, 376);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31744), &v195, 376);
										v223 = ifff6daba2cbe9df9(cx, fp.wrapping_add(45056), v195, v178);
										(v229, v230, v231) = (v195, v223, splat(0u32 as u32));
										'l66: loop {
											v232 = any(&v229);
											if v232 {
												v235 = cne_r(v230, splat(4294967295u32 as u32));
												v236 = and_r(v229, v235);
												v237 = any(&v236);
												if v237 {
													'b92: {
														v240 = i9eccfae39e95ba61(cx, fp.wrapping_add(45056), v236, a0, a1, v230, a2, a3, a5);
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
																					v261 = add_r(splat(a7 as u32), v231);
																					v262 = i299e36266d815bf7(cx, fp.wrapping_add(45056), v259, a0, a1, v230, v260);
																					i4dc1b9be3c775291(cx, fp.wrapping_add(45056), v259, a6, v261, v260, v262);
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
																	v268 = add_r(splat(a7 as u32), v231);
																	v270 = (((base_on(&v267, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v271 = mul_r(splat(4u32 as u32), v268);
																	{ let i = words2(v271); stj_u32(v267, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v270 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i8ee22d1ef5b4b91f(cx, fp.wrapping_add(46592), v267, a6, v268, splat((-1i64 as i32) as u32));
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
														v292 = ifff6daba2cbe9df9(cx, fp.wrapping_add(45056), v250, v178);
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
												v296 = (fp as u64).wrapping_add(50944);
												i841100fc9a10d192(cx, fp.wrapping_add(54272), v195, a0, a1);
												v298 = (fp as u64).wrapping_add(62976);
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
														v307 = i354eb7b7e393ec32(cx, fp.wrapping_add(45056), v195, a0, a1, v305);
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
																					v330 = add_r(splat(a7 as u32), v306);
																					v331 = i971bbe8b682c616e(cx, fp.wrapping_add(45056), v328, a0, a1, v305, v329);
																					i4dc1b9be3c775291(cx, fp.wrapping_add(45056), v328, a6, v330, v329, v331);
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
																	v337 = add_r(splat(a7 as u32), v306);
																	v339 = (((base_on(&v336, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v340 = mul_r(splat(4u32 as u32), v337);
																	{ let i = words2(v340); stj_u32(v336, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v339 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i8ee22d1ef5b4b91f(cx, fp.wrapping_add(46592), v336, a6, v337, splat((-1i64 as i32) as u32));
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
														v375 = add_r(splat(a7 as u32), v226);
														v376 = i16ac204cdd657e7e(cx, fp.wrapping_add(45056), v195, a2, a3, v374);
														i4dc1b9be3c775291(cx, fp.wrapping_add(45056), v195, a6, v375, v374, v376);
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
										v379 = add_r(splat(a7 as u32), v226);
										v381 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v382 = mul_r(splat(4u32 as u32), v379);
										stg_u32_o((0u64.wrapping_add((v381 as u64)).wrapping_add((a6 as u64))) as *mut u8, v382, 1, v195, splat((1i64 as i32) as u32));
										i8ee22d1ef5b4b91f(cx, fp.wrapping_add(46592), v195, a6, v379, splat((1i64 as i32) as u32));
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

/// `cache_index_room`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i401a0d03905d7477(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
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

/// `merge_sort_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i405a041bc803ab24(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i55353618199e5268(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `wave_map_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4067995135c66684(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: bool;
	let mut v99: u32;
	let mut v100: bool;
	let mut v107: R<2>;
	let mut v112: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v145: R<2>;
	let mut v146: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: bool;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v221: u32;
	let mut v194: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v198: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v232: u32;
	let mut v227: u32;
	let mut v228: u64;
	let mut v230: u32;
	let mut v202: bool;
	let mut v217: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v237: u32;
	let mut v238: u32;
	let mut v243: u64;
	let mut v244: bool;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v213: u32;
	let mut v211: u32;
	let mut v253: u64;
	let mut v254: bool;
	let mut v215: R<2>;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v267: u64;
	let mut v269: u32;
	let mut v274: u64;
	let mut v275: bool;
	let mut v284: u64;
	let mut v285: bool;
	let mut v292: u32;
	let mut v293: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v301: u64;
	let mut v302: u32;
	let mut v303: u64;
	let mut v306: R<2>;
	let mut v307: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: bool;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v321: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v388: R<2>;
	let mut v389: u32;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v336: R<4>;
	let mut v337: u32;
	let mut v392: bool;
	let mut v379: u32;
	let mut v343: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: bool;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v345: R<2>;
	let mut v347: R<4>;
	let mut v348: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v411: u32;
	let mut v414: R<2>;
	let mut v415: R<2>;
	let mut v416: R<2>;
	let mut v417: R<2>;
	let mut v418: bool;
	let mut v354: u32;
	let mut v352: u32;
	let mut v421: bool;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v429: u32;
	let mut v435: u64;
	let mut v441: R<2>;
	let mut v443: u32;
	let mut v449: u64;
	let mut v455: R<2>;
	let mut v426: R<2>;
	let mut v427: bool;
	let mut v375: u32;
	let mut v373: u32;
	let mut v457: u32;
	let mut v377: R<2>;
	v13 = k;
	v63 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v66 = (((a3 as u64)) as *const u32).read_unaligned();
	v67 = (fp as u64).wrapping_add(7936);
	v68 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(27136), v13);
	v70 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v70 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
	core::ptr::copy((v68 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	v73 = ia215259217eebe44(cx, fp.wrapping_add(27136), v13, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v13, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v63) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v65) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v94 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v95 = (v94 != 0u32);
			if v95 {
				v102 = v95;
				break 'b5;
			} else {
				v99 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v100 = (v99 != 0u32);
				v102 = v100;
				break 'b5;
			}
		}
		if v102 {
			return ;
		} else {
			v107 = add_r(splat(a27.wrapping_sub(v77).wrapping_mul(8u32) as u32), a28);
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v66) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v13, v114);
			v116 = bic_r(v13, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v129 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v128);
					v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v132 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v136 = (((v129.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v137 = 4u32.wrapping_add(v136);
					v138 = (((v84 as u64)) as *const u32).read_unaligned();
					v139 = (fp as u64).wrapping_add(22272);
					(((v139 as u64)) as *mut u32).write_unaligned(0u32);
					v141 = (fp as u64).wrapping_add(22528);
					(((v141 as u64)) as *mut u32).write_unaligned(0u32);
					(v145, v146, v147, v148, v149, v150) = (v123, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v151 = any(&v145);
							if v151 {
								v159 = splat(if ((v146 < v134)) { u32::MAX } else { 0 });
								v160 = and_r(v145, v159);
								v161 = any(&v160);
								if v161 {
									'b24: {
										v165 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v172 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v146).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v175 = splat(if ((v172.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
										v176 = and_r(v160, v175);
										v177 = bic_r(v160, v176);
										v178 = bic_r(v177, v122);
										v179 = any(&v178);
										if v179 {
											'b27: {
												v182 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138);
												if v182 {
													v194 = bsl_r(v178, add_r(v147, splat(((v172 & 268435455u32)) as u32)), v147);
													(v200, v201) = (v194, v148);
													break 'b27;
												} else {
													v198 = bsl_r(v178, add_r(v148, splat(((v172 & 268435455u32)) as u32)), v148);
													(v200, v201) = (v147, v198);
													break 'b27;
												}
											}
											v202 = iba3c689bc7bd5fa0(cx, fp.wrapping_add(27136), v178, v129, v132, v146, v138, v139, v141);
											if v202 {
												'b39: {
													v205 = bsl_r(v178, add_r(v149, splat(1u32 as u32)), v149);
													v206 = (((v141 as u64)) as *const u32).read_unaligned();
													if ((v206 == 4294967295u32)) {
														v213 = 0u32;
														break 'b39;
													} else {
														v211 = (((v141 as u64)) as *const u32).read_unaligned();
														v213 = v211;
														break 'b39;
													}
												}
												v215 = bsl_r(v178, add_r(v150, splat(v213 as u32)), v150);
												(v185, v186, v187, v188) = (v200, v201, v205, v215);
												break 'b24;
											} else {
												(v185, v186, v187, v188) = (v200, v201, v149, v150);
												break 'b24;
											}
										} else {
											(v185, v186, v187, v188) = (v147, v148, v149, v150);
											break 'b24;
										}
									}
									v189 = bic_r(v160, v122);
									v190 = any(&v189);
									if v190 {
										v217 = v146.wrapping_add(1u32);
										(v145, v146, v147, v148, v149, v150) = (v189, v217, v185, v186, v187, v188);
										continue 'l12;
									} else {
										(v153, v154, v155, v156) = (v186, v185, v187, v188);
										break 'b17;
									}
								} else {
									(v153, v154, v155, v156) = (v148, v147, v149, v150);
									break 'b17;
								}
							} else {
								(v153, v154, v155, v156) = (v148, v147, v149, v150);
								break 'b17;
							}
						}
						if v124 {
							'b30: {
								v221 = (((v84.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v221 != 0u32)) {
									v232 = 0u32;
									break 'b30;
								} else {
									v227 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v228 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v227);
									v230 = (((v228.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v232 = v230;
									break 'b30;
								}
							}
							v233 = v81.wrapping_add(28u64);
							v234 = (((v233 as u64)) as *const u32).read_unaligned();
							v235 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v234);
							v237 = (((v235.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v238 = 4u32.wrapping_mul(v137);
							v243 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v232 as u32), v153))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
							v244 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 4u32, v243);
							if ((!v244)) {
								return ;
							} else {
								if v124 {
									v253 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v238 as u32), add_r(splat(v237 as u32), v154))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
									v254 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 7u32, v253);
									if ((!v254)) {
										return ;
									} else {
										if v124 {
											v260 = v81.wrapping_add(72u64);
											v261 = (((v260 as u64)) as *const u32).read_unaligned();
											v262 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v261);
											v264 = (((v262.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v265 = v81.wrapping_add(76u64);
											v266 = (((v265 as u64)) as *const u32).read_unaligned();
											v267 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v266);
											v269 = (((v267.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
											v274 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), add_r(splat(v264 as u32), v155))), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
											v275 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 18u32, v274);
											if ((!v275)) {
												return ;
											} else {
												if v124 {
													v284 = (l64(cat_w(add_r(splat(328u32.wrapping_add(v269) as u32), v156), R([vdupq_n_u32(0); 2])))[first(&v123) & 7] as u64);
													v285 = i82b155760a7a5560(cx, fp.wrapping_add(27136), v123, v92, 19u32, v284);
													if ((!v285)) {
														return ;
													} else {
														if v124 {
															v292 = (((v81.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
															v293 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v292);
															i546b52887973dbae(cx, fp.wrapping_add(27136), v123, v129, v132, v293, v134, v138, 9u32);
															v295 = (((v260 as u64)) as *const u32).read_unaligned();
															v296 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v295);
															v297 = (((v265 as u64)) as *const u32).read_unaligned();
															v298 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v297);
															v300 = (((v81.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
															v301 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v300);
															v302 = (((v233 as u64)) as *const u32).read_unaligned();
															v303 = if4d177b29973b08b(cx, fp.wrapping_add(27136), v123, v67, v302);
															(v306, v307, v308, v309) = (v123, 0u32, splat(v264 as u32), splat(v269 as u32));
															'l52: loop {
																'b57: {
																	v310 = any(&v306);
																	if v310 {
																		v316 = splat(if ((v307 < v134)) { u32::MAX } else { 0 });
																		v317 = and_r(v306, v316);
																		v318 = any(&v317);
																		if v318 {
																			'b62: {
																				v321 = iba3c689bc7bd5fa0(cx, fp.wrapping_add(27136), v317, v129, v132, v307, v138, v139, v141);
																				if ((!v321)) {
																					(v327, v328) = (v308, v309);
																					break 'b62;
																				} else {
																					if v318 {
																						'b72: {
																							v333 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v308));
																							v334 = add_r(v333, splat(8u32 as u32));
																							v336 = add64(splat64(v296 as u64), cat_w(v334, R([vdupq_n_u32(0); 2])));
																							v337 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v337 == 4294967295u32)) {
																								v343 = splat(4294967295u32 as u32);
																								break 'b72;
																							} else {
																								v343 = v309;
																								break 'b72;
																							}
																						}
																						'b82: {
																							{ let i = words2(v334); stj_u32(v317, v343, |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v345 = add_r(v333, splat(12u32 as u32));
																							v347 = add64(splat64(v296 as u64), cat_w(v345, R([vdupq_n_u32(0); 2])));
																							v348 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v348 == 4294967295u32)) {
																								v354 = 0u32;
																								break 'b82;
																							} else {
																								v352 = (((v141 as u64)) as *const u32).read_unaligned();
																								v354 = v352;
																								break 'b82;
																							}
																						}
																						'b90: {
																							{ let i = words2(v345); stj_u32(v317, splat(v354 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v356 = (((v139 as u64)) as *const u32).read_unaligned();
																							v357 = 4u32.wrapping_add(v356);
																							v359 = (((v132.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																							(((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v359.wrapping_mul(v307).wrapping_add(v357))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v308)[last(&v317)] as u32));
																							v368 = bsl_r(v317, add_r(v308, splat(1u32 as u32)), v308);
																							v369 = (((v141 as u64)) as *const u32).read_unaligned();
																							if ((v369 == 4294967295u32)) {
																								v375 = 0u32;
																								break 'b90;
																							} else {
																								v373 = (((v141 as u64)) as *const u32).read_unaligned();
																								v375 = v373;
																								break 'b90;
																							}
																						}
																						v377 = bsl_r(v317, add_r(v309, splat(v375 as u32)), v309);
																						(v327, v328) = (v368, v377);
																						break 'b62;
																					} else {
																						(v327, v328) = (v308, v309);
																						break 'b62;
																					}
																				}
																			}
																			v329 = bic_r(v317, v122);
																			v330 = any(&v329);
																			if v330 {
																				v379 = v307.wrapping_add(1u32);
																				(v306, v307, v308, v309) = (v329, v379, v327, v328);
																				continue 'l52;
																			} else {
																				(v312, v313) = (v327, v328);
																				break 'b57;
																			}
																		} else {
																			(v312, v313) = (v308, v309);
																			break 'b57;
																		}
																	} else {
																		(v312, v313) = (v308, v309);
																		break 'b57;
																	}
																}
																if v124 {
																	(((v296.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v312)[last(&v123)] as u32));
																	(((v298.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v313)[last(&v123)] as u32));
																	(v388, v389, v390, v391) = (v123, 0u32, splat(v237 as u32), splat(v232 as u32));
																	'l65: loop {
																		'b75: {
																			v392 = any(&v388);
																			if v392 {
																				v398 = splat(if ((v389 < v134)) { u32::MAX } else { 0 });
																				v399 = and_r(v388, v398);
																				v400 = any(&v399);
																				if v400 {
																					'b85: {
																						v403 = v132.wrapping_add(324u64);
																						v404 = (((v403 as u64)) as *const u32).read_unaligned();
																						v411 = (((v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v404.wrapping_mul(v389).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v414 = splat(if ((v411.wrapping_shr(28u32 as u32) != 9u32)) { u32::MAX } else { 0 });
																						v415 = and_r(v399, v414);
																						v416 = bic_r(v399, v415);
																						v417 = bic_r(v416, v122);
																						v418 = any(&v417);
																						if v418 {
																							v421 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(27136), v417, v129, v132, v389, v138);
																							if v421 {
																								v429 = (((v403 as u64)) as *const u32).read_unaligned();
																								v435 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v429.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v435 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v390))[last(&v417)] as u32));
																								v441 = bsl_r(v417, add_r(v390, splat(((v411 & 268435455u32)) as u32)), v390);
																								(v424, v425) = (v441, v391);
																								break 'b85;
																							} else {
																								v443 = (((v403 as u64)) as *const u32).read_unaligned();
																								v449 = v132.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v443.wrapping_mul(v389).wrapping_add(3u32))) as u64)));
																								(((v449 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(9u32.wrapping_shl(28u32 as u32) as u32), v391))[last(&v417)] as u32));
																								v455 = bsl_r(v417, add_r(v391, splat(((v411 & 268435455u32)) as u32)), v391);
																								(v424, v425) = (v390, v455);
																								break 'b85;
																							}
																						} else {
																							(v424, v425) = (v390, v391);
																							break 'b85;
																						}
																					}
																					v426 = bic_r(v399, v122);
																					v427 = any(&v426);
																					if v427 {
																						v457 = v389.wrapping_add(1u32);
																						(v388, v389, v390, v391) = (v426, v457, v424, v425);
																						continue 'l65;
																					} else {
																						(v394, v395) = (v425, v424);
																						break 'b75;
																					}
																				} else {
																					(v394, v395) = (v391, v390);
																					break 'b75;
																				}
																			} else {
																				(v394, v395) = (v391, v390);
																				break 'b75;
																			}
																		}
																		if v124 {
																			(((v301.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v394)[last(&v123)] as u32));
																			(((v301.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
																			(((v303.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v395)[last(&v123)] as u32));
																			(((v303.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v137);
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
}

/// `rel_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4081054453975a81(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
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
			v16 = if109092ab923e012(cx, fp.wrapping_add(0), v2, v4);
			v18 = splat(v16 as u32);
			break 'b3;
		}
	}
	return v18;
}

/// `k0_doc`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40f0dff39d3fcffc(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v29: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v43: R<4>;
	let mut v49: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v62: R<4>;
	let mut v66: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v72: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v79: R<4>;
	v1 = k;
	v15 = mul_r(splat(8u32 as u32), a3);
	v21 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v23 = if7c502eb9662b5bd(cx, fp.wrapping_add(17920), v1, a0, (lo::<2, 4>(v21)));
	v29 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v35 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v37 = if7c502eb9662b5bd(cx, fp.wrapping_add(17920), v1, a0, (lo::<2, 4>(v35)));
	v43 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v49 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v55 = lda_u64_o(add64(a1, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v15, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1);
	v57 = if7c502eb9662b5bd(cx, fp.wrapping_add(17920), v1, a0, (lo::<2, 4>(v55)));
	v58 = fla((fp as u64).wrapping_add(19712), 176);
	stj_u64(v1, add64(v23, v29), |j| (((fp as u64).wrapping_add(19712)).wrapping_add(j as u64 * 176)) as *mut u8);
	v62 = fla((fp as u64).wrapping_add(19720), 176);
	stj_u64(v1, add64(v37, v43), |j| (((fp as u64).wrapping_add(19720)).wrapping_add(j as u64 * 176)) as *mut u8);
	v66 = fla((fp as u64).wrapping_add(19728), 176);
	stj_u64(v1, v57, |j| (((fp as u64).wrapping_add(19728)).wrapping_add(j as u64 * 176)) as *mut u8);
	v68 = fla((fp as u64).wrapping_add(19736), 176);
	stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(19736)).wrapping_add(j as u64 * 176)) as *mut u8);
	v70 = fla((fp as u64).wrapping_add(19744), 176);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19744)).wrapping_add(j as u64 * 176)) as *mut u8);
	v72 = ld_u64(((fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	if67d16dac7c02bda(cx, fp.wrapping_add(31232), v1, v72, v49, add64(v58, splat64(40u64 as u64)));
	v75 = fla((fp as u64).wrapping_add(25600), 176);
	cpyb((fp as u64).wrapping_add(25600), (fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((fp as u64).wrapping_add(6400), 176);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((fp as u64).wrapping_add(12288), 176);
	cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i412384409a0fc0cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: u32;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = id0025d6789dd9215(cx, fp.wrapping_add(1536), v3, a0, a1, a2, a3);
			v26 = v19;
			break 'b3;
		} else {
			'b7: {
				v21 = id22068d65ef2a074(cx, fp.wrapping_add(3584), v3, a0, a1, a2, a3);
				v22 = 1u64.wrapping_shl(32u64 as u32);
				if ((((v21 & v22)) != 0u64)) {
					v28 = v21;
					'l6: loop {
						v30 = id22068d65ef2a074(cx, fp.wrapping_add(3584), v3, a0, a1, a2, ((v28 as u32)));
						v31 = any(&v3);
						if v31 {
							if ((((v30 & v22)) != 0u64)) {
								v28 = v30;
								continue 'l6;
							} else {
								v33 = v30;
								break 'b7;
							}
						} else {
							v33 = v30;
							break 'b7;
						}
					}
				} else {
					v33 = v21;
					break 'b7;
				}
			}
			v34 = (v33 as u32);
			v26 = v34;
			break 'b3;
		}
	}
	return v26;
}

/// `house_hash`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i41f6785fa5be803c(cx: Cx) {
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
	ic35fa19bb61090b7(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ord_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4213406228cc1037(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: R<4>;
	let mut v33: u64;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: R<4>;
	let mut v40: u64;
	let mut v41: R<4>;
	let mut v42: u32;
	let mut v105: u64;
	let mut v110: u32;
	let mut v113: u32;
	let mut v115: bool;
	let mut v117: u32;
	let mut v45: R<4>;
	let mut v46: u64;
	let mut v47: u32;
	let mut v49: R<4>;
	let mut v50: u32;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<2>;
	let mut v73: R<4>;
	let mut v75: u64;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v83: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v102: R<4>;
	v2 = k;
	v19 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = if4d177b29973b08b(cx, fp.wrapping_add(18944), v2, a0, v22);
	v24 = fla((fp as u64).wrapping_add(6912), 144);
	v26 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v27 = (fp as u64).wrapping_add(11520);
	i841100fc9a10d192(cx, fp.wrapping_add(18944), v2, a0, v26);
	v29 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 80);
	cpy(at((fp as u64).wrapping_add(6912), iota(0), 144), [(v27 as u64); 8], &v2, 80);
	v32 = fla((fp as u64).wrapping_add(7008), 144);
	v33 = (fp as u64).wrapping_add(6152);
	v34 = (((v33 as u64)) as *const u32).read_unaligned();
	stj_u32(v2, splat(v34 as u32), |j| (((fp as u64).wrapping_add(7008)).wrapping_add(j as u64 * 144)) as *mut u8);
	v37 = 0u32;
	'l1: loop {
		'b4: {
			v38 = add64(v24, splat64(80u64 as u64));
			v40 = ((v37 as u64)).wrapping_mul(4u64);
			v41 = add64(v38, splat64(v40 as u64));
			v42 = (((v33 as u64)) as *const u32).read_unaligned();
			if ((v37 < v42)) {
				v105 = (((v19 as u64)) as *const u64).read_unaligned();
				v110 = (((v105.wrapping_shr(((16u32.wrapping_mul(v37) as u64)) as u32) as u32)) & 65535u32);
				v113 = v110;
				break 'b4;
			} else {
				v113 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			stj_u32(v2, splat(v113 as u32), |j| (((fp as u64).wrapping_add(6912).wrapping_add(80u64).wrapping_add((v40 as u64))).wrapping_add(j as u64 * 144)) as *mut u8);
			v115 = any(&v2);
			if v115 {
				v117 = v37.wrapping_add(1u32);
				if v115 {
					if ((v117 < 4u32)) {
						v37 = v117;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v45 = fla((fp as u64).wrapping_add(7016), 144);
		v46 = (fp as u64).wrapping_add(6156);
		v47 = (((v46 as u64)) as *const u32).read_unaligned();
		stj_u32(v2, splat(v47 as u32), |j| (((fp as u64).wrapping_add(7016)).wrapping_add(j as u64 * 144)) as *mut u8);
		v49 = fla((fp as u64).wrapping_add(7048), 144);
		v50 = (((v46 as u64)) as *const u32).read_unaligned();
		v51 = fla((fp as u64).wrapping_add(19456), 104);
		cpy(at((fp as u64).wrapping_add(19456), iota(0), 104), at((fp as u64).wrapping_add(6912), iota(0), 144), &v2, 104);
		v53 = fla((fp as u64).wrapping_add(19552), 104);
		v54 = ld_u32(((fp as u64).wrapping_add(19552)) as *const u8, iota(0), 104);
		v55 = add64(v51, splat64(80u64 as u64));
		v56 = (((fp as u64).wrapping_add(19552).wrapping_add(first(&v2) as u64 * 104)) as *const u32).read_unaligned();
		v57 = i6b299c3f242bb8cb(cx, fp.wrapping_add(23552), v2, v23, splat(v50 as u32), v56, v55);
		stj_u8(v2, and_r(cne_r(v57, splat(4294967295u32 as u32)), splat(1)), |j| (((fp as u64).wrapping_add(7048)).wrapping_add(j as u64 * 144)) as *mut u8);
		v60 = fla((fp as u64).wrapping_add(7020), 144);
		v61 = fla((fp as u64).wrapping_add(6960), 144);
		v62 = ld_u32(((fp as u64).wrapping_add(6960)) as *const u8, iota(0), 144);
		v63 = fla((fp as u64).wrapping_add(6956), 144);
		v64 = ld_u32(((fp as u64).wrapping_add(6956)) as *const u8, iota(0), 144);
		stj_u32(v2, sub_r(v62, v64), |j| (((fp as u64).wrapping_add(7020)).wrapping_add(j as u64 * 144)) as *mut u8);
		v67 = fla((fp as u64).wrapping_add(7024), 144);
		v68 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		stj_u32(v2, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v68, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) }), |j| (((fp as u64).wrapping_add(7024)).wrapping_add(j as u64 * 144)) as *mut u8);
		v73 = fla((fp as u64).wrapping_add(7028), 144);
		v75 = (((v23.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		stj_u32(v2, splat(384u32.wrapping_add(((v75 as u32))) as u32), |j| (((fp as u64).wrapping_add(7028)).wrapping_add(j as u64 * 144)) as *mut u8);
		v79 = fla((fp as u64).wrapping_add(7032), 144);
		v80 = ld_u32(((fp as u64).wrapping_add(7028)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v80, splat(32u32 as u32)), |j| (((fp as u64).wrapping_add(7032)).wrapping_add(j as u64 * 144)) as *mut u8);
		v83 = fla((fp as u64).wrapping_add(7036), 144);
		v84 = ld_u32(((fp as u64).wrapping_add(7032)) as *const u8, iota(0), 144);
		v85 = ld_u32(((fp as u64).wrapping_add(7020)) as *const u8, iota(0), 144);
		v87 = add_r(mul_r(splat(4u32 as u32), v85), splat(7u32 as u32));
		stj_u32(v2, add_r(v84, and_r(v87, splat(((!7u32)) as u32))), |j| (((fp as u64).wrapping_add(7036)).wrapping_add(j as u64 * 144)) as *mut u8);
		v92 = fla((fp as u64).wrapping_add(7040), 144);
		v93 = ld_u32(((fp as u64).wrapping_add(7036)) as *const u8, iota(0), 144);
		v94 = ld_u32(((fp as u64).wrapping_add(7024)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v93, mul_r(splat(8u32 as u32), v94)), |j| (((fp as u64).wrapping_add(7040)).wrapping_add(j as u64 * 144)) as *mut u8);
		v98 = fla((fp as u64).wrapping_add(7044), 144);
		v99 = ld_u32(((fp as u64).wrapping_add(7040)) as *const u8, iota(0), 144);
		stj_u32(v2, add_r(v99, splat(16u32 as u32)), |j| (((fp as u64).wrapping_add(7044)).wrapping_add(j as u64 * 144)) as *mut u8);
		v102 = fla((fp as u64).wrapping_add(14336), 144);
		cpyb((fp as u64).wrapping_add(14336), (fp as u64).wrapping_add(6912), &v2, 144);
		return ;
	}
}

/// `reach`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4226138c877007b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i428409066d1e4230(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = i4226138c877007b4(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i428a495150553654(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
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
	let mut v106: R<2>;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v119: R<2>;
	let mut v124: u64;
	let mut v125: u32;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v51 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
				v65 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v57, v63);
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
				if ((0u32 < v45)) {
					v78 = 0u32;
					'l13: loop {
						'b18: {
							v84 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v85 = a4.wrapping_add(v84);
							v86 = a5.wrapping_add(v84);
							v91 = (((v85.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v119 = bsl_r(v57, ceq_r(v117, R([vdupq_n_u32(0); 2])), splat(if v92 { u32::MAX } else { 0 }));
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
								v124 = v85.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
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
								v135 = a1.wrapping_add((((v78.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v136 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v136 as u64) as *mut u8, 176);
								v139 = (((v135.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v140 = if4d177b29973b08b(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v57, v85, v147);
						if v58 {
							v150 = v78.wrapping_add(1u32);
							if v58 {
								if ((v150 < v45)) {
									v78 = v150;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `ch_kf`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i42a04ba904ef2a7c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v23: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v47: u32;
	let mut v45: u32;
	let mut v53: u32;
	let mut v51: u32;
	let mut v59: u32;
	let mut v57: u32;
	let mut v65: u32;
	let mut v63: u32;
	let mut v71: u32;
	let mut v69: u32;
	let mut v77: u32;
	let mut v75: u32;
	let mut v83: u32;
	let mut v81: u32;
	let mut v89: u32;
	let mut v87: u32;
	let mut v95: u32;
	let mut v93: u32;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u64;
	'b3: {
		v0 = k;
		v23 = (((a1 as u64)) as *const u64).read_unaligned();
		v25 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a1.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a1.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v40 = (fp as u64).wrapping_add(7936);
		core::ptr::copy((a0 as u64) as *const u8, (v40 as u64) as *mut u8, 176);
		if ((v23 == 18446744073709551615u64)) {
			v47 = 4294967295u32;
			break 'b3;
		} else {
			v45 = (v23 as u32);
			v47 = v45;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 18446744073709551615u64)) {
			v53 = 4294967295u32;
			break 'b6;
		} else {
			v51 = (v25 as u32);
			v53 = v51;
			break 'b6;
		}
	}
	'b9: {
		if ((v27 == 18446744073709551615u64)) {
			v59 = 4294967295u32;
			break 'b9;
		} else {
			v57 = (v27 as u32);
			v59 = v57;
			break 'b9;
		}
	}
	'b12: {
		if ((v29 == 18446744073709551615u64)) {
			v65 = 4294967295u32;
			break 'b12;
		} else {
			v63 = (v29 as u32);
			v65 = v63;
			break 'b12;
		}
	}
	'b15: {
		if ((v31 == 18446744073709551615u64)) {
			v71 = 4294967295u32;
			break 'b15;
		} else {
			v69 = (v31 as u32);
			v71 = v69;
			break 'b15;
		}
	}
	'b18: {
		if ((v33 == 18446744073709551615u64)) {
			v77 = 4294967295u32;
			break 'b18;
		} else {
			v75 = (v33 as u32);
			v77 = v75;
			break 'b18;
		}
	}
	'b21: {
		if ((v35 == 18446744073709551615u64)) {
			v83 = 4294967295u32;
			break 'b21;
		} else {
			v81 = (v35 as u32);
			v83 = v81;
			break 'b21;
		}
	}
	'b24: {
		if ((v37 == 18446744073709551615u64)) {
			v89 = 4294967295u32;
			break 'b24;
		} else {
			v87 = (v37 as u32);
			v89 = v87;
			break 'b24;
		}
	}
	'b27: {
		if ((v39 == 18446744073709551615u64)) {
			v95 = 4294967295u32;
			break 'b27;
		} else {
			v93 = (v39 as u32);
			v95 = v93;
			break 'b27;
		}
	}
	v96 = (fp as u64).wrapping_add(14848);
	v97 = v96.wrapping_add(0u64);
	v98 = v40.wrapping_add(0u64);
	core::ptr::copy((v98 as u64) as *const u8, (v97 as u64) as *mut u8, 176);
	(((v96.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v47);
	(((v96.wrapping_add(180u64) as u64)) as *mut u32).write_unaligned(v53);
	(((v96.wrapping_add(184u64) as u64)) as *mut u32).write_unaligned(v59);
	(((v96.wrapping_add(188u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v96.wrapping_add(192u64) as u64)) as *mut u32).write_unaligned(v71);
	(((v96.wrapping_add(196u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v96.wrapping_add(200u64) as u64)) as *mut u32).write_unaligned(v83);
	(((v96.wrapping_add(204u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v96.wrapping_add(208u64) as u64)) as *mut u32).write_unaligned(v95);
	return ;
}

/// `merge_sketch_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i42a164cdd50acee7(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i2db48b42335c0f9a(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `probe_may`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i42bba078202114b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v36: R<2>;
	let mut v74: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v76: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v101: u64;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v111: u32;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<4>;
	let mut v129: R<4>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v143: bool;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v169: u32;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v145: R<4>;
	let mut v158: R<4>;
	let mut v160: R<4>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v166: u32;
	v8 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v23 = if7c502eb9662b5bd(cx, fp.wrapping_add(4096), v8, a0, a1);
	v24 = add64(v23, splat64(432u64 as u64));
	v26 = lda_u32(add64(v24, splat64(24u64 as u64)), v8);
	(v28, v29, v30, v31) = (v8, 0u32, v12, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v32 = any(&v28);
			if v32 {
				v40 = clt_r(splat(v29 as u32), v26);
				v41 = and_r(v28, v40);
				v42 = any(&v41);
				if v42 {
					v46 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v50 = lda_u32(add64(v24, splat64(((v46.wrapping_add(4u32) as u64)) as u64)), v41);
					v55 = lda_u64(add64(v23, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64)) as u64)), v41);
					v58 = lda_u32(add64(v24, splat64(((v46 as u64)) as u64)), v41);
					v60 = cne_r(and_r(v58, splat(16u32 as u32)), splat(0u32 as u32));
					v61 = v60;
					v62 = and_r(v41, v61);
					v63 = add64(a0, splat64(304u64 as u64));
					v64 = lda_u32(v63, v62);
					v66 = and_r(v60, ceq_r(v50, v64));
					v68 = and_r(v66, ne64(v55, splat64(0u64 as u64)));
					(v71, v72, v73) = (v41, 0u32, v68);
					'l7: loop {
						'b12: {
							v74 = any(&v71);
							if v74 {
								v87 = and_r(clt_r(splat(v72 as u32), v50), v73);
								v88 = and_r(v71, v87);
								v89 = any(&v88);
								if v89 {
									v96 = lda_u8(add64(v24, splat64(((v46.wrapping_add(8u32).wrapping_add(v72) as u64)) as u64)), v88);
									v97 = v96;
									v99 = lda_u64(add64(a0, splat64(280u64 as u64)), v88);
									v101 = (4u32.wrapping_mul(v72) as u64);
									v106 = bsl_r(v88, ceq_r(v97, and_r((lo::<2, 4>(shr64(v99, (v101 as u32) % 64))), splat(15u32 as u32))), v73);
									v107 = bic_r(v88, v30);
									v108 = any(&v107);
									if v108 {
										v111 = v72.wrapping_add(1u32);
										(v71, v72, v73) = (v107, v111, v106);
										continue 'l7;
									} else {
										v76 = v106;
										break 'b12;
									}
								} else {
									v76 = v73;
									break 'b12;
								}
							} else {
								v76 = v73;
								break 'b12;
							}
						}
						'b19: {
							v77 = bic_r(v41, v30);
							v79 = ceq_r(v76, R([vdupq_n_u32(0); 2]));
							v80 = and_r(v77, v79);
							v81 = bic_r(v77, v80);
							v82 = bic_r(v81, v30);
							v83 = any(&v82);
							if v83 {
								'b21: {
									v114 = i3275367ae6c266f9(cx, fp.wrapping_add(4096), v82, a0, 0u32);
									v115 = lda_u32(v63, v82);
									v117 = cgt_r(v115, splat(1u32 as u32));
									v118 = and_r(v82, v117);
									v119 = any(&v118);
									if v119 {
										(v140, v141, v142) = (v118, 0u32, splat64(2611923443488327891u64 as u64));
										'l20: loop {
											'b28: {
												v143 = any(&v140);
												if v143 {
													v151 = lda_u32(v63, v140);
													v153 = clt_r(splat(v141 as u32), v151);
													v154 = and_r(v140, v153);
													v155 = any(&v154);
													if v155 {
														v158 = i3275367ae6c266f9(cx, fp.wrapping_add(4096), v154, a0, v141);
														v160 = if3a19ac111e31064(cx, fp.wrapping_add(4096), v154, 0u64, 0u32, v142, v158);
														v161 = bsl_w(v154, v160, v142);
														v162 = bic_r(v154, v30);
														v163 = any(&v162);
														if v163 {
															v166 = v141.wrapping_add(1u32);
															(v140, v141, v142) = (v162, v166, v161);
															continue 'l20;
														} else {
															v145 = v161;
															break 'b28;
														}
													} else {
														v145 = v142;
														break 'b28;
													}
												} else {
													v145 = v142;
													break 'b28;
												}
											}
											v146 = bic_r(v118, v30);
											v147 = icb712607ec6cc54d(cx, fp.wrapping_add(4096), v146, 0u64, 0u32, v145, 24301u64);
											v149 = bsl_w(v146, v147, v114);
											v129 = v149;
											break 'b21;
										}
									} else {
										v129 = v114;
										break 'b21;
									}
								}
								v130 = lo::<2, 4>(v55);
								v132 = iab5a03801773a859(cx, fp.wrapping_add(4096), v82, 0u64, 0u32, v129);
								v133 = i98337874f3e9559a(cx, fp.wrapping_add(4096), v82, v23, v130, v132);
								v135 = ceq_r(v133, splat(0u32 as u32));
								v136 = and_r(v82, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v31);
								v138 = orr_r(v30, v136);
								(v122, v123) = (v138, v137);
								break 'b19;
							} else {
								(v122, v123) = (v30, v31);
								break 'b19;
							}
						}
						v124 = bic_r(v41, v122);
						v125 = any(&v124);
						if v125 {
							v169 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31) = (v124, v169, v122, v123);
							continue 'l1;
						} else {
							(v34, v35) = (v122, v123);
							break 'b6;
						}
					}
				} else {
					(v34, v35) = (v30, v31);
					break 'b6;
				}
			} else {
				(v34, v35) = (v30, v31);
				break 'b6;
			}
		}
		v36 = bic_r(v8, v34);
		return bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v35);
	}
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43119375fb1b7f9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4324c92d323c6c42(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v19: R<2>;
	let mut v50: R<2>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: u32;
	let mut v137: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v164: u32;
	let mut v165: u64;
	let mut v174: u32;
	let mut v175: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: u32;
	let mut v367: u32;
	let mut v369: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v374: u32;
	let mut v375: u64;
	let mut v377: u64;
	let mut v379: u32;
	let mut v380: bool;
	let mut v384: u32;
	let mut v385: bool;
	let mut v388: bool;
	let mut v191: u64;
	let mut v192: u32;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v392: u32;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v206: u32;
	let mut v208: u32;
	let mut v214: u32;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v231: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v237: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v241: bool;
	let mut v286: u32;
	let mut v245: u32;
	let mut v247: u32;
	let mut v251: u32;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: bool;
	let mut v307: R<2>;
	let mut v256: u32;
	let mut v259: u32;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v261: u32;
	let mut v264: u64;
	let mut v265: u32;
	let mut v312: u64;
	let mut v313: u32;
	let mut v268: R<2>;
	let mut v271: R<2>;
	let mut v317: u64;
	let mut v318: u32;
	let mut v324: R<2>;
	let mut v325: R<2>;
	let mut v326: bool;
	let mut v331: u64;
	let mut v328: R<2>;
	let mut v338: R<2>;
	let mut v341: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v329: bool;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u32;
	let mut v350: R<2>;
	let mut v355: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(7936);
	v76 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(24064), v19);
	v78 = (fp as u64).wrapping_add(40960);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ia215259217eebe44(cx, fp.wrapping_add(24064), v19, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i6506bd37c82c5674(cx, fp.wrapping_add(24064), v19, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v101 = v100.wrapping_add(360u64);
			v102 = (((v101 as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v19, v122);
			v124 = bic_r(v19, v123);
			v125 = any(&v124);
			if v125 {
				v128 = cne_r(v115, splat(0u32 as u32));
				v129 = and_r(v124, v128);
				v130 = orr_r(v123, v129);
				v131 = bic_r(v124, v130);
				v132 = any(&v131);
				if v132 {
					'b20: {
						'b19: {
							'b14: {
								v136 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v137 = (((v92 as u64)) as *const u32).read_unaligned();
								if ((v137 == 4u32)) {
									break 'b14;
								} else {
									if ((v137 == 3u32)) {
										break 'b14;
									} else {
										break 'b19;
									}
								}
							}
							v145 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v146 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v131, v75, v145);
							v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v152 = i82b155760a7a5560(cx, fp.wrapping_add(24064), v131, v100, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v148)) as u64)));
							if ((!v152)) {
								break 'b20;
							} else {
								if v132 {
									v164 = (((v89.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v165 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v131, v75, v164);
									(((v165.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
									if ((v137 == 3u32)) {
										break 'b20;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						}
						if v132 {
							v174 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v175 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v131, v75, v174);
							v177 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v178 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v131, v75, v177);
							v179 = v178.wrapping_add(352u64);
							v180 = (((v179 as u64)) as *const u32).read_unaligned();
							if ((v180 == 0u32)) {
								break 'b20;
							} else {
								v185 = v178.wrapping_add(356u64);
								v186 = (((v185 as u64)) as *const u32).read_unaligned();
								if ((v186 != 0u32)) {
									break 'b20;
								} else {
									if v132 {
										v191 = v178.wrapping_add(324u64);
										v192 = (((v191 as u64)) as *const u32).read_unaligned();
										if ((v192 != 0u32)) {
											(((v185 as u64)) as *mut u32).write_unaligned(1u32);
											break 'b20;
										} else {
											if v132 {
												'b47: {
													if v132 {
														(v201, v202, v203, v204) = (v131, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														'l46: loop {
															'b52: {
																v206 = v136.wrapping_mul(8u32).wrapping_add(v202);
																v208 = (((base_on(&v201, (v175.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v214 = (((base_on(&v201, (v175.wrapping_add(((v208.wrapping_add(128u32.wrapping_mul(v206)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((!((v214 != 0u32)))) {
																	(v225, v226) = (v203, v204);
																	break 'b52;
																} else {
																	v231 = any(&v201);
																	if v231 {
																		'b67: {
																			v237 = (((v89.wrapping_add((((2u32.wrapping_add(v202) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v238 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v201, v75, v237);
																			v240 = (((v238.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																			v241 = (v240 == 810440018u32);
																			if v241 {
																				v245 = (((v238.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																				v247 = (((v238.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																				if ((v245 < v247)) {
																					v251 = v245;
																					break 'b67;
																				} else {
																					v251 = v247;
																					break 'b67;
																				}
																			} else {
																				v251 = 0u32;
																				break 'b67;
																			}
																		}
																		'b75: {
																			if v241 {
																				v256 = (((v238.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																				v259 = v256;
																				break 'b75;
																			} else {
																				v259 = 0u32;
																				break 'b75;
																			}
																		}
																		'b82: {
																			v261 = 384u32.wrapping_add(8u32.wrapping_mul(v202));
																			v264 = v178.wrapping_add(((v261.wrapping_add(4u32) as u64)));
																			v265 = (((v264 as u64)) as *const u32).read_unaligned();
																			if ((v259 > 0u32)) {
																				v268 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v203);
																				v271 = v268;
																				break 'b82;
																			} else {
																				v271 = v203;
																				break 'b82;
																			}
																		}
																		'b91: {
																			if ((v251 > v265)) {
																				v274 = bsl_r(v201, splat(if true { u32::MAX } else { 0 }), v204);
																				v277 = v274;
																				break 'b91;
																			} else {
																				v277 = v204;
																				break 'b91;
																			}
																		}
																		if ((v137 == 2u32)) {
																			(((v178.wrapping_add(((v261 as u64))) as u64)) as *mut u32).write_unaligned(v265);
																			(((v264 as u64)) as *mut u32).write_unaligned(v251);
																			(v225, v226) = (v271, v277);
																			break 'b52;
																		} else {
																			(v225, v226) = (v271, v277);
																			break 'b52;
																		}
																	} else {
																		(v225, v226) = (v203, v204);
																		break 'b52;
																	}
																}
															}
															v227 = bic_r(v201, v130);
															v228 = any(&v227);
															if v228 {
																v286 = v202.wrapping_add(1u32);
																if v228 {
																	if ((v286 < 8u32)) {
																		(v201, v202, v203, v204) = (v227, v286, v225, v226);
																		continue 'l46;
																	} else {
																		(v218, v219) = (v225, v226);
																		break 'b47;
																	}
																} else {
																	(v218, v219) = (v225, v226);
																	break 'b47;
																}
															} else {
																(v218, v219) = (v225, v226);
																break 'b47;
															}
														}
													} else {
														(v218, v219) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														break 'b47;
													}
												}
												v220 = bic_r(v131, v130);
												v221 = any(&v220);
												if v221 {
													if ((v137 == 2u32)) {
														break 'b20;
													} else {
														if v221 {
															'b74: {
																v299 = v218;
																v300 = and_r(v220, v299);
																v301 = any(&v300);
																if v301 {
																	(((v185 as u64)) as *mut u32).write_unaligned(2u32);
																	v307 = v300;
																	break 'b74;
																} else {
																	v307 = v50;
																	break 'b74;
																}
															}
															v308 = bic_r(v220, v307);
															v309 = bic_r(v308, v130);
															v310 = any(&v309);
															if v310 {
																'b89: {
																	v312 = v178.wrapping_add(364u64);
																	v313 = (((v312 as u64)) as *const u32).read_unaligned();
																	if ((v313 == 1u32)) {
																		v317 = v178.wrapping_add(372u64);
																		v318 = (((v317 as u64)) as *const u32).read_unaligned();
																		(((v317 as u64)) as *mut u32).write_unaligned(0u32);
																		if ((v318 != 0u32)) {
																			v331 = v178.wrapping_add(368u64);
																			(((v331 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v318));
																			v328 = v309;
																			break 'b89;
																		} else {
																			(((v312 as u64)) as *mut u32).write_unaligned(2u32);
																			v328 = v309;
																			break 'b89;
																		}
																	} else {
																		'b90: {
																			(((v312 as u64)) as *mut u32).write_unaligned(0u32);
																			v324 = ceq_r(v219, R([vdupq_n_u32(0); 2]));
																			v325 = and_r(v309, v324);
																			v326 = any(&v325);
																			if v326 {
																				(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																				v338 = orr_r(v307, v325);
																				v341 = v338;
																				break 'b90;
																			} else {
																				v341 = v307;
																				break 'b90;
																			}
																		}
																		v342 = bic_r(v309, v341);
																		v343 = bic_r(v342, v130);
																		v328 = v343;
																		break 'b89;
																	}
																}
																v329 = any(&v328);
																if v329 {
																	v345 = (((v179 as u64)) as *const u32).read_unaligned();
																	if ((v345 >= 1024u32)) {
																		(((v185 as u64)) as *mut u32).write_unaligned(1u32);
																		{ let mut b = bits(&v328); if b != 0 { let a = [(v191 as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																		(((v101 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																		break 'b20;
																	} else {
																		if v329 {
																			v355 = (((v179 as u64)) as *const u32).read_unaligned();
																			(((v179 as u64)) as *mut u32).write_unaligned(v355.wrapping_add(1u32));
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
					v141 = bic_r(v131, v130);
					v142 = any(&v141);
					if v142 {
						v361 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v362 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v141, v75, v361);
						v364 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v366 = 320u32.wrapping_add(4u32.wrapping_mul(v364));
						v367 = v366.wrapping_add(4u32);
						v369 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						if ((v367 <= v369)) {
							'b39: {
								v374 = (((v89.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v375 = if4d177b29973b08b(cx, fp.wrapping_add(24064), v141, v75, v374);
								v377 = v375.wrapping_add(((v366 as u64)));
								v379 = (((v362.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v380 = (v379 != 0u32);
								if v380 {
									v384 = (((v362.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									v385 = (v384 == 0u32);
									v388 = v385;
									break 'b39;
								} else {
									v388 = v380;
									break 'b39;
								}
							}
							v389 = splat(if v388 { u32::MAX } else { 0 });
							v390 = bic_r(v141, v389);
							v392 = (words2(bsl_r(v390, splat(0u32 as u32), splat(1u32 as u32)))[first(&v141) & 7] as u32);
							(((v377 as u64)) as *mut u32).write_unaligned(v392);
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

