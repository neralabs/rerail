//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `replaced_one`, called.
pub(super) unsafe extern "C" fn i5aaf1201580c5dc9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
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
	let mut v320: R<2>;
	let mut v259: R<2>;
	let mut v260: u32;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: u64;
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
	let mut v330: R<2>;
	let mut v331: R<4>;
	let mut v333: R<2>;
	let mut v334: bool;
	let mut v353: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = mul64(splat64(4u64 as u64), cat_w(a3, R([vdupq_n_u32(0); 2])));
		v26 = lda_u32_o(add64(splat64(a2 as u64), add64(splat64(v20 as u64), v22)), v2);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = lda_u32_o(add64(splat64(a2 as u64), add64(splat64(v33 as u64), v22)), v30);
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
									v61 = fla((fp as u64).wrapping_add(7680), 384);
									v62 = fla((fp as u64).wrapping_add(19968), 384);
									i0aafded46bb23e83(cx, fp.wrapping_add(45568), v40[0], v40[1], a0, a1, a2, a3[0], a3[1], a5);
									v64 = fla((fp as u64).wrapping_add(65024), 384);
									cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(65024), &v40, 384);
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19968), &v40, 384);
									v67 = i05f4473db8dbb2a9(cx, fp.wrapping_add(45568), v40[0], v40[1], v61[0], v61[1], v61[2], v61[3]);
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
														v86 = i93f6368b90abfb91(cx, fp.wrapping_add(45568), v82[0], v82[1], a0, a1, v71[0], v71[1], a2, a3[0], a3[1], a5);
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
																					v108 = { let c0: R<2> = splat(a1 as u32); let c1: R<2> = splat(v106 as u32); ib1bfd41682c3cedf(cx, fp.wrapping_add(45568), v105[0], v105[1], a0, c0[0], c0[1], v71[0], v71[1], c1[0], c1[1]) };
																					ib942ec8444602145(cx, fp.wrapping_add(45568), v105[0], v105[1], a6, v107[0], v107[1], v106, v108[0], v108[1], v108[2], v108[3]);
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
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v116 as u64), mul64(splat64(4u64 as u64), cat_w(v114, R([vdupq_n_u32(0); 2]))))), v113, splat((-1i64 as i32) as u32));
																	i905390f6468ad415(cx, fp.wrapping_add(47104), v113[0], v113[1], a6, v114[0], v114[1], (-1i64 as i32));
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
														v138 = i05f4473db8dbb2a9(cx, fp.wrapping_add(45568), v96[0], v96[1], v61[0], v61[1], v61[2], v61[3]);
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
											v152 = i7a48aae16f2fc846(cx, fp.wrapping_add(45568), v51[0], v51[1], a2, a3[0], a3[1], v151);
											ib942ec8444602145(cx, fp.wrapping_add(45568), v51[0], v51[1], a6, a7[0], a7[1], v151, v152[0], v152[1], v152[2], v152[3]);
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
							sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v156 as u64), mul64(splat64(4u64 as u64), cat_w(a7, R([vdupq_n_u32(0); 2]))))), v51, splat((1i64 as i32) as u32));
							i905390f6468ad415(cx, fp.wrapping_add(47104), v51[0], v51[1], a6, a7[0], a7[1], (1i64 as i32));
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
						v178 = fla((fp as u64).wrapping_add(7424), 384);
						v179 = fla((fp as u64).wrapping_add(19712), 384);
						i0aafded46bb23e83(cx, fp.wrapping_add(45568), v51[0], v51[1], a0, a1, a2, a3[0], a3[1], a5);
						v181 = fla((fp as u64).wrapping_add(65024), 384);
						cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(65024), &v51, 384);
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19712), &v51, 384);
						v184 = i05f4473db8dbb2a9(cx, fp.wrapping_add(45568), v51[0], v51[1], v178[0], v178[1], v178[2], v178[3]);
						(v187, v188, v189, v190) = (v51, v184, v50, v49);
						'l28: loop {
							'b42: {
								v191 = any(&v187);
								if v191 {
									v199 = cne_r(v188, splat(4294967295u32 as u32));
									v200 = and_r(v187, v199);
									v201 = any(&v200);
									if v201 {
										v204 = i93f6368b90abfb91(cx, fp.wrapping_add(45568), v200[0], v200[1], a0, a1, v188[0], v188[1], a2, a3[0], a3[1], a4);
										v205 = v204;
										v206 = and_r(v200, v205);
										v207 = bsl_r(v206, splat(0u32 as u32), v189);
										v208 = orr_r(v190, v206);
										v209 = bic_r(v200, v208);
										v210 = any(&v209);
										if v210 {
											v213 = i05f4473db8dbb2a9(cx, fp.wrapping_add(45568), v209[0], v209[1], v178[0], v178[1], v178[2], v178[3]);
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
										v219 = fla((fp as u64).wrapping_add(32256), 384);
										i0aafded46bb23e83(cx, fp.wrapping_add(45568), v195[0], v195[1], a0, a1, a2, a3[0], a3[1], a5);
										cpyb((fp as u64).wrapping_add(32256), (fp as u64).wrapping_add(65024), &v195, 384);
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(32256), &v195, 384);
										v223 = i05f4473db8dbb2a9(cx, fp.wrapping_add(45568), v195[0], v195[1], v178[0], v178[1], v178[2], v178[3]);
										(v229, v230, v231) = (v195, v223, splat(0u32 as u32));
										'l66: loop {
											v232 = any(&v229);
											if v232 {
												v235 = cne_r(v230, splat(4294967295u32 as u32));
												v236 = and_r(v229, v235);
												v237 = any(&v236);
												if v237 {
													'b92: {
														v240 = i93f6368b90abfb91(cx, fp.wrapping_add(45568), v236[0], v236[1], a0, a1, v230[0], v230[1], a2, a3[0], a3[1], a5);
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
																					v262 = iecd12a3544e560e0(cx, fp.wrapping_add(45568), v259[0], v259[1], a0, a1, v230[0], v230[1], v260);
																					ib942ec8444602145(cx, fp.wrapping_add(45568), v259[0], v259[1], a6, v261[0], v261[1], v260, v262[0], v262[1], v262[2], v262[3]);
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
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v270 as u64), mul64(splat64(4u64 as u64), cat_w(v268, R([vdupq_n_u32(0); 2]))))), v267, splat((-1i64 as i32) as u32));
																	i905390f6468ad415(cx, fp.wrapping_add(47104), v267[0], v267[1], a6, v268[0], v268[1], (-1i64 as i32));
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
														v292 = i05f4473db8dbb2a9(cx, fp.wrapping_add(45568), v250[0], v250[1], v178[0], v178[1], v178[2], v178[3]);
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
												v296 = (fp as u64).wrapping_add(51456);
												i03f375d68c48174a(cx, fp.wrapping_add(54784), v195[0], v195[1], a0, a1);
												v298 = (fp as u64).wrapping_add(63488);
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
														v307 = i40bd42117eb807f7(cx, fp.wrapping_add(45568), v195[0], v195[1], a0, a1, v305);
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
																					v331 = i54cf40f670bbb7b9(cx, fp.wrapping_add(45568), v328[0], v328[1], a0, a1, v305, v329);
																					ib942ec8444602145(cx, fp.wrapping_add(45568), v328[0], v328[1], a6, v330[0], v330[1], v329, v331[0], v331[1], v331[2], v331[3]);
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
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v339 as u64), mul64(splat64(4u64 as u64), cat_w(v337, R([vdupq_n_u32(0); 2]))))), v336, splat((-1i64 as i32) as u32));
																	i905390f6468ad415(cx, fp.wrapping_add(47104), v336[0], v336[1], a6, v337[0], v337[1], (-1i64 as i32));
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
														v376 = i7a48aae16f2fc846(cx, fp.wrapping_add(45568), v195[0], v195[1], a2, a3[0], a3[1], v374);
														ib942ec8444602145(cx, fp.wrapping_add(45568), v195[0], v195[1], a6, v375[0], v375[1], v374, v376[0], v376[1], v376[2], v376[3]);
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
										sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v381 as u64), mul64(splat64(4u64 as u64), cat_w(v379, R([vdupq_n_u32(0); 2]))))), v195, splat((1i64 as i32) as u32));
										i905390f6468ad415(cx, fp.wrapping_add(47104), v195[0], v195[1], a6, v379[0], v379[1], (1i64 as i32));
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

/// `wave_filter_scan_items`'s chunk of every lane.
pub(super) unsafe fn i5ab1d009b97af29f(cx: Cx) {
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
	ia28b0e933ede5287(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_lost`, called.
pub(super) unsafe extern "C" fn i5ac82092f7cac150(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v22: bool;
	let mut v24: u32;
	let mut v25: bool;
	let mut v28: bool;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v22 = (((v20 as i32)) < (0i64 as i32));
		if v22 {
			v24 = i40c9d71cc9c50cc6(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3, a4);
			v25 = (v24 == 4294967295u32);
			v28 = v25;
			break 'b3;
		} else {
			v28 = v22;
			break 'b3;
		}
	}
	return v28;
}

/// `wv_pcol`, called.
pub(super) unsafe extern "C" fn i5aecb77b0e77bbdc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v65: R<2>;
	let mut v73: u32;
	let mut v76: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35) = (0u32, v5, v15);
					'l6: loop {
						'b12: {
							v39 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))));
							v43 = (((v19.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v46 = (((v19.wrapping_add(((v39 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v46 == 2u32)) {
								if ((((v43 & 255u32)) == v21)) {
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v65 = orr_r(v34, v0);
										(v68, v69) = (v65, v33);
										break 'b12;
									} else {
										(v68, v69) = (v34, v35);
										break 'b12;
									}
								} else {
									(v68, v69) = (v34, v35);
									break 'b12;
								}
							} else {
								(v68, v69) = (v34, v35);
								break 'b12;
							}
						}
						v70 = bic_r(v0, v68);
						v71 = any(&v70);
						if v71 {
							v73 = v33.wrapping_add(1u32);
							if v71 {
								v76 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v73 < v76)) {
									(v33, v34, v35) = (v73, v68, v69);
									continue 'l6;
								} else {
									(v49, v50) = (v68, v69);
									break 'b7;
								}
							} else {
								(v49, v50) = (v68, v69);
								break 'b7;
							}
						} else {
							(v49, v50) = (v68, v69);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v5, v15);
					break 'b7;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = if any(&v51) { 4294967295u32 } else { v50 };
			v31 = v52;
			break 'b3;
		}
	}
	return v31;
}

/// `plan_lines_fold_items`'s chunk of every lane.
pub(super) unsafe fn i5b121a6505efacdc(cx: Cx) {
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
	ia344501351b219ca(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wave_gate_pick_items_inner`, called.
pub(super) unsafe extern "C" fn i5b20f1e2586a9db1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = icc668b942b358a25(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_count`'s chunk of every lane.
pub(super) unsafe fn i5b2f8ed32c22f22d(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(528);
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
	iaf03a8862b879d81(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `runs_first`, called.
pub(super) unsafe extern "C" fn i5b37282703765567(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v33: R<2>;
	'b3: {
		v2 = k;
		v8 = (l64(a0)[first(&v2) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v2, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(616u64 as u64)), v2);
			v17 = add64(a0, v15);
			v19 = lda_u64(add64(a0, splat64(608u64 as u64)), v2);
			v25 = lda_u32_o(add64(a0, add64(v19, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 2]))))), v2);
			v29 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let a = l64(add64(v17, mul64(cat_w(v25, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))));   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v31 = ceq_r(v29, add_r(a1, splat(1u32 as u32)));
			v35 = v31;
			break 'b3;
		} else {
			v33 = i545c1577494af274(cx, fp.wrapping_add(0), v2[0], v2[1], v8, a1[0], a1[1]);
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `clif_f17_number`, called.
pub(super) unsafe extern "C" fn i5b4a10b163ba720a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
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
		v37 = ia8e0026196548ce1(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v19, a3, 1u32);
		v38 = (v37 as u32);
		v43 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v38 < v43)) {
			v46 = v38;
			break 'b6;
		} else {
			v49 = v38.wrapping_sub(v43);
			v54 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v56 = v43.wrapping_add(v49.wrapping_mul(v54));
			v57 = i340dd3e6559016d7(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, 0u32, a3);
			v58 = v56.wrapping_add(v57);
			v46 = v58;
			break 'b6;
		}
	}
	return v46;
}

/// `sk_vput`, called.
pub(super) unsafe extern "C" fn i5b6c18df1f1fbd69(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v9: R<2>;
	let mut v10: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v11: R<2>;
	let mut v13: R<4>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = add_r(v9, splat(1u32 as u32));
				v13 = add64(splat64(a0 as u64), cat_w(v9, R([vdupq_n_u32(0); 2])));
				{ let i = words2(v9); stj_u8(v2, splat(((((v10 | 128u64)) as u8)) as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v17 = any(&v2);
				if v17 {
					v29 = v10.wrapping_shr(7u64 as u32);
					if v17 {
						if ((v29 >= 128u64)) {
							(v9, v10) = (v11, v29);
							continue 'l3;
						} else {
							(v19, v20) = (v11, v29);
							break 'b4;
						}
					} else {
						(v19, v20) = (v11, v29);
						break 'b4;
					}
				} else {
					(v19, v20) = (v11, v10);
					break 'b4;
				}
			}
		} else {
			(v19, v20) = (a1, a2);
			break 'b4;
		}
	}
	v21 = add_r(v19, splat(1u32 as u32));
	v23 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
	stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v19, 1, v2, splat(((v20 as u8)) as u32));
	return v21;
}

/// `consolidate_encsum_items_inner`, called.
pub(super) unsafe extern "C" fn i5b6cf4e8ebd43cb3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v142 = i0cc7e20eb88b7d49(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `semi_change_header_items_inner`, called.
pub(super) unsafe extern "C" fn i5b82d15a95919d2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

/// `po_waits`, called.
pub(super) unsafe extern "C" fn i5bbd45179282c4c2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v4: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<4>;
	let mut v28: R<2>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v36: R<2>;
	let mut v42: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: bool;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v120: u32;
	let mut v91: R<2>;
	let mut v92: u64;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<4>;
	let mut v103: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: u32;
	'b4: {
		v4 = k;
		v16 = lda_u64(a1, v4);
		v17 = add64(a1, splat64(72u64 as u64));
		v18 = i6b7262bd3e717b37(cx, fp.wrapping_add(13824), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], v16[0], v16[1], v16[2], v16[3], v17[0], v17[1], v17[2], v17[3], a2[0], a2[1]);
		v19 = lda_u64(a1, v4);
		v20 = ib1f010b65757737c(cx, fp.wrapping_add(13824), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], v19[2], v19[3], v17[0], v17[1], v17[2], v17[3], v18[0], v18[1]);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 2]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			v27 = lda_u64(a1, v24);
			v28 = ib7d11ee9ee3100c4(cx, fp.wrapping_add(13824), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], v27[0], v27[1], v27[2], v27[3], v17[0], v17[1], v17[2], v17[3], v18[0], v18[1]);
			v29 = lda_u64(a1, v24);
			v33 = lda_u32_o(add64(v29, cat_w(add_r(v28, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v24);
			(v38, v39, v40, v41) = (v24, 0u32, v23, splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v33);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							'b13: {
								v55 = lda_u64(a1, v51);
								v56 = add_r(v28, splat(40u32 as u32));
								v61 = lda_u64(add64(v55, cat_w(add_r(v56, splat(8u32.wrapping_mul(v39) as u32)), R([vdupq_n_u32(0); 2]))), v51);
								v62 = ia67e7776c038935f(cx, fp.wrapping_add(13824), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v61[0], v61[1], v61[2], v61[3], a3[0], a3[1], a3[2], a3[3]);
								v63 = v62;
								v64 = and_r(v51, v63);
								v65 = bic_r(v51, v64);
								v66 = bic_r(v65, v40);
								v67 = any(&v66);
								if v67 {
									(v77, v78, v79, v80) = (v66, 0u32, v41, v40);
									'l12: loop {
										v81 = any(&v77);
										if v81 {
											v84 = lda_u32(add64(a1, splat64(52u64 as u64)), v77);
											v86 = clt_r(splat(v78 as u32), v84);
											v87 = and_r(v77, v86);
											v88 = any(&v87);
											if v88 {
												'b22: {
													v91 = cne_r(splat(v78 as u32), a2);
													v92 = (v78 as u64);
													v96 = and_r(v91, eq64(and_r(shr64(a3, (v92 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
													v97 = v96;
													v98 = and_r(v87, v97);
													v99 = any(&v98);
													if v99 {
														v102 = lda_u64(a1, v98);
														v103 = lda_u64(a1, v98);
														v104 = { let c0: R<2> = splat(v78 as u32); i6b7262bd3e717b37(cx, fp.wrapping_add(13824), v98[0], v98[1], a0[0], a0[1], a0[2], a0[3], v103[0], v103[1], v103[2], v103[3], v17[0], v17[1], v17[2], v17[3], c0[0], c0[1]) };
														v105 = ia94a8f1752c21d44(cx, fp.wrapping_add(13824), v98[0], v98[1], a0[0], a0[1], a0[2], a0[3], v102[0], v102[1], v102[2], v102[3], v17[0], v17[1], v17[2], v17[3], v104[0], v104[1], v61[0], v61[1], v61[2], v61[3]);
														v106 = bsl_r(v98, v105, v96);
														v109 = v106;
														break 'b22;
													} else {
														v109 = v96;
														break 'b22;
													}
												}
												v110 = v109;
												v111 = and_r(v87, v110);
												v112 = bsl_r(v111, splat(if true { u32::MAX } else { 0 }), v79);
												v113 = orr_r(v80, v111);
												v114 = bic_r(v87, v113);
												v115 = any(&v114);
												if v115 {
													v117 = v78.wrapping_add(1u32);
													(v77, v78, v79, v80) = (v114, v117, v112, v113);
													continue 'l12;
												} else {
													(v72, v73) = (v113, v112);
													break 'b13;
												}
											} else {
												(v72, v73) = (v80, v79);
												break 'b13;
											}
										} else {
											(v72, v73) = (v80, v79);
											break 'b13;
										}
									}
								} else {
									(v72, v73) = (v40, v41);
									break 'b13;
								}
							}
							v74 = bic_r(v51, v72);
							v75 = any(&v74);
							if v75 {
								v120 = v39.wrapping_add(1u32);
								(v38, v39, v40, v41) = (v74, v120, v72, v73);
								continue 'l3;
							} else {
								(v44, v45) = (v72, v73);
								break 'b9;
							}
						} else {
							(v44, v45) = (v40, v41);
							break 'b9;
						}
					} else {
						(v44, v45) = (v40, v41);
						break 'b9;
					}
				}
				v46 = bic_r(v24, v44);
				v47 = bsl_r(v46, splat(if false { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v36 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v36;
}

/// `wv_run_get`, called.
pub(super) unsafe extern "C" fn i5bc228d4a52edd40(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: i64;
	v0 = k;
	v9 = (((a1 as u64)) as *const u64).read_unaligned();
	v11 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
	v16 = (((v9.wrapping_add((((v11.wrapping_add(a2) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v17 = ifb64803d849ff25c(cx, fp.wrapping_add(16896), v0[0], v0[1], a0, v16);
	v19 = i1f8f171825f4db07(cx, fp.wrapping_add(8704), v0[0], v0[1], v17, ((a3 & 268435455u32)), a4);
	return v19;
}

/// `order_fences_inner`, called.
pub(super) unsafe extern "C" fn i5be2eeed9c8dcecf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v4: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v109: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: R<2>;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	v4 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7936);
	v53 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(30208), v4[0], v4[1]);
	v55 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(30208), v4[0], v4[1], a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(30208), v4[0], v4[1], v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v4, v99);
			v101 = bic_r(v4, v100);
			v102 = any(&v101);
			if v102 {
				v104 = fla((fp as u64).wrapping_add(19968), 144);
				v105 = fla((fp as u64).wrapping_add(24576), 144);
				i1970eeaf9b2c3555(cx, fp.wrapping_add(30208), v101[0], v101[1], v52, v66, v69);
				v107 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v101, 144);
				v109 = add64(v104, splat64(0u64 as u64));
				cpy(at((fp as u64).wrapping_add(19968).wrapping_add(0u64), iota(0), 144), at((fp as u64).wrapping_add(24576).wrapping_add(0u64), iota(0), 144), &v101, 80);
				v113 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(80u64)) as *const u8, iota(0), 144);
				v115 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(120u64)) as *const u8, iota(0), 144);
				v117 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(124u64)) as *const u8, iota(0), 144);
				v119 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = ifb64803d849ff25c(cx, fp.wrapping_add(30208), v101[0], v101[1], v52, v119);
				v122 = add_r(v117, mul_r(splat(8u32 as u32), v92));
				v124 = add64(splat64(v120 as u64), cat_w(v122, R([vdupq_n_u32(0); 2])));
				v127 = add_r(v115, mul_r(mul_r(splat(4u32 as u32), v92), splat(64u32 as u32)));
				v130 = ldg_u32_o((0u64.wrapping_add((v120 as u64))) as *const u8, ix_on(v101, v127), 1);
				v131 = ief75dd37d7f8eca2(cx, fp.wrapping_add(30208), v101[0], v101[1], v104[0], v104[1], v104[2], v104[3], v130[0], v130[1], v113[0], v113[1]);
				stg_u64_o((0u64.wrapping_add((v120 as u64))) as *mut u8, v122, 1, v101, v131);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `probe_of_key`, called.
pub(super) unsafe extern "C" fn i5c0b1c86604ccbed(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v16: R<4>;
	let mut v31: u64;
	let mut v36: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v39: u32;
	let mut v43: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v26 = clt_r(splat(v12 as u32), a4);
				v27 = and_r(v11, v26);
				v28 = any(&v27);
				if v28 {
					v31 = (v12 as u64);
					v36 = bsl_w(v27, orr_r(v13, splat64(v31.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v28 {
						v39 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v27, v39, v36);
						continue 'l1;
					} else {
						v16 = v36;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		'b11: {
			v17 = fla((fp as u64).wrapping_add(38656), 384);
			v18 = fla((fp as u64).wrapping_add(50944), 384);
			v19 = (l64(a0)[first(&v1) & 7] as u64);
			v21 = eq64(a0, splat64(v19 as u64));
			v22 = bic_r(v1, v21);
			v23 = any(&v22);
			if v23 {
				i3acaf5aa45bacea9(cx, fp.wrapping_add(75776), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
				v43 = fla((fp as u64).wrapping_add(94208), 384);
				cpyb((fp as u64).wrapping_add(50944), (fp as u64).wrapping_add(94208), &v1, 384);
				break 'b11;
			} else {
				i0a059042abc427f2(cx, fp.wrapping_add(75776), v1[0], v1[1], v19, a1[0], a1[1]);
				v47 = fla((fp as u64).wrapping_add(94208), 384);
				cpyb((fp as u64).wrapping_add(50944), (fp as u64).wrapping_add(94208), &v1, 384);
				break 'b11;
			}
		}
		cpyb((fp as u64).wrapping_add(38656), (fp as u64).wrapping_add(50944), &v1, 384);
		v51 = fla((fp as u64).wrapping_add(38960), 384);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38960)).wrapping_add(j as u64 * 384)) as *mut u8);
		v53 = fla((fp as u64).wrapping_add(38832), 384);
		stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(38832)).wrapping_add(j as u64 * 384)) as *mut u8);
		v55 = fla((fp as u64).wrapping_add(38952), 384);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38952)).wrapping_add(j as u64 * 384)) as *mut u8);
		v57 = fla((fp as u64).wrapping_add(38936), 384);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38936)).wrapping_add(j as u64 * 384)) as *mut u8);
		v59 = fla((fp as u64).wrapping_add(38944), 384);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38944)).wrapping_add(j as u64 * 384)) as *mut u8);
		v61 = fla((fp as u64).wrapping_add(63488), 384);
		cpyb((fp as u64).wrapping_add(63488), (fp as u64).wrapping_add(38656), &v1, 384);
		v63 = fla((fp as u64).wrapping_add(6912), 384);
		cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(63488), &v1, 384);
		v65 = fla((fp as u64).wrapping_add(19456), 384);
		cpyb((fp as u64).wrapping_add(19456), (fp as u64).wrapping_add(6912), &v1, 384);
		return ;
	}
}

/// `merge_seal_items`'s chunk of every lane.
pub(super) unsafe fn i5c0e798d91963586(cx: Cx) {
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
	iaa4b5c82991fbfd7(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_t_hop`, called.
pub(super) unsafe extern "C" fn i5c2ed72caaa2a46c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v12: u32;
	let mut v15: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v31: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v0 = k;
		if ((a3 == 4294967295u32)) {
			v14 = 4294967295u32;
			break 'b3;
		} else {
			v12 = a3.wrapping_add(1u32);
			v14 = v12;
			break 'b3;
		}
	}
	v15 = (a3 as u64);
	v19 = lt64(splat64(4294967295u64 as u64), add64(splat64(v15 as u64), cat_w(a4, R([vdupq_n_u32(0); 2]))));
	v20 = bic_r(v0, v19);
	v22 = bsl_r(v20, add_r(splat(a3 as u32), a4), splat(4294967295u32 as u32));
	v24 = clt_r(v22, splat(v14 as u32));
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, splat(v14 as u32));
	v31 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v33 = clt_r(v26, splat(v31 as u32));
	v34 = bic_r(v0, v33);
	v35 = bsl_r(v34, splat(v31 as u32), v26);
	v37 = clt_r(v35, splat(v14 as u32));
	v38 = bic_r(v0, v37);
	return bsl_r(v38, v35, splat(v14 as u32));
}

/// `merge_enc`'s chunk of every lane.
pub(super) unsafe fn i5c6e34f5586e5b6f(cx: Cx) {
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
	i31ff556aa120bf8a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `chains_scan_inner`, called.
pub(super) unsafe extern "C" fn i5c70ec341c5cda57(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v14: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v147: u32;
	let mut v148: u32;
	let mut v149: u32;
	let mut v150: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v134: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v203: u32;
	let mut v179: u32;
	let mut v157: u32;
	let mut v163: u32;
	let mut v176: u32;
	let mut v182: u32;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: u32;
	let mut v190: u32;
	let mut v191: u32;
	let mut v192: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: bool;
	let mut v166: u32;
	let mut v177: u32;
	let mut v168: u32;
	let mut v218: u32;
	let mut v219: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v229: u32;
	let mut v298: u32;
	let mut v250: u32;
	let mut v251: u32;
	let mut v274: u32;
	let mut v238: u32;
	let mut v239: u32;
	let mut v240: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v266: u32;
	let mut v304: u32;
	let mut v258: u32;
	v14 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(25600), v14[0], v14[1]);
	v69 = (fp as u64).wrapping_add(42496);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i21caf6f2fed31640(cx, fp.wrapping_add(25600), v14[0], v14[1], a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25600), v14[0], v14[1], v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v14, v113);
			v115 = bic_r(v14, v114);
			v116 = any(&v115);
			if v116 {
				'b14: {
					v119 = (((v80.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v120 = ifb64803d849ff25c(cx, fp.wrapping_add(25600), v115[0], v115[1], v66, v119);
					v121 = i103c4b37073a23c7(cx, fp.wrapping_add(25600), v115[0], v115[1], v66, v83);
					if v116 {
						if ((0u32 < v121)) {
							(v124, v125, v126, v127, v128) = (0u32, 0u32, 0u32, 0u32, 0u32);
							'l15: loop {
								'b25: {
									v130 = 2560u32.wrapping_add(24u32.wrapping_mul(v124));
									v134 = (((v120.wrapping_add(((v130.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v138 = (((v120.wrapping_add(((v130.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
									v139 = v125.wrapping_add(v134);
									v142 = (((v120.wrapping_add(((v130 as u64))) as u64)) as *const u32).read_unaligned();
									v144 = v126.wrapping_add(v134.wrapping_mul(v142));
									if ((v134 > 0u32)) {
										v157 = (v138 & 65535u32);
										if ((v157 > v127)) {
											v163 = v157;
											break 'b25;
										} else {
											v163 = v127;
											break 'b25;
										}
									} else {
										v163 = v127;
										break 'b25;
									}
								}
								v166 = v128.wrapping_add(v134.wrapping_mul(v138.wrapping_shr(16u32 as u32)));
								if v116 {
									v168 = v124.wrapping_add(1u32);
									if v116 {
										if ((v168 < v121)) {
											(v124, v125, v126, v127, v128) = (v168, v139, v144, v163, v166);
											continue 'l15;
										} else {
											(v147, v148, v149, v150) = (v166, v139, v144, v163);
											break 'b14;
										}
									} else {
										(v147, v148, v149, v150) = (v166, v139, v144, v163);
										break 'b14;
									}
								} else {
									(v147, v148, v149, v150) = (v166, v139, v144, v163);
									break 'b14;
								}
							}
						} else {
							(v147, v148, v149, v150) = (0u32, 0u32, 0u32, 0u32);
							break 'b14;
						}
					} else {
						(v147, v148, v149, v150) = (0u32, 0u32, 0u32, 0u32);
						break 'b14;
					}
				}
				'b22: {
					if v116 {
						v203 = 2u32.wrapping_mul(v147.wrapping_add(v148));
						if ((16u32 < v203)) {
							v176 = 16u32;
							'l26: loop {
								v177 = v176.wrapping_mul(2u32);
								if v116 {
									if ((v177 < v203)) {
										v176 = v177;
										continue 'l26;
									} else {
										v179 = v177;
										break 'b22;
									}
								} else {
									v179 = v177;
									break 'b22;
								}
							}
						} else {
							v179 = 16u32;
							break 'b22;
						}
					} else {
						v179 = 16u32;
						break 'b22;
					}
				}
				v182 = 2560u32.wrapping_add(24u32.wrapping_mul(v121)).wrapping_add(7u32);
				v183 = (!7u32);
				v184 = (v182 & v183);
				v186 = (((v120.wrapping_add(588u64) as u64)) as *const u32).read_unaligned();
				v188 = v184.wrapping_add(168u32.wrapping_mul(v186));
				v190 = v188.wrapping_add(8u32.wrapping_mul(v179));
				v191 = 4u32.wrapping_mul(v148);
				v192 = v190.wrapping_add(v191);
				v195 = (v192.wrapping_add(v191).wrapping_add(7u32) & v183);
				v197 = v195.wrapping_add(4u32.wrapping_mul(v149));
				v199 = i03eb0679bee478b4(cx, fp.wrapping_add(25600), v115[0], v115[1], v91, 11u32, ((v197 as u64)));
				if ((!v199)) {
					return ;
				} else {
					if v116 {
						'b45: {
							if v116 {
								if ((0u32 < v121)) {
									(v218, v219, v220) = (0u32, 0u32, v195);
									'l46: loop {
										'b56: {
											v222 = 2560u32.wrapping_add(24u32.wrapping_mul(v218));
											v224 = v120.wrapping_add(((v222 as u64)));
											v225 = (((v224 as u64)) as *const u32).read_unaligned();
											v229 = (((v120.wrapping_add(((v222.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v224 as u64)) as *mut u32).write_unaligned(v219);
											if v116 {
												if ((0u32 < v229)) {
													(v238, v239, v240) = (v219, v220, 0u32);
													'l58: loop {
														(((v120.wrapping_add(((v190.wrapping_add(4u32.wrapping_mul(v238)) as u64))) as u64)) as *mut u32).write_unaligned(v239);
														v246 = v238.wrapping_add(1u32);
														v248 = v239.wrapping_add(4u32.wrapping_mul(v225));
														if v116 {
															v258 = v240.wrapping_add(1u32);
															if v116 {
																if ((v258 < v229)) {
																	(v238, v239, v240) = (v246, v248, v258);
																	continue 'l58;
																} else {
																	(v250, v251) = (v246, v248);
																	break 'b56;
																}
															} else {
																(v250, v251) = (v246, v248);
																break 'b56;
															}
														} else {
															(v250, v251) = (v246, v248);
															break 'b56;
														}
													}
												} else {
													(v250, v251) = (v219, v220);
													break 'b56;
												}
											} else {
												(v250, v251) = (v219, v220);
												break 'b56;
											}
										}
										if v116 {
											v266 = v218.wrapping_add(1u32);
											if v116 {
												if ((v266 < v121)) {
													(v218, v219, v220) = (v266, v250, v251);
													continue 'l46;
												} else {
													break 'b45;
												}
											} else {
												break 'b45;
											}
										} else {
											break 'b45;
										}
									}
								} else {
									break 'b45;
								}
							} else {
								break 'b45;
							}
						}
						'b53: {
							if v116 {
								v298 = 2u32.wrapping_mul(v179);
								if ((0u32 < v298)) {
									v274 = 0u32;
									'l57: loop {
										(((v120.wrapping_add(((v188.wrapping_add(4u32.wrapping_mul(v274)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v116 {
											v304 = v274.wrapping_add(1u32);
											if v116 {
												if ((v304 < v298)) {
													v274 = v304;
													continue 'l57;
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
								} else {
									break 'b53;
								}
							} else {
								break 'b53;
							}
						}
						(((v120.wrapping_add(480u64) as u64)) as *mut u32).write_unaligned(v121);
						(((v120.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(v148);
						(((v120.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(v150);
						(((v120.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(v179);
						(((v120.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned(v188);
						(((v120.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned(v190);
						(((v120.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned(v192);
						(((v120.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned(v197);
						return ;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `wv_end_rel`, called.
pub(super) unsafe extern "C" fn i5c9181b89f9f7346(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	'b5: {
		v2 = k;
		v13 = (l64(a0)[first(&v2) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = (l64(a1)[first(&v2) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v2, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v2) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v2, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v30 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v2);
			v37 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v30, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
			v39 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v2);
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 2]))), v2);
			v48 = lda_u32_o(add64(a0, cat_w(add_r(v44, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
			v50 = ceq_r(v48, splat(0u32 as u32));
			v51 = bic_r(v2, v50);
			v52 = any(&v51);
			if v52 {
				v58 = { let c0: R<2> = splat(a4 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(2048), v51[0], v51[1], a0[0], a0[1], a0[2], a0[3], v37[0], v37[1], c0[0], c0[1]) };
				v62 = lda_u32_o(add64(a0, cat_w(add_r(v58, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v63 = id283bf94ed8b0df3(cx, fp.wrapping_add(2048), v51[0], v51[1], a1[0], a1[1], a1[2], a1[3], v62[0], v62[1]);
				v64 = bsl_r(v51, v63, splat(4294967295u32 as u32));
				v56 = v64;
				break 'b5;
			} else {
				v56 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v54 = ia1142b67eae2be0c(cx, fp.wrapping_add(0), v2[0], v2[1], v13, v17, v22, a3[0], a3[1], a4);
			v56 = v54;
			break 'b5;
		}
	}
	return v56;
}

/// `enc_sizes`, called.
pub(super) unsafe extern "C" fn i5c994cf5b514492b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v9: R<2>;
	let mut v18: u64;
	let mut v42: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v49: i64;
	let mut v51: u32;
	let mut v53: i64;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: bool;
	let mut v63: bool;
	let mut v61: bool;
	let mut v64: u64;
	let mut v68: i64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v83: u32;
	let mut v94: i64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: i64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: i64;
	let mut v126: u64;
	let mut v127: u64;
	let mut v128: u64;
	let mut v133: u32;
	let mut v136: i64;
	let mut v137: u64;
	let mut v142: u64;
	let mut v145: u64;
	let mut v147: i64;
	let mut v148: i64;
	let mut v150: bool;
	let mut v151: u64;
	let mut v167: u64;
	let mut v168: u32;
	let mut v169: i64;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v164: u64;
	let mut v170: u64;
	let mut v171: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: u64;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: bool;
	let mut v187: u64;
	let mut v195: u64;
	let mut v193: u64;
	let mut v197: u64;
	let mut v206: u64;
	let mut v199: u64;
	let mut v204: u64;
	let mut v209: u32;
	let mut v212: u64;
	let mut v214: u32;
	let mut v215: u64;
	let mut v218: u32;
	let mut v220: u64;
	let mut v221: u64;
	let mut v226: u64;
	let mut v232: u64;
	let mut v233: u64;
	let mut v238: u64;
	let mut v243: u64;
	let mut v244: u64;
	let mut v249: u64;
	let mut v250: u64;
	let mut v251: u64;
	let mut v252: u64;
	let mut v254: u64;
	'b3: {
		v9 = k;
		v18 = 0u64;
		v42 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a0 as u64)) as *const i64).read_unaligned();
		v45 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v46 = a0.wrapping_add(40u64);
		v47 = (((v46 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(48u64) as u64)) as *const i64).read_unaligned();
		v51 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const i64).read_unaligned();
		v55 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(3072);
		core::ptr::copy((a0 as u64) as *const u8, (v56 as u64) as *mut u8, 88);
		v58 = (v42 == 0u32);
		if v58 {
			v63 = v58;
			break 'b3;
		} else {
			v61 = (v43 == v45);
			v63 = v61;
			break 'b3;
		}
	}
	'b6: {
		v64 = v56.wrapping_add(96u64);
		if v58 {
			v68 = (0i64 as i64);
			break 'b6;
		} else {
			v68 = v43;
			break 'b6;
		}
	}
	v69 = (fp as u64).wrapping_add(11008);
	ieceaa7421b606322(cx, fp.wrapping_add(23552), v9[0], v9[1], v42, v68);
	v71 = (fp as u64).wrapping_add(26112);
	core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 64);
	if v63 {
		v75 = (fp as u64).wrapping_add(15360);
		v76 = v75.wrapping_add(0u64);
		v77 = v56.wrapping_add(0u64);
		core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 88);
		v79 = v75.wrapping_add(96u64);
		core::ptr::copy((v64 as u64) as *const u8, (v79 as u64) as *mut u8, 64);
		(((v75.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v63 as u8));
		v83 = (v18 as u32);
		(((v75.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v83);
		(((v75.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v83);
		v94 = (v18 as i64);
		(((v75.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v94);
		(((v75.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v18);
		(((v75.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v18);
		return ;
	} else {
		'b11: {
			v112 = a0.wrapping_add(56u64);
			v113 = (fp as u64).wrapping_add(23552);
			core::ptr::copy((v112 as u64) as *const u8, (v113 as u64) as *mut u8, 16);
			v115 = (fp as u64).wrapping_add(24064);
			core::ptr::copy((v46 as u64) as *const u8, (v115 as u64) as *mut u8, 16);
			v117 = (((v113 as u64)) as *const u64).read_unaligned();
			v118 = (((v115 as u64)) as *const u64).read_unaligned();
			v119 = v117.wrapping_sub(v118);
			v120 = (fp as u64).wrapping_add(23560);
			v121 = (((v120 as u64)) as *const i64).read_unaligned();
			v122 = (v121 as u64);
			v123 = (fp as u64).wrapping_add(24072);
			v124 = (((v123 as u64)) as *const i64).read_unaligned();
			v126 = v122.wrapping_sub(((v124 as u64)));
			v127 = (((v113 as u64)) as *const u64).read_unaligned();
			v128 = (((v115 as u64)) as *const u64).read_unaligned();
			if ((v127 < v128)) {
				v133 = 1u32;
				break 'b11;
			} else {
				v133 = 0u32;
				break 'b11;
			}
		}
		'b16: {
			v136 = (v126.wrapping_sub(((v133 as u64))) as i64);
			v137 = (fp as u64).wrapping_add(25088);
			(((v137.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v119);
			(((v137.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v136);
			v142 = (fp as u64).wrapping_add(13824);
			core::ptr::copy((v137 as u64) as *const u8, (v142 as u64) as *mut u8, 16);
			v145 = (((v142.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v147 = (((v142.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
			v148 = (v47 as i64);
			v150 = (v148.wrapping_shr((63i64 as i64) as u32) == v49);
			v151 = (!0u64);
			if ((v147 == (0i64 as i64))) {
				if v150 {
					v156 = (v145.leading_zeros() as u64);
					v158 = 64u32.wrapping_sub(((v156 as u32)));
					v159 = (v42 as u64);
					v164 = v159.wrapping_mul(((v158 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
					(v167, v168, v169) = (v164, v158, v148);
					break 'b16;
				} else {
					(v167, v168, v169) = (v151, 64u32, (0i64 as i64));
					break 'b16;
				}
			} else {
				(v167, v168, v169) = (v151, 64u32, (0i64 as i64));
				break 'b16;
			}
		}
		'b19: {
			v170 = (v45 as u64);
			v171 = (v43 as u64);
			v173 = (v170.wrapping_sub(v171).leading_zeros() as u64);
			v175 = 64u32.wrapping_sub(((v173 as u32)));
			v176 = (v42 as u64);
			v177 = (v175 as u64);
			v181 = v176.wrapping_mul(v177).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v182 = (v176.leading_zeros() as u64);
			v184 = 64u32.wrapping_sub(((v182 as u32)));
			v185 = (v51 > a1);
			if v185 {
				v187 = v151.checked_div(4u64).unwrap_or(0);
				v195 = v187;
				break 'b19;
			} else {
				v193 = (((((v51 as u64)).wrapping_mul(v177)).wrapping_add(63u64)).checked_div(64u64).unwrap_or(0)).wrapping_add(1u64);
				v195 = v193;
				break 'b19;
			}
		}
		'b22: {
			if v185 {
				v197 = v151.checked_div(4u64).unwrap_or(0);
				v206 = v197;
				break 'b22;
			} else {
				v199 = (v51 as u64);
				v204 = v199.wrapping_mul(((v184 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v206 = v204;
				break 'b22;
			}
		}
		'b25: {
			v209 = v42.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32);
			v212 = ((((v53 as u64)).wrapping_sub(v171)).leading_zeros() as u64);
			v214 = 64u32.wrapping_sub(((v212 as u32)));
			v215 = (v55.leading_zeros() as u64);
			v218 = 7u32.wrapping_add(64u32.wrapping_sub(((v215 as u32))));
			v220 = v55.checked_div(64u64).unwrap_or(0).wrapping_add(2u64);
			v221 = (v209 as u64);
			v226 = v221.wrapping_mul(((v214 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
			v232 = v226.wrapping_add(v221.wrapping_mul(((v218 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64));
			v233 = v195.wrapping_add(v206);
			if ((v233 < v181)) {
				v238 = v233;
				break 'b25;
			} else {
				v238 = v181;
				break 'b25;
			}
		}
		'b28: {
			if ((v167 < v238)) {
				v243 = v167;
				break 'b28;
			} else {
				v243 = v238;
				break 'b28;
			}
		}
		'b31: {
			v244 = v220.wrapping_add(v232);
			if ((v244 < v243)) {
				v249 = v244;
				break 'b31;
			} else {
				v249 = v243;
				break 'b31;
			}
		}
		v250 = (fp as u64).wrapping_add(15360);
		v251 = v250.wrapping_add(0u64);
		v252 = v56.wrapping_add(0u64);
		core::ptr::copy((v252 as u64) as *const u8, (v251 as u64) as *mut u8, 88);
		v254 = v250.wrapping_add(96u64);
		core::ptr::copy((v64 as u64) as *const u8, (v254 as u64) as *mut u8, 64);
		(((v250.wrapping_add(88u64) as u64)) as *mut u8).write_unaligned((v63 as u8));
		(((v250.wrapping_add(160u64) as u64)) as *mut u32).write_unaligned(v175);
		(((v250.wrapping_add(164u64) as u64)) as *mut u32).write_unaligned(v184);
		(((v250.wrapping_add(168u64) as u64)) as *mut u32).write_unaligned(v214);
		(((v250.wrapping_add(172u64) as u64)) as *mut u32).write_unaligned(v218);
		(((v250.wrapping_add(176u64) as u64)) as *mut u32).write_unaligned(v168);
		(((v250.wrapping_add(184u64) as u64)) as *mut i64).write_unaligned(v169);
		(((v250.wrapping_add(192u64) as u64)) as *mut u64).write_unaligned(v181);
		(((v250.wrapping_add(200u64) as u64)) as *mut u64).write_unaligned(v195);
		(((v250.wrapping_add(208u64) as u64)) as *mut u64).write_unaligned(v206);
		(((v250.wrapping_add(216u64) as u64)) as *mut u64).write_unaligned(v220);
		(((v250.wrapping_add(224u64) as u64)) as *mut u64).write_unaligned(v232);
		(((v250.wrapping_add(232u64) as u64)) as *mut u64).write_unaligned(v167);
		(((v250.wrapping_add(240u64) as u64)) as *mut u64).write_unaligned(v249);
		return ;
	}
}

/// `wave_map_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i5cb498530f539ec7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i8de33ad058794304(cx, fp.wrapping_add(27136), v52[0], v52[1], v58);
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
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v52[0], v52[1], v80, v133);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v52[0], v52[1]);
		return ;
	} else {
		return ;
	}
}

