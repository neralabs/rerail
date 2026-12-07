//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e9dd51b94a69943(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v10: R<1>;
	let mut v41: R<1>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<2>;
	let mut v71: u64;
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
	let mut v107: R<1>;
	let mut v112: u32;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: bool;
	let mut v143: u32;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v155: u32;
	let mut v149: bool;
	let mut v151: R<1>;
	let mut v161: u32;
	let mut v163: u32;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v236: bool;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v166: u32;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v460: u64;
	let mut v461: u64;
	let mut v167: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v244: R<1>;
	let mut v245: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v318: R<2>;
	let mut v199: u32;
	let mut v272: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v283: u32;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<1>;
	let mut v332: bool;
	let mut v452: u32;
	let mut v210: u32;
	let mut v284: bool;
	let mut v308: u32;
	let mut v338: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v223: u32;
	let mut v290: R<1>;
	let mut v288: R<1>;
	let mut v348: u32;
	let mut v349: R<1>;
	let mut v350: R<2>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v302: R<1>;
	let mut v300: R<1>;
	let mut v365: R<1>;
	let mut v366: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v306: R<1>;
	let mut v354: u32;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v357: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v444: u32;
	let mut v373: u32;
	let mut v379: u32;
	let mut v380: bool;
	let mut v381: bool;
	let mut v384: R<1>;
	let mut v385: R<2>;
	let mut v391: R<1>;
	let mut v389: R<1>;
	let mut v392: bool;
	let mut v436: u32;
	let mut v395: R<1>;
	let mut v400: R<1>;
	let mut v398: i32;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v432: R<1>;
	let mut v434: R<2>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(41472);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(24576), v10, v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v10) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v10, a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v10, v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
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
			v112 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v114 = cge_r(v107, splat(v112 as u32));
			v115 = and_r(v10, v114);
			v116 = bic_r(v10, v115);
			v117 = any(&v116);
			if v117 {
				v120 = cne_r(v107, splat(0u32 as u32));
				v121 = and_r(v116, v120);
				v122 = orr_r(v115, v121);
				v123 = bic_r(v116, v122);
				v124 = any(&v123);
				if v124 {
					'b16: {
						v128 = (((v81.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v129 = i3da52405010071fc(cx, fp.wrapping_add(24576), v123, v66, v128);
						v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = i3da52405010071fc(cx, fp.wrapping_add(24576), v123, v66, v131);
						v134 = (((v84.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v84.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v138 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v139 = (v136 == 4u32);
						if v139 {
							'b17: {
								v143 = (((v132.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v143 == 0u32)) {
									break 'b17;
								} else {
									v155 = (((v132.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v155 != 0u32)) {
										break 'b17;
									} else {
										if v124 {
											v161 = (((v132.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v163 = (((v132.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v124 {
												if ((0u32 < v138)) {
													v166 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v167 = 8u32.wrapping_mul(v166);
																v172 = v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(5u32))) as u64)));
																v173 = (((v172 as u64)) as *const u32).read_unaligned();
																v179 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v180 = (v179 != 0u32);
																if ((v161 == 1u32)) {
																	if ((v173 == 1u32)) {
																		v199 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v199 == v163)) {
																			'b75: {
																				if ((!v180)) {
																					v210 = 5u32;
																					break 'b75;
																				} else {
																					if ((4294967295u32.wrapping_sub(v179) <= v163)) {
																						v210 = 2u32;
																						break 'b75;
																					} else {
																						v210 = 7u32;
																						break 'b75;
																					}
																				}
																			}
																			(((v172 as u64)) as *mut u32).write_unaligned(v210);
																			break 'b67;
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
															if ((v161 == 2u32)) {
																if ((v173 == 3u32)) {
																	if v180 {
																		(((v172 as u64)) as *mut u32).write_unaligned(6u32);
																		break 'b67;
																	} else {
																		break 'b67;
																	}
																} else {
																	break 'b67;
																}
															} else {
																break 'b67;
															}
														}
														if v124 {
															v223 = v166.wrapping_add(1u32);
															if v124 {
																if ((v223 < v138)) {
																	v166 = v223;
																	continue 'l36;
																} else {
																	(v147, v148) = (v123, v122);
																	break 'b16;
																}
															} else {
																(v147, v148) = (v123, v122);
																break 'b16;
															}
														} else {
															(v147, v148) = (v123, v122);
															break 'b16;
														}
													}
												} else {
													(v147, v148) = (v123, v122);
													break 'b16;
												}
											} else {
												(v147, v148) = (v123, v122);
												break 'b16;
											}
										} else {
											(v147, v148) = (v123, v122);
											break 'b16;
										}
									}
								}
							}
							v151 = orr_r(v122, v123);
							(v147, v148) = (v41, v151);
							break 'b16;
						} else {
							(v147, v148) = (v123, v122);
							break 'b16;
						}
					}
					v149 = any(&v147);
					if v149 {
						'b29: {
							if v149 {
								(v233, v234, v235) = (v147, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v236 = any(&v233);
										if v236 {
											if ((0u32 < v138)) {
												(v244, v245, v246, v247) = (v233, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b59: {
														v248 = ia570fbb5e7cd6f21(cx, fp.wrapping_add(24576), v244, splat64(v129 as u64), v132, splat(v245 as u32), v134, v136);
														v250 = cne_r(v248, splat(v234 as u32));
														v251 = and_r(v244, v250);
														v252 = bic_r(v244, v251);
														v253 = bic_r(v252, v148);
														v254 = any(&v253);
														if v254 {
															'b68: {
																v272 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v245).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v272 != 6u32)) {
																	v283 = 1u32;
																	break 'b68;
																} else {
																	v283 = 0u32;
																	break 'b68;
																}
															}
															'b92: {
																v284 = (v272 == 6u32);
																if v284 {
																	v290 = splat(if v284 { u32::MAX } else { 0 });
																	break 'b92;
																} else {
																	v288 = bsl_r(v253, splat(if ((v272 == 7u32)) { u32::MAX } else { 0 }), splat(if v284 { u32::MAX } else { 0 }));
																	v290 = v288;
																	break 'b92;
																}
															}
															'b102: {
																v291 = v290;
																v292 = bic_r(v253, v291);
																v296 = bsl_r(v253, add_r(v246, add_r(splat(v283 as u32), bsl_r(v292, splat(0u32 as u32), splat(1u32 as u32)))), v246);
																if v284 {
																	v302 = splat(if v284 { u32::MAX } else { 0 });
																	break 'b102;
																} else {
																	v300 = bsl_r(v253, splat(if ((v272 == 7u32)) { u32::MAX } else { 0 }), splat(if v284 { u32::MAX } else { 0 }));
																	v302 = v300;
																	break 'b102;
																}
															}
															v303 = v302;
															v304 = and_r(v253, v303);
															v306 = bsl_r(v304, add_r(v247, splat(1u32 as u32)), v247);
															(v276, v277) = (v296, v306);
															break 'b59;
														} else {
															(v276, v277) = (v246, v247);
															break 'b59;
														}
													}
													v278 = bic_r(v244, v148);
													v279 = any(&v278);
													if v279 {
														v308 = v245.wrapping_add(1u32);
														if v279 {
															if ((v308 < v138)) {
																(v244, v245, v246, v247) = (v278, v308, v276, v277);
																continue 'l42;
															} else {
																(v256, v257) = (v277, v276);
																break 'b39;
															}
														} else {
															(v256, v257) = (v277, v276);
															break 'b39;
														}
													} else {
														(v256, v257) = (v277, v276);
														break 'b39;
													}
												}
											} else {
												(v256, v257) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v256, v257) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v258 = bic_r(v233, v148);
										v259 = any(&v258);
										if v259 {
											'b60: {
												if v139 {
													(((v132.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v234)) as u64))) as u64)) as *mut u32).write_unaligned((words1(v256)[last(&v258)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v328 = ceq_r(v257, splat(0u32 as u32));
											v329 = and_r(v258, v328);
											v330 = bic_r(v258, v329);
											v331 = bic_r(v330, v148);
											v332 = any(&v331);
											if v332 {
												v338 = (((v81.wrapping_add((((2u32.wrapping_add(v234) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v339 = i3da52405010071fc(cx, fp.wrapping_add(24576), v331, v66, v338);
												v340 = (words1(v257)[first(&v331) & 7] as u32);
												v341 = i69b4bda7d3551058(cx, fp.wrapping_add(24576), v331, v339, v340);
												v343 = ceq_r(v341, splat(4294967295u32 as u32));
												v344 = bic_r(v331, v343);
												v345 = bsl_r(v344, v341, splat(268435455u32 as u32));
												if v332 {
													(v348, v349, v350) = (0u32, v345, v235);
													'l95: loop {
														'b105: {
															if v332 {
																if ((0u32 < v138)) {
																	(v354, v355, v356) = (0u32, v349, v350);
																	'l106: loop {
																		'b115: {
																			v357 = ia570fbb5e7cd6f21(cx, fp.wrapping_add(24576), v331, splat64(v129 as u64), v132, splat(v354 as u32), v134, v136);
																			v359 = cne_r(v357, splat(v234 as u32));
																			v360 = and_r(v331, v359);
																			v361 = bic_r(v331, v360);
																			v362 = bic_r(v361, v148);
																			v363 = any(&v362);
																			if v363 {
																				'b118: {
																					v373 = 8u32.wrapping_mul(v354);
																					v379 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v373.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																					v380 = (v379 != 6u32);
																					v381 = (v379 == 6u32);
																					if v381 {
																						v391 = splat(if v381 { u32::MAX } else { 0 });
																						break 'b118;
																					} else {
																						v389 = bsl_r(v362, splat(if ((v379 == 7u32)) { u32::MAX } else { 0 }), splat(if v381 { u32::MAX } else { 0 }));
																						v391 = v389;
																						break 'b118;
																					}
																				}
																				'b125: {
																					v392 = (v348 != 0u32);
																					if v392 {
																						v395 = and_r(ceq_r(v391, R([vdupq_n_u32(0); 1])), splat(1));
																						v400 = v395;
																						break 'b125;
																					} else {
																						v398 = (((!v380)) as i32);
																						v400 = splat(v398 as u32);
																						break 'b125;
																					}
																				}
																				v402 = cne_r(v400, R([vdupq_n_u32(0); 1]));
																				v403 = and_r(v362, v402);
																				v404 = orr_r(v360, v403);
																				v405 = bic_r(v362, v404);
																				v406 = bic_r(v405, v148);
																				v407 = any(&v406);
																				if v407 {
																					'b135: {
																						'b134: {
																							if v392 {
																								if v380 {
																									(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v373.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v406)] as u32));
																									break 'b135;
																								} else {
																									break 'b134;
																								}
																							} else {
																								break 'b134;
																							}
																						}
																						(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v373.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v406)] as u32));
																						break 'b135;
																					}
																					v429 = cne_r(v355, splat(268435455u32 as u32));
																					v430 = and_r(v406, v429);
																					v432 = bsl_r(v430, add_r(v355, splat(1u32 as u32)), v355);
																					v434 = bsl_w(v430, add64(v356, splat64(1u64 as u64)), v356);
																					(v384, v385) = (v432, v434);
																					break 'b115;
																				} else {
																					(v384, v385) = (v355, v356);
																					break 'b115;
																				}
																			} else {
																				(v384, v385) = (v355, v356);
																				break 'b115;
																			}
																		}
																		if v332 {
																			v436 = v354.wrapping_add(1u32);
																			if v332 {
																				if ((v436 < v138)) {
																					(v354, v355, v356) = (v436, v384, v385);
																					continue 'l106;
																				} else {
																					(v365, v366) = (v384, v385);
																					break 'b105;
																				}
																			} else {
																				(v365, v366) = (v384, v385);
																				break 'b105;
																			}
																		} else {
																			(v365, v366) = (v384, v385);
																			break 'b105;
																		}
																	}
																} else {
																	(v365, v366) = (v349, v350);
																	break 'b105;
																}
															} else {
																(v365, v366) = (v349, v350);
																break 'b105;
															}
														}
														if v332 {
															v444 = v348.wrapping_add(1u32);
															if v332 {
																if ((v444 < 2u32)) {
																	(v348, v349, v350) = (v444, v365, v366);
																	continue 'l95;
																} else {
																	v318 = v366;
																	break 'b52;
																}
															} else {
																v318 = v366;
																break 'b52;
															}
														} else {
															v318 = v366;
															break 'b52;
														}
													}
												} else {
													v318 = v235;
													break 'b52;
												}
											} else {
												v318 = v235;
												break 'b52;
											}
										} else {
											v318 = v235;
											break 'b52;
										}
									}
									if v259 {
										v452 = v234.wrapping_add(1u32);
										if v259 {
											if ((v452 < 8u32)) {
												(v233, v234, v235) = (v258, v452, v318);
												continue 'l28;
											} else {
												v238 = v318;
												break 'b29;
											}
										} else {
											v238 = v318;
											break 'b29;
										}
									} else {
										v238 = v318;
										break 'b29;
									}
								}
							} else {
								v238 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v239 = bic_r(v147, v148);
						v240 = any(&v239);
						if v240 {
							v460 = v132.wrapping_add(344u64);
							v461 = (((v460 as u64)) as *const u64).read_unaligned();
							(((v460 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v461 as u64), v238))[last(&v239)] as u64));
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

/// `wv_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eab547e5be1183e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v45: R<1>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: R<2>;
	let mut v60: R<1>;
	let mut v65: R<2>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1) & 7] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32_o(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 1]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v34);
					v46 = ifec11495d33606b2(cx, fp.wrapping_add(2048), v34, a0, a1, a2, a3, a4, v45);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 1]));
				v60 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = i2e4601f5b673d2cd(cx, fp.wrapping_add(0), v1, v13, v17, a2, v22, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `clif_rel_group`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ec3434578127ebd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64) -> u64 {
	let mut v3: R<1>;
	let mut v18: u32;
	let mut v19: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v71: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u64;
	let mut v69: u64;
	'b3: {
		v3 = k;
		v18 = (a3 as u32);
		v19 = a1.wrapping_add(112u32);
		v22 = (((a0.wrapping_add(((v19 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (((v22 as i32)) as u32);
		v26 = (v19 & ((18446744073709551608u64 as u32)));
		v28 = v26.wrapping_add(v24.wrapping_mul(8u32));
		v30 = v28.wrapping_add(a2.wrapping_mul(120u32));
		v34 = (((a0.wrapping_add(((v30.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((((((((v34 as u64)) == 0u64)) as i32)) != (0i64 as i32))) {
			v71 = 0u64;
			break 'b3;
		} else {
			v44 = (((a0.wrapping_add(((v30.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v45 = (v18 & v44);
			v46 = v30.wrapping_add(32u32);
			v49 = (((a0.wrapping_add(((v46 as u64))) as u64)) as *const u32).read_unaligned();
			v51 = (((v49 as i32)) as u32);
			v53 = (v46 & ((18446744073709551612u64 as u32)));
			v55 = v53.wrapping_add(v51.wrapping_mul(4u32));
			v57 = v55.wrapping_add(v45.wrapping_shl(2u32 as u32));
			v60 = (((a0.wrapping_add(((v57 as u64))) as u64)) as *const u32).read_unaligned();
			v64 = (((a0.wrapping_add(((v57.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v65 = v64.wrapping_sub(v60);
			v67 = ((v60 as u64)).wrapping_shl(32u64 as u32);
			v69 = (v67 | ((v65 as u64)));
			v71 = v69;
			break 'b3;
		}
	}
	return v71;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ec4b622743dff0e(cx: Cx) {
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
	i3f3246eb6c240394(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_map_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ecd5de2b3aeb24b(cx: Cx) {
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
	i2a284df51f2bf10d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `uglycl_gate_run_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ee5b7ffc0cce57a(cx: Cx) {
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
	i5cae32b94edba96d(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7efaf07023efb441(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = if2d1f810bfc8c832(cx, fp.wrapping_add(6144), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `docs_of_docs_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f06d439ff3b1533(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v14: R<1>;
	let mut v59: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v104: u64;
	let mut v109: u32;
	let mut v110: bool;
	let mut v124: R<1>;
	let mut v121: u32;
	let mut v122: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: u32;
	let mut v137: R<1>;
	let mut v133: u32;
	let mut v135: R<1>;
	let mut v141: u64;
	let mut v144: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v150: u32;
	let mut v152: u32;
	let mut v154: u32;
	let mut v138: R<1>;
	let mut v159: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v164: u32;
	let mut v165: R<1>;
	let mut v172: u32;
	let mut v173: R<1>;
	let mut v174: u32;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v185: u64;
	let mut v186: R<1>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v196: R<1>;
	let mut v407: u64;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v411: u64;
	let mut v412: u32;
	let mut v413: i64;
	let mut v417: i64;
	let mut v415: i64;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: u64;
	let mut v208: R<1>;
	let mut v419: u64;
	let mut v421: R<1>;
	let mut v424: u64;
	let mut v427: u64;
	let mut v224: u32;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: u64;
	let mut v213: u64;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: u32;
	let mut v225: R<2>;
	let mut v227: u64;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u64;
	let mut v237: u32;
	let mut v238: R<2>;
	let mut v301: u32;
	let mut v243: u32;
	let mut v251: u32;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v253: u64;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<1>;
	let mut v261: R<1>;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<2>;
	let mut v305: R<2>;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v310: R<1>;
	let mut v269: u32;
	let mut v277: u32;
	let mut v312: u32;
	let mut v313: u32;
	let mut v279: u64;
	let mut v280: R<2>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v287: R<1>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v318: R<1>;
	let mut v321: R<1>;
	let mut v323: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v331: R<1>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<1>;
	let mut v340: R<1>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<1>;
	let mut v349: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: R<1>;
	let mut v367: R<1>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<1>;
	let mut v376: R<1>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: R<1>;
	let mut v385: R<1>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v291: u32;
	let mut v394: R<2>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v399: u32;
	v14 = k;
	v59 = 0u32;
	v67 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v69 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3 as u64)) as *const u32).read_unaligned();
	v71 = (fp as u64).wrapping_add(8704);
	v72 = (fp as u64).wrapping_add(44544);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(27648), v14, v71.wrapping_sub(v72));
	v75 = fla((fp as u64).wrapping_add(8704), 176);
	v76 = (l64(v75)[first(&v14) & 7] as u64);
	core::ptr::copy((v76 as u64) as *const u8, (v71 as u64) as *mut u8, 176);
	v78 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v14, a29);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v14, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v67) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v69) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v98 = a29.wrapping_sub(v82);
			v100 = ceq_r(a30, splat(0u32 as u32));
			v101 = and_r(v14, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v104 = a27.wrapping_add(0u64);
					v109 = (((v96.wrapping_add((((0u32.wrapping_add(v70) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v110 = (v98 >= v109);
					if v110 {
						v124 = splat(if v110 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v121 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v122 = (v121 != 0u32);
							if v122 {
								v137 = splat(if v122 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v133 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v135 = bsl_r(v101, splat(if ((v133 != 0u32)) { u32::MAX } else { 0 }), splat(if v122 { u32::MAX } else { 0 }));
								v137 = v135;
								break 'b13;
							}
						}
						v138 = bsl_r(v101, v137, splat(if v110 { u32::MAX } else { 0 }));
						v124 = v138;
						break 'b8;
					}
				}
				v125 = v124;
				v126 = bic_r(v101, v125);
				v128 = (words1(bsl_r(v126, splat(0u32 as u32), splat(1u32 as u32)))[first(&v101) & 7] as u32);
				(((v104 as u64)) as *mut u32).write_unaligned(v128);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v115 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v116 = (v115 != 0u32);
		if v116 {
			return ;
		} else {
			'b16: {
				v141 = (fp as u64).wrapping_add(20992);
				core::ptr::copy((v89 as u64) as *const u8, (v141 as u64) as *mut u8, 24);
				v144 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v145 = i3da52405010071fc(cx, fp.wrapping_add(27648), v14, v71, v144);
				v147 = (((v86.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v148 = i3da52405010071fc(cx, fp.wrapping_add(27648), v14, v71, v147);
				v149 = (((v141 as u64)) as *const u64).read_unaligned();
				v150 = (v149 as u32);
				v152 = (((v145.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v154 = (((v145.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v152 < v154)) {
					v159 = v152;
					break 'b16;
				} else {
					v159 = v154;
					break 'b16;
				}
			}
			'b20: {
				if ((0u32 < v159)) {
					(v162, v163, v164, v165) = (0u32, 4294967295u32, 0u32, splat(0u32 as u32));
					'l19: loop {
						'b25: {
							v166 = add_r(splat(v162 as u32), a30);
							v167 = clt_r(v166, splat(v159 as u32));
							v168 = v167;
							v169 = and_r(v14, v168);
							v170 = any(&v169);
							if v170 {
								v185 = (((v145.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								v186 = mul_r(splat(4u32 as u32), v166);
								v191 = ld_u32((0u64.wrapping_add((v185 as u64)).wrapping_add((v145 as u64))) as *const u8, ix_on(v169, v186), 1);
								v193 = bsl_r(v169, R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v191.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v167);
								v196 = v193;
								break 'b25;
							} else {
								v196 = v167;
								break 'b25;
							}
						}
						'b33: {
							v197 = v196;
							v198 = and_r(v14, v197);
							v199 = any(&v198);
							if v199 {
								'b35: {
									v201 = (fp as u64).wrapping_add(21004);
									v202 = (((v201 as u64)) as *const u32).read_unaligned();
									v203 = fla((fp as u64).wrapping_add(24064), 12);
									v204 = (fp as u64).wrapping_add(27648);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v224 = 0u32;
										'l34: loop {
											v225 = fla((fp as u64).wrapping_add(34560), 32);
											v227 = ((v224 as u64)).wrapping_mul(8u64);
											v228 = add64(v225, splat64(v227 as u64));
											v230 = ie250cbed1a946b99(cx, fp.wrapping_add(36352), v198, v145, v166, v202.wrapping_add(v224));
											stj_u64(v198, v230, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v227 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v243 = v224.wrapping_add(1u32);
												if v199 {
													if ((v243 < 4u32)) {
														v224 = v243;
														continue 'l34;
													} else {
														break 'b35;
													}
												} else {
													break 'b35;
												}
											} else {
												break 'b35;
											}
										}
									} else {
										break 'b35;
									}
								}
								'b46: {
									v233 = fla((fp as u64).wrapping_add(34560), 32);
									v234 = ib1adca0378b9a875(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v203);
									v235 = bsl_r(v198, v234, splat(if false { u32::MAX } else { 0 }));
									v236 = (fp as u64).wrapping_add(21008);
									v237 = (((v236 as u64)) as *const u32).read_unaligned();
									v238 = fla((fp as u64).wrapping_add(24576), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v251 = 0u32;
										'l45: loop {
											v253 = ((v251 as u64)).wrapping_mul(8u64);
											v254 = add64(v233, splat64(v253 as u64));
											v256 = ie250cbed1a946b99(cx, fp.wrapping_add(36352), v198, v145, v166, v237.wrapping_add(v251));
											stj_u64(v198, v256, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v253 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v269 = v251.wrapping_add(1u32);
												if v199 {
													if ((v269 < 4u32)) {
														v251 = v269;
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
								'b59: {
									v259 = ib1adca0378b9a875(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v238);
									v261 = bsl_r(v198, and_r(v259, v235), splat(if false { u32::MAX } else { 0 }));
									v262 = (fp as u64).wrapping_add(21012);
									v263 = (((v262 as u64)) as *const u32).read_unaligned();
									v264 = fla((fp as u64).wrapping_add(25088), 12);
									core::ptr::copy((v71 as u64) as *const u8, (v204 as u64) as *mut u8, 176);
									if v199 {
										v277 = 0u32;
										'l58: loop {
											v279 = ((v277 as u64)).wrapping_mul(8u64);
											v280 = add64(v233, splat64(v279 as u64));
											v282 = ie250cbed1a946b99(cx, fp.wrapping_add(36352), v198, v145, v166, v263.wrapping_add(v277));
											stj_u64(v198, v282, |j| (((fp as u64).wrapping_add(34560).wrapping_add((v279 as u64))).wrapping_add(j as u64 * 32)) as *mut u8);
											if v199 {
												v291 = v277.wrapping_add(1u32);
												if v199 {
													if ((v291 < 4u32)) {
														v277 = v291;
														continue 'l58;
													} else {
														break 'b59;
													}
												} else {
													break 'b59;
												}
											} else {
												break 'b59;
											}
										}
									} else {
										break 'b59;
									}
								}
								v285 = ib1adca0378b9a875(cx, fp.wrapping_add(36352), v198, splat64(v204 as u64), splat(v150 as u32), v233, v264);
								v287 = bsl_r(v198, and_r(v285, v261), splat(if false { u32::MAX } else { 0 }));
								v208 = v287;
								break 'b33;
							} else {
								v208 = splat(if false { u32::MAX } else { 0 });
								break 'b33;
							}
						}
						'b42: {
							v209 = v208;
							v210 = bic_r(v14, v209);
							v211 = bsl_r(v210, splat(0u32 as u32), splat(1u32 as u32));
							v212 = (fp as u64).wrapping_add(26112);
							v213 = (fp as u64).wrapping_add(30720);
							icabe9f72f5ce9c33(cx, fp.wrapping_add(27648), v14, v211, a30, a31, a27, v212.wrapping_sub(v213));
							v218 = and_r(v196, ceq_r(v208, R([vdupq_n_u32(0); 1])));
							v219 = bic_r(v14, v218);
							v221 = i943a3875a0a760bb(cx, fp.wrapping_add(27648), v14, bsl_r(v219, splat(4294967295u32 as u32), v166), a30, a31, a27);
							if ((v221 < v163)) {
								v301 = v221;
								break 'b42;
							} else {
								v301 = v163;
								break 'b42;
							}
						}
						'b55: {
							v302 = and_r(v14, v209);
							v303 = any(&v302);
							if v303 {
								v305 = fla((fp as u64).wrapping_add(25096), 12);
								v306 = ld_u32(((fp as u64).wrapping_add(25096)) as *const u8, iota(0), 12);
								v307 = R([{ let r = 0usize; vshlq_u32(v306.0[r], vdupq_n_s32(-3)) }]);
								v310 = v307;
								break 'b55;
							} else {
								v310 = splat(v59 as u32);
								break 'b55;
							}
						}
						'b66: {
							v312 = i8e40625a592b06d0(cx, fp.wrapping_add(27648), v14, bsl_r(v210, splat(0u32 as u32), v310), a30, a31, a27);
							v313 = v164.wrapping_add(v312);
							if v303 {
								v315 = fla((fp as u64).wrapping_add(26112), 8);
								v316 = ld_u32(((fp as u64).wrapping_add(26112)) as *const u8, iota(0), 8);
								v318 = mul_r(splat(8u32 as u32), add_r(v165, v316));
								v321 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(0u32 as u32))));
								v323 = add64(splat64(v148 as u64), cat_w(v321, R([vdupq_n_u32(0); 1])));
								v324 = (fp as u64).wrapping_add(21000);
								v325 = (((v324 as u64)) as *const u32).read_unaligned();
								v326 = ie250cbed1a946b99(cx, fp.wrapping_add(27648), v302, v145, v166, v325);
								{ let i = words1(v321); stj_u64(v302, v326, |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v331 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(1u32 as u32))));
								v333 = add64(splat64(v148 as u64), cat_w(v331, R([vdupq_n_u32(0); 1])));
								v334 = fla((fp as u64).wrapping_add(24064), 12);
								v335 = ld_u32(((fp as u64).wrapping_add(24064)) as *const u8, iota(0), 12);
								{ let i = words1(v331); stj_u64(v302, cat_w(v335, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v340 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(2u32 as u32))));
								v342 = add64(splat64(v148 as u64), cat_w(v340, R([vdupq_n_u32(0); 1])));
								v343 = fla((fp as u64).wrapping_add(24576), 12);
								v344 = ld_u32(((fp as u64).wrapping_add(24576)) as *const u8, iota(0), 12);
								{ let i = words1(v340); stj_u64(v302, cat_w(v344, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v349 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(3u32 as u32))));
								v351 = add64(splat64(v148 as u64), cat_w(v349, R([vdupq_n_u32(0); 1])));
								v352 = fla((fp as u64).wrapping_add(25088), 12);
								v353 = ld_u32(((fp as u64).wrapping_add(25088)) as *const u8, iota(0), 12);
								{ let i = words1(v349); stj_u64(v302, cat_w(v353, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v358 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(4u32 as u32))));
								v360 = add64(splat64(v148 as u64), cat_w(v358, R([vdupq_n_u32(0); 1])));
								v361 = fla((fp as u64).wrapping_add(24068), 12);
								v362 = ld_u32(((fp as u64).wrapping_add(24068)) as *const u8, iota(0), 12);
								{ let i = words1(v358); stj_u64(v302, cat_w(v362, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v367 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(5u32 as u32))));
								v369 = add64(splat64(v148 as u64), cat_w(v367, R([vdupq_n_u32(0); 1])));
								v370 = fla((fp as u64).wrapping_add(24072), 12);
								v371 = ld_u32(((fp as u64).wrapping_add(24072)) as *const u8, iota(0), 12);
								{ let i = words1(v367); stj_u64(v302, cat_w(v371, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v376 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(6u32 as u32))));
								v378 = add64(splat64(v148 as u64), cat_w(v376, R([vdupq_n_u32(0); 1])));
								v379 = fla((fp as u64).wrapping_add(24580), 12);
								v380 = ld_u32(((fp as u64).wrapping_add(24580)) as *const u8, iota(0), 12);
								{ let i = words1(v376); stj_u64(v302, cat_w(v380, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v385 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(v318, splat(7u32 as u32))));
								v387 = add64(splat64(v148 as u64), cat_w(v385, R([vdupq_n_u32(0); 1])));
								v388 = fla((fp as u64).wrapping_add(24584), 12);
								v389 = ld_u32(((fp as u64).wrapping_add(24584)) as *const u8, iota(0), 12);
								{ let i = words1(v385); stj_u64(v302, cat_w(v389, R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b66;
							} else {
								break 'b66;
							}
						}
						v394 = fla((fp as u64).wrapping_add(26116), 8);
						v395 = ld_u32(((fp as u64).wrapping_add(26116)) as *const u8, iota(0), 8);
						v396 = add_r(v165, v395);
						v397 = any(&v14);
						if v397 {
							v399 = v162.wrapping_add(a31);
							if v397 {
								if ((v399 < v159)) {
									(v162, v163, v164, v165) = (v399, v301, v313, v396);
									continue 'l19;
								} else {
									(v172, v173, v174) = (v301, v396, v313);
									break 'b20;
								}
							} else {
								(v172, v173, v174) = (v301, v396, v313);
								break 'b20;
							}
						} else {
							(v172, v173, v174) = (v301, v396, v313);
							break 'b20;
						}
					}
				} else {
					(v172, v173, v174) = (4294967295u32, splat(0u32 as u32), 0u32);
					break 'b20;
				}
			}
			v177 = cne_r(a30, splat(0u32 as u32));
			v178 = and_r(v14, v177);
			v179 = bic_r(v14, v178);
			v180 = any(&v179);
			if v180 {
				'b30: {
					v407 = v148.wrapping_add(336u64);
					if ((v172 != 4294967295u32)) {
						v411 = (fp as u64).wrapping_add(21000);
						v412 = (((v411 as u64)) as *const u32).read_unaligned();
						v413 = i5d4f6c3549a7980e(cx, fp.wrapping_add(27648), v179, v145, v172, v412);
						v417 = v413;
						break 'b30;
					} else {
						v415 = (9223372036854775808u64 as i64);
						v417 = v415;
						break 'b30;
					}
				}
				(((v407 as u64)) as *mut i64).write_unaligned(v417);
				v419 = v148.wrapping_add(320u64);
				v421 = add_r(splat(32u32 as u32), mul_r(splat(64u32 as u32), v173));
				(((v419 as u64)) as *mut u64).write_unaligned((l64(cat_w(v421, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v424 = v148.wrapping_add(328u64);
				(((v424 as u64)) as *mut u64).write_unaligned((l64(cat_w(v173, R([vdupq_n_u32(0); 1])))[last(&v179)] as u64));
				v427 = v148.wrapping_add(344u64);
				(((v427 as u64)) as *mut u64).write_unaligned(((v174 as u64)));
				(((v97.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v179)] as u32));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `text_utf8`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f194811dedf43b7(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u64) -> u32 {
	let mut v6: R<1>;
	let mut v26: u32;
	let mut v29: u32;
	let mut v39: u32;
	let mut v44: u32;
	let mut v52: u32;
	let mut v57: u32;
	let mut v62: u32;
	'b3: {
		v6 = k;
		if ((a0 < 128u32)) {
			(((a1 as u64)) as *mut u32).write_unaligned(a0);
			v26 = 1u32;
			break 'b3;
		} else {
			if ((a0 < 2048u32)) {
				v29 = (192u32 | a0.wrapping_shr(6u32 as u32));
				(((a1 as u64)) as *mut u32).write_unaligned(((v29 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(8u32 as u32)))));
				v26 = 2u32;
				break 'b3;
			} else {
				if ((a0 < 65536u32)) {
					v39 = (224u32 | a0.wrapping_shr(12u32 as u32));
					v44 = (v39 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v44 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(16u32 as u32)))));
					v26 = 3u32;
					break 'b3;
				} else {
					v52 = (240u32 | a0.wrapping_shr(18u32 as u32));
					v57 = (v52 | (((128u32 | ((a0.wrapping_shr(12u32 as u32) & 63u32)))).wrapping_shl(8u32 as u32)));
					v62 = (v57 | (((128u32 | ((a0.wrapping_shr(6u32 as u32) & 63u32)))).wrapping_shl(16u32 as u32)));
					(((a1 as u64)) as *mut u32).write_unaligned(((v62 | (((128u32 | ((a0 & 63u32)))).wrapping_shl(24u32 as u32)))));
					v26 = 4u32;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `probe_may`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f33381453c12f72(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v42: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v56: u32;
	let mut v60: R<1>;
	let mut v65: R<2>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: u32;
	let mut v83: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v84: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v86: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v111: u64;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v121: u32;
	let mut v124: R<2>;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v152: R<2>;
	let mut v139: R<2>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v153: bool;
	let mut v140: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v179: u32;
	let mut v161: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v155: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v156: R<1>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v176: u32;
	'b4: {
		v8 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = (l64(a0)[first(&v8) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v8, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i1a9b9e697edaab4d(cx, fp.wrapping_add(4096), v8, a0, a1);
			v30 = add64(v29, splat64(432u64 as u64));
			v32 = lda_u32(add64(v30, splat64(24u64 as u64)), v8);
			(v38, v39, v40, v41) = (v8, 0u32, v11, splat(if v22 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v42 = any(&v38);
					if v42 {
						v50 = clt_r(splat(v39 as u32), v32);
						v51 = and_r(v38, v50);
						v52 = any(&v51);
						if v52 {
							v56 = 64u32.wrapping_add(v39.wrapping_mul(16u32));
							v60 = lda_u32(add64(v30, splat64(((v56.wrapping_add(4u32) as u64)) as u64)), v51);
							v65 = lda_u64(add64(v29, splat64(((400u32.wrapping_add(8u32.wrapping_mul(v39)) as u64)) as u64)), v51);
							v68 = lda_u32(add64(v30, splat64(((v56 as u64)) as u64)), v51);
							v70 = cne_r(and_r(v68, splat(16u32 as u32)), splat(0u32 as u32));
							v71 = v70;
							v72 = and_r(v51, v71);
							v73 = add64(a0, splat64(304u64 as u64));
							v74 = lda_u32(v73, v72);
							v76 = and_r(v70, ceq_r(v60, v74));
							v78 = and_r(v76, ne64(v65, splat64(0u64 as u64)));
							(v81, v82, v83) = (v51, 0u32, v78);
							'l10: loop {
								'b15: {
									v84 = any(&v81);
									if v84 {
										v97 = and_r(clt_r(splat(v82 as u32), v60), v83);
										v98 = and_r(v81, v97);
										v99 = any(&v98);
										if v99 {
											v106 = lda_u8(add64(v30, splat64(((v56.wrapping_add(8u32).wrapping_add(v82) as u64)) as u64)), v98);
											v107 = v106;
											v109 = lda_u64(add64(a0, splat64(280u64 as u64)), v98);
											v111 = (4u32.wrapping_mul(v82) as u64);
											v116 = bsl_r(v98, ceq_r(v107, and_r((lo::<1, 2>(shr64(v109, (v111 as u32) % 64))), splat(15u32 as u32))), v83);
											v117 = bic_r(v98, v40);
											v118 = any(&v117);
											if v118 {
												v121 = v82.wrapping_add(1u32);
												(v81, v82, v83) = (v117, v121, v116);
												continue 'l10;
											} else {
												v86 = v116;
												break 'b15;
											}
										} else {
											v86 = v83;
											break 'b15;
										}
									} else {
										v86 = v83;
										break 'b15;
									}
								}
								'b22: {
									v87 = bic_r(v51, v40);
									v89 = ceq_r(v86, R([vdupq_n_u32(0); 1]));
									v90 = and_r(v87, v89);
									v91 = bic_r(v87, v90);
									v92 = bic_r(v91, v40);
									v93 = any(&v92);
									if v93 {
										'b24: {
											v124 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(4096), v92, a0, 0u32);
											v125 = lda_u32(v73, v92);
											v127 = cgt_r(v125, splat(1u32 as u32));
											v128 = and_r(v92, v127);
											v129 = any(&v128);
											if v129 {
												(v150, v151, v152) = (v128, 0u32, splat64(2611923443488327891u64 as u64));
												'l23: loop {
													'b31: {
														v153 = any(&v150);
														if v153 {
															v161 = lda_u32(v73, v150);
															v163 = clt_r(splat(v151 as u32), v161);
															v164 = and_r(v150, v163);
															v165 = any(&v164);
															if v165 {
																v168 = i0b2e166ac0d3bcb9(cx, fp.wrapping_add(4096), v164, a0, v151);
																v170 = i6d9471bc24792f2c(cx, fp.wrapping_add(4096), v164, 0u64, 0u32, v152, v168);
																v171 = bsl_w(v164, v170, v152);
																v172 = bic_r(v164, v40);
																v173 = any(&v172);
																if v173 {
																	v176 = v151.wrapping_add(1u32);
																	(v150, v151, v152) = (v172, v176, v171);
																	continue 'l23;
																} else {
																	v155 = v171;
																	break 'b31;
																}
															} else {
																v155 = v152;
																break 'b31;
															}
														} else {
															v155 = v152;
															break 'b31;
														}
													}
													v156 = bic_r(v128, v40);
													v157 = i86097075667e1903(cx, fp.wrapping_add(4096), v156, 0u64, 0u32, v155, 24301u64);
													v159 = bsl_w(v156, v157, v124);
													v139 = v159;
													break 'b24;
												}
											} else {
												v139 = v124;
												break 'b24;
											}
										}
										v140 = lo::<1, 2>(v65);
										v142 = i020a3a000bdafbcf(cx, fp.wrapping_add(4096), v92, 0u64, 0u32, v139);
										v143 = ia8fc585a9cc3e313(cx, fp.wrapping_add(4096), v92, v29, v140, v142);
										v145 = ceq_r(v143, splat(0u32 as u32));
										v146 = and_r(v92, v145);
										v147 = bsl_r(v146, splat(if false { u32::MAX } else { 0 }), v41);
										v148 = orr_r(v40, v146);
										(v132, v133) = (v148, v147);
										break 'b22;
									} else {
										(v132, v133) = (v40, v41);
										break 'b22;
									}
								}
								v134 = bic_r(v51, v132);
								v135 = any(&v134);
								if v135 {
									v179 = v39.wrapping_add(1u32);
									(v38, v39, v40, v41) = (v134, v179, v132, v133);
									continue 'l3;
								} else {
									(v44, v45) = (v132, v133);
									break 'b9;
								}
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
				v46 = bic_r(v8, v44);
				v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v45);
				v36 = v47;
				break 'b4;
			}
		} else {
			v34 = i0bb2d052e2b4b7cc(cx, fp.wrapping_add(0), v8, v23, a1);
			v36 = v34;
			break 'b4;
		}
	}
	return v36;
}

/// `replace_rows_replace_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f4d61ce4c56a9c0(cx: Cx) {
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
	i956f635bb985d85c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wave_head_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f7867ceed4efff5(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f8889c426d6278f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64, a4: u64) {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v48: bool;
	let mut v55: u32;
	let mut v57: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v79: R<1>;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v63: u32;
	let mut v66: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: R<1>;
	let mut v88: u32;
	v2 = k;
	v14 = R([vdupq_n_u32(0); 1]);
	v18 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v21 = (fp as u64).wrapping_add(7680);
	v22 = (fp as u64).wrapping_add(27648);
	v23 = v21.wrapping_sub(v22);
	i3d0d3ca31d59cedb(cx, fp.wrapping_add(18944), v2, a0, v18, v23);
	v25 = v21.wrapping_add(16u64);
	v26 = (((v25 as u64)) as *const u64).read_unaligned();
	v27 = v21.wrapping_add(44u64);
	v28 = (((v27 as u64)) as *const u32).read_unaligned();
	v29 = v21.wrapping_add(48u64);
	v30 = (((v29 as u64)) as *const u32).read_unaligned();
	v31 = v21.wrapping_add(52u64);
	v32 = (((v31 as u64)) as *const u32).read_unaligned();
	(v34, v35, v36, v37, v38, v39, v40) = (v30, v28, a1, 0u32, v26, v14, v32);
	'l1: loop {
		'b9: {
			'b4: {
				v41 = v34.wrapping_sub(v35);
				v42 = i6a55ed9f059009bf(cx, fp.wrapping_add(18944), v2, v21);
				v43 = v41.wrapping_add(v42);
				if ((v36 < v43)) {
					break 'b4;
				} else {
					if ((v37.wrapping_add(1u32) == v20)) {
						break 'b4;
					} else {
						v55 = v36.wrapping_sub(v43);
						i3d0d3ca31d59cedb(cx, fp.wrapping_add(18944), v2, a0, v40, v23);
						v57 = (((v25 as u64)) as *const u64).read_unaligned();
						v58 = (((v27 as u64)) as *const u32).read_unaligned();
						v59 = (((v29 as u64)) as *const u32).read_unaligned();
						v60 = (((v31 as u64)) as *const u32).read_unaligned();
						(v79, v80, v81, v82, v83, v84) = (v39, v59, v58, v55, v57, v60);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v36 >= v41)) as u8));
				v48 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v48 {
					v63 = (((v38.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v66 = i0ab8d8ba84b44132(cx, fp.wrapping_add(20480), v2, v38, 0u32, v63.wrapping_add(v36).wrapping_sub(v41), 1u32, 0u64);
					v68 = (((v66 as i64)) as u32);
					v72 = v68;
					break 'b10;
				} else {
					v70 = v35.wrapping_add(v36);
					v72 = v70;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v72);
			v74 = (fp as u64).wrapping_add(16384);
			v75 = a4.wrapping_add(v74);
			core::ptr::copy((v21 as u64) as *const u8, (v75 as u64) as *mut u8, 80);
			v77 = orr_r(v39, v2);
			(v79, v80, v81, v82, v83, v84) = (v77, v34, v35, v36, v38, v40);
			break 'b9;
		}
		v85 = bic_r(v2, v79);
		v86 = any(&v85);
		if v86 {
			v88 = v37.wrapping_add(1u32);
			if v86 {
				(v34, v35, v36, v37, v38, v39, v40) = (v80, v81, v82, v88, v83, v79, v84);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ch_kkind`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fc8f2e5f9263b29(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = (l64(a1)[first(&v0) & 7] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = cne_r(a2, splat(4294967295u32 as u32));
			v26 = and_r(v23, clt_r(a3, splat(64u32 as u32)));
			v27 = and_r(v0, v26);
			v28 = bic_r(v0, v26);
			v29 = add_r(a2, splat(1688u32 as u32));
			v34 = lda_u64_o(add64(a1, cat_w(add_r(v29, mul_r(splat(8u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v27);
			v35 = any(&v28);
			if v35 {
				v42 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v28);
				v43 = id8d8d095ff8afe34(cx, fp.wrapping_add(8704), v28, a0, v42, a4, splat(4u32 as u32));
				v44 = bsl_w(v28, v43, v34);
				v39 = v44;
				break 'b5;
			} else {
				v39 = v34;
				break 'b5;
			}
		} else {
			v37 = i528288f81c0131e8(cx, fp.wrapping_add(0), v0, v12, v16, a2, a3, a4);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `clif_bloom_mask`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7fed760ccd6e7ad1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v14: R<2>;
	let mut v21: R<2>;
	let mut v28: R<2>;
	let mut v35: R<2>;
	v14 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v21 = orr_r(v14, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v28 = orr_r(v21, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	v35 = orr_r(v28, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
	return orr_r(v35, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
}

/// `wv_row_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i803bd04792892b1a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v26: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v45: R<1>;
	let mut v50: R<1>;
	let mut v53: u32;
	v1 = k;
	v19 = eor_r(splat(2654435769u32 as u32), a9);
	(v21, v22, v23) = (v1, 0u32, v19);
	'l1: loop {
		'b6: {
			v24 = any(&v21);
			if v24 {
				v33 = lda_u32(add64(a1, cat_w(add_r(a8, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v21);
				v35 = clt_r(splat(v22 as u32), v33);
				v36 = and_r(v21, v35);
				v37 = any(&v36);
				if v37 {
					v40 = i94f5b9d0ff1944b0(cx, fp.wrapping_add(10752), v36, a0, a1, a2, a3, a4, a5, a6, a7, a8, v22);
					v41 = v40;
					v45 = bsl_r(v36, mul_r(eor_r(v23, (lo::<1, 2>(v41))), splat(2246822519u32 as u32)), v23);
					v50 = bsl_r(v36, mul_r(eor_r(v45, (lo::<1, 2>(shr64(v41, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v23);
					if v37 {
						v53 = v22.wrapping_add(1u32);
						(v21, v22, v23) = (v36, v53, v50);
						continue 'l1;
					} else {
						v26 = v50;
						break 'b6;
					}
				} else {
					v26 = v23;
					break 'b6;
				}
			} else {
				v26 = v23;
				break 'b6;
			}
		}
		return eor_r(v26, R([{ let r = 0usize; vshlq_u32(v26.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80790d3326de3e64(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v25: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v63: R<1>;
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
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v79: R<1>;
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
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v151: R<1>;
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
	let mut v314: R<1>;
	let mut v114: R<1>;
	let mut v120: R<1>;
	let mut v179: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v187: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v317: u32;
	let mut v117: R<1>;
	let mut v163: R<1>;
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
	let mut v165: R<1>;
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
	let mut v270: R<1>;
	let mut v274: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v281: u64;
	let mut v286: R<1>;
	let mut v293: u64;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v298: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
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
						v60 = i2032b3530aa5753e(cx, fp.wrapping_add(1536), v2, a0, v44, v47, v59);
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
									v90 = if6753f5de551142e(cx, fp.wrapping_add(5120), v2, v83, v47, v89);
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
								v103 = i6198434a45493f61(cx, fp.wrapping_add(1536), v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
										{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
										v173 = i893ae4bf4e20288b(cx, fp.wrapping_add(1536), v143, v169, 0u32, v171, v172);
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
												v211 = if0d75ac059785aa6(cx, fp.wrapping_add(1536), v143, v209, v210);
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
														v231 = i2032b3530aa5753e(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v230);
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
														v242 = i2032b3530aa5753e(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v241);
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
																	v258 = if6753f5de551142e(cx, fp.wrapping_add(5120), v143, v251, v178, v257);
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
																	v277 = i6198434a45493f61(cx, fp.wrapping_add(1536), v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
																				{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
														{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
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
							if5ec97f21919f7e5(cx, fp.wrapping_add(1536), v151, a0, v317);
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

/// `wv_key_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d4faece0369b16(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<1>, a1: u64, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v19: R<1>;
	let mut v32: i64;
	let mut v33: u64;
	let mut v37: R<1>;
	let mut v42: R<1>;
	let mut v45: u32;
	v1 = k;
	v12 = eor_r(splat(2654435769u32 as u32), a0);
	(v14, v15, v16) = (v1, 0u32, v12);
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v24 = clt_r(splat(v15 as u32), a2);
				v25 = and_r(v14, v24);
				v26 = any(&v25);
				if v26 {
					v32 = (((a1.wrapping_add((((v15 as u64)).wrapping_mul(8u64))) as u64)) as *const i64).read_unaligned();
					v33 = (v32 as u64);
					v37 = bsl_r(v25, mul_r(eor_r(v16, splat(((v33 as u32)) as u32)), splat(2246822519u32 as u32)), v16);
					v42 = bsl_r(v25, mul_r(eor_r(v37, splat(((v33.wrapping_shr(32u64 as u32) as u32)) as u32)), splat(3266489917u32 as u32)), v16);
					if v26 {
						v45 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v25, v45, v42);
						continue 'l1;
					} else {
						v19 = v42;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		return eor_r(v19, R([{ let r = 0usize; vshlq_u32(v19.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))) }]));
	}
}

/// `clif_f16_column`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80d60ece612cdf63(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v32: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v39: u32;
	'b3: {
		v1 = k;
		v16 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v17 = a4.wrapping_mul(v16);
		v18 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, 0u32);
		v19 = v17.wrapping_add(v18);
		if ((a3 == 0u32)) {
			v32 = v19;
			break 'b3;
		} else {
			'b6: {
				v27 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v29 = v27.wrapping_sub(a4.wrapping_shl(10u32 as u32));
				if ((v29 < 1024u32)) {
					v36 = v29;
					break 'b6;
				} else {
					v36 = 1024u32;
					break 'b6;
				}
			}
			v37 = i9414fed5bfea8d98(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3);
			v39 = v19.wrapping_add(v36.wrapping_mul(v37));
			v32 = v39;
			break 'b3;
		}
	}
	return v32;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i811f3fd88973f490(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v95: R<1>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v18);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = lda_u8(add64(a0, cat_w(v40, R([vdupq_n_u32(0); 1]))), v55);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 1]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<1, 2>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `wave_map_count_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i814b917bbcffb885(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v136: u64;
	let mut v137: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7680);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v7, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7680), 176);
	v53 = (l64(v52)[first(&v7) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v7, v56);
	v58 = bic_r(v7, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v43 == 0u32)) {
				v64 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v48 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
				v66 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v58, v64);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v45)) {
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v58, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v58, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v58, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v58, v108);
							if v110 {
								v136 = a1.wrapping_add((((v79.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v137 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v48 as u64) as *const u8, (v137 as u64) as *mut u8, 176);
								v140 = (((v136.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v141 = i3da52405010071fc(cx, fp.wrapping_add(28672), v109, v137, v140);
								v143 = (((v141.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v146 = v143;
								break 'b25;
							} else {
								v146 = v42;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v146 as u32)))[first(&v58) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v58, v86, v148);
						if v59 {
							v151 = v79.wrapping_add(1u32);
							if v59 {
								if ((v151 < v45)) {
									v79 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v58);
		return ;
	} else {
		return ;
	}
}

