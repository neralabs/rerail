//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icb93c3e789be7712(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v18: R<1>;
	let mut v48: u32;
	let mut v50: R<1>;
	let mut v61: bool;
	let mut v68: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v72: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v78: u32;
	let mut v82: u32;
	let mut v86: u64;
	let mut v89: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v97: u64;
	let mut v100: R<1>;
	let mut v105: u32;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: u32;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v128: R<1>;
	let mut v124: u32;
	let mut v126: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v140: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v148: u64;
	let mut v150: u32;
	let mut v154: bool;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v164: bool;
	let mut v170: u32;
	let mut v171: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v183: u32;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: bool;
	let mut v196: R<1>;
	let mut v192: u32;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: u32;
	let mut v214: u32;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v223: u32;
	let mut v225: u32;
	let mut v231: u32;
	let mut v233: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: bool;
	let mut v250: u32;
	let mut v251: u64;
	let mut v253: u32;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: u32;
	let mut v272: u32;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v299: R<1>;
	let mut v303: R<1>;
	let mut v301: R<1>;
	let mut v278: R<1>;
	let mut v280: u32;
	let mut v282: R<1>;
	let mut v284: u32;
	let mut v287: u64;
	let mut v288: u32;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v312: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v304: R<1>;
	let mut v332: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v339: u64;
	let mut v340: u32;
	let mut v344: u64;
	let mut v345: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v353: bool;
	let mut v358: u64;
	let mut v355: R<1>;
	let mut v366: R<1>;
	let mut v369: R<1>;
	let mut v356: bool;
	let mut v370: R<1>;
	let mut v372: u32;
	v18 = k;
	v48 = 0u32;
	v50 = R([vdupq_n_u32(0); 1]);
	v61 = false;
	v68 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v70 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v71 = (((a3 as u64)) as *const u32).read_unaligned();
	v72 = (cx.fp as u64).wrapping_add(7936);
	v73 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v75 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v75 as u64) as *const u8, (v73 as u64) as *mut u8, 176);
	core::ptr::copy((v73 as u64) as *const u8, (v72 as u64) as *mut u8, 176);
	v78 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, a27);
	if ((v78 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v82 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v18, a5, a3, v78);
			v86 = a1.wrapping_add((((v78.wrapping_mul(v68) as u64)).wrapping_mul(4u64)));
			v89 = a2.wrapping_add(((v78.wrapping_mul(v70) as u64)));
			v95 = ((v78.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v96 = a4.wrapping_add(v95);
			v97 = a5.wrapping_add(v95);
			v100 = add_r(splat(a27.wrapping_sub(v82).wrapping_mul(8u32) as u32), a28);
			v105 = (((v96.wrapping_add((((0u32.wrapping_add(v71) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v106 = cge_r(v100, splat(v105 as u32));
			v107 = v106;
			v108 = bic_r(v18, v107);
			v109 = any(&v108);
			if v109 {
				'b8: {
					v112 = (((v97.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v113 = (v112 != 0u32);
					if v113 {
						v128 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v124 = (((v97.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v126 = bsl_r(v108, splat(if ((v124 != 0u32)) { u32::MAX } else { 0 }), splat(if v113 { u32::MAX } else { 0 }));
						v128 = v126;
						break 'b8;
					}
				}
				v129 = bsl_r(v108, v128, v106);
				v116 = v129;
				break 'b7;
			} else {
				v116 = v106;
				break 'b7;
			}
		}
		v117 = v116;
		v118 = and_r(v18, v117);
		v119 = bic_r(v18, v118);
		v120 = any(&v119);
		if v120 {
			v132 = cne_r(v100, splat(0u32 as u32));
			v133 = and_r(v119, v132);
			v134 = orr_r(v118, v133);
			v135 = bic_r(v119, v134);
			v136 = any(&v135);
			if v136 {
				'b20: {
					'b15: {
						v140 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v142 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((v142 == 4u32)) {
							break 'b15;
						} else {
							if ((v142 == 3u32)) {
								break 'b15;
							} else {
								(v162, v163) = (v135, v134);
								break 'b20;
							}
						}
					}
					v147 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v148 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v135, v72, v147);
					v150 = (((v148.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v154 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v135, v97, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v150)) as u64)));
					if ((!v154)) {
						v166 = orr_r(v134, v135);
						(v162, v163) = (v50, v166);
						break 'b20;
					} else {
						if v136 {
							v170 = (((v86.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							v171 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v135, v72, v170);
							(((v171.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
							if ((v142 == 3u32)) {
								return ;
							} else {
								(v162, v163) = (v135, v134);
								break 'b20;
							}
						} else {
							(v162, v163) = (v135, v134);
							break 'b20;
						}
					}
				}
				v164 = any(&v162);
				if v164 {
					'b29: {
						v180 = (((v86.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v181 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v162, v72, v180);
						v183 = (((v86.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v184 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v162, v72, v183);
						v185 = v184.wrapping_add(352u64);
						v186 = (((v185 as u64)) as *const u32).read_unaligned();
						v187 = (v186 == 0u32);
						if v187 {
							v196 = splat(if v187 { u32::MAX } else { 0 });
							break 'b29;
						} else {
							v192 = (((v184.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
							v194 = bsl_r(v162, splat(if ((v192 != 0u32)) { u32::MAX } else { 0 }), splat(if v187 { u32::MAX } else { 0 }));
							v196 = v194;
							break 'b29;
						}
					}
					v197 = v196;
					v198 = and_r(v162, v197);
					v199 = orr_r(v163, v198);
					v200 = bic_r(v162, v199);
					v201 = any(&v200);
					if v201 {
						v204 = (((v184.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						if ((v204 != 0u32)) {
							(((v184.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(1u32);
							return ;
						} else {
							if v201 {
								'b39: {
									if v201 {
										(v214, v215, v216, v217, v218, v219, v220, v221) = (0u32, splat(if v61 { u32::MAX } else { 0 }), splat(if v61 { u32::MAX } else { 0 }), splat(v48 as u32), splat(v48 as u32), splat(v48 as u32), splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										'l38: loop {
											'b46: {
												v223 = v140.wrapping_mul(8u32).wrapping_add(v214);
												v225 = (((v181.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
												v231 = (((v181.wrapping_add(((v225.wrapping_add(128u32.wrapping_mul(v223)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v233 = bsl_r(v200, splat(if ((v231 != 0u32)) { u32::MAX } else { 0 }), v215);
												v235 = ceq_r(v233, R([vdupq_n_u32(0); 1]));
												v236 = and_r(v200, v235);
												v237 = bic_r(v200, v236);
												v238 = bic_r(v237, v199);
												v239 = any(&v238);
												if v239 {
													'b51: {
														v250 = (((v86.wrapping_add((((2u32.wrapping_add(v214) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v251 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v238, v72, v250);
														v253 = (((v251.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														v255 = bsl_r(v238, splat(if ((v253 == 810440018u32)) { u32::MAX } else { 0 }), v216);
														v256 = v255;
														v257 = and_r(v238, v256);
														v258 = bic_r(v238, v256);
														v259 = any(&v257);
														if v259 {
															'b56: {
																v270 = (((v251.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																v272 = (((v251.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																if ((v270 < v272)) {
																	v299 = bsl_r(v257, splat(v270 as u32), v217);
																	v303 = v299;
																	break 'b56;
																} else {
																	v301 = bsl_r(v257, splat(v272 as u32), v217);
																	v303 = v301;
																	break 'b56;
																}
															}
															v304 = bsl_r(v257, v303, v218);
															(v276, v277) = (v304, v303);
															break 'b51;
														} else {
															(v276, v277) = (v218, v217);
															break 'b51;
														}
													}
													v278 = bsl_r(v258, splat(0u32 as u32), v276);
													v280 = (((base_on(&v257, (v251.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v282 = bsl_r(v258, splat(0u32 as u32), bsl_r(v257, splat(v280 as u32), v219));
													v284 = 384u32.wrapping_add(8u32.wrapping_mul(v214));
													v287 = v184.wrapping_add(((v284.wrapping_add(4u32) as u64)));
													v288 = (((v287 as u64)) as *const u32).read_unaligned();
													v290 = cgt_r(v282, splat(0u32 as u32));
													v291 = and_r(v238, v290);
													v292 = bsl_r(v291, splat(if true { u32::MAX } else { 0 }), v220);
													v294 = cgt_r(v278, splat(v288 as u32));
													v295 = and_r(v238, v294);
													v296 = bsl_r(v295, splat(if true { u32::MAX } else { 0 }), v221);
													if ((v142 == 2u32)) {
														(((v184.wrapping_add(((v284 as u64))) as u64)) as *mut u32).write_unaligned(v288);
														(((v287 as u64)) as *mut u32).write_unaligned((words1(v278)[last(&v238)] as u32));
														(v262, v263, v264, v265, v266, v267) = (v255, v277, v278, v282, v292, v296);
														break 'b46;
													} else {
														(v262, v263, v264, v265, v266, v267) = (v255, v277, v278, v282, v292, v296);
														break 'b46;
													}
												} else {
													(v262, v263, v264, v265, v266, v267) = (v216, v217, v218, v219, v220, v221);
													break 'b46;
												}
											}
											if v201 {
												v312 = v214.wrapping_add(1u32);
												if v201 {
													if ((v312 < 8u32)) {
														(v214, v215, v216, v217, v218, v219, v220, v221) = (v312, v233, v262, v263, v264, v265, v266, v267);
														continue 'l38;
													} else {
														(v241, v242) = (v266, v267);
														break 'b39;
													}
												} else {
													(v241, v242) = (v266, v267);
													break 'b39;
												}
											} else {
												(v241, v242) = (v266, v267);
												break 'b39;
											}
										}
									} else {
										(v241, v242) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
										break 'b39;
									}
								}
								if v201 {
									if ((v142 == 2u32)) {
										return ;
									} else {
										if v201 {
											'b65: {
												v325 = v241;
												v326 = and_r(v200, v325);
												v327 = any(&v326);
												if v327 {
													(((v184.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(2u32);
													v332 = orr_r(v199, v326);
													v335 = v332;
													break 'b65;
												} else {
													v335 = v199;
													break 'b65;
												}
											}
											v336 = bic_r(v200, v335);
											v337 = any(&v336);
											if v337 {
												'b74: {
													v339 = v184.wrapping_add(364u64);
													v340 = (((v339 as u64)) as *const u32).read_unaligned();
													if ((v340 == 1u32)) {
														v344 = v184.wrapping_add(372u64);
														v345 = (((v344 as u64)) as *const u32).read_unaligned();
														(((v344 as u64)) as *mut u32).write_unaligned(0u32);
														if ((v345 != 0u32)) {
															v358 = v184.wrapping_add(368u64);
															(((v358 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v345));
															v355 = v336;
															break 'b74;
														} else {
															(((v339 as u64)) as *mut u32).write_unaligned(2u32);
															v355 = v336;
															break 'b74;
														}
													} else {
														'b75: {
															(((v339 as u64)) as *mut u32).write_unaligned(0u32);
															v351 = ceq_r(v242, R([vdupq_n_u32(0); 1]));
															v352 = and_r(v336, v351);
															v353 = any(&v352);
															if v353 {
																(((v184.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(1u32);
																v366 = orr_r(v335, v352);
																v369 = v366;
																break 'b75;
															} else {
																v369 = v335;
																break 'b75;
															}
														}
														v370 = bic_r(v336, v369);
														v355 = v370;
														break 'b74;
													}
												}
												v356 = any(&v355);
												if v356 {
													v372 = (((v185 as u64)) as *const u32).read_unaligned();
													(((v185 as u64)) as *mut u32).write_unaligned(v372.wrapping_add(1u32));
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
		} else {
			return ;
		}
	}
}

/// `clif_col_sealed`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbab656cab165da5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v34: u64;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v50: u64;
	let mut v57: u64;
	let mut v77: u64;
	let mut v63: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v72: u32;
	let mut v79: u64;
	let mut v81: u32;
	let mut v83: u32;
	let mut v85: u32;
	let mut v88: u64;
	let mut v92: u64;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v115: u64;
	let mut v119: u64;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v127: u64;
	let mut v129: i32;
	let mut v130: u64;
	let mut v165: u64;
	let mut v142: u32;
	let mut v144: u32;
	let mut v146: u32;
	let mut v149: u64;
	let mut v153: u64;
	let mut v156: u64;
	let mut v157: u64;
	let mut v163: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v178: u64;
	let mut v168: u64;
	let mut v137: u64;
	let mut v192: u64;
	let mut v303: u32;
	let mut v304: u64;
	let mut v308: u64;
	let mut v316: u32;
	let mut v317: u64;
	let mut v321: u64;
	let mut v138: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v198: u32;
	let mut v201: u32;
	let mut v203: u32;
	let mut v204: u32;
	let mut v206: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u64;
	let mut v211: u32;
	let mut v212: u64;
	let mut v213: u64;
	let mut v328: u64;
	let mut v390: u64;
	let mut v215: u64;
	let mut v329: u64;
	let mut v331: u32;
	let mut v333: u32;
	let mut v335: u32;
	let mut v338: u64;
	let mut v342: u64;
	let mut v345: u64;
	let mut v346: u64;
	let mut v352: u64;
	let mut v353: u32;
	let mut v356: u32;
	let mut v358: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v362: u64;
	let mut v364: u32;
	let mut v366: u32;
	let mut v368: u32;
	let mut v371: u64;
	let mut v375: u64;
	let mut v378: u64;
	let mut v379: u64;
	let mut v386: u64;
	let mut v187: u64;
	let mut v394: u32;
	let mut v395: u64;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: u32;
	let mut v402: u32;
	let mut v404: u32;
	let mut v409: u64;
	let mut v410: u64;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: u32;
	let mut v417: u32;
	let mut v420: u64;
	let mut v424: u64;
	let mut v427: u64;
	let mut v428: u64;
	let mut v434: u64;
	let mut v436: u64;
	let mut v438: u32;
	let mut v440: u32;
	let mut v442: u32;
	let mut v445: u64;
	let mut v449: u64;
	let mut v452: u64;
	let mut v453: u64;
	let mut v459: u64;
	let mut v460: u64;
	let mut v461: u64;
	let mut v464: u64;
	let mut v469: u64;
	let mut v224: u64;
	let mut v225: u64;
	let mut v227: u32;
	let mut v229: u32;
	let mut v231: u32;
	let mut v232: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v242: u64;
	let mut v243: u64;
	let mut v252: bool;
	let mut v254: u64;
	let mut v220: u64;
	let mut v188: u64;
	let mut v476: u64;
	let mut v256: u64;
	let mut v260: u64;
	let mut v258: u64;
	let mut v221: bool;
	let mut v478: u32;
	let mut v480: u32;
	let mut v482: u32;
	let mut v485: u64;
	let mut v489: u64;
	let mut v492: u64;
	let mut v493: u64;
	let mut v499: u64;
	let mut v501: u64;
	let mut v273: u64;
	let mut v275: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v282: u64;
	let mut v286: u64;
	let mut v289: u64;
	let mut v290: u64;
	let mut v297: u64;
	let mut v262: u64;
	let mut v266: u64;
	let mut v264: u64;
	let mut v267: u64;
	let mut v268: u64;
	let mut v269: bool;
	'b3: {
		v8 = k;
		v13 = 0u32;
		v14 = 0u64;
		v34 = (a2 as u64);
		v37 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v42 = (v41 as u64);
		v46 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v50 = 1u64.wrapping_shl(((((v41 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v42 >= 64u64)) as i32)) != (0i64 as i32))) {
			v57 = 18446744073709551615u64;
			break 'b3;
		} else {
			v57 = v50;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v37 == 0u32)) as i32)) != (0i64 as i32))) {
			v77 = v46;
			break 'b6;
		} else {
			'b9: {
				v63 = a1.wrapping_add(48u32);
				v66 = (((a0.wrapping_add(((v63 as u64))) as u64)) as *const u32).read_unaligned();
				v68 = (((v66 as i32)) as u32);
				v69 = (18446744073709551608u64 as u32);
				v70 = (v63 & v69);
				v72 = v70.wrapping_add(v68.wrapping_mul(8u32));
				if ((((((v37 == 1u32)) as i32)) != (0i64 as i32))) {
					v79 = v34.wrapping_mul(v42);
					v81 = (v79.wrapping_shr(6u64 as u32) as u32);
					v83 = (((v79 as u32)) & 63u32);
					v85 = v72.wrapping_add(v81.wrapping_shl(3u32 as u32));
					v88 = (((a0.wrapping_add(((v85 as u64))) as u64)) as *const u64).read_unaligned();
					v92 = (((a0.wrapping_add(((v85.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v95 = v88.wrapping_shr(((((v83 & 63u32)) as u64)) as u32);
					v96 = v92.wrapping_shl(1u64 as u32);
					v103 = v46.wrapping_add(((((v95 | v96.wrapping_shl(((((63u32.wrapping_sub(v83) & 63u32)) as u64)) as u32))) & v57)));
					v109 = v103;
					break 'b9;
				} else {
					'b21: {
						if ((((((v37 == 3u32)) as i32)) != (0i64 as i32))) {
							'b16: {
								v115 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								v119 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
								v122 = ((((v115 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
								v123 = (v115 & 65535u64);
								v124 = v34.wrapping_mul(v122);
								v127 = v124.wrapping_add(v34.wrapping_mul(v123).wrapping_shr(16u64 as u32));
								v129 = (((v42 == 0u64)) as i32);
								v130 = v34.wrapping_mul(v42);
								if ((v129 != (0i64 as i32))) {
									v165 = 0u64;
									break 'b16;
								} else {
									v142 = (v130.wrapping_shr(6u64 as u32) as u32);
									v144 = (((v130 as u32)) & 63u32);
									v146 = v72.wrapping_add(v142.wrapping_shl(3u32 as u32));
									v149 = (((a0.wrapping_add(((v146 as u64))) as u64)) as *const u64).read_unaligned();
									v153 = (((a0.wrapping_add(((v146.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
									v156 = v149.wrapping_shr(((((v144 & 63u32)) as u64)) as u32);
									v157 = v153.wrapping_shl(1u64 as u32);
									v163 = (((v156 | v157.wrapping_shl(((((63u32.wrapping_sub(v144) & 63u32)) as u64)) as u32))) & v57);
									v165 = v163;
									break 'b16;
								}
							}
							v168 = v46.wrapping_add(v127).wrapping_add(v119).wrapping_add(v165);
							v137 = v168;
							break 'b21;
						} else {
							'b32: {
								if ((((((v37 == 2u32)) as i32)) != (0i64 as i32))) {
									'b22: {
										v173 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v174 = (v173 as u64);
										v178 = 1u64.wrapping_shl(((((v173 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
										if ((((((v174 >= 64u64)) as i32)) != (0i64 as i32))) {
											v192 = 18446744073709551615u64;
											break 'b22;
										} else {
											v192 = v178;
											break 'b22;
										}
									}
									v196 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v197 = (v196 as u64);
									v198 = a1.wrapping_add(56u32);
									v201 = (((a0.wrapping_add(((v198 as u64))) as u64)) as *const u32).read_unaligned();
									v203 = (((v201 as i32)) as u32);
									v204 = (v198 & v69);
									v206 = v204.wrapping_add(v203.wrapping_mul(8u32));
									(v208, v209, v210, v211, v212, v213) = (v197, 0u64, 0u64, v13, v14, v14);
									'l27: loop {
										'b37: {
											v215 = if any(&v8) { v208.wrapping_sub(v209) } else { v210 };
											if ((((((v215 > 1u64)) as i32)) != (0i64 as i32))) {
												'b39: {
													v224 = v209.wrapping_add(v215.wrapping_shr(1u64 as u32));
													v225 = v224.wrapping_mul(v174);
													v227 = (v225.wrapping_shr(6u64 as u32) as u32);
													v229 = (((v225 as u32)) & 63u32);
													v231 = if any(&v8) { v227.wrapping_shl(3u32 as u32) } else { v211 };
													v232 = v206.wrapping_add(v231);
													v235 = (((a0.wrapping_add(((v232 as u64))) as u64)) as *const u64).read_unaligned();
													v239 = (((a0.wrapping_add(((v232.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
													v242 = v235.wrapping_shr(((((v229 & 63u32)) as u64)) as u32);
													v243 = v239.wrapping_shl(1u64 as u32);
													v252 = (((((((((v242 | v243.wrapping_shl(((((63u32.wrapping_sub(v229) & 63u32)) as u64)) as u32))) & v192)) <= v34)) as i32)) != (0i64 as i32));
													if v252 {
														v256 = if any(&v8) { v224 } else { v212 };
														v260 = v256;
														break 'b39;
													} else {
														v258 = if any(&v8) { v209 } else { v212 };
														v260 = v258;
														break 'b39;
													}
												}
												'b44: {
													if v252 {
														v262 = if any(&v8) { v208 } else { v213 };
														v266 = v262;
														break 'b44;
													} else {
														v264 = if any(&v8) { v224 } else { v213 };
														v266 = v264;
														break 'b44;
													}
												}
												v267 = if any(&v8) { v260 } else { v209 };
												v268 = if any(&v8) { v266 } else { v208 };
												v269 = any(&v8);
												if v269 {
													(v208, v209, v210, v211, v212, v213) = (v268, v267, v215, v231, v260, v266);
													continue 'l27;
												} else {
													v220 = 0u64;
													break 'b37;
												}
											} else {
												v254 = if any(&v8) { v209 } else { 0u64 };
												v220 = v254;
												break 'b37;
											}
										}
										v221 = any(&v8);
										if v221 {
											v273 = v220.wrapping_mul(v42);
											v275 = (v273.wrapping_shr(6u64 as u32) as u32);
											v277 = (((v273 as u32)) & 63u32);
											v279 = v72.wrapping_add(v275.wrapping_shl(3u32 as u32));
											v282 = (((a0.wrapping_add(((v279 as u64))) as u64)) as *const u64).read_unaligned();
											v286 = (((a0.wrapping_add(((v279.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v289 = v282.wrapping_shr(((((v277 & 63u32)) as u64)) as u32);
											v290 = v286.wrapping_shl(1u64 as u32);
											v297 = v46.wrapping_add(((((v289 | v290.wrapping_shl(((((63u32.wrapping_sub(v277) & 63u32)) as u64)) as u32))) & v57)));
											v187 = v297;
											break 'b32;
										} else {
											v187 = 0u64;
											break 'b32;
										}
									}
								} else {
									if ((((((v37 == 5u32)) as i32)) != (0i64 as i32))) {
										'b28: {
											v303 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v304 = (v303 as u64);
											v308 = 1u64.wrapping_shl(((((v303 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v304 >= 64u64)) as i32)) != (0i64 as i32))) {
												v328 = 18446744073709551615u64;
												break 'b28;
											} else {
												v328 = v308;
												break 'b28;
											}
										}
										v329 = v34.wrapping_mul(v304);
										v331 = (v329.wrapping_shr(6u64 as u32) as u32);
										v333 = (((v329 as u32)) & 63u32);
										v335 = v72.wrapping_add(v331.wrapping_shl(3u32 as u32));
										v338 = (((a0.wrapping_add(((v335 as u64))) as u64)) as *const u64).read_unaligned();
										v342 = (((a0.wrapping_add(((v335.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v345 = v338.wrapping_shr(((((v333 & 63u32)) as u64)) as u32);
										v346 = v342.wrapping_shl(1u64 as u32);
										v352 = (((v345 | v346.wrapping_shl(((((63u32.wrapping_sub(v333) & 63u32)) as u64)) as u32))) & v328);
										v353 = a1.wrapping_add(56u32);
										v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u32).read_unaligned();
										v358 = (((v356 as i32)) as u32);
										v359 = (v353 & v69);
										v361 = v359.wrapping_add(v358.wrapping_mul(8u32));
										v362 = v352.wrapping_mul(v42);
										v364 = (v362.wrapping_shr(6u64 as u32) as u32);
										v366 = (((v362 as u32)) & 63u32);
										v368 = v361.wrapping_add(v364.wrapping_shl(3u32 as u32));
										v371 = (((a0.wrapping_add(((v368 as u64))) as u64)) as *const u64).read_unaligned();
										v375 = (((a0.wrapping_add(((v368.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v378 = v371.wrapping_shr(((((v366 & 63u32)) as u64)) as u32);
										v379 = v375.wrapping_shl(1u64 as u32);
										v386 = v46.wrapping_add(((((v378 | v379.wrapping_shl(((((63u32.wrapping_sub(v366) & 63u32)) as u64)) as u32))) & v57)));
										v187 = v386;
										break 'b32;
									} else {
										'b29: {
											v316 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v317 = (v316 as u64);
											v321 = 1u64.wrapping_shl(((((v316 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v317 >= 64u64)) as i32)) != (0i64 as i32))) {
												v390 = 18446744073709551615u64;
												break 'b29;
											} else {
												v390 = v321;
												break 'b29;
											}
										}
										'b38: {
											v394 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
											v395 = (v394 as u64);
											v396 = a1.wrapping_add(56u32);
											v399 = (((a0.wrapping_add(((v396 as u64))) as u64)) as *const u32).read_unaligned();
											v401 = (((v399 as i32)) as u32);
											v402 = (v396 & v69);
											v404 = v402.wrapping_add(v401.wrapping_mul(8u32));
											v409 = v395.wrapping_mul(v42).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
											v410 = v34.wrapping_shr(7u64 as u32);
											v411 = v410.wrapping_mul(v42);
											v413 = (v411.wrapping_shr(6u64 as u32) as u32);
											v415 = (((v411 as u32)) & 63u32);
											v417 = v404.wrapping_add(v413.wrapping_shl(3u32 as u32));
											v420 = (((a0.wrapping_add(((v417 as u64))) as u64)) as *const u64).read_unaligned();
											v424 = (((a0.wrapping_add(((v417.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v427 = v420.wrapping_shr(((((v415 & 63u32)) as u64)) as u32);
											v428 = v424.wrapping_shl(1u64 as u32);
											v434 = (((v427 | v428.wrapping_shl(((((63u32.wrapping_sub(v415) & 63u32)) as u64)) as u32))) & v57);
											v436 = v409.wrapping_add(v410.wrapping_mul(v317));
											v438 = (v436.wrapping_shr(6u64 as u32) as u32);
											v440 = (((v436 as u32)) & 63u32);
											v442 = v404.wrapping_add(v438.wrapping_shl(3u32 as u32));
											v445 = (((a0.wrapping_add(((v442 as u64))) as u64)) as *const u64).read_unaligned();
											v449 = (((a0.wrapping_add(((v442.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v452 = v445.wrapping_shr(((((v440 & 63u32)) as u64)) as u32);
											v453 = v449.wrapping_shl(1u64 as u32);
											v459 = (((v452 | v453.wrapping_shl(((((63u32.wrapping_sub(v440) & 63u32)) as u64)) as u32))) & v390);
											v460 = (v459 & 127u64);
											v461 = v459.wrapping_shr(7u64 as u32);
											v464 = v461.wrapping_add((((v34 & 127u64)).wrapping_mul(v460)));
											v469 = 1u64.wrapping_shl(((((((v460 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v460 >= 64u64)) as i32)) != (0i64 as i32))) {
												v476 = 18446744073709551615u64;
												break 'b38;
											} else {
												v476 = v469;
												break 'b38;
											}
										}
										v478 = (v464.wrapping_shr(6u64 as u32) as u32);
										v480 = (((v464 as u32)) & 63u32);
										v482 = v72.wrapping_add(v478.wrapping_shl(3u32 as u32));
										v485 = (((a0.wrapping_add(((v482 as u64))) as u64)) as *const u64).read_unaligned();
										v489 = (((a0.wrapping_add(((v482.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v492 = v485.wrapping_shr(((((v480 & 63u32)) as u64)) as u32);
										v493 = v489.wrapping_shl(1u64 as u32);
										v499 = (((v492 | v493.wrapping_shl(((((63u32.wrapping_sub(v480) & 63u32)) as u64)) as u32))) & v476);
										v501 = v46.wrapping_add(v434).wrapping_add(v499);
										v187 = v501;
										break 'b32;
									}
								}
							}
							v188 = if any(&v8) { v187 } else { 0u64 };
							v137 = v188;
							break 'b21;
						}
					}
					v138 = if any(&v8) { v137 } else { 0u64 };
					v109 = v138;
					break 'b9;
				}
			}
			v110 = if any(&v8) { v109 } else { 0u64 };
			v77 = v110;
			break 'b6;
		}
	}
	return v77;
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbac4fef742f2504(cx: Cx) {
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
	id754f195b26cbd60(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `sk_clear`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbb1798344b2266e(cx: Cx, k: R<1>, a0: u64) {
	let mut v2: R<1>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v24: bool;
	let mut v26: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v41: u32;
	v2 = k;
	(((a0 as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((a0.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(0u64);
	v19 = 0u32;
	'l1: loop {
		'b6: {
			v20 = a0.wrapping_add(80u64);
			(((v20.wrapping_add(((v19 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
			v24 = any(&v2);
			if v24 {
				v26 = v19.wrapping_add(1u32);
				if v24 {
					if ((v26 < 256u32)) {
						v19 = v26;
						continue 'l1;
					} else {
						v34 = 0u32;
						break 'b6;
					}
				} else {
					v34 = 0u32;
					break 'b6;
				}
			} else {
				v34 = 0u32;
				break 'b6;
			}
		}
		'l6: loop {
			v35 = a0.wrapping_add(336u64);
			(((v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64))) as u64)) as *mut i32).write_unaligned((0i64 as i32));
			if v24 {
				v41 = v34.wrapping_add(1u32);
				if v24 {
					if ((v41 < 256u32)) {
						v34 = v41;
						continue 'l6;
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

/// `ch_rule_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbbabf6f76bd135d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: u32;
	let mut v7: bool;
	let mut v13: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v6 = (((a0.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
		v7 = (v6 == 4294967295u32);
		if v7 {
			v13 = splat(if v7 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v10 = idca6399fa380ca4b(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v0, a0, v6);
			v11 = cge_r(a1, v10);
			v13 = v11;
			break 'b3;
		}
	}
	'b6: {
		v14 = v13;
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = i28c92255c5c155d2(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v15, a0, v6, a1);
			v20 = bsl_r(v15, ceq_r(v18, R([vdupq_n_u32(0); 1])), v13);
			v23 = v20;
			break 'b6;
		} else {
			v23 = v13;
			break 'b6;
		}
	}
	v24 = v23;
	v25 = and_r(v0, v24);
	v26 = bic_r(v0, v25);
	return bsl_r(v26, a1, splat(4294967295u32 as u32));
}

/// `wv_fits`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbcadc95033b124d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: R<1>;
	let mut v13: u32;
	let mut v15: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v41: R<1>;
	let mut v49: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v66: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v76: R<2>;
	let mut v80: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v130: R<1>;
	'b4: {
		v2 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v13 = 0u32;
		v15 = false;
		v26 = lda_u32(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v27 = and_r(v26, splat(255u32 as u32));
		v31 = lda_u32(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = i85651eccf1a472a7(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a1, v27, a6);
		v34 = ceq_r(v32, R([vdupq_n_u32(0); 1]));
		v35 = and_r(v2, v34);
		v36 = bic_r(v2, v35);
		v37 = any(&v36);
		if v37 {
			(v43, v44, v45, v46, v47, v48) = (v36, splat(0u32 as u32), splat(v13 as u32), splat(if false { u32::MAX } else { 0 }), v35, splat(if v15 { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v49 = any(&v43);
					if v49 {
						v57 = clt_r(v44, v31);
						v58 = and_r(v43, v57);
						v59 = any(&v58);
						if v59 {
							'b12: {
								v66 = bsl_r(v58, add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v44)))), v45);
								v68 = add64(a0, cat_w(v66, R([vdupq_n_u32(0); 1])));
								v69 = lda_u32(v68, v58);
								v71 = ceq_r(v69, splat(3u32 as u32));
								v72 = and_r(v58, v71);
								v73 = any(&v72);
								if v73 {
									v76 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, v44);
									v80 = lda_u32(add64(a0, cat_w(add_r(v66, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v72);
									v83 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v72, a0, a1, a2, v27, a6, and_r(R(core::array::from_fn(|r| vshlq_u32(v80.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
									v85 = ne64(v76, v83);
									v86 = and_r(v72, v85);
									v87 = bsl_r(v86, splat(if false { u32::MAX } else { 0 }), v46);
									v88 = orr_r(v47, v86);
									v89 = bic_r(v72, v88);
									(v92, v93, v94) = (v89, v88, v87);
									break 'b12;
								} else {
									(v92, v93, v94) = (v10, v47, v46);
									break 'b12;
								}
							}
							'b17: {
								v95 = bic_r(v58, v92);
								v96 = bic_r(v95, v93);
								v97 = any(&v96);
								if v97 {
									'b18: {
										v99 = lda_u32(v68, v96);
										v100 = ceq_r(v99, splat(2u32 as u32));
										v102 = orr_r(v100, ceq_r(v99, splat(4u32 as u32)));
										v105 = bsl_r(v96, orr_r(v102, ceq_r(v99, splat(5u32 as u32))), v48);
										v106 = v105;
										v107 = and_r(v96, v106);
										v108 = any(&v107);
										if v108 {
											v117 = i576bf3d90935a4ac(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, v27, a6, v44);
											v118 = ie6747053004d40aa(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v107, a0, a1, a2, a3, a4, v66);
											v120 = bsl_r(v107, ne64(v117, v118), v105);
											v123 = v120;
											break 'b18;
										} else {
											v123 = v105;
											break 'b18;
										}
									}
									v124 = v123;
									v125 = and_r(v96, v124);
									v126 = bsl_r(v125, splat(if false { u32::MAX } else { 0 }), v94);
									v127 = orr_r(v93, v125);
									(v111, v112, v113) = (v127, v126, v105);
									break 'b17;
								} else {
									(v111, v112, v113) = (v93, v94, v48);
									break 'b17;
								}
							}
							v114 = bic_r(v58, v111);
							v115 = any(&v114);
							if v115 {
								v130 = bsl_r(v114, add_r(v44, splat(1u32 as u32)), v44);
								(v43, v44, v45, v46, v47, v48) = (v114, v130, v66, v112, v111, v113);
								continue 'l3;
							} else {
								(v51, v52) = (v111, v112);
								break 'b9;
							}
						} else {
							(v51, v52) = (v47, v46);
							break 'b9;
						}
					} else {
						(v51, v52) = (v47, v46);
						break 'b9;
					}
				}
				v53 = bic_r(v36, v51);
				v54 = bsl_r(v53, splat(if true { u32::MAX } else { 0 }), v52);
				v41 = v54;
				break 'b4;
			}
		} else {
			v41 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v41;
}

/// `src_diff`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icbceb07cba572c05(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v5: R<1>;
	let mut v8: i32;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v67: R<1>;
	let mut v86: R<1>;
	'b5: {
		v2 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v8 = 0i32;
		v11 = (l64(a0)[first(&v2) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v2, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v17 = add64(a0, splat64(176u64 as u64));
				v18 = lda_u64(v17, v2);
				v20 = ne64(v18, splat64(0u64 as u64));
				v21 = and_r(v2, v20);
				v22 = any(&v21);
				if v22 {
					v28 = lda_u64(v17, v21);
					v30 = lda_u64(add64(v28, splat64(600u64 as u64)), v21);
					v36 = lda_u32(add64(v28, add64(v30, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v21);
					(v39, v40) = (v21, v36);
					break 'b6;
				} else {
					(v39, v40) = (v5, splat(v8 as u32));
					break 'b6;
				}
			}
			v41 = bic_r(v2, v39);
			v42 = any(&v41);
			if v42 {
				'b13: {
					v44 = fla((cx.fp as u64).wrapping_add(7424), 80);
					v45 = fla((cx.fp as u64).wrapping_add(6912), 4);
					v46 = fla((cx.fp as u64).wrapping_add(7168), 1);
					v47 = fla((cx.fp as u64).wrapping_add(9984), 80);
					iad8de2ee0c6504d6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v41, a0, a1, v45, v46);
					v49 = fla((cx.fp as u64).wrapping_add(29184), 80);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(29184), &v41, 80);
					cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(9984), &v41, 80);
					v52 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7168)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
					v53 = v52;
					v54 = bic_r(v41, v53);
					v55 = any(&v54);
					if v55 {
						'b14: {
							v58 = fla((cx.fp as u64).wrapping_add(7488), 80);
							v59 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7488)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
							v60 = v59;
							v61 = and_r(v54, v60);
							v62 = bic_r(v54, v60);
							v63 = any(&v61);
							if v63 {
								v69 = ld_u64(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 80);
								v70 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(6912)) as *const u32).add(8 * r))));
								v71 = fla((cx.fp as u64).wrapping_add(7468), 80);
								v72 = ld_u32(((cx.fp as u64).wrapping_add(7468)) as *const u8, iota(0), 80);
								v73 = sub_r(v70, v72);
								v75 = lda_u64(add64(v69, splat64(600u64 as u64)), v61);
								v81 = lda_u32(add64(v69, add64(v75, cat_w(mul_r(splat(4u32 as u32), v73), R([vdupq_n_u32(0); 1])))), v61);
								v84 = v81;
								break 'b14;
							} else {
								v84 = splat(v8 as u32);
								break 'b14;
							}
						}
						v86 = bsl_r(v54, bsl_r(v62, splat((1i64 as i32) as u32), v84), splat((-1i64 as i32) as u32));
						v66 = v86;
						break 'b13;
					} else {
						v66 = splat((-1i64 as i32) as u32);
						break 'b13;
					}
				}
				v67 = bsl_r(v41, v66, v40);
				v26 = v67;
				break 'b5;
			} else {
				v26 = v40;
				break 'b5;
			}
		} else {
			v24 = ie8cd7488e453cd15(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v11, a1);
			v26 = v24;
			break 'b5;
		}
	}
	return v26;
}

/// `consolidate_encruns_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc25546c16de9863(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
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
								v143 = i83f616e22d0d1ff9(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f16_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icc82dcf131b21350(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v13: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v8 = i2adb0f9206786573(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
		v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v8 < v13)) {
			v18 = v8;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	return v18;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icca108a7a763131a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u32;
	let mut v44: bool;
	let mut v36: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v42: bool;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = (((v16 as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = v29.wrapping_add(12u64);
		v32 = (((v31 as u64)) as *const u32).read_unaligned();
		if ((v32 >= v30)) {
			v44 = false;
			break 'b3;
		} else {
			v36 = 16u32.wrapping_mul(v32);
			(((v31 as u64)) as *mut u32).write_unaligned(v36);
			v38 = v29.wrapping_add(16u64);
			v39 = (((v38 as u64)) as *const u32).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v39 ^ 1u32)));
			v42 = (v36 < v30);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `sk_page_remove`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccaa42c337303e52(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u64) {
	let mut v4: R<1>;
	let mut v16: u64;
	let mut v17: i64;
	let mut v18: R<2>;
	let mut v19: i64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v35: u64;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: u64;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: u64;
	let mut v73: u64;
	v4 = k;
	v16 = a0.wrapping_add(24u64);
	v17 = (((v16 as u64)) as *const i64).read_unaligned();
	v18 = sub64(a1, splat64(v17 as u64));
	v19 = (((v16 as u64)) as *const i64).read_unaligned();
	v20 = ge64s(a1, splat64(v19 as u64));
	v22 = and_r(v20, ge64s(v18, splat64((0i64 as i64) as u64)));
	v25 = and_r(v22, lt64s(v18, splat64((4096i64 as i64) as u64)));
	v26 = bic_r(v4, v25);
	v28 = bsl_r(v26, splat(4294967295u32 as u32), (lo::<1, 2>(v18)));
	v30 = ceq_r(v28, splat(4294967295u32 as u32));
	v31 = and_r(v4, v30);
	v32 = bic_r(v4, v31);
	v33 = any(&v32);
	if v33 {
		v35 = a0.wrapping_add(2384u64);
		v38 = add64(splat64(v35 as u64), mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v39 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v32, v28), 4);
		v40 = cat_w(v39, R([vdupq_n_u32(0); 1]));
		v42 = lt64(splat64(a2 as u64), v40);
		v43 = bic_r(v32, v42);
		v44 = bsl_w(v43, v40, splat64(a2 as u64));
		v46 = eq64(v44, splat64(0u64 as u64));
		v47 = and_r(v32, v46);
		v48 = orr_r(v31, v47);
		v49 = bic_r(v32, v48);
		v50 = any(&v49);
		if v50 {
			v53 = a0.wrapping_add(40u64);
			v55 = mul64(mul64(splat64(2u64 as u64), v40), v44);
			v57 = sub64(v55, mul64(v44, v44));
			v58 = (((v53 as u64)) as *const u64).read_unaligned();
			(((v53 as u64)) as *mut u64).write_unaligned((l64(sub64(splat64(v58 as u64), v57))[last(&v49)] as u64));
			v61 = lo::<1, 2>(v44);
			v62 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			{ let i = words1(v28); stj_u32(v49, sub_r(v62, v61), |j| ((0u64.wrapping_add((v35 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v49, v28), 4);
			v67 = ceq_r(v65, splat(0u32 as u32));
			v68 = and_r(v49, v67);
			v69 = any(&v68);
			if v69 {
				v72 = a0.wrapping_add(32u64);
				v73 = (((v72 as u64)) as *const u64).read_unaligned();
				(((v72 as u64)) as *mut u64).write_unaligned(v73.wrapping_sub(1u64));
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
}

/// `probe_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccb4c8f8f4110ac9(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v6: R<2>;
	let mut v7: R<2>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	'b3: {
		v0 = k;
		v6 = fla((cx.fp as u64).wrapping_add(6400), 352);
		v7 = fla((cx.fp as u64).wrapping_add(17664), 352);
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			i83fa060f6a16bf69(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, a0, a1);
			v15 = fla((cx.fp as u64).wrapping_add(57856), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
			break 'b3;
		} else {
			i205733c755cb4a20(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v0, v8, a1);
			v19 = fla((cx.fp as u64).wrapping_add(57856), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(57856), &v0, 352);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v0, 352);
	v23 = fla((cx.fp as u64).wrapping_add(6700), 352);
	{ let i = words1(iota(0)); stj_u32(v0, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(6700)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v25 = fla((cx.fp as u64).wrapping_add(6680), 352);
	{ let i = words1(iota(0)); stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((cx.fp as u64).wrapping_add(6680)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v28 = fla((cx.fp as u64).wrapping_add(6664), 352);
	{ let i = words1(iota(0)); stj_u64(v0, a3, |j| (((cx.fp as u64).wrapping_add(6664)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(29184), 352);
	cpyb((cx.fp as u64).wrapping_add(29184), (cx.fp as u64).wrapping_add(6400), &v0, 352);
	return ;
}

/// `wv_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iccfd25c213669fc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v16: u32;
	let mut v18: R<1>;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v37: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	v1 = k;
	v16 = 0u32;
	v18 = R([vdupq_n_u32(0); 1]);
	v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
	v24 = v23.wrapping_sub(1u32);
	v25 = i9c72b40243f1b6de(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
	v26 = and_r(v25, splat(v24 as u32));
	(v28, v29, v30, v31, v32) = (v1, splat(0u32 as u32), v26, splat(v16 as u32), v18);
	'l1: loop {
		'b6: {
			v33 = any(&v28);
			if v33 {
				v41 = cle_r(v29, splat(v24 as u32));
				v42 = and_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					'b9: {
						v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
						v52 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v42, v49), 1);
						v54 = ceq_r(v52, splat(0u32 as u32));
						v55 = and_r(v42, v54);
						v56 = bsl_r(v55, splat(4294967295u32 as u32), v31);
						v57 = orr_r(v32, v55);
						v58 = bic_r(v42, v57);
						v59 = any(&v58);
						if v59 {
							v63 = i144f76b2319e063b(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v58, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v52, splat(1u32 as u32)), a11, a12);
							v64 = v63;
							v65 = and_r(v58, v64);
							v66 = bsl_r(v65, v30, v56);
							v67 = orr_r(v57, v65);
							v68 = bic_r(v58, v67);
							v71 = bsl_r(v68, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
							(v74, v75, v76) = (v67, v71, v66);
							break 'b9;
						} else {
							(v74, v75, v76) = (v57, v30, v56);
							break 'b9;
						}
					}
					v77 = bic_r(v42, v74);
					v78 = any(&v77);
					if v78 {
						v81 = bsl_r(v77, add_r(v29, splat(1u32 as u32)), v29);
						(v28, v29, v30, v31, v32) = (v77, v81, v75, v76, v74);
						continue 'l1;
					} else {
						(v35, v36) = (v74, v76);
						break 'b6;
					}
				} else {
					(v35, v36) = (v32, v31);
					break 'b6;
				}
			} else {
				(v35, v36) = (v32, v31);
				break 'b6;
			}
		}
		v37 = bic_r(v1, v35);
		return bsl_r(v37, splat(4294967295u32 as u32), v36);
	}
}

/// `cache_open_open`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd383b76a7da07c2(cx: Cx) {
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
	i19ccb37b177b4252(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd57392b283eeafe(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	'b6: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = mul_r(splat(8u32 as u32), a1);
			v25 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(5u32 as u32))));
			v28 = ld_u32((0u64.wrapping_add((v15 as u64))) as *const u8, ix_on(v0, v25), 1);
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = ceq_r(v28, splat(1u32 as u32));
					v35 = v34;
					v36 = and_r(v0, v35);
					v39 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v22, splat(4u32 as u32))));
					v42 = ld_u32(base_on(&v36, 0u64.wrapping_add((v15 as u64))), ix_on(v36, v39), 1);
					v44 = and_r(v34, ceq_r(v42, splat(v21 as u32)));
					v48 = v44;
					break 'b6;
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v50 = ceq_r(v28, splat(3u32 as u32));
			v48 = v50;
			break 'b6;
		} else {
			v52 = ceq_r(v28, splat(0u32 as u32));
			v48 = v52;
			break 'b6;
		}
	}
	return v48;
}

/// `house_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd8769cd99cfbea5(cx: Cx) {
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
	i184d4b152f79941c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `order_fences`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdad806456167e73(cx: Cx) {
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
	i9b6d7fcb0ff6bd32(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdb0278c2f9aa2d6(cx: Cx) {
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
	i6d7fc51e7c4d83c7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice1452b86965f4ae(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v7 = a0.wrapping_add(184u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v10 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
	v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a1));
	v15 = ld_u32((0u64.wrapping_add((v8 as u64))) as *const u8, ix_on(v0, v12), 1);
	v16 = i54614687f4c1d79a(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, v7, v15, a2);
	return v16;
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice201dfe8a0ed291(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v46: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v44: u32;
	'b3: {
		v3 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(7628);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
		v25 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v39 = (((v30 as u64)) as *const u64).read_unaligned();
			v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v41.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `delta_runs_shape_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice7e62389eb2b8cb(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v29: u32;
	let mut v31: bool;
	let mut v35: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 810440018u32)) {
			v17 = 344u32;
			break 'b3;
		} else {
			v17 = 432u32;
			break 'b3;
		}
	}
	v18 = 128u32.checked_div(4u32).unwrap_or(0);
	if ((0u32 < v18)) {
		v21 = 0u32;
		'l6: loop {
			v22 = 4u32.wrapping_mul(v21);
			v25 = a0.wrapping_add(((344u32.wrapping_add(v22) as u64)));
			v29 = (((a1.wrapping_add(((v17.wrapping_add(v22) as u64))) as u64)) as *const u32).read_unaligned();
			(((v25 as u64)) as *mut u32).write_unaligned(v29);
			v31 = any(&v1);
			if v31 {
				v35 = v21.wrapping_add(1u32);
				if v31 {
					if ((v35 < v18)) {
						v21 = v35;
						continue 'l6;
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

/// `rr_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceaaeb20111692f4(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v26: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(8u64 as u64));
			v14 = lda_u64(v13, v0);
			v15 = add64(a0, splat64(32u64 as u64));
			v16 = lda_u64(v13, v0);
			v17 = i881a4c2e43c23d39(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v14, v15, v16, a2);
			v18 = lda_u64(v13, v0);
			v19 = lda_u64(v13, v0);
			v20 = i881a4c2e43c23d39(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, v18, v15, v19, a1);
			v22 = clt_r(v17, v20);
			v23 = bic_r(v0, v22);
			v24 = bsl_r(v23, splat(4294967295u32 as u32), v17);
			v28 = v24;
			break 'b3;
		} else {
			v26 = i615c58f3bb3b3316(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1, a2);
			v28 = v26;
			break 'b3;
		}
	}
	return v28;
}

/// `consolidate_encwords_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iceae28b2692822b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v54: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	'b3: {
		v3 = k;
		v10 = (cx.fp as u64).wrapping_add(7424);
		v11 = (cx.fp as u64).wrapping_add(14080);
		iaf6371b1d16cb045(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = (cx.fp as u64).wrapping_add(51712);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 208);
		v16 = (cx.fp as u64).wrapping_add(20736);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(7628);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = (cx.fp as u64).wrapping_add(35328);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = (cx.fp as u64).wrapping_add(25088);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = (cx.fp as u64).wrapping_add(32256);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v35 = (((v33 as u64)) as *const u64).read_unaligned();
		v37 = (((v35.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v38 = (cx.fp as u64).wrapping_add(28416);
		i12b60adc7e8d5bb1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = (cx.fp as u64).wrapping_add(57856);
		core::ptr::copy((v40 as u64) as *const u8, (v38 as u64) as *mut u8, 104);
		core::ptr::copy((v38 as u64) as *const u8, (v29 as u64) as *mut u8, 104);
		core::ptr::copy((v16 as u64) as *const u8, (v33 as u64) as *mut u8, 64);
		v44 = (((v33 as u64)) as *const u64).read_unaligned();
		v46 = (((v44.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v46 != 0u32)) {
			v54 = 0u32;
			break 'b3;
		} else {
			v50 = (cx.fp as u64).wrapping_add(25188);
			v51 = (((v50 as u64)) as *const u32).read_unaligned();
			if ((v51 != 0u32)) {
				v56 = (((v29 as u64)) as *const u64).read_unaligned();
				v57 = (cx.fp as u64).wrapping_add(25148);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = (((v56.wrapping_add(((v58.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v54 = v62;
				break 'b3;
			} else {
				v54 = 0u32;
				break 'b3;
			}
		}
	}
	return v54;
}

/// `wv_crows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icecd4b974ad6b926(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `own_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf5d588bb09b072e(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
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
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: i64;
	let mut v87: R<1>;
	let mut v93: R<2>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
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
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v78: R<1>;
	let mut v120: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<2>;
	let mut v131: R<1>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v122: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v190: bool;
	let mut v147: bool;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v192: R<2>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v162: R<2>;
	let mut v164: R<1>;
	let mut v167: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v219: R<1>;
	let mut v226: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v233: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v241: R<2>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v182: R<1>;
	let mut v256: R<1>;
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
				v32 = lda_u32(add64(v30, splat64(36u64 as u64)), v27);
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
									v68 = ied8a8537989d30a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v78 = bsl_r(v73, add_r(v50, splat(1u32 as u32)), v50);
										(v49, v50, v51, v52) = (v73, v78, v71, v72);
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
					v81 = lda_u64(a1, v46);
					v82 = lda_u64(a1, v46);
					v85 = (((112u32 & ((!7u32)))) as i64);
					v87 = lda_u32(add64(v82, splat64(112u64 as u64)), v46);
					v93 = add64(v81, cat_w((lo::<1, 2>(add64(splat64(v85 as u64), mul64(sx64(v87), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
					v95 = lda_u32(add64(v93, splat64(0u64 as u64)), v46);
					v97 = lda_u32(add64(v93, splat64(4u64 as u64)), v46);
					v99 = cne_r(v97, splat(0u32 as u32));
					v100 = and_r(v46, v99);
					v101 = any(&v100);
					if v101 {
						v105 = lda_u16(add64(v93, splat64(8u64 as u64)), v100);
						v106 = v105;
						v107 = i669bc75235455443(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v100, a0, a2, v106);
						v108 = lda_u32(v22, v100);
						v109 = lda_u32(v20, v100);
						(v117, v118, v119) = (v100, v108, v109);
						'l19: loop {
							'b27: {
								v120 = any(&v117);
								if v120 {
									v125 = clt_r(v118, v119);
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v131 = R(core::array::from_fn(|r| vshlq_u32(add_r(v118, v119).0[r], vdupq_n_s32(-1))));
										v132 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v126, a1, v131, v106);
										v134 = lt64s(v132, v107);
										v135 = and_r(v126, v134);
										v136 = bic_r(v126, v134);
										v138 = bsl_r(v135, add_r(v131, splat(1u32 as u32)), v118);
										v139 = bsl_r(v136, v131, v119);
										v140 = bic_r(v126, v44);
										(v117, v118, v119) = (v140, v138, v139);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v122 = bic_r(v100, v44);
							(v143, v144, v145, v146) = (v122, v118, v45, v44);
							'l29: loop {
								'b39: {
									v147 = any(&v143);
									if v147 {
										'b43: {
											v155 = lda_u32(v20, v143);
											v156 = clt_r(v144, v155);
											v157 = v156;
											v158 = and_r(v143, v157);
											v159 = any(&v158);
											if v159 {
												v162 = if2a65dbe57fc2e7a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v158, a1, v144, v106);
												v164 = bsl_r(v158, eq64(v162, v107), v156);
												v167 = v164;
												break 'b43;
											} else {
												v167 = v156;
												break 'b43;
											}
										}
										v168 = v167;
										v169 = and_r(v143, v168);
										v170 = any(&v169);
										if v170 {
											v172 = ied8a8537989d30a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v169, a0, a1, v144, a2);
											v173 = v172;
											v174 = and_r(v169, v173);
											v175 = bsl_r(v174, v144, v145);
											v176 = orr_r(v146, v174);
											v177 = bic_r(v169, v176);
											v178 = any(&v177);
											if v178 {
												v182 = bsl_r(v177, add_r(v144, splat(1u32 as u32)), v144);
												(v143, v144, v145, v146) = (v177, v182, v175, v176);
												continue 'l29;
											} else {
												(v149, v150) = (v176, v175);
												break 'b39;
											}
										} else {
											(v149, v150) = (v146, v145);
											break 'b39;
										}
									} else {
										(v149, v150) = (v146, v145);
										break 'b39;
									}
								}
								v151 = bic_r(v122, v149);
								v152 = bsl_r(v151, splat(4294967295u32 as u32), v150);
								v153 = orr_r(v149, v151);
								(v112, v113) = (v153, v152);
								break 'b20;
							}
						}
					} else {
						(v112, v113) = (v44, v45);
						break 'b20;
					}
				}
				v114 = bic_r(v46, v112);
				v115 = any(&v114);
				if v115 {
					(v187, v188, v189) = (v114, splat(0u32 as u32), splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v190 = any(&v187);
							if v190 {
								v198 = clt_r(v188, v95);
								v199 = and_r(v187, v198);
								v200 = any(&v199);
								if v200 {
									v203 = lda_u64(a1, v199);
									v204 = add64(v93, splat64(8u64 as u64));
									v208 = lda_u16(add64(v204, cat_w(mul_r(splat(2u32 as u32), v188), R([vdupq_n_u32(0); 1]))), v199);
									v210 = i669bc75235455443(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, a0, a2, v208);
									v212 = i7f9d3c2471731659(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v199, v203, 0u32, v189, v210);
									v213 = bsl_w(v199, v212, v189);
									v214 = bic_r(v199, v112);
									v215 = any(&v214);
									if v215 {
										v219 = bsl_r(v214, add_r(v188, splat(1u32 as u32)), v188);
										(v187, v188, v189) = (v214, v219, v213);
										continue 'l28;
									} else {
										v192 = v213;
										break 'b36;
									}
								} else {
									v192 = v189;
									break 'b36;
								}
							} else {
								v192 = v189;
								break 'b36;
							}
						}
						v193 = lda_u64(a1, v114);
						v194 = ia89810df6425ae11(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v114, v193, 0u32, 0u32, v192);
						v195 = v194;
						(v222, v223, v224, v225) = (v114, splat(0u32 as u32), v113, v112);
						'l42: loop {
							'b50: {
								v226 = any(&v222);
								if v226 {
									v233 = v195;
									v236 = clt_r(v223, (lo::<1, 2>(v233)));
									v237 = and_r(v222, v236);
									v238 = any(&v237);
									if v238 {
										v241 = lda_u64(a1, v237);
										v245 = i2389bf7867e80448(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, v241, 0u32, splat(0u32 as u32), add_r((lo::<1, 2>(shr64(v233, (32u64 as u32) % 64))), v223));
										v246 = ied8a8537989d30a7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v237, a0, a1, v245, a2);
										v247 = v246;
										v248 = and_r(v237, v247);
										v249 = bsl_r(v248, v245, v224);
										v250 = orr_r(v225, v248);
										v251 = bic_r(v237, v250);
										v252 = any(&v251);
										if v252 {
											v256 = bsl_r(v251, add_r(v223, splat(1u32 as u32)), v223);
											(v222, v223, v224, v225) = (v251, v256, v249, v250);
											continue 'l42;
										} else {
											(v228, v229) = (v250, v249);
											break 'b50;
										}
									} else {
										(v228, v229) = (v225, v224);
										break 'b50;
									}
								} else {
									(v228, v229) = (v225, v224);
									break 'b50;
								}
							}
							v230 = bic_r(v114, v228);
							v231 = bsl_r(v230, splat(4294967295u32 as u32), v229);
							v39 = v231;
							break 'b5;
						}
					}
				} else {
					v39 = v113;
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

/// `clif_rows_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfb3587bffa22c2d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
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
			v38 = id970b794fcdc2395(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v36, a0, v25, v13, v37);
			v39 = bsl_w(v36, splat64(v38 as u64), v29);
			v40 = bic_r(v27, v36);
			(v27, v28, v29) = (v40, v36, v39);
			continue 'l1;
		} else {
			return v29;
		}
	}
}

/// `delta_begin_runs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id003b536ab6149f8(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v23: R<1>;
	let mut v38: u32;
	let mut v40: u32;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: bool;
	let mut v79: u64;
	let mut v85: u8;
	let mut v90: u64;
	let mut v95: u32;
	let mut v91: bool;
	let mut v96: u64;
	let mut v102: u64;
	let mut v104: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v112: u64;
	let mut v115: u64;
	let mut v113: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v128: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: bool;
	let mut v146: bool;
	let mut v149: bool;
	let mut v153: u64;
	let mut v157: u64;
	let mut v167: u64;
	let mut v170: u64;
	let mut v172: u32;
	let mut v141: u64;
	let mut v180: u32;
	let mut v182: u32;
	let mut v209: u32;
	let mut v205: u64;
	v23 = k;
	v38 = i482841f689e32da5(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, a1);
	v40 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
	(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(810440018u32);
	(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v38);
	(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((a0.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	v50 = 1095u64.checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
	(v52, v53) = (0u32, v50);
	'l1: loop {
		'b4: {
			v57 = a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(v52)) as u64)));
			v58 = (v52 < v40);
			if v58 {
				v79 = v53;
				break 'b4;
			} else {
				v79 = 0u64;
				break 'b4;
			}
		}
		'b9: {
			(((v57 as u64)) as *mut u64).write_unaligned(v79);
			if v58 {
				'b10: {
					v85 = (((a0.wrapping_add(((376u32.wrapping_add(v52) as u64))) as u64)) as *const u8).read_unaligned();
					if ((((v85 as u32)) == 1u32)) {
						v95 = 8u32;
						break 'b10;
					} else {
						v95 = 4u32;
						break 'b10;
					}
				}
				v96 = (v95 as u64);
				v102 = v53.wrapping_add(v96.wrapping_mul(((v38 as u64)))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
				v90 = v102;
				break 'b9;
			} else {
				v90 = v53;
				break 'b9;
			}
		}
		'b15: {
			v91 = any(&v23);
			if v91 {
				v104 = v52.wrapping_add(1u32);
				if v91 {
					if ((v104 < 16u32)) {
						(v52, v53) = (v104, v90);
						continue 'l1;
					} else {
						break 'b15;
					}
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		}
		'b21: {
			(((a0.wrapping_add(600u64) as u64)) as *mut u64).write_unaligned(v90);
			v62 = (v38 as u64);
			v63 = 4u64.wrapping_mul(v62);
			v67 = v90.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			(((a0.wrapping_add(608u64) as u64)) as *mut u64).write_unaligned(v67);
			v73 = v67.wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
			v74 = 2u64.wrapping_mul(v62);
			if ((16u64 < v74)) {
				v112 = 16u64;
				'l20: loop {
					v113 = v112.wrapping_mul(2u64);
					if v91 {
						if ((v113 < v74)) {
							v112 = v113;
							continue 'l20;
						} else {
							v115 = v113;
							break 'b21;
						}
					} else {
						v115 = v113;
						break 'b21;
					}
				}
			} else {
				v115 = 16u64;
				break 'b21;
			}
		}
		(((a0.wrapping_add(616u64) as u64)) as *mut u64).write_unaligned(v73);
		v118 = 4u64.wrapping_mul(v115);
		v122 = v73.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(((a0.wrapping_add(624u64) as u64)) as *mut u64).write_unaligned(v122);
		v128 = v122.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
		(v137, v138) = (0u32, v128);
		'l24: loop {
			'b29: {
				v139 = (v137 < v40);
				if v139 {
					v146 = i1e1d6904d7f2777f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v23, a0, v137);
					v149 = v146;
					break 'b29;
				} else {
					v149 = v139;
					break 'b29;
				}
			}
			'b32: {
				v153 = a0.wrapping_add(((648u32.wrapping_add(8u32.wrapping_mul(v137)) as u64)));
				if v149 {
					v157 = v138;
					break 'b32;
				} else {
					v157 = 0u64;
					break 'b32;
				}
			}
			'b35: {
				(((v153 as u64)) as *mut u64).write_unaligned(v157);
				if v149 {
					v167 = v138.wrapping_add(v118).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64).wrapping_add(v63).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_mul(64u64);
					v170 = v167;
					break 'b35;
				} else {
					v170 = v138;
					break 'b35;
				}
			}
			'b40: {
				if v91 {
					v172 = v137.wrapping_add(1u32);
					if v91 {
						if ((v172 < 16u32)) {
							(v137, v138) = (v172, v170);
							continue 'l24;
						} else {
							break 'b40;
						}
					} else {
						break 'b40;
					}
				} else {
					break 'b40;
				}
			}
			v141 = a0.wrapping_add(632u64);
			(((v141 as u64)) as *mut u32).write_unaligned(((v115.wrapping_sub(1u64) as u32)));
			v180 = 0u32;
			'l43: loop {
				'b48: {
					v182 = 776u32.wrapping_add(16u32.wrapping_mul(v180));
					(((a0.wrapping_add(((v182 as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v182.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(4294967295u32);
					(((a0.wrapping_add(((v182.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
					if v91 {
						v209 = v180.wrapping_add(1u32);
						if v91 {
							if ((v209 < 16u32)) {
								v180 = v209;
								continue 'l43;
							} else {
								break 'b48;
							}
						} else {
							break 'b48;
						}
					} else {
						break 'b48;
					}
				}
				(((a0.wrapping_add(636u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(640u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((a0.wrapping_add(644u64) as u64)) as *mut u32).write_unaligned(0u32);
				v205 = a0.wrapping_add(320u64);
				(((v205 as u64)) as *mut u64).write_unaligned(v170.wrapping_sub(320u64));
				return ;
			}
		}
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id012129b556a3d4e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v11: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v34: bool;
	let mut v40: R<2>;
	'b3: {
		v0 = k;
		v11 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v14 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v11), 1);
		v15 = add_r(splat(376u32 as u32), a2);
		v18 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v21 = cne_r(v18, splat(0u32 as u32));
		v22 = and_r(v0, v21);
		v23 = bic_r(v0, v21);
		v24 = any(&v22);
		if v24 {
			sta_u64(add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v22, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v34 = any(&v23);
	if v34 {
		v40 = add64(splat64(a0 as u64), add64(v14, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
		sta_u32(v40, v23, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id04a37e424c0c11b(cx: Cx) {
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
	i25cf310c7ab947ac(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

