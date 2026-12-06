//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `probe_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6af4f250f4ac36e4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v12: R<2>;
	let mut v35: R<2>;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v71: u32;
	let mut v73: u32;
	let mut v75: bool;
	let mut v76: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v91: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v103: u32;
	let mut v106: u32;
	let mut v110: u64;
	let mut v111: u64;
	let mut v163: bool;
	let mut v117: u64;
	let mut v125: u64;
	let mut v128: u64;
	let mut v167: u32;
	let mut v171: bool;
	let mut v174: u32;
	let mut v133: u32;
	let mut v135: u64;
	let mut v137: u64;
	let mut v146: i64;
	let mut v159: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v189: bool;
	let mut v192: bool;
	let mut v195: u8;
	let mut v196: u32;
	let mut v198: u64;
	let mut v202: bool;
	let mut v205: bool;
	let mut v181: u32;
	let mut v185: u32;
	let mut v182: u32;
	let mut v183: bool;
	let mut v186: u32;
	let mut v209: u32;
	let mut v210: bool;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v240: R<2>;
	let mut v213: bool;
	let mut v216: bool;
	let mut v241: R<2>;
	let mut v242: bool;
	let mut v246: u32;
	let mut v220: u8;
	let mut v221: u32;
	let mut v223: u64;
	let mut v229: bool;
	let mut v232: bool;
	let mut v265: u64;
	let mut v267: u64;
	let mut v268: bool;
	let mut v303: u32;
	let mut v299: u64;
	let mut v301: u32;
	let mut v257: u64;
	let mut v261: u64;
	let mut v470: u32;
	let mut v270: u64;
	let mut v271: i64;
	let mut v272: u64;
	let mut v274: u64;
	let mut v278: u64;
	let mut v280: i64;
	let mut v286: u32;
	let mut v288: u64;
	let mut v289: u32;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v306: u32;
	let mut v307: R<2>;
	let mut v463: u32;
	let mut v464: u32;
	let mut v295: R<2>;
	let mut v296: bool;
	let mut v308: u64;
	let mut v310: u32;
	let mut v312: u32;
	let mut v313: bool;
	let mut v466: u32;
	let mut v467: i32;
	let mut v441: u32;
	let mut v317: bool;
	let mut v319: bool;
	let mut v481: u32;
	let mut v484: u32;
	let mut v485: u32;
	let mut v444: bool;
	let mut v326: u32;
	let mut v327: bool;
	let mut v330: bool;
	let mut v333: u32;
	let mut v334: bool;
	let mut v337: bool;
	let mut v447: u32;
	let mut v449: bool;
	let mut v452: bool;
	let mut v331: i32;
	let mut v321: i32;
	let mut v338: i32;
	let mut v322: bool;
	let mut v323: u32;
	let mut v324: bool;
	let mut v364: bool;
	let mut v340: u32;
	let mut v358: bool;
	let mut v341: u64;
	let mut v345: u16;
	let mut v346: u32;
	let mut v348: u64;
	let mut v354: bool;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v359: R<2>;
	let mut v368: u32;
	let mut v385: R<2>;
	let mut v383: bool;
	let mut v371: u32;
	let mut v372: bool;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v375: bool;
	let mut v378: bool;
	let mut v433: u32;
	let mut v393: R<2>;
	let mut v418: u32;
	let mut v404: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v405: u64;
	let mut v412: u32;
	let mut v416: R<2>;
	let mut v400: i64;
	let mut v402: u64;
	let mut v424: u32;
	let mut v427: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v52 = (fp as u64).wrapping_add(512);
	v53 = (fp as u64).wrapping_add(3072);
	ib0b879522bbc598d(cx, fp.wrapping_add(8704), v12, a0, a1);
	v55 = (fp as u64).wrapping_add(17408);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 80);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 80);
	v59 = (((v53.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v61 = (((v53.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v63 = (((v53.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
	v65 = (((v53.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v67 = (((v53.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v69 = (((v53.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v71 = (((v53.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v73 = (((v53.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v75 = ((((v53.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
	v76 = a0.wrapping_add(184u64);
	core::ptr::copy((v52 as u64) as *const u8, (v76 as u64) as *mut u8, 80);
	(((a0.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(a1);
	(((a0.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(v71);
	v82 = a0.wrapping_add(328u64);
	(((v82 as u64)) as *mut u32).write_unaligned(v67);
	v84 = a0.wrapping_add(332u64);
	(((v84 as u64)) as *mut u32).write_unaligned(v69);
	v86 = a0.wrapping_add(320u64);
	(((v86 as u64)) as *mut u32).write_unaligned(2u32);
	if ((v69 == v67)) {
		return ;
	} else {
		'b7: {
			v91 = a0.wrapping_add(304u64);
			v92 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v92 == 0u32)) {
				v96 = (((a0.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
				if ((v96 == 4294967295u32)) {
					return ;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v75 {
			v103 = (((v91 as u64)) as *const u32).read_unaligned();
			if ((v103 == 0u32)) {
				return ;
			} else {
				'b19: {
					v110 = a0.wrapping_add(280u64);
					v111 = (((v110 as u64)) as *const u64).read_unaligned();
					if ((((((v111.wrapping_shr(0u64 as u32) as u32)) & 15u32)) < 16u32)) {
						v117 = (((v110 as u64)) as *const u64).read_unaligned();
						v125 = (((v59.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(((((v117.wrapping_shr(0u64 as u32) as u32)) & 15u32)))) as u64))) as u64)) as *const u64).read_unaligned();
						v128 = v125;
						break 'b19;
					} else {
						v128 = 0u64;
						break 'b19;
					}
				}
				if ((v128 == 0u64)) {
					return ;
				} else {
					v133 = (((v59.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
					(((v86 as u64)) as *mut u32).write_unaligned(3u32);
					v135 = a0.wrapping_add(344u64);
					v137 = (((v128 as u64)) as u64);
					(((v135 as u64)) as *mut u64).write_unaligned(v137.wrapping_add(4u64.wrapping_mul((((v133 as u64)).wrapping_add(1u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64));
					v146 = ia48e139383c72acc(cx, fp.wrapping_add(8704), v12, a0, 0u32);
					v159 = (((v59.wrapping_add(((v128.wrapping_add(((4u32.wrapping_mul(((((((((((((v146 as u64)) as i64)) as u64)).wrapping_mul(11400714819323198485u64)).wrapping_shr(32u64 as u32)) as u32)) & v133))) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
					(((v82 as u64)) as *mut u32).write_unaligned(v159);
					(((v84 as u64)) as *mut u32).write_unaligned(0u32);
					return ;
				}
			}
		} else {
			'b18: {
				v106 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v106 != 0u32)) {
					v163 = i8d646af1364306fc(cx, fp.wrapping_add(8704), v12, a0, a1);
					if ((!v163)) {
						v167 = (((v82 as u64)) as *const u32).read_unaligned();
						(((v84 as u64)) as *mut u32).write_unaligned(v167);
						return ;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			}
			v171 = i844e7b962fc4b853(cx, fp.wrapping_add(8704), v12, a0, v52);
			if v171 {
				return ;
			} else {
				v174 = (((v91 as u64)) as *const u32).read_unaligned();
				if ((v174 == 0u32)) {
					return ;
				} else {
					'b28: {
						v178 = (((v91 as u64)) as *const u32).read_unaligned();
						v179 = (0u32 < v178);
						if v179 {
							v189 = (0u32 < v73);
							v192 = v189;
							break 'b28;
						} else {
							v192 = v179;
							break 'b28;
						}
					}
					'b31: {
						if v192 {
							v195 = (((v61.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
							v196 = (v195 as u32);
							v198 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v202 = (v196 == ((((v198.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
							v205 = v202;
							break 'b31;
						} else {
							v205 = v192;
							break 'b31;
						}
					}
					'b35: {
						if v205 {
							v181 = 0u32;
							'l34: loop {
								v182 = v181.wrapping_add(1u32);
								v183 = any(&v12);
								if v183 {
									'b44: {
										v209 = (((v91 as u64)) as *const u32).read_unaligned();
										v210 = (v182 < v209);
										if v210 {
											v213 = (v182 < v73);
											v216 = v213;
											break 'b44;
										} else {
											v216 = v210;
											break 'b44;
										}
									}
									'b56: {
										if v216 {
											v220 = (((v61.wrapping_add(((v182 as u64))) as u64)) as *const u8).read_unaligned();
											v221 = (v220 as u32);
											v223 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
											v229 = (v221 == ((((v223.wrapping_shr(((4u32.wrapping_mul(v182) as u64)) as u32) as u32)) & 15u32)));
											v232 = v229;
											break 'b56;
										} else {
											v232 = v216;
											break 'b56;
										}
									}
									if v232 {
										v181 = v182;
										continue 'l34;
									} else {
										v185 = v182;
										break 'b35;
									}
								} else {
									v185 = v182;
									break 'b35;
								}
							}
						} else {
							v185 = 0u32;
							break 'b35;
						}
					}
					'b43: {
						v186 = (((v91 as u64)) as *const u32).read_unaligned();
						if ((v185 < v186)) {
							(v236, v237) = (0u32, v35);
							'l42: loop {
								'b77: {
									'b53: {
										if ((v236 == 1u32)) {
											v246 = (((v91 as u64)) as *const u32).read_unaligned();
											if ((v246 == 1u32)) {
												if ((v63 != 0u64)) {
													if ((v65 != 2u32)) {
														v257 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v261 = i11c2925552d746c7(cx, fp.wrapping_add(8704), v12, v63, ((((v257.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v261 != 0u64)) {
															v270 = (fp as u64).wrapping_add(6400);
															v271 = ia48e139383c72acc(cx, fp.wrapping_add(8704), v12, a0, 0u32);
															v272 = (fp as u64).wrapping_add(6656);
															i29e337c96b79b2f0(cx, fp.wrapping_add(8704), v12, v261, v271);
															v274 = (fp as u64).wrapping_add(10240);
															core::ptr::copy((v274 as u64) as *const u8, (v272 as u64) as *mut u8, 8);
															core::ptr::copy((v272 as u64) as *const u8, (v270 as u64) as *mut u8, 8);
															(((v86 as u64)) as *mut u32).write_unaligned(5u32);
															v278 = a0.wrapping_add(340u64);
															v280 = (v261.wrapping_add(136u64) as i64);
															(((v278 as u64)) as *mut u32).write_unaligned(((v280.wrapping_sub(((v63 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v286 = (((v270 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v286);
															v288 = (fp as u64).wrapping_add(6404);
															v289 = (((v288 as u64)) as *const u32).read_unaligned();
															(((v84 as u64)) as *mut u32).write_unaligned(v289);
															v291 = orr_r(v237, v12);
															v294 = v291;
															break 'b77;
														} else {
															break 'b53;
														}
													} else {
														break 'b53;
													}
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
									'b67: {
										v265 = (fp as u64).wrapping_add(8704);
										core::ptr::copy((v52 as u64) as *const u8, (v265 as u64) as *mut u8, 80);
										v267 = (fp as u64).wrapping_add(8768);
										v268 = ((((v267 as u64)) as *const u8).read_unaligned() != 0);
										if v268 {
											v303 = 0u32;
											break 'b67;
										} else {
											v299 = (((v265 as u64)) as *const u64).read_unaligned();
											v301 = (((v299.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v303 = v301;
											break 'b67;
										}
									}
									if ((0u32 < v303)) {
										(v306, v307) = (0u32, v237);
										'l78: loop {
											'b100: {
												v308 = ia9a44d6e349543dd(cx, fp.wrapping_add(8704), v12, v52, v306);
												v310 = (((v308.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
												v312 = (((v308.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
												v313 = (v236 == 0u32);
												if v313 {
													'b95: {
														v317 = (v312 == 2u32);
														if v317 {
															v326 = (((v91 as u64)) as *const u32).read_unaligned();
															v327 = (v310 >= v326);
															v330 = v327;
															break 'b95;
														} else {
															v330 = v317;
															break 'b95;
														}
													}
													v331 = (v330 as i32);
													v321 = v331;
													break 'b100;
												} else {
													'b96: {
														v319 = (v312 == 0u32);
														if v319 {
															v333 = (((v91 as u64)) as *const u32).read_unaligned();
															v334 = (v310 == v333);
															v337 = v334;
															break 'b96;
														} else {
															v337 = v319;
															break 'b96;
														}
													}
													v338 = (v337 as i32);
													v321 = v338;
													break 'b100;
												}
											}
											'b107: {
												v322 = (v321 != 0);
												v323 = (((v91 as u64)) as *const u32).read_unaligned();
												v324 = (0u32 < v323);
												if v324 {
													v364 = v322;
													break 'b107;
												} else {
													v364 = v324;
													break 'b107;
												}
											}
											'b111: {
												if v364 {
													v340 = 0u32;
													'l110: loop {
														v341 = v308.wrapping_add(8u64);
														v345 = (((v341.wrapping_add(((2u32.wrapping_mul(v340) as u64))) as u64)) as *const u16).read_unaligned();
														v346 = (v345 as u32);
														v348 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
														v354 = (v346 == ((((v348.wrapping_shr(((4u32.wrapping_mul(v340) as u64)) as u32) as u32)) & 15u32)));
														v355 = bic_r(v12, v307);
														v356 = any(&v355);
														if v356 {
															v368 = v340.wrapping_add(1u32);
															if v356 {
																'b127: {
																	v371 = (((v91 as u64)) as *const u32).read_unaligned();
																	v372 = (v368 < v371);
																	if v372 {
																		v375 = if any(&v355) { v354 } else { v372 };
																		v378 = v375;
																		break 'b127;
																	} else {
																		v378 = v372;
																		break 'b127;
																	}
																}
																if v378 {
																	v340 = v368;
																	continue 'l110;
																} else {
																	v358 = v354;
																	break 'b111;
																}
															} else {
																v358 = v354;
																break 'b111;
															}
														} else {
															v358 = v354;
															break 'b111;
														}
													}
												} else {
													v358 = v322;
													break 'b111;
												}
											}
											'b118: {
												v359 = bic_r(v12, v307);
												if ((!v358)) {
													v385 = v307;
													break 'b118;
												} else {
													v383 = any(&v359);
													if v383 {
														if v313 {
															(((v86 as u64)) as *mut u32).write_unaligned(4u32);
															i33a604b7514c717e(cx, fp.wrapping_add(8704), v359, a0, v308);
															v393 = orr_r(v307, v359);
															v385 = v393;
															break 'b118;
														} else {
															if v383 {
																'b140: {
																	if v383 {
																		v418 = (((v91 as u64)) as *const u32).read_unaligned();
																		if ((0u32 < v418)) {
																			(v398, v399) = (2611923443488327891u64, 0u32);
																			'l141: loop {
																				v400 = ia48e139383c72acc(cx, fp.wrapping_add(8704), v359, a0, v399);
																				v402 = id83468113ef9772d(cx, fp.wrapping_add(8704), v359, v59, 0u32, v398, ((v400 as u64)));
																				if v383 {
																					v424 = v399.wrapping_add(1u32);
																					if v383 {
																						v427 = (((v91 as u64)) as *const u32).read_unaligned();
																						if ((v424 < v427)) {
																							(v398, v399) = (v402, v424);
																							continue 'l141;
																						} else {
																							v404 = v402;
																							break 'b140;
																						}
																					} else {
																						v404 = v402;
																						break 'b140;
																					}
																				} else {
																					v404 = v402;
																					break 'b140;
																				}
																			}
																		} else {
																			v404 = 2611923443488327891u64;
																			break 'b140;
																		}
																	} else {
																		v404 = 2611923443488327891u64;
																		break 'b140;
																	}
																}
																v405 = i50e831de74e2dee2(cx, fp.wrapping_add(8704), v359, v59, 0u32, v306, v404);
																(((v86 as u64)) as *mut u32).write_unaligned(1u32);
																(((a0.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v306);
																(((v82 as u64)) as *mut u32).write_unaligned(((v405.wrapping_shr(32u64 as u32) as u32)));
																v412 = (((v82 as u64)) as *const u32).read_unaligned();
																(((v84 as u64)) as *mut u32).write_unaligned(v412.wrapping_add(((v405 as u32))));
																v416 = orr_r(v307, v359);
																v385 = v416;
																break 'b118;
															} else {
																v385 = v307;
																break 'b118;
															}
														}
													} else {
														v385 = v307;
														break 'b118;
													}
												}
											}
											v386 = bic_r(v12, v385);
											v387 = any(&v386);
											if v387 {
												v433 = v306.wrapping_add(1u32);
												if v387 {
													if ((v433 < v303)) {
														(v306, v307) = (v433, v385);
														continue 'l78;
													} else {
														v294 = v385;
														break 'b77;
													}
												} else {
													v294 = v385;
													break 'b77;
												}
											} else {
												v294 = v385;
												break 'b77;
											}
										}
									} else {
										v294 = v237;
										break 'b77;
									}
								}
								v295 = bic_r(v12, v294);
								v296 = any(&v295);
								if v296 {
									v441 = v236.wrapping_add(1u32);
									if v296 {
										'b99: {
											v444 = (v441 < 2u32);
											if v444 {
												v447 = (((v91 as u64)) as *const u32).read_unaligned();
												v449 = if any(&v295) { ((v185 < v447)) } else { v444 };
												v452 = v449;
												break 'b99;
											} else {
												v452 = v444;
												break 'b99;
											}
										}
										if v452 {
											(v236, v237) = (v441, v294);
											continue 'l42;
										} else {
											v240 = v294;
											break 'b43;
										}
									} else {
										v240 = v294;
										break 'b43;
									}
								} else {
									v240 = v294;
									break 'b43;
								}
							}
						} else {
							v240 = v35;
							break 'b43;
						}
					}
					v241 = bic_r(v12, v240);
					v242 = any(&v241);
					if v242 {
						if ((v185 == 0u32)) {
							return ;
						} else {
							if v242 {
								'b76: {
									if v242 {
										if ((v67 < v69)) {
											(v463, v464) = (v67, v69);
											'l79: loop {
												'b92: {
													v466 = v463.wrapping_add(v464).checked_div(2u32).unwrap_or(0);
													v467 = i52b758473f82c88c(cx, fp.wrapping_add(8704), v241, a0, v52, v466, v185);
													if ((v467 < (0i64 as i32))) {
														v481 = v466.wrapping_add(1u32);
														(v484, v485) = (v481, v464);
														break 'b92;
													} else {
														(v484, v485) = (v463, v466);
														break 'b92;
													}
												}
												if v242 {
													if ((v484 < v485)) {
														(v463, v464) = (v484, v485);
														continue 'l79;
													} else {
														v470 = v484;
														break 'b76;
													}
												} else {
													v470 = v484;
													break 'b76;
												}
											}
										} else {
											v470 = v67;
											break 'b76;
										}
									} else {
										v470 = v67;
										break 'b76;
									}
								}
								(((v86 as u64)) as *mut u32).write_unaligned(0u32);
								(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v185);
								(((v82 as u64)) as *mut u32).write_unaligned(v470);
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
	}
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6af67a557c8a94ab(cx: Cx) {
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
	i77d8abdb0ce9f1d0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `po_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6afb1be7f8e0d8a0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v21: R<2>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v36: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v62: R<2>;
	let mut v67: bool;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<4>;
	let mut v95: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v105: u32;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v115: R<2>;
	let mut v117: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	'b3: {
		v1 = k;
		v128 = fla((fp as u64).wrapping_add(0), 4);
		v129 = (fp as u64).wrapping_add(0);
		v130 = a3.wrapping_sub(v129);
		v131 = add64(v128, splat64(v130 as u64));
		v132 = fla((fp as u64).wrapping_add(0), 4);
		v133 = (fp as u64).wrapping_add(0);
		v134 = a4.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v21 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v23 = lda_u64(add64(a1, splat64(24u64 as u64)), v1);
		v25 = lda_u64(add64(a1, splat64(32u64 as u64)), v1);
		v26 = i917e8d5f45f0cdd3(cx, fp.wrapping_add(21504), v1, a0, v23, v25, a2);
		v27 = i3c4ce2bbba60dee5(cx, fp.wrapping_add(31232), v1, a0, v21, v26);
		v28 = fla((fp as u64).wrapping_add(27904), 80);
		v29 = (l64(a0)[first(&v1) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v1, v31);
		v33 = any(&v32);
		if v33 {
			id066f32d934c4585(cx, fp.wrapping_add(31232), v1, a0, v27);
			v36 = fla((fp as u64).wrapping_add(39936), 80);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(39936), &v1, 80);
			break 'b3;
		} else {
			i58705c9b4b9f16b9(cx, fp.wrapping_add(31232), v1, v29, v27);
			v40 = fla((fp as u64).wrapping_add(39936), 80);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(39936), &v1, 80);
			break 'b3;
		}
	}
	'b7: {
		v43 = i0317259ba8ad839f(cx, fp.wrapping_add(31232), v1, v28, v26, splat(5u32 as u32));
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v46 = lda_u64(a1, v1);
		v47 = ie42cb43a9a522920(cx, fp.wrapping_add(11776), v1, a0, a1, a2);
		v48 = i6608ffbe68efb8e6(cx, fp.wrapping_add(11776), v1, v46, v43, v47);
		v50 = cne_r(v48, splat(4294967295u32 as u32));
		v51 = and_r(v1, v50);
		v52 = bic_r(v1, v51);
		v53 = any(&v52);
		if v53 {
			v55 = lo::<2, 4>(v43);
			v56 = add64(a1, splat64(8u64 as u64));
			v57 = lda_u64(v56, v52);
			v59 = lda_u32_o(add64(v57, splat64(320u64 as u64)), v52);
			(v64, v65, v66) = (v52, 0u32, splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v67 = any(&v64);
					if v67 {
						v77 = clt_r(splat(v65 as u32), v59);
						v80 = and_r(v77, ceq_r(v66, splat(4294967295u32 as u32)));
						v81 = and_r(v64, v80);
						v82 = any(&v81);
						if v82 {
							v85 = cne_r(v55, splat(0u32 as u32));
							v86 = v85;
							v87 = and_r(v81, v86);
							v88 = lda_u64(v56, v87);
							v95 = lda_u32(add64(v88, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v65).wrapping_add(0u32))) as u64)) as u64)), v87);
							v98 = and_r(v85, ceq_r(v95, v55));
							v99 = and_r(v81, v98);
							v100 = bsl_r(v99, splat(v65 as u32), v66);
							v101 = bic_r(v81, v51);
							v102 = any(&v101);
							if v102 {
								v105 = v65.wrapping_add(1u32);
								(v64, v65, v66) = (v101, v105, v100);
								continue 'l6;
							} else {
								v69 = v100;
								break 'b12;
							}
						} else {
							v69 = v66;
							break 'b12;
						}
					} else {
						v69 = v66;
						break 'b12;
					}
				}
				v71 = ceq_r(v69, splat(4294967295u32 as u32));
				v72 = and_r(v52, v71);
				v73 = orr_r(v51, v72);
				v74 = bic_r(v52, v73);
				v75 = any(&v74);
				if v75 {
					v108 = lda_u64(v56, v74);
					v109 = mul_r(splat(8u32 as u32), v69);
					v115 = lda_u32_o(add64(v108, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v109, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
					{ let v = v115; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v74, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v117 = lda_u64(v56, v74);
					v123 = lda_u32_o(add64(v117, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v109, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v74);
					{ let v = v123; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v74, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v130 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v125 = bsl_r(v74, v69, splat(4294967295u32 as u32));
					v62 = v125;
					break 'b7;
				} else {
					v62 = splat(4294967295u32 as u32);
					break 'b7;
				}
			}
		} else {
			v62 = splat(4294967295u32 as u32);
			break 'b7;
		}
	}
	return v62;
}

/// `cache_find`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b299c3f242bb8cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u32, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v36: R<2>;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((v25 == 0u32)) {
			v36 = splat(4294967295u32 as u32);
			break 'b6;
		} else {
			v29 = (((v14 as u64)) as *const u64).read_unaligned();
			v31 = ((v29 as u32)).wrapping_add(32u32);
			v32 = i5a21bc2a2b96d634(cx, fp.wrapping_add(2560), v1, a1, a2, a3);
			v33 = v25.wrapping_sub(1u32);
			v34 = and_r(v32, splat(v33 as u32));
			(v38, v39, v40, v41) = (v1, v34, splat(v13 as u32), v6);
			'l7: loop {
				'b10: {
					v43 = add_r(splat(v31 as u32), mul_r(splat(4u32 as u32), v39));
					v46 = ld_u32(base_on(&v38, 0u64.wrapping_add((a0 as u64))), ix_on(v38, v43), 1);
					v48 = ceq_r(v46, splat(0u32 as u32));
					v49 = and_r(v38, v48);
					v50 = bsl_r(v49, splat(4294967295u32 as u32), v40);
					v51 = orr_r(v41, v49);
					v52 = bic_r(v38, v51);
					v53 = any(&v52);
					if v53 {
						v55 = ife86d45e0a0732ad(cx, fp.wrapping_add(2560), v52, a0, v46, a1, a2, a3);
						v56 = v55;
						v57 = and_r(v52, v56);
						v58 = bsl_r(v57, v46, v50);
						v59 = orr_r(v51, v57);
						(v62, v63) = (v59, v58);
						break 'b10;
					} else {
						(v62, v63) = (v51, v50);
						break 'b10;
					}
				}
				v64 = bic_r(v38, v62);
				v65 = any(&v64);
				if v65 {
					v68 = and_r(add_r(v39, splat(1u32 as u32)), splat(v33 as u32));
					if v65 {
						(v38, v39, v40, v41) = (v64, v68, v63, v62);
						continue 'l7;
					} else {
						v36 = v63;
						break 'b6;
					}
				} else {
					v36 = v63;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `choice_const`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b6ba8943de18d04(cx: &Cx, fp: *mut u8, k: R<2>, a0: u32, a1: i64) {
	let mut v3: R<2>;
	let mut v17: u64;
	v3 = k;
	v17 = (fp as u64).wrapping_add(2560);
	(((v17.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v17.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(a0);
	(((v17.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(a1);
	(((v17.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(40u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v17.wrapping_add(48u64) as u64)) as *mut u64).write_unaligned(1u64);
	(((v17.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(0u64);
	return ;
}

/// `layer_kills`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b929231422235d8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: u32;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v41: R<2>;
	let mut v46: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v64: R<2>;
	let mut v79: R<4>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v87: R<2>;
	'b4: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = i368307c515d70646(cx, fp.wrapping_add(5120), v3, a0, a1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v3, v24);
		v26 = bic_r(v3, v25);
		v27 = any(&v26);
		if v27 {
			v30 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(6656), v26, v19, 0u32, v22, splat(5u32 as u32), 0u64);
			v34 = add_r(splat(v30 as u32), (lo::<2, 4>(v31)));
			v35 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(6656), v26, v19, 0u32, v22, splat(3u32 as u32), 0u64);
			v38 = add_r(v34, (lo::<2, 4>(v35)));
			(v43, v44, v45) = (v26, v34, v38);
			'l3: loop {
				'b9: {
					v46 = any(&v43);
					if v46 {
						v54 = clt_r(v44, v45);
						v55 = and_r(v43, v54);
						v56 = any(&v55);
						if v56 {
							'b14: {
								v60 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(add_r(v44, v45).0[r], vdupq_n_s32(-1))));
								if ((v21 != 0u64)) {
									{ let b = bits(&v55); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
									break 'b14;
								} else {
									break 'b14;
								}
							}
							v67 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(6656), v55, v17, 0u32, v60, splat(1u32 as u32), 0u64);
							v71 = clt_r((lo::<2, 4>(v67)), a2);
							v72 = and_r(v55, v71);
							v73 = bic_r(v55, v71);
							v75 = bsl_r(v72, add_r(v60, splat(1u32 as u32)), v44);
							v76 = bsl_r(v73, v60, v45);
							v77 = bic_r(v55, v25);
							(v43, v44, v45) = (v77, v75, v76);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b15: {
					v48 = clt_r(v44, v38);
					v49 = v48;
					v50 = and_r(v26, v49);
					v51 = any(&v50);
					if v51 {
						v79 = i8b5d7e5e385fa66c(cx, fp.wrapping_add(6656), v50, v17, 0u32, v44, splat(1u32 as u32), 0u64);
						v83 = bsl_r(v50, ceq_r((lo::<2, 4>(v79)), a2), v48);
						v86 = v83;
						break 'b15;
					} else {
						v86 = v48;
						break 'b15;
					}
				}
				v87 = bsl_r(v26, v86, splat(if false { u32::MAX } else { 0 }));
				v41 = v87;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `probe_next`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6b9f519226e712b9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u32 {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v25: u32;
	let mut v33: R<2>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v39: R<2>;
	let mut v40: u32;
	let mut v63: R<2>;
	let mut v64: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v60: i32;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: i64;
	let mut v93: bool;
	let mut v96: bool;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v149: R<2>;
	let mut v150: u32;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v127: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: bool;
	let mut v146: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v106: u64;
	let mut v110: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v178: u32;
	let mut v175: u32;
	let mut v313: u32;
	let mut v314: R<2>;
	let mut v114: R<2>;
	let mut v120: R<2>;
	let mut v179: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v187: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v317: u32;
	let mut v117: R<2>;
	let mut v163: R<2>;
	let mut v164: u32;
	let mut v219: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v215: u32;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v223: bool;
	let mut v301: u32;
	let mut v302: u32;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: i32;
	let mut v251: u64;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v247: u64;
	let mut v257: u32;
	let mut v258: i64;
	let mut v260: i64;
	let mut v262: bool;
	let mut v265: bool;
	let mut v270: R<2>;
	let mut v274: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v281: u64;
	let mut v286: R<2>;
	let mut v293: u64;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v298: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v25 = 0u32;
	(v33, v34) = (v4, v25);
	'l1: loop {
		'b4: {
			v35 = a0.wrapping_add(320u64);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 3u32);
			if v37 {
				v69 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
				v70 = (v69 != 0u32);
				v73 = v70;
				break 'b4;
			} else {
				v73 = v37;
				break 'b4;
			}
		}
		'b8: {
			if v73 {
				(v39, v40) = (v33, v34);
				'l7: loop {
					'b13: {
						v41 = a0.wrapping_add(328u64);
						v42 = (((v41 as u64)) as *const u32).read_unaligned();
						v43 = v42.wrapping_sub(1u32);
						v44 = a0.wrapping_add(184u64);
						v46 = (((v44.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v47 = v46.wrapping_add(v43);
						v48 = (((v44 as u64)) as *const u64).read_unaligned();
						v50 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v56 = (((v48.wrapping_add(((v50.wrapping_add(((4u32.wrapping_mul(v43) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v41 as u64)) as *mut u32).write_unaligned(v56);
						v59 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v60 = i52b758473f82c88c(cx, fp.wrapping_add(1536), v2, a0, v44, v47, v59);
						if ((v60 != (0i64 as i32))) {
							(v77, v78) = (v39, v40);
							break 'b13;
						} else {
							'b21: {
								v83 = (fp as u64).wrapping_add(1792);
								core::ptr::copy((v44 as u64) as *const u8, (v83 as u64) as *mut u8, 80);
								v85 = a0.wrapping_add(352u64);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (v86 != 4294967295u32);
								if v87 {
									v89 = (((v85 as u64)) as *const u32).read_unaligned();
									v90 = i7568b23e47e517c8(cx, fp.wrapping_add(5120), v2, v83, v47, v89);
									v92 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
									v93 = (v90 >= v92);
									v96 = v93;
									break 'b21;
								} else {
									v96 = v87;
									break 'b21;
								}
							}
							if v96 {
								(v77, v78) = (v39, v40);
								break 'b13;
							} else {
								v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
								v103 = i3b492e13e6a900a7(cx, fp.wrapping_add(1536), v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v117 = orr_r(v39, v2);
									(v77, v78) = (v117, v47);
									break 'b13;
								} else {
									v110 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v110 != 0u64)) {
										{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v77, v78) = (v39, v40);
										break 'b13;
									} else {
										(v77, v78) = (v39, v40);
										break 'b13;
									}
								}
							}
						}
					}
					v79 = bic_r(v2, v77);
					v80 = any(&v79);
					if v80 {
						'b34: {
							v123 = (((v35 as u64)) as *const u32).read_unaligned();
							v124 = (v123 == 3u32);
							if v124 {
								v127 = (((v41 as u64)) as *const u32).read_unaligned();
								v129 = if any(&v79) { ((v127 != 0u32)) } else { v124 };
								v132 = v129;
								break 'b34;
							} else {
								v132 = v124;
								break 'b34;
							}
						}
						if v132 {
							(v39, v40) = (v77, v78);
							continue 'l7;
						} else {
							(v63, v64) = (v77, v78);
							break 'b8;
						}
					} else {
						(v63, v64) = (v77, v78);
						break 'b8;
					}
				}
			} else {
				(v63, v64) = (v33, v34);
				break 'b8;
			}
		}
		'b18: {
			v65 = bic_r(v2, v63);
			v66 = any(&v65);
			if v66 {
				'b24: {
					if v66 {
						v154 = a0.wrapping_add(328u64);
						v155 = (((v154 as u64)) as *const u32).read_unaligned();
						v156 = a0.wrapping_add(332u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						if ((v155 < v157)) {
							(v143, v144, v145) = (v65, v64, v63);
							'l31: loop {
								'b47: {
									v146 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
									if ((v146 == 1u32)) {
										v169 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
										v171 = (((base_on(&v143, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v172 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
										v173 = i184abddaef3631ac(cx, fp.wrapping_add(1536), v143, v169, 0u32, v171, v172);
										v178 = v173;
										break 'b47;
									} else {
										v175 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v175 == 4u32)) {
											v187 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
											v189 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v191 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
											v196 = (((base_on(&v143, (v189.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v178 = v196;
											break 'b47;
										} else {
											v198 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v198 == 5u32)) {
												v201 = a0.wrapping_add(184u64);
												v203 = (((base_on(&v143, (v201.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
												v205 = (((base_on(&v143, (v201.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
												v207 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v209 = v205.wrapping_add(((v207 as u64)));
												v210 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v211 = ib50e698e647b39d4(cx, fp.wrapping_add(1536), v143, v209, v210);
												v213 = v203.wrapping_add(((v211 as u32)));
												v178 = v213;
												break 'b47;
											} else {
												v215 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v178 = v215;
												break 'b47;
											}
										}
									}
								}
								'b57: {
									v179 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
									if any(&v143) { (((v154 as u64)) as *mut u32).write_unaligned(v179.wrapping_add(1u32)); }
									v182 = a0.wrapping_add(184u64);
									v184 = (((base_on(&v143, (v182.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v178 < v184)) {
										(v163, v164) = (v145, v144);
										break 'b57;
									} else {
										v219 = (((base_on(&v143, (v182.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v178 >= v219)) {
											(v163, v164) = (v145, v144);
											break 'b57;
										} else {
											v223 = any(&v143);
											if v223 {
												'b70: {
													v225 = (((v35 as u64)) as *const u32).read_unaligned();
													if ((v225 == 0u32)) {
														v230 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v231 = i52b758473f82c88c(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v230);
														if ((v231 != (0i64 as i32))) {
															v235 = (((v156 as u64)) as *const u32).read_unaligned();
															(((v154 as u64)) as *mut u32).write_unaligned(v235);
															(v163, v164) = (v145, v144);
															break 'b57;
														} else {
															break 'b70;
														}
													} else {
														break 'b70;
													}
												}
												if v223 {
													'b75: {
														v241 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
														v242 = i52b758473f82c88c(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v241);
														if ((v242 != (0i64 as i32))) {
															break 'b75;
														} else {
															'b80: {
																v251 = (fp as u64).wrapping_add(1792);
																core::ptr::copy((v182 as u64) as *const u8, (v251 as u64) as *mut u8, 80);
																v253 = a0.wrapping_add(352u64);
																v254 = (((v253 as u64)) as *const u32).read_unaligned();
																v255 = (v254 != 4294967295u32);
																if v255 {
																	v257 = (((v253 as u64)) as *const u32).read_unaligned();
																	v258 = i7568b23e47e517c8(cx, fp.wrapping_add(5120), v143, v251, v178, v257);
																	v260 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																	v262 = if any(&v143) { ((v258 >= v260)) } else { v255 };
																	v265 = v262;
																	break 'b80;
																} else {
																	v265 = v255;
																	break 'b80;
																}
															}
															if v265 {
																break 'b75;
															} else {
																if v223 {
																	v274 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
																	v276 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
																	v277 = i3b492e13e6a900a7(cx, fp.wrapping_add(1536), v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																				break 'b91;
																			} else {
																				break 'b91;
																			}
																		}
																		v289 = if any(&v143) { v178 } else { v144 };
																		v290 = orr_r(v145, v143);
																		(v163, v164) = (v290, v289);
																		break 'b57;
																	} else {
																		if v223 {
																			v293 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v293 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			} else {
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			}
																		} else {
																			(v163, v164) = (v145, v144);
																			break 'b57;
																		}
																	}
																} else {
																	(v163, v164) = (v145, v144);
																	break 'b57;
																}
															}
														}
													}
													v247 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
													if ((v247 != 0u64)) {
														{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
														(v163, v164) = (v145, v144);
														break 'b57;
													} else {
														(v163, v164) = (v145, v144);
														break 'b57;
													}
												} else {
													(v163, v164) = (v145, v144);
													break 'b57;
												}
											} else {
												(v163, v164) = (v145, v144);
												break 'b57;
											}
										}
									}
								}
								v165 = bic_r(v143, v163);
								v166 = any(&v165);
								if v166 {
									v301 = (((v154 as u64)) as *const u32).read_unaligned();
									v302 = (((v156 as u64)) as *const u32).read_unaligned();
									if ((v301 < v302)) {
										(v143, v144, v145) = (v165, v164, v163);
										continue 'l31;
									} else {
										(v149, v150) = (v163, v164);
										break 'b24;
									}
								} else {
									(v149, v150) = (v163, v164);
									break 'b24;
								}
							}
						} else {
							(v149, v150) = (v63, v64);
							break 'b24;
						}
					} else {
						(v149, v150) = (v63, v64);
						break 'b24;
					}
				}
				v151 = bic_r(v65, v149);
				v152 = any(&v151);
				if v152 {
					v308 = a0.wrapping_add(316u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					if ((v309 == 4294967295u32)) {
						v313 = if any(&v151) { 4294967295u32 } else { v150 };
						v314 = orr_r(v149, v151);
						(v138, v139) = (v314, v313);
						break 'b18;
					} else {
						if v152 {
							v317 = (((v308 as u64)) as *const u32).read_unaligned();
							i6af4f250f4ac36e4(cx, fp.wrapping_add(1536), v151, a0, v317);
							(v138, v139) = (v149, v150);
							break 'b18;
						} else {
							(v138, v139) = (v149, v150);
							break 'b18;
						}
					}
				} else {
					(v138, v139) = (v149, v150);
					break 'b18;
				}
			} else {
				(v138, v139) = (v63, v64);
				break 'b18;
			}
		}
		v140 = bic_r(v2, v138);
		v141 = any(&v140);
		if v141 {
			(v33, v34) = (v138, v139);
			continue 'l1;
		} else {
			return v139;
		}
	}
}

/// `k0_term`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6bc8585c3bef6f55(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v148: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: R<4>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = i014f347d5896cdc8(cx, fp.wrapping_add(3072), v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(176u64 as u64)), v30);
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = idec09aa70d097b86(cx, fp.wrapping_add(2048), v30, a0, a2);
			if5c4756b6b08538c(cx, fp.wrapping_add(2048), v30, a1, 3u32, v35, v36, v37, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = add64(a0, splat64(16u64 as u64));
						v56 = lda_u64(v55, v45);
						v61 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v63 = lda_u32_o(add64(v56, v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							sta_u32(a3, v66, a2);
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(add64(a0, splat64(176u64 as u64)), v79);
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = lda_u64(v55, v79);
						v87 = lda_u32_o(add64(v85, v61), v79);
						if5c4756b6b08538c(cx, fp.wrapping_add(2048), v79, a1, 4u32, v83, v84, cat_w(v87, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((fp as u64).wrapping_add(1280), 4);
							v148 = (fp as u64).wrapping_add(1280);
							v100 = i0fb0abf92b82b85a(cx, fp.wrapping_add(2048), v94, a0, a2, v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								sta_u32(a3, v103, a2);
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = lda_u64(add64(a0, splat64(176u64 as u64)), v118);
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							if5c4756b6b08538c(cx, fp.wrapping_add(2048), v118, a1, 5u32, v122, v123, v124, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = lda_u64(add64(a0, splat64(176u64 as u64)), v130);
							if5c4756b6b08538c(cx, fp.wrapping_add(2048), v130, a1, 6u32, v136, cat_w(a2, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						sta_u32(a3, v131, a2);
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `rr_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c0fe7c664e78806(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i014f347d5896cdc8(cx, fp.wrapping_add(2048), v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i014f347d5896cdc8(cx, fp.wrapping_add(2048), v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = if832b137e4908139(cx, fp.wrapping_add(0), v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `wave_filter_write_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c3dc59d65e1decf(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v11: R<2>;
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
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: bool;
	let mut v94: u32;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v129: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v151: u64;
	let mut v152: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v200: u64;
	let mut v201: u32;
	let mut v202: u64;
	let mut v203: R<2>;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: bool;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v231: R<2>;
	v11 = k;
	v55 = 0u64;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(27136), v11);
	v65 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = ia215259217eebe44(cx, fp.wrapping_add(27136), v11, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v72 = i6506bd37c82c5674(cx, fp.wrapping_add(27136), v11, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v89 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v90 = (v89 != 0u32);
			if v90 {
				v97 = v90;
				break 'b5;
			} else {
				v94 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v95 = (v94 != 0u32);
				v97 = v95;
				break 'b5;
			}
		}
		if v97 {
			return ;
		} else {
			v102 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v107 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v102, splat(v107 as u32));
			v110 = and_r(v11, v109);
			v111 = bic_r(v11, v110);
			v112 = any(&v111);
			if v112 {
				v115 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v116 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v111, v62, v115);
				v118 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v119 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v111, v62, v118);
				v121 = (((v119.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v125 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v121 as u32), v102), splat(3u32 as u32))));
				v128 = ldg_u32_o((0u64.wrapping_add((v119 as u64))) as *const u8, ix_on(v111, v125), 1);
				v129 = (((v79 as u64)) as *const u32).read_unaligned();
				v132 = cne_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v128.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(5u32 as u32));
				v133 = and_r(v111, v132);
				v134 = orr_r(v110, v133);
				v135 = bic_r(v111, v134);
				v136 = any(&v135);
				if v136 {
					v139 = v76.wrapping_add(20u64);
					v140 = (((v139 as u64)) as *const u32).read_unaligned();
					v141 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v135, v62, v140);
					v142 = i464ec7f62dd372cb(cx, fp.wrapping_add(27136), v135, splat64(v116 as u64), v141, splat64(v119 as u64), v102, v129, 5u32);
					v144 = ceq_r(v142, splat(4294967295u32 as u32));
					v145 = and_r(v135, v144);
					v146 = orr_r(v134, v145);
					v147 = bic_r(v135, v146);
					v148 = any(&v147);
					if v148 {
						'b16: {
							v151 = (fp as u64).wrapping_add(21248);
							v152 = v76.wrapping_add(24u64);
							v153 = (((v152 as u64)) as *const u32).read_unaligned();
							v154 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v153);
							v156 = (((v76.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v157 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v156);
							v159 = (((v79.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v161 = (((v79.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v163 = (((v76.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v164 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v163);
							v165 = (fp as u64).wrapping_add(23040);
							i2eaf1d84988a9335(cx, fp.wrapping_add(27136), v147, v76, v154, v157, 8u32, v159, v161, v164);
							v167 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v167 as u64) as *const u8, (v165 as u64) as *mut u8, 56);
							core::ptr::copy((v165 as u64) as *const u8, (v151 as u64) as *mut u8, 56);
							v170 = iccbc8b7316dbdae0(cx, fp.wrapping_add(27136), v147, v116, v119, v102, v129);
							v171 = v170;
							v172 = and_r(v147, v171);
							v173 = bic_r(v147, v171);
							v174 = any(&v172);
							if v174 {
								v178 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v179 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v172, v62, v178);
								v182 = v179;
								break 'b16;
							} else {
								v182 = v55;
								break 'b16;
							}
						}
						'b19: {
							v183 = any(&v173);
							if v183 {
								v186 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v187 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v173, v62, v186);
								v188 = bsl_w(v173, splat64(v187 as u64), splat64(v182 as u64));
								v191 = v188;
								break 'b19;
							} else {
								v191 = splat64(v182 as u64);
								break 'b19;
							}
						}
						v192 = and_r(v128, splat(268435455u32 as u32));
						v193 = v76.wrapping_add(8u64);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						v195 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v194);
						v196 = v76.wrapping_add(12u64);
						v197 = (((v196 as u64)) as *const u32).read_unaligned();
						v198 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v197);
						v199 = (((v139 as u64)) as *const u32).read_unaligned();
						v200 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v199);
						v201 = (((v152 as u64)) as *const u32).read_unaligned();
						v202 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v201);
						v203 = i2274263d937ff2c7(cx, fp.wrapping_add(27136), v147, v62, v116, v195, v198, v200, v202, v151, v119, v102, v142, 5u32);
						v204 = (((v193 as u64)) as *const u32).read_unaligned();
						v205 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v204);
						v206 = (((v196 as u64)) as *const u32).read_unaligned();
						v207 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v206);
						v208 = (((v139 as u64)) as *const u32).read_unaligned();
						v209 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v208);
						v210 = (((v152 as u64)) as *const u32).read_unaligned();
						v211 = ic615d51c72033cfa(cx, fp.wrapping_add(27136), v147, v62, v210);
						v212 = i961cbe3ba97d63ff(cx, fp.wrapping_add(27136), v147, splat64(v62 as u64), splat64(v116 as u64), splat64(v205 as u64), splat64(v207 as u64), splat64(v209 as u64), splat64(v211 as u64), splat64(v151 as u64), splat64(v119 as u64), v102, v142, 5u32, v191, v192);
						v213 = add_r(v192, v212);
						(v215, v216) = (v147, v213);
						'l20: loop {
							v217 = any(&v215);
							if v217 {
								v221 = clt_r(v216, add_r(v192, v203));
								v222 = and_r(v215, v221);
								v223 = any(&v222);
								if v223 {
									i68dc64dc3719c9e8(cx, fp.wrapping_add(27136), v222, v191, v216);
									v227 = bic_r(v222, v146);
									v228 = any(&v227);
									if v228 {
										v231 = add_r(v216, splat(1u32 as u32));
										(v215, v216) = (v227, v231);
										continue 'l20;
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
}

/// `merge_ranks_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c5f007ce8a133b9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(14336);
		idaf36acec298b4e3(cx, fp.wrapping_add(39936), v2, a0, a1, a2, false);
		v14 = (fp as u64).wrapping_add(59904);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		v18 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = (fp as u64).wrapping_add(21248);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ic615d51c72033cfa(cx, fp.wrapping_add(39936), v2, a0, v21);
		v23 = (fp as u64).wrapping_add(23296);
		ieb18acef1b9e67bd(cx, fp.wrapping_add(39936), v2, v22, v18);
		v25 = (fp as u64).wrapping_add(43008);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = ic615d51c72033cfa(cx, fp.wrapping_add(39936), v2, a0, v30);
		v32 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (fp as u64).wrapping_add(25600);
			ibe55576298da7a80(cx, fp.wrapping_add(39936), v2, v11);
			v55 = (fp as u64).wrapping_add(55808);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (fp as u64).wrapping_add(32512);
			ibe55576298da7a80(cx, fp.wrapping_add(39936), v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `merge_digests_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c83117e041b9026(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v129: R<2>;
	let mut v130: R<4>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: R<4>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<4>;
	let mut v147: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(46592), v7);
	v56 = (fp as u64).wrapping_add(63488);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(46592), v7, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(46592), v7, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((fp as u64).wrapping_add(20992), 216);
			v123 = fla((fp as u64).wrapping_add(27904), 216);
			i48d20fb61b511d41(cx, fp.wrapping_add(46592), v7, v53, v67, v70, false);
			v125 = fla((fp as u64).wrapping_add(66560), 216);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(27904), &v7, 216);
			v129 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = fla((fp as u64).wrapping_add(34816), 64);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ic615d51c72033cfa(cx, fp.wrapping_add(46592), v7, v53, v132);
			v134 = fla((fp as u64).wrapping_add(36864), 64);
			i14c464ff4a93e08c(cx, fp.wrapping_add(46592), v7, v133, v129);
			v136 = fla((fp as u64).wrapping_add(49664), 64);
			cpyb((fp as u64).wrapping_add(36864), (fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(36864), &v7, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ic615d51c72033cfa(cx, fp.wrapping_add(46592), v7, v53, v139);
			v141 = fla((fp as u64).wrapping_add(39168), 104);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ic615d51c72033cfa(cx, fp.wrapping_add(46592), v7, v53, v143);
			v145 = fla((fp as u64).wrapping_add(46592), 64);
			cpyb((fp as u64).wrapping_add(46592), (fp as u64).wrapping_add(34816), &v7, 64);
			v147 = ld_u64(((fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v149 = lda_u32_o(add64(v147, splat64(4u64 as u64)), v7);
			v150 = fla((fp as u64).wrapping_add(42496), 104);
			ieb26b02eefaa469a(cx, fp.wrapping_add(46592), v7, splat64(v144 as u64), v122, v149);
			v152 = fla((fp as u64).wrapping_add(72704), 104);
			cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(42496), &v7, 104);
			i99e53d9583f275b7(cx, fp.wrapping_add(46592), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `delta_batch_in`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6c9d1c9865652d8a(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
	let mut v1: R<2>;
	let mut v2: u64;
	let mut v3: u64;
	let mut v4: u64;
	let mut v5: u64;
	let mut v6: u32;
	let mut v12: u32;
	let mut v16: u32;
	let mut v21: u32;
	let mut v26: u32;
	let mut v40: R<2>;
	let mut v30: u32;
	let mut v35: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as u64);
		v3 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
		v6 = (*cx.argv.add(4) as *const u32).read_unaligned();
		if ((v5 != 0)) {
			v12 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v16 = (((v5.wrapping_add((((v6 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v12 >= v16)) {
				return;
			} else {
				v21 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v26 = (((v5.wrapping_add((((v6.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v21 >= v26)) {
					return;
				} else {
					v30 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v35 = (((v5.wrapping_add((((v6.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v30 >= v35)) {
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
	v40 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i85e04518d080bba0(cx, fp.wrapping_add(1536), v1, v40);
	return;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6cb507a2deb999a8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v43 = clt_r(splat(v16 as u32), v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = i4affa985f4d68392(cx, fp.wrapping_add(46592), v47, v52, a2, splat(v16 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = i77dfaddd12f83dc7(cx, fp.wrapping_add(46592), v56, a0, a1, v16);
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 2])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v17, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v18);
									v85 = ic4e83e6102c35602(cx, fp.wrapping_add(46592), v73, a0, a1, v16);
									v86 = bsl_w(v73, v85, v19);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v20);
									v94 = ic4e83e6102c35602(cx, fp.wrapping_add(46592), v74, a0, a1, v16);
									v95 = bsl_w(v74, v94, v21);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v20, v21);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v17, splat(1u32 as u32)), v17);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v103 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla((fp as u64).wrapping_add(11264), 368);
			v30 = fla((fp as u64).wrapping_add(23040), 368);
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				i86b2e97bcd0a1571(cx, fp.wrapping_add(46592), v2, a0, a3);
				v107 = fla((fp as u64).wrapping_add(64512), 368);
				cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			} else {
				i132e64be3254b9d7(cx, fp.wrapping_add(46592), v2, v31, a3);
				v111 = fla((fp as u64).wrapping_add(64512), 368);
				cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(64512), &v2, 368);
				break 'b12;
			}
		}
		cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23040), &v2, 368);
		v115 = fla((fp as u64).wrapping_add(11568), 368);
		stj_u32(v2, v24, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 368)) as *mut u8);
		v117 = fla((fp as u64).wrapping_add(11544), 368);
		v118 = cat_w(v25, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v118, shl64(cat_w(v26, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 368)) as *mut u8);
		v123 = fla((fp as u64).wrapping_add(11528), 368);
		stj_u64(v2, v27, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 368)) as *mut u8);
		v125 = fla((fp as u64).wrapping_add(11536), 368);
		stj_u64(v2, v28, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 368)) as *mut u8);
		v127 = fla((fp as u64).wrapping_add(34816), 368);
		cpyb((fp as u64).wrapping_add(34816), (fp as u64).wrapping_add(11264), &v2, 368);
		return ;
	}
}

/// `wv_map_holds`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6cbaaa58af9ca56c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: R<4>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v108: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v114: bool;
	let mut v94: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v141: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v25 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v28 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = add64(a2, splat64(8u64 as u64));
			v33 = lda_u64(v32, v29);
			v34 = mul_r(splat(8u32 as u32), v25);
			v40 = lda_u32_o(add64(v33, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v47 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v48 = lda_u64(v32, v29);
			v54 = lda_u32_o(add64(v48, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			(v62, v63, v64, v65) = (v29, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v66 = any(&v62);
					if v66 {
						v75 = clt_r(splat(v63 as u32), a6);
						v76 = and_r(v62, v75);
						v77 = any(&v76);
						if v77 {
							v80 = i68281a6211318c14(cx, fp.wrapping_add(10752), v76, a0, a1, v40, v47, v54, splat(v63 as u32));
							v84 = lda_u64(add64(a5, splat64((((v63 as u64)).wrapping_mul(8u64)) as u64)), v76);
							v86 = ne64(v80, v84);
							v87 = and_r(v76, v86);
							v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v64);
							v89 = orr_r(v65, v87);
							v90 = bic_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								v94 = v63.wrapping_add(1u32);
								(v62, v63, v64, v65) = (v90, v94, v88, v89);
								continue 'l3;
							} else {
								(v68, v69) = (v89, v88);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					} else {
						(v68, v69) = (v65, v64);
						break 'b11;
					}
				}
				v70 = bic_r(v29, v68);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v69);
				v72 = orr_r(v68, v70);
				(v57, v58) = (v72, v71);
				break 'b4;
			}
		} else {
			(v57, v58) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v59 = bic_r(v2, v57);
		v60 = any(&v59);
		if v60 {
			v97 = lda_u64(a2, v59);
			v99 = lda_u32(add64(a2, splat64(32u64 as u64)), v59);
			v104 = lda_u32_o(add64(v97, mul64(cat_w(add_r(v99, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
			v105 = i3b6bb6343d4d01b0(cx, fp.wrapping_add(18944), v59, a0, v104);
			(v110, v111, v112, v113) = (v59, 0u32, v58, v57);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(splat(v111 as u32), a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = i76a67fe81132699f(cx, fp.wrapping_add(10752), v123, v105, v25, splat(v111 as u32));
							v131 = lda_u64(add64(a5, splat64((((v111 as u64)).wrapping_mul(8u64)) as u64)), v123);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v141 = v111.wrapping_add(1u32);
								(v110, v111, v112, v113) = (v137, v141, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v59, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v58;
			break 'b13;
		}
	}
	return v108;
}

/// `merge_passes_again_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d1b547d2fddcc37(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<2>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v103: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v109: R<2>;
	let mut v104: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = ie3d70db58bd6c48b(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = i0fa28b51c98fc33b(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `cands_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d241b6702ace7e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64) {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v26: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v37: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v35: u32;
	let mut v38: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v40: u32;
	let mut v41: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v42: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: bool;
	let mut v64: bool;
	let mut v77: bool;
	let mut v75: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u64;
	'b3: {
		v0 = k;
		v13 = (((a1 as u64)) as *const u32).read_unaligned();
		v15 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v16 = (v13 == 4294967295u32);
		if v16 {
			v26 = 0u32;
			break 'b3;
		} else {
			v19 = (fp as u64).wrapping_add(19200);
			ib0b879522bbc598d(cx, fp.wrapping_add(22528), v0, a0, v13);
			v21 = (fp as u64).wrapping_add(31232);
			core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 80);
			v24 = (((v19.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		if ((v15 == 4294967295u32)) {
			v37 = 0u32;
			break 'b6;
		} else {
			v30 = (fp as u64).wrapping_add(19200);
			ib0b879522bbc598d(cx, fp.wrapping_add(22528), v0, a0, v15);
			v32 = (fp as u64).wrapping_add(31232);
			core::ptr::copy((v32 as u64) as *const u8, (v30 as u64) as *mut u8, 80);
			v35 = (((v30.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
			v37 = v35;
			break 'b6;
		}
	}
	'b9: {
		v38 = (v15 != 4294967295u32);
		if v38 {
			v57 = (v15 != v13);
			v60 = v57;
			break 'b9;
		} else {
			v60 = v38;
			break 'b9;
		}
	}
	'b13: {
		if v60 {
			(v40, v41) = (v15, 0u32);
			'l12: loop {
				v42 = (fp as u64).wrapping_add(7168);
				v43 = (fp as u64).wrapping_add(9728);
				ib0b879522bbc598d(cx, fp.wrapping_add(13312), v0, a0, v40);
				v45 = (fp as u64).wrapping_add(22016);
				core::ptr::copy((v45 as u64) as *const u8, (v43 as u64) as *mut u8, 80);
				core::ptr::copy((v43 as u64) as *const u8, (v42 as u64) as *mut u8, 80);
				v49 = (((v43.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v50 = i769268c1d90d5798(cx, fp.wrapping_add(13312), v0, v42);
				v51 = v41.wrapping_add(v50);
				v52 = any(&v0);
				if v52 {
					'b21: {
						v64 = (v49 != 4294967295u32);
						if v64 {
							v67 = (v49 != v13);
							v70 = v67;
							break 'b21;
						} else {
							v70 = v64;
							break 'b21;
						}
					}
					if v70 {
						(v40, v41) = (v49, v51);
						continue 'l12;
					} else {
						(v54, v55) = (v49, v51);
						break 'b13;
					}
				} else {
					(v54, v55) = (v49, v51);
					break 'b13;
				}
			}
		} else {
			(v54, v55) = (v15, 0u32);
			break 'b13;
		}
	}
	'b20: {
		if v16 {
			v77 = v16;
			break 'b20;
		} else {
			v75 = (v54 != v13);
			v77 = v75;
			break 'b20;
		}
	}
	'b28: {
		if v77 {
			if ((v26 > v37)) {
				v84 = v26;
				break 'b28;
			} else {
				v84 = v37;
				break 'b28;
			}
		} else {
			v82 = v37.wrapping_sub(v26).wrapping_add(v55);
			v84 = v82;
			break 'b28;
		}
	}
	v85 = (fp as u64).wrapping_add(12288);
	(((v85.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v13);
	(((v85.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(v15);
	(((v85.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v85.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v37);
	(((v85.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v84);
	(((v85.wrapping_add(20u64) as u64)) as *mut u8).write_unaligned((v77 as u8));
	return ;
}

/// `sk_add_shared`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i6d44131c90e1df69(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>) -> R<4> {
	let mut v11: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v71: R<4>;
	let mut v73: R<2>;
	let mut v41: R<2>;
	let mut v43: u64;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: u64;
	let mut v76: u64;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v118: R<4>;
	let mut v91: u64;
	let mut v92: i64;
	let mut v93: R<4>;
	let mut v95: u64;
	let mut v96: i64;
	let mut v97: R<4>;
	let mut v98: i64;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v113: R<2>;
	let mut v116: R<4>;
	v11 = k;
	v27 = a1;
	v28 = i24ac0eba33d250b9(cx, fp.wrapping_add(3072), v11, 0u64, 0u32, v27);
	v30 = v28;
	v32 = lo::<2, 4>(shr64(v30, (56u64 as u32) % 64));
	v34 = orr_r(shl64(v30, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v36, v37, v38) = (v11, v34, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v39 = any(&v36);
			if v39 {
				v65 = eq64(and_r(v37, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v66 = and_r(v36, v65);
				v67 = any(&v66);
				if v67 {
					v71 = bsl_w(v66, shl64(v37, (1u64 as u32) % 64), v37);
					v73 = bsl_r(v66, add_r(v38, splat(1u32 as u32)), v38);
					(v36, v37, v38) = (v66, v71, v73);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v41 = add_r(v38, splat(1u32 as u32));
			i2586ae15b22ce94e(cx, fp.wrapping_add(2048), v11, a0, v32, v41);
			v43 = a0.wrapping_add(336u64);
			v46 = lo::<2, 4>(and_r(shr64(v30, (8u64 as u32) % 64), splat64(255u64 as u64)));
			v49 = add64(splat64(v43 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v52 = eq64(and_r(v30, splat64(1u64 as u64)), splat64(0u64 as u64));
			v53 = bic_r(v11, v52);
			v55 = bsl_r(v53, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
			{ let a = at(0u64.wrapping_add((v43 as u64)), v46, 4); let xs = words2(v55); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
			v60 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			if ((v60 == 3u64)) {
				v76 = a0.wrapping_add(51536u64);
				v77 = mul_r(v32, splat(32u32 as u32));
				v79 = clt_r(v41, splat(32u32 as u32));
				v80 = bic_r(v11, v79);
				v83 = sub_r(add_r(v77, bsl_r(v80, splat(32u32 as u32), v41)), splat(1u32 as u32));
				{ let a = at(0u64.wrapping_add((v76 as u64)), v83, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v118 = splat64(0u64 as u64);
				break 'b9;
			} else {
				v91 = a0.wrapping_add(2384u64);
				v92 = (a0 as i64);
				v93 = v27;
				v95 = ((v92 as u64)).wrapping_add(24u64);
				v96 = (((v95 as u64)) as *const i64).read_unaligned();
				v97 = sub64(v93, splat64(v96 as u64));
				v98 = (((v95 as u64)) as *const i64).read_unaligned();
				v99 = ge64s(v93, splat64(v98 as u64));
				v101 = and_r(v99, ge64s(v97, splat64((0i64 as i64) as u64)));
				v104 = and_r(v101, lt64s(v97, splat64((4096i64 as i64) as u64)));
				v105 = bic_r(v11, v104);
				v107 = bsl_r(v105, splat(4294967295u32 as u32), (lo::<2, 4>(v97)));
				v113 = { let a = at(0u64.wrapping_add((v91 as u64)), v107, 4); let xs = words2(splat(1u32 as u32)); let ys = [0; 8]; let b = bits(&v11); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
				v116 = add64(mul64(splat64(2u64 as u64), cat_w(v113, R([vdupq_n_u32(0); 2]))), splat64(1u64 as u64));
				v118 = v116;
				break 'b9;
			}
		}
		return v118;
	}
}

