//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wave_retract_scan_inner`, called.
pub(super) unsafe extern "C" fn i04891948f1bfa9a3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v136: u32;
	let mut v141: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v153: u32;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v159: u32;
	let mut v161: u32;
	let mut v230: R<2>;
	let mut v231: u32;
	let mut v232: R<2>;
	let mut v233: R<4>;
	let mut v236: R<4>;
	let mut v234: bool;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v164: u32;
	let mut v165: R<2>;
	let mut v248: R<2>;
	let mut v350: u64;
	let mut v351: u64;
	let mut v166: u32;
	let mut v171: u64;
	let mut v172: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v242: R<2>;
	let mut v243: u32;
	let mut v244: R<2>;
	let mut v249: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v245: u32;
	let mut v282: u32;
	let mut v283: u64;
	let mut v284: u32;
	let mut v285: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v291: R<2>;
	let mut v294: R<2>;
	let mut v295: R<4>;
	let mut v197: u32;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v296: bool;
	let mut v203: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v298: R<2>;
	let mut v299: u32;
	let mut v300: R<2>;
	let mut v301: R<4>;
	let mut v342: u32;
	let mut v205: R<2>;
	let mut v209: R<2>;
	let mut v207: R<2>;
	let mut v270: u32;
	let mut v302: u32;
	let mut v220: u32;
	let mut v310: R<2>;
	let mut v311: R<4>;
	let mut v316: bool;
	let mut v312: R<2>;
	let mut v313: bool;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v331: R<4>;
	let mut v334: u32;
	v10 = k;
	v40 = 0u32;
	v42 = R([vdupq_n_u32(0); 2]);
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (fp as u64).wrapping_add(7936);
	v66 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(23552), v10[0], v10[1]);
	v68 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = i21caf6f2fed31640(cx, fp.wrapping_add(23552), v10[0], v10[1], a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23552), v10[0], v10[1], v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v10, v112);
			v114 = bic_r(v10, v113);
			v115 = any(&v114);
			if v115 {
				v118 = cne_r(v105, splat(0u32 as u32));
				v119 = and_r(v114, v118);
				v120 = orr_r(v113, v119);
				v121 = bic_r(v114, v120);
				v122 = any(&v121);
				if v122 {
					'b16: {
						v126 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v127 = ie1a04c412fb097b9(cx, fp.wrapping_add(23552), v121[0], v121[1], v65, v126);
						v129 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v130 = ie1a04c412fb097b9(cx, fp.wrapping_add(23552), v121[0], v121[1], v65, v129);
						v132 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v134 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v136 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						if ((v134 == 4u32)) {
							'b17: {
								v141 = (((v130.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								if ((v141 == 0u32)) {
									break 'b17;
								} else {
									v153 = (((v130.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									if ((v153 != 0u32)) {
										break 'b17;
									} else {
										if v122 {
											v159 = (((v130.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
											v161 = (((v130.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
											if v122 {
												if ((0u32 < v136)) {
													(v164, v165) = (0u32, splat(v40 as u32));
													'l36: loop {
														'b66: {
															'b47: {
																v166 = 8u32.wrapping_mul(v164);
																v171 = v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(5u32))) as u64)));
																v172 = (((v171 as u64)) as *const u32).read_unaligned();
																v178 = (((v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v179 = (v178 != 0u32);
																if ((v159 == 1u32)) {
																	if ((v172 == 1u32)) {
																		v197 = (((v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v166.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																		if ((v197 == v161)) {
																			'b72: {
																				if v179 {
																					v205 = bsl_r(v121, splat(2u32 as u32), v165);
																					v209 = v205;
																					break 'b72;
																				} else {
																					v207 = bsl_r(v121, splat(5u32 as u32), v165);
																					v209 = v207;
																					break 'b72;
																				}
																			}
																			(((v171 as u64)) as *mut u32).write_unaligned((words2(v209)[last(&v121)] as u32));
																			v203 = v209;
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
															if ((v159 == 2u32)) {
																if ((v172 == 3u32)) {
																	if v179 {
																		(((v171 as u64)) as *mut u32).write_unaligned(6u32);
																		v203 = v165;
																		break 'b66;
																	} else {
																		v203 = v165;
																		break 'b66;
																	}
																} else {
																	v203 = v165;
																	break 'b66;
																}
															} else {
																v203 = v165;
																break 'b66;
															}
														}
														if v122 {
															v220 = v164.wrapping_add(1u32);
															if v122 {
																if ((v220 < v136)) {
																	(v164, v165) = (v220, v203);
																	continue 'l36;
																} else {
																	(v145, v146) = (v121, v120);
																	break 'b16;
																}
															} else {
																(v145, v146) = (v121, v120);
																break 'b16;
															}
														} else {
															(v145, v146) = (v121, v120);
															break 'b16;
														}
													}
												} else {
													(v145, v146) = (v121, v120);
													break 'b16;
												}
											} else {
												(v145, v146) = (v121, v120);
												break 'b16;
											}
										} else {
											(v145, v146) = (v121, v120);
											break 'b16;
										}
									}
								}
							}
							v149 = orr_r(v120, v121);
							(v145, v146) = (v42, v149);
							break 'b16;
						} else {
							(v145, v146) = (v121, v120);
							break 'b16;
						}
					}
					v147 = any(&v145);
					if v147 {
						'b29: {
							if v147 {
								(v230, v231, v232, v233) = (v145, 0u32, splat(v40 as u32), splat64(0u64 as u64));
								'l28: loop {
									'b39: {
										v234 = any(&v230);
										if v234 {
											if ((0u32 < v136)) {
												(v242, v243, v244) = (v230, 0u32, splat(0u32 as u32));
												'l42: loop {
													'b57: {
														v245 = ifb4196587feac2b8(cx, fp.wrapping_add(23552), v242[0], v242[1], v127, v130, v243, v132, v134);
														if ((v245 == v231)) {
															v263 = bsl_r(v242, add_r(v244, splat(1u32 as u32)), v244);
															v266 = v263;
															break 'b57;
														} else {
															v266 = v244;
															break 'b57;
														}
													}
													v267 = bic_r(v242, v146);
													v268 = any(&v267);
													if v268 {
														v270 = v243.wrapping_add(1u32);
														if v268 {
															if ((v270 < v136)) {
																(v242, v243, v244) = (v267, v270, v266);
																continue 'l42;
															} else {
																v248 = v266;
																break 'b39;
															}
														} else {
															v248 = v266;
															break 'b39;
														}
													} else {
														v248 = v266;
														break 'b39;
													}
												}
											} else {
												v248 = splat(0u32 as u32);
												break 'b39;
											}
										} else {
											v248 = splat(0u32 as u32);
											break 'b39;
										}
									}
									'b52: {
										v249 = bic_r(v230, v146);
										v251 = ceq_r(v248, splat(0u32 as u32));
										v252 = and_r(v249, v251);
										v253 = bic_r(v249, v252);
										v254 = bic_r(v253, v146);
										v255 = any(&v254);
										if v255 {
											v282 = (((v79.wrapping_add((((2u32.wrapping_add(v231) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v283 = ie1a04c412fb097b9(cx, fp.wrapping_add(23552), v254[0], v254[1], v65, v282);
											v284 = (words2(v248)[first(&v254) & 7] as u32);
											v285 = i2e5a1d5af4fecb9a(cx, fp.wrapping_add(23552), v254[0], v254[1], v283, v284);
											v287 = ceq_r(v285, splat(4294967295u32 as u32));
											v288 = and_r(v254, v287);
											v289 = bic_r(v254, v287);
											v291 = bsl_r(v289, v285, bsl_r(v288, splat(268435455u32 as u32), v232));
											if v255 {
												if ((0u32 < v136)) {
													(v298, v299, v300, v301) = (v254, 0u32, v291, v233);
													'l69: loop {
														'b87: {
															v302 = ifb4196587feac2b8(cx, fp.wrapping_add(23552), v298[0], v298[1], v127, v130, v299, v132, v134);
															if ((v302 != v231)) {
																(v310, v311) = (v300, v301);
																break 'b87;
															} else {
																v316 = any(&v298);
																if v316 {
																	(((v130.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v299).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words2(v300)[last(&v298)] as u32));
																	v326 = cne_r(v300, splat(268435455u32 as u32));
																	v327 = and_r(v298, v326);
																	v329 = bsl_r(v327, add_r(v300, splat(1u32 as u32)), v300);
																	v331 = bsl_w(v327, add64(v301, splat64(1u64 as u64)), v301);
																	(v310, v311) = (v329, v331);
																	break 'b87;
																} else {
																	(v310, v311) = (v300, v301);
																	break 'b87;
																}
															}
														}
														v312 = bic_r(v298, v146);
														v313 = any(&v312);
														if v313 {
															v334 = v299.wrapping_add(1u32);
															if v313 {
																if ((v334 < v136)) {
																	(v298, v299, v300, v301) = (v312, v334, v310, v311);
																	continue 'l69;
																} else {
																	(v294, v295) = (v291, v311);
																	break 'b52;
																}
															} else {
																(v294, v295) = (v291, v311);
																break 'b52;
															}
														} else {
															(v294, v295) = (v291, v311);
															break 'b52;
														}
													}
												} else {
													(v294, v295) = (v291, v233);
													break 'b52;
												}
											} else {
												(v294, v295) = (v291, v233);
												break 'b52;
											}
										} else {
											(v294, v295) = (v232, v233);
											break 'b52;
										}
									}
									v296 = any(&v249);
									if v296 {
										v342 = v231.wrapping_add(1u32);
										if v296 {
											if ((v342 < 8u32)) {
												(v230, v231, v232, v233) = (v249, v342, v294, v295);
												continue 'l28;
											} else {
												v236 = v295;
												break 'b29;
											}
										} else {
											v236 = v295;
											break 'b29;
										}
									} else {
										v236 = v295;
										break 'b29;
									}
								}
							} else {
								v236 = splat64(0u64 as u64);
								break 'b29;
							}
						}
						v237 = bic_r(v145, v146);
						v238 = any(&v237);
						if v238 {
							v350 = v130.wrapping_add(344u64);
							v351 = (((v350 as u64)) as *const u64).read_unaligned();
							(((v350 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v351 as u64), v236))[last(&v237)] as u64));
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

/// `k0_pass_header_items`'s chunk of every lane.
pub(super) unsafe fn i05168c9fdd02b84f(cx: Cx) {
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
	if96dcd993c2416ef(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_rel_get`, called.
pub(super) unsafe extern "C" fn i0537223f7fe759d1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: u32, a4: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v20: u64;
	let mut v36: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v40: u32;
	let mut v44: u64;
	let mut v46: i32;
	let mut v61: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v68: u32;
	let mut v56: bool;
	let mut v70: u32;
	let mut v74: u64;
	let mut v78: u32;
	let mut v80: i32;
	let mut v84: u8;
	let mut v86: u32;
	let mut v97: u32;
	let mut v99: R<4>;
	let mut v92: u32;
	let mut v93: bool;
	'b4: {
		v3 = k;
		v16 = (a4 as u32);
		v20 = (((a0.wrapping_add(((a1.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((v20 != 0u64)) as i32)) != (0i64 as i32))) {
			v36 = a1;
			'l3: loop {
				'b9: {
					v40 = (((a0.wrapping_add(((v36.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v44 = (((a0.wrapping_add(((v36.wrapping_add(144u32) as u64))) as u64)) as *const u64).read_unaligned();
					v46 = (((a2 < v40)) as i32);
					if ((((((((v46 & ((((v44 != 0u64)) as i32)))) as u8)) as i32)) != (0i64 as i32))) {
						'b10: {
							v61 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v61 & 64u32)) != 0u32)) {
								v68 = v16;
								break 'b10;
							} else {
								v68 = v36;
								break 'b10;
							}
						}
						'b15: {
							v70 = v68.wrapping_add(((v44 as u32)));
							v74 = (((a0.wrapping_add(((v36.wrapping_add(152u32) as u64))) as u64)) as *const u64).read_unaligned();
							v78 = (((a0.wrapping_add(((v36.wrapping_add(160u32) as u64))) as u64)) as *const u32).read_unaligned();
							v80 = (((v74 != 0u64)) as i32);
							v84 = (((v80 & ((((a2 < v78)) as i32)))) as u8);
							v86 = v36.wrapping_add(((v74 as u32)));
							if ((((v84 as i32)) != (0i64 as i32))) {
								v92 = v86;
								break 'b15;
							} else {
								v92 = v70;
								break 'b15;
							}
						}
						v93 = any(&v3);
						if v93 {
							v36 = v92;
							continue 'l3;
						} else {
							(v54, v55) = (0u32, 0u32);
							break 'b9;
						}
					} else {
						(v54, v55) = (v40, v36);
						break 'b9;
					}
				}
				v56 = any(&v3);
				if v56 {
					v97 = a2.wrapping_sub(v54);
					v99 = i87d1961d8a56ce63(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, v55.wrapping_add(40u32), v97, a3);
					v34 = v99;
					break 'b4;
				} else {
					v34 = splat64(0u64 as u64);
					break 'b4;
				}
			}
		} else {
			v29 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = a2.wrapping_sub(v29);
			v32 = i87d1961d8a56ce63(cx, fp.wrapping_add(8704), v3[0], v3[1], a0, a1.wrapping_add(40u32), v30, a3);
			v34 = v32;
			break 'b4;
		}
	}
	return v34;
}

/// `wv_known_mask`, called.
pub(super) unsafe extern "C" fn i05fd3a13d5ceaad4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v4: u32;
	let mut v10: bool;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v20: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v54: u32;
	v0 = k;
	v4 = 0u32;
	v10 = false;
	(v12, v13, v14, v15, v16, v17) = (v0, 0u32, splat(v4 as u32), splat(v4 as u32), splat(if v10 { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v18 = any(&v12);
			if v18 {
				v22 = add_r(a1, splat(8u32 as u32));
				v25 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v12, v22), 1);
				v26 = bsl_r(v12, v25, v14);
				v28 = clt_r(splat(v13 as u32), v26);
				v29 = and_r(v12, v28);
				v30 = any(&v29);
				if v30 {
					v37 = bsl_r(v29, add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v13))) as u32)), v15);
					v40 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v29, v37), 1);
					v41 = ceq_r(v40, splat(2u32 as u32));
					v43 = orr_r(v41, ceq_r(v40, splat(4u32 as u32)));
					v46 = bsl_r(v29, orr_r(v43, ceq_r(v40, splat(5u32 as u32))), v16);
					v47 = v46;
					v48 = and_r(v29, v47);
					v51 = bsl_r(v48, orr_r(v17, splat(1u32.wrapping_shl(v13 as u32) as u32)), v17);
					if v30 {
						v54 = v13.wrapping_add(1u32);
						(v12, v13, v14, v15, v16, v17) = (v29, v54, v26, v37, v46, v51);
						continue 'l1;
					} else {
						v20 = v51;
						break 'b6;
					}
				} else {
					v20 = v17;
					break 'b6;
				}
			} else {
				v20 = v17;
				break 'b6;
			}
		}
		return v20;
	}
}

/// `k0_put`, called.
pub(super) unsafe extern "C" fn i063ba4cb76a95589(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: i64, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v1: R<2>;
	let mut v25: bool;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v68: u64;
	let mut v69: u32;
	let mut v73: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v86: u64;
	let mut v87: u32;
	let mut v91: u64;
	let mut v92: u32;
	let mut v94: i32;
	let mut v96: u64;
	let mut v104: u32;
	'b5: {
		v1 = k;
		v25 = ((((a0.wrapping_add(128u64) as u64)) as *const u8).read_unaligned() != 0);
		if v25 {
			v27 = a0.wrapping_add(32u64);
			v28 = (a1 as u64);
			v29 = v28.wrapping_mul(4u64);
			v30 = v27.wrapping_add(v29);
			v31 = (((v30 as u64)) as *const u32).read_unaligned();
			if ((v31 != 4294967295u32)) {
				'b8: {
					v35 = (fp as u64).wrapping_add(3328);
					core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 32);
					(((v35 as u64)) as *mut u32).write_unaligned(3u32);
					v38 = (fp as u64).wrapping_add(3332);
					(((v38 as u64)) as *mut u32).write_unaligned(6u32);
					v40 = (fp as u64).wrapping_add(3336);
					(((v40 as u64)) as *mut u32).write_unaligned(6u32);
					v42 = (fp as u64).wrapping_add(3340);
					(((v42 as u64)) as *mut u32).write_unaligned(3u32);
					v44 = (fp as u64).wrapping_add(3344);
					(((v44 as u64)) as *mut u32).write_unaligned(3u32);
					v46 = (fp as u64).wrapping_add(3348);
					(((v46 as u64)) as *mut u32).write_unaligned(3u32);
					v48 = (fp as u64).wrapping_add(3352);
					(((v48 as u64)) as *mut u32).write_unaligned(2u32);
					v50 = (fp as u64).wrapping_add(3356);
					(((v50 as u64)) as *mut u32).write_unaligned(2u32);
					v53 = (((v35.wrapping_add(v29) as u64)) as *const u32).read_unaligned();
					v54 = a0.wrapping_add(64u64);
					v56 = v54.wrapping_add(v28.wrapping_mul(8u64));
					v57 = (((v56 as u64)) as *const u64).read_unaligned();
					v58 = (((v30 as u64)) as *const u32).read_unaligned();
					ia07f5a77230c2271(cx, fp.wrapping_add(3072), v1[0], v1[1], v57, v58, 0u32, a2[0], a2[1], a2[2], a2[3]);
					v60 = (((v56 as u64)) as *const u64).read_unaligned();
					v61 = (((v30 as u64)) as *const u32).read_unaligned();
					ia07f5a77230c2271(cx, fp.wrapping_add(3072), v1[0], v1[1], v60, v61, 1u32, a3[0], a3[1], a3[2], a3[3]);
					if ((v53 > 2u32)) {
						v73 = (((v56 as u64)) as *const u64).read_unaligned();
						v74 = (((v30 as u64)) as *const u32).read_unaligned();
						ia07f5a77230c2271(cx, fp.wrapping_add(3072), v1[0], v1[1], v73, v74, 2u32, a4[0], a4[1], a4[2], a4[3]);
						break 'b8;
					} else {
						break 'b8;
					}
				}
				'b11: {
					if ((v53 > 3u32)) {
						v80 = (((v56 as u64)) as *const u64).read_unaligned();
						v81 = (((v30 as u64)) as *const u32).read_unaligned();
						{ let c0: R<4> = splat64(a5 as u64); ia07f5a77230c2271(cx, fp.wrapping_add(3072), v1[0], v1[1], v80, v81, 3u32, c0[0], c0[1], c0[2], c0[3]) };
						v83 = (((v56 as u64)) as *const u64).read_unaligned();
						v84 = (((v30 as u64)) as *const u32).read_unaligned();
						ia07f5a77230c2271(cx, fp.wrapping_add(3072), v1[0], v1[1], v83, v84, 4u32, a6[0], a6[1], a6[2], a6[3]);
						v86 = (((v56 as u64)) as *const u64).read_unaligned();
						v87 = (((v30 as u64)) as *const u32).read_unaligned();
						ia07f5a77230c2271(cx, fp.wrapping_add(3072), v1[0], v1[1], v86, v87, 5u32, a7[0], a7[1], a7[2], a7[3]);
						break 'b11;
					} else {
						break 'b11;
					}
				}
				v91 = (((v56 as u64)) as *const u64).read_unaligned();
				v92 = (((v30 as u64)) as *const u32).read_unaligned();
				v94 = (((a0.wrapping_add(132u64) as u64)) as *const i32).read_unaligned();
				v96 = (((v91.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
				(((v91.wrapping_add(((v96.wrapping_add(((4u32.wrapping_mul(v92) as u64))) as u64))) as u64)) as *mut i32).write_unaligned(v94);
				i8ff636215081d434(cx, fp.wrapping_add(4608), v1[0], v1[1], v91, v92, v94);
				v104 = (((v30 as u64)) as *const u32).read_unaligned();
				(((v30 as u64)) as *mut u32).write_unaligned(v104.wrapping_add(1u32));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v68 = a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64)));
	v69 = (((v68 as u64)) as *const u32).read_unaligned();
	(((v68 as u64)) as *mut u32).write_unaligned(v69.wrapping_add(1u32));
	return ;
}

/// `clif_tape_first_child`, called.
pub(super) unsafe extern "C" fn i06783a6f0f91bf0d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v10 = 0u32;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = (l64(a1)[first(&v0) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = orr_r(v14, v18);
		v20 = (l64(a2)[first(&v0) & 7] as u64);
		v22 = eq64(a2, splat64(v20 as u64));
		v23 = bic_r(v0, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v31 = lda_u32_o(add64(a1, splat64((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
				v33 = ceq_r(v31, splat(17u32 as u32));
				v34 = and_r(v0, v33);
				v35 = any(&v34);
				if v35 {
					v41 = if6df81f5f341ec98(cx, fp.wrapping_add(1536), v34[0], v34[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
					(v44, v45) = (v34, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(v10 as u32));
					break 'b6;
				}
			}
			v46 = bic_r(v0, v44);
			v47 = any(&v46);
			if v47 {
				v49 = i2dcbfd14890f67f2(cx, fp.wrapping_add(1536), v46[0], v46[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
				v50 = bsl_r(v46, v49, v45);
				v39 = v50;
				break 'b5;
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v37 = i2406ec959cfb4fe8(cx, fp.wrapping_add(0), v0[0], v0[1], v11, v15, v20, a3[0], a3[1]);
			v39 = v37;
			break 'b5;
		}
	}
	return v39;
}

/// `own_get`, called.
pub(super) unsafe extern "C" fn i06871d8c506b31f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v12: bool;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v33: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	'b3: {
		v0 = k;
		v12 = ((((a0.wrapping_add(24u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v16 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v12 {
			v21 = a0.wrapping_add(32u64);
			v23 = add_r(splat(v16 as u32), mul_r(splat(4u32 as u32), a1));
			v26 = ldg_u32_o((0u64.wrapping_add((v14 as u64))) as *const u8, ix_on(v0, v23), 1);
			v27 = ia8eb6bb80875b62f(cx, fp.wrapping_add(8704), v0[0], v0[1], v21, v26[0], v26[1], a2[0], a2[1]);
			v33 = v27;
			break 'b3;
		} else {
			v30 = i5b5ec2fa34772dd4(cx, fp.wrapping_add(10240), v0[0], v0[1], v17, v19.wrapping_add(40u32), a1[0], a1[1], a2[0], a2[1]);
			v31 = v30;
			v33 = v31;
			break 'b3;
		}
	}
	return v33;
}

/// `src_place_pass`, called.
pub(super) unsafe extern "C" fn i06a71cb00f58c067(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7_0: uint32x4_t, a7_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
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
	v29 = i5866e28b7cc16824(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a3, v19, a6, v28, a7[0], a7[1]);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 2])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `i128_max`, called.
pub(super) unsafe extern "C" fn i06ef74c7ffd1f1a5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64) {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v6: i64;
	let mut v8: i64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: bool;
	let mut v16: bool;
	let mut v14: bool;
	let mut v18: bool;
	let mut v23: u64;
	let mut v27: i64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v11 = (v6 < v8);
		if v11 {
			v16 = v11;
			break 'b3;
		} else {
			v14 = (v6 == v8);
			if v14 {
				v18 = (v9 < v10);
				v16 = v18;
				break 'b3;
			} else {
				v16 = v14;
				break 'b3;
			}
		}
	}
	'b8: {
		if v16 {
			v23 = v10;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		if v16 {
			v27 = v8;
			break 'b11;
		} else {
			v27 = v6;
			break 'b11;
		}
	}
	v28 = (fp as u64).wrapping_add(4096);
	(((v28.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v23);
	(((v28.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v27);
	v33 = (fp as u64).wrapping_add(1024);
	core::ptr::copy((v28 as u64) as *const u8, (v33 as u64) as *mut u8, 16);
	v35 = (fp as u64).wrapping_add(1536);
	core::ptr::copy((v33 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
	return ;
}

/// `k0_pass_docs`'s chunk of every lane.
pub(super) unsafe fn i06f99e46a296cfaf(cx: Cx) {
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
	ic159db61f13b98f6(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `intern_scan_inner`, called.
pub(super) unsafe extern "C" fn i075ad98034a70a71(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v14: R<2>;
	let mut v47: u32;
	let mut v59: bool;
	let mut v75: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v80: u32;
	let mut v81: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<2>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v146: R<2>;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v153: R<4>;
	let mut v156: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v167: u64;
	let mut v169: u64;
	let mut v173: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<4>;
	let mut v188: R<4>;
	let mut v189: R<2>;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: u64;
	let mut v208: u64;
	let mut v209: u32;
	let mut v213: u32;
	let mut v215: u64;
	let mut v216: u32;
	let mut v220: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v227: u32;
	let mut v229: u64;
	let mut v230: u32;
	let mut v234: u32;
	let mut v237: u32;
	let mut v241: u64;
	let mut v245: u64;
	let mut v247: R<2>;
	let mut v248: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v147: R<2>;
	let mut v268: bool;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v277: u64;
	let mut v279: u32;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v303: R<4>;
	let mut v305: R<4>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v691: u64;
	let mut v692: u32;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v327: R<4>;
	let mut v328: R<4>;
	let mut v329: R<4>;
	let mut v332: R<4>;
	let mut v333: R<4>;
	let mut v335: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v348: R<4>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v363: R<2>;
	let mut v364: u32;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v377: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v382: bool;
	let mut v368: R<2>;
	let mut v385: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: bool;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: bool;
	let mut v397: u32;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v425: R<4>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v431: R<2>;
	let mut v432: R<4>;
	let mut v434: R<2>;
	let mut v435: R<4>;
	let mut v437: R<4>;
	let mut v440: R<4>;
	let mut v441: R<4>;
	let mut v446: u64;
	let mut v447: u32;
	let mut v451: u32;
	let mut v452: R<2>;
	let mut v454: u64;
	let mut v455: u32;
	let mut v459: u32;
	let mut v460: R<2>;
	let mut v462: u64;
	let mut v463: u32;
	let mut v467: u32;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v472: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v486: R<2>;
	let mut v487: R<2>;
	let mut v488: bool;
	let mut v407: u32;
	let mut v408: R<4>;
	let mut v410: R<4>;
	let mut v412: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v417: R<2>;
	let mut v491: u32;
	let mut v492: u32;
	let mut v495: i32;
	let mut v496: u64;
	let mut v499: i32;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: R<4>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v517: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v536: bool;
	let mut v520: R<2>;
	let mut v522: R<2>;
	let mut v523: u32;
	let mut v524: R<4>;
	let mut v526: R<2>;
	let mut v527: u32;
	let mut v530: R<2>;
	let mut v531: bool;
	let mut v422: u32;
	let mut v589: R<4>;
	let mut v590: R<4>;
	let mut v591: R<2>;
	let mut v592: R<2>;
	let mut v593: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: bool;
	let mut v538: R<2>;
	let mut v628: u32;
	let mut v629: u32;
	let mut v630: u32;
	let mut v631: R<2>;
	let mut v632: u32;
	let mut v603: R<2>;
	let mut v604: u32;
	let mut v605: R<2>;
	let mut v540: u32;
	let mut v541: u32;
	let mut v542: u32;
	let mut v544: i32;
	let mut v545: u64;
	let mut v548: i32;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v556: R<2>;
	let mut v558: R<4>;
	let mut v559: R<2>;
	let mut v565: u32;
	let mut v566: u32;
	let mut v568: i32;
	let mut v569: u64;
	let mut v572: i32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v580: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v587: R<2>;
	let mut v639: R<2>;
	let mut v640: R<2>;
	let mut v641: bool;
	let mut v606: bool;
	let mut v643: R<4>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v653: R<2>;
	let mut v654: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v611: bool;
	let mut v657: R<4>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: R<2>;
	let mut v663: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v671: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v615: R<2>;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v619: u32;
	let mut v677: R<2>;
	let mut v678: R<2>;
	let mut v680: R<2>;
	let mut v684: R<2>;
	let mut v687: R<4>;
	let mut v688: R<2>;
	let mut v625: u32;
	v14 = k;
	v47 = 0u32;
	v59 = false;
	v75 = 0u64;
	v77 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v80 = (((a3 as u64)) as *const u32).read_unaligned();
	v81 = (fp as u64).wrapping_add(8704);
	v82 = (fp as u64).wrapping_add(14336);
	id61a63ee2e419770(cx, fp.wrapping_add(46080), v14[0], v14[1]);
	v84 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v84 as u64) as *const u8, (v82 as u64) as *mut u8, 176);
	core::ptr::copy((v82 as u64) as *const u8, (v81 as u64) as *mut u8, 176);
	v87 = i21caf6f2fed31640(cx, fp.wrapping_add(46080), v14[0], v14[1], a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i7ae4700ab417ae6a(cx, fp.wrapping_add(46080), v14[0], v14[1], v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v77) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v79) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v14, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v80) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words2(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((fp as u64).wrapping_add(20992), 168);
			v151 = fla((fp as u64).wrapping_add(26368), 168);
			i87d4e8cb133d8b48(cx, fp.wrapping_add(46080), v14[0], v14[1], v81, v95, v98);
			v153 = fla((fp as u64).wrapping_add(58880), 168);
			cpyb((fp as u64).wrapping_add(26368), (fp as u64).wrapping_add(58880), &v14, 168);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26368), &v14, 168);
			v156 = (fp as u64).wrapping_add(31744);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = ie1a04c412fb097b9(cx, fp.wrapping_add(46080), v14[0], v14[1], v81, v158);
			v160 = (fp as u64).wrapping_add(46336);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (fp as u64).wrapping_add(46344);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v167 = (fp as u64).wrapping_add(47104);
			core::ptr::copy((v160 as u64) as *const u8, (v167 as u64) as *mut u8, 16);
			v169 = (fp as u64).wrapping_add(32256);
			core::ptr::copy((v167 as u64) as *const u8, (v169 as u64) as *mut u8, 16);
			core::ptr::copy((v169 as u64) as *const u8, (v156 as u64) as *mut u8, 16);
			v173 = (((v169.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v175 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v176 = ie1a04c412fb097b9(cx, fp.wrapping_add(46080), v14[0], v14[1], v81, v175);
			v178 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v179 = ie1a04c412fb097b9(cx, fp.wrapping_add(46080), v14[0], v14[1], v81, v178);
			v180 = fla((fp as u64).wrapping_add(21016), 168);
			v181 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v183 = lda_u32_o(add64(v181, splat64(332u64 as u64)), v14);
			v186 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64)) as *const u8, iota(0), 168);
			v187 = fla((fp as u64).wrapping_add(33792), 24);
			v188 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 168);
			v189 = sub_r(v183, splat(1u32 as u32));
			v190 = fla((fp as u64).wrapping_add(34560), 24);
			v191 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v14) as u64 * 168)) as *const u64).read_unaligned();
			i4ea2f77887995d0e(cx, fp.wrapping_add(46080), v14[0], v14[1], v191, v189[0], v189[1]);
			v193 = fla((fp as u64).wrapping_add(48640), 24);
			cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(48640), &v14, 24);
			cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(34560), &v14, 24);
			v196 = ic7369d3db24e2874(cx, fp.wrapping_add(46080), v14[0], v14[1], v187[0], v187[1], v187[2], v187[3]);
			v197 = ib52aff5fa80d35a8(cx, fp.wrapping_add(46080), v14[0], v14[1], v156, v187[0], v187[1], v187[2], v187[3], v196[0], v196[1], v196[2], v196[3]);
			v199 = ceq_r(v197, splat(4294967295u32 as u32));
			v200 = bic_r(v14, v199);
			v201 = bsl_r(v200, splat(0u32 as u32), v183);
			v202 = add_r(v201, splat(2u32 as u32));
			v204 = add_r(v202, mul_r(splat(2u32 as u32), v186));
			v205 = (fp as u64).wrapping_add(46080);
			core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
			v207 = (((v205 as u64)) as *const u64).read_unaligned();
			v208 = (fp as u64).wrapping_add(46088);
			v209 = (((v208 as u64)) as *const u32).read_unaligned();
			v213 = (((v207.wrapping_add(((v209.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
			v215 = (((v205 as u64)) as *const u64).read_unaligned();
			v216 = (((v208 as u64)) as *const u32).read_unaligned();
			v220 = (((v215.wrapping_add(((v216.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
			v222 = (((v205 as u64)) as *const u64).read_unaligned();
			v223 = (((v208 as u64)) as *const u32).read_unaligned();
			v227 = (((v222.wrapping_add(((v223.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
			v229 = (((v205 as u64)) as *const u64).read_unaligned();
			v230 = (((v208 as u64)) as *const u32).read_unaligned();
			v234 = (((v229.wrapping_add(((v230.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v237 = v234.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v241 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v245 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v14, 0u32, splat(v47 as u32), splat(if v59 { u32::MAX } else { 0 }), splat(if v59 { u32::MAX } else { 0 }), splat(v47 as u32), splat64(v75 as u64), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32), splat(v47 as u32));
			'l14: loop {
				'b19: {
					v268 = any(&v247);
					if v268 {
						v272 = clt_r(splat(v248 as u32), v204);
						v273 = and_r(v247, v272);
						v274 = any(&v273);
						if v274 {
							'b24: {
								v277 = iba5ce6d37f2c6b00(cx, fp.wrapping_add(46080), v273[0], v273[1], v150[0], v150[1], v150[2], v150[3], v176, v201[0], v201[1], v204[0], v204[1], v248, v245, a30[0], a30[1], a31, a27);
								v279 = (v277.wrapping_shr(32u64 as u32) as u32);
								v282 = clt_r(a30, splat(((v277 as u32)) as u32));
								v283 = and_r(v273, v282);
								v284 = bic_r(v273, v282);
								v286 = mul64(cat_w(a30, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
								v288 = ld_u32(base_on(&v283, 0u64.wrapping_add((v245 as u64))), ix_on(v283, a30), 4);
								v290 = bsl_r(v284, splat(4294967295u32 as u32), bsl_r(v283, v288, v249));
								v291 = bsl_r(v273, splat(if false { u32::MAX } else { 0 }), v250);
								v292 = bsl_r(v273, splat(if false { u32::MAX } else { 0 }), v251);
								v293 = bsl_r(v273, splat(4294967295u32 as u32), v252);
								v295 = cne_r(v290, splat(4294967295u32 as u32));
								v296 = and_r(v273, v295);
								v297 = any(&v296);
								if v297 {
									v300 = fla((fp as u64).wrapping_add(38144), 32);
									v301 = fla((fp as u64).wrapping_add(39168), 32);
									i4a4c531eabb4884f(cx, fp.wrapping_add(46080), v296[0], v296[1], v150[0], v150[1], v150[2], v150[3], v176, v179, v201[0], v201[1], v290[0], v290[1]);
									v303 = fla((fp as u64).wrapping_add(53760), 32);
									cpyb((fp as u64).wrapping_add(39168), (fp as u64).wrapping_add(53760), &v296, 32);
									v305 = add64(v300, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38144).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 32), &v296, 24);
									v309 = cne_r(ld_u8(((fp as u64).wrapping_add(39168).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v311 = cne_r(ld_u8(((fp as u64).wrapping_add(39168).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 2]));
									v313 = ld_u32(((fp as u64).wrapping_add(39168).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v314 = bsl_r(v296, v309, v291);
									v315 = bsl_r(v296, v311, v292);
									v316 = bsl_r(v296, v313, v293);
									(v319, v320, v321) = (v314, v315, v316);
									break 'b24;
								} else {
									(v319, v320, v321) = (v291, v292, v293);
									break 'b24;
								}
							}
							'b27: {
								v322 = v319;
								v323 = and_r(v273, v322);
								v324 = bic_r(v273, v322);
								v325 = any(&v323);
								if v325 {
									v327 = fla((fp as u64).wrapping_add(38144), 32);
									v328 = ic7369d3db24e2874(cx, fp.wrapping_add(46080), v323[0], v323[1], v327[0], v327[1], v327[2], v327[3]);
									v329 = bsl_w(v323, v328, v253);
									v332 = v329;
									break 'b27;
								} else {
									v332 = v253;
									break 'b27;
								}
							}
							'b30: {
								v333 = bsl_w(v324, splat64(0u64 as u64), v332);
								if v325 {
									v335 = fla((fp as u64).wrapping_add(38144), 32);
									v336 = ib52aff5fa80d35a8(cx, fp.wrapping_add(46080), v323[0], v323[1], v156, v335[0], v335[1], v335[2], v335[3], v333[0], v333[1], v333[2], v333[3]);
									v337 = bsl_r(v323, v336, v254);
									v340 = v337;
									break 'b30;
								} else {
									v340 = v254;
									break 'b30;
								}
							}
							v341 = bsl_r(v324, splat(4294967295u32 as u32), v340);
							v342 = and_r(v319, v320);
							v343 = ceq_r(v341, splat(4294967295u32 as u32));
							v344 = and_r(v342, v343);
							v345 = mul_r(splat(2u32 as u32), a30);
							v348 = add64(splat64(a28 as u64), mul64(cat_w(v345, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v349 = v344;
							v350 = and_r(v273, v349);
							v351 = bic_r(v273, v349);
							v353 = bsl_r(v351, splat(4294967295u32 as u32), bsl_r(v350, v290, v255));
							{ let i = words2(v345); stj_u32(v273, v353, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v355 = add_r(v345, splat(1u32 as u32));
							v358 = add64(splat64(a28 as u64), mul64(cat_w(v355, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
							v359 = lo::<2, 4>(v333);
							{ let i = words2(v355); stj_u32(v273, v359, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v363, v364, v365) = (v273, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v366 = any(&v363);
									if v366 {
										v377 = and_r(v344, clt_r(splat(v364 as u32), a30));
										v380 = and_r(v377, ceq_r(v365, splat(4294967295u32 as u32)));
										v381 = and_r(v363, v380);
										v382 = any(&v381);
										if v382 {
											'b41: {
												v385 = 2u32.wrapping_mul(v364);
												v388 = a28.wrapping_add((((v385 as u64)).wrapping_mul(4u64)));
												v389 = (((v388 as u64)) as *const u32).read_unaligned();
												v390 = (v389 != 4294967295u32);
												if v390 {
													v397 = (((a28.wrapping_add((((v385.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v399 = bsl_r(v381, ceq_r(splat(v397 as u32), v359), splat(if v390 { u32::MAX } else { 0 }));
													v402 = v399;
													break 'b41;
												} else {
													v402 = splat(if v390 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v403 = v402;
												v404 = and_r(v381, v403);
												v405 = any(&v404);
												if v405 {
													v407 = (((v388 as u64)) as *const u32).read_unaligned();
													v408 = fla((fp as u64).wrapping_add(41472), 32);
													{ let c0: R<2> = splat(v407 as u32); i4a4c531eabb4884f(cx, fp.wrapping_add(46080), v404[0], v404[1], v150[0], v150[1], v150[2], v150[3], v176, v179, v201[0], v201[1], c0[0], c0[1]) };
													v410 = fla((fp as u64).wrapping_add(53760), 32);
													cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(53760), &v404, 32);
													v412 = fla((fp as u64).wrapping_add(38144), 32);
													v413 = i5ab76ffca871b6f4(cx, fp.wrapping_add(46080), v404[0], v404[1], v408[0], v408[1], v408[2], v408[3], v412[0], v412[1], v412[2], v412[3]);
													v414 = bsl_r(v404, v413, v402);
													v417 = v414;
													break 'b47;
												} else {
													v417 = v402;
													break 'b47;
												}
											}
											v418 = v417;
											v419 = and_r(v381, v418);
											v420 = bsl_r(v419, splat(v364 as u32), v365);
											if v382 {
												v422 = v364.wrapping_add(1u32);
												(v363, v364, v365) = (v381, v422, v420);
												continue 'l31;
											} else {
												v368 = v420;
												break 'b36;
											}
										} else {
											v368 = v365;
											break 'b36;
										}
									} else {
										v368 = v365;
										break 'b36;
									}
								}
								'b42: {
									v370 = and_r(v344, ceq_r(v368, splat(4294967295u32 as u32)));
									v371 = v370;
									v372 = and_r(v273, v371);
									v373 = bic_r(v273, v371);
									v374 = any(&v372);
									if v374 {
										v425 = fla((fp as u64).wrapping_add(38144), 32);
										v426 = ic031089fd0091ca7(cx, fp.wrapping_add(46080), v372[0], v372[1], v425[0], v425[1], v425[2], v425[3]);
										v427 = bsl_r(v372, v426, v256);
										v430 = v427;
										break 'b42;
									} else {
										v430 = v256;
										break 'b42;
									}
								}
								'b49: {
									v431 = bsl_r(v373, splat(0u32 as u32), v430);
									v432 = fla((fp as u64).wrapping_add(41728), 8);
									v434 = bsl_r(v373, splat(0u32 as u32), bsl_r(v372, splat(1u32 as u32), v257));
									v435 = fla((fp as u64).wrapping_add(41984), 8);
									i2b9c99b53d268848(cx, fp.wrapping_add(46080), v273[0], v273[1], v434[0], v434[1], a30[0], a30[1], a31, a27);
									v437 = fla((fp as u64).wrapping_add(49152), 8);
									cpyb((fp as u64).wrapping_add(41984), (fp as u64).wrapping_add(49152), &v273, 8);
									cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(41984), &v273, 8);
									v440 = fla((fp as u64).wrapping_add(42240), 8);
									v441 = fla((fp as u64).wrapping_add(42496), 8);
									i2b9c99b53d268848(cx, fp.wrapping_add(46080), v273[0], v273[1], v431[0], v431[1], a30[0], a30[1], a31, a27);
									cpyb((fp as u64).wrapping_add(42496), (fp as u64).wrapping_add(49152), &v273, 8);
									cpyb((fp as u64).wrapping_add(42240), (fp as u64).wrapping_add(42496), &v273, 8);
									core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
									v446 = (((v205 as u64)) as *const u64).read_unaligned();
									v447 = (((v208 as u64)) as *const u32).read_unaligned();
									v451 = (((v446.wrapping_add(((v447.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									v452 = bsl_r(v273, splat(v451 as u32), v258);
									core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
									v454 = (((v205 as u64)) as *const u64).read_unaligned();
									v455 = (((v208 as u64)) as *const u32).read_unaligned();
									v459 = (((v454.wrapping_add(((v455.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									v460 = bsl_r(v273, splat(v459 as u32), v259);
									core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
									v462 = (((v205 as u64)) as *const u64).read_unaligned();
									v463 = (((v208 as u64)) as *const u32).read_unaligned();
									v467 = (((v462.wrapping_add(((v463.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v468 = bsl_r(v273, splat(v467 as u32), v260);
									v469 = ld_u32(((fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v472 = and_r(v370, clt_r(add_r(v452, v469), splat(v220 as u32)));
									v473 = v472;
									v474 = and_r(v273, v473);
									v475 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v479 = and_r(v472, cle_r(add_r(add_r(v460, v475), v431), splat(v227 as u32)));
									v480 = v479;
									v481 = and_r(v273, v480);
									v482 = ld_u32(((fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
									v486 = and_r(v479, clt_r(add_r(v468, v482), splat(v237 as u32)));
									v487 = and_r(v273, v486);
									v488 = any(&v487);
									if v488 {
										core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
										v491 = (((v208 as u64)) as *const u32).read_unaligned();
										v492 = v491.wrapping_add(88u32);
										v495 = (((v492 & ((!0u32)))) as i32);
										v496 = (((v205 as u64)) as *const u64).read_unaligned();
										v499 = (((v496.wrapping_add(((v492 as u64))) as u64)) as *const i32).read_unaligned();
										v503 = bsl_r(v487, splat(((v495.wrapping_add(v499.wrapping_mul((1i64 as i32))) as u32)) as u32), v261);
										v504 = add_r(v503, v460);
										v505 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
										v506 = add_r(v504, v505);
										v507 = fla((fp as u64).wrapping_add(44288), 4);
										v508 = fla((fp as u64).wrapping_add(38152), 32);
										v509 = ld_u32(((fp as u64).wrapping_add(38152)) as *const u8, iota(0), 32);
										stj_u32(v487, v509, |j| (((fp as u64).wrapping_add(44288)).wrapping_add(j as u64 * 4)) as *mut u8);
										(v533, v534, v535) = (v487, v262, v506);
										'l48: loop {
											'b58: {
												v536 = any(&v533);
												if v536 {
													v589 = fla((fp as u64).wrapping_add(38144), 32);
													v590 = fla((fp as u64).wrapping_add(44544), 4);
													v591 = i1f9bd83f40fa5d72(cx, fp.wrapping_add(46080), v533[0], v533[1], v589[0], v589[1], v589[2], v589[3], v507[0], v507[1], v507[2], v507[3], v590[0], v590[1], v590[2], v590[3]);
													v592 = bsl_r(v533, v591, v534);
													v593 = cne_r(v591, splat(0u32 as u32));
													v596 = and_r(v593, cne_r(v592, splat(4294967295u32 as u32)));
													v597 = and_r(v533, v596);
													v598 = any(&v597);
													if v598 {
														(v603, v604, v605) = (v597, 0u32, v535);
														'l60: loop {
															v606 = any(&v603);
															if v606 {
																v609 = clt_r(splat(v604 as u32), v592);
																v610 = and_r(v603, v609);
																v611 = any(&v610);
																if v611 {
																	v615 = bsl_r(v610, add_r(v605, splat(1u32 as u32)), v605);
																	v617 = add64(splat64(v173 as u64), cat_w(v605, R([vdupq_n_u32(0); 2])));
																	v618 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
																	v619 = 8u32.wrapping_mul(v604);
																	{ let i = words2(v605); stj_u8(v610, and_r(R(core::array::from_fn(|r| vshlq_u32(v618.0[r], vdupq_n_s32(-(((v619 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v611 {
																		v625 = v604.wrapping_add(1u32);
																		(v603, v604, v605) = (v610, v625, v615);
																		continue 'l60;
																	} else {
																		(v533, v534, v535) = (v597, v592, v615);
																		continue 'l48;
																	}
																} else {
																	(v533, v534, v535) = (v597, v592, v605);
																	continue 'l48;
																}
															} else {
																(v533, v534, v535) = (v597, v592, v605);
																continue 'l48;
															}
														}
													} else {
														v538 = v592;
														break 'b58;
													}
												} else {
													v538 = v534;
													break 'b58;
												}
											}
											core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
											v540 = (((v208 as u64)) as *const u32).read_unaligned();
											v541 = v540.wrapping_add(64u32);
											v542 = (!7u32);
											v544 = (((v541 & v542)) as i32);
											v545 = (((v205 as u64)) as *const u64).read_unaligned();
											v548 = (((v545.wrapping_add(((v541 as u64))) as u64)) as *const i32).read_unaligned();
											v552 = bsl_r(v487, splat(((v544.wrapping_add(v548.wrapping_mul((8i64 as i32))) as u32)) as u32), v263);
											v553 = ld_u32(((fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v556 = add_r(v552, mul_r(splat(8u32 as u32), add_r(v452, v553)));
											v558 = add64(splat64(v173 as u64), cat_w(v556, R([vdupq_n_u32(0); 2])));
											v559 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											{ let i = words2(v556); stj_u64(v487, cat_w(add_r(add_r(v460, v559), v431), R([vdupq_n_u32(0); 2])), |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v156 as u64) as *const u8, (v205 as u64) as *mut u8, 16);
											v565 = (((v208 as u64)) as *const u32).read_unaligned();
											v566 = v565.wrapping_add(72u32);
											v568 = (((v566 & v542)) as i32);
											v569 = (((v205 as u64)) as *const u64).read_unaligned();
											v572 = (((v569.wrapping_add(((v566 as u64))) as u64)) as *const i32).read_unaligned();
											v576 = bsl_r(v487, splat(((v568.wrapping_add(v572.wrapping_mul((8i64 as i32))) as u32)) as u32), v264);
											v577 = ld_u32(((fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v580 = add_r(v576, mul_r(splat(8u32 as u32), add_r(v452, v577)));
											{ let i = words2(v580); stj_u64(v487, v333, |j| ((0u64.wrapping_add((v173 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v584 = add_r(splat(v213 as u32), v452);
											v585 = ld_u32(((fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
											v587 = bsl_r(v487, add_r(v584, v585), splat(4294967295u32 as u32));
											(v513, v514, v515, v516, v517) = (v587, v538, v503, v552, v576);
											break 'b49;
										}
									} else {
										(v513, v514, v515, v516, v517) = (splat(4294967295u32 as u32), v262, v261, v263, v264);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words2(a30); stj_u32(v273, v513, |j| ((0u64.wrapping_add((v241 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v520 = bic_r(v273, v486);
									v522 = bsl_r(v520, splat(0u32 as u32), bsl_r(v487, splat(1u32 as u32), v265));
									v523 = iff6d1abd5b5387bc(cx, fp.wrapping_add(46080), v273[0], v273[1], v522[0], v522[1], a30[0], a30[1], a31, a27);
									v524 = fla((fp as u64).wrapping_add(44288), 4);
									v526 = bsl_r(v520, splat(0u32 as u32), bsl_r(v487, v431, v266));
									v527 = iff6d1abd5b5387bc(cx, fp.wrapping_add(46080), v273[0], v273[1], v526[0], v526[1], a30[0], a30[1], a31, a27);
									stj_u32(v273, splat(v527 as u32), |j| (((fp as u64).wrapping_add(44288)).wrapping_add(j as u64 * 4)) as *mut u8);
									v530 = and_r(v273, v109);
									v531 = any(&v530);
									if v531 {
										v628 = (words2(v452)[first(&v530) & 7] as u32);
										v629 = (words2(v468)[first(&v530) & 7] as u32);
										v630 = (words2(v460)[first(&v530) & 7] as u32);
										v631 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(44288)) as *const u32).add(4 * r))));
										v632 = (((fp as u64).wrapping_add(44288).wrapping_add(first(&v530) as u64 * 4)) as *const u32).read_unaligned();
										ib3fd177f7ebf67ee(cx, fp.wrapping_add(46080), v530[0], v530[1], v156, v213, v628, v523, v629, v630, v632);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v639 = and_r(v319, cne_r(v321, splat(4294967295u32 as u32)));
									v640 = and_r(v273, v639);
									v641 = any(&v640);
									if v641 {
										'b70: {
											v643 = fla((fp as u64).wrapping_add(44544), 4);
											stj_u32(v640, v341, |j| (((fp as u64).wrapping_add(44544)).wrapping_add(j as u64 * 4)) as *mut u8);
											v647 = and_r(ceq_r(v320, R([vdupq_n_u32(0); 2])), v343);
											v648 = and_r(v640, v647);
											v649 = bic_r(v640, v647);
											v650 = any(&v648);
											if v650 {
												v657 = fla((fp as u64).wrapping_add(38144), 32);
												v658 = ib52aff5fa80d35a8(cx, fp.wrapping_add(46080), v648[0], v648[1], v156, v657[0], v657[1], v657[2], v657[3], v333[0], v333[1], v333[2], v333[3]);
												v659 = cne_r(v658, splat(4294967295u32 as u32));
												v660 = v659;
												v661 = and_r(v648, v660);
												v662 = add_r(splat(v213 as u32), v452);
												v663 = ld_u32(((fp as u64).wrapping_add(41728)) as *const u8, iota(0), 8);
												v667 = and_r(v659, clt_r(v658, add_r(v662, v663)));
												v668 = and_r(v648, v667);
												v669 = bic_r(v648, v667);
												v671 = bsl_r(v669, splat(0u32 as u32), bsl_r(v668, v658, v267));
												stj_u32(v648, v671, |j| (((fp as u64).wrapping_add(44544)).wrapping_add(j as u64 * 4)) as *mut u8);
												(v675, v676) = (v658, v671);
												break 'b70;
											} else {
												(v675, v676) = (v514, v267);
												break 'b70;
											}
										}
										v677 = and_r(v649, v371);
										v678 = bic_r(v649, v371);
										stj_u32(v677, v513, |j| (((fp as u64).wrapping_add(44544)).wrapping_add(j as u64 * 4)) as *mut u8);
										v680 = and_r(v678, v349);
										v684 = ld_u32(base_on(&v680, 0u64.wrapping_add((v241 as u64))), ix_on(v680, v368), 4);
										stj_u32(v680, v684, |j| (((fp as u64).wrapping_add(44544)).wrapping_add(j as u64 * 4)) as *mut u8);
										v687 = add64(splat64(v176 as u64), cat_w(v321, R([vdupq_n_u32(0); 2])));
										v688 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(44544)) as *const u32).add(4 * r))));
										{ let i = words2(v321); stj_u32(v640, v688, |j| ((0u64.wrapping_add((v176 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										(v653, v654) = (v675, v676);
										break 'b67;
									} else {
										(v653, v654) = (v514, v267);
										break 'b67;
									}
								}
								(v247, v248, v249, v250, v251, v252, v253, v254, v255, v256, v257, v258, v259, v260, v261, v262, v263, v264, v265, v266, v267) = (v273, v279, v290, v319, v320, v321, v333, v341, v353, v431, v434, v452, v460, v468, v515, v653, v516, v517, v522, v526, v654);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v691 = v106.wrapping_add(380u64);
					v692 = (((fp as u64).wrapping_add(20992).wrapping_add(32u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 168)) as *const u32).read_unaligned();
					(((v691 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v692)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `merge_ranks`'s chunk of every lane.
pub(super) unsafe fn i07731838873ef90d(cx: Cx) {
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
	i7e3ddf8bc4eccca8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `clif_f17_end_of`, called.
pub(super) unsafe extern "C" fn i077e21bbce0d5284(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: R<2>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = id25f04a77ded7cdd(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v22 = i6b198edce0723fe2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], v21[0], v21[1]);
			v26 = v22;
			break 'b3;
		} else {
			v24 = if4cca32946f9712c(cx, fp.wrapping_add(0), v0[0], v0[1], v5, v9, v14, a3[0], a3[1]);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `wave_source_scan_items_inner`, called.
pub(super) unsafe extern "C" fn i07ba11b9ce2efb85(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v116: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v127: R<2>;
	let mut v129: u64;
	let mut v131: R<2>;
	let mut v132: u32;
	let mut v133: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v142: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (fp as u64).wrapping_add(7680);
	v45 = (fp as u64).wrapping_add(13312);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v47 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v44 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8dffbca689ed8e5f(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
								v114 = (words2(v113)[first(&v53) & 7] != 0);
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
						v139 = (words2(v138)[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v79, v139);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_lowest`'s chunk of every lane.
pub(super) unsafe fn i07f021fe93e1b943(cx: Cx) {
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
	ie301e25127b706b1(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `sk_vput`, called.
pub(super) unsafe extern "C" fn i0815ca63a67e0b8b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v11: u32;
	let mut v13: u64;
	let mut v17: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v29: u64;
	'b4: {
		v2 = k;
		if ((a2 >= 128u64)) {
			(v9, v10) = (a1, a2);
			'l3: loop {
				v11 = v9.wrapping_add(1u32);
				v13 = a0.wrapping_add(((v9 as u64)));
				(((v13 as u64)) as *mut u8).write_unaligned(((((v10 | 128u64)) as u8)));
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
	v21 = v19.wrapping_add(1u32);
	v23 = a0.wrapping_add(((v19 as u64)));
	(((v23 as u64)) as *mut u8).write_unaligned(((v20 as u8)));
	return v21;
}

/// `wv_xfits`, called.
pub(super) unsafe extern "C" fn i081e354703428649(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v22: bool;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v57: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v39: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u32;
	v2 = k;
	v10 = 0u32;
	v11 = R([vdupq_n_u32(0); 2]);
	v22 = false;
	v24 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
	v26 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	(v28, v29, v30, v31, v32, v33, v34) = (v2, 0u32, splat(v10 as u32), splat(v10 as u32), splat(if v22 { u32::MAX } else { 0 }), v11, splat(if v22 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v35 = any(&v28);
			if v35 {
				v42 = add_r(a2, splat(8u32 as u32));
				v45 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v28, v42), 1);
				v46 = bsl_r(v28, v45, v30);
				v48 = clt_r(splat(v29 as u32), v46);
				v49 = and_r(v28, v48);
				v50 = any(&v49);
				if v50 {
					'b9: {
						v57 = bsl_r(v49, add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v29))) as u32)), v31);
						v59 = add64(splat64(v24 as u64), cat_w(v57, R([vdupq_n_u32(0); 2])));
						v60 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v49, v57), 1);
						v62 = ceq_r(v60, splat(3u32 as u32));
						v63 = and_r(v49, v62);
						v64 = bic_r(v49, v62);
						v65 = any(&v63);
						if v65 {
							v68 = ib5c1a0de7913886d(cx, fp.wrapping_add(10240), v63[0], v63[1], a0, v26, a3[0], a3[1], a4[0], a4[1], a5, v29);
							v69 = add_r(v57, splat(4u32 as u32));
							v72 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v63, v69), 1);
							v75 = { let c0: R<2> = and_r(R(core::array::from_fn(|r| vshlq_u32(v72.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)); id14dd4077211091e(cx, fp.wrapping_add(10240), v63[0], v63[1], a0, v26, a3[0], a3[1], a4[0], a4[1], a5, c0[0], c0[1]) };
							v77 = ne64(v68, v75);
							v78 = and_r(v63, v77);
							v79 = bsl_r(v78, splat(if false { u32::MAX } else { 0 }), v32);
							v80 = orr_r(v33, v78);
							(v83, v84) = (v79, v80);
							break 'b9;
						} else {
							(v83, v84) = (v32, v33);
							break 'b9;
						}
					}
					'b14: {
						v85 = any(&v64);
						if v85 {
							'b15: {
								v87 = ld_u32((0u64.wrapping_add((v24 as u64))) as *const u8, ix_on(v64, v57), 1);
								v88 = ceq_r(v87, splat(2u32 as u32));
								v90 = orr_r(v88, ceq_r(v87, splat(4u32 as u32)));
								v93 = bsl_r(v64, orr_r(v90, ceq_r(v87, splat(5u32 as u32))), v34);
								v94 = v93;
								v95 = and_r(v64, v94);
								v96 = any(&v95);
								if v96 {
									v105 = ib5c1a0de7913886d(cx, fp.wrapping_add(10240), v95[0], v95[1], a0, v26, a3[0], a3[1], a4[0], a4[1], a5, v29);
									v106 = i988839d1dbed7b5b(cx, fp.wrapping_add(10240), v95[0], v95[1], a0, a1[0], a1[1], v57[0], v57[1]);
									v108 = bsl_r(v95, ne64(v105, v106), v93);
									v111 = v108;
									break 'b15;
								} else {
									v111 = v93;
									break 'b15;
								}
							}
							v112 = v111;
							v113 = and_r(v64, v112);
							v114 = bsl_r(v113, splat(if false { u32::MAX } else { 0 }), v83);
							v115 = orr_r(v84, v113);
							(v99, v100, v101) = (v115, v114, v93);
							break 'b14;
						} else {
							(v99, v100, v101) = (v84, v83, v34);
							break 'b14;
						}
					}
					v102 = bic_r(v49, v99);
					v103 = any(&v102);
					if v103 {
						v117 = v29.wrapping_add(1u32);
						(v28, v29, v30, v31, v32, v33, v34) = (v102, v117, v46, v57, v100, v99, v101);
						continue 'l1;
					} else {
						(v37, v38) = (v99, v100);
						break 'b6;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b6;
				}
			} else {
				(v37, v38) = (v33, v32);
				break 'b6;
			}
		}
		v39 = bic_r(v2, v37);
		return bsl_r(v39, splat(if true { u32::MAX } else { 0 }), v38);
	}
}

/// `state_live`, called.
pub(super) unsafe extern "C" fn i085b85de8da9a86c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v19: R<2>;
	'b3: {
		v0 = k;
		v5 = id19c0c243d6e9774(cx, fp.wrapping_add(9728), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a2[0], a2[1]);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((fp as u64).wrapping_add(6400), 80);
			ib82160de1abc9cf1(cx, fp.wrapping_add(9728), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], v5[0], v5[1]);
			v13 = fla((fp as u64).wrapping_add(18432), 80);
			cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v8, 80);
			v15 = ibca43124c39b2a6d(cx, fp.wrapping_add(9728), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v5[0], v5[1], v11[0], v11[1], v11[2], v11[3], a2[0], a2[1]);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `member_kills`, called.
pub(super) unsafe extern "C" fn i08d6a834adb978e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v8: bool;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v17: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		if v8 {
			v10 = ib72e134fdc53f645(cx, fp.wrapping_add(6144), v0[0], v0[1], a0, a1, a3[0], a3[1]);
			v12 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v10.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
			v17 = v12;
			break 'b3;
		} else {
			v14 = i731d16205ff8ff59(cx, fp.wrapping_add(6144), v0[0], v0[1], a0, a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v15 = and_r(v14, splat(1));
			v17 = v15;
			break 'b3;
		}
	}
	return cne_r(v17, R([vdupq_n_u32(0); 2]));
}

/// `merge_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i08ede07f5faf3e60(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v35: u32;
	let mut v43: bool;
	let mut v45: u32;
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
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v99: R<2>;
	let mut v104: u32;
	let mut v105: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v156: u32;
	let mut v118: bool;
	let mut v123: u64;
	let mut v126: u64;
	let mut v127: bool;
	let mut v130: R<2>;
	let mut v134: R<2>;
	let mut v132: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v150: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
									v115 = (words2(v114)[first(&v65) & 7] != 0);
									if v115 {
										v99 = v114;
										break 'b13;
									} else {
										v118 = any(&v65);
										if v118 {
											'b30: {
												v123 = a1.wrapping_add((((v66.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
												v126 = a2.wrapping_add(((v66.wrapping_mul(v50) as u64)));
												v127 = ib5d4c080b66d148e(cx, fp.wrapping_add(20480), v65[0], v65[1], v51, v123, v126, v76, v77);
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
												(((v81 as u64)) as *mut u32).write_unaligned((words2(v134)[last(&v65)] as u32));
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
													v147 = i5a3a80f6146be7a6(cx, fp.wrapping_add(20480), v65[0], v65[1], v51, v123, v126, v76, v77);
													v148 = bsl_r(v65, splat(v147 as u32), v69);
													v152 = v148;
													break 'b36;
												} else {
													v150 = bsl_r(v65, splat(0u32 as u32), v69);
													v152 = v150;
													break 'b36;
												}
											}
											v153 = (words2(v152)[first(&v65) & 7] as u32);
											ib3e0811abc375680(cx, fp.wrapping_add(20480), v65[0], v65[1], v76, v153);
											(v93, v94, v95) = (v114, v134, v152);
											break 'b16;
										} else {
											(v93, v94, v95) = (v114, v68, v69);
											break 'b16;
										}
									}
								}
							}
							ib3e0811abc375680(cx, fp.wrapping_add(20480), v65[0], v65[1], v76, 0u32);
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
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v85[0], v85[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_seed_open`'s chunk of every lane.
pub(super) unsafe fn i09084ce15545970f(cx: Cx) {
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
	i5d4a84d52a33444a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

