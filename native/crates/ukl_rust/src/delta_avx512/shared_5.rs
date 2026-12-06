//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_retract_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i153da4346f59fe1d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v40: u32;
	let mut v42: R<1>;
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
	let mut v142: u32;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v154: u32;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v160: u32;
	let mut v162: u32;
	let mut v231: R<1>;
	let mut v232: u32;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v235: bool;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v165: u32;
	let mut v166: R<1>;
	let mut v249: R<1>;
	let mut v351: u64;
	let mut v352: u64;
	let mut v167: u32;
	let mut v172: u64;
	let mut v173: u32;
	let mut v179: u32;
	let mut v180: bool;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v250: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v246: u32;
	let mut v283: u32;
	let mut v284: u64;
	let mut v285: u32;
	let mut v286: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v295: R<1>;
	let mut v296: R<2>;
	let mut v198: u32;
	let mut v264: R<1>;
	let mut v267: R<1>;
	let mut v297: bool;
	let mut v204: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v299: R<1>;
	let mut v300: u32;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v343: u32;
	let mut v206: R<1>;
	let mut v210: R<1>;
	let mut v208: R<1>;
	let mut v271: u32;
	let mut v303: u32;
	let mut v221: u32;
	let mut v311: R<1>;
	let mut v312: R<2>;
	let mut v317: bool;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v330: R<1>;
	let mut v332: R<2>;
	let mut v335: u32;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 1]);
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(23552), v10);
	v69 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = if762121b01fc084b(cx, fp.wrapping_add(23552), v10, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = id2ad57e00e046617(cx, fp.wrapping_add(23552), v10, v72);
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
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(16u32) as u32), a28);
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
						v128 = ifb8ac3a607b61b54(cx, fp.wrapping_add(23552), v122, v66, v127);
						v130 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v131 = ifb8ac3a607b61b54(cx, fp.wrapping_add(23552), v122, v66, v130);
						v133 = (((v83.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v135 = (((v83.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v137 = (((v131.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v135 == 4u32)) {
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
													(v165, v166) = (0u32, splat(v40 as u32));
													'l36: loop {
														'b66: {
															'b47: {
																v167 = 8u32.wrapping_mul(v165);
																v172 = v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(5u32))) as u64)));
																v173 = (((v172 as u64)) as *const u32).read_unaligned();
																v179 = (((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v180 = (v179 != 0u32);
																if ((v160 == 1u32)) {
																	if ((v173 == 1u32)) {
																		v198 = (((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v167.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v198 == v162)) {
																			'b72: {
																				if v180 {
																					v206 = bsl_r(v122, splat(2u32 as u32), v166);
																					v210 = v206;
																					break 'b72;
																				} else {
																					v208 = bsl_r(v122, splat(5u32 as u32), v166);
																					v210 = v208;
																					break 'b72;
																				}
																			}
																			(((v172 as u64)) as *mut u32).write_unaligned((words1(v210)[last(&v122)] as u32));
																			v204 = v210;
																			break 'b66;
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
																if ((v173 == 3u32)) {
																	if v180 {
																		(((v172 as u64)) as *mut u32).write_unaligned(6u32);
																		v204 = v166;
																		break 'b66;
																	} else {
																		v204 = v166;
																		break 'b66;
																	}
																} else {
																	v204 = v166;
																	break 'b66;
																}
															} else {
																v204 = v166;
																break 'b66;
															}
														}
														if v123 {
															v221 = v165.wrapping_add(1u32);
															if v123 {
																if ((v221 < v137)) {
																	(v165, v166) = (v221, v204);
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
							(v146, v147) = (v42, v150);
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
								(v231, v232, v233, v234) = (v146, 0u32, splat(v40 as u32), splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v235 = any(&v231);
										if v235 {
											if ((0u32 < v137)) {
												(v243, v244, v245) = (v231, 0u32, splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v246 = i5d75fd1eefc6431f(cx, fp.wrapping_add(23552), v243, v128, v131, v244, v133, v135);
														if ((v246 == v232)) {
															v264 = bsl_r(v243, add_r(v245, splat(1u32 as u32)), v245);
															v267 = v264;
															break 'b57;
														} else {
															v267 = v245;
															break 'b57;
														}
													}
													v268 = bic_r(v243, v147);
													v269 = any(&v268);
													if v269 {
														v271 = v244.wrapping_add(1u32);
														if v269 {
															if ((v271 < v137)) {
																(v243, v244, v245) = (v268, v271, v267);
																continue 'l42;
															} else {
																v249 = v267;
																break 'b39;
															}
														} else {
															v249 = v267;
															break 'b39;
														}
													} else {
														v249 = v267;
														break 'b39;
													}
												}
											} else {
												v249 = splat(0u32 as u32);
												break 'b39;
											}
										} else {
											v249 = splat(0u32 as u32);
											break 'b39;
										}
									}
									'b52: {
										v250 = bic_r(v231, v147);
										v252 = ceq_r(v249, splat(0u32 as u32));
										v253 = and_r(v250, v252);
										v254 = bic_r(v250, v253);
										v255 = bic_r(v254, v147);
										v256 = any(&v255);
										if v256 {
											v283 = (((v80.wrapping_add((((2u32.wrapping_add(v232) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v284 = ifb8ac3a607b61b54(cx, fp.wrapping_add(23552), v255, v66, v283);
											v285 = (words1(v249)[first(&v255) & 15] as u32);
											v286 = i2368bfffe6ca1c1e(cx, fp.wrapping_add(23552), v255, v284, v285);
											v288 = ceq_r(v286, splat(4294967295u32 as u32));
											v289 = and_r(v255, v288);
											v290 = bic_r(v255, v288);
											v292 = bsl_r(v290, v286, bsl_r(v289, splat(268435455u32 as u32), v233));
											if v256 {
												if ((0u32 < v137)) {
													(v299, v300, v301, v302) = (v255, 0u32, v292, v234);
													'l69: loop {
														'b87: {
															v303 = i5d75fd1eefc6431f(cx, fp.wrapping_add(23552), v299, v128, v131, v300, v133, v135);
															if ((v303 != v232)) {
																(v311, v312) = (v301, v302);
																break 'b87;
															} else {
																v317 = any(&v299);
																if v317 {
																	(((v131.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v300).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v301)[last(&v299)] as u32));
																	v327 = cne_r(v301, splat(268435455u32 as u32));
																	v328 = and_r(v299, v327);
																	v330 = bsl_r(v328, add_r(v301, splat(1u32 as u32)), v301);
																	v332 = bsl_w(v328, add64(v302, splat64(1u64 as u64)), v302);
																	(v311, v312) = (v330, v332);
																	break 'b87;
																} else {
																	(v311, v312) = (v301, v302);
																	break 'b87;
																}
															}
														}
														v313 = bic_r(v299, v147);
														v314 = any(&v313);
														if v314 {
															v335 = v300.wrapping_add(1u32);
															if v314 {
																if ((v335 < v137)) {
																	(v299, v300, v301, v302) = (v313, v335, v311, v312);
																	continue 'l69;
																} else {
																	(v295, v296) = (v292, v312);
																	break 'b52;
																}
															} else {
																(v295, v296) = (v292, v312);
																break 'b52;
															}
														} else {
															(v295, v296) = (v292, v312);
															break 'b52;
														}
													}
												} else {
													(v295, v296) = (v292, v234);
													break 'b52;
												}
											} else {
												(v295, v296) = (v292, v234);
												break 'b52;
											}
										} else {
											(v295, v296) = (v233, v234);
											break 'b52;
										}
									}
									v297 = any(&v250);
									if v297 {
										v343 = v232.wrapping_add(1u32);
										if v297 {
											if ((v343 < 8u32)) {
												(v231, v232, v233, v234) = (v250, v343, v295, v296);
												continue 'l28;
											} else {
												v237 = v296;
												break 'b29;
											}
										} else {
											v237 = v296;
											break 'b29;
										}
									} else {
										v237 = v296;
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
							v351 = v131.wrapping_add(344u64);
							v352 = (((v351 as u64)) as *const u64).read_unaligned();
							(((v351 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v352 as u64), v237))[last(&v238)] as u64));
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

/// `wv_head_col`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1540d464baa37b69(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v13: R<1>;
	let mut v22: i64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: u32;
	let mut v74: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v87: R<1>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	'b3: {
		v1 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v22 = 0i64;
		v25 = a6.wrapping_add(324u64);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v30 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v26 as u32), a7), splat(0u32 as u32))));
		v33 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v1, v30), 1);
		v34 = i7d6d0e426e965720(cx, fp.wrapping_add(28672), v1, a1, v33);
		v36 = cne_r(v34, splat(0u32 as u32));
		v37 = and_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			v40 = fla((fp as u64).wrapping_add(36608), 248);
			cpy(at((fp as u64).wrapping_add(36608), iota(0), 248), [(a0 as u64); 16], &v37, 176);
			v42 = add64(v40, splat64(200u64 as u64));
			cpy(at((fp as u64).wrapping_add(36608).wrapping_add(200u64), iota(0), 248), [(a5 as u64); 16], &v37, 48);
			v44 = fla((fp as u64).wrapping_add(44544), 248);
			v45 = add64(v44, splat64(0u64 as u64));
			cpy(at((fp as u64).wrapping_add(44544).wrapping_add(0u64), iota(0), 248), at((fp as u64).wrapping_add(36608).wrapping_add(0u64), iota(0), 248), &v37, 176);
			cpy(at((fp as u64).wrapping_add(44544).wrapping_add(200u64), iota(0), 248), at((fp as u64).wrapping_add(36608).wrapping_add(200u64), iota(0), 248), &v37, 48);
			stj_u64(v37, splat64(a1 as u64), |j| (((fp as u64).wrapping_add(44544).wrapping_add(176u64)).wrapping_add(j as u64 * 248)) as *mut u8);
			stj_u64(v37, splat64(a4 as u64), |j| (((fp as u64).wrapping_add(44544).wrapping_add(184u64)).wrapping_add(j as u64 * 248)) as *mut u8);
			stj_u64(v37, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(44544).wrapping_add(192u64)).wrapping_add(j as u64 * 248)) as *mut u8);
			v56 = fla((fp as u64).wrapping_add(9216), 248);
			cpyb((fp as u64).wrapping_add(9216), (fp as u64).wrapping_add(44544), &v37, 248);
			v62 = id6aea3949b500617(cx, fp.wrapping_add(28672), v37, v56, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v65, v66) = (v37, v62);
			break 'b3;
		} else {
			(v65, v66) = (v13, splat64(v22 as u64));
			break 'b3;
		}
	}
	'b6: {
		v67 = bic_r(v1, v65);
		v68 = any(&v67);
		if v68 {
			v70 = (((v25 as u64)) as *const u32).read_unaligned();
			v74 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v70 as u32), a7), splat(1u32 as u32))));
			v77 = ldg_u32_o((0u64.wrapping_add((a6 as u64))) as *const u8, ix_on(v67, v74), 1);
			v78 = fla((fp as u64).wrapping_add(17408), 168);
			v79 = fla((fp as u64).wrapping_add(22784), 4);
			ie20c94caa2ab67e4(cx, fp.wrapping_add(28672), v67, a0, a2, v77, a3);
			v81 = fla((fp as u64).wrapping_add(40448), 168);
			cpyb((fp as u64).wrapping_add(17408), (fp as u64).wrapping_add(40448), &v67, 168);
			v87 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v77), splat(0u32 as u32))));
			v90 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v67, v87), 1);
			v91 = v90;
			v96 = ibb2352185431180b(cx, fp.wrapping_add(28672), v67, a1, v78, v91, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v97 = bsl_w(v67, v96, v66);
			v100 = v97;
			break 'b6;
		} else {
			v100 = v66;
			break 'b6;
		}
	}
	return v100;
}

/// `merge_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i154bc223bba7933e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: u64;
	v1 = k;
	v8 = (fp as u64).wrapping_add(14080);
	i8a30e753e5a4d355(cx, fp.wrapping_add(25600), v1, a0, a1, a2, false);
	v10 = (fp as u64).wrapping_add(45056);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v13 = (((v8.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25600), v1, a0, v15);
	v17 = (fp as u64).wrapping_add(22784);
	ib6f89b729b1e0310(cx, fp.wrapping_add(25600), v1, v16, v13);
	v19 = (fp as u64).wrapping_add(28672);
	core::ptr::copy((v19 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
	v22 = (((v17.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v23 = (((v14 as u64)) as *const u32).read_unaligned();
	v24 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25600), v1, a0, v23);
	return v22;
}

/// `wave_head_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i161a5121d1392708(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i328004bd387bf448(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v47)) {
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v121 = (words1(v120)[first(&v61) & 15] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = i60c915fd5318542b(cx, fp.wrapping_add(20480), v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v61, v86, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16717bdc65dfe783(cx: Cx) {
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
	i30b83345a2dafbf2(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_rfits`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1685aab8b8acfce6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: R<1>;
	let mut v20: bool;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v35: R<1>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	v2 = k;
	v9 = 0u32;
	v10 = R([vdupq_n_u32(0); 1]);
	v20 = false;
	v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	(v24, v25, v26, v27, v28, v29, v30) = (v2, 0u32, splat(v9 as u32), splat(v9 as u32), splat(if v20 { u32::MAX } else { 0 }), v10, splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v24);
			if v31 {
				v38 = add_r(a2, splat(8u32 as u32));
				v41 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v24, v38), 1);
				v42 = bsl_r(v24, v41, v26);
				v44 = clt_r(splat(v25 as u32), v42);
				v45 = and_r(v24, v44);
				v46 = any(&v45);
				if v46 {
					'b9: {
						v53 = bsl_r(v45, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v25))) as u32)), v27);
						v55 = add64(splat64(v22 as u64), cat_w(v53, R([vdupq_n_u32(0); 1])));
						v56 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v45, v53), 1);
						v58 = ceq_r(v56, splat(3u32 as u32));
						v59 = and_r(v45, v58);
						v60 = bic_r(v45, v58);
						v61 = any(&v59);
						if v61 {
							v64 = ifd25853bdc49a619(cx, fp.wrapping_add(10240), v59, a3, a4, v25);
							v65 = add_r(v53, splat(4u32 as u32));
							v68 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v59, v65), 1);
							v71 = i76f3d0051a73f807(cx, fp.wrapping_add(10240), v59, a3, a4, and_r(R(core::array::from_fn(|r| vshlq_u32(v68.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
							v73 = ne64(v64, v71);
							v74 = and_r(v59, v73);
							v75 = bsl_r(v74, splat(if false { u32::MAX } else { 0 }), v28);
							v76 = orr_r(v29, v74);
							(v79, v80) = (v75, v76);
							break 'b9;
						} else {
							(v79, v80) = (v28, v29);
							break 'b9;
						}
					}
					'b14: {
						v81 = any(&v60);
						if v81 {
							'b15: {
								v83 = ld_u32((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v60, v53), 1);
								v84 = ceq_r(v83, splat(2u32 as u32));
								v86 = orr_r(v84, ceq_r(v83, splat(4u32 as u32)));
								v89 = bsl_r(v60, orr_r(v86, ceq_r(v83, splat(5u32 as u32))), v30);
								v90 = v89;
								v91 = and_r(v60, v90);
								v92 = any(&v91);
								if v92 {
									v101 = ifd25853bdc49a619(cx, fp.wrapping_add(10240), v91, a3, a4, v25);
									v102 = i920e5f16b6607ab1(cx, fp.wrapping_add(10240), v91, a0, a1, v53);
									v104 = bsl_r(v91, ne64(v101, v102), v89);
									v107 = v104;
									break 'b15;
								} else {
									v107 = v89;
									break 'b15;
								}
							}
							v108 = v107;
							v109 = and_r(v60, v108);
							v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v79);
							v111 = orr_r(v80, v109);
							(v95, v96, v97) = (v111, v110, v89);
							break 'b14;
						} else {
							(v95, v96, v97) = (v80, v79, v30);
							break 'b14;
						}
					}
					v98 = bic_r(v45, v95);
					v99 = any(&v98);
					if v99 {
						v113 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27, v28, v29, v30) = (v98, v113, v42, v53, v96, v95, v97);
						continue 'l1;
					} else {
						(v33, v34) = (v95, v96);
						break 'b6;
					}
				} else {
					(v33, v34) = (v29, v28);
					break 'b6;
				}
			} else {
				(v33, v34) = (v29, v28);
				break 'b6;
			}
		}
		v35 = bic_r(v2, v33);
		return bsl_r(v35, splat(if true { u32::MAX } else { 0 }), v34);
	}
}

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16887cb3eebc64e1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v22: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v53: u32;
	'b4: {
		v2 = k;
		v12 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v13 = ib5c02c2c8d1f1ee9(cx, fp.wrapping_add(2048), v2, v12, a3);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v2, v15);
		v17 = bic_r(v2, v16);
		v18 = any(&v17);
		if v18 {
			(v24, v25, v26, v27) = (v17, 0u32, splat(if true { u32::MAX } else { 0 }), v16);
			'l3: loop {
				'b9: {
					v28 = any(&v24);
					if v28 {
						v36 = clt_r(splat(v25 as u32), a1);
						v37 = and_r(v24, v36);
						v38 = any(&v37);
						if v38 {
							v44 = ib4d95be5881acef3(cx, fp.wrapping_add(2048), v37, splat64(a0.wrapping_add((((v25 as u64)).wrapping_mul(80u64))) as u64), v12, a2, a3);
							v45 = v44;
							v46 = and_r(v37, v45);
							v47 = bsl_r(v46, splat(if true { u32::MAX } else { 0 }), v26);
							v48 = orr_r(v27, v46);
							v49 = bic_r(v37, v48);
							v50 = any(&v49);
							if v50 {
								v53 = v25.wrapping_add(1u32);
								(v24, v25, v26, v27) = (v49, v53, v47, v48);
								continue 'l3;
							} else {
								(v30, v31) = (v48, v47);
								break 'b9;
							}
						} else {
							(v30, v31) = (v27, v26);
							break 'b9;
						}
					} else {
						(v30, v31) = (v27, v26);
						break 'b9;
					}
				}
				v32 = bic_r(v17, v30);
				v33 = bsl_r(v32, splat(if false { u32::MAX } else { 0 }), v31);
				v22 = v33;
				break 'b4;
			}
		} else {
			v22 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v22;
}

/// `k0_pass_keep`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1695287dc5254c3a(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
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
	i12472851eeb9366e(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `text_hex`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i16eae71e2dfab601(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v110: R<1>;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v17 = (l64(a0)[first(&v4) & 15] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v23 = clt_r(a1, a2);
			v24 = v23;
			v25 = and_r(v4, v24);
			v28 = lda_u8_o(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v25);
			v32 = and_r(v23, ceq_r(v28, splat((43i64 as i32) as u32)));
			v33 = and_r(v4, v32);
			v35 = bsl_r(v33, add_r(a1, splat(1u32 as u32)), a1);
			v37 = ceq_r(v35, a2);
			v38 = and_r(v4, v37);
			v39 = bic_r(v4, v38);
			v40 = any(&v39);
			if v40 {
				(v48, v49, v50, v51, v52, v53, v54) = (v39, v35, splat(v11 as u32), splat(v11 as u32), splat(4294967295u32 as u32), v38, splat64(0u64 as u64));
				'l6: loop {
					'b11: {
						v55 = any(&v48);
						if v55 {
							v65 = clt_r(v49, a2);
							v66 = and_r(v48, v65);
							v67 = any(&v66);
							if v67 {
								v72 = lda_u8(add64(a0, cat_w(v49, R([vdupq_n_u32(0); 1]))), v66);
								v73 = v72;
								v74 = sub_r(v73, splat(48u32 as u32));
								v76 = clt_r(v74, splat(10u32 as u32));
								v77 = and_r(v66, v76);
								v78 = bic_r(v66, v76);
								v79 = bsl_r(v77, v74, v50);
								v81 = sub_r(orr_r(v73, splat(32u32 as u32)), splat(97u32 as u32));
								v83 = clt_r(v81, splat(6u32 as u32));
								v84 = and_r(v78, v83);
								v85 = bic_r(v78, v83);
								v88 = bsl_r(v85, splat(16u32 as u32), bsl_r(v84, add_r(v81, splat(10u32 as u32)), v51));
								v89 = bsl_r(v78, v88, v79);
								v91 = ceq_r(v89, splat(16u32 as u32));
								v92 = and_r(v66, v91);
								v93 = bsl_r(v92, splat(4294967295u32 as u32), v52);
								v94 = orr_r(v53, v92);
								v95 = bic_r(v66, v94);
								v96 = mul64(v54, splat64(16u64 as u64));
								v99 = bsl_w(v95, add64(v96, cat_w(v89, R([vdupq_n_u32(0); 1]))), v54);
								v101 = lt64(splat64(4294967295u64 as u64), v99);
								v102 = and_r(v95, v101);
								v103 = bsl_r(v102, splat(4294967295u32 as u32), v93);
								v104 = orr_r(v94, v102);
								v105 = bic_r(v66, v104);
								v106 = any(&v105);
								if v106 {
									v110 = bsl_r(v105, add_r(v49, splat(1u32 as u32)), v49);
									(v48, v49, v50, v51, v52, v53, v54) = (v105, v110, v89, v88, v103, v104, v99);
									continue 'l6;
								} else {
									(v57, v58, v59) = (v104, v99, v103);
									break 'b11;
								}
							} else {
								(v57, v58, v59) = (v53, v54, v52);
								break 'b11;
							}
						} else {
							(v57, v58, v59) = (v53, v54, v52);
							break 'b11;
						}
					}
					v60 = bic_r(v39, v57);
					v62 = bsl_r(v60, (lo::<1, 2>(v58)), v59);
					v44 = v62;
					break 'b5;
				}
			} else {
				v44 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v42 = ib2a9bd7396896f17(cx, fp.wrapping_add(0), v4, v17, a1, a2);
			v44 = v42;
			break 'b5;
		}
	}
	return v44;
}

/// `own_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i172185d92dfdea09(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v8: R<1>;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v53: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v84: i64;
	let mut v86: R<1>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v77: R<1>;
	let mut v119: bool;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v121: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v191: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v207: R<1>;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v220: R<1>;
	let mut v221: u32;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v161: R<2>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v231: R<2>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v239: R<2>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v181: R<1>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = i8c5395662a9e9303(cx, fp.wrapping_add(11776), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<1, 2>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i1cd34fe3a71e2ba8(cx, fp.wrapping_add(11776), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = R(core::array::from_fn(|r| vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1))));
										v131 = i2d34457fe18b1ecb(cx, fp.wrapping_add(11776), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i2d34457fe18b1ecb(cx, fp.wrapping_add(11776), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = i8c5395662a9e9303(cx, fp.wrapping_add(11776), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i1cd34fe3a71e2ba8(cx, fp.wrapping_add(11776), v198, a0, a2, v207);
									v211 = i799332520f463e16(cx, fp.wrapping_add(11776), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i7b2a346331084323(cx, fp.wrapping_add(11776), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<1, 2>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = ibf807c0611de5ad9(cx, fp.wrapping_add(11776), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = i8c5395662a9e9303(cx, fp.wrapping_add(11776), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `consolidate_encsum_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i174bd3fe53d64e3b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14080);
		i8a30e753e5a4d355(cx, fp.wrapping_add(32256), v3, a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(51712);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 208);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 208);
		v20 = (((v14.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(20736);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb8ac3a607b61b54(cx, fp.wrapping_add(32256), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(22784);
		ib6f89b729b1e0310(cx, fp.wrapping_add(32256), v3, v24, v20);
		v27 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ifb8ac3a607b61b54(cx, fp.wrapping_add(32256), v3, a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = ifb8ac3a607b61b54(cx, fp.wrapping_add(32256), v3, a0, v33);
		v35 = (fp as u64).wrapping_add(32256);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28416);
		i1d79a193ccc6d78c(cx, fp.wrapping_add(32256), v3, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(57856);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = v47.wrapping_mul(v45).wrapping_mul(6u32);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `sk_group_add_own_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1752e4db605ce332(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32) {
	let mut v1: R<1>;
	let mut v10: u32;
	let mut v11: i64;
	let mut v13: bool;
	let mut v17: u32;
	v1 = k;
	if ((a3 < a4)) {
		v10 = a3;
		'l3: loop {
			v11 = if23d5847d1bfec9e(cx, fp.wrapping_add(9728), v1, a1, v10, a2);
			if5ac1306a1408186(cx, fp.wrapping_add(9728), v1, a0, v11, 1u64);
			v13 = any(&v1);
			if v13 {
				v17 = v10.wrapping_add(1u32);
				if v13 {
					if ((v17 < a4)) {
						v10 = v17;
						continue 'l3;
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

/// `enc_cost`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i17f1c98d11d75639(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: bool) -> u64 {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v12: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	let mut v40: u64;
	'b3: {
		v3 = k;
		v10 = (((a0 as u64)) as *const u32).read_unaligned();
		v12 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v14 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v15 = (((a1 as u64)) as *const u32).read_unaligned();
		v17 = (((a1.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		if ((v10 == 0u32)) {
			v26 = 0u64;
			break 'b3;
		} else {
			v24 = 8u64.wrapping_mul(v12.wrapping_add(v14));
			v26 = v24;
			break 'b3;
		}
	}
	'b8: {
		v27 = v26.wrapping_add(128u64);
		if a2 {
			'b9: {
				if ((v15 == 0u32)) {
					v39 = 0u64;
					break 'b9;
				} else {
					v37 = 8u64.wrapping_mul(v17.wrapping_add(v19));
					v39 = v37;
					break 'b9;
				}
			}
			v40 = v39.wrapping_add(128u64);
			v32 = v40;
			break 'b8;
		} else {
			v32 = 0u64;
			break 'b8;
		}
	}
	return v27.wrapping_add(v32);
}

/// `clif_tape_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i180b3e9fff172ce0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iaa6b0609b2259934(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = id62e615a90236e11(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `px_insert`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1828377a5465234f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) {
	let mut v0: R<1>;
	let mut v7: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: u32;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: u32;
	v0 = k;
	v7 = 0u32;
	v15 = (l64(a0)[first(&v0) & 15] as u64);
	v17 = eq64(a0, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = (l64(a3)[first(&v0) & 15] as u64);
	v21 = eq64(a3, splat64(v19 as u64));
	v22 = bic_r(v0, v21);
	v23 = orr_r(v18, v22);
	v24 = any(&v23);
	if v24 {
		v27 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), a1));
		v30 = lda_u32_o(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v0);
		(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v0, 0u32, splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32), splat(v7 as u32));
		'l3: loop {
			v47 = any(&v34);
			if v47 {
				v50 = clt_r(splat(v35 as u32), v30);
				v51 = and_r(v34, v50);
				v52 = any(&v51);
				if v52 {
					'b10: {
						v55 = bsl_r(v51, v27, v36);
						v56 = add_r(v55, splat(4u32 as u32));
						v57 = 5u32.wrapping_mul(v35);
						v63 = lda_u32(add64(a0, cat_w(add_r(v56, splat(4u32.wrapping_mul(v57.wrapping_add(0u32)) as u32)), R([vdupq_n_u32(0); 1]))), v51);
						v64 = bsl_r(v51, v63, v37);
						v66 = cne_r(v64, a2);
						v67 = and_r(v51, v66);
						v68 = bic_r(v51, v67);
						v69 = any(&v68);
						if v69 {
							v72 = bsl_r(v68, v27, v38);
							v73 = add_r(v72, splat(4u32 as u32));
							v79 = lda_u32(add64(a0, cat_w(add_r(v73, splat(4u32.wrapping_mul(v57.wrapping_add(1u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v80 = bsl_r(v68, v79, v39);
							v81 = bsl_r(v68, v27, v40);
							v82 = add_r(v81, splat(4u32 as u32));
							v88 = lda_u32(add64(a0, cat_w(add_r(v82, splat(4u32.wrapping_mul(v57.wrapping_add(2u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v89 = bsl_r(v68, v88, v41);
							v90 = bsl_r(v68, v27, v42);
							v91 = add_r(v90, splat(4u32 as u32));
							v97 = lda_u32(add64(a0, cat_w(add_r(v91, splat(4u32.wrapping_mul(v57.wrapping_add(3u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v98 = bsl_r(v68, v97, v43);
							v99 = i86fec0ce6a0391fa(cx, fp.wrapping_add(3584), v68, a3, a4, a2, v80);
							v106 = add64(a0, cat_w(add_r(v98, mul_r(splat(4u32 as u32), and_r(and_r(v99, sub_r(v89, splat(1u32 as u32))), splat(536870911u32 as u32)))), R([vdupq_n_u32(0); 1])));
							v108 = { let a = l64(v106); let xs = words1(add_r(a4, splat(1u32 as u32))); let ys = [0; 16]; let b = bits(&v68); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
							v109 = bsl_r(v68, v108, v44);
							v110 = bsl_r(v68, v27, v45);
							v111 = add_r(v110, splat(4u32 as u32));
							v117 = lda_u32(add64(a0, cat_w(add_r(v111, splat(4u32.wrapping_mul(v57.wrapping_add(4u32)) as u32)), R([vdupq_n_u32(0); 1]))), v68);
							v118 = bsl_r(v68, v117, v46);
							sta_u32(add64(a0, cat_w(add_r(v118, mul_r(splat(4u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v68, v109);
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v72, v80, v81, v89, v90, v98, v109, v110, v118);
							break 'b10;
						} else {
							(v126, v127, v128, v129, v130, v131, v132, v133, v134) = (v38, v39, v40, v41, v42, v43, v44, v45, v46);
							break 'b10;
						}
					}
					if v52 {
						v136 = v35.wrapping_add(1u32);
						(v34, v35, v36, v37, v38, v39, v40, v41, v42, v43, v44, v45, v46) = (v51, v136, v55, v64, v126, v127, v128, v129, v130, v131, v132, v133, v134);
						continue 'l3;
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
		ib6fb0cef8f2ac8f1(cx, fp.wrapping_add(0), v0, v15, a1, a2, v19, a4);
		return ;
	}
}

/// `wave_head_settle`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i185ba5aa6c31b6e6(cx: Cx) {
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
	ic8d7e4495b6ee18b(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_gate_gate_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i18bb73a3398999e8(cx: Cx) {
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
	i655ffc6fb31cf761(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `phase_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19012f97e59f3897(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u32, a5: u64) {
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
	v90 = i888ae386a7591e0b(cx, fp.wrapping_add(25600), v13, a2, a5, 1u32, v86, v48, ((v88 as u32)), v52);
	v91 = i888ae386a7591e0b(cx, fp.wrapping_add(25600), v13, a2, a5, 1u32, v68, 6u32, 0u32, v50);
	v92 = i888ae386a7591e0b(cx, fp.wrapping_add(25600), v13, a2, a5, 1u32, v81, 2u32, 0u32, v53);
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
				i96625400bcb5a3c6(cx, fp.wrapping_add(25600), v100, a0, v44);
				v124 = (fp as u64).wrapping_add(34304);
				core::ptr::copy((v124 as u64) as *const u8, (v122 as u64) as *mut u8, 80);
				v127 = (((v122.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
				v128 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25600), v100, a0, v44);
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
			i4ecfb7c77b3c6652(cx, fp.wrapping_add(25600), v100, a0);
			v155 = (fp as u64).wrapping_add(40960);
			core::ptr::copy((v155 as u64) as *const u8, (v153 as u64) as *mut u8, 216);
			v157 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = i3670e0fb874030b9(cx, fp.wrapping_add(25600), v100, a2, a5, 1u32, v90, v157, true);
			v159 = ceq_r(v158, R([vdupq_n_u32(0); 1]));
			v160 = v159;
			v161 = bic_r(v100, v160);
			v162 = any(&v161);
			if v162 {
				v164 = i3670e0fb874030b9(cx, fp.wrapping_add(25600), v161, a2, a5, 1u32, v91, 0u32, false);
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
				v174 = i3670e0fb874030b9(cx, fp.wrapping_add(25600), v171, a2, a5, 1u32, v92, 0u32, false);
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
					v192 = ife9f1935861e5f21(cx, fp.wrapping_add(25600), v183, a2, a5, 1u32, v90, v52);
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
					v201 = ife9f1935861e5f21(cx, fp.wrapping_add(25600), v198, a2, a5, 1u32, v92, v53);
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
						v266 = i631770bb2803c254(cx, fp.wrapping_add(25600), v210, a0, a2, v52, a5);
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
					v284 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25600), v275, a5, a4, ((v46 as u64)));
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

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19227bb762b07328(cx: Cx) {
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
	i3542323cca8a005c(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wv_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i19291c2415fd4271(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v25: u32;
	let mut v32: u32;
	let mut v33: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v42: bool;
	let mut v40: bool;
	let mut v49: u32;
	let mut v46: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v61: u32;
	let mut v65: u32;
	let mut v74: R<1>;
	let mut v75: u32;
	let mut v76: u32;
	let mut v77: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v78: bool;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v110: u32;
	let mut v121: u32;
	let mut v135: u32;
	let mut v133: u32;
	let mut v147: u32;
	let mut v138: u32;
	'b3: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v25 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v33 = i7896aaca1c2df671(cx, fp.wrapping_add(3584), v2, a0, v32, a4);
		v35 = a0.wrapping_add(((v33 as u64)));
		v36 = (((v35 as u64)) as *const u32).read_unaligned();
		v37 = (v36 == 6u32);
		if v37 {
			v42 = v37;
			break 'b3;
		} else {
			v40 = (v36 == 8u32);
			v42 = v40;
			break 'b3;
		}
	}
	'b6: {
		if ((!v42)) {
			v49 = 4294967295u32;
			break 'b6;
		} else {
			v46 = (((v35 as u64)) as *const u32).read_unaligned();
			if ((v46 == 8u32)) {
				v49 = 4294967294u32;
				break 'b6;
			} else {
				'b11: {
					v52 = i3f2bf21c8ae0d2d0(cx, fp.wrapping_add(3584), v2, a0, v32);
					if ((v52 == 0u32)) {
						v56 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v61 = (((a0.wrapping_add(((v56.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
						v65 = (((a0.wrapping_add(((v61.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
						(v74, v75, v76, v77) = (v2, v65, v13, 4294967295u32);
						break 'b11;
					} else {
						v70 = (((a0.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						v71 = i889e68b74ceac600(cx, fp.wrapping_add(3584), v2, a1, v70);
						if ((v71 == 4294967295u32)) {
							(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
							break 'b11;
						} else {
							v86 = a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v71).wrapping_add(4u32))) as u64)));
							v87 = (((v86 as u64)) as *const u32).read_unaligned();
							if ((v87 == 4294967295u32)) {
								(v74, v75, v76, v77) = (v10, v13, 4294967293u32, v71);
								break 'b11;
							} else {
								v91 = (((v86 as u64)) as *const u32).read_unaligned();
								(v74, v75, v76, v77) = (v2, v91, v13, v71);
								break 'b11;
							}
						}
					}
				}
				v78 = any(&v74);
				if v78 {
					'b20: {
						if ((v75 == 4294967295u32)) {
							break 'b20;
						} else {
							if ((v75.checked_div(8u32).unwrap_or(0) != a5)) {
								break 'b20;
							} else {
								if v78 {
									'b29: {
										if ((v77 != 4294967295u32)) {
											v110 = (((a0.wrapping_add(((v33.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											if ((((v110 & 16777216u32)) != 0u32)) {
												'b34: {
													v121 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v77).wrapping_add(7u32))) as u64))) as u64)) as *const u32).read_unaligned();
													if ((v121 == 4294967295u32)) {
														v135 = 4294967295u32;
														break 'b34;
													} else {
														v133 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v121).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
														v135 = v133;
														break 'b34;
													}
												}
												'b37: {
													if ((v135 == 4294967295u32)) {
														break 'b37;
													} else {
														if ((v135.checked_div(8u32).unwrap_or(0) != a5)) {
															break 'b37;
														} else {
															break 'b29;
														}
													}
												}
												v138 = if any(&v74) { 4294967292u32 } else { v76 };
												v49 = v138;
												break 'b6;
											} else {
												break 'b29;
											}
										} else {
											break 'b29;
										}
									}
									if v78 {
										v147 = if any(&v74) { v75.checked_rem(8u32).unwrap_or(0) } else { v76 };
										v49 = v147;
										break 'b6;
									} else {
										v49 = v76;
										break 'b6;
									}
								} else {
									v49 = v76;
									break 'b6;
								}
							}
						}
					}
					v96 = if any(&v74) { 4294967295u32 } else { v76 };
					v49 = v96;
					break 'b6;
				} else {
					v49 = v76;
					break 'b6;
				}
			}
		}
	}
	return v49;
}

/// `k0_pass_count_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i195f6fddce2ba47a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u64;
	let mut v25: u32;
	v4 = k;
	v10 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v11 = ifb8ac3a607b61b54(cx, fp.wrapping_add(9216), v4, a0, v10);
	v12 = (((a2 as u64)) as *const u64).read_unaligned();
	v14 = ifb8ac3a607b61b54(cx, fp.wrapping_add(15872), v4, a0, ((v12 as u32)));
	v16 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	v17 = ifb8ac3a607b61b54(cx, fp.wrapping_add(9216), v4, a0, v16);
	v19 = (((v14.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v25 = (((v11.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(((v19 as u32)))) as u64))) as u64)) as *const u32).read_unaligned();
	return v25;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i1980ac17d61d0672(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v99: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v135: u32;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v146: u32;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v152: u32;
	let mut v153: R<1>;
	let mut v154: u32;
	let mut v157: u32;
	let mut v203: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v179: bool;
	let mut v214: u32;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v181: bool;
	let mut v215: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v219: u32;
	let mut v220: u32;
	let mut v225: u64;
	let mut v226: bool;
	let mut v194: u32;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v235: u64;
	let mut v236: bool;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v280: R<1>;
	let mut v281: bool;
	let mut v262: u64;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v265: u32;
	let mut v269: u32;
	let mut v270: R<1>;
	let mut v271: u32;
	let mut v274: u32;
	let mut v353: u64;
	let mut v354: R<2>;
	let mut v355: u64;
	let mut v358: u64;
	let mut v359: R<2>;
	let mut v360: u64;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v298: bool;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v300: bool;
	let mut v337: u32;
	let mut v303: u32;
	let mut v304: R<1>;
	let mut v305: u32;
	let mut v309: u32;
	let mut v310: R<1>;
	let mut v311: u32;
	let mut v313: u64;
	let mut v318: R<1>;
	let mut v320: u32;
	let mut v321: R<1>;
	let mut v322: u32;
	let mut v326: u32;
	let mut v327: R<1>;
	let mut v328: u32;
	let mut v330: u64;
	let mut v335: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(25088), v13);
	v67 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v67 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = if762121b01fc084b(cx, fp.wrapping_add(25088), v13, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v74 = id2ad57e00e046617(cx, fp.wrapping_add(25088), v13, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v91 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v92 = (v91 != 0u32);
			if v92 {
				v99 = v92;
				break 'b5;
			} else {
				v96 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v97 = (v96 != 0u32);
				v99 = v97;
				break 'b5;
			}
		}
		if v99 {
			return ;
		} else {
			v104 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v109 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v111 = cge_r(v104, splat(v109 as u32));
			v112 = and_r(v13, v111);
			v113 = bic_r(v13, v112);
			v114 = any(&v113);
			if v114 {
				v117 = cne_r(v104, splat(0u32 as u32));
				v118 = and_r(v113, v117);
				v119 = orr_r(v112, v118);
				v120 = bic_r(v113, v119);
				v121 = any(&v120);
				if v121 {
					'b16: {
						v125 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v126 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v120, v64, v125);
						v128 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v129 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v120, v64, v128);
						v131 = (((v129.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v133 = (((v126.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
						v134 = 4u32.wrapping_add(v133);
						v135 = (((v81 as u64)) as *const u32).read_unaligned();
						if v121 {
							if ((0u32 < v131)) {
								(v138, v139, v140, v141, v142, v143, v144) = (v120, 0u32, splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								'l17: loop {
									'b24: {
										v146 = (((base_on(&v138, (v129.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v147 = bsl_r(v138, splat(v146 as u32), v140);
										v148 = v146;
										v152 = 384u32.wrapping_add(4u32.wrapping_mul(v148.wrapping_mul(v139).wrapping_add(3u32)));
										v153 = bsl_r(v138, splat(v152 as u32), v141);
										v154 = v152;
										v157 = (((base_on(&v138, (v129.wrapping_add(((v154 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v157.wrapping_shr(28u32 as u32) != 2u32)) {
											(v172, v173, v174) = (v142, v143, v144);
											break 'b24;
										} else {
											v179 = any(&v138);
											if v179 {
												v181 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v138, v126, v129, v139, v135);
												if v181 {
													v186 = bsl_r(v138, add_r(v142, splat(((v157 & 268435455u32)) as u32)), v142);
													(v172, v173, v174) = (v186, v143, v144);
													break 'b24;
												} else {
													v190 = bsl_r(v138, add_r(v143, splat(((v157 & 268435455u32)) as u32)), v143);
													v192 = bsl_r(v138, add_r(v144, splat(1u32 as u32)), v144);
													(v172, v173, v174) = (v142, v190, v192);
													break 'b24;
												}
											} else {
												(v172, v173, v174) = (v142, v143, v144);
												break 'b24;
											}
										}
									}
									v175 = bic_r(v138, v119);
									v176 = any(&v175);
									if v176 {
										v194 = v139.wrapping_add(1u32);
										if v176 {
											if ((v194 < v131)) {
												(v138, v139, v140, v141, v142, v143, v144) = (v175, v194, v147, v153, v172, v173, v174);
												continue 'l17;
											} else {
												(v161, v162, v163) = (v173, v172, v174);
												break 'b16;
											}
										} else {
											(v161, v162, v163) = (v173, v172, v174);
											break 'b16;
										}
									} else {
										(v161, v162, v163) = (v173, v172, v174);
										break 'b16;
									}
								}
							} else {
								(v161, v162, v163) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b16;
							}
						} else {
							(v161, v162, v163) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b16;
						}
					}
					v164 = bic_r(v120, v119);
					v165 = any(&v164);
					if v165 {
						'b27: {
							v203 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v203 != 0u32)) {
								v214 = 0u32;
								break 'b27;
							} else {
								v209 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v210 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v164, v64, v209);
								v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v214 = v212;
								break 'b27;
							}
						}
						v215 = v78.wrapping_add(28u64);
						v216 = (((v215 as u64)) as *const u32).read_unaligned();
						v217 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v164, v64, v216);
						v219 = (((v217.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v220 = 4u32.wrapping_mul(v134);
						v225 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v214 as u32), v161))), R([vdupq_n_u32(0); 1])))[first(&v164) & 15] as u64);
						v226 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v164, v89, 4u32, v225);
						if ((!v226)) {
							return ;
						} else {
							if v165 {
								v235 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v220 as u32), add_r(splat(v219 as u32), v162))), R([vdupq_n_u32(0); 1])))[first(&v164) & 15] as u64);
								v236 = i26bf367cc1e72c2e(cx, fp.wrapping_add(25088), v164, v89, 7u32, v235);
								if ((!v236)) {
									return ;
								} else {
									if v165 {
										'b48: {
											v243 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v244 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v164, v64, v243);
											v245 = (((v215 as u64)) as *const u32).read_unaligned();
											v246 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v164, v64, v245);
											v248 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v249 = ifb8ac3a607b61b54(cx, fp.wrapping_add(25088), v164, v64, v248);
											if v165 {
												if ((0u32 < v131)) {
													(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v164, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v219 as u32), splat(v43 as u32), splat(v43 as u32), splat(v214 as u32));
													'l49: loop {
														'b54: {
															v262 = v129.wrapping_add(324u64);
															v263 = (((base_on(&v252, (v262 as u64)) as u64)) as *const u32).read_unaligned();
															v264 = bsl_r(v252, splat(v263 as u32), v254);
															v265 = v263;
															v269 = 384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v253).wrapping_add(3u32)));
															v270 = bsl_r(v252, splat(v269 as u32), v255);
															v271 = v269;
															v274 = (((base_on(&v252, (v129.wrapping_add(((v271 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((v274.wrapping_shr(28u32 as u32) != 2u32)) {
																(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v259, v260, v261);
																break 'b54;
															} else {
																v298 = any(&v252);
																if v298 {
																	v300 = i4cb16c497be59a5a(cx, fp.wrapping_add(25088), v252, v126, v129, v253, v135);
																	if v300 {
																		v303 = (((v262 as u64)) as *const u32).read_unaligned();
																		v304 = bsl_r(v252, splat(v303 as u32), v256);
																		v305 = v303;
																		v309 = 384u32.wrapping_add(4u32.wrapping_mul(v305.wrapping_mul(v253).wrapping_add(3u32)));
																		v310 = bsl_r(v252, splat(v309 as u32), v257);
																		v311 = v309;
																		v313 = v129.wrapping_add(((v311 as u64)));
																		(((v313 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v258))[last(&v252)] as u32));
																		v318 = bsl_r(v252, add_r(v258, splat(((v274 & 268435455u32)) as u32)), v258);
																		(v288, v289, v290, v291, v292, v293) = (v304, v310, v318, v259, v260, v261);
																		break 'b54;
																	} else {
																		v320 = (((v262 as u64)) as *const u32).read_unaligned();
																		v321 = bsl_r(v252, splat(v320 as u32), v259);
																		v322 = v320;
																		v326 = 384u32.wrapping_add(4u32.wrapping_mul(v322.wrapping_mul(v253).wrapping_add(3u32)));
																		v327 = bsl_r(v252, splat(v326 as u32), v260);
																		v328 = v326;
																		v330 = v129.wrapping_add(((v328 as u64)));
																		(((v330 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(536870912u32 as u32), v261))[last(&v252)] as u32));
																		v335 = bsl_r(v252, add_r(v261, splat(((v274 & 268435455u32)) as u32)), v261);
																		(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v321, v327, v335);
																		break 'b54;
																	}
																} else {
																	(v288, v289, v290, v291, v292, v293) = (v256, v257, v258, v259, v260, v261);
																	break 'b54;
																}
															}
														}
														v294 = bic_r(v252, v119);
														v295 = any(&v294);
														if v295 {
															v337 = v253.wrapping_add(1u32);
															if v295 {
																if ((v337 < v131)) {
																	(v252, v253, v254, v255, v256, v257, v258, v259, v260, v261) = (v294, v337, v264, v270, v288, v289, v290, v291, v292, v293);
																	continue 'l49;
																} else {
																	(v278, v279) = (v293, v290);
																	break 'b48;
																}
															} else {
																(v278, v279) = (v293, v290);
																break 'b48;
															}
														} else {
															(v278, v279) = (v293, v290);
															break 'b48;
														}
													}
												} else {
													(v278, v279) = (splat(v214 as u32), splat(v219 as u32));
													break 'b48;
												}
											} else {
												(v278, v279) = (splat(v214 as u32), splat(v219 as u32));
												break 'b48;
											}
										}
										v280 = bic_r(v164, v119);
										v281 = any(&v280);
										if v281 {
											(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v278)[last(&v280)] as u32));
											(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
											(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v279)[last(&v280)] as u32));
											(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v134);
											v353 = v249.wrapping_add(336u64);
											v354 = cat_w(v163, R([vdupq_n_u32(0); 1]));
											v355 = (((v353 as u64)) as *const u64).read_unaligned();
											(((v353 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v355 as u64), v354))[last(&v280)] as u64));
											v358 = v249.wrapping_add(328u64);
											v359 = cat_w(v161, R([vdupq_n_u32(0); 1]));
											v360 = (((v358 as u64)) as *const u64).read_unaligned();
											(((v358 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v360 as u64), v359))[last(&v280)] as u64));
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

