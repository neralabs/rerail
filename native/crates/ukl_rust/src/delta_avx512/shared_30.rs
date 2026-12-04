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
pub(super) unsafe fn i45ef393917cf78e1(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v56: u32;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v67: u32;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v213: R<2>;
	let mut v217: u64;
	let mut v83: bool;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v233: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v91: R<1>;
	let mut v103: bool;
	let mut v247: bool;
	let mut v98: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v120: R<1>;
	let mut v105: R<1>;
	let mut v109: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v255: R<1>;
	let mut v267: bool;
	let mut v127: R<1>;
	let mut v134: bool;
	let mut v262: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v275: R<1>;
	let mut v287: bool;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v150: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v282: R<1>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v309: bool;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v312: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v297: R<1>;
	let mut v301: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v165: bool;
	let mut v319: R<1>;
	let mut v324: bool;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v195: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v353: R<1>;
	let mut v354: R<1>;
	let mut v184: R<1>;
	let mut v167: R<1>;
	let mut v171: R<1>;
	let mut v334: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v342: R<1>;
	let mut v345: R<1>;
	let mut v346: bool;
	let mut v355: bool;
	let mut v191: R<1>;
	let mut v350: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: bool;
	let mut v375: R<1>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v357: R<1>;
	let mut v365: R<1>;
	let mut v386: R<1>;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v28 = (l64(a0)[first(&v3)] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = add64(a0, splat64(184u64 as u64));
				v35 = lda_u64(v34, v3);
				v37 = lda_u32(add64(v35, splat64(0u64 as u64)), v3);
				v39 = cgt_r(v37, splat(1u32 as u32));
				v40 = bic_r(v3, v39);
				v41 = bsl_r(v40, splat(1u32 as u32), v37);
				v42 = lda_u64(v34, v3);
				v44 = lda_u32(add64(v42, splat64(12u64 as u64)), v3);
				v46 = ceq_r(v44, splat(2u32 as u32));
				v47 = and_r(v3, v46);
				v48 = any(&v47);
				if v48 {
					'b9: {
						v56 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
						if ((v56 > 1u32)) {
							v67 = v56;
							break 'b9;
						} else {
							v67 = 1u32;
							break 'b9;
						}
					}
					v68 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, 16u32, 4u32);
					v69 = mul_r(splat(24u32 as u32), v41);
					v70 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v47, a3, 1u32, v69, 4u32);
					v71 = ceq_r(v68, splat(4294967295u32 as u32));
					v74 = orr_r(v71, ceq_r(v70, splat(4294967295u32 as u32)));
					v75 = and_r(v47, v74);
					v76 = bic_r(v47, v75);
					v77 = any(&v76);
					if v77 {
						(v81, v82) = (v76, splat(0u32 as u32));
						'l16: loop {
							'b24: {
								v83 = any(&v81);
								if v83 {
									v86 = clt_r(v82, splat(16u32 as u32));
									v87 = and_r(v81, v86);
									v88 = any(&v87);
									if v88 {
										v91 = add_r(v68, v82);
										{ let i = words1(v91); stj_u32(v87, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v88 {
											v98 = bsl_r(v87, add_r(v82, splat(4u32 as u32)), v82);
											(v81, v82) = (v87, v98);
											continue 'l16;
										} else {
											(v101, v102) = (v76, splat(0u32 as u32));
											break 'b24;
										}
									} else {
										(v101, v102) = (v76, splat(0u32 as u32));
										break 'b24;
									}
								} else {
									(v101, v102) = (v76, splat(0u32 as u32));
									break 'b24;
								}
							}
							'l24: loop {
								'b34: {
									v103 = any(&v101);
									if v103 {
										v115 = clt_r(v102, v69);
										v116 = and_r(v101, v115);
										v117 = any(&v116);
										if v117 {
											v120 = add_r(v70, v102);
											{ let i = words1(v120); stj_u32(v116, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v117 {
												v127 = bsl_r(v116, add_r(v102, splat(4u32 as u32)), v102);
												(v101, v102) = (v116, v127);
												continue 'l24;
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
								v105 = add_r(v68, splat(0u32 as u32));
								{ let i = words1(v105); stj_u32(v76, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v109 = add_r(v68, splat(4u32 as u32));
								{ let i = words1(v109); stj_u32(v76, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v130, v131, v132, v133) = (v76, splat(0u32 as u32), splat(4294967295u32 as u32), v75);
								'l40: loop {
									'b52: {
										v134 = any(&v130);
										if v134 {
											v142 = clt_r(v131, v37);
											v143 = and_r(v130, v142);
											v144 = any(&v143);
											if v144 {
												'b65: {
													v148 = add_r(v70, mul_r(v131, splat(24u32 as u32)));
													v149 = 64u32.wrapping_mul(v67);
													v150 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v143, a3, 1u32, v149, 8u32);
													v152 = ceq_r(v150, splat(4294967295u32 as u32));
													v153 = and_r(v143, v152);
													v154 = bsl_r(v153, splat(4294967295u32 as u32), v132);
													v155 = orr_r(v133, v153);
													v156 = bic_r(v143, v155);
													v157 = any(&v156);
													if v157 {
														(v163, v164) = (v156, splat(0u32 as u32));
														'l64: loop {
															'b77: {
																v165 = any(&v163);
																if v165 {
																	v179 = clt_r(v164, splat(v149 as u32));
																	v180 = and_r(v163, v179);
																	v181 = any(&v180);
																	if v181 {
																		v184 = add_r(v150, v164);
																		{ let i = words1(v184); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		if v181 {
																			v191 = bsl_r(v180, add_r(v164, splat(4u32 as u32)), v164);
																			(v163, v164) = (v180, v191);
																			continue 'l64;
																		} else {
																			break 'b77;
																		}
																	} else {
																		break 'b77;
																	}
																} else {
																	break 'b77;
																}
															}
															v167 = add_r(v148, splat(0u32 as u32));
															{ let i = words1(v167); stj_u32(v156, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v171 = add_r(v148, splat(8u32 as u32));
															{ let i = words1(v171); stj_u32(v156, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v156, a1, add_r(v148, splat(16u32 as u32)), v150, v56, 8u32);
															break 'b65;
														}
													} else {
														break 'b65;
													}
												}
												if v157 {
													v195 = bsl_r(v156, add_r(v131, splat(1u32 as u32)), v131);
													(v130, v131, v132, v133) = (v156, v195, v154, v155);
													continue 'l40;
												} else {
													(v136, v137) = (v155, v154);
													break 'b52;
												}
											} else {
												(v136, v137) = (v133, v132);
												break 'b52;
											}
										} else {
											(v136, v137) = (v133, v132);
											break 'b52;
										}
									}
									v138 = bic_r(v76, v136);
									v139 = any(&v138);
									if v139 {
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v138, a1, add_r(v68, splat(8u32 as u32)), v70, v37, 4u32);
										v200 = bsl_r(v138, v68, v137);
										v201 = orr_r(v136, v138);
										(v60, v61) = (v201, v200);
										break 'b8;
									} else {
										(v60, v61) = (v136, v137);
										break 'b8;
									}
								}
							}
						}
					} else {
						(v60, v61) = (v75, splat(4294967295u32 as u32));
						break 'b8;
					}
				} else {
					(v60, v61) = (v8, splat(v11 as u32));
					break 'b8;
				}
			}
			v62 = bic_r(v3, v60);
			v63 = any(&v62);
			if v63 {
				'b17: {
					v204 = fla(cx.fp as u64 + 8192, 216);
					v205 = (l64(a0)[first(&v62)] as u64);
					v207 = eq64(a0, splat64(v205 as u64));
					v208 = bic_r(v62, v207);
					v209 = any(&v208);
					if v209 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a0);
						v213 = fla(cx.fp as u64 + 32768, 216);
						cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 32768), &v62, 216);
						break 'b17;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, v205);
						v217 = (cx.fp as u64 + 32768);
						cpy(at((cx.fp as u64 + 8192), iota(0), 216), [(v217 as u64); 16], &v62, 216);
						break 'b17;
					}
				}
				v221 = ld_u32(((cx.fp as u64 + 8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
				v223 = cgt_r(v221, splat(1u32 as u32));
				v224 = bic_r(v62, v223);
				v225 = bsl_r(v224, splat(1u32 as u32), v221);
				v226 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, 112u32, 8u32);
				v227 = mul_r(splat(136u32 as u32), v41);
				v228 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v227, 8u32);
				v229 = mul_r(splat(200u32 as u32), v225);
				v230 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v62, a3, 1u32, v229, 8u32);
				v231 = ceq_r(v226, splat(4294967295u32 as u32));
				v233 = orr_r(v231, ceq_r(v228, splat(4294967295u32 as u32)));
				v236 = orr_r(v233, ceq_r(v230, splat(4294967295u32 as u32)));
				v237 = and_r(v62, v236);
				v238 = bsl_r(v237, splat(4294967295u32 as u32), v61);
				v239 = orr_r(v60, v237);
				v240 = bic_r(v62, v239);
				v241 = any(&v240);
				if v241 {
					(v245, v246) = (v240, splat(0u32 as u32));
					'l25: loop {
						'b37: {
							v247 = any(&v245);
							if v247 {
								v250 = clt_r(v246, splat(112u32 as u32));
								v251 = and_r(v245, v250);
								v252 = any(&v251);
								if v252 {
									v255 = add_r(v226, v246);
									{ let i = words1(v255); stj_u32(v251, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v252 {
										v262 = bsl_r(v251, add_r(v246, splat(4u32 as u32)), v246);
										(v245, v246) = (v251, v262);
										continue 'l25;
									} else {
										(v265, v266) = (v240, splat(0u32 as u32));
										break 'b37;
									}
								} else {
									(v265, v266) = (v240, splat(0u32 as u32));
									break 'b37;
								}
							} else {
								(v265, v266) = (v240, splat(0u32 as u32));
								break 'b37;
							}
						}
						'l37: loop {
							'b49: {
								v267 = any(&v265);
								if v267 {
									v270 = clt_r(v266, v227);
									v271 = and_r(v265, v270);
									v272 = any(&v271);
									if v272 {
										v275 = add_r(v228, v266);
										{ let i = words1(v275); stj_u32(v271, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v272 {
											v282 = bsl_r(v271, add_r(v266, splat(4u32 as u32)), v266);
											(v265, v266) = (v271, v282);
											continue 'l37;
										} else {
											(v285, v286) = (v240, splat(0u32 as u32));
											break 'b49;
										}
									} else {
										(v285, v286) = (v240, splat(0u32 as u32));
										break 'b49;
									}
								} else {
									(v285, v286) = (v240, splat(0u32 as u32));
									break 'b49;
								}
							}
							'l49: loop {
								'b63: {
									v287 = any(&v285);
									if v287 {
										v307 = clt_r(v286, v229);
										v308 = and_r(v285, v307);
										v309 = any(&v308);
										if v309 {
											v312 = add_r(v230, v286);
											{ let i = words1(v312); stj_u32(v308, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v309 {
												v319 = bsl_r(v308, add_r(v286, splat(4u32 as u32)), v286);
												(v285, v286) = (v308, v319);
												continue 'l49;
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
								v290 = clt_r(v37, splat(8u32 as u32));
								v291 = bic_r(v240, v290);
								v292 = bsl_r(v291, splat(8u32 as u32), v37);
								v293 = add_r(v226, splat(0u32 as u32));
								{ let i = words1(v293); stj_u32(v240, v37, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v297 = add_r(v226, splat(4u32 as u32));
								{ let i = words1(v297); stj_u32(v240, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v301 = add_r(v226, splat(8u32 as u32));
								{ let i = words1(v301); stj_u32(v240, v292, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								(v322, v323) = (v240, splat(0u32 as u32));
								'l68: loop {
									'b80: {
										v324 = any(&v322);
										if v324 {
											v327 = clt_r(v323, v292);
											v328 = and_r(v322, v327);
											v329 = any(&v328);
											if v329 {
												v334 = add64(add64(splat64(a1 as u64), cat_w(v226, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
												v337 = add64(v334, cat_w(mul_r(splat(2u32 as u32), v323), R([vdupq_n_u32(0); 1])));
												v338 = lda_u64(v34, v328);
												v342 = lda_u8(add64(v338, cat_w(add_r(splat(48u32 as u32), v323), R([vdupq_n_u32(0); 1]))), v328);
												sta_u16(v337, v328, v342);
												v345 = bic_r(v328, v239);
												v346 = any(&v345);
												if v346 {
													v350 = bsl_r(v345, add_r(v323, splat(1u32 as u32)), v323);
													(v322, v323) = (v345, v350);
													continue 'l68;
												} else {
													(v353, v354) = (v240, splat(0u32 as u32));
													break 'b80;
												}
											} else {
												(v353, v354) = (v240, splat(0u32 as u32));
												break 'b80;
											}
										} else {
											(v353, v354) = (v240, splat(0u32 as u32));
											break 'b80;
										}
									}
									'l80: loop {
										'b89: {
											v355 = any(&v353);
											if v355 {
												v368 = clt_r(v354, v221);
												v369 = and_r(v353, v368);
												v370 = any(&v369);
												if v370 {
													v375 = add_r(add_r(v230, mul_r(v354, splat(200u32 as u32))), splat(0u32 as u32));
													v377 = add64(splat64(a1 as u64), cat_w(v375, R([vdupq_n_u32(0); 1])));
													v378 = lda_u64(v34, v369);
													v379 = i88cb842b4a7a3b0a(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v369, v378, v354);
													{ let i = words1(v375); stj_u32(v369, v379, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v381 = bic_r(v369, v239);
													v382 = any(&v381);
													if v382 {
														v386 = bsl_r(v381, add_r(v354, splat(1u32 as u32)), v354);
														(v353, v354) = (v381, v386);
														continue 'l80;
													} else {
														break 'b89;
													}
												} else {
													break 'b89;
												}
											} else {
												break 'b89;
											}
										}
										v357 = add_r(v226, splat(12u32 as u32));
										{ let i = words1(v357); stj_u32(v240, v221, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(32u32 as u32)), v228, v37, 8u32);
										ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v240, a1, add_r(v226, splat(40u32 as u32)), v230, v221, 8u32);
										v365 = bsl_r(v240, v226, v238);
										v52 = v365;
										break 'b5;
									}
								}
							}
						}
					}
				} else {
					v52 = v238;
					break 'b5;
				}
			} else {
				v52 = v61;
				break 'b5;
			}
		} else {
			v50 = ied891a6e5cb89577(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v28, a1, a2, a3);
			v52 = v50;
			break 'b5;
		}
	}
	return v52;
}

/// `wave_join_write`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i460f65bd0428592f(cx: Cx) {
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
	icb34d56f2ff8438a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `enc_pick`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i463b081a21586ce7(cx: Cx, k: R<1>, a0: R<2>) {
	let mut v4: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<1>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<2>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	v4 = k;
	v13 = fla(cx.fp as u64 + 0, 248);
	cpy(at((cx.fp as u64 + 0), iota(0), 248), l64(a0), &v4, 248);
	v15 = fla(cx.fp as u64 + 88, 248);
	v16 = cne_r(ld_u8(((cx.fp as u64 + 88)) as *const u8, iota(0), 248), R([vdupq_n_u32(0); 1]));
	v17 = v16;
	v18 = and_r(v4, v17);
	v19 = add64(v13, splat64(96u64 as u64));
	v20 = fla(cx.fp as u64 + 12800, 64);
	cpy(at((cx.fp as u64 + 12800), iota(0), 64), at((cx.fp as u64 + 0).wrapping_add(96u64), iota(0), 248), &v18, 64);
	v22 = bic_r(v4, v18);
	v23 = any(&v22);
	if v23 {
		'b5: {
			v25 = fla(cx.fp as u64 + 7936, 64);
			v26 = fla(cx.fp as u64 + 84, 248);
			v27 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
			v28 = ld_u64(((cx.fp as u64 + 0)) as *const u8, iota(0), 248);
			v29 = fla(cx.fp as u64 + 15360, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15360)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v31 = fla(cx.fp as u64 + 15364, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15364)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v33 = fla(cx.fp as u64 + 15368, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15368)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v35 = fla(cx.fp as u64 + 15372, 64);
			{ let i = words1(iota(0)); stj_u32(v22, splat(0u32 as u32), |j| (((cx.fp as u64 + 15372)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v37 = fla(cx.fp as u64 + 15376, 64);
			{ let i = words1(iota(0)); stj_u32(v22, v27, |j| (((cx.fp as u64 + 15376)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v39 = fla(cx.fp as u64 + 15384, 64);
			{ let i = words1(iota(0)); stj_u64(v22, v28, |j| (((cx.fp as u64 + 15384)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v41 = fla(cx.fp as u64 + 15392, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15392)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v43 = fla(cx.fp as u64 + 15400, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 15400)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v45 = fla(cx.fp as u64 + 15408, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(1u64 as u64), |j| (((cx.fp as u64 + 15408)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v47 = fla(cx.fp as u64 + 15416, 64);
			{ let i = words1(iota(0)); stj_u64(v22, splat64(0u64 as u64), |j| (((cx.fp as u64 + 15416)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
			v49 = fla(cx.fp as u64 + 17408, 64);
			cpyb((cx.fp as u64 + 17408), (cx.fp as u64 + 15360), &v22, 64);
			v51 = fla(cx.fp as u64 + 9984, 64);
			cpyb((cx.fp as u64 + 9984), (cx.fp as u64 + 17408), &v22, 64);
			cpyb((cx.fp as u64 + 7936), (cx.fp as u64 + 9984), &v22, 64);
			v54 = fla(cx.fp as u64 + 200, 248);
			v55 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
			v56 = fla(cx.fp as u64 + 208, 248);
			v57 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
			v58 = add64(v55, v57);
			v59 = fla(cx.fp as u64 + 216, 248);
			v60 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
			v61 = fla(cx.fp as u64 + 224, 248);
			v62 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
			v63 = add64(v60, v62);
			v64 = fla(cx.fp as u64 + 192, 248);
			v65 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
			v67 = lt64(v58, v65);
			v68 = bic_r(v22, v67);
			v69 = bsl_w(v68, v65, v58);
			v70 = fla(cx.fp as u64 + 232, 248);
			v71 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v73 = lt64(v71, v69);
			v74 = and_r(v22, v73);
			v75 = bic_r(v22, v73);
			v76 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
			v77 = bsl_w(v75, v69, v76);
			v78 = fla(cx.fp as u64 + 240, 248);
			v79 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v80 = eq64(v79, v63);
			v81 = v80;
			v82 = and_r(v22, v81);
			v83 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
			v86 = and_r(v80, lt64(v83, v77));
			v87 = and_r(v22, v86);
			v88 = any(&v87);
			if v88 {
				{ let i = words1(iota(0)); stj_u32(v87, splat(4u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v92 = fla(cx.fp as u64 + 7940, 64);
				v93 = fla(cx.fp as u64 + 168, 248);
				v94 = ld_u32(((cx.fp as u64 + 168)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v94, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v96 = fla(cx.fp as u64 + 7944, 64);
				v97 = fla(cx.fp as u64 + 172, 248);
				v98 = ld_u32(((cx.fp as u64 + 172)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, v98, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v100 = fla(cx.fp as u64 + 7948, 64);
				v101 = ld_u32(((cx.fp as u64 + 84)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u32(v87, R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v101, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))), |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v106 = fla(cx.fp as u64 + 7984, 64);
				v107 = ld_u64(((cx.fp as u64 + 216)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v107, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				v109 = fla(cx.fp as u64 + 7992, 64);
				v110 = ld_u64(((cx.fp as u64 + 224)) as *const u8, iota(0), 248);
				{ let i = words1(iota(0)); stj_u64(v87, v110, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
				cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v87, 64);
				v113 = orr_r(v18, v87);
				v116 = v113;
				break 'b5;
			} else {
				v116 = v18;
				break 'b5;
			}
		}
		v117 = bic_r(v22, v116);
		v118 = any(&v117);
		if v118 {
			'b10: {
				v120 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
				v122 = eq64(v120, v58);
				v123 = and_r(v117, v122);
				v124 = any(&v123);
				if v124 {
					{ let i = words1(iota(0)); stj_u32(v123, splat(2u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v128 = fla(cx.fp as u64 + 7940, 64);
					v129 = fla(cx.fp as u64 + 160, 248);
					v130 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v130, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v132 = fla(cx.fp as u64 + 7944, 64);
					v133 = fla(cx.fp as u64 + 164, 248);
					v134 = ld_u32(((cx.fp as u64 + 164)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v134, |j| (((cx.fp as u64 + 7944)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v136 = fla(cx.fp as u64 + 7948, 64);
					v137 = fla(cx.fp as u64 + 80, 248);
					v138 = ld_u32(((cx.fp as u64 + 80)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v123, v138, |j| (((cx.fp as u64 + 7948)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v140 = fla(cx.fp as u64 + 7984, 64);
					v141 = ld_u64(((cx.fp as u64 + 200)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v141, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v143 = fla(cx.fp as u64 + 7992, 64);
					v144 = ld_u64(((cx.fp as u64 + 208)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v123, v144, |j| (((cx.fp as u64 + 7992)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v123, 64);
					v147 = orr_r(v116, v123);
					v150 = v147;
					break 'b10;
				} else {
					v150 = v116;
					break 'b10;
				}
			}
			v151 = bic_r(v117, v150);
			v152 = any(&v151);
			if v152 {
				'b15: {
					v154 = ld_u64(((cx.fp as u64 + 240)) as *const u8, iota(0), 248);
					v155 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v156 = eq64(v154, v155);
					v157 = v156;
					v158 = and_r(v151, v157);
					v159 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
					v160 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					v163 = and_r(v156, lt64(v159, v160));
					v164 = and_r(v151, v163);
					v165 = any(&v164);
					if v165 {
						{ let i = words1(iota(0)); stj_u32(v164, splat(3u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v169 = fla(cx.fp as u64 + 7940, 64);
						v170 = fla(cx.fp as u64 + 176, 248);
						v171 = ld_u32(((cx.fp as u64 + 176)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u32(v164, v171, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v173 = fla(cx.fp as u64 + 7960, 64);
						v174 = fla(cx.fp as u64 + 24, 248);
						v175 = ld_u64(((cx.fp as u64 + 24)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v175, |j| (((cx.fp as u64 + 7960)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v177 = fla(cx.fp as u64 + 7968, 64);
						v178 = fla(cx.fp as u64 + 32, 248);
						v179 = ld_u64(((cx.fp as u64 + 32)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v179, |j| (((cx.fp as u64 + 7968)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v181 = fla(cx.fp as u64 + 7976, 64);
						v182 = fla(cx.fp as u64 + 184, 248);
						v183 = ld_u64(((cx.fp as u64 + 184)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v183, |j| (((cx.fp as u64 + 7976)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						v185 = fla(cx.fp as u64 + 7984, 64);
						v186 = ld_u64(((cx.fp as u64 + 232)) as *const u8, iota(0), 248);
						{ let i = words1(iota(0)); stj_u64(v164, v186, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
						cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v164, 64);
						v189 = orr_r(v150, v164);
						v192 = v189;
						break 'b15;
					} else {
						v192 = v150;
						break 'b15;
					}
				}
				v193 = bic_r(v151, v192);
				v194 = any(&v193);
				if v194 {
					{ let i = words1(iota(0)); stj_u32(v193, splat(1u32 as u32), |j| (((cx.fp as u64 + 7936)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v197 = fla(cx.fp as u64 + 7940, 64);
					v198 = fla(cx.fp as u64 + 160, 248);
					v199 = ld_u32(((cx.fp as u64 + 160)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u32(v193, v199, |j| (((cx.fp as u64 + 7940)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					v201 = fla(cx.fp as u64 + 7984, 64);
					v202 = ld_u64(((cx.fp as u64 + 192)) as *const u8, iota(0), 248);
					{ let i = words1(iota(0)); stj_u64(v193, v202, |j| (((cx.fp as u64 + 7984)).wrapping_add(i[j] as u64 * 64)) as *mut u8); }
					cpyb((cx.fp as u64 + 12800), (cx.fp as u64 + 7936), &v193, 64);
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

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i463bfd845d9171a1(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0)] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i8b3f3e5d3900307e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = i07f416408c91605b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `clif_f17_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4641c428c5330e24(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v8: u32;
	let mut v9: u32;
	let mut v14: u32;
	let mut v19: u32;
	let mut v24: u32;
	'b3: {
		v0 = k;
		v8 = ibed50bf0937eae4e(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
		v9 = i401155f39223f47f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
		if ((v9 < v8)) {
			v14 = v8;
			break 'b3;
		} else {
			v14 = v9;
			break 'b3;
		}
	}
	'b6: {
		v19 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 < v19)) {
			v24 = v14;
			break 'b6;
		} else {
			v24 = v19;
			break 'b6;
		}
	}
	return v24;
}

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4652a81758a3aed5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v145: R<1>;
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
								v145 = i6d96d8e4cddf4195(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v113, v52, v141, a2.wrapping_add(((v80.wrapping_mul(v51) as u64))), a3, v89, v90);
								v146 = bsl_r(v113, v145, v82);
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

/// `state_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4665521fe26b4ccc(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	v0 = k;
	v5 = id97f86defd9661b1(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, splat(a1 as u32), a2);
	v6 = fla(cx.fp as u64 + 6400, 80);
	i80e8115fc8e900cd(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v5);
	v8 = fla(cx.fp as u64 + 18432, 80);
	cpyb((cx.fp as u64 + 6400), (cx.fp as u64 + 18432), &v0, 80);
	v10 = i06be970aa5c4b566(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v6, a2, splat(a3 as u32));
	return v10;
}

/// `consolidate_xpasses_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i468447b01edd1d2b(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v7: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v39: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<2>;
	let mut v54: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v65: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v96: R<1>;
	let mut v98: R<2>;
	let mut v99: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<2>;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v131: u64;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	'b5: {
		v7 = k;
		v19 = (l64(a0)[first(&v7)] as u64);
		v21 = eq64(a0, splat64(v19 as u64));
		v22 = bic_r(v7, v21);
		v23 = (l64(a3)[first(&v7)] as u64);
		v25 = eq64(a3, splat64(v23 as u64));
		v26 = bic_r(v7, v25);
		v27 = orr_r(v22, v26);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = fla(cx.fp as u64 + 7424, 208);
				v31 = fla(cx.fp as u64 + 14080, 208);
				v32 = any(&v22);
				if v32 {
					i5f854234a383bb7b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, a1, a2, true);
					v39 = fla(cx.fp as u64 + 59392, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 59392), &v7, 208);
					break 'b6;
				} else {
					i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v19, a1, a2, true);
					v43 = fla(cx.fp as u64 + 59392, 208);
					cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 59392), &v7, 208);
					break 'b6;
				}
			}
			'b9: {
				cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v7, 208);
				v47 = fla(cx.fp as u64 + 20736, 64);
				v48 = a1.wrapping_add(4u64);
				v49 = (((v48 as u64)) as *const u32).read_unaligned();
				v50 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v49 as u32));
				v51 = fla(cx.fp as u64 + 7628, 208);
				v52 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
				v53 = fla(cx.fp as u64 + 22784, 64);
				v54 = (l64(v50)[first(&v7)] as u64);
				v56 = eq64(v50, splat64(v54 as u64));
				v57 = bic_r(v7, v56);
				v58 = any(&v57);
				if v58 {
					i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v50, v52);
					v61 = fla(cx.fp as u64 + 43008, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 43008), &v7, 64);
					break 'b9;
				} else {
					i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, v54, v52);
					v65 = fla(cx.fp as u64 + 43008, 64);
					cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 43008), &v7, 64);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v7, 64);
			v69 = (((v48 as u64)) as *const u32).read_unaligned();
			v70 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v7, a0, splat(v69 as u32));
			v71 = fla(cx.fp as u64 + 39936, 64);
			cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 20736), &v7, 64);
			v73 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
			v75 = lda_u32(add64(v73, splat64(8u64 as u64)), v7);
			v77 = cne_r(v75, splat(0u32 as u32));
			v78 = and_r(v7, v77);
			v79 = bic_r(v7, v78);
			v80 = any(&v79);
			if v80 {
				'b14: {
					v82 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 20736), &v79, 64);
					v84 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v86 = lda_u32(add64(v84, splat64(0u64 as u64)), v79);
					v87 = add64(v82, splat64(24u64 as u64));
					v88 = lda_u32(v87, v79);
					v90 = cge_r(v88, v86);
					v91 = and_r(v79, v90);
					v92 = bic_r(v79, v91);
					v93 = any(&v92);
					if v93 {
						v96 = mul_r(splat(16u32 as u32), v88);
						sta_u32(v87, v92, v96);
						v98 = add64(v82, splat64(28u64 as u64));
						v99 = lda_u32(v98, v92);
						sta_u32(v98, v92, eor_r(v99, splat(1u32 as u32)));
						v103 = bsl_r(v92, clt_r(v96, v86), splat(if false { u32::MAX } else { 0 }));
						v106 = v103;
						break 'b14;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b14;
					}
				}
				'b17: {
					v107 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
					v108 = fla(cx.fp as u64 + 25600, 216);
					v109 = (l64(v30)[first(&v79)] as u64);
					v111 = eq64(v30, splat64(v109 as u64));
					v112 = bic_r(v79, v111);
					v113 = any(&v112);
					if v113 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v116 = fla(cx.fp as u64 + 55296, 216);
						cpyb((cx.fp as u64 + 25600), (cx.fp as u64 + 55296), &v79, 216);
						break 'b17;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v120 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 25600), iota(0), 216), [(v120 as u64); 16], &v79, 216);
						break 'b17;
					}
				}
				'b20: {
					v123 = ld_u32(((cx.fp as u64 + 25600)) as *const u8, iota(0), 216);
					v124 = fla(cx.fp as u64 + 32512, 216);
					if v113 {
						i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v30);
						v127 = fla(cx.fp as u64 + 55296, 216);
						cpyb((cx.fp as u64 + 32512), (cx.fp as u64 + 55296), &v79, 216);
						break 'b20;
					} else {
						ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v79, v109);
						v131 = (cx.fp as u64 + 55296);
						cpy(at((cx.fp as u64 + 32512), iota(0), 216), [(v131 as u64); 16], &v79, 216);
						break 'b20;
					}
				}
				'b23: {
					v135 = ld_u32(((cx.fp as u64 + 32512).wrapping_add(8u64)) as *const u8, iota(0), 216);
					v136 = add_r(v123, v135);
					cpyb((cx.fp as u64 + 39936), (cx.fp as u64 + 20736), &v79, 64);
					v138 = ld_u64(((cx.fp as u64 + 39936)) as *const u8, iota(0), 64);
					v140 = lda_u32(add64(v138, splat64(4u64 as u64)), v79);
					v141 = mul_r(v136, v140);
					v142 = add64(v107, splat64(32u64 as u64));
					v143 = lda_u32(v142, v79);
					v145 = cge_r(v143, v141);
					v146 = and_r(v79, v145);
					v147 = bic_r(v79, v146);
					v148 = any(&v147);
					if v148 {
						v150 = mul_r(splat(16u32 as u32), v143);
						sta_u32(v142, v147, v150);
						v152 = add64(v107, splat64(36u64 as u64));
						v153 = lda_u32(v152, v147);
						sta_u32(v152, v147, eor_r(v153, splat(1u32 as u32)));
						v157 = bsl_r(v147, clt_r(v150, v141), splat(if false { u32::MAX } else { 0 }));
						v160 = v157;
						break 'b23;
					} else {
						v160 = splat(if false { u32::MAX } else { 0 });
						break 'b23;
					}
				}
				v162 = bsl_r(v79, orr_r(v106, v160), splat(if false { u32::MAX } else { 0 }));
				v36 = v162;
				break 'b5;
			} else {
				v36 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v34 = ifcbfcab9b277939e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v7, v19, a1, a2, v23, a4, a5);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `enc_region`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4692f053c9659bd6(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46aeb72e7ca89a8d(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v5: R<1>;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: u64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	'b5: {
		v5 = k;
		v15 = (l64(a0)[first(&v5)] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v5, v17);
		v19 = (l64(a3)[first(&v5)] as u64);
		v21 = eq64(a3, splat64(v19 as u64));
		v22 = bic_r(v5, v21);
		v23 = orr_r(v18, v22);
		v24 = any(&v23);
		if v24 {
			v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v28 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v27 as u32));
			v29 = (((a2 as u64)) as *const u64).read_unaligned();
			v31 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v5, a0, splat(((v29 as u32)) as u32));
			v33 = (((a1.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v34 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, splat(v33 as u32));
			v36 = lda_u64(add64(v31, splat64(328u64 as u64)), v5);
			v37 = lo::<1, 2>(v36);
			v39 = lda_u64(add64(v28, splat64(320u64 as u64)), v5);
			v41 = ne64(v39, splat64(18446744073709551615u64 as u64));
			v42 = bic_r(v5, v41);
			v43 = any(&v42);
			if v43 {
				v53 = lda_u32(add64(v28, cat_w(add_r(splat(400u32 as u32), mul_r(splat(4u32 as u32), v37)), R([vdupq_n_u32(0); 1]))), v42);
				v54 = bsl_r(v42, v53, splat(0u32 as u32));
				v47 = v54;
				break 'b5;
			} else {
				v47 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v45 = id7fb8f96af5ebd32(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v15, a1, a2, v19, a4, a5);
			v47 = splat(v45 as u32);
			break 'b5;
		}
	}
	return v47;
}

/// `delta_instance`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i46b0026be3ff77b2(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v23: u64;
	let mut v28: u64;
	let mut v32: u32;
	let mut v40: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v52: u32;
	'b3: {
		v4 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v23 = a0.wrapping_add((((v15.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
		v28 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
		v32 = (((v28.wrapping_add((((v15 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((a2 >= v32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v37 = (((v28.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((v37 <= a2)) {
				v42 = 0u32;
				'l6: loop {
					v43 = v42.wrapping_add(1u32);
					v44 = any(&v4);
					if v44 {
						v52 = (((v28.wrapping_add((((v43.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						if ((v52 <= a2)) {
							v42 = v43;
							continue 'l6;
						} else {
							v40 = v43;
							break 'b3;
						}
					} else {
						v40 = v43;
						break 'b3;
					}
				}
			} else {
				v40 = 0u32;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `semi_change_clear_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i473fe6a3122d95f8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v38: u32;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v84: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v129: R<2>;
	let mut v130: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v161: R<2>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v173: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: bool;
	let mut v183: R<1>;
	let mut v184: R<2>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v201: R<2>;
	let mut v202: R<1>;
	let mut v203: R<2>;
	let mut v204: R<1>;
	let mut v205: R<2>;
	let mut v207: R<1>;
	v8 = k;
	v38 = 0u32;
	v49 = (l64(a3)[first(&v8)] as u64);
	v51 = eq64(a3, splat64(v49 as u64));
	v52 = bic_r(v8, v51);
	v53 = any(&v52);
	if v53 {
		v55 = (cx.fp as u64 + 7936);
		v56 = (cx.fp as u64 + 13568);
		if3f64f8c70ba2bbf(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
		v58 = (cx.fp as u64 + 37376);
		{ let f = [(v58 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v56 as u64) as *mut u8, 176); }
		{ let f = [(v56 as u64); 16]; core::ptr::copy(f[first(&v8)] as *const u8, (v55 as u64) as *mut u8, 176); }
		v61 = ic4a8739055b97d25(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
		v63 = ceq_r(v61, splat(4294967295u32 as u32));
		v64 = and_r(v8, v63);
		v65 = bic_r(v8, v64);
		v66 = any(&v65);
		if v66 {
			'b7: {
				v70 = (words1(v61)[first(&v65)] as u32);
				v71 = i177012b419e87010(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v65, a5, a3, v70);
				v73 = lda_u32(add64(a3, splat64(12u64 as u64)), v65);
				v78 = bsl_w(v65, add64(splat64(a1 as u64), mul64(cat_w(mul_r(v61, v73), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), splat64(a1 as u64));
				v80 = lda_u32(add64(a3, splat64(16u64 as u64)), v65);
				v84 = bsl_w(v65, add64(splat64(a2 as u64), cat_w(mul_r(v61, v80), R([vdupq_n_u32(0); 1]))), splat64(a2 as u64));
				v90 = mul64(cat_w(mul_r(v61, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v92 = bsl_w(v65, add64(splat64(a4 as u64), v90), splat64(a4 as u64));
				v94 = bsl_w(v65, add64(splat64(a5 as u64), v90), splat64(a5 as u64));
				v97 = add_r(mul_r(sub_r(splat(a27 as u32), v71), splat(16u32 as u32)), a28);
				v98 = lda_u32(a3, v65);
				v103 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v65);
				v104 = cge_r(v97, v103);
				v105 = v104;
				v106 = bic_r(v65, v105);
				v107 = any(&v106);
				if v107 {
					v111 = lda_u32(add64(v94, splat64(360u64 as u64)), v106);
					v112 = cne_r(v111, splat(0u32 as u32));
					v113 = v112;
					v114 = bic_r(v106, v113);
					v116 = lda_u32(add64(v94, splat64(364u64 as u64)), v114);
					v119 = bsl_r(v106, orr_r(v112, cne_r(v116, splat(0u32 as u32))), v104);
					v122 = v119;
					break 'b7;
				} else {
					v122 = v104;
					break 'b7;
				}
			}
			v123 = v122;
			v124 = and_r(v65, v123);
			v125 = orr_r(v64, v124);
			v126 = bic_r(v65, v125);
			v127 = any(&v126);
			if v127 {
				'b12: {
					v129 = add64(v84, splat64(60u64 as u64));
					v130 = lda_u32(v129, v126);
					v134 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v130.0[r], vdupq_n_s32(-(((0u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v135 = and_r(v126, v134);
					v136 = bic_r(v126, v134);
					v137 = any(&v135);
					if v137 {
						v141 = lda_u32(add64(v78, splat64(8u64 as u64)), v135);
						v142 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v55, v141);
						v144 = lda_u32(add64(v142, splat64(320u64 as u64)), v135);
						v145 = add_r(splat(320u32 as u32), v144);
						v147 = lda_u32(add64(v142, splat64(616u64 as u64)), v135);
						v149 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v145, v147).0[r], vdupq_n_s32(-2))));
						v152 = v149;
						break 'b12;
					} else {
						v152 = splat(v38 as u32);
						break 'b12;
					}
				}
				'b15: {
					v155 = clt_r(v97, bsl_r(v136, splat(0u32 as u32), v152));
					v156 = and_r(v126, v155);
					v157 = any(&v156);
					if v157 {
						v159 = add64(v78, splat64(8u64 as u64));
						v160 = lda_u32(v159, v156);
						v161 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v160);
						v162 = lda_u32(v159, v156);
						v163 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v156, v55, v162);
						v165 = lda_u32(add64(v163, splat64(616u64 as u64)), v156);
						sta_u32(add64(v161, cat_w(add_r(v165, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v156, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v173 = lda_u32(v129, v126);
					v177 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
					v178 = and_r(v126, v177);
					v179 = bic_r(v126, v177);
					v180 = any(&v178);
					if v180 {
						v183 = lda_u32(add64(v78, splat64(16u64 as u64)), v178);
						v184 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v178, v55, v183);
						v186 = lda_u32(add64(v184, splat64(320u64 as u64)), v178);
						v187 = add_r(splat(320u32 as u32), v186);
						v189 = lda_u32(add64(v184, splat64(616u64 as u64)), v178);
						v191 = R(core::array::from_fn(|r| vshlq_u32(sub_r(v187, v189).0[r], vdupq_n_s32(-2))));
						v194 = v191;
						break 'b18;
					} else {
						v194 = splat(v38 as u32);
						break 'b18;
					}
				}
				v197 = clt_r(v97, bsl_r(v179, splat(0u32 as u32), v194));
				v198 = and_r(v126, v197);
				v199 = any(&v198);
				if v199 {
					v201 = add64(v78, splat64(16u64 as u64));
					v202 = lda_u32(v201, v198);
					v203 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v198, v55, v202);
					v204 = lda_u32(v201, v198);
					v205 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v198, v55, v204);
					v207 = lda_u32(add64(v205, splat64(616u64 as u64)), v198);
					sta_u32(add64(v203, cat_w(add_r(v207, mul_r(splat(4u32 as u32), v97)), R([vdupq_n_u32(0); 1]))), v198, splat(0u32 as u32));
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
		i6290d24bb645ed6f(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, a0, a1, a2, v49, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26, a27, a28);
		return ;
	}
}

/// `blk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i474306e41b4ef5f3(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u64 {
	let mut v21: R<1>;
	let mut v47: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v83: u64;
	let mut v85: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v102: u64;
	let mut v107: u64;
	let mut v104: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v118: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v131: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v144: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v152: u64;
	let mut v153: u32;
	let mut v157: u32;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v170: u32;
	let mut v172: u64;
	let mut v174: u32;
	let mut v178: u64;
	let mut v179: u32;
	let mut v183: u32;
	let mut v185: u64;
	let mut v187: u32;
	let mut v191: u64;
	let mut v192: u32;
	let mut v196: u32;
	let mut v198: u64;
	let mut v200: u32;
	let mut v204: u64;
	let mut v205: u32;
	let mut v209: u32;
	let mut v211: u64;
	let mut v213: u32;
	let mut v217: u64;
	let mut v218: u32;
	let mut v222: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v230: u64;
	let mut v231: u32;
	let mut v235: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v248: u32;
	let mut v250: u64;
	let mut v252: u32;
	let mut v256: u64;
	let mut v257: u32;
	let mut v261: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v269: u64;
	let mut v270: u32;
	let mut v274: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v282: u64;
	let mut v283: u32;
	let mut v287: u32;
	let mut v289: u64;
	let mut v291: u32;
	let mut v295: u64;
	let mut v296: u32;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v313: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v321: u64;
	let mut v322: u32;
	let mut v326: u32;
	let mut v328: u64;
	let mut v330: u32;
	let mut v334: u64;
	let mut v335: u32;
	let mut v339: u32;
	let mut v341: u64;
	let mut v343: u32;
	let mut v348: u32;
	let mut v352: u32;
	let mut v354: u64;
	'b3: {
		v21 = k;
		v47 = (((a0 as u64)) as *const u64).read_unaligned();
		v49 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v53 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v55 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v57 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v59 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v61 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v63 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v65 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v67 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v69 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v71 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v73 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v75 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v77 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v79 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v81 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v83 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v85 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v87 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v89 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v90 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(6656), ..cx }, v21, v47, a1);
		v92 = (((v90.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v93 = v49.wrapping_add(0u64);
		v94 = (((v93 as u64)) as *const u32).read_unaligned();
		v96 = (v92.wrapping_shr(32u64 as u32) as u32);
		if ((v94 == v96)) {
			v100 = (((v49.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v102 = v51.wrapping_sub(((v100 as u64)));
			v107 = v102;
			break 'b3;
		} else {
			v104 = (((v93 as u64)) as *const u32).read_unaligned();
			if ((v104 == 0u32)) {
				v107 = 0u64;
				break 'b3;
			} else {
				v113 = v49.wrapping_add(8u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				if ((v114 == v96)) {
					v118 = (((v49.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v120 = v53.wrapping_sub(((v118 as u64)));
					v107 = v120;
					break 'b3;
				} else {
					v122 = (((v113 as u64)) as *const u32).read_unaligned();
					if ((v122 == 0u32)) {
						v107 = 0u64;
						break 'b3;
					} else {
						v126 = v49.wrapping_add(16u64);
						v127 = (((v126 as u64)) as *const u32).read_unaligned();
						if ((v127 == v96)) {
							v131 = (((v49.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
							v133 = v55.wrapping_sub(((v131 as u64)));
							v107 = v133;
							break 'b3;
						} else {
							v135 = (((v126 as u64)) as *const u32).read_unaligned();
							if ((v135 == 0u32)) {
								v107 = 0u64;
								break 'b3;
							} else {
								v139 = v49.wrapping_add(24u64);
								v140 = (((v139 as u64)) as *const u32).read_unaligned();
								if ((v140 == v96)) {
									v144 = (((v49.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
									v146 = v57.wrapping_sub(((v144 as u64)));
									v107 = v146;
									break 'b3;
								} else {
									v148 = (((v139 as u64)) as *const u32).read_unaligned();
									if ((v148 == 0u32)) {
										v107 = 0u64;
										break 'b3;
									} else {
										v152 = v49.wrapping_add(32u64);
										v153 = (((v152 as u64)) as *const u32).read_unaligned();
										if ((v153 == v96)) {
											v157 = (((v49.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
											v159 = v59.wrapping_sub(((v157 as u64)));
											v107 = v159;
											break 'b3;
										} else {
											v161 = (((v152 as u64)) as *const u32).read_unaligned();
											if ((v161 == 0u32)) {
												v107 = 0u64;
												break 'b3;
											} else {
												v165 = v49.wrapping_add(40u64);
												v166 = (((v165 as u64)) as *const u32).read_unaligned();
												if ((v166 == v96)) {
													v170 = (((v49.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
													v172 = v61.wrapping_sub(((v170 as u64)));
													v107 = v172;
													break 'b3;
												} else {
													v174 = (((v165 as u64)) as *const u32).read_unaligned();
													if ((v174 == 0u32)) {
														v107 = 0u64;
														break 'b3;
													} else {
														v178 = v49.wrapping_add(48u64);
														v179 = (((v178 as u64)) as *const u32).read_unaligned();
														if ((v179 == v96)) {
															v183 = (((v49.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
															v185 = v63.wrapping_sub(((v183 as u64)));
															v107 = v185;
															break 'b3;
														} else {
															v187 = (((v178 as u64)) as *const u32).read_unaligned();
															if ((v187 == 0u32)) {
																v107 = 0u64;
																break 'b3;
															} else {
																v191 = v49.wrapping_add(56u64);
																v192 = (((v191 as u64)) as *const u32).read_unaligned();
																if ((v192 == v96)) {
																	v196 = (((v49.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																	v198 = v65.wrapping_sub(((v196 as u64)));
																	v107 = v198;
																	break 'b3;
																} else {
																	v200 = (((v191 as u64)) as *const u32).read_unaligned();
																	if ((v200 == 0u32)) {
																		v107 = 0u64;
																		break 'b3;
																	} else {
																		v204 = v49.wrapping_add(64u64);
																		v205 = (((v204 as u64)) as *const u32).read_unaligned();
																		if ((v205 == v96)) {
																			v209 = (((v49.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																			v211 = v67.wrapping_sub(((v209 as u64)));
																			v107 = v211;
																			break 'b3;
																		} else {
																			v213 = (((v204 as u64)) as *const u32).read_unaligned();
																			if ((v213 == 0u32)) {
																				v107 = 0u64;
																				break 'b3;
																			} else {
																				v217 = v49.wrapping_add(72u64);
																				v218 = (((v217 as u64)) as *const u32).read_unaligned();
																				if ((v218 == v96)) {
																					v222 = (((v49.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																					v224 = v69.wrapping_sub(((v222 as u64)));
																					v107 = v224;
																					break 'b3;
																				} else {
																					v226 = (((v217 as u64)) as *const u32).read_unaligned();
																					if ((v226 == 0u32)) {
																						v107 = 0u64;
																						break 'b3;
																					} else {
																						v230 = v49.wrapping_add(80u64);
																						v231 = (((v230 as u64)) as *const u32).read_unaligned();
																						if ((v231 == v96)) {
																							v235 = (((v49.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																							v237 = v71.wrapping_sub(((v235 as u64)));
																							v107 = v237;
																							break 'b3;
																						} else {
																							v239 = (((v230 as u64)) as *const u32).read_unaligned();
																							if ((v239 == 0u32)) {
																								v107 = 0u64;
																								break 'b3;
																							} else {
																								v243 = v49.wrapping_add(88u64);
																								v244 = (((v243 as u64)) as *const u32).read_unaligned();
																								if ((v244 == v96)) {
																									v248 = (((v49.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																									v250 = v73.wrapping_sub(((v248 as u64)));
																									v107 = v250;
																									break 'b3;
																								} else {
																									v252 = (((v243 as u64)) as *const u32).read_unaligned();
																									if ((v252 == 0u32)) {
																										v107 = 0u64;
																										break 'b3;
																									} else {
																										v256 = v49.wrapping_add(96u64);
																										v257 = (((v256 as u64)) as *const u32).read_unaligned();
																										if ((v257 == v96)) {
																											v261 = (((v49.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																											v263 = v75.wrapping_sub(((v261 as u64)));
																											v107 = v263;
																											break 'b3;
																										} else {
																											v265 = (((v256 as u64)) as *const u32).read_unaligned();
																											if ((v265 == 0u32)) {
																												v107 = 0u64;
																												break 'b3;
																											} else {
																												v269 = v49.wrapping_add(104u64);
																												v270 = (((v269 as u64)) as *const u32).read_unaligned();
																												if ((v270 == v96)) {
																													v274 = (((v49.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																													v276 = v77.wrapping_sub(((v274 as u64)));
																													v107 = v276;
																													break 'b3;
																												} else {
																													v278 = (((v269 as u64)) as *const u32).read_unaligned();
																													if ((v278 == 0u32)) {
																														v107 = 0u64;
																														break 'b3;
																													} else {
																														v282 = v49.wrapping_add(112u64);
																														v283 = (((v282 as u64)) as *const u32).read_unaligned();
																														if ((v283 == v96)) {
																															v287 = (((v49.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																															v289 = v79.wrapping_sub(((v287 as u64)));
																															v107 = v289;
																															break 'b3;
																														} else {
																															v291 = (((v282 as u64)) as *const u32).read_unaligned();
																															if ((v291 == 0u32)) {
																																v107 = 0u64;
																																break 'b3;
																															} else {
																																v295 = v49.wrapping_add(120u64);
																																v296 = (((v295 as u64)) as *const u32).read_unaligned();
																																if ((v296 == v96)) {
																																	v300 = (((v49.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																	v302 = v81.wrapping_sub(((v300 as u64)));
																																	v107 = v302;
																																	break 'b3;
																																} else {
																																	v304 = (((v295 as u64)) as *const u32).read_unaligned();
																																	if ((v304 == 0u32)) {
																																		v107 = 0u64;
																																		break 'b3;
																																	} else {
																																		v308 = v49.wrapping_add(128u64);
																																		v309 = (((v308 as u64)) as *const u32).read_unaligned();
																																		if ((v309 == v96)) {
																																			v313 = (((v49.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																			v315 = v83.wrapping_sub(((v313 as u64)));
																																			v107 = v315;
																																			break 'b3;
																																		} else {
																																			v317 = (((v308 as u64)) as *const u32).read_unaligned();
																																			if ((v317 == 0u32)) {
																																				v107 = 0u64;
																																				break 'b3;
																																			} else {
																																				v321 = v49.wrapping_add(136u64);
																																				v322 = (((v321 as u64)) as *const u32).read_unaligned();
																																				if ((v322 == v96)) {
																																					v326 = (((v49.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																					v328 = v85.wrapping_sub(((v326 as u64)));
																																					v107 = v328;
																																					break 'b3;
																																				} else {
																																					v330 = (((v321 as u64)) as *const u32).read_unaligned();
																																					if ((v330 == 0u32)) {
																																						v107 = 0u64;
																																						break 'b3;
																																					} else {
																																						v334 = v49.wrapping_add(144u64);
																																						v335 = (((v334 as u64)) as *const u32).read_unaligned();
																																						if ((v335 == v96)) {
																																							v339 = (((v49.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																							v341 = v87.wrapping_sub(((v339 as u64)));
																																							v107 = v341;
																																							break 'b3;
																																						} else {
																																							v343 = (((v334 as u64)) as *const u32).read_unaligned();
																																							if ((v343 == 0u32)) {
																																								v107 = 0u64;
																																								break 'b3;
																																							} else {
																																								v348 = (((v49.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																								if ((v348 == v96)) {
																																									v352 = (((v49.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																									v354 = v89.wrapping_sub(((v352 as u64)));
																																									v107 = v354;
																																									break 'b3;
																																								} else {
																																									v107 = 0u64;
																																									break 'b3;
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
			}
		}
	}
	return v107.wrapping_add(((((v92 as u32)) as u64)));
}

/// `phase_ranges`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i475f62035a79d4c5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) {
	let mut v3: R<1>;
	let mut v14: i64;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: u64;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: i64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v99: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v108: R<1>;
	let mut v111: R<2>;
	let mut v112: R<1>;
	let mut v115: R<2>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v133: R<1>;
	v3 = k;
	v14 = 0i64;
	v20 = (((a1 as u64)) as *const u64).read_unaligned();
	v22 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v23 = (cx.fp as u64 + 3584);
	{ let f = [(a2 as u64); 16]; core::ptr::copy(f[first(&v3)] as *const u8, (v23 as u64) as *mut u8, 280); }
	(v26, v27, v28, v29) = (v3, a3, splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v30 = any(&v26);
			if v30 {
				v41 = v23.wrapping_add(12u64);
				v43 = mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
				v44 = add64(splat64(v41 as u64), v43);
				v45 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v26, v28), 4);
				v47 = cge_r(v27, v45);
				v48 = and_r(v26, v47);
				v49 = any(&v48);
				if v49 {
					v52 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v48, v28), 4);
					v53 = v23.wrapping_add(24u64);
					v55 = ld_u32((0u64.wrapping_add((v53 as u64))) as *const u8, ix_on(v48, v28), 4);
					v58 = bsl_r(v48, add_r(v29, mul_r(v52, v55)), v29);
					v59 = ld_u32((0u64.wrapping_add((v41 as u64))) as *const u8, ix_on(v48, v28), 4);
					v61 = bsl_r(v48, sub_r(v27, v59), v27);
					v63 = bsl_r(v48, add_r(v28, splat(1u32 as u32)), v28);
					(v26, v27, v28, v29) = (v48, v61, v63, v58);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v32 = v23.wrapping_add(24u64);
		v34 = mul64(cat_w(v28, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v35 = add64(splat64(v32 as u64), v34);
		v36 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v3, v28), 4);
		v38 = add_r(v29, mul_r(v27, v36));
		v39 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
		(v66, v67, v68, v69, v70, v71) = (v3, splat(0u32 as u32), splat64((9223372036854775807i64 as i64) as u64), splat64(v14 as u64), splat64(v39 as u64), splat64(v14 as u64));
		'l7: loop {
			'b12: {
				v72 = any(&v66);
				if v72 {
					v99 = ld_u32((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v66, v28), 4);
					v101 = clt_r(v67, v99);
					v102 = and_r(v66, v101);
					v103 = any(&v102);
					if v103 {
						v108 = add_r(splat(v22 as u32), mul_r(splat(16u32 as u32), add_r(v38, v67)));
						v111 = ld_u64((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v102, v108), 1);
						v112 = add_r(v108, splat(8u32 as u32));
						v115 = ld_u64((0u64.wrapping_add((v20 as u64))) as *const u8, ix_on(v102, v112), 1);
						v117 = lt64s(v111, v68);
						v118 = and_r(v102, v117);
						v119 = bic_r(v102, v117);
						v121 = bsl_w(v119, v68, bsl_w(v118, v111, v69));
						v122 = bsl_w(v102, v121, v68);
						v124 = lt64s(v70, v115);
						v125 = and_r(v102, v124);
						v126 = bic_r(v102, v124);
						v128 = bsl_w(v126, v70, bsl_w(v125, v115, v71));
						v129 = bsl_w(v102, v128, v70);
						if v103 {
							v133 = bsl_r(v102, add_r(v67, splat(1u32 as u32)), v67);
							(v66, v67, v68, v69, v70, v71) = (v102, v133, v122, v121, v129, v128);
							continue 'l7;
						} else {
							(v74, v75) = (v122, v129);
							break 'b12;
						}
					} else {
						(v74, v75) = (v68, v70);
						break 'b12;
					}
				} else {
					(v74, v75) = (v68, v70);
					break 'b12;
				}
			}
			v77 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v3, v28), 4);
			v78 = add_r(v77, splat(120u32 as u32));
			v81 = cat_w(and_r(v78, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v78), 1);
			v88 = lo::<1, 2>(add64(v81, mul64(sx64(v84), splat64((8i64 as i64) as u64))));
			v90 = add_r(v88, mul_r(splat(16u32 as u32), v27));
			{ let i = words1(v90); stj_u64(v3, v74, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v94 = add_r(v90, splat(8u32 as u32));
			{ let i = words1(v94); stj_u64(v3, v75, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			return ;
		}
	}
}

/// `clif_col_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4791899804c61859(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32) -> R<2> {
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u32;
	let mut v44: u32;
	let mut v48: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v55: u32;
	let mut v61: u64;
	let mut v70: R<2>;
	let mut v80: R<2>;
	let mut v74: u32;
	let mut v75: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v89: u32;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v107: R<2>;
	let mut v99: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v121: R<2>;
	let mut v116: u32;
	let mut v119: u32;
	let mut v124: u32;
	let mut v125: u32;
	let mut v126: u32;
	let mut v127: u32;
	let mut v128: u32;
	let mut v122: R<2>;
	let mut v138: u32;
	let mut v140: u32;
	let mut v145: u32;
	let mut v147: i32;
	let mut v148: u32;
	let mut v149: bool;
	let mut v151: u32;
	let mut v133: u32;
	let mut v153: u32;
	let mut v157: u32;
	let mut v155: u32;
	let mut v134: bool;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v159: u32;
	let mut v163: u32;
	let mut v161: u32;
	let mut v164: u32;
	let mut v165: u32;
	let mut v166: bool;
	'b3: {
		v4 = k;
		v10 = 0u32;
		v22 = (a3 as u64);
		v24 = (((a2 & 63u32)) as u64);
		v27 = (v22.wrapping_shr(v24 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v29 = 63u32.wrapping_sub(((v27 as u32)));
		v35 = v22.wrapping_sub(1u64.wrapping_shl(((((v29 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v24 as u32));
		v36 = a2.wrapping_add(v29);
		v37 = (18446744073709551614u64 as u32);
		v38 = v36.wrapping_add(v37);
		v39 = (v38 & 63u32);
		v42 = (v35.wrapping_shr(((v39 as u64)) as u32) as u32);
		v44 = v29.wrapping_shl(2u32 as u32).wrapping_add(v42);
		if ((v39 < 32u32)) {
			v48 = 1u32.wrapping_shl(((v38 & 31u32)) as u32);
			v51 = v48;
			break 'b3;
		} else {
			v51 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		v53 = v51.wrapping_add(((18446744073709551615u64 as u32)));
		v55 = (((v35 as u32)) & v53);
		v61 = (((a0.wrapping_add(((a1.wrapping_add(v44.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
		if ((((((((v61 & 1u64)) != 0u64)) as i32)) != (0i64 as i32))) {
			v70 = i0cea48b05781b5c0(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1.wrapping_add(((((v61 as u32)) & v37))) as u32), splat(v55 as u32));
			v80 = v70;
			break 'b6;
		} else {
			'b11: {
				v74 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v75 = i7694a6538bc99593(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v4, a0, splat(a1 as u32), splat(a2 as u32), splat(a3 as u32));
				if ((((((v74 == 4u32)) as i32)) != (0i64 as i32))) {
					'b12: {
						v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
						v85 = cat_w(v84, R([vdupq_n_u32(0); 1]));
						v89 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((((v89 == 0u32)) as i32)) != (0i64 as i32))) {
							v107 = v85;
							break 'b12;
						} else {
							'b15: {
								if ((((((v89 == ((18446744071562067968u64 as u32)))) as i32)) != (0i64 as i32))) {
									v111 = sx64(v84);
									v121 = v111;
									break 'b15;
								} else {
									v116 = a1.wrapping_add((((((v89 as i32)) as u32)).wrapping_shl(3u32 as u32)));
									v119 = (((a0.wrapping_add(((v116 as u64))) as u64)) as *const u32).read_unaligned();
									(v124, v125, v126, v127, v128) = (0u32, v119, v10, v10, v10);
									'l16: loop {
										'b21: {
											if ((((((v124 < v125)) as i32)) != (0i64 as i32))) {
												'b22: {
													v138 = v124.wrapping_add(v125.wrapping_sub(v124).wrapping_shr(1u32 as u32));
													v140 = if any(&v4) { v138.wrapping_shl(3u32 as u32) } else { v126 };
													v145 = (((a0.wrapping_add(((v116.wrapping_add(v140).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v147 = (((v145 <= a3)) as i32);
													v148 = v138.wrapping_add(1u32);
													v149 = (v147 != (0i64 as i32));
													if v149 {
														v153 = if any(&v4) { v148 } else { v127 };
														v157 = v153;
														break 'b22;
													} else {
														v155 = if any(&v4) { v124 } else { v127 };
														v157 = v155;
														break 'b22;
													}
												}
												'b27: {
													if v149 {
														v159 = if any(&v4) { v125 } else { v128 };
														v163 = v159;
														break 'b27;
													} else {
														v161 = if any(&v4) { v138 } else { v128 };
														v163 = v161;
														break 'b27;
													}
												}
												v164 = if any(&v4) { v157 } else { v124 };
												v165 = if any(&v4) { v163 } else { v125 };
												v166 = any(&v4);
												if v166 {
													(v124, v125, v126, v127, v128) = (v164, v165, v140, v157, v163);
													continue 'l16;
												} else {
													v133 = 0u32;
													break 'b21;
												}
											} else {
												v151 = if any(&v4) { v124 } else { 0u32 };
												v133 = v151;
												break 'b21;
											}
										}
										v134 = any(&v4);
										if v134 {
											v175 = (((a0.wrapping_add(((v116.wrapping_add(v133.wrapping_shl(3u32 as u32)).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v179 = bsl_w(v4, orr_r(splat64((((v175 as u64)).wrapping_shl(32u64 as u32)) as u64), v85), splat64(0u64 as u64));
											v121 = v179;
											break 'b15;
										} else {
											v121 = splat64(0u64 as u64);
											break 'b15;
										}
									}
								}
							}
							v122 = bsl_w(v4, v121, splat64(0u64 as u64));
							v107 = v122;
							break 'b12;
						}
					}
					v108 = bsl_w(v4, v107, splat64(0u64 as u64));
					v98 = v108;
					break 'b11;
				} else {
					v96 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v75), 1);
					v98 = v96;
					break 'b11;
				}
			}
			v99 = bsl_w(v4, v98, splat64(0u64 as u64));
			v80 = v99;
			break 'b6;
		}
	}
	return v80;
}

/// `order_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47a653e8ce11d106(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v41: u32;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v65: R<1>;
	'b5: {
		v1 = k;
		v12 = (l64(a0)[first(&v1)] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = (l64(a3)[first(&v1)] as u64);
		v18 = eq64(a3, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			'b6: {
				v23 = fla(cx.fp as u64 + 7424, 144);
				v24 = fla(cx.fp as u64 + 12032, 144);
				v25 = any(&v15);
				if v25 {
					i173666eee11ed38e(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, a1, a2);
					v32 = fla(cx.fp as u64 + 31744, 144);
					cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v1, 144);
					break 'b6;
				} else {
					ife52b3ec5c8f1f91(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, v12, a1, a2);
					v36 = fla(cx.fp as u64 + 31744, 144);
					cpyb((cx.fp as u64 + 12032), (cx.fp as u64 + 31744), &v1, 144);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 12032), &v1, 144);
			v41 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v42 = i724a0b838c21070b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v1, a0, splat(v41 as u32));
			v43 = fla(cx.fp as u64 + 7552, 144);
			v44 = ld_u32(((cx.fp as u64 + 7552)) as *const u8, iota(0), 144);
			v45 = fla(cx.fp as u64 + 7532, 144);
			v46 = ld_u32(((cx.fp as u64 + 7532)) as *const u8, iota(0), 144);
			v48 = add64(v42, cat_w(v44, R([vdupq_n_u32(0); 1])));
			v49 = lda_u32(v48, v1);
			v51 = cge_r(v49, v46);
			v52 = and_r(v1, v51);
			v53 = bic_r(v1, v52);
			v54 = any(&v53);
			if v54 {
				v56 = mul_r(splat(16u32 as u32), v49);
				sta_u32(v48, v53, v56);
				v60 = add64(v42, cat_w(add_r(v44, splat(4u32 as u32)), R([vdupq_n_u32(0); 1])));
				v61 = lda_u32(v60, v53);
				sta_u32(v60, v53, eor_r(v61, splat(1u32 as u32)));
				v65 = bsl_r(v53, clt_r(v56, v46), splat(if false { u32::MAX } else { 0 }));
				v29 = v65;
				break 'b5;
			} else {
				v29 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v27 = i38e3f299a805efa4(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v12, a1, a2, v16, a4, a5);
			v29 = v27;
			break 'b5;
		}
	}
	return v29;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47a7e4387b8867c4(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v9: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	v1 = k;
	v9 = add_r(a1, splat(8u32 as u32));
	v12 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v9), 1);
	v13 = add_r(a1, splat(24u32 as u32));
	v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v13), 1);
	v18 = v16;
	v20 = and_r(v13, splat(((18446744073709551608u64 as u32)) as u32));
	v22 = add_r(v20, mul_r(v18, splat(8u32 as u32)));
	v25 = i45a886502c3ce51d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(v22, splat(a3.wrapping_mul(776u32) as u32)), v12, a2);
	return v25;
}

/// `i128_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i47ec761f83fdb7d4(cx: Cx, k: R<1>, a0: u64, a1: u64) {
	let mut v0: R<1>;
	let mut v5: i64;
	let mut v7: i64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: bool;
	let mut v15: bool;
	let mut v13: bool;
	let mut v16: u64;
	let mut v18: bool;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: i64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v35: u64;
	'b3: {
		v0 = k;
		v5 = (((a1.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v7 = (((a0.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v8 = (((a1 as u64)) as *const u64).read_unaligned();
		v9 = (((a0 as u64)) as *const u64).read_unaligned();
		v10 = (v5 < v7);
		if v10 {
			v15 = v10;
			break 'b3;
		} else {
			v13 = (v5 == v7);
			if v13 {
				v18 = (v8 < v9);
				v15 = v18;
				break 'b3;
			} else {
				v15 = v13;
				break 'b3;
			}
		}
	}
	'b8: {
		v16 = (cx.fp as u64 + 3328);
		if v15 {
			v23 = v8;
			break 'b8;
		} else {
			v23 = v9;
			break 'b8;
		}
	}
	'b11: {
		(((v16 as u64)) as *mut u64).write_unaligned(v23);
		v25 = (cx.fp as u64 + 3336);
		if v15 {
			v29 = v5;
			break 'b11;
		} else {
			v29 = v7;
			break 'b11;
		}
	}
	(((v25 as u64)) as *mut i64).write_unaligned(v29);
	v31 = (cx.fp as u64 + 4096);
	{ let f = [(v16 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v31 as u64) as *mut u8, 16); }
	v33 = (cx.fp as u64 + 1024);
	{ let f = [(v31 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v33 as u64) as *mut u8, 16); }
	v35 = (cx.fp as u64 + 1536);
	{ let f = [(v33 as u64); 16]; core::ptr::copy(f[first(&v0)] as *const u8, (v35 as u64) as *mut u8, 16); }
	return ;
}

/// `kept_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4833cd3b246304d9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>, a5: R<1>, a6: u64, a7: R<1>, a8: u64, a9: R<1>, a10: u32) -> R<1> {
	let mut v2: R<1>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v36: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v55: R<1>;
	let mut v59: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v61: u32;
	let mut v66: R<1>;
	let mut v68: u64;
	let mut v69: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v82: u32;
	let mut v102: R<1>;
	let mut v109: R<1>;
	v2 = k;
	v22 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v23 = fla(cx.fp as u64 + 8192, 352);
	v24 = fla(cx.fp as u64 + 19456, 352);
	ifa72dc6c27ae7943(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, a0, v22, a2, a4);
	v26 = fla(cx.fp as u64 + 61440, 352);
	cpyb((cx.fp as u64 + 19456), (cx.fp as u64 + 61440), &v2, 352);
	cpyb((cx.fp as u64 + 8192), (cx.fp as u64 + 19456), &v2, 352);
	v29 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v2, v23);
	(v31, v32, v33) = (v2, v29, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = cne_r(v32, splat(4294967295u32 as u32));
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b11: {
						v44 = i1cb4e91e1a9be2a0(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, a0, a1, v32);
						v46 = ceq_r(v44, R([vdupq_n_u32(0); 1]));
						v47 = and_r(v40, v46);
						v48 = bic_r(v40, v47);
						v49 = any(&v48);
						if v49 {
							'b14: {
								if ((a6 != 0u64)) {
									'b19: {
										if v49 {
											if ((0u32 < a3)) {
												v61 = 0u32;
												'l22: loop {
													v62 = add_r(a7, v33);
													v63 = i2467919f4b896750(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, a0, v22, v32, v61);
													i8f48728b582aaa84(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v48, splat64(a6 as u64), v62, splat(v61 as u32), v63);
													if v49 {
														v82 = v61.wrapping_add(1u32);
														if v49 {
															if ((v82 < a3)) {
																v61 = v82;
																continue 'l22;
															} else {
																break 'b19;
															}
														} else {
															break 'b19;
														}
													} else {
														break 'b19;
													}
												}
											} else {
												break 'b19;
											}
										} else {
											break 'b19;
										}
									}
									v66 = add_r(a7, v33);
									v68 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v69 = mul_r(splat(4u32 as u32), v66);
									{ let i = words1(v69); stj_u32(v48, a5, |j| ((0u64.wrapping_add((v68 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ic227b689aaf32fdc(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v48, splat64(a6 as u64), v66, a5);
									break 'b14;
								} else {
									break 'b14;
								}
							}
							'b23: {
								v59 = (a8 != 0u64);
								if v59 {
									v92 = bsl_r(v48, ceq_r(a5, splat(a10 as u32)), splat(if v59 { u32::MAX } else { 0 }));
									v95 = v92;
									break 'b23;
								} else {
									v95 = splat(if v59 { u32::MAX } else { 0 });
									break 'b23;
								}
							}
							'b30: {
								v96 = v95;
								v97 = and_r(v48, v96);
								v98 = any(&v97);
								if v98 {
									v102 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(a9, v33)));
									{ let i = words1(v102); stj_u64(v97, a4, |j| ((0u64.wrapping_add((a8 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									break 'b30;
								} else {
									break 'b30;
								}
							}
							v109 = bsl_r(v48, add_r(v33, splat(1u32 as u32)), v33);
							v55 = v109;
							break 'b11;
						} else {
							v55 = v33;
							break 'b11;
						}
					}
					if v41 {
						v111 = i7a93b8982884d45e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v40, v23);
						v112 = bsl_r(v40, v111, v32);
						(v31, v32, v33) = (v40, v112, v55);
						continue 'l1;
					} else {
						v36 = v55;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i485c7e1a4c89ef4e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: u64;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: R<1>;
	let mut v73: R<2>;
	let mut v77: u64;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v88: u64;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	'b3: {
		v4 = k;
		v11 = fla(cx.fp as u64 + 7424, 208);
		v12 = fla(cx.fp as u64 + 14080, 208);
		i545baff063c5e294(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, a1, a2, false);
		v14 = fla(cx.fp as u64 + 58880, 208);
		cpyb((cx.fp as u64 + 14080), (cx.fp as u64 + 58880), &v4, 208);
		cpyb((cx.fp as u64 + 7424), (cx.fp as u64 + 14080), &v4, 208);
		v17 = fla(cx.fp as u64 + 20736, 64);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v19);
		v21 = fla(cx.fp as u64 + 7628, 208);
		v22 = ld_u32(((cx.fp as u64 + 7628)) as *const u8, iota(0), 208);
		v23 = fla(cx.fp as u64 + 22784, 64);
		v25 = splat(if ((v20 == v20)) { u32::MAX } else { 0 });
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i25b84b0cc3d1f6cd(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, splat64(v20 as u64), v22);
			v30 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
			break 'b3;
		} else {
			i09fd42ab084cf8ab(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, v20, v22);
			v34 = fla(cx.fp as u64 + 42496, 64);
			cpyb((cx.fp as u64 + 22784), (cx.fp as u64 + 42496), &v4, 64);
			break 'b3;
		}
	}
	'b8: {
		cpyb((cx.fp as u64 + 20736), (cx.fp as u64 + 22784), &v4, 64);
		v38 = (((v18 as u64)) as *const u32).read_unaligned();
		v39 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v4, a0, v38);
		v40 = fla(cx.fp as u64 + 39424, 64);
		cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v4, 64);
		v42 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
		v44 = lda_u32(add64(v42, splat64(8u64 as u64)), v4);
		v46 = cne_r(v44, splat(0u32 as u32));
		v47 = bic_r(v4, v46);
		v48 = any(&v47);
		if v48 {
			'b9: {
				v50 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v47, 64);
				v52 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
				v54 = lda_u32(add64(v52, splat64(0u64 as u64)), v47);
				v56 = lda_u32(add64(v50, splat64(24u64 as u64)), v47);
				v58 = clt_r(v56, v54);
				v59 = bic_r(v47, v58);
				v60 = bsl_r(v59, splat(0u32 as u32), v54);
				v61 = ld_u64(((cx.fp as u64 + 20736)) as *const u8, iota(0), 64);
				v62 = fla(cx.fp as u64 + 25088, 216);
				v63 = (l64(v11)[first(&v47)] as u64);
				v65 = eq64(v11, splat64(v63 as u64));
				v66 = bic_r(v47, v65);
				v67 = any(&v66);
				if v67 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
					v73 = fla(cx.fp as u64 + 54784, 216);
					cpyb((cx.fp as u64 + 25088), (cx.fp as u64 + 54784), &v47, 216);
					break 'b9;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v63);
					v77 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 25088), iota(0), 216), [(v77 as u64); 16], &v47, 216);
					break 'b9;
				}
			}
			'b12: {
				v80 = ld_u32(((cx.fp as u64 + 25088)) as *const u8, iota(0), 216);
				v81 = fla(cx.fp as u64 + 32000, 216);
				if v67 {
					i5bccc2c5e689c368(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v11);
					v84 = fla(cx.fp as u64 + 54784, 216);
					cpyb((cx.fp as u64 + 32000), (cx.fp as u64 + 54784), &v47, 216);
					break 'b12;
				} else {
					ie5f991b3c2380b5b(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v47, v63);
					v88 = (cx.fp as u64 + 54784);
					cpy(at((cx.fp as u64 + 32000), iota(0), 216), [(v88 as u64); 16], &v47, 216);
					break 'b12;
				}
			}
			v92 = ld_u32(((cx.fp as u64 + 32000).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v93 = add_r(v80, v92);
			cpyb((cx.fp as u64 + 39424), (cx.fp as u64 + 20736), &v47, 64);
			v95 = ld_u64(((cx.fp as u64 + 39424)) as *const u8, iota(0), 64);
			v97 = lda_u32(add64(v95, splat64(4u64 as u64)), v47);
			v98 = mul_r(v93, v97);
			v100 = lda_u32(add64(v61, splat64(32u64 as u64)), v47);
			v102 = clt_r(v100, v98);
			v103 = bic_r(v47, v102);
			v106 = bsl_r(v47, add_r(v60, bsl_r(v103, splat(0u32 as u32), v98)), splat(0u32 as u32));
			v70 = v106;
			break 'b8;
		} else {
			v70 = splat(0u32 as u32);
			break 'b8;
		}
	}
	return v70;
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i4877eccb6480ccb5(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: u64;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: u64;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: u64;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v93: bool;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: bool;
	let mut v133: R<1>;
	v2 = k;
	v12 = R([vdupq_n_u32(0); 1]);
	v15 = 0u32;
	v21 = (l64(a0)[first(&v2)] as u64);
	v23 = eq64(a0, splat64(v21 as u64));
	v24 = bic_r(v2, v23);
	v25 = (l64(a1)[first(&v2)] as u64);
	v27 = eq64(a1, splat64(v25 as u64));
	v28 = bic_r(v2, v27);
	v29 = orr_r(v24, v28);
	v30 = (l64(a2)[first(&v2)] as u64);
	v32 = eq64(a2, splat64(v30 as u64));
	v33 = bic_r(v2, v32);
	v34 = orr_r(v29, v33);
	v35 = (l64(a3)[first(&v2)] as u64);
	v37 = eq64(a3, splat64(v35 as u64));
	v38 = bic_r(v2, v37);
	v39 = orr_r(v34, v38);
	v40 = (l64(a5)[first(&v2)] as u64);
	v42 = eq64(a5, splat64(v40 as u64));
	v43 = bic_r(v2, v42);
	v44 = orr_r(v39, v43);
	v45 = any(&v44);
	if v45 {
		v48 = lda_u64(add64(a2, splat64(8u64 as u64)), v2);
		v50 = lda_u32(add64(v48, splat64(360u64 as u64)), v2);
		v51 = sub_r(v50, splat(1u32 as u32));
		v52 = ibbcf5851bf117dad(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
		v53 = and_r(v52, v51);
		(v57, v58, v59, v60, v61, v62) = (v2, splat(0u32 as u32), v53, splat(v15 as u32), v12, splat(v15 as u32));
		'l3: loop {
			v63 = any(&v57);
			if v63 {
				v66 = cle_r(v58, v51);
				v67 = and_r(v57, v66);
				v68 = any(&v67);
				if v68 {
					'b12: {
						v71 = add64(a3, splat64(328u64 as u64));
						v74 = add64(v71, cat_w(mul_r(splat(4u32 as u32), v59), R([vdupq_n_u32(0); 1])));
						v75 = a7;
						v76 = and_r(v67, v75);
						v77 = bic_r(v67, v75);
						v78 = any(&v76);
						if v78 {
							'b13: {
								v81 = { let a = l64(v74); let xs = [0; 16]; let ys = [0; 16]; let b = bits(&v76); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
								v82 = bsl_r(v76, v81, v60);
								v85 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v82.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
								v86 = v85;
								v87 = and_r(v76, v86);
								v88 = any(&v87);
								if v88 {
									v95 = i4b905fe5b70b79c1(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v87, a0, a1, a2, a4, v82, a5, a6);
									v96 = bsl_r(v87, v95, v85);
									v99 = v96;
									break 'b13;
								} else {
									v99 = v85;
									break 'b13;
								}
							}
							v100 = v99;
							v101 = and_r(v76, v100);
							v102 = any(&v101);
							if v102 {
								{ let a = l64(v74); let xs = words1(a8); let ys = [0; 16]; let b = bits(&v101); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v105 = orr_r(v61, v101);
								(v91, v92) = (v105, v82);
								break 'b12;
							} else {
								(v91, v92) = (v61, v82);
								break 'b12;
							}
						} else {
							(v91, v92) = (v61, v60);
							break 'b12;
						}
					}
					'b18: {
						v93 = any(&v77);
						if v93 {
							v108 = { let a = l64(v74); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v77); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
							v109 = bsl_r(v77, v108, v62);
							v111 = ceq_r(v109, splat(4294967295u32 as u32));
							v112 = and_r(v77, v111);
							v113 = bic_r(v77, v112);
							v114 = bic_r(v113, v91);
							v116 = ceq_r(v109, splat(0u32 as u32));
							v117 = and_r(v114, v116);
							v118 = orr_r(v91, v117);
							(v121, v122, v123) = (v112, v118, v109);
							break 'b18;
						} else {
							(v121, v122, v123) = (v12, v91, v62);
							break 'b18;
						}
					}
					v124 = bic_r(v67, v121);
					v125 = bic_r(v124, v122);
					v128 = bsl_r(v125, and_r(add_r(v59, splat(1u32 as u32)), v51), v59);
					v129 = bic_r(v67, v122);
					v130 = any(&v129);
					if v130 {
						v133 = bsl_r(v129, add_r(v58, splat(1u32 as u32)), v58);
						(v57, v58, v59, v60, v61, v62) = (v129, v133, v128, v92, v122, v123);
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
		i92d748c56b50de89(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v2, v21, v25, v30, v35, a4, v40, a6, a7, a8);
		return ;
	}
}

