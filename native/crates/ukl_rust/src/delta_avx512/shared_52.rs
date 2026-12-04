//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ebec3801b6b909f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v54: u32;
	let mut v50: bool;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: u32;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v70: bool;
	let mut v225: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v78: R<1>;
	let mut v90: bool;
	let mut v233: R<1>;
	let mut v245: bool;
	let mut v85: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v240: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v107: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v253: R<1>;
	let mut v265: bool;
	let mut v114: R<1>;
	let mut v121: bool;
	let mut v260: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v275: R<1>;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v282: R<1>;
	let mut v287: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v288: R<1>;
	let mut v292: R<1>;
	let mut v296: R<1>;
	let mut v152: bool;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v182: R<1>;
	let mut v301: u32;
	let mut v330: bool;
	let mut v171: R<1>;
	let mut v154: R<1>;
	let mut v158: R<1>;
	let mut v304: R<2>;
	let mut v306: u64;
	let mut v307: R<2>;
	let mut v311: u8;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v345: bool;
	let mut v178: R<1>;
	let mut v320: u32;
	let mut v350: R<1>;
	let mut v352: R<2>;
	let mut v353: R<1>;
	let mut v355: R<1>;
	let mut v356: bool;
	let mut v332: R<1>;
	let mut v340: R<1>;
	let mut v360: R<1>;
	'b3: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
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
			v55 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, 16u32, 4u32);
			v56 = 24u32.wrapping_mul(v36);
			v57 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v3, a3, 1u32, v56, 4u32);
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
								{ let i = words1(v78); stj_u32(v74, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(v107); stj_u32(v103, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
						{ let i = words1(v92); stj_u32(v63, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v96 = add_r(v55, splat(4u32 as u32));
						{ let i = words1(v96); stj_u32(v63, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v137 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v130, a3, 1u32, v136, 8u32);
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
																{ let i = words1(v171); stj_u32(v167, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													{ let i = words1(v154); stj_u32(v143, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v158 = add_r(v135, splat(8u32 as u32));
													{ let i = words1(v158); stj_u32(v143, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a1, add_r(v135, splat(16u32 as u32)), v137, v43, 8u32);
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
								i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v125, a1, add_r(v55, splat(8u32 as u32)), v57, v31, 4u32);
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
			(v47, v48, v49) = (v3, splat(v11 as u32), v8);
			break 'b8;
		}
	}
	'b16: {
		v50 = any(&v47);
		if v50 {
			v191 = fla(cx.fp as u64 + 8192, 216);
			ia6aa0775d6b99888(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = fla(cx.fp as u64 + 32768, 216);
			cpy(at((cx.fp as u64 + 8192), iota(0), 216), at((cx.fp as u64 + 32768), iota(0), 216), &v47, 216);
			v196 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v198 = cgt_r(v196, splat(1u32 as u32));
			v199 = bic_r(v47, v198);
			v200 = bsl_r(v199, splat(1u32 as u32), v196);
			v201 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 112u32, 8u32);
			v202 = 136u32.wrapping_mul(v36);
			v203 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v202, 8u32);
			v204 = mul_r(splat(200u32 as u32), v200);
			v205 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v204, 8u32);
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
								{ let i = words1(v233); stj_u32(v229, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(v253); stj_u32(v249, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										{ let i = words1(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v288); stj_u32(v215, splat(v31 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v292 = add_r(v201, splat(4u32 as u32));
								{ let i = words1(v292); stj_u32(v215, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v296 = add_r(v201, splat(8u32 as u32));
								{ let i = words1(v296); stj_u32(v215, splat(v287 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v216 {
									if ((0u32 < v287)) {
										v301 = 0u32;
										'l81: loop {
											v304 = add64(add64(splat64(a1 as u64), cat_w(v201, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v306 = (2u32.wrapping_mul(v301) as u64);
											v307 = add64(v304, splat64(v306 as u64));
											v311 = (((v29.wrapping_add(((48u32.wrapping_add(v301) as u64))) as u64)) as *const u8).read_unaligned();
											{ let i = words1(v201); stj_u16(v215, splat(((v311 as u16)) as u32), |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v306 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v352 = add64(splat64(a1 as u64), cat_w(v350, R([vdupq_n_u32(0); 1])));
											v353 = i85c735d2cff0fb8f(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v344, v29, v329);
											{ let i = words1(v350); stj_u32(v344, v353, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
								{ let i = words1(v332); stj_u32(v215, v196, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(32u32 as u32)), v203, v31, 8u32);
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v215, a1, add_r(v201, splat(40u32 as u32)), v205, v196, 8u32);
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

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8ec7e98e00f81ec7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = id0b0de9c87cdbc5d(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8eea4e365a7eedc0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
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
	let mut v92: R<1>;
	let mut v97: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v121: R<1>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v157: u32;
	let mut v158: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v200: u32;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v211: u32;
	let mut v206: u32;
	let mut v207: u64;
	let mut v209: u32;
	let mut v196: R<1>;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v217: u32;
	let mut v222: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v234: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v244: u32;
	let mut v245: u64;
	let mut v246: u32;
	let mut v247: u64;
	let mut v249: u32;
	let mut v250: u64;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v274: u64;
	let mut v275: u32;
	let mut v276: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: bool;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: bool;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v359: u64;
	let mut v360: R<2>;
	let mut v361: u64;
	let mut v364: u64;
	let mut v365: R<2>;
	let mut v366: u64;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v316: R<1>;
	let mut v318: R<2>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v329: bool;
	let mut v348: R<1>;
	let mut v331: u32;
	let mut v332: R<1>;
	let mut v337: R<1>;
	let mut v339: R<2>;
	let mut v344: R<1>;
	v13 = k;
	v43 = 0u32;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64 + 7936);
	v65 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64 + 41984);
	{ let f = [(v67 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v65 as u64) as *mut u8, 176); }
	{ let f = [(v65 as u64); 16]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	v70 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(16u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v13, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v13, v109);
		v111 = bic_r(v13, v110);
		v112 = any(&v111);
		if v112 {
			v124 = (((v78.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v124);
			v127 = (((v78.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v128 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v127);
			v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v133 = 4u32.wrapping_add(v132);
			v134 = (((v81 as u64)) as *const u32).read_unaligned();
			(v137, v138, v139, v140, v141, v142, v143) = (v111, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v144 = any(&v137);
					if v144 {
						v151 = clt_r(v138, splat(v130 as u32));
						v152 = and_r(v137, v151);
						v153 = any(&v152);
						if v153 {
							'b21: {
								v157 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v158 = bsl_r(v152, splat(v157 as u32), v139);
								v163 = bsl_r(v152, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v158, v138), splat(3u32 as u32)))), v140);
								v166 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v152, v163), 1);
								v169 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v166.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
								v170 = and_r(v152, v169);
								v171 = bic_r(v152, v170);
								v172 = bic_r(v171, v110);
								v173 = any(&v172);
								if v173 {
									v176 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, splat64(v125 as u64), splat64(v128 as u64), v138, v134);
									v177 = v176;
									v178 = and_r(v172, v177);
									v179 = bic_r(v172, v177);
									v180 = and_r(v166, splat(268435455u32 as u32));
									v182 = bsl_r(v178, add_r(v141, v180), v141);
									v184 = bsl_r(v179, add_r(v142, v180), v142);
									v186 = bsl_r(v179, add_r(v143, splat(1u32 as u32)), v143);
									(v189, v190, v191) = (v182, v184, v186);
									break 'b21;
								} else {
									(v189, v190, v191) = (v141, v142, v143);
									break 'b21;
								}
							}
							v192 = bic_r(v152, v110);
							v193 = any(&v192);
							if v193 {
								v196 = bsl_r(v192, add_r(v138, splat(1u32 as u32)), v138);
								(v137, v138, v139, v140, v141, v142, v143) = (v192, v196, v158, v163, v189, v190, v191);
								continue 'l11;
							} else {
								(v146, v147, v148) = (v190, v189, v191);
								break 'b16;
							}
						} else {
							(v146, v147, v148) = (v142, v141, v143);
							break 'b16;
						}
					} else {
						(v146, v147, v148) = (v142, v141, v143);
						break 'b16;
					}
				}
				if v112 {
					'b26: {
						v200 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v200 != 0u32)) {
							v211 = 0u32;
							break 'b26;
						} else {
							v206 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v207 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v206);
							v209 = (((v207.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v211 = v209;
							break 'b26;
						}
					}
					v212 = v78.wrapping_add(28u64);
					v213 = (((v212 as u64)) as *const u32).read_unaligned();
					v214 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v64, v213);
					v216 = (((v214.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v217 = 4u32.wrapping_mul(v133);
					v222 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v111, v89, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v211 as u32), v146))), R([vdupq_n_u32(0); 1])));
					v224 = ceq_r(v222, R([vdupq_n_u32(0); 1]));
					v225 = and_r(v111, v224);
					v226 = orr_r(v110, v225);
					v227 = bic_r(v111, v226);
					v228 = any(&v227);
					if v228 {
						v234 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v227, v89, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v217 as u32), add_r(splat(v216 as u32), v147))), R([vdupq_n_u32(0); 1])));
						v236 = ceq_r(v234, R([vdupq_n_u32(0); 1]));
						v237 = and_r(v227, v236);
						v238 = orr_r(v226, v237);
						v239 = bic_r(v227, v238);
						v240 = any(&v239);
						if v240 {
							v244 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v245 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v244);
							v246 = (((v212 as u64)) as *const u32).read_unaligned();
							v247 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v246);
							v249 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v250 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v239, v64, v249);
							(v253, v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v239, splat(0u32 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v216 as u32), splat(v43 as u32), splat(v43 as u32), splat(v211 as u32));
							'l31: loop {
								'b36: {
									v263 = any(&v253);
									if v263 {
										v269 = clt_r(v254, splat(v130 as u32));
										v270 = and_r(v253, v269);
										v271 = any(&v270);
										if v271 {
											'b43: {
												v274 = v128.wrapping_add(324u64);
												v275 = (((v274 as u64)) as *const u32).read_unaligned();
												v276 = bsl_r(v270, splat(v275 as u32), v255);
												v281 = bsl_r(v270, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v276, v254), splat(3u32 as u32)))), v256);
												v284 = ld_u32((0u64.wrapping_add((v128 as u64))) as *const u8, ix_on(v270, v281), 1);
												v287 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v284.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
												v288 = and_r(v270, v287);
												v289 = bic_r(v270, v288);
												v290 = bic_r(v289, v238);
												v291 = any(&v290);
												if v291 {
													'b44: {
														v294 = i32e816b9f396f5e0(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v290, splat64(v125 as u64), splat64(v128 as u64), v254, v134);
														v295 = v294;
														v296 = and_r(v290, v295);
														v297 = bic_r(v290, v295);
														v298 = any(&v296);
														if v298 {
															v310 = (((v274 as u64)) as *const u32).read_unaligned();
															v311 = bsl_r(v296, splat(v310 as u32), v257);
															v316 = bsl_r(v296, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v311, v254), splat(3u32 as u32)))), v258);
															v318 = add64(splat64(v128 as u64), cat_w(v316, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v316); stj_u32(v296, orr_r(splat(536870912u32 as u32), v259), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v323 = bsl_r(v296, add_r(v259, and_r(v284, splat(268435455u32 as u32))), v259);
															(v326, v327, v328) = (v311, v316, v323);
															break 'b44;
														} else {
															(v326, v327, v328) = (v257, v258, v259);
															break 'b44;
														}
													}
													v329 = any(&v297);
													if v329 {
														v331 = (((v274 as u64)) as *const u32).read_unaligned();
														v332 = bsl_r(v297, splat(v331 as u32), v260);
														v337 = bsl_r(v297, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v332, v254), splat(3u32 as u32)))), v261);
														v339 = add64(splat64(v128 as u64), cat_w(v337, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v337); stj_u32(v297, orr_r(splat(536870912u32 as u32), v262), |j| ((0u64.wrapping_add((v128 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v344 = bsl_r(v297, add_r(v262, and_r(v284, splat(268435455u32 as u32))), v262);
														(v301, v302, v303, v304, v305, v306) = (v326, v327, v328, v332, v337, v344);
														break 'b43;
													} else {
														(v301, v302, v303, v304, v305, v306) = (v326, v327, v328, v260, v261, v262);
														break 'b43;
													}
												} else {
													(v301, v302, v303, v304, v305, v306) = (v257, v258, v259, v260, v261, v262);
													break 'b43;
												}
											}
											v307 = bic_r(v270, v238);
											v308 = any(&v307);
											if v308 {
												v348 = bsl_r(v307, add_r(v254, splat(1u32 as u32)), v254);
												(v253, v254, v255, v256, v257, v258, v259, v260, v261, v262) = (v307, v348, v276, v281, v301, v302, v303, v304, v305, v306);
												continue 'l31;
											} else {
												(v265, v266) = (v306, v303);
												break 'b36;
											}
										} else {
											(v265, v266) = (v262, v259);
											break 'b36;
										}
									} else {
										(v265, v266) = (v262, v259);
										break 'b36;
									}
								}
								if v240 {
									(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v265)[last(&v239)] as u32));
									(((v245.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
									(((v247.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v266)[last(&v239)] as u32));
									(((v247.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
									v359 = v250.wrapping_add(336u64);
									v360 = cat_w(v148, R([vdupq_n_u32(0); 1]));
									v361 = (((v359 as u64)) as *const u64).read_unaligned();
									(((v359 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v361 as u64), v360))[last(&v239)] as u64));
									v364 = v250.wrapping_add(328u64);
									v365 = cat_w(v146, R([vdupq_n_u32(0); 1]));
									v366 = (((v364 as u64)) as *const u64).read_unaligned();
									(((v364 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v366 as u64), v365))[last(&v239)] as u64));
									return ;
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
		} else {
			return ;
		}
	}
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f1490a0c450395f(cx: Cx) {
	let mut v8: R<1>;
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
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u32;
	let mut v57: u32;
	let mut v61: u32;
	let mut v66: u32;
	let mut v71: u32;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: u32;
	let mut v75: u32;
	let mut v80: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: u64;
	let mut v124: u32;
	let mut v125: bool;
	let mut v139: R<1>;
	let mut v136: u32;
	let mut v137: bool;
	let mut v130: u32;
	let mut v131: bool;
	let mut v140: bool;
	let mut v148: R<1>;
	let mut v144: u32;
	let mut v146: R<1>;
	let mut v160: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v172: u64;
	let mut v174: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v156: u32;
	let mut v150: i32;
	let mut v152: R<1>;
	let mut v192: u32;
	let mut v184: u32;
	let mut v186: u32;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: bool;
	let mut v201: bool;
	let mut v198: u32;
	let mut v199: bool;
	let mut v203: bool;
	let mut v206: bool;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: bool;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u32;
	let mut v227: R<1>;
	let mut v229: R<1>;
	let mut v239: bool;
	let mut v233: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v241: R<1>;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: R<1>;
	let mut v259: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: bool;
	let mut v263: R<1>;
	let mut v266: u32;
	let mut v273: u32;
	let mut v268: u32;
	let mut v270: R<1>;
	let mut v271: bool;
	let mut v312: u64;
	let mut v313: R<1>;
	let mut v282: R<2>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v319: u32;
	let mut v320: u32;
	let mut v287: bool;
	let mut v323: u32;
	let mut v324: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: u32;
	let mut v543: R<1>;
	let mut v544: u32;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v551: R<1>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: R<1>;
	let mut v560: u32;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v334: bool;
	let mut v561: bool;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v289: R<1>;
	let mut v290: u32;
	let mut v338: u64;
	let mut v339: u32;
	let mut v340: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v564: R<1>;
	let mut v565: R<1>;
	let mut v566: bool;
	let mut v309: R<1>;
	let mut v346: R<1>;
	let mut v347: R<2>;
	let mut v569: R<1>;
	let mut v571: R<1>;
	let mut v572: R<1>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v349: R<2>;
	let mut v354: R<1>;
	let mut v355: u32;
	let mut v356: R<1>;
	let mut v352: R<2>;
	let mut v398: R<1>;
	let mut v399: u32;
	let mut v400: R<1>;
	let mut v577: u64;
	let mut v578: u32;
	let mut v579: u64;
	let mut v580: u32;
	let mut v581: R<1>;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v367: R<1>;
	let mut v368: u32;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v411: R<1>;
	let mut v412: u32;
	let mut v586: R<1>;
	let mut v587: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v590: u32;
	let mut v372: R<1>;
	let mut v374: R<2>;
	let mut v377: R<2>;
	let mut v378: R<1>;
	let mut v379: u32;
	let mut v381: R<2>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v593: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v392: R<1>;
	let mut v395: R<1>;
	let mut v396: bool;
	let mut v423: R<2>;
	let mut v424: R<1>;
	let mut v597: R<1>;
	let mut v598: u32;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v669: R<2>;
	let mut v644: R<1>;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: R<1>;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: R<1>;
	let mut v525: u64;
	let mut v526: u32;
	let mut v527: u32;
	let mut v528: u32;
	let mut v529: R<1>;
	let mut v531: R<1>;
	let mut v601: R<1>;
	let mut v602: R<1>;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v614: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v623: R<1>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v628: R<1>;
	let mut v629: u32;
	let mut v631: R<2>;
	let mut v672: R<1>;
	let mut v673: u32;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v658: R<2>;
	let mut v659: R<2>;
	let mut v662: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: bool;
	let mut v534: R<2>;
	let mut v535: R<1>;
	let mut v536: u32;
	let mut v537: u32;
	let mut v538: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v437: R<1>;
	let mut v439: R<1>;
	let mut v449: R<1>;
	let mut v450: u32;
	let mut v451: R<1>;
	let mut v636: u32;
	let mut v676: R<1>;
	let mut v677: R<1>;
	let mut v679: R<1>;
	let mut v680: R<1>;
	let mut v681: R<1>;
	let mut v683: R<1>;
	let mut v684: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v689: R<1>;
	let mut v694: R<1>;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: bool;
	let mut v840: u64;
	let mut v841: u32;
	let mut v842: u64;
	let mut v843: u32;
	let mut v844: u32;
	let mut v845: R<1>;
	let mut v847: R<1>;
	let mut v452: R<1>;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v457: R<1>;
	let mut v459: R<1>;
	let mut v461: R<1>;
	let mut v462: u32;
	let mut v703: u32;
	let mut v713: R<2>;
	let mut v714: R<1>;
	let mut v850: R<2>;
	let mut v851: R<1>;
	let mut v852: u32;
	let mut v854: u32;
	let mut v466: R<2>;
	let mut v467: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v474: R<2>;
	let mut v475: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v506: u32;
	let mut v481: R<2>;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<2>;
	let mut v494: u32;
	let mut v857: u32;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v497: u32;
	let mut v498: u32;
	let mut v722: R<1>;
	let mut v723: R<1>;
	let mut v724: R<1>;
	let mut v728: R<1>;
	let mut v730: R<1>;
	let mut v732: R<1>;
	let mut v733: bool;
	let mut v501: u64;
	let mut v502: u32;
	let mut v504: u32;
	let mut v746: R<1>;
	let mut v747: u32;
	let mut v748: R<1>;
	let mut v749: R<1>;
	let mut v765: R<1>;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v517: u32;
	let mut v750: R<1>;
	let mut v751: R<1>;
	let mut v753: R<1>;
	let mut v754: R<1>;
	let mut v755: R<1>;
	let mut v757: R<1>;
	let mut v758: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v763: R<1>;
	let mut v768: R<1>;
	let mut v769: R<2>;
	let mut v770: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v778: R<2>;
	let mut v779: R<1>;
	let mut v780: R<1>;
	let mut v735: R<1>;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v821: u32;
	let mut v796: R<2>;
	let mut v800: R<1>;
	let mut v801: R<1>;
	let mut v805: R<2>;
	let mut v809: u32;
	let mut v785: u32;
	let mut v742: R<2>;
	let mut v743: R<2>;
	let mut v812: u32;
	let mut v813: u32;
	let mut v816: u64;
	let mut v817: u32;
	let mut v819: u32;
	let mut v832: u32;
	'b5: {
		v8 = R([vdupq_n_u32(u32::MAX); 1]);
		v9 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v10 = (*cx.argv.add(1) as *const u64).read_unaligned();
		v11 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v12 = (*cx.argv.add(3) as u64);
		v13 = (*cx.argv.add(4) as *const u64).read_unaligned();
		v14 = (*cx.argv.add(5) as *const u64).read_unaligned();
		v15 = (*cx.argv.add(6) as *const u64).read_unaligned();
		v16 = (*cx.argv.add(7) as *const u64).read_unaligned();
		v17 = (*cx.argv.add(8) as *const u64).read_unaligned();
		v18 = (*cx.argv.add(9) as *const u64).read_unaligned();
		v19 = (*cx.argv.add(10) as *const u64).read_unaligned();
		v20 = (*cx.argv.add(11) as *const u64).read_unaligned();
		v21 = (*cx.argv.add(12) as *const u64).read_unaligned();
		v22 = (*cx.argv.add(13) as *const u64).read_unaligned();
		v23 = (*cx.argv.add(14) as *const u64).read_unaligned();
		v24 = (*cx.argv.add(15) as *const u64).read_unaligned();
		v25 = (*cx.argv.add(16) as *const u64).read_unaligned();
		v26 = (*cx.argv.add(17) as *const u64).read_unaligned();
		v27 = (*cx.argv.add(18) as *const u64).read_unaligned();
		v28 = (*cx.argv.add(19) as *const u64).read_unaligned();
		v29 = (*cx.argv.add(20) as *const u64).read_unaligned();
		v30 = (*cx.argv.add(21) as *const u64).read_unaligned();
		v31 = (*cx.argv.add(22) as *const u64).read_unaligned();
		v32 = (*cx.argv.add(23) as *const u64).read_unaligned();
		v33 = (*cx.argv.add(24) as *const u64).read_unaligned();
		v34 = (*cx.argv.add(25) as *const u64).read_unaligned();
		v35 = (*cx.argv.add(26) as *const u64).read_unaligned();
		v36 = (*cx.argv.add(27) as *const u64).read_unaligned();
		v37 = (*cx.argv.add(28) as *const u32).read_unaligned();
		v41 = (cx.tg as u64 + 0);
		v42 = (cx.tg as u64 + 272);
		v43 = 0u32;
		v51 = (((v12.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v53 = (((v12.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v54 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((v36 != 0)) {
			v57 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v61 = (((v36.wrapping_add((((v37 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v57 >= v61)) {
				return;
			} else {
				v66 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v71 = (((v36.wrapping_add((((v37.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v66 >= v71)) {
					return;
				} else {
					v75 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v80 = (((v36.wrapping_add((((v37.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v75 >= v80)) {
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
	v85 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v86 = iota(cx.lid0);
	v87 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	v88 = (cx.fp as u64 + 16896);
	v89 = (cx.fp as u64 + 22528);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v9, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v29, v30, v31, v32, v33, v34, v35);
	v91 = (cx.fp as u64 + 47616);
	{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v89 as u64) as *mut u8, 176); }
	{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v88 as u64) as *mut u8, 176); }
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v14, v12, v85);
	if ((v94 == 4294967295u32)) {
		return;
	} else {
		'b16: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v14, v12, v94);
			v102 = v10.wrapping_add((((v94.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v105 = v11.wrapping_add(((v94.wrapping_mul(v53) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = v13.wrapping_add(v111);
			v113 = v14.wrapping_add(v111);
			v114 = v85.wrapping_sub(v98);
			v116 = ceq_r(v86, splat(0u32 as u32));
			v117 = any(&v116);
			if v117 {
				'b17: {
					v119 = v41.wrapping_add(0u64);
					v124 = (((v112.wrapping_add((((0u32.wrapping_add(v54) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v125 = (v114 >= v124);
					if v125 {
						v139 = splat(if v125 { u32::MAX } else { 0 });
						break 'b17;
					} else {
						'b24: {
							v136 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v137 = (v136 != 0u32);
							if v137 {
								v148 = splat(if v137 { u32::MAX } else { 0 });
								break 'b24;
							} else {
								v144 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v146 = bsl_r(v116, splat(if ((v144 != 0u32)) { u32::MAX } else { 0 }), splat(if v137 { u32::MAX } else { 0 }));
								v148 = v146;
								break 'b24;
							}
						}
						v150 = (words1(and_r(v148, splat(1)))[first(&v116)] as i32);
						v152 = bsl_r(v116, splat(if ((v150 != 0)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
						v139 = v152;
						break 'b17;
					}
				}
				'b27: {
					v140 = (words1(v139)[first(&v116)] != 0);
					if v140 {
						v156 = 1u32;
						break 'b27;
					} else {
						v156 = 0u32;
						break 'b27;
					}
				}
				(((v119 as u64)) as *mut u32).write_unaligned(v156);
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v130 = (((v41.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v131 = (v130 != 0u32);
		if v131 {
			return;
		} else {
			'b28: {
				v160 = (cx.fp as u64 + 29184);
				{ let f = [(v105 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v160 as u64) as *mut u8, 32); }
				v163 = (((v102.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v164 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v88, v163);
				v165 = (cx.fp as u64 + 29192);
				v166 = (((v165 as u64)) as *const u64).read_unaligned();
				v168 = v164.wrapping_add(((v166 as u64)));
				v170 = (((v102.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v171 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v8, v88, v170);
				v172 = (cx.fp as u64 + 30720);
				{ let f = [(v88 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v172 as u64) as *mut u8, 176); }
				v174 = (cx.fp as u64 + 36352);
				{ let f = [(v160 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v174 as u64) as *mut u8, 32); }
				v176 = (((v174 as u64)) as *const u64).read_unaligned();
				v177 = (v176 as u32);
				v178 = (cx.fp as u64 + 36380);
				v179 = (((v178 as u64)) as *const u32).read_unaligned();
				if ((v179 != 0u32)) {
					v192 = 0u32;
					break 'b28;
				} else {
					v184 = (((v168.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v186 = (((v168.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					v188 = splat(if ((v184 < v186)) { u32::MAX } else { 0 });
					v189 = bic_r(v8, v188);
					v190 = if any(&v189) { v186 } else { v184 };
					v192 = v190;
					break 'b28;
				}
			}
			'b31: {
				v193 = (cx.fp as u64 + 36376);
				v194 = (((v193 as u64)) as *const u32).read_unaligned();
				v195 = (v194 != 0u32);
				if v195 {
					v201 = v195;
					break 'b31;
				} else {
					v198 = (((v178 as u64)) as *const u32).read_unaligned();
					v199 = (v198 != 0u32);
					v201 = v199;
					break 'b31;
				}
			}
			'b34: {
				if v201 {
					v203 = (v177 != 4294967295u32);
					v206 = v203;
					break 'b34;
				} else {
					v206 = v201;
					break 'b34;
				}
			}
			'b37: {
				if v206 {
					v208 = i28e2c4d81e039a52(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v8, v172, v177);
					v211 = v208;
					break 'b37;
				} else {
					v211 = splat(0u32 as u32);
					break 'b37;
				}
			}
			(v213, v214, v215) = (v8, v86, splat(0u32 as u32));
			'l38: loop {
				'b43: {
					v216 = any(&v213);
					if v216 {
						v219 = clt_r(v214, v211);
						v220 = and_r(v213, v219);
						v221 = any(&v220);
						if v221 {
							v224 = (cx.fp as u64 + 36368);
							v225 = (((v224 as u64)) as *const u32).read_unaligned();
							v226 = (((v178 as u64)) as *const u32).read_unaligned();
							v227 = i801b81b537352c26(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v220, splat64(v172 as u64), v177, v214, splat64(v168 as u64), v225, v226, splat64(0u64 as u64), splat(0u32 as u32));
							v229 = bsl_r(v220, add_r(v215, v227), v215);
							if v221 {
								v233 = bsl_r(v220, add_r(v214, splat(v87 as u32)), v214);
								(v213, v214, v215) = (v220, v233, v229);
								continue 'l38;
							} else {
								(v236, v237, v238) = (v8, v86, v229);
								break 'b43;
							}
						} else {
							(v236, v237, v238) = (v8, v86, v215);
							break 'b43;
						}
					} else {
						(v236, v237, v238) = (v8, v86, v215);
						break 'b43;
					}
				}
				'l43: loop {
					'b50: {
						v239 = any(&v236);
						if v239 {
							v248 = clt_r(v237, splat(v192 as u32));
							v249 = and_r(v236, v248);
							v250 = any(&v249);
							if v250 {
								v253 = (cx.fp as u64 + 36368);
								v254 = (((v253 as u64)) as *const u32).read_unaligned();
								v255 = (cx.fp as u64 + 36372);
								v256 = (((v255 as u64)) as *const u32).read_unaligned();
								v257 = i77e9d30aca444804(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v249, splat64(v172 as u64), v177, splat64(v168 as u64), v237, v254, v256, splat64(0u64 as u64), splat(0u32 as u32));
								v259 = bsl_r(v249, add_r(v238, v257), v238);
								if v250 {
									v263 = bsl_r(v249, add_r(v237, splat(v87 as u32)), v237);
									(v236, v237, v238) = (v249, v263, v259);
									continue 'l43;
								} else {
									v241 = v259;
									break 'b50;
								}
							} else {
								v241 = v238;
								break 'b50;
							}
						} else {
							v241 = v238;
							break 'b50;
						}
					}
					'b55: {
						v242 = and_r(v86, splat(15));
						v243 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
						v244 = v87.checked_div(16u32).unwrap_or(0);
						v245 = (v244 <= 1u32);
						if v245 {
							v266 = { let v = words1(v241); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
							v273 = v266;
							break 'b55;
						} else {
							'b60: {
								v268 = { let v = words1(v241); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v270 = ceq_r(v242, splat(0u32 as u32));
								v271 = any(&v270);
								if v271 {
									{ let i = words1(v243); stj_u32(v270, splat(v268 as u32), |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									break 'b60;
								} else {
									break 'b60;
								}
							}
							v282 = fla(cx.fp as u64 + 44544, 4);
							{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
							(v285, v286) = (v8, v242);
							'l62: loop {
								'b71: {
									v287 = any(&v285);
									if v287 {
										v294 = clt_r(v286, splat(v244 as u32));
										v295 = and_r(v285, v294);
										v296 = any(&v295);
										if v296 {
											v302 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v295, v286), 4);
											v303 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
											{ let i = words1(iota(0)); stj_u32(v295, add_r(v303, v302), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v296 {
												v309 = bsl_r(v295, add_r(v286, splat(16u32 as u32)), v286);
												(v285, v286) = (v295, v309);
												continue 'l62;
											} else {
												break 'b71;
											}
										} else {
											break 'b71;
										}
									} else {
										break 'b71;
									}
								}
								v289 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
								v290 = { let v = words1(v289); let b = bits(&v8); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
								v273 = v290;
								break 'b55;
							}
						}
					}
					'b61: {
						if v117 {
							v312 = v42.wrapping_add(0u64);
							v313 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v116, splat64(v171 as u64), v273);
							(((v312 as u64)) as *mut u32).write_unaligned((words1(v313)[last(&v116)] as u32));
							break 'b61;
						} else {
							break 'b61;
						}
					}
					'b68: {
						v319 = (((v42.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v320 = (words1(v211)[first(&v8)] as u32);
						if ((0u32 < v320)) {
							(v323, v324, v325, v326, v327, v328, v329) = (0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
							'l67: loop {
								'b78: {
									v330 = add_r(splat(v323 as u32), v86);
									v332 = clt_r(v330, v211);
									v333 = bic_r(v8, v332);
									v334 = any(&v332);
									if v334 {
										v338 = (cx.fp as u64 + 36368);
										v339 = (((v338 as u64)) as *const u32).read_unaligned();
										v340 = (((v178 as u64)) as *const u32).read_unaligned();
										v341 = i801b81b537352c26(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v332, splat64(v172 as u64), v177, v330, splat64(v168 as u64), v339, v340, splat64(0u64 as u64), splat(0u32 as u32));
										v342 = bsl_r(v332, v341, v324);
										v345 = v342;
										break 'b78;
									} else {
										v345 = v324;
										break 'b78;
									}
								}
								'b94: {
									v346 = bsl_r(v333, splat(0u32 as u32), v345);
									v347 = fla(cx.fp as u64 + 41216, 8);
									if v245 {
										v349 = fla(cx.fp as u64 + 44544, 4);
										{ let v: R<1> = splat(0u32 as u32); for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
										(v354, v355, v356) = (v346, 1u32, v325);
										'l85: loop {
											v357 = { let v = words1(v354); let l = words1(splat(v355 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v358 = iota(cx.lid0 % 32);
											v360 = cge_r(v358, splat(v355 as u32));
											v361 = bic_r(v8, v360);
											v363 = bsl_r(v361, v354, bsl_r(v360, v357, v356));
											v365 = cge_r(v242, splat(v355 as u32));
											v367 = bsl_r(v365, add_r(v354, v363), v354);
											v368 = v355.wrapping_shl(1u32 as u32);
											if ((v368 < 16u32)) {
												(v354, v355, v356) = (v367, v368, v363);
												continue 'l85;
											} else {
												v372 = { let v = words1(v367); let l = words1(splat(15u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
												{ let v: R<1> = v372; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
												v374 = fla(cx.fp as u64 + 44288, 8);
												{ let i = words1(iota(0)); stjf_u32(sub_r(v367, v346), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v377 = fla(cx.fp as u64 + 44292, 8);
												v378 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
												v379 = (((cx.fp as u64 + 44544).wrapping_add(first(&v8) as u64 * 4)) as *const u32).read_unaligned();
												{ let i = words1(iota(0)); stjf_u32(splat(v379 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
												v381 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v8, 8);
												(v384, v385, v386, v387) = (v363, v326, v327, v328);
												break 'b94;
											}
										}
									} else {
										v352 = fla(cx.fp as u64 + 44544, 4);
										(v398, v399, v400) = (v346, 1u32, v326);
										'l86: loop {
											v401 = { let v = words1(v398); let l = words1(splat(v399 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
											v402 = iota(cx.lid0 % 32);
											v404 = cge_r(v402, splat(v399 as u32));
											v405 = bic_r(v8, v404);
											v407 = bsl_r(v405, v398, bsl_r(v404, v401, v400));
											v409 = cge_r(v242, splat(v399 as u32));
											v411 = bsl_r(v409, add_r(v398, v407), v398);
											v412 = v399.wrapping_shl(1u32 as u32);
											if ((v412 < 16u32)) {
												(v398, v399, v400) = (v411, v412, v407);
												continue 'l86;
											} else {
												'b103: {
													{ let v: R<1> = v411; for r in 0..1 { vst1q_u32((((cx.fp as u64 + 44544)) as *mut u32).add(16 * r), v.0[r]); } }
													v418 = ceq_r(v242, splat(15u32 as u32));
													v419 = any(&v418);
													if v419 {
														v423 = add64(splat64(v41 as u64), mul64(cat_w(v243, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
														v424 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
														{ let i = words1(v243); stj_u32(v418, v424, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														break 'b103;
													} else {
														break 'b103;
													}
												}
												'b142: {
													if ((v244 <= 16u32)) {
														v432 = clt_r(v242, splat(v244 as u32));
														v433 = bic_r(v8, v432);
														v437 = ld_u32(base_on(&v432, 0u64.wrapping_add((v41 as u64))), ix_on(v432, v242), 4);
														v439 = bsl_r(v433, splat(0u32 as u32), bsl_r(v432, v437, v327));
														(v449, v450, v451) = (v439, 1u32, v328);
														'l120: loop {
															v452 = { let v = words1(v449); let l = words1(splat(v450 as u32)); let b = bits(&v8); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
															v454 = cge_r(v402, splat(v450 as u32));
															v455 = bic_r(v8, v454);
															v457 = bsl_r(v455, v449, bsl_r(v454, v452, v451));
															v459 = cge_r(v242, splat(v450 as u32));
															v461 = bsl_r(v459, add_r(v449, v457), v449);
															v462 = v450.wrapping_shl(1u32 as u32);
															if ((v462 < 16u32)) {
																(v449, v450, v451) = (v461, v462, v457);
																continue 'l120;
															} else {
																v466 = fla(cx.fp as u64 + 44288, 8);
																v467 = sub_r(v461, v439);
																v469 = { let v = words1(v467); let l = words1(and_r(v243, splat(15u32 as u32))); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																v470 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
																{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v469, v470), v346), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v474 = fla(cx.fp as u64 + 44292, 8);
																v475 = { let v = words1(v461); let l = words1(splat(15u32 as u32)); let b = bits(&v8); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
																{ let i = words1(iota(0)); stjf_u32(v475, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																(v442, v443) = (v439, v457);
																break 'b142;
															}
														}
													} else {
														'b134: {
															if v117 {
																'b145: {
																	if v117 {
																		if ((0u32 < v244)) {
																			(v497, v498) = (0u32, 0u32);
																			'l150: loop {
																				v501 = v41.wrapping_add((((v497 as u64)).wrapping_mul(4u64)));
																				v502 = (((v501 as u64)) as *const u32).read_unaligned();
																				(((v501 as u64)) as *mut u32).write_unaligned(v498);
																				v504 = v498.wrapping_add(v502);
																				if v117 {
																					v517 = v497.wrapping_add(1u32);
																					if v117 {
																						if ((v517 < v244)) {
																							(v497, v498) = (v517, v504);
																							continue 'l150;
																						} else {
																							v506 = v504;
																							break 'b145;
																						}
																					} else {
																						v506 = v504;
																						break 'b145;
																					}
																				} else {
																					v506 = v504;
																					break 'b145;
																				}
																			}
																		} else {
																			v506 = 0u32;
																			break 'b145;
																		}
																	} else {
																		v506 = 0u32;
																		break 'b145;
																	}
																}
																(((v41.wrapping_add((((v244 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v506);
																break 'b134;
															} else {
																break 'b134;
															}
														}
														v481 = fla(cx.fp as u64 + 44288, 8);
														v485 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, v243, 4);
														v486 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
														{ let i = words1(iota(0)); stjf_u32(sub_r(add_r(v485, v486), v346), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v490 = fla(cx.fp as u64 + 44292, 8);
														v494 = (((v41.wrapping_add((((v244 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														{ let i = words1(iota(0)); stjf_u32(splat(v494 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														(v442, v443) = (v327, v328);
														break 'b142;
													}
												}
												v445 = fla(cx.fp as u64 + 44288, 8);
												v446 = fla(cx.fp as u64 + 45568, 8);
												cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v8, 8);
												(v384, v385, v386, v387) = (v325, v407, v442, v443);
												break 'b94;
											}
										}
									}
								}
								'b109: {
									v388 = fla(cx.fp as u64 + 45568, 8);
									v389 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v8, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v8, 8);
									v392 = cne_r(v346, splat(0u32 as u32));
									v395 = and_r(v392, splat(if ((v319 != 4294967295u32)) { u32::MAX } else { 0 }));
									v396 = any(&v395);
									if v396 {
										v525 = (cx.fp as u64 + 36368);
										v526 = (((v525 as u64)) as *const u32).read_unaligned();
										v527 = (((v178 as u64)) as *const u32).read_unaligned();
										v528 = v319.wrapping_add(v329);
										v529 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v531 = i801b81b537352c26(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v395, splat64(v172 as u64), v177, v330, splat64(v168 as u64), v526, v527, splat64(v171 as u64), add_r(splat(v528 as u32), v529));
										break 'b109;
									} else {
										break 'b109;
									}
								}
								v534 = fla(cx.fp as u64 + 41220, 8);
								v535 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v536 = (((cx.fp as u64 + 41220).wrapping_add(first(&v8) as u64 * 8)) as *const u32).read_unaligned();
								v537 = v329.wrapping_add(v536);
								v538 = v323.wrapping_add(v87);
								if ((v538 < v320)) {
									(v323, v324, v325, v326, v327, v328, v329) = (v538, v346, v384, v385, v386, v387, v537);
									continue 'l67;
								} else {
									(v543, v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560) = (v8, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), v537);
									break 'b68;
								}
							}
						} else {
							(v543, v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560) = (v8, 0u32, splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), splat(v43 as u32), 0u32);
							break 'b68;
						}
					}
					'l68: loop {
						v561 = any(&v543);
						if v561 {
							v564 = splat(if ((v544 < v192)) { u32::MAX } else { 0 });
							v565 = and_r(v543, v564);
							v566 = any(&v565);
							if v566 {
								'b87: {
									v569 = add_r(splat(v544 as u32), v86);
									v571 = clt_r(v569, splat(v192 as u32));
									v572 = and_r(v565, v571);
									v573 = bic_r(v565, v571);
									v574 = any(&v572);
									if v574 {
										v577 = (cx.fp as u64 + 36368);
										v578 = (((v577 as u64)) as *const u32).read_unaligned();
										v579 = (cx.fp as u64 + 36372);
										v580 = (((v579 as u64)) as *const u32).read_unaligned();
										v581 = i77e9d30aca444804(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v572, splat64(v172 as u64), v177, splat64(v168 as u64), v569, v578, v580, splat64(0u64 as u64), splat(0u32 as u32));
										v582 = bsl_r(v572, v581, v545);
										v585 = v582;
										break 'b87;
									} else {
										v585 = v545;
										break 'b87;
									}
								}
								'b108: {
									v586 = bsl_r(v573, splat(0u32 as u32), v585);
									v587 = fla(cx.fp as u64 + 41216, 8);
									v588 = and_r(v86, splat(15));
									v589 = R(core::array::from_fn(|r| vshlq_u32(v86.0[r], vdupq_n_s32(-4))));
									v590 = v87.checked_div(16u32).unwrap_or(0);
									if ((v590 <= 1u32)) {
										'b105: {
											v593 = fla(cx.fp as u64 + 44544, 4);
											{ let i = words1(iota(0)); stj_u32(v565, splat(0u32 as u32), |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
											if v566 {
												(v597, v598, v599, v600) = (v586, 1u32, v546, v547);
												'l104: loop {
													v601 = { let v = words1(v597); let l = words1(splat(v598 as u32)); let b = bits(&v565); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
													v602 = iota(cx.lid0 % 32);
													v604 = cge_r(v602, splat(v598 as u32));
													v605 = and_r(v565, v604);
													v606 = bic_r(v565, v604);
													v608 = bsl_r(v606, v597, bsl_r(v605, v601, v599));
													v609 = bsl_r(v565, v608, v600);
													v611 = cge_r(v588, splat(v598 as u32));
													v612 = and_r(v565, v611);
													v614 = bsl_r(v612, add_r(v597, v609), v597);
													if v566 {
														v636 = v598.wrapping_shl(1u32 as u32);
														if v566 {
															if ((v636 < 16u32)) {
																(v597, v598, v599, v600) = (v614, v636, v608, v609);
																continue 'l104;
															} else {
																(v616, v617, v618) = (v614, v608, v609);
																break 'b105;
															}
														} else {
															(v616, v617, v618) = (v614, v608, v609);
															break 'b105;
														}
													} else {
														(v616, v617, v618) = (v614, v608, v609);
														break 'b105;
													}
												}
											} else {
												(v616, v617, v618) = (v586, v546, v547);
												break 'b105;
											}
										}
										v619 = bsl_r(v565, v616, v548);
										v620 = { let v = words1(v619); let l = words1(splat(15u32 as u32)); let b = bits(&v565); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
										v621 = bsl_r(v565, v620, v549);
										{ let i = words1(iota(0)); stj_u32(v565, v621, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
										v623 = bsl_r(v565, v616, v550);
										v624 = fla(cx.fp as u64 + 44288, 8);
										{ let i = words1(iota(0)); stj_u32(v565, sub_r(v623, v586), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v627 = fla(cx.fp as u64 + 44292, 8);
										v628 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
										v629 = (((cx.fp as u64 + 44544).wrapping_add(first(&v565) as u64 * 4)) as *const u32).read_unaligned();
										{ let i = words1(iota(0)); stj_u32(v565, splat(v629 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
										v631 = fla(cx.fp as u64 + 45568, 8);
										cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v565, 8);
										(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657) = (v617, v618, v619, v621, v623, v551, v552, v553, v554, v555, v556, v557, v558, v559);
										break 'b108;
									} else {
										if v566 {
											'b115: {
												v669 = fla(cx.fp as u64 + 44544, 4);
												if v566 {
													(v672, v673, v674, v675) = (v586, 1u32, v551, v552);
													'l114: loop {
														v676 = { let v = words1(v672); let l = words1(splat(v673 as u32)); let b = bits(&v565); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
														v677 = iota(cx.lid0 % 32);
														v679 = cge_r(v677, splat(v673 as u32));
														v680 = and_r(v565, v679);
														v681 = bic_r(v565, v679);
														v683 = bsl_r(v681, v672, bsl_r(v680, v676, v674));
														v684 = bsl_r(v565, v683, v675);
														v686 = cge_r(v588, splat(v673 as u32));
														v687 = and_r(v565, v686);
														v689 = bsl_r(v687, add_r(v672, v684), v672);
														if v566 {
															v703 = v673.wrapping_shl(1u32 as u32);
															if v566 {
																if ((v703 < 16u32)) {
																	(v672, v673, v674, v675) = (v689, v703, v683, v684);
																	continue 'l114;
																} else {
																	(v691, v692, v693) = (v689, v683, v684);
																	break 'b115;
																}
															} else {
																(v691, v692, v693) = (v689, v683, v684);
																break 'b115;
															}
														} else {
															(v691, v692, v693) = (v689, v683, v684);
															break 'b115;
														}
													}
												} else {
													(v691, v692, v693) = (v586, v551, v552);
													break 'b115;
												}
											}
											'b139: {
												v694 = bsl_r(v565, v691, v553);
												{ let i = words1(iota(0)); stj_u32(v565, v694, |j| (((cx.fp as u64 + 44544)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
												v697 = ceq_r(v588, splat(15u32 as u32));
												v698 = and_r(v565, v697);
												v699 = any(&v698);
												if v699 {
													v713 = add64(splat64(v41 as u64), mul64(cat_w(v589, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
													v714 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(v589); stj_u32(v698, v714, |j| ((0u64.wrapping_add((v41 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
													break 'b139;
												} else {
													break 'b139;
												}
											}
											'b166: {
												if ((v590 <= 16u32)) {
													'b158: {
														v722 = clt_r(v588, splat(v590 as u32));
														v723 = and_r(v565, v722);
														v724 = bic_r(v565, v722);
														v728 = ld_u32(base_on(&v723, 0u64.wrapping_add((v41 as u64))), ix_on(v723, v588), 4);
														v730 = bsl_r(v724, splat(0u32 as u32), bsl_r(v723, v728, v554));
														if v566 {
															(v746, v747, v748, v749) = (v730, 1u32, v555, v556);
															'l157: loop {
																v750 = { let v = words1(v746); let l = words1(splat(v747 as u32)); let b = bits(&v565); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 16 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs1(core::array::from_fn(f)) };
																v751 = iota(cx.lid0 % 32);
																v753 = cge_r(v751, splat(v747 as u32));
																v754 = and_r(v565, v753);
																v755 = bic_r(v565, v753);
																v757 = bsl_r(v755, v746, bsl_r(v754, v750, v748));
																v758 = bsl_r(v565, v757, v749);
																v760 = cge_r(v588, splat(v747 as u32));
																v761 = and_r(v565, v760);
																v763 = bsl_r(v761, add_r(v746, v758), v746);
																if v566 {
																	v785 = v747.wrapping_shl(1u32 as u32);
																	if v566 {
																		if ((v785 < 16u32)) {
																			(v746, v747, v748, v749) = (v763, v785, v757, v758);
																			continue 'l157;
																		} else {
																			(v765, v766, v767) = (v763, v757, v758);
																			break 'b158;
																		}
																	} else {
																		(v765, v766, v767) = (v763, v757, v758);
																		break 'b158;
																	}
																} else {
																	(v765, v766, v767) = (v763, v757, v758);
																	break 'b158;
																}
															}
														} else {
															(v765, v766, v767) = (v730, v555, v556);
															break 'b158;
														}
													}
													v768 = bsl_r(v565, v765, v557);
													v769 = fla(cx.fp as u64 + 44288, 8);
													v770 = sub_r(v768, v730);
													v772 = { let v = words1(v770); let l = words1(and_r(v589, splat(15u32 as u32))); let b = bits(&v565); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v773 = bsl_r(v565, v772, v558);
													v774 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v565, sub_r(add_r(v773, v774), v586), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v778 = fla(cx.fp as u64 + 44292, 8);
													v779 = { let v = words1(v768); let l = words1(splat(15u32 as u32)); let b = bits(&v565); let f = |j: usize| { let s = (l[j] as usize) % 32; if true && s < 16 && b >> s & 1 != 0 { v[s] } else { 0 } }; regs1(core::array::from_fn(f)) };
													v780 = bsl_r(v565, v779, v559);
													{ let i = words1(iota(0)); stj_u32(v565, v780, |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v735, v736, v737, v738, v739, v740) = (v730, v766, v767, v768, v773, v780);
													break 'b166;
												} else {
													'b161: {
														v732 = and_r(v565, v116);
														v733 = any(&v732);
														if v733 {
															'b169: {
																if v733 {
																	if ((0u32 < v590)) {
																		(v812, v813) = (0u32, 0u32);
																		'l174: loop {
																			v816 = v41.wrapping_add((((v812 as u64)).wrapping_mul(4u64)));
																			v817 = (((v816 as u64)) as *const u32).read_unaligned();
																			(((v816 as u64)) as *mut u32).write_unaligned(v813);
																			v819 = v813.wrapping_add(v817);
																			if v733 {
																				v832 = v812.wrapping_add(1u32);
																				if v733 {
																					if ((v832 < v590)) {
																						(v812, v813) = (v832, v819);
																						continue 'l174;
																					} else {
																						v821 = v819;
																						break 'b169;
																					}
																				} else {
																					v821 = v819;
																					break 'b169;
																				}
																			} else {
																				v821 = v819;
																				break 'b169;
																			}
																		}
																	} else {
																		v821 = 0u32;
																		break 'b169;
																	}
																} else {
																	v821 = 0u32;
																	break 'b169;
																}
															}
															(((v41.wrapping_add((((v590 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v821);
															break 'b161;
														} else {
															break 'b161;
														}
													}
													v796 = fla(cx.fp as u64 + 44288, 8);
													v800 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v565, v589), 4);
													v801 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 44544)) as *const u32).add(16 * r))));
													{ let i = words1(iota(0)); stj_u32(v565, sub_r(add_r(v800, v801), v586), |j| (((cx.fp as u64 + 44288)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													v805 = fla(cx.fp as u64 + 44292, 8);
													v809 = (((v41.wrapping_add((((v590 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													{ let i = words1(iota(0)); stj_u32(v565, splat(v809 as u32), |j| (((cx.fp as u64 + 44292)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
													(v735, v736, v737, v738, v739, v740) = (v554, v555, v556, v557, v558, v559);
													break 'b166;
												}
											}
											v742 = fla(cx.fp as u64 + 44288, 8);
											v743 = fla(cx.fp as u64 + 45568, 8);
											cpy(at((cx.fp as u64 + 45568), iota(0), 8), at((cx.fp as u64 + 44288), iota(0), 8), &v565, 8);
											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657) = (v546, v547, v548, v549, v550, v692, v693, v694, v735, v736, v737, v738, v739, v740);
											break 'b108;
										} else {
											(v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657) = (v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559);
											break 'b108;
										}
									}
								}
								'b129: {
									v658 = fla(cx.fp as u64 + 45568, 8);
									v659 = fla(cx.fp as u64 + 41472, 8);
									cpy(at((cx.fp as u64 + 41472), iota(0), 8), at((cx.fp as u64 + 45568), iota(0), 8), &v565, 8);
									cpy(at((cx.fp as u64 + 41216), iota(0), 8), at((cx.fp as u64 + 41472), iota(0), 8), &v565, 8);
									v662 = cne_r(v586, splat(0u32 as u32));
									v665 = and_r(v662, splat(if ((v319 != 4294967295u32)) { u32::MAX } else { 0 }));
									v666 = and_r(v565, v665);
									v667 = any(&v666);
									if v667 {
										v840 = (cx.fp as u64 + 36368);
										v841 = (((v840 as u64)) as *const u32).read_unaligned();
										v842 = (cx.fp as u64 + 36372);
										v843 = (((v842 as u64)) as *const u32).read_unaligned();
										v844 = v319.wrapping_add(v560);
										v845 = ld_u32(((cx.fp as u64 + 41216)) as *const u8, iota(0), 8);
										v847 = i77e9d30aca444804(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v666, splat64(v172 as u64), v177, splat64(v168 as u64), v569, v841, v843, splat64(v171 as u64), add_r(splat(v844 as u32), v845));
										break 'b129;
									} else {
										break 'b129;
									}
								}
								v850 = fla(cx.fp as u64 + 41220, 8);
								v851 = ld_u32(((cx.fp as u64 + 41220)) as *const u8, iota(0), 8);
								v852 = (((cx.fp as u64 + 41220).wrapping_add(first(&v565) as u64 * 8)) as *const u32).read_unaligned();
								v854 = if any(&v565) { v560.wrapping_add(v852) } else { v560 };
								if v566 {
									v857 = if any(&v565) { v544.wrapping_add(v87) } else { v544 };
									(v543, v544, v545, v546, v547, v548, v549, v550, v551, v552, v553, v554, v555, v556, v557, v558, v559, v560) = (v565, v857, v586, v644, v645, v646, v647, v648, v649, v650, v651, v652, v653, v654, v655, v656, v657, v854);
									continue 'l68;
								} else {
									return;
								}
							} else {
								return;
							}
						} else {
							return;
						}
					}
				}
			}
		}
	}
}

/// `clif_t_ld`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f193332f0a24b37(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v2: R<1>;
	let mut v9: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<2>;
	'b3: {
		v2 = k;
		v9 = cat_w(a1, R([vdupq_n_u32(0); 1]));
		v12 = iee3670c58a7d5a01(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, a0, add64(v9, cat_w(a2, R([vdupq_n_u32(0); 1]))), a3);
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `wave_gate_lowest_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f1cd8aee8c6b912(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u64;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v103: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<1>;
	let mut v144: R<2>;
	let mut v145: R<1>;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: u64;
	let mut v166: u64;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: u64;
	let mut v174: u32;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v180: R<1>;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (l64(a3)[first(&v6)] as u64);
	v47 = eq64(a3, splat64(v45 as u64));
	v48 = bic_r(v6, v47);
	v49 = any(&v48);
	if v49 {
		v51 = (cx.fp as u64 + 7680);
		v52 = (cx.fp as u64 + 13312);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v54 = (cx.fp as u64 + 37376);
		{ let f = [(v54 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
		{ let f = [(v52 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v51 as u64) as *mut u8, 176); }
		v58 = cne_r(a27, splat(0u32 as u32));
		v59 = and_r(v6, v58);
		v60 = bic_r(v6, v59);
		v61 = any(&v60);
		if v61 {
			'b9: {
				v65 = lda_u32(a3, v60);
				v67 = ceq_r(v65, splat(0u32 as u32));
				v68 = and_r(v60, v67);
				v69 = any(&v68);
				if v69 {
					v72 = fla(cx.fp as u64 + 20480, 176);
					cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v51 as u64); 16], &v68, 176);
					v74 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v68, v72);
					v76 = ne64(v74, splat64(0u64 as u64));
					v77 = and_r(v68, v76);
					v78 = any(&v77);
					if v78 {
						sta_u32(v74, v77, splat(0u32 as u32));
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					} else {
						(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
						break 'b9;
					}
				} else {
					(v84, v85, v86, v87) = (v60, splat(0u32 as u32), splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					break 'b9;
				}
			}
			'l9: loop {
				'b14: {
					v88 = any(&v84);
					if v88 {
						v93 = lda_u32(add64(a3, splat64(8u64 as u64)), v84);
						v95 = clt_r(v85, v93);
						v96 = and_r(v84, v95);
						v97 = any(&v96);
						if v97 {
							'b17: {
								v103 = mul_r(v85, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
								v105 = mul64(cat_w(v103, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v106 = add64(splat64(a4 as u64), v105);
								v107 = add64(splat64(a5 as u64), v105);
								v108 = lda_u32(a3, v96);
								v113 = lda_u32(add64(v106, mul64(cat_w(add_r(splat(32u32 as u32), v108), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v96);
								v114 = cne_r(v113, splat(0u32 as u32));
								v115 = v114;
								v116 = and_r(v96, v115);
								v117 = any(&v116);
								if v117 {
									v121 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v116, v103), 4);
									v122 = cne_r(v121, splat(0u32 as u32));
									v123 = v122;
									v124 = bic_r(v116, v123);
									v126 = ld_u32(base_on(&v124, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v124, v103), 4);
									v129 = bsl_r(v116, orr_r(v122, cne_r(v126, splat(0u32 as u32))), v86);
									v131 = bsl_r(v116, ceq_r(v129, R([vdupq_n_u32(0); 1])), v114);
									(v134, v135) = (v131, v129);
									break 'b17;
								} else {
									(v134, v135) = (v114, v86);
									break 'b17;
								}
							}
							'b20: {
								v136 = v134;
								v137 = and_r(v96, v136);
								v138 = any(&v137);
								if v138 {
									v140 = lda_u32(a3, v137);
									v144 = add64(v106, mul64(cat_w(add_r(splat(160u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v145 = lda_u32(v144, v137);
									sta_u32(v144, v137, add_r(v145, splat(1u32 as u32)));
									break 'b20;
								} else {
									break 'b20;
								}
							}
							'b23: {
								v150 = bic_r(v96, v136);
								if v138 {
									v153 = lda_u32(add64(a3, splat64(12u64 as u64)), v137);
									v157 = add64(splat64(a1 as u64), mul64(cat_w(mul_r(v85, v153), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
									v159 = lda_u32(add64(a3, splat64(16u64 as u64)), v137);
									v162 = add64(splat64(a2 as u64), cat_w(mul_r(v85, v159), R([vdupq_n_u32(0); 1])));
									v163 = (l64(v157)[first(&v137)] as u64);
									v164 = (l64(v162)[first(&v137)] as u64);
									v165 = (l64(v106)[first(&v137)] as u64);
									v166 = (l64(v107)[first(&v137)] as u64);
									v167 = i27f1c51801e25e81(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v137, splat64(v51 as u64), v163, v164, a3, v165, v166);
									v168 = bsl_r(v137, v167, v87);
									v171 = v168;
									break 'b23;
								} else {
									v171 = v87;
									break 'b23;
								}
							}
							v172 = bsl_r(v150, splat(0u32 as u32), v171);
							v173 = (l64(v106)[first(&v96)] as u64);
							v174 = (words1(v172)[first(&v96)] as u32);
							i686472a4d99b46e5(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v96, v173, a3, v174);
							v176 = bic_r(v96, v59);
							v177 = any(&v176);
							if v177 {
								v180 = bsl_r(v176, add_r(v85, splat(1u32 as u32)), v85);
								(v84, v85, v86, v87) = (v176, v180, v135, v172);
								continue 'l9;
							} else {
								break 'b14;
							}
						} else {
							break 'b14;
						}
					} else {
						break 'b14;
					}
				}
				i3327d309ab4a40f6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
				return ;
			}
		} else {
			return ;
		}
	} else {
		i66b0663543f82381(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, a0, a1, a2, v45, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27);
		return ;
	}
}

/// `house_hash_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f30984ca76c08c7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v8: u32;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v16: u32;
	let mut v21: u32;
	'b3: {
		v3 = k;
		v8 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v9 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v3, a0, v8);
		v10 = (((a2 as u64)) as *const u64).read_unaligned();
		v12 = v9.wrapping_add(((v10 as u64)));
		v14 = (((v12.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
		v16 = (((v12.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
		if ((v14 < v16)) {
			v21 = v14;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	return v21;
}

/// `house_hash_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f38f5ba4dff5779(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v80: u32;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v122: R<1>;
	let mut v118: u32;
	let mut v120: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v136: R<1>;
	let mut v141: u64;
	let mut v145: u32;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: u32;
	let mut v154: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64 + 7680);
	v53 = (cx.fp as u64 + 13312);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64 + 37376);
	{ let f = [(v55 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v53 as u64) as *mut u8, 176); }
	{ let f = [(v53 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v52 as u64) as *mut u8, 176); }
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla(cx.fp as u64 + 20480, 176);
				cpy(at((cx.fp as u64 + 20480), iota(0), 176), [(v52 as u64); 16], &v61, 176);
				v69 = i26cd81afa912ab6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(v69, v72, splat(0u32 as u32));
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
					(v80, v81, v82) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v88 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v122 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v118 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v120 = bsl_r(v61, splat(if ((v118 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v122 = v120;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, v122, v81);
								v125 = bsl_r(v61, ceq_r(v123, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								(v110, v111) = (v125, v123);
								break 'b18;
							} else {
								(v110, v111) = (splat(if v96 { u32::MAX } else { 0 }), v81);
								break 'b18;
							}
						}
						'b22: {
							v112 = v110;
							v113 = and_r(v61, v112);
							v114 = any(&v113);
							if v114 {
								v130 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v131 = (((v130 as u64)) as *const u32).read_unaligned();
								(((v130 as u64)) as *mut u32).write_unaligned(v131.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v136 = bic_r(v61, v112);
							if v114 {
								v141 = a1.wrapping_add((((v80.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = i8f30984ca76c08c7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, splat(v145 as u32), v82);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v82;
								break 'b25;
							}
						}
						v150 = bsl_r(v136, splat(0u32 as u32), v149);
						v151 = (words1(v150)[first(&v61)] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v89, a3, v151);
						if v62 {
							v154 = v80.wrapping_add(1u32);
							if v62 {
								if ((v154 < v47)) {
									(v80, v81, v82) = (v154, v111, v150);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f48728b582aaa84(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v42: bool;
	let mut v48: R<2>;
	v0 = k;
	v10 = (l64(a0)[first(&v0)] as u64);
	v12 = eq64(a0, splat64(v10 as u64));
	v13 = bic_r(v0, v12);
	v14 = any(&v13);
	if v14 {
		'b5: {
			v20 = lda_u64(add64(a0, cat_w(add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v0);
			v24 = lda_u8(add64(a0, cat_w(add_r(splat(376u32 as u32), a2), R([vdupq_n_u32(0); 1]))), v0);
			v27 = cne_r(v24, splat(0u32 as u32));
			v28 = and_r(v0, v27);
			v29 = bic_r(v0, v27);
			v30 = any(&v28);
			if v30 {
				sta_u64(add64(a0, add64(v20, cat_w(mul_r(splat(8u32 as u32), a1), R([vdupq_n_u32(0); 1])))), v28, a3);
				break 'b5;
			} else {
				break 'b5;
			}
		}
		v42 = any(&v29);
		if v42 {
			v48 = add64(a0, add64(v20, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 1]))));
			sta_u32(v48, v29, (lo::<1, 2>(a3)));
			return ;
		} else {
			return ;
		}
	} else {
		i85083f27229e644e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, a1, a2, a3);
		return ;
	}
}

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f603172da7af17d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v2: R<1>;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: R<2>;
	'b3: {
		v2 = k;
		v7 = add64(a0, splat64(8u64 as u64));
		v8 = add64(a0, splat64(72u64 as u64));
		v9 = if6de827ed9c61aa1(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v2, v7, a1);
		v10 = fla(cx.fp as u64 + 1280, 8);
		zro(at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v13 = fla(cx.fp as u64 + 1284, 8);
		{ let i = words1(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
		v16 = lda_u32(add64(v7, splat64(8u64 as u64)), v2);
		v17 = clt_r(v9, v16);
		v18 = v17;
		v19 = and_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			v22 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v19, v7, v9);
			v24 = bsl_r(v19, eq64(v22, a1), v17);
			v27 = v24;
			break 'b3;
		} else {
			v27 = v17;
			break 'b3;
		}
	}
	'b6: {
		v28 = v27;
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, v9);
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v32)), |j| (((cx.fp as u64 + 1280)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v36 = i15f4a15dea194d71(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v29, v8, add_r(v9, splat(1u32 as u32)));
			{ let i = words1(iota(0)); stj_u32(v29, (lo::<1, 2>(v36)), |j| (((cx.fp as u64 + 1284)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			break 'b6;
		} else {
			break 'b6;
		}
	}
	v41 = fla(cx.fp as u64 + 1536, 8);
	cpy(at((cx.fp as u64 + 1536), iota(0), 8), at((cx.fp as u64 + 1280), iota(0), 8), &v2, 8);
	return ;
}

/// `clif_col_at`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f7f868e1ccafc03(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v70: R<1>;
	let mut v68: R<1>;
	'b3: {
		v3 = k;
		v16 = (l64(a0)[first(&v3)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v3, v18);
		v20 = any(&v19);
		if v20 {
			v24 = lda_u32(add64(a0, cat_w(a1, R([vdupq_n_u32(0); 1]))), v3);
			v25 = cat_w(a3, R([vdupq_n_u32(0); 1]));
			v27 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]));
			v29 = add64(shrv64(v25, and_r(lo::<1, 2>(v27), splat(63))), splat64(1u64 as u64));
			v30 = { let w0 = l64(v29); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
			v32 = sub_r(splat(63u32 as u32), (lo::<1, 2>(v30)));
			v38 = sub64(v25, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(v32, splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<1, 2>(v27), splat(63))));
			v39 = add_r(a2, v32);
			v41 = add_r(v39, splat(((18446744073709551614u64 as u32)) as u32));
			v42 = and_r(v41, splat(63u32 as u32));
			v45 = lo::<1, 2>(shrv64(v38, and_r(lo::<1, 2>(cat_w(v42, R([vdupq_n_u32(0); 1]))), splat(63))));
			v47 = add_r(R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v45);
			v49 = clt_r(v42, splat(32u32 as u32));
			v50 = bic_r(v3, v49);
			v53 = bsl_r(v50, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v41, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
			v55 = add_r(v53, splat(((18446744073709551615u64 as u32)) as u32));
			v57 = and_r((lo::<1, 2>(v38)), v55);
			v63 = lda_u32(add64(a0, cat_w(add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v47.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v3);
			v64 = add_r(a1, v63);
			v66 = add_r(v64, mul_r(v57, v24));
			v70 = v66;
			break 'b3;
		} else {
			v68 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v16, a1, a2, a3);
			v70 = v68;
			break 'b3;
		}
	}
	return v70;
}

/// `replace_rows_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f9fb58d606c4a67(cx: Cx) {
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
	i7924df658adcfc78(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

