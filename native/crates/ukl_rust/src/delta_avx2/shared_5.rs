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
pub(super) unsafe fn i0cd2403c7a011995(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<1>;
	let mut v131: R<1>;
	let mut v127: u32;
	let mut v129: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v159: bool;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v171: u32;
	let mut v172: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u32;
	let mut v374: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v382: u32;
	let mut v383: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v388: bool;
	let mut v392: u32;
	let mut v393: bool;
	let mut v396: bool;
	let mut v198: u64;
	let mut v199: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: u32;
	let mut v208: R<1>;
	let mut v209: u32;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v213: u32;
	let mut v215: u32;
	let mut v221: u32;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v238: bool;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: bool;
	let mut v293: u32;
	let mut v252: u32;
	let mut v254: u32;
	let mut v258: u32;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v314: R<1>;
	let mut v263: u32;
	let mut v266: u32;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: bool;
	let mut v268: u32;
	let mut v271: u64;
	let mut v272: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: R<1>;
	let mut v332: R<1>;
	let mut v333: bool;
	let mut v338: u64;
	let mut v335: R<1>;
	let mut v345: R<1>;
	let mut v348: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v336: bool;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v352: u32;
	let mut v357: R<1>;
	let mut v358: u64;
	let mut v363: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(7936);
	v76 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v19, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v19, v120);
		v122 = bic_r(v19, v121);
		v123 = any(&v122);
		if v123 {
			v135 = cne_r(v103, splat(0u32 as u32));
			v136 = and_r(v122, v135);
			v137 = orr_r(v121, v136);
			v138 = bic_r(v122, v137);
			v139 = any(&v138);
			if v139 {
				'b21: {
					'b20: {
						'b15: {
							v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v144 = (((v92 as u64)) as *const u32).read_unaligned();
							if ((v144 == 4u32)) {
								break 'b15;
							} else {
								if ((v144 == 3u32)) {
									break 'b15;
								} else {
									break 'b20;
								}
							}
						}
						v152 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v153 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v152);
						v155 = (((v153.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v159 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v100, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v155)) as u64)));
						if ((!v159)) {
							break 'b21;
						} else {
							if v139 {
								v171 = (((v89.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v172 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v171);
								(((v172.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v144 == 3u32)) {
									break 'b21;
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
					}
					if v139 {
						v181 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v182 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v181);
						v184 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v185 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v184);
						v186 = v185.wrapping_add(352u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						if ((v187 == 0u32)) {
							break 'b21;
						} else {
							v192 = v185.wrapping_add(356u64);
							v193 = (((v192 as u64)) as *const u32).read_unaligned();
							if ((v193 != 0u32)) {
								break 'b21;
							} else {
								if v139 {
									v198 = v185.wrapping_add(324u64);
									v199 = (((v198 as u64)) as *const u32).read_unaligned();
									if ((v199 != 0u32)) {
										(((v192 as u64)) as *mut u32).write_unaligned(1u32);
										break 'b21;
									} else {
										if v139 {
											'b48: {
												if v139 {
													(v208, v209, v210, v211) = (v138, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l47: loop {
														'b53: {
															v213 = v143.wrapping_mul(8u32).wrapping_add(v209);
															v215 = (((base_on(&v208, (v182.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v221 = (((base_on(&v208, (v182.wrapping_add(((v215.wrapping_add(128u32.wrapping_mul(v213)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((!((v221 != 0u32)))) {
																(v232, v233) = (v210, v211);
																break 'b53;
															} else {
																v238 = any(&v208);
																if v238 {
																	'b68: {
																		v244 = (((v89.wrapping_add((((2u32.wrapping_add(v209) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v245 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v208, v75, v244);
																		v247 = (((v245.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																		v248 = (v247 == 810440018u32);
																		if v248 {
																			v252 = (((v245.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v254 = (((v245.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v252 < v254)) {
																				v258 = v252;
																				break 'b68;
																			} else {
																				v258 = v254;
																				break 'b68;
																			}
																		} else {
																			v258 = 0u32;
																			break 'b68;
																		}
																	}
																	'b76: {
																		if v248 {
																			v263 = (((v245.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																			v266 = v263;
																			break 'b76;
																		} else {
																			v266 = 0u32;
																			break 'b76;
																		}
																	}
																	'b83: {
																		v268 = 384u32.wrapping_add(8u32.wrapping_mul(v209));
																		v271 = v185.wrapping_add(((v268.wrapping_add(4u32) as u64)));
																		v272 = (((v271 as u64)) as *const u32).read_unaligned();
																		if ((v266 > 0u32)) {
																			v275 = bsl_r(v208, splat(if true { u32::MAX } else { 0 }), v210);
																			v278 = v275;
																			break 'b83;
																		} else {
																			v278 = v210;
																			break 'b83;
																		}
																	}
																	'b92: {
																		if ((v258 > v272)) {
																			v281 = bsl_r(v208, splat(if true { u32::MAX } else { 0 }), v211);
																			v284 = v281;
																			break 'b92;
																		} else {
																			v284 = v211;
																			break 'b92;
																		}
																	}
																	if ((v144 == 2u32)) {
																		(((v185.wrapping_add(((v268 as u64))) as u64)) as *mut u32).write_unaligned(v272);
																		(((v271 as u64)) as *mut u32).write_unaligned(v258);
																		(v232, v233) = (v278, v284);
																		break 'b53;
																	} else {
																		(v232, v233) = (v278, v284);
																		break 'b53;
																	}
																} else {
																	(v232, v233) = (v210, v211);
																	break 'b53;
																}
															}
														}
														v234 = bic_r(v208, v137);
														v235 = any(&v234);
														if v235 {
															v293 = v209.wrapping_add(1u32);
															if v235 {
																if ((v293 < 8u32)) {
																	(v208, v209, v210, v211) = (v234, v293, v232, v233);
																	continue 'l47;
																} else {
																	(v225, v226) = (v232, v233);
																	break 'b48;
																}
															} else {
																(v225, v226) = (v232, v233);
																break 'b48;
															}
														} else {
															(v225, v226) = (v232, v233);
															break 'b48;
														}
													}
												} else {
													(v225, v226) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b48;
												}
											}
											v227 = bic_r(v138, v137);
											v228 = any(&v227);
											if v228 {
												if ((v144 == 2u32)) {
													break 'b21;
												} else {
													if v228 {
														'b75: {
															v306 = v225;
															v307 = and_r(v227, v306);
															v308 = any(&v307);
															if v308 {
																(((v192 as u64)) as *mut u32).write_unaligned(2u32);
																v314 = v307;
																break 'b75;
															} else {
																v314 = v50;
																break 'b75;
															}
														}
														v315 = bic_r(v227, v314);
														v316 = bic_r(v315, v137);
														v317 = any(&v316);
														if v317 {
															'b90: {
																v319 = v185.wrapping_add(364u64);
																v320 = (((v319 as u64)) as *const u32).read_unaligned();
																if ((v320 == 1u32)) {
																	v324 = v185.wrapping_add(372u64);
																	v325 = (((v324 as u64)) as *const u32).read_unaligned();
																	(((v324 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v325 != 0u32)) {
																		v338 = v185.wrapping_add(368u64);
																		(((v338 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v325));
																		v335 = v316;
																		break 'b90;
																	} else {
																		(((v319 as u64)) as *mut u32).write_unaligned(2u32);
																		v335 = v316;
																		break 'b90;
																	}
																} else {
																	'b91: {
																		(((v319 as u64)) as *mut u32).write_unaligned(0u32);
																		v331 = ceq_r(v226, R([vdupq_n_u32(0); 1]));
																		v332 = and_r(v316, v331);
																		v333 = any(&v332);
																		if v333 {
																			(((v192 as u64)) as *mut u32).write_unaligned(1u32);
																			v345 = orr_r(v314, v332);
																			v348 = v345;
																			break 'b91;
																		} else {
																			v348 = v314;
																			break 'b91;
																		}
																	}
																	v349 = bic_r(v316, v348);
																	v350 = bic_r(v349, v137);
																	v335 = v350;
																	break 'b90;
																}
															}
															v336 = any(&v335);
															if v336 {
																v352 = (((v186 as u64)) as *const u32).read_unaligned();
																if ((v352 >= 1024u32)) {
																	(((v192 as u64)) as *mut u32).write_unaligned(1u32);
																	{ let a = [(v198 as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v335); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v358 = v100.wrapping_add(360u64);
																	(((v358 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																	break 'b21;
																} else {
																	if v336 {
																		v363 = (((v186 as u64)) as *const u32).read_unaligned();
																		(((v186 as u64)) as *mut u32).write_unaligned(v363.wrapping_add(1u32));
																		break 'b21;
																	} else {
																		break 'b21;
																	}
																}
															} else {
																break 'b21;
															}
														} else {
															break 'b21;
														}
													} else {
														break 'b21;
													}
												}
											} else {
												break 'b21;
											}
										} else {
											break 'b21;
										}
									}
								} else {
									break 'b21;
								}
							}
						}
					} else {
						break 'b21;
					}
				}
				v148 = bic_r(v138, v137);
				v149 = any(&v148);
				if v149 {
					v369 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v370 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v148, v75, v369);
					v372 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v374 = 320u32.wrapping_add(4u32.wrapping_mul(v372));
					v375 = v374.wrapping_add(4u32);
					v377 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					if ((v375 <= v377)) {
						'b40: {
							v382 = (((v89.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v383 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v148, v75, v382);
							v385 = v383.wrapping_add(((v374 as u64)));
							v387 = (((v370.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v388 = (v387 != 0u32);
							if v388 {
								v392 = (((v370.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v393 = (v392 == 0u32);
								v396 = v393;
								break 'b40;
							} else {
								v396 = v388;
								break 'b40;
							}
						}
						v397 = splat(if v396 { u32::MAX } else { 0 });
						v398 = bic_r(v148, v397);
						v400 = (words1(bsl_r(v398, splat(0u32 as u32), splat(1u32 as u32)))[first(&v148) & 7] as u32);
						(((v385 as u64)) as *mut u32).write_unaligned(v400);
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

/// `src_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cfc4d8a6803ec8a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	v1 = k;
	v10 = and_r(a2, splat(((!63u32)) as u32));
	v11 = add_r(v10, splat(64u32 as u32));
	v13 = clt_r(v11, a1);
	v14 = bic_r(v1, v13);
	v15 = bsl_r(v14, a1, v11);
	(v17, v18, v19) = (v1, v10, v10);
	'l1: loop {
		'b6: {
			v20 = any(&v17);
			if v20 {
				v25 = clt_r(v18, v15);
				v26 = and_r(v17, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v30 = cne_r(v18, a2);
						v31 = v30;
						v32 = and_r(v26, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i83958b09b440f23c(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v32, a0, v18, a2);
							v37 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
							v38 = ceq_r(v36, splat((0i64 as i32) as u32));
							v42 = bsl_r(v32, orr_r(v37, and_r(v38, clt_r(v18, a2))), v30);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v30;
							break 'b9;
						}
					}
					v46 = v45;
					v47 = bic_r(v26, v46);
					v50 = bsl_r(v26, add_r(v19, bsl_r(v47, splat(0u32 as u32), splat(1u32 as u32))), v19);
					if v27 {
						v52 = add_r(v18, splat(1u32 as u32));
						(v17, v18, v19) = (v26, v52, v50);
						continue 'l1;
					} else {
						v22 = v50;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `stats_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0cfd8fbd519767ff(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v4: R<1>;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v43: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v60: u32;
	let mut v70: u32;
	let mut v63: u32;
	let mut v68: u32;
	let mut v75: bool;
	let mut v77: u32;
	let mut v57: u64;
	v4 = k;
	v19 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v19.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v22 = (cx.fp as u64).wrapping_add(7168);
	v23 = v22.wrapping_add(40u64);
	v24 = (cx.fp as u64).wrapping_add(16640);
	ib89871481d1d4053(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, a0, a1);
	v26 = (cx.fp as u64).wrapping_add(51712);
	core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 248);
	core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 248);
	v30 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
	(((v22 as u64)) as *mut u32).write_unaligned(((v30 as u32)));
	v33 = (cx.fp as u64).wrapping_add(7172);
	v35 = (((a1.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(((v35 as u32)));
	v38 = (cx.fp as u64).wrapping_add(7176);
	v40 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(((v40 as u32)));
	v43 = (cx.fp as u64).wrapping_add(7180);
	(((v43 as u64)) as *mut u32).write_unaligned(v21);
	v45 = (cx.fp as u64).wrapping_add(7184);
	(((v45 as u64)) as *mut u32).write_unaligned(6u32);
	v47 = (cx.fp as u64).wrapping_add(7188);
	(((v47 as u64)) as *mut u32).write_unaligned(2u32);
	v50 = 0u32;
	'l1: loop {
		'b4: {
			v51 = v22.wrapping_add(24u64);
			v53 = ((v50 as u64)).wrapping_mul(4u64);
			v54 = v51.wrapping_add(v53);
			if ((v50 == 0u32)) {
				v60 = i6501c27f84d4eb11(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v4, v23);
				v70 = v60;
				break 'b4;
			} else {
				v63 = (((v22.wrapping_add(v53) as u64)) as *const u32).read_unaligned();
				v68 = (((a1.wrapping_add(((v63.wrapping_add(40u32).wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
				v70 = v68;
				break 'b4;
			}
		}
		'b9: {
			(((v54 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1024u32).wrapping_sub(1u32).checked_div(1024u32).unwrap_or(0));
			v75 = any(&v4);
			if v75 {
				v77 = v50.wrapping_add(1u32);
				if v75 {
					if ((v77 < 3u32)) {
						v50 = v77;
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		v57 = (cx.fp as u64).wrapping_add(25088);
		core::ptr::copy((v22 as u64) as *const u8, (v57 as u64) as *mut u8, 288);
		return ;
	}
}

/// `ch_key_step`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d4b93dfb493d629(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v23: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = id607ea762999671f(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				v25 = clt_r(splat(v19 as u32), a3);
				v28 = and_r(v25, cne_r(v20, splat(4294967295u32 as u32)));
				v29 = and_r(v18, v28);
				v30 = any(&v29);
				if v30 {
					v33 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 2u32);
					v34 = ic2f2c771142d98f6(Cx { fp: cx.fp.wrapping_add(16384), ..cx }, v29, a0, v15, v20, 3u32);
					v35 = i36040cb3daf65457(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v29, a0, a1, a2, false, v33, v34);
					v36 = bsl_r(v29, v35, v20);
					if v30 {
						v39 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v29, v39, v36);
						continue 'l1;
					} else {
						v23 = v36;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `px_hash_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d67136ca0489615(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = i69e57724c7cd9d12(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, splat(v18 as u32));
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
					} else {
						break 'b9;
					}
				} else {
					break 'b9;
				}
			} else {
				break 'b9;
			}
		}
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d8389830d0f3483(cx: Cx) {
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
	i4eea8cef99fc62ea(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_cols`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d951fb06be5ee4d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v81: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v123: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	v1 = k;
	v15 = i8cc50ee88cb4d649(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v1, a0, a1, a2);
	sta_u32(a4, v1, splat(1u32 as u32));
	v17 = fla((cx.fp as u64).wrapping_add(10752), 4);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v42 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
				v43 = clt_r(v42, v15);
				v44 = v43;
				v45 = and_r(v20, v44);
				v46 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
				v49 = and_r(v43, clt_r(v46, splat(16u32 as u32)));
				v50 = and_r(v20, v49);
				v51 = any(&v50);
				if v51 {
					'b13: {
						v54 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
						v55 = fla((cx.fp as u64).wrapping_add(11008), 8);
						v56 = (((cx.fp as u64).wrapping_add(10752).wrapping_add(first(&v50) as u64 * 4)) as *const u32).read_unaligned();
						v57 = ide9c566e039e8031(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v50, a0, a1, a2, v56, v55);
						v58 = ceq_r(v57, splat(4u32 as u32));
						v61 = orr_r(v58, ceq_r(v57, splat(5u32 as u32)));
						v62 = and_r(v50, v61);
						v63 = bic_r(v50, v61);
						v64 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
						v67 = bsl_r(v62, orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v64.0[r], vdupq_n_u32(31))))))), v21);
						v68 = any(&v63);
						if v68 {
							'b16: {
								v71 = ceq_r(v57, splat(1u32 as u32));
								v72 = v71;
								v73 = and_r(v63, v72);
								v74 = any(&v73);
								if v74 {
									v81 = ld64n((cx.fp as u64).wrapping_add(11008) as u64);
									v82 = ife565c235c1ea422(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v73, a0, a1, v81, a3);
									v83 = bsl_r(v73, v82, v71);
									v86 = v83;
									break 'b16;
								} else {
									v86 = v71;
									break 'b16;
								}
							}
							v87 = v86;
							v88 = and_r(v63, v87);
							v89 = bic_r(v63, v87);
							v90 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
							v93 = bsl_r(v88, orr_r(v67, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v90.0[r], vdupq_n_u32(31))))))), v67);
							v94 = any(&v89);
							if v94 {
								'b24: {
									v96 = and_r(v89, v72);
									v97 = bic_r(v89, v72);
									v98 = any(&v96);
									if v98 {
										sta_u32(a4, v96, splat(0u32 as u32));
										break 'b24;
									} else {
										break 'b24;
									}
								}
								v105 = ceq_r(v57, splat(6u32 as u32));
								v106 = and_r(v97, v105);
								v107 = bic_r(v97, v105);
								v108 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
								v111 = bsl_r(v106, orr_r(v22, R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v108.0[r], vdupq_n_u32(31))))))), v22);
								v112 = ceq_r(v57, splat(0u32 as u32));
								v113 = v112;
								v114 = and_r(v107, v113);
								v115 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
								v119 = and_r(v112, clt_r(add_r(v115, splat(1u32 as u32)), v15));
								v120 = and_r(v107, v119);
								v121 = bsl_r(v120, splat(1u32 as u32), v23);
								(v77, v78, v79) = (v93, v111, v121);
								break 'b13;
							} else {
								(v77, v78, v79) = (v93, v22, v23);
								break 'b13;
							}
						} else {
							(v77, v78, v79) = (v67, v22, v23);
							break 'b13;
						}
					}
					if v51 {
						v123 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(8 * r))));
						{ let i = words1(iota(0)); stj_u32(v50, add_r(v123, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						(v20, v21, v22, v23) = (v50, v77, v78, v79);
						continue 'l1;
					} else {
						(v26, v27, v28) = (v79, v77, v78);
						break 'b6;
					}
				} else {
					(v26, v27, v28) = (v23, v21, v22);
					break 'b6;
				}
			} else {
				(v26, v27, v28) = (v23, v21, v22);
				break 'b6;
			}
		}
		v29 = add64(a0, splat64(180u64 as u64));
		v30 = lda_u32(v29, v1);
		v31 = if739ba1275c315c2(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v1, a0, a1, a2);
		v32 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v1, a0, v30, v31, splat(4u32 as u32));
		v33 = lda_u64(a1, v1);
		v35 = lda_u32(add64(v33, splat64(440u64 as u64)), v1);
		v38 = eq64(v32, cat_w(v35, R([vdupq_n_u32(0); 1])));
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			'b19: {
				v128 = ceq_r(v26, splat(0u32 as u32));
				v129 = v128;
				v130 = and_r(v39, v129);
				v131 = any(&v130);
				if v131 {
					v134 = lda_u64(a1, v130);
					v135 = lda_u32(v29, v130);
					v136 = if739ba1275c315c2(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v130, a0, a1, a2);
					v137 = i60c9bb958bfd2cec(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v130, a0, v135, v136, splat(5u32 as u32));
					v138 = ifda86b7d126a5c29(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v130, v134, v137, v15, v27, v28, v17);
					v140 = bsl_r(v130, cne_r(v138, splat(4294967295u32 as u32)), v128);
					v143 = v140;
					break 'b19;
				} else {
					v143 = v128;
					break 'b19;
				}
			}
			v144 = v143;
			v145 = bic_r(v39, v144);
			sta_u32(a4, v39, bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)));
			return v27;
		} else {
			return v27;
		}
	}
}

/// `wave_retract_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0d9b54086b3f577d(cx: Cx) {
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
	icbee79f02adbba86(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rx_out`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0dfa194875b54668(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v22: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v50: bool;
	'b3: {
		v3 = k;
		v13 = ceq_r(a1, splat(92u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v13);
		v16 = any(&v14);
		if v16 {
			sta_u32(add64(a0, splat64(40u64 as u64)), v14, splat(1u32 as u32));
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v22 = any(&v15);
	if v22 {
		'b8: {
			v25 = ceq_r(a1, splat(91u32 as u32));
			v26 = and_r(v15, v25);
			v27 = bic_r(v15, v25);
			v28 = any(&v26);
			if v28 {
				sta_u32(add64(a0, splat64(44u64 as u64)), v26, splat(1u32 as u32));
				sta_u32(add64(a0, splat64(40u64 as u64)), v26, splat(7u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v37 = any(&v27);
		if v37 {
			'b13: {
				v40 = ceq_r(a1, splat(40u32 as u32));
				v41 = and_r(v27, v40);
				v42 = bic_r(v27, v40);
				v43 = any(&v41);
				if v43 {
					sta_u32(add64(a0, splat64(40u64 as u64)), v41, splat(2u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v50 = any(&v42);
			if v50 {
				sta_u32(add64(a0, splat64(40u64 as u64)), v42, splat(0u32 as u32));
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

/// `live_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e010ff2345b6704(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v7: u32;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v16: R<1>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v7 = 0u32;
	(v9, v10, v11, v12, v13) = (v0, splat(a1 as u32), splat(v7 as u32), splat(v7 as u32), v4);
	'l1: loop {
		'b6: {
			v14 = any(&v9);
			if v14 {
				v20 = cne_r(v10, splat(4294967295u32 as u32));
				v21 = and_r(v9, v20);
				v22 = any(&v21);
				if v22 {
					'b9: {
						v25 = fla((cx.fp as u64).wrapping_add(7680), 80);
						v26 = fla((cx.fp as u64).wrapping_add(10240), 80);
						v27 = (l64(a0)[first(&v21) & 7] as u64);
						v29 = eq64(a0, splat64(v27 as u64));
						v30 = bic_r(v21, v29);
						v31 = any(&v30);
						if v31 {
							i31e8d7fd28576223(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, a0, v10);
							v35 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v21, 80);
							break 'b9;
						} else {
							i4f0d54bad26db17e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, v27, v10);
							v39 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v21, 80);
							break 'b9;
						}
					}
					'b12: {
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v21, 80);
						v44 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(52u64)) as *const u8, iota(0), 80);
						v45 = bsl_r(v21, v44, v11);
						v46 = i4a4dc931259ed703(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v21, a0, v25, a2);
						v47 = cne_r(v46, splat(4294967295u32 as u32));
						v48 = v47;
						v49 = and_r(v21, v48);
						v50 = any(&v49);
						if v50 {
							v52 = i76cc4a03e60b75d7(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v49, a0, splat(a1 as u32), v46);
							v53 = bsl_r(v49, v52, v47);
							v56 = v53;
							break 'b12;
						} else {
							v56 = v47;
							break 'b12;
						}
					}
					v57 = v56;
					v58 = and_r(v21, v57);
					v59 = bsl_r(v58, v46, v12);
					v60 = orr_r(v13, v58);
					v61 = bic_r(v21, v60);
					v62 = bsl_r(v61, v45, v10);
					(v9, v10, v11, v12, v13) = (v61, v62, v45, v59, v60);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v16 = bic_r(v0, v13);
		return bsl_r(v16, splat(4294967295u32 as u32), v12);
	}
}

/// `merge_encwords`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e16b4f30f0b0423(cx: Cx) {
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
	id17ba0d9db6042eb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_ixplaces_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e1dd5fff026b256(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<1>;
	let mut v120: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: R<2>;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v148: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ia1adea03a870c13e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			v112 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v113 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i3c88daa9dd37c179(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v53, v67, v70, true);
			v115 = fla((cx.fp as u64).wrapping_add(76288), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76288), &v100, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v100, 216);
			v119 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v120 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v121 = v67.wrapping_add(4u64);
			v122 = (((v121 as u64)) as *const u32).read_unaligned();
			v123 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v53, v122);
			v124 = fla((cx.fp as u64).wrapping_add(35840), 64);
			icf65332207aff7f6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v123, v119);
			v126 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59392), &v100, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v100, 64);
			v130 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v131 = (((v121 as u64)) as *const u32).read_unaligned();
			v132 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v53, v131);
			v133 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v135 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v136 = i8ec47bca7c5dbbae(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v53, v135);
			v137 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33792), &v100, 64);
			v139 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v141 = lda_u32(add64(v139, splat64(4u64 as u64)), v100);
			v142 = fla((cx.fp as u64).wrapping_add(41472), 104);
			iafd706ddad957e34(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, splat64(v136 as u64), v112, v141);
			v144 = fla((cx.fp as u64).wrapping_add(70144), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(70144), &v100, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v100, 104);
			v148 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(24u64)) as *const u8, iota(0), 104);
			v150 = ld_u32(((cx.fp as u64).wrapping_add(41472).wrapping_add(28u64)) as *const u8, iota(0), 104);
			v151 = fla((cx.fp as u64).wrapping_add(44800), 20);
			id0181e09b80f60eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v112);
			v153 = fla((cx.fp as u64).wrapping_add(66048), 20);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(66048), &v100, 20);
			v155 = ld_u32(((cx.fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
			v156 = fla((cx.fp as u64).wrapping_add(45568), 20);
			id0181e09b80f60eb(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v100, v112);
			cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(66048), &v100, 20);
			v160 = ld_u32(((cx.fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
			v161 = add_r(v155, v160);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33792), &v100, 64);
			v163 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v165 = lda_u32(add64(v163, splat64(4u64 as u64)), v100);
			v168 = clt_r(v81, mul_r(v161, v165));
			v169 = and_r(v100, v168);
			v170 = any(&v169);
			if v170 {
				v173 = fla((cx.fp as u64).wrapping_add(46336), 288);
				i3f4437612c3d8cc5(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v169, v112, splat64(v132 as u64));
				v175 = fla((cx.fp as u64).wrapping_add(81408), 288);
				cpyb((cx.fp as u64).wrapping_add(46336), (cx.fp as u64).wrapping_add(81408), &v169, 288);
				v178 = lda_u32(add64(v130, splat64(36u64 as u64)), v169);
				v180 = cne_r(v178, splat(0u32 as u32));
				v181 = bic_r(v169, v180);
				i7c04a1a58079649c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v169, splat64(v132 as u64), v133, v173, bsl_r(v181, v148, v150), v81);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0e21910e6c16012c(cx: Cx) {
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
	ib052f3982998f1bf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ec58394e32a8e56(cx: Cx, k: R<1>, a0: u64) -> u32 {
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
						v60 = ib02282101c1b52fe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v44, v47, v59);
						if ((v60 != (0i64 as i32))) {
							(v77, v78) = (v39, v40);
							break 'b13;
						} else {
							'b21: {
								v83 = (cx.fp as u64).wrapping_add(1792);
								core::ptr::copy((v44 as u64) as *const u8, (v83 as u64) as *mut u8, 80);
								v85 = a0.wrapping_add(352u64);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (v86 != 4294967295u32);
								if v87 {
									v89 = (((v85 as u64)) as *const u32).read_unaligned();
									v90 = id67958f6c0eff1ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v2, v83, v47, v89);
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
								v103 = ib7d4c707b7605317(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
										{ let b = bits(&v2); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
										v173 = ide822523fde05c62(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, v169, 0u32, v171, v172);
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
												v211 = i6fa51ca3cfaf99e0(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, v209, v210);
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
														v231 = ib02282101c1b52fe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, a0, v182, v178, v230);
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
														v242 = ib02282101c1b52fe(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, a0, v182, v178, v241);
														if ((v242 != (0i64 as i32))) {
															break 'b75;
														} else {
															'b80: {
																v251 = (cx.fp as u64).wrapping_add(1792);
																core::ptr::copy((v182 as u64) as *const u8, (v251 as u64) as *mut u8, 80);
																v253 = a0.wrapping_add(352u64);
																v254 = (((v253 as u64)) as *const u32).read_unaligned();
																v255 = (v254 != 4294967295u32);
																if v255 {
																	v257 = (((v253 as u64)) as *const u32).read_unaligned();
																	v258 = id67958f6c0eff1ba(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v143, v251, v178, v257);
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
																	v277 = ib7d4c707b7605317(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
																				{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
														{ let b = bits(&v143); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs1(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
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
							i7985c5566e0ba856(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v151, a0, v317);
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

/// `fx_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0ec8fdd2d15a0caa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32, a6: u64) {
	let mut v3: R<1>;
	let mut v22: u32;
	let mut v24: u32;
	let mut v26: u32;
	let mut v27: u64;
	v3 = k;
	v22 = (((a1.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
	v24 = (((a1.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
	v26 = (((a1.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
	v27 = (cx.fp as u64).wrapping_add(3584);
	(((v27.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v27.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(a1);
	(((v27.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(a2);
	(((v27.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(a6);
	(((v27.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(a3);
	(((v27.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(a4);
	(((v27.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v27.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v24);
	(((v27.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v26);
	(((v27.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(a5);
	return ;
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f0bea9c3d89449c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: u32) {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v21: u64;
	let mut v14: u64;
	let mut v18: u64;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v47: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a4)) {
			(v12, v13) = (0u32, 0u64);
			'l3: loop {
				v14 = (v12 as u64);
				v18 = (v13 | v14.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32));
				v19 = any(&v1);
				if v19 {
					v47 = v12.wrapping_add(1u32);
					if v19 {
						if ((v47 < a4)) {
							(v12, v13) = (v47, v18);
							continue 'l3;
						} else {
							v21 = v18;
							break 'b4;
						}
					} else {
						v21 = v18;
						break 'b4;
					}
				} else {
					v21 = v18;
					break 'b4;
				}
			}
		} else {
			v21 = 0u64;
			break 'b4;
		}
	}
	v22 = fla((cx.fp as u64).wrapping_add(37632), 368);
	v23 = fla((cx.fp as u64).wrapping_add(49408), 368);
	i63acdbf3a70f93d7(Cx { fp: cx.fp.wrapping_add(73216), ..cx }, v1, a0, a1);
	v25 = fla((cx.fp as u64).wrapping_add(91136), 368);
	cpyb((cx.fp as u64).wrapping_add(49408), (cx.fp as u64).wrapping_add(91136), &v1, 368);
	cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(49408), &v1, 368);
	v28 = fla((cx.fp as u64).wrapping_add(37936), 368);
	{ let i = words1(iota(0)); stj_u32(v1, splat(a4 as u32), |j| (((cx.fp as u64).wrapping_add(37936)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v30 = fla((cx.fp as u64).wrapping_add(37808), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(37808)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v32 = fla((cx.fp as u64).wrapping_add(37928), 368);
	{ let i = words1(iota(0)); stj_u32(v1, a3, |j| (((cx.fp as u64).wrapping_add(37928)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v34 = fla((cx.fp as u64).wrapping_add(37912), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v21 as u64), |j| (((cx.fp as u64).wrapping_add(37912)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v36 = fla((cx.fp as u64).wrapping_add(37920), 368);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v21 as u64), |j| (((cx.fp as u64).wrapping_add(37920)).wrapping_add(i[j] as u64 * 368)) as *mut u8); }
	v38 = fla((cx.fp as u64).wrapping_add(61440), 368);
	cpyb((cx.fp as u64).wrapping_add(61440), (cx.fp as u64).wrapping_add(37632), &v1, 368);
	v40 = fla((cx.fp as u64).wrapping_add(6912), 368);
	cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(61440), &v1, 368);
	v42 = fla((cx.fp as u64).wrapping_add(18944), 368);
	cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(6912), &v1, 368);
	return ;
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i0f25e1f89fc74348(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<1>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v37: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: bool;
	let mut v56: bool;
	let mut v54: bool;
	let mut v61: u32;
	let mut v59: u32;
	'b3: {
		v2 = k;
		v16 = ie2aaa09841fb0879(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, a3);
		v18 = (v16.wrapping_shr(32u64 as u32) as u32);
		v19 = (v16 as u32);
		v24 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v27 = 4u32.wrapping_add(3u32.wrapping_mul(v24)).wrapping_add(v19);
		v28 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27, 1u32);
		v29 = (v28 as u32);
		v30 = (v29 >= 240u32);
		if v30 {
			v32 = (v29 != 255u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v30;
			break 'b3;
		}
	}
	'b6: {
		if v35 {
			v37 = v29.wrapping_sub(239u32);
			v40 = v37;
			break 'b6;
		} else {
			v40 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v41 = a3.wrapping_sub(v40);
		v43 = i6076d9377fd47d3e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v2, a0, v18, v27.wrapping_sub(v40), 1u32);
		v44 = (v43 as u32);
		if ((v44 == 255u32)) {
			v47 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v2, a0, a1, a2, 4u32, v41);
			v50 = v47;
			break 'b9;
		} else {
			v50 = v44;
			break 'b9;
		}
	}
	'b12: {
		v51 = (v50 == 0u32);
		if v51 {
			v56 = v51;
			break 'b12;
		} else {
			v54 = (v50 > v41);
			v56 = v54;
			break 'b12;
		}
	}
	'b15: {
		if v56 {
			v61 = 4294967295u32;
			break 'b15;
		} else {
			v59 = v41.wrapping_sub(v50);
			v61 = v59;
			break 'b15;
		}
	}
	return v61;
}

