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
pub(super) unsafe fn if791540ab5f778a0(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v106: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v138: bool;
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v232: R<1>;
	let mut v233: u32;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v461: u64;
	let mut v462: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v247: u32;
	let mut v315: R<2>;
	let mut v198: u32;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v266: bool;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v274: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v453: u32;
	let mut v209: u32;
	let mut v305: u32;
	let mut v280: u32;
	let mut v335: u32;
	let mut v336: u64;
	let mut v337: u32;
	let mut v338: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v222: u32;
	let mut v281: bool;
	let mut v345: R<1>;
	let mut v346: u32;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v287: R<1>;
	let mut v285: R<1>;
	let mut v349: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v293: R<1>;
	let mut v360: R<1>;
	let mut v361: R<2>;
	let mut v299: R<1>;
	let mut v297: R<1>;
	let mut v353: R<1>;
	let mut v354: u32;
	let mut v355: R<1>;
	let mut v356: R<2>;
	let mut v362: R<1>;
	let mut v363: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v303: R<1>;
	let mut v357: u32;
	let mut v445: u32;
	let mut v370: R<1>;
	let mut v371: R<2>;
	let mut v376: bool;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: bool;
	let mut v386: bool;
	let mut v437: u32;
	let mut v393: R<1>;
	let mut v391: R<1>;
	let mut v394: bool;
	let mut v397: R<1>;
	let mut v402: R<1>;
	let mut v400: i32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: bool;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v435: R<2>;
	v10 = k;
	v41 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(24576), v10);
	v69 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = i1589d6829c219f01(cx, fp.wrapping_add(24576), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i31c96e1c255d59d3(cx, fp.wrapping_add(24576), v10, v72);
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
			v114 = and_r(v10, v113);
			v115 = bic_r(v10, v114);
			v116 = any(&v115);
			if v116 {
				v119 = cne_r(v106, splat(0u32 as u32));
				v120 = and_r(v115, v119);
				v121 = orr_r(v114, v120);
				v122 = bic_r(v115, v121);
				v123 = any(&v122);
				if v123 {
					'b16: {
						v127 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v128 = i3da52405010071fc(cx, fp.wrapping_add(24576), v122, v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = i3da52405010071fc(cx, fp.wrapping_add(24576), v122, v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v138 = (v135 == 4u32);
						if v138 {
							'b17: {
								v142 = (((v131.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v142 == 0u32)) {
									break 'b17;
								} else {
									v154 = (((v131.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v154 != 0u32)) {
										break 'b17;
									} else {
										if v123 {
											v160 = (((v131.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v162 = (((v131.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v123 {
												if ((0u32 < v137)) {
													v165 = 0u32;
													'l36: loop {
														'b67: {
															'b47: {
																v166 = 8u32.wrapping_mul(v165);
																v171 = v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v198 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b76: {
																				if ((!v179)) {
																					v209 = 5u32;
																					break 'b76;
																				} else {
																					if ((4294967295u32.wrapping_sub(v178) <= v162)) {
																						v209 = 2u32;
																						break 'b76;
																					} else {
																						v209 = 7u32;
																						break 'b76;
																					}
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned(v209);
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
															if ((v160 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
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
														if v123 {
															v222 = v165.wrapping_add(1u32);
															if v123 {
																if ((v222 < v137)) {
																	v165 = v222;
																	continue 'l36;
																} else {
																	(v146, v147) = (v122, v121);
																	break 'b16;
																}
															} else {
																(v146, v147) = (v122, v121);
																break 'b16;
															}
														} else {
															(v146, v147) = (v122, v121);
															break 'b16;
														}
													}
												} else {
													(v146, v147) = (v122, v121);
													break 'b16;
												}
											} else {
												(v146, v147) = (v122, v121);
												break 'b16;
											}
										} else {
											(v146, v147) = (v122, v121);
											break 'b16;
										}
									}
								}
							}
							v150 = orr_r(v121, v122);
							(v146, v147) = (v41, v150);
							break 'b16;
						} else {
							(v146, v147) = (v122, v121);
							break 'b16;
						}
					}
					v148 = any(&v146);
					if v148 {
						'b29: {
							if v148 {
								(v232, v233, v234) = (v146, 0u32, splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v232);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245, v246) = (v232, 0u32, splat(0u32 as u32), splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v247 = i94f8f1d6a620abeb(cx, fp.wrapping_add(24576), v243, v128, v131, v244, v133, v135);
														if ((v247 != v233)) {
															(v260, v261) = (v245, v246);
															break 'b57;
														} else {
															v266 = any(&v243);
															if v266 {
																'b85: {
																	v274 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v244).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	if ((v274 != 6u32)) {
																		v280 = 1u32;
																		break 'b85;
																	} else {
																		v280 = 0u32;
																		break 'b85;
																	}
																}
																'b99: {
																	v281 = (v274 == 6u32);
																	if v281 {
																		v287 = splat(if v281 { u32::MAX } else { 0 });
																		break 'b99;
																	} else {
																		v285 = bsl_r(v243, splat(if ((v274 == 7u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
																		v287 = v285;
																		break 'b99;
																	}
																}
																'b107: {
																	v288 = v287;
																	v289 = bic_r(v243, v288);
																	v293 = bsl_r(v243, add_r(v245, add_r(splat(v280 as u32), bsl_r(v289, splat(0u32 as u32), splat(1u32 as u32)))), v245);
																	if v281 {
																		v299 = splat(if v281 { u32::MAX } else { 0 });
																		break 'b107;
																	} else {
																		v297 = bsl_r(v243, splat(if ((v274 == 7u32)) { u32::MAX } else { 0 }), splat(if v281 { u32::MAX } else { 0 }));
																		v299 = v297;
																		break 'b107;
																	}
																}
																v300 = v299;
																v301 = and_r(v243, v300);
																v303 = bsl_r(v301, add_r(v246, splat(1u32 as u32)), v246);
																(v260, v261) = (v293, v303);
																break 'b57;
															} else {
																(v260, v261) = (v245, v246);
																break 'b57;
															}
														}
													}
													v262 = bic_r(v243, v147);
													v263 = any(&v262);
													if v263 {
														v305 = v244.wrapping_add(1u32);
														if v263 {
															if ((v305 < v137)) {
																(v243, v244, v245, v246) = (v262, v305, v260, v261);
																continue 'l42;
															} else {
																(v250, v251) = (v261, v260);
																break 'b39;
															}
														} else {
															(v250, v251) = (v261, v260);
															break 'b39;
														}
													} else {
														(v250, v251) = (v261, v260);
														break 'b39;
													}
												}
											} else {
												(v250, v251) = (splat(0u32 as u32), splat(0u32 as u32));
												break 'b39;
											}
										} else {
											(v250, v251) = (splat(0u32 as u32), splat(0u32 as u32));
											break 'b39;
										}
									}
									'b52: {
										v252 = bic_r(v232, v147);
										v253 = any(&v252);
										if v253 {
											'b60: {
												if v138 {
													(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v233)) as u64))) as u64)) as *mut u32).write_unaligned((words1(v250)[last(&v252)] as u32));
													break 'b60;
												} else {
													break 'b60;
												}
											}
											v325 = ceq_r(v251, splat(0u32 as u32));
											v326 = and_r(v252, v325);
											v327 = bic_r(v252, v326);
											v328 = bic_r(v327, v147);
											v329 = any(&v328);
											if v329 {
												v335 = (((v80.wrapping_add((((2u32.wrapping_add(v233) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
												v336 = i3da52405010071fc(cx, fp.wrapping_add(24576), v328, v66, v335);
												v337 = (words1(v251)[first(&v328) & 7] as u32);
												v338 = i5afad93c8486438c(cx, fp.wrapping_add(24576), v328, v336, v337);
												v340 = ceq_r(v338, splat(4294967295u32 as u32));
												v341 = bic_r(v328, v340);
												v342 = bsl_r(v341, v338, splat(268435455u32 as u32));
												if v329 {
													(v345, v346, v347, v348) = (v328, 0u32, v342, v234);
													'l96: loop {
														'b106: {
															v349 = any(&v345);
															if v349 {
																if ((0u32 < v137)) {
																	(v353, v354, v355, v356) = (v345, 0u32, v347, v348);
																	'l108: loop {
																		'b115: {
																			v357 = i94f8f1d6a620abeb(cx, fp.wrapping_add(24576), v353, v128, v131, v354, v133, v135);
																			if ((v357 != v233)) {
																				(v370, v371) = (v355, v356);
																				break 'b115;
																			} else {
																				v376 = any(&v353);
																				if v376 {
																					'b126: {
																						v378 = 8u32.wrapping_mul(v354);
																						v384 = (((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
																						v385 = (v384 != 6u32);
																						v386 = (v384 == 6u32);
																						if v386 {
																							v393 = splat(if v386 { u32::MAX } else { 0 });
																							break 'b126;
																						} else {
																							v391 = bsl_r(v353, splat(if ((v384 == 7u32)) { u32::MAX } else { 0 }), splat(if v386 { u32::MAX } else { 0 }));
																							v393 = v391;
																							break 'b126;
																						}
																					}
																					'b131: {
																						v394 = (v346 != 0u32);
																						if v394 {
																							v397 = and_r(ceq_r(v393, R([vdupq_n_u32(0); 1])), splat(1));
																							v402 = v397;
																							break 'b131;
																						} else {
																							v400 = (((!v385)) as i32);
																							v402 = splat(v400 as u32);
																							break 'b131;
																						}
																					}
																					v404 = cne_r(v402, R([vdupq_n_u32(0); 1]));
																					v405 = and_r(v353, v404);
																					v406 = bic_r(v353, v405);
																					v407 = bic_r(v406, v147);
																					v408 = any(&v407);
																					if v408 {
																						'b139: {
																							'b138: {
																								if v394 {
																									if v385 {
																										(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(6u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v407)] as u32));
																										break 'b139;
																									} else {
																										break 'b138;
																									}
																								} else {
																									break 'b138;
																								}
																							}
																							(((v131.wrapping_add(((480u32.wrapping_add(4u32.wrapping_mul(v378.wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v355)[last(&v407)] as u32));
																							break 'b139;
																						}
																						v430 = cne_r(v355, splat(268435455u32 as u32));
																						v431 = and_r(v407, v430);
																						v433 = bsl_r(v431, add_r(v355, splat(1u32 as u32)), v355);
																						v435 = bsl_w(v431, add64(v356, splat64(1u64 as u64)), v356);
																						(v370, v371) = (v433, v435);
																						break 'b115;
																					} else {
																						(v370, v371) = (v355, v356);
																						break 'b115;
																					}
																				} else {
																					(v370, v371) = (v355, v356);
																					break 'b115;
																				}
																			}
																		}
																		v372 = bic_r(v353, v147);
																		v373 = any(&v372);
																		if v373 {
																			v437 = v354.wrapping_add(1u32);
																			if v373 {
																				if ((v437 < v137)) {
																					(v353, v354, v355, v356) = (v372, v437, v370, v371);
																					continue 'l108;
																				} else {
																					(v360, v361) = (v370, v371);
																					break 'b106;
																				}
																			} else {
																				(v360, v361) = (v370, v371);
																				break 'b106;
																			}
																		} else {
																			(v360, v361) = (v370, v371);
																			break 'b106;
																		}
																	}
																} else {
																	(v360, v361) = (v347, v348);
																	break 'b106;
																}
															} else {
																(v360, v361) = (v347, v348);
																break 'b106;
															}
														}
														v362 = bic_r(v345, v147);
														v363 = any(&v362);
														if v363 {
															v445 = v346.wrapping_add(1u32);
															if v363 {
																if ((v445 < 2u32)) {
																	(v345, v346, v347, v348) = (v362, v445, v360, v361);
																	continue 'l96;
																} else {
																	v315 = v361;
																	break 'b52;
																}
															} else {
																v315 = v361;
																break 'b52;
															}
														} else {
															v315 = v361;
															break 'b52;
														}
													}
												} else {
													v315 = v234;
													break 'b52;
												}
											} else {
												v315 = v234;
												break 'b52;
											}
										} else {
											v315 = v234;
											break 'b52;
										}
									}
									if v253 {
										v453 = v233.wrapping_add(1u32);
										if v253 {
											if ((v453 < 8u32)) {
												(v232, v233, v234) = (v252, v453, v315);
												continue 'l28;
											} else {
												v237 = v315;
												break 'b29;
											}
										} else {
											v237 = v315;
											break 'b29;
										}
									} else {
										v237 = v315;
										break 'b29;
									}
								}
							} else {
								v237 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v238 = bic_r(v146, v147);
						v239 = any(&v238);
						if v239 {
							v461 = v131.wrapping_add(344u64);
							v462 = (((v461 as u64)) as *const u64).read_unaligned();
							(((v461 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v462 as u64), v237))[last(&v238)] as u64));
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

/// `wave_semi_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7af755cced38e7d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v11: R<1>;
	let mut v54: u64;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v67: u32;
	let mut v71: u32;
	let mut v75: u64;
	let mut v78: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: R<1>;
	let mut v106: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v124: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v142: u32;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u32;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v167: u64;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: u32;
	let mut v179: u64;
	let mut v182: u64;
	let mut v183: bool;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: R<2>;
	let mut v191: R<2>;
	let mut v192: R<1>;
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
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: u64;
	let mut v206: u32;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	v11 = k;
	v54 = 0u64;
	v57 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3 as u64)) as *const u32).read_unaligned();
	v61 = (fp as u64).wrapping_add(7936);
	v62 = (fp as u64).wrapping_add(13568);
	i55014eab7f2cb483(cx, fp.wrapping_add(27136), v11);
	v64 = (fp as u64).wrapping_add(44032);
	core::ptr::copy((v64 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	core::ptr::copy((v62 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	v67 = i1589d6829c219f01(cx, fp.wrapping_add(27136), v11, a27);
	if ((v67 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v71 = i31c96e1c255d59d3(cx, fp.wrapping_add(27136), v11, v67);
			v75 = a1.wrapping_add((((v67.wrapping_mul(v57) as u64)).wrapping_mul(4u64)));
			v78 = a2.wrapping_add(((v67.wrapping_mul(v59) as u64)));
			v84 = ((v67.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v85 = a4.wrapping_add(v84);
			v86 = a5.wrapping_add(v84);
			v88 = (((v86.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v89 = (v88 != 0u32);
			if v89 {
				v96 = v89;
				break 'b5;
			} else {
				v93 = (((v86.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v94 = (v93 != 0u32);
				v96 = v94;
				break 'b5;
			}
		}
		if v96 {
			return ;
		} else {
			v101 = add_r(splat(a27.wrapping_sub(v71).wrapping_mul(8u32) as u32), a28);
			v106 = (((v85.wrapping_add((((0u32.wrapping_add(v60) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v101, splat(v106 as u32));
			v109 = and_r(v11, v108);
			v110 = bic_r(v11, v109);
			v111 = any(&v110);
			if v111 {
				v114 = (((v75.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v115 = i3da52405010071fc(cx, fp.wrapping_add(27136), v110, v61, v114);
				v117 = (((v75.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v118 = i3da52405010071fc(cx, fp.wrapping_add(27136), v110, v61, v117);
				v120 = (((v118.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v124 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v120 as u32), v101), splat(3u32 as u32))));
				v127 = ldg_u32_o((0u64.wrapping_add((v118 as u64))) as *const u8, ix_on(v110, v124), 1);
				v128 = (((v78 as u64)) as *const u32).read_unaligned();
				v131 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v127.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(3u32 as u32));
				v132 = and_r(v110, v131);
				v133 = orr_r(v109, v132);
				v134 = bic_r(v110, v133);
				v135 = any(&v134);
				if v135 {
					v138 = v75.wrapping_add(20u64);
					v139 = (((v138 as u64)) as *const u32).read_unaligned();
					v140 = i3da52405010071fc(cx, fp.wrapping_add(27136), v134, v61, v139);
					v141 = v78.wrapping_add(8u64);
					v142 = (((v141 as u64)) as *const u32).read_unaligned();
					v143 = ifc6f336daec4f95e(cx, fp.wrapping_add(27136), v134, v115, v140, v118, v101, v128, 3u32, v142);
					v145 = ceq_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v134, v145);
					v147 = orr_r(v133, v146);
					v148 = bic_r(v134, v147);
					v149 = any(&v148);
					if v149 {
						'b16: {
							v152 = (fp as u64).wrapping_add(21248);
							v153 = v75.wrapping_add(24u64);
							v154 = (((v153 as u64)) as *const u32).read_unaligned();
							v155 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v154);
							v157 = (((v75.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							v158 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v157);
							v160 = (((v78.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v161 = (((v141 as u64)) as *const u32).read_unaligned();
							v163 = (((v75.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
							v164 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v163);
							v165 = (fp as u64).wrapping_add(23040);
							i6ae44a80434143d0(cx, fp.wrapping_add(27136), v148, v75, v155, v158, 8u32, v160, v161, v164);
							v167 = (fp as u64).wrapping_add(30720);
							core::ptr::copy((v167 as u64) as *const u8, (v165 as u64) as *mut u8, 56);
							core::ptr::copy((v165 as u64) as *const u8, (v152 as u64) as *mut u8, 56);
							v170 = i10af047959be7e1d(cx, fp.wrapping_add(27136), v148, splat64(v115 as u64), v118, v101, v128);
							v171 = v170;
							v172 = and_r(v148, v171);
							v173 = bic_r(v148, v171);
							v174 = any(&v172);
							if v174 {
								v178 = (((v75.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
								v179 = i3da52405010071fc(cx, fp.wrapping_add(27136), v172, v61, v178);
								v182 = v179;
								break 'b16;
							} else {
								v182 = v54;
								break 'b16;
							}
						}
						'b19: {
							v183 = any(&v173);
							if v183 {
								v186 = (((v75.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v187 = i3da52405010071fc(cx, fp.wrapping_add(27136), v173, v61, v186);
								v188 = bsl_w(v173, splat64(v187 as u64), splat64(v182 as u64));
								v191 = v188;
								break 'b19;
							} else {
								v191 = splat64(v182 as u64);
								break 'b19;
							}
						}
						v192 = and_r(v127, splat(268435455u32 as u32));
						v193 = v75.wrapping_add(8u64);
						v194 = (((v193 as u64)) as *const u32).read_unaligned();
						v195 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v194);
						v196 = v75.wrapping_add(12u64);
						v197 = (((v196 as u64)) as *const u32).read_unaligned();
						v198 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v197);
						v199 = (((v138 as u64)) as *const u32).read_unaligned();
						v200 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v199);
						v201 = (((v153 as u64)) as *const u32).read_unaligned();
						v202 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v201);
						v203 = i45acbc3d37bebb9e(cx, fp.wrapping_add(27136), v148, v61, v115, v195, v198, v200, v202, v152, v118, v101, v143, 3u32);
						v204 = (((v193 as u64)) as *const u32).read_unaligned();
						v205 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v204);
						v206 = (((v196 as u64)) as *const u32).read_unaligned();
						v207 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v206);
						v208 = (((v138 as u64)) as *const u32).read_unaligned();
						v209 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v208);
						v210 = (((v153 as u64)) as *const u32).read_unaligned();
						v211 = i3da52405010071fc(cx, fp.wrapping_add(27136), v148, v61, v210);
						v212 = i77b1042cd0cc3cfb(cx, fp.wrapping_add(27136), v148, splat64(v61 as u64), splat64(v115 as u64), splat64(v205 as u64), splat64(v207 as u64), splat64(v209 as u64), splat64(v211 as u64), splat64(v152 as u64), splat64(v118 as u64), v101, v143, 3u32, v191, v192);
						v213 = add_r(v192, v212);
						(v215, v216) = (v148, v213);
						'l20: loop {
							v217 = any(&v215);
							if v217 {
								v221 = clt_r(v216, add_r(v192, v203));
								v222 = and_r(v215, v221);
								v223 = any(&v222);
								if v223 {
									i761f321b1fe3059d(cx, fp.wrapping_add(27136), v222, v191, v216);
									v227 = bic_r(v222, v147);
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

/// `ch_item_reads`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7b0f541c4f7f982(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v19: bool;
	let mut v21: u32;
	let mut v24: u32;
	let mut v28: u32;
	let mut v29: u64;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v48: bool;
	let mut v57: bool;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u32;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v87: u32;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v103: R<1>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: R<1>;
	let mut v112: u32;
	let mut v114: u32;
	let mut v117: u32;
	'b3: {
		v3 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v19 = false;
		v21 = 2560u32.wrapping_add(24u32.wrapping_mul(a2));
		v24 = (((a0.wrapping_add(((v21 as u64))) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = (fp as u64).wrapping_add(1792);
		v33 = (((a0.wrapping_add(((v21.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		(((v29 as u64)) as *mut u32).write_unaligned(v33);
		v36 = (((a0.wrapping_add(584u64) as u64)) as *const u32).read_unaligned();
		v40 = (((a0.wrapping_add(((v21.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		v42 = v36.wrapping_add(168u32.wrapping_mul(v40));
		v47 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24)) as u64))) as u64)) as *const u32).read_unaligned();
		v48 = i1e81aed5f8ecaffb(cx, fp.wrapping_add(4096), v3, a0, v47, a3);
		if v48 {
			v57 = true;
			break 'b3;
		} else {
			'b7: {
				v51 = (((v29 as u64)) as *const u32).read_unaligned();
				v52 = ic0efff5d382eb14f(cx, fp.wrapping_add(4096), v3, a0, v42, v51);
				v53 = v28.wrapping_sub(v52);
				v54 = (((v29 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v54)) {
					(v59, v60, v61, v62) = (0u32, v53, v11, v19);
					'l6: loop {
						'b13: {
							'b12: {
								v64 = v42.wrapping_add(168u32.wrapping_mul(v59));
								v68 = (((a0.wrapping_add(((v64.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
								v72 = (((a0.wrapping_add(((v64.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v68 > 0u32)) {
									v87 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24.wrapping_add(v60))) as u64))) as u64)) as *const u32).read_unaligned();
									v88 = i1e81aed5f8ecaffb(cx, fp.wrapping_add(4096), v3, a0, v87, a3);
									if v88 {
										v91 = orr_r(v61, v3);
										(v103, v104, v105) = (v91, v60, true);
										break 'b13;
									} else {
										break 'b12;
									}
								} else {
									break 'b12;
								}
							}
							v100 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(v24.wrapping_add(v60).wrapping_add(v68))) as u64))) as u64)) as *const u32).read_unaligned();
							v101 = i1e81aed5f8ecaffb(cx, fp.wrapping_add(4096), v3, a0, v100, a3);
							if v101 {
								v109 = orr_r(v61, v3);
								(v103, v104, v105) = (v109, v60, true);
								break 'b13;
							} else {
								v112 = v60.wrapping_add(v68.wrapping_add(v72));
								(v103, v104, v105) = (v61, v112, v62);
								break 'b13;
							}
						}
						v106 = bic_r(v3, v103);
						v107 = any(&v106);
						if v107 {
							v114 = v59.wrapping_add(1u32);
							if v107 {
								v117 = (((v29 as u64)) as *const u32).read_unaligned();
								if ((v114 < v117)) {
									(v59, v60, v61, v62) = (v114, v104, v103, v105);
									continue 'l6;
								} else {
									(v75, v76) = (v103, v105);
									break 'b7;
								}
							} else {
								(v75, v76) = (v103, v105);
								break 'b7;
							}
						} else {
							(v75, v76) = (v103, v105);
							break 'b7;
						}
					}
				} else {
					(v75, v76) = (v11, v19);
					break 'b7;
				}
			}
			v77 = bic_r(v3, v75);
			v78 = if any(&v77) { false } else { v76 };
			v57 = v78;
			break 'b3;
		}
	}
	return v57;
}

/// `ch_pv_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if7e87785733b99ad(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v18: u32;
	let mut v19: i64;
	let mut v21: i64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v18 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a2 as u64)) as *const i64).read_unaligned();
		v21 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v23 = ceq_r(a3, splat(4294967294u32 as u32));
		v24 = and_r(v0, v23);
		v25 = any(&v24);
		if v25 {
			v30 = (((a1.wrapping_add(((v18.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			v31 = (v30.count_ones() as u32);
			(v34, v35) = (v24, v31);
			break 'b3;
		} else {
			(v34, v35) = (v6, v9);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v0, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = i1058d29fce7847d1(cx, fp.wrapping_add(10240), v36, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
				v41 = cne_r(v39, splat(4294967295u32 as u32));
				v42 = and_r(v36, v41);
				v43 = any(&v42);
				if v43 {
					v48 = add_r(v39, splat(12u32 as u32));
					v51 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v42, v48), 1);
					v53 = bsl_r(v42, add_r(v51, splat(1u32 as u32)), splat(v35 as u32));
					v54 = orr_r(v34, v42);
					(v57, v58) = (v54, v53);
					break 'b9;
				} else {
					(v57, v58) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v59 = bic_r(v36, v57);
			v60 = any(&v59);
			if v60 {
				v62 = add64(a0, splat64(180u64 as u64));
				v63 = lda_u32(v62, v59);
				v64 = i59dd7146e4432b86(cx, fp.wrapping_add(17920), v59, a0, v63, a3, splat(2u32 as u32));
				v65 = lda_u32(v62, v59);
				v66 = i59dd7146e4432b86(cx, fp.wrapping_add(17920), v59, a0, v65, a3, splat(3u32 as u32));
				v67 = i5cb8b6092f98e5bd(cx, fp.wrapping_add(10240), v59, a0, splat64(v19 as u64), splat64(v21 as u64), v64, v66);
				v68 = bsl_r(v59, v67, v58);
				v46 = v68;
				break 'b8;
			} else {
				v46 = v58;
				break 'b8;
			}
		} else {
			v46 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v46;
}

/// `rel_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8623cc204460d79(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v26: u64;
	let mut v30: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	'b3: {
		v1 = k;
		v16 = a0.wrapping_add(((a1 as u64))).wrapping_add(16u64);
		v17 = (a2 == 4294967295u32);
		if v17 {
			v21 = 0u32;
			break 'b3;
		} else {
			v21 = a2;
			break 'b3;
		}
	}
	'b6: {
		(((v16 as u64)) as *mut u16).write_unaligned(((v21 as u16)));
		v26 = a0.wrapping_add(((a1.wrapping_add(32u32) as u64)));
		if v17 {
			v30 = 0u32;
			break 'b6;
		} else {
			v30 = 1u32;
			break 'b6;
		}
	}
	(((v26 as u64)) as *mut u32).write_unaligned(v30);
	(((a0.wrapping_add(((a1.wrapping_add(36u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	v38 = a0.wrapping_add(((a1.wrapping_add(12u32) as u64)));
	v43 = (((a0.wrapping_add(((a1.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v43);
	v47 = a0.wrapping_add(((a1.wrapping_add(4u32) as u64)));
	v48 = (((v47 as u64)) as *const u32).read_unaligned();
	(((v47 as u64)) as *mut u32).write_unaligned(((v48 | 1u32)));
	return ;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if873a0907899c359(cx: &Cx, fp: *mut u8, k: R<1>, a1: R<2>, a2: u32) -> R<1> {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v56: R<1>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32_o(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i8a3453f79200937f(cx, fp.wrapping_add(0), v4, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `delta_wide_grid`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8b3e8c18ebdcca6(cx: &Cx, fp: *mut u8, k: R<1>) {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8c0699a70bbb091(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v40: R<1>;
	v1 = k;
	v9 = 0u64;
	v13 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(24u32);
	v17 = (((a0.wrapping_add(((v14 as u64))) as u64)) as *const u32).read_unaligned();
	v19 = (((v17 as i32)) as u32);
	v21 = (v14 & ((18446744073709551608u64 as u32)));
	v23 = v21.wrapping_add(v19.wrapping_mul(8u32));
	v25 = v23.wrapping_add(a3.wrapping_mul(776u32));
	(v27, v28, v29) = (v1, v1, splat64(v9 as u64));
	'l1: loop {
		v30 = any(&v27);
		if v30 {
			v32 = iota(cx.lid0 % 32);
			v33 = (words1(v32)[first(&v27) & 7] as u32);
			v35 = ceq_r(v32, splat(v33 as u32));
			v36 = and_r(v27, v35);
			v37 = (words1(a2)[first(&v36) & 7] as u32);
			v38 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `rr_lang_name`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if8f9b17efa3d335f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v3: R<1>;
	let mut v11: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u64;
	let mut v21: u64;
	let mut v29: u32;
	let mut v32: u32;
	let mut v35: u64;
	let mut v40: u32;
	let mut v43: u64;
	let mut v45: u64;
	'b3: {
		v3 = k;
		v11 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a0.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		v15 = 336u32.wrapping_add(4u32.wrapping_mul(v11));
		v17 = v15.wrapping_add(4u32.wrapping_mul(v13));
		v18 = (fp as u64).wrapping_add(1536);
		core::ptr::write_bytes((v18 as u64) as *mut u8, 0, 24);
		(((v18 as u64)) as *mut u64).write_unaligned(a0);
		v21 = (fp as u64).wrapping_add(1544);
		if ((a1 > 0u32)) {
			v29 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v32 = v29;
			break 'b3;
		} else {
			v32 = 0u32;
			break 'b3;
		}
	}
	(((v21 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v32));
	v35 = (fp as u64).wrapping_add(1548);
	v40 = (((a0.wrapping_add(((v15.wrapping_add(4u32.wrapping_mul(a1)) as u64))) as u64)) as *const u32).read_unaligned();
	(((v35 as u64)) as *mut u32).write_unaligned(v17.wrapping_add(v40));
	v43 = (fp as u64).wrapping_add(1552);
	(((v43 as u64)) as *mut u8).write_unaligned((false as u8));
	v45 = (fp as u64).wrapping_add(2560);
	core::ptr::copy((v18 as u64) as *const u8, (v45 as u64) as *mut u8, 24);
	return ;
}

/// `wv_chain_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if95a6764a7549012(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v17: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v36: R<1>;
	'b3: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v1);
			v22 = lda_u32_o(add64(a0, cat_w(add_r(v17, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = lda_u32_o(add64(a0, cat_w(add_r(v22, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v28 = ceq_r(v26, splat(3u32 as u32));
			v29 = bic_r(v1, v28);
			v31 = ceq_r(v26, splat(4u32 as u32));
			v32 = bic_r(v29, v31);
			v34 = bsl_r(v29, bsl_r(v32, splat(0u32 as u32), splat(2u32 as u32)), splat(1u32 as u32));
			v38 = v34;
			break 'b3;
		} else {
			v36 = ia021d85ae1a0d995(cx, fp.wrapping_add(0), v1, v10, a1);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `ch_agg_result`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if970083471bfde99(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v33: R<1>;
	let mut v51: R<2>;
	let mut v52: i64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	v2 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v14 = false;
	v16 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v17 = fla((fp as u64).wrapping_add(7936), 376);
	v18 = fla((fp as u64).wrapping_add(19968), 376);
	id47b7467b654d603(cx, fp.wrapping_add(33280), v2, a0, a2, a3);
	v20 = fla((fp as u64).wrapping_add(52736), 376);
	cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(52736), &v2, 376);
	cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(19968), &v2, 376);
	v23 = i05aaad8d29f16f2f(cx, fp.wrapping_add(33280), v2, v17);
	(v25, v26, v27, v28) = (v2, v23, v8, splat(if v14 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v25);
			if v29 {
				v37 = cne_r(v26, splat(4294967295u32 as u32));
				v38 = and_r(v25, v37);
				v39 = any(&v38);
				if v39 {
					'b11: {
						v42 = i7229531ef0fd6043(cx, fp.wrapping_add(33280), v38, a0, a1, v26);
						v44 = ceq_r(v42, R([vdupq_n_u32(0); 1]));
						v45 = and_r(v38, v44);
						v46 = bic_r(v38, v45);
						v47 = bic_r(v46, v27);
						v48 = any(&v47);
						if v48 {
							'b12: {
								v51 = i71f9f898b0451e24(cx, fp.wrapping_add(40960), v47, a0, splat(v16 as u32), v26, splat(2u32 as u32));
								v52 = ((-1i64 as i32) as i64);
								v53 = ib1a62b5e73ffe081(cx, fp.wrapping_add(33280), v47, a0, a2, a3, v51, v52, v52);
								v54 = cne_r(v53, splat(4294967295u32 as u32));
								v55 = v54;
								v56 = and_r(v47, v55);
								v57 = any(&v56);
								if v57 {
									v65 = cat_w(v53, R([vdupq_n_u32(0); 1]));
									v66 = fla((fp as u64).wrapping_add(32512), 8);
									v67 = id708ee14b04b019d(cx, fp.wrapping_add(33280), v56, splat64(a0 as u64), a2, v65, v66);
									v69 = bsl_r(v56, ceq_r(v67, splat(1u32 as u32)), v54);
									v72 = v69;
									break 'b12;
								} else {
									v72 = v54;
									break 'b12;
								}
							}
							v73 = v72;
							v74 = and_r(v47, v73);
							v75 = fla((fp as u64).wrapping_add(32512), 8);
							v76 = ld64n((fp as u64).wrapping_add(32512) as u64);
							v79 = and_r(v72, eq64(v76, a4));
							v80 = and_r(v47, v79);
							v81 = bsl_r(v80, splat(if true { u32::MAX } else { 0 }), v28);
							v82 = orr_r(v27, v80);
							(v60, v61) = (v82, v81);
							break 'b11;
						} else {
							(v60, v61) = (v27, v28);
							break 'b11;
						}
					}
					v62 = bic_r(v38, v60);
					v63 = any(&v62);
					if v63 {
						v84 = i05aaad8d29f16f2f(cx, fp.wrapping_add(33280), v62, v17);
						(v25, v26, v27, v28) = (v62, v84, v60, v61);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v61);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		v33 = bic_r(v2, v31);
		return bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
	}
}

/// `packed_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if988773aa5d8810d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v25: R<2>;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: i64;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v5 = k;
		v10 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v5, a0, a2);
		v12 = (((v10.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v15 = id1215238619274fe(cx, fp.wrapping_add(2560), v5, v10, a1);
			v25 = v15;
			break 'b3;
		} else {
			v17 = if9e48d189e19fa0e(cx, fp.wrapping_add(2560), v5, a0, 0u32);
			v18 = id1215238619274fe(cx, fp.wrapping_add(2560), v5, v17, a1);
			v20 = i1f6331b30877e7b0(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(8u64), a1);
			v22 = (((v10.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			if ((v22 == 0u32)) {
				v27 = add64(v20, v18);
				v25 = v27;
				break 'b3;
			} else {
				v30 = i1f6331b30877e7b0(cx, fp.wrapping_add(2560), v5, v10.wrapping_add(72u64), a1);
				v31 = (v22 as i64);
				v35 = add64(v30, and_r(v18, splat64((((1i64 as i64).wrapping_shl(v31 as u32)).wrapping_sub((1i64 as i64))) as u64)));
				v38 = add64(v20, sar64(v18, (v31 as u32) % 64));
				v39 = (v22 as u64);
				v40 = shl64(v38, (v39 as u32) % 64);
				v43 = orr_r(v40, v35);
				v25 = v43;
				break 'b3;
			}
		}
	}
	return v25;
}

/// `packed_col`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn if9e48d189e19fa0e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v3: R<1>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v18.wrapping_add(((a1.wrapping_mul(136u32) as u64)));
}

/// `ch_ctx_var`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa221bca07a11b32(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v29: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v31: R<1>;
	let mut v55: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v45: R<2>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v20 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v0);
			(v26, v27, v28) = (v0, 0u32, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v48 = clt_r(splat(v27 as u32), a2);
						v49 = and_r(v26, v48);
						v50 = any(&v49);
						if v50 {
							v55 = bsl_r(v49, and_r(v28, sub_r(v28, splat(1u32 as u32))), v28);
							if v50 {
								v58 = v27.wrapping_add(1u32);
								(v26, v27, v28) = (v49, v58, v55);
								continue 'l3;
							} else {
								v31 = v55;
								break 'b9;
							}
						} else {
							v31 = v28;
							break 'b9;
						}
					} else {
						v31 = v28;
						break 'b9;
					}
				}
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = bic_r(v0, v33);
				v37 = R(core::array::from_fn(|r| vclzq_u32(and_r(v31, sub_r(splat(0u32 as u32), v31)).0[r])));
				v39 = bsl_r(v34, sub_r(splat(31u32 as u32), v37), splat(32u32 as u32));
				v40 = add_r(a1, splat(40u32 as u32));
				v45 = lda_u64_o(add64(a0, cat_w(add_r(v40, mul_r(splat(8u32 as u32), v39)), R([vdupq_n_u32(0); 1]))), v0);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i91800b03fa4ca99c(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa2cd639cc5f915a(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = if4b5d0c3882698eb(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `phase_pstarts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa53a55e35dc345e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v0: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	'b3: {
		v0 = k;
		v8 = lda_u64(a1, v0);
		v10 = lda_u32(add64(a1, splat64(52u64 as u64)), v0);
		v14 = add64(v8, cat_w(add_r(v10, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = ieedf3b0a2caaa61f(cx, fp.wrapping_add(9728), v17, a0, a1, a2);
			v22 = ieedf3b0a2caaa61f(cx, fp.wrapping_add(9728), v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
			v24 = bsl_r(v17, ne64(v20, v22), v15);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v15;
			break 'b3;
		}
	}
	v28 = v27;
	v29 = bic_r(v0, v28);
	sta_u32_o(v14, v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)));
	return ;
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifa9d1193c4f3d6bd(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	i55014eab7f2cb483(cx, fp.wrapping_add(20480), v6);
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
				v60 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `sk_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifad20ba986b3de04(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v8: R<1>;
	let mut v24: R<2>;
	let mut v434: u64;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v45: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v49: u32;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v59: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v71: u32;
	let mut v79: R<2>;
	let mut v80: u32;
	let mut v103: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v115: u32;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: bool;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v145: R<1>;
	let mut v146: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v141: bool;
	let mut v149: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v197: R<2>;
	let mut v206: R<1>;
	let mut v207: u64;
	let mut v208: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v168: R<2>;
	let mut v172: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v212: bool;
	let mut v204: bool;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v422: bool;
	let mut v180: u64;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: bool;
	let mut v426: R<2>;
	let mut v431: R<1>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v217: R<1>;
	let mut v219: R<2>;
	let mut v277: R<1>;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v283: bool;
	let mut v275: bool;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: bool;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v320: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v289: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v346: R<1>;
	let mut v347: u64;
	let mut v348: R<2>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v327: u64;
	let mut v351: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v259: u64;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v368: R<2>;
	let mut v370: R<2>;
	let mut v371: bool;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v375: R<1>;
	let mut v378: R<1>;
	let mut v395: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: bool;
	let mut v388: R<2>;
	let mut v392: u64;
	'b5: {
		v8 = k;
		v24 = fla((fp as u64).wrapping_add(1024), 4);
		v434 = (fp as u64).wrapping_add(1024);
		{ let v: R<2> = a0; let lo: R<1> = R(core::array::from_fn(|r| v.0[r])); let hi: R<1> = R(core::array::from_fn(|r| v.0[r + 1])); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v8, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v8, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1024)).wrapping_add(128) as *mut u32).add(8 * r), w.0[r]); } } }
		v26 = fla((fp as u64).wrapping_add(1280), 4);
		{ let v = a1; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v28 = fla((fp as u64).wrapping_add(1408), 4);
		{ let v = a2; { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(1408)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
		v30 = fla((fp as u64).wrapping_add(1536), 4);
		{ let v = and_r(splat(if true { u32::MAX } else { 0 }), splat(1)); stj_u8(v8, v, |j| (((fp as u64).wrapping_add(1536)).wrapping_add(0).wrapping_add(j as u64 * 4)) as *mut u8); }
		v32 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(5632), v8, v434);
		v35 = cne_r(v32, splat(1u32 as u32));
		v36 = and_r(v8, v35);
		v37 = bic_r(v8, v36);
		v38 = any(&v37);
		if v38 {
			'b7: {
				v40 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(5632), v37, v434);
				v41 = v40;
				v42 = ie2464530c675469e(cx, fp.wrapping_add(5632), v37, v434);
				if v38 {
					(v47, v48, v49) = (splat64(0u64 as u64), splat(0u32 as u32), 0u32);
					'l6: loop {
						v50 = i30d0208b6a7a5ad5(cx, fp.wrapping_add(5632), v37, v434);
						v51 = v50;
						v53 = cgt_r(v51, splat(40u32 as u32));
						v54 = bic_r(v37, v53);
						v59 = add64(v47, bsl_w(v54, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(sub_r(splat(40u32 as u32), v51), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(0u64 as u64)));
						v61 = ceq_r(v51, splat(0u32 as u32));
						v62 = bic_r(v37, v61);
						v64 = add_r(v48, bsl_r(v62, splat(0u32 as u32), splat(1u32 as u32)));
						if v38 {
							v71 = v49.wrapping_add(1u32);
							if v38 {
								if ((v71 < 256u32)) {
									(v47, v48, v49) = (v59, v64, v71);
									continue 'l6;
								} else {
									(v66, v67) = (v59, v64);
									break 'b7;
								}
							} else {
								(v66, v67) = (v59, v64);
								break 'b7;
							}
						} else {
							(v66, v67) = (v59, v64);
							break 'b7;
						}
					}
				} else {
					(v66, v67) = (splat64(0u64 as u64), splat(0u32 as u32));
					break 'b7;
				}
			}
			'b15: {
				if v38 {
					(v79, v80) = (splat64(0u64 as u64), 0u32);
					'l14: loop {
						v81 = ie2464530c675469e(cx, fp.wrapping_add(5632), v37, v434);
						v83 = shr64(v81, (1u64 as u32) % 64);
						v89 = sx64((lo::<1, 2>(eor_r(v83, sub64(R([vdupq_n_u32(0); 2]), and_r(v81, splat64(1u64 as u64)))))));
						v91 = lt64s(v89, splat64((0i64 as i64) as u64));
						v92 = bic_r(v37, v91);
						v95 = bsl_w(v92, v89, sub64(R([vdupq_n_u32(0); 2]), v89));
						v97 = add64(v79, mul64(v95, v95));
						v99 = lt64(v97, v79);
						v100 = bic_r(v37, v99);
						v101 = bsl_w(v100, v97, splat64(18446744073709551615u64 as u64));
						if v38 {
							v115 = v80.wrapping_add(1u32);
							if v38 {
								if ((v115 < 256u32)) {
									(v79, v80) = (v101, v115);
									continue 'l14;
								} else {
									v103 = v101;
									break 'b15;
								}
							} else {
								v103 = v101;
								break 'b15;
							}
						} else {
							v103 = v101;
							break 'b15;
						}
					}
				} else {
					v103 = splat64(0u64 as u64);
					break 'b15;
				}
			}
			v104 = ie2464530c675469e(cx, fp.wrapping_add(5632), v37, v434);
			v105 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
			v107 = ceq_r(v105, R([vdupq_n_u32(0); 1]));
			v108 = and_r(v37, v107);
			v109 = orr_r(v36, v108);
			v110 = bic_r(v37, v109);
			v111 = any(&v110);
			if v111 {
				'b30: {
					v124 = ceq_r(v41, splat(0u32 as u32));
					v125 = and_r(v110, v124);
					v126 = bic_r(v110, v124);
					v127 = any(&v125);
					if v127 {
						v131 = lt64(splat64(64u64 as u64), v104);
						v132 = and_r(v125, v131);
						v133 = orr_r(v109, v132);
						v134 = bic_r(v125, v133);
						v135 = any(&v134);
						if v135 {
							(v145, v146, v147, v148) = (v134, 0u64, splat64((0i64 as i64) as u64), splat64(0u64 as u64));
							'l31: loop {
								v149 = any(&v145);
								if v149 {
									v151 = lt64(splat64(v146 as u64), v104);
									v152 = v151;
									v153 = and_r(v145, v152);
									v154 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
									v156 = and_r(v151, v154);
									v157 = and_r(v145, v156);
									v158 = any(&v157);
									if v158 {
										v161 = ie2464530c675469e(cx, fp.wrapping_add(5632), v157, v434);
										v162 = ie2464530c675469e(cx, fp.wrapping_add(5632), v157, v434);
										v165 = lt64s(splat64((0i64 as i64) as u64), v162);
										v166 = bic_r(v157, v165);
										v168 = cat_w(bsl_r(v166, splat(0u32 as u32), splat(1u32 as u32)), R([vdupq_n_u32(0); 1]));
										v172 = bsl_w(v157, add64(v147, v168), v147);
										v175 = bsl_w(v157, add64(v148, mul64(v162, v162)), v148);
										v176 = bic_r(v157, v133);
										v177 = any(&v176);
										if v177 {
											v180 = v146.wrapping_add(1u64);
											(v145, v146, v147, v148) = (v176, v180, v172, v175);
											continue 'l31;
										} else {
											(v138, v139, v140) = (v133, v175, v172);
											break 'b30;
										}
									} else {
										(v138, v139, v140) = (v133, v148, v147);
										break 'b30;
									}
								} else {
									(v138, v139, v140) = (v133, v148, v147);
									break 'b30;
								}
							}
						} else {
							(v138, v139, v140) = (v133, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
							break 'b30;
						}
					} else {
						(v138, v139, v140) = (v109, splat64(0u64 as u64), splat64((0i64 as i64) as u64));
						break 'b30;
					}
				}
				'b38: {
					v141 = any(&v126);
					if v141 {
						'b42: {
							v184 = ceq_r(v41, splat(1u32 as u32));
							v185 = and_r(v126, v184);
							v186 = bic_r(v126, v184);
							v187 = any(&v185);
							if v187 {
								v197 = ie2464530c675469e(cx, fp.wrapping_add(5632), v185, v434);
								(v206, v207, v208, v209, v210, v211) = (v185, 0u64, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v138, v139);
								'l41: loop {
									'b55: {
										v212 = any(&v206);
										if v212 {
											v221 = lt64(splat64(v207 as u64), v104);
											v222 = v221;
											v223 = and_r(v206, v222);
											v224 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
											v226 = and_r(v221, v224);
											v227 = and_r(v206, v226);
											v228 = any(&v227);
											if v228 {
												'b62: {
													v231 = ie2464530c675469e(cx, fp.wrapping_add(5632), v227, v434);
													v233 = bsl_w(v227, add64(v208, v231), v208);
													v234 = (v207 > 0u64);
													if v234 {
														v238 = bsl_r(v227, eq64(v231, splat64(0u64 as u64)), splat(if v234 { u32::MAX } else { 0 }));
														v241 = v238;
														break 'b62;
													} else {
														v241 = splat(if v234 { u32::MAX } else { 0 });
														break 'b62;
													}
												}
												'b74: {
													v244 = orr_r(v241, ge64(v233, splat64(4096u64 as u64)));
													v245 = and_r(v227, v244);
													v246 = bsl_r(v245, splat(if false { u32::MAX } else { 0 }), v209);
													v247 = orr_r(v210, v245);
													v248 = bic_r(v227, v247);
													v249 = any(&v248);
													if v249 {
														v251 = ie2464530c675469e(cx, fp.wrapping_add(5632), v248, v434);
														v254 = bsl_w(v248, add64(v211, mul64(v251, v251)), v211);
														v257 = v254;
														break 'b74;
													} else {
														v257 = v211;
														break 'b74;
													}
												}
												if v249 {
													v259 = v207.wrapping_add(1u64);
													(v206, v207, v208, v209, v210, v211) = (v248, v259, v233, v246, v247, v257);
													continue 'l41;
												} else {
													(v214, v215, v216) = (v247, v246, v257);
													break 'b55;
												}
											} else {
												(v214, v215, v216) = (v210, v209, v211);
												break 'b55;
											}
										} else {
											(v214, v215, v216) = (v210, v209, v211);
											break 'b55;
										}
									}
									v217 = bic_r(v185, v214);
									v219 = bsl_w(v217, v104, v140);
									(v200, v201, v202, v203) = (v215, v214, v219, v216);
									break 'b42;
								}
							} else {
								(v200, v201, v202, v203) = (splat(if false { u32::MAX } else { 0 }), v138, v140, v139);
								break 'b42;
							}
						}
						v204 = any(&v186);
						if v204 {
							'b61: {
								v263 = ceq_r(v41, splat(2u32 as u32));
								v264 = and_r(v186, v263);
								v265 = bic_r(v186, v263);
								v266 = any(&v264);
								if v266 {
									(v277, v278, v279, v280, v281, v282) = (v264, 0u64, v200, v201, v202, v203);
									'l60: loop {
										'b71: {
											v283 = any(&v277);
											if v283 {
												v296 = lt64(splat64(v278 as u64), v104);
												v297 = v296;
												v298 = and_r(v277, v297);
												v299 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
												v301 = and_r(v296, v299);
												v302 = and_r(v277, v301);
												v303 = any(&v302);
												if v303 {
													v306 = ie2464530c675469e(cx, fp.wrapping_add(5632), v302, v434);
													v307 = ie2464530c675469e(cx, fp.wrapping_add(5632), v302, v434);
													v309 = ge64(v306, splat64(4294967296u64 as u64));
													v310 = and_r(v302, v309);
													v311 = bsl_r(v310, splat(if false { u32::MAX } else { 0 }), v279);
													v312 = orr_r(v280, v310);
													v313 = bic_r(v302, v312);
													v315 = lt64(splat64(0u64 as u64), v307);
													v316 = and_r(v313, v315);
													v320 = bsl_w(v316, add64(v281, splat64(1u64 as u64)), v281);
													v323 = bsl_w(v316, add64(v282, mul64(v307, v307)), v282);
													v324 = any(&v313);
													if v324 {
														v327 = v278.wrapping_add(1u64);
														(v277, v278, v279, v280, v281, v282) = (v313, v327, v311, v312, v320, v323);
														continue 'l60;
													} else {
														(v285, v286, v287, v288) = (v312, v311, v320, v323);
														break 'b71;
													}
												} else {
													(v285, v286, v287, v288) = (v280, v279, v281, v282);
													break 'b71;
												}
											} else {
												(v285, v286, v287, v288) = (v280, v279, v281, v282);
												break 'b71;
											}
										}
										v289 = bic_r(v264, v285);
										v291 = lt64(splat64(1024u64 as u64), v104);
										v292 = and_r(v289, v291);
										v293 = bsl_r(v292, splat(if false { u32::MAX } else { 0 }), v286);
										v294 = orr_r(v285, v292);
										(v271, v272, v273, v274) = (v293, v294, v287, v288);
										break 'b61;
									}
								} else {
									(v271, v272, v273, v274) = (v200, v201, v202, v203);
									break 'b61;
								}
							}
							v275 = any(&v265);
							if v275 {
								'b78: {
									v331 = ceq_r(v41, splat(3u32 as u32));
									v332 = and_r(v265, v331);
									v333 = bic_r(v265, v331);
									v334 = any(&v332);
									if v334 {
										(v346, v347, v348, v349, v350) = (v332, 0u64, splat64(0u64 as u64), v271, v272);
										'l77: loop {
											'b85: {
												v351 = any(&v346);
												if v351 {
													v358 = lt64(splat64(v347 as u64), v104);
													v359 = v358;
													v360 = and_r(v346, v359);
													v361 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
													v363 = and_r(v358, v361);
													v364 = and_r(v346, v363);
													v365 = any(&v364);
													if v365 {
														'b90: {
															v368 = ie2464530c675469e(cx, fp.wrapping_add(5632), v364, v434);
															v370 = bsl_w(v364, add64(v348, v368), v348);
															v371 = (v347 > 0u64);
															if v371 {
																v375 = bsl_r(v364, eq64(v368, splat64(0u64 as u64)), splat(if v371 { u32::MAX } else { 0 }));
																v378 = v375;
																break 'b90;
															} else {
																v378 = splat(if v371 { u32::MAX } else { 0 });
																break 'b90;
															}
														}
														'b93: {
															v381 = orr_r(v378, ge64(v370, splat64(8192u64 as u64)));
															v382 = and_r(v364, v381);
															v383 = bsl_r(v382, splat(if false { u32::MAX } else { 0 }), v349);
															v384 = orr_r(v350, v382);
															v385 = bic_r(v364, v384);
															v386 = any(&v385);
															if v386 {
																v388 = ie2464530c675469e(cx, fp.wrapping_add(5632), v385, v434);
																break 'b93;
															} else {
																break 'b93;
															}
														}
														if v386 {
															v392 = v347.wrapping_add(1u64);
															(v346, v347, v348, v349, v350) = (v385, v392, v370, v383, v384);
															continue 'l77;
														} else {
															(v353, v354) = (v384, v383);
															break 'b85;
														}
													} else {
														(v353, v354) = (v350, v349);
														break 'b85;
													}
												} else {
													(v353, v354) = (v350, v349);
													break 'b85;
												}
											}
											v355 = bic_r(v332, v353);
											v356 = any(&v355);
											if v356 {
												v395 = i641b97b1120aa0e3(cx, fp.wrapping_add(5632), v355, v66, v67, v42);
												v397 = bsl_w(v355, v395, v273);
												v398 = if5da3d5a5da37f56(cx, fp.wrapping_add(5632), v355, v42, v42);
												v400 = lt64(v103, v42);
												v401 = bic_r(v355, v400);
												v403 = lt64(v398, v103);
												v404 = bic_r(v401, v403);
												v407 = bsl_w(v355, bsl_w(v401, bsl_w(v404, v103, v398), v42), v274);
												(v339, v340, v341, v342) = (v354, v353, v397, v407);
												break 'b78;
											} else {
												(v339, v340, v341, v342) = (v354, v353, v273, v274);
												break 'b78;
											}
										}
									} else {
										(v339, v340, v341, v342) = (v271, v272, v273, v274);
										break 'b78;
									}
								}
								v343 = bsl_r(v333, splat(if false { u32::MAX } else { 0 }), v339);
								v344 = orr_r(v340, v333);
								(v190, v191, v192, v193) = (v344, v343, v341, v342);
								break 'b38;
							} else {
								(v190, v191, v192, v193) = (v272, v271, v273, v274);
								break 'b38;
							}
						} else {
							(v190, v191, v192, v193) = (v201, v200, v202, v203);
							break 'b38;
						}
					} else {
						(v190, v191, v192, v193) = (v138, splat(if false { u32::MAX } else { 0 }), v140, v139);
						break 'b38;
					}
				}
				v194 = bic_r(v110, v190);
				v195 = any(&v194);
				if v195 {
					v410 = cne_r(ld_u8((((fp as u64).wrapping_add(1536)).wrapping_add(0)) as *const u8, iota(0), 4), R([vdupq_n_u32(0); 1]));
					v411 = ceq_r(v410, R([vdupq_n_u32(0); 1]));
					v412 = v411;
					v413 = bic_r(v194, v412);
					v414 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(8 * r))));
					v417 = orr_r(v411, cne_r(v414, a2));
					v418 = and_r(v194, v417);
					v419 = bsl_r(v418, splat(if false { u32::MAX } else { 0 }), v191);
					v420 = orr_r(v190, v418);
					v421 = bic_r(v194, v420);
					v422 = any(&v421);
					if v422 {
						sta_u64(a3, v421, v42);
						v426 = add64(a3, splat64(8u64 as u64));
						sta_u64(v426, v421, v192);
						sta_u64(add64(a3, splat64(16u64 as u64)), v421, v193);
						v431 = bsl_r(v421, splat(if true { u32::MAX } else { 0 }), v419);
						v45 = v431;
						break 'b5;
					} else {
						v45 = v419;
						break 'b5;
					}
				} else {
					v45 = v191;
					break 'b5;
				}
			} else {
				v45 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v45 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v45;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifad974beac024767(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	v0 = k;
	v9 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i84ce45d27ce7b44d(cx, fp.wrapping_add(1024), v0, v11, v12, v13, a1);
	v19 = (((v9.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v14)) as u64))) as u64)) as *const u32).read_unaligned();
	return v19;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifaf3a5e162e7612c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i30d46f862dc6f224(cx, fp.wrapping_add(3072), v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `clif_f16_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifb634b462906e9c0(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	'b5: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v2) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v2, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i3c96b99097d93b9f(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
			v28 = ne64(and_r(v25, splat64(1u64 as u64)), splat64(0u64 as u64));
			v29 = bic_r(v2, v28);
			v30 = any(&v29);
			if v30 {
				v37 = lo::<1, 2>(shr64(v25, (1u64 as u32) % 64));
				v39 = clt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v29, v39);
				v42 = bsl_r(v29, bsl_r(v40, v37, splat(1u32 as u32)), splat(1u32 as u32));
				v34 = v42;
				break 'b5;
			} else {
				v34 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v32 = i452ea432c5a5bcdd(cx, fp.wrapping_add(0), v2, v9, v13, v18, a3);
			v34 = v32;
			break 'b5;
		}
	}
	return v34;
}

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifbca1d5e09e59bf3(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v8: R<1>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<1>;
	let mut v132: R<2>;
	let mut v205: u64;
	let mut v134: u64;
	let mut v204: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<1>;
	let mut v179: u64;
	let mut v207: u64;
	let mut v181: R<1>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i55014eab7f2cb483(cx, fp.wrapping_add(25088), v8);
	v55 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v8, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v8, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words1(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = i3da52405010071fc(cx, fp.wrapping_add(25088), v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = i3da52405010071fc(cx, fp.wrapping_add(25088), v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = i3da52405010071fc(cx, fp.wrapping_add(25088), v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i3da52405010071fc(cx, fp.wrapping_add(25088), v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((fp as u64).wrapping_add(22016), 4);
					v205 = (fp as u64).wrapping_add(22016);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					v204 = v134.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<1> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v204 as u64))).wrapping_add(0) as *const u32).add(8 * r)))); let w: R<1> = bsl_r(v8, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v204 as u64))).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
								continue 'l14;
							} else {
								break 'b19;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								idd53d4052a7a052f(cx, fp.wrapping_add(25088), v161, v120, (lo::<1, 2>(v169)), v205);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v207 = v179.wrapping_shl(5u64 as u32);
							v181 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(8 * r))));
							v182 = i2e80277ede116d37(cx, fp.wrapping_add(25088), v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
									continue 'l30;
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
		}
	}
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc0819b1e5b9ede1(cx: Cx) {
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
	i1ec66d0df5473964(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_ours`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ifc6f336daec4f95e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v15: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: u32;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v47: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: u32;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	'b5: {
		v1 = k;
		v14 = a2.wrapping_add(324u64);
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		v19 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v15 as u32), a3), splat(0u32 as u32))));
		v22 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v19), 1);
		v24 = ceq_r(v22, splat(4294967295u32 as u32));
		v25 = and_r(v1, v24);
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = (((v14 as u64)) as *const u32).read_unaligned();
				v33 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v29 as u32), a3), splat(0u32 as u32))));
				v36 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v26, v33), 1);
				v37 = i628f59762b6af472(cx, fp.wrapping_add(2560), v26, a0, v36, a4);
				v38 = (a5 == 6u32);
				if v38 {
					v47 = splat(if v38 { u32::MAX } else { 0 });
					break 'b6;
				} else {
					v44 = id7a4bed00da29289(cx, fp.wrapping_add(2560), v26, a0, v37);
					v45 = cne_r(v44, splat(a5 as u32));
					v47 = v45;
					break 'b6;
				}
			}
			'b9: {
				v48 = v47;
				v49 = bic_r(v26, v48);
				v50 = any(&v49);
				if v50 {
					v52 = (((v14 as u64)) as *const u32).read_unaligned();
					v56 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v52 as u32), a3), splat(0u32 as u32))));
					v59 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v49, v56), 1);
					v60 = ie943f56b377424b2(cx, fp.wrapping_add(2560), v49, splat64(a0 as u64), a1, v59, a6);
					v62 = bsl_r(v49, ceq_r(v60, R([vdupq_n_u32(0); 1])), v47);
					v65 = v62;
					break 'b9;
				} else {
					v65 = v47;
					break 'b9;
				}
			}
			v66 = v65;
			v67 = and_r(v26, v66);
			v68 = orr_r(v25, v67);
			v69 = bic_r(v26, v68);
			v70 = bsl_r(v69, v37, splat(4294967295u32 as u32));
			v41 = v70;
			break 'b5;
		} else {
			v41 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v41;
}

