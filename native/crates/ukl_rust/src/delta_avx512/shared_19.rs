//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `probe_open`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e5d51d6a2c3d4d9(cx: Cx, k: R<1>, a0: u64, a1: u32) {
	let mut v12: R<1>;
	let mut v35: R<1>;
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
	let mut v237: R<1>;
	let mut v240: R<1>;
	let mut v213: bool;
	let mut v216: bool;
	let mut v241: R<1>;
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
	let mut v291: R<1>;
	let mut v294: R<1>;
	let mut v306: u32;
	let mut v307: R<1>;
	let mut v463: u32;
	let mut v464: u32;
	let mut v295: R<1>;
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
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v359: R<1>;
	let mut v368: u32;
	let mut v385: R<1>;
	let mut v383: bool;
	let mut v371: u32;
	let mut v372: bool;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v375: bool;
	let mut v378: bool;
	let mut v433: u32;
	let mut v393: R<1>;
	let mut v418: u32;
	let mut v404: u64;
	let mut v398: u64;
	let mut v399: u32;
	let mut v405: u64;
	let mut v412: u32;
	let mut v416: R<1>;
	let mut v400: i64;
	let mut v402: u64;
	let mut v424: u32;
	let mut v427: u32;
	v12 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v52 = (cx.fp as u64).wrapping_add(512);
	v53 = (cx.fp as u64).wrapping_add(3072);
	ie476e0c9e6f69196(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
	v55 = (cx.fp as u64).wrapping_add(17408);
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
					v146 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, 0u32);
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
					v163 = i4ce9dc0cab0fbf23(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, a1);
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
			v171 = i76e32aaecb1a569e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, v52);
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
														v261 = i9588a1988e4bf805(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v63, ((((v257.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
														if ((v261 != 0u64)) {
															v270 = (cx.fp as u64).wrapping_add(6400);
															v271 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, a0, 0u32);
															v272 = (cx.fp as u64).wrapping_add(6656);
															i60991347b172e1fc(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v261, v271);
															v274 = (cx.fp as u64).wrapping_add(10240);
															core::ptr::copy((v274 as u64) as *const u8, (v272 as u64) as *mut u8, 8);
															core::ptr::copy((v272 as u64) as *const u8, (v270 as u64) as *mut u8, 8);
															(((v86 as u64)) as *mut u32).write_unaligned(5u32);
															v278 = a0.wrapping_add(340u64);
															v280 = (v261.wrapping_add(136u64) as i64);
															(((v278 as u64)) as *mut u32).write_unaligned(((v280.wrapping_sub(((v63 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32)));
															v286 = (((v270 as u64)) as *const u32).read_unaligned();
															(((v82 as u64)) as *mut u32).write_unaligned(v286);
															v288 = (cx.fp as u64).wrapping_add(6404);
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
										v265 = (cx.fp as u64).wrapping_add(8704);
										core::ptr::copy((v52 as u64) as *const u8, (v265 as u64) as *mut u8, 80);
										v267 = (cx.fp as u64).wrapping_add(8768);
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
												v308 = i78833929ffe65c23(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v12, v52, v306);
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
															i6c54d377ef7e36a2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, a0, v308);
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
																				v400 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, a0, v399);
																				v402 = idb39f4477f1b0bde(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, v59, 0u32, v398, ((v400 as u64)));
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
																v405 = i3249a0c1fd06df54(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v359, v59, 0u32, v306, v404);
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
													v467 = i0b15a99e07a35e27(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v241, a0, v52, v466, v185);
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

/// `cache_commit_commit_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e710f18dc428c95(cx: Cx) {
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
	i4414578a900c7d3f(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e8785ccd2798c77(cx: Cx) {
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
	ib76a70ba5d89fa97(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3e95312bd7c5ff5a(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: i32;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v24: R<1>;
	let mut v30: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v45: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v80: u32;
	'b4: {
		v2 = k;
		v10 = 0i32;
		v14 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v15 = ifc5c03f7b07d49f5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v14, a3);
		v17 = ceq_r(v15, R([vdupq_n_u32(0); 1]));
		v18 = and_r(v2, v17);
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			(v26, v27, v28, v29) = (v19, 0u32, splat(if true { u32::MAX } else { 0 }), v18);
			'l3: loop {
				'b9: {
					v30 = any(&v26);
					if v30 {
						v38 = clt_r(splat(v27 as u32), a1);
						v39 = and_r(v26, v38);
						v40 = any(&v39);
						if v40 {
							'b12: {
								v45 = a0.wrapping_add((((v27 as u64)).wrapping_mul(80u64)));
								v46 = fla((cx.fp as u64).wrapping_add(2048), 80);
								cpy(at((cx.fp as u64).wrapping_add(2048), iota(0), 80), [(v45 as u64); 16], &v39, 80);
								v48 = fla((cx.fp as u64).wrapping_add(4608), 80);
								cpy(at((cx.fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v39, 80);
								v50 = fla((cx.fp as u64).wrapping_add(2112), 80);
								v51 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v52 = v51;
								v53 = and_r(v39, v52);
								v54 = bic_r(v39, v52);
								v55 = any(&v53);
								if v55 {
									v58 = i5596223dbb4b2f30(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v53, v46, v48, a3);
									v60 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v58.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v63 = v60;
									break 'b12;
								} else {
									v63 = splat(v10 as u32);
									break 'b12;
								}
							}
							'b15: {
								v64 = any(&v54);
								if v64 {
									v66 = i8499cdad2a733b00(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v54, v46, a2, a3);
									v68 = bsl_r(v54, and_r(v66, splat(1)), v63);
									v71 = v68;
									break 'b15;
								} else {
									v71 = v63;
									break 'b15;
								}
							}
							v73 = cne_r(v71, R([vdupq_n_u32(0); 1]));
							v74 = and_r(v39, v73);
							v75 = bsl_r(v74, splat(if true { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							v77 = bic_r(v39, v76);
							v78 = any(&v77);
							if v78 {
								v80 = v27.wrapping_add(1u32);
								(v26, v27, v28, v29) = (v77, v80, v75, v76);
								continue 'l3;
							} else {
								(v32, v33) = (v76, v75);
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
				v34 = bic_r(v19, v32);
				v35 = bsl_r(v34, splat(if false { u32::MAX } else { 0 }), v33);
				v24 = v35;
				break 'b4;
			}
		} else {
			v24 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v24;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eba030564ed1135(cx: Cx, k: R<1>, a0: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v23: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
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
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v87: R<2>;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<2>;
	let mut v104: i64;
	let mut v106: R<1>;
	let mut v109: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v364: u64;
	let mut v365: u32;
	let mut v110: R<1>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: R<1>;
	let mut v188: u32;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v127: u64;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v124: R<1>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v202: u32;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v211: u32;
	let mut v213: u64;
	let mut v215: u32;
	let mut v220: u32;
	let mut v222: u32;
	let mut v373: u32;
	let mut v138: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v241: u32;
	let mut v242: bool;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u64;
	let mut v231: u32;
	let mut v233: u64;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v239: u32;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v145: u64;
	let mut v251: u32;
	let mut v252: R<1>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v150: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v357: u32;
	let mut v358: u32;
	let mut v262: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v273: u32;
	let mut v274: R<1>;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: bool;
	let mut v288: R<1>;
	let mut v293: u32;
	let mut v294: R<2>;
	let mut v296: i64;
	let mut v298: R<1>;
	let mut v301: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v302: R<1>;
	let mut v305: u64;
	let mut v309: R<1>;
	let mut v315: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v318: R<1>;
	let mut v321: u32;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v331: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v342: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v349: u64;
	let mut v354: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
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
							v80 = if048ab660883955f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = fla((cx.fp as u64).wrapping_add(1792), 80);
									cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v64 as u64); 16], &v83, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v83, v87, splat(v67 as u32), splat(v101 as u32));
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
									v116 = i61f4900375ca35b6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
											v186 = ie42adf4d993a2a7e(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v182, 0u32, v184, v185);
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
													v235 = ia5102109521d3532(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v160, v233, v234);
													v237 = add_r(splat(v227 as u32), (lo::<1, 2>(v235)));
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
													v252 = if0aa90e6b183e5da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v208, a0, v195, v191, v251);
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
													v274 = if0aa90e6b183e5da(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v269, a0, v195, v191, v273);
													v275 = cne_r(v274, splat((0i64 as i32) as u32));
													v276 = v275;
													v277 = bic_r(v269, v276);
													v278 = any(&v277);
													if v278 {
														'b74: {
															v281 = fla((cx.fp as u64).wrapping_add(1792), 80);
															cpy(at((cx.fp as u64).wrapping_add(1792), iota(0), 80), [(v195 as u64); 16], &v277, 80);
															v283 = a0.wrapping_add(352u64);
															v284 = (((v283 as u64)) as *const u32).read_unaligned();
															v285 = (v284 != 4294967295u32);
															if v285 {
																v293 = (((v283 as u64)) as *const u32).read_unaligned();
																v294 = i7631a73f57b38a11(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v277, v281, v191, splat(v293 as u32));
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
																{ let b = bits(&v290); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v305.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
														v324 = i6a053a667bfa0966(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v311, a0, v321, v323, v195, v191);
														v325 = v324;
														v326 = and_r(v311, v325);
														v327 = any(&v326);
														if v327 {
															'b88: {
																v331 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v331 != 0u64)) {
																	{ let b = bits(&v326); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v331.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
															{ let b = bits(&v338); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v349.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
								if47154d697d6785d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v169, a0, v373);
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

/// `phase_encplan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3eca4b3e83e61d69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v9: R<1>;
	let mut v18: R<1>;
	let mut v36: u32;
	let mut v46: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v74: bool;
	let mut v76: u32;
	let mut v86: u32;
	let mut v79: u64;
	let mut v80: u32;
	let mut v87: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v100: bool;
	let mut v118: u32;
	let mut v121: i64;
	let mut v124: i32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v134: i64;
	let mut v137: i32;
	let mut v141: u32;
	let mut v142: u32;
	let mut v144: i64;
	let mut v147: i32;
	let mut v151: u32;
	let mut v102: u32;
	let mut v154: u32;
	let mut v155: R<1>;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v251: R<1>;
	let mut v158: u32;
	let mut v161: i64;
	let mut v164: i32;
	let mut v168: u32;
	let mut v248: u32;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v110: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v212: R<1>;
	let mut v264: u32;
	let mut v265: u64;
	let mut v266: u64;
	let mut v268: u64;
	let mut v269: u32;
	let mut v270: u64;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u64;
	let mut v282: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v295: u32;
	let mut v296: u64;
	let mut v298: u64;
	let mut v302: u32;
	let mut v303: R<1>;
	let mut v304: u32;
	let mut v305: u32;
	let mut v306: bool;
	let mut v308: bool;
	let mut v176: u32;
	let mut v177: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u64;
	let mut v193: u64;
	let mut v195: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v201: u64;
	let mut v203: u64;
	let mut v205: u64;
	let mut v207: u64;
	let mut v209: bool;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v312: u32;
	let mut v323: u64;
	let mut v324: u64;
	let mut v326: u64;
	let mut v327: u32;
	let mut v328: u64;
	let mut v329: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v338: u64;
	let mut v340: u64;
	let mut v342: u64;
	let mut v344: u64;
	let mut v346: u64;
	let mut v348: u64;
	let mut v350: u64;
	let mut v352: u64;
	let mut v354: u64;
	let mut v357: u64;
	let mut v359: u64;
	let mut v362: u32;
	let mut v363: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u64;
	let mut v375: i64;
	let mut v377: i64;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v233: u32;
	let mut v385: bool;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v261: R<1>;
	let mut v262: bool;
	let mut v738: R<1>;
	let mut v739: u32;
	let mut v740: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v316: u32;
	let mut v388: R<2>;
	let mut v392: bool;
	let mut v445: bool;
	let mut v728: u32;
	let mut v742: u32;
	let mut v743: u32;
	let mut v744: u64;
	let mut v746: u64;
	let mut v747: u32;
	let mut v748: u32;
	let mut v751: u32;
	let mut v752: u64;
	let mut v754: u64;
	let mut v756: u64;
	let mut v758: u64;
	let mut v760: u64;
	let mut v762: u64;
	let mut v764: u64;
	let mut v766: u64;
	let mut v768: u64;
	let mut v770: u64;
	let mut v772: bool;
	let mut v225: u32;
	let mut v317: bool;
	let mut v395: u64;
	let mut v398: u64;
	let mut v400: u64;
	let mut v402: u64;
	let mut v405: u64;
	let mut v407: u64;
	let mut v410: u32;
	let mut v411: u32;
	let mut v417: u32;
	let mut v418: u64;
	let mut v420: u64;
	let mut v422: u64;
	let mut v424: u64;
	let mut v426: u64;
	let mut v428: u64;
	let mut v430: u64;
	let mut v432: u64;
	let mut v434: u64;
	let mut v436: u32;
	let mut v699: u32;
	let mut v700: u32;
	let mut v701: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v705: R<1>;
	let mut v706: R<1>;
	let mut v707: bool;
	let mut v779: R<1>;
	let mut v783: R<1>;
	let mut v781: bool;
	let mut v320: R<1>;
	let mut v455: u64;
	let mut v448: u64;
	let mut v449: u64;
	let mut v450: u64;
	let mut v451: u64;
	let mut v453: u64;
	let mut v710: R<1>;
	let mut v711: R<1>;
	let mut v712: R<1>;
	let mut v713: bool;
	let mut v784: R<1>;
	let mut v785: bool;
	let mut v787: u32;
	let mut v789: u32;
	let mut v802: u64;
	let mut v804: bool;
	let mut v456: u64;
	let mut v457: bool;
	let mut v716: u32;
	let mut v717: u32;
	let mut v718: R<1>;
	let mut v720: R<1>;
	let mut v723: R<1>;
	let mut v843: u32;
	let mut v808: R<1>;
	let mut v459: bool;
	let mut v460: R<1>;
	let mut v463: R<1>;
	let mut v724: R<1>;
	let mut v725: R<1>;
	let mut v726: R<1>;
	let mut v811: u32;
	let mut v813: u32;
	let mut v815: u64;
	let mut v816: u32;
	let mut v817: u64;
	let mut v818: u32;
	let mut v834: u64;
	let mut v836: bool;
	let mut v840: R<1>;
	let mut v465: R<1>;
	let mut v466: u32;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v471: R<1>;
	let mut v469: bool;
	let mut v472: R<1>;
	let mut v473: bool;
	let mut v478: R<1>;
	let mut v481: R<1>;
	let mut v579: u32;
	let mut v580: u32;
	let mut v590: u32;
	let mut v591: bool;
	let mut v592: R<1>;
	let mut v593: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v604: u64;
	let mut v607: R<2>;
	let mut v608: R<1>;
	let mut v610: u32;
	let mut v611: u32;
	let mut v618: u32;
	let mut v628: u64;
	let mut v631: u64;
	let mut v632: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v487: R<1>;
	let mut v490: R<1>;
	let mut v637: R<1>;
	let mut v638: R<1>;
	let mut v640: u32;
	let mut v641: u32;
	let mut v648: u32;
	let mut v658: u64;
	let mut v660: R<2>;
	let mut v663: R<2>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v496: R<1>;
	let mut v497: bool;
	let mut v666: bool;
	let mut v667: u64;
	let mut v668: u64;
	let mut v500: u64;
	let mut v502: u32;
	let mut v505: R<2>;
	let mut v506: R<1>;
	let mut v674: u32;
	let mut v675: R<1>;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v680: u32;
	let mut v681: R<1>;
	let mut v682: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v687: u32;
	let mut v688: R<1>;
	let mut v542: u64;
	let mut v543: u32;
	let mut v535: u64;
	let mut v507: R<1>;
	let mut v508: bool;
	let mut v510: u32;
	let mut v511: u64;
	let mut v537: R<1>;
	let mut v538: R<1>;
	let mut v539: R<2>;
	let mut v540: R<1>;
	let mut v570: u32;
	let mut v513: u32;
	let mut v514: u32;
	let mut v520: u32;
	let mut v521: u64;
	let mut v529: u64;
	let mut v532: u32;
	let mut v557: u64;
	let mut v550: u64;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u64;
	let mut v555: u64;
	let mut v559: u64;
	let mut v561: u32;
	let mut v564: u32;
	'b4: {
		v9 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v36 = 0u32;
		v46 = 0i64;
		v50 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v51 = a0.wrapping_add(248u64);
		v52 = (((v51 as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
		v56 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v58 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v60 = (((a0.wrapping_add(316u64) as u64)) as *const u32).read_unaligned();
		v62 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		v64 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v66 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		(((v52.wrapping_add(((v54 as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((v52.wrapping_add(((v54.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		v74 = (0u32 < v56);
		if v74 {
			v76 = 0u32;
			'l3: loop {
				v86 = 0u32;
				'l5: loop {
					'b16: {
						v87 = (cx.fp as u64).wrapping_add(12800);
						i6d7b6d69ec677b16(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, v51, v76, v86);
						v89 = (cx.fp as u64).wrapping_add(49664);
						core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 32);
						v91 = (cx.fp as u64).wrapping_add(44544);
						core::ptr::copy((v51 as u64) as *const u8, (v91 as u64) as *mut u8, 104);
						v93 = (cx.fp as u64).wrapping_add(44592);
						v94 = (((v93 as u64)) as *const u32).read_unaligned();
						id4f9b032b31a8df3(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a0, v87, v94.wrapping_add(2u32.wrapping_mul(v76).wrapping_add(v86).wrapping_mul(128u32)));
						v100 = any(&v9);
						if v100 {
							v102 = v86.wrapping_add(1u32);
							if v100 {
								if ((v102 < 2u32)) {
									v86 = v102;
									continue 'l5;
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
					if v100 {
						v110 = v76.wrapping_add(1u32);
						if v100 {
							if ((v110 < v56)) {
								v76 = v110;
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
			}
		} else {
			break 'b4;
		}
	}
	v79 = (((a1.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
	v80 = (v79 as u32);
	if ((v58 == 2u32)) {
		v118 = v80.wrapping_add(8u32);
		v121 = (((v118 & ((!3u32)))) as i64);
		v124 = (((a1.wrapping_add(((v118 as u64))) as u64)) as *const i32).read_unaligned();
		v128 = (v121.wrapping_add((((v124 as i64)).wrapping_mul((4i64 as i64)))) as u32);
		if ((0u32 < v60)) {
			(v154, v155) = (0u32, v18);
			'l17: loop {
				'b33: {
					v158 = v128.wrapping_add(v154.wrapping_mul(24u32)).wrapping_add(16u32);
					v161 = (((v158 & ((!7u32)))) as i64);
					v164 = (((a1.wrapping_add(((v158 as u64))) as u64)) as *const i32).read_unaligned();
					v168 = (v161.wrapping_add((((v164 as i64)).wrapping_mul((8i64 as i64)))) as u32);
					if ((0u32 < v62)) {
						(v173, v174) = (0u32, v155);
						'l32: loop {
							'b52: {
								v176 = v168.wrapping_add(v173.wrapping_mul(64u32));
								v177 = (cx.fp as u64).wrapping_add(44544);
								core::ptr::copy((v51 as u64) as *const u8, (v177 as u64) as *mut u8, 104);
								v179 = (cx.fp as u64).wrapping_add(44584);
								v180 = (((v179 as u64)) as *const u32).read_unaligned();
								v181 = (cx.fp as u64).wrapping_add(44640);
								v182 = (((v181 as u64)) as *const u32).read_unaligned();
								v188 = v180.wrapping_add(v154.wrapping_mul(v182).wrapping_add(v173).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v189 = (cx.fp as u64).wrapping_add(47104);
								ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v9, v52, v188);
								v191 = (cx.fp as u64).wrapping_add(55808);
								core::ptr::copy((v191 as u64) as *const u8, (v189 as u64) as *mut u8, 88);
								v193 = (cx.fp as u64).wrapping_add(52224);
								core::ptr::copy((v189 as u64) as *const u8, (v193 as u64) as *mut u8, 88);
								v195 = (cx.fp as u64).wrapping_add(55040);
								i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v193, 4294967295u32, v195);
								v197 = (cx.fp as u64).wrapping_add(62976);
								i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v9, v195);
								v199 = (cx.fp as u64).wrapping_add(79872);
								core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 64);
								v201 = (cx.fp as u64).wrapping_add(65024);
								core::ptr::copy((v197 as u64) as *const u8, (v201 as u64) as *mut u8, 64);
								v203 = (cx.fp as u64).wrapping_add(45056);
								core::ptr::copy((v201 as u64) as *const u8, (v203 as u64) as *mut u8, 64);
								v205 = (cx.fp as u64).wrapping_add(50176);
								core::ptr::copy((v203 as u64) as *const u8, (v205 as u64) as *mut u8, 64);
								v207 = (cx.fp as u64).wrapping_add(13568);
								core::ptr::copy((v205 as u64) as *const u8, (v207 as u64) as *mut u8, 64);
								v209 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v9, a1, v51, v176, v207, 0u32, v154, 0u32, v173, a2);
								if ((!v209)) {
									v218 = orr_r(v174, v9);
									v221 = v218;
									break 'b52;
								} else {
									v221 = v174;
									break 'b52;
								}
							}
							v222 = bic_r(v9, v221);
							v223 = any(&v222);
							if v223 {
								v225 = v173.wrapping_add(1u32);
								if v223 {
									if ((v225 < v62)) {
										(v173, v174) = (v225, v221);
										continue 'l32;
									} else {
										v212 = v221;
										break 'b33;
									}
								} else {
									v212 = v221;
									break 'b33;
								}
							} else {
								v212 = v221;
								break 'b33;
							}
						}
					} else {
						v212 = v155;
						break 'b33;
					}
				}
				v213 = bic_r(v9, v212);
				v214 = any(&v213);
				if v214 {
					v233 = v154.wrapping_add(1u32);
					if v214 {
						if ((v233 < v60)) {
							(v154, v155) = (v233, v212);
							continue 'l17;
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
		'b19: {
			v131 = v80.wrapping_add(32u32);
			v132 = (!7u32);
			v134 = (((v131 & v132)) as i64);
			v137 = (((a1.wrapping_add(((v131 as u64))) as u64)) as *const i32).read_unaligned();
			v141 = (v134.wrapping_add((((v137 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			v142 = v80.wrapping_add(40u32);
			v144 = (((v142 & v132)) as i64);
			v147 = (((a1.wrapping_add(((v142 as u64))) as u64)) as *const i32).read_unaligned();
			v151 = (v144.wrapping_add((((v147 as i64)).wrapping_mul((8i64 as i64)))) as u32);
			if ((0u32 < v60)) {
				(v241, v242, v243, v244, v245, v246) = (v9, 0u32, splat(v36 as u32), v18, splat64(v46 as u64), splat64(v46 as u64));
				'l18: loop {
					'b49: {
						v248 = v141.wrapping_add(v242.wrapping_mul(136u32));
						if ((v58 == 3u32)) {
							'b46: {
								v264 = v56.wrapping_add(v242);
								v265 = (cx.fp as u64).wrapping_add(13824);
								v266 = (cx.fp as u64).wrapping_add(44544);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v268 = (cx.fp as u64).wrapping_add(44584);
								v269 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v270 = (cx.fp as u64).wrapping_add(44640);
								v271 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v277 = v269.wrapping_add(v242.wrapping_mul(v271).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
								v278 = (cx.fp as u64).wrapping_add(17920);
								ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v277);
								v280 = (cx.fp as u64).wrapping_add(48128);
								if any(&v241) { core::ptr::copy((v280 as u64) as *const u8, (v278 as u64) as *mut u8, 88); }
								v282 = v60.wrapping_add(v264);
								if any(&v241) { core::ptr::copy((v51 as u64) as *const u8, (v266 as u64) as *mut u8, 104); }
								v284 = (((base_on(&v241, (v268 as u64)) as u64)) as *const u32).read_unaligned();
								v285 = (((base_on(&v241, (v270 as u64)) as u64)) as *const u32).read_unaligned();
								v295 = (((base_on(&v241, (v52.wrapping_add(((v284.wrapping_add(v282.wrapping_mul(v285).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(56u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v296 = (cx.fp as u64).wrapping_add(15872);
								icb4fb11401c4783a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v278, v295);
								v298 = (cx.fp as u64).wrapping_add(59904);
								if any(&v241) { core::ptr::copy((v298 as u64) as *const u8, (v296 as u64) as *mut u8, 64); }
								if any(&v241) { core::ptr::copy((v296 as u64) as *const u8, (v265 as u64) as *mut u8, 64); }
								v302 = (((base_on(&v241, (v296.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v303 = bsl_r(v241, splat(v302 as u32), v243);
								v304 = v248.wrapping_add(8u32);
								v305 = v302;
								v306 = (v305 == 5u32);
								if v306 {
									v312 = 2u32;
									break 'b46;
								} else {
									v312 = 0u32;
									break 'b46;
								}
							}
							'b67: {
								if v306 {
									v316 = v264;
									break 'b67;
								} else {
									v316 = 0u32;
									break 'b67;
								}
							}
							v317 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a1, v51, v304, v265, v312, v242, v316, 0u32, a2);
							if ((!v317)) {
								v320 = orr_r(v244, v241);
								(v257, v258, v259, v260) = (v320, v303, v245, v246);
								break 'b49;
							} else {
								(v257, v258, v259, v260) = (v244, v303, v245, v246);
								break 'b49;
							}
						} else {
							v308 = any(&v241);
							if v308 {
								'b59: {
									v323 = (cx.fp as u64).wrapping_add(13568);
									v324 = (cx.fp as u64).wrapping_add(44544);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v326 = (cx.fp as u64).wrapping_add(44584);
									v327 = (((v326 as u64)) as *const u32).read_unaligned();
									v328 = (cx.fp as u64).wrapping_add(44640);
									v329 = (((v328 as u64)) as *const u32).read_unaligned();
									v335 = v327.wrapping_add(v242.wrapping_mul(v329).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v336 = (cx.fp as u64).wrapping_add(47104);
									ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v241, v52, v335);
									v338 = (cx.fp as u64).wrapping_add(55808);
									core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
									v340 = (cx.fp as u64).wrapping_add(52224);
									core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
									v342 = (cx.fp as u64).wrapping_add(55040);
									i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v340, 4294967295u32, v342);
									v344 = (cx.fp as u64).wrapping_add(62976);
									i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v241, v342);
									v346 = (cx.fp as u64).wrapping_add(79872);
									core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
									v348 = (cx.fp as u64).wrapping_add(65024);
									core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
									v350 = (cx.fp as u64).wrapping_add(45056);
									core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
									v352 = (cx.fp as u64).wrapping_add(50176);
									core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
									v354 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v352 as u64) as *const u8, (v354 as u64) as *mut u8, 64);
									core::ptr::copy((v354 as u64) as *const u8, (v323 as u64) as *mut u8, 64);
									v357 = (cx.fp as u64).wrapping_add(17664);
									core::ptr::copy((v323 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
									v359 = (cx.fp as u64).wrapping_add(19712);
									core::ptr::copy((v323 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
									core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
									v362 = (((v326 as u64)) as *const u32).read_unaligned();
									v363 = (((v328 as u64)) as *const u32).read_unaligned();
									v369 = v362.wrapping_add(v242.wrapping_mul(v363).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
									v370 = (cx.fp as u64).wrapping_add(25600);
									ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v52, v369);
									v372 = (cx.fp as u64).wrapping_add(48128);
									core::ptr::copy((v372 as u64) as *const u8, (v370 as u64) as *mut u8, 88);
									v375 = (((v370.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v377 = (((v370.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v378 = bsl_w(v241, splat64(v375 as u64), v245);
									v379 = bsl_w(v241, splat64(v377 as u64), v246);
									v380 = i635c1768af713e8a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, v50, v60, v242);
									if ((v64 > 16u32)) {
										v385 = (words1(ge64s(v379, v378))[first(&v241) & 15] != 0);
										if v385 {
											v388 = v379;
											v392 = (words1(ge64(sub64(v388, v378), splat64(262144u64 as u64)))[first(&v241) & 15] != 0);
											if v392 {
												'b91: {
													v395 = (cx.fp as u64).wrapping_add(29184);
													core::ptr::write_bytes((v395 as u64) as *mut u8, 0, 12);
													(((v395 as u64)) as *mut u32).write_unaligned(1u32);
													v398 = (cx.fp as u64).wrapping_add(29188);
													(((v398 as u64)) as *mut u32).write_unaligned(3u32);
													v400 = (cx.fp as u64).wrapping_add(29192);
													(((v400 as u64)) as *mut u32).write_unaligned(4u32);
													v402 = (cx.fp as u64).wrapping_add(29696);
													core::ptr::write_bytes((v402 as u64) as *mut u8, 0, 12);
													(((v402 as u64)) as *mut u32).write_unaligned(3u32);
													v405 = (cx.fp as u64).wrapping_add(29700);
													(((v405 as u64)) as *mut u32).write_unaligned(4u32);
													v407 = (cx.fp as u64).wrapping_add(29704);
													(((v407 as u64)) as *mut u32).write_unaligned(6u32);
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v410 = (((v326 as u64)) as *const u32).read_unaligned();
													v411 = (((v328 as u64)) as *const u32).read_unaligned();
													v417 = v410.wrapping_add(v242.wrapping_mul(v411).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32));
													v418 = (cx.fp as u64).wrapping_add(32512);
													i21e5bc6bb84d14b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, 0u32, v64, v417);
													v420 = (cx.fp as u64).wrapping_add(67584);
													core::ptr::copy((v420 as u64) as *const u8, (v418 as u64) as *mut u8, 88);
													v422 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v418 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
													v424 = (cx.fp as u64).wrapping_add(47360);
													i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v422, 4294967295u32, v424);
													v426 = (cx.fp as u64).wrapping_add(55296);
													i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v241, v424);
													v428 = (cx.fp as u64).wrapping_add(72192);
													core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
													v430 = (cx.fp as u64).wrapping_add(57344);
													core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
													v432 = (cx.fp as u64).wrapping_add(30464);
													core::ptr::copy((v430 as u64) as *const u8, (v432 as u64) as *mut u8, 64);
													v434 = (cx.fp as u64).wrapping_add(44544);
													core::ptr::copy((v432 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
													v436 = (((v434 as u64)) as *const u32).read_unaligned();
													if ((v436 == 0u32)) {
														v455 = 0u64;
														break 'b91;
													} else {
														v448 = (cx.fp as u64).wrapping_add(44592);
														v449 = (((v448 as u64)) as *const u64).read_unaligned();
														v450 = (cx.fp as u64).wrapping_add(44600);
														v451 = (((v450 as u64)) as *const u64).read_unaligned();
														v453 = 8u64.wrapping_mul(v449.wrapping_add(v451));
														v455 = v453;
														break 'b91;
													}
												}
												'b105: {
													v456 = v455.wrapping_add(128u64);
													v457 = (v380 != 0u32);
													if v457 {
														v459 = i9a384104153fbcf8(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v241, a0, v242, v64);
														v460 = bsl_r(v241, splat(if v459 { u32::MAX } else { 0 }), splat(if v457 { u32::MAX } else { 0 }));
														v463 = v460;
														break 'b105;
													} else {
														v463 = splat(if v457 { u32::MAX } else { 0 });
														break 'b105;
													}
												}
												'b113: {
													if v308 {
														(v465, v466, v467, v468) = (v241, 0u32, splat64(v456 as u64), splat(3u32 as u32));
														'l112: loop {
															'b118: {
																v469 = (v466 > 0u32);
																if v469 {
																	v478 = bsl_r(v465, splat(if ((v380 == 0u32)) { u32::MAX } else { 0 }), splat(if v469 { u32::MAX } else { 0 }));
																	v481 = v478;
																	break 'b118;
																} else {
																	v481 = splat(if v469 { u32::MAX } else { 0 });
																	break 'b118;
																}
															}
															'b125: {
																v482 = v481;
																v483 = bic_r(v465, v482);
																v484 = (v466 == 1u32);
																if v484 {
																	v487 = bsl_r(v483, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 }), splat(if v484 { u32::MAX } else { 0 }));
																	v490 = v487;
																	break 'b125;
																} else {
																	v490 = splat(if v484 { u32::MAX } else { 0 });
																	break 'b125;
																}
															}
															'b133: {
																v493 = orr_r(v481, and_r(v490, v463));
																v494 = and_r(v465, v493);
																v495 = bic_r(v465, v494);
																v496 = bic_r(v495, v244);
																v497 = any(&v496);
																if v497 {
																	'b136: {
																		v500 = ((v466 as u64)).wrapping_mul(4u64);
																		v502 = (((v395.wrapping_add(v500) as u64)) as *const u32).read_unaligned();
																		if v497 {
																			v542 = v402.wrapping_add(v500);
																			v543 = (((v542 as u64)) as *const u32).read_unaligned();
																			if ((v502 < v543)) {
																				(v510, v511) = (v502, 0u64);
																				'l139: loop {
																					'b146: {
																						core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																						v513 = (((v326 as u64)) as *const u32).read_unaligned();
																						v514 = (((v328 as u64)) as *const u32).read_unaligned();
																						v520 = v513.wrapping_add(v242.wrapping_mul(v514).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(v510).wrapping_mul(128u32));
																						v521 = (cx.fp as u64).wrapping_add(38400);
																						i21e5bc6bb84d14b7(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v496, a0, v242, v510, v64, v520);
																						core::ptr::copy((v420 as u64) as *const u8, (v521 as u64) as *mut u8, 88);
																						core::ptr::copy((v521 as u64) as *const u8, (v422 as u64) as *mut u8, 88);
																						i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v422, 4294967295u32, v424);
																						i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(59392), ..cx }, v496, v424);
																						core::ptr::copy((v428 as u64) as *const u8, (v426 as u64) as *mut u8, 64);
																						core::ptr::copy((v426 as u64) as *const u8, (v430 as u64) as *mut u8, 64);
																						v529 = (cx.fp as u64).wrapping_add(36352);
																						core::ptr::copy((v430 as u64) as *const u8, (v529 as u64) as *mut u8, 64);
																						core::ptr::copy((v529 as u64) as *const u8, (v434 as u64) as *mut u8, 64);
																						v532 = (((v434 as u64)) as *const u32).read_unaligned();
																						if ((v532 == 0u32)) {
																							v557 = 0u64;
																							break 'b146;
																						} else {
																							v550 = (cx.fp as u64).wrapping_add(44592);
																							v551 = (((v550 as u64)) as *const u64).read_unaligned();
																							v552 = (cx.fp as u64).wrapping_add(44600);
																							v553 = (((v552 as u64)) as *const u64).read_unaligned();
																							v555 = 8u64.wrapping_mul(v551.wrapping_add(v553));
																							v557 = v555;
																							break 'b146;
																						}
																					}
																					v559 = v511.wrapping_add(v557.wrapping_add(128u64));
																					if v497 {
																						v561 = v510.wrapping_add(1u32);
																						if v497 {
																							v564 = (((v542 as u64)) as *const u32).read_unaligned();
																							if ((v561 < v564)) {
																								(v510, v511) = (v561, v559);
																								continue 'l139;
																							} else {
																								v535 = v559;
																								break 'b136;
																							}
																						} else {
																							v535 = v559;
																							break 'b136;
																						}
																					} else {
																						v535 = v559;
																						break 'b136;
																					}
																				}
																			} else {
																				v535 = 0u64;
																				break 'b136;
																			}
																		} else {
																			v535 = 0u64;
																			break 'b136;
																		}
																	}
																	v537 = lt64(splat64(v535 as u64), v467);
																	v538 = and_r(v496, v537);
																	v539 = bsl_w(v538, splat64(v535 as u64), v467);
																	v540 = bsl_r(v538, splat(v466 as u32), v468);
																	(v505, v506) = (v539, v540);
																	break 'b133;
																} else {
																	(v505, v506) = (v467, v468);
																	break 'b133;
																}
															}
															v507 = bic_r(v465, v244);
															v508 = any(&v507);
															if v508 {
																v570 = v466.wrapping_add(1u32);
																if v508 {
																	if ((v570 < 3u32)) {
																		(v465, v466, v467, v468) = (v507, v570, v505, v506);
																		continue 'l112;
																	} else {
																		v471 = v506;
																		break 'b113;
																	}
																} else {
																	v471 = v506;
																	break 'b113;
																}
															} else {
																v471 = v506;
																break 'b113;
															}
														}
													} else {
														v471 = splat(3u32 as u32);
														break 'b113;
													}
												}
												v472 = bic_r(v241, v244);
												v473 = any(&v472);
												if v473 {
													core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
													v579 = (((v326 as u64)) as *const u32).read_unaligned();
													v580 = (((v328 as u64)) as *const u32).read_unaligned();
													v590 = (((v52.wrapping_add(((v579.wrapping_add(v242.wrapping_mul(v580).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)).wrapping_add(88u32) as u64))) as u64)) as *const u32).read_unaligned();
													v591 = (v590 != 0u32);
													v592 = clt_r(v471, splat(3u32 as u32));
													v593 = ceq_r(v471, splat(1u32 as u32));
													v599 = and_r(v592, ceq_r(and_r(and_r(v593, splat(if ((v380 != 2u32)) { u32::MAX } else { 0 })), splat(if v591 { u32::MAX } else { 0 })), R([vdupq_n_u32(0); 1])));
													v600 = and_r(v472, v599);
													v601 = any(&v600);
													if v601 {
														'b126: {
															v604 = (cx.fp as u64).wrapping_add(35840);
															v607 = add64(splat64(v395 as u64), mul64(cat_w(v471, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
															v608 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
															v610 = (((v326 as u64)) as *const u32).read_unaligned();
															v611 = (((v328 as u64)) as *const u32).read_unaligned();
															v618 = (words1(add_r(splat(v610 as u32), mul_r(add_r(splat(v242.wrapping_mul(v611).wrapping_add(0u32).wrapping_mul(6u32) as u32), v608), splat(128u32 as u32))))[first(&v600) & 15] as u32);
															ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v600, v52, v618);
															core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
															core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
															i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v340, 4294967295u32, v342);
															i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v600, v342);
															core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
															core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
															core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
															core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
															v628 = (cx.fp as u64).wrapping_add(37888);
															core::ptr::copy((v352 as u64) as *const u8, (v628 as u64) as *mut u8, 64);
															core::ptr::copy((v628 as u64) as *const u8, (v604 as u64) as *mut u8, 64);
															v631 = (cx.fp as u64).wrapping_add(39936);
															v632 = v593;
															v633 = bic_r(v600, v632);
															v634 = any(&v633);
															if v634 {
																v637 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v633, v471), 4);
																v638 = add_r(v637, splat(1u32 as u32));
																core::ptr::copy((v51 as u64) as *const u8, (v324 as u64) as *mut u8, 104);
																v640 = (((v326 as u64)) as *const u32).read_unaligned();
																v641 = (((v328 as u64)) as *const u32).read_unaligned();
																v648 = (words1(add_r(splat(v640 as u32), mul_r(add_r(splat(v242.wrapping_mul(v641).wrapping_add(0u32).wrapping_mul(6u32) as u32), v638), splat(128u32 as u32))))[first(&v633) & 15] as u32);
																ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v633, v52, v648);
																core::ptr::copy((v338 as u64) as *const u8, (v336 as u64) as *mut u8, 88);
																core::ptr::copy((v336 as u64) as *const u8, (v340 as u64) as *mut u8, 88);
																i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v340, 4294967295u32, v342);
																i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v633, v342);
																core::ptr::copy((v346 as u64) as *const u8, (v344 as u64) as *mut u8, 64);
																core::ptr::copy((v344 as u64) as *const u8, (v348 as u64) as *mut u8, 64);
																core::ptr::copy((v348 as u64) as *const u8, (v350 as u64) as *mut u8, 64);
																core::ptr::copy((v350 as u64) as *const u8, (v352 as u64) as *mut u8, 64);
																v658 = (cx.fp as u64).wrapping_add(41984);
																core::ptr::copy((v352 as u64) as *const u8, (v658 as u64) as *mut u8, 64);
																v660 = bsl_w(v633, splat64(v658 as u64), splat64(v604 as u64));
																v663 = v660;
																break 'b126;
															} else {
																v663 = splat64(v604 as u64);
																break 'b126;
															}
														}
														{ let f = l64(v663); core::ptr::copy(f[first(&v600) & 15] as *const u8, (v631 as u64) as *mut u8, 64); }
														v666 = (words1(cne_r(v471, splat(1u32 as u32)))[first(&v600) & 15] != 0);
														v667 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v604, v631, v666);
														v668 = ie556e1cbada3e71a(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v600, v323, v323, false);
														if ((v667 < v668)) {
															core::ptr::copy((v604 as u64) as *const u8, (v357 as u64) as *mut u8, 64);
															core::ptr::copy((v631 as u64) as *const u8, (v359 as u64) as *mut u8, 64);
															v674 = (words1(bsl_r(v633, splat(18u32 as u32), splat(0u32 as u32)))[first(&v600) & 15] as u32);
															v675 = bsl_r(v600, splat(v674 as u32), splat(0u32 as u32));
															v677 = ceq_r(v471, splat(0u32 as u32));
															v678 = bic_r(v600, v677);
															v680 = (words1(bsl_r(v678, splat(1u32 as u32), splat(0u32 as u32)))[first(&v600) & 15] as u32);
															v681 = bsl_r(v600, splat(v680 as u32), splat(0u32 as u32));
															v682 = ld_u32((0u64.wrapping_add((v395 as u64))) as *const u8, ix_on(v600, v471), 4);
															v683 = bsl_r(v600, v682, splat(0u32 as u32));
															v684 = ld_u32(base_on(&v633, 0u64.wrapping_add((v395 as u64))), ix_on(v633, v471), 4);
															v687 = (words1(bsl_r(v633, add_r(v684, splat(1u32 as u32)), splat(0u32 as u32)))[first(&v600) & 15] as u32);
															v688 = bsl_r(v600, splat(v687 as u32), splat(0u32 as u32));
															(v440, v441, v442, v443, v444) = (v472, v675, v681, v683, v688);
															break 'b59;
														} else {
															(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b59;
														}
													} else {
														(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
														break 'b59;
													}
												} else {
													(v440, v441, v442, v443, v444) = (v472, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
													break 'b59;
												}
											} else {
												(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
												break 'b59;
											}
										} else {
											(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
											break 'b59;
										}
									} else {
										(v440, v441, v442, v443, v444) = (v241, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
										break 'b59;
									}
								}
								v445 = any(&v440);
								if v445 {
									(((a1.wrapping_add(((v248.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v441)[last(&v440)] as u32));
									(((a1.wrapping_add(((v248.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v442)[last(&v440)] as u32));
									v699 = v248.wrapping_add(8u32);
									v700 = (words1(v443)[first(&v440) & 15] as u32);
									v701 = ie12364ec08dfd106(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v440, a1, v51, v699, v357, 0u32, v242, v700, 0u32, a2);
									v703 = ceq_r(v701, R([vdupq_n_u32(0); 1]));
									v704 = and_r(v440, v703);
									v705 = orr_r(v244, v704);
									v706 = bic_r(v440, v705);
									v707 = any(&v706);
									if v707 {
										'b100: {
											v710 = cne_r(v441, splat(0u32 as u32));
											v711 = v710;
											v712 = and_r(v706, v711);
											v713 = any(&v712);
											if v713 {
												v716 = v248.wrapping_add(72u32);
												v717 = (words1(v444)[first(&v712) & 15] as u32);
												v718 = ie12364ec08dfd106(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v712, a1, v51, v716, v359, 0u32, v242, v717, 0u32, a2);
												v720 = bsl_r(v712, ceq_r(v718, R([vdupq_n_u32(0); 1])), v710);
												v723 = v720;
												break 'b100;
											} else {
												v723 = v710;
												break 'b100;
											}
										}
										v724 = v723;
										v725 = and_r(v706, v724);
										v726 = orr_r(v705, v725);
										(v257, v258, v259, v260) = (v726, v243, v378, v379);
										break 'b49;
									} else {
										(v257, v258, v259, v260) = (v705, v243, v378, v379);
										break 'b49;
									}
								} else {
									(v257, v258, v259, v260) = (v244, v243, v378, v379);
									break 'b49;
								}
							} else {
								(v257, v258, v259, v260) = (v244, v243, v245, v246);
								break 'b49;
							}
						}
					}
					v261 = bic_r(v241, v257);
					v262 = any(&v261);
					if v262 {
						v728 = v242.wrapping_add(1u32);
						if v262 {
							if ((v728 < v60)) {
								(v241, v242, v243, v244, v245, v246) = (v261, v728, v258, v257, v259, v260);
								continue 'l18;
							} else {
								v251 = v257;
								break 'b19;
							}
						} else {
							v251 = v257;
							break 'b19;
						}
					} else {
						v251 = v257;
						break 'b19;
					}
				}
			} else {
				v251 = v18;
				break 'b19;
			}
		}
		v252 = bic_r(v9, v251);
		v253 = any(&v252);
		if v253 {
			if v253 {
				if v74 {
					(v738, v739, v740) = (v252, 0u32, v251);
					'l62: loop {
						'b86: {
							v742 = v151.wrapping_add(v739.wrapping_mul(200u32));
							v743 = v742.wrapping_add(8u32);
							v744 = (cx.fp as u64).wrapping_add(44544);
							if any(&v738) { core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104); }
							v746 = (cx.fp as u64).wrapping_add(44592);
							v747 = (((base_on(&v738, (v746 as u64)) as u64)) as *const u32).read_unaligned();
							v748 = 2u32.wrapping_mul(v739);
							v751 = v747.wrapping_add(v748.wrapping_add(0u32).wrapping_mul(128u32));
							v752 = (cx.fp as u64).wrapping_add(47104);
							ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v751);
							v754 = (cx.fp as u64).wrapping_add(55808);
							if any(&v738) { core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88); }
							v756 = (cx.fp as u64).wrapping_add(52224);
							if any(&v738) { core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88); }
							v758 = (cx.fp as u64).wrapping_add(55040);
							i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
							v760 = (cx.fp as u64).wrapping_add(62976);
							i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
							v762 = (cx.fp as u64).wrapping_add(79872);
							if any(&v738) { core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64); }
							v764 = (cx.fp as u64).wrapping_add(65024);
							if any(&v738) { core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64); }
							v766 = (cx.fp as u64).wrapping_add(45056);
							if any(&v738) { core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64); }
							v768 = (cx.fp as u64).wrapping_add(50176);
							if any(&v738) { core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64); }
							v770 = (cx.fp as u64).wrapping_add(13568);
							if any(&v738) { core::ptr::copy((v768 as u64) as *const u8, (v770 as u64) as *mut u8, 64); }
							v772 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v743, v770, 1u32, v739, 0u32, 0u32, a2);
							if ((!v772)) {
								v779 = orr_r(v740, v738);
								v783 = v779;
								break 'b86;
							} else {
								v781 = any(&v738);
								if v781 {
									v787 = v742.wrapping_add(72u32);
									core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
									v789 = (((v746 as u64)) as *const u32).read_unaligned();
									ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v789.wrapping_add(v748.wrapping_add(1u32).wrapping_mul(128u32)));
									core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
									core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
									i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
									i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
									core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
									core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
									core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
									core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
									v802 = (cx.fp as u64).wrapping_add(15616);
									core::ptr::copy((v768 as u64) as *const u8, (v802 as u64) as *mut u8, 64);
									v804 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v787, v802, 1u32, v739, 1u32, 0u32, a2);
									if ((!v804)) {
										v808 = orr_r(v740, v738);
										v783 = v808;
										break 'b86;
									} else {
										if v781 {
											v811 = v742.wrapping_add(136u32);
											v813 = v60.wrapping_add(v66).wrapping_add(v739);
											core::ptr::copy((v51 as u64) as *const u8, (v744 as u64) as *mut u8, 104);
											v815 = (cx.fp as u64).wrapping_add(44584);
											v816 = (((v815 as u64)) as *const u32).read_unaligned();
											v817 = (cx.fp as u64).wrapping_add(44640);
											v818 = (((v817 as u64)) as *const u32).read_unaligned();
											ifc3825db89f2bbba(Cx { fp: cx.fp.wrapping_add(52224), ..cx }, v738, v52, v816.wrapping_add(v813.wrapping_mul(v818).wrapping_add(0u32).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(128u32)));
											core::ptr::copy((v754 as u64) as *const u8, (v752 as u64) as *mut u8, 88);
											core::ptr::copy((v752 as u64) as *const u8, (v756 as u64) as *mut u8, 88);
											i177b605c67facb72(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v756, 4294967295u32, v758);
											i41ea01b70fc0a1e1(Cx { fp: cx.fp.wrapping_add(67072), ..cx }, v738, v758);
											core::ptr::copy((v762 as u64) as *const u8, (v760 as u64) as *mut u8, 64);
											core::ptr::copy((v760 as u64) as *const u8, (v764 as u64) as *mut u8, 64);
											core::ptr::copy((v764 as u64) as *const u8, (v766 as u64) as *mut u8, 64);
											core::ptr::copy((v766 as u64) as *const u8, (v768 as u64) as *mut u8, 64);
											v834 = (cx.fp as u64).wrapping_add(17664);
											core::ptr::copy((v768 as u64) as *const u8, (v834 as u64) as *mut u8, 64);
											v836 = i5f69ed86bfb6224d(Cx { fp: cx.fp.wrapping_add(44544), ..cx }, v738, a1, v51, v811, v834, 0u32, v813, 0u32, 0u32, a2);
											if ((!v836)) {
												v840 = orr_r(v740, v738);
												v783 = v840;
												break 'b86;
											} else {
												v783 = v740;
												break 'b86;
											}
										} else {
											v783 = v740;
											break 'b86;
										}
									}
								} else {
									v783 = v740;
									break 'b86;
								}
							}
						}
						v784 = bic_r(v738, v783);
						v785 = any(&v784);
						if v785 {
							v843 = v739.wrapping_add(1u32);
							if v785 {
								if ((v843 < v56)) {
									(v738, v739, v740) = (v784, v843, v783);
									continue 'l62;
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

/// `k0_atom`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f04e8e8a92d3b73(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: i64;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = icf71eb1f40564d61(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			i4c41c781cd7f270e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, splat64(v23 as u64), v24, v25, splat64(v26 as u64), a4, v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = i0aa61f8c1b21378c(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, eq64(a4, splat64(v31 as u64)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = id680bc8d7518201a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = ia4dfe38ec4c6be7a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `phase_encruns`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f45e57e0357ee3c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v1: R<1>;
	let mut v19: i64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: u64;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v89: R<1>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v171: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v186: R<1>;
	'b3: {
		v1 = k;
		v19 = 0i64;
		v20 = add64(a0, splat64(336u64 as u64));
		v21 = lda_u32(v20, v1);
		v23 = cgt_r(v21, splat(1u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v23);
		v26 = lda_u32(v20, v24);
		v27 = bsl_r(v25, splat(1u32 as u32), v26);
		v28 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v29 = bsl_r(v1, { let w0 = words1(a1); let w1 = words1(v27); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v30 = fla((cx.fp as u64).wrapping_add(12544), 32);
		v31 = add64(a0, splat64(248u64 as u64));
		v32 = add64(a0, splat64(316u64 as u64));
		v33 = lda_u32(v32, v1);
		v34 = add_r(v33, v28);
		v35 = fla((cx.fp as u64).wrapping_add(13568), 32);
		v36 = (l64(v31)[first(&v1) & 15] as u64);
		v38 = eq64(v31, splat64(v36 as u64));
		v39 = bic_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v31, v34, splat(0u32 as u32), splat(0u32 as u32));
			v43 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		} else {
			i7078fd65f5d1afa1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v36, v34, splat(0u32 as u32), 0u32);
			v47 = fla((cx.fp as u64).wrapping_add(22528), 32);
			cpyb((cx.fp as u64).wrapping_add(13568), (cx.fp as u64).wrapping_add(22528), &v1, 32);
			break 'b3;
		}
	}
	'b6: {
		cpyb((cx.fp as u64).wrapping_add(12544), (cx.fp as u64).wrapping_add(13568), &v1, 32);
		v52 = lda_u32(add64(a0, splat64(300u64 as u64)), v1);
		v53 = mul_r(splat(4u32 as u32), v28);
		v54 = add64(a0, splat64(312u64 as u64));
		v55 = lda_u32(v54, v1);
		v58 = add_r(v52, mul_r(v53, add_r(v55, splat(1u32 as u32))));
		v60 = lda_u32(add64(a0, splat64(304u64 as u64)), v1);
		v61 = mul_r(splat(8u32 as u32), v28);
		v62 = lda_u32(v54, v1);
		v64 = add_r(v60, mul_r(v61, v62));
		v66 = ceq_r(v29, splat(0u32 as u32));
		v67 = and_r(v1, v66);
		v68 = any(&v67);
		if v68 {
			v70 = lda_u64(v31, v67);
			v71 = lda_u64(v31, v67);
			v72 = lda_u32(v32, v67);
			v73 = add_r(v72, v28);
			v74 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v67, 104);
			v76 = fla((cx.fp as u64).wrapping_add(17448), 104);
			v77 = ld_u32(((cx.fp as u64).wrapping_add(17448)) as *const u8, iota(0), 104);
			v78 = fla((cx.fp as u64).wrapping_add(17504), 104);
			v79 = ld_u32(((cx.fp as u64).wrapping_add(17504)) as *const u8, iota(0), 104);
			v89 = lda_u32(add64(v71, cat_w(add_r(add_r(v77, mul_r(add_r(mul_r(add_r(mul_r(v73, v79), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v67);
			v93 = add64(v70, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v89)), R([vdupq_n_u32(0); 1])));
			v94 = lda_u32(v54, v67);
			sta_u32(v93, v67, v94);
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v98 = mul_r(v29, splat(128u32 as u32));
	v99 = lda_u32(v54, v1);
	v100 = add_r(v98, splat(128u32 as u32));
	v102 = clt_r(v99, v100);
	v103 = bic_r(v1, v102);
	v104 = bsl_r(v103, v100, v99);
	v106 = cge_r(v98, v104);
	v107 = and_r(v1, v106);
	v108 = bic_r(v1, v107);
	v109 = any(&v108);
	if v109 {
		'b11: {
			v111 = lda_u64(v31, v108);
			v112 = lda_u32(v32, v108);
			v113 = add_r(v112, v28);
			v114 = fla((cx.fp as u64).wrapping_add(17408), 104);
			cpy(at((cx.fp as u64).wrapping_add(17408), iota(0), 104), l64(v31), &v108, 104);
			v116 = fla((cx.fp as u64).wrapping_add(17444), 104);
			v117 = ld_u32(((cx.fp as u64).wrapping_add(17444)) as *const u8, iota(0), 104);
			v118 = fla((cx.fp as u64).wrapping_add(17496), 104);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(17496)) as *const u8, iota(0), 104);
			v129 = lda_u32(add64(v111, cat_w(add_r(add_r(v117, mul_r(add_r(mul_r(add_r(mul_r(v113, v119), v29), splat(6u32 as u32)), splat(0u32 as u32)), splat(64u32 as u32))), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v108);
			v131 = cgt_r(v98, splat(0u32 as u32));
			v132 = and_r(v108, v131);
			v133 = bic_r(v108, v131);
			v134 = any(&v132);
			if v134 {
				v138 = i4b553d0be20a0ff5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v132, a0, v30, sub_r(v98, splat(1u32 as u32)));
				v141 = v138;
				break 'b11;
			} else {
				v141 = splat64(v19 as u64);
				break 'b11;
			}
		}
		v142 = bsl_w(v133, splat64((0i64 as i64) as u64), v141);
		(v144, v145, v146, v147) = (v108, v98, v142, v129);
		'l12: loop {
			v148 = any(&v144);
			if v148 {
				v151 = clt_r(v145, v104);
				v152 = and_r(v144, v151);
				v153 = any(&v152);
				if v153 {
					'b19: {
						v156 = i4b553d0be20a0ff5(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v152, a0, v30, v145);
						v157 = ceq_r(v145, splat(0u32 as u32));
						v160 = orr_r(v157, ne64(v156, v146));
						v161 = and_r(v152, v160);
						v162 = any(&v161);
						if v162 {
							v165 = lda_u64(v31, v161);
							sta_u32(add64(v165, cat_w(add_r(v58, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v145);
							v171 = lda_u64(v31, v161);
							sta_u64(add64(v171, cat_w(add_r(v64, mul_r(splat(8u32 as u32), v147)), R([vdupq_n_u32(0); 1]))), v161, v156);
							v178 = bsl_r(v161, add_r(v147, splat(1u32 as u32)), v147);
							v181 = v178;
							break 'b19;
						} else {
							v181 = v147;
							break 'b19;
						}
					}
					v182 = bsl_w(v152, v156, v146);
					v183 = bic_r(v152, v107);
					v184 = any(&v183);
					if v184 {
						v186 = add_r(v145, splat(1u32 as u32));
						(v144, v145, v146, v147) = (v183, v186, v182, v181);
						continue 'l12;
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
}

/// `po_key`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3f68a1ab6d61cd8d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: i64;
	let mut v19: i64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v19 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v21 = clt_r(a2, splat(64u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			v26 = v15.wrapping_add(1704u32);
			v28 = add_r(splat(v26 as u32), mul_r(splat(4u32 as u32), a2));
			v31 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v22, v28), 1);
			v34 = v31;
			break 'b3;
		} else {
			v34 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v35 = any(&v23);
		if v35 {
			v37 = i0adc65e126c02162(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v23, a0, splat64(v17 as u64), splat64(v19 as u64), a2);
			v38 = bsl_r(v23, v37, v34);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v34;
			break 'b6;
		}
	}
	return v41;
}

/// `consolidate_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i3fbbbc1de3e284f0(cx: Cx) {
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
	id16d67732a865150(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

