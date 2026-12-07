//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `replaced_one`, called.
pub(super) unsafe extern "C" fn if204b5aa0935d873(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32, a6: u64, a7_0: uint32x4_t, a7_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a7 = R([a7_0, a7_1]);
	let mut v2: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<2>;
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
	let mut v158: R<2>;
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
	let mut v118: R<2>;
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
	let mut v388: R<2>;
	let mut v326: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v273: u64;
	let mut v274: R<2>;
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
	let mut v346: R<2>;
	let mut v336: R<2>;
	let mut v337: R<4>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v359: u32;
	'b5: {
		v2 = k;
		v19 = a2.wrapping_add(600u64);
		v20 = (((v19 as u64)) as *const u64).read_unaligned();
		v21 = mul_r(splat(4u32 as u32), a3);
		v22 = cat_w(v21, R([vdupq_n_u32(0); 2]));
		v26 = ld_u32((0u64.wrapping_add((v20 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v2, v21), 1);
		v28 = ceq_r(v26, splat((0i64 as i32) as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (((v19 as u64)) as *const u64).read_unaligned();
				v37 = ld_u32((0u64.wrapping_add((v33 as u64)).wrapping_add((a2 as u64))) as *const u8, ix_on(v30, v21), 1);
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
									v61 = fla((fp as u64).wrapping_add(7680), 368);
									v62 = fla((fp as u64).wrapping_add(19456), 368);
									v63 = (fp as u64).wrapping_add(19456);
									v64 = (fp as u64).wrapping_add(62976);
									if1d365d366996b76(cx, fp.wrapping_add(44032), v40[0], v40[1], a0, a1, a2, a3[0], a3[1], a5, v63.wrapping_sub(v64));
									cpyb((fp as u64).wrapping_add(7680), (fp as u64).wrapping_add(19456), &v40, 368);
									v68 = ib2fa988c16469591(cx, fp.wrapping_add(44032), v40[0], v40[1], v61[0], v61[1], v61[2], v61[3]);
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
														v87 = i8d6b69e3491b29b1(cx, fp.wrapping_add(44032), v83[0], v83[1], a0, a1, v72[0], v72[1], a2, a3[0], a3[1], a5);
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
																					v108 = add_r(a7, v73);
																					v109 = { let c0: R<2> = splat(a1 as u32); let c1: R<2> = splat(v107 as u32); if2696be006aa24a7(cx, fp.wrapping_add(44032), v106[0], v106[1], a0, c0[0], c0[1], v72[0], v72[1], c1[0], c1[1]) };
																					i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v106[0], v106[1], a6, v108[0], v108[1], v107, v109[0], v109[1], v109[2], v109[3]);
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
																	v115 = add_r(a7, v73);
																	v117 = (((base_on(&v114, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v118 = mul_r(splat(4u32 as u32), v115);
																	{ let i = words2(v118); stj_u32(v114, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v117 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i87b854292e080df3(cx, fp.wrapping_add(45568), v114[0], v114[1], a6, v115[0], v115[1], (-1i64 as i32));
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
														v139 = ib2fa988c16469591(cx, fp.wrapping_add(44032), v97[0], v97[1], v61[0], v61[1], v61[2], v61[3]);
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
											v153 = ie1691c7da75cbff1(cx, fp.wrapping_add(44032), v51[0], v51[1], a2, a3[0], a3[1], v152);
											i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v51[0], v51[1], a6, a7[0], a7[1], v152, v153[0], v153[1], v153[2], v153[3]);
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
							v158 = mul_r(splat(4u32 as u32), a7);
							stg_u32_o((0u64.wrapping_add((v157 as u64)).wrapping_add((a6 as u64))) as *mut u8, v158, 1, v51, splat((1i64 as i32) as u32));
							i87b854292e080df3(cx, fp.wrapping_add(45568), v51[0], v51[1], a6, a7[0], a7[1], (1i64 as i32));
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
						v179 = fla((fp as u64).wrapping_add(7424), 368);
						v180 = fla((fp as u64).wrapping_add(19200), 368);
						v181 = (fp as u64).wrapping_add(19200);
						v182 = (fp as u64).wrapping_add(62976);
						if1d365d366996b76(cx, fp.wrapping_add(44032), v51[0], v51[1], a0, a1, a2, a3[0], a3[1], a5, v181.wrapping_sub(v182));
						cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(19200), &v51, 368);
						v186 = ib2fa988c16469591(cx, fp.wrapping_add(44032), v51[0], v51[1], v179[0], v179[1], v179[2], v179[3]);
						(v189, v190, v191, v192) = (v51, v186, v50, v49);
						'l28: loop {
							'b42: {
								v193 = any(&v189);
								if v193 {
									v201 = cne_r(v190, splat(4294967295u32 as u32));
									v202 = and_r(v189, v201);
									v203 = any(&v202);
									if v203 {
										v206 = i8d6b69e3491b29b1(cx, fp.wrapping_add(44032), v202[0], v202[1], a0, a1, v190[0], v190[1], a2, a3[0], a3[1], a4);
										v207 = v206;
										v208 = and_r(v202, v207);
										v209 = bsl_r(v208, splat(0u32 as u32), v191);
										v210 = orr_r(v192, v208);
										v211 = bic_r(v202, v210);
										v212 = any(&v211);
										if v212 {
											v215 = ib2fa988c16469591(cx, fp.wrapping_add(44032), v211[0], v211[1], v179[0], v179[1], v179[2], v179[3]);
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
										v221 = fla((fp as u64).wrapping_add(31232), 368);
										v222 = (fp as u64).wrapping_add(31232);
										if1d365d366996b76(cx, fp.wrapping_add(44032), v197[0], v197[1], a0, a1, a2, a3[0], a3[1], a5, v222.wrapping_sub(v182));
										cpyb((fp as u64).wrapping_add(7424), (fp as u64).wrapping_add(31232), &v197, 368);
										v226 = ib2fa988c16469591(cx, fp.wrapping_add(44032), v197[0], v197[1], v179[0], v179[1], v179[2], v179[3]);
										(v232, v233, v234) = (v197, v226, splat(0u32 as u32));
										'l66: loop {
											v235 = any(&v232);
											if v235 {
												v238 = cne_r(v233, splat(4294967295u32 as u32));
												v239 = and_r(v232, v238);
												v240 = any(&v239);
												if v240 {
													'b92: {
														v243 = i8d6b69e3491b29b1(cx, fp.wrapping_add(44032), v239[0], v239[1], a0, a1, v233[0], v233[1], a2, a3[0], a3[1], a5);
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
																					v264 = add_r(a7, v234);
																					v265 = i56aa21fd85eda3c0(cx, fp.wrapping_add(44032), v262[0], v262[1], a0, a1, v233[0], v233[1], v263);
																					i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v262[0], v262[1], a6, v264[0], v264[1], v263, v265[0], v265[1], v265[2], v265[3]);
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
																	v271 = add_r(a7, v234);
																	v273 = (((base_on(&v270, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v274 = mul_r(splat(4u32 as u32), v271);
																	{ let i = words2(v274); stj_u32(v270, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v273 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i87b854292e080df3(cx, fp.wrapping_add(45568), v270[0], v270[1], a6, v271[0], v271[1], (-1i64 as i32));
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
														v295 = ib2fa988c16469591(cx, fp.wrapping_add(44032), v253[0], v253[1], v179[0], v179[1], v179[2], v179[3]);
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
												v299 = (fp as u64).wrapping_add(49920);
												v300 = (fp as u64).wrapping_add(61952);
												i494f3c76fea64db8(cx, fp.wrapping_add(53248), v197[0], v197[1], a0, a1, v299.wrapping_sub(v300));
												v303 = fla((fp as u64).wrapping_add(49920), 80);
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
														v313 = ib424edc477e25ee1(cx, fp.wrapping_add(44032), v197[0], v197[1], a0, a1, v311);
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
																					v336 = add_r(a7, v312);
																					v337 = iffca1ac7ad1ed13a(cx, fp.wrapping_add(44032), v334[0], v334[1], a0, a1, v311, v335);
																					i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v334[0], v334[1], a6, v336[0], v336[1], v335, v337[0], v337[1], v337[2], v337[3]);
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
																	v343 = add_r(a7, v312);
																	v345 = (((base_on(&v342, (a6.wrapping_add(600u64) as u64)) as u64)) as *const u64).read_unaligned();
																	v346 = mul_r(splat(4u32 as u32), v343);
																	{ let i = words2(v346); stj_u32(v342, splat((-1i64 as i32) as u32), |j| ((0u64.wrapping_add((v345 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	i87b854292e080df3(cx, fp.wrapping_add(45568), v342[0], v342[1], a6, v343[0], v343[1], (-1i64 as i32));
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
														v381 = add_r(a7, v229);
														v382 = ie1691c7da75cbff1(cx, fp.wrapping_add(44032), v197[0], v197[1], a2, a3[0], a3[1], v380);
														i66de3f004b0ce84b(cx, fp.wrapping_add(44032), v197[0], v197[1], a6, v381[0], v381[1], v380, v382[0], v382[1], v382[2], v382[3]);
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
										v385 = add_r(a7, v229);
										v387 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
										v388 = mul_r(splat(4u32 as u32), v385);
										stg_u32_o((0u64.wrapping_add((v387 as u64)).wrapping_add((a6 as u64))) as *mut u8, v388, 1, v197, splat((1i64 as i32) as u32));
										i87b854292e080df3(cx, fp.wrapping_add(45568), v197[0], v197[1], a6, v385[0], v385[1], (1i64 as i32));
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

/// `merge_stats_items`'s chunk of every lane.
pub(super) unsafe fn if2183da6e56ba3ab(cx: Cx) {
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
	i3a50e35afae70212(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ic_data`, called.
pub(super) unsafe extern "C" fn if2266261b7333192(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i42c062d588453db8(cx, fp.wrapping_add(0), v3[0], v3[1], v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `ix_of`, called.
pub(super) unsafe extern "C" fn if252e3ad947c65c3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v29: u32;
	let mut v33: u32;
	let mut v36: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	'b4: {
		v1 = k;
		v14 = (fp as u64).wrapping_add(7168);
		v15 = (fp as u64).wrapping_add(16384);
		v16 = (fp as u64).wrapping_add(44032);
		ib68f0ded0148774c(cx, fp.wrapping_add(34304), v1[0], v1[1], a0, v15.wrapping_sub(v16));
		core::ptr::copy((v15 as u64) as *const u8, (v14 as u64) as *mut u8, 20);
		v21 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		v23 = v14.wrapping_add(40u64);
		v24 = (fp as u64).wrapping_add(17152);
		v25 = (fp as u64).wrapping_add(51712);
		i7bfe3ef8da0b9cd0(cx, fp.wrapping_add(34304), v1[0], v1[1], a0, a1, v24.wrapping_sub(v25));
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 248);
		v29 = i2f241aba377c076d(cx, fp.wrapping_add(34304), v1[0], v1[1], v23);
		v33 = (((a1.wrapping_add(((v22.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v29)) {
			v36 = 1u32;
			'l3: loop {
				v37 = v36.wrapping_mul(2u32);
				v38 = any(&v1);
				if v38 {
					if ((v37 < v29)) {
						v36 = v37;
						continue 'l3;
					} else {
						v40 = v37;
						break 'b4;
					}
				} else {
					v40 = v37;
					break 'b4;
				}
			}
		} else {
			v40 = 1u32;
			break 'b4;
		}
	}
	v41 = (fp as u64).wrapping_add(25088);
	v42 = a2.wrapping_add(v41);
	v43 = v42.wrapping_add(0u64);
	v44 = v14.wrapping_add(0u64);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 20);
	v46 = v42.wrapping_add(40u64);
	core::ptr::copy((v23 as u64) as *const u8, (v46 as u64) as *mut u8, 248);
	(((v42.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v22);
	(((v42.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v29);
	(((v42.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v33);
	(((v42.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v40);
	return ;
}

/// `extra_col`, called.
pub(super) unsafe extern "C" fn if25da36de4a0c65b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v8: u32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v28: bool;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v45: u32;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v69: u32;
	'b4: {
		v1 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v8 = 0u32;
		v12 = (l64(a0)[first(&v1) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v1, 0u32, a1, splat(v8 as u32), v4);
			'l3: loop {
				'b9: {
					v28 = any(&v23);
					if v28 {
						v37 = lda_u32(add64(a0, splat64(24u64 as u64)), v23);
						v39 = clt_r(splat(v24 as u32), v37);
						v40 = and_r(v23, v39);
						v41 = any(&v40);
						if v41 {
							v45 = 64u32.wrapping_add(v24.wrapping_mul(16u32));
							v48 = lda_u32(add64(a0, splat64(((v45 as u64)) as u64)), v40);
							v49 = ceq_r(v48, splat(32u32 as u32));
							v50 = v49;
							v51 = and_r(v40, v50);
							v53 = bsl_r(v51, sub_r(v25, splat(1u32 as u32)), v25);
							v56 = bsl_r(v51, ceq_r(v25, splat(0u32 as u32)), v49);
							v57 = and_r(v40, v56);
							v61 = lda_u8(add64(a0, splat64(((v45.wrapping_add(8u32) as u64)) as u64)), v57);
							v63 = bsl_r(v57, v61, v26);
							v64 = orr_r(v27, v57);
							v65 = bic_r(v40, v64);
							v66 = any(&v65);
							if v66 {
								v69 = v24.wrapping_add(1u32);
								(v23, v24, v25, v26, v27) = (v65, v69, v53, v63, v64);
								continue 'l3;
							} else {
								(v30, v31, v32) = (v64, v53, v63);
								break 'b9;
							}
						} else {
							(v30, v31, v32) = (v27, v25, v26);
							break 'b9;
						}
					} else {
						(v30, v31, v32) = (v27, v25, v26);
						break 'b9;
					}
				}
				v33 = bic_r(v1, v30);
				v34 = bsl_r(v33, v31, v32);
				v21 = v34;
				break 'b4;
			}
		} else {
			v19 = i46435cf495ea0f93(cx, fp.wrapping_add(0), v1[0], v1[1], v12, a1[0], a1[1]);
			v21 = v19;
			break 'b4;
		}
	}
	return v21;
}

/// `state_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if2696be006aa24a7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<4>;
	v0 = k;
	v5 = i28095aa6121ff7ae(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, a1[0], a1[1], a2[0], a2[1]);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	i0cbfdec812daf0ed(cx, fp.wrapping_add(9728), v0[0], v0[1], a0, v5[0], v5[1], v7.wrapping_sub(v8));
	v11 = i38fd34070b408a98(cx, fp.wrapping_add(9728), v0[0], v0[1], v6[0], v6[1], v6[2], v6[3], a2[0], a2[1], a3[0], a3[1]);
	return v11;
}

/// `sk_atomic_less`, called.
pub(super) unsafe extern "C" fn if29051834e96d3b0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v0: R<2>;
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	v0 = k;
	v2 = R([vdupq_n_u32(0); 2]);
	v5 = lda_u32_o(a0, v0);
	(v7, v8, v9) = (v0, v5, v2);
	'l1: loop {
		v10 = any(&v7);
		if v10 {
			v13 = cne_r(v8, splat(0u32 as u32));
			v14 = and_r(v7, v13);
			v15 = any(&v14);
			if v15 {
				v19 = { let mut b = bits(&v14); let mut o = [0; 8]; if b != 0 { let a = l64(a0); let xs = words2(v8); let ys = words2(sub_r(v8, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v21 = ceq_r(v19, v8);
				v22 = and_r(v14, v21);
				v23 = orr_r(v9, v22);
				v24 = bic_r(v14, v23);
				v25 = bsl_r(v24, v19, v8);
				(v7, v8, v9) = (v24, v25, v23);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `blk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn if29bf7ac1a461212(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v21: R<2>;
	let mut v29: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<4>;
	let mut v131: R<4>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: R<4>;
	let mut v135: u32;
	let mut v137: u64;
	let mut v140: u64;
	let mut v141: bool;
	let mut v143: u32;
	let mut v156: R<4>;
	let mut v148: u64;
	let mut v149: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v157: R<4>;
	let mut v160: u32;
	let mut v162: u64;
	let mut v165: u64;
	let mut v166: bool;
	let mut v168: u32;
	let mut v181: R<4>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: bool;
	let mut v182: R<4>;
	let mut v185: u32;
	let mut v187: u64;
	let mut v190: u64;
	let mut v191: bool;
	let mut v193: u32;
	let mut v206: R<4>;
	let mut v198: u64;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v210: u32;
	let mut v212: u64;
	let mut v215: u64;
	let mut v216: bool;
	let mut v218: u32;
	let mut v231: R<4>;
	let mut v223: u64;
	let mut v224: u32;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v232: R<4>;
	let mut v235: u32;
	let mut v237: u64;
	let mut v240: u64;
	let mut v241: bool;
	let mut v243: u32;
	let mut v256: R<4>;
	let mut v248: u64;
	let mut v249: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v254: bool;
	let mut v257: R<4>;
	let mut v260: u32;
	let mut v262: u64;
	let mut v265: u64;
	let mut v266: bool;
	let mut v268: u32;
	let mut v281: R<4>;
	let mut v273: u64;
	let mut v274: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: R<4>;
	let mut v285: u32;
	let mut v287: u64;
	let mut v290: u64;
	let mut v291: bool;
	let mut v293: u32;
	let mut v306: R<4>;
	let mut v298: u64;
	let mut v299: u32;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: bool;
	let mut v307: R<4>;
	let mut v310: u32;
	let mut v312: u64;
	let mut v315: u64;
	let mut v316: bool;
	let mut v318: u32;
	let mut v331: R<4>;
	let mut v323: u64;
	let mut v324: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<4>;
	let mut v335: u32;
	let mut v337: u64;
	let mut v340: u64;
	let mut v341: bool;
	let mut v343: u32;
	let mut v356: R<4>;
	let mut v348: u64;
	let mut v349: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: R<4>;
	let mut v360: u32;
	let mut v362: u64;
	let mut v365: u64;
	let mut v366: bool;
	let mut v368: u32;
	let mut v381: R<4>;
	let mut v373: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v382: R<4>;
	let mut v385: u32;
	let mut v387: u64;
	let mut v390: u64;
	let mut v391: bool;
	let mut v393: u32;
	let mut v406: R<4>;
	let mut v398: u64;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: bool;
	let mut v407: R<4>;
	let mut v410: u32;
	let mut v412: u64;
	let mut v415: u64;
	let mut v416: bool;
	let mut v418: u32;
	let mut v431: R<4>;
	let mut v423: u64;
	let mut v424: u32;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v432: R<4>;
	let mut v435: u32;
	let mut v437: u64;
	let mut v440: u64;
	let mut v441: bool;
	let mut v443: u32;
	let mut v456: R<4>;
	let mut v448: u64;
	let mut v449: u32;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v454: bool;
	let mut v457: R<4>;
	let mut v460: u32;
	let mut v462: u64;
	let mut v465: u64;
	let mut v466: bool;
	let mut v468: u32;
	let mut v481: R<4>;
	let mut v473: u64;
	let mut v474: u32;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v482: R<4>;
	let mut v485: u32;
	let mut v487: u64;
	let mut v490: u64;
	let mut v491: bool;
	let mut v493: u32;
	let mut v506: R<4>;
	let mut v498: u64;
	let mut v499: u32;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<4>;
	let mut v510: u32;
	let mut v512: u64;
	let mut v515: u64;
	let mut v516: bool;
	let mut v518: u32;
	let mut v531: R<4>;
	let mut v523: u64;
	let mut v524: u32;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v532: R<4>;
	let mut v535: u32;
	let mut v537: u64;
	let mut v540: u64;
	let mut v541: bool;
	let mut v543: u32;
	let mut v556: R<4>;
	let mut v548: u64;
	let mut v549: u32;
	let mut v551: R<2>;
	let mut v552: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<4>;
	let mut v560: u32;
	let mut v562: u64;
	let mut v565: u64;
	let mut v566: bool;
	let mut v568: u32;
	let mut v581: R<4>;
	let mut v574: u32;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v582: R<4>;
	let mut v585: u32;
	let mut v587: u64;
	let mut v590: u64;
	let mut v591: bool;
	let mut v593: R<4>;
	'b3: {
		v21 = k;
		v29 = 0u64;
		v48 = (((a0 as u64)) as *const u64).read_unaligned();
		v50 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v91 = ia6fe039ff9eeefd2(cx, fp.wrapping_add(6656), v21[0], v21[1], v48, a1[0], a1[1]);
		v93 = lda_u64_o(add64(v91, splat64(16u64 as u64)), v21);
		v94 = v50.wrapping_add(0u64);
		v95 = (((v94 as u64)) as *const u32).read_unaligned();
		v97 = lo::<2, 4>(shr64(v93, (32u64 as u32) % 64));
		v99 = ceq_r(splat(v95 as u32), v97);
		v100 = and_r(v21, v99);
		v101 = bic_r(v21, v99);
		v102 = any(&v100);
		if v102 {
			v105 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v107 = v52.wrapping_sub(((v105 as u64)));
			v110 = v107;
			break 'b3;
		} else {
			v110 = v29;
			break 'b3;
		}
	}
	'b8: {
		v111 = any(&v101);
		if v111 {
			'b9: {
				v113 = (((v94 as u64)) as *const u32).read_unaligned();
				if ((v113 == 0u32)) {
					v131 = splat64(0u64 as u64);
					break 'b9;
				} else {
					'b12: {
						v123 = v50.wrapping_add(8u64);
						v124 = (((v123 as u64)) as *const u32).read_unaligned();
						v126 = ceq_r(splat(v124 as u32), v97);
						v127 = and_r(v101, v126);
						v128 = bic_r(v101, v126);
						v129 = any(&v127);
						if v129 {
							v135 = (((v50.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
							v137 = v54.wrapping_sub(((v135 as u64)));
							v140 = v137;
							break 'b12;
						} else {
							v140 = v29;
							break 'b12;
						}
					}
					v141 = any(&v128);
					if v141 {
						'b17: {
							v143 = (((v123 as u64)) as *const u32).read_unaligned();
							if ((v143 == 0u32)) {
								v156 = splat64(0u64 as u64);
								break 'b17;
							} else {
								'b20: {
									v148 = v50.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v151 = ceq_r(splat(v149 as u32), v97);
									v152 = and_r(v128, v151);
									v153 = bic_r(v128, v151);
									v154 = any(&v152);
									if v154 {
										v160 = (((v50.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v162 = v56.wrapping_sub(((v160 as u64)));
										v165 = v162;
										break 'b20;
									} else {
										v165 = v29;
										break 'b20;
									}
								}
								v166 = any(&v153);
								if v166 {
									'b25: {
										v168 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v168 == 0u32)) {
											v181 = splat64(0u64 as u64);
											break 'b25;
										} else {
											'b28: {
												v173 = v50.wrapping_add(24u64);
												v174 = (((v173 as u64)) as *const u32).read_unaligned();
												v176 = ceq_r(splat(v174 as u32), v97);
												v177 = and_r(v153, v176);
												v178 = bic_r(v153, v176);
												v179 = any(&v177);
												if v179 {
													v185 = (((v50.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v187 = v58.wrapping_sub(((v185 as u64)));
													v190 = v187;
													break 'b28;
												} else {
													v190 = v29;
													break 'b28;
												}
											}
											v191 = any(&v178);
											if v191 {
												'b33: {
													v193 = (((v173 as u64)) as *const u32).read_unaligned();
													if ((v193 == 0u32)) {
														v206 = splat64(0u64 as u64);
														break 'b33;
													} else {
														'b36: {
															v198 = v50.wrapping_add(32u64);
															v199 = (((v198 as u64)) as *const u32).read_unaligned();
															v201 = ceq_r(splat(v199 as u32), v97);
															v202 = and_r(v178, v201);
															v203 = bic_r(v178, v201);
															v204 = any(&v202);
															if v204 {
																v210 = (((v50.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
																v212 = v60.wrapping_sub(((v210 as u64)));
																v215 = v212;
																break 'b36;
															} else {
																v215 = v29;
																break 'b36;
															}
														}
														v216 = any(&v203);
														if v216 {
															'b41: {
																v218 = (((v198 as u64)) as *const u32).read_unaligned();
																if ((v218 == 0u32)) {
																	v231 = splat64(0u64 as u64);
																	break 'b41;
																} else {
																	'b44: {
																		v223 = v50.wrapping_add(40u64);
																		v224 = (((v223 as u64)) as *const u32).read_unaligned();
																		v226 = ceq_r(splat(v224 as u32), v97);
																		v227 = and_r(v203, v226);
																		v228 = bic_r(v203, v226);
																		v229 = any(&v227);
																		if v229 {
																			v235 = (((v50.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																			v237 = v62.wrapping_sub(((v235 as u64)));
																			v240 = v237;
																			break 'b44;
																		} else {
																			v240 = v29;
																			break 'b44;
																		}
																	}
																	v241 = any(&v228);
																	if v241 {
																		'b49: {
																			v243 = (((v223 as u64)) as *const u32).read_unaligned();
																			if ((v243 == 0u32)) {
																				v256 = splat64(0u64 as u64);
																				break 'b49;
																			} else {
																				'b52: {
																					v248 = v50.wrapping_add(48u64);
																					v249 = (((v248 as u64)) as *const u32).read_unaligned();
																					v251 = ceq_r(splat(v249 as u32), v97);
																					v252 = and_r(v228, v251);
																					v253 = bic_r(v228, v251);
																					v254 = any(&v252);
																					if v254 {
																						v260 = (((v50.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																						v262 = v64.wrapping_sub(((v260 as u64)));
																						v265 = v262;
																						break 'b52;
																					} else {
																						v265 = v29;
																						break 'b52;
																					}
																				}
																				v266 = any(&v253);
																				if v266 {
																					'b57: {
																						v268 = (((v248 as u64)) as *const u32).read_unaligned();
																						if ((v268 == 0u32)) {
																							v281 = splat64(0u64 as u64);
																							break 'b57;
																						} else {
																							'b60: {
																								v273 = v50.wrapping_add(56u64);
																								v274 = (((v273 as u64)) as *const u32).read_unaligned();
																								v276 = ceq_r(splat(v274 as u32), v97);
																								v277 = and_r(v253, v276);
																								v278 = bic_r(v253, v276);
																								v279 = any(&v277);
																								if v279 {
																									v285 = (((v50.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																									v287 = v66.wrapping_sub(((v285 as u64)));
																									v290 = v287;
																									break 'b60;
																								} else {
																									v290 = v29;
																									break 'b60;
																								}
																							}
																							v291 = any(&v278);
																							if v291 {
																								'b65: {
																									v293 = (((v273 as u64)) as *const u32).read_unaligned();
																									if ((v293 == 0u32)) {
																										v306 = splat64(0u64 as u64);
																										break 'b65;
																									} else {
																										'b68: {
																											v298 = v50.wrapping_add(64u64);
																											v299 = (((v298 as u64)) as *const u32).read_unaligned();
																											v301 = ceq_r(splat(v299 as u32), v97);
																											v302 = and_r(v278, v301);
																											v303 = bic_r(v278, v301);
																											v304 = any(&v302);
																											if v304 {
																												v310 = (((v50.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																												v312 = v68.wrapping_sub(((v310 as u64)));
																												v315 = v312;
																												break 'b68;
																											} else {
																												v315 = v29;
																												break 'b68;
																											}
																										}
																										v316 = any(&v303);
																										if v316 {
																											'b73: {
																												v318 = (((v298 as u64)) as *const u32).read_unaligned();
																												if ((v318 == 0u32)) {
																													v331 = splat64(0u64 as u64);
																													break 'b73;
																												} else {
																													'b76: {
																														v323 = v50.wrapping_add(72u64);
																														v324 = (((v323 as u64)) as *const u32).read_unaligned();
																														v326 = ceq_r(splat(v324 as u32), v97);
																														v327 = and_r(v303, v326);
																														v328 = bic_r(v303, v326);
																														v329 = any(&v327);
																														if v329 {
																															v335 = (((v50.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																															v337 = v70.wrapping_sub(((v335 as u64)));
																															v340 = v337;
																															break 'b76;
																														} else {
																															v340 = v29;
																															break 'b76;
																														}
																													}
																													v341 = any(&v328);
																													if v341 {
																														'b81: {
																															v343 = (((v323 as u64)) as *const u32).read_unaligned();
																															if ((v343 == 0u32)) {
																																v356 = splat64(0u64 as u64);
																																break 'b81;
																															} else {
																																'b84: {
																																	v348 = v50.wrapping_add(80u64);
																																	v349 = (((v348 as u64)) as *const u32).read_unaligned();
																																	v351 = ceq_r(splat(v349 as u32), v97);
																																	v352 = and_r(v328, v351);
																																	v353 = bic_r(v328, v351);
																																	v354 = any(&v352);
																																	if v354 {
																																		v360 = (((v50.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																																		v362 = v72.wrapping_sub(((v360 as u64)));
																																		v365 = v362;
																																		break 'b84;
																																	} else {
																																		v365 = v29;
																																		break 'b84;
																																	}
																																}
																																v366 = any(&v353);
																																if v366 {
																																	'b89: {
																																		v368 = (((v348 as u64)) as *const u32).read_unaligned();
																																		if ((v368 == 0u32)) {
																																			v381 = splat64(0u64 as u64);
																																			break 'b89;
																																		} else {
																																			'b92: {
																																				v373 = v50.wrapping_add(88u64);
																																				v374 = (((v373 as u64)) as *const u32).read_unaligned();
																																				v376 = ceq_r(splat(v374 as u32), v97);
																																				v377 = and_r(v353, v376);
																																				v378 = bic_r(v353, v376);
																																				v379 = any(&v377);
																																				if v379 {
																																					v385 = (((v50.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																																					v387 = v74.wrapping_sub(((v385 as u64)));
																																					v390 = v387;
																																					break 'b92;
																																				} else {
																																					v390 = v29;
																																					break 'b92;
																																				}
																																			}
																																			v391 = any(&v378);
																																			if v391 {
																																				'b97: {
																																					v393 = (((v373 as u64)) as *const u32).read_unaligned();
																																					if ((v393 == 0u32)) {
																																						v406 = splat64(0u64 as u64);
																																						break 'b97;
																																					} else {
																																						'b100: {
																																							v398 = v50.wrapping_add(96u64);
																																							v399 = (((v398 as u64)) as *const u32).read_unaligned();
																																							v401 = ceq_r(splat(v399 as u32), v97);
																																							v402 = and_r(v378, v401);
																																							v403 = bic_r(v378, v401);
																																							v404 = any(&v402);
																																							if v404 {
																																								v410 = (((v50.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																																								v412 = v76.wrapping_sub(((v410 as u64)));
																																								v415 = v412;
																																								break 'b100;
																																							} else {
																																								v415 = v29;
																																								break 'b100;
																																							}
																																						}
																																						v416 = any(&v403);
																																						if v416 {
																																							'b105: {
																																								v418 = (((v398 as u64)) as *const u32).read_unaligned();
																																								if ((v418 == 0u32)) {
																																									v431 = splat64(0u64 as u64);
																																									break 'b105;
																																								} else {
																																									'b108: {
																																										v423 = v50.wrapping_add(104u64);
																																										v424 = (((v423 as u64)) as *const u32).read_unaligned();
																																										v426 = ceq_r(splat(v424 as u32), v97);
																																										v427 = and_r(v403, v426);
																																										v428 = bic_r(v403, v426);
																																										v429 = any(&v427);
																																										if v429 {
																																											v435 = (((v50.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																											v437 = v78.wrapping_sub(((v435 as u64)));
																																											v440 = v437;
																																											break 'b108;
																																										} else {
																																											v440 = v29;
																																											break 'b108;
																																										}
																																									}
																																									v441 = any(&v428);
																																									if v441 {
																																										'b113: {
																																											v443 = (((v423 as u64)) as *const u32).read_unaligned();
																																											if ((v443 == 0u32)) {
																																												v456 = splat64(0u64 as u64);
																																												break 'b113;
																																											} else {
																																												'b116: {
																																													v448 = v50.wrapping_add(112u64);
																																													v449 = (((v448 as u64)) as *const u32).read_unaligned();
																																													v451 = ceq_r(splat(v449 as u32), v97);
																																													v452 = and_r(v428, v451);
																																													v453 = bic_r(v428, v451);
																																													v454 = any(&v452);
																																													if v454 {
																																														v460 = (((v50.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																														v462 = v80.wrapping_sub(((v460 as u64)));
																																														v465 = v462;
																																														break 'b116;
																																													} else {
																																														v465 = v29;
																																														break 'b116;
																																													}
																																												}
																																												v466 = any(&v453);
																																												if v466 {
																																													'b121: {
																																														v468 = (((v448 as u64)) as *const u32).read_unaligned();
																																														if ((v468 == 0u32)) {
																																															v481 = splat64(0u64 as u64);
																																															break 'b121;
																																														} else {
																																															'b124: {
																																																v473 = v50.wrapping_add(120u64);
																																																v474 = (((v473 as u64)) as *const u32).read_unaligned();
																																																v476 = ceq_r(splat(v474 as u32), v97);
																																																v477 = and_r(v453, v476);
																																																v478 = bic_r(v453, v476);
																																																v479 = any(&v477);
																																																if v479 {
																																																	v485 = (((v50.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																																	v487 = v82.wrapping_sub(((v485 as u64)));
																																																	v490 = v487;
																																																	break 'b124;
																																																} else {
																																																	v490 = v29;
																																																	break 'b124;
																																																}
																																															}
																																															v491 = any(&v478);
																																															if v491 {
																																																'b129: {
																																																	v493 = (((v473 as u64)) as *const u32).read_unaligned();
																																																	if ((v493 == 0u32)) {
																																																		v506 = splat64(0u64 as u64);
																																																		break 'b129;
																																																	} else {
																																																		'b132: {
																																																			v498 = v50.wrapping_add(128u64);
																																																			v499 = (((v498 as u64)) as *const u32).read_unaligned();
																																																			v501 = ceq_r(splat(v499 as u32), v97);
																																																			v502 = and_r(v478, v501);
																																																			v503 = bic_r(v478, v501);
																																																			v504 = any(&v502);
																																																			if v504 {
																																																				v510 = (((v50.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																																				v512 = v84.wrapping_sub(((v510 as u64)));
																																																				v515 = v512;
																																																				break 'b132;
																																																			} else {
																																																				v515 = v29;
																																																				break 'b132;
																																																			}
																																																		}
																																																		v516 = any(&v503);
																																																		if v516 {
																																																			'b137: {
																																																				v518 = (((v498 as u64)) as *const u32).read_unaligned();
																																																				if ((v518 == 0u32)) {
																																																					v531 = splat64(0u64 as u64);
																																																					break 'b137;
																																																				} else {
																																																					'b140: {
																																																						v523 = v50.wrapping_add(136u64);
																																																						v524 = (((v523 as u64)) as *const u32).read_unaligned();
																																																						v526 = ceq_r(splat(v524 as u32), v97);
																																																						v527 = and_r(v503, v526);
																																																						v528 = bic_r(v503, v526);
																																																						v529 = any(&v527);
																																																						if v529 {
																																																							v535 = (((v50.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																																							v537 = v86.wrapping_sub(((v535 as u64)));
																																																							v540 = v537;
																																																							break 'b140;
																																																						} else {
																																																							v540 = v29;
																																																							break 'b140;
																																																						}
																																																					}
																																																					v541 = any(&v528);
																																																					if v541 {
																																																						'b145: {
																																																							v543 = (((v523 as u64)) as *const u32).read_unaligned();
																																																							if ((v543 == 0u32)) {
																																																								v556 = splat64(0u64 as u64);
																																																								break 'b145;
																																																							} else {
																																																								'b148: {
																																																									v548 = v50.wrapping_add(144u64);
																																																									v549 = (((v548 as u64)) as *const u32).read_unaligned();
																																																									v551 = ceq_r(splat(v549 as u32), v97);
																																																									v552 = and_r(v528, v551);
																																																									v553 = bic_r(v528, v551);
																																																									v554 = any(&v552);
																																																									if v554 {
																																																										v560 = (((v50.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																																										v562 = v88.wrapping_sub(((v560 as u64)));
																																																										v565 = v562;
																																																										break 'b148;
																																																									} else {
																																																										v565 = v29;
																																																										break 'b148;
																																																									}
																																																								}
																																																								v566 = any(&v553);
																																																								if v566 {
																																																									'b153: {
																																																										v568 = (((v548 as u64)) as *const u32).read_unaligned();
																																																										if ((v568 == 0u32)) {
																																																											v581 = splat64(0u64 as u64);
																																																											break 'b153;
																																																										} else {
																																																											'b156: {
																																																												v574 = (((v50.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																																												v576 = ceq_r(splat(v574 as u32), v97);
																																																												v577 = and_r(v553, v576);
																																																												v578 = bic_r(v553, v576);
																																																												v579 = any(&v577);
																																																												if v579 {
																																																													v585 = (((v50.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																																													v587 = v90.wrapping_sub(((v585 as u64)));
																																																													v590 = v587;
																																																													break 'b156;
																																																												} else {
																																																													v590 = v29;
																																																													break 'b156;
																																																												}
																																																											}
																																																											v591 = any(&v578);
																																																											if v591 {
																																																												v593 = bsl_w(v578, splat64(0u64 as u64), splat64(v590 as u64));
																																																												v581 = v593;
																																																												break 'b153;
																																																											} else {
																																																												v581 = splat64(v590 as u64);
																																																												break 'b153;
																																																											}
																																																										}
																																																									}
																																																									v582 = bsl_w(v553, v581, splat64(v565 as u64));
																																																									v556 = v582;
																																																									break 'b145;
																																																								} else {
																																																									v556 = splat64(v565 as u64);
																																																									break 'b145;
																																																								}
																																																							}
																																																						}
																																																						v557 = bsl_w(v528, v556, splat64(v540 as u64));
																																																						v531 = v557;
																																																						break 'b137;
																																																					} else {
																																																						v531 = splat64(v540 as u64);
																																																						break 'b137;
																																																					}
																																																				}
																																																			}
																																																			v532 = bsl_w(v503, v531, splat64(v515 as u64));
																																																			v506 = v532;
																																																			break 'b129;
																																																		} else {
																																																			v506 = splat64(v515 as u64);
																																																			break 'b129;
																																																		}
																																																	}
																																																}
																																																v507 = bsl_w(v478, v506, splat64(v490 as u64));
																																																v481 = v507;
																																																break 'b121;
																																															} else {
																																																v481 = splat64(v490 as u64);
																																																break 'b121;
																																															}
																																														}
																																													}
																																													v482 = bsl_w(v453, v481, splat64(v465 as u64));
																																													v456 = v482;
																																													break 'b113;
																																												} else {
																																													v456 = splat64(v465 as u64);
																																													break 'b113;
																																												}
																																											}
																																										}
																																										v457 = bsl_w(v428, v456, splat64(v440 as u64));
																																										v431 = v457;
																																										break 'b105;
																																									} else {
																																										v431 = splat64(v440 as u64);
																																										break 'b105;
																																									}
																																								}
																																							}
																																							v432 = bsl_w(v403, v431, splat64(v415 as u64));
																																							v406 = v432;
																																							break 'b97;
																																						} else {
																																							v406 = splat64(v415 as u64);
																																							break 'b97;
																																						}
																																					}
																																				}
																																				v407 = bsl_w(v378, v406, splat64(v390 as u64));
																																				v381 = v407;
																																				break 'b89;
																																			} else {
																																				v381 = splat64(v390 as u64);
																																				break 'b89;
																																			}
																																		}
																																	}
																																	v382 = bsl_w(v353, v381, splat64(v365 as u64));
																																	v356 = v382;
																																	break 'b81;
																																} else {
																																	v356 = splat64(v365 as u64);
																																	break 'b81;
																																}
																															}
																														}
																														v357 = bsl_w(v328, v356, splat64(v340 as u64));
																														v331 = v357;
																														break 'b73;
																													} else {
																														v331 = splat64(v340 as u64);
																														break 'b73;
																													}
																												}
																											}
																											v332 = bsl_w(v303, v331, splat64(v315 as u64));
																											v306 = v332;
																											break 'b65;
																										} else {
																											v306 = splat64(v315 as u64);
																											break 'b65;
																										}
																									}
																								}
																								v307 = bsl_w(v278, v306, splat64(v290 as u64));
																								v281 = v307;
																								break 'b57;
																							} else {
																								v281 = splat64(v290 as u64);
																								break 'b57;
																							}
																						}
																					}
																					v282 = bsl_w(v253, v281, splat64(v265 as u64));
																					v256 = v282;
																					break 'b49;
																				} else {
																					v256 = splat64(v265 as u64);
																					break 'b49;
																				}
																			}
																		}
																		v257 = bsl_w(v228, v256, splat64(v240 as u64));
																		v231 = v257;
																		break 'b41;
																	} else {
																		v231 = splat64(v240 as u64);
																		break 'b41;
																	}
																}
															}
															v232 = bsl_w(v203, v231, splat64(v215 as u64));
															v206 = v232;
															break 'b33;
														} else {
															v206 = splat64(v215 as u64);
															break 'b33;
														}
													}
												}
												v207 = bsl_w(v178, v206, splat64(v190 as u64));
												v181 = v207;
												break 'b25;
											} else {
												v181 = splat64(v190 as u64);
												break 'b25;
											}
										}
									}
									v182 = bsl_w(v153, v181, splat64(v165 as u64));
									v156 = v182;
									break 'b17;
								} else {
									v156 = splat64(v165 as u64);
									break 'b17;
								}
							}
						}
						v157 = bsl_w(v128, v156, splat64(v140 as u64));
						v131 = v157;
						break 'b9;
					} else {
						v131 = splat64(v140 as u64);
						break 'b9;
					}
				}
			}
			v132 = bsl_w(v101, v131, splat64(v110 as u64));
			v117 = v132;
			break 'b8;
		} else {
			v117 = splat64(v110 as u64);
			break 'b8;
		}
	}
	return add64(v117, cat_w((lo::<2, 4>(v93)), R([vdupq_n_u32(0); 2])));
}

/// `sw_of`, called.
pub(super) unsafe extern "C" fn if2c714872097bb09(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u64) {
	let k = R([k_0, k_1]);
	let mut v7: R<2>;
	let mut v53: u32;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: u64;
	let mut v61: u32;
	let mut v63: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v73: u32;
	let mut v77: u32;
	let mut v82: u32;
	let mut v89: u32;
	let mut v93: u32;
	let mut v94: u32;
	let mut v97: u32;
	let mut v100: u32;
	let mut v102: u32;
	let mut v104: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v108: u32;
	let mut v109: bool;
	let mut v113: u32;
	let mut v116: u32;
	let mut v123: u32;
	let mut v121: u32;
	let mut v126: u32;
	let mut v132: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v137: u32;
	let mut v142: u32;
	let mut v147: u32;
	let mut v151: u32;
	let mut v152: u32;
	let mut v157: u32;
	let mut v162: u32;
	let mut v163: u32;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u64;
	'b3: {
		v7 = k;
		v53 = (((a1.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v55 = (((a1.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v56 = (fp as u64).wrapping_add(11520);
		v57 = (fp as u64).wrapping_add(27136);
		ib68f0ded0148774c(cx, fp.wrapping_add(17408), v7[0], v7[1], a1, v56.wrapping_sub(v57));
		v61 = (((v56.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v63 = (((v56.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v65 = (((v56.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v67 = v61.wrapping_add(v63).wrapping_mul(a2);
		v68 = (!63u32);
		v70 = ((383u32 & v68)).wrapping_add(4194304u32);
		v73 = v53.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
		v77 = (v70.wrapping_add(8u32.wrapping_mul(v53)).wrapping_add(63u32) & v68);
		v82 = (v77.wrapping_add(8u32.wrapping_mul(v73.wrapping_add(1u32))).wrapping_add(63u32) & v68);
		v89 = (v82.wrapping_add(16u32.wrapping_mul(24u32.wrapping_mul(v53.checked_div(1024u32).unwrap_or(0).wrapping_add(1u32)))).wrapping_add(63u32) & v68);
		v93 = (v89.wrapping_add(8u32.wrapping_mul(v67)).wrapping_add(63u32) & v68);
		v94 = 4u32.wrapping_mul(v67);
		v97 = (v93.wrapping_add(v94).wrapping_add(63u32) & v68);
		v100 = (v97.wrapping_add(v94).wrapping_add(63u32) & v68);
		v102 = (((v55.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (((v55.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v105 = a2.wrapping_add(128u32);
		v107 = v105.wrapping_sub(1u32).checked_div(128u32).unwrap_or(0);
		v108 = v105.checked_div(128u32).unwrap_or(0);
		v109 = (v104 == 2u32);
		if v109 {
			v113 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
			v116 = v113;
			break 'b3;
		} else {
			v116 = 1u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v104 == 0u32)) {
			v123 = 0u32;
			break 'b6;
		} else {
			v121 = v102.wrapping_add(2u32.wrapping_mul(v63));
			v123 = v121;
			break 'b6;
		}
	}
	'b9: {
		if v109 {
			v126 = 2u32.wrapping_mul(v102).wrapping_mul(v116);
			v132 = v126;
			break 'b9;
		} else {
			v128 = 4u32.wrapping_mul(v102);
			v130 = v128.wrapping_add(6u32.wrapping_mul(v65));
			v132 = v130;
			break 'b9;
		}
	}
	v137 = (v100.wrapping_add(384u32.wrapping_mul(v123).wrapping_mul(v107)).wrapping_add(63u32) & v68);
	v142 = (v137.wrapping_add(768u32.wrapping_mul(v123).wrapping_mul(v116)).wrapping_add(63u32) & v68);
	v147 = (v142.wrapping_add(128u32.wrapping_mul(v65).wrapping_mul(v108)).wrapping_add(63u32) & v68);
	v151 = (v147.wrapping_add(256u32.wrapping_mul(v65)).wrapping_add(63u32) & v68);
	v152 = 4u32.wrapping_mul(v63);
	v157 = (v151.wrapping_add(v152.wrapping_mul(a2.wrapping_add(1u32))).wrapping_add(63u32) & v68);
	v162 = (v157.wrapping_add(8u32.wrapping_mul(v63).wrapping_mul(a2)).wrapping_add(63u32) & v68);
	v163 = v162.wrapping_add(64u32);
	v167 = (v163.wrapping_add(32u32.wrapping_mul(v132)).wrapping_add(63u32) & v68);
	v168 = (fp as u64).wrapping_add(13824);
	v169 = a3.wrapping_add(v168);
	(((v169.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(a0);
	(((v169.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(v70);
	(((v169.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(v77);
	(((v169.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v82);
	(((v169.wrapping_add(20u64) as u64)) as *mut u32).write_unaligned(v89);
	(((v169.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(v93);
	(((v169.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(v97);
	(((v169.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(v167);
	(((v169.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(v100);
	(((v169.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v137);
	(((v169.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v142);
	(((v169.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v147);
	(((v169.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v151);
	(((v169.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v157);
	(((v169.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v162);
	(((v169.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(a2);
	(((v169.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v102);
	(((v169.wrapping_add(72u64) as u64)) as *mut u32).write_unaligned(v104);
	(((v169.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(v65);
	(((v169.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v63);
	(((v169.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	(((v169.wrapping_add(88u64) as u64)) as *mut u32).write_unaligned(v107);
	(((v169.wrapping_add(92u64) as u64)) as *mut u32).write_unaligned(v108);
	(((v169.wrapping_add(96u64) as u64)) as *mut u32).write_unaligned(v116);
	(((v169.wrapping_add(100u64) as u64)) as *mut u32).write_unaligned(v123);
	return ;
}

/// `po_entry`, called.
pub(super) unsafe extern "C" fn if2c8fc3e7ecf0fe1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<4>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: R<2>;
	let mut v40: R<2>;
	let mut v45: bool;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v47: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<4>;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v83: u32;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v93: R<2>;
	let mut v95: R<4>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	'b4: {
		v1 = k;
		v106 = fla((fp as u64).wrapping_add(0), 4);
		v107 = (fp as u64).wrapping_add(0);
		v108 = a3.wrapping_sub(v107);
		v109 = add64(v106, splat64(v108 as u64));
		v110 = fla((fp as u64).wrapping_add(0), 4);
		v111 = (fp as u64).wrapping_add(0);
		v112 = a4.wrapping_sub(v111);
		v113 = add64(v110, splat64(v112 as u64));
		v19 = lda_u32_o(add64(a0, splat64(180u64 as u64)), v1);
		v20 = iabd3f427dc8e6f60(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v21 = { let c0: R<2> = splat(5u32 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(21504), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], v19[0], v19[1], v20[0], v20[1], c0[0], c0[1]) };
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v24 = lda_u64(a1, v1);
		v25 = i69bd8a353fb28329(cx, fp.wrapping_add(11776), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
		v26 = i6e568d29ed083069(cx, fp.wrapping_add(11776), v1[0], v1[1], v24[0], v24[1], v24[2], v24[3], v21[0], v21[1], v21[2], v21[3], v25[0], v25[1]);
		v28 = cne_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v1, v28);
		v30 = bic_r(v1, v29);
		v31 = any(&v30);
		if v31 {
			v33 = lo::<2, 4>(v21);
			v34 = add64(a1, splat64(8u64 as u64));
			v35 = lda_u64(v34, v30);
			v37 = lda_u32_o(add64(v35, splat64(320u64 as u64)), v30);
			(v42, v43, v44) = (v30, 0u32, splat(4294967295u32 as u32));
			'l3: loop {
				'b9: {
					v45 = any(&v42);
					if v45 {
						v55 = clt_r(splat(v43 as u32), v37);
						v58 = and_r(v55, ceq_r(v44, splat(4294967295u32 as u32)));
						v59 = and_r(v42, v58);
						v60 = any(&v59);
						if v60 {
							v63 = cne_r(v33, splat(0u32 as u32));
							v64 = v63;
							v65 = and_r(v59, v64);
							v66 = lda_u64(v34, v65);
							v73 = lda_u32(add64(v66, splat64(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v43).wrapping_add(0u32))) as u64)) as u64)), v65);
							v76 = and_r(v63, ceq_r(v73, v33));
							v77 = and_r(v59, v76);
							v78 = bsl_r(v77, splat(v43 as u32), v44);
							v79 = bic_r(v59, v29);
							v80 = any(&v79);
							if v80 {
								v83 = v43.wrapping_add(1u32);
								(v42, v43, v44) = (v79, v83, v78);
								continue 'l3;
							} else {
								v47 = v78;
								break 'b9;
							}
						} else {
							v47 = v44;
							break 'b9;
						}
					} else {
						v47 = v44;
						break 'b9;
					}
				}
				v49 = ceq_r(v47, splat(4294967295u32 as u32));
				v50 = and_r(v30, v49);
				v51 = orr_r(v29, v50);
				v52 = bic_r(v30, v51);
				v53 = any(&v52);
				if v53 {
					v86 = lda_u64(v34, v52);
					v87 = mul_r(splat(8u32 as u32), v47);
					v93 = lda_u32_o(add64(v86, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v87, splat(3u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
					{ let v = v93; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v52, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v112 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v95 = lda_u64(v34, v52);
					v101 = lda_u32_o(add64(v95, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v87, splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
					{ let v = v101; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v52, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v108 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v103 = bsl_r(v52, v47, splat(4294967295u32 as u32));
					v40 = v103;
					break 'b4;
				} else {
					v40 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v40 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v40;
}

/// `src_item`, called.
pub(super) unsafe extern "C" fn if30a263cdd4ed1d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u64, a4: u64) {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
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
	let mut v39: R<2>;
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
	let mut v79: R<2>;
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
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: R<2>;
	let mut v88: u32;
	v2 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v18 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v20 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v21 = (fp as u64).wrapping_add(7680);
	v22 = (fp as u64).wrapping_add(27648);
	v23 = v21.wrapping_sub(v22);
	idf112c784c19d048(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v18, v23);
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
				v42 = i163d3be5934b6f52(cx, fp.wrapping_add(18944), v2[0], v2[1], v21);
				v43 = v41.wrapping_add(v42);
				if ((v36 < v43)) {
					break 'b4;
				} else {
					if ((v37.wrapping_add(1u32) == v20)) {
						break 'b4;
					} else {
						v55 = v36.wrapping_sub(v43);
						idf112c784c19d048(cx, fp.wrapping_add(18944), v2[0], v2[1], a0, v40, v23);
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
					v66 = id1be3d092f62a3b3(cx, fp.wrapping_add(20480), v2[0], v2[1], v38, 0u32, v63.wrapping_add(v36).wrapping_sub(v41), 1u32, 0u64);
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

/// `k0_pass_place_items`'s chunk of every lane.
pub(super) unsafe fn if32d3e8548be4be6(cx: Cx) {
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
	ib4cd6a0555e72473(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `merge_sort_items_n`, called.
pub(super) unsafe extern "C" fn if339a0ad2702bb39(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	let mut v34: u32;
	let mut v36: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(46592);
	i0cabbe0a0052c585(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, a1, a2, false, v12.wrapping_sub(v13));
	v17 = (((v12.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v19 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v20 = a1.wrapping_add(4u64);
	v21 = (((v20 as u64)) as *const u32).read_unaligned();
	v22 = ifb64803d849ff25c(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, v21);
	v23 = (fp as u64).wrapping_add(21248);
	v24 = (fp as u64).wrapping_add(29696);
	i155a4e818b410361(cx, fp.wrapping_add(26624), v3[0], v3[1], v22, v19, v23.wrapping_sub(v24));
	v27 = (((v20 as u64)) as *const u32).read_unaligned();
	v28 = ifb64803d849ff25c(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, v27);
	v29 = iaf996a846211e6ff(cx, fp.wrapping_add(26624), v3[0], v3[1], v12, v23, a5);
	v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v32 = ifb64803d849ff25c(cx, fp.wrapping_add(26624), v3[0], v3[1], a0, v31);
	v34 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v36 = ifb60a776bb8cc14b(cx, fp.wrapping_add(26624), v3[0], v3[1], v17, v32, v34, v28.wrapping_add(432u64));
	return v29;
}

/// `clif_f17_end_of`, called.
#[inline]
pub(super) unsafe extern "C" fn if38f255174c324a9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	v0 = k;
	v5 = i3532373df5913c75(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
	v6 = ic04078b1666f87d5(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3, v5[0], v5[1]);
	return v6;
}

/// `key_cols`, called.
pub(super) unsafe extern "C" fn if3a0f2f5a8609bd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v10: u32;
	let mut v11: u64;
	let mut v23: u64;
	let mut v15: u8;
	let mut v16: u64;
	let mut v20: u64;
	let mut v21: bool;
	let mut v27: u32;
	'b4: {
		v1 = k;
		if ((0u32 < a1)) {
			(v10, v11) = (0u32, 0u64);
			'l3: loop {
				v15 = (((a0.wrapping_add(((48u32.wrapping_add(v10) as u64))) as u64)) as *const u8).read_unaligned();
				v16 = (v15 as u64);
				v20 = (v11 | v16.wrapping_shl(((4u32.wrapping_mul(v10) as u64)) as u32));
				v21 = any(&v1);
				if v21 {
					v27 = v10.wrapping_add(1u32);
					if v21 {
						if ((v27 < a1)) {
							(v10, v11) = (v27, v20);
							continue 'l3;
						} else {
							v23 = v20;
							break 'b4;
						}
					} else {
						v23 = v20;
						break 'b4;
					}
				} else {
					v23 = v20;
					break 'b4;
				}
			}
		} else {
			v23 = 0u64;
			break 'b4;
		}
	}
	return v23;
}

/// `sk_remove_rows`, called.
pub(super) unsafe extern "C" fn if3ccb66bc545c685(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v14: u32;
	let mut v16: R<4>;
	let mut v19: R<4>;
	let mut v21: bool;
	let mut v25: u32;
	v1 = k;
	if ((a6 < a7)) {
		v14 = a6;
		'l3: loop {
			v16 = i601c36caffca47c0(cx, fp.wrapping_add(9728), v1[0], v1[1], a3, a4.wrapping_add(40u32), v14, 1u32);
			v19 = { let c0: R<2> = splat(a2 as u32); let c1: R<2> = (lo::<2, 4>(v16)); let c2: R<2> = splat(a5 as u32); i5157ee72f11176f6(cx, fp.wrapping_add(8192), v1[0], v1[1], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1]) };
			i08b38b479caf97fb(cx, fp.wrapping_add(8192), v1[0], v1[1], a0, v19[0], v19[1], v19[2], v19[3], 1u64);
			v21 = any(&v1);
			if v21 {
				v25 = v14.wrapping_add(1u32);
				if v21 {
					if ((v25 < a7)) {
						v14 = v25;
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

/// `atoms_find`, called.
pub(super) unsafe extern "C" fn if3e5561f28ba5938(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v3: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	'b4: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u64(a0, v3);
			v30 = add64(a0, splat64(8u64 as u64));
			v31 = lda_u32(v30, v3);
			v35 = lda_u32_o(add64(v29, cat_w(add_r(v31, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v36 = lda_u64(a0, v3);
			v37 = lda_u32(v30, v3);
			v41 = lda_u32_o(add64(v36, cat_w(add_r(v37, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v42 = add_r(v35, v41);
			v43 = lda_u64(a0, v3);
			v44 = lda_u32(v30, v3);
			v48 = lda_u32_o(add64(v43, cat_w(add_r(v44, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
			v49 = lda_u32(v30, v3);
			v50 = add_r(v49, splat(80u32 as u32));
			v53 = and_r(v50, splat(((!7u32)) as u32));
			v54 = lda_u64(a0, v3);
			v57 = lda_u32_o(add64(v54, cat_w(v50, R([vdupq_n_u32(0); 2]))), v3);
			v60 = add_r(v53, mul_r(v57, splat((8i64 as i32) as u32)));
			v62 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
			v64 = and_r((lo::<2, 4>(a2)), v48);
			(v70, v71, v72, v73) = (v3, v64, splat(v17 as u32), v7);
			'l3: loop {
				'b9: {
					v74 = lda_u64(a0, v70);
					v76 = add_r(v60, mul_r(splat(8u32 as u32), v71));
					v79 = lda_u32(add64(v74, cat_w(v76, R([vdupq_n_u32(0); 2]))), v70);
					v81 = ceq_r(v79, splat(0u32 as u32));
					v82 = and_r(v70, v81);
					v83 = bsl_r(v82, splat(4294967295u32 as u32), v72);
					v84 = orr_r(v73, v82);
					v85 = bic_r(v70, v84);
					v86 = any(&v85);
					if v86 {
						'b10: {
							v88 = sub_r(v79, splat(1u32 as u32));
							v89 = lda_u64(a0, v85);
							v93 = lda_u32(add64(v89, cat_w(add_r(v76, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v85);
							v94 = ceq_r(v93, v62);
							v96 = and_r(v94, cge_r(v88, v35));
							v98 = and_r(v96, clt_r(v88, v42));
							v99 = v98;
							v100 = and_r(v85, v99);
							v101 = any(&v100);
							if v101 {
								v110 = { let c0: R<2> = sub_r(v88, v35); ie5dca70ddcc7f0ab(cx, fp.wrapping_add(4096), v100[0], v100[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], a1[0], a1[1], a1[2], a1[3]) };
								v111 = bsl_r(v100, v110, v98);
								v114 = v111;
								break 'b10;
							} else {
								v114 = v98;
								break 'b10;
							}
						}
						v115 = v114;
						v116 = and_r(v85, v115);
						v117 = bsl_r(v116, v88, v83);
						v118 = orr_r(v84, v116);
						(v104, v105) = (v118, v117);
						break 'b9;
					} else {
						(v104, v105) = (v84, v83);
						break 'b9;
					}
				}
				v106 = bic_r(v70, v104);
				v107 = any(&v106);
				if v107 {
					v121 = and_r(add_r(v71, splat(1u32 as u32)), v48);
					if v107 {
						(v70, v71, v72, v73) = (v106, v121, v105, v104);
						continue 'l3;
					} else {
						v68 = v105;
						break 'b4;
					}
				} else {
					v68 = v105;
					break 'b4;
				}
			}
		} else {
			v66 = i1d0714fab337a6b5(cx, fp.wrapping_add(0), v3[0], v3[1], v18, v22, a2[0], a2[1], a2[2], a2[3]);
			v68 = v66;
			break 'b4;
		}
	}
	return v68;
}

/// `wv_map_holds`, called.
pub(super) unsafe extern "C" fn if3ec46d5ab604d7e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v108: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v114: bool;
	let mut v94: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v141: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v25 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v28 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = add64(a2, splat64(8u64 as u64));
			v33 = lda_u64(v32, v29);
			v34 = mul_r(splat(8u32 as u32), v25);
			v40 = lda_u32_o(add64(v33, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v47 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v48 = lda_u64(v32, v29);
			v54 = lda_u32_o(add64(v48, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			(v62, v63, v64, v65) = (v29, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v66 = any(&v62);
					if v66 {
						v75 = clt_r(splat(v63 as u32), a6);
						v76 = and_r(v62, v75);
						v77 = any(&v76);
						if v77 {
							v80 = { let c0: R<2> = splat(v63 as u32); id668f076331d7899(cx, fp.wrapping_add(10752), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v40[0], v40[1], v47[0], v47[1], v54[0], v54[1], c0[0], c0[1]) };
							v84 = lda_u64(add64(a5, splat64((((v63 as u64)).wrapping_mul(8u64)) as u64)), v76);
							v86 = ne64(v80, v84);
							v87 = and_r(v76, v86);
							v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v64);
							v89 = orr_r(v65, v87);
							v90 = bic_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								v94 = v63.wrapping_add(1u32);
								(v62, v63, v64, v65) = (v90, v94, v88, v89);
								continue 'l3;
							} else {
								(v68, v69) = (v89, v88);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					} else {
						(v68, v69) = (v65, v64);
						break 'b11;
					}
				}
				v70 = bic_r(v29, v68);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v69);
				v72 = orr_r(v68, v70);
				(v57, v58) = (v72, v71);
				break 'b4;
			}
		} else {
			(v57, v58) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v59 = bic_r(v2, v57);
		v60 = any(&v59);
		if v60 {
			v97 = lda_u64(a2, v59);
			v99 = lda_u32(add64(a2, splat64(32u64 as u64)), v59);
			v104 = lda_u32_o(add64(v97, mul64(cat_w(add_r(v99, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
			v105 = iac68457e1027d9d1(cx, fp.wrapping_add(18944), v59[0], v59[1], a0[0], a0[1], a0[2], a0[3], v104[0], v104[1]);
			(v110, v111, v112, v113) = (v59, 0u32, v58, v57);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(splat(v111 as u32), a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = { let c0: R<2> = splat(v111 as u32); i6df3337434839141(cx, fp.wrapping_add(10752), v123[0], v123[1], v105[0], v105[1], v105[2], v105[3], v25[0], v25[1], c0[0], c0[1]) };
							v131 = lda_u64(add64(a5, splat64((((v111 as u64)).wrapping_mul(8u64)) as u64)), v123);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v141 = v111.wrapping_add(1u32);
								(v110, v111, v112, v113) = (v137, v141, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v59, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v58;
			break 'b13;
		}
	}
	return v108;
}

/// `merge_digests_items`'s chunk of every lane.
pub(super) unsafe fn if3fb83177fecb695(cx: Cx) {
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
	i7fdea237621815a2(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `ix_rank`, called.
pub(super) unsafe extern "C" fn if404d155056c3781(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v21: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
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
							v35 = i63e1649c53a685da(cx, fp.wrapping_add(11264), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], v17[0], v17[1], a2[0], a2[1]);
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

