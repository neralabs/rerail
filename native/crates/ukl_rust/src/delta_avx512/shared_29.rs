//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67869a1d6133d8b3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: u32;
	let mut v145: u32;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v160: bool;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v172: u32;
	let mut v173: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v186: u64;
	let mut v187: u64;
	let mut v188: u32;
	let mut v370: u32;
	let mut v371: u64;
	let mut v373: u32;
	let mut v375: u32;
	let mut v376: u32;
	let mut v378: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v383: u32;
	let mut v384: u64;
	let mut v386: u64;
	let mut v388: u32;
	let mut v389: bool;
	let mut v393: u32;
	let mut v394: bool;
	let mut v397: bool;
	let mut v199: u64;
	let mut v200: u32;
	let mut v398: R<1>;
	let mut v399: R<1>;
	let mut v401: u32;
	let mut v209: R<1>;
	let mut v210: u32;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v214: u32;
	let mut v216: u32;
	let mut v222: u32;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v239: bool;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: bool;
	let mut v294: u32;
	let mut v253: u32;
	let mut v255: u32;
	let mut v259: u32;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v315: R<1>;
	let mut v264: u32;
	let mut v267: u32;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: bool;
	let mut v269: u32;
	let mut v272: u64;
	let mut v273: u32;
	let mut v320: u64;
	let mut v321: u32;
	let mut v276: R<1>;
	let mut v279: R<1>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v339: u64;
	let mut v336: R<1>;
	let mut v346: R<1>;
	let mut v349: R<1>;
	let mut v282: R<1>;
	let mut v285: R<1>;
	let mut v337: bool;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v353: u32;
	let mut v358: R<1>;
	let mut v359: u64;
	let mut v364: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(16u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v19, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v19, v121);
		v123 = bic_r(v19, v122);
		v124 = any(&v123);
		if v124 {
			v136 = cne_r(v104, splat(0u32 as u32));
			v137 = and_r(v123, v136);
			v138 = orr_r(v122, v137);
			v139 = bic_r(v123, v138);
			v140 = any(&v139);
			if v140 {
				'b21: {
					'b20: {
						'b15: {
							v144 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v145 = (((v93 as u64)) as *const u32).read_unaligned();
							if ((v145 == 4u32)) {
								break 'b15;
							} else {
								if ((v145 == 3u32)) {
									break 'b15;
								} else {
									break 'b20;
								}
							}
						}
						v153 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v154 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v153);
						v156 = (((v154.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v160 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v101, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v156)) as u64)));
						if ((!v160)) {
							break 'b21;
						} else {
							if v140 {
								v172 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v173 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v172);
								(((v173.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v145 == 3u32)) {
									break 'b21;
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
					}
					if v140 {
						v182 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v183 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v182);
						v185 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v186 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v139, v76, v185);
						v187 = v186.wrapping_add(352u64);
						v188 = (((v187 as u64)) as *const u32).read_unaligned();
						if ((v188 == 0u32)) {
							break 'b21;
						} else {
							v193 = v186.wrapping_add(356u64);
							v194 = (((v193 as u64)) as *const u32).read_unaligned();
							if ((v194 != 0u32)) {
								break 'b21;
							} else {
								if v140 {
									v199 = v186.wrapping_add(324u64);
									v200 = (((v199 as u64)) as *const u32).read_unaligned();
									if ((v200 != 0u32)) {
										(((v193 as u64)) as *mut u32).write_unaligned(1u32);
										break 'b21;
									} else {
										if v140 {
											'b48: {
												if v140 {
													(v209, v210, v211, v212) = (v139, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l47: loop {
														'b53: {
															v214 = v144.wrapping_mul(8u32).wrapping_add(v210);
															v216 = (((base_on(&v209, (v183.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v222 = (((base_on(&v209, (v183.wrapping_add(((v216.wrapping_add(128u32.wrapping_mul(v214)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((!((v222 != 0u32)))) {
																(v233, v234) = (v211, v212);
																break 'b53;
															} else {
																v239 = any(&v209);
																if v239 {
																	'b68: {
																		v245 = (((v90.wrapping_add((((2u32.wrapping_add(v210) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v246 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v209, v76, v245);
																		v248 = (((v246.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																		v249 = (v248 == 810440018u32);
																		if v249 {
																			v253 = (((v246.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v255 = (((v246.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v253 < v255)) {
																				v259 = v253;
																				break 'b68;
																			} else {
																				v259 = v255;
																				break 'b68;
																			}
																		} else {
																			v259 = 0u32;
																			break 'b68;
																		}
																	}
																	'b76: {
																		if v249 {
																			v264 = (((v246.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																			v267 = v264;
																			break 'b76;
																		} else {
																			v267 = 0u32;
																			break 'b76;
																		}
																	}
																	'b83: {
																		v269 = 384u32.wrapping_add(8u32.wrapping_mul(v210));
																		v272 = v186.wrapping_add(((v269.wrapping_add(4u32) as u64)));
																		v273 = (((v272 as u64)) as *const u32).read_unaligned();
																		if ((v267 > 0u32)) {
																			v276 = bsl_r(v209, splat(if true { u32::MAX } else { 0 }), v211);
																			v279 = v276;
																			break 'b83;
																		} else {
																			v279 = v211;
																			break 'b83;
																		}
																	}
																	'b92: {
																		if ((v259 > v273)) {
																			v282 = bsl_r(v209, splat(if true { u32::MAX } else { 0 }), v212);
																			v285 = v282;
																			break 'b92;
																		} else {
																			v285 = v212;
																			break 'b92;
																		}
																	}
																	if ((v145 == 2u32)) {
																		(((v186.wrapping_add(((v269 as u64))) as u64)) as *mut u32).write_unaligned(v273);
																		(((v272 as u64)) as *mut u32).write_unaligned(v259);
																		(v233, v234) = (v279, v285);
																		break 'b53;
																	} else {
																		(v233, v234) = (v279, v285);
																		break 'b53;
																	}
																} else {
																	(v233, v234) = (v211, v212);
																	break 'b53;
																}
															}
														}
														v235 = bic_r(v209, v138);
														v236 = any(&v235);
														if v236 {
															v294 = v210.wrapping_add(1u32);
															if v236 {
																if ((v294 < 8u32)) {
																	(v209, v210, v211, v212) = (v235, v294, v233, v234);
																	continue 'l47;
																} else {
																	(v226, v227) = (v233, v234);
																	break 'b48;
																}
															} else {
																(v226, v227) = (v233, v234);
																break 'b48;
															}
														} else {
															(v226, v227) = (v233, v234);
															break 'b48;
														}
													}
												} else {
													(v226, v227) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b48;
												}
											}
											v228 = bic_r(v139, v138);
											v229 = any(&v228);
											if v229 {
												if ((v145 == 2u32)) {
													break 'b21;
												} else {
													if v229 {
														'b75: {
															v307 = v226;
															v308 = and_r(v228, v307);
															v309 = any(&v308);
															if v309 {
																(((v193 as u64)) as *mut u32).write_unaligned(2u32);
																v315 = v308;
																break 'b75;
															} else {
																v315 = v50;
																break 'b75;
															}
														}
														v316 = bic_r(v228, v315);
														v317 = bic_r(v316, v138);
														v318 = any(&v317);
														if v318 {
															'b90: {
																v320 = v186.wrapping_add(364u64);
																v321 = (((v320 as u64)) as *const u32).read_unaligned();
																if ((v321 == 1u32)) {
																	v325 = v186.wrapping_add(372u64);
																	v326 = (((v325 as u64)) as *const u32).read_unaligned();
																	(((v325 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v326 != 0u32)) {
																		v339 = v186.wrapping_add(368u64);
																		(((v339 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v326));
																		v336 = v317;
																		break 'b90;
																	} else {
																		(((v320 as u64)) as *mut u32).write_unaligned(2u32);
																		v336 = v317;
																		break 'b90;
																	}
																} else {
																	'b91: {
																		(((v320 as u64)) as *mut u32).write_unaligned(0u32);
																		v332 = ceq_r(v227, R([vdupq_n_u32(0); 1]));
																		v333 = and_r(v317, v332);
																		v334 = any(&v333);
																		if v334 {
																			(((v193 as u64)) as *mut u32).write_unaligned(1u32);
																			v346 = orr_r(v315, v333);
																			v349 = v346;
																			break 'b91;
																		} else {
																			v349 = v315;
																			break 'b91;
																		}
																	}
																	v350 = bic_r(v317, v349);
																	v351 = bic_r(v350, v138);
																	v336 = v351;
																	break 'b90;
																}
															}
															v337 = any(&v336);
															if v337 {
																v353 = (((v187 as u64)) as *const u32).read_unaligned();
																if ((v353 >= 1024u32)) {
																	(((v193 as u64)) as *mut u32).write_unaligned(1u32);
																	{ let a = [(v199 as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); let b = bits(&v336); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v359 = v101.wrapping_add(360u64);
																	(((v359 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																	break 'b21;
																} else {
																	if v337 {
																		v364 = (((v187 as u64)) as *const u32).read_unaligned();
																		(((v187 as u64)) as *mut u32).write_unaligned(v364.wrapping_add(1u32));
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
				v149 = bic_r(v139, v138);
				v150 = any(&v149);
				if v150 {
					v370 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v371 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v149, v76, v370);
					v373 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v375 = 320u32.wrapping_add(4u32.wrapping_mul(v373));
					v376 = v375.wrapping_add(4u32);
					v378 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					if ((v376 <= v378)) {
						'b40: {
							v383 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v384 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v149, v76, v383);
							v386 = v384.wrapping_add(((v375 as u64)));
							v388 = (((v371.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v389 = (v388 != 0u32);
							if v389 {
								v393 = (((v371.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v394 = (v393 == 0u32);
								v397 = v394;
								break 'b40;
							} else {
								v397 = v389;
								break 'b40;
							}
						}
						v398 = splat(if v397 { u32::MAX } else { 0 });
						v399 = bic_r(v149, v398);
						v401 = (words1(bsl_r(v399, splat(0u32 as u32), splat(1u32 as u32)))[first(&v149) & 15] as u32);
						(((v386 as u64)) as *mut u32).write_unaligned(v401);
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

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i67c9e58c44ecfbae(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `clif_f16_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6823a1b66e6a9542(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u32;
	let mut v29: R<1>;
	let mut v30: R<1>;
	v0 = k;
	v9 = i238243f21d5cf1e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v13 = a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)));
	v14 = (((v13 as u64)) as *const u32).read_unaligned();
	v16 = clt_r(v9, splat(v14 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(v14 as u32), v9);
	v19 = i238243f21d5cf1e6(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, a0, a1, a2, a3);
	v20 = i6ec97c1c724de101(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a1, a2, 2u32, a3);
	v22 = add_r(v19, (lo::<1, 2>(v20)));
	v24 = clt_r(v22, v18);
	v25 = bic_r(v0, v24);
	v26 = bsl_r(v25, v22, v18);
	v27 = (((v13 as u64)) as *const u32).read_unaligned();
	v29 = clt_r(v26, splat(v27 as u32));
	v30 = bic_r(v0, v29);
	return bsl_r(v30, splat(v27 as u32), v26);
}

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i684decf98c6cd659(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v4: R<1>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v177: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v175: R<1>;
	v4 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = lda_u64(a2, v55);
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = lda_u64(a2, v67);
									v72 = fla((cx.fp as u64).wrapping_add(10240), 4);
									v73 = i04e1a1e04c097631(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v67, a0, a1, splat(v29 as u32), v71, v72);
									v74 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10240)) as *const u32).add(16 * r))));
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = lda_u64(a2, v77);
										v90 = i2c87ab78f3810da9(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									'b22: {
										v103 = fla((cx.fp as u64).wrapping_add(10496), 48);
										v104 = lda_u64(a2, v100);
										v105 = fla((cx.fp as u64).wrapping_add(12032), 48);
										v106 = (l64(a0)[first(&v100) & 15] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 15] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											i8467c1eda0fef0c1(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((cx.fp as u64).wrapping_add(28672), 48);
											cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										} else {
											ib4f8f38f5736f755(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v100, v106, v110, v29, v104);
											v123 = fla((cx.fp as u64).wrapping_add(28672), 48);
											cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										}
									}
									cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(12032), &v100, 48);
									v128 = ld_u64(((cx.fp as u64).wrapping_add(12032).wrapping_add(8u64)) as *const u8, iota(0), 48);
									v130 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(44u64)) as *const u8, iota(0), 48);
									v131 = bsl_w(v100, v128, v31);
									v132 = bsl_r(v100, v130, v32);
									v134 = ceq_r(v132, splat(0u32 as u32));
									v135 = and_r(v100, v134);
									v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v33);
									v137 = orr_r(v30, v135);
									v138 = bic_r(v100, v98);
									v139 = bic_r(v138, v137);
									v140 = any(&v139);
									if v140 {
										'b27: {
											v142 = lda_u64(a3, v139);
											v143 = lda_u64(a4, v139);
											v144 = i9bc839877853a1f6(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v139, v103, v142, v143);
											sta_u64(a3, v139, v144);
											v146 = lda_u64(a4, v139);
											v147 = ge64(splat64(4294967295u64 as u64), v146);
											v150 = and_r(v147, ge64(splat64(4294967295u64 as u64), v131));
											v151 = and_r(v139, v150);
											v153 = shr64(mul64(v146, v131), (16u64 as u32) % 64);
											v154 = bic_r(v139, v98);
											v155 = bic_r(v154, v151);
											v156 = any(&v155);
											if v156 {
												v160 = ge64(v146, v131);
												v161 = bic_r(v155, v160);
												v162 = bsl_w(v161, v131, v146);
												v163 = bsl_w(v161, v146, v131);
												v165 = ifc6067230678ab99(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										sta_u64(a4, v139, v169);
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = lda_u64(a2, v139);
										sta_u64(a2, v139, orr_r(v172, splat64(v171 as u64)));
										v175 = bsl_r(v139, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v175);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v177 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v177, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `consolidate_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68961e1968eda8e5(cx: Cx) {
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
	i8ba4fa9521525b26(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68b3ddff28543154(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `merge_segments_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68d7df11abd44cf7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<2>;
	let mut v70: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<1>;
	let mut v124: R<1>;
	let mut v120: u32;
	let mut v122: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v126: R<1>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<1>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: u64;
	let mut v151: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: R<2>;
	let mut v163: u64;
	let mut v166: u32;
	let mut v167: u64;
	let mut v170: u32;
	let mut v171: R<1>;
	let mut v173: u32;
	let mut v176: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7680);
	v54 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = cne_r(a27, splat(0u32 as u32));
	v61 = and_r(v7, v60);
	v62 = bic_r(v7, v61);
	v63 = any(&v62);
	if v63 {
		'b7: {
			if ((v46 == 0u32)) {
				v68 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v62, 176);
				v70 = (l64(v68)[first(&v62) & 15] as u64);
				v71 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v62, v70);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v63 {
				if ((0u32 < v48)) {
					(v84, v85) = (0u32, splat(v45 as u32));
					'l13: loop {
						'b18: {
							v91 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v62, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v62, ceq_r(v124, R([vdupq_n_u32(0); 1])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v62, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v62, v114);
							if v116 {
								v142 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v53 as u64); 16], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(34816), 216);
								v149 = (l64(v146)[first(&v115) & 15] as u64);
								ie5aef0c15d16c696(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v142, v145, false);
								v151 = (cx.fp as u64).wrapping_add(66560);
								cpy(at((cx.fp as u64).wrapping_add(34816), iota(0), 216), [(v151 as u64); 16], &v115, 216);
								v154 = ld_u32(((cx.fp as u64).wrapping_add(34816).wrapping_add(212u64)) as *const u8, iota(0), 216);
								v155 = bsl_r(v115, v154, v85);
								v156 = fla((cx.fp as u64).wrapping_add(41728), 64);
								v157 = v142.wrapping_add(4u64);
								v158 = (((v157 as u64)) as *const u32).read_unaligned();
								v159 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v158);
								v160 = (words1(v155)[first(&v115) & 15] as u32);
								v161 = fla((cx.fp as u64).wrapping_add(43776), 64);
								idef47040e179673a(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v159, v160);
								v163 = (cx.fp as u64).wrapping_add(49664);
								cpy(at((cx.fp as u64).wrapping_add(43776), iota(0), 64), [(v163 as u64); 16], &v115, 64);
								cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(43776), &v115, 64);
								v166 = (((v157 as u64)) as *const u32).read_unaligned();
								v167 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v115, v149, v166);
								(v170, v171) = (v160, v155);
								break 'b25;
							} else {
								(v170, v171) = (v45, v85);
								break 'b25;
							}
						}
						v173 = (words1(bsl_r(v137, splat(0u32 as u32), splat(v170 as u32)))[first(&v62) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, v92, a3, v173);
						if v63 {
							v176 = v84.wrapping_add(1u32);
							if v63 {
								if ((v176 < v48)) {
									(v84, v85) = (v176, v171);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v62, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_clear_form`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i68ebad3b52885412(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<1>, a5: u32) {
	let mut v1: R<1>;
	let mut v23: u8;
	let mut v24: u32;
	let mut v27: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v44: u64;
	let mut v58: bool;
	let mut v51: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v73: R<1>;
	'b3: {
		v1 = k;
		if ((a3.wrapping_sub(a2) >= 2u32)) {
			v23 = (((a1.wrapping_add(((a2.wrapping_add(1u32) as u64))) as u64)) as *const u8).read_unaligned();
			v24 = (v23 as u32);
			v27 = v24;
			break 'b3;
		} else {
			v27 = 4294967295u32;
			break 'b3;
		}
	}
	'b7: {
		if ((v27 == 1u32)) {
			(v34, v35) = (v1, a4);
			'l6: loop {
				v36 = any(&v34);
				if v36 {
					v39 = clt_r(v35, splat(4096u32 as u32));
					v40 = and_r(v34, v39);
					v41 = any(&v40);
					if v41 {
						v44 = a0.wrapping_add(2384u64);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v35, v40); for r in 0..1 { scatter_u32((0u64.wrapping_add((v44 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						if v41 {
							v51 = add_r(v35, splat(a5 as u32));
							(v34, v35) = (v40, v51);
							continue 'l6;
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
	}
	if ((v27 == 3u32)) {
		(v56, v57) = (v1, a4);
		'l14: loop {
			v58 = any(&v56);
			if v58 {
				v61 = clt_r(v57, splat(8192u32 as u32));
				v62 = and_r(v56, v61);
				v63 = any(&v62);
				if v63 {
					v66 = a0.wrapping_add(51536u64);
					{ let (v, ix, km): (R<1>, R<1>, R<1>) = (splat(0u32 as u32), v57, v62); for r in 0..1 { scatter_u32((0u64.wrapping_add((v66 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					if v63 {
						v73 = add_r(v57, splat(a5 as u32));
						(v56, v57) = (v62, v73);
						continue 'l14;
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

/// `wv_find`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i693453a340f1d875(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> u32 {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v32: u32;
	let mut v42: R<1>;
	let mut v43: u32;
	let mut v39: u32;
	let mut v44: R<1>;
	let mut v49: R<1>;
	let mut v54: R<1>;
	let mut v55: u32;
	let mut v56: u32;
	let mut v52: bool;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v63: u32;
	let mut v65: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = i7ed1ef4eeeed0299(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = (v25 & v24);
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32) = (v26, v17, 0u32, v21);
			'l3: loop {
				'b7: {
					v39 = (((a7.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v29).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v39 == 0u32)) {
						v49 = orr_r(v30, v1);
						(v54, v55, v56) = (v49, v29, 4294967295u32);
						break 'b7;
					} else {
						v52 = i6bccdacec31e7a70(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, v39.wrapping_sub(1u32), a11, a12);
						if v52 {
							v60 = orr_r(v30, v1);
							(v54, v55, v56) = (v60, v29, v29);
							break 'b7;
						} else {
							v63 = (v29.wrapping_add(1u32) & v24);
							(v54, v55, v56) = (v30, v63, v32);
							break 'b7;
						}
					}
				}
				v57 = bic_r(v1, v54);
				v58 = any(&v57);
				if v58 {
					v65 = v31.wrapping_add(1u32);
					if v58 {
						if ((v65 <= v24)) {
							(v29, v30, v31, v32) = (v55, v54, v65, v56);
							continue 'l3;
						} else {
							(v42, v43) = (v54, v56);
							break 'b4;
						}
					} else {
						(v42, v43) = (v54, v56);
						break 'b4;
					}
				} else {
					(v42, v43) = (v54, v56);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v17, v21);
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return (if any(&v44) { 4294967295u32 } else { v43 });
}

/// `merge_encplan_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69411a0fb6921a39(cx: Cx) {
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
	i7d3c806712d176a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69873713621c946e(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	'b3: {
		v0 = k;
		v12 = a0.wrapping_add(24u64);
		v13 = (((v12 as u64)) as *const u64).read_unaligned();
		v14 = a0.wrapping_add(8u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = a0.wrapping_add(40u64);
		v17 = (((v14 as u64)) as *const u64).read_unaligned();
		v18 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, v15, v16, v17, a1);
		v20 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v18));
		v23 = ld_u32((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v20), 1);
		v26 = ceq_r(cne_r(and_r(v23, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v27 = v26;
		v28 = and_r(v0, v27);
		v29 = any(&v28);
		if v29 {
			v31 = (((v12 as u64)) as *const u64).read_unaligned();
			v32 = (((v14 as u64)) as *const u64).read_unaligned();
			v33 = (((v14 as u64)) as *const u64).read_unaligned();
			v34 = i8f848d48a6da98c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v28, v32, v16, v33, a1);
			v36 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v34));
			v39 = ld_u32((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v28, v36), 1);
			v42 = bsl_r(v28, clt_r(and_r(v39, splat(65535u32 as u32)), splat(51u32 as u32)), v26);
			v45 = v42;
			break 'b3;
		} else {
			v45 = v26;
			break 'b3;
		}
	}
	return v45;
}

/// `wave_join_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i69baec95078a7f21(cx: Cx) {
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
	if8e0d15550f95c55(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a053a667bfa0966(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: i32;
	let mut v14: u32;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	'b5: {
		v3 = k;
		v13 = 0i32;
		v14 = 0u32;
		v16 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v17 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v19 = ceq_r(v17, R([vdupq_n_u32(0); 1]));
		v20 = and_r(v3, v19);
		v21 = bic_r(v3, v20);
		v22 = any(&v21);
		if v22 {
			'b6: {
				if ((v16 == 4294967295u32)) {
					v32 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v30 = i80860005638c8526(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v21, a3, a4, v16);
					v32 = v30;
					break 'b6;
				}
			}
			(v34, v35, v36, v37, v38) = (v21, splat(a1 as u32), splat(v14 as u32), splat(if false { u32::MAX } else { 0 }), v20);
			'l7: loop {
				'b12: {
					v39 = any(&v34);
					if v39 {
						v45 = cne_r(v35, splat(a2 as u32));
						v46 = and_r(v34, v45);
						v47 = any(&v46);
						if v47 {
							'b15: {
								v50 = fla((cx.fp as u64).wrapping_add(9472), 80);
								v51 = fla((cx.fp as u64).wrapping_add(12032), 80);
								i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v46, a0, v35);
								v53 = fla((cx.fp as u64).wrapping_add(24064), 80);
								cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v46, 80);
								cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v46, 80);
								v57 = ld_u32(((cx.fp as u64).wrapping_add(12032).wrapping_add(52u64)) as *const u8, iota(0), 80);
								v58 = bsl_r(v46, v57, v36);
								v59 = fla((cx.fp as u64).wrapping_add(15360), 80);
								cpyb((cx.fp as u64).wrapping_add(15360), (cx.fp as u64).wrapping_add(9472), &v46, 80);
								v61 = fla((cx.fp as u64).wrapping_add(15424), 80);
								v62 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(15424)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
								v63 = v62;
								v64 = and_r(v46, v63);
								v65 = bic_r(v46, v63);
								v66 = any(&v64);
								if v66 {
									v69 = i5596223dbb4b2f30(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v64, v59, splat64(a3 as u64), a4);
									v71 = and_r(R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v69.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), splat(1));
									v74 = v71;
									break 'b15;
								} else {
									v74 = splat(v13 as u32);
									break 'b15;
								}
							}
							'b18: {
								v75 = any(&v65);
								if v75 {
									v77 = i8499cdad2a733b00(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v65, v59, v32, a4);
									v79 = bsl_r(v65, and_r(v77, splat(1)), v74);
									v82 = v79;
									break 'b18;
								} else {
									v82 = v74;
									break 'b18;
								}
							}
							v84 = cne_r(v82, R([vdupq_n_u32(0); 1]));
							v85 = and_r(v46, v84);
							v86 = bsl_r(v85, splat(if false { u32::MAX } else { 0 }), v37);
							v87 = orr_r(v38, v85);
							v88 = bic_r(v46, v87);
							v89 = bsl_r(v88, v58, v35);
							(v34, v35, v36, v37, v38) = (v88, v89, v58, v86, v87);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v41 = bic_r(v21, v38);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), v37);
				v27 = v42;
				break 'b5;
			}
		} else {
			v27 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v27;
}

/// `phase_encwords`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a610b04acacb6ba(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) {
	let mut v2: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v97: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: u64;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v127: R<2>;
	let mut v128: u64;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v159: R<2>;
	let mut v163: R<2>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v142: R<2>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v153: R<2>;
	let mut v155: R<2>;
	v2 = k;
	v21 = add64(a0, splat64(248u64 as u64));
	v22 = lda_u64(v21, v2);
	v23 = add64(a0, splat64(308u64 as u64));
	v24 = lda_u32(v23, v2);
	v27 = lda_u32(add64(v22, cat_w(v24, R([vdupq_n_u32(0); 1]))), v2);
	(v29, v30, v31) = (v2, v27, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v32 = any(&v29);
			if v32 {
				v91 = cgt_r(sub_r(v30, v31), splat(1u32 as u32));
				v92 = and_r(v29, v91);
				v93 = any(&v92);
				if v93 {
					v97 = R(core::array::from_fn(|r| vshlq_u32(add_r(v31, v30).0[r], vdupq_n_s32(-1))));
					v98 = lda_u64(v21, v92);
					v99 = lda_u32(v23, v92);
					v100 = add_r(v99, splat(64u32 as u32));
					v106 = lda_u32(add64(v98, cat_w(add_r(add_r(v100, mul_r(v97, splat(32u32 as u32))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v92);
					v108 = cle_r(v106, a2);
					v109 = and_r(v92, v108);
					v110 = bic_r(v92, v108);
					v111 = bsl_r(v109, v97, v31);
					v112 = bsl_r(v110, v97, v30);
					(v29, v30, v31) = (v92, v112, v111);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v34 = lda_u32(v23, v2);
			v35 = add_r(v34, splat(64u32 as u32));
			v37 = add_r(v35, mul_r(v31, splat(32u32 as u32)));
			v38 = lda_u64(v21, v2);
			v41 = lda_u32(add64(v38, cat_w(v37, R([vdupq_n_u32(0); 1]))), v2);
			v42 = lda_u64(v21, v2);
			v46 = lda_u32(add64(v42, cat_w(add_r(v37, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v47 = lda_u64(v21, v2);
			v51 = lda_u32(add64(v47, cat_w(add_r(v37, splat(16u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v52 = lda_u64(v21, v2);
			v56 = lda_u32(add64(v52, cat_w(add_r(v37, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v57 = lda_u64(v21, v2);
			v61 = lda_u32(add64(v57, cat_w(add_r(v37, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v62 = lda_u64(v21, v2);
			v66 = lda_u32(add64(v62, cat_w(add_r(v37, splat(28u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v67 = lda_u64(v21, v2);
			v71 = lda_u32(add64(v67, cat_w(add_r(v37, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v2);
			v72 = sub_r(a2, v71);
			v73 = fla((cx.fp as u64).wrapping_add(14592), 32);
			v75 = ceq_r(v51, splat(1u32 as u32));
			v76 = bic_r(v2, v75);
			v77 = bsl_r(v76, v56, splat(0u32 as u32));
			v79 = ceq_r(v51, splat(2u32 as u32));
			v80 = bic_r(v2, v79);
			v81 = bsl_r(v80, v61, splat(0u32 as u32));
			v82 = fla((cx.fp as u64).wrapping_add(15616), 32);
			v83 = (l64(v21)[first(&v2) & 15] as u64);
			v85 = eq64(v21, splat64(v83 as u64));
			v86 = bic_r(v2, v85);
			v87 = any(&v86);
			if v87 {
				i3218fb40e1b0df12(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v21, v77, v81, v66);
				v116 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			} else {
				i21473683f88fe1eb(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, v83, v77, v81, v66);
				v120 = fla((cx.fp as u64).wrapping_add(23552), 32);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(23552), &v2, 32);
				break 'b9;
			}
		}
		'b14: {
			cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(15616), &v2, 32);
			v124 = and_r(v2, v75);
			v125 = any(&v124);
			if v125 {
				'b15: {
					v127 = fla((cx.fp as u64).wrapping_add(16640), 32);
					v128 = (l64(v21)[first(&v124) & 15] as u64);
					v130 = eq64(v21, splat64(v128 as u64));
					v131 = bic_r(v124, v130);
					v132 = any(&v131);
					if v132 {
						i85ab33a4522ca0b9(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v21, v56, v61);
						v159 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					} else {
						id254b4cdb2b9054c(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v124, v128, v56, v61);
						v163 = fla((cx.fp as u64).wrapping_add(23552), 32);
						cpyb((cx.fp as u64).wrapping_add(16640), (cx.fp as u64).wrapping_add(23552), &v124, 32);
						break 'b15;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14592), (cx.fp as u64).wrapping_add(16640), &v124, 32);
				break 'b14;
			} else {
				break 'b14;
			}
		}
		v136 = ceq_r(v46, splat(0u32 as u32));
		v137 = bic_r(v2, v136);
		v139 = add_r(v41, bsl_r(v137, splat(56u32 as u32), splat(48u32 as u32)));
		v142 = cat_w(and_r(v139, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
		v145 = lda_u32(add64(a1, cat_w(v139, R([vdupq_n_u32(0); 1]))), v2);
		v149 = lo::<1, 2>(add64(v142, mul64(sx64(v145), splat64((8i64 as i64) as u64))));
		v153 = add64(a1, cat_w(add_r(v149, mul_r(splat(8u32 as u32), v72)), R([vdupq_n_u32(0); 1])));
		v155 = i8e4f970eb4b26d57(Cx { fp: cx.fp.wrapping_add(18432), ..cx }, v2, a0, a1, v41, v73, v46, bsl_r(v80, splat(0u32 as u32), v61), v72);
		sta_u64(v153, v2, v155);
		return ;
	}
}

/// `desc_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a63324b6036d8cc(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<1>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v22: R<2>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 1])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

/// `merge_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a78c337bd4ed60f(cx: Cx) {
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
	i4535d138be21c89c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6a86a97d96b48a31(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v39: u64;
	let mut v37: u64;
	'b3: {
		v4 = k;
		v20 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v22 = (v20.wrapping_shr(12u32 as u32) & 15u32);
		v24 = ic95df2d0dbd20655(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v4, a0, a1, a2, 4u32, a3.wrapping_shr(7u32 as u32));
		v29 = ibb5883fa488f4ad4(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v4, a0, v24, (((a3 & 1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32))).wrapping_mul(v22)), 8u32);
		if ((v22 >= 8u32)) {
			v32 = (!0u64);
			v39 = v32;
			break 'b3;
		} else {
			v37 = 1u64.wrapping_shl(((v22.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v39 = v37;
			break 'b3;
		}
	}
	return ((v29 & v39));
}

/// `consolidate_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6ae358d8e4d78711(cx: Cx) {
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
	i6d414773e7fe412d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `semi_flipped`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b6218236ca4bc53(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: bool, a4: R<1>, a5: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: R<1>;
	let mut v16: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v23: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	'b3: {
		v1 = k;
		if a3 {
			v12 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v16 = v12;
			break 'b3;
		} else {
			v14 = lda_u32(a1, v1);
			v16 = v14;
			break 'b3;
		}
	}
	'b6: {
		if a3 {
			v18 = lda_u32(a1, v1);
			v23 = v18;
			break 'b6;
		} else {
			v21 = lda_u32(add64(a1, splat64(4u64 as u64)), v1);
			v23 = v21;
			break 'b6;
		}
	}
	'b9: {
		v24 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, a0, v16, a4);
		v25 = ceq_r(v24, R([vdupq_n_u32(0); 1]));
		v26 = v25;
		v27 = bic_r(v1, v26);
		v28 = any(&v27);
		if v28 {
			v30 = i0d79113a791c869e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v27, a0, v23, a4);
			v31 = bsl_r(v27, v30, v25);
			v34 = v31;
			break 'b9;
		} else {
			v34 = v25;
			break 'b9;
		}
	}
	'b14: {
		v35 = v34;
		v36 = and_r(v1, v35);
		v37 = bic_r(v1, v36);
		v38 = any(&v37);
		if v38 {
			'b15: {
				v40 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v37, a0, v16, a4, splat(a2 as u32));
				sta_u64(a5, v37, v40);
				v42 = lda_u64(a5, v37);
				v43 = (words1(v23)[first(&v37) & 15] as u32);
				v44 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v37, a0, v43, a2, v42);
				v46 = ceq_r(cne_r(v44, splat(4294967295u32 as u32)), R([vdupq_n_u32(0); 1]));
				v47 = v46;
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v54 = lda_u64(a5, v48);
					v55 = (words1(v16)[first(&v48) & 15] as u32);
					v56 = i76a222cd9d40d4e7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v48, a0, v55, a2, v54);
					v58 = bsl_r(v48, ceq_r(v56, a4), v46);
					v61 = v58;
					break 'b15;
				} else {
					v61 = v46;
					break 'b15;
				}
			}
			v62 = bsl_r(v37, v61, splat(if false { u32::MAX } else { 0 }));
			v52 = v62;
			break 'b14;
		} else {
			v52 = splat(if false { u32::MAX } else { 0 });
			break 'b14;
		}
	}
	return v52;
}

/// `layer_entry`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6b94e8ae66fa8f3c(cx: Cx, k: R<1>, a0: R<2>, a1: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v18: i64;
	let mut v20: R<1>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v33: R<2>;
	let mut v31: u64;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 15] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v14 = lda_u64(a0, v3);
			v15 = lda_u64(a0, v3);
			v18 = (((112u32 & ((!7u32)))) as i64);
			v20 = lda_u32(add64(v15, splat64(112u64 as u64)), v3);
			v26 = add64(v14, cat_w((lo::<1, 2>(add64(splat64(v18 as u64), mul64(sx64(v20), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v29 = add64(v26, splat64(((a1.wrapping_mul(120u32) as u64)) as u64));
			v33 = v29;
			break 'b3;
		} else {
			v31 = i78833929ffe65c23(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v8, a1);
			v33 = splat64(v31 as u64);
			break 'b3;
		}
	}
	return v33;
}

/// `clif_rows_put`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bad62e78096314f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v6: R<1>;
	let mut v24: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v87: R<1>;
	let mut v69: bool;
	let mut v88: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v95: bool;
	let mut v102: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v100: R<1>;
	let mut v123: bool;
	let mut v128: R<1>;
	'b5: {
		v6 = k;
		v24 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v28 = lda_u32(add64(a0, cat_w(add_r(a1, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(clt_r(a2, v24), splat(1));
		v37 = cne_r(and_r(and_r(v30, and_r(clt_r(splat(a3 as u32), v28), splat(1))), splat(0xff)), splat((0i64 as i32) as u32));
		v38 = and_r(v6, v37);
		v39 = bic_r(v6, v37);
		v40 = any(&v38);
		if v40 {
			'b8: {
				v42 = i50312ab2a2dc3cbf(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v38, a0, a1, a2, a3);
				v43 = bsl_r(v38, v42, splat(0u32 as u32));
				v44 = add_r(a1, splat(24u32 as u32));
				v47 = lda_u32(add64(a0, cat_w(v44, R([vdupq_n_u32(0); 1]))), v38);
				v49 = v47;
				v51 = and_r(v44, splat(((18446744073709551608u64 as u32)) as u32));
				v53 = add_r(v51, mul_r(v49, splat(8u32 as u32)));
				v58 = lda_u32(add64(a0, cat_w(add_r(v53, splat(a3.wrapping_mul(776u32) as u32)), R([vdupq_n_u32(0); 1]))), v38);
				v62 = cne_r(and_r(ceq_r(v58, splat(4u32 as u32)), splat(1)), splat((0i64 as i32) as u32));
				v63 = and_r(v38, v62);
				v64 = bic_r(v38, v62);
				v65 = any(&v63);
				if v65 {
					'b11: {
						v71 = lo::<1, 2>(a4);
						v72 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v73 = cat_w(v71, R([vdupq_n_u32(0); 1]));
						v81 = bsl_r(v63, ceq_r(and_r((lo::<1, 2>(and_r(add64(a0, v72), splat64(7u64 as u64)))), splat(3u32 as u32)), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v82 = and_r(v63, v81);
						v83 = bic_r(v63, v81);
						v84 = any(&v82);
						if v84 {
							sta_u32(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v82, v71);
							break 'b11;
						} else {
							break 'b11;
						}
					}
					'b20: {
						v95 = any(&v83);
						if v95 {
							i8f8beb2ab7314fc6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v83, a0, v72, v73, 32u32);
							break 'b20;
						} else {
							break 'b20;
						}
					}
					v100 = bsl_r(v63, splat(1u32 as u32), splat(0u32 as u32));
					v87 = v100;
					break 'b8;
				} else {
					v87 = splat(0u32 as u32);
					break 'b8;
				}
			}
			'b19: {
				v88 = any(&v64);
				if v88 {
					'b21: {
						v102 = cat_w(v43, R([vdupq_n_u32(0); 1]));
						v109 = bsl_r(v64, ceq_r((lo::<1, 2>(and_r(add64(a0, v102), splat64(7u64 as u64)))), splat(0u32 as u32)), splat(if true { u32::MAX } else { 0 }));
						v110 = and_r(v64, v109);
						v111 = bic_r(v64, v109);
						v112 = any(&v110);
						if v112 {
							sta_u64(add64(a0, cat_w(v43, R([vdupq_n_u32(0); 1]))), v110, a4);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					'b24: {
						v123 = any(&v111);
						if v123 {
							i8f8beb2ab7314fc6(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v111, a0, v102, a4, 64u32);
							break 'b24;
						} else {
							break 'b24;
						}
					}
					v128 = bsl_r(v64, splat(1u32 as u32), v87);
					v115 = v128;
					break 'b19;
				} else {
					v115 = v87;
					break 'b19;
				}
			}
			v116 = bsl_r(v38, v115, splat(0u32 as u32));
			v68 = v116;
			break 'b5;
		} else {
			v68 = splat(0u32 as u32);
			break 'b5;
		}
	}
	'b14: {
		v69 = any(&v39);
		if v69 {
			{ let a = l64(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v39); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
			v134 = bsl_r(v39, splat(0u32 as u32), v68);
			v137 = v134;
			break 'b14;
		} else {
			v137 = v68;
			break 'b14;
		}
	}
	return v137;
}

/// `wv_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bccdacec31e7a70(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32, a10: u32, a11: u32, a12: u32) -> bool {
	let mut v1: R<1>;
	let mut v21: u32;
	let mut v28: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: bool;
	let mut v36: u32;
	let mut v40: u32;
	let mut v41: bool;
	let mut v44: bool;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: bool;
	let mut v61: bool;
	let mut v51: u32;
	let mut v57: bool;
	let mut v52: i64;
	let mut v53: i64;
	let mut v54: bool;
	let mut v55: bool;
	let mut v65: u32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v74: bool;
	'b3: {
		v1 = k;
		v21 = (((a6.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v21.wrapping_mul(a10).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = ie44c73a2d1fb6cbc(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, v28, a11);
		v30 = ica9360b2efac517e(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a1, a4, a6, a10, a11, a12);
		v31 = (v30 == a9);
		if v31 {
			v36 = (((a1.wrapping_add(((v29.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v40 = (((a1.wrapping_add(((a8.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v41 = (v36 == v40);
			v44 = v41;
			break 'b3;
		} else {
			v44 = v31;
			break 'b3;
		}
	}
	'b6: {
		v47 = a1.wrapping_add(((a8.wrapping_add(8u32) as u64)));
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		v49 = (0u32 < v48);
		if v49 {
			v61 = v44;
			break 'b6;
		} else {
			v61 = v49;
			break 'b6;
		}
	}
	'b10: {
		if v61 {
			v51 = 0u32;
			'l9: loop {
				v52 = ie20fd5146db86daf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a7, a8, v51);
				v53 = ie20fd5146db86daf(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v1, a0, a1, a2, a3, a4, a5, a6, a10, v29, v51);
				v54 = (v52 == v53);
				v55 = any(&v1);
				if v55 {
					v65 = v51.wrapping_add(1u32);
					if v55 {
						'b17: {
							v68 = (((v47 as u64)) as *const u32).read_unaligned();
							v69 = (v65 < v68);
							if v69 {
								v74 = v54;
								break 'b17;
							} else {
								v74 = v69;
								break 'b17;
							}
						}
						if v74 {
							v51 = v65;
							continue 'l9;
						} else {
							v57 = v54;
							break 'b10;
						}
					} else {
						v57 = v54;
						break 'b10;
					}
				} else {
					v57 = v54;
					break 'b10;
				}
			}
		} else {
			v57 = v44;
			break 'b10;
		}
	}
	return v57;
}

/// `kill_rank`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf015a889ba852f(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v21: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	v1 = k;
	v9 = and_r(a2, splat(((!63u32)) as u32));
	v10 = add_r(v9, splat(64u32 as u32));
	v12 = clt_r(v10, a1);
	v13 = bic_r(v1, v12);
	v14 = bsl_r(v13, a1, v10);
	(v16, v17, v18) = (v1, v9, v9);
	'l1: loop {
		'b6: {
			v19 = any(&v16);
			if v19 {
				v24 = clt_r(v17, v14);
				v25 = and_r(v16, v24);
				v26 = any(&v25);
				if v26 {
					'b9: {
						v29 = cne_r(v17, a2);
						v30 = v29;
						v31 = and_r(v25, v30);
						v32 = any(&v31);
						if v32 {
							v35 = i05d9677596ca2477(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v31, a0, v17, a2);
							v36 = bsl_r(v31, v35, v29);
							v39 = v36;
							break 'b9;
						} else {
							v39 = v29;
							break 'b9;
						}
					}
					v40 = v39;
					v41 = bic_r(v25, v40);
					v44 = bsl_r(v25, add_r(v18, bsl_r(v41, splat(0u32 as u32), splat(1u32 as u32))), v18);
					if v26 {
						v46 = add_r(v17, splat(1u32 as u32));
						(v16, v17, v18) = (v25, v46, v44);
						continue 'l1;
					} else {
						v21 = v44;
						break 'b6;
					}
				} else {
					v21 = v18;
					break 'b6;
				}
			} else {
				v21 = v18;
				break 'b6;
			}
		}
		return v21;
	}
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6bf9d7499bcf8061(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v26: bool;
	let mut v23: u64;
	let mut v31: u32;
	let mut v29: u32;
	let mut v32: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 <= ((v15 as u64)))) {
			v26 = true;
			break 'b3;
		} else {
			'b6: {
				v23 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
				if ((a2 > 4294967295u64)) {
					v31 = 4294967295u32;
					break 'b6;
				} else {
					v29 = (a2 as u32);
					v31 = v29;
					break 'b6;
				}
			}
			{ let b = bits(&v3); let xs = words1(splat(v31 as u32)); let mut t = 0u32; for j in 0..16 { if b >> j & 1 != 0 { let (r, x) = (t, xs[j]); t = r.max(x); } } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v23 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v26 = false;
			break 'b3;
		}
	}
	return v26;
}

/// `consolidate_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c1464cffa63561b(cx: Cx) {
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
	i9e6be3c21418a4bf(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_order`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c54d377ef7e36a2(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v6: R<1>;
	let mut v12: R<1>;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: i64;
	let mut v34: u32;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v48: i64;
	let mut v51: i32;
	let mut v61: i64;
	let mut v64: i32;
	let mut v68: u32;
	let mut v69: bool;
	let mut v72: u32;
	let mut v73: u32;
	let mut v93: i64;
	let mut v94: i64;
	let mut v95: bool;
	let mut v98: bool;
	let mut v75: u32;
	let mut v76: u32;
	let mut v80: u32;
	let mut v165: u32;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v83: u32;
	let mut v87: u32;
	let mut v174: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v88: bool;
	let mut v176: u64;
	let mut v177: u32;
	let mut v184: u64;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v102: bool;
	let mut v129: i64;
	let mut v130: i64;
	let mut v131: bool;
	let mut v134: bool;
	let mut v178: i64;
	let mut v181: u64;
	let mut v182: bool;
	let mut v187: i64;
	let mut v190: i32;
	let mut v194: u32;
	let mut v196: u32;
	let mut v338: bool;
	let mut v109: i64;
	let mut v110: i64;
	let mut v111: bool;
	let mut v114: bool;
	let mut v201: u32;
	let mut v209: u32;
	let mut v217: u32;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v118: u32;
	let mut v122: u32;
	let mut v213: u8;
	let mut v218: bool;
	let mut v349: R<1>;
	let mut v351: u32;
	let mut v352: u64;
	let mut v353: u32;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v340: R<1>;
	let mut v370: R<1>;
	let mut v371: R<1>;
	let mut v119: u32;
	let mut v120: bool;
	let mut v224: u64;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v372: bool;
	let mut v138: bool;
	let mut v154: u32;
	let mut v157: u32;
	let mut v222: bool;
	let mut v248: u32;
	let mut v251: u32;
	let mut v379: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v145: i64;
	let mut v146: i64;
	let mut v147: bool;
	let mut v150: bool;
	let mut v158: u32;
	let mut v159: u32;
	let mut v237: u32;
	let mut v262: bool;
	let mut v260: u32;
	let mut v386: u32;
	let mut v387: u64;
	let mut v388: u32;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v396: R<1>;
	let mut v399: R<1>;
	let mut v268: u8;
	let mut v270: bool;
	let mut v273: bool;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v295: bool;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v257: u32;
	let mut v298: u32;
	let mut v299: u64;
	let mut v300: u32;
	let mut v305: u32;
	let mut v306: i32;
	let mut v307: bool;
	let mut v310: bool;
	let mut v258: u32;
	let mut v277: bool;
	let mut v292: u32;
	let mut v283: u8;
	let mut v285: bool;
	let mut v288: bool;
	let mut v293: u32;
	let mut v314: bool;
	let mut v317: u32;
	let mut v318: u64;
	let mut v319: u32;
	let mut v324: u32;
	let mut v325: i32;
	let mut v326: bool;
	let mut v329: bool;
	'b5: {
		v6 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v28 = a0.wrapping_add(184u64);
		v29 = (((v28 as u64)) as *const u64).read_unaligned();
		v30 = (a1 as i64);
		v34 = (v30.wrapping_sub(((v29 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
		v35 = v34.wrapping_add(40u32);
		v39 = (((v29.wrapping_add(((v35.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = v34.wrapping_add(56u32);
		v44 = (((v29.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v45 = a0.wrapping_add(340u64);
		v48 = (((v35 & ((!3u32)))) as i64);
		v51 = (((v29.wrapping_add(((v35 as u64))) as u64)) as *const i32).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48.wrapping_add((((v51 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
		if ((v44 != 0u32)) {
			'b6: {
				v61 = (((v40 & ((!7u32)))) as i64);
				v64 = (((v29.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
				v68 = (v61.wrapping_add((((v64 as i64)).wrapping_mul((8i64 as i64)))) as u32);
				v69 = (0u32 < v44);
				if v69 {
					v93 = (((v29.wrapping_add(((v68.wrapping_add(0u32) as u64))) as u64)) as *const i64).read_unaligned();
					v94 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v95 = (v93 < v94);
					v98 = v95;
					break 'b6;
				} else {
					v98 = v69;
					break 'b6;
				}
			}
			'b15: {
				if v98 {
					v83 = 0u32;
					'l14: loop {
						v84 = v83.wrapping_add(1u32);
						v85 = any(&v6);
						if v85 {
							'b36: {
								v102 = (v84 < v44);
								if v102 {
									v109 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v84)) as u64))) as u64)) as *const i64).read_unaligned();
									v110 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v111 = (v109 < v110);
									v114 = v111;
									break 'b36;
								} else {
									v114 = v102;
									break 'b36;
								}
							}
							if v114 {
								v83 = v84;
								continue 'l14;
							} else {
								v87 = v84;
								break 'b15;
							}
						} else {
							v87 = v84;
							break 'b15;
						}
					}
				} else {
					v87 = 0u32;
					break 'b15;
				}
			}
			'b29: {
				v88 = (v87 < v44);
				if v88 {
					v129 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v87)) as u64))) as u64)) as *const i64).read_unaligned();
					v130 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
					v131 = (v129 == v130);
					v134 = v131;
					break 'b29;
				} else {
					v134 = v88;
					break 'b29;
				}
			}
			'b49: {
				if v134 {
					v118 = v87;
					'l48: loop {
						v119 = v118.wrapping_add(1u32);
						v120 = any(&v6);
						if v120 {
							'b79: {
								v138 = (v119 < v44);
								if v138 {
									v145 = (((v29.wrapping_add(((v68.wrapping_add(8u32.wrapping_mul(v119)) as u64))) as u64)) as *const i64).read_unaligned();
									v146 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, 0u32);
									v147 = (v145 == v146);
									v150 = v147;
									break 'b79;
								} else {
									v150 = v138;
									break 'b79;
								}
							}
							if v150 {
								v118 = v119;
								continue 'l48;
							} else {
								v122 = v119;
								break 'b49;
							}
						} else {
							v122 = v119;
							break 'b49;
						}
					}
				} else {
					v122 = v87;
					break 'b49;
				}
			}
			'b70: {
				if ((v87 > 0u32)) {
					v154 = v87.wrapping_sub(1u32);
					v157 = v154;
					break 'b70;
				} else {
					v157 = 0u32;
					break 'b70;
				}
			}
			v158 = v157.wrapping_mul(64u32);
			v159 = v122.wrapping_mul(64u32);
			if ((v159 < v39)) {
				(v72, v73) = (v159, v158);
				break 'b5;
			} else {
				(v72, v73) = (v39, v158);
				break 'b5;
			}
		} else {
			(v72, v73) = (v39, 0u32);
			break 'b5;
		}
	}
	'b13: {
		v75 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v76 = v34.wrapping_add(72u32);
		v80 = (((v29.wrapping_add(((v76.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v80 != 0u32)) {
			v165 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
			if ((v165 >= v75)) {
				'b25: {
					if ((0u32 < v75)) {
						(v176, v177) = (2685821657736338717u64, 0u32);
						'l24: loop {
							v178 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v6, a0, v177);
							v181 = ((v176 ^ ((v178 as u64)))).wrapping_mul(15485907386658061715u64);
							v182 = any(&v6);
							if v182 {
								v201 = v177.wrapping_add(1u32);
								if v182 {
									if ((v201 < v75)) {
										(v176, v177) = (v181, v201);
										continue 'l24;
									} else {
										v184 = v181;
										break 'b25;
									}
								} else {
									v184 = v181;
									break 'b25;
								}
							} else {
								v184 = v181;
								break 'b25;
							}
						}
					} else {
						v184 = 2685821657736338717u64;
						break 'b25;
					}
				}
				'b42: {
					v187 = (((v76 & ((!0u32)))) as i64);
					v190 = (((v29.wrapping_add(((v76 as u64))) as u64)) as *const i32).read_unaligned();
					v194 = (v187.wrapping_add((((v190 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v196 = (v184.wrapping_shr(56u64 as u32) as u32);
					if ((v73 < v72)) {
						v209 = v73;
						'l41: loop {
							'b63: {
								v213 = (((v29.wrapping_add(((v194.wrapping_add(v209) as u64))) as u64)) as *const u8).read_unaligned();
								if ((((v213 as u32)) == v196)) {
									v224 = (((v28 as u64)) as *const u64).read_unaligned();
									v225 = (((v45 as u64)) as *const u32).read_unaligned();
									v230 = (((v224.wrapping_add(((v225.wrapping_add(4u32.wrapping_mul(v209)) as u64))) as u64)) as *const u32).read_unaligned();
									v231 = i0b15a99e07a35e27(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v230, v75);
									if ((v231 == (0i64 as i32))) {
										v217 = v209;
										break 'b42;
									} else {
										break 'b63;
									}
								} else {
									break 'b63;
								}
							}
							v222 = any(&v6);
							if v222 {
								v237 = v209.wrapping_add(1u32);
								if v222 {
									if ((v237 < v72)) {
										v209 = v237;
										continue 'l41;
									} else {
										v217 = v72;
										break 'b42;
									}
								} else {
									v217 = v72;
									break 'b42;
								}
							} else {
								v217 = v72;
								break 'b42;
							}
						}
					} else {
						v217 = v72;
						break 'b42;
					}
				}
				v218 = any(&v6);
				if v218 {
					'b75: {
						if ((v217 < v72)) {
							'b86: {
								v248 = v217.wrapping_add(1u32);
								if v218 {
									'b92: {
										v262 = (v248 < v72);
										if v262 {
											v268 = (((v29.wrapping_add(((v194.wrapping_add(v248) as u64))) as u64)) as *const u8).read_unaligned();
											v270 = (((v268 as u32)) == v196);
											v273 = v270;
											break 'b92;
										} else {
											v273 = v262;
											break 'b92;
										}
									}
									if v273 {
										v257 = v248;
										'l101: loop {
											v258 = v257.wrapping_add(1u32);
											if v218 {
												'b110: {
													v277 = (v258 < v72);
													if v277 {
														v283 = (((v29.wrapping_add(((v194.wrapping_add(v258) as u64))) as u64)) as *const u8).read_unaligned();
														v285 = (((v283 as u32)) == v196);
														v288 = v285;
														break 'b110;
													} else {
														v288 = v277;
														break 'b110;
													}
												}
												if v288 {
													v257 = v258;
													continue 'l101;
												} else {
													v260 = v258;
													break 'b86;
												}
											} else {
												v260 = v258;
												break 'b86;
											}
										}
									} else {
										v260 = v248;
										break 'b86;
									}
								} else {
									v260 = v248;
									break 'b86;
								}
							}
							if v218 {
								'b102: {
									v295 = (v260 > v248);
									if v295 {
										v298 = v260.wrapping_sub(1u32);
										v299 = (((v28 as u64)) as *const u64).read_unaligned();
										v300 = (((v45 as u64)) as *const u32).read_unaligned();
										v305 = (((v299.wrapping_add(((v300.wrapping_add(4u32.wrapping_mul(v298)) as u64))) as u64)) as *const u32).read_unaligned();
										v306 = i0b15a99e07a35e27(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v305, v75);
										v307 = (v306 != (0i64 as i32));
										v310 = v307;
										break 'b102;
									} else {
										v310 = v295;
										break 'b102;
									}
								}
								if v310 {
									v292 = v260;
									'l109: loop {
										v293 = v292.wrapping_sub(1u32);
										if v218 {
											'b117: {
												v314 = (v293 > v248);
												if v314 {
													v317 = v293.wrapping_sub(1u32);
													v318 = (((v28 as u64)) as *const u64).read_unaligned();
													v319 = (((v45 as u64)) as *const u32).read_unaligned();
													v324 = (((v318.wrapping_add(((v319.wrapping_add(4u32.wrapping_mul(v317)) as u64))) as u64)) as *const u32).read_unaligned();
													v325 = i0b15a99e07a35e27(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v6, a0, v28, v324, v75);
													v326 = (v325 != (0i64 as i32));
													v329 = v326;
													break 'b117;
												} else {
													v329 = v314;
													break 'b117;
												}
											}
											if v329 {
												v292 = v293;
												continue 'l109;
											} else {
												v251 = v293;
												break 'b75;
											}
										} else {
											v251 = v293;
											break 'b75;
										}
									}
								} else {
									v251 = v260;
									break 'b75;
								}
							} else {
								v251 = v260;
								break 'b75;
							}
						} else {
							v251 = v217;
							break 'b75;
						}
					}
					(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v217);
					(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(v251);
					(v172, v173) = (v12, v6);
					break 'b13;
				} else {
					(v172, v173) = (v6, v12);
					break 'b13;
				}
			} else {
				(v172, v173) = (v6, v12);
				break 'b13;
			}
		} else {
			(v172, v173) = (v6, v12);
			break 'b13;
		}
	}
	v174 = any(&v172);
	if v174 {
		(v335, v336, v337) = (v172, splat(v73 as u32), splat(v72 as u32));
		'l26: loop {
			'b45: {
				v338 = any(&v335);
				if v338 {
					v343 = clt_r(v336, v337);
					v344 = and_r(v335, v343);
					v345 = any(&v344);
					if v345 {
						v349 = R(core::array::from_fn(|r| vshlq_u32(add_r(v336, v337).0[r], vdupq_n_s32(-1))));
						v351 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v352 = (((v28 as u64)) as *const u64).read_unaligned();
						v353 = (((v45 as u64)) as *const u32).read_unaligned();
						v355 = add_r(splat(v353 as u32), mul_r(splat(4u32 as u32), v349));
						v358 = ld_u32((0u64.wrapping_add((v352 as u64))) as *const u8, ix_on(v344, v355), 1);
						v359 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v344, splat64(a0 as u64), splat64(v28 as u64), v358, splat(v351 as u32));
						v361 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v359.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v362 = and_r(v344, v361);
						v363 = bic_r(v344, v361);
						v365 = bsl_r(v362, add_r(v349, splat(1u32 as u32)), v336);
						v366 = bsl_r(v363, v349, v337);
						v367 = bic_r(v344, v173);
						(v335, v336, v337) = (v367, v365, v366);
						continue 'l26;
					} else {
						break 'b45;
					}
				} else {
					break 'b45;
				}
			}
			v340 = bic_r(v172, v173);
			(v370, v371) = (v340, v336);
			'l56: loop {
				'b78: {
					v372 = any(&v370);
					if v372 {
						'b87: {
							v379 = clt_r(v371, splat(v39 as u32));
							v380 = v379;
							v381 = and_r(v370, v380);
							v382 = any(&v381);
							if v382 {
								v386 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
								v387 = (((v28 as u64)) as *const u64).read_unaligned();
								v388 = (((v45 as u64)) as *const u32).read_unaligned();
								v390 = add_r(splat(v388 as u32), mul_r(splat(4u32 as u32), v371));
								v393 = ld_u32((0u64.wrapping_add((v387 as u64))) as *const u8, ix_on(v381, v390), 1);
								v394 = i1b6bbff8ee019c02(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v381, splat64(a0 as u64), splat64(v28 as u64), v393, splat(v386 as u32));
								v396 = bsl_r(v381, ceq_r(v394, splat((0i64 as i32) as u32)), v379);
								v399 = v396;
								break 'b87;
							} else {
								v399 = v379;
								break 'b87;
							}
						}
						v400 = v399;
						v401 = and_r(v370, v400);
						v402 = any(&v401);
						if v402 {
							v405 = bsl_r(v401, add_r(v371, splat(1u32 as u32)), v371);
							v406 = bic_r(v401, v173);
							(v370, v371) = (v406, v405);
							continue 'l56;
						} else {
							break 'b78;
						}
					} else {
						break 'b78;
					}
				}
				if any(&v340) { (((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words1(v336)[last(&v340)] as u32)); }
				if any(&v340) { (((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words1(v371)[last(&v340)] as u32)); }
				return ;
			}
		}
	} else {
		return ;
	}
}

/// `probe_price`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c555b301ac051e5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u64, a3: u32) -> R<2> {
	let mut v3: R<1>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<2>;
	let mut v51: R<2>;
	let mut v56: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: u32;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v81: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<2>;
	v3 = k;
	v17 = 0u64;
	v18 = 0u32;
	v19 = false;
	(v21, v22, v23, v24, v25, v26, v27, v28) = (v3, a1, splat64(v17 as u64), splat(v18 as u32), splat(v18 as u32), splat(v18 as u32), splat(if v19 { u32::MAX } else { 0 }), splat64(0u64 as u64));
	'l1: loop {
		v29 = any(&v21);
		if v29 {
			v32 = cne_r(v22, splat(4294967295u32 as u32));
			v33 = and_r(v21, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v37 = fla((cx.fp as u64).wrapping_add(6912), 80);
					v38 = fla((cx.fp as u64).wrapping_add(9472), 80);
					v39 = (l64(a0)[first(&v33) & 15] as u64);
					v41 = eq64(a0, splat64(v39 as u64));
					v42 = bic_r(v33, v41);
					v43 = any(&v42);
					if v43 {
						i2916a8746e4c6ca6(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, v22);
						v47 = fla((cx.fp as u64).wrapping_add(22016), 80);
						cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v33, 80);
						break 'b8;
					} else {
						i39d7be5fef05c30c(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, v39, v22);
						v51 = fla((cx.fp as u64).wrapping_add(22016), 80);
						cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v33, 80);
						break 'b8;
					}
				}
				'b11: {
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v33, 80);
					v56 = ld_u64(((cx.fp as u64).wrapping_add(9472).wrapping_add(0u64)) as *const u8, iota(0), 80);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(44u64)) as *const u8, iota(0), 80);
					v60 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(48u64)) as *const u8, iota(0), 80);
					v62 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
					v64 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(9472).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v65 = bsl_w(v33, v56, v23);
					v66 = bsl_r(v33, v58, v24);
					v67 = bsl_r(v33, v60, v25);
					v68 = bsl_r(v33, v62, v26);
					v69 = bsl_r(v33, v64, v27);
					v71 = (((a2 as u32)) & 15u32);
					v72 = v69;
					v73 = and_r(v33, v72);
					v74 = bic_r(v33, v72);
					v75 = (a3 > 0u32);
					if v75 {
						v81 = lda_u64(add64(v65, splat64(((648u32.wrapping_add(8u32.wrapping_mul(v71)) as u64)) as u64)), v73);
						v83 = bsl_r(v73, ne64(v81, splat64(0u64 as u64)), splat(if v75 { u32::MAX } else { 0 }));
						v86 = v83;
						break 'b11;
					} else {
						v86 = splat(if v75 { u32::MAX } else { 0 });
						break 'b11;
					}
				}
				'b14: {
					v87 = and_r(v86, splat(1));
					v88 = any(&v74);
					if v88 {
						v90 = i9c6936722619dc1f(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v74, v37, splat64(a2 as u64), splat(a3 as u32));
						v92 = bsl_r(v74, and_r(v90, splat(1)), v87);
						v95 = v92;
						break 'b14;
					} else {
						v95 = v87;
						break 'b14;
					}
				}
				v97 = cne_r(v95, R([vdupq_n_u32(0); 1]));
				v98 = bic_r(v33, v97);
				v103 = bsl_w(v33, add64(v28, bsl_w(v98, cat_w(sub_r(v67, v66), R([vdupq_n_u32(0); 1])), splat64(1u64 as u64))), v28);
				(v21, v22, v23, v24, v25, v26, v27, v28) = (v33, v68, v65, v66, v67, v68, v69, v103);
				continue 'l1;
			} else {
				return v28;
			}
		} else {
			return v28;
		}
	}
}

/// `clif_t_hop`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i6c620c548f488c2b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	v0 = k;
	v7 = add_r(a3, a4);
	v8 = add_r(a3, splat(1u32 as u32));
	v10 = clt_r(v7, v8);
	v11 = bic_r(v0, v10);
	v12 = bsl_r(v11, v7, v8);
	v17 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v19 = clt_r(v12, splat(v17 as u32));
	v20 = bic_r(v0, v19);
	v21 = bsl_r(v20, splat(v17 as u32), v12);
	v23 = clt_r(v21, v8);
	v24 = bic_r(v0, v23);
	return bsl_r(v24, v21, v8);
}

