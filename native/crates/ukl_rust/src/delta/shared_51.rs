//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_open`, called.
pub(super) unsafe fn i89969e488c017ba3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v18: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: u32;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v191: R<4>;
	let mut v193: R<4>;
	let mut v196: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v219: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v78: R<2>;
	let mut v90: bool;
	let mut v233: R<2>;
	let mut v245: bool;
	let mut v85: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v240: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v107: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v253: R<2>;
	let mut v265: bool;
	let mut v114: R<2>;
	let mut v121: bool;
	let mut v260: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v275: R<2>;
	let mut v135: R<2>;
	let mut v136: u32;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v282: R<2>;
	let mut v287: u32;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v296: R<2>;
	let mut v152: bool;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v182: R<2>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v304: R<4>;
	let mut v306: u64;
	let mut v307: R<4>;
	let mut v311: u8;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v178: R<2>;
	let mut v320: u32;
	let mut v350: R<2>;
	let mut v352: R<4>;
	let mut v353: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v332: R<2>;
	let mut v340: R<2>;
	let mut v360: R<2>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v29 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((v31 > 1u32)) {
			v36 = v31;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	'b8: {
		v38 = (((v29.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v38 == 2u32)) {
			'b9: {
				v43 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v43 > 1u32)) {
					v54 = v43;
					break 'b9;
				} else {
					v54 = 1u32;
					break 'b9;
				}
			}
			v55 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
			v58 = ceq_r(v55, splat(4294967295u32 as u32));
			v61 = orr_r(v58, ceq_r(v57, splat(4294967295u32 as u32)));
			v62 = and_r(v3, v61);
			v63 = bic_r(v3, v62);
			v64 = any(&v63);
			if v64 {
				(v68, v69) = (v63, splat(0u32 as u32));
				'l17: loop {
					'b25: {
						v70 = any(&v68);
						if v70 {
							v73 = clt_r(v69, splat(16u32 as u32));
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v78 = add_r(v55, v69);
								{ let i = words2(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v75 {
									v85 = bsl_r(v74, add_r(v69, splat(4u32 as u32)), v69);
									(v68, v69) = (v74, v85);
									continue 'l17;
								} else {
									(v88, v89) = (v63, splat(0u32 as u32));
									break 'b25;
								}
							} else {
								(v88, v89) = (v63, splat(0u32 as u32));
								break 'b25;
							}
						} else {
							(v88, v89) = (v63, splat(0u32 as u32));
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v90 = any(&v88);
							if v90 {
								v102 = clt_r(v89, splat(v56 as u32));
								v103 = and_r(v88, v102);
								v104 = any(&v103);
								if v104 {
									v107 = add_r(v57, v89);
									{ let i = words2(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v104 {
										v114 = bsl_r(v103, add_r(v89, splat(4u32 as u32)), v89);
										(v88, v89) = (v103, v114);
										continue 'l25;
									} else {
										break 'b39;
									}
								} else {
									break 'b39;
								}
							} else {
								break 'b39;
							}
						}
						v92 = add_r(v55, splat(0u32 as u32));
						{ let i = words2(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words2(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v117, v118, v119, v120) = (v63, splat(0u32 as u32), splat(4294967295u32 as u32), v62);
						'l45: loop {
							'b57: {
								v121 = any(&v117);
								if v121 {
									v129 = clt_r(v118, splat(v31 as u32));
									v130 = and_r(v117, v129);
									v131 = any(&v130);
									if v131 {
										'b68: {
											v135 = add_r(v57, mul_r(v118, splat(24u32 as u32)));
											v136 = 64u32.wrapping_mul(v54);
											v137 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
											v139 = ceq_r(v137, splat(4294967295u32 as u32));
											v140 = and_r(v130, v139);
											v141 = bsl_r(v140, splat(4294967295u32 as u32), v119);
											v142 = orr_r(v120, v140);
											v143 = bic_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												(v150, v151) = (v143, splat(0u32 as u32));
												'l67: loop {
													'b80: {
														v152 = any(&v150);
														if v152 {
															v166 = clt_r(v151, splat(v136 as u32));
															v167 = and_r(v150, v166);
															v168 = any(&v167);
															if v168 {
																v171 = add_r(v137, v151);
																{ let i = words2(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v168 {
																	v178 = bsl_r(v167, add_r(v151, splat(4u32 as u32)), v151);
																	(v150, v151) = (v167, v178);
																	continue 'l67;
																} else {
																	break 'b80;
																}
															} else {
																break 'b80;
															}
														} else {
															break 'b80;
														}
													}
													v154 = add_r(v135, splat(0u32 as u32));
													{ let i = words2(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words2(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
													break 'b68;
												}
											} else {
												break 'b68;
											}
										}
										if v144 {
											v182 = bsl_r(v143, add_r(v118, splat(1u32 as u32)), v118);
											(v117, v118, v119, v120) = (v143, v182, v141, v142);
											continue 'l45;
										} else {
											(v123, v124) = (v142, v141);
											break 'b57;
										}
									} else {
										(v123, v124) = (v120, v119);
										break 'b57;
									}
								} else {
									(v123, v124) = (v120, v119);
									break 'b57;
								}
							}
							v125 = bic_r(v63, v123);
							v126 = any(&v125);
							if v126 {
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
								v187 = bsl_r(v125, v55, v124);
								v188 = orr_r(v123, v125);
								(v47, v48, v49) = (v8, v187, v188);
								break 'b8;
							} else {
								(v47, v48, v49) = (v125, v124, v123);
								break 'b8;
							}
						}
					}
				}
			} else {
				(v47, v48, v49) = (v63, splat(4294967295u32 as u32), v62);
				break 'b8;
			}
		} else {
			(v47, v48, v49) = (v3, splat(v18 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8448, 216);
			i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = fla(cx.fp as u64 + 33280, 216);
			cpy(at((cx.fp as u64 + 8448), iota(0), 216), at((cx.fp as u64 + 33280), iota(0), 216), &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
			v206 = ceq_r(v201, splat(4294967295u32 as u32));
			v208 = orr_r(v206, ceq_r(v203, splat(4294967295u32 as u32)));
			v211 = orr_r(v208, ceq_r(v205, splat(4294967295u32 as u32)));
			v212 = and_r(v47, v211);
			v213 = bsl_r(v212, splat(4294967295u32 as u32), v48);
			v214 = orr_r(v49, v212);
			v215 = bic_r(v47, v214);
			v216 = any(&v215);
			if v216 {
				(v223, v224) = (v215, splat(0u32 as u32));
				'l18: loop {
					'b28: {
						v225 = any(&v223);
						if v225 {
							v228 = clt_r(v224, splat(112u32 as u32));
							v229 = and_r(v223, v228);
							v230 = any(&v229);
							if v230 {
								v233 = add_r(v201, v224);
								{ let i = words2(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v230 {
									v240 = bsl_r(v229, add_r(v224, splat(4u32 as u32)), v224);
									(v223, v224) = (v229, v240);
									continue 'l18;
								} else {
									(v243, v244) = (v215, splat(0u32 as u32));
									break 'b28;
								}
							} else {
								(v243, v244) = (v215, splat(0u32 as u32));
								break 'b28;
							}
						} else {
							(v243, v244) = (v215, splat(0u32 as u32));
							break 'b28;
						}
					}
					'l28: loop {
						'b42: {
							v245 = any(&v243);
							if v245 {
								v248 = clt_r(v244, splat(v202 as u32));
								v249 = and_r(v243, v248);
								v250 = any(&v249);
								if v250 {
									v253 = add_r(v203, v244);
									{ let i = words2(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v250 {
										v260 = bsl_r(v249, add_r(v244, splat(4u32 as u32)), v244);
										(v243, v244) = (v249, v260);
										continue 'l28;
									} else {
										(v263, v264) = (v215, splat(0u32 as u32));
										break 'b42;
									}
								} else {
									(v263, v264) = (v215, splat(0u32 as u32));
									break 'b42;
								}
							} else {
								(v263, v264) = (v215, splat(0u32 as u32));
								break 'b42;
							}
						}
						'l42: loop {
							'b54: {
								v265 = any(&v263);
								if v265 {
									v270 = clt_r(v264, v204);
									v271 = and_r(v263, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v205, v264);
										{ let i = words2(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v264, splat(4u32 as u32)), v264);
											(v263, v264) = (v271, v282);
											continue 'l42;
										} else {
											break 'b54;
										}
									} else {
										break 'b54;
									}
								} else {
									break 'b54;
								}
							}
							'b66: {
								if ((v31 < 8u32)) {
									v287 = v31;
									break 'b66;
								} else {
									v287 = 8u32;
									break 'b66;
								}
							}
							'b77: {
								v288 = add_r(v201, splat(0u32 as u32));
								{ let i = words2(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words2(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words2(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words2(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v216 {
												v320 = v301.wrapping_add(1u32);
												if v216 {
													if ((v320 < v287)) {
														v301 = v320;
														continue 'l81;
													} else {
														(v328, v329) = (v215, splat(0u32 as u32));
														break 'b77;
													}
												} else {
													(v328, v329) = (v215, splat(0u32 as u32));
													break 'b77;
												}
											} else {
												(v328, v329) = (v215, splat(0u32 as u32));
												break 'b77;
											}
										}
									} else {
										(v328, v329) = (v215, splat(0u32 as u32));
										break 'b77;
									}
								} else {
									(v328, v329) = (v215, splat(0u32 as u32));
									break 'b77;
								}
							}
							'l77: loop {
								'b90: {
									v330 = any(&v328);
									if v330 {
										v343 = clt_r(v329, v196);
										v344 = and_r(v328, v343);
										v345 = any(&v344);
										if v345 {
											v350 = add_r(add_r(v205, mul_r(v329, splat(200u32 as u32))), splat(0u32 as u32));
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 2])));
											v353 = i46cdd481f457e64d(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words2(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v355 = bic_r(v344, v214);
											v356 = any(&v355);
											if v356 {
												v360 = bsl_r(v355, add_r(v329, splat(1u32 as u32)), v329);
												(v328, v329) = (v355, v360);
												continue 'l77;
											} else {
												break 'b90;
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v332 = add_r(v201, splat(12u32 as u32));
								{ let i = words2(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i747e6068344055c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								i53410e3ed883f9be(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
								v340 = bsl_r(v215, v201, v213);
								v219 = v340;
								break 'b16;
							}
						}
					}
				}
			} else {
				v219 = v213;
				break 'b16;
			}
		} else {
			v219 = v48;
			break 'b16;
		}
	}
	return v219;
}

/// `k0_pass_keep_items_inner`, called.
pub(super) unsafe fn i89ca456aac142cea(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `plan_lines_list_inner`, called.
pub(super) unsafe fn i89e76de66857f0da(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v126: R<2>;
	let mut v142: R<2>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64 + 7936);
	v54 = (cx.fp as u64 + 13568);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64 + 38912);
	{ let f = [(v56 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v54 as u64) as *mut u8, 176); }
	{ let f = [(v54 as u64); 8]; core::ptr::copy(f[first(&v10)] as *const u8, (v53 as u64) as *mut u8, 176); }
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v111 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
			v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v114 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
			v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v118 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
			(v121, v122, v123) = (v97, splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v124 = any(&v121);
					if v124 {
						v135 = clt_r(v122, splat(v116 as u32));
						v136 = and_r(v121, v135);
						v137 = any(&v136);
						if v137 {
							'b19: {
								v142 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v122)), splat(416u32 as u32));
								v145 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v136, v142), 1);
								v147 = cne_r(v145, splat(0u32 as u32));
								v148 = and_r(v136, v147);
								v149 = any(&v148);
								if v149 {
									v153 = add_r(splat(v118 as u32), mul_r(splat(4u32 as u32), v123));
									{ let i = words2(v153); stj_u32(v148, v122, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v158 = bsl_r(v148, add_r(v123, splat(1u32 as u32)), v123);
									v161 = v158;
									break 'b19;
								} else {
									v161 = v123;
									break 'b19;
								}
							}
							v162 = bic_r(v136, v96);
							v163 = any(&v162);
							if v163 {
								v166 = bsl_r(v162, add_r(v122, splat(1u32 as u32)), v122);
								(v121, v122, v123) = (v162, v166, v161);
								continue 'l11;
							} else {
								v126 = v161;
								break 'b16;
							}
						} else {
							v126 = v123;
							break 'b16;
						}
					} else {
						v126 = v123;
						break 'b16;
					}
				}
				(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v126)[last(&v97)] as u32));
				(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `ix_place_pass`, called.
pub(super) unsafe fn i8a91963654e7df88(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: u32, a3: R<4>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>) {
	let mut v0: R<2>;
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
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v47: R<4>;
	let mut v52: R<2>;
	v0 = k;
	v11 = (l64(a0)[first(&v0)] as u64);
	v13 = eq64(a0, splat64(v11 as u64));
	v14 = bic_r(v0, v13);
	v15 = (l64(a1)[first(&v0)] as u64);
	v17 = eq64(a1, splat64(v15 as u64));
	v18 = bic_r(v0, v17);
	v19 = orr_r(v14, v18);
	v20 = (l64(a3)[first(&v0)] as u64);
	v22 = eq64(a3, splat64(v20 as u64));
	v23 = bic_r(v0, v22);
	v24 = orr_r(v19, v23);
	v25 = any(&v24);
	if v25 {
		v29 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
		v30 = lda_u32(v29, v0);
		v32 = cne_r(v30, splat(0u32 as u32));
		v33 = bic_r(v0, v32);
		v34 = bsl_r(v33, a4, a5);
		v35 = lda_u32(v29, v0);
		v37 = cne_r(v35, splat(0u32 as u32));
		v38 = bic_r(v0, v37);
		v39 = bsl_r(v38, a5, a4);
		v42 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
		v43 = id49074194ecbe3b2(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, a3, v34, a6, v42, a7);
		v47 = add64(a3, cat_w(add_r(v39, mul_r(splat(4u32 as u32), v43)), R([vdupq_n_u32(0); 2])));
		v52 = lda_u32(add64(a3, cat_w(add_r(v34, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 2]))), v0);
		sta_u32(v47, v0, v52);
		return ;
	} else {
		ic2d3ecf1449f86eb(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v11, v15, a2, v20, a4, a5, a6, a7);
		return ;
	}
}

/// `phase_pstarts`, called.
pub(super) unsafe fn i8a9d43061a201053(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: R<2>;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	'b3: {
		v0 = k;
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v10 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v12 = add_r(splat(v10 as u32), mul_r(splat(4u32 as u32), a2));
		v14 = add64(splat64(v8 as u64), cat_w(v12, R([vdupq_n_u32(0); 2])));
		v15 = ceq_r(a2, splat(0u32 as u32));
		v16 = v15;
		v17 = bic_r(v0, v16);
		v18 = any(&v17);
		if v18 {
			v20 = iaa1cf946555fd13a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, a2);
			v22 = iaa1cf946555fd13a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v17, a0, a1, sub_r(a2, splat(1u32 as u32)));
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
	{ let i = words2(v12); stj_u32(v0, bsl_r(v29, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	return ;
}

/// `wave_head_scan_items_inner`, called.
pub(super) unsafe fn i8ac1a17faa44b5d5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v117: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64 + 7680);
	v44 = (cx.fp as u64 + 13312);
	ideb17078baaa5355(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64 + 37376);
	{ let f = [(v46 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v44 as u64) as *mut u8, 176); }
	{ let f = [(v44 as u64); 8]; core::ptr::copy(f[first(&v6)] as *const u8, (v43 as u64) as *mut u8, 176); }
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i713e395c30bed966(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 2])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla(cx.fp as u64 + 20480, 176);
								cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words2(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52)] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `ord_rank`, called.
pub(super) unsafe fn i8b132df019b0df1f(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1)] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, splat(a1 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, splat(a1 as u32), v17);
			(v27, v28, v29) = (v1, v16, v16);
			'l3: loop {
				v30 = any(&v27);
				if v30 {
					v33 = clt_r(v28, v21);
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = cne_r(v28, a2);
							v39 = v38;
							v40 = and_r(v34, v39);
							v41 = any(&v40);
							if v41 {
								v44 = add64(a0, splat64(44u64 as u64));
								v45 = lda_u32(v44, v40);
								v46 = add_r(v45, v28);
								v47 = lda_u32(v44, v40);
								v49 = ia29835299b463c20(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v40, a0, v46, add_r(v47, a2));
								v50 = bsl_r(v40, v49, v38);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v38;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = bic_r(v34, v54);
						v58 = bsl_r(v34, add_r(v29, bsl_r(v55, splat(0u32 as u32), splat(1u32 as u32))), v29);
						if v35 {
							v61 = bsl_r(v34, add_r(v28, splat(1u32 as u32)), v28);
							(v27, v28, v29) = (v34, v61, v58);
							continue 'l3;
						} else {
							v25 = v58;
							break 'b4;
						}
					} else {
						v25 = v29;
						break 'b4;
					}
				} else {
					v25 = v29;
					break 'b4;
				}
			}
		} else {
			v23 = i46fdd699e5237acc(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `enc_word`, called.
pub(super) unsafe fn i8b3e6d50b41899b8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v107: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v119: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v200: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v121: R<4>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<4>;
	let mut v208: R<4>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v213: R<4>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<4>;
	let mut v222: R<2>;
	let mut v223: R<4>;
	let mut v224: R<4>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v122: R<4>;
	let mut v123: R<2>;
	let mut v231: bool;
	let mut v225: R<2>;
	let mut v226: bool;
	let mut v140: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v150: R<4>;
	let mut v155: R<4>;
	let mut v158: R<4>;
	let mut v161: R<4>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v233: R<4>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v178: R<4>;
	let mut v186: R<4>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: bool;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v191: R<2>;
	let mut v250: R<4>;
	let mut v251: R<4>;
	let mut v253: R<4>;
	let mut v256: R<4>;
	let mut v310: R<4>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v313: R<2>;
	let mut v314: R<4>;
	let mut v315: R<4>;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v258: R<4>;
	let mut v260: R<4>;
	let mut v262: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v275: R<4>;
	let mut v283: R<4>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v322: bool;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: bool;
	let mut v288: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: bool;
	let mut v689: u64;
	let mut v693: R<4>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: bool;
	let mut v700: R<2>;
	let mut v701: R<4>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v340: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v324: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v500: R<4>;
	let mut v501: R<4>;
	let mut v503: R<2>;
	let mut v504: R<4>;
	let mut v506: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v536: R<4>;
	let mut v515: R<4>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v709: R<2>;
	let mut v710: R<4>;
	let mut v712: R<4>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v718: R<2>;
	let mut v727: R<2>;
	let mut v728: R<2>;
	let mut v729: R<4>;
	let mut v721: R<2>;
	let mut v722: R<4>;
	let mut v723: R<4>;
	let mut v702: R<2>;
	let mut v703: R<4>;
	let mut v354: bool;
	let mut v537: bool;
	let mut v516: R<4>;
	let mut v522: R<4>;
	let mut v524: R<4>;
	let mut v525: R<4>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: R<4>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: bool;
	let mut v730: bool;
	let mut v724: R<2>;
	let mut v725: bool;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: bool;
	let mut v356: R<4>;
	let mut v540: R<2>;
	let mut v541: R<2>;
	let mut v542: bool;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v590: bool;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: bool;
	let mut v732: R<4>;
	let mut v784: R<4>;
	let mut v785: R<4>;
	let mut v787: R<2>;
	let mut v788: R<4>;
	let mut v790: R<4>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v796: R<2>;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v801: R<4>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v371: R<4>;
	let mut v372: R<4>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: bool;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v546: R<4>;
	let mut v548: R<2>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v569: R<4>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v593: R<4>;
	let mut v594: R<4>;
	let mut v596: R<2>;
	let mut v599: R<2>;
	let mut v744: R<4>;
	let mut v748: R<4>;
	let mut v749: R<4>;
	let mut v751: R<4>;
	let mut v753: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v761: R<2>;
	let mut v762: R<2>;
	let mut v766: R<4>;
	let mut v774: R<4>;
	let mut v775: R<2>;
	let mut v776: bool;
	let mut v733: R<2>;
	let mut v734: R<4>;
	let mut v735: R<2>;
	let mut v802: bool;
	let mut v384: R<4>;
	let mut v385: R<2>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v391: R<4>;
	let mut v392: R<4>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v398: R<2>;
	let mut v399: R<2>;
	let mut v400: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: bool;
	let mut v410: R<4>;
	let mut v583: R<2>;
	let mut v600: R<2>;
	let mut v602: R<4>;
	let mut v603: R<4>;
	let mut v606: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v610: R<2>;
	let mut v612: R<2>;
	let mut v613: R<2>;
	let mut v614: R<4>;
	let mut v780: R<2>;
	let mut v809: R<2>;
	let mut v810: R<2>;
	let mut v811: bool;
	let mut v804: R<4>;
	let mut v413: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v615: bool;
	let mut v814: R<4>;
	let mut v815: R<4>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v820: R<2>;
	let mut v805: R<4>;
	let mut v806: R<2>;
	let mut v418: R<4>;
	let mut v419: R<4>;
	let mut v422: R<2>;
	let mut v425: R<2>;
	let mut v490: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v617: R<4>;
	let mut v821: bool;
	let mut v426: R<4>;
	let mut v427: R<4>;
	let mut v428: R<4>;
	let mut v431: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<4>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v632: R<4>;
	let mut v633: R<4>;
	let mut v636: R<4>;
	let mut v638: R<4>;
	let mut v639: R<4>;
	let mut v641: R<2>;
	let mut v642: R<2>;
	let mut v645: R<4>;
	let mut v646: R<4>;
	let mut v648: R<4>;
	let mut v651: R<4>;
	let mut v652: R<2>;
	let mut v656: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v665: R<4>;
	let mut v673: R<4>;
	let mut v674: R<2>;
	let mut v675: bool;
	let mut v618: R<4>;
	let mut v619: R<2>;
	let mut v853: R<2>;
	let mut v854: R<2>;
	let mut v855: bool;
	let mut v444: bool;
	let mut v679: R<2>;
	let mut v859: R<2>;
	let mut v863: R<4>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v823: R<2>;
	let mut v825: R<4>;
	let mut v826: R<4>;
	let mut v828: R<2>;
	let mut v832: R<2>;
	let mut v833: R<2>;
	let mut v834: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v841: R<4>;
	let mut v849: R<4>;
	let mut v850: bool;
	let mut v447: R<2>;
	let mut v448: R<2>;
	let mut v449: bool;
	let mut v876: R<2>;
	let mut v453: R<4>;
	let mut v455: R<4>;
	let mut v458: R<4>;
	let mut v459: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v465: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v472: R<4>;
	let mut v480: R<4>;
	let mut v481: R<2>;
	let mut v482: bool;
	let mut v486: R<2>;
	'b5: {
		v7 = k;
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v39 = (((a0.wrapping_add(248u64) as u64)) as *const u64).read_unaligned();
		v41 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
		v47 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
		v48 = add_r(a2, splat(0u32 as u32));
		v51 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v48), 1);
		v52 = add_r(a2, splat(4u32 as u32));
		v55 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v52), 1);
		v56 = add_r(a2, splat(8u32 as u32));
		v59 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v56), 1);
		v60 = add_r(a2, splat(12u32 as u32));
		v63 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v60), 1);
		v64 = add_r(a2, splat(16u32 as u32));
		v67 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v64), 1);
		v68 = add_r(a2, splat(24u32 as u32));
		v71 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v68), 1);
		v72 = add_r(a2, splat(32u32 as u32));
		v75 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v72), 1);
		v76 = add_r(a2, splat(40u32 as u32));
		v79 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v7, v76), 1);
		v80 = ceq_r(v51, splat(1u32 as u32));
		v81 = ceq_r(v51, splat(3u32 as u32));
		v83 = orr_r(v80, v81);
		v84 = and_r(v7, v83);
		v85 = any(&v84);
		if v85 {
			v88 = ceq_r(v55, splat(0u32 as u32));
			v89 = and_r(v84, v88);
			v90 = bic_r(v84, v89);
			v91 = any(&v90);
			if v91 {
				v101 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v102 = cat_w(v55, R([vdupq_n_u32(0); 2]));
				v104 = lo::<2, 4>(bsl_w(v90, { let w0 = l64(v101); let w1 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v105 = add64(v101, splat64(63u64 as u64));
				v107 = add64(bsl_w(v90, { let w0 = l64(v105); let w1 = l64(v102); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v110 = lt64(v107, cat_w(v59, R([vdupq_n_u32(0); 2])));
				v111 = bic_r(v90, v110);
				v113 = bsl_r(v111, v59, (lo::<2, 4>(v107)));
				(v116, v117, v118) = (v90, v104, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v119 = any(&v116);
						if v119 {
							v126 = clt_r(v117, v113);
							v127 = and_r(v116, v126);
							v128 = any(&v127);
							if v128 {
								'b25: {
									v131 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v127, a0, a3, v117);
									v132 = v131;
									v134 = sub64(v132, v71);
									v135 = v81;
									v136 = and_r(v127, v135);
									v137 = any(&v136);
									if v137 {
										v140 = cat_w(v117, R([vdupq_n_u32(0); 2]));
										v143 = mul64(v140, cat_w((lo::<2, 4>(v75)), R([vdupq_n_u32(0); 2])));
										v144 = cat_w(v117, R([vdupq_n_u32(0); 2]));
										v150 = shl64(mul64(v144, sar64(v75, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v155 = sub64(v134, add64(v150, shr64(v143, (16u64 as u32) % 64)));
										v158 = bsl_w(v136, sub64(v155, v79), v134);
										v161 = v158;
										break 'b25;
									} else {
										v161 = v134;
										break 'b25;
									}
								}
								v163 = mul64(cat_w(v117, R([vdupq_n_u32(0); 2])), v102);
								v165 = ge64(v163, add64(v101, splat64(64u64 as u64)));
								v169 = orr_r(v165, ge64(v101, add64(v163, v102)));
								v170 = and_r(v127, v169);
								v171 = bic_r(v127, v170);
								v173 = ge64(v163, v101);
								v174 = bic_r(v171, v173);
								v178 = shlv64(v161, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v163, v101))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v186 = bsl_w(v127, orr_r(v118, bsl_w(v171, bsl_w(v174, shrv64(v161, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v101, v163))), R([vdupq_n_u32(0); 2]))), splat(63))), v178), splat64(0u64 as u64))), v118);
								v187 = bic_r(v127, v89);
								v188 = any(&v187);
								if v188 {
									v191 = bsl_r(v187, add_r(v117, splat(1u32 as u32)), v117);
									(v116, v117, v118) = (v187, v191, v186);
									continue 'l6;
								} else {
									v121 = v186;
									break 'b16;
								}
							} else {
								v121 = v118;
								break 'b16;
							}
						} else {
							v121 = v118;
							break 'b16;
						}
					}
					v122 = bsl_w(v90, v121, splat64(0u64 as u64));
					v123 = orr_r(v89, v90);
					(v94, v95, v96) = (v123, v121, v122);
					break 'b5;
				}
			} else {
				(v94, v95, v96) = (v89, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v94, v95, v96) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v97 = bic_r(v7, v94);
		v98 = any(&v97);
		if v98 {
			'b18: {
				v195 = ceq_r(v51, splat(2u32 as u32));
				v196 = and_r(v97, v195);
				v197 = any(&v196);
				if v197 {
					v203 = ceq_r(a4, splat(0u32 as u32));
					v204 = bic_r(v196, v203);
					v205 = bsl_r(v204, v63, v55);
					v207 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v208 = cat_w(v205, R([vdupq_n_u32(0); 2]));
					v210 = lo::<2, 4>(bsl_w(v196, { let w0 = l64(v207); let w1 = l64(v208); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v211 = add64(v207, splat64(63u64 as u64));
					v213 = add64(bsl_w(v196, { let w0 = l64(v211); let w1 = l64(v208); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v216 = lt64(v213, cat_w(v67, R([vdupq_n_u32(0); 2])));
					v217 = bic_r(v196, v216);
					v219 = bsl_r(v217, v67, (lo::<2, 4>(v213)));
					(v228, v229, v230) = (v196, v210, v95);
					'l17: loop {
						'b28: {
							v231 = any(&v228);
							if v231 {
								v239 = clt_r(v229, v219);
								v240 = and_r(v228, v239);
								v241 = any(&v240);
								if v241 {
									'b38: {
										v244 = icf1382c90065ed77(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v240, a0, a3, v229);
										v245 = and_r(v240, v203);
										v246 = bic_r(v240, v203);
										v247 = any(&v245);
										if v247 {
											v250 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v245, a0, a3, v244);
											v251 = v250;
											v253 = sub64(v251, v71);
											v256 = v253;
											break 'b38;
										} else {
											v256 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v258 = bsl_w(v246, cat_w(v244, R([vdupq_n_u32(0); 2])), v256);
									v260 = mul64(cat_w(v229, R([vdupq_n_u32(0); 2])), v208);
									v262 = ge64(v260, add64(v207, splat64(64u64 as u64)));
									v266 = orr_r(v262, ge64(v207, add64(v260, v208)));
									v267 = and_r(v240, v266);
									v268 = bic_r(v240, v267);
									v270 = ge64(v260, v207);
									v271 = bic_r(v268, v270);
									v275 = shlv64(v258, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v260, v207))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v283 = bsl_w(v240, orr_r(v230, bsl_w(v268, bsl_w(v271, shrv64(v258, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v207, v260))), R([vdupq_n_u32(0); 2]))), splat(63))), v275), splat64(0u64 as u64))), v230);
									v284 = bic_r(v240, v94);
									v285 = any(&v284);
									if v285 {
										v288 = bsl_r(v284, add_r(v229, splat(1u32 as u32)), v229);
										(v228, v229, v230) = (v284, v288, v283);
										continue 'l17;
									} else {
										v233 = v283;
										break 'b28;
									}
								} else {
									v233 = v230;
									break 'b28;
								}
							} else {
								v233 = v230;
								break 'b28;
							}
						}
						v234 = bic_r(v196, v94);
						v235 = bsl_w(v234, v233, v96);
						v236 = orr_r(v94, v234);
						(v222, v223, v224) = (v236, v233, v235);
						break 'b18;
					}
				} else {
					(v222, v223, v224) = (v94, v95, v96);
					break 'b18;
				}
			}
			v225 = bic_r(v97, v222);
			v226 = any(&v225);
			if v226 {
				'b37: {
					v292 = ceq_r(v51, splat(4u32 as u32));
					v293 = and_r(v225, v292);
					v294 = any(&v293);
					if v294 {
						'b40: {
							v298 = ceq_r(a4, splat(0u32 as u32));
							v299 = and_r(v293, v298);
							v300 = any(&v299);
							if v300 {
								v310 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v319, v320, v321) = (v299, v67, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v322 = any(&v319);
										if v322 {
											v328 = cgt_r(sub_r(v320, v321), splat(1u32 as u32));
											v329 = and_r(v319, v328);
											v330 = any(&v329);
											if v330 {
												v334 = R(core::array::from_fn(|r| vshlq_u32(add_r(v321, v320).0[r], vdupq_n_s32(-1))));
												v337 = add_r(add_r(splat(v41 as u32), mul_r(v334, splat(v43 as u32))), splat(48u32 as u32));
												v340 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v329, v337), 1);
												v342 = ge64(v310, v340);
												v343 = and_r(v329, v342);
												v344 = bic_r(v329, v342);
												v345 = bsl_r(v343, v334, v321);
												v346 = bsl_r(v344, v334, v320);
												v347 = bic_r(v329, v222);
												(v319, v320, v321) = (v347, v346, v345);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v324 = bic_r(v299, v222);
									(v350, v351, v352, v353) = (v324, v321, v24, v223);
									'l59: loop {
										'b76: {
											v354 = any(&v350);
											if v354 {
												v361 = clt_r(v351, v67);
												v362 = and_r(v350, v361);
												v363 = any(&v362);
												if v363 {
													'b96: {
														v367 = add_r(splat(v41 as u32), mul_r(v351, splat(v43 as u32)));
														v368 = add_r(v367, splat(48u32 as u32));
														v371 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v362, v368), 1);
														v372 = add64(v310, splat64(64u64 as u64));
														v374 = ge64(v371, v372);
														v375 = and_r(v362, v374);
														v376 = orr_r(v352, v375);
														v377 = bic_r(v362, v376);
														v378 = bic_r(v377, v222);
														v379 = any(&v378);
														if v379 {
															v384 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v378, v367), 1);
															v385 = add_r(v367, splat(8u32 as u32));
															v388 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v378, v385), 1);
															v389 = v388;
															v390 = v384;
															v391 = sub64(v389, v390);
															v392 = { let w0 = l64(v391); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v394 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v392)));
															v395 = mul_r(v351, splat(128u32 as u32));
															v396 = sub_r(v59, v395);
															v398 = clt_r(splat(128u32 as u32), v396);
															v399 = bic_r(v378, v398);
															v400 = bsl_r(v399, v396, splat(128u32 as u32));
															v402 = ceq_r(v394, splat(0u32 as u32));
															v403 = and_r(v378, v402);
															v404 = bic_r(v378, v376);
															v405 = bic_r(v404, v403);
															v406 = bic_r(v405, v222);
															v407 = any(&v406);
															if v407 {
																'b108: {
																	v413 = ge64(v371, v310);
																	v414 = bic_r(v406, v413);
																	v415 = any(&v414);
																	if v415 {
																		v418 = sub64(v310, v371);
																		v419 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																		v422 = bsl_r(v414, (lo::<2, 4>(bsl_w(v414, { let w0 = l64(v418); let w1 = l64(v419); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v425 = v422;
																		break 'b108;
																	} else {
																		v425 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v426 = add64(v310, splat64(63u64 as u64));
																v427 = sub64(v426, v371);
																v428 = cat_w(v394, R([vdupq_n_u32(0); 2]));
																v431 = add_r((lo::<2, 4>(bsl_w(v406, { let w0 = l64(v427); let w1 = l64(v428); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v433 = clt_r(v400, v431);
																v434 = bic_r(v406, v433);
																v435 = bsl_r(v434, v431, v400);
																v437 = lt64(v426, v371);
																v438 = and_r(v406, v437);
																v439 = bsl_r(v438, splat(0u32 as u32), v435);
																(v441, v442, v443) = (v406, v425, v353);
																'l114: loop {
																	v444 = any(&v441);
																	if v444 {
																		v447 = clt_r(v442, v439);
																		v448 = and_r(v441, v447);
																		v449 = any(&v448);
																		if v449 {
																			v453 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v448, a0, a3, add_r(v395, v442));
																			v455 = sub64(v453, v390);
																			v458 = add64(v371, mul64(cat_w(v442, R([vdupq_n_u32(0); 2])), v428));
																			v459 = ge64(v458, v372);
																			v463 = orr_r(v459, ge64(v310, add64(v458, v428)));
																			v464 = and_r(v448, v463);
																			v465 = bic_r(v448, v464);
																			v467 = ge64(v458, v310);
																			v468 = bic_r(v465, v467);
																			v472 = shlv64(v455, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v458, v310))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v480 = bsl_w(v448, orr_r(v443, bsl_w(v465, bsl_w(v468, shrv64(v455, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v310, v458))), R([vdupq_n_u32(0); 2]))), splat(63))), v472), splat64(0u64 as u64))), v443);
																			v481 = bic_r(v448, v222);
																			v482 = any(&v481);
																			if v482 {
																				v486 = bsl_r(v481, add_r(v442, splat(1u32 as u32)), v442);
																				(v441, v442, v443) = (v481, v486, v480);
																				continue 'l114;
																			} else {
																				v410 = v480;
																				break 'b96;
																			}
																		} else {
																			v410 = v443;
																			break 'b96;
																		}
																	} else {
																		v410 = v443;
																		break 'b96;
																	}
																}
															} else {
																v410 = v353;
																break 'b96;
															}
														} else {
															v410 = v353;
															break 'b96;
														}
													}
													if v379 {
														v490 = bsl_r(v378, add_r(v351, splat(1u32 as u32)), v351);
														(v350, v351, v352, v353) = (v378, v490, v376, v410);
														continue 'l59;
													} else {
														v356 = v410;
														break 'b76;
													}
												} else {
													v356 = v353;
													break 'b76;
												}
											} else {
												v356 = v353;
												break 'b76;
											}
										}
										v357 = bsl_w(v324, v356, v224);
										v358 = orr_r(v222, v324);
										(v313, v314, v315) = (v358, v356, v357);
										break 'b40;
									}
								}
							} else {
								(v313, v314, v315) = (v222, v223, v224);
								break 'b40;
							}
						}
						v316 = bic_r(v293, v313);
						v317 = any(&v316);
						if v317 {
							'b61: {
								v494 = cgt_r(v55, splat(0u32 as u32));
								v495 = and_r(v316, v494);
								v496 = any(&v495);
								if v496 {
									v500 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v501 = cat_w(v55, R([vdupq_n_u32(0); 2]));
									v503 = lo::<2, 4>(bsl_w(v495, { let w0 = l64(v500); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v504 = add64(v500, splat64(63u64 as u64));
									v506 = add64(bsl_w(v495, { let w0 = l64(v504); let w1 = l64(v501); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v509 = lt64(v506, cat_w(v67, R([vdupq_n_u32(0); 2])));
									v510 = bic_r(v495, v509);
									v512 = bsl_r(v510, v67, (lo::<2, 4>(v506)));
									(v534, v535, v536) = (v495, v503, v314);
									'l60: loop {
										v537 = any(&v534);
										if v537 {
											v540 = clt_r(v535, v512);
											v541 = and_r(v534, v540);
											v542 = any(&v541);
											if v542 {
												v546 = mul64(cat_w(v535, R([vdupq_n_u32(0); 2])), v501);
												v548 = add_r(splat(v41 as u32), mul_r(v535, splat(v43 as u32)));
												v551 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v541, v548), 1);
												v552 = v551;
												v554 = sub64(v552, v71);
												v556 = ge64(v546, add64(v500, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v500, add64(v546, v501)));
												v561 = and_r(v541, v560);
												v562 = bic_r(v541, v561);
												v564 = ge64(v546, v500);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v546, v500))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v577 = bsl_w(v541, orr_r(v536, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v500, v546))), R([vdupq_n_u32(0); 2]))), splat(63))), v569), splat64(0u64 as u64))), v536);
												v578 = bic_r(v541, v313);
												v579 = any(&v578);
												if v579 {
													v583 = bsl_r(v578, add_r(v535, splat(1u32 as u32)), v535);
													(v534, v535, v536) = (v578, v583, v577);
													continue 'l60;
												} else {
													v515 = v577;
													break 'b61;
												}
											} else {
												v515 = v536;
												break 'b61;
											}
										} else {
											v515 = v536;
											break 'b61;
										}
									}
								} else {
									v515 = v314;
									break 'b61;
								}
							}
							v516 = cat_w(v67, R([vdupq_n_u32(0); 2]));
							v522 = mul64(add64(shr64(add64(mul64(v516, cat_w(v55, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v524 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v525 = add64(v524, splat64(64u64 as u64));
							v527 = ge64(v522, v525);
							v528 = and_r(v316, v527);
							v529 = bsl_w(v528, v515, v315);
							v530 = orr_r(v313, v528);
							v531 = bic_r(v316, v530);
							v532 = any(&v531);
							if v532 {
								'b89: {
									v587 = lt64(v522, v524);
									v588 = and_r(v531, v587);
									v589 = bic_r(v531, v587);
									v590 = any(&v588);
									if v590 {
										v593 = sub64(v524, v522);
										v594 = cat_w(v63, R([vdupq_n_u32(0); 2]));
										v596 = lo::<2, 4>(bsl_w(v588, { let w0 = l64(v593); let w1 = l64(v594); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v599 = v596;
										break 'b89;
									} else {
										v599 = splat(v28 as u32);
										break 'b89;
									}
								}
								v600 = bsl_r(v589, splat(0u32 as u32), v599);
								v602 = sub64(add64(v524, splat64(63u64 as u64)), v522);
								v603 = cat_w(v63, R([vdupq_n_u32(0); 2]));
								v606 = add_r((lo::<2, 4>(bsl_w(v531, { let w0 = l64(v602); let w1 = l64(v603); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v608 = clt_r(v67, v606);
								v609 = bic_r(v531, v608);
								v610 = bsl_r(v609, v606, v67);
								(v612, v613, v614) = (v531, v600, v515);
								'l97: loop {
									'b111: {
										v615 = any(&v612);
										if v615 {
											v622 = clt_r(v613, v610);
											v623 = and_r(v612, v622);
											v624 = any(&v623);
											if v624 {
												v628 = add_r(splat(v41 as u32), mul_r(v613, splat(v43 as u32)));
												v629 = add_r(v628, splat(8u32 as u32));
												v632 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v629), 1);
												v633 = v632;
												v636 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v628), 1);
												v638 = sub64(v633, v636);
												v639 = { let w0 = l64(v638); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v641 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v639)));
												v642 = add_r(v628, splat(48u32 as u32));
												v645 = ld_u64((0u64.wrapping_add((v39 as u64))) as *const u8, ix_on(v623, v642), 1);
												v646 = shl64(v645, (7u64 as u32) % 64);
												v648 = orr_r(v646, cat_w(v641, R([vdupq_n_u32(0); 2])));
												v651 = add64(v522, mul64(cat_w(v613, R([vdupq_n_u32(0); 2])), v603));
												v652 = ge64(v651, v525);
												v656 = orr_r(v652, ge64(v524, add64(v651, v603)));
												v657 = and_r(v623, v656);
												v658 = bic_r(v623, v657);
												v660 = ge64(v651, v524);
												v661 = bic_r(v658, v660);
												v665 = shlv64(v648, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v651, v524))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v673 = bsl_w(v623, orr_r(v614, bsl_w(v658, bsl_w(v661, shrv64(v648, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v524, v651))), R([vdupq_n_u32(0); 2]))), splat(63))), v665), splat64(0u64 as u64))), v614);
												v674 = bic_r(v623, v530);
												v675 = any(&v674);
												if v675 {
													v679 = bsl_r(v674, add_r(v613, splat(1u32 as u32)), v613);
													(v612, v613, v614) = (v674, v679, v673);
													continue 'l97;
												} else {
													v617 = v673;
													break 'b111;
												}
											} else {
												v617 = v614;
												break 'b111;
											}
										} else {
											v617 = v614;
											break 'b111;
										}
									}
									v618 = bsl_w(v531, v617, v529);
									v619 = orr_r(v530, v531);
									(v303, v304, v305) = (v619, v617, v618);
									break 'b37;
								}
							} else {
								(v303, v304, v305) = (v530, v515, v529);
								break 'b37;
							}
						} else {
							(v303, v304, v305) = (v313, v314, v315);
							break 'b37;
						}
					} else {
						(v303, v304, v305) = (v222, v223, v224);
						break 'b37;
					}
				}
				v306 = bic_r(v225, v303);
				v307 = any(&v306);
				if v307 {
					'b58: {
						v683 = ceq_r(v51, splat(5u32 as u32));
						v684 = and_r(v306, v683);
						v685 = any(&v684);
						if v685 {
							'b63: {
								v689 = v39.wrapping_add(((v45 as u64)));
								v693 = add64(splat64(v689 as u64), cat_w(mul_r(mul_r(splat(8u32 as u32), a5), splat(v47 as u32)), R([vdupq_n_u32(0); 2])));
								v695 = ceq_r(a4, splat(1u32 as u32));
								v696 = and_r(v684, v695);
								v697 = any(&v696);
								if v697 {
									v706 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v707 = cat_w(v55, R([vdupq_n_u32(0); 2]));
									v709 = lo::<2, 4>(bsl_w(v696, { let w0 = l64(v706); let w1 = l64(v707); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v710 = add64(v706, splat64(63u64 as u64));
									v712 = add64(bsl_w(v696, { let w0 = l64(v710); let w1 = l64(v707); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v715 = lt64(v712, cat_w(v67, R([vdupq_n_u32(0); 2])));
									v716 = bic_r(v696, v715);
									v718 = bsl_r(v716, v67, (lo::<2, 4>(v712)));
									(v727, v728, v729) = (v696, v709, v304);
									'l62: loop {
										'b83: {
											v730 = any(&v727);
											if v730 {
												v738 = clt_r(v728, v718);
												v739 = and_r(v727, v738);
												v740 = any(&v739);
												if v740 {
													v744 = mul64(cat_w(v728, R([vdupq_n_u32(0); 2])), v707);
													v748 = lda_u64(add64(v693, cat_w(mul_r(splat(8u32 as u32), v728), R([vdupq_n_u32(0); 2]))), v739);
													v749 = v748;
													v751 = sub64(v749, v71);
													v753 = ge64(v744, add64(v706, splat64(64u64 as u64)));
													v757 = orr_r(v753, ge64(v706, add64(v744, v707)));
													v758 = and_r(v739, v757);
													v759 = bic_r(v739, v758);
													v761 = ge64(v744, v706);
													v762 = bic_r(v759, v761);
													v766 = shlv64(v751, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v744, v706))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v774 = bsl_w(v739, orr_r(v729, bsl_w(v759, bsl_w(v762, shrv64(v751, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v706, v744))), R([vdupq_n_u32(0); 2]))), splat(63))), v766), splat64(0u64 as u64))), v729);
													v775 = bic_r(v739, v303);
													v776 = any(&v775);
													if v776 {
														v780 = bsl_r(v775, add_r(v728, splat(1u32 as u32)), v728);
														(v727, v728, v729) = (v775, v780, v774);
														continue 'l62;
													} else {
														v732 = v774;
														break 'b83;
													}
												} else {
													v732 = v729;
													break 'b83;
												}
											} else {
												v732 = v729;
												break 'b83;
											}
										}
										v733 = bic_r(v696, v303);
										v734 = bsl_w(v733, v732, v305);
										v735 = orr_r(v303, v733);
										(v721, v722, v723) = (v735, v732, v734);
										break 'b63;
									}
								} else {
									(v721, v722, v723) = (v303, v304, v305);
									break 'b63;
								}
							}
							v724 = bic_r(v684, v721);
							v725 = any(&v724);
							if v725 {
								v784 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v785 = cat_w(v63, R([vdupq_n_u32(0); 2]));
								v787 = lo::<2, 4>(bsl_w(v724, { let w0 = l64(v784); let w1 = l64(v785); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v788 = add64(v784, splat64(63u64 as u64));
								v790 = add64(bsl_w(v724, { let w0 = l64(v788); let w1 = l64(v785); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v793 = lt64(v790, cat_w(v59, R([vdupq_n_u32(0); 2])));
								v794 = bic_r(v724, v793);
								v796 = bsl_r(v794, v59, (lo::<2, 4>(v790)));
								(v799, v800, v801) = (v724, v787, v722);
								'l84: loop {
									'b100: {
										v802 = any(&v799);
										if v802 {
											v809 = clt_r(v800, v796);
											v810 = and_r(v799, v809);
											v811 = any(&v810);
											if v811 {
												v814 = i74972958469558eb(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v810, a0, a3, v800);
												v815 = v814;
												(v818, v819, v820) = (v810, splat(0u32 as u32), v67);
												'l107: loop {
													'b119: {
														v821 = any(&v818);
														if v821 {
															v853 = clt_r(v819, v820);
															v854 = and_r(v818, v853);
															v855 = any(&v854);
															if v855 {
																v859 = R(core::array::from_fn(|r| vshlq_u32(add_r(v819, v820).0[r], vdupq_n_s32(-1))));
																v863 = lda_u64(add64(v693, cat_w(mul_r(splat(8u32 as u32), v859), R([vdupq_n_u32(0); 2]))), v854);
																v866 = lt64s(v863, v815);
																v867 = and_r(v854, v866);
																v868 = bic_r(v854, v866);
																v870 = bsl_r(v867, add_r(v859, splat(1u32 as u32)), v819);
																v871 = bsl_r(v868, v859, v820);
																v872 = bic_r(v854, v721);
																(v818, v819, v820) = (v872, v870, v871);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v823 = bic_r(v810, v721);
													v825 = mul64(cat_w(v800, R([vdupq_n_u32(0); 2])), v785);
													v826 = cat_w(v819, R([vdupq_n_u32(0); 2]));
													v828 = ge64(v825, add64(v784, splat64(64u64 as u64)));
													v832 = orr_r(v828, ge64(v784, add64(v825, v785)));
													v833 = and_r(v823, v832);
													v834 = bic_r(v823, v833);
													v836 = ge64(v825, v784);
													v837 = bic_r(v834, v836);
													v841 = shlv64(v826, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v825, v784))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v849 = bsl_w(v823, orr_r(v801, bsl_w(v834, bsl_w(v837, shrv64(v826, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v784, v825))), R([vdupq_n_u32(0); 2]))), splat(63))), v841), splat64(0u64 as u64))), v801);
													v850 = any(&v823);
													if v850 {
														v876 = bsl_r(v823, add_r(v800, splat(1u32 as u32)), v800);
														(v799, v800, v801) = (v823, v876, v849);
														continue 'l84;
													} else {
														v804 = v849;
														break 'b100;
													}
												}
											} else {
												v804 = v801;
												break 'b100;
											}
										} else {
											v804 = v801;
											break 'b100;
										}
									}
									v805 = bsl_w(v724, v804, v723);
									v806 = orr_r(v721, v724);
									(v700, v701) = (v806, v805);
									break 'b58;
								}
							} else {
								(v700, v701) = (v721, v723);
								break 'b58;
							}
						} else {
							(v700, v701) = (v303, v305);
							break 'b58;
						}
					}
					v702 = bic_r(v306, v700);
					v703 = bsl_w(v702, splat64(0u64 as u64), v701);
					v200 = v703;
					break 'b13;
				} else {
					v200 = v305;
					break 'b13;
				}
			} else {
				v200 = v224;
				break 'b13;
			}
		} else {
			v200 = v96;
			break 'b13;
		}
	}
	return v200;
}

/// `merge_places_items_n`, called.
pub(super) unsafe fn i8b455222e8ee227f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v76: R<4>;
	let mut v80: R<4>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v114: R<4>;
	let mut v118: R<4>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v130: R<4>;
	let mut v131: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	'b3: {
		v2 = k;
		v11 = fla(cx.fp as u64 + 7424, 216);
		v12 = fla(cx.fp as u64 + 14336, 216);
		i3adfb3ce3120c4a1(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 82432, 216);
		cpy(at((cx.fp as u64 + 14336), iota(0), 216), at((cx.fp as u64 + 82432), iota(0), 216), &v2, 216);
		cpy(at((cx.fp as u64 + 7424), iota(0), 216), at((cx.fp as u64 + 14336), iota(0), 216), &v2, 216);
		v17 = fla(cx.fp as u64 + 21248, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v19);
		v21 = fla(cx.fp as u64 + 7636, 216);
		v22 = ld_u32(((cx.fp as u64 + 7636)) as *const u8, iota(0), 216);
		v23 = fla(cx.fp as u64 + 23296, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			ie6d46ece8334572f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		} else {
			i6774239f4e266b63(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, v20, v22);
			v34 = fla(cx.fp as u64 + 65536, 64);
			cpy(at((cx.fp as u64 + 23296), iota(0), 64), at((cx.fp as u64 + 65536), iota(0), 64), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpy(at((cx.fp as u64 + 21248), iota(0), 64), at((cx.fp as u64 + 23296), iota(0), 64), &v2, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v2, a0, v38);
		v40 = fla(cx.fp as u64 + 62464, 64);
		cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v2, 64);
		v42 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v2);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v2, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v51 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v53 = lda_u32(add64(v51, splat64(0u64 as u64)), v47);
				v54 = fla(cx.fp as u64 + 25600, 216);
				v55 = (l64(v11)[first(&v47)] as u64);
				v57 = eq64(v11, splat64(v55 as u64));
				v58 = bic_r(v47, v57);
				v59 = any(&v58);
				if v59 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v65 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v69 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 25600), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v72 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
				v73 = fla(cx.fp as u64 + 32512, 216);
				if v59 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v76 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v80 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 32512), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b12;
				}
			}
			'b15: {
				v84 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v85 = add_r(v72, v84);
				cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
				v87 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
				v89 = lda_u32(add64(v87, splat64(4u64 as u64)), v47);
				v90 = mul_r(v85, v89);
				v92 = cgt_r(v53, v90);
				v93 = bic_r(v47, v92);
				v94 = bsl_r(v93, v90, v53);
				v95 = fla(cx.fp as u64 + 39424, 216);
				if v59 {
					ide87f680501247a0(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11);
					v98 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				} else {
					i7620dd76b51c5a36(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55);
					v102 = fla(cx.fp as u64 + 78336, 216);
					cpy(at((cx.fp as u64 + 39424), iota(0), 216), at((cx.fp as u64 + 78336), iota(0), 216), &v47, 216);
					break 'b15;
				}
			}
			'b18: {
				v105 = ld_u32(((cx.fp as u64 + 39424)) as *const u8, iota(0), 216);
				v106 = fla(cx.fp as u64 + 46336, 480);
				v108 = splat(if ((v39 == v39)) { u32::MAX } else { 0 });
				v109 = bic_r(v47, v108);
				v110 = orr_r(v58, v109);
				v111 = any(&v110);
				if v111 {
					id224198eafefe7b2(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v11, splat64(v39 as u64));
					v114 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				} else {
					ic1a03c0c5938e735(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v55, v39);
					v118 = fla(cx.fp as u64 + 99840, 480);
					cpy(at((cx.fp as u64 + 46336), iota(0), 480), at((cx.fp as u64 + 99840), iota(0), 480), &v47, 480);
					break 'b18;
				}
			}
			v122 = ld_u32(((cx.fp as u64 + 46336).wrapping_add(228u64)) as *const u8, iota(0), 480);
			v124 = mul_r(v105, add_r(v122, splat(1u32 as u32)));
			v126 = cgt_r(v94, v124);
			v127 = bic_r(v47, v126);
			v128 = bsl_r(v127, v124, v94);
			v129 = fla(cx.fp as u64 + 7608, 216);
			v130 = ld_u64(((cx.fp as u64 + 7608)) as *const u8, iota(0), 216);
			v131 = ia26e856bc409ef3f(Cx { fp: cx.fp.wrapping_add(62464), ..cx }, v47, v130);
			cpy(at((cx.fp as u64 + 62464), iota(0), 64), at((cx.fp as u64 + 21248), iota(0), 64), &v47, 64);
			v133 = ld_u64(((cx.fp as u64 + 62464)) as *const u8, iota(0), 64);
			v135 = lda_u32(add64(v133, splat64(4u64 as u64)), v47);
			v136 = mul_r(v131, v135);
			v138 = cgt_r(v128, v136);
			v139 = bic_r(v47, v138);
			v141 = bsl_r(v47, bsl_r(v139, v136, v128), splat(0u32 as u32));
			v62 = v141;
			break 'b8;
		} else {
			v62 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v62;
}

/// `plan_lines_list_items`'s chunk of every lane.
pub(super) unsafe fn i8b887f20de70871b(cx: Cx) {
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
	i6691faf4b7955119(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_open_below`, called.
pub(super) unsafe fn i8be7a2de77b5ea6b(cx: Cx, k: R<2>, a0: u64, a1: u64) -> bool {
	let mut v10: R<2>;
	let mut v16: R<2>;
	let mut v37: bool;
	let mut v39: u32;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: bool;
	let mut v48: u64;
	let mut v49: u64;
	let mut v50: u32;
	let mut v58: bool;
	let mut v55: u32;
	let mut v56: bool;
	let mut v67: bool;
	let mut v70: bool;
	let mut v73: u8;
	let mut v74: u32;
	let mut v76: u64;
	let mut v80: bool;
	let mut v83: bool;
	let mut v60: u32;
	let mut v64: u32;
	let mut v61: u32;
	let mut v62: bool;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	let mut v118: u8;
	let mut v119: u32;
	let mut v120: u32;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v212: u32;
	let mut v210: u32;
	let mut v97: u8;
	let mut v98: u32;
	let mut v100: u64;
	let mut v106: bool;
	let mut v109: bool;
	let mut v130: bool;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v215: R<2>;
	let mut v216: u32;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v153: bool;
	let mut v219: u64;
	let mut v221: u32;
	let mut v222: bool;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v232: u32;
	let mut v234: bool;
	let mut v237: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v176: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v239: u64;
	let mut v243: u16;
	let mut v244: u32;
	let mut v245: u32;
	let mut v247: bool;
	let mut v250: bool;
	let mut v194: R<2>;
	let mut v195: u32;
	let mut v196: R<4>;
	let mut v198: i64;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v251: bool;
	let mut v274: bool;
	let mut v280: bool;
	let mut v283: bool;
	let mut v275: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v302: bool;
	let mut v253: R<2>;
	let mut v254: u32;
	let mut v255: bool;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v256: u64;
	let mut v260: u16;
	let mut v261: u32;
	let mut v263: u64;
	let mut v270: bool;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v389: u32;
	let mut v316: i64;
	let mut v320: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v325: i64;
	let mut v328: i32;
	let mut v336: u64;
	let mut v340: u32;
	let mut v288: u32;
	let mut v344: u32;
	let mut v345: u64;
	let mut v346: u32;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v291: bool;
	let mut v351: bool;
	let mut v294: bool;
	let mut v297: bool;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v364: R<2>;
	let mut v366: u64;
	let mut v368: u32;
	let mut v370: R<2>;
	let mut v373: R<2>;
	let mut v374: u32;
	let mut v375: R<4>;
	let mut v377: i64;
	let mut v379: R<2>;
	let mut v380: R<2>;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v354: bool;
	let mut v355: R<2>;
	'b3: {
		v10 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v37 = false;
		v39 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v43 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v45 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
		v47 = ((((a1.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v48 = (((a1 as u64)) as *const u64).read_unaligned();
		v49 = a0.wrapping_add(352u64);
		v50 = (((v49 as u64)) as *const u32).read_unaligned();
		if ((v50 == 4294967295u32)) {
			v58 = false;
			break 'b3;
		} else {
			'b6: {
				v55 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
				v56 = (0u32 < v55);
				if v56 {
					v67 = (0u32 < v39);
					v70 = v67;
					break 'b6;
				} else {
					v70 = v56;
					break 'b6;
				}
			}
			'b9: {
				if v70 {
					v73 = (((v41.wrapping_add(0u64) as u64)) as *const u8).read_unaligned();
					v74 = (v73 as u32);
					v76 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v80 = (v74 == ((((v76.wrapping_shr(0u64 as u32) as u32)) & 15u32)));
					v83 = v80;
					break 'b9;
				} else {
					v83 = v70;
					break 'b9;
				}
			}
			'b13: {
				if v83 {
					v60 = 0u32;
					'l12: loop {
						v61 = v60.wrapping_add(1u32);
						v62 = any(&v10);
						if v62 {
							'b23: {
								v87 = (v61 < v55);
								if v87 {
									v90 = (v61 < v39);
									v93 = v90;
									break 'b23;
								} else {
									v93 = v87;
									break 'b23;
								}
							}
							'b32: {
								if v93 {
									v97 = (((v41.wrapping_add(((v61 as u64))) as u64)) as *const u8).read_unaligned();
									v98 = (v97 as u32);
									v100 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
									v106 = (v98 == ((((v100.wrapping_shr(((4u32.wrapping_mul(v61) as u64)) as u32) as u32)) & 15u32)));
									v109 = v106;
									break 'b32;
								} else {
									v109 = v93;
									break 'b32;
								}
							}
							if v109 {
								v60 = v61;
								continue 'l12;
							} else {
								v64 = v61;
								break 'b13;
							}
						} else {
							v64 = v61;
							break 'b13;
						}
					}
				} else {
					v64 = 0u32;
					break 'b13;
				}
			}
			'b22: {
				if ((v64 == v55)) {
					if ((v55 < v39)) {
						v118 = (((v41.wrapping_add(((v55 as u64))) as u64)) as *const u8).read_unaligned();
						v119 = (v118 as u32);
						v120 = (((v49 as u64)) as *const u32).read_unaligned();
						if ((v119 == v120)) {
							(v127, v128, v129) = (v10, splat(v43 as u32), splat(v45 as u32));
							'l30: loop {
								'b41: {
									v130 = any(&v127);
									if v130 {
										v133 = clt_r(v128, v129);
										v134 = and_r(v127, v133);
										v135 = any(&v134);
										if v135 {
											v139 = R(core::array::from_fn(|r| vshlq_u32(add_r(v128, v129).0[r], vdupq_n_s32(-1))));
											v140 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v134, splat64(a0 as u64), splat64(a1 as u64), v139, splat(v55 as u32));
											v142 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v140.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v143 = and_r(v134, v142);
											v144 = bic_r(v134, v142);
											v146 = bsl_r(v143, add_r(v139, splat(1u32 as u32)), v128);
											v147 = bsl_r(v144, v139, v129);
											(v127, v128, v129) = (v134, v146, v147);
											continue 'l30;
										} else {
											(v150, v151, v152) = (v10, v128, splat(v45 as u32));
											break 'b41;
										}
									} else {
										(v150, v151, v152) = (v10, v128, splat(v45 as u32));
										break 'b41;
									}
								}
								'l41: loop {
									'b50: {
										v153 = any(&v150);
										if v153 {
											v156 = clt_r(v151, v152);
											v157 = and_r(v150, v156);
											v158 = any(&v157);
											if v158 {
												v162 = R(core::array::from_fn(|r| vshlq_u32(add_r(v151, v152).0[r], vdupq_n_s32(-1))));
												v163 = i6cca567203e6dce4(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v157, splat64(a0 as u64), splat64(a1 as u64), v162, splat(v55 as u32));
												v165 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v163.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v166 = and_r(v157, v165);
												v167 = bic_r(v157, v165);
												v169 = bsl_r(v166, add_r(v162, splat(1u32 as u32)), v151);
												v170 = bsl_r(v167, v162, v152);
												(v150, v151, v152) = (v157, v169, v170);
												continue 'l41;
											} else {
												(v173, v174, v175) = (v10, v128, v151);
												break 'b50;
											}
										} else {
											(v173, v174, v175) = (v10, v128, v151);
											break 'b50;
										}
									}
									'l50: loop {
										'b58: {
											v176 = any(&v173);
											if v176 {
												v188 = clt_r(v174, v175);
												v189 = and_r(v173, v188);
												v190 = any(&v189);
												if v190 {
													v194 = R(core::array::from_fn(|r| vshlq_u32(add_r(v174, v175).0[r], vdupq_n_s32(-1))));
													v195 = (((v49 as u64)) as *const u32).read_unaligned();
													v196 = i937fad0e044fe793(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v189, a1, v194, v195);
													v198 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v200 = lt64s(v196, splat64(v198 as u64));
													v201 = and_r(v189, v200);
													v202 = bic_r(v189, v200);
													v204 = bsl_r(v201, add_r(v194, splat(1u32 as u32)), v174);
													v205 = bsl_r(v202, v194, v175);
													(v173, v174, v175) = (v189, v204, v205);
													continue 'l50;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										}
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
										(((a0.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(v55);
										(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned((words2(v128)[last(&v10)] as u32));
										(((a0.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned((words2(v174)[last(&v10)] as u32));
										v58 = true;
										break 'b3;
									}
								}
							}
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
			'b31: {
				if v47 {
					v212 = 0u32;
					break 'b31;
				} else {
					v210 = (((v48.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v212 = v210;
					break 'b31;
				}
			}
			'b43: {
				if ((0u32 < v212)) {
					(v215, v216, v217, v218) = (v10, 0u32, v16, v37);
					'l42: loop {
						'b51: {
							v219 = ife144802480c39d8(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v215, a1, v216);
							v221 = (((base_on(&v215, (v219.wrapping_add(4u64) as u64)) as u64)) as *const u32).read_unaligned();
							v222 = (v221 == 2u32);
							if v222 {
								v232 = (((base_on(&v215, (v219.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
								v234 = if any(&v215) { ((v232 > v55)) } else { v222 };
								v237 = v234;
								break 'b51;
							} else {
								v237 = v222;
								break 'b51;
							}
						}
						'b59: {
							if v237 {
								v239 = v219.wrapping_add(8u64);
								v243 = (((base_on(&v215, (v239.wrapping_add(((2u32.wrapping_mul(v55) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
								v244 = (v243 as u32);
								v245 = (((base_on(&v215, (v49 as u64)) as u64)) as *const u32).read_unaligned();
								v247 = if any(&v215) { ((v244 == v245)) } else { v237 };
								v250 = v247;
								break 'b59;
							} else {
								v250 = v237;
								break 'b59;
							}
						}
						'b64: {
							v251 = any(&v215);
							if v251 {
								'b65: {
									if v56 {
										v280 = if any(&v215) { v250 } else { v56 };
										v283 = v280;
										break 'b65;
									} else {
										v283 = v56;
										break 'b65;
									}
								}
								if v283 {
									(v253, v254, v255) = (v215, 0u32, v250);
									'l73: loop {
										v256 = v219.wrapping_add(8u64);
										v260 = (((base_on(&v253, (v256.wrapping_add(((2u32.wrapping_mul(v254) as u64))) as u64)) as u64)) as *const u16).read_unaligned();
										v261 = (v260 as u32);
										v263 = (((base_on(&v253, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
										v270 = if any(&v253) { ((v261 == ((((v263.wrapping_shr(((4u32.wrapping_mul(v254) as u64)) as u32) as u32)) & 15u32)))) } else { v255 };
										v271 = bic_r(v253, v217);
										v272 = any(&v271);
										if v272 {
											v288 = if any(&v271) { v254.wrapping_add(1u32) } else { v254 };
											if v272 {
												'b92: {
													v291 = (v288 < v55);
													if v291 {
														v294 = if any(&v271) { v270 } else { v291 };
														v297 = v294;
														break 'b92;
													} else {
														v297 = v291;
														break 'b92;
													}
												}
												if v297 {
													(v253, v254, v255) = (v271, v288, v270);
													continue 'l73;
												} else {
													v274 = v270;
													break 'b64;
												}
											} else {
												v274 = v270;
												break 'b64;
											}
										} else {
											v274 = v270;
											break 'b64;
										}
									}
								} else {
									v274 = v250;
									break 'b64;
								}
							} else {
								v274 = v250;
								break 'b64;
							}
						}
						'b70: {
							v275 = bic_r(v215, v217);
							if ((!v274)) {
								(v304, v305) = (v217, v218);
								break 'b70;
							} else {
								v302 = any(&v275);
								if v302 {
									'b82: {
										(((a0.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(4u32);
										if ((v55 != 0u32)) {
											ic9ee87fa6ae1371e(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v275, splat64(a0 as u64), splat64(v219 as u64));
											break 'b82;
										} else {
											v316 = (v219 as i64);
											v320 = (v316.wrapping_sub(((v48 as i64))).checked_div((1i64 as i64)).unwrap_or(0) as u32);
											v321 = a0.wrapping_add(340u64);
											v322 = v320.wrapping_add(40u32);
											v325 = (((v322 & ((!3u32)))) as i64);
											v328 = (((v48.wrapping_add(((v322 as u64))) as u64)) as *const i32).read_unaligned();
											(((v321 as u64)) as *mut u32).write_unaligned(((v325.wrapping_add((((v328 as i64)).wrapping_mul((4i64 as i64)))) as u32)));
											(((a0.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
											v336 = a0.wrapping_add(332u64);
											v340 = (((v48.wrapping_add(((v322.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											(((v336 as u64)) as *mut u32).write_unaligned(v340);
											break 'b82;
										}
									}
									v344 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
									v345 = a0.wrapping_add(332u64);
									v346 = (((v345 as u64)) as *const u32).read_unaligned();
									(v348, v349, v350) = (v275, splat(v344 as u32), splat(v346 as u32));
									'l87: loop {
										'b95: {
											v351 = any(&v348);
											if v351 {
												v358 = clt_r(v349, v350);
												v359 = and_r(v348, v358);
												v360 = any(&v359);
												if v360 {
													v364 = R(core::array::from_fn(|r| vshlq_u32(add_r(v349, v350).0[r], vdupq_n_s32(-1))));
													v366 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
													v368 = (((a0.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
													v370 = add_r(splat(v368 as u32), mul_r(splat(4u32 as u32), v364));
													v373 = ld_u32((0u64.wrapping_add((v366 as u64))) as *const u8, ix_on(v359, v370), 1);
													v374 = (((v49 as u64)) as *const u32).read_unaligned();
													v375 = i937fad0e044fe793(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v359, a1, v373, v374);
													v377 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
													v379 = lt64s(v375, splat64(v377 as u64));
													v380 = and_r(v359, v379);
													v381 = bic_r(v359, v379);
													v383 = bsl_r(v380, add_r(v364, splat(1u32 as u32)), v349);
													v384 = bsl_r(v381, v364, v350);
													v385 = bic_r(v359, v217);
													(v348, v349, v350) = (v385, v383, v384);
													continue 'l87;
												} else {
													break 'b95;
												}
											} else {
												break 'b95;
											}
										}
										(((v345 as u64)) as *mut u32).write_unaligned((words2(v349)[last(&v275)] as u32));
										v354 = if any(&v275) { true } else { v218 };
										v355 = orr_r(v217, v275);
										(v304, v305) = (v355, v354);
										break 'b70;
									}
								} else {
									(v304, v305) = (v217, v218);
									break 'b70;
								}
							}
						}
						v306 = bic_r(v215, v304);
						v307 = any(&v306);
						if v307 {
							v389 = if any(&v306) { v216.wrapping_add(1u32) } else { v216 };
							if v307 {
								if ((v389 < v212)) {
									(v215, v216, v217, v218) = (v306, v389, v304, v305);
									continue 'l42;
								} else {
									(v224, v225) = (v304, v305);
									break 'b43;
								}
							} else {
								(v224, v225) = (v304, v305);
								break 'b43;
							}
						} else {
							(v224, v225) = (v304, v305);
							break 'b43;
						}
					}
				} else {
					(v224, v225) = (v16, v37);
					break 'b43;
				}
			}
			v226 = bic_r(v10, v224);
			v227 = if any(&v226) { false } else { v225 };
			v58 = v227;
			break 'b3;
		}
	}
	return v58;
}

/// `wv_given`, called.
pub(super) unsafe fn i8c0f7a93260df960(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	'b5: {
		v4 = k;
		v26 = (l64(a0)[first(&v4)] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4)] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = add64(a0, splat64(184u64 as u64));
				v38 = lda_u64(v37, v4);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v4);
				v44 = lda_u32(add64(v40, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v45 = ife10b38941e68c64(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v38, v44);
				v46 = ceq_r(v45, splat(4294967295u32 as u32));
				v47 = v46;
				v48 = bic_r(v4, v47);
				v49 = any(&v48);
				if v49 {
					v55 = add64(a0, splat64(192u64 as u64));
					v56 = lda_u64(v55, v48);
					v57 = lda_u64(v55, v48);
					v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v48);
					v61 = lda_u32(add64(v57, splat64(324u64 as u64)), v48);
					v68 = lda_u32(add64(v56, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, v59), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v75 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v68), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v77 = bsl_r(v48, cne_r(v75, v45), v46);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v46;
					break 'b6;
				}
			}
			'b9: {
				v81 = v80;
				v82 = bic_r(v4, v81);
				v83 = any(&v82);
				if v83 {
					v85 = add64(a0, splat64(208u64 as u64));
					v86 = add64(a0, splat64(192u64 as u64));
					v87 = lda_u64(v86, v82);
					v88 = lda_u64(v86, v82);
					v90 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v92 = lda_u32(add64(v88, splat64(324u64 as u64)), v82);
					v99 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, v90), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v82);
					v100 = if994d831c0d33372(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v82, v85, v99);
					v102 = bsl_r(v82, ceq_r(v100, R([vdupq_n_u32(0); 2])), v80);
					v105 = v102;
					break 'b9;
				} else {
					v105 = v80;
					break 'b9;
				}
			}
			v106 = v105;
			v107 = and_r(v4, v106);
			v108 = bic_r(v4, v107);
			v109 = any(&v108);
			if v109 {
				v111 = lda_u64(v37, v108);
				v118 = lda_u32(add64(v111, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v45), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v119 = add64(a0, splat64(192u64 as u64));
				v120 = lda_u64(v119, v108);
				v121 = lda_u64(v119, v108);
				v123 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
				v125 = lda_u32(add64(v121, splat64(324u64 as u64)), v108);
				v132 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v125, v123), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v134 = ceq_r(v118, splat(4294967295u32 as u32));
				v135 = and_r(v108, v134);
				v136 = orr_r(v107, v135);
				v137 = bic_r(v108, v136);
				v138 = any(&v137);
				if v138 {
					(v143, v144, v145, v146) = (v137, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v136);
					'l14: loop {
						'b19: {
							v147 = any(&v143);
							if v147 {
								v154 = lda_u64(v39, v143);
								v158 = lda_u32(add64(v154, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
								v160 = clt_r(v144, v158);
								v161 = and_r(v143, v160);
								v162 = any(&v161);
								if v162 {
									'b22: {
										v168 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v144))));
										v169 = lda_u64(v39, v161);
										v172 = lda_u32(add64(v169, cat_w(v168, R([vdupq_n_u32(0); 2]))), v161);
										v173 = ceq_r(v172, splat(3u32 as u32));
										v174 = v173;
										v175 = and_r(v161, v174);
										v176 = any(&v175);
										if v176 {
											v179 = lda_u64(v37, v175);
											v180 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v179, v45, v118, v132, v144);
											v181 = lda_u64(v37, v175);
											v182 = lda_u64(v39, v175);
											v186 = lda_u32(add64(v182, cat_w(add_r(v168, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
											v189 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v181, v45, v118, v132, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v191 = bsl_r(v175, ne64(v180, v189), v173);
											v194 = v191;
											break 'b22;
										} else {
											v194 = v173;
											break 'b22;
										}
									}
									'b27: {
										v195 = v194;
										v196 = and_r(v161, v195);
										v197 = bsl_r(v196, splat(if false { u32::MAX } else { 0 }), v145);
										v198 = orr_r(v146, v196);
										v199 = bic_r(v161, v198);
										v200 = any(&v199);
										if v200 {
											'b28: {
												v202 = ceq_r(v172, splat(4u32 as u32));
												v204 = orr_r(v202, ceq_r(v172, splat(5u32 as u32)));
												v205 = v204;
												v206 = and_r(v199, v205);
												v207 = any(&v206);
												if v207 {
													v215 = lda_u64(v37, v206);
													v216 = i27b38611dbea3e94(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v206, a0, v215, v45, v118, v132, v144);
													v217 = lda_u64(v39, v206);
													v221 = lda_u32(add64(v217, cat_w(add_r(v168, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v222 = cat_w(v221, R([vdupq_n_u32(0); 2]));
													v226 = lda_u32(add64(v217, cat_w(add_r(v168, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v232 = bsl_r(v206, ne64(v216, orr_r(v222, shl64(cat_w(v226, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v204);
													v235 = v232;
													break 'b28;
												} else {
													v235 = v204;
													break 'b28;
												}
											}
											v236 = v235;
											v237 = and_r(v199, v236);
											v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v197);
											v239 = orr_r(v198, v237);
											(v210, v211) = (v239, v238);
											break 'b27;
										} else {
											(v210, v211) = (v198, v197);
											break 'b27;
										}
									}
									v212 = bic_r(v161, v210);
									v213 = any(&v212);
									if v213 {
										v242 = bsl_r(v212, add_r(v144, splat(1u32 as u32)), v144);
										(v143, v144, v145, v146) = (v212, v242, v211, v210);
										continue 'l14;
									} else {
										(v149, v150) = (v210, v211);
										break 'b19;
									}
								} else {
									(v149, v150) = (v146, v145);
									break 'b19;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b19;
							}
						}
						v151 = bic_r(v137, v149);
						v152 = bsl_r(v151, splat(if true { u32::MAX } else { 0 }), v150);
						v53 = v152;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = ia553bef6a890cbae(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `rr_text`, called.
pub(super) unsafe fn i8c244bf72fc00ce2(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v8: u64;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	v1 = k;
	v6 = fla(cx.fp as u64 + 512, 24);
	zro(at((cx.fp as u64 + 512), iota(0), 24), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64 + 512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla(cx.fp as u64 + 520, 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(32u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i49fcefdd7b92e482(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words2(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64 + 520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla(cx.fp as u64 + 524, 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = ia5e32c11ec3e95f7(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words2(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64 + 524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla(cx.fp as u64 + 528, 24);
	{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64 + 528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla(cx.fp as u64 + 1536, 24);
	cpy(at((cx.fp as u64 + 1536), iota(0), 24), at((cx.fp as u64 + 512), iota(0), 24), &v1, 24);
	return ;
}

