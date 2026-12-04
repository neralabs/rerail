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
pub(super) unsafe fn ied891a6e5cb89577(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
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
	let mut v193: u64;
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
			ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a0);
			v193 = (cx.fp as u64 + 32768);
			cpy(at((cx.fp as u64 + 8192), iota(0), 216), [(v193 as u64); 16], &v47, 216);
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

/// `wv_xany`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedcf8f3754a07796(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<1> {
	let mut v3: R<1>;
	let mut v16: u64;
	let mut v18: u64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: u32;
	let mut v42: u32;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v53: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	'b5: {
		v3 = k;
		v16 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v22 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v23 = add_r(a1, splat(4u32 as u32));
		v26 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v3, v23), 1);
		v27 = if1f2063f8d3cb79c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v3, v16, v26);
		v29 = ceq_r(v27, splat(4294967295u32 as u32));
		v30 = and_r(v3, v29);
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			v35 = (((v20.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v42 = (((v20.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v35.wrapping_mul(v22).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v44 = ic187fd7da9ad7479(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v31, a0, v27, a2, ((v42 as i32)));
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = and_r(v31, v46);
			v48 = orr_r(v30, v47);
			v49 = bic_r(v31, v48);
			v50 = any(&v49);
			if v50 {
				v55 = fla(cx.fp as u64 + 9216, 352);
				v56 = fla(cx.fp as u64 + 20480, 352);
				i5ca0d88ab39f1676(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, a0, a1, v27, v44);
				v58 = fla(cx.fp as u64 + 65536, 352);
				cpyb((cx.fp as u64 + 20480), (cx.fp as u64 + 65536), &v49, 352);
				cpyb((cx.fp as u64 + 9216), (cx.fp as u64 + 20480), &v49, 352);
				v61 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v49, v55);
				(v64, v65, v66, v67) = (v49, v61, splat(if false { u32::MAX } else { 0 }), v48);
				'l6: loop {
					'b11: {
						v68 = any(&v64);
						if v68 {
							v76 = cne_r(v65, splat(4294967295u32 as u32));
							v77 = and_r(v64, v76);
							v78 = any(&v77);
							if v78 {
								v81 = i39dfd8b5f3446cf8(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v77, a0, a1, v27, v44, v65);
								v82 = v81;
								v83 = and_r(v77, v82);
								v84 = bsl_r(v83, splat(if true { u32::MAX } else { 0 }), v66);
								v85 = orr_r(v67, v83);
								v86 = bic_r(v77, v85);
								v87 = any(&v86);
								if v87 {
									v90 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v86, v55);
									v91 = bsl_r(v86, v90, v65);
									(v64, v65, v66, v67) = (v86, v91, v84, v85);
									continue 'l6;
								} else {
									(v70, v71) = (v85, v84);
									break 'b11;
								}
							} else {
								(v70, v71) = (v67, v66);
								break 'b11;
							}
						} else {
							(v70, v71) = (v67, v66);
							break 'b11;
						}
					}
					v72 = bic_r(v49, v70);
					v73 = bsl_r(v72, splat(if false { u32::MAX } else { 0 }), v71);
					v53 = v73;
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
	}
	return v53;
}

/// `merge_digests_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iede48d0e2a66137d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v56: R<2>;
	let mut v60: R<2>;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v79: R<1>;
	let mut v83: R<1>;
	'b5: {
		v3 = k;
		v14 = (l64(a0)[first(&v3)] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v3, v16);
		v18 = (l64(a3)[first(&v3)] as u64);
		v20 = eq64(a3, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v25 = fla(cx.fp as u64 + 7424, 208);
				v26 = fla(cx.fp as u64 + 14080, 208);
				v27 = any(&v17);
				if v27 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
					v34 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v14, a1, a2, false);
					v38 = fla(cx.fp as u64 + 45056, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 45056), &v3, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v3, 208);
				v42 = fla(cx.fp as u64 + 20736, 64);
				v43 = a1.wrapping_add(4u64);
				v44 = (((v43 as u64)) as *const u32).read_unaligned();
				v45 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v44 as u32));
				v46 = fla(cx.fp as u64 + 7628, 208);
				v47 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v48 = fla(cx.fp as u64 + 22784, 64);
				v49 = (l64(v45)[first(&v3)] as u64);
				v51 = eq64(v45, splat64(v49 as u64));
				v52 = bic_r(v3, v51);
				v53 = any(&v52);
				if v53 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v45, v47);
					v56 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v49, v47);
					v60 = fla(cx.fp as u64 + 28672, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 28672), &v3, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v3, 64);
			v64 = (((v43 as u64)) as *const u32).read_unaligned();
			v65 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, splat(v64 as u32));
			v66 = fla(cx.fp as u64 + 25600, 64);
			cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v3, 64);
			v68 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
			v70 = lda_u32(add64(v68, splat64(8u64 as u64)), v3);
			v72 = cne_r(v70, splat(0u32 as u32));
			v73 = bic_r(v3, v72);
			v74 = any(&v73);
			if v74 {
				cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 20736), &v73, 64);
				v77 = ld_u64(((cx.fp as u64 + 25600)) as *const u8, iota(0), 64);
				v79 = lda_u32(add64(v77, splat64(0u64 as u64)), v73);
				v83 = bsl_r(v73, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v79, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))), splat(0u32 as u32));
				v31 = v83;
				break 'b5;
			} else {
				v31 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v29 = i0a8d133c64e54289(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v14, a1, a2, v18, a4, a5);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `gone_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee146c7b4f9041b3(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<1>;
	let mut v18: R<1>;
	let mut v16: R<1>;
	'b3: {
		v0 = k;
		if ((a5 != 0u32)) {
			v14 = ic892d0003dc64d8a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a5.wrapping_sub(1u32), a6, a7);
			v18 = v14;
			break 'b3;
		} else {
			v16 = icfb44034cf921645(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v0, a0, a1, a2, a3, a4, a6, a7);
			v18 = v16;
			break 'b3;
		}
	}
	return v18;
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee3670c58a7d5a01(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v38: R<1>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v62: R<2>;
	let mut v67: R<2>;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = lda_u64(add64(splat64(a0 as u64), a1), v1);
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = lda_u32(add64(splat64(a0 as u64), a1), v1);
				v25 = cat_w(v24, R([vdupq_n_u32(0); 1]));
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = lda_u16(add64(splat64(a0 as u64), a1), v1);
					v32 = cat_w(v31, R([vdupq_n_u32(0); 1]));
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = lda_u8(add64(splat64(a0 as u64), a1), v1);
						v39 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v20 = v39;
						break 'b3;
					} else {
						v42 = add64(splat64(a0 as u64), a1);
						v46 = lo::<1, 2>(and_r(add64(splat64(((a0 as u64)) as u64), a1), splat64(7u64 as u64)));
						v48 = sub64(v42, cat_w(v46, R([vdupq_n_u32(0); 1])));
						v49 = mul_r(v46, splat(8u32 as u32));
						v50 = lda_u64(v48, v1);
						v52 = shrv64(v50, and_r(lo::<1, 2>(cat_w(v49, R([vdupq_n_u32(0); 1]))), splat(63)));
						v53 = cne_r(v49, splat(0u32 as u32));
						v58 = and_r(v53, cgt_r(add_r(v49, splat(a2.wrapping_mul(8u32) as u32)), splat(64u32 as u32)));
						v59 = and_r(v1, v58);
						v60 = bic_r(v1, v58);
						v62 = lda_u64(add64(v48, splat64(8u64 as u64)), v59);
						v67 = bsl_w(v60, v52, orr_r(v52, shlv64(v62, and_r(lo::<1, 2>(cat_w(sub_r(splat(64u32 as u32), v49), R([vdupq_n_u32(0); 1]))), splat(63)))));
						v20 = v67;
						break 'b3;
					}
				}
			}
		}
	}
	return v20;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee4fd8e6e546e745(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v40: u32;
	let mut v42: R<2>;
	let mut v45: u32;
	let mut v47: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v58: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v59: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	'b5: {
		v0 = k;
		v12 = (l64(a0)[first(&v0)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = add64(a0, splat64(184u64 as u64));
			v19 = lda_u32(v18, v0);
			v21 = ceq_r(v19, splat(4294967295u32 as u32));
			v22 = and_r(v0, v21);
			v23 = bic_r(v0, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v30 = fla(cx.fp as u64 + 7936, 352);
					v31 = lda_u32(v18, v23);
					v32 = fla(cx.fp as u64 + 19200, 352);
					v33 = (l64(a0)[first(&v23)] as u64);
					v35 = eq64(a0, splat64(v33 as u64));
					v36 = bic_r(v23, v35);
					v37 = any(&v36);
					if v37 {
						v40 = (words1(v31)[first(&v23)] as u32);
						ibaa1f3032b42310e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, a0, v40, 0u32, a1, 1u32, a2);
						v42 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v23, 352);
						break 'b8;
					} else {
						v45 = (words1(v31)[first(&v23)] as u32);
						ia60bf708d1b15692(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v33, v45, 0u32, a1, 1u32, a2);
						v47 = fla(cx.fp as u64 + 60928, 352);
						cpyb((cx.fp as u64 + 19200), (cx.fp as u64 + 60928), &v23, 352);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 19200), &v23, 352);
				v51 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v23, v30);
				(v53, v54, v55) = (v23, v51, splat(0u32 as u32));
				'l9: loop {
					'b14: {
						v56 = any(&v53);
						if v56 {
							v62 = cne_r(v54, splat(4294967295u32 as u32));
							v63 = and_r(v53, v62);
							v64 = any(&v63);
							if v64 {
								'b17: {
									v67 = lda_u32(v18, v63);
									v68 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v63, a0, v67, v54, splat(2u32 as u32));
									v69 = eq64(v68, a3);
									v70 = v69;
									v71 = and_r(v63, v70);
									v72 = any(&v71);
									if v72 {
										v75 = lda_u32(v18, v71);
										v76 = i2918e3187ff021f6(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v71, a0, v75, v54, splat(3u32 as u32));
										v78 = bsl_r(v71, eq64(v76, a4), v69);
										v81 = v78;
										break 'b17;
									} else {
										v81 = v69;
										break 'b17;
									}
								}
								v82 = v81;
								v83 = and_r(v63, v82);
								v85 = bsl_r(v83, add_r(v55, splat(1u32 as u32)), v55);
								v86 = bic_r(v63, v22);
								v87 = any(&v86);
								if v87 {
									v89 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v86, v30);
									v90 = bsl_r(v86, v89, v54);
									(v53, v54, v55) = (v86, v90, v85);
									continue 'l9;
								} else {
									v58 = v85;
									break 'b14;
								}
							} else {
								v58 = v55;
								break 'b14;
							}
						} else {
							v58 = v55;
							break 'b14;
						}
					}
					v59 = bsl_r(v23, v58, splat(0u32 as u32));
					v28 = v59;
					break 'b5;
				}
			} else {
				v28 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v26 = ia000624bbce5c819(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v12, a1, a2, a3, a4);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5849f1367b49a1(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<2>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v62: R<2>;
	let mut v66: u64;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v73: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	'b3: {
		v2 = k;
		v8 = fla(cx.fp as u64 + 7424, 208);
		v9 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, a1, a2, false);
		v11 = fla(cx.fp as u64 + 54272, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 54272), &v2, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v2, 208);
		v14 = fla(cx.fp as u64 + 20736, 64);
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v16);
		v18 = fla(cx.fp as u64 + 7628, 208);
		v19 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v20 = fla(cx.fp as u64 + 22784, 64);
		v22 = splat(if ((v17 == v17)) { u32::MAX } else { 0 });
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, splat64(v17 as u64), v19);
			v27 = fla(cx.fp as u64 + 37888, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 37888), &v2, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, v17, v19);
			v31 = fla(cx.fp as u64 + 37888, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 37888), &v2, 64);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v2, 64);
		v35 = (((v15 as u64)) as *const u32).read_unaligned();
		v36 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v2, a0, v35);
		v37 = fla(cx.fp as u64 + 34816, 64);
		cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 20736), &v2, 64);
		v39 = ld_u64(((cx.fp as u64 + 34816)) as *const u8, iota(0), 64);
		v41 = lda_u32(add64(v39, splat64(8u64 as u64)), v2);
		v43 = cne_r(v41, splat(0u32 as u32));
		v44 = bic_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			'b9: {
				v47 = fla(cx.fp as u64 + 25088, 280);
				v48 = (l64(v8)[first(&v44)] as u64);
				v50 = eq64(v8, splat64(v48 as u64));
				v51 = bic_r(v44, v50);
				v53 = splat(if ((v36 == v36)) { u32::MAX } else { 0 });
				v54 = bic_r(v44, v53);
				v55 = orr_r(v51, v54);
				v56 = any(&v55);
				if v56 {
					i6a10327cd2d1e2e0(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v44, v8, splat64(v36 as u64));
					v62 = fla(cx.fp as u64 + 58880, 280);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 58880), &v44, 280);
					break 'b9;
				} else {
					i58e2c3bfe44824bb(Cx { fp: cx.fp.wrapping_add(34816), ..cx }, v44, v48, v36);
					v66 = (cx.fp as u64 + 58880);
					cpy(at((cx.fp as u64 + 25088), iota(0), 280), [(v66 as u64); 16], &v44, 280);
					break 'b9;
				}
			}
			v69 = fla(cx.fp as u64 + 34816, 280);
			cpyb((cx.fp as u64 + 34816), (cx.fp as u64 + 25088), &v44, 280);
			v71 = fla(cx.fp as u64 + 34828, 280);
			v72 = ld_u32(((cx.fp as u64 + 34828)) as *const u8, iota(0), 280);
			v73 = fla(cx.fp as u64 + 34840, 280);
			v74 = ld_u32(((cx.fp as u64 + 34840)) as *const u8, iota(0), 280);
			v75 = mul_r(v72, v74);
			v76 = fla(cx.fp as u64 + 34832, 280);
			v77 = ld_u32(((cx.fp as u64 + 34832)) as *const u8, iota(0), 280);
			v78 = fla(cx.fp as u64 + 34844, 280);
			v79 = ld_u32(((cx.fp as u64 + 34844)) as *const u8, iota(0), 280);
			v81 = add_r(v75, mul_r(v77, v79));
			v82 = fla(cx.fp as u64 + 34836, 280);
			v83 = ld_u32(((cx.fp as u64 + 34836)) as *const u8, iota(0), 280);
			v84 = fla(cx.fp as u64 + 34848, 280);
			v85 = ld_u32(((cx.fp as u64 + 34848)) as *const u8, iota(0), 280);
			v88 = bsl_r(v44, add_r(v81, mul_r(v83, v85)), splat(0u32 as u32));
			v59 = v88;
			break 'b8;
		} else {
			v59 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v59;
}

/// `digest_before`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieea959762b81303a(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<2>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a1)[first(&v1)] as u64);
		v18 = eq64(a1, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = lda_u64(a0, v1);
				v25 = lda_u32(add64(v23, splat64(0u64 as u64)), v1);
				v27 = ceq_r(a2, v25);
				v28 = and_r(v1, v27);
				v29 = any(&v28);
				if v29 {
					v35 = lda_u64(a1, v28);
					v37 = lda_u32(add64(a1, splat64(12u64 as u64)), v28);
					v45 = lda_u64(add64(v35, cat_w(add_r(v37, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v25, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v28);
					(v48, v49) = (v28, v45);
					break 'b6;
				} else {
					(v48, v49) = (v5, splat64(v10 as u64));
					break 'b6;
				}
			}
			v50 = bic_r(v1, v48);
			v51 = any(&v50);
			if v51 {
				v53 = lda_u64(a1, v50);
				v55 = lda_u32(add64(a1, splat64(12u64 as u64)), v50);
				v61 = lda_u64(add64(v53, cat_w(add_r(v55, mul_r(splat(8u32 as u32), R(core::array::from_fn(|r| vshlq_u32(a2.0[r], vdupq_n_s32(-6)))))), R([vdupq_n_u32(0); 1]))), v50);
				v62 = lda_u64(a1, v50);
				v64 = lda_u32(add64(a1, splat64(8u64 as u64)), v50);
				v69 = lda_u64(add64(v62, cat_w(add_r(v64, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v50);
				v71 = bsl_w(v50, add64(v61, v69), v49);
				v33 = v71;
				break 'b5;
			} else {
				v33 = v49;
				break 'b5;
			}
		} else {
			v31 = i7646dbfb8287f918(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, v16, a2);
			v33 = v31;
			break 'b5;
		}
	}
	return v33;
}

/// `merge_encplan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieed3a02423d04f56(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: R<2>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v135: R<2>;
	let mut v139: R<2>;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: R<2>;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: u64;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v170: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: u64;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v192: R<2>;
	let mut v196: u64;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64 + 7936);
	v49 = (cx.fp as u64 + 13568);
	if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64 + 73216);
	{ let f = [(v51 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v49 as u64) as *mut u8, 176); }
	{ let f = [(v49 as u64); 16]; core::ptr::copy(f[first(&v6)] as *const u8, (v48 as u64) as *mut u8, 176); }
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v108 = cne_r(v76, splat(0u32 as u32));
			v109 = and_r(v95, v108);
			v110 = orr_r(v94, v109);
			v111 = bic_r(v95, v110);
			v112 = any(&v111);
			if v112 {
				'b15: {
					v115 = fla(cx.fp as u64 + 19968, 208);
					v116 = fla(cx.fp as u64 + 26624, 208);
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v62, v65, false);
					v118 = fla(cx.fp as u64 + 75776, 208);
					cpyb((cx.fp as u64 + 26624), (cx.fp as u64 + 75776), &v111, 208);
					cpyb((cx.fp as u64 + 19968), (cx.fp as u64 + 26624), &v111, 208);
					v121 = fla(cx.fp as u64 + 33280, 64);
					v122 = v62.wrapping_add(4u64);
					v123 = (((v122 as u64)) as *const u32).read_unaligned();
					v124 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v123);
					v125 = fla(cx.fp as u64 + 20172, 208);
					v126 = ld_u32(((cx.fp as u64 + 20172)) as *const u8, iota(0), 208);
					v127 = fla(cx.fp as u64 + 35328, 64);
					v129 = splat(if ((v124 == v124)) { u32::MAX } else { 0 });
					v130 = bic_r(v111, v129);
					v131 = any(&v130);
					if v131 {
						i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, splat64(v124 as u64), v126);
						v135 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v111, 64);
						break 'b15;
					} else {
						i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v124, v126);
						v139 = fla(cx.fp as u64 + 59392, 64);
						cpyb((cx.fp as u64 + 35328), (cx.fp as u64 + 59392), &v111, 64);
						break 'b15;
					}
				}
				'b18: {
					cpyb((cx.fp as u64 + 33280), (cx.fp as u64 + 35328), &v111, 64);
					v143 = (((v122 as u64)) as *const u32).read_unaligned();
					v144 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v143);
					v145 = fla(cx.fp as u64 + 37632, 104);
					v147 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v148 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v48, v147);
					v149 = fla(cx.fp as u64 + 56320, 64);
					cpyb((cx.fp as u64 + 56320), (cx.fp as u64 + 33280), &v111, 64);
					v151 = ld_u64(((cx.fp as u64 + 56320)) as *const u8, iota(0), 64);
					v153 = lda_u32(add64(v151, splat64(4u64 as u64)), v111);
					v154 = fla(cx.fp as u64 + 40960, 104);
					v156 = splat(if ((v148 == v148)) { u32::MAX } else { 0 });
					v157 = bic_r(v111, v156);
					v158 = (l64(v115)[first(&v111)] as u64);
					v160 = eq64(v115, splat64(v158 as u64));
					v161 = bic_r(v111, v160);
					v162 = orr_r(v157, v161);
					v163 = any(&v162);
					if v163 {
						ia4452e9f9b84b087(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, splat64(v148 as u64), v115, v153);
						v166 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v111, 104);
						break 'b18;
					} else {
						i6018827197471ebe(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v148, v158, v153);
						v170 = fla(cx.fp as u64 + 81920, 104);
						cpyb((cx.fp as u64 + 40960), (cx.fp as u64 + 81920), &v111, 104);
						break 'b18;
					}
				}
				'b21: {
					cpyb((cx.fp as u64 + 37632), (cx.fp as u64 + 40960), &v111, 104);
					v174 = fla(cx.fp as u64 + 44288, 352);
					v175 = (l64(v121)[first(&v111)] as u64);
					v177 = eq64(v121, splat64(v175 as u64));
					v178 = bic_r(v111, v177);
					v179 = orr_r(v161, v178);
					v181 = splat(if ((v144 == v144)) { u32::MAX } else { 0 });
					v182 = bic_r(v111, v181);
					v183 = orr_r(v179, v182);
					v184 = (l64(v145)[first(&v111)] as u64);
					v186 = eq64(v145, splat64(v184 as u64));
					v187 = bic_r(v111, v186);
					v188 = orr_r(v183, v187);
					v189 = any(&v188);
					if v189 {
						iccb32a4c5248bdcc(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v115, v121, splat64(v144 as u64), v145);
						v192 = fla(cx.fp as u64 + 87552, 352);
						cpyb((cx.fp as u64 + 44288), (cx.fp as u64 + 87552), &v111, 352);
						break 'b21;
					} else {
						ifa1a9a142d246e70(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v158, v175, v144, v184);
						v196 = (cx.fp as u64 + 87552);
						cpy(at((cx.fp as u64 + 44288), iota(0), 352), [(v196 as u64); 16], &v111, 352);
						break 'b21;
					}
				}
				ic259d0b868353794(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v111, v174, v144, v73);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieef841c368739acb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v54: u32;
	let mut v67: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v88: u64;
	let mut v89: u64;
	let mut v91: u64;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v103: u32;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v117: R<2>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v171: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v177: R<1>;
	let mut v178: R<2>;
	let mut v180: R<1>;
	let mut v181: R<2>;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<2>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: u64;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v213: u64;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v219: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: bool;
	let mut v232: R<1>;
	let mut v248: u64;
	let mut v249: u64;
	let mut v250: u64;
	let mut v251: u32;
	let mut v252: u32;
	let mut v253: u32;
	let mut v254: u32;
	let mut v255: bool;
	let mut v233: R<1>;
	let mut v234: R<2>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: R<1>;
	let mut v281: R<1>;
	let mut v284: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v271: R<1>;
	let mut v291: R<1>;
	let mut v292: R<2>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: R<1>;
	let mut v298: R<2>;
	let mut v299: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v313: R<1>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v309: R<1>;
	let mut v319: bool;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v341: R<1>;
	let mut v343: R<1>;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v323: R<1>;
	let mut v324: bool;
	let mut v883: u32;
	let mut v884: R<1>;
	let mut v885: R<2>;
	let mut v887: R<2>;
	let mut v352: R<1>;
	let mut v357: R<1>;
	let mut v358: R<2>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v366: R<1>;
	let mut v368: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v891: R<1>;
	let mut v892: R<1>;
	let mut v893: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v389: bool;
	let mut v894: bool;
	let mut v1053: R<1>;
	let mut v1054: R<1>;
	let mut v1055: R<1>;
	let mut v1056: R<1>;
	let mut v1057: R<1>;
	let mut v378: R<1>;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v400: R<1>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v391: R<1>;
	let mut v905: R<1>;
	let mut v906: R<1>;
	let mut v907: bool;
	let mut v896: R<1>;
	let mut v1058: bool;
	let mut v405: R<1>;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v421: bool;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: bool;
	let mut v910: u32;
	let mut v911: u32;
	let mut v912: R<1>;
	let mut v913: R<1>;
	let mut v914: R<1>;
	let mut v915: R<1>;
	let mut v916: bool;
	let mut v898: R<1>;
	let mut v899: R<1>;
	let mut v900: R<1>;
	let mut v901: R<1>;
	let mut v902: bool;
	let mut v1063: R<1>;
	let mut v1064: R<1>;
	let mut v1065: bool;
	let mut v1060: R<1>;
	let mut v425: R<1>;
	let mut v431: R<1>;
	let mut v433: R<1>;
	let mut v436: R<1>;
	let mut v464: R<1>;
	let mut v465: R<1>;
	let mut v919: u32;
	let mut v920: R<1>;
	let mut v922: R<1>;
	let mut v925: R<1>;
	let mut v949: R<1>;
	let mut v950: R<2>;
	let mut v951: u32;
	let mut v952: R<1>;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v958: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: R<1>;
	let mut v967: R<2>;
	let mut v961: R<1>;
	let mut v962: R<2>;
	let mut v1068: u64;
	let mut v1069: u64;
	let mut v1070: u64;
	let mut v1071: u32;
	let mut v1072: u32;
	let mut v1073: u32;
	let mut v1074: u32;
	let mut v1075: bool;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v466: bool;
	let mut v926: R<1>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v968: bool;
	let mut v1083: R<1>;
	let mut v1079: R<1>;
	let mut v1081: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v450: R<1>;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v478: R<1>;
	let mut v479: R<1>;
	let mut v480: bool;
	let mut v930: u64;
	let mut v931: u32;
	let mut v932: u32;
	let mut v934: R<1>;
	let mut v937: R<1>;
	let mut v971: R<1>;
	let mut v972: R<1>;
	let mut v973: bool;
	let mut v1043: u32;
	let mut v1084: R<1>;
	let mut v1085: R<1>;
	let mut v1086: R<1>;
	let mut v1087: R<1>;
	let mut v1088: bool;
	let mut v1120: u32;
	let mut v1121: R<1>;
	let mut v1122: R<1>;
	let mut v1123: R<1>;
	let mut v1124: R<2>;
	let mut v1126: R<2>;
	let mut v455: R<1>;
	let mut v456: bool;
	let mut v484: R<1>;
	let mut v485: R<1>;
	let mut v468: R<1>;
	let mut v470: R<1>;
	let mut v472: R<1>;
	let mut v474: R<1>;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v976: u32;
	let mut v977: u32;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v1091: R<1>;
	let mut v1092: R<1>;
	let mut v1097: R<1>;
	let mut v1099: R<2>;
	let mut v1103: R<1>;
	let mut v1106: R<1>;
	let mut v1107: R<1>;
	let mut v1108: R<1>;
	let mut v1130: R<1>;
	let mut v1131: R<1>;
	let mut v1132: R<1>;
	let mut v459: R<1>;
	let mut v496: bool;
	let mut v942: R<1>;
	let mut v985: u32;
	let mut v986: R<1>;
	let mut v988: R<1>;
	let mut v991: R<1>;
	let mut v1109: R<1>;
	let mut v1110: bool;
	let mut v1133: bool;
	let mut v1272: R<2>;
	let mut v1273: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v992: R<1>;
	let mut v993: R<1>;
	let mut v994: bool;
	let mut v1113: R<1>;
	let mut v1144: R<1>;
	let mut v1145: R<1>;
	let mut v1146: bool;
	let mut v1135: R<1>;
	let mut v509: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v517: R<1>;
	let mut v522: R<1>;
	let mut v523: R<1>;
	let mut v527: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v533: R<1>;
	let mut v534: R<1>;
	let mut v535: R<1>;
	let mut v500: bool;
	let mut v996: u64;
	let mut v997: u32;
	let mut v998: u32;
	let mut v1000: R<1>;
	let mut v1003: R<1>;
	let mut v1149: u64;
	let mut v1150: u64;
	let mut v1151: u64;
	let mut v1152: u32;
	let mut v1153: u32;
	let mut v1154: u32;
	let mut v1155: u32;
	let mut v1156: bool;
	let mut v1137: R<1>;
	let mut v1138: R<1>;
	let mut v1139: R<1>;
	let mut v1140: R<1>;
	let mut v1141: bool;
	let mut v536: bool;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v1004: R<1>;
	let mut v1005: R<1>;
	let mut v1006: R<1>;
	let mut v1007: R<1>;
	let mut v1008: bool;
	let mut v1159: R<1>;
	let mut v1161: R<1>;
	let mut v1164: R<1>;
	let mut v1180: R<1>;
	let mut v1181: R<2>;
	let mut v1182: u32;
	let mut v1183: R<1>;
	let mut v1185: R<1>;
	let mut v1186: R<1>;
	let mut v1187: R<1>;
	let mut v1189: R<1>;
	let mut v1197: R<1>;
	let mut v1198: R<1>;
	let mut v1199: R<1>;
	let mut v1200: R<1>;
	let mut v1201: R<1>;
	let mut v1202: R<2>;
	let mut v1192: R<1>;
	let mut v1193: R<1>;
	let mut v1194: R<1>;
	let mut v1195: R<2>;
	let mut v546: R<1>;
	let mut v547: R<1>;
	let mut v548: bool;
	let mut v538: R<1>;
	let mut v539: R<1>;
	let mut v540: R<1>;
	let mut v541: R<1>;
	let mut v633: R<1>;
	let mut v634: R<2>;
	let mut v637: R<1>;
	let mut v640: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v1020: bool;
	let mut v1023: R<1>;
	let mut v1024: R<2>;
	let mut v1165: R<1>;
	let mut v1166: R<1>;
	let mut v1168: R<1>;
	let mut v1169: R<1>;
	let mut v1170: bool;
	let mut v1203: bool;
	let mut v551: u64;
	let mut v552: u64;
	let mut v553: u32;
	let mut v554: u32;
	let mut v555: u32;
	let mut v556: u32;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v641: R<1>;
	let mut v642: bool;
	let mut v1028: u64;
	let mut v1029: u32;
	let mut v1030: u32;
	let mut v1032: R<1>;
	let mut v1033: u32;
	let mut v1036: R<2>;
	let mut v1025: R<1>;
	let mut v1026: bool;
	let mut v1173: R<1>;
	let mut v1206: R<1>;
	let mut v1207: R<1>;
	let mut v1208: bool;
	let mut v1264: u32;
	let mut v566: R<1>;
	let mut v567: R<1>;
	let mut v568: R<1>;
	let mut v569: R<1>;
	let mut v561: bool;
	let mut v623: R<1>;
	let mut v644: R<2>;
	let mut v645: u64;
	let mut v646: R<1>;
	let mut v648: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v1040: R<1>;
	let mut v1211: u64;
	let mut v1212: u64;
	let mut v1213: u64;
	let mut v1214: u32;
	let mut v1215: u32;
	let mut v1216: u32;
	let mut v1217: u32;
	let mut v1218: bool;
	let mut v570: R<1>;
	let mut v571: bool;
	let mut v655: R<1>;
	let mut v656: R<2>;
	let mut v659: R<1>;
	let mut v660: R<1>;
	let mut v1225: R<1>;
	let mut v1222: R<1>;
	let mut v1223: R<1>;
	let mut v619: R<1>;
	let mut v579: R<1>;
	let mut v580: R<2>;
	let mut v582: R<1>;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: R<1>;
	let mut v587: R<1>;
	let mut v589: R<1>;
	let mut v591: R<1>;
	let mut v594: R<1>;
	let mut v595: R<1>;
	let mut v661: bool;
	let mut v1226: R<1>;
	let mut v1227: R<1>;
	let mut v1228: R<1>;
	let mut v1229: R<1>;
	let mut v1230: bool;
	let mut v596: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v672: bool;
	let mut v1233: R<1>;
	let mut v1234: R<1>;
	let mut v1239: R<1>;
	let mut v1241: R<2>;
	let mut v1245: R<1>;
	let mut v1246: R<1>;
	let mut v1248: R<1>;
	let mut v1250: R<2>;
	let mut v1253: R<1>;
	let mut v1254: R<1>;
	let mut v1255: R<1>;
	let mut v1256: R<2>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v680: R<1>;
	let mut v681: bool;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v692: R<1>;
	let mut v693: R<1>;
	let mut v694: R<1>;
	let mut v695: R<1>;
	let mut v696: R<1>;
	let mut v1257: R<1>;
	let mut v1258: bool;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v598: R<1>;
	let mut v600: R<1>;
	let mut v604: R<1>;
	let mut v685: R<1>;
	let mut v697: bool;
	let mut v1261: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: bool;
	let mut v707: R<1>;
	let mut v712: R<1>;
	let mut v713: R<1>;
	let mut v715: R<1>;
	let mut v720: R<1>;
	let mut v721: R<1>;
	let mut v725: R<1>;
	let mut v728: R<1>;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: R<1>;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v735: bool;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v748: bool;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v741: R<1>;
	let mut v751: u64;
	let mut v752: u64;
	let mut v753: u32;
	let mut v754: u32;
	let mut v755: u32;
	let mut v756: u32;
	let mut v742: R<1>;
	let mut v743: bool;
	let mut v766: R<1>;
	let mut v767: R<1>;
	let mut v768: R<1>;
	let mut v769: R<1>;
	let mut v770: R<1>;
	let mut v761: bool;
	let mut v875: R<1>;
	let mut v771: R<1>;
	let mut v772: bool;
	let mut v871: R<1>;
	let mut v774: u32;
	let mut v775: u32;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v779: R<1>;
	let mut v784: R<1>;
	let mut v785: R<2>;
	let mut v787: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v791: R<1>;
	let mut v792: R<1>;
	let mut v794: R<1>;
	let mut v796: R<1>;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v830: R<1>;
	let mut v831: R<1>;
	let mut v832: bool;
	let mut v836: R<1>;
	let mut v837: R<1>;
	let mut v803: R<1>;
	let mut v810: R<2>;
	let mut v823: R<2>;
	let mut v840: R<1>;
	let mut v841: R<1>;
	let mut v842: bool;
	let mut v852: R<1>;
	let mut v853: R<1>;
	let mut v854: bool;
	let mut v862: R<1>;
	let mut v863: bool;
	let mut v847: R<1>;
	let mut v849: R<1>;
	let mut v867: R<1>;
	v24 = k;
	v54 = 0u32;
	v67 = false;
	v82 = (l64(a3)[first(&v24)] as u64);
	v84 = eq64(a3, splat64(v82 as u64));
	v85 = bic_r(v24, v84);
	v86 = any(&v85);
	if v86 {
		v88 = (cx.fp as u64 + 7936);
		v89 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v91 = (cx.fp as u64 + 48640);
		{ let f = [(v91 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v89 as u64) as *mut u8, 176); }
		{ let f = [(v89 as u64); 16]; core::ptr::copy(f[first(&v24)] as *const u8, (v88 as u64) as *mut u8, 176); }
		v94 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
		v96 = ceq_r(v94, splat(4294967295u32 as u32));
		v97 = and_r(v24, v96);
		v98 = bic_r(v24, v97);
		v99 = any(&v98);
		if v99 {
			'b7: {
				v103 = (words1(v94)[first(&v98)] as u32);
				v104 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a5, a3, v103);
				v106 = lda_u32(add64(a3, splat64(12u64 as u64)), v98);
				v111 = bsl_w(v98, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v94, v106), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v113 = lda_u32(add64(a3, splat64(16u64 as u64)), v98);
				v117 = bsl_w(v98, add64(splat64(a2 as u64), cat_w(mul_r(v94, v113), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v123 = mul64(cat_w(mul_r(v94, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v125 = bsl_w(v98, add64(splat64(a4 as u64), v123), splat64(a4 as u64));
				v127 = bsl_w(v98, add64(splat64(a5 as u64), v123), splat64(a5 as u64));
				v130 = add_r(mul_r(sub_r(splat(a27 as u32), v104), splat(16u32 as u32)), a28);
				v131 = lda_u32(a3, v98);
				v136 = lda_u32(add64(v125, mul64(cat_w(add_r(splat(0u32 as u32), v131), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v98);
				v137 = cge_r(v130, v136);
				v138 = v137;
				v139 = bic_r(v98, v138);
				v140 = any(&v139);
				if v140 {
					v144 = lda_u32(add64(v127, splat64(360u64 as u64)), v139);
					v145 = cne_r(v144, splat(0u32 as u32));
					v146 = v145;
					v147 = bic_r(v139, v146);
					v149 = lda_u32(add64(v127, splat64(364u64 as u64)), v147);
					v152 = bsl_r(v139, orr_r(v145, cne_r(v149, splat(0u32 as u32))), v137);
					v155 = v152;
					break 'b7;
				} else {
					v155 = v137;
					break 'b7;
				}
			}
			v156 = v155;
			v157 = and_r(v98, v156);
			v158 = orr_r(v97, v157);
			v159 = bic_r(v98, v158);
			v160 = any(&v159);
			if v160 {
				v163 = cne_r(v130, splat(0u32 as u32));
				v164 = and_r(v159, v163);
				v165 = orr_r(v158, v164);
				v166 = bic_r(v159, v165);
				v167 = any(&v166);
				if v167 {
					'b14: {
						v171 = lda_u32(add64(v111, splat64(0u64 as u64)), v166);
						v172 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v171);
						v174 = lda_u32(add64(v111, splat64(8u64 as u64)), v166);
						v175 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v174);
						v177 = lda_u32(add64(v111, splat64(12u64 as u64)), v166);
						v178 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v177);
						v180 = lda_u32(add64(v111, splat64(52u64 as u64)), v166);
						v181 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v180);
						v183 = lda_u32(add64(v111, splat64(4u64 as u64)), v166);
						v184 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v183);
						v186 = lda_u32(add64(v111, splat64(16u64 as u64)), v166);
						v187 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v186);
						v188 = lda_u32(v117, v166);
						v190 = lda_u32(add64(v117, splat64(12u64 as u64)), v166);
						v192 = lda_u32(add64(v184, splat64(320u64 as u64)), v166);
						v193 = fla(cx.fp as u64 + 22528, 48);
						v194 = add64(v111, splat64(56u64 as u64));
						v195 = lda_u32(v194, v166);
						v196 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v195);
						v197 = add64(v111, splat64(60u64 as u64));
						v198 = lda_u32(v197, v166);
						v199 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v198);
						v200 = fla(cx.fp as u64 + 24064, 48);
						v201 = (l64(v196)[first(&v166)] as u64);
						v203 = eq64(v196, splat64(v201 as u64));
						v204 = bic_r(v166, v203);
						v205 = (l64(v199)[first(&v166)] as u64);
						v207 = eq64(v199, splat64(v205 as u64));
						v208 = bic_r(v166, v207);
						v209 = orr_r(v204, v208);
						v210 = any(&v209);
						if v210 {
							v213 = (l64(v111)[first(&v166)] as u64);
							v214 = (words1(v190)[first(&v166)] as u32);
							ieaa6e73336e506e3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v213, v196, v199, 5u32, v214, 2u32);
							v216 = fla(cx.fp as u64 + 34816, 48);
							cpyb((cx.fp as u64 + 24064), (cx.fp as u64 + 34816), &v166, 48);
							break 'b14;
						} else {
							v219 = (l64(v111)[first(&v166)] as u64);
							v220 = (words1(v190)[first(&v166)] as u32);
							i0904c605a7ea75ed(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v219, v201, v205, 5u32, v220, 2u32);
							v222 = (cx.fp as u64 + 34816);
							cpy(at((cx.fp as u64 + 24064), iota(0), 48), [(v222 as u64); 16], &v166, 48);
							break 'b14;
						}
					}
					cpyb((cx.fp as u64 + 22528), (cx.fp as u64 + 24064), &v166, 48);
					(v227, v228, v229) = (v166, splat(0u32 as u32), splat(0u32 as u32));
					'l15: loop {
						'b20: {
							v230 = any(&v227);
							if v230 {
								v243 = clt_r(v228, v192);
								v244 = and_r(v227, v243);
								v245 = any(&v244);
								if v245 {
									'b25: {
										v248 = (l64(v172)[first(&v244)] as u64);
										v249 = (l64(v181)[first(&v244)] as u64);
										v250 = (l64(v184)[first(&v244)] as u64);
										v251 = (words1(v228)[first(&v244)] as u32);
										v252 = (words1(v188)[first(&v244)] as u32);
										v253 = (words1(v190)[first(&v244)] as u32);
										v254 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v248, v249, v250, v251, v252, v253);
										v255 = (v254 != 4294967295u32);
										if v255 {
											v258 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v244, v248, v249, v250, v251, v252);
											v259 = bsl_r(v244, v258, splat(if v255 { u32::MAX } else { 0 }));
											v262 = v259;
											break 'b25;
										} else {
											v262 = splat(if v255 { u32::MAX } else { 0 });
											break 'b25;
										}
									}
									v263 = v262;
									v264 = and_r(v244, v263);
									v266 = bsl_r(v264, add_r(v229, splat(1u32 as u32)), v229);
									v267 = bic_r(v244, v165);
									v268 = any(&v267);
									if v268 {
										v271 = bsl_r(v267, add_r(v228, splat(1u32 as u32)), v228);
										(v227, v228, v229) = (v267, v271, v266);
										continue 'l15;
									} else {
										v232 = v266;
										break 'b20;
									}
								} else {
									v232 = v229;
									break 'b20;
								}
							} else {
								v232 = v229;
								break 'b20;
							}
						}
						'b26: {
							v233 = lda_u32(v194, v166);
							v234 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v166, v88, v233);
							v236 = lda_u32(add64(v234, splat64(320u64 as u64)), v166);
							v237 = cgt_r(v232, splat(0u32 as u32));
							v238 = v237;
							v239 = and_r(v166, v238);
							v240 = any(&v239);
							if v240 {
								v277 = cat_w(add_r(splat(448u32 as u32), mul_r(splat(32u32 as u32), add_r(v236, v232))), R([vdupq_n_u32(0); 1]));
								v278 = (l64(v127)[first(&v239)] as u64);
								v279 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v239, v278, 14u32, v277);
								v281 = bsl_r(v239, ceq_r(v279, R([vdupq_n_u32(0); 1])), v237);
								v284 = v281;
								break 'b26;
							} else {
								v284 = v237;
								break 'b26;
							}
						}
						v285 = v284;
						v286 = and_r(v166, v285);
						v287 = orr_r(v165, v286);
						v288 = bic_r(v166, v287);
						v289 = any(&v288);
						if v289 {
							'b34: {
								v291 = lda_u32(v194, v288);
								v292 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v288, v88, v291);
								v294 = lda_u32(add64(v292, splat64(352u64 as u64)), v288);
								v295 = cne_r(v294, splat(0u32 as u32));
								v296 = v295;
								v297 = and_r(v288, v296);
								v298 = add64(v292, splat64(360u64 as u64));
								v299 = lda_u32(v298, v297);
								v302 = and_r(v295, ceq_r(v299, splat(0u32 as u32)));
								v303 = and_r(v288, v302);
								v304 = any(&v303);
								if v304 {
									(v313, v314, v315, v316, v317, v318) = (v303, splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat(if v67 { u32::MAX } else { 0 }), splat(0u32 as u32));
									'l33: loop {
										'b41: {
											v319 = any(&v313);
											if v319 {
												v327 = clt_r(v314, splat(8u32 as u32));
												v328 = and_r(v313, v327);
												v329 = any(&v328);
												if v329 {
													'b50: {
														v333 = add_r(mul_r(v190, splat(8u32 as u32)), v314);
														v335 = lda_u32(add64(v181, splat64(324u64 as u64)), v328);
														v341 = lda_u32(add64(v181, cat_w(add_r(add_r(v335, mul_r(splat(128u32 as u32), v333)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v328);
														v343 = bsl_r(v328, cne_r(v341, splat(0u32 as u32)), v315);
														v345 = ceq_r(v343, R([vdupq_n_u32(0); 1]));
														v346 = and_r(v328, v345);
														v347 = bic_r(v328, v346);
														v348 = bic_r(v347, v287);
														v349 = any(&v348);
														if v349 {
															v352 = bsl_r(v348, splat(if true { u32::MAX } else { 0 }), v316);
															v357 = lda_u32(add64(v111, mul64(cat_w(add_r(splat(5u32 as u32), v314), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v348);
															v358 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v348, v88, v357);
															v360 = lda_u32(add64(v358, splat64(328u64 as u64)), v348);
															v362 = bsl_r(v348, ceq_r(v360, splat(810440018u32 as u32)), v317);
															v363 = v362;
															v364 = and_r(v348, v363);
															v366 = lda_u32(add64(v358, splat64(332u64 as u64)), v364);
															v368 = bsl_r(v364, add_r(v318, v366), v318);
															(v371, v372, v373) = (v352, v362, v368);
															break 'b50;
														} else {
															(v371, v372, v373) = (v316, v317, v318);
															break 'b50;
														}
													}
													v374 = bic_r(v328, v287);
													v375 = any(&v374);
													if v375 {
														v378 = bsl_r(v374, add_r(v314, splat(1u32 as u32)), v314);
														(v313, v314, v315, v316, v317, v318) = (v374, v378, v343, v371, v372, v373);
														continue 'l33;
													} else {
														(v321, v322) = (v373, v371);
														break 'b41;
													}
												} else {
													(v321, v322) = (v318, v316);
													break 'b41;
												}
											} else {
												(v321, v322) = (v318, v316);
												break 'b41;
											}
										}
										v323 = bic_r(v303, v287);
										v324 = any(&v323);
										if v324 {
											(v383, v384, v385, v386, v387, v388) = (v323, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v321);
											'l51: loop {
												'b64: {
													v389 = any(&v383);
													if v389 {
														v397 = lda_u32(add64(v181, splat64(320u64 as u64)), v383);
														v398 = bsl_r(v383, v397, v385);
														v400 = clt_r(v384, v398);
														v401 = and_r(v383, v400);
														v402 = any(&v401);
														if v402 {
															'b81: {
																v405 = mul_r(splat(8u32 as u32), v384);
																v411 = lda_u32(add64(v181, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v401);
																v412 = bsl_r(v401, v411, v386);
																v413 = cne_r(v412, splat(4294967295u32 as u32));
																v414 = v413;
																v415 = and_r(v401, v414);
																v418 = and_r(v413, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v412.0[r], vdupq_n_s32(-3)))), v190));
																v419 = v418;
																v420 = and_r(v401, v419);
																v421 = any(&v420);
																if v421 {
																	v425 = lda_u32(add64(v181, splat64(324u64 as u64)), v420);
																	v431 = lda_u32(add64(v181, cat_w(add_r(add_r(v425, mul_r(splat(128u32 as u32), v412)), splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v420);
																	v433 = bsl_r(v420, cne_r(v431, splat(0u32 as u32)), v418);
																	v436 = v433;
																	break 'b81;
																} else {
																	v436 = v418;
																	break 'b81;
																}
															}
															'b103: {
																v437 = v436;
																v438 = and_r(v401, v437);
																v439 = any(&v438);
																if v439 {
																	v446 = lda_u32(add64(v181, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v405, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v438);
																	v447 = bsl_r(v438, v446, v387);
																	v448 = i9546faa76ff82eff(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v438, v88, v447);
																	v450 = bsl_r(v438, add_r(v388, v448), v388);
																	(v453, v454) = (v447, v450);
																	break 'b103;
																} else {
																	(v453, v454) = (v387, v388);
																	break 'b103;
																}
															}
															v455 = bic_r(v401, v287);
															v456 = any(&v455);
															if v456 {
																v459 = bsl_r(v455, add_r(v384, splat(1u32 as u32)), v384);
																(v383, v384, v385, v386, v387, v388) = (v455, v459, v398, v412, v453, v454);
																continue 'l51;
															} else {
																v391 = v454;
																break 'b64;
															}
														} else {
															v391 = v388;
															break 'b64;
														}
													} else {
														v391 = v388;
														break 'b64;
													}
												}
												v392 = v322;
												v393 = and_r(v323, v392);
												v394 = any(&v393);
												if v394 {
													(v464, v465) = (v393, splat(16u32 as u32));
													'l82: loop {
														'b106: {
															v466 = any(&v464);
															if v466 {
																v478 = clt_r(v465, mul_r(splat(2u32 as u32), v391));
																v479 = and_r(v464, v478);
																v480 = any(&v479);
																if v480 {
																	v484 = bsl_r(v479, mul_r(v465, splat(2u32 as u32)), v465);
																	v485 = bic_r(v479, v287);
																	(v464, v465) = (v485, v484);
																	continue 'l82;
																} else {
																	break 'b106;
																}
															} else {
																break 'b106;
															}
														}
														v468 = bic_r(v393, v287);
														v470 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v465));
														v472 = add_r(add_r(v470, splat(4u32 as u32)), splat(160u32 as u32));
														v474 = lda_u32(add64(v172, splat64(520u64 as u64)), v468);
														(v488, v489, v490, v491, v492, v493, v494, v495) = (v468, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), splat(0u32 as u32), v472);
														'l118: loop {
															'b138: {
																v496 = any(&v488);
																if v496 {
																	v503 = clt_r(v489, v474);
																	v504 = and_r(v488, v503);
																	v505 = any(&v504);
																	if v505 {
																		v509 = lda_u32(add64(v172, splat64(524u64 as u64)), v504);
																		v514 = lda_u32(add64(v172, cat_w(add_r(v509, mul_r(splat(4u32 as u32), v489)), R([vdupq_n_u32(0); 1]))), v504);
																		v515 = bsl_r(v504, v514, v490);
																		v517 = lda_u32(add64(v172, splat64(488u64 as u64)), v504);
																		v522 = lda_u32(add64(v172, cat_w(add_r(v517, mul_r(splat(4u32 as u32), v515)), R([vdupq_n_u32(0); 1]))), v504);
																		v523 = bsl_r(v504, v522, v491);
																		v527 = lda_u32(add64(v172, cat_w(add_r(v523, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v504);
																		(v530, v531, v532, v533, v534, v535) = (v504, splat(1u32 as u32), v492, v493, v494, v495);
																		'l144: loop {
																			'b163: {
																				v536 = any(&v530);
																				if v536 {
																					v546 = clt_r(v531, v527);
																					v547 = and_r(v530, v546);
																					v548 = any(&v547);
																					if v548 {
																						'b186: {
																							v551 = (l64(v172)[first(&v547)] as u64);
																							v552 = (l64(v181)[first(&v547)] as u64);
																							v553 = (words1(v190)[first(&v547)] as u32);
																							v554 = (words1(v489)[first(&v547)] as u32);
																							v555 = (words1(v531)[first(&v547)] as u32);
																							v556 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v551, v552, v553, v554, v555);
																							if ((v556 == 0u32)) {
																								(v566, v567, v568, v569) = (v532, v533, v534, v535);
																								break 'b186;
																							} else {
																								v561 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v551, v552, v553, v554, v555, v556);
																								if ((!v561)) {
																									(v566, v567, v568, v569) = (v532, v533, v534, v535);
																									break 'b186;
																								} else {
																									if v548 {
																										v579 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(((v556.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64)) as u64)), v547);
																										v580 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v547, v88, v579);
																										v582 = lda_u32(add64(v580, splat64(328u64 as u64)), v547);
																										v584 = bsl_r(v547, ceq_r(v582, splat(810440018u32 as u32)), v532);
																										v585 = v584;
																										v586 = and_r(v547, v585);
																										v587 = bic_r(v547, v585);
																										v589 = lda_u32(add64(v580, splat64(332u64 as u64)), v586);
																										v591 = bsl_r(v587, splat(0u32 as u32), bsl_r(v586, v589, v533));
																										(v594, v595) = (v547, splat(16u32 as u32));
																										'l201: loop {
																											'b214: {
																												v596 = any(&v594);
																												if v596 {
																													v608 = clt_r(v595, mul_r(splat(2u32 as u32), v591));
																													v609 = and_r(v594, v608);
																													v610 = any(&v609);
																													if v610 {
																														v614 = bsl_r(v609, mul_r(v595, splat(2u32 as u32)), v595);
																														v615 = bic_r(v609, v287);
																														(v594, v595) = (v615, v614);
																														continue 'l201;
																													} else {
																														break 'b214;
																													}
																												} else {
																													break 'b214;
																												}
																											}
																											v598 = bic_r(v547, v287);
																											v600 = bsl_r(v598, add_r(v534, splat(1u32 as u32)), v534);
																											v604 = bsl_r(v598, add_r(v535, mul_r(splat(4u32 as u32), add_r(v595, v591))), v535);
																											(v566, v567, v568, v569) = (v584, v591, v600, v604);
																											break 'b186;
																										}
																									} else {
																										(v566, v567, v568, v569) = (v532, v533, v534, v535);
																										break 'b186;
																									}
																								}
																							}
																						}
																						v570 = bic_r(v547, v287);
																						v571 = any(&v570);
																						if v571 {
																							v619 = bsl_r(v570, add_r(v531, splat(1u32 as u32)), v531);
																							(v530, v531, v532, v533, v534, v535) = (v570, v619, v566, v567, v568, v569);
																							continue 'l144;
																						} else {
																							(v538, v539, v540, v541) = (v566, v567, v568, v569);
																							break 'b163;
																						}
																					} else {
																						(v538, v539, v540, v541) = (v532, v533, v534, v535);
																						break 'b163;
																					}
																				} else {
																					(v538, v539, v540, v541) = (v532, v533, v534, v535);
																					break 'b163;
																				}
																			}
																			v542 = bic_r(v504, v287);
																			v543 = any(&v542);
																			if v543 {
																				v623 = bsl_r(v542, add_r(v489, splat(1u32 as u32)), v489);
																				(v488, v489, v490, v491, v492, v493, v494, v495) = (v542, v623, v515, v523, v538, v539, v540, v541);
																				continue 'l118;
																			} else {
																				(v498, v499) = (v540, v541);
																				break 'b138;
																			}
																		}
																	} else {
																		(v498, v499) = (v494, v495);
																		break 'b138;
																	}
																} else {
																	(v498, v499) = (v494, v495);
																	break 'b138;
																}
															}
															v500 = any(&v468);
															if v500 {
																'b164: {
																	v627 = cgt_r(v498, splat(8u32 as u32));
																	v628 = and_r(v468, v627);
																	v629 = any(&v628);
																	if v629 {
																		{ let a = l64(add64(v292, splat64(324u64 as u64))); let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v628); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																		v634 = add64(v127, splat64(360u64 as u64));
																		sta_u32(v634, v628, splat(((2147483648u32 | 5u32)) as u32));
																		v637 = orr_r(v287, v628);
																		v640 = v637;
																		break 'b164;
																	} else {
																		v640 = v287;
																		break 'b164;
																	}
																}
																v641 = bic_r(v468, v640);
																v642 = any(&v641);
																if v642 {
																	v644 = cat_w(v499, R([vdupq_n_u32(0); 1]));
																	v645 = (l64(v127)[first(&v641)] as u64);
																	v646 = i68b3ddff28543154(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v641, v645, 15u32, v644);
																	v648 = ceq_r(v646, R([vdupq_n_u32(0); 1]));
																	v649 = and_r(v641, v648);
																	v650 = orr_r(v640, v649);
																	v651 = bic_r(v641, v650);
																	v652 = any(&v651);
																	if v652 {
																		v655 = lda_u32(v197, v651);
																		v656 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v651, v88, v655);
																		(v659, v660) = (v651, splat(0u32 as u32));
																		'l199: loop {
																			'b210: {
																				v661 = any(&v659);
																				if v661 {
																					v670 = clt_r(v660, v465);
																					v671 = and_r(v659, v670);
																					v672 = any(&v671);
																					if v672 {
																						sta_u32(add64(v656, cat_w(add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v660)), R([vdupq_n_u32(0); 1]))), v671, splat(0u32 as u32));
																						v680 = bic_r(v671, v650);
																						v681 = any(&v680);
																						if v681 {
																							v685 = bsl_r(v680, add_r(v660, splat(1u32 as u32)), v660);
																							(v659, v660) = (v680, v685);
																							continue 'l199;
																						} else {
																							break 'b210;
																						}
																					} else {
																						break 'b210;
																					}
																				} else {
																					break 'b210;
																				}
																			}
																			sta_u32(add64(v656, splat64(320u64 as u64)), v651, v465);
																			sta_u32(add64(v656, cat_w(v470, R([vdupq_n_u32(0); 1]))), v651, v498);
																			(v688, v689, v690, v691, v692, v693, v694, v695, v696) = (v651, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), splat(0u32 as u32), splat(if v67 { u32::MAX } else { 0 }), splat(v54 as u32), v472);
																			'l217: loop {
																				'b224: {
																					v697 = any(&v688);
																					if v697 {
																						v701 = clt_r(v689, v474);
																						v702 = and_r(v688, v701);
																						v703 = any(&v702);
																						if v703 {
																							v707 = lda_u32(add64(v172, splat64(524u64 as u64)), v702);
																							v712 = lda_u32(add64(v172, cat_w(add_r(v707, mul_r(splat(4u32 as u32), v689)), R([vdupq_n_u32(0); 1]))), v702);
																							v713 = bsl_r(v702, v712, v690);
																							v715 = lda_u32(add64(v172, splat64(488u64 as u64)), v702);
																							v720 = lda_u32(add64(v172, cat_w(add_r(v715, mul_r(splat(4u32 as u32), v713)), R([vdupq_n_u32(0); 1]))), v702);
																							v721 = bsl_r(v702, v720, v691);
																							v725 = lda_u32(add64(v172, cat_w(add_r(v721, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v702);
																							(v728, v729, v730, v731, v732, v733, v734) = (v702, splat(1u32 as u32), v692, v693, v694, v695, v696);
																							'l225: loop {
																								'b232: {
																									v735 = any(&v728);
																									if v735 {
																										v746 = clt_r(v729, v725);
																										v747 = and_r(v728, v746);
																										v748 = any(&v747);
																										if v748 {
																											'b237: {
																												v751 = (l64(v172)[first(&v747)] as u64);
																												v752 = (l64(v181)[first(&v747)] as u64);
																												v753 = (words1(v190)[first(&v747)] as u32);
																												v754 = (words1(v689)[first(&v747)] as u32);
																												v755 = (words1(v729)[first(&v747)] as u32);
																												v756 = i6158fc28b7dea02f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v747, v751, v752, v753, v754, v755);
																												if ((v756 == 0u32)) {
																													(v766, v767, v768, v769, v770) = (v730, v731, v732, v733, v734);
																													break 'b237;
																												} else {
																													v761 = i5020598ddae6ab24(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v747, v751, v752, v753, v754, v755, v756);
																													if ((!v761)) {
																														(v766, v767, v768, v769, v770) = (v730, v731, v732, v733, v734);
																														break 'b237;
																													} else {
																														if v748 {
																															v774 = v756.wrapping_sub(1u32);
																															v775 = (v774 & 255u32);
																															v776 = bsl_r(v747, v470, v730);
																															v777 = add_r(v776, splat(4u32 as u32));
																															v779 = add_r(v777, mul_r(splat(20u32 as u32), v731));
																															v784 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v775) as u64)).wrapping_mul(4u64)) as u64)), v747);
																															v785 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v747, v88, v784);
																															v787 = lda_u32(add64(v785, splat64(328u64 as u64)), v747);
																															v789 = bsl_r(v747, ceq_r(v787, splat(810440018u32 as u32)), v732);
																															v790 = v789;
																															v791 = and_r(v747, v790);
																															v792 = bic_r(v747, v790);
																															v794 = lda_u32(add64(v785, splat64(332u64 as u64)), v791);
																															v796 = bsl_r(v792, splat(0u32 as u32), bsl_r(v791, v794, v733));
																															(v799, v800) = (v747, splat(16u32 as u32));
																															'l244: loop {
																																'b249: {
																																	v801 = any(&v799);
																																	if v801 {
																																		v830 = clt_r(v800, mul_r(splat(2u32 as u32), v796));
																																		v831 = and_r(v799, v830);
																																		v832 = any(&v831);
																																		if v832 {
																																			v836 = bsl_r(v831, mul_r(v800, splat(2u32 as u32)), v800);
																																			v837 = bic_r(v831, v650);
																																			(v799, v800) = (v837, v836);
																																			continue 'l244;
																																		} else {
																																			break 'b249;
																																		}
																																	} else {
																																		break 'b249;
																																	}
																																}
																																v803 = bic_r(v747, v650);
																																sta_u32(add64(v656, cat_w(add_r(v779, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]))), v803, splat(v775 as u32));
																																v810 = add64(v656, cat_w(add_r(v779, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
																																sta_u32(v810, v803, splat(v774.wrapping_shr(8u32 as u32) as u32));
																																sta_u32(add64(v656, cat_w(add_r(v779, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v803, v800);
																																sta_u32(add64(v656, cat_w(add_r(v779, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v803, v734);
																																v823 = add64(v656, cat_w(add_r(v779, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
																																sta_u32(v823, v803, add_r(v734, mul_r(splat(4u32 as u32), v800)));
																																(v840, v841) = (v803, splat(0u32 as u32));
																																'l250: loop {
																																	'b255: {
																																		v842 = any(&v840);
																																		if v842 {
																																			v852 = clt_r(v841, v800);
																																			v853 = and_r(v840, v852);
																																			v854 = any(&v853);
																																			if v854 {
																																				sta_u32(add64(v656, cat_w(add_r(v734, mul_r(splat(4u32 as u32), v841)), R([vdupq_n_u32(0); 1]))), v853, splat(0u32 as u32));
																																				v862 = bic_r(v853, v650);
																																				v863 = any(&v862);
																																				if v863 {
																																					v867 = bsl_r(v862, add_r(v841, splat(1u32 as u32)), v841);
																																					(v840, v841) = (v862, v867);
																																					continue 'l250;
																																				} else {
																																					break 'b255;
																																				}
																																			} else {
																																				break 'b255;
																																			}
																																		} else {
																																			break 'b255;
																																		}
																																	}
																																	v847 = bsl_r(v803, add_r(v734, mul_r(splat(4u32 as u32), add_r(v800, v796))), v734);
																																	v849 = bsl_r(v803, add_r(v731, splat(1u32 as u32)), v731);
																																	(v766, v767, v768, v769, v770) = (v776, v849, v789, v796, v847);
																																	break 'b237;
																																}
																															}
																														} else {
																															(v766, v767, v768, v769, v770) = (v730, v731, v732, v733, v734);
																															break 'b237;
																														}
																													}
																												}
																											}
																											v771 = bic_r(v747, v650);
																											v772 = any(&v771);
																											if v772 {
																												v871 = bsl_r(v771, add_r(v729, splat(1u32 as u32)), v729);
																												(v728, v729, v730, v731, v732, v733, v734) = (v771, v871, v766, v767, v768, v769, v770);
																												continue 'l225;
																											} else {
																												(v737, v738, v739, v740, v741) = (v766, v767, v768, v769, v770);
																												break 'b232;
																											}
																										} else {
																											(v737, v738, v739, v740, v741) = (v730, v731, v732, v733, v734);
																											break 'b232;
																										}
																									} else {
																										(v737, v738, v739, v740, v741) = (v730, v731, v732, v733, v734);
																										break 'b232;
																									}
																								}
																								v742 = bic_r(v702, v650);
																								v743 = any(&v742);
																								if v743 {
																									v875 = bsl_r(v742, add_r(v689, splat(1u32 as u32)), v689);
																									(v688, v689, v690, v691, v692, v693, v694, v695, v696) = (v742, v875, v713, v721, v737, v738, v739, v740, v741);
																									continue 'l217;
																								} else {
																									break 'b224;
																								}
																							}
																						} else {
																							break 'b224;
																						}
																					} else {
																						break 'b224;
																					}
																				}
																				if v652 {
																					sta_u32(v298, v651, v465);
																					v309 = v650;
																					break 'b34;
																				} else {
																					v309 = v650;
																					break 'b34;
																				}
																			}
																		}
																	} else {
																		v309 = v650;
																		break 'b34;
																	}
																} else {
																	v309 = v640;
																	break 'b34;
																}
															} else {
																v309 = v287;
																break 'b34;
															}
														}
													}
												} else {
													v309 = v287;
													break 'b34;
												}
											}
										} else {
											v309 = v287;
											break 'b34;
										}
									}
								} else {
									v309 = v287;
									break 'b34;
								}
							}
							v310 = bic_r(v288, v309);
							v311 = any(&v310);
							if v311 {
								'b49: {
									if v311 {
										(v883, v884, v885) = (0u32, splat(v54 as u32), splat64(0u64 as u64));
										'l48: loop {
											(v891, v892, v893) = (v310, splat(0u32 as u32), splat(0u32 as u32));
											'l52: loop {
												'b67: {
													v894 = any(&v891);
													if v894 {
														v905 = clt_r(v892, v192);
														v906 = and_r(v891, v905);
														v907 = any(&v906);
														if v907 {
															'b83: {
																v910 = (words1(v188)[first(&v906)] as u32);
																v911 = (words1(v190)[first(&v906)] as u32);
																v912 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v906, splat64(v88 as u64), v172, v175, v178, v181, v193, v184, v187, v892, v910, v911);
																v913 = cne_r(v912, splat(4294967295u32 as u32));
																v914 = v913;
																v915 = and_r(v906, v914);
																v916 = any(&v915);
																if v916 {
																	v919 = (words1(v188)[first(&v915)] as u32);
																	v920 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v915, v172, v181, v184, v892, v919);
																	v922 = bsl_r(v915, ceq_r(v920, splat(v883 as u32)), v913);
																	v925 = v922;
																	break 'b83;
																} else {
																	v925 = v913;
																	break 'b83;
																}
															}
															'b107: {
																v926 = v925;
																v927 = and_r(v906, v926);
																v928 = any(&v927);
																if v928 {
																	v930 = (l64(v187)[first(&v927)] as u64);
																	v931 = (words1(v912)[first(&v927)] as u32);
																	v932 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v927, v930, v931);
																	v934 = bsl_r(v927, add_r(v893, splat(v932 as u32)), v893);
																	v937 = v934;
																	break 'b107;
																} else {
																	v937 = v893;
																	break 'b107;
																}
															}
															v938 = bic_r(v906, v309);
															v939 = any(&v938);
															if v939 {
																v942 = bsl_r(v938, add_r(v892, splat(1u32 as u32)), v892);
																(v891, v892, v893) = (v938, v942, v937);
																continue 'l52;
															} else {
																v896 = v937;
																break 'b67;
															}
														} else {
															v896 = v893;
															break 'b67;
														}
													} else {
														v896 = v893;
														break 'b67;
													}
												}
												'b85: {
													v898 = ceq_r(v896, splat(0u32 as u32));
													v899 = and_r(v310, v898);
													v900 = bic_r(v310, v899);
													v901 = bic_r(v900, v309);
													v902 = any(&v901);
													if v902 {
														v949 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v883) as u64)).wrapping_mul(4u64)) as u64)), v901);
														v950 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v901, v88, v949);
														v951 = (words1(v896)[first(&v901)] as u32);
														v952 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v901, v950, v951);
														v954 = ceq_r(v952, splat(4294967295u32 as u32));
														v955 = and_r(v901, v954);
														v956 = bic_r(v901, v954);
														v958 = bsl_r(v956, v952, bsl_r(v955, splat(268435455u32 as u32), v884));
														(v964, v965, v966, v967) = (v901, splat(0u32 as u32), v958, v885);
														'l84: loop {
															v968 = any(&v964);
															if v968 {
																v971 = clt_r(v965, v192);
																v972 = and_r(v964, v971);
																v973 = any(&v972);
																if v973 {
																	'b131: {
																		v976 = (words1(v188)[first(&v972)] as u32);
																		v977 = (words1(v190)[first(&v972)] as u32);
																		v978 = i0ab91415733565b6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v972, splat64(v88 as u64), v172, v175, v178, v181, v193, v184, v187, v965, v976, v977);
																		v979 = ceq_r(v978, splat(4294967295u32 as u32));
																		v980 = v979;
																		v981 = bic_r(v972, v980);
																		v982 = any(&v981);
																		if v982 {
																			v985 = (words1(v188)[first(&v981)] as u32);
																			v986 = i91473ec0b8a8bd86(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v981, v172, v181, v184, v965, v985);
																			v988 = bsl_r(v981, cne_r(v986, splat(v883 as u32)), v979);
																			v991 = v988;
																			break 'b131;
																		} else {
																			v991 = v979;
																			break 'b131;
																		}
																	}
																	'b147: {
																		v992 = v991;
																		v993 = bic_r(v972, v992);
																		v994 = any(&v993);
																		if v994 {
																			v996 = (l64(v187)[first(&v993)] as u64);
																			v997 = (words1(v978)[first(&v993)] as u32);
																			v998 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v993, v996, v997);
																			v1000 = bsl_r(v993, splat(if ((v998 == 0u32)) { u32::MAX } else { 0 }), v991);
																			v1003 = v1000;
																			break 'b147;
																		} else {
																			v1003 = v991;
																			break 'b147;
																		}
																	}
																	'b167: {
																		v1004 = v1003;
																		v1005 = and_r(v972, v1004);
																		v1006 = bic_r(v972, v1005);
																		v1007 = bic_r(v1006, v309);
																		v1008 = any(&v1007);
																		if v1008 {
																			sta_u32(add64(v187, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v978), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1007, v966);
																			v1018 = cne_r(v966, splat(268435455u32 as u32));
																			v1019 = and_r(v1007, v1018);
																			v1020 = any(&v1019);
																			if v1020 {
																				v1028 = (l64(v187)[first(&v1019)] as u64);
																				v1029 = (words1(v978)[first(&v1019)] as u32);
																				v1030 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1019, v1028, v1029);
																				v1032 = bsl_r(v1019, add_r(v966, splat(v1030 as u32)), v966);
																				v1033 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1019, v1028, v1029);
																				v1036 = bsl_w(v1019, add64(v967, splat64(((v1033 as u64)) as u64)), v967);
																				(v1023, v1024) = (v1032, v1036);
																				break 'b167;
																			} else {
																				(v1023, v1024) = (v966, v967);
																				break 'b167;
																			}
																		} else {
																			(v1023, v1024) = (v966, v967);
																			break 'b167;
																		}
																	}
																	v1025 = bic_r(v972, v309);
																	v1026 = any(&v1025);
																	if v1026 {
																		v1040 = bsl_r(v1025, add_r(v965, splat(1u32 as u32)), v965);
																		(v964, v965, v966, v967) = (v1025, v1040, v1023, v1024);
																		continue 'l84;
																	} else {
																		(v961, v962) = (v958, v1024);
																		break 'b85;
																	}
																} else {
																	(v961, v962) = (v958, v967);
																	break 'b85;
																}
															} else {
																(v961, v962) = (v958, v967);
																break 'b85;
															}
														}
													} else {
														(v961, v962) = (v884, v885);
														break 'b85;
													}
												}
												if v311 {
													v1043 = v883.wrapping_add(1u32);
													if v311 {
														if ((v1043 < 8u32)) {
															(v883, v884, v885) = (v1043, v961, v962);
															continue 'l48;
														} else {
															v887 = v962;
															break 'b49;
														}
													} else {
														v887 = v962;
														break 'b49;
													}
												} else {
													v887 = v962;
													break 'b49;
												}
											}
										}
									} else {
										v887 = splat64(0u64 as u64);
										break 'b49;
									}
								}
								if v311 {
									(v1053, v1054, v1055, v1056, v1057) = (v310, splat(0u32 as u32), splat(v54 as u32), splat(v54 as u32), v236);
									'l61: loop {
										'b80: {
											v1058 = any(&v1053);
											if v1058 {
												v1063 = clt_r(v1054, v192);
												v1064 = and_r(v1053, v1063);
												v1065 = any(&v1064);
												if v1065 {
													'b100: {
														v1068 = (l64(v172)[first(&v1064)] as u64);
														v1069 = (l64(v181)[first(&v1064)] as u64);
														v1070 = (l64(v184)[first(&v1064)] as u64);
														v1071 = (words1(v1054)[first(&v1064)] as u32);
														v1072 = (words1(v188)[first(&v1064)] as u32);
														v1073 = (words1(v190)[first(&v1064)] as u32);
														v1074 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1064, v1068, v1069, v1070, v1071, v1072, v1073);
														v1075 = (v1074 == 4294967295u32);
														if v1075 {
															v1083 = splat(if v1075 { u32::MAX } else { 0 });
															break 'b100;
														} else {
															v1079 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1064, v1068, v1069, v1070, v1071, v1072);
															v1081 = bsl_r(v1064, ceq_r(v1079, R([vdupq_n_u32(0); 1])), splat(if v1075 { u32::MAX } else { 0 }));
															v1083 = v1081;
															break 'b100;
														}
													}
													'b125: {
														v1084 = v1083;
														v1085 = and_r(v1064, v1084);
														v1086 = bic_r(v1064, v1085);
														v1087 = bic_r(v1086, v309);
														v1088 = any(&v1087);
														if v1088 {
															v1091 = lda_u32(add64(v184, splat64(324u64 as u64)), v1087);
															v1092 = bsl_r(v1087, v1091, v1055);
															v1097 = bsl_r(v1087, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1092, v1054), splat(3u32 as u32)))), v1056);
															v1099 = add64(v184, cat_w(v1097, R([vdupq_n_u32(0); 1])));
															sta_u32(v1099, v1087, orr_r(splat(1610612736u32 as u32), v1057));
															v1103 = bsl_r(v1087, add_r(v1057, splat(1u32 as u32)), v1057);
															(v1106, v1107, v1108) = (v1092, v1097, v1103);
															break 'b125;
														} else {
															(v1106, v1107, v1108) = (v1055, v1056, v1057);
															break 'b125;
														}
													}
													v1109 = bic_r(v1064, v309);
													v1110 = any(&v1109);
													if v1110 {
														v1113 = bsl_r(v1109, add_r(v1054, splat(1u32 as u32)), v1054);
														(v1053, v1054, v1055, v1056, v1057) = (v1109, v1113, v1106, v1107, v1108);
														continue 'l61;
													} else {
														v1060 = v1108;
														break 'b80;
													}
												} else {
													v1060 = v1057;
													break 'b80;
												}
											} else {
												v1060 = v1057;
												break 'b80;
											}
										}
										if v311 {
											'b115: {
												sta_u32(add64(v292, splat64(320u64 as u64)), v310, v1060);
												if v311 {
													(v1120, v1121, v1122, v1123, v1124) = (0u32, splat(v54 as u32), splat(v54 as u32), splat(v54 as u32), v887);
													'l114: loop {
														(v1130, v1131, v1132) = (v310, splat(0u32 as u32), splat(0u32 as u32));
														'l126: loop {
															'b143: {
																v1133 = any(&v1130);
																if v1133 {
																	v1144 = clt_r(v1131, v192);
																	v1145 = and_r(v1130, v1144);
																	v1146 = any(&v1145);
																	if v1146 {
																		'b158: {
																			v1149 = (l64(v172)[first(&v1145)] as u64);
																			v1150 = (l64(v181)[first(&v1145)] as u64);
																			v1151 = (l64(v184)[first(&v1145)] as u64);
																			v1152 = (words1(v1131)[first(&v1145)] as u32);
																			v1153 = (words1(v188)[first(&v1145)] as u32);
																			v1154 = (words1(v190)[first(&v1145)] as u32);
																			v1155 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v1149, v1150, v1151, v1152, v1153, v1154);
																			v1156 = (v1155 == v1120);
																			if v1156 {
																				v1159 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1145, v1149, v1150, v1151, v1152, v1153);
																				v1161 = bsl_r(v1145, ceq_r(v1159, R([vdupq_n_u32(0); 1])), splat(if v1156 { u32::MAX } else { 0 }));
																				v1164 = v1161;
																				break 'b158;
																			} else {
																				v1164 = splat(if v1156 { u32::MAX } else { 0 });
																				break 'b158;
																			}
																		}
																		v1165 = v1164;
																		v1166 = and_r(v1145, v1165);
																		v1168 = bsl_r(v1166, add_r(v1132, splat(1u32 as u32)), v1132);
																		v1169 = bic_r(v1145, v309);
																		v1170 = any(&v1169);
																		if v1170 {
																			v1173 = bsl_r(v1169, add_r(v1131, splat(1u32 as u32)), v1131);
																			(v1130, v1131, v1132) = (v1169, v1173, v1168);
																			continue 'l126;
																		} else {
																			v1135 = v1168;
																			break 'b143;
																		}
																	} else {
																		v1135 = v1132;
																		break 'b143;
																	}
																} else {
																	v1135 = v1132;
																	break 'b143;
																}
															}
															'b160: {
																v1137 = ceq_r(v1135, splat(0u32 as u32));
																v1138 = and_r(v310, v1137);
																v1139 = bic_r(v310, v1138);
																v1140 = bic_r(v1139, v309);
																v1141 = any(&v1140);
																if v1141 {
																	v1180 = lda_u32(add64(v111, splat64((((5u32.wrapping_add(v1120) as u64)).wrapping_mul(4u64)) as u64)), v1140);
																	v1181 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1140, v88, v1180);
																	v1182 = (words1(v1135)[first(&v1140)] as u32);
																	v1183 = i1efeef4987e0a7c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1140, v1181, v1182);
																	v1185 = ceq_r(v1183, splat(4294967295u32 as u32));
																	v1186 = and_r(v1140, v1185);
																	v1187 = bic_r(v1140, v1185);
																	v1189 = bsl_r(v1187, v1183, bsl_r(v1186, splat(268435455u32 as u32), v1121));
																	(v1197, v1198, v1199, v1200, v1201, v1202) = (v1140, splat(0u32 as u32), v1122, v1123, v1189, v1124);
																	'l159: loop {
																		v1203 = any(&v1197);
																		if v1203 {
																			v1206 = clt_r(v1198, v192);
																			v1207 = and_r(v1197, v1206);
																			v1208 = any(&v1207);
																			if v1208 {
																				'b200: {
																					v1211 = (l64(v172)[first(&v1207)] as u64);
																					v1212 = (l64(v181)[first(&v1207)] as u64);
																					v1213 = (l64(v184)[first(&v1207)] as u64);
																					v1214 = (words1(v1198)[first(&v1207)] as u32);
																					v1215 = (words1(v188)[first(&v1207)] as u32);
																					v1216 = (words1(v190)[first(&v1207)] as u32);
																					v1217 = i53d8c1a4f80a9ee8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1207, v1211, v1212, v1213, v1214, v1215, v1216);
																					v1218 = (v1217 != v1120);
																					if v1218 {
																						v1225 = splat(if v1218 { u32::MAX } else { 0 });
																						break 'b200;
																					} else {
																						v1222 = ia67d85df26110645(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1207, v1211, v1212, v1213, v1214, v1215);
																						v1223 = bsl_r(v1207, v1222, splat(if v1218 { u32::MAX } else { 0 }));
																						v1225 = v1223;
																						break 'b200;
																					}
																				}
																				'b211: {
																					v1226 = v1225;
																					v1227 = and_r(v1207, v1226);
																					v1228 = bic_r(v1207, v1227);
																					v1229 = bic_r(v1228, v309);
																					v1230 = any(&v1229);
																					if v1230 {
																						v1233 = lda_u32(add64(v184, splat64(324u64 as u64)), v1229);
																						v1234 = bsl_r(v1229, v1233, v1199);
																						v1239 = bsl_r(v1229, add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v1234, v1198), splat(3u32 as u32)))), v1200);
																						v1241 = add64(v184, cat_w(v1239, R([vdupq_n_u32(0); 1])));
																						sta_u32(v1241, v1229, orr_r(splat(1610612736u32 as u32), v1201));
																						v1245 = cne_r(v1201, splat(268435455u32 as u32));
																						v1246 = and_r(v1229, v1245);
																						v1248 = bsl_r(v1246, add_r(v1201, splat(1u32 as u32)), v1201);
																						v1250 = bsl_w(v1246, add64(v1202, splat64(1u64 as u64)), v1202);
																						(v1253, v1254, v1255, v1256) = (v1234, v1239, v1248, v1250);
																						break 'b211;
																					} else {
																						(v1253, v1254, v1255, v1256) = (v1199, v1200, v1201, v1202);
																						break 'b211;
																					}
																				}
																				v1257 = bic_r(v1207, v309);
																				v1258 = any(&v1257);
																				if v1258 {
																					v1261 = bsl_r(v1257, add_r(v1198, splat(1u32 as u32)), v1198);
																					(v1197, v1198, v1199, v1200, v1201, v1202) = (v1257, v1261, v1253, v1254, v1255, v1256);
																					continue 'l159;
																				} else {
																					(v1192, v1193, v1194, v1195) = (v1189, v1253, v1254, v1256);
																					break 'b160;
																				}
																			} else {
																				(v1192, v1193, v1194, v1195) = (v1189, v1199, v1200, v1202);
																				break 'b160;
																			}
																		} else {
																			(v1192, v1193, v1194, v1195) = (v1189, v1199, v1200, v1202);
																			break 'b160;
																		}
																	}
																} else {
																	(v1192, v1193, v1194, v1195) = (v1121, v1122, v1123, v1124);
																	break 'b160;
																}
															}
															if v311 {
																v1264 = v1120.wrapping_add(1u32);
																if v311 {
																	if ((v1264 < 8u32)) {
																		(v1120, v1121, v1122, v1123, v1124) = (v1264, v1192, v1193, v1194, v1195);
																		continue 'l114;
																	} else {
																		v1126 = v1195;
																		break 'b115;
																	}
																} else {
																	v1126 = v1195;
																	break 'b115;
																}
															} else {
																v1126 = v1195;
																break 'b115;
															}
														}
													}
												} else {
													v1126 = v887;
													break 'b115;
												}
											}
											if v311 {
												v1272 = add64(v292, splat64(344u64 as u64));
												v1273 = lda_u64(v1272, v310);
												sta_u64(v1272, v310, add64(v1273, v1126));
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
		i4cabda5c97c676b5(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v24, a0, a1, a2, v82, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

