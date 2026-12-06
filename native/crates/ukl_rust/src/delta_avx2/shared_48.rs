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
pub(super) unsafe fn ic7195d7f75b210f8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: bool) -> bool {
	let mut v12: R<1>;
	let mut v18: R<1>;
	let mut v24: bool;
	let mut v41: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u32;
	let mut v67: u8;
	let mut v59: u64;
	let mut v60: u32;
	let mut v65: u8;
	let mut v76: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v89: u8;
	let mut v81: u64;
	let mut v82: u32;
	let mut v87: u8;
	let mut v90: u32;
	let mut v92: u64;
	let mut v95: u32;
	let mut v96: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v100: u32;
	let mut v114: u8;
	let mut v106: u64;
	let mut v107: u32;
	let mut v112: u8;
	let mut v116: bool;
	let mut v118: u32;
	let mut v126: u32;
	let mut v127: u64;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: i64;
	let mut v147: u32;
	let mut v143: u64;
	let mut v144: bool;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v203: u64;
	let mut v204: u64;
	let mut v206: u64;
	let mut v208: i64;
	let mut v164: bool;
	let mut v169: u32;
	let mut v226: u32;
	let mut v300: u64;
	let mut v302: bool;
	let mut v452: u32;
	let mut v454: bool;
	let mut v457: bool;
	let mut v170: u64;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u64;
	let mut v177: u64;
	let mut v179: i64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v227: u64;
	let mut v220: u64;
	let mut v221: u64;
	let mut v306: bool;
	let mut v307: R<1>;
	let mut v308: u64;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v458: bool;
	let mut v233: u32;
	let mut v241: u64;
	let mut v242: u64;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v309: u64;
	let mut v310: i64;
	let mut v311: u64;
	let mut v313: i64;
	let mut v314: bool;
	let mut v318: R<1>;
	let mut v319: bool;
	let mut v385: u32;
	let mut v245: u64;
	let mut v246: u64;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v324: bool;
	let mut v327: bool;
	let mut v386: u64;
	let mut v352: bool;
	let mut v392: u32;
	let mut v400: u64;
	let mut v401: u64;
	let mut v402: bool;
	let mut v403: R<1>;
	let mut v408: R<1>;
	let mut v409: bool;
	let mut v330: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v349: bool;
	let mut v404: u64;
	let mut v405: u64;
	let mut v410: R<1>;
	let mut v411: bool;
	let mut v256: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v266: u64;
	let mut v267: u64;
	let mut v270: u64;
	let mut v273: u64;
	let mut v276: u64;
	let mut v277: u64;
	let mut v335: R<1>;
	let mut v336: bool;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v338: u64;
	let mut v286: u64;
	let mut v360: u64;
	let mut v415: R<1>;
	let mut v433: R<1>;
	let mut v434: bool;
	let mut v425: u64;
	let mut v428: u64;
	let mut v429: u64;
	let mut v361: u64;
	let mut v362: i64;
	let mut v363: u64;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v370: u64;
	let mut v438: u64;
	'b3: {
		v12 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v24 = false;
		v41 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v41 as u64) as *mut u8, 0, 24);
		(((v41 as u64)) as *mut u64).write_unaligned(a1);
		v44 = (fp as u64).wrapping_add(1288);
		(((v44 as u64)) as *mut u32).write_unaligned(a2);
		v46 = (fp as u64).wrapping_add(1292);
		(((v46 as u64)) as *mut u32).write_unaligned(a3);
		v48 = (fp as u64).wrapping_add(1296);
		(((v48 as u64)) as *mut u8).write_unaligned((true as u8));
		v50 = v41.wrapping_add(8u64);
		v51 = (((v50 as u64)) as *const u32).read_unaligned();
		v52 = v41.wrapping_add(12u64);
		v53 = (((v52 as u64)) as *const u32).read_unaligned();
		if ((v51 >= v53)) {
			(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v67 = 0u8;
			break 'b3;
		} else {
			v59 = (((v41 as u64)) as *const u64).read_unaligned();
			v60 = (((v50 as u64)) as *const u32).read_unaligned();
			(((v50 as u64)) as *mut u32).write_unaligned(v60.wrapping_add(1u32));
			v65 = (((v59.wrapping_add(((v60 as u64))) as u64)) as *const u8).read_unaligned();
			v67 = v65;
			break 'b3;
		}
	}
	'b6: {
		if ((((v67 as u32)) != 1u32)) {
			v76 = false;
			break 'b6;
		} else {
			'b9: {
				v72 = (((v50 as u64)) as *const u32).read_unaligned();
				v73 = (((v52 as u64)) as *const u32).read_unaligned();
				if ((v72 >= v73)) {
					(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
					v89 = 0u8;
					break 'b9;
				} else {
					v81 = (((v41 as u64)) as *const u64).read_unaligned();
					v82 = (((v50 as u64)) as *const u32).read_unaligned();
					(((v50 as u64)) as *mut u32).write_unaligned(v82.wrapping_add(1u32));
					v87 = (((v81.wrapping_add(((v82 as u64))) as u64)) as *const u8).read_unaligned();
					v89 = v87;
					break 'b9;
				}
			}
			v90 = (v89 as u32);
			icea522d4621e4407(cx, fp.wrapping_add(4608), v12, a0);
			v92 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
			(((a0 as u64)) as *mut u64).write_unaligned(v92);
			v95 = 0u32;
			'l10: loop {
				'b13: {
					v96 = a0.wrapping_add(80u64);
					v98 = v96.wrapping_add(((v95 as u64)));
					v99 = (((v50 as u64)) as *const u32).read_unaligned();
					v100 = (((v52 as u64)) as *const u32).read_unaligned();
					if ((v99 >= v100)) {
						(((v41.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
						v114 = 0u8;
						break 'b13;
					} else {
						v106 = (((v41 as u64)) as *const u64).read_unaligned();
						v107 = (((v50 as u64)) as *const u32).read_unaligned();
						(((v50 as u64)) as *mut u32).write_unaligned(v107.wrapping_add(1u32));
						v112 = (((v106.wrapping_add(((v107 as u64))) as u64)) as *const u8).read_unaligned();
						v114 = v112;
						break 'b13;
					}
				}
				'b18: {
					(((v98 as u64)) as *mut u8).write_unaligned(v114);
					v116 = any(&v12);
					if v116 {
						v118 = v95.wrapping_add(1u32);
						if v116 {
							if ((v118 < 256u32)) {
								v95 = v118;
								continue 'l10;
							} else {
								v126 = 0u32;
								break 'b18;
							}
						} else {
							v126 = 0u32;
							break 'b18;
						}
					} else {
						v126 = 0u32;
						break 'b18;
					}
				}
				'l18: loop {
					'b25: {
						v127 = a0.wrapping_add(336u64);
						v130 = v127.wrapping_add((((v126 as u64)).wrapping_mul(4u64)));
						v131 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
						v133 = (((v131 as u64)) as u64);
						v135 = (v133.wrapping_shr(1u64 as u32) as i64);
						(((v130 as u64)) as *mut i32).write_unaligned(((((v135 ^ (((((v133 & 1u64)) as i64)).wrapping_neg()))) as i32)));
						if v116 {
							v147 = v126.wrapping_add(1u32);
							if v116 {
								if ((v147 < 256u32)) {
									v126 = v147;
									continue 'l18;
								} else {
									break 'b25;
								}
							} else {
								break 'b25;
							}
						} else {
							break 'b25;
						}
					}
					v143 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
					v144 = ((((v48 as u64)) as *const u8).read_unaligned() != 0);
					if ((!v144)) {
						v76 = false;
						break 'b6;
					} else {
						'b36: {
							if ((v90 == 0u32)) {
								if ((v143 > 64u64)) {
									(v162, v163) = (v18, false);
									break 'b36;
								} else {
									if ((0u64 < v143)) {
										v169 = 0u32;
										'l45: loop {
											v170 = a0.wrapping_add(1360u64);
											v173 = v170.wrapping_add((((v169 as u64)).wrapping_mul(16u64)));
											v174 = v173.wrapping_add(0u64);
											v175 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
											v177 = (((v175 as u64)) as u64);
											v179 = (v177.wrapping_shr(1u64 as u32) as i64);
											(((v174 as u64)) as *mut i64).write_unaligned(((v179 ^ (((((v177 & 1u64)) as i64)).wrapping_neg()))));
											v185 = v173.wrapping_add(8u64);
											v186 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
											(((v185 as u64)) as *mut i64).write_unaligned(((v186 as i64)));
											v189 = a0.wrapping_add(16u64);
											v190 = v169.wrapping_add(1u32);
											v191 = (v190 as u64);
											(((v189 as u64)) as *mut u64).write_unaligned(v191);
											if v116 {
												if v116 {
													if ((v191 < v143)) {
														v169 = v190;
														continue 'l45;
													} else {
														(v162, v163) = (v12, v24);
														break 'b36;
													}
												} else {
													(v162, v163) = (v12, v24);
													break 'b36;
												}
											} else {
												(v162, v163) = (v12, v24);
												break 'b36;
											}
										}
									} else {
										(v162, v163) = (v12, v24);
										break 'b36;
									}
								}
							} else {
								if ((v90 == 1u32)) {
									'b47: {
										v203 = a0.wrapping_add(24u64);
										v204 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
										v206 = (((v204 as u64)) as u64);
										v208 = (v206.wrapping_shr(1u64 as u32) as i64);
										(((v203 as u64)) as *mut i64).write_unaligned(((v208 ^ (((((v206 & 1u64)) as i64)).wrapping_neg()))));
										if ((!a4)) {
											v226 = 0u32;
											'l46: loop {
												v227 = a0.wrapping_add(2384u64);
												(((v227.wrapping_add((((v226 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
												if v116 {
													v233 = v226.wrapping_add(1u32);
													if v116 {
														if ((v233 < 4096u32)) {
															v226 = v233;
															continue 'l46;
														} else {
															break 'b47;
														}
													} else {
														break 'b47;
													}
												} else {
													break 'b47;
												}
											}
										} else {
											break 'b47;
										}
									}
									'b68: {
										v220 = a0.wrapping_add(32u64);
										v221 = a0.wrapping_add(40u64);
										(((v221 as u64)) as *mut u64).write_unaligned(0u64);
										(((v220 as u64)) as *mut u64).write_unaligned(0u64);
										if ((0u64 < v143)) {
											(v241, v242, v243, v244) = (0u64, 0u64, v24, v18);
											'l67: loop {
												'b114: {
													'b102: {
														'b92: {
															v245 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
															v246 = v241.wrapping_add(v245);
															if ((v242 > 0u64)) {
																if ((v245 == 0u64)) {
																	break 'b102;
																} else {
																	break 'b92;
																}
															} else {
																break 'b92;
															}
														}
														if ((v246 >= 4096u64)) {
															break 'b102;
														} else {
															v266 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
															v267 = a0.wrapping_add(2384u64);
															v270 = v267.wrapping_add((((v246 as u64)).wrapping_mul(4u64)));
															(((v270 as u64)) as *mut u32).write_unaligned(((v266 as u32)));
															v273 = (((v220 as u64)) as *const u64).read_unaligned();
															(((v220 as u64)) as *mut u64).write_unaligned(v273.wrapping_add(1u64));
															v276 = v266.wrapping_mul(v266);
															v277 = (((v221 as u64)) as *const u64).read_unaligned();
															(((v221 as u64)) as *mut u64).write_unaligned(v277.wrapping_add(v276));
															(v281, v282) = (v244, v243);
															break 'b114;
														}
													}
													v256 = orr_r(v244, v12);
													(v281, v282) = (v256, false);
													break 'b114;
												}
												v283 = bic_r(v12, v281);
												v284 = any(&v283);
												if v284 {
													v286 = v242.wrapping_add(1u64);
													if v284 {
														if ((v286 < v143)) {
															(v241, v242, v243, v244) = (v246, v286, v282, v281);
															continue 'l67;
														} else {
															(v249, v250) = (v281, v282);
															break 'b68;
														}
													} else {
														(v249, v250) = (v281, v282);
														break 'b68;
													}
												} else {
													(v249, v250) = (v281, v282);
													break 'b68;
												}
											}
										} else {
											(v249, v250) = (v18, v24);
											break 'b68;
										}
									}
									v251 = bic_r(v12, v249);
									v252 = any(&v251);
									if v252 {
										(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(1u64);
										(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
										(v162, v163) = (v251, v250);
										break 'b36;
									} else {
										(v162, v163) = (v251, v250);
										break 'b36;
									}
								} else {
									if ((v90 == 2u32)) {
										'b60: {
											v300 = (fp as u64).wrapping_add(2560);
											core::ptr::copy((v41 as u64) as *const u8, (v300 as u64) as *mut u8, 24);
											v302 = (0u64 < v143);
											if v302 {
												(v306, v307, v308) = (v24, v18, 0u64);
												'l59: loop {
													'b83: {
														v309 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
														v310 = (v309 as i64);
														v311 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
														v313 = (((v310 as u64)) as i64);
														v314 = (v313 >= (0i64 as i64));
														if v314 {
															v324 = (((v313 as u64)) < 4294967296u64);
															v327 = v324;
															break 'b83;
														} else {
															v327 = v314;
															break 'b83;
														}
													}
													'b105: {
														if ((!v327)) {
															v330 = orr_r(v307, v12);
															(v333, v334) = (v330, false);
															break 'b105;
														} else {
															(v333, v334) = (v307, v306);
															break 'b105;
														}
													}
													v335 = bic_r(v12, v333);
													v336 = any(&v335);
													if v336 {
														v338 = v308.wrapping_add(1u64);
														if v336 {
															if ((v338 < v143)) {
																(v306, v307, v308) = (v334, v333, v338);
																continue 'l59;
															} else {
																(v316, v317) = (v333, v334);
																break 'b60;
															}
														} else {
															(v316, v317) = (v333, v334);
															break 'b60;
														}
													} else {
														(v316, v317) = (v333, v334);
														break 'b60;
													}
												}
											} else {
												(v316, v317) = (v18, v24);
												break 'b60;
											}
										}
										v318 = bic_r(v12, v316);
										v319 = any(&v318);
										if v319 {
											'b95: {
												if ((v143 > 1024u64)) {
													break 'b95;
												} else {
													v352 = ((((v48 as u64)) as *const u8).read_unaligned() != 0);
													if ((!v352)) {
														break 'b95;
													} else {
														if v319 {
															i04c34db089ef8fd6(cx, fp.wrapping_add(4608), v318, a0);
															if v319 {
																if v302 {
																	v360 = 0u64;
																	'l135: loop {
																		v361 = i5604a147919246db(cx, fp.wrapping_add(4608), v318, v300);
																		v362 = (v361 as i64);
																		v363 = i5604a147919246db(cx, fp.wrapping_add(4608), v318, v300);
																		i40a2cc387650efb4(cx, fp.wrapping_add(4608), v318, a0, v362, v363);
																		if v319 {
																			v370 = v360.wrapping_add(1u64);
																			if v319 {
																				if ((v370 < v143)) {
																					v360 = v370;
																					continue 'l135;
																				} else {
																					(v162, v163) = (v318, v317);
																					break 'b36;
																				}
																			} else {
																				(v162, v163) = (v318, v317);
																				break 'b36;
																			}
																		} else {
																			(v162, v163) = (v318, v317);
																			break 'b36;
																		}
																	}
																} else {
																	(v162, v163) = (v318, v317);
																	break 'b36;
																}
															} else {
																(v162, v163) = (v318, v317);
																break 'b36;
															}
														} else {
															(v162, v163) = (v318, v317);
															break 'b36;
														}
													}
												}
											}
											v349 = if any(&v318) { false } else { v317 };
											(v162, v163) = (v18, v349);
											break 'b36;
										} else {
											(v162, v163) = (v318, v317);
											break 'b36;
										}
									} else {
										if ((v90 == 3u32)) {
											'b74: {
												if ((!a4)) {
													v385 = 0u32;
													'l73: loop {
														v386 = a0.wrapping_add(51536u64);
														(((v386.wrapping_add((((v385 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
														if v116 {
															v392 = v385.wrapping_add(1u32);
															if v116 {
																if ((v392 < 8192u32)) {
																	v385 = v392;
																	continue 'l73;
																} else {
																	break 'b74;
																}
															} else {
																break 'b74;
															}
														} else {
															break 'b74;
														}
													}
												} else {
													break 'b74;
												}
											}
											'b101: {
												if ((0u64 < v143)) {
													(v400, v401, v402, v403) = (0u64, 0u64, v24, v18);
													'l100: loop {
														'b136: {
															'b128: {
																'b121: {
																	v404 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
																	v405 = v400.wrapping_add(v404);
																	if ((v401 > 0u64)) {
																		if ((v404 == 0u64)) {
																			break 'b128;
																		} else {
																			break 'b121;
																		}
																	} else {
																		break 'b121;
																	}
																}
																if ((v405 >= 8192u64)) {
																	break 'b128;
																} else {
																	v425 = a0.wrapping_add(51536u64);
																	v428 = v425.wrapping_add((((v405 as u64)).wrapping_mul(4u64)));
																	v429 = i5604a147919246db(cx, fp.wrapping_add(4608), v12, v41);
																	(((v428 as u64)) as *mut u32).write_unaligned(((v429 as u32)));
																	(v433, v434) = (v403, v402);
																	break 'b136;
																}
															}
															v415 = orr_r(v403, v12);
															(v433, v434) = (v415, false);
															break 'b136;
														}
														v435 = bic_r(v12, v433);
														v436 = any(&v435);
														if v436 {
															v438 = v401.wrapping_add(1u64);
															if v436 {
																if ((v438 < v143)) {
																	(v400, v401, v402, v403) = (v405, v438, v434, v433);
																	continue 'l100;
																} else {
																	(v408, v409) = (v433, v434);
																	break 'b101;
																}
															} else {
																(v408, v409) = (v433, v434);
																break 'b101;
															}
														} else {
															(v408, v409) = (v433, v434);
															break 'b101;
														}
													}
												} else {
													(v408, v409) = (v18, v24);
													break 'b101;
												}
											}
											v410 = bic_r(v12, v408);
											v411 = any(&v410);
											if v411 {
												(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
												(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
												(v162, v163) = (v410, v409);
												break 'b36;
											} else {
												(v162, v163) = (v410, v409);
												break 'b36;
											}
										} else {
											v76 = false;
											break 'b6;
										}
									}
								}
							}
						}
						'b52: {
							v164 = ((((base_on(&v162, (v48 as u64)) as u64)) as *const u8).read_unaligned() != 0);
							if v164 {
								v452 = (((base_on(&v162, (v44 as u64)) as u64)) as *const u32).read_unaligned();
								v454 = if any(&v162) { ((v452 == a3)) } else { v164 };
								v457 = v454;
								break 'b52;
							} else {
								v457 = v164;
								break 'b52;
							}
						}
						v458 = if any(&v162) { v457 } else { v163 };
						v76 = v458;
						break 'b6;
					}
				}
			}
		}
	}
	return v76;
}

/// `wv_port`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic76e54c94fac97ba(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: u32;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	'b3: {
		v1 = k;
		v15 = i7d989cea28c958fe(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i7ec8012f38074711(cx, fp.wrapping_add(2560), v28, a0, a1, a2, a3, a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic79c1383d6ccdf3c(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v132: R<1>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<1>;
	let mut v152: R<1>;
	let mut v150: R<1>;
	let mut v153: u32;
	v5 = k;
	v35 = 0u32;
	v43 = false;
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v5);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v45)) {
					(v65, v66, v67, v68, v69) = (v60, 0u32, splat(if v43 { u32::MAX } else { 0 }), splat(v35 as u32), splat(v35 as u32));
					'l8: loop {
						'b16: {
							'b13: {
								v75 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
								v76 = a4.wrapping_add(v75);
								v77 = a5.wrapping_add(v75);
								v81 = v76.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v82 = (((base_on(&v65, (v81 as u64)) as u64)) as *const u32).read_unaligned();
								if ((v82 == 0u32)) {
									v99 = v67;
									break 'b13;
								} else {
									'b17: {
										v104 = (((base_on(&v65, (v77.wrapping_add(360u64) as u64)) as u64)) as *const u32).read_unaligned();
										v105 = (v104 != 0u32);
										if v105 {
											v113 = splat(if v105 { u32::MAX } else { 0 });
											break 'b17;
										} else {
											v109 = (((base_on(&v65, (v77.wrapping_add(364u64) as u64)) as u64)) as *const u32).read_unaligned();
											v111 = bsl_r(v65, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
											v113 = v111;
											break 'b17;
										}
									}
									v114 = bsl_r(v65, v113, v67);
									v115 = (words1(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = ie25c68c12cac26a7(cx, fp.wrapping_add(20480), v65, v51, v123, v126, v76, v77);
												if v127 {
													v130 = bsl_r(v65, splat(1u32 as u32), v68);
													v134 = v130;
													break 'b30;
												} else {
													v132 = bsl_r(v65, splat(0u32 as u32), v68);
													v134 = v132;
													break 'b30;
												}
											}
											'b33: {
												(((v81 as u64)) as *mut u32).write_unaligned((words1(v134)[last(&v65)] as u32));
												if v127 {
													v140 = v76.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
													v141 = (((v140 as u64)) as *const u32).read_unaligned();
													(((v140 as u64)) as *mut u32).write_unaligned(v141.wrapping_add(1u32));
													break 'b33;
												} else {
													break 'b33;
												}
											}
											'b36: {
												if v127 {
													v147 = i5080dea36c4f889d(cx, fp.wrapping_add(20480), v65, v51, v123, v126, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words1(v152)[first(&v65) & 7] as u32);
											i85a55303f8996ecd(cx, fp.wrapping_add(20480), v65, v76, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							i85a55303f8996ecd(cx, fp.wrapping_add(20480), v65, v76, 0u32);
							(v93, v94, v95) = (v99, v68, v69);
							break 'b16;
						}
						v96 = bic_r(v65, v59);
						v97 = any(&v96);
						if v97 {
							v156 = v66.wrapping_add(1u32);
							if v97 {
								if ((v156 < v45)) {
									(v65, v66, v67, v68, v69) = (v96, v156, v93, v94, v95);
									continue 'l8;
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
			} else {
				break 'b7;
			}
		}
		v85 = bic_r(v60, v59);
		v86 = any(&v85);
		if v86 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v85);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7bf771c7c95433e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v56: R<1>;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v6 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = add_r(a1, splat(a3 as u32));
			v18 = clt_r(v16, a2);
			v19 = bic_r(v0, v18);
			v20 = bsl_r(v19, a2, v16);
			(v26, v27, v28, v29) = (v0, a1, splat(v6 as u32), v5);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(v27, v20);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							v45 = lda_u8(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v39);
							v48 = cge_r(v45, splat(128u32 as u32));
							v49 = and_r(v39, v48);
							v50 = bsl_r(v49, splat(4294967295u32 as u32), v28);
							v51 = orr_r(v29, v49);
							v52 = bic_r(v39, v51);
							v53 = any(&v52);
							if v53 {
								v56 = add_r(v27, splat(1u32 as u32));
								(v26, v27, v28, v29) = (v52, v56, v50, v51);
								continue 'l3;
							} else {
								(v32, v33) = (v51, v50);
								break 'b9;
							}
						} else {
							(v32, v33) = (v29, v28);
							break 'b9;
						}
					} else {
						(v32, v33) = (v29, v28);
						break 'b9;
					}
				}
				v34 = bic_r(v0, v32);
				v35 = bsl_r(v34, v20, v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v22 = ic87a1a250fe0992e(cx, fp.wrapping_add(0), v0, v10, a1, a2, a3);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c2634f81db9ad4(cx: Cx) {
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
	ie8c1b536ebb03e92(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_open`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c6cc9961810b64(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
	let mut v13: R<1>;
	let mut v41: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v60: u64;
	let mut v64: u8;
	let mut v68: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u8;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v107: u32;
	let mut v109: bool;
	let mut v122: u64;
	let mut v124: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v140: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v111: u32;
	let mut v153: u64;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v187: u32;
	let mut v188: bool;
	let mut v189: bool;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v219: u64;
	let mut v222: u64;
	let mut v225: u64;
	let mut v230: u32;
	let mut v238: u32;
	let mut v246: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v258: u32;
	let mut v266: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v275: R<1>;
	let mut v278: u64;
	let mut v276: bool;
	let mut v284: bool;
	'b4: {
		v13 = k;
		v41 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v42 = (((a1 as u64)) as *const u64).read_unaligned();
		v44 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v46 = (((a3.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v48 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v50 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v52 = (((v42.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v53 = v50.wrapping_sub(v52);
		if ((0u32 < v48)) {
			v56 = 0u32;
			'l3: loop {
				'b9: {
					v57 = (fp as u64).wrapping_add(13824);
					v60 = v57.wrapping_add((((v56 as u64)).wrapping_mul(4u64)));
					v64 = (((v41.wrapping_add(((32u32.wrapping_add(v56) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v64 as u32)) == 1u32)) {
						v107 = 8u32;
						break 'b9;
					} else {
						v107 = 65540u32;
						break 'b9;
					}
				}
				(((v60 as u64)) as *mut u32).write_unaligned(v107);
				v109 = any(&v13);
				if v109 {
					v111 = v56.wrapping_add(1u32);
					if v109 {
						if ((v111 < v48)) {
							v56 = v111;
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
	v68 = (fp as u64).wrapping_add(15872);
	core::ptr::write_bytes((v68 as u64) as *mut u8, 0, 24);
	(((v68 as u64)) as *mut u32).write_unaligned(65540u32);
	v71 = (fp as u64).wrapping_add(15876);
	(((v71 as u64)) as *mut u32).write_unaligned(8u32);
	v73 = (fp as u64).wrapping_add(15880);
	(((v73 as u64)) as *mut u32).write_unaligned(4u32);
	v75 = (fp as u64).wrapping_add(15884);
	(((v75 as u64)) as *mut u32).write_unaligned(4u32);
	v77 = (fp as u64).wrapping_add(15888);
	(((v77 as u64)) as *mut u32).write_unaligned(4u32);
	v79 = (fp as u64).wrapping_add(15892);
	(((v79 as u64)) as *mut u32).write_unaligned(4u32);
	v81 = (fp as u64).wrapping_add(16640);
	core::ptr::write_bytes((v81 as u64) as *mut u8, 0, 8);
	(((v81 as u64)) as *mut u32).write_unaligned(65540u32);
	v84 = (fp as u64).wrapping_add(16644);
	(((v84 as u64)) as *mut u32).write_unaligned(4u32);
	v86 = (fp as u64).wrapping_add(13824);
	v88 = (((v41.wrapping_add(48u64) as u64)) as *const u8).read_unaligned();
	v90 = if77eaf9abc5f7b18(cx, fp.wrapping_add(25600), v13, a2, a5, 1u32, v86, v48, ((v88 as u32)), v52);
	v91 = if77eaf9abc5f7b18(cx, fp.wrapping_add(25600), v13, a2, a5, 1u32, v68, 6u32, 0u32, v50);
	v92 = if77eaf9abc5f7b18(cx, fp.wrapping_add(25600), v13, a2, a5, 1u32, v81, 2u32, 0u32, v53);
	v93 = ceq_r(v90, splat(4294967295u32 as u32));
	v95 = orr_r(v93, ceq_r(v91, splat(4294967295u32 as u32)));
	v98 = orr_r(v95, ceq_r(v92, splat(4294967295u32 as u32)));
	v99 = and_r(v13, v98);
	v100 = bic_r(v13, v99);
	v101 = any(&v100);
	if v101 {
		'b14: {
			if ((v44 != 4294967295u32)) {
				v122 = (fp as u64).wrapping_add(20224);
				i54b53900a77b4d42(cx, fp.wrapping_add(25600), v100, a0, v44);
				v124 = (fp as u64).wrapping_add(34304);
				core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 80);
				v127 = (((v122.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v128 = i66e97e4abdc83e73(cx, fp.wrapping_add(25600), v100, a0, v44);
				v130 = (((v128.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
				v131 = (v130 as u32);
				v132 = add_r(v90, splat(8u32 as u32));
				stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v132, 1, v100, splat(v127 as u32));
				v136 = add_r(v90, splat(208u32 as u32));
				stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v136, 1, v100, splat(v44 as u32));
				v140 = add_r(v90, splat(144u32 as u32));
				v142 = add64(splat64(a2 as u64), cat_w(v140, R([vdupq_n_u32(0); 1])));
				stg_u64_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v140, 1, v100, splat64(((v131 as i64)) as u64));
				v145 = add_r(v90, splat(4u32 as u32));
				v147 = add64(splat64(a2 as u64), cat_w(v145, R([vdupq_n_u32(0); 1])));
				v148 = ld_u32((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v100, v145), 1);
				{ let i = words1(v145); stj_u32(v100, orr_r(v148, splat(82u32 as u32)), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				break 'b14;
			} else {
				break 'b14;
			}
		}
		'b21: {
			v153 = (fp as u64).wrapping_add(17664);
			i9b0baa75bd29e828(cx, fp.wrapping_add(25600), v100, a0);
			v155 = (fp as u64).wrapping_add(40960);
			core::ptr::copy((v155 as u64) as *const u8, (v153 as u64) as *mut u8, 216);
			v157 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = i83ba54c10a8bcece(cx, fp.wrapping_add(25600), v100, a2, a5, 1u32, v90, v157, true);
			v159 = ceq_r(v158, R([vdupq_n_u32(0); 1]));
			v160 = v159;
			v161 = bic_r(v100, v160);
			v162 = any(&v161);
			if v162 {
				v164 = i83ba54c10a8bcece(cx, fp.wrapping_add(25600), v161, a2, a5, 1u32, v91, 0u32, false);
				v166 = bsl_r(v161, ceq_r(v164, R([vdupq_n_u32(0); 1])), v159);
				v169 = v166;
				break 'b21;
			} else {
				v169 = v159;
				break 'b21;
			}
		}
		'b24: {
			v170 = v169;
			v171 = bic_r(v100, v170);
			v172 = any(&v171);
			if v172 {
				v174 = i83ba54c10a8bcece(cx, fp.wrapping_add(25600), v171, a2, a5, 1u32, v92, 0u32, false);
				v176 = bsl_r(v171, ceq_r(v174, R([vdupq_n_u32(0); 1])), v169);
				v179 = v176;
				break 'b24;
			} else {
				v179 = v169;
				break 'b24;
			}
		}
		v180 = v179;
		v181 = and_r(v100, v180);
		v182 = orr_r(v99, v181);
		v183 = bic_r(v100, v182);
		v184 = any(&v183);
		if v184 {
			'b29: {
				v187 = (((v41.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v188 = (v187 != 0u32);
				v189 = (!v188);
				if v189 {
					v192 = ic0c0737f511576cd(cx, fp.wrapping_add(25600), v183, a2, a5, 1u32, v90, v52);
					v193 = ceq_r(v192, R([vdupq_n_u32(0); 1]));
					v196 = v193;
					break 'b29;
				} else {
					v196 = splat(if v189 { u32::MAX } else { 0 });
					break 'b29;
				}
			}
			'b32: {
				v197 = v196;
				v198 = bic_r(v183, v197);
				v199 = any(&v198);
				if v199 {
					v201 = ic0c0737f511576cd(cx, fp.wrapping_add(25600), v198, a2, a5, 1u32, v92, v53);
					v203 = bsl_r(v198, ceq_r(v201, R([vdupq_n_u32(0); 1])), v196);
					v206 = v203;
					break 'b32;
				} else {
					v206 = v196;
					break 'b32;
				}
			}
			v207 = v206;
			v208 = and_r(v183, v207);
			v209 = orr_r(v182, v208);
			v210 = bic_r(v183, v209);
			v211 = any(&v210);
			if v211 {
				'b38: {
					(((a2.wrapping_add(320u64) as u64)) as *mut u64).write_unaligned(240u64);
					(((a2.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(811155788u32);
					(((a2.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(1u32);
					v219 = a2.wrapping_add(336u64);
					(((v219 as u64)) as *mut u64).write_unaligned((l64(cat_w(v90, R([vdupq_n_u32(0); 1])))[last(&v210)] as u64));
					v222 = a2.wrapping_add(344u64);
					(((v222 as u64)) as *mut u64).write_unaligned((l64(cat_w(v91, R([vdupq_n_u32(0); 1])))[last(&v210)] as u64));
					v225 = a2.wrapping_add(352u64);
					(((v225 as u64)) as *mut u64).write_unaligned((l64(cat_w(v92, R([vdupq_n_u32(0); 1])))[last(&v210)] as u64));
					if v211 {
						v230 = 360u32;
						'l37: loop {
							(((a2.wrapping_add(((v230 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
							if v211 {
								v238 = v230.wrapping_add(4u32);
								if v211 {
									if ((v238 < 432u32)) {
										v230 = v238;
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
				'b46: {
					if v211 {
						v246 = 0u32;
						'l45: loop {
							v249 = a2.wrapping_add(((432u32.wrapping_add(v246) as u64)));
							v252 = (((v41.wrapping_add(((v246 as u64))) as u64)) as *const u32).read_unaligned();
							(((v249 as u64)) as *mut u32).write_unaligned(v252);
							if v211 {
								v258 = v246.wrapping_add(4u32);
								if v211 {
									if ((v258 < 128u32)) {
										v246 = v258;
										continue 'l45;
									} else {
										break 'b46;
									}
								} else {
									break 'b46;
								}
							} else {
								break 'b46;
							}
						}
					} else {
						break 'b46;
					}
				}
				'b57: {
					if v188 {
						v266 = iac799a9757d2bccc(cx, fp.wrapping_add(25600), v210, a0, a2, v52, a5);
						v268 = ceq_r(v266, splat(4294967295u32 as u32));
						v269 = and_r(v210, v268);
						v270 = orr_r(v209, v269);
						v271 = bic_r(v210, v270);
						v272 = any(&v271);
						if v272 {
							v278 = a2.wrapping_add(392u64);
							(((v278 as u64)) as *mut u64).write_unaligned((l64(cat_w(v266, R([vdupq_n_u32(0); 1])))[last(&v271)] as u64));
							v275 = v271;
							break 'b57;
						} else {
							v275 = v271;
							break 'b57;
						}
					} else {
						v275 = v210;
						break 'b57;
					}
				}
				v276 = any(&v275);
				if v276 {
					v284 = idcafb06b740162c5(cx, fp.wrapping_add(25600), v275, a5, a4, ((v46 as u64)));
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

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7d235b25af17138(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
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
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = ie4110da55625581c(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = i50355e1ef9c6f038(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = i9449a0f10f135d2e(cx, fp.wrapping_add(0), v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `wv_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80ab4465920f9d0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v18: u32;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v55: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v72: R<1>;
	let mut v75: u32;
	'b3: {
		v1 = k;
		v18 = 0u32;
		v22 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a10), splat(0u32 as u32))));
		v29 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v26), 1);
		v30 = iea754ffa438d9f03(cx, fp.wrapping_add(11264), v1, a1, v29, a11);
		v31 = ic76e54c94fac97ba(cx, fp.wrapping_add(11264), v1, a1, a4, a6, a10, a11, a12);
		v32 = ceq_r(v31, a9);
		v33 = v32;
		v34 = and_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(v30, splat(8u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v37), 1);
			v41 = add_r(a8, splat(8u32 as u32));
			v44 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v34, v41), 1);
			v46 = bsl_r(v34, ceq_r(v40, v44), v32);
			(v49, v50, v51, v52) = (v1, 0u32, splat(v18 as u32), v46);
			break 'b3;
		} else {
			(v49, v50, v51, v52) = (v1, 0u32, splat(v18 as u32), v32);
			break 'b3;
		}
	}
	'l3: loop {
		'b8: {
			v53 = any(&v49);
			if v53 {
				v57 = add_r(a8, splat(8u32 as u32));
				v60 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v49, v57), 1);
				v61 = bsl_r(v49, v60, v51);
				v64 = and_r(clt_r(splat(v50 as u32), v61), v52);
				v65 = and_r(v49, v64);
				v66 = any(&v65);
				if v66 {
					v69 = id5538ef4ff36145c(cx, fp.wrapping_add(11264), v65, a0, a1, a2, a3, a4, a5, a6, a7, a8, v50);
					v70 = id5538ef4ff36145c(cx, fp.wrapping_add(11264), v65, a0, a1, a2, a3, a4, a5, a6, a10, v30, v50);
					v72 = bsl_r(v65, eq64(v69, v70), v52);
					if v66 {
						v75 = v50.wrapping_add(1u32);
						(v49, v50, v51, v52) = (v65, v75, v61, v72);
						continue 'l3;
					} else {
						v55 = v72;
						break 'b8;
					}
				} else {
					v55 = v52;
					break 'b8;
				}
			} else {
				v55 = v52;
				break 'b8;
			}
		}
		return v55;
	}
}

/// `wv_lost`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic80e50767b7b2178(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> bool {
	let mut v1: R<1>;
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
			v24 = i0deee49e3a339e49(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3, a4);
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

/// `anti_rows_anti_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic812dd8008d13870(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	v51 = (fp as u64).wrapping_add(8704);
	v52 = (fp as u64).wrapping_add(14336);
	i2a65e354c8445799(cx, fp.wrapping_add(22528), v6);
	v54 = (fp as u64).wrapping_add(39424);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = i1589d6829c219f01(cx, fp.wrapping_add(22528), v6, a29);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i31c96e1c255d59d3(cx, fp.wrapping_add(22528), v6, v57);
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
				v107 = (words1(bsl_r(v105, splat(0u32 as u32), splat(1u32 as u32)))[first(&v80) & 7] as u32);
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
			v120 = (fp as u64).wrapping_add(20992);
			core::ptr::copy((v68 as u64) as *const u8, (v120 as u64) as *mut u8, 32);
			v123 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v124 = i66e97e4abdc83e73(cx, fp.wrapping_add(22528), v6, v51, v123);
			v125 = (fp as u64).wrapping_add(21000);
			v126 = (((v125 as u64)) as *const u64).read_unaligned();
			v128 = v124.wrapping_add(((v126 as u64)));
			v130 = (((v65.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i66e97e4abdc83e73(cx, fp.wrapping_add(22528), v6, v51, v130);
			i39b56ee3d76e2899(cx, fp.wrapping_add(22528), v6, v51, v120, v128, v131, a30, a31, a27, a28);
			return ;
		}
	}
}

/// `ch_sk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic81cd6190d638660(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: R<1>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	v0 = k;
	v6 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v7 = i44a083cce78e90e0(cx, fp.wrapping_add(17408), v0, a0, v6, a1);
	v8 = fla((fp as u64).wrapping_add(14080), 80);
	i3291427a7694ae4b(cx, fp.wrapping_add(17408), v0, a0, v7);
	v10 = fla((fp as u64).wrapping_add(26112), 80);
	cpyb((fp as u64).wrapping_add(14080), (fp as u64).wrapping_add(26112), &v0, 80);
	v12 = i151aedc7069fe6e7(cx, fp.wrapping_add(17408), v0, v8, a1, splat(2u32 as u32));
	return v12;
}

/// `chains_finish_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic83b57c7a3bcbe3d(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v61 = id8df326d953993b2(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words1(v113)[first(&v53) & 7] != 0);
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
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v79, v139);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8522329dddd67e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u32, a5: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v22: u64;
	let mut v24: u64;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	'b5: {
		v1 = k;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v25 = add_r(a2, splat(12u32 as u32));
		v28 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v1, v25), 1);
		v33 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v28.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v34 = and_r(v1, v33);
		v35 = bic_r(v1, v34);
		v36 = any(&v35);
		if v36 {
			'b6: {
				v38 = (a5 > (0i64 as i32));
				if v38 {
					v45 = 3u32;
					break 'b6;
				} else {
					v45 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v46 = mul_r(splat(8u32 as u32), a3);
				v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v45 as u32))));
				v52 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v49), 1);
				if v38 {
					v56 = 2u32;
					break 'b9;
				} else {
					v56 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v59 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v46, splat(v56 as u32))));
				v62 = ldg_u32_o((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v35, v59), 1);
				v63 = ia17f6a6d4a899b5d(cx, fp.wrapping_add(10240), v35, a0, a1, a2, a3, v52, a4, v62);
				v64 = ceq_r(v63, splat(4294967295u32 as u32));
				v65 = v64;
				v66 = and_r(v35, v65);
				v67 = any(&v66);
				if v67 {
					v69 = ia17f6a6d4a899b5d(cx, fp.wrapping_add(10240), v66, a0, a1, a2, a3, v52, a4, v52);
					v71 = bsl_r(v66, ceq_r(v69, splat(a4 as u32)), v64);
					v74 = v71;
					break 'b12;
				} else {
					v74 = v64;
					break 'b12;
				}
			}
			v75 = bsl_r(v35, v74, splat(if true { u32::MAX } else { 0 }));
			v41 = v75;
			break 'b5;
		} else {
			v41 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v41;
}

/// `text_ascii`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic87a1a250fe0992e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: u32;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v24: R<1>;
	let mut v46: R<1>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v6 = 0u32;
	v10 = add_r(a1, splat(a3 as u32));
	v12 = clt_r(v10, a2);
	v13 = bic_r(v0, v12);
	v14 = bsl_r(v13, a2, v10);
	(v16, v17, v18, v19) = (v0, a1, splat(v6 as u32), v5);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, v14);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v35 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v17), 1);
					v38 = cge_r(v35, splat(128u32 as u32));
					v39 = and_r(v29, v38);
					v40 = bsl_r(v39, splat(4294967295u32 as u32), v18);
					v41 = orr_r(v19, v39);
					v42 = bic_r(v29, v41);
					v43 = any(&v42);
					if v43 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18, v19) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v22, v23) = (v41, v40);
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
		v24 = bic_r(v0, v22);
		return bsl_r(v24, v14, v23);
	}
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic87b024f2e471089(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: i64;
	let mut v74: i64;
	let mut v55: u32;
	let mut v59: i64;
	let mut v64: i64;
	let mut v65: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v72: i64;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i7b08cf199c99af92(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), v45);
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i7b08cf199c99af92(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), v45);
			v64 = i7b08cf199c99af92(cx, fp.wrapping_add(3072), v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), v45);
			v65 = (v59 as u64);
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v69 = v65.wrapping_shl(((v67 as u64)) as u32);
			v72 = (((v69 | ((v64 as u64)))) as i64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `wave_head_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8c600d652758c2b(cx: Cx) {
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
	ia6c2a09d544928b9(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8ed645ea1364312(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `order_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic90da1265d316c3d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<1>;
	let mut v95: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v109: R<1>;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: u64;
	let mut v117: u32;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(30208), v5);
	v53 = (fp as u64).wrapping_add(47104);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v5, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v60 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v5, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v5, v97);
			v99 = bic_r(v5, v98);
			v100 = any(&v99);
			if v100 {
				v102 = fla((fp as u64).wrapping_add(24576), 144);
				ibffa528a3250b889(cx, fp.wrapping_add(30208), v99, v50, v64, v67);
				v104 = fla((fp as u64).wrapping_add(44544), 144);
				cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(44544), &v99, 144);
				v107 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(116u64)) as *const u8, iota(0), 144);
				v109 = ld_u32(((fp as u64).wrapping_add(24576).wrapping_add(128u64)) as *const u8, iota(0), 144);
				v111 = (((v64.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v112 = i66e97e4abdc83e73(cx, fp.wrapping_add(30208), v99, v50, v111);
				v113 = v112.wrapping_add(352u64);
				(((v113 as u64)) as *mut u64).write_unaligned((l64(cat_w(sub_r(v109, splat(384u32 as u32)), R([vdupq_n_u32(0); 1])))[last(&v99)] as u64));
				v117 = (((fp as u64).wrapping_add(24576).wrapping_add(116u64).wrapping_add(first(&v99) as u64 * 144)) as *const u32).read_unaligned();
				i9034cff5125b3161(cx, fp.wrapping_add(30208), v99, v112, v117);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `blob_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic91a3f3095c58c26(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v150: R<2>;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v156: u64;
	let mut v157: R<2>;
	let mut v10: R<1>;
	let mut v17: bool;
	let mut v18: i64;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v52: R<1>;
	let mut v67: bool;
	let mut v79: bool;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v110: R<1>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v128: R<1>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v90: R<1>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v98: u64;
	let mut v160: u64;
	let mut v100: R<2>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v107: u32;
	let mut v147: R<1>;
	'b3: {
		v3 = k;
		v150 = fla((fp as u64).wrapping_add(0), 4);
		v151 = (fp as u64).wrapping_add(0);
		v152 = a2.wrapping_sub(v151);
		v153 = add64(v150, splat64(v152 as u64));
		v154 = fla((fp as u64).wrapping_add(0), 4);
		v155 = (fp as u64).wrapping_add(0);
		v156 = a3.wrapping_sub(v155);
		v157 = add64(v154, splat64(v156 as u64));
		v10 = R([vdupq_n_u32(0); 1]);
		v17 = false;
		v18 = 0i64;
		v19 = fla((fp as u64).wrapping_add(6400), 352);
		v21 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
		v22 = fla((fp as u64).wrapping_add(17664), 352);
		v23 = (l64(a0)[first(&v3) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			i6c5e92612631f339(cx, fp.wrapping_add(30208), v3, a0, a1, 0u32, v21);
			v30 = fla((fp as u64).wrapping_add(59392), 352);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(59392), &v3, 352);
			break 'b3;
		} else {
			icd1eb164b7eeaea5(cx, fp.wrapping_add(30208), v3, v23, a1, 0u32, v21);
			v34 = fla((fp as u64).wrapping_add(59392), 352);
			cpyb((fp as u64).wrapping_add(17664), (fp as u64).wrapping_add(59392), &v3, 352);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(17664), &v3, 352);
	v38 = i1c7f7e89fe296d29(cx, fp.wrapping_add(30208), v3, v19);
	(v40, v41, v42, v43, v44, v45, v46, v47) = (v3, v38, splat64(v18 as u64), v10, splat64(v18 as u64), splat64(v18 as u64), splat64(v18 as u64), splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v48 = any(&v40);
			if v48 {
				v56 = cne_r(v41, splat(4294967295u32 as u32));
				v57 = and_r(v40, v56);
				v58 = any(&v57);
				if v58 {
					(v63, v64, v65, v66) = (v57, 1u32, splat(if true { u32::MAX } else { 0 }), v42);
					'l10: loop {
						'b15: {
							v67 = any(&v63);
							if v67 {
								'b16: {
									v79 = (v64 < 4u32);
									if v79 {
										v82 = bsl_r(v63, v65, splat(if v79 { u32::MAX } else { 0 }));
										v85 = v82;
										break 'b16;
									} else {
										v85 = splat(if v79 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v86 = v85;
								v87 = and_r(v63, v86);
								v88 = any(&v87);
								if v88 {
									v90 = ic6c878647d143c65(cx, fp.wrapping_add(39936), v87, a0, a1, v41);
									v91 = fla((fp as u64).wrapping_add(36608), 80);
									i7de1537e5475e705(cx, fp.wrapping_add(39936), v87, a0, v90);
									v93 = fla((fp as u64).wrapping_add(48640), 80);
									cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v87, 80);
									v95 = i151aedc7069fe6e7(cx, fp.wrapping_add(39936), v87, v91, v41, splat(v64 as u32));
									v96 = bsl_w(v87, v95, v66);
									v98 = ((v64 as u64)).wrapping_mul(8u64);
									v160 = v98.wrapping_shl(5u64 as u32);
									v100 = { let lo: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add((v160 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let hi: R<1> = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v152 as u64)).wrapping_add((v160 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); R::<2>(core::array::from_fn(|r| if r < 1 { lo.0[r] } else { hi.0[r - 1] })) };
									v102 = bsl_r(v87, eq64(v96, v100), v65);
									v103 = bic_r(v87, v43);
									v104 = any(&v103);
									if v104 {
										v107 = v64.wrapping_add(1u32);
										(v63, v64, v65, v66) = (v103, v107, v102, v96);
										continue 'l10;
									} else {
										(v69, v70) = (v102, v96);
										break 'b15;
									}
								} else {
									(v69, v70) = (v65, v66);
									break 'b15;
								}
							} else {
								(v69, v70) = (v65, v66);
								break 'b15;
							}
						}
						'b21: {
							v71 = bic_r(v57, v43);
							v73 = ceq_r(v69, R([vdupq_n_u32(0); 1]));
							v74 = and_r(v71, v73);
							v75 = bic_r(v71, v74);
							v76 = bic_r(v75, v43);
							v77 = any(&v76);
							if v77 {
								v110 = ic6c878647d143c65(cx, fp.wrapping_add(39936), v76, a0, a1, v41);
								v111 = fla((fp as u64).wrapping_add(36608), 80);
								i7de1537e5475e705(cx, fp.wrapping_add(39936), v76, a0, v110);
								v113 = fla((fp as u64).wrapping_add(48640), 80);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
								v115 = i151aedc7069fe6e7(cx, fp.wrapping_add(39936), v76, v111, v41, splat(4u32 as u32));
								v116 = bsl_w(v76, v115, v44);
								{ let v = (lo::<1, 2>(v116)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v76, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v119 = add64(v157, splat64(128u64 as u64));
								v120 = ic6c878647d143c65(cx, fp.wrapping_add(39936), v76, a0, a1, v41);
								i7de1537e5475e705(cx, fp.wrapping_add(39936), v76, a0, v120);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
								v123 = i151aedc7069fe6e7(cx, fp.wrapping_add(39936), v76, v111, v41, splat(5u32 as u32));
								v124 = bsl_w(v76, v123, v45);
								{ let v = (lo::<1, 2>(v124)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v76, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v127 = add64(v157, splat64(256u64 as u64));
								v128 = ic6c878647d143c65(cx, fp.wrapping_add(39936), v76, a0, a1, v41);
								i7de1537e5475e705(cx, fp.wrapping_add(39936), v76, a0, v128);
								cpyb((fp as u64).wrapping_add(36608), (fp as u64).wrapping_add(48640), &v76, 80);
								v131 = i151aedc7069fe6e7(cx, fp.wrapping_add(39936), v76, v111, v41, splat(6u32 as u32));
								v132 = bsl_w(v76, v131, v46);
								{ let v = (lo::<1, 2>(v132)); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v76, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v156 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
								v135 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), v47);
								v136 = orr_r(v43, v76);
								(v139, v140, v141, v142, v143) = (v136, v116, v124, v132, v135);
								break 'b21;
							} else {
								(v139, v140, v141, v142, v143) = (v43, v44, v45, v46, v47);
								break 'b21;
							}
						}
						v144 = bic_r(v57, v139);
						v145 = any(&v144);
						if v145 {
							v147 = i1c7f7e89fe296d29(cx, fp.wrapping_add(30208), v144, v19);
							(v40, v41, v42, v43, v44, v45, v46, v47) = (v144, v147, v70, v139, v140, v141, v142, v143);
							continue 'l4;
						} else {
							(v50, v51) = (v139, v143);
							break 'b9;
						}
					}
				} else {
					(v50, v51) = (v43, v47);
					break 'b9;
				}
			} else {
				(v50, v51) = (v43, v47);
				break 'b9;
			}
		}
		v52 = bic_r(v3, v50);
		return bsl_r(v52, splat(if false { u32::MAX } else { 0 }), v51);
	}
}

/// `clif_rows_width`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic923cf13d286c8ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v22: u32;
	v2 = k;
	v8 = a1.wrapping_add(24u32);
	v11 = (((a0.wrapping_add(((v8 as u64))) as u64)) as *const u32).read_unaligned();
	v13 = (((v11 as i32)) as u32);
	v15 = (v8 & ((18446744073709551608u64 as u32)));
	v17 = v15.wrapping_add(v13.wrapping_mul(8u32));
	v22 = (((a0.wrapping_add(((v17.wrapping_add(a2.wrapping_mul(776u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v22;
}

/// `change_rows_change_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic93e78e8270b4308(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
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
				v61 = id8df326d953993b2(cx, fp.wrapping_add(27136), v53, v59);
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
								v114 = (words1(v113)[first(&v53) & 7] != 0);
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
						v139 = (words1(v138)[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v79, v139);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `seq_line`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic94b6479f2b25e90(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) {
	let mut v2: R<1>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: R<1>;
	let mut v77: R<2>;
	'b3: {
		v2 = k;
		v29 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v33 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v35 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v41 = clt_r(a1, splat(v29 as u32));
		v42 = bic_r(v2, v41);
		v45 = clt_r(a1, splat(v29.wrapping_add(v31) as u32));
		v46 = bic_r(v42, v45);
		v48 = bsl_r(v42, bsl_r(v46, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
		v49 = any(&v42);
		if v49 {
			v51 = sub_r(a1, splat(v29 as u32));
			v54 = bsl_r(v42, bsl_r(v46, sub_r(v51, splat(v31 as u32)), v51), splat(0u32 as u32));
			v57 = v54;
			break 'b3;
		} else {
			v57 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		v58 = (v33 == 2u32);
		if v58 {
			v60 = a3.wrapping_shl(12u32 as u32);
			v63 = v60;
			break 'b6;
		} else {
			v63 = 0u32;
			break 'b6;
		}
	}
	'b11: {
		if v58 {
			v65 = v35.wrapping_sub(v63);
			if ((4096u32 < v65)) {
				v69 = 4096u32;
				break 'b11;
			} else {
				v69 = v65;
				break 'b11;
			}
		} else {
			v69 = v35;
			break 'b11;
		}
	}
	v70 = v63.checked_div(128u32).unwrap_or(0);
	v76 = add_r(splat(v37 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v39 as u32)), splat(v70 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v77 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v2, v48, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v57, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v63 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v69 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v76, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `extra_col`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9edbbd1485bdd04(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v5: u32;
	let mut v6: R<1>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v29: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v30: R<1>;
	let mut v35: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v49: u32;
	let mut v42: u8;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: u32;
	let mut v56: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 1]);
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (0u32, a1, v5, v6);
			'l3: loop {
				'b9: {
					v21 = 64u32.wrapping_add(v16.wrapping_mul(16u32));
					v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
					if ((v24 == 32u32)) {
						v35 = v17.wrapping_sub(1u32);
						if ((v17 == 0u32)) {
							v42 = (((a0.wrapping_add(((v21.wrapping_add(8u32) as u64))) as u64)) as *const u8).read_unaligned();
							v43 = (v42 as u32);
							v44 = orr_r(v19, v1);
							(v47, v48, v49) = (v44, v35, v43);
							break 'b9;
						} else {
							(v47, v48, v49) = (v19, v35, v18);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v19, v17, v18);
						break 'b9;
					}
				}
				v50 = bic_r(v1, v47);
				v51 = any(&v50);
				if v51 {
					v53 = v16.wrapping_add(1u32);
					if v51 {
						v56 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v53 < v56)) {
							(v16, v17, v18, v19) = (v53, v48, v49, v47);
							continue 'l3;
						} else {
							(v27, v28, v29) = (v47, v48, v49);
							break 'b4;
						}
					} else {
						(v27, v28, v29) = (v47, v48, v49);
						break 'b4;
					}
				} else {
					(v27, v28, v29) = (v47, v48, v49);
					break 'b4;
				}
			}
		} else {
			(v27, v28, v29) = (v6, a1, v5);
			break 'b4;
		}
	}
	v30 = bic_r(v1, v27);
	return (if any(&v30) { v28 } else { v29 });
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f1c9814911c359(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v132: R<2>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v125: R<2>;
	let mut v129: R<1>;
	'b5: {
		v5 = k;
		v132 = fla((fp as u64).wrapping_add(0), 4);
		v133 = (fp as u64).wrapping_add(0);
		v134 = a2.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v20 = i1296a7b4afbd95a5(cx, fp.wrapping_add(5120), v5, a0, a1);
		v23 = cne_r(and_r(v20, splat(65535u32 as u32)), splat(44u32 as u32));
		v24 = and_r(v5, v23);
		v25 = bic_r(v5, v24);
		v26 = any(&v25);
		if v26 {
			v28 = fla((fp as u64).wrapping_add(1536), 24);
			i2a7f2c933b2374b9(cx, fp.wrapping_add(4096), v25, a0, a1);
			v30 = fla((fp as u64).wrapping_add(5632), 24);
			cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(5632), &v25, 24);
			v33 = ld_u64(((fp as u64).wrapping_add(1536).wrapping_add(0u64)) as *const u8, iota(0), 24);
			v35 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(8u64)) as *const u8, iota(0), 24);
			v37 = ld_u32(((fp as u64).wrapping_add(1536).wrapping_add(12u64)) as *const u8, iota(0), 24);
			v38 = clt_r(v35, v37);
			v39 = v38;
			v40 = and_r(v25, v39);
			v42 = add64(v33, cat_w(v35, R([vdupq_n_u32(0); 1])));
			v43 = lda_u8(v42, v40);
			v46 = and_r(v38, ceq_r(v43, splat((45i64 as i32) as u32)));
			v47 = lda_u8(v42, v40);
			v49 = ceq_r(v47, splat((45i64 as i32) as u32));
			v50 = v49;
			v51 = bic_r(v40, v50);
			v52 = lda_u8(v42, v51);
			v57 = and_r(v38, orr_r(v49, ceq_r(v52, splat((43i64 as i32) as u32))));
			v58 = and_r(v25, v57);
			v60 = bsl_r(v58, add_r(v35, splat(1u32 as u32)), v35);
			v62 = ceq_r(v60, v37);
			v63 = and_r(v25, v62);
			v64 = orr_r(v24, v63);
			v65 = bic_r(v25, v64);
			v66 = any(&v65);
			if v66 {
				v71 = v46;
				v72 = bic_r(v65, v71);
				v73 = bsl_w(v72, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
				(v76, v77, v78, v79, v80) = (v65, v60, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v64);
				'l6: loop {
					'b11: {
						v81 = any(&v76);
						if v81 {
							v90 = clt_r(v77, v37);
							v91 = and_r(v76, v90);
							v92 = any(&v91);
							if v92 {
								v97 = lda_u8(add64(v33, cat_w(v77, R([vdupq_n_u32(0); 1]))), v91);
								v99 = sub_r(v97, splat(48u32 as u32));
								v100 = cgt_r(v99, splat(9u32 as u32));
								v101 = v100;
								v102 = bic_r(v91, v101);
								v103 = cat_w(v99, R([vdupq_n_u32(0); 1]));
								v104 = sub64(v73, v103);
								v108 = orr_r(v100, lt64(({ let w0 = l64(v104); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v78));
								v109 = and_r(v91, v108);
								v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v79);
								v111 = orr_r(v80, v109);
								v112 = bic_r(v91, v111);
								v115 = bsl_w(v112, add64(mul64(v78, splat64(10u64 as u64)), v103), v78);
								v116 = any(&v112);
								if v116 {
									v120 = bsl_r(v112, add_r(v77, splat(1u32 as u32)), v77);
									(v76, v77, v78, v79, v80) = (v112, v120, v115, v110, v111);
									continue 'l6;
								} else {
									(v83, v84, v85) = (v111, v115, v110);
									break 'b11;
								}
							} else {
								(v83, v84, v85) = (v80, v78, v79);
								break 'b11;
							}
						} else {
							(v83, v84, v85) = (v80, v78, v79);
							break 'b11;
						}
					}
					v86 = bic_r(v65, v83);
					v87 = any(&v86);
					if v87 {
						v123 = bic_r(v86, v71);
						v125 = sub64(splat64(0u64 as u64), v84);
						{ let v: R<2> = bsl_w(v123, v84, v125); let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v86, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v86, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
						v129 = bsl_r(v86, splat(if true { u32::MAX } else { 0 }), v85);
						v69 = v129;
						break 'b5;
					} else {
						v69 = v85;
						break 'b5;
					}
				}
			} else {
				v69 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v69 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v69;
}

/// `seq_b`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica1b141432c927a5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	v0 = k;
	v26 = ceq_r(a2, splat(0u32 as u32));
	v27 = bic_r(v0, v26);
	v28 = bsl_r(v27, splat(4u32 as u32), splat(3u32 as u32));
	v29 = lda_u64(a0, v0);
	v31 = lda_u32(add64(a0, splat64(68u64 as u64)), v0);
	v32 = add_r(v31, a1);
	v34 = lda_u32(add64(a0, splat64(40u64 as u64)), v0);
	v36 = lda_u32(add64(a0, splat64(96u64 as u64)), v0);
	v46 = lda_u32_o(add64(v29, cat_w(add_r(add_r(v34, mul_r(add_r(mul_r(add_r(mul_r(v32, v36), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
	v47 = add_r(v46, a2);
	v49 = lda_u32(add64(a0, splat64(44u64 as u64)), v0);
	v51 = add_r(mul_r(splat(2u32 as u32), a1), a2);
	v53 = lda_u32(add64(a0, splat64(92u64 as u64)), v0);
	v57 = add_r(v49, mul_r(add_r(mul_r(v51, v53), splat(0u32 as u32)), splat(64u32 as u32)));
	v58 = fla((fp as u64).wrapping_add(5120), 32);
	stj_u32(v0, v28, |j| (((fp as u64).wrapping_add(5120).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v47, |j| (((fp as u64).wrapping_add(5120).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v57, |j| (((fp as u64).wrapping_add(5120).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `consolidate_ranges`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica5da1d8982bb310(cx: Cx) {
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
	i1910e987d5d513d4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ic_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icab006c3ae76c5e8(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i366e7bb7bec26e91(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

