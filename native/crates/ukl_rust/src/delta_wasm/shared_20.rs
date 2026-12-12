//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_add64s`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36bfa80b5b85c54d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) {
	let mut v2: R<2>;
	let mut v8: R<4>;
	let mut v9: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	v2 = k;
	v8 = a2;
	v9 = lo::<2, 4>(v8);
	v11 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
	v12 = { let mut b = bits(&v2); let mut o = [0; 8]; if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)); let xs = words2(v9);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
	v14 = lo::<2, 4>(shr64(v8, (32u64 as u32) % 64));
	v17 = clt_r(add_r(v12, v9), v12);
	v18 = bic_r(v2, v17);
	v20 = add_r(v14, bsl_r(v18, splat(0u32 as u32), splat(1u32 as u32)));
	v22 = cne_r(v20, splat(0u32 as u32));
	v23 = and_r(v2, v22);
	v24 = any(&v23);
	if v24 {
		{ let mut b = bits(&v23); if b != 0 { let _ix = words2(a1); let _ab: u64 = 0u64.wrapping_add((a0 as u64)).wrapping_add(4u64); let xs = words2(v20);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(_ab.wrapping_add((_ix[j] as u64).wrapping_mul(1)) as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
		return ;
	} else {
		return ;
	}
}

/// `replaced_one`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i36f5f9e036de7ff2(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64, a3: R<2>, a4: u32, a5: u32, a6: u64, a7: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<2>;
	let mut v142: bool;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: u64;
	let mut v182: u64;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v76: R<2>;
	let mut v150: R<2>;
	let mut v193: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v152: u32;
	let mut v157: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v96: R<2>;
	let mut v153: R<4>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: bool;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v102: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v171: u32;
	let mut v215: R<2>;
	let mut v104: R<2>;
	let mut v139: R<2>;
	let mut v221: R<4>;
	let mut v222: u64;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: u64;
	let mut v235: bool;
	let mut v309: u32;
	let mut v299: u64;
	let mut v300: u64;
	let mut v303: R<4>;
	let mut v304: u64;
	let mut v307: u32;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v229: R<2>;
	let mut v131: u32;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v252: R<2>;
	let mut v311: u32;
	let mut v312: R<2>;
	let mut v258: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v378: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v260: R<2>;
	let mut v295: R<2>;
	let mut v380: u32;
	let mut v385: R<2>;
	let mut v387: u64;
	let mut v326: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v330: R<2>;
	let mut v264: R<2>;
	let mut v265: R<4>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v401: u32;
	let mut v332: R<2>;
	let mut v367: u32;
	let mut v287: u32;
	let mut v334: R<2>;
	let mut v335: u32;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v345: u64;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v359: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v22 = mul64(splat64(4u64 as u64), cat_w(a3, R([vdupq_n_u32(0); 2])));
		v26 = lda_u32_o(add64(splat64(a2 as u64), add64(splat64(v20 as u64), v22)), v2);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = lda_u32_o(add64(splat64(a2 as u64), add64(splat64(v33 as u64), v22)), v30);
				v39 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v37.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
				v40 = and_r(v30, v39);
				v41 = any(&v40);
				if v41 {
					'b9: {
						if ((a1 == 4294967295u32)) {
							break 'b9;
						} else {
							if ((a5 == 0u32)) {
								break 'b9;
							} else {
								if v41 {
									v61 = fla((fp as u64).wrapping_add(7680), 384);
									v62 = fla((fp as u64).wrapping_add(19968), 384);
									v63 = (fp as u64).wrapping_add(19968);
									v64 = (fp as u64).wrapping_add(65024);
									ib3b0d0fa8d564f8c(cx, fp.wrapping_add(45568), v40, a0, a1, a2, a3, a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19968), &v40, 384);
									v68 = ib12153af08d061e4(cx, fp.wrapping_add(45568), v40, v61);
									(v71, v72, v73) = (v40, v68, splat(0u32 as u32));
									'l18: loop {
										'b31: {
											v74 = any(&v71);
											if v74 {
												v82 = cne_r(v72, splat(4294967295u32 as u32));
												v83 = and_r(v71, v82);
												v84 = any(&v83);
												if v84 {
													'b45: {
														v87 = i5567a7794820c958(cx, fp.wrapping_add(45568), v83, a0, a1, v72, a2, a3, a5);
														v88 = v87;
														v89 = and_r(v83, v88);
														v90 = any(&v89);
														if v90 {
															'b54: {
																if ((a6 != 0u64)) {
																	'b63: {
																		if v90 {
																			if ((0u32 < a4)) {
																				(v106, v107) = (v89, 0u32);
																				'l69: loop {
																					v108 = add_r(splat(a7 as u32), v73);
																					v109 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(45568), v106, a0, splat(a1 as u32), v72, splat(v107 as u32));
																					ifb362b0c1b57c857(cx, fp.wrapping_add(45568), v106, a6, v108, splat(v107 as u32), v109);
																					v111 = bic_r(v106, v29);
																					v112 = any(&v111);
																					if v112 {
																						v131 = v107.wrapping_add(1u32);
																						if v112 {
																							if ((v131 < a4)) {
																								(v106, v107) = (v111, v131);
																								continue 'l69;
																							} else {
																								break 'b63;
																							}
																						} else {
																							break 'b63;
																						}
																					} else {
																						break 'b63;
																					}
																				}
																			} else {
																				break 'b63;
																			}
																		} else {
																			break 'b63;
																		}
																	}
																	v114 = bic_r(v89, v29);
																	v115 = add_r(splat(a7 as u32), v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v117 as u64), mul64(splat64(4u64 as u64), cat_w(v115, R([vdupq_n_u32(0); 2]))))), v114, splat((-1i64 as i32) as u32));
																	iea9f2c44c78d4f98(cx, fp.wrapping_add(47104), v114, a6, v115, splat((-1i64 as i32) as u32));
																	v102 = v114;
																	break 'b54;
																} else {
																	v102 = v89;
																	break 'b54;
																}
															}
															v104 = bsl_r(v102, add_r(v73, splat(1u32 as u32)), v73);
															v96 = v104;
															break 'b45;
														} else {
															v96 = v73;
															break 'b45;
														}
													}
													v97 = bic_r(v83, v29);
													v98 = any(&v97);
													if v98 {
														v139 = ib12153af08d061e4(cx, fp.wrapping_add(45568), v97, v61);
														(v71, v72, v73) = (v97, v139, v96);
														continue 'l18;
													} else {
														v76 = v96;
														break 'b31;
													}
												} else {
													v76 = v73;
													break 'b31;
												}
											} else {
												v76 = v73;
												break 'b31;
											}
										}
										v77 = bic_r(v40, v29);
										v78 = bsl_r(v77, v76, splat(0u32 as u32));
										v79 = orr_r(v29, v77);
										(v49, v50) = (v79, v78);
										break 'b8;
									}
								} else {
									(v49, v50) = (v29, splat(0u32 as u32));
									break 'b8;
								}
							}
						}
					}
					v54 = orr_r(v29, v40);
					(v49, v50) = (v54, splat(0u32 as u32));
					break 'b8;
				} else {
					(v49, v50) = (v29, splat(0u32 as u32));
					break 'b8;
				}
			}
			v51 = bic_r(v30, v49);
			v52 = any(&v51);
			if v52 {
				v142 = (a1 == 4294967295u32);
				if v142 {
					'b27: {
						if ((a6 != 0u64)) {
							'b34: {
								if v52 {
									if ((0u32 < a4)) {
										v152 = 0u32;
										'l39: loop {
											v153 = i1b6830a70e336d8d(cx, fp.wrapping_add(45568), v51, a2, a3, v152);
											i91225793c7ae9338(cx, fp.wrapping_add(45568), v51, a6, a7, v152, v153);
											if v52 {
												v171 = v152.wrapping_add(1u32);
												if v52 {
													if ((v171 < a4)) {
														v152 = v171;
														continue 'l39;
													} else {
														break 'b34;
													}
												} else {
													break 'b34;
												}
											} else {
												break 'b34;
											}
										}
									} else {
										break 'b34;
									}
								} else {
									break 'b34;
								}
							}
							v157 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v157.wrapping_add(4u64.wrapping_mul(((a7 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((1i64 as i32));
							i70abfe8d9069e430(cx, fp.wrapping_add(47104), v51, a6, a7, (1i64 as i32));
							break 'b27;
						} else {
							break 'b27;
						}
					}
					v150 = bsl_r(v51, splat(1u32 as u32), v50);
					v44 = v150;
					break 'b5;
				} else {
					if v52 {
						v179 = fla((fp as u64).wrapping_add(7424), 384);
						v180 = fla((fp as u64).wrapping_add(19712), 384);
						v181 = (fp as u64).wrapping_add(19712);
						v182 = (fp as u64).wrapping_add(65024);
						ib3b0d0fa8d564f8c(cx, fp.wrapping_add(45568), v51, a0, a1, a2, a3, a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19712), &v51, 384);
						v186 = ib12153af08d061e4(cx, fp.wrapping_add(45568), v51, v179);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = i5567a7794820c958(cx, fp.wrapping_add(45568), v202, a0, a1, v190, a2, a3, a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = ib12153af08d061e4(cx, fp.wrapping_add(45568), v211, v179);
											(v189, v190, v191, v192) = (v211, v215, v209, v210);
											continue 'l28;
										} else {
											(v195, v196) = (v210, v209);
											break 'b42;
										}
									} else {
										(v195, v196) = (v192, v191);
										break 'b42;
									}
								} else {
									(v195, v196) = (v192, v191);
									break 'b42;
								}
							}
							v197 = bic_r(v51, v195);
							v198 = any(&v197);
							if v198 {
								'b77: {
									if ((a5 > 0u32)) {
										v221 = fla((fp as u64).wrapping_add(32256), 384);
										v222 = (fp as u64).wrapping_add(32256);
										ib3b0d0fa8d564f8c(cx, fp.wrapping_add(45568), v197, a0, a1, a2, a3, a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(32256), &v197, 384);
										v226 = ib12153af08d061e4(cx, fp.wrapping_add(45568), v197, v179);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = i5567a7794820c958(cx, fp.wrapping_add(45568), v239, a0, a1, v233, a2, a3, a5);
														v244 = v243;
														v245 = and_r(v239, v244);
														v246 = any(&v245);
														if v246 {
															'b99: {
																if ((a6 != 0u64)) {
																	'b109: {
																		if v246 {
																			if ((0u32 < a4)) {
																				(v262, v263) = (v245, 0u32);
																				'l114: loop {
																					v264 = add_r(splat(a7 as u32), v234);
																					v265 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(45568), v262, a0, a1, v233, v263);
																					i5859f472ab8a3cb7(cx, fp.wrapping_add(45568), v262, a6, v264, v263, v265);
																					v267 = bic_r(v262, v195);
																					v268 = any(&v267);
																					if v268 {
																						v287 = v263.wrapping_add(1u32);
																						if v268 {
																							if ((v287 < a4)) {
																								(v262, v263) = (v267, v287);
																								continue 'l114;
																							} else {
																								break 'b109;
																							}
																						} else {
																							break 'b109;
																						}
																					} else {
																						break 'b109;
																					}
																				}
																			} else {
																				break 'b109;
																			}
																		} else {
																			break 'b109;
																		}
																	}
																	v270 = bic_r(v245, v195);
																	v271 = add_r(splat(a7 as u32), v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v273 as u64), mul64(splat64(4u64 as u64), cat_w(v271, R([vdupq_n_u32(0); 2]))))), v270, splat((-1i64 as i32) as u32));
																	iea9f2c44c78d4f98(cx, fp.wrapping_add(47104), v270, a6, v271, splat((-1i64 as i32) as u32));
																	v258 = v270;
																	break 'b99;
																} else {
																	v258 = v245;
																	break 'b99;
																}
															}
															v260 = bsl_r(v258, add_r(v234, splat(1u32 as u32)), v234);
															v252 = v260;
															break 'b92;
														} else {
															v252 = v234;
															break 'b92;
														}
													}
													v253 = bic_r(v239, v195);
													v254 = any(&v253);
													if v254 {
														v295 = ib12153af08d061e4(cx, fp.wrapping_add(45568), v253, v179);
														(v232, v233, v234) = (v253, v295, v252);
														continue 'l66;
													} else {
														v229 = v252;
														break 'b77;
													}
												} else {
													v229 = v234;
													break 'b77;
												}
											} else {
												v229 = v234;
												break 'b77;
											}
										}
									} else {
										'b72: {
											if v142 {
												v309 = 0u32;
												break 'b72;
											} else {
												v299 = (fp as u64).wrapping_add(51456);
												v300 = (fp as u64).wrapping_add(63488);
												i9fb269cff1ab29a1(cx, fp.wrapping_add(54784), v197, a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(51456), 80);
												v304 = (l64(v303)[first(&v197) & 7] as u64);
												core::ptr::copy((v304 as u64) as *const u8, (v299 as u64) as *mut u8, 80);
												v307 = (((v299.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
												v309 = v307;
												break 'b72;
											}
										}
										if v198 {
											if ((0u32 < v309)) {
												(v311, v312) = (0u32, splat(0u32 as u32));
												'l96: loop {
													'b113: {
														v313 = i2718e4a2e2e899a9(cx, fp.wrapping_add(45568), v197, a0, a1, v311);
														v314 = v313;
														v315 = and_r(v197, v314);
														v316 = any(&v315);
														if v316 {
															'b119: {
																if ((a6 != 0u64)) {
																	'b128: {
																		if v316 {
																			if ((0u32 < a4)) {
																				(v334, v335) = (v315, 0u32);
																				'l135: loop {
																					v336 = add_r(splat(a7 as u32), v312);
																					v337 = i5f3e965d2d8b05fb(cx, fp.wrapping_add(45568), v334, a0, a1, v311, v335);
																					i5859f472ab8a3cb7(cx, fp.wrapping_add(45568), v334, a6, v336, v335, v337);
																					v339 = bic_r(v334, v195);
																					v340 = any(&v339);
																					if v340 {
																						v359 = v335.wrapping_add(1u32);
																						if v340 {
																							if ((v359 < a4)) {
																								(v334, v335) = (v339, v359);
																								continue 'l135;
																							} else {
																								break 'b128;
																							}
																						} else {
																							break 'b128;
																						}
																					} else {
																						break 'b128;
																					}
																				}
																			} else {
																				break 'b128;
																			}
																		} else {
																			break 'b128;
																		}
																	}
																	v342 = bic_r(v315, v195);
																	v343 = add_r(splat(a7 as u32), v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	sta_u32(add64(splat64(a6 as u64), add64(splat64(v345 as u64), mul64(splat64(4u64 as u64), cat_w(v343, R([vdupq_n_u32(0); 2]))))), v342, splat((-1i64 as i32) as u32));
																	iea9f2c44c78d4f98(cx, fp.wrapping_add(47104), v342, a6, v343, splat((-1i64 as i32) as u32));
																	v330 = v342;
																	break 'b119;
																} else {
																	v330 = v315;
																	break 'b119;
																}
															}
															v332 = bsl_r(v330, add_r(v312, splat(1u32 as u32)), v312);
															v326 = v332;
															break 'b113;
														} else {
															v326 = v312;
															break 'b113;
														}
													}
													if v198 {
														v367 = v311.wrapping_add(1u32);
														if v198 {
															if ((v367 < v309)) {
																(v311, v312) = (v367, v326);
																continue 'l96;
															} else {
																v229 = v326;
																break 'b77;
															}
														} else {
															v229 = v326;
															break 'b77;
														}
													} else {
														v229 = v326;
														break 'b77;
													}
												}
											} else {
												v229 = splat(0u32 as u32);
												break 'b77;
											}
										} else {
											v229 = splat(0u32 as u32);
											break 'b77;
										}
									}
								}
								'b95: {
									if ((a6 != 0u64)) {
										'b104: {
											if v198 {
												if ((0u32 < a4)) {
													v380 = 0u32;
													'l110: loop {
														v381 = add_r(splat(a7 as u32), v229);
														v382 = i1b6830a70e336d8d(cx, fp.wrapping_add(45568), v197, a2, a3, v380);
														i5859f472ab8a3cb7(cx, fp.wrapping_add(45568), v197, a6, v381, v380, v382);
														if v198 {
															v401 = v380.wrapping_add(1u32);
															if v198 {
																if ((v401 < a4)) {
																	v380 = v401;
																	continue 'l110;
																} else {
																	break 'b104;
																}
															} else {
																break 'b104;
															}
														} else {
															break 'b104;
														}
													}
												} else {
													break 'b104;
												}
											} else {
												break 'b104;
											}
										}
										v385 = add_r(splat(a7 as u32), v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										sta_u32_o(add64(splat64(a6 as u64), add64(splat64(v387 as u64), mul64(splat64(4u64 as u64), cat_w(v385, R([vdupq_n_u32(0); 2]))))), v197, splat((1i64 as i32) as u32));
										iea9f2c44c78d4f98(cx, fp.wrapping_add(47104), v197, a6, v385, splat((1i64 as i32) as u32));
										break 'b95;
									} else {
										break 'b95;
									}
								}
								v378 = bsl_r(v197, add_r(v229, splat(1u32 as u32)), v196);
								v44 = v378;
								break 'b5;
							} else {
								v44 = v196;
								break 'b5;
							}
						}
					} else {
						v44 = v50;
						break 'b5;
					}
				}
			} else {
				v44 = v50;
				break 'b5;
			}
		} else {
			v44 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v44;
}

/// `own_len`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3709b3b5d5f48a07(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u32(add64(a0, splat64(24u64 as u64)), v1);
			v17 = cne_r(v15, splat(0u32 as u32));
			v18 = and_r(v1, v17);
			v19 = bic_r(v1, v17);
			v21 = lda_u64(add64(a0, splat64(8u64 as u64)), v18);
			v23 = lda_u32_o(add64(v21, splat64(4u64 as u64)), v18);
			v24 = any(&v19);
			if v24 {
				v30 = lda_u64(a0, v19);
				v32 = lda_u32(add64(a0, splat64(16u64 as u64)), v19);
				v37 = lda_u32_o(add64(v30, cat_w(add_r(add_r(v32, splat(40u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v19);
				v38 = bsl_r(v19, v37, v23);
				v28 = v38;
				break 'b5;
			} else {
				v28 = v23;
				break 'b5;
			}
		} else {
			v26 = i7cea3fe42cf01dcb(cx, fp.wrapping_add(0), v1, v8);
			v28 = splat(v26 as u32);
			break 'b5;
		}
	}
	return v28;
}

/// `merge_count_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3716284e96d0cb80(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v5: R<2>;
	let mut v52: i32;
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
	let mut v85: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: u64;
	let mut v96: u32;
	let mut v97: bool;
	let mut v111: R<2>;
	let mut v108: u32;
	let mut v109: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u64;
	let mut v134: R<2>;
	let mut v135: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v140: u64;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u32;
	let mut v156: u32;
	let mut v125: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u32;
	let mut v184: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v189: u32;
	let mut v190: u32;
	let mut v191: bool;
	let mut v193: u32;
	let mut v201: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v208: u32;
	v5 = k;
	v52 = 0i32;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(8704);
	v59 = (fp as u64).wrapping_add(57856);
	ifda0216f638d56dc(cx, fp.wrapping_add(40960), v5, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(8704), 176);
	v63 = (l64(v62)[first(&v5) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = ic2c17aa8155b9af3(cx, fp.wrapping_add(40960), v5, a29);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v69 = ib9bd12cf59c960a7(cx, fp.wrapping_add(40960), v5, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v85 = a29.wrapping_sub(v69);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = and_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v91 = a27.wrapping_add(0u64);
					v96 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v97 = (v85 >= v96);
					if v97 {
						v111 = splat(if v97 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v108 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v109 = (v108 != 0u32);
							if v109 {
								v124 = splat(if v109 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v120 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v122 = bsl_r(v88, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v109 { u32::MAX } else { 0 }));
								v124 = v122;
								break 'b13;
							}
						}
						v125 = bsl_r(v88, v124, splat(if v97 { u32::MAX } else { 0 }));
						v111 = v125;
						break 'b8;
					}
				}
				v112 = v111;
				v113 = bic_r(v88, v112);
				v115 = (words2(bsl_r(v113, splat(0u32 as u32), splat(1u32 as u32)))[first(&v88) & 7] as u32);
				(((v91 as u64)) as *mut u32).write_unaligned(v115);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v102 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v103 = (v102 != 0u32);
		if v103 {
			return ;
		} else {
			v128 = fla((fp as u64).wrapping_add(27904), 216);
			v129 = (fp as u64).wrapping_add(27904);
			v130 = (fp as u64).wrapping_add(60928);
			i0e2e9fe770bd96dc(cx, fp.wrapping_add(40960), v5, v58, v73, v76, false, v129.wrapping_sub(v130));
			v134 = ld_u32(((fp as u64).wrapping_add(27904).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v135 = v73.wrapping_add(4u64);
			v136 = (((v135 as u64)) as *const u32).read_unaligned();
			v137 = if4efe24dd03617c6(cx, fp.wrapping_add(40960), v5, v58, v136);
			v138 = fla((fp as u64).wrapping_add(36864), 64);
			v139 = (fp as u64).wrapping_add(36864);
			v140 = (fp as u64).wrapping_add(44032);
			i7c01ab7a53887ba9(cx, fp.wrapping_add(40960), v5, v137, v134, v139.wrapping_sub(v140));
			v144 = ld_u64(((fp as u64).wrapping_add(36864).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v146 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(24u64)) as *const u8, iota(0), 64);
			v148 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(28u64)) as *const u8, iota(0), 64);
			v150 = ld_u32(((fp as u64).wrapping_add(36864).wrapping_add(32u64)) as *const u8, iota(0), 64);
			v151 = (((v135 as u64)) as *const u32).read_unaligned();
			v152 = if4efe24dd03617c6(cx, fp.wrapping_add(40960), v5, v58, v151);
			(v154, v155, v156) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b17: {
					v159 = add_r(splat(v85.wrapping_mul(64u32).wrapping_add(v154) as u32), a30);
					v161 = clt_r(add_r(splat(v154 as u32), a30), splat(64u32 as u32));
					v164 = and_r(v161, clt_r(v159, v134));
					v165 = and_r(v5, v164);
					v166 = bic_r(v5, v164);
					v167 = any(&v165);
					if v167 {
						v174 = lda_u32(add64(v144, cat_w(add_r(v146, mul_r(splat(4u32 as u32), v159)), R([vdupq_n_u32(0); 2]))), v165);
						v177 = v174;
						break 'b17;
					} else {
						v177 = splat(v52 as u32);
						break 'b17;
					}
				}
				'b22: {
					v178 = bsl_r(v166, splat((0i64 as i32) as u32), v177);
					v180 = cne_r(v178, splat((0i64 as i32) as u32));
					v181 = bic_r(v5, v180);
					v183 = i61bcfa55701745d2(cx, fp.wrapping_add(40960), v5, bsl_r(v181, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v184 = v155.wrapping_add(v183);
					v186 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(v178.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
					v187 = bic_r(v5, v186);
					v189 = i61bcfa55701745d2(cx, fp.wrapping_add(40960), v5, bsl_r(v187, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v190 = v156.wrapping_add(v189);
					v191 = any(&v5);
					if v191 {
						v193 = v154.wrapping_add(a31);
						if v191 {
							if ((v193 < 64u32)) {
								(v154, v155, v156) = (v193, v184, v190);
								continue 'l14;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				if v89 {
					v201 = (((fp as u64).wrapping_add(36864).wrapping_add(0u64).wrapping_add(first(&v88) as u64 * 64)) as *const u64).read_unaligned();
					v202 = (((fp as u64).wrapping_add(36864).wrapping_add(28u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					v203 = 4u32.wrapping_mul(v85);
					(((v201.wrapping_add(((v202.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v184);
					v208 = (((fp as u64).wrapping_add(36864).wrapping_add(32u64).wrapping_add(first(&v88) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v208.wrapping_add(v203) as u64))) as u64)) as *mut u32).write_unaligned(v190);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `ch_rank_of`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3720fbe8cc976b4d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>, a4: R<4>, a5: R<2>, a6: R<2>, a7: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v92: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v95: R<2>;
	let mut v101: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v151: R<4>;
	let mut v152: R<4>;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v176: R<4>;
	let mut v179: R<2>;
	let mut v180: u32;
	let mut v181: R<2>;
	let mut v148: R<2>;
	let mut v182: bool;
	let mut v194: bool;
	let mut v184: R<2>;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v185: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v232: R<4>;
	let mut v233: R<2>;
	let mut v234: R<4>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v210: u64;
	let mut v211: u32;
	let mut v213: bool;
	let mut v246: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<4>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<4>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<4>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<4>;
	let mut v269: R<4>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v216: u32;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v277: R<2>;
	let mut v278: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v281: bool;
	let mut v229: u32;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v294: u32;
	let mut v295: R<2>;
	let mut v298: R<4>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v308: u32;
	let mut v311: R<4>;
	let mut v314: R<4>;
	let mut v317: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v323: bool;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: bool;
	let mut v325: R<2>;
	let mut v342: R<4>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v349: R<4>;
	let mut v351: R<2>;
	let mut v354: R<2>;
	let mut v373: R<4>;
	let mut v376: R<4>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: bool;
	let mut v385: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v365: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v387: R<2>;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v395: R<4>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v370: R<2>;
	let mut v402: R<4>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v543: R<2>;
	let mut v544: R<2>;
	let mut v545: R<2>;
	let mut v546: bool;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v555: R<2>;
	let mut v557: R<2>;
	let mut v560: R<2>;
	let mut v562: R<2>;
	let mut v565: R<2>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v418: R<2>;
	let mut v425: R<2>;
	let mut v426: u32;
	let mut v427: R<2>;
	let mut v421: R<2>;
	let mut v428: bool;
	let mut v422: R<2>;
	let mut v423: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: bool;
	let mut v537: R<2>;
	let mut v436: R<4>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v441: u32;
	let mut v442: R<2>;
	let mut v443: bool;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v445: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: bool;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: R<2>;
	let mut v450: bool;
	let mut v463: u32;
	let mut v464: R<2>;
	let mut v467: R<4>;
	let mut v468: R<4>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v482: u32;
	let mut v485: R<2>;
	let mut v488: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v489: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v493: R<2>;
	let mut v494: bool;
	let mut v478: u32;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<2>;
	let mut v506: bool;
	let mut v509: R<2>;
	let mut v512: R<4>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v517: R<2>;
	let mut v510: bool;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: bool;
	let mut v534: u32;
	let mut v522: R<4>;
	let mut v523: R<2>;
	let mut v525: R<2>;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v532: R<2>;
	'b3: {
		v6 = k;
		v33 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a2, splat(0u32 as u32));
		v37 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v34), 1);
		v39 = sx64(v37);
		v40 = add_r(a2, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, v40), 1);
		v44 = cne_r(v43, splat(1u32 as u32));
		v45 = v44;
		v46 = bic_r(v6, v45);
		v47 = any(&v46);
		if v47 {
			v49 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vpopcntq_u32(a6.0[r]); r += 1; } R(_o) };
			v51 = bsl_r(v46, cne_r(v49, splat(1u32 as u32)), v44);
			v54 = v51;
			break 'b3;
		} else {
			v54 = v44;
			break 'b3;
		}
	}
	'b7: {
		v58 = orr_r(v54, cne_r(a7, sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(a5.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) }), splat(1u32 as u32))));
		v62 = orr_r(v58, cge_r(add_r(a5, splat(1u32 as u32)), splat(16u32 as u32)));
		v63 = and_r(v6, v62);
		v64 = bic_r(v6, v63);
		v65 = any(&v64);
		if v65 {
			v68 = ceq_r(a6, splat(0u32 as u32));
			v69 = bic_r(v64, v68);
			v72 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vclzq_u32(and_r(a6, sub_r(splat(0u32 as u32), a6)).0[r]); r += 1; } R(_o) };
			v74 = bsl_r(v69, sub_r(splat(31u32 as u32), v72), splat(32u32 as u32));
			v75 = add_r(a2, splat(56u32 as u32));
			v77 = add_r(v75, mul_r(splat(8u32 as u32), v74));
			v80 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v64, v77), 1);
			v81 = fla((fp as u64).wrapping_add(9984), 384);
			v82 = fla((fp as u64).wrapping_add(96512), 384);
			v83 = (fp as u64).wrapping_add(96512);
			v84 = (fp as u64).wrapping_add(153088);
			v85 = v83.wrapping_sub(v84);
			i68283428d3be995d(cx, fp.wrapping_add(121344), v64, a0, v33, 0u32, a3, 1u32, a4, v85);
			v87 = fla((fp as u64).wrapping_add(109056), 384);
			cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v64, 384);
			v89 = fla((fp as u64).wrapping_add(22272), 4);
			cpyb((fp as u64).wrapping_add(9984), (fp as u64).wrapping_add(96512), &v64, 384);
			v92 = ib12153af08d061e4(cx, fp.wrapping_add(89088), v64, v81);
			(v97, v98, v99, v100) = (v64, v92, splat(0u32 as u32), splat(4294967295u32 as u32));
			'l6: loop {
				'b12: {
					v101 = any(&v97);
					if v101 {
						v113 = cne_r(v98, splat(4294967295u32 as u32));
						v114 = and_r(v97, v113);
						v115 = any(&v114);
						if v115 {
							'b17: {
								v118 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v114, a0, splat(v33 as u32), v98, splat(2u32 as u32));
								v119 = eq64(v118, v39);
								v120 = v119;
								v121 = and_r(v114, v120);
								v122 = any(&v121);
								if v122 {
									v125 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v121, a0, splat(v33 as u32), v98, splat(3u32 as u32));
									v127 = bsl_r(v121, ge64s(v125, splat64((0i64 as i64) as u64)), v119);
									v130 = v127;
									break 'b17;
								} else {
									v130 = v119;
									break 'b17;
								}
							}
							'b23: {
								v131 = v130;
								v132 = and_r(v114, v131);
								v133 = any(&v132);
								if v133 {
									v135 = i3f505ecb6575bacb(cx, fp.wrapping_add(89088), v132, a0, a1, a3, a4, v98, v80);
									v136 = bsl_r(v132, v135, v130);
									v139 = v136;
									break 'b23;
								} else {
									v139 = v130;
									break 'b23;
								}
							}
							v140 = v139;
							v141 = and_r(v114, v140);
							v143 = bsl_r(v141, add_r(v99, splat(1u32 as u32)), v99);
							v144 = bsl_r(v141, v98, v100);
							v145 = bic_r(v114, v63);
							v146 = any(&v145);
							if v146 {
								v148 = ib12153af08d061e4(cx, fp.wrapping_add(89088), v145, v81);
								(v97, v98, v99, v100) = (v145, v148, v143, v144);
								continue 'l6;
							} else {
								(v103, v104) = (v143, v144);
								break 'b12;
							}
						} else {
							(v103, v104) = (v99, v100);
							break 'b12;
						}
					} else {
						(v103, v104) = (v99, v100);
						break 'b12;
					}
				}
				v106 = cne_r(v103, splat(1u32 as u32));
				v107 = and_r(v64, v106);
				v108 = orr_r(v63, v107);
				v109 = bic_r(v64, v108);
				v110 = any(&v109);
				if v110 {
					'b22: {
						v151 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v109, a0, splat(v33 as u32), v104, splat(3u32 as u32));
						v152 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(89088), v109, a0, v33, v104, 4u32);
						v154 = (((a1.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
						v156 = ne64(v152, splat64(((v154 as i64)) as u64));
						v157 = v156;
						v158 = bic_r(v109, v157);
						v159 = any(&v158);
						if v159 {
							v162 = i9ea490103e6321d1(cx, fp.wrapping_add(89088), v158, a0, a3, a4, v39, v151);
							v164 = bsl_r(v158, cne_r(v162, splat(2u32 as u32)), v156);
							v167 = v164;
							break 'b22;
						} else {
							v167 = v156;
							break 'b22;
						}
					}
					v170 = orr_r(v167, ge64s(v151, splat64((64i64 as i64) as u64)));
					v171 = and_r(v109, v170);
					v172 = orr_r(v108, v171);
					v173 = bic_r(v109, v172);
					v174 = any(&v173);
					if v174 {
						v176 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(89088), v173, a0, v33, v104, 5u32);
						(v179, v180, v181) = (v173, 0u32, splat(4294967295u32 as u32));
						'l28: loop {
							'b33: {
								v182 = any(&v179);
								if v182 {
									'b34: {
										v194 = (v180 < 6u32);
										if v194 {
											v198 = bsl_r(v179, ceq_r(v181, splat(4294967295u32 as u32)), splat(if v194 { u32::MAX } else { 0 }));
											v201 = v198;
											break 'b34;
										} else {
											v201 = splat(if v194 { u32::MAX } else { 0 });
											break 'b34;
										}
									}
									v202 = v201;
									v203 = and_r(v179, v202);
									v204 = any(&v203);
									if v204 {
										'b45: {
											v210 = a1.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(7u32.wrapping_add(v180))) as u64)));
											v211 = (((v210 as u64)) as *const u32).read_unaligned();
											v213 = (((v211 as i64)) != (0i64 as i64));
											if v213 {
												v216 = (((v210 as u64)) as *const u32).read_unaligned();
												v219 = bsl_r(v203, eq64(splat64(((v216 as i64)) as u64), v176), splat(if v213 { u32::MAX } else { 0 }));
												v222 = v219;
												break 'b45;
											} else {
												v222 = splat(if v213 { u32::MAX } else { 0 });
												break 'b45;
											}
										}
										v223 = v222;
										v224 = and_r(v203, v223);
										v225 = bsl_r(v224, splat(v180 as u32), v181);
										v226 = bic_r(v203, v172);
										v227 = any(&v226);
										if v227 {
											v229 = v180.wrapping_add(1u32);
											(v179, v180, v181) = (v226, v229, v225);
											continue 'l28;
										} else {
											v184 = v225;
											break 'b33;
										}
									} else {
										v184 = v181;
										break 'b33;
									}
								} else {
									v184 = v181;
									break 'b33;
								}
							}
							v185 = clt_r(v184, splat(2u32 as u32));
							v188 = orr_r(v185, cgt_r(v184, splat(5u32 as u32)));
							v189 = and_r(v173, v188);
							v190 = orr_r(v172, v189);
							v191 = bic_r(v173, v190);
							v192 = any(&v191);
							if v192 {
								v232 = fla((fp as u64).wrapping_add(35072), 8);
								v233 = i1a0596f5bee28950(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(0u32 as u32), v232);
								v234 = fla((fp as u64).wrapping_add(35328), 8);
								v235 = i1a0596f5bee28950(cx, fp.wrapping_add(89088), v191, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v104, splat(1u32 as u32), v234);
								v236 = cne_r(v233, splat(1u32 as u32));
								v239 = orr_r(v236, cne_r(v235, splat(1u32 as u32)));
								v240 = and_r(v191, v239);
								v241 = orr_r(v190, v240);
								v242 = bic_r(v191, v241);
								v243 = any(&v242);
								if v243 {
									v246 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v247 = eq64(v246, v80);
									v248 = v247;
									v249 = and_r(v242, v248);
									v250 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v253 = and_r(v247, ne64(v250, v80));
									v254 = and_r(v242, v253);
									v255 = bic_r(v242, v253);
									v256 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v257 = ld64n((fp as u64).wrapping_add(35072) as u64);
									v258 = eq64(v257, v80);
									v259 = v258;
									v260 = and_r(v255, v259);
									v261 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v264 = and_r(v258, ne64(v261, v80));
									v265 = and_r(v255, v264);
									v266 = bic_r(v255, v264);
									v267 = bsl_r(v265, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
									v268 = ld64n((fp as u64).wrapping_add(35328) as u64);
									v269 = bsl_w(v265, v268, v256);
									v270 = orr_r(v241, v266);
									v271 = bic_r(v242, v270);
									v272 = any(&v271);
									if v272 {
										(v277, v278, v279, v280) = (v271, 0u32, splat(0u32 as u32), v270);
										'l46: loop {
											'b53: {
												v281 = any(&v277);
												if v281 {
													v289 = clt_r(splat(v278 as u32), a5);
													v290 = and_r(v277, v289);
													v291 = any(&v290);
													if v291 {
														v294 = 8u32.wrapping_mul(v278);
														v295 = add_r(v75, splat(v294 as u32));
														v298 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v290, v295), 1);
														v300 = eq64(v298, v269);
														v301 = and_r(v290, v300);
														v302 = bsl_r(v301, splat(0u32 as u32), v279);
														v303 = orr_r(v280, v301);
														v304 = bic_r(v290, v303);
														v305 = any(&v304);
														if v305 {
															v308 = v278.wrapping_add(1u32);
															(v277, v278, v279, v280) = (v304, v308, v302, v303);
															continue 'l46;
														} else {
															(v283, v284) = (v303, v302);
															break 'b53;
														}
													} else {
														(v283, v284) = (v280, v279);
														break 'b53;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b53;
												}
											}
											v285 = bic_r(v271, v283);
											v286 = any(&v285);
											if v286 {
												v311 = fla((fp as u64).wrapping_add(37120), 384);
												i68283428d3be995d(cx, fp.wrapping_add(121344), v285, a0, v33, 0u32, a3, 1u32, a4, v85);
												cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v285, 384);
												v314 = fla((fp as u64).wrapping_add(49408), 4);
												cpyb((fp as u64).wrapping_add(37120), (fp as u64).wrapping_add(96512), &v285, 384);
												v317 = ib12153af08d061e4(cx, fp.wrapping_add(89088), v285, v311);
												(v320, v321, v322) = (v285, v317, splat(if false { u32::MAX } else { 0 }));
												'l58: loop {
													'b63: {
														v323 = any(&v320);
														if v323 {
															v334 = cne_r(v321, splat(4294967295u32 as u32));
															v337 = and_r(v334, ceq_r(v322, R([vdupq_n_u32(0); 2])));
															v338 = and_r(v320, v337);
															v339 = any(&v338);
															if v339 {
																'b68: {
																	v342 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v338, a0, splat(v33 as u32), v321, splat(2u32 as u32));
																	v343 = eq64(v342, v39);
																	v344 = v343;
																	v345 = and_r(v338, v344);
																	v346 = any(&v345);
																	if v346 {
																		v349 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v345, a0, splat(v33 as u32), v321, splat(3u32 as u32));
																		v351 = bsl_r(v345, ge64s(v349, splat64((0i64 as i64) as u64)), v343);
																		v354 = v351;
																		break 'b68;
																	} else {
																		v354 = v343;
																		break 'b68;
																	}
																}
																'b74: {
																	v356 = and_r(v354, cne_r(v321, v104));
																	v357 = v356;
																	v358 = and_r(v338, v357);
																	v359 = any(&v358);
																	if v359 {
																		v361 = i2270d065a5ee337e(cx, fp.wrapping_add(89088), v358, a0, a1, a3, a4, v321, v269);
																		v362 = bsl_r(v358, v361, v356);
																		v365 = v362;
																		break 'b74;
																	} else {
																		v365 = v356;
																		break 'b74;
																	}
																}
																v366 = bsl_r(v338, v365, v322);
																v367 = bic_r(v338, v283);
																v368 = any(&v367);
																if v368 {
																	v370 = ib12153af08d061e4(cx, fp.wrapping_add(89088), v367, v311);
																	(v320, v321, v322) = (v367, v370, v366);
																	continue 'l58;
																} else {
																	v325 = v366;
																	break 'b63;
																}
															} else {
																v325 = v322;
																break 'b63;
															}
														} else {
															v325 = v322;
															break 'b63;
														}
													}
													v327 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v328 = and_r(v285, v327);
													v329 = bsl_r(v328, splat(0u32 as u32), v284);
													v330 = orr_r(v283, v328);
													v331 = bic_r(v285, v330);
													v332 = any(&v331);
													if v332 {
														v373 = fla((fp as u64).wrapping_add(61952), 384);
														i68283428d3be995d(cx, fp.wrapping_add(121344), v331, a0, v33, 0u32, a3, 1u32, a4, v85);
														cpyb((fp as u64).wrapping_add(109056), (fp as u64).wrapping_add(96512), &v331, 384);
														v376 = fla((fp as u64).wrapping_add(74240), 4);
														cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(96512), &v331, 384);
														v379 = ib12153af08d061e4(cx, fp.wrapping_add(89088), v331, v373);
														(v382, v383, v384) = (v331, v379, a5);
														'l69: loop {
															'b77: {
																v385 = any(&v382);
																if v385 {
																	v390 = cne_r(v383, splat(4294967295u32 as u32));
																	v391 = and_r(v382, v390);
																	v392 = any(&v391);
																	if v392 {
																		'b84: {
																			v395 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v391, a0, splat(v33 as u32), v383, splat(2u32 as u32));
																			v396 = ne64(v395, v39);
																			v397 = v396;
																			v398 = bic_r(v391, v397);
																			v399 = any(&v398);
																			if v399 {
																				v402 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v398, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v404 = bsl_r(v398, lt64s(v402, splat64((0i64 as i64) as u64)), v396);
																				v407 = v404;
																				break 'b84;
																			} else {
																				v407 = v396;
																				break 'b84;
																			}
																		}
																		'b90: {
																			v410 = orr_r(v407, ceq_r(v383, v104));
																			v411 = and_r(v391, v410);
																			v412 = bic_r(v391, v411);
																			v413 = bic_r(v412, v330);
																			v414 = any(&v413);
																			if v414 {
																				v416 = i6bf9f808c95e2d9f(cx, fp.wrapping_add(89088), v413, a0, v33, v383, 4u32);
																				v417 = if1e6a2902c4f3f7e(cx, fp.wrapping_add(96768), v413, a0, splat(v33 as u32), v383, splat(3u32 as u32));
																				v418 = i9ea490103e6321d1(cx, fp.wrapping_add(89088), v413, a0, a3, a4, v39, v417);
																				(v425, v426, v427) = (v413, 0u32, v384);
																				'l89: loop {
																					v428 = any(&v425);
																					if v428 {
																						v431 = clt_r(splat(v426 as u32), v418);
																						v432 = and_r(v425, v431);
																						v433 = any(&v432);
																						if v433 {
																							v436 = fla((fp as u64).wrapping_add(87552), 8);
																							v437 = i1a0596f5bee28950(cx, fp.wrapping_add(89088), v432, splat64(a0 as u64), splat64(a1 as u64), a3, a4, v383, splat(v426 as u32), v436);
																							(v440, v441, v442) = (v432, 0u32, splat(if false { u32::MAX } else { 0 }));
																							'l97: loop {
																								'b102: {
																									v443 = any(&v440);
																									if v443 {
																										v453 = clt_r(splat(v441 as u32), a5);
																										v454 = and_r(v440, v453);
																										v455 = any(&v454);
																										if v455 {
																											'b107: {
																												v458 = v442;
																												v459 = bic_r(v454, v458);
																												v460 = any(&v459);
																												if v460 {
																													v463 = 8u32.wrapping_mul(v441);
																													v464 = add_r(v75, splat(v463 as u32));
																													v467 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v459, v464), 1);
																													v468 = ld64n((fp as u64).wrapping_add(87552) as u64);
																													v470 = bsl_r(v459, eq64(v467, v468), v442);
																													v473 = v470;
																													break 'b107;
																												} else {
																													v473 = v442;
																													break 'b107;
																												}
																											}
																											v474 = bsl_r(v454, v473, v442);
																											v475 = bic_r(v454, v330);
																											v476 = any(&v475);
																											if v476 {
																												v478 = v441.wrapping_add(1u32);
																												(v440, v441, v442) = (v475, v478, v474);
																												continue 'l97;
																											} else {
																												v445 = v474;
																												break 'b102;
																											}
																										} else {
																											v445 = v442;
																											break 'b102;
																										}
																									} else {
																										v445 = v442;
																										break 'b102;
																									}
																								}
																								'b108: {
																									v446 = bic_r(v432, v330);
																									v447 = ceq_r(v437, splat(6u32 as u32));
																									v448 = v447;
																									v449 = and_r(v446, v448);
																									v450 = any(&v449);
																									if v450 {
																										v482 = (((a1.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
																										v485 = bsl_r(v449, eq64(v416, splat64(((v482 as i64)) as u64)), v447);
																										v488 = v485;
																										break 'b108;
																									} else {
																										v488 = v447;
																										break 'b108;
																									}
																								}
																								'b115: {
																									v489 = v488;
																									v490 = and_r(v446, v489);
																									v491 = bic_r(v446, v489);
																									v493 = bsl_r(v490, add_r(v427, splat(1u32 as u32)), v427);
																									v494 = any(&v491);
																									if v494 {
																										'b116: {
																											v496 = ceq_r(v437, splat(1u32 as u32));
																											v497 = v496;
																											v498 = and_r(v491, v497);
																											v499 = ld64n((fp as u64).wrapping_add(87552) as u64);
																											v501 = and_r(v496, ne64(v499, v269));
																											v503 = and_r(v501, ceq_r(v445, R([vdupq_n_u32(0); 2])));
																											v504 = v503;
																											v505 = and_r(v491, v504);
																											v506 = any(&v505);
																											if v506 {
																												v512 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v513 = i2270d065a5ee337e(cx, fp.wrapping_add(89088), v505, a0, a1, a3, a4, v383, v512);
																												v514 = bsl_r(v505, v513, v503);
																												v517 = v514;
																												break 'b116;
																											} else {
																												v517 = v503;
																												break 'b116;
																											}
																										}
																										'b121: {
																											v518 = v517;
																											v519 = and_r(v491, v518);
																											v520 = any(&v519);
																											if v520 {
																												v522 = ld64n((fp as u64).wrapping_add(87552) as u64);
																												v523 = ib79a5722cddbee0e(cx, fp.wrapping_add(89088), v519, a0, a1, a3, a4, v39, v104, v383, v426, v522);
																												v525 = bsl_r(v519, ceq_r(v523, R([vdupq_n_u32(0); 2])), v517);
																												v528 = v525;
																												break 'b121;
																											} else {
																												v528 = v517;
																												break 'b121;
																											}
																										}
																										v529 = v528;
																										v530 = and_r(v491, v529);
																										v532 = bsl_r(v530, add_r(v493, splat(1u32 as u32)), v493);
																										v509 = v532;
																										break 'b115;
																									} else {
																										v509 = v493;
																										break 'b115;
																									}
																								}
																								v510 = any(&v446);
																								if v510 {
																									v534 = v426.wrapping_add(1u32);
																									(v425, v426, v427) = (v446, v534, v509);
																									continue 'l89;
																								} else {
																									v421 = v509;
																									break 'b90;
																								}
																							}
																						} else {
																							v421 = v427;
																							break 'b90;
																						}
																					} else {
																						v421 = v427;
																						break 'b90;
																					}
																				}
																			} else {
																				v421 = v384;
																				break 'b90;
																			}
																		}
																		v422 = bic_r(v391, v330);
																		v423 = any(&v422);
																		if v423 {
																			v537 = ib12153af08d061e4(cx, fp.wrapping_add(89088), v422, v373);
																			(v382, v383, v384) = (v422, v537, v421);
																			continue 'l69;
																		} else {
																			v387 = v421;
																			break 'b77;
																		}
																	} else {
																		v387 = v384;
																		break 'b77;
																	}
																} else {
																	v387 = v384;
																	break 'b77;
																}
															}
															if v332 {
																v541 = cgt_r(v387, splat(16u32 as u32));
																v542 = and_r(v331, v541);
																v543 = bsl_r(v542, splat(0u32 as u32), v329);
																v544 = orr_r(v330, v542);
																v545 = bic_r(v331, v544);
																v546 = any(&v545);
																if v546 {
																	v550 = add_r(v75, mul_r(splat(8u32 as u32), a5));
																	stg_u64_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v550, 1, v545, v269);
																	v554 = v267;
																	v555 = bic_r(v545, v554);
																	v557 = orr_r(v184, bsl_r(v555, splat(0u32 as u32), splat(8u32 as u32)));
																	v560 = orr_r(v557, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32((lo::<2, 4>(v151)).0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v562 = orr_r(v560, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v74.0[r], vdupq_n_s32((((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
																	v565 = bsl_r(v545, orr_r(v562, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v387.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))); r += 1; } R(_o) })), v543);
																	v95 = v565;
																	break 'b7;
																} else {
																	v95 = v543;
																	break 'b7;
																}
															} else {
																v95 = v329;
																break 'b7;
															}
														}
													} else {
														v95 = v329;
														break 'b7;
													}
												}
											} else {
												v95 = v284;
												break 'b7;
											}
										}
									} else {
										v95 = splat(0u32 as u32);
										break 'b7;
									}
								} else {
									v95 = splat(0u32 as u32);
									break 'b7;
								}
							} else {
								v95 = splat(0u32 as u32);
								break 'b7;
							}
						}
					} else {
						v95 = splat(0u32 as u32);
						break 'b7;
					}
				} else {
					v95 = splat(0u32 as u32);
					break 'b7;
				}
			}
		} else {
			v95 = splat(0u32 as u32);
			break 'b7;
		}
	}
	return v95;
}

/// `chains_names_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i373a817b70938242(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v30: R<2>;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u64;
	let mut v105: u32;
	let mut v106: bool;
	let mut v113: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v118: R<2>;
	let mut v123: u32;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v154: u64;
	let mut v157: R<4>;
	let mut v158: u64;
	let mut v160: R<4>;
	let mut v161: R<2>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v175: u32;
	let mut v183: u32;
	let mut v195: R<2>;
	let mut v229: u32;
	let mut v199: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v230: u64;
	let mut v231: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: u64;
	let mut v239: R<4>;
	let mut v240: u64;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v245: u32;
	let mut v247: u64;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v206: u32;
	let mut v210: u32;
	let mut v208: u32;
	let mut v221: u32;
	let mut v298: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v215: R<4>;
	let mut v216: u64;
	let mut v218: R<4>;
	let mut v219: R<2>;
	let mut v299: u32;
	let mut v303: u64;
	let mut v305: u32;
	let mut v306: u32;
	let mut v308: u32;
	let mut v310: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v327: u32;
	let mut v332: u32;
	let mut v340: u32;
	v30 = k;
	v78 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(7936);
	v81 = (fp as u64).wrapping_add(41472);
	ifda0216f638d56dc(cx, fp.wrapping_add(24576), v30, v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(7936), 176);
	v85 = (l64(v84)[first(&v30) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = ic2c17aa8155b9af3(cx, fp.wrapping_add(24576), v30, a27);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v91 = ib9bd12cf59c960a7(cx, fp.wrapping_add(24576), v30, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v78) as u64)).wrapping_mul(4u64)));
			v101 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v102 = a4.wrapping_add(v101);
			v103 = a5.wrapping_add(v101);
			v105 = (((v103.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v106 = (v105 != 0u32);
			if v106 {
				v113 = v106;
				break 'b5;
			} else {
				v110 = (((v103.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v111 = (v110 != 0u32);
				v113 = v111;
				break 'b5;
			}
		}
		if v113 {
			return ;
		} else {
			v118 = add_r(splat(a27.wrapping_sub(v91).wrapping_mul(8u32) as u32), a28);
			v123 = (((v102.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v125 = cge_r(v118, splat(v123 as u32));
			v126 = and_r(v30, v125);
			v127 = bic_r(v30, v126);
			v128 = any(&v127);
			if v128 {
				'b13: {
					v131 = (((v95.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v132 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v127, v80, v131);
					v134 = (((v95.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v135 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v127, v80, v134);
					v137 = (((v95.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v138 = if4efe24dd03617c6(cx, fp.wrapping_add(24576), v127, v80, v137);
					v139 = (fp as u64).wrapping_add(20480);
					core::ptr::write_bytes((v139 as u64) as *mut u8, 0, 16);
					(((v139 as u64)) as *mut u64).write_unaligned(v138);
					v142 = (fp as u64).wrapping_add(20488);
					v144 = (((v138.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					(((v142 as u64)) as *mut u32).write_unaligned(v144);
					if v128 {
						v148 = 0u32;
						'l12: loop {
							v150 = (((v135.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
							v152 = v150.wrapping_sub(33u32).wrapping_add(v148);
							v153 = (fp as u64).wrapping_add(21760);
							v154 = (fp as u64).wrapping_add(27136);
							i60b1dd0b21cbcd85(cx, fp.wrapping_add(24576), v127, v135, v152, v153.wrapping_sub(v154));
							v157 = fla((fp as u64).wrapping_add(21760), 24);
							v158 = (l64(v157)[first(&v127) & 7] as u64);
							core::ptr::copy((v158 as u64) as *const u8, (v153 as u64) as *mut u8, 24);
							v160 = i8e8dfc2b9544e1c2(cx, fp.wrapping_add(24576), v127, v153);
							v161 = icb121ce2c36c4a2a(cx, fp.wrapping_add(24576), v127, v139, v153, v160);
							v165 = v132.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v148)) as u64)));
							v167 = ceq_r(v161, splat(4294967295u32 as u32));
							v168 = bic_r(v127, v167);
							(((v165 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v168, v161, splat(0u32 as u32)))[last(&v127)] as u32));
							if v128 {
								v175 = v148.wrapping_add(1u32);
								if v128 {
									if ((v175 < 33u32)) {
										v148 = v175;
										continue 'l12;
									} else {
										break 'b13;
									}
								} else {
									break 'b13;
								}
							} else {
								break 'b13;
							}
						}
					} else {
						break 'b13;
					}
				}
				'b21: {
					if v128 {
						v183 = 0u32;
						'l20: loop {
							'b30: {
								if ((v183 != 0u32)) {
									if ((v183 != 111u32)) {
										'b39: {
											if ((v183 < 111u32)) {
												v206 = v183.wrapping_sub(1u32);
												v210 = v206;
												break 'b39;
											} else {
												v208 = v183.wrapping_sub(2u32);
												v210 = v208;
												break 'b39;
											}
										}
										v211 = (fp as u64).wrapping_add(22016);
										v212 = (fp as u64).wrapping_add(27136);
										i60b1dd0b21cbcd85(cx, fp.wrapping_add(24576), v127, v135, v210, v211.wrapping_sub(v212));
										v215 = fla((fp as u64).wrapping_add(22016), 24);
										v216 = (l64(v215)[first(&v127) & 7] as u64);
										core::ptr::copy((v216 as u64) as *const u8, (v211 as u64) as *mut u8, 24);
										v218 = i8e8dfc2b9544e1c2(cx, fp.wrapping_add(24576), v127, v211);
										v219 = icb121ce2c36c4a2a(cx, fp.wrapping_add(24576), v127, v139, v211, v218);
										v195 = v219;
										break 'b30;
									} else {
										v195 = splat(4294967295u32 as u32);
										break 'b30;
									}
								} else {
									v195 = splat(4294967295u32 as u32);
									break 'b30;
								}
							}
							v199 = v132.wrapping_add(((608u32.wrapping_add(4u32.wrapping_mul(v183)) as u64)));
							v201 = ceq_r(v195, splat(4294967295u32 as u32));
							v202 = bic_r(v127, v201);
							(((v199 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v202, v195, splat(0u32 as u32)))[last(&v127)] as u32));
							if v128 {
								v221 = v183.wrapping_add(1u32);
								if v128 {
									if ((v221 < 156u32)) {
										v183 = v221;
										continue 'l20;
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
				}
				'b32: {
					if v128 {
						v229 = 0u32;
						'l31: loop {
							'b43: {
								v230 = v135.wrapping_add(332u64);
								v231 = (((v230 as u64)) as *const u32).read_unaligned();
								v234 = v231.wrapping_sub(33u32).wrapping_sub(83u32).wrapping_add(v229);
								v235 = (fp as u64).wrapping_add(21760);
								v236 = (fp as u64).wrapping_add(27136);
								i60b1dd0b21cbcd85(cx, fp.wrapping_add(24576), v127, v135, v234, v235.wrapping_sub(v236));
								v239 = fla((fp as u64).wrapping_add(21760), 24);
								v240 = (l64(v239)[first(&v127) & 7] as u64);
								core::ptr::copy((v240 as u64) as *const u8, (v235 as u64) as *mut u8, 24);
								v242 = i8e8dfc2b9544e1c2(cx, fp.wrapping_add(24576), v127, v235);
								v243 = icb121ce2c36c4a2a(cx, fp.wrapping_add(24576), v127, v139, v235, v242);
								v245 = 1232u32.wrapping_add(16u32.wrapping_mul(v229));
								v247 = v132.wrapping_add(((v245 as u64)));
								v249 = ceq_r(v243, splat(4294967295u32 as u32));
								v250 = bic_r(v127, v249);
								(((v247 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v250, v243, splat(0u32 as u32)))[last(&v127)] as u32));
								if v128 {
									v298 = 0u32;
									'l42: loop {
										v299 = v245.wrapping_add(4u32);
										v303 = v132.wrapping_add(((v299.wrapping_add(4u32.wrapping_mul(v298)) as u64)));
										v305 = (((v135.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
										v306 = (((v230 as u64)) as *const u32).read_unaligned();
										v308 = 336u32.wrapping_add(4u32.wrapping_mul(v305));
										v310 = v308.wrapping_add(4u32.wrapping_mul(v306));
										v316 = (((v135.wrapping_add(((v308.wrapping_add(4u32.wrapping_mul(v306.wrapping_sub(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v318 = v310.wrapping_add(v316).wrapping_add(3u32);
										v320 = (v318 & ((!3u32)));
										v327 = (((v135.wrapping_add(((v320.wrapping_add(4u32.wrapping_mul(3u32.wrapping_mul(v229).wrapping_add(v298))) as u64))) as u64)) as *const u32).read_unaligned();
										(((v303 as u64)) as *mut u32).write_unaligned(v327);
										if v128 {
											v332 = v298.wrapping_add(1u32);
											if v128 {
												if ((v332 < 3u32)) {
													v298 = v332;
													continue 'l42;
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										} else {
											break 'b43;
										}
									}
								} else {
									break 'b43;
								}
							}
							if v128 {
								v340 = v229.wrapping_add(1u32);
								if v128 {
									if ((v340 < 83u32)) {
										v229 = v340;
										continue 'l31;
									} else {
										break 'b32;
									}
								} else {
									break 'b32;
								}
							} else {
								break 'b32;
							}
						}
					} else {
						break 'b32;
					}
				}
				(((v132.wrapping_add(484u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(488u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(492u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(504u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(544u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(552u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(560u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(568u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(572u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(576u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(588u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(592u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v132.wrapping_add(600u64) as u64)) as *mut u32).write_unaligned(0u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_head_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3771d04984892d50(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	ifda0216f638d56dc(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i4405edcdb8ec60ea(cx, fp.wrapping_add(27136), v53, v59);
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
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `phase_bloom_set`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i378551b75fc089ec(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) {
	let mut v3: R<2>;
	let mut v17: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v64: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v77: R<2>;
	v3 = k;
	v17 = add64(a2, splat64(24u64 as u64));
	v18 = lda_u32(v17, v3);
	v19 = { let w0 = words2(a3); let w1 = words2(v18); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) };
	v20 = add64(a0, splat64(184u64 as u64));
	v21 = lda_u64(v20, v3);
	v22 = i81bbcc5bd6a96492(cx, fp.wrapping_add(18944), v3, v21, v19);
	v23 = lda_u32(v17, v3);
	v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(mul_r(v23, splat(10u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	(v28, v29) = (v3, splat(1u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v53 = clt_r(v29, v26);
				v54 = and_r(v28, v53);
				v55 = any(&v54);
				if v55 {
					v59 = bsl_r(v54, mul_r(v29, splat(2u32 as u32)), v29);
					(v28, v29) = (v54, v59);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v32 = add64(a2, splat64(40u64 as u64));
			v33 = lda_u64(v20, v3);
			v34 = lda_u32(v17, v3);
			v36 = i9c6f0649e10fe75a(cx, fp.wrapping_add(18944), v3, v32, v33, v22, ({ let w0 = words2(a3); let w1 = words2(v34); let mut _o = [0u32; 8]; let mut _m = bits(&v3); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs2(_o) }));
			v37 = if7882998a59e021b(cx, fp.wrapping_add(18944), v3, 0u64, splat(0u32 as u32), v36);
			v38 = lda_u64(v20, v3);
			v39 = mul_r(v19, v29);
			v41 = lo::<2, 4>(shr64(v36, (32u64 as u32) % 64));
			v45 = icc437114c47ca485(cx, fp.wrapping_add(18944), v3, a1, v38, v29, add_r(v39, and_r(v41, sub_r(v29, splat(1u32 as u32)))));
			v46 = lo::<2, 4>(v37);
			v48 = cne_r(v46, splat(0u32 as u32));
			v49 = and_r(v3, v48);
			v50 = any(&v49);
			if v50 {
				{ let mut b = bits(&v49); if b != 0 { let a = l64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2])))); let xs = words2(v46);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
				break 'b9;
			} else {
				break 'b9;
			}
		}
		v68 = lo::<2, 4>(shr64(v37, (32u64 as u32) % 64));
		v70 = cne_r(v68, splat(0u32 as u32));
		v71 = and_r(v3, v70);
		v72 = any(&v71);
		if v72 {
			{ let mut b = bits(&v71); if b != 0 { let a = l64(add64(add64(a1, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(4u64 as u64))); let xs = words2(v68);  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_or((xs[j] as u32), Relaxed); } } }
			return ;
		} else {
			return ;
		}
	}
}

/// `seq_b`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i379e8c6fc520fae9(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u64) {
	let mut v0: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<4>;
	v0 = k;
	v26 = (((a0 as u64)) as *const u64).read_unaligned();
	v28 = (((a0.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
	v30 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	v32 = (((a0.wrapping_add(96u64) as u64)) as *const u32).read_unaligned();
	v34 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v36 = (((a0.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
	v38 = ceq_r(a2, splat(0u32 as u32));
	v39 = bic_r(v0, v38);
	v40 = bsl_r(v39, splat(4u32 as u32), splat(3u32 as u32));
	v48 = add_r(add_r(splat(v30 as u32), mul_r(add_r(mul_r(add_r(mul_r(add_r(splat(v28 as u32), a1), splat(v32 as u32)), splat(0u32 as u32)), splat(6u32 as u32)), splat(0u32 as u32)), splat(128u32 as u32))), splat(56u32 as u32));
	v51 = ldg_u32_o((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v0, v48), 1);
	v52 = add_r(v51, a2);
	v58 = add_r(splat(v34 as u32), mul_r(add_r(mul_r(add_r(mul_r(splat(2u32 as u32), a1), a2), splat(v36 as u32)), splat(0u32 as u32)), splat(64u32 as u32)));
	v59 = fla((fp as u64).wrapping_add(5120), 32);
	v60 = add64(splat64(a3 as u64), v59);
	stj_u32(v0, v40, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a2, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, a1, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v52, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(20u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, v58, |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	stj_u32(v0, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(5120).wrapping_add((a3 as u64)).wrapping_add(28u64)).wrapping_add(j as u64 * 32)) as *mut u8);
	return ;
}

/// `sk_remove`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37a09f96fbaa043d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) {
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v30: u64;
	let mut v28: u64;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v39: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v46: R<2>;
	let mut v47: i64;
	let mut v50: u64;
	let mut v53: u64;
	let mut v54: u64;
	let mut v72: u64;
	let mut v77: u64;
	let mut v80: R<4>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: u64;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v215: R<2>;
	let mut v125: u32;
	let mut v126: u64;
	let mut v134: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v142: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v147: u64;
	let mut v149: i64;
	let mut v163: bool;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v166: i64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v172: u64;
	let mut v205: u32;
	let mut v180: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v175: u64;
	let mut v176: u32;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u64;
	let mut v185: u8;
	let mut v177: u64;
	let mut v178: u32;
	'b3: {
		v9 = k;
		v24 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((a2 < v24)) {
			v30 = a2;
			break 'b3;
		} else {
			v28 = (((a0 as u64)) as *const u64).read_unaligned();
			v30 = v28;
			break 'b3;
		}
	}
	if ((v30 == 0u64)) {
		return ;
	} else {
		v35 = i54b83b1546fc88d9(cx, fp.wrapping_add(4096), v9, 0u64, 0u32, a1);
		v37 = lo::<2, 4>(shr64(v35, (56u64 as u32) % 64));
		v39 = orr_r(shl64(v35, (8u64 as u32) % 64), splat64(128u64 as u64));
		(v41, v42, v43) = (v9, v39, splat(0u32 as u32));
		'l6: loop {
			'b11: {
				v44 = any(&v41);
				if v44 {
					v59 = eq64(and_r(v42, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
					v60 = and_r(v41, v59);
					v61 = any(&v60);
					if v61 {
						v65 = bsl_w(v60, shl64(v42, (1u64 as u32) % 64), v42);
						v67 = bsl_r(v60, add_r(v43, splat(1u32 as u32)), v43);
						(v41, v42, v43) = (v60, v65, v67);
						continue 'l6;
					} else {
						break 'b11;
					}
				} else {
					break 'b11;
				}
			}
			v46 = add_r(v43, splat(1u32 as u32));
			v47 = (v30 as i64);
			i4141ae286833ff9b(cx, fp.wrapping_add(3072), v9, a0, v35, v47.wrapping_neg());
			v50 = (((a0 as u64)) as *const u64).read_unaligned();
			(((a0 as u64)) as *mut u64).write_unaligned(v50.wrapping_sub(v30));
			v53 = a0.wrapping_add(8u64);
			v54 = (((v53 as u64)) as *const u64).read_unaligned();
			if ((v54 == 2u64)) {
				ie967876e09fee560(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
				return ;
			} else {
				v72 = (((v53 as u64)) as *const u64).read_unaligned();
				if ((v72 == 1u64)) {
					i1bebbc09aa13fff6(cx, fp.wrapping_add(3072), v9, a0, a1, v30);
					return ;
				} else {
					v77 = (((v53 as u64)) as *const u64).read_unaligned();
					if ((v77 == 0u64)) {
						v80 = ie19ea14ffbea8873(cx, fp.wrapping_add(3072), v9, a0, a1, v47);
						v82 = ne64(v80, splat64((0i64 as i64) as u64));
						v83 = and_r(v9, v82);
						v84 = bic_r(v9, v83);
						v85 = any(&v84);
						if v85 {
							'b25: {
								if v85 {
									v125 = 0u32;
									'l24: loop {
										v126 = a0.wrapping_add(80u64);
										(((v126.wrapping_add(((v125 as u64))) as u64)) as *mut u8).write_unaligned(0u8);
										if v85 {
											v134 = v125.wrapping_add(1u32);
											if v85 {
												if ((v134 < 256u32)) {
													v125 = v134;
													continue 'l24;
												} else {
													break 'b25;
												}
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									}
								} else {
									break 'b25;
								}
							}
							if v85 {
								v152 = a0.wrapping_add(16u64);
								v153 = (((v152 as u64)) as *const u64).read_unaligned();
								if ((0u64 < v153)) {
									(v142, v143) = (v84, 0u32);
									'l36: loop {
										'b39: {
											v144 = a0.wrapping_add(1360u64);
											v147 = v144.wrapping_add((((v143 as u64)).wrapping_mul(16u64)));
											v149 = (((base_on(&v142, (v147.wrapping_add(8u64) as u64)) as u64)) as *const i64).read_unaligned();
											if ((v149 <= (0i64 as i64))) {
												break 'b39;
											} else {
												v163 = any(&v142);
												if v163 {
													'b50: {
														v166 = (((v147.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
														v168 = ic284b7d0f97dad70(cx, fp.wrapping_add(4096), v142, 0u64, 0u32, ((v166 as u64)));
														v170 = (v168.wrapping_shr(56u64 as u32) as u32);
														v172 = (v168.wrapping_shl(8u64 as u32) | 128u64);
														if v163 {
															if ((((v172 & 9223372036854775808u64)) == 0u64)) {
																(v175, v176) = (v172, 0u32);
																'l53: loop {
																	v177 = v175.wrapping_shl(1u64 as u32);
																	v178 = v176.wrapping_add(1u32);
																	if v163 {
																		if ((((v177 & 9223372036854775808u64)) == 0u64)) {
																			(v175, v176) = (v177, v178);
																			continue 'l53;
																		} else {
																			v180 = v178;
																			break 'b50;
																		}
																	} else {
																		v180 = v178;
																		break 'b50;
																	}
																}
															} else {
																v180 = 0u32;
																break 'b50;
															}
														} else {
															v180 = 0u32;
															break 'b50;
														}
													}
													v181 = v180.wrapping_add(1u32);
													v182 = a0.wrapping_add(80u64);
													v184 = v182.wrapping_add(((v170 as u64)));
													v185 = (((v184 as u64)) as *const u8).read_unaligned();
													if ((v181 > ((v185 as u32)))) {
														(((v184 as u64)) as *mut u8).write_unaligned(((v181 as u8)));
														break 'b39;
													} else {
														break 'b39;
													}
												} else {
													break 'b39;
												}
											}
										}
										v159 = bic_r(v142, v83);
										v160 = any(&v159);
										if v160 {
											v205 = v143.wrapping_add(1u32);
											if v160 {
												v208 = (v205 as u64);
												v209 = (((v152 as u64)) as *const u64).read_unaligned();
												if ((v208 < v209)) {
													(v142, v143) = (v159, v205);
													continue 'l36;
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
					} else {
						v87 = mul_r(v37, splat(32u32 as u32));
						v89 = clt_r(v46, splat(32u32 as u32));
						v90 = bic_r(v9, v89);
						v91 = bsl_r(v90, splat(32u32 as u32), v46);
						v93 = sub_r(add_r(v87, v91), splat(1u32 as u32));
						v94 = a0.wrapping_add(51536u64);
						v97 = add64(splat64(v94 as u64), mul64(cat_w(v93, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
						v98 = ld_u32((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v9, v93), 4);
						v99 = (v30 as u32);
						v101 = cgt_r(v98, splat(v99 as u32));
						v102 = and_r(v9, v101);
						v103 = bic_r(v9, v101);
						v104 = ld_u32(base_on(&v102, 0u64.wrapping_add((v94 as u64))), ix_on(v102, v93), 4);
						{ let i = words2(v93); stj_u32(v9, bsl_r(v103, splat(0u32 as u32), sub_r(v104, splat(v99 as u32))), |j| ((0u64.wrapping_add((v94 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
						v108 = ld_u32((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v9, v93), 4);
						v109 = ceq_r(v108, splat(0u32 as u32));
						v110 = v109;
						v111 = and_r(v9, v110);
						v112 = a0.wrapping_add(80u64);
						v114 = add64(splat64(v112 as u64), cat_w(v37, R([vdupq_n_u32(0); 2])));
						v115 = ld_u8(base_on(&v111, 0u64.wrapping_add((v112 as u64))), ix_on(v111, v37), 1);
						v119 = and_r(v109, cge_r(v91, v115));
						v120 = and_r(v9, v119);
						v121 = any(&v120);
						if v121 {
							v215 = i542e9ec2627063fc(cx, fp.wrapping_add(3072), v120, a0, v37);
							{ let i = words2(v37); stj_u8(v120, v215, |j| ((0u64.wrapping_add((v112 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							return ;
						} else {
							return ;
						}
					}
				}
			}
		}
	}
}

/// `keys_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37c2d5f43ea20e27(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64) {
	let mut v2: R<2>;
	let mut v19: R<4>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v49: R<4>;
	let mut v51: u32;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v108: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v62: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: R<2>;
	let mut v74: u32;
	let mut v75: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v111: bool;
	let mut v76: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v113: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v78: R<2>;
	let mut v105: u32;
	let mut v121: R<4>;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v138: R<2>;
	let mut v139: u32;
	let mut v140: R<2>;
	let mut v91: R<4>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v135: u32;
	let mut v141: bool;
	let mut v102: u32;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v143: R<2>;
	let mut v171: R<4>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v144: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v180: R<4>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v197: u32;
	v2 = k;
	v19 = add64(a0, splat64(184u64 as u64));
	v20 = lda_u64(v19, v2);
	v22 = lda_u32_o(add64(v20, splat64(0u64 as u64)), v2);
	v23 = lda_u64(v19, v2);
	v25 = lda_u32_o(add64(v23, splat64(24u64 as u64)), v2);
	(v27, v28, v29, v30) = (v2, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v31 = any(&v27);
			if v31 {
				v44 = clt_r(splat(v28 as u32), v25);
				v45 = and_r(v27, v44);
				v46 = any(&v45);
				if v46 {
					'b11: {
						v49 = lda_u64(v19, v45);
						v51 = 64u32.wrapping_add(v28.wrapping_mul(16u32));
						v54 = lda_u32(add64(v49, splat64(((v51 as u64)) as u64)), v45);
						v56 = cne_r(v54, splat(8u32 as u32));
						v57 = and_r(v45, v56);
						v58 = bic_r(v45, v57);
						v59 = any(&v58);
						if v59 {
							v62 = lda_u64(v19, v58);
							v66 = lda_u32(add64(v62, splat64(((v51.wrapping_add(4u32) as u64)) as u64)), v58);
							v67 = ceq_r(v66, v22);
							(v73, v74, v75) = (v58, 0u32, v67);
							'l10: loop {
								'b23: {
									v76 = any(&v73);
									if v76 {
										v86 = and_r(clt_r(splat(v74 as u32), v66), v75);
										v87 = and_r(v73, v86);
										v88 = any(&v87);
										if v88 {
											v91 = lda_u64(v19, v87);
											v96 = lda_u8(add64(v91, splat64(((v51.wrapping_add(8u32).wrapping_add(v74) as u64)) as u64)), v87);
											v99 = bsl_r(v87, ceq_r(v96, splat(v74 as u32)), v75);
											if v88 {
												v102 = v74.wrapping_add(1u32);
												(v73, v74, v75) = (v87, v102, v99);
												continue 'l10;
											} else {
												v78 = v99;
												break 'b23;
											}
										} else {
											v78 = v75;
											break 'b23;
										}
									} else {
										v78 = v75;
										break 'b23;
									}
								}
								v80 = bsl_r(v58, orr_r(v29, v78), v29);
								v82 = bsl_r(v58, add_r(v30, splat(1u32 as u32)), v30);
								(v70, v71) = (v80, v82);
								break 'b11;
							}
						} else {
							(v70, v71) = (v29, v30);
							break 'b11;
						}
					}
					if v46 {
						v105 = v28.wrapping_add(1u32);
						(v27, v28, v29, v30) = (v45, v105, v70, v71);
						continue 'l1;
					} else {
						(v33, v34) = (v71, v70);
						break 'b6;
					}
				} else {
					(v33, v34) = (v30, v29);
					break 'b6;
				}
			} else {
				(v33, v34) = (v30, v29);
				break 'b6;
			}
		}
		v35 = cle_r(v22, splat(8u32 as u32));
		v38 = and_r(v35, ceq_r(v34, R([vdupq_n_u32(0); 2])));
		v39 = and_r(v2, v38);
		v41 = bsl_r(v39, add_r(v33, splat(1u32 as u32)), v33);
		(v108, v109, v110) = (v2, 0u32, v41);
		'l9: loop {
			'b20: {
				v111 = any(&v108);
				if v111 {
					v116 = clt_r(splat(v109 as u32), v25);
					v117 = and_r(v108, v116);
					v118 = any(&v117);
					if v118 {
						v121 = lda_u64(v19, v117);
						v126 = lda_u32(add64(v121, splat64(((64u32.wrapping_add(v109.wrapping_mul(16u32)) as u64)) as u64)), v117);
						v129 = cne_r(and_r(v126, splat(1u32 as u32)), splat(0u32 as u32));
						v130 = and_r(v117, v129);
						v132 = bsl_r(v130, add_r(v110, splat(1u32 as u32)), v110);
						if v118 {
							v135 = v109.wrapping_add(1u32);
							(v108, v109, v110) = (v117, v135, v132);
							continue 'l9;
						} else {
							v113 = v132;
							break 'b20;
						}
					} else {
						v113 = v110;
						break 'b20;
					}
				} else {
					v113 = v110;
					break 'b20;
				}
			}
			(v138, v139, v140) = (v2, 0u32, splat(0u32 as u32));
			'l26: loop {
				'b33: {
					v141 = any(&v138);
					if v141 {
						v166 = clt_r(splat(v139 as u32), v25);
						v167 = and_r(v138, v166);
						v168 = any(&v167);
						if v168 {
							'b36: {
								v171 = lda_u64(v19, v167);
								v173 = lda_u32(add64(v171, splat64(12u64 as u64)), v167);
								v174 = cne_r(v173, splat(0u32 as u32));
								v175 = v174;
								v176 = and_r(v167, v175);
								v177 = any(&v176);
								if v177 {
									v180 = lda_u64(v19, v176);
									v185 = lda_u32(add64(v180, splat64(((64u32.wrapping_add(v139.wrapping_mul(16u32)) as u64)) as u64)), v176);
									v187 = bsl_r(v176, ceq_r(v185, splat(32u32 as u32)), v174);
									v190 = v187;
									break 'b36;
								} else {
									v190 = v174;
									break 'b36;
								}
							}
							v191 = v190;
							v192 = bic_r(v167, v191);
							v195 = bsl_r(v167, add_r(v140, bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32))), v140);
							if v168 {
								v197 = v139.wrapping_add(1u32);
								(v138, v139, v140) = (v167, v197, v195);
								continue 'l26;
							} else {
								v143 = v195;
								break 'b33;
							}
						} else {
							v143 = v140;
							break 'b33;
						}
					} else {
						v143 = v140;
						break 'b33;
					}
				}
				v144 = lda_u64(v19, v2);
				v146 = lda_u32_o(add64(v144, splat64(12u64 as u64)), v2);
				v148 = ceq_r(v146, splat(3u32 as u32));
				v149 = bic_r(v2, v148);
				v151 = add_r(v143, bsl_r(v149, splat(0u32 as u32), v22));
				v152 = fla((fp as u64).wrapping_add(9728), 20);
				v153 = add64(splat64(a1 as u64), v152);
				stj_u32(v2, v113, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v41, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(4u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v151, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v143, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(12u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				stj_u32(v2, v33, |j| (((fp as u64).wrapping_add(9728).wrapping_add((a1 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 20)) as *mut u8);
				return ;
			}
		}
	}
}

/// `enc_dict`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i37ca75b5e2d362d4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v17: i64;
	let mut v19: bool;
	let mut v21: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v73: u64;
	'b3: {
		v3 = k;
		v16 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const i64).read_unaligned();
		v19 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v21 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v23 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v24 = (fp as u64).wrapping_add(8192);
		v25 = (fp as u64).wrapping_add(17920);
		i6d01dd3ca9ff9a08(cx, fp.wrapping_add(15360), v3, v16, v17, v24.wrapping_sub(v25));
		if v19 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v16 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v21 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v23)) {
					v57 = (fp as u64).wrapping_add(13312);
					v58 = a2.wrapping_add(v57);
					core::ptr::copy((v24 as u64) as *const u8, (v58 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v24 as u64)) as *mut u32).write_unaligned(5u32);
					v62 = (fp as u64).wrapping_add(8196);
					(((v62 as u64)) as *mut u32).write_unaligned(v21);
					v64 = (fp as u64).wrapping_add(8200);
					(((v64 as u64)) as *mut u32).write_unaligned(v41);
					v66 = (fp as u64).wrapping_add(8204);
					(((v66 as u64)) as *mut u32).write_unaligned(a1);
					v68 = (fp as u64).wrapping_add(8240);
					(((v68 as u64)) as *mut u64).write_unaligned(v47);
					v70 = (fp as u64).wrapping_add(8248);
					(((v70 as u64)) as *mut u64).write_unaligned(v53);
					v72 = (fp as u64).wrapping_add(13312);
					v73 = a2.wrapping_add(v72);
					core::ptr::copy((v24 as u64) as *const u8, (v73 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v29 = (fp as u64).wrapping_add(13312);
	v30 = a2.wrapping_add(v29);
	core::ptr::copy((v24 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `rl_cell`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i3814d3a71000b857(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v73: u64;
	let mut v29: u64;
	let mut v72: u64;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: bool;
	let mut v51: u32;
	let mut v42: u32;
	let mut v43: R<4>;
	let mut v74: u64;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	'b3: {
		v1 = k;
		v18 = i920ed6b2c97e4ebe(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = i5f3e965d2d8b05fb(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = fla((fp as u64).wrapping_add(7168), 4);
					v73 = (fp as u64).wrapping_add(7168);
					v29 = ((v26 as u64)).wrapping_mul(8u64);
					v72 = v29.wrapping_shl(5u64 as u32);
					v30 = add64(v27, splat64(v72 as u64));
					v32 = i5f3e965d2d8b05fb(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					{ let v: R<4> = v32; let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(7168).wrapping_add((v72 as u64))).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
					v34 = any(&v1);
					if v34 {
						v51 = v26.wrapping_add(1u32);
						if v34 {
							if ((v51 < 4u32)) {
								v26 = v51;
								continue 'l4;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = fla((fp as u64).wrapping_add(8192), 4);
				v74 = (fp as u64).wrapping_add(8192);
				v44 = ia0d5f34aa03c4f55(cx, fp.wrapping_add(9216), v1, splat64(a0 as u64), splat(v42 as u32), v73, v74);
				v46 = ceq_r(v44, R([vdupq_n_u32(0); 2]));
				v47 = and_r(v1, v46);
				v48 = bic_r(v1, v47);
				v49 = any(&v48);
				if v49 {
					v59 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8192)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v60 = i84933b8803f657d7(cx, fp.wrapping_add(9216), v48, a0, v59);
					v61 = fla((fp as u64).wrapping_add(8320), 4);
					v62 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(8320)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v66 = lda_u32_o(add64(v60, cat_w(add_r(v62, splat(324u32 as u32)), R([vdupq_n_u32(0); 2]))), v48);
					v68 = bsl_w(v48, cat_w(v66, R([vdupq_n_u32(0); 2])), splat64((0i64 as i64) as u64));
					v24 = v68;
					break 'b3;
				} else {
					v24 = splat64((0i64 as i64) as u64);
					break 'b3;
				}
			}
		}
	}
	return v24;
}

