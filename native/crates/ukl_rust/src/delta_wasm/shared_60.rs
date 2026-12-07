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
pub(super) unsafe fn ibddff1b8792ea8fe(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v11: R<2>;
	let mut v18: R<2>;
	let mut v36: bool;
	let mut v39: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u8;
	let mut v59: bool;
	let mut v53: u8;
	let mut v54: u32;
	let mut v56: u64;
	let mut v61: u32;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u8;
	let mut v67: bool;
	let mut v69: u32;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: i64;
	let mut v96: u32;
	let mut v92: u64;
	let mut v93: bool;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v150: u64;
	let mut v151: u64;
	let mut v153: i64;
	let mut v113: bool;
	let mut v118: u32;
	let mut v171: u32;
	let mut v247: u64;
	let mut v249: bool;
	let mut v399: u32;
	let mut v401: bool;
	let mut v404: bool;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v172: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v253: R<2>;
	let mut v254: u64;
	let mut v255: bool;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v405: bool;
	let mut v178: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v256: u64;
	let mut v257: i64;
	let mut v258: u64;
	let mut v259: bool;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v330: u32;
	let mut v190: u64;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v269: bool;
	let mut v272: bool;
	let mut v331: u64;
	let mut v297: bool;
	let mut v337: u32;
	let mut v345: u64;
	let mut v346: u64;
	let mut v347: R<2>;
	let mut v348: bool;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v294: bool;
	let mut v349: u64;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v200: R<2>;
	let mut v227: R<2>;
	let mut v228: u64;
	let mut v229: bool;
	let mut v211: u64;
	let mut v212: u64;
	let mut v213: u64;
	let mut v216: u64;
	let mut v219: u64;
	let mut v222: u64;
	let mut v223: u64;
	let mut v280: R<2>;
	let mut v281: bool;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v283: u64;
	let mut v233: u64;
	let mut v305: u64;
	let mut v359: R<2>;
	let mut v379: R<2>;
	let mut v380: u64;
	let mut v381: bool;
	let mut v370: u64;
	let mut v371: u64;
	let mut v374: u64;
	let mut v375: u64;
	let mut v306: u64;
	let mut v307: i64;
	let mut v308: u64;
	let mut v382: R<2>;
	let mut v383: bool;
	let mut v315: u64;
	let mut v385: u64;
	'b3: {
		v11 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v36 = false;
		v39 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v39 as u64) as *mut u8, 0, 24);
		(((v39 as u64)) as *mut u64).write_unaligned(a1);
		v42 = (fp as u64).wrapping_add(1288);
		(((v42 as u64)) as *mut u32).write_unaligned(a2);
		v44 = (fp as u64).wrapping_add(1292);
		(((v44 as u64)) as *mut u32).write_unaligned(a3);
		v46 = (fp as u64).wrapping_add(1296);
		(((v46 as u64)) as *mut u8).write_unaligned((true as u8));
		v48 = i8b1c97203ec17fcd(cx, fp.wrapping_add(4608), v11, v39);
		if ((((v48 as u32)) != 1u32)) {
			v59 = false;
			break 'b3;
		} else {
			v53 = i8b1c97203ec17fcd(cx, fp.wrapping_add(4608), v11, v39);
			v54 = (v53 as u32);
			ia044eaf466229b48(cx, fp.wrapping_add(4608), v11, a0);
			v56 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
			(((a0 as u64)) as *mut u64).write_unaligned(v56);
			v61 = 0u32;
			'l4: loop {
				'b9: {
					v62 = a0.wrapping_add(80u64);
					v64 = v62.wrapping_add(((v61 as u64)));
					v65 = i8b1c97203ec17fcd(cx, fp.wrapping_add(4608), v11, v39);
					(((v64 as u64)) as *mut u8).write_unaligned(v65);
					v67 = any(&v11);
					if v67 {
						v69 = v61.wrapping_add(1u32);
						if v67 {
							if ((v69 < 256u32)) {
								v61 = v69;
								continue 'l4;
							} else {
								v77 = 0u32;
								break 'b9;
							}
						} else {
							v77 = 0u32;
							break 'b9;
						}
					} else {
						v77 = 0u32;
						break 'b9;
					}
				}
				'l9: loop {
					'b16: {
						v78 = a0.wrapping_add(336u64);
						v81 = v78.wrapping_add((((v77 as u64)).wrapping_mul(4u64)));
						v82 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
						v84 = (v82.wrapping_shr(1u64 as u32) as i64);
						(((v81 as u64)) as *mut i32).write_unaligned(((((v84 ^ (((((v82 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v67 {
							v96 = v77.wrapping_add(1u32);
							if v67 {
								if ((v96 < 256u32)) {
									v77 = v96;
									continue 'l9;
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
					v92 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
					v93 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v93)) {
						v59 = false;
						break 'b3;
					} else {
						'b27: {
							if ((v54 == 0u32)) {
								if ((v92 > 64u64)) {
									(v111, v112) = (v18, false);
									break 'b27;
								} else {
									if ((0u64 < v92)) {
										v118 = 0u32;
										'l36: loop {
											v119 = a0.wrapping_add(1360u64);
											v122 = v119.wrapping_add((((v118 as u64)).wrapping_mul(16u64)));
											v123 = v122.wrapping_add(0u64);
											v124 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
											v126 = (v124.wrapping_shr(1u64 as u32) as i64);
											(((v123 as u64)) as *mut i64).write_unaligned(((v126 ^ (((((v124 & 1u64)) as i64)).wrapping_neg()))));
											v132 = v122.wrapping_add(8u64);
											v133 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
											(((v132 as u64)) as *mut i64).write_unaligned(((v133 as i64)));
											v136 = a0.wrapping_add(16u64);
											v137 = v118.wrapping_add(1u32);
											v138 = (v137 as u64);
											(((v136 as u64)) as *mut u64).write_unaligned(v138);
											if v67 {
												if v67 {
													if ((v138 < v92)) {
														v118 = v137;
														continue 'l36;
													} else {
														(v111, v112) = (v11, v36);
														break 'b27;
													}
												} else {
													(v111, v112) = (v11, v36);
													break 'b27;
												}
											} else {
												(v111, v112) = (v11, v36);
												break 'b27;
											}
										}
									} else {
										(v111, v112) = (v11, v36);
										break 'b27;
									}
								}
							} else {
								if ((v54 == 1u32)) {
									'b38: {
										v150 = a0.wrapping_add(24u64);
										v151 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
										v153 = (v151.wrapping_shr(1u64 as u32) as i64);
										(((v150 as u64)) as *mut i64).write_unaligned(((v153 ^ (((((v151 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v171 = 0u32;
											'l37: loop {
												v172 = a0.wrapping_add(2384u64);
												(((v172.wrapping_add((((v171 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v67 {
													v178 = v171.wrapping_add(1u32);
													if v67 {
														if ((v178 < 4096u32)) {
															v171 = v178;
															continue 'l37;
														} else {
															break 'b38;
														}
													} else {
														break 'b38;
													}
												} else {
													break 'b38;
												}
											}
										} else {
											break 'b38;
										}
									}
									'b59: {
										v165 = a0.wrapping_add(32u64);
										v166 = a0.wrapping_add(40u64);
										(((v166 as u64)) as *mut u64).write_unaligned(0u64);
										(((v165 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v92)) {
											(v186, v187, v188, v189) = (0u64, 0u64, v18, v36);
											'l58: loop {
												'b105: {
													'b93: {
														'b83: {
															v190 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
															if ((v186 > 0u64)) {
																if ((v190 == 0u64)) {
																	break 'b93;
																} else {
																	break 'b83;
																}
															} else {
																break 'b83;
															}
														}
														if ((v190 >= 4096u64.wrapping_sub(v187))) {
															break 'b93;
														} else {
															v211 = v187.wrapping_add(v190);
															v212 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
															v213 = a0.wrapping_add(2384u64);
															v216 = v213.wrapping_add((((v211 as u64)).wrapping_mul(4u64)));
															(((v216 as u64)) as *mut u32).write_unaligned(((v212 as u32)));
															v219 = (((v165 as u64)) as *const u64).read_unaligned();
															(((v165 as u64)) as *mut u64).write_unaligned(v219.wrapping_add(1u64));
															v222 = v212.wrapping_mul(v212);
															v223 = (((v166 as u64)) as *const u64).read_unaligned();
															(((v166 as u64)) as *mut u64).write_unaligned(v223.wrapping_add(v222));
															(v227, v228, v229) = (v188, v211, v189);
															break 'b105;
														}
													}
													v200 = orr_r(v188, v11);
													(v227, v228, v229) = (v200, v187, false);
													break 'b105;
												}
												v230 = bic_r(v11, v227);
												v231 = any(&v230);
												if v231 {
													v233 = v186.wrapping_add(1u64);
													if v231 {
														if ((v233 < v92)) {
															(v186, v187, v188, v189) = (v233, v228, v227, v229);
															continue 'l58;
														} else {
															(v193, v194) = (v227, v229);
															break 'b59;
														}
													} else {
														(v193, v194) = (v227, v229);
														break 'b59;
													}
												} else {
													(v193, v194) = (v227, v229);
													break 'b59;
												}
											}
										} else {
											(v193, v194) = (v18, v36);
											break 'b59;
										}
									}
									v195 = bic_r(v11, v193);
									v196 = any(&v195);
									if v196 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v111, v112) = (v195, v194);
										break 'b27;
									} else {
										(v111, v112) = (v195, v194);
										break 'b27;
									}
								} else {
									if ((v54 == 2u32)) {
										'b51: {
											v247 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v39 as u64) as *const u8, (v247 as u64) as *mut u8, 24);
											v249 = (0u64 < v92);
											if v249 {
												(v253, v254, v255) = (v18, 0u64, v36);
												'l50: loop {
													'b74: {
														v256 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
														v257 = (v256 as i64);
														v258 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
														v259 = (v257 >= (0i64 as i64));
														if v259 {
															v269 = (((v257 as u64)) < 4294967296u64);
															v272 = v269;
															break 'b74;
														} else {
															v272 = v259;
															break 'b74;
														}
													}
													'b96: {
														if ((!v272)) {
															v275 = orr_r(v253, v11);
															(v278, v279) = (v275, false);
															break 'b96;
														} else {
															(v278, v279) = (v253, v255);
															break 'b96;
														}
													}
													v280 = bic_r(v11, v278);
													v281 = any(&v280);
													if v281 {
														v283 = v254.wrapping_add(1u64);
														if v281 {
															if ((v283 < v92)) {
																(v253, v254, v255) = (v278, v283, v279);
																continue 'l50;
															} else {
																(v261, v262) = (v278, v279);
																break 'b51;
															}
														} else {
															(v261, v262) = (v278, v279);
															break 'b51;
														}
													} else {
														(v261, v262) = (v278, v279);
														break 'b51;
													}
												}
											} else {
												(v261, v262) = (v18, v36);
												break 'b51;
											}
										}
										v263 = bic_r(v11, v261);
										v264 = any(&v263);
										if v264 {
											'b86: {
												if ((v92 > 1024u64)) {
													break 'b86;
												} else {
													v297 = ((((v46 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v297)) {
														break 'b86;
													} else {
														if v264 {
															ie4f57b4c7c9eb137(cx, fp.wrapping_add(4608), v263, a0);
															if v264 {
																if v249 {
																	v305 = 0u64;
																	'l126: loop {
																		v306 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v263, v247);
																		v307 = (v306 as i64);
																		v308 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v263, v247);
																		i0ca0d278053a0189(cx, fp.wrapping_add(4608), v263, a0, v307, v308);
																		if v264 {
																			v315 = v305.wrapping_add(1u64);
																			if v264 {
																				if ((v315 < v92)) {
																					v305 = v315;
																					continue 'l126;
																				} else {
																					(v111, v112) = (v263, v262);
																					break 'b27;
																				}
																			} else {
																				(v111, v112) = (v263, v262);
																				break 'b27;
																			}
																		} else {
																			(v111, v112) = (v263, v262);
																			break 'b27;
																		}
																	}
																} else {
																	(v111, v112) = (v263, v262);
																	break 'b27;
																}
															} else {
																(v111, v112) = (v263, v262);
																break 'b27;
															}
														} else {
															(v111, v112) = (v263, v262);
															break 'b27;
														}
													}
												}
											}
											v294 = if any(&v263) { false } else { v262 };
											(v111, v112) = (v18, v294);
											break 'b27;
										} else {
											(v111, v112) = (v263, v262);
											break 'b27;
										}
									} else {
										if ((v54 == 3u32)) {
											'b65: {
												if ((!a4)) {
													v330 = 0u32;
													'l64: loop {
														v331 = a0.wrapping_add(51536u64);
														(((v331.wrapping_add((((v330 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v67 {
															v337 = v330.wrapping_add(1u32);
															if v67 {
																if ((v337 < 8192u32)) {
																	v330 = v337;
																	continue 'l64;
																} else {
																	break 'b65;
																}
															} else {
																break 'b65;
															}
														} else {
															break 'b65;
														}
													}
												} else {
													break 'b65;
												}
											}
											'b92: {
												if ((0u64 < v92)) {
													(v345, v346, v347, v348) = (0u64, 0u64, v18, v36);
													'l91: loop {
														'b127: {
															'b119: {
																'b112: {
																	v349 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
																	if ((v345 > 0u64)) {
																		if ((v349 == 0u64)) {
																			break 'b119;
																		} else {
																			break 'b112;
																		}
																	} else {
																		break 'b112;
																	}
																}
																if ((v349 >= 8192u64.wrapping_sub(v346))) {
																	break 'b119;
																} else {
																	v370 = v346.wrapping_add(v349);
																	v371 = a0.wrapping_add(51536u64);
																	v374 = v371.wrapping_add((((v370 as u64)).wrapping_mul(4u64)));
																	v375 = i6eee638dd5b758e8(cx, fp.wrapping_add(4608), v11, v39);
																	(((v374 as u64)) as *mut u32).write_unaligned(((v375 as u32)));
																	(v379, v380, v381) = (v347, v370, v348);
																	break 'b127;
																}
															}
															v359 = orr_r(v347, v11);
															(v379, v380, v381) = (v359, v346, false);
															break 'b127;
														}
														v382 = bic_r(v11, v379);
														v383 = any(&v382);
														if v383 {
															v385 = v345.wrapping_add(1u64);
															if v383 {
																if ((v385 < v92)) {
																	(v345, v346, v347, v348) = (v385, v380, v379, v381);
																	continue 'l91;
																} else {
																	(v352, v353) = (v379, v381);
																	break 'b92;
																}
															} else {
																(v352, v353) = (v379, v381);
																break 'b92;
															}
														} else {
															(v352, v353) = (v379, v381);
															break 'b92;
														}
													}
												} else {
													(v352, v353) = (v18, v36);
													break 'b92;
												}
											}
											v354 = bic_r(v11, v352);
											v355 = any(&v354);
											if v355 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v111, v112) = (v354, v353);
												break 'b27;
											} else {
												(v111, v112) = (v354, v353);
												break 'b27;
											}
										} else {
											v59 = false;
											break 'b3;
										}
									}
								}
							}
						}
						'b43: {
							v113 = ((((base_on(&v111, (v46 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v113 {
								v399 = (((base_on(&v111, (v42 as u64)) as u64)) as *const u32).read_unaligned();
								v401 = if any(&v111) { ((v399 == a3)) } else { v113 };
								v404 = v401;
								break 'b43;
							} else {
								v404 = v113;
								break 'b43;
							}
						}
						v405 = if any(&v111) { v404 } else { v112 };
						v59 = v405;
						break 'b3;
					}
				}
			}
		}
	}
	return v59;
}

/// `wave_head_settle_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibdfae79c10a84a91(cx: Cx) {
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
	ib24be5368c9516db(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_digests_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibe81d3e29948e589(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v6 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i37f034e2b89f9f23(cx, fp.wrapping_add(46592), v6);
	v55 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ic2c17aa8155b9af3(cx, fp.wrapping_add(46592), v6, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = ib9bd12cf59c960a7(cx, fp.wrapping_add(46592), v6, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v6, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((fp as u64).wrapping_add(20992), 216);
			v122 = fla((fp as u64).wrapping_add(27904), 216);
			iafb74137ba2c8dac(cx, fp.wrapping_add(46592), v6, v52, v66, v69, true);
			v124 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v6, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v6, 216);
			v128 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v129 = fla((fp as u64).wrapping_add(34816), 64);
			v130 = v66.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v6, v52, v131);
			v133 = fla((fp as u64).wrapping_add(36864), 64);
			i6607c243d359cf84(cx, fp.wrapping_add(46592), v6, v132, v128);
			v135 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v6, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v6, 64);
			v138 = (((v130 as u64)) as *const u32).read_unaligned();
			v139 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v6, v52, v138);
			v140 = fla((fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = if4efe24dd03617c6(cx, fp.wrapping_add(46592), v6, v52, v142);
			v144 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v6, 64);
			v146 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32_o(add64(v146, splat64(4u64 as u64)), v6);
			v149 = fla((fp as u64).wrapping_add(42496), 104);
			ia5f6d3bbe92e429b(cx, fp.wrapping_add(46592), v6, splat64(v143 as u64), v121, v148);
			v151 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v6, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v6, 104);
			i89196b04e08386f7(cx, fp.wrapping_add(46592), v6, v121, v129, v140, v78, a30, a31, a28);
			return ;
		}
	}
}

/// `wave_source_count_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibea88bcb6aa12b88(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v7);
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
				v65 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v57, v63);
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
								v140 = if4efe24dd03617c6(cx, fp.wrapping_add(28672), v108, v136, v139);
								v142 = (((v140.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v145 = v142;
								break 'b25;
							} else {
								v145 = v42;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v130, splat(0u32 as u32), splat(v145 as u32)))[first(&v57) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v57, v85, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v57);
		return ;
	} else {
		return ;
	}
}

/// `ch_lower`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ibeaba557fe7e3209(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>, a7: bool) -> R<2> {
	let mut v25: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v103: R<2>;
	let mut v104: u32;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v125: R<4>;
	let mut v130: R<4>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v140: R<4>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v165: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v187: R<2>;
	let mut v188: u32;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v196: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v258: R<2>;
	let mut v259: R<4>;
	let mut v261: R<2>;
	let mut v264: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v235: R<4>;
	let mut v253: R<4>;
	let mut v1521: u64;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v184: u32;
	let mut v265: R<2>;
	let mut v304: R<2>;
	let mut v305: u32;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v309: bool;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v431: R<2>;
	let mut v432: u32;
	let mut v433: R<4>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v323: R<4>;
	let mut v324: R<2>;
	let mut v326: u32;
	let mut v330: R<4>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v440: bool;
	let mut v339: R<4>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v451: bool;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v374: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v369: R<2>;
	let mut v370: bool;
	let mut v454: bool;
	let mut v445: R<2>;
	let mut v446: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v396: R<4>;
	let mut v397: R<4>;
	let mut v404: R<4>;
	let mut v405: R<4>;
	let mut v412: R<2>;
	let mut v458: R<2>;
	let mut v461: R<2>;
	let mut v1296: R<2>;
	let mut v1297: bool;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v466: bool;
	let mut v1347: R<2>;
	let mut v1349: R<2>;
	let mut v1350: R<2>;
	let mut v1353: R<2>;
	let mut v1354: R<2>;
	let mut v414: u32;
	let mut v468: bool;
	let mut v471: R<2>;
	let mut v1355: R<2>;
	let mut v1356: bool;
	let mut v492: R<2>;
	let mut v490: R<2>;
	let mut v475: R<4>;
	let mut v476: R<2>;
	let mut v477: R<4>;
	let mut v1519: u64;
	let mut v478: R<4>;
	let mut v1520: u64;
	let mut v480: R<4>;
	let mut v481: R<4>;
	let mut v482: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: bool;
	let mut v1379: R<4>;
	let mut v1402: R<2>;
	let mut v1403: u32;
	let mut v1404: R<2>;
	let mut v1405: R<2>;
	let mut v1406: R<2>;
	let mut v493: R<2>;
	let mut v495: R<2>;
	let mut v496: u32;
	let mut v497: R<2>;
	let mut v685: R<4>;
	let mut v1522: u64;
	let mut v687: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v698: R<2>;
	let mut v699: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v1407: bool;
	let mut v498: bool;
	let mut v702: R<2>;
	let mut v703: R<2>;
	let mut v704: bool;
	let mut v1416: R<2>;
	let mut v1417: R<2>;
	let mut v1418: bool;
	let mut v1409: R<2>;
	let mut v1410: R<2>;
	let mut v1411: R<2>;
	let mut v507: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: bool;
	let mut v500: R<2>;
	let mut v708: R<2>;
	let mut v709: R<2>;
	let mut v710: R<2>;
	let mut v711: R<2>;
	let mut v712: R<2>;
	let mut v713: R<2>;
	let mut v1421: R<4>;
	let mut v1422: R<2>;
	let mut v1423: R<2>;
	let mut v1425: R<2>;
	let mut v1427: R<2>;
	let mut v1428: R<2>;
	let mut v1429: R<2>;
	let mut v1430: bool;
	let mut v1412: R<2>;
	let mut v1413: bool;
	let mut v516: u64;
	let mut v519: R<2>;
	let mut v520: R<2>;
	let mut v521: R<2>;
	let mut v522: bool;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: bool;
	let mut v718: R<2>;
	let mut v721: R<2>;
	let mut v714: R<2>;
	let mut v715: bool;
	let mut v1433: R<4>;
	let mut v1434: R<2>;
	let mut v1436: R<2>;
	let mut v1437: R<2>;
	let mut v1438: R<2>;
	let mut v1439: R<2>;
	let mut v1440: R<2>;
	let mut v1441: R<2>;
	let mut v1447: R<2>;
	let mut v1448: R<2>;
	let mut v1451: R<2>;
	let mut v1452: R<2>;
	let mut v1453: R<2>;
	let mut v1454: R<2>;
	let mut v1514: R<2>;
	let mut v1516: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v529: R<2>;
	let mut v541: R<2>;
	let mut v542: u32;
	let mut v543: R<2>;
	let mut v722: R<2>;
	let mut v723: R<2>;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v734: R<2>;
	let mut v736: R<2>;
	let mut v737: u32;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: R<2>;
	let mut v1293: u32;
	let mut v1456: R<2>;
	let mut v1457: R<2>;
	let mut v1458: R<2>;
	let mut v1459: R<2>;
	let mut v1460: R<2>;
	let mut v1462: R<2>;
	let mut v1463: R<2>;
	let mut v1464: R<2>;
	let mut v1465: R<2>;
	let mut v1466: R<2>;
	let mut v1467: bool;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v533: R<2>;
	let mut v534: bool;
	let mut v544: bool;
	let mut v743: bool;
	let mut v1471: R<2>;
	let mut v1487: R<4>;
	let mut v1488: R<4>;
	let mut v1495: R<4>;
	let mut v1496: R<4>;
	let mut v1503: R<2>;
	let mut v536: u32;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v546: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: bool;
	let mut v745: R<2>;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v557: u64;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v547: R<2>;
	let mut v581: R<2>;
	let mut v582: u32;
	let mut v583: R<2>;
	let mut v759: R<4>;
	let mut v760: R<2>;
	let mut v762: R<2>;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: bool;
	let mut v750: R<2>;
	let mut v751: bool;
	let mut v1505: u32;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v571: R<2>;
	let mut v584: bool;
	let mut v770: R<2>;
	let mut v771: R<2>;
	let mut v772: R<2>;
	let mut v773: bool;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v797: R<2>;
	let mut v798: R<2>;
	let mut v799: bool;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: bool;
	let mut v588: R<2>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: bool;
	let mut v586: R<2>;
	let mut v779: R<4>;
	let mut v780: R<2>;
	let mut v782: R<2>;
	let mut v785: R<2>;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v578: u32;
	let mut v596: u64;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: bool;
	let mut v786: R<2>;
	let mut v787: R<2>;
	let mut v788: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: R<2>;
	let mut v794: u32;
	let mut v807: R<2>;
	let mut v808: bool;
	let mut v607: u32;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v614: R<2>;
	let mut v817: R<2>;
	let mut v818: u32;
	let mut v819: R<2>;
	let mut v812: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v815: R<2>;
	let mut v615: R<2>;
	let mut v616: R<2>;
	let mut v617: bool;
	let mut v820: bool;
	let mut v621: R<2>;
	let mut v622: u32;
	let mut v623: R<2>;
	let mut v841: bool;
	let mut v822: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: R<2>;
	let mut v888: R<2>;
	let mut v889: R<2>;
	let mut v890: R<2>;
	let mut v891: R<2>;
	let mut v892: R<2>;
	let mut v893: R<2>;
	let mut v894: R<2>;
	let mut v896: R<2>;
	let mut v898: R<2>;
	let mut v899: R<2>;
	let mut v901: R<2>;
	let mut v902: R<2>;
	let mut v903: bool;
	let mut v906: R<2>;
	let mut v907: R<2>;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: R<2>;
	let mut v624: bool;
	let mut v845: R<2>;
	let mut v848: R<2>;
	let mut v823: R<2>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v828: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: R<2>;
	let mut v839: R<2>;
	let mut v915: R<2>;
	let mut v918: R<2>;
	let mut v919: R<2>;
	let mut v920: R<2>;
	let mut v921: bool;
	let mut v911: R<2>;
	let mut v912: R<2>;
	let mut v913: bool;
	let mut v633: bool;
	let mut v626: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: bool;
	let mut v924: R<2>;
	let mut v925: R<2>;
	let mut v926: bool;
	let mut v929: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v963: R<2>;
	let mut v964: bool;
	let mut v637: R<2>;
	let mut v640: R<2>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v857: R<4>;
	let mut v858: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: bool;
	let mut v943: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v946: bool;
	let mut v949: R<2>;
	let mut v932: R<2>;
	let mut v933: R<2>;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v938: R<2>;
	let mut v939: R<2>;
	let mut v941: R<2>;
	let mut v968: R<2>;
	let mut v969: R<2>;
	let mut v970: bool;
	let mut v973: R<2>;
	let mut v974: R<2>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v643: bool;
	let mut v866: R<2>;
	let mut v869: R<2>;
	let mut v872: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v956: R<2>;
	let mut v950: R<2>;
	let mut v982: R<2>;
	let mut v983: R<2>;
	let mut v985: R<2>;
	let mut v986: R<2>;
	let mut v988: R<2>;
	let mut v989: R<2>;
	let mut v993: R<2>;
	let mut v996: R<2>;
	let mut v975: R<2>;
	let mut v977: R<2>;
	let mut v978: R<2>;
	let mut v979: bool;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: R<2>;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: bool;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: bool;
	let mut v957: R<2>;
	let mut v998: R<2>;
	let mut v999: R<2>;
	let mut v1000: bool;
	let mut v1084: R<2>;
	let mut v1085: R<2>;
	let mut v1088: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v665: R<2>;
	let mut v879: u32;
	let mut v1002: R<4>;
	let mut v1003: R<2>;
	let mut v1005: R<2>;
	let mut v1006: R<2>;
	let mut v1007: bool;
	let mut v1010: R<2>;
	let mut v1089: R<2>;
	let mut v1099: R<4>;
	let mut v1112: R<4>;
	let mut v1113: R<4>;
	let mut v1120: R<4>;
	let mut v1121: R<4>;
	let mut v1131: R<2>;
	let mut v1132: u32;
	let mut v1133: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: bool;
	let mut v1017: R<4>;
	let mut v1018: R<2>;
	let mut v1020: R<2>;
	let mut v1021: R<2>;
	let mut v1022: bool;
	let mut v1012: R<2>;
	let mut v1013: R<2>;
	let mut v1014: R<2>;
	let mut v1015: bool;
	let mut v1134: bool;
	let mut v670: R<2>;
	let mut v672: R<2>;
	let mut v675: R<2>;
	let mut v1030: R<2>;
	let mut v1032: R<2>;
	let mut v1033: R<2>;
	let mut v1034: R<2>;
	let mut v1035: R<2>;
	let mut v1036: bool;
	let mut v1063: R<2>;
	let mut v1066: R<2>;
	let mut v1174: R<2>;
	let mut v1175: R<2>;
	let mut v1176: bool;
	let mut v1136: R<2>;
	let mut v676: R<2>;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: bool;
	let mut v1040: R<2>;
	let mut v1042: R<2>;
	let mut v1043: R<2>;
	let mut v1045: R<2>;
	let mut v1046: R<2>;
	let mut v1048: R<2>;
	let mut v1049: R<2>;
	let mut v1054: R<2>;
	let mut v1057: R<2>;
	let mut v1071: R<2>;
	let mut v1072: R<2>;
	let mut v1073: R<2>;
	let mut v1074: R<2>;
	let mut v1075: R<2>;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1179: R<4>;
	let mut v1180: R<2>;
	let mut v1181: R<2>;
	let mut v1183: R<2>;
	let mut v1187: R<4>;
	let mut v1190: R<2>;
	let mut v1191: R<2>;
	let mut v1192: bool;
	let mut v1138: R<2>;
	let mut v1143: R<4>;
	let mut v1145: R<2>;
	let mut v1147: R<2>;
	let mut v1149: R<2>;
	let mut v1153: R<2>;
	let mut v1154: R<2>;
	let mut v1167: R<2>;
	let mut v1169: R<2>;
	let mut v1170: R<2>;
	let mut v1171: R<2>;
	let mut v682: u32;
	let mut v1058: R<2>;
	let mut v1059: R<2>;
	let mut v1060: R<2>;
	let mut v1195: R<4>;
	let mut v1196: R<2>;
	let mut v1197: R<2>;
	let mut v1200: R<2>;
	let mut v1201: R<2>;
	let mut v1202: R<2>;
	let mut v1203: R<2>;
	let mut v1208: R<4>;
	let mut v1209: R<2>;
	let mut v1210: R<2>;
	let mut v1211: bool;
	let mut v1214: R<2>;
	let mut v1215: R<2>;
	let mut v1254: R<2>;
	let mut v1255: R<2>;
	let mut v1256: R<2>;
	let mut v1257: R<2>;
	let mut v1258: R<2>;
	let mut v1259: R<2>;
	let mut v1260: bool;
	let mut v1216: R<2>;
	let mut v1218: R<2>;
	let mut v1221: R<2>;
	let mut v1222: R<2>;
	let mut v1225: R<2>;
	let mut v1237: R<4>;
	let mut v1238: R<4>;
	let mut v1245: R<4>;
	let mut v1246: R<4>;
	let mut v1251: R<2>;
	let mut v1252: bool;
	let mut v1264: R<2>;
	let mut v1267: R<2>;
	let mut v1268: R<2>;
	let mut v1269: R<2>;
	let mut v1270: bool;
	let mut v1290: u32;
	let mut v1273: R<2>;
	let mut v1276: R<2>;
	let mut v1277: bool;
	let mut v1280: R<2>;
	let mut v1281: R<2>;
	let mut v1284: R<2>;
	let mut v1287: R<2>;
	'b5: {
		v25 = k;
		v34 = R([vdupq_n_u32(0); 2]);
		v36 = 0u32;
		v55 = (l64(a0)[first(&v25) & 7] as u64);
		v57 = eq64(a0, splat64(v55 as u64));
		v58 = bic_r(v25, v57);
		v59 = (l64(a1)[first(&v25) & 7] as u64);
		v61 = eq64(a1, splat64(v59 as u64));
		v62 = bic_r(v25, v61);
		v63 = orr_r(v58, v62);
		v64 = (l64(a5)[first(&v25) & 7] as u64);
		v66 = eq64(a5, splat64(v64 as u64));
		v67 = bic_r(v25, v66);
		v68 = orr_r(v63, v67);
		v69 = any(&v68);
		if v69 {
			v71 = fla((fp as u64).wrapping_add(8704), 56);
			v72 = i21775e59ee1c565f(cx, fp.wrapping_add(23040), v25, a0, a1, a2, a3, v71);
			v74 = ceq_r(v72, R([vdupq_n_u32(0); 2]));
			v75 = and_r(v25, v74);
			v76 = bic_r(v25, v75);
			v77 = any(&v76);
			if v77 {
				v83 = ld_u64(((fp as u64).wrapping_add(8704)) as *const u8, iota(0), 56);
				v84 = fla((fp as u64).wrapping_add(8712), 56);
				v85 = ld_u64(((fp as u64).wrapping_add(8712)) as *const u8, iota(0), 56);
				v86 = fla((fp as u64).wrapping_add(8752), 56);
				v87 = ld_u32(((fp as u64).wrapping_add(8752)) as *const u8, iota(0), 56);
				v88 = ia8117486b723e214(cx, fp.wrapping_add(23040), v76, a0, a1, v83, v85);
				v89 = i82204b0f66e3bac0(cx, fp.wrapping_add(23040), v76, a1, v71);
				v90 = i8b76538e8487a421(cx, fp.wrapping_add(23040), v76, a0, a1, v71);
				v91 = i1473a68073b884c4(cx, fp.wrapping_add(23040), v76, a1, v71);
				v93 = lda_u32(add64(a1, splat64(424u64 as u64)), v76);
				v94 = cat_w(v93, R([vdupq_n_u32(0); 2]));
				v96 = lda_u32(add64(a1, splat64(420u64 as u64)), v76);
				v97 = cat_w(v96, R([vdupq_n_u32(0); 2]));
				v99 = lda_u32(add64(a1, splat64(428u64 as u64)), v76);
				v100 = cat_w(v99, R([vdupq_n_u32(0); 2]));
				(v103, v104, v105, v106) = (v76, 0u32, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l6: loop {
					'b11: {
						v107 = any(&v103);
						if v107 {
							v150 = clt_r(splat(v104 as u32), v87);
							v151 = and_r(v103, v150);
							v152 = any(&v151);
							if v152 {
								'b16: {
									v155 = i6b69875381cc9c62(cx, fp.wrapping_add(23040), v151, a0, a1, v71, splat(v104 as u32));
									v156 = idf4db6a1e70e3d06(cx, fp.wrapping_add(23040), v151, a0, a1, v71, v155);
									v157 = i62fd701afd87c6c4(cx, fp.wrapping_add(23040), v151, a1, v156);
									v159 = ceq_r(v157, R([vdupq_n_u32(0); 2]));
									v160 = and_r(v151, v159);
									v161 = any(&v160);
									if v161 {
										v165 = bsl_r(v160, add_r(v105, splat(1u32 as u32)), v105);
										v166 = fla((fp as u64).wrapping_add(8748), 56);
										v167 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v168 = cgt_r(v167, splat(0u32 as u32));
										v169 = v168;
										v170 = and_r(v160, v169);
										v171 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
										v174 = and_r(v168, ceq_r(v165, v171));
										v175 = and_r(v160, v174);
										v176 = bsl_r(v175, splat(v104 as u32), v106);
										(v179, v180) = (v165, v176);
										break 'b16;
									} else {
										(v179, v180) = (v105, v106);
										break 'b16;
									}
								}
								v181 = bic_r(v151, v75);
								v182 = any(&v181);
								if v182 {
									v184 = v104.wrapping_add(1u32);
									(v103, v104, v105, v106) = (v181, v184, v179, v180);
									continue 'l6;
								} else {
									(v109, v110) = (v179, v180);
									break 'b11;
								}
							} else {
								(v109, v110) = (v105, v106);
								break 'b11;
							}
						} else {
							(v109, v110) = (v105, v106);
							break 'b11;
						}
					}
					'b19: {
						v111 = fla((fp as u64).wrapping_add(8732), 56);
						v112 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v113 = ceq_r(v112, splat(0u32 as u32));
						v114 = ceq_r(v88, R([vdupq_n_u32(0); 2]));
						v115 = and_r(v113, v114);
						v116 = v115;
						v117 = and_r(v76, v116);
						v118 = fla((fp as u64).wrapping_add(8748), 56);
						v119 = ld_u32(((fp as u64).wrapping_add(8748)) as *const u8, iota(0), 56);
						v122 = and_r(v115, ceq_r(v119, add_r(v109, splat(1u32 as u32))));
						v125 = add64(a1, cat_w(add_r(a4, splat(0u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v125, v76, (lo::<2, 4>(v83)));
						v130 = add64(a1, cat_w(add_r(a4, splat(4u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32_o(v130, v76, (lo::<2, 4>(v85)));
						v135 = add64(a1, cat_w(add_r(a4, splat(8u32 as u32)), R([vdupq_n_u32(0); 2])));
						v136 = lo::<2, 4>(v89);
						sta_u32_o(v135, v76, v136);
						v140 = add64(a1, cat_w(add_r(a4, splat(12u32 as u32)), R([vdupq_n_u32(0); 2])));
						v141 = add64(a0, splat64(204u64 as u64));
						v142 = lda_u32(v141, v76);
						v144 = ceq_r(v142, splat(4294967295u32 as u32));
						v145 = and_r(v76, v144);
						v146 = bic_r(v76, v145);
						v147 = any(&v146);
						if v147 {
							'b22: {
								v187 = lda_u32(v141, v146);
								v188 = (words2(v187)[first(&v146) & 7] as u32);
								v189 = i44bfedf1449318da(cx, fp.wrapping_add(31232), v146, a0, v188, 0u32, v83);
								v191 = ceq_r(v189, splat(4294967295u32 as u32));
								v192 = bic_r(v146, v191);
								v193 = any(&v192);
								if v193 {
									v258 = lda_u32(v141, v192);
									v259 = id1861424527b59fe(cx, fp.wrapping_add(31232), v192, a0, v258, v189, splat(1u32 as u32));
									v261 = bsl_r(v192, (lo::<2, 4>(v259)), splat(4294967295u32 as u32));
									v264 = v261;
									break 'b22;
								} else {
									v264 = splat(4294967295u32 as u32);
									break 'b22;
								}
							}
							v265 = bsl_r(v146, v264, splat(4294967295u32 as u32));
							v196 = v265;
							break 'b19;
						} else {
							v196 = splat(4294967295u32 as u32);
							break 'b19;
						}
					}
					'b26: {
						sta_u32_o(v140, v76, v196);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v110);
						v202 = v88;
						v203 = bic_r(v76, v202);
						v204 = v122;
						v205 = bic_r(v203, v204);
						v207 = bsl_r(v203, bsl_r(v205, splat(1u32 as u32), splat(2u32 as u32)), splat(0u32 as u32));
						v208 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v210 = ceq_r(v208, splat(1u32 as u32));
						v211 = and_r(v76, v210);
						v212 = bic_r(v211, v202);
						v214 = bsl_r(v211, bsl_r(v212, splat(3u32 as u32), splat(5u32 as u32)), v207);
						v215 = ld_u32(((fp as u64).wrapping_add(8732)) as *const u8, iota(0), 56);
						v217 = ceq_r(v215, splat(2u32 as u32));
						v218 = and_r(v76, v217);
						v219 = bic_r(v218, v202);
						v221 = bsl_r(v218, bsl_r(v219, splat(4u32 as u32), splat(6u32 as u32)), v214);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v221);
						v228 = add64(a1, cat_w(add_r(a4, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
						v229 = bic_r(v76, v204);
						sta_u32_o(v228, v76, add_r(v87, bsl_r(v229, splat(0u32 as u32), splat(1u32 as u32))));
						v235 = add64(a1, cat_w(add_r(a4, splat(28u32 as u32)), R([vdupq_n_u32(0); 2])));
						sta_u32(v235, v76, splat(0u32 as u32));
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, v90);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, a2);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, a3);
						sta_u32_o(add64(a1, cat_w(add_r(a4, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v76, splat(0u32 as u32));
						v253 = fla((fp as u64).wrapping_add(14336), 4);
						v1521 = (fp as u64).wrapping_add(14336);
						{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v76, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						v255 = and_r(v76, v204);
						v256 = any(&v255);
						if v256 {
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(7u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(52u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, v136);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(56u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, v90);
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(60u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(511u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(68u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(4294967295u32 as u32));
							sta_u32_o(add64(a1, cat_w(add_r(a4, splat(72u32 as u32)), R([vdupq_n_u32(0); 2]))), v255, splat(0u32 as u32));
							(v304, v305, v306, v307, v308) = (v255, 0u32, splat(0u32 as u32), v75, splat(0u32 as u32));
							'l25: loop {
								'b33: {
									v309 = any(&v304);
									if v309 {
										v318 = clt_r(splat(v305 as u32), v90);
										v319 = and_r(v304, v318);
										v320 = any(&v319);
										if v320 {
											'b43: {
												v323 = fla((fp as u64).wrapping_add(15616), 8);
												v324 = ie3d8cc86fdeadb74(cx, fp.wrapping_add(23040), v319, a0, a1, v71, v305, v323);
												v326 = 20u32.wrapping_add(4u32.wrapping_mul(v305));
												v330 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326) as u32)), R([vdupq_n_u32(0); 2])));
												sta_u32(v330, v319, splat(0u32 as u32));
												v333 = ceq_r(v324, splat(1u32 as u32));
												v334 = and_r(v319, v333);
												v335 = bic_r(v319, v333);
												v336 = any(&v334);
												if v336 {
													v339 = ld64n((fp as u64).wrapping_add(15616) as u64);
													v340 = i55f97227e989f508(cx, fp.wrapping_add(23040), v334, a1, a4, splat(v326 as u32), v339);
													v342 = cne_r(v340, splat(4294967295u32 as u32));
													v343 = and_r(v334, v342);
													v344 = bic_r(v334, v342);
													v345 = bsl_r(v343, splat(3u32 as u32), v324);
													v351 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v340, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v343);
													v352 = bsl_r(v343, v351, splat(0u32 as u32));
													v353 = any(&v344);
													if v353 {
														v374 = bsl_r(v344, splat(((65024u32 | v305.wrapping_shl(16u32 as u32))) as u32), v352);
														(v356, v357) = (v345, v374);
														break 'b43;
													} else {
														(v356, v357) = (v345, v352);
														break 'b43;
													}
												} else {
													(v356, v357) = (v324, splat(0u32 as u32));
													break 'b43;
												}
											}
											'b53: {
												v359 = ceq_r(v356, splat(6u32 as u32));
												v360 = and_r(v335, v359);
												v361 = bic_r(v335, v359);
												v362 = bsl_r(v360, splat(6u32 as u32), v306);
												v363 = orr_r(v307, v360);
												v365 = ceq_r(v356, splat(0u32 as u32));
												v366 = and_r(v361, v365);
												v367 = bsl_r(v366, splat(8u32 as u32), v362);
												v368 = orr_r(v363, v366);
												v369 = bic_r(v319, v368);
												v370 = any(&v369);
												if v370 {
													v377 = ceq_r(v356, splat(4u32 as u32));
													v380 = orr_r(v377, ceq_r(v356, splat(5u32 as u32)));
													v381 = and_r(v369, v380);
													v384 = bsl_r(v381, orr_r(v308, splat(1u32.wrapping_shl(v305 as u32) as u32)), v308);
													sta_u32(v330, v369, v356);
													sta_u32(add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 2]))), v369, v357);
													v396 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v397 = ld64n((fp as u64).wrapping_add(15616) as u64);
													sta_u32(v396, v369, (lo::<2, 4>(v397)));
													v404 = add64(a1, cat_w(add_r(a4, splat(4u32.wrapping_mul(v326.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 2])));
													v405 = ld64n((fp as u64).wrapping_add(15616) as u64);
													sta_u32(v404, v369, (lo::<2, 4>(shr64(v405, (32u64 as u32) % 64))));
													v412 = v384;
													break 'b53;
												} else {
													v412 = v308;
													break 'b53;
												}
											}
											if v370 {
												v414 = v305.wrapping_add(1u32);
												(v304, v305, v306, v307, v308) = (v369, v414, v367, v368, v412);
												continue 'l25;
											} else {
												(v311, v312, v313) = (v368, v412, v367);
												break 'b33;
											}
										} else {
											(v311, v312, v313) = (v307, v308, v306);
											break 'b33;
										}
									} else {
										(v311, v312, v313) = (v307, v308, v306);
										break 'b33;
									}
								}
								v314 = bic_r(v255, v311);
								v315 = any(&v314);
								if v315 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, splat(76u32 as u32)), R([vdupq_n_u32(0); 2]))), v314, v312);
									v424 = bsl_r(v314, add_r(splat(12u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v90))), splat(12u32 as u32));
									{ let v = splat(1u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v314, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									v426 = bsl_r(v314, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									(v297, v298, v299, v300) = (v311, v424, v313, v426);
									break 'b26;
								} else {
									(v297, v298, v299, v300) = (v311, splat(12u32 as u32), v313, splat(if true { u32::MAX } else { 0 }));
									break 'b26;
								}
							}
						} else {
							(v297, v298, v299, v300) = (v75, splat(12u32 as u32), splat(0u32 as u32), splat(if true { u32::MAX } else { 0 }));
							break 'b26;
						}
					}
					v301 = bic_r(v76, v297);
					v302 = any(&v301);
					if v302 {
						(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v301, 0u32, splat64(0u64 as u64), v298, v297, v299, splat(v36 as u32), splat(v36 as u32), v300);
						'l34: loop {
							'b46: {
								v440 = any(&v431);
								if v440 {
									v449 = clt_r(splat(v432 as u32), v87);
									v450 = and_r(v431, v449);
									v451 = any(&v450);
									if v451 {
										'b54: {
											v454 = (v432 == 0u32);
											if v454 {
												v458 = bsl_r(v450, cne_r(v110, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
												v461 = v458;
												break 'b54;
											} else {
												v461 = splat(if v454 { u32::MAX } else { 0 });
												break 'b54;
											}
										}
										'b64: {
											v462 = v461;
											v463 = and_r(v450, v462);
											v464 = bic_r(v450, v462);
											v465 = bsl_r(v463, v110, splat(4294967295u32 as u32));
											v466 = any(&v464);
											if v466 {
												'b67: {
													v468 = (v432 > 0u32);
													if v468 {
														v492 = splat(if v468 { u32::MAX } else { 0 });
														break 'b67;
													} else {
														v490 = bsl_r(v464, cne_r(v110, splat(4294967295u32 as u32)), splat(if v468 { u32::MAX } else { 0 }));
														v492 = v490;
														break 'b67;
													}
												}
												v493 = orr_r(v492, v122);
												(v495, v496, v497) = (v464, 0u32, v465);
												'l71: loop {
													'b84: {
														v498 = any(&v495);
														if v498 {
															v507 = clt_r(splat(v496 as u32), v87);
															v511 = and_r(and_r(v507, ceq_r(v497, splat(4294967295u32 as u32))), v493);
															v512 = and_r(v495, v511);
															v513 = any(&v512);
															if v513 {
																'b100: {
																	v516 = (v496 as u64);
																	v519 = eq64(and_r(shr64(v433, (v516 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																	v520 = v519;
																	v521 = and_r(v512, v520);
																	v522 = any(&v521);
																	if v522 {
																		v525 = ie63df683d82ebf04(cx, fp.wrapping_add(23040), v521, a0, a1, v71, a4, v434, v496, v88, v122, v89);
																		v526 = bsl_r(v521, v525, v519);
																		v529 = v526;
																		break 'b100;
																	} else {
																		v529 = v519;
																		break 'b100;
																	}
																}
																v530 = v529;
																v531 = and_r(v512, v530);
																v532 = bsl_r(v531, splat(v496 as u32), v497);
																v533 = bic_r(v512, v435);
																v534 = any(&v533);
																if v534 {
																	v536 = v496.wrapping_add(1u32);
																	(v495, v496, v497) = (v533, v536, v532);
																	continue 'l71;
																} else {
																	v500 = v532;
																	break 'b84;
																}
															} else {
																v500 = v497;
																break 'b84;
															}
														} else {
															v500 = v497;
															break 'b84;
														}
													}
													v501 = bic_r(v464, v435);
													v503 = ceq_r(v500, splat(4294967295u32 as u32));
													v504 = and_r(v501, v503);
													v505 = any(&v504);
													if v505 {
														(v541, v542, v543) = (v504, 0u32, v500);
														'l101: loop {
															'b114: {
																v544 = any(&v541);
																if v544 {
																	v549 = clt_r(splat(v542 as u32), v87);
																	v552 = and_r(v549, ceq_r(v543, splat(4294967295u32 as u32)));
																	v553 = and_r(v541, v552);
																	v554 = any(&v553);
																	if v554 {
																		'b127: {
																			v557 = (v542 as u64);
																			v560 = eq64(and_r(shr64(v433, (v557 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v561 = v560;
																			v562 = and_r(v553, v561);
																			v563 = any(&v562);
																			if v563 {
																				v566 = i914d5e1037033861(cx, fp.wrapping_add(23040), v562, a0, a1, v71, splat(v542 as u32), v433, a4, v434);
																				v568 = bsl_r(v562, ceq_r(v566, R([vdupq_n_u32(0); 2])), v560);
																				v571 = v568;
																				break 'b127;
																			} else {
																				v571 = v560;
																				break 'b127;
																			}
																		}
																		v572 = v571;
																		v573 = and_r(v553, v572);
																		v574 = bsl_r(v573, splat(v542 as u32), v543);
																		v575 = bic_r(v553, v435);
																		v576 = any(&v575);
																		if v576 {
																			v578 = v542.wrapping_add(1u32);
																			(v541, v542, v543) = (v575, v578, v574);
																			continue 'l101;
																		} else {
																			v546 = v574;
																			break 'b114;
																		}
																	} else {
																		v546 = v543;
																		break 'b114;
																	}
																} else {
																	v546 = v543;
																	break 'b114;
																}
															}
															v547 = bic_r(v504, v435);
															(v581, v582, v583) = (v547, 0u32, v546);
															'l122: loop {
																'b139: {
																	v584 = any(&v581);
																	if v584 {
																		v588 = clt_r(splat(v582 as u32), v87);
																		v591 = and_r(v588, ceq_r(v583, splat(4294967295u32 as u32)));
																		v592 = and_r(v581, v591);
																		v593 = any(&v592);
																		if v593 {
																			v596 = (v582 as u64);
																			v600 = eq64(and_r(shr64(v433, (v596 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
																			v601 = and_r(v592, v600);
																			v602 = bsl_r(v601, splat(v582 as u32), v583);
																			v603 = bic_r(v592, v435);
																			v604 = any(&v603);
																			if v604 {
																				v607 = v582.wrapping_add(1u32);
																				(v581, v582, v583) = (v603, v607, v602);
																				continue 'l122;
																			} else {
																				v586 = v602;
																				break 'b139;
																			}
																		} else {
																			v586 = v583;
																			break 'b139;
																		}
																	} else {
																		v586 = v583;
																		break 'b139;
																	}
																}
																'b150: {
																	if a7 {
																		v610 = i4f29bacebdb0a007(cx, fp.wrapping_add(23040), v547, a0, a1, v71, v586);
																		v611 = bsl_r(v547, v610, splat(if a7 { u32::MAX } else { 0 }));
																		v614 = v611;
																		break 'b150;
																	} else {
																		v614 = splat(if a7 { u32::MAX } else { 0 });
																		break 'b150;
																	}
																}
																v615 = v614;
																v616 = and_r(v547, v615);
																v617 = any(&v616);
																if v617 {
																	(v621, v622, v623) = (v616, 0u32, splat(4294967295u32 as u32));
																	'l159: loop {
																		'b175: {
																			v624 = any(&v621);
																			if v624 {
																				'b183: {
																					v633 = (v622 < 64u32);
																					if v633 {
																						v637 = bsl_r(v621, ceq_r(v623, splat(4294967295u32 as u32)), splat(if v633 { u32::MAX } else { 0 }));
																						v640 = v637;
																						break 'b183;
																					} else {
																						v640 = splat(if v633 { u32::MAX } else { 0 });
																						break 'b183;
																					}
																				}
																				v641 = v640;
																				v642 = and_r(v621, v641);
																				v643 = any(&v642);
																				if v643 {
																					'b206: {
																						v648 = lda_u8(add64(a5, cat_w(add_r(a6, splat(v622 as u32)), R([vdupq_n_u32(0); 2]))), v642);
																						v649 = v648;
																						v650 = clt_r(v649, v87);
																						v655 = and_r(v650, eq64(and_r(shrv64(v433, and_r(lo::<2, 4>(cat_w(v648, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
																						v656 = v655;
																						v657 = and_r(v642, v656);
																						v658 = any(&v657);
																						if v658 {
																							v661 = i4f29bacebdb0a007(cx, fp.wrapping_add(23040), v657, a0, a1, v71, v649);
																							v662 = bsl_r(v657, v661, v655);
																							v665 = v662;
																							break 'b206;
																						} else {
																							v665 = v655;
																							break 'b206;
																						}
																					}
																					'b219: {
																						v666 = v665;
																						v667 = and_r(v642, v666);
																						v668 = any(&v667);
																						if v668 {
																							v670 = i914d5e1037033861(cx, fp.wrapping_add(23040), v667, a0, a1, v71, v649, v433, a4, v434);
																							v672 = bsl_r(v667, ceq_r(v670, R([vdupq_n_u32(0); 2])), v665);
																							v675 = v672;
																							break 'b219;
																						} else {
																							v675 = v665;
																							break 'b219;
																						}
																					}
																					v676 = v675;
																					v677 = and_r(v642, v676);
																					v678 = bsl_r(v677, v649, v623);
																					v679 = bic_r(v642, v435);
																					v680 = any(&v679);
																					if v680 {
																						v682 = v622.wrapping_add(1u32);
																						(v621, v622, v623) = (v679, v682, v678);
																						continue 'l159;
																					} else {
																						v626 = v678;
																						break 'b175;
																					}
																				} else {
																					v626 = v623;
																					break 'b175;
																				}
																			} else {
																				v626 = v623;
																				break 'b175;
																			}
																		}
																		v627 = bic_r(v616, v435);
																		v629 = cne_r(v626, splat(4294967295u32 as u32));
																		v630 = and_r(v627, v629);
																		v631 = bsl_r(v630, v626, v586);
																		v471 = v631;
																		break 'b64;
																	}
																} else {
																	v471 = v586;
																	break 'b64;
																}
															}
														}
													} else {
														v471 = v500;
														break 'b64;
													}
												}
											} else {
												v471 = v465;
												break 'b64;
											}
										}
										'b72: {
											v475 = bsl_w(v450, orr_r(v433, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v471, R([vdupq_n_u32(0); 2]))), splat(63)))), v433);
											v476 = i6b69875381cc9c62(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v471);
											v477 = fla((fp as u64).wrapping_add(15872), 4);
											v1519 = (fp as u64).wrapping_add(15872);
											v478 = fla((fp as u64).wrapping_add(16128), 4);
											v1520 = (fp as u64).wrapping_add(16128);
											iae10788c94b599be(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476, v1519, v1520);
											v480 = idf4db6a1e70e3d06(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476);
											v481 = i8c003635e0c9b44c(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476);
											v482 = i00a72c730188a6b1(cx, fp.wrapping_add(23040), v450, a0, a1, v71, v476);
											v484 = eq64(v480, v100);
											v485 = and_r(v450, v484);
											v486 = any(&v485);
											if v486 {
												v685 = fla((fp as u64).wrapping_add(17152), 4);
												v1522 = (fp as u64).wrapping_add(17152);
												{ let v = v434; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v485, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
												v687 = idda7e16dcfccc751(cx, fp.wrapping_add(23040), v485, a0, a1, a4, v434, v83, v85, v476, v1521, v1522);
												v689 = cne_r(v687, splat(0u32 as u32));
												v690 = and_r(v485, v689);
												v691 = bsl_r(v690, v687, v436);
												v692 = orr_r(v435, v690);
												v693 = bic_r(v485, v692);
												v694 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(17152)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v695 = bsl_r(v693, v694, v434);
												(v698, v699, v700, v701) = (v693, v692, v695, v691);
												break 'b72;
											} else {
												(v698, v699, v700, v701) = (v34, v435, v434, v436);
												break 'b72;
											}
										}
										'b87: {
											v702 = bic_r(v450, v698);
											v703 = bic_r(v702, v699);
											v704 = any(&v703);
											if v704 {
												'b96: {
													if v454 {
														v718 = bsl_r(v703, cne_r(v110, splat(4294967295u32 as u32)), splat(if v454 { u32::MAX } else { 0 }));
														v721 = v718;
														break 'b96;
													} else {
														v721 = splat(if v454 { u32::MAX } else { 0 });
														break 'b96;
													}
												}
												v722 = ceq_r(v110, splat(4294967295u32 as u32));
												v723 = eq64(v480, v94);
												v725 = orr_r(v722, v723);
												v726 = bic_r(v703, v725);
												v727 = v721;
												v728 = bic_r(v726, v727);
												v730 = clt_r(v471, v110);
												v731 = bic_r(v728, v730);
												v734 = bsl_r(v726, bsl_r(v728, bsl_r(v731, splat(3u32 as u32), splat(4u32 as u32)), splat(2u32 as u32)), splat(0u32 as u32));
												(v736, v737, v738, v739, v740, v741, v742) = (v703, 0u32, v701, v699, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), v438);
												'l102: loop {
													'b117: {
														v743 = any(&v736);
														if v743 {
															v754 = clt_r(splat(v737 as u32), v482);
															v755 = and_r(v736, v754);
															v756 = any(&v755);
															if v756 {
																'b132: {
																	v759 = fla((fp as u64).wrapping_add(18432), 8);
																	v760 = if57e17b07720cacc(cx, fp.wrapping_add(23040), v755, a0, a1, v71, v476, splat(v737 as u32), v759);
																	v762 = ceq_r(v760, splat(0u32 as u32));
																	v763 = and_r(v755, v762);
																	v764 = bsl_r(v763, splat(8u32 as u32), v738);
																	v765 = orr_r(v739, v763);
																	v766 = bic_r(v755, v765);
																	v767 = any(&v766);
																	if v767 {
																		'b140: {
																			v770 = ceq_r(v760, splat(1u32 as u32));
																			v771 = v770;
																			v772 = and_r(v766, v771);
																			v773 = any(&v772);
																			if v773 {
																				v779 = ld64n((fp as u64).wrapping_add(18432) as u64);
																				v780 = i55f97227e989f508(cx, fp.wrapping_add(23040), v772, a1, a4, v700, v779);
																				v782 = bsl_r(v772, ceq_r(v780, splat(4294967295u32 as u32)), v770);
																				v785 = v782;
																				break 'b140;
																			} else {
																				v785 = v770;
																				break 'b140;
																			}
																		}
																		v786 = v785;
																		v787 = and_r(v766, v786);
																		v788 = bsl_r(v787, splat(if true { u32::MAX } else { 0 }), v740);
																		v790 = ceq_r(v760, splat(6u32 as u32));
																		v791 = and_r(v766, v790);
																		v792 = bsl_r(v791, splat(if true { u32::MAX } else { 0 }), v741);
																		(v776, v777) = (v788, v792);
																		break 'b132;
																	} else {
																		(v776, v777) = (v740, v741);
																		break 'b132;
																	}
																}
																if v767 {
																	v794 = v737.wrapping_add(1u32);
																	(v736, v737, v738, v739, v740, v741, v742) = (v766, v794, v764, v765, v776, v777, v760);
																	continue 'l102;
																} else {
																	(v745, v746, v747, v748, v749) = (v765, v764, v776, v777, v760);
																	break 'b117;
																}
															} else {
																(v745, v746, v747, v748, v749) = (v739, v738, v740, v741, v742);
																break 'b117;
															}
														} else {
															(v745, v746, v747, v748, v749) = (v739, v738, v740, v741, v742);
															break 'b117;
														}
													}
													v750 = bic_r(v703, v745);
													v751 = any(&v750);
													if v751 {
														'b143: {
															v797 = v723;
															v798 = bic_r(v750, v797);
															v799 = any(&v798);
															if v799 {
																v802 = i667364f0b6790664(cx, fp.wrapping_add(23040), v798, a1, v481, v482);
																v803 = bsl_r(v798, v802, splat(4294967295u32 as u32));
																v806 = v803;
																break 'b143;
															} else {
																v806 = splat(4294967295u32 as u32);
																break 'b143;
															}
														}
														'b152: {
															v807 = and_r(v750, v797);
															v808 = any(&v807);
															if v808 {
																(v817, v818, v819) = (v807, 0u32, splat(4294967295u32 as u32));
																'l151: loop {
																	'b162: {
																		v820 = any(&v817);
																		if v820 {
																			'b168: {
																				v841 = (v818 < 6u32);
																				if v841 {
																					v845 = bsl_r(v817, ceq_r(v819, splat(4294967295u32 as u32)), splat(if v841 { u32::MAX } else { 0 }));
																					v848 = v845;
																					break 'b168;
																				} else {
																					v848 = splat(if v841 { u32::MAX } else { 0 });
																					break 'b168;
																				}
																			}
																			v849 = v848;
																			v850 = and_r(v817, v849);
																			v851 = any(&v850);
																			if v851 {
																				'b194: {
																					v857 = add64(a1, splat64(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v818))) as u64)) as u64));
																					v858 = lda_u32(v857, v850);
																					v860 = ne64(cat_w(v858, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
																					v861 = v860;
																					v862 = and_r(v850, v861);
																					v863 = any(&v862);
																					if v863 {
																						v866 = lda_u32(v857, v862);
																						v869 = bsl_r(v862, eq64(cat_w(v866, R([vdupq_n_u32(0); 2])), v481), v860);
																						v872 = v869;
																						break 'b194;
																					} else {
																						v872 = v860;
																						break 'b194;
																					}
																				}
																				v873 = v872;
																				v874 = and_r(v850, v873);
																				v875 = bsl_r(v874, splat(v818 as u32), v819);
																				v876 = bic_r(v850, v745);
																				v877 = any(&v876);
																				if v877 {
																					v879 = v818.wrapping_add(1u32);
																					(v817, v818, v819) = (v876, v879, v875);
																					continue 'l151;
																				} else {
																					v822 = v875;
																					break 'b162;
																				}
																			} else {
																				v822 = v819;
																				break 'b162;
																			}
																		} else {
																			v822 = v819;
																			break 'b162;
																		}
																	}
																	v823 = bic_r(v807, v745);
																	v825 = ceq_r(v822, splat(4294967295u32 as u32));
																	v826 = and_r(v823, v825);
																	v827 = bsl_r(v826, splat(7u32 as u32), v746);
																	v828 = orr_r(v745, v826);
																	v829 = bic_r(v823, v698);
																	v830 = bic_r(v829, v828);
																	v832 = orr_r(v747, v748);
																	v833 = and_r(v830, v832);
																	v834 = bsl_r(v833, splat(5u32 as u32), v827);
																	v835 = orr_r(v828, v833);
																	v836 = bic_r(v830, v698);
																	v837 = bic_r(v836, v835);
																	v838 = bsl_r(v837, splat(5u32 as u32), v437);
																	v839 = bsl_r(v837, v822, v749);
																	(v812, v813, v814, v815) = (v834, v835, v838, v839);
																	break 'b152;
																}
															} else {
																(v812, v813, v814, v815) = (v746, v745, v437, v749);
																break 'b152;
															}
														}
														'b165: {
															if v799 {
																v883 = eq64(v480, v97);
																v884 = and_r(v798, v883);
																v885 = bic_r(v798, v883);
																v888 = and_r(ceq_r(v721, R([vdupq_n_u32(0); 2])), v747);
																v889 = and_r(v884, v888);
																v890 = bsl_r(v889, splat(4u32 as u32), v812);
																v891 = orr_r(v813, v889);
																v892 = bic_r(v884, v698);
																v893 = bic_r(v892, v891);
																v894 = bic_r(v893, v727);
																v896 = bsl_r(v893, bsl_r(v894, splat(4u32 as u32), splat(1u32 as u32)), v814);
																v898 = ceq_r(v806, splat(4294967295u32 as u32));
																v899 = bic_r(v893, v898);
																v901 = bsl_r(v893, bsl_r(v899, v806, splat(255u32 as u32)), v815);
																v902 = bsl_r(v893, splat(1u32 as u32), splat(0u32 as u32));
																v903 = any(&v885);
																if v903 {
																	'b180: {
																		v915 = and_r(v748, v114);
																		v918 = orr_r(v747, and_r(v915, ceq_r(v122, R([vdupq_n_u32(0); 2]))));
																		v919 = v918;
																		v920 = bic_r(v885, v919);
																		v921 = any(&v920);
																		if v921 {
																			'b188: {
																				v924 = v114;
																				v925 = and_r(v920, v924);
																				v926 = any(&v925);
																				if v926 {
																					'b195: {
																						v943 = eq64(v481, v89);
																						v944 = v943;
																						v945 = bic_r(v925, v944);
																						v946 = any(&v945);
																						if v946 {
																							v952 = i940e2264343b0a2f(cx, fp.wrapping_add(23040), v945, a0, v481);
																							v953 = bsl_r(v945, v952, v943);
																							v956 = v953;
																							break 'b195;
																						} else {
																							v956 = v943;
																							break 'b195;
																						}
																					}
																					v957 = bsl_r(v925, v956, v114);
																					v949 = v957;
																					break 'b188;
																				} else {
																					v949 = v114;
																					break 'b188;
																				}
																			}
																			v950 = bsl_r(v920, v949, v918);
																			v929 = v950;
																			break 'b180;
																		} else {
																			v929 = v918;
																			break 'b180;
																		}
																	}
																	v932 = orr_r(v721, and_r(v929, v439));
																	v933 = bic_r(v885, v932);
																	v934 = v929;
																	v935 = bic_r(v933, v934);
																	v938 = bsl_r(v885, bsl_r(v933, bsl_r(v935, splat(3u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), v896);
																	v939 = bic_r(v885, v898);
																	v941 = bsl_r(v885, bsl_r(v939, v806, splat(255u32 as u32)), v901);
																	(v906, v907, v908, v909, v910) = (v891, v938, v941, v902, v890);
																	break 'b165;
																} else {
																	(v906, v907, v908, v909, v910) = (v891, v896, v901, v902, v890);
																	break 'b165;
																}
															} else {
																(v906, v907, v908, v909, v910) = (v813, v814, v815, splat(0u32 as u32), v812);
																break 'b165;
															}
														}
														v911 = bic_r(v750, v698);
														v912 = bic_r(v911, v906);
														v913 = any(&v912);
														if v913 {
															'b191: {
																v959 = ceq_r(v907, splat(1u32 as u32));
																v962 = orr_r(v959, ceq_r(v907, splat(2u32 as u32)));
																v963 = and_r(v912, v962);
																v964 = any(&v963);
																if v964 {
																	'b196: {
																		v968 = ceq_r(v806, splat(4294967295u32 as u32));
																		v969 = bic_r(v963, v968);
																		v970 = any(&v969);
																		if v970 {
																			v982 = ceq_r(v806, splat(2u32 as u32));
																			v983 = bic_r(v969, v982);
																			v985 = ceq_r(v806, splat(3u32 as u32));
																			v986 = bic_r(v983, v985);
																			v988 = ceq_r(v806, splat(6u32 as u32));
																			v989 = bic_r(v986, v988);
																			v993 = bsl_r(v969, bsl_r(v983, bsl_r(v986, bsl_r(v989, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32)), splat(4294967295u32 as u32));
																			v996 = v993;
																			break 'b196;
																		} else {
																			v996 = splat(4294967295u32 as u32);
																			break 'b196;
																		}
																	}
																	'b209: {
																		v998 = cne_r(v996, splat(4294967295u32 as u32));
																		v999 = and_r(v963, v998);
																		v1000 = any(&v999);
																		if v1000 {
																			v1002 = fla((fp as u64).wrapping_add(20224), 8);
																			v1003 = if57e17b07720cacc(cx, fp.wrapping_add(23040), v999, a0, a1, v71, v476, v996, v1002);
																			v1005 = ceq_r(v1003, splat(1u32 as u32));
																			v1006 = and_r(v999, v1005);
																			v1007 = any(&v1006);
																			if v1007 {
																				v1017 = ld64n((fp as u64).wrapping_add(20224) as u64);
																				v1018 = i55f97227e989f508(cx, fp.wrapping_add(23040), v1006, a1, a4, v700, v1017);
																				v1020 = cne_r(v1018, splat(4294967295u32 as u32));
																				v1021 = and_r(v1006, v1020);
																				v1022 = any(&v1021);
																				if v1022 {
																					'b228: {
																						v1030 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1018, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1021);
																						v1032 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1030.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																						v1033 = clt_r(v1032, splat(6u32 as u32));
																						v1034 = v1033;
																						v1035 = and_r(v1021, v1034);
																						v1036 = any(&v1035);
																						if v1036 {
																							v1040 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v1030.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
																							v1042 = ceq_r(v1032, splat(2u32 as u32));
																							v1043 = bic_r(v1035, v1042);
																							v1045 = ceq_r(v1032, splat(3u32 as u32));
																							v1046 = bic_r(v1043, v1045);
																							v1048 = ceq_r(v1032, splat(6u32 as u32));
																							v1049 = bic_r(v1046, v1048);
																							v1054 = bsl_r(v1035, ceq_r(v1040, bsl_r(v1043, bsl_r(v1046, bsl_r(v1049, splat(1u32 as u32), splat(4294967295u32 as u32)), splat(2u32 as u32)), splat(3u32 as u32))), v1033);
																							v1057 = v1054;
																							break 'b228;
																						} else {
																							v1057 = v1033;
																							break 'b228;
																						}
																					}
																					v1058 = v1057;
																					v1059 = and_r(v1021, v1058);
																					v1060 = bsl_r(v1059, v1030, splat(4294967295u32 as u32));
																					v1010 = v1060;
																					break 'b209;
																				} else {
																					v1010 = splat(4294967295u32 as u32);
																					break 'b209;
																				}
																			} else {
																				v1010 = splat(4294967295u32 as u32);
																				break 'b209;
																			}
																		} else {
																			v1010 = splat(4294967295u32 as u32);
																			break 'b209;
																		}
																	}
																	'b222: {
																		v1012 = cne_r(v1010, splat(4294967295u32 as u32));
																		v1013 = and_r(v963, v1012);
																		v1014 = bic_r(v963, v1012);
																		v1015 = any(&v1013);
																		if v1015 {
																			v1063 = bsl_r(v1013, and_r(v1010, splat(255u32 as u32)), splat(255u32 as u32));
																			v1066 = v1063;
																			break 'b222;
																		} else {
																			v1066 = splat(255u32 as u32);
																			break 'b222;
																		}
																	}
																	v1071 = orr_r(ceq_r(and_r(v88, ceq_r(v806, splat(6u32 as u32))), R([vdupq_n_u32(0); 2])), v721);
																	v1072 = and_r(v1014, v1071);
																	v1073 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1074 = bsl_r(v1072, v1073, splat(4294967295u32 as u32));
																	v1075 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	v1076 = bsl_r(v1072, v1075, v1066);
																	v1077 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																	{ let v = add_r(v1077, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1072, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
																	(v973, v974) = (v1074, v1076);
																	break 'b191;
																} else {
																	(v973, v974) = (splat(4294967295u32 as u32), splat(255u32 as u32));
																	break 'b191;
																}
															}
															'b205: {
																v975 = i130258beab1cdd38(cx, fp.wrapping_add(23040), v912, a0, a1, v71, v476);
																v977 = ceq_r(v975, splat(4294967295u32 as u32));
																v978 = bic_r(v912, v977);
																v979 = any(&v978);
																if v979 {
																	v1084 = lda_u32(add64(a1, cat_w(add_r(v975, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v978);
																	v1085 = bsl_r(v978, v1084, splat(0u32 as u32));
																	v1088 = v1085;
																	break 'b205;
																} else {
																	v1088 = splat(0u32 as u32);
																	break 'b205;
																}
															}
															v1089 = i2bdd4c060cb48537(cx, fp.wrapping_add(23040), v912, a0, a1, v71, v476);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v700)), R([vdupq_n_u32(0); 2]))), v912, v907);
															v1099 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
															sta_u32(v1099, v912, (lo::<2, 4>(v481)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v912, v482);
															v1112 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1113 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1112, v912, (lo::<2, 4>(v1113)));
															v1120 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1121 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(16128)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
															sta_u32(v1120, v912, (lo::<2, 4>(v1121)));
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v912, v973);
															(v1131, v1132, v1133) = (v912, 0u32, splat(0u32 as u32));
															'l210: loop {
																'b225: {
																	v1134 = any(&v1131);
																	if v1134 {
																		v1174 = clt_r(splat(v1132 as u32), v482);
																		v1175 = and_r(v1131, v1174);
																		v1176 = any(&v1175);
																		if v1176 {
																			'b233: {
																				v1179 = fla((fp as u64).wrapping_add(20992), 8);
																				v1180 = if57e17b07720cacc(cx, fp.wrapping_add(23040), v1175, a0, a1, v71, v476, splat(v1132 as u32), v1179);
																				v1181 = add_r(v700, splat(8u32 as u32));
																				v1183 = add_r(v1181, splat(4u32.wrapping_mul(v1132) as u32));
																				v1187 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1183)), R([vdupq_n_u32(0); 2])));
																				sta_u32(v1187, v1175, splat(0u32 as u32));
																				v1190 = ceq_r(v1180, splat(1u32 as u32));
																				v1191 = and_r(v1175, v1190);
																				v1192 = any(&v1191);
																				if v1192 {
																					v1195 = ld64n((fp as u64).wrapping_add(20992) as u64);
																					v1196 = i55f97227e989f508(cx, fp.wrapping_add(23040), v1191, a1, a4, v1183, v1195);
																					v1197 = cne_r(v1196, splat(4294967295u32 as u32));
																					v1200 = and_r(v1197, cge_r(v1196, v700));
																					v1201 = and_r(v1191, v1200);
																					v1202 = bic_r(v1191, v1200);
																					v1203 = bsl_r(v1201, splat(3u32 as u32), v1180);
																					v1208 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1196, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2])));
																					v1209 = lda_u32(v1208, v1201);
																					v1210 = bsl_r(v1201, v1209, splat(0u32 as u32));
																					v1211 = any(&v1202);
																					if v1211 {
																						v1254 = v1197;
																						v1255 = and_r(v1202, v1254);
																						v1256 = bic_r(v1202, v1254);
																						v1257 = bsl_r(v1255, splat(2u32 as u32), v1203);
																						v1258 = lda_u32(v1208, v1255);
																						v1259 = bsl_r(v1255, v1258, v1210);
																						v1260 = any(&v1256);
																						if v1260 {
																							'b240: {
																								v1264 = and_r(v88, cne_r(v806, splat(4294967295u32 as u32)));
																								v1267 = and_r(v1264, splat(if ((v1132 == 0u32)) { u32::MAX } else { 0 }));
																								v1268 = and_r(v1256, v1267);
																								v1269 = bic_r(v1256, v1267);
																								v1270 = any(&v1268);
																								if v1270 {
																									v1273 = bsl_r(v1268, splat(65535u32 as u32), v1259);
																									v1276 = v1273;
																									break 'b240;
																								} else {
																									v1276 = v1259;
																									break 'b240;
																								}
																							}
																							v1277 = any(&v1269);
																							if v1277 {
																								v1280 = ceq_r(v806, splat(4294967295u32 as u32));
																								v1281 = bic_r(v1269, v1280);
																								v1284 = orr_r(v974, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(bsl_r(v1281, v806, splat(254u32 as u32)).0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																								v1287 = bsl_r(v1269, orr_r(v1284, splat(v1132.wrapping_shl(16u32 as u32) as u32)), v1276);
																								(v1214, v1215) = (v1257, v1287);
																								break 'b233;
																							} else {
																								(v1214, v1215) = (v1257, v1276);
																								break 'b233;
																							}
																						} else {
																							(v1214, v1215) = (v1257, v1259);
																							break 'b233;
																						}
																					} else {
																						(v1214, v1215) = (v1203, v1210);
																						break 'b233;
																					}
																				} else {
																					(v1214, v1215) = (v1180, splat(0u32 as u32));
																					break 'b233;
																				}
																			}
																			v1216 = ceq_r(v1214, splat(2u32 as u32));
																			v1218 = orr_r(v1216, ceq_r(v1214, splat(4u32 as u32)));
																			v1221 = orr_r(v1218, ceq_r(v1214, splat(5u32 as u32)));
																			v1222 = and_r(v1175, v1221);
																			v1225 = bsl_r(v1222, orr_r(v1133, splat(1u32.wrapping_shl(v1132 as u32) as u32)), v1133);
																			sta_u32(v1187, v1175, v1214);
																			sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1175, v1215);
																			v1237 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1238 = ld64n((fp as u64).wrapping_add(20992) as u64);
																			sta_u32(v1237, v1175, (lo::<2, 4>(v1238)));
																			v1245 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1183, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																			v1246 = ld64n((fp as u64).wrapping_add(20992) as u64);
																			sta_u32(v1245, v1175, (lo::<2, 4>(shr64(v1246, (32u64 as u32) % 64))));
																			v1251 = bic_r(v1175, v906);
																			v1252 = any(&v1251);
																			if v1252 {
																				v1290 = v1132.wrapping_add(1u32);
																				(v1131, v1132, v1133) = (v1251, v1290, v1225);
																				continue 'l210;
																			} else {
																				v1136 = v1225;
																				break 'b225;
																			}
																		} else {
																			v1136 = v1133;
																			break 'b225;
																		}
																	} else {
																		v1136 = v1133;
																		break 'b225;
																	}
																}
																v1138 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v1088.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32));
																v1143 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
																v1145 = orr_r(v908, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v734.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																v1147 = orr_r(v1145, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v909.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																v1149 = ceq_r(and_r(v1136, v1138), v1138);
																v1153 = and_r(v1089, orr_r(v1149, ceq_r(v734, splat(2u32 as u32))));
																v1154 = bic_r(v912, v1153);
																sta_u32(v1143, v912, orr_r(v1147, bsl_r(v1154, splat(0u32 as u32), splat(536870912u32 as u32))));
																sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v700, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v912, v1136);
																v1167 = bsl_r(v912, add_r(v700, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v482))), v700);
																v1169 = ne64(v480, v94);
																v1170 = and_r(v912, v1169);
																v1171 = bsl_r(v1170, splat(if false { u32::MAX } else { 0 }), v439);
																(v708, v709, v710, v711, v712, v713) = (v906, v1167, v910, v907, v908, v1171);
																break 'b87;
															}
														} else {
															(v708, v709, v710, v711, v712, v713) = (v906, v700, v910, v907, v908, v439);
															break 'b87;
														}
													} else {
														(v708, v709, v710, v711, v712, v713) = (v745, v700, v746, v437, v749, v439);
														break 'b87;
													}
												}
											} else {
												(v708, v709, v710, v711, v712, v713) = (v699, v700, v701, v437, v438, v439);
												break 'b87;
											}
										}
										v714 = bic_r(v450, v708);
										v715 = any(&v714);
										if v715 {
											v1293 = v432.wrapping_add(1u32);
											(v431, v432, v433, v434, v435, v436, v437, v438, v439) = (v714, v1293, v475, v709, v708, v710, v711, v712, v713);
											continue 'l34;
										} else {
											(v442, v443, v444) = (v708, v709, v710);
											break 'b46;
										}
									} else {
										(v442, v443, v444) = (v435, v434, v436);
										break 'b46;
									}
								} else {
									(v442, v443, v444) = (v435, v434, v436);
									break 'b46;
								}
							}
							v445 = bic_r(v301, v442);
							v446 = any(&v445);
							if v446 {
								'b61: {
									v1296 = and_r(v445, v204);
									v1297 = any(&v1296);
									if v1297 {
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v443)), R([vdupq_n_u32(0); 2]))), v1296, splat(8u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, v136);
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(0u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(255u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(4294967295u32 as u32));
										sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1296, splat(0u32 as u32));
										v1347 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										sta_u32(v235, v1296, v1347);
										v1349 = bsl_r(v1296, splat(0u32 as u32), v444);
										v1350 = orr_r(v442, v1296);
										(v1353, v1354) = (v1350, v1349);
										break 'b61;
									} else {
										(v1353, v1354) = (v442, v444);
										break 'b61;
									}
								}
								v1355 = bic_r(v445, v1353);
								v1356 = any(&v1355);
								if v1356 {
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v443)), R([vdupq_n_u32(0); 2]))), v1355, splat(6u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, v136);
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, v90);
									v1379 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
									sta_u32_o(v1379, v1355, orr_r(splat(255u32 as u32), v91));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(5u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, splat(4294967295u32 as u32));
									sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(6u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1355, splat(4294967295u32 as u32));
									(v1402, v1403, v1404, v1405, v1406) = (v1355, 0u32, v1354, v1353, splat(0u32 as u32));
									'l70: loop {
										'b81: {
											v1407 = any(&v1402);
											if v1407 {
												v1416 = clt_r(splat(v1403 as u32), v90);
												v1417 = and_r(v1402, v1416);
												v1418 = any(&v1417);
												if v1418 {
													'b99: {
														v1421 = fla((fp as u64).wrapping_add(15616), 8);
														v1422 = ie3d8cc86fdeadb74(cx, fp.wrapping_add(23040), v1417, a0, a1, v71, v1403, v1421);
														v1423 = add_r(v443, splat(8u32 as u32));
														v1425 = add_r(v1423, splat(4u32.wrapping_mul(v1403) as u32));
														v1427 = ceq_r(v1422, splat(1u32 as u32));
														v1428 = and_r(v1417, v1427);
														v1429 = bic_r(v1417, v1427);
														v1430 = any(&v1428);
														if v1430 {
															v1433 = ld64n((fp as u64).wrapping_add(15616) as u64);
															v1434 = i55f97227e989f508(cx, fp.wrapping_add(23040), v1428, a1, a4, v443, v1433);
															v1436 = ceq_r(v1434, splat(4294967295u32 as u32));
															v1437 = and_r(v1428, v1436);
															v1438 = bsl_r(v1437, splat(6u32 as u32), v1404);
															v1439 = orr_r(v1405, v1437);
															v1440 = bic_r(v1428, v1439);
															v1441 = bsl_r(v1440, splat(2u32 as u32), v1422);
															v1447 = lda_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1434, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1440);
															v1448 = bsl_r(v1440, v1447, splat(0u32 as u32));
															(v1451, v1452, v1453, v1454) = (v1441, v1438, v1439, v1448);
															break 'b99;
														} else {
															(v1451, v1452, v1453, v1454) = (v1422, v1404, v1405, splat(0u32 as u32));
															break 'b99;
														}
													}
													'b111: {
														v1456 = ceq_r(v1451, splat(6u32 as u32));
														v1457 = and_r(v1429, v1456);
														v1458 = bic_r(v1429, v1456);
														v1459 = bsl_r(v1457, splat(6u32 as u32), v1452);
														v1460 = orr_r(v1453, v1457);
														v1462 = ceq_r(v1451, splat(0u32 as u32));
														v1463 = and_r(v1458, v1462);
														v1464 = bsl_r(v1463, splat(8u32 as u32), v1459);
														v1465 = orr_r(v1460, v1463);
														v1466 = bic_r(v1417, v1465);
														v1467 = any(&v1466);
														if v1467 {
															v1471 = bsl_r(v1466, orr_r(v1406, splat(1u32.wrapping_shl(v1403 as u32) as u32)), v1406);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), v1425)), R([vdupq_n_u32(0); 2]))), v1466, v1451);
															sta_u32(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1466, v1454);
															v1487 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1488 = ld64n((fp as u64).wrapping_add(15616) as u64);
															sta_u32(v1487, v1466, (lo::<2, 4>(v1488)));
															v1495 = add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v1425, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2])));
															v1496 = ld64n((fp as u64).wrapping_add(15616) as u64);
															sta_u32(v1495, v1466, (lo::<2, 4>(shr64(v1496, (32u64 as u32) % 64))));
															v1503 = v1471;
															break 'b111;
														} else {
															v1503 = v1406;
															break 'b111;
														}
													}
													if v1467 {
														v1505 = v1403.wrapping_add(1u32);
														(v1402, v1403, v1404, v1405, v1406) = (v1466, v1505, v1464, v1465, v1503);
														continue 'l70;
													} else {
														(v1409, v1410, v1411) = (v1465, v1503, v1464);
														break 'b81;
													}
												} else {
													(v1409, v1410, v1411) = (v1405, v1406, v1404);
													break 'b81;
												}
											} else {
												(v1409, v1410, v1411) = (v1405, v1406, v1404);
												break 'b81;
											}
										}
										v1412 = bic_r(v1355, v1409);
										v1413 = any(&v1412);
										if v1413 {
											sta_u32_o(add64(a1, cat_w(add_r(a4, mul_r(splat(4u32 as u32), add_r(v443, splat(7u32 as u32)))), R([vdupq_n_u32(0); 2]))), v1412, v1410);
											v1514 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
											sta_u32(v235, v1412, v1514);
											v1516 = bsl_r(v1412, splat(0u32 as u32), v1411);
											v81 = v1516;
											break 'b5;
										} else {
											v81 = v1411;
											break 'b5;
										}
									}
								} else {
									v81 = v1354;
									break 'b5;
								}
							} else {
								v81 = v444;
								break 'b5;
							}
						}
					} else {
						v81 = v299;
						break 'b5;
					}
				}
			} else {
				v81 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v79 = if326c358b2111b41(cx, fp.wrapping_add(0), v25, v55, v59, a2, a3, a4, v64, a6, a7);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

