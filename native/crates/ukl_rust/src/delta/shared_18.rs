//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_scan_inner`, called.
pub(super) unsafe extern "C" fn i2fa3d90784c70f3f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v10: R<2>;
	let mut v41: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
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
	let mut v138: u32;
	let mut v139: bool;
	let mut v143: u32;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v155: u32;
	let mut v149: bool;
	let mut v151: R<2>;
	let mut v161: u32;
	let mut v163: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v235: R<4>;
	let mut v238: R<4>;
	let mut v236: bool;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v166: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v462: u64;
	let mut v463: u64;
	let mut v167: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v244: R<2>;
	let mut v245: u32;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v248: u32;
	let mut v316: R<4>;
	let mut v199: u32;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v267: bool;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v275: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v454: u32;
	let mut v210: u32;
	let mut v306: u32;
	let mut v281: u32;
	let mut v336: u32;
	let mut v337: u64;
	let mut v338: u32;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v223: u32;
	let mut v282: bool;
	let mut v346: R<2>;
	let mut v347: u32;
	let mut v348: R<2>;
	let mut v349: R<4>;
	let mut v288: R<2>;
	let mut v286: R<2>;
	let mut v350: bool;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v361: R<2>;
	let mut v362: R<4>;
	let mut v300: R<2>;
	let mut v298: R<2>;
	let mut v354: R<2>;
	let mut v355: u32;
	let mut v356: R<2>;
	let mut v357: R<4>;
	let mut v363: R<2>;
	let mut v364: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v304: R<2>;
	let mut v358: u32;
	let mut v446: u32;
	let mut v371: R<2>;
	let mut v372: R<4>;
	let mut v377: bool;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v379: u32;
	let mut v385: u32;
	let mut v386: bool;
	let mut v387: bool;
	let mut v438: u32;
	let mut v394: R<2>;
	let mut v392: R<2>;
	let mut v395: bool;
	let mut v398: R<2>;
	let mut v403: R<2>;
	let mut v401: i32;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v434: R<2>;
	let mut v436: R<4>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 2]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(41472);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(24576), v10[0], v10[1], v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(7936), 176);
	v71 = (l64(v70)[first(&v10) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v10[0], v10[1], a27);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v10[0], v10[1], v73);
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
						v129 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v123[0], v123[1], v66, v128);
						v131 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v132 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v123[0], v123[1], v66, v131);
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
																			'b76: {
																				if ((!v180)) {
																					v210 = 5u32;
																					break 'b76;
																				} else {
																					if ((4294967295u32.wrapping_sub(v179) <= v163)) {
																						v210 = 2u32;
																						break 'b76;
																					} else {
																						v210 = 7u32;
																						break 'b76;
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
													'b57: {
														v248 = i1ac6d749bc3da1c4(cx, fp.wrapping_add(24576), v244[0], v244[1], v129, v132, v245, v134, v136);
														if ((v248 != v234)) {
															(v261, v262) = (v246, v247);
															break 'b57;
														} else {
															v267 = any(&v244);
															if v267 {
																'b85: {
																	v275 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v245).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v275 != 6u32)) {
																		v281 = 1u32;
																		break 'b85;
																	} else {
																		v281 = 0u32;
																		break 'b85;
																	}
																}
																'b99: {
																	v282 = (v275 == 6u32);
																	if v282 {
																		v288 = splat(if v282 { u32::MAX } else { 0 });
																		break 'b99;
																	} else {
																		v286 = bsl_r(v244, splat(if ((v275 == 7u32)) { u32::MAX } else { 0 }), splat(if v282 { u32::MAX } else { 0 }));
																		v288 = v286;
																		break 'b99;
																	}
																}
																'b107: {
																	v289 = v288;
																	v290 = bic_r(v244, v289);
																	v294 = bsl_r(v244, add_r(v246, add_r(splat(v281 as u32), bsl_r(v290, splat(0u32 as u32), splat(1u32 as u32)))), v246);
																	if v282 {
																		v300 = splat(if v282 { u32::MAX } else { 0 });
																		break 'b107;
																	} else {
																		v298 = bsl_r(v244, splat(if ((v275 == 7u32)) { u32::MAX } else { 0 }), splat(if v282 { u32::MAX } else { 0 }));
																		v300 = v298;
																		break 'b107;
																	}
																}
																v301 = v300;
																v302 = and_r(v244, v301);
																v304 = bsl_r(v302, add_r(v247, splat(1u32 as u32)), v247);
																(v261, v262) = (v294, v304);
																break 'b57;
															} else {
																(v261, v262) = (v246, v247);
																break 'b57;
															}
														}
													}
													v263 = bic_r(v244, v148);
													v264 = any(&v263);
													if v264 {
														v306 = v245.wrapping_add(1u32);
														if v264 {
															if ((v306 < v138)) {
																(v244, v245, v246, v247) = (v263, v306, v261, v262);
																continue 'l42;
															} else {
																(v251, v252) = (v262, v261);
																break 'b39;
															}
														} else {
															(v251, v252) = (v262, v261);
															break 'b39;
														}
													} else {
														(v251, v252) = (v262, v261);
														break 'b39;
													}
												}
											} else {
												(v251, v252) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v251, v252) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v253 = bic_r(v233, v148);
										v254 = any(&v253);
										if v254 {
											'b60: {
												if v139 {
													(((v132.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v234)) as u64))) as u64)) as *mut u32).write_unaligned((words2(v251)[last(&v253)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v326 = ceq_r(v252, splat(0u32 as u32));
											v327 = and_r(v253, v326);
											v328 = bic_r(v253, v327);
											v329 = bic_r(v328, v148);
											v330 = any(&v329);
											if v330 {
												v336 = (((v81.wrapping_add((((2u32.wrapping_add(v234) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v337 = ifb64803d849ff25c(cx, fp.wrapping_add(24576), v329[0], v329[1], v66, v336);
												v338 = (words2(v252)[first(&v329) & 7] as u32);
												v339 = i6199b5fa881817f1(cx, fp.wrapping_add(24576), v329[0], v329[1], v337, v338);
												v341 = ceq_r(v339, splat(4294967295u32 as u32));
												v342 = bic_r(v329, v341);
												v343 = bsl_r(v342, v339, splat(268435455u32 as u32));
												if v330 {
													(v346, v347, v348, v349) = (v329, 0u32, v343, v235);
													'l96: loop {
														'b106: {
															v350 = any(&v346);
															if v350 {
																if ((0u32 < v138)) {
																	(v354, v355, v356, v357) = (v346, 0u32, v348, v349);
																	'l108: loop {
																		'b115: {
																			v358 = i1ac6d749bc3da1c4(cx, fp.wrapping_add(24576), v354[0], v354[1], v129, v132, v355, v134, v136);
																			if ((v358 != v234)) {
																				(v371, v372) = (v356, v357);
																				break 'b115;
																			} else {
																				v377 = any(&v354);
																				if v377 {
																					'b126: {
																						v379 = 8u32.wrapping_mul(v355);
																						v385 = (((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v379.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v386 = (v385 != 6u32);
																						v387 = (v385 == 6u32);
																						if v387 {
																							v394 = splat(if v387 { u32::MAX } else { 0 });
																							break 'b126;
																						} else {
																							v392 = bsl_r(v354, splat(if ((v385 == 7u32)) { u32::MAX } else { 0 }), splat(if v387 { u32::MAX } else { 0 }));
																							v394 = v392;
																							break 'b126;
																						}
																					}
																					'b131: {
																						v395 = (v347 != 0u32);
																						if v395 {
																							v398 = and_r(ceq_r(v394, R([vdupq_n_u32(0); 2])), splat(1));
																							v403 = v398;
																							break 'b131;
																						} else {
																							v401 = (((!v386)) as i32);
																							v403 = splat(v401 as u32);
																							break 'b131;
																						}
																					}
																					v405 = cne_r(v403, R([vdupq_n_u32(0); 2]));
																					v406 = and_r(v354, v405);
																					v407 = bic_r(v354, v406);
																					v408 = bic_r(v407, v148);
																					v409 = any(&v408);
																					if v409 {
																						'b139: {
																							'b138: {
																								if v395 {
																									if v386 {
																										(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v379.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v356)[last(&v408)] as u32));
																										break 'b139;
																									} else {
																										break 'b138;
																									}
																								} else {
																									break 'b138;
																								}
																							}
																							(((v132.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v379.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v356)[last(&v408)] as u32));
																							break 'b139;
																						}
																						v431 = cne_r(v356, splat(268435455u32 as u32));
																						v432 = and_r(v408, v431);
																						v434 = bsl_r(v432, add_r(v356, splat(1u32 as u32)), v356);
																						v436 = bsl_w(v432, add64(v357, splat64(1u64 as u64)), v357);
																						(v371, v372) = (v434, v436);
																						break 'b115;
																					} else {
																						(v371, v372) = (v356, v357);
																						break 'b115;
																					}
																				} else {
																					(v371, v372) = (v356, v357);
																					break 'b115;
																				}
																			}
																		}
																		v373 = bic_r(v354, v148);
																		v374 = any(&v373);
																		if v374 {
																			v438 = v355.wrapping_add(1u32);
																			if v374 {
																				if ((v438 < v138)) {
																					(v354, v355, v356, v357) = (v373, v438, v371, v372);
																					continue 'l108;
																				} else {
																					(v361, v362) = (v371, v372);
																					break 'b106;
																				}
																			} else {
																				(v361, v362) = (v371, v372);
																				break 'b106;
																			}
																		} else {
																			(v361, v362) = (v371, v372);
																			break 'b106;
																		}
																	}
																} else {
																	(v361, v362) = (v348, v349);
																	break 'b106;
																}
															} else {
																(v361, v362) = (v348, v349);
																break 'b106;
															}
														}
														v363 = bic_r(v346, v148);
														v364 = any(&v363);
														if v364 {
															v446 = v347.wrapping_add(1u32);
															if v364 {
																if ((v446 < 2u32)) {
																	(v346, v347, v348, v349) = (v363, v446, v361, v362);
																	continue 'l96;
																} else {
																	v316 = v362;
																	break 'b52;
																}
															} else {
																v316 = v362;
																break 'b52;
															}
														} else {
															v316 = v362;
															break 'b52;
														}
													}
												} else {
													v316 = v235;
													break 'b52;
												}
											} else {
												v316 = v235;
												break 'b52;
											}
										} else {
											v316 = v235;
											break 'b52;
										}
									}
									if v254 {
										v454 = v234.wrapping_add(1u32);
										if v254 {
											if ((v454 < 8u32)) {
												(v233, v234, v235) = (v253, v454, v316);
												continue 'l28;
											} else {
												v238 = v316;
												break 'b29;
											}
										} else {
											v238 = v316;
											break 'b29;
										}
									} else {
										v238 = v316;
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
							v462 = v132.wrapping_add(344u64);
							v463 = (((v462 as u64)) as *const u64).read_unaligned();
							(((v462 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v463 as u64), v238))[last(&v239)] as u64));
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

/// `merge_open_inner`, called.
pub(super) unsafe extern "C" fn i2fb44a79e004a735(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v8: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v109: R<2>;
	let mut v106: u32;
	let mut v107: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: u32;
	let mut v122: R<2>;
	let mut v118: u32;
	let mut v120: R<2>;
	let mut v126: R<4>;
	let mut v127: u64;
	let mut v128: u64;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v123: R<2>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v156: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v173: u64;
	let mut v174: bool;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v182: R<2>;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<4>;
	let mut v190: R<4>;
	let mut v192: R<2>;
	let mut v193: u64;
	let mut v194: u64;
	let mut v197: R<4>;
	let mut v199: u64;
	let mut v200: u32;
	let mut v201: bool;
	let mut v209: bool;
	let mut v206: u32;
	let mut v207: bool;
	let mut v212: R<4>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: bool;
	let mut v225: u32;
	let mut v226: bool;
	let mut v231: R<4>;
	let mut v232: u64;
	let mut v233: u64;
	v8 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(8704);
	v57 = (fp as u64).wrapping_add(81920);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(65024), v8[0], v8[1], v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(8704), 176);
	v61 = (l64(v60)[first(&v8) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = i21caf6f2fed31640(cx, fp.wrapping_add(65024), v8[0], v8[1], a29);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i7ae4700ab417ae6a(cx, fp.wrapping_add(65024), v8[0], v8[1], v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = a29.wrapping_sub(v67);
			v85 = ceq_r(a30, splat(0u32 as u32));
			v86 = and_r(v8, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v89 = a27.wrapping_add(0u64);
					v94 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v95 = (v83 >= v94);
					if v95 {
						v109 = splat(if v95 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v106 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v107 = (v106 != 0u32);
							if v107 {
								v122 = splat(if v107 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v118 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v120 = bsl_r(v86, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
								v122 = v120;
								break 'b13;
							}
						}
						v123 = bsl_r(v86, v122, splat(if v95 { u32::MAX } else { 0 }));
						v109 = v123;
						break 'b8;
					}
				}
				v110 = v109;
				v111 = bic_r(v86, v110);
				v113 = (words2(bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)))[first(&v86) & 7] as u32);
				(((v89 as u64)) as *mut u32).write_unaligned(v113);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v100 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v101 = (v100 != 0u32);
		if v101 {
			return ;
		} else {
			'b16: {
				v126 = fla((fp as u64).wrapping_add(20992), 216);
				v127 = (fp as u64).wrapping_add(20992);
				v128 = (fp as u64).wrapping_add(84992);
				i767a4e028e321af8(cx, fp.wrapping_add(65024), v8[0], v8[1], v56, v71, v74, false, v127.wrapping_sub(v128));
				v132 = ld_u64(((fp as u64).wrapping_add(20992).wrapping_add(192u64)) as *const u8, iota(0), 216);
				v134 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v135 = v71.wrapping_add(4u64);
				v136 = (((v135 as u64)) as *const u32).read_unaligned();
				v137 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v8[0], v8[1], v56, v136);
				v138 = (fp as u64).wrapping_add(34816);
				v139 = (fp as u64).wrapping_add(68096);
				i7489e3539928ab5c(cx, fp.wrapping_add(65024), v8[0], v8[1], v137, v134[0], v134[1], v138.wrapping_sub(v139));
				v142 = (((v135 as u64)) as *const u32).read_unaligned();
				v143 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v8[0], v8[1], v56, v142);
				v144 = fla((fp as u64).wrapping_add(34816), 64);
				i0260676f41cf73d0(cx, fp.wrapping_add(65024), v8[0], v8[1], v144[0], v144[1], v144[2], v144[3], a30[0], a30[1], a31, a27);
				v146 = cne_r(a30, splat(0u32 as u32));
				v147 = v146;
				v148 = bic_r(v8, v147);
				v149 = any(&v148);
				if v149 {
					v151 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v148, 64);
					v153 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					v154 = (((fp as u64).wrapping_add(65024).wrapping_add(first(&v148) as u64 * 64)) as *const u64).read_unaligned();
					v156 = (((v154.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v158 = bsl_r(v148, splat(if ((v156 != 0u32)) { u32::MAX } else { 0 }), v146);
					v161 = v158;
					break 'b16;
				} else {
					v161 = v146;
					break 'b16;
				}
			}
			v162 = v161;
			v163 = and_r(v8, v162);
			v164 = bic_r(v8, v163);
			v165 = any(&v164);
			if v165 {
				v168 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v169 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v164[0], v164[1], v56, v168);
				v171 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v172 = v143.wrapping_add(432u64);
				v173 = (((fp as u64).wrapping_add(20992).wrapping_add(192u64).wrapping_add(first(&v164) as u64 * 216)) as *const u64).read_unaligned();
				v174 = ic4bf0f161e3fac98(cx, fp.wrapping_add(65024), v164[0], v164[1], v173, v169, v171, v172);
				if ((!v174)) {
					v178 = fla((fp as u64).wrapping_add(65024), 64);
					cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
					v180 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
					{ let mut b = bits(&v164); if b != 0 { let a = l64(add64(v180, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
					return ;
				} else {
					if v165 {
						'b25: {
							v186 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
							v187 = ifb64803d849ff25c(cx, fp.wrapping_add(65024), v164[0], v164[1], v56, v186);
							v188 = fla((fp as u64).wrapping_add(65024), 64);
							cpyb((fp as u64).wrapping_add(65024), (fp as u64).wrapping_add(34816), &v164, 64);
							v190 = ld_u64(((fp as u64).wrapping_add(65024)) as *const u8, iota(0), 64);
							v192 = lda_u32_o(add64(v190, splat64(4u64 as u64)), v164);
							v193 = (fp as u64).wrapping_add(39168);
							v194 = (fp as u64).wrapping_add(78848);
							{ let c0: R<4> = splat64(v187 as u64); if90de104be2fec94(cx, fp.wrapping_add(65024), v164[0], v164[1], c0[0], c0[1], c0[2], c0[3], v126[0], v126[1], v126[2], v126[3], v192[0], v192[1], v193.wrapping_sub(v194)) };
							v197 = fla((fp as u64).wrapping_add(39168), 104);
							i0c24e25ac15bf2dd(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v144[0], v144[1], v144[2], v144[3], v143, v197[0], v197[1], v197[2], v197[3], 2u32, v82);
							v199 = v82.wrapping_add(360u64);
							v200 = (((v199 as u64)) as *const u32).read_unaligned();
							v201 = (v200 != 0u32);
							if v201 {
								v209 = v201;
								break 'b25;
							} else {
								v206 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v207 = (v206 != 0u32);
								v209 = v207;
								break 'b25;
							}
						}
						'b28: {
							if ((!v209)) {
								v212 = fla((fp as u64).wrapping_add(45824), 288);
								v213 = (fp as u64).wrapping_add(45824);
								v214 = (fp as u64).wrapping_add(90112);
								{ let c0: R<4> = splat64(v143 as u64); ib624155ff5af1793(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], c0[0], c0[1], c0[2], c0[3], v213.wrapping_sub(v214)) };
								i7e14d6cd7b2b0da4(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v143, v212[0], v212[1], v212[2], v212[3], v82);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						'b31: {
							v220 = (((v199 as u64)) as *const u32).read_unaligned();
							v221 = (v220 != 0u32);
							if v221 {
								v228 = v221;
								break 'b31;
							} else {
								v225 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v226 = (v225 != 0u32);
								v228 = v226;
								break 'b31;
							}
						}
						if ((!v228)) {
							v231 = fla((fp as u64).wrapping_add(55040), 288);
							v232 = (fp as u64).wrapping_add(55040);
							v233 = (fp as u64).wrapping_add(90112);
							{ let c0: R<4> = splat64(v143 as u64); ib624155ff5af1793(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], c0[0], c0[1], c0[2], c0[3], v232.wrapping_sub(v233)) };
							i883e570ac673a2b8(cx, fp.wrapping_add(65024), v164[0], v164[1], v126[0], v126[1], v126[2], v126[3], v143, v231[0], v231[1], v231[2], v231[3], v82);
							return ;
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
	}
}

/// `k0_term`, called.
pub(super) unsafe extern "C" fn i2fc98c8c3669aadf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v3: R<2>;
	let mut v8: R<2>;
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
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = i2cf810f0bf2b27cc(cx, fp.wrapping_add(3072), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v29);
		v32 = any(&v30);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(184u64 as u64)), v30);
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = i246e0d7886573441(cx, fp.wrapping_add(2048), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
			{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i71173c1646986a9b(cx, fp.wrapping_add(2048), v30[0], v30[1], a1[0], a1[1], a1[2], a1[3], 3u32, v35[0], v35[1], v35[2], v35[3], v36[0], v36[1], v36[2], v36[3], v37[0], v37[1], v37[2], v37[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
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
						v61 = add64(add64(splat64(328u64 as u64), mul64(splat64(8u64 as u64), cat_w(a2, R([vdupq_n_u32(0); 2])))), splat64(4u64 as u64));
						v63 = lda_u32_o(add64(v56, v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							sta_u32(a3, v66, a2);
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v8, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(add64(a0, splat64(184u64 as u64)), v79);
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = lda_u64(v55, v79);
						v87 = lda_u32_o(add64(v85, v61), v79);
						{ let c0: R<4> = cat_w(v87, R([vdupq_n_u32(0); 2])); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); let c3: R<4> = splat64((0i64 as i64) as u64); i71173c1646986a9b(cx, fp.wrapping_add(2048), v79[0], v79[1], a1[0], a1[1], a1[2], a1[3], 4u32, v83[0], v83[1], v83[2], v83[3], v84[0], v84[1], v84[2], v84[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3]) };
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v8);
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
							v100 = i2d7deb7504597965(cx, fp.wrapping_add(2048), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v148);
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
							v122 = lda_u64(add64(a0, splat64(184u64 as u64)), v118);
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
							{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i71173c1646986a9b(cx, fp.wrapping_add(2048), v118[0], v118[1], a1[0], a1[1], a1[2], a1[3], 5u32, v122[0], v122[1], v122[2], v122[3], v123[0], v123[1], v123[2], v123[3], v124[0], v124[1], v124[2], v124[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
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
							v136 = lda_u64(add64(a0, splat64(184u64 as u64)), v130);
							{ let c0: R<4> = cat_w(a2, R([vdupq_n_u32(0); 2])); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); let c3: R<4> = splat64((0i64 as i64) as u64); let c4: R<4> = splat64((0i64 as i64) as u64); i71173c1646986a9b(cx, fp.wrapping_add(2048), v130[0], v130[1], a1[0], a1[1], a1[2], a1[3], 6u32, v136[0], v136[1], v136[2], v136[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3]) };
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
			(v50, v51) = (v8, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v3, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `seq_line`, called.
pub(super) unsafe extern "C" fn i2fce9fb3a0781845(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u32, a4: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	'b3: {
		v2 = k;
		v30 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
		v34 = (((a0.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
		v36 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
		v38 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(88u64) as u64)) as *const u32).read_unaligned();
		v42 = clt_r(a1, splat(v30 as u32));
		v43 = bic_r(v2, v42);
		v44 = any(&v43);
		if v44 {
			v48 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v49 = bic_r(v43, v48);
			v51 = bsl_r(v43, bsl_r(v49, splat(2u32 as u32), splat(1u32 as u32)), splat(0u32 as u32));
			v54 = v51;
			break 'b3;
		} else {
			v54 = splat(0u32 as u32);
			break 'b3;
		}
	}
	'b6: {
		if v44 {
			v58 = clt_r(a1, splat(v30.wrapping_add(v32) as u32));
			v59 = bic_r(v43, v58);
			v60 = sub_r(a1, splat(v30 as u32));
			v63 = bsl_r(v43, bsl_r(v59, sub_r(v60, splat(v32 as u32)), v60), splat(0u32 as u32));
			v66 = v63;
			break 'b6;
		} else {
			v66 = splat(0u32 as u32);
			break 'b6;
		}
	}
	'b9: {
		v67 = (v34 == 2u32);
		if v67 {
			v69 = a3.wrapping_shl(12u32 as u32);
			v72 = v69;
			break 'b9;
		} else {
			v72 = 0u32;
			break 'b9;
		}
	}
	'b14: {
		if v67 {
			v74 = v36.wrapping_sub(v72);
			if ((4096u32 < v74)) {
				v78 = 4096u32;
				break 'b14;
			} else {
				v78 = v74;
				break 'b14;
			}
		} else {
			v78 = v36;
			break 'b14;
		}
	}
	v79 = v72.checked_div(128u32).unwrap_or(0);
	v85 = add_r(splat(v38 as u32), mul_r(add_r(mul_r(add_r(mul_r(a1, splat(v40 as u32)), splat(v79 as u32)), splat(6u32 as u32)), splat(a2 as u32)), splat(64u32 as u32)));
	v86 = fla((fp as u64).wrapping_add(5120), 32);
	v87 = add64(splat64(a4 as u64), v86);
	stj_u32(v2, v54, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(a2 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v66, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v72 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(v78 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, v85, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v2, splat(384u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a4 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `merge_ranks_items_n`, called.
pub(super) unsafe extern "C" fn i301eb9e284c9757e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v30: u64;
	let mut v32: u32;
	let mut v44: u32;
	let mut v37: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v58: u32;
	let mut v59: u32;
	let mut v61: u64;
	let mut v63: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v11 = (fp as u64).wrapping_add(7424);
		v12 = (fp as u64).wrapping_add(47616);
		i5e64a34832f4e649(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, a1, a2, false, v11.wrapping_sub(v12));
		v16 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, v18);
		v20 = (fp as u64).wrapping_add(21248);
		v21 = (fp as u64).wrapping_add(30720);
		i155a4e818b410361(cx, fp.wrapping_add(27648), v2[0], v2[1], v19, v16, v20.wrapping_sub(v21));
		v25 = (((v20.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v26 = (((v17 as u64)) as *const u32).read_unaligned();
		v27 = ifb64803d849ff25c(cx, fp.wrapping_add(27648), v2[0], v2[1], a0, v26);
		v28 = (fp as u64).wrapping_add(27648);
		core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
		v30 = (((v28 as u64)) as *const u64).read_unaligned();
		v32 = (((v30.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v32 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v37 = (((v25.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
				v39 = (((v28 as u64)) as *const u64).read_unaligned();
				v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v37 > v41)) {
					v48 = v37;
					break 'b6;
				} else {
					v48 = v41;
					break 'b6;
				}
			}
			v49 = (fp as u64).wrapping_add(25600);
			v50 = (fp as u64).wrapping_add(37376);
			ib68f0ded0148774c(cx, fp.wrapping_add(27648), v2[0], v2[1], v11, v49.wrapping_sub(v50));
			v53 = (((v49 as u64)) as *const u32).read_unaligned();
			v54 = (fp as u64).wrapping_add(26368);
			ib68f0ded0148774c(cx, fp.wrapping_add(27648), v2[0], v2[1], v11, v54.wrapping_sub(v50));
			v58 = (((v54.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v59 = v53.wrapping_add(v58);
			core::ptr::copy((v20 as u64) as *const u8, (v28 as u64) as *mut u8, 64);
			v61 = (((v28 as u64)) as *const u64).read_unaligned();
			v63 = (((v61.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v64 = v59.wrapping_mul(v63);
			if ((v48 > v64)) {
				v44 = v48;
				break 'b3;
			} else {
				v44 = v64;
				break 'b3;
			}
		}
	}
	return v44;
}

/// `own_alive`, called.
pub(super) unsafe extern "C" fn i303298f9fbd81ceb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v18: bool;
	let mut v15: u32;
	let mut v16: bool;
	let mut v20: i32;
	let mut v21: bool;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v18 = true;
			break 'b3;
		} else {
			v15 = a1.wrapping_sub(v10);
			v16 = i175a93d83d603dbc(cx, fp.wrapping_add(3584), v1[0], v1[1], v11, v15);
			if v16 {
				v20 = i1e5159f9e15ad979(cx, fp.wrapping_add(3584), v1[0], v1[1], v11, v15);
				v21 = (v20 > (0i64 as i32));
				v18 = v21;
				break 'b3;
			} else {
				v18 = v16;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `wave_filter_count`'s chunk of every lane.
pub(super) unsafe fn i3035175e8ead9a18(cx: Cx) {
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
	i214a0f75746e920c(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `wave_source_count_inner`, called.
pub(super) unsafe extern "C" fn i3060a4e21c05da3d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v105: u64;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: bool;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v167: R<2>;
	let mut v169: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(41984);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(25088), v11[0], v11[1], v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v11) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = i21caf6f2fed31640(cx, fp.wrapping_add(25088), v11[0], v11[1], a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i7ae4700ab417ae6a(cx, fp.wrapping_add(25088), v11[0], v11[1], v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = v73.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v98);
			v101 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v101);
			v104 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v105 = v76.wrapping_add(8u64);
			v106 = (((v105 as u64)) as *const u32).read_unaligned();
			v108 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v109 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v11[0], v11[1], v58, v108);
			v110 = (fp as u64).wrapping_add(19712);
			v111 = (fp as u64).wrapping_add(28672);
			i03e130c56ffe4eeb(cx, fp.wrapping_add(25088), v11[0], v11[1], v73, v99, v102, 8u32, v104, v106, v109, v110.wrapping_sub(v111));
			v114 = fla((fp as u64).wrapping_add(19712), 56);
			v115 = (l64(v114)[first(&v11) & 7] as u64);
			core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
			v119 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v124 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v11, v126);
			v128 = bic_r(v11, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v132);
				v135 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v135);
				v137 = v73.wrapping_add(20u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v128[0], v128[1], v58, v138);
				v140 = (((v76 as u64)) as *const u32).read_unaligned();
				v141 = (((v105 as u64)) as *const u32).read_unaligned();
				v142 = if7336f39ab95a417(cx, fp.wrapping_add(25088), v128[0], v128[1], v133, v139, v136, v119[0], v119[1], v140, 1u32, v141);
				v144 = ceq_r(v142, splat(4294967295u32 as u32));
				v145 = and_r(v128, v144);
				v146 = orr_r(v127, v145);
				v147 = bic_r(v128, v146);
				v148 = any(&v147);
				if v148 {
					v152 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v153 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v152);
					v155 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v156 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v155);
					v157 = (((v137 as u64)) as *const u32).read_unaligned();
					v158 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v157);
					v159 = (((v97 as u64)) as *const u32).read_unaligned();
					v160 = ifb64803d849ff25c(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v159);
					v161 = i7a95acc93659e47d(cx, fp.wrapping_add(25088), v147[0], v147[1], v58, v133, v153, v156, v158, v160, v110, v136, v119[0], v119[1], v142[0], v142[1], 1u32);
					v163 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v119), splat(3u32 as u32))));
					v169 = add64(splat64(v136 as u64), cat_w(v167, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v167, 1, v147, orr_r(splat(268435456u32 as u32), v161));
					return ;
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `ch_pattern_insert`, called.
pub(super) unsafe extern "C" fn i30819898acc6f0ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v57: u32;
	let mut v53: R<2>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v16 = false;
	v17 = a3.wrapping_mul(2654435761u32);
	v19 = (v17 ^ a4.wrapping_mul(2246822519u32));
	v21 = (v19 ^ v19.wrapping_shr(15u32 as u32));
	v22 = a2.wrapping_sub(1u32);
	v23 = (v21 & v22);
	(v25, v26, v27) = (v23, v7, v16);
	'l1: loop {
		'b4: {
			v29 = a1.wrapping_add(8u32.wrapping_mul(v25));
			v31 = a0.wrapping_add(((v29 as u64)));
			v32 = (((v31 as u64)) as *const u32).read_unaligned();
			v35 = a0.wrapping_add(((v29.wrapping_add(4u32) as u64)));
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v32 == 0u32)) {
				(((v31 as u64)) as *mut u32).write_unaligned(a3);
				(((v35 as u64)) as *mut u32).write_unaligned(a4);
				v41 = orr_r(v26, v1);
				(v45, v46) = (v41, true);
				break 'b4;
			} else {
				if ((v32 == a3)) {
					if ((v36 == a4)) {
						v53 = orr_r(v26, v1);
						(v45, v46) = (v53, false);
						break 'b4;
					} else {
						(v45, v46) = (v26, v27);
						break 'b4;
					}
				} else {
					(v45, v46) = (v26, v27);
					break 'b4;
				}
			}
		}
		v47 = bic_r(v1, v45);
		v48 = any(&v47);
		if v48 {
			v57 = (v25.wrapping_add(1u32) & v22);
			if v48 {
				(v25, v26, v27) = (v57, v45, v46);
				continue 'l1;
			} else {
				return v46;
			}
		} else {
			return v46;
		}
	}
}

/// `k0_pass_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i30a0dd02f49396e5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_digests_items_n`, called.
pub(super) unsafe extern "C" fn i30f70f1fd92d2198(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v43: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v41: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(14336);
		v13 = (fp as u64).wrapping_add(46080);
		i5e64a34832f4e649(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, a1, a2, true, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(29184);
		i155a4e818b410361(cx, fp.wrapping_add(26112), v3[0], v3[1], v20, v17, v21.wrapping_sub(v22));
		v25 = (((v18 as u64)) as *const u32).read_unaligned();
		v26 = ifb64803d849ff25c(cx, fp.wrapping_add(26112), v3[0], v3[1], a0, v25);
		v27 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v43 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v21 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
			v36 = (((v27 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v41 = v38.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v43 = v41;
			break 'b3;
		}
	}
	return v43;
}

/// `layer_kills`, called.
pub(super) unsafe extern "C" fn i30fe2767790fe382(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v94: R<2>;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v119: R<2>;
	'b5: {
		v3 = k;
		v15 = (l64(a0)[first(&v3) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v3, v17);
		v19 = any(&v18);
		if v19 {
			v21 = id114421bb396d045(cx, fp.wrapping_add(6144), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3]);
			v23 = ceq_r(v21, splat(4294967295u32 as u32));
			v24 = and_r(v3, v23);
			v25 = bic_r(v3, v24);
			v26 = any(&v25);
			if v26 {
				v32 = add64(a0, splat64(16u64 as u64));
				v33 = lda_u64(v32, v25);
				v35 = lda_u32_o(add64(v33, splat64(8u64 as u64)), v25);
				v36 = lda_u64(v32, v25);
				v37 = i7979ce97031ebdec(cx, fp.wrapping_add(6144), v25[0], v25[1], v36[0], v36[1], v36[2], v36[3]);
				v38 = cat_w(v35, R([vdupq_n_u32(0); 2]));
				v39 = add64(a0, splat64(8u64 as u64));
				v40 = lda_u64(v39, v25);
				v41 = { let c0: R<2> = splat(5u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(7680), v25[0], v25[1], v40[0], v40[1], v40[2], v40[3], 0u32, v21[0], v21[1], c0[0], c0[1], 0u64) };
				v45 = add64(v38, cat_w((lo::<2, 4>(v41)), R([vdupq_n_u32(0); 2])));
				v46 = lda_u64(v39, v25);
				v47 = { let c0: R<2> = splat(3u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(7680), v25[0], v25[1], v46[0], v46[1], v46[2], v46[3], 0u32, v21[0], v21[1], c0[0], c0[1], 0u64) };
				v51 = add64(v45, cat_w((lo::<2, 4>(v47)), R([vdupq_n_u32(0); 2])));
				v52 = cat_w(v37, R([vdupq_n_u32(0); 2]));
				v53 = lt64(v52, v45);
				v56 = orr_r(v53, lt64(v52, v51));
				v57 = and_r(v25, v56);
				v58 = orr_r(v24, v57);
				v59 = bic_r(v25, v58);
				v60 = any(&v59);
				if v60 {
					v63 = lo::<2, 4>(v45);
					v64 = lo::<2, 4>(v51);
					(v67, v68, v69) = (v59, v63, v64);
					'l8: loop {
						'b13: {
							v70 = any(&v67);
							if v70 {
								v78 = clt_r(v68, v69);
								v79 = and_r(v67, v78);
								v80 = any(&v79);
								if v80 {
									'b18: {
										v85 = add_r(v68, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v69, v68).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
										v87 = lda_u64(add64(a0, splat64(72u64 as u64)), v79);
										v89 = ne64(v87, splat64(0u64 as u64));
										v90 = and_r(v79, v89);
										v91 = any(&v90);
										if v91 {
											{ let mut b = bits(&v90); if b != 0 { let a = l64(v87); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
											break 'b18;
										} else {
											break 'b18;
										}
									}
									v97 = lda_u64(v32, v79);
									v98 = { let c0: R<2> = splat(1u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(7680), v79[0], v79[1], v97[0], v97[1], v97[2], v97[3], 0u32, v85[0], v85[1], c0[0], c0[1], 0u64) };
									v102 = clt_r((lo::<2, 4>(v98)), a2);
									v103 = and_r(v79, v102);
									v104 = bic_r(v79, v102);
									v106 = bsl_r(v103, add_r(v85, splat(1u32 as u32)), v68);
									v107 = bsl_r(v104, v85, v69);
									v108 = bic_r(v79, v58);
									(v67, v68, v69) = (v108, v106, v107);
									continue 'l8;
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
						'b19: {
							v72 = clt_r(v68, v64);
							v73 = v72;
							v74 = and_r(v59, v73);
							v75 = any(&v74);
							if v75 {
								v110 = lda_u64(v32, v74);
								v111 = { let c0: R<2> = splat(1u32 as u32); i7a5619d6731fdf73(cx, fp.wrapping_add(7680), v74[0], v74[1], v110[0], v110[1], v110[2], v110[3], 0u32, v68[0], v68[1], c0[0], c0[1], 0u64) };
								v115 = bsl_r(v74, ceq_r((lo::<2, 4>(v111)), a2), v72);
								v118 = v115;
								break 'b19;
							} else {
								v118 = v72;
								break 'b19;
							}
						}
						v119 = bsl_r(v59, v118, splat(if false { u32::MAX } else { 0 }));
						v30 = v119;
						break 'b5;
					}
				} else {
					v30 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v30 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i67c17310af8ba1f9(cx, fp.wrapping_add(0), v3[0], v3[1], v15, a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `item_digest`, called.
pub(super) unsafe extern "C" fn i314d48c5fc188a23(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v19: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v20: R<4>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = { let c0: R<2> = splat(v15 as u32); i76d493d4ee7a643e(cx, fp.wrapping_add(8704), v24[0], v24[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], c0[0], c0[1]) };
					v30 = i4037287f00aa27c2(cx, fp.wrapping_add(8704), v24[0], v24[1], 0u64, 0u32, v16[0], v16[1], v16[2], v16[3], v28[0], v28[1], v28[2], v28[3]);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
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
		v20 = i37a17a5977486fba(cx, fp.wrapping_add(8704), v2[0], v2[1], 0u64, 0u32, v19[0], v19[1], v19[2], v19[3], 24301u64);
		return v20;
	}
}

/// `merge_rowsout_items_inner`, called.
pub(super) unsafe extern "C" fn i31d545215d9c5ebb(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i41b60f5e17b1f9a3(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `state_live`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i31f5f3c5adacb548(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v20: R<2>;
	'b3: {
		v0 = k;
		v5 = i7018c5d93e69c7e9(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1]);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			v12 = (fp as u64).wrapping_add(6400);
			v13 = (fp as u64).wrapping_add(18432);
			ifb83bfaadca1cf06(cx, fp.wrapping_add(9728), v8[0], v8[1], a0, v5[0], v5[1], v12.wrapping_sub(v13));
			v16 = { let c0: R<4> = splat64(a0 as u64); ibb292b4e1f840f3c(cx, fp.wrapping_add(9728), v8[0], v8[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v5[0], v5[1], v11[0], v11[1], v11[2], v11[3], a2[0], a2[1]) };
			v17 = bsl_r(v8, v16, v6);
			v20 = v17;
			break 'b3;
		} else {
			v20 = v6;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_gfind`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i31fdb929b3a9b0c0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10_0: uint32x4_t, a10_1: uint32x4_t, a11_0: uint32x4_t, a11_1: uint32x4_t, a12: u32, a13: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a10 = R([a10_0, a10_1]);
	let a11 = R([a11_0, a11_1]);
	let mut v1: R<2>;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v36: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: u32;
	v1 = k;
	v18 = R([vdupq_n_u32(0); 2]);
	v20 = 0u32;
	v22 = lda_u32_o(add64(a7, splat64(328u64 as u64)), v1);
	v23 = sub_r(v22, splat(1u32 as u32));
	v24 = icc9c8590c4d4c507(cx, fp.wrapping_add(12288), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a8[0], a8[1], a9[0], a9[1], a10[0], a10[1], a11[0], a11[1]);
	v25 = and_r(v24, v23);
	(v27, v28, v29, v30, v31) = (v1, 0u32, v25, splat(v20 as u32), v18);
	'l1: loop {
		'b6: {
			v32 = any(&v27);
			if v32 {
				v40 = cle_r(splat(v28 as u32), v23);
				v41 = and_r(v27, v40);
				v42 = any(&v41);
				if v42 {
					'b9: {
						v45 = id9976f4e0f3e60f0(cx, fp.wrapping_add(12288), v41[0], v41[1], a7[0], a7[1], a7[2], a7[3], v29[0], v29[1], 0u32);
						v48 = lda_u32(add64(a7, cat_w(v45, R([vdupq_n_u32(0); 2]))), v41);
						v50 = ceq_r(v48, splat(0u32 as u32));
						v51 = and_r(v41, v50);
						v52 = bsl_r(v51, splat(4294967295u32 as u32), v30);
						v53 = orr_r(v31, v51);
						v54 = bic_r(v41, v53);
						v55 = any(&v54);
						if v55 {
							v59 = { let c0: R<2> = sub_r(v48, splat(1u32 as u32)); id9057f57e03d2139(cx, fp.wrapping_add(12288), v54[0], v54[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a6[2], a6[3], a8[0], a8[1], a9[0], a9[1], a10[0], a10[1], a11[0], a11[1], c0[0], c0[1], a12, a13) };
							v60 = v59;
							v61 = and_r(v54, v60);
							v62 = bsl_r(v61, v29, v52);
							v63 = orr_r(v53, v61);
							v64 = bic_r(v54, v63);
							v67 = bsl_r(v64, and_r(add_r(v29, splat(1u32 as u32)), v23), v29);
							(v70, v71, v72) = (v63, v67, v62);
							break 'b9;
						} else {
							(v70, v71, v72) = (v53, v29, v52);
							break 'b9;
						}
					}
					v73 = bic_r(v41, v70);
					v74 = any(&v73);
					if v74 {
						v76 = v28.wrapping_add(1u32);
						(v27, v28, v29, v30, v31) = (v73, v76, v71, v72, v70);
						continue 'l1;
					} else {
						(v34, v35) = (v70, v72);
						break 'b6;
					}
				} else {
					(v34, v35) = (v31, v30);
					break 'b6;
				}
			} else {
				(v34, v35) = (v31, v30);
				break 'b6;
			}
		}
		v36 = bic_r(v1, v34);
		return bsl_r(v36, splat(4294967295u32 as u32), v35);
	}
}

/// `consolidate_places_items_inner`, called.
pub(super) unsafe extern "C" fn i320f5490ff34fe95(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i54b59c1f0c1c3961(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_run_walk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i322742244a04cf16(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: bool, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v3: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v34: bool;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: bool;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v60: R<2>;
	let mut v51: R<4>;
	let mut v193: u64;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v62: u64;
	let mut v64: u64;
	let mut v65: u64;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v127: R<2>;
	let mut v112: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v131: u32;
	let mut v132: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: u64;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v152: R<4>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	'b3: {
		v3 = k;
		v26 = (((a0.wrapping_add(216u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(248u64) as u64)) as *const u32).read_unaligned();
		v29 = a0.wrapping_add(200u64);
		v30 = (fp as u64).wrapping_add(14336);
		core::ptr::copy((v29 as u64) as *const u8, (v30 as u64) as *mut u8, 56);
		v32 = (fp as u64).wrapping_add(14388);
		v33 = (((v32 as u64)) as *const u32).read_unaligned();
		v34 = (v33 == 2u32);
		if v34 {
			v36 = (fp as u64).wrapping_add(14380);
			v37 = (((v36 as u64)) as *const u32).read_unaligned();
			v38 = (v37 == 1u32);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v34;
			break 'b3;
		}
	}
	'b6: {
		if v41 {
			v43 = (fp as u64).wrapping_add(14376);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (v44 != 0u32);
			v48 = v45;
			break 'b6;
		} else {
			v48 = v41;
			break 'b6;
		}
	}
	'b9: {
		if v48 {
			v60 = splat(a7 as u32);
			break 'b9;
		} else {
			v51 = fla((fp as u64).wrapping_add(11264), 4);
			v193 = (fp as u64).wrapping_add(11264);
			{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v53 = { let c0: R<4> = splat64(a0 as u64); i5e50a733acc69f87(cx, fp.wrapping_add(14336), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], v193) };
			v55 = ceq_r(v53, splat(4294967295u32 as u32));
			v56 = and_r(v3, v55);
			v57 = bic_r(v3, v56);
			v58 = any(&v57);
			if v58 {
				v62 = (fp as u64).wrapping_add(19968);
				core::ptr::copy((v29 as u64) as *const u8, (v62 as u64) as *mut u8, 56);
				v64 = (((v62 as u64)) as *const u64).read_unaligned();
				v65 = (fp as u64).wrapping_add(20000);
				v66 = (((v65 as u64)) as *const u32).read_unaligned();
				v67 = add_r(splat(v66 as u32), a3);
				v71 = ldg_u32_o((0u64.wrapping_add((v64 as u64))) as *const u8, ix_on(v57, v67), 4);
				v72 = if29bf7ac1a461212(cx, fp.wrapping_add(22528), v57[0], v57[1], a0, v71[0], v71[1]);
				v74 = lda_u32(add64(v72, splat64(344u64 as u64)), v57);
				v75 = sub_r(v74, splat(1u32 as u32));
				v76 = i8de33ad058794304(cx, fp.wrapping_add(14336), v57[0], v57[1], a0);
				v79 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v57, v53), 1);
				(v82, v83, v84, v85, v86) = (v57, v79, v56, splat(a7 as u32), splat(a7 as u32));
				'l12: loop {
					'b17: {
						v87 = any(&v82);
						if v87 {
							v96 = cne_r(v83, splat(0u32 as u32));
							v97 = and_r(v82, v96);
							v98 = any(&v97);
							if v98 {
								'b22: {
									v101 = sub_r(v83, splat(1u32 as u32));
									v102 = { let c0: R<4> = splat64(a0 as u64); ia18f34e4a591d366(cx, fp.wrapping_add(14336), v97[0], v97[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v72[0], v72[1], v72[2], v72[3], v101[0], v101[1]) };
									v103 = v102;
									v104 = and_r(v97, v103);
									v105 = any(&v104);
									if v105 {
										if ((v76 != 0u64)) {
											{ let b = bits(&v104); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v76.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b22;
										} else {
											break 'b22;
										}
									} else {
										break 'b22;
									}
								}
								'b27: {
									v112 = lda_u64(add64(v72, splat64(600u64 as u64)), v97);
									v118 = lda_u32(add64(v72, add64(v112, mul64(splat64(4u64 as u64), cat_w(v101, R([vdupq_n_u32(0); 2]))))), v97);
									v120 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcleq_s32(vreinterpretq_s32_u32(v118.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
									v121 = and_r(v97, v120);
									v122 = bic_r(v97, v121);
									v123 = bic_r(v122, v84);
									v124 = any(&v123);
									if v124 {
										'b28: {
											core::ptr::copy((v29 as u64) as *const u8, (v30 as u64) as *mut u8, 56);
											v131 = (((v32 as u64)) as *const u32).read_unaligned();
											v132 = (v131 == 4u32);
											if v132 {
												v141 = (fp as u64).wrapping_add(14380);
												v142 = (((v141 as u64)) as *const u32).read_unaligned();
												v144 = bsl_r(v123, splat(if ((v142 == 1u32)) { u32::MAX } else { 0 }), splat(if v132 { u32::MAX } else { 0 }));
												v147 = v144;
												break 'b28;
											} else {
												v147 = splat(if v132 { u32::MAX } else { 0 });
												break 'b28;
											}
										}
										'b33: {
											v148 = v147;
											v149 = and_r(v123, v148);
											v150 = any(&v149);
											if v150 {
												v152 = i8cfc09f404f41556(cx, fp.wrapping_add(14336), v149[0], v149[1], v72[0], v72[1], v72[2], v72[3], v101[0], v101[1], v75[0], v75[1]);
												v155 = bsl_r(v149, lt64s(splat64(((v28 as i64)) as u64), v152), v147);
												v158 = v155;
												break 'b33;
											} else {
												v158 = v147;
												break 'b33;
											}
										}
										v159 = v158;
										v160 = and_r(v123, v159);
										v161 = orr_r(v121, v160);
										v162 = bic_r(v123, v161);
										v163 = bic_r(v162, v84);
										v164 = any(&v163);
										if v164 {
											v166 = { let c0: R<4> = splat64(a0 as u64); i10f57ebe734ee3be(cx, fp.wrapping_add(14336), v163[0], v163[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], a2[0], a2[1], v72[0], v72[1], v72[2], v72[3], v101[0], v101[1]) };
											v168 = ceq_r(v166, R([vdupq_n_u32(0); 2]));
											v169 = and_r(v163, v168);
											v170 = orr_r(v161, v169);
											v171 = bic_r(v163, v170);
											v172 = bic_r(v171, v84);
											v173 = any(&v172);
											if v173 {
												v177 = { let c0: R<2> = orr_r(v101, splat(2147483648u32 as u32)); let c1: R<2> = splat((1i64 as i32) as u32); idf30e65690ece755(cx, fp.wrapping_add(14336), v172[0], v172[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], c1[0], c1[1], a5, a6[0], a6[1], v85[0], v85[1]) };
												v178 = bsl_r(v172, v177, v85);
												if a4 {
													v181 = bsl_r(v172, v177, v86);
													v182 = orr_r(v84, v172);
													(v135, v136, v137) = (v182, v178, v181);
													break 'b27;
												} else {
													(v135, v136, v137) = (v84, v178, v86);
													break 'b27;
												}
											} else {
												(v135, v136, v137) = (v84, v85, v86);
												break 'b27;
											}
										} else {
											(v135, v136, v137) = (v84, v85, v86);
											break 'b27;
										}
									} else {
										(v135, v136, v137) = (v84, v85, v86);
										break 'b27;
									}
								}
								v138 = bic_r(v97, v135);
								v139 = any(&v138);
								if v139 {
									v185 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11264)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v187 = add_r(v185, mul_r(splat(4u32 as u32), v101));
									v190 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v138, v187), 1);
									(v82, v83, v84, v85, v86) = (v138, v190, v135, v136, v137);
									continue 'l12;
								} else {
									(v89, v90, v91) = (v135, v136, v137);
									break 'b17;
								}
							} else {
								(v89, v90, v91) = (v84, v85, v86);
								break 'b17;
							}
						} else {
							(v89, v90, v91) = (v84, v85, v86);
							break 'b17;
						}
					}
					v92 = bic_r(v57, v89);
					v93 = bsl_r(v92, v90, v91);
					v60 = v93;
					break 'b9;
				}
			} else {
				v60 = splat(a7 as u32);
				break 'b9;
			}
		}
	}
	return v60;
}

/// `po_added`, called.
pub(super) unsafe extern "C" fn i32b70fc9eeaa9168(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v42: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v49: R<4>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a0 as u64)) as *const u64).read_unaligned();
		v12 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v15 = i16646ffee51eed46(cx, fp.wrapping_add(2560), v2[0], v2[1], v10, 65536u64);
		v16 = v15.wrapping_add(v12);
		if ((v16 < v15)) {
			v21 = 18446744073709551615u64;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		v22 = ge64(splat64(4294967295u64 as u64), a2);
		v25 = and_r(v22, splat(if ((v21 <= 4294967295u64)) { u32::MAX } else { 0 }));
		v26 = and_r(v2, v25);
		v28 = shr64(mul64(a2, splat64(v21 as u64)), (16u64 as u32) % 64);
		v29 = bic_r(v2, v26);
		v30 = any(&v29);
		if v30 {
			v33 = ge64(a2, splat64(v21 as u64));
			v34 = bic_r(v29, v33);
			v35 = bsl_w(v34, splat64(v21 as u64), a2);
			v36 = bsl_w(v34, a2, splat64(v21 as u64));
			v38 = { let c0: R<4> = shr64(v35, (16u64 as u32) % 64); i361fa68a319969e2(cx, fp.wrapping_add(4096), v29[0], v29[1], c0[0], c0[1], c0[2], c0[3], v36[0], v36[1], v36[2], v36[3]) };
			v39 = bsl_w(v29, v38, v28);
			v42 = v39;
			break 'b6;
		} else {
			v42 = v28;
			break 'b6;
		}
	}
	v43 = add64(a1, v42);
	v45 = lt64(v43, a1);
	v46 = bic_r(v2, v45);
	v47 = bsl_w(v46, v43, splat64(18446744073709551615u64 as u64));
	v48 = i16646ffee51eed46(cx, fp.wrapping_add(2560), v2[0], v2[1], v14, 65536u64);
	v49 = add64(v47, splat64(v48 as u64));
	v51 = lt64(v49, v47);
	v52 = bic_r(v2, v51);
	return bsl_w(v52, v49, splat64(18446744073709551615u64 as u64));
}

/// `plan_order_patterns`'s chunk of every lane.
pub(super) unsafe fn i33197116d0d10a66(cx: Cx) {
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
	ia461fc2aeec63600(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

