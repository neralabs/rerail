//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `enc_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff7b69d4fd2cfbca(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v12: u32;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v198: R<2>;
	let mut v71: R<2>;
	let mut v72: u32;
	let mut v201: R<4>;
	let mut v205: u64;
	let mut v73: bool;
	let mut v209: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: bool;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v90: R<2>;
	let mut v91: u32;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v81: R<2>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v252: R<2>;
	let mut v253: u32;
	let mut v109: R<2>;
	let mut v94: R<2>;
	let mut v98: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v243: R<2>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: bool;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v262: R<2>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: u32;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v151: R<2>;
	let mut v152: u32;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v298: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v283: R<2>;
	let mut v287: R<2>;
	let mut v307: R<2>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v337: R<2>;
	let mut v338: u32;
	let mut v172: R<2>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v319: R<4>;
	let mut v321: u64;
	let mut v322: R<4>;
	let mut v323: R<4>;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<2>;
	let mut v353: R<2>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<2>;
	let mut v361: R<4>;
	let mut v362: R<4>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v341: R<2>;
	let mut v349: R<2>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v28 = add64(a0, splat64(184u64 as u64));
		v29 = lda_u64(v28, v3);
		v31 = lda_u32_o(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32_o(add64(v36, splat64(12u64 as u64)), v3);
		v40 = ceq_r(v38, splat(2u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			'b6: {
				v46 = a2.wrapping_add(4096u32).wrapping_sub(1u32).wrapping_shr(12u32 as u32);
				if ((v46 > 1u32)) {
					v57 = v46;
					break 'b6;
				} else {
					v57 = 1u32;
					break 'b6;
				}
			}
			v58 = ia288e0eaed13e103(cx, fp.wrapping_add(17408), v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i30e5a7d3a877311f(cx, fp.wrapping_add(17408), v41, a3, 1u32, v59, 4u32);
			v61 = ceq_r(v58, splat(4294967295u32 as u32));
			v64 = orr_r(v61, ceq_r(v60, splat(4294967295u32 as u32)));
			v65 = and_r(v41, v64);
			v66 = bic_r(v41, v65);
			v67 = any(&v66);
			if v67 {
				(v71, v72) = (v66, 0u32);
				'l14: loop {
					'b22: {
						v73 = any(&v71);
						if v73 {
							v76 = splat(if ((v72 < 16u32)) { u32::MAX } else { 0 });
							v77 = and_r(v71, v76);
							v78 = any(&v77);
							if v78 {
								v81 = add_r(v58, splat(v72 as u32));
								{ let i = words2(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v78 {
									v87 = v72.wrapping_add(4u32);
									(v71, v72) = (v77, v87);
									continue 'l14;
								} else {
									(v90, v91) = (v66, 0u32);
									break 'b22;
								}
							} else {
								(v90, v91) = (v66, 0u32);
								break 'b22;
							}
						} else {
							(v90, v91) = (v66, 0u32);
							break 'b22;
						}
					}
					'l22: loop {
						'b32: {
							v92 = any(&v90);
							if v92 {
								v104 = clt_r(splat(v91 as u32), v59);
								v105 = and_r(v90, v104);
								v106 = any(&v105);
								if v106 {
									v109 = add_r(v60, splat(v91 as u32));
									{ let i = words2(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v106 {
										v115 = v91.wrapping_add(4u32);
										(v90, v91) = (v105, v115);
										continue 'l22;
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
						v94 = add_r(v58, splat(0u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v94, 1, v66, v31);
						v98 = add_r(v58, splat(4u32 as u32));
						stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v98, 1, v66, splat(a2 as u32));
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l38: loop {
							'b50: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b63: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = ia288e0eaed13e103(cx, fp.wrapping_add(17408), v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l62: loop {
													'b75: {
														v153 = any(&v151);
														if v153 {
															v167 = splat(if ((v152 < v137)) { u32::MAX } else { 0 });
															v168 = and_r(v151, v167);
															v169 = any(&v168);
															if v169 {
																v172 = add_r(v138, splat(v152 as u32));
																{ let i = words2(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																if v169 {
																	v178 = v152.wrapping_add(4u32);
																	(v151, v152) = (v168, v178);
																	continue 'l62;
																} else {
																	break 'b75;
																}
															} else {
																break 'b75;
															}
														} else {
															break 'b75;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words2(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words2(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													iea5e3e9c5c9963b1(cx, fp.wrapping_add(17408), v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b63;
												}
											} else {
												break 'b63;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l38;
										} else {
											(v124, v125) = (v143, v142);
											break 'b50;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b50;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b50;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								id75f8c950ac19cda(cx, fp.wrapping_add(17408), v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
								v186 = bsl_r(v126, v58, v125);
								v187 = orr_r(v124, v126);
								(v50, v51) = (v187, v186);
								break 'b5;
							} else {
								(v50, v51) = (v124, v125);
								break 'b5;
							}
						}
					}
				}
			} else {
				(v50, v51) = (v65, splat(4294967295u32 as u32));
				break 'b5;
			}
		} else {
			(v50, v51) = (v8, splat(v12 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			'b15: {
				v190 = fla((fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i9a10bee460ee146e(cx, fp.wrapping_add(17408), v52, a0);
					v201 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					ibe55576298da7a80(cx, fp.wrapping_add(17408), v52, v191);
					v205 = (fp as u64).wrapping_add(33280);
					cpy(at((fp as u64).wrapping_add(8448), iota(0), 216), [(v205 as u64); 8], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = ia288e0eaed13e103(cx, fp.wrapping_add(17408), v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i30e5a7d3a877311f(cx, fp.wrapping_add(17408), v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i30e5a7d3a877311f(cx, fp.wrapping_add(17408), v52, a3, 1u32, v217, 8u32);
			v219 = ceq_r(v214, splat(4294967295u32 as u32));
			v221 = orr_r(v219, ceq_r(v216, splat(4294967295u32 as u32)));
			v224 = orr_r(v221, ceq_r(v218, splat(4294967295u32 as u32)));
			v225 = and_r(v52, v224);
			v226 = bsl_r(v225, splat(4294967295u32 as u32), v51);
			v227 = orr_r(v50, v225);
			v228 = bic_r(v52, v227);
			v229 = any(&v228);
			if v229 {
				(v233, v234) = (v228, 0u32);
				'l23: loop {
					'b35: {
						v235 = any(&v233);
						if v235 {
							v238 = splat(if ((v234 < 112u32)) { u32::MAX } else { 0 });
							v239 = and_r(v233, v238);
							v240 = any(&v239);
							if v240 {
								v243 = add_r(v214, splat(v234 as u32));
								{ let i = words2(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v240 {
									v249 = v234.wrapping_add(4u32);
									(v233, v234) = (v239, v249);
									continue 'l23;
								} else {
									(v252, v253) = (v228, 0u32);
									break 'b35;
								}
							} else {
								(v252, v253) = (v228, 0u32);
								break 'b35;
							}
						} else {
							(v252, v253) = (v228, 0u32);
							break 'b35;
						}
					}
					'l35: loop {
						'b47: {
							v254 = any(&v252);
							if v254 {
								v257 = clt_r(splat(v253 as u32), v215);
								v258 = and_r(v252, v257);
								v259 = any(&v258);
								if v259 {
									v262 = add_r(v216, splat(v253 as u32));
									{ let i = words2(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v259 {
										v268 = v253.wrapping_add(4u32);
										(v252, v253) = (v258, v268);
										continue 'l35;
									} else {
										(v271, v272) = (v228, 0u32);
										break 'b47;
									}
								} else {
									(v271, v272) = (v228, 0u32);
									break 'b47;
								}
							} else {
								(v271, v272) = (v228, 0u32);
								break 'b47;
							}
						}
						'l47: loop {
							'b61: {
								v273 = any(&v271);
								if v273 {
									v293 = clt_r(splat(v272 as u32), v217);
									v294 = and_r(v271, v293);
									v295 = any(&v294);
									if v295 {
										v298 = add_r(v218, splat(v272 as u32));
										{ let i = words2(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v295 {
											v304 = v272.wrapping_add(4u32);
											(v271, v272) = (v294, v304);
											continue 'l47;
										} else {
											break 'b61;
										}
									} else {
										break 'b61;
									}
								} else {
									break 'b61;
								}
							}
							v276 = clt_r(v31, splat(8u32 as u32));
							v277 = bic_r(v228, v276);
							v278 = bsl_r(v277, splat(8u32 as u32), v31);
							v279 = add_r(v214, splat(0u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v279, 1, v228, v31);
							v283 = add_r(v214, splat(4u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v283, 1, v228, splat(a2 as u32));
							v287 = add_r(v214, splat(8u32 as u32));
							stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v287, 1, v228, v278);
							(v307, v308) = (v228, 0u32);
							'l66: loop {
								'b78: {
									v309 = any(&v307);
									if v309 {
										v312 = clt_r(splat(v308 as u32), v278);
										v313 = and_r(v307, v312);
										v314 = any(&v313);
										if v314 {
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words2(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v330 = bic_r(v313, v227);
											v331 = any(&v330);
											if v331 {
												v334 = v308.wrapping_add(1u32);
												(v307, v308) = (v330, v334);
												continue 'l66;
											} else {
												(v337, v338) = (v228, 0u32);
												break 'b78;
											}
										} else {
											(v337, v338) = (v228, 0u32);
											break 'b78;
										}
									} else {
										(v337, v338) = (v228, 0u32);
										break 'b78;
									}
								}
								'l78: loop {
									'b87: {
										v339 = any(&v337);
										if v339 {
											v352 = clt_r(splat(v338 as u32), v209);
											v353 = and_r(v337, v352);
											v354 = any(&v353);
											if v354 {
												v357 = v338.wrapping_mul(200u32);
												v359 = add_r(add_r(v218, splat(v357 as u32)), splat(0u32 as u32));
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 2])));
												v362 = lda_u64(v28, v353);
												v363 = i9ad522aaee75f25e(cx, fp.wrapping_add(17408), v353, v362, splat(v338 as u32));
												{ let i = words2(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v365 = bic_r(v353, v227);
												v366 = any(&v365);
												if v366 {
													v369 = v338.wrapping_add(1u32);
													(v337, v338) = (v365, v369);
													continue 'l78;
												} else {
													break 'b87;
												}
											} else {
												break 'b87;
											}
										} else {
											break 'b87;
										}
									}
									v341 = add_r(v214, splat(12u32 as u32));
									stg_u32_o((0u64.wrapping_add((a1 as u64))) as *mut u8, v341, 1, v228, v209);
									id75f8c950ac19cda(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									id75f8c950ac19cda(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
									v349 = bsl_r(v228, v214, v226);
									v198 = v349;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v198 = v226;
				break 'b13;
			}
		} else {
			v198 = v51;
			break 'b13;
		}
	}
	return v198;
}

/// `sk_page_add`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff8476202386b1e8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: u64) -> R<2> {
	let mut v6: R<2>;
	let mut v17: u64;
	let mut v18: i64;
	let mut v19: R<4>;
	let mut v20: i64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u64;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v50: u64;
	let mut v51: u64;
	let mut v56: u64;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v64: u32;
	let mut v65: R<2>;
	let mut v68: R<2>;
	'b5: {
		v6 = k;
		v17 = a0.wrapping_add(24u64);
		v18 = (((v17 as u64)) as *const i64).read_unaligned();
		v19 = sub64(a1, splat64(v18 as u64));
		v20 = (((v17 as u64)) as *const i64).read_unaligned();
		v21 = ge64s(a1, splat64(v20 as u64));
		v23 = and_r(v21, ge64s(v19, splat64((0i64 as i64) as u64)));
		v26 = and_r(v23, lt64s(v19, splat64((4096i64 as i64) as u64)));
		v27 = bic_r(v6, v26);
		v29 = bsl_r(v27, splat(4294967295u32 as u32), (lo::<2, 4>(v19)));
		v31 = ceq_r(v29, splat(4294967295u32 as u32));
		v32 = and_r(v6, v31);
		v33 = bic_r(v6, v32);
		v34 = any(&v33);
		if v34 {
			'b6: {
				v36 = a0.wrapping_add(2384u64);
				v39 = add64(splat64(v36 as u64), mul64(cat_w(v29, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v36 as u64))) as *const u32, v29.0[r], v33.0[r]); r += 1; } R(_o) };
				v41 = cat_w(v40, R([vdupq_n_u32(0); 2]));
				v43 = eq64(v41, splat64(0u64 as u64));
				v44 = and_r(v33, v43);
				v45 = any(&v44);
				if v45 {
					v50 = a0.wrapping_add(32u64);
					v51 = (((v50 as u64)) as *const u64).read_unaligned();
					(((v50 as u64)) as *mut u64).write_unaligned(v51.wrapping_add(1u64));
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v56 = a0.wrapping_add(40u64);
			v58 = mul64(mul64(splat64(2u64 as u64), v41), splat64(a2 as u64));
			v60 = add64(v58, splat64(a2.wrapping_mul(a2) as u64));
			v61 = (((v56 as u64)) as *const u64).read_unaligned();
			(((v56 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v61 as u64), v60))[last(&v33)] as u64));
			v64 = (a2 as u32);
			v65 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v36 as u64))) as *const u32, v29.0[r], v33.0[r]); r += 1; } R(_o) };
			{ let (v, ix, km): (R<2>, R<2>, R<2>) = (add_r(v65, splat(v64 as u32)), v29, v33); for r in 0..2 { scatter_u32((0u64.wrapping_add((v36 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
			v68 = bsl_r(v33, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			v48 = v68;
			break 'b5;
		} else {
			v48 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v48;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff925b337920716a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u64 {
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v15: u32;
	let mut v18: u64;
	let mut v25: u64;
	let mut v23: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v36: u64;
	'b3: {
		v4 = k;
		v12 = i4a2f800bba0423f2(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v13 = 1u32.wrapping_add(a3);
		v15 = i027e24201ff6a4ea(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v13, a4.wrapping_shr(10u32 as u32));
		if ((v12 >= 8u32)) {
			v18 = (!0u64);
			v25 = v18;
			break 'b3;
		} else {
			v23 = 1u64.wrapping_shl(((v12.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v25 = v23;
			break 'b3;
		}
	}
	'b6: {
		v28 = i9c5f41e028bc8e44(cx, fp.wrapping_add(5120), v4, a0, v15, (((a4 & 1023u32)).wrapping_mul(v12)), 8u32);
		v29 = (v28 & v25);
		if ((v29 == v25)) {
			v33 = ie12e0ebf3c4de3f1(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v29;
			break 'b6;
		}
	}
	return v36;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffad2e5754f1608d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i46a82e6bbac143e5(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `pcol_whole`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffd5e19e62549a1e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v7: u64;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v34: R<4>;
	'b5: {
		v3 = k;
		v7 = (l64(a0)[first(&v3) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v3, v9);
		v11 = any(&v10);
		if v11 {
			v14 = lda_u32_o(add64(a0, splat64(0u64 as u64)), v3);
			v16 = iaa5081ff43ef57fb(cx, fp.wrapping_add(1536), v3, add64(a0, splat64(8u64 as u64)), a1);
			v18 = ceq_r(v14, splat(0u32 as u32));
			v19 = bic_r(v3, v18);
			v20 = any(&v19);
			if v20 {
				v26 = v16;
				v28 = shlv64(v26, and_r(lo::<2, 4>(cat_w(v14, R([vdupq_n_u32(0); 2]))), splat(63)));
				v30 = iaa5081ff43ef57fb(cx, fp.wrapping_add(1536), v19, add64(a0, splat64(72u64 as u64)), a1);
				v34 = bsl_w(v19, orr_r(v28, v30), v16);
				v24 = v34;
				break 'b5;
			} else {
				v24 = v16;
				break 'b5;
			}
		} else {
			v22 = i60a3b8f333ee1fa6(cx, fp.wrapping_add(0), v3, v7, a1);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifff6daba2cbe9df9(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v20: u32;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v150: bool;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v157: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v105: R<2>;
	let mut v165: R<4>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v122: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v372: R<4>;
	let mut v373: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v380: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v183: bool;
	let mut v383: R<2>;
	let mut v137: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v193: R<2>;
	let mut v213: R<2>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v222: R<2>;
	let mut v225: R<2>;
	let mut v194: R<2>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v226: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v268: R<2>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v243: R<4>;
	let mut v245: R<2>;
	let mut v247: R<4>;
	let mut v248: R<2>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v254: R<2>;
	let mut v237: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v311: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: bool;
	let mut v318: R<2>;
	let mut v324: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v321: bool;
	let mut v327: R<2>;
	let mut v330: R<2>;
	let mut v332: R<2>;
	let mut v333: R<2>;
	let mut v334: R<2>;
	let mut v335: R<2>;
	let mut v336: bool;
	let mut v340: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v354: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: bool;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v361: R<4>;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: bool;
	let mut v369: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v20 = 0u32;
	(v31, v32, v33) = (v2, v4, splat(v20 as u32));
	'l1: loop {
		(v35, v36, v37) = (v31, v32, v33);
		'l2: loop {
			'b7: {
				v38 = any(&v35);
				if v38 {
					v44 = lda_u32(add64(a0, splat64(320u64 as u64)), v35);
					v45 = ceq_r(v44, splat(3u32 as u32));
					v46 = v45;
					v47 = and_r(v35, v46);
					v48 = add64(a0, splat64(328u64 as u64));
					v49 = lda_u32(v48, v47);
					v52 = and_r(v45, cne_r(v49, splat(0u32 as u32)));
					v53 = and_r(v35, v52);
					v54 = any(&v53);
					if v54 {
						'b12: {
							v57 = lda_u32(v48, v53);
							v58 = sub_r(v57, splat(1u32 as u32));
							v59 = add64(a0, splat64(184u64 as u64));
							v61 = lda_u32(add64(v59, splat64(44u64 as u64)), v53);
							v62 = add_r(v61, v58);
							v63 = lda_u64(v59, v53);
							v65 = lda_u64(add64(a0, splat64(344u64 as u64)), v53);
							v71 = lda_u32(add64(v63, add64(v65, cat_w(mul_r(splat(4u32 as u32), v58), R([vdupq_n_u32(0); 2])))), v53);
							sta_u32(v48, v53, v71);
							v74 = lda_u32(add64(a0, splat64(304u64 as u64)), v53);
							v75 = ibae4f2dfbf03480e(cx, fp.wrapping_add(1536), v53, a0, v59, v62, v74);
							v76 = cne_r(v75, splat((0i64 as i32) as u32));
							v77 = v76;
							v78 = bic_r(v53, v77);
							v79 = any(&v78);
							if v79 {
								v82 = i6772d6296f8edbfb(cx, fp.wrapping_add(1536), v78, a0, v59, v62);
								v83 = bsl_r(v78, v82, v76);
								v86 = v83;
								break 'b12;
							} else {
								v86 = v76;
								break 'b12;
							}
						}
						'b23: {
							v87 = v86;
							v88 = and_r(v53, v87);
							v89 = bic_r(v53, v88);
							v90 = bic_r(v89, v36);
							v91 = any(&v90);
							if v91 {
								'b29: {
									v94 = lda_u32(add64(a0, splat64(308u64 as u64)), v90);
									v96 = lda_u32(add64(a0, splat64(312u64 as u64)), v90);
									v97 = ib89ec2f80d7a298e(cx, fp.wrapping_add(1536), v90, a0, v94, v96, v59, v62);
									v98 = v97;
									v99 = and_r(v90, v98);
									v100 = any(&v99);
									if v100 {
										'b34: {
											v108 = lda_u64(add64(v59, splat64(72u64 as u64)), v99);
											v110 = ne64(v108, splat64(0u64 as u64));
											v111 = and_r(v99, v110);
											v112 = any(&v111);
											if v112 {
												{ let mut b = bits(&v111); if b != 0 { let a = l64(add64(v108, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
												break 'b34;
											} else {
												break 'b34;
											}
										}
										v125 = bsl_r(v99, v62, v37);
										v126 = orr_r(v36, v99);
										(v115, v116) = (v126, v125);
										break 'b29;
									} else {
										(v115, v116) = (v36, v37);
										break 'b29;
									}
								}
								v117 = bic_r(v90, v88);
								v118 = bic_r(v117, v115);
								v119 = any(&v118);
								if v119 {
									v129 = lda_u64(add64(v59, splat64(72u64 as u64)), v118);
									v131 = ne64(v129, splat64(0u64 as u64));
									v132 = and_r(v118, v131);
									v133 = any(&v132);
									if v133 {
										{ let mut b = bits(&v132); if b != 0 { let a = l64(add64(v129, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
										(v103, v104) = (v115, v116);
										break 'b23;
									} else {
										(v103, v104) = (v115, v116);
										break 'b23;
									}
								} else {
									(v103, v104) = (v115, v116);
									break 'b23;
								}
							} else {
								(v103, v104) = (v36, v37);
								break 'b23;
							}
						}
						v105 = bic_r(v53, v103);
						(v35, v36, v37) = (v105, v103, v104);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b14: {
				v40 = bic_r(v31, v36);
				v41 = any(&v40);
				if v41 {
					(v147, v148, v149) = (v40, v36, v37);
					'l13: loop {
						'b26: {
							v150 = any(&v147);
							if v150 {
								v155 = add64(a0, splat64(328u64 as u64));
								v156 = lda_u32(v155, v147);
								v157 = add64(a0, splat64(332u64 as u64));
								v158 = lda_u32(v157, v147);
								v160 = clt_r(v156, v158);
								v161 = and_r(v147, v160);
								v162 = any(&v161);
								if v162 {
									'b37: {
										v165 = add64(a0, splat64(320u64 as u64));
										v166 = lda_u32(v165, v161);
										v168 = ceq_r(v166, splat(1u32 as u32));
										v169 = and_r(v161, v168);
										v170 = bic_r(v161, v168);
										v171 = any(&v169);
										if v171 {
											v175 = lda_u64(add64(a0, splat64(184u64 as u64)), v169);
											v177 = lda_u32(add64(a0, splat64(324u64 as u64)), v169);
											v178 = lda_u32(v155, v169);
											v179 = i2ebc8dd64660c3f8(cx, fp.wrapping_add(1536), v169, v175, 0u32, v177, v178);
											v182 = v179;
											break 'b37;
										} else {
											v182 = splat(v20 as u32);
											break 'b37;
										}
									}
									'b46: {
										v183 = any(&v170);
										if v183 {
											'b47: {
												v185 = lda_u32(v165, v170);
												v187 = ceq_r(v185, splat(4u32 as u32));
												v188 = and_r(v170, v187);
												v189 = bic_r(v170, v187);
												v190 = any(&v188);
												if v190 {
													v213 = lda_u32(v155, v188);
													v215 = lda_u64(add64(a0, splat64(184u64 as u64)), v188);
													v217 = lda_u32(add64(a0, splat64(340u64 as u64)), v188);
													v222 = lda_u32(add64(v215, cat_w(add_r(v217, mul_r(splat(4u32 as u32), v213)), R([vdupq_n_u32(0); 2]))), v188);
													v225 = v222;
													break 'b47;
												} else {
													v225 = splat(v20 as u32);
													break 'b47;
												}
											}
											'b57: {
												v226 = any(&v189);
												if v226 {
													'b59: {
														v228 = lda_u32(v165, v189);
														v230 = ceq_r(v228, splat(5u32 as u32));
														v231 = and_r(v189, v230);
														v232 = bic_r(v189, v230);
														v233 = any(&v231);
														if v233 {
															v239 = add64(a0, splat64(184u64 as u64));
															v241 = lda_u32(add64(v239, splat64(44u64 as u64)), v231);
															v243 = lda_u64(add64(v239, splat64(32u64 as u64)), v231);
															v245 = lda_u32(add64(a0, splat64(340u64 as u64)), v231);
															v247 = add64(v243, cat_w(v245, R([vdupq_n_u32(0); 2])));
															v248 = lda_u32(v155, v231);
															v249 = iaa5081ff43ef57fb(cx, fp.wrapping_add(1536), v231, v247, v248);
															v251 = add_r(v241, (lo::<2, 4>(v249)));
															v254 = v251;
															break 'b59;
														} else {
															v254 = splat(v20 as u32);
															break 'b59;
														}
													}
													v255 = lda_u32(v155, v232);
													v257 = bsl_r(v189, bsl_r(v232, v255, v254), v225);
													v236 = v257;
													break 'b57;
												} else {
													v236 = v225;
													break 'b57;
												}
											}
											v237 = bsl_r(v170, v236, v182);
											v193 = v237;
											break 'b46;
										} else {
											v193 = v182;
											break 'b46;
										}
									}
									'b54: {
										v194 = lda_u32(v155, v161);
										sta_u32(v155, v161, add_r(v194, splat(1u32 as u32)));
										v197 = add64(a0, splat64(184u64 as u64));
										v199 = lda_u32(add64(v197, splat64(44u64 as u64)), v161);
										v200 = clt_r(v193, v199);
										v201 = v200;
										v202 = bic_r(v161, v201);
										v204 = lda_u32(add64(v197, splat64(48u64 as u64)), v202);
										v207 = orr_r(v200, cge_r(v193, v204));
										v208 = and_r(v161, v207);
										v209 = bic_r(v161, v208);
										v210 = bic_r(v209, v148);
										v211 = any(&v210);
										if v211 {
											'b58: {
												v259 = lda_u32(v165, v210);
												v260 = ceq_r(v259, splat(0u32 as u32));
												v261 = v260;
												v262 = and_r(v210, v261);
												v263 = any(&v262);
												if v263 {
													v271 = lda_u32(add64(a0, splat64(336u64 as u64)), v262);
													v272 = ibae4f2dfbf03480e(cx, fp.wrapping_add(1536), v262, a0, v197, v193, v271);
													v274 = bsl_r(v262, cne_r(v272, splat((0i64 as i32) as u32)), v260);
													v277 = v274;
													break 'b58;
												} else {
													v277 = v260;
													break 'b58;
												}
											}
											'b62: {
												v278 = v277;
												v279 = and_r(v210, v278);
												v280 = any(&v279);
												if v280 {
													v282 = lda_u32(v157, v279);
													sta_u32(v155, v279, v282);
													v284 = orr_r(v208, v279);
													v287 = v284;
													break 'b62;
												} else {
													v287 = v208;
													break 'b62;
												}
											}
											v288 = bic_r(v210, v287);
											v289 = bic_r(v288, v148);
											v290 = any(&v289);
											if v290 {
												'b67: {
													v293 = lda_u32(add64(a0, splat64(304u64 as u64)), v289);
													v294 = ibae4f2dfbf03480e(cx, fp.wrapping_add(1536), v289, a0, v197, v193, v293);
													v295 = cne_r(v294, splat((0i64 as i32) as u32));
													v296 = v295;
													v297 = bic_r(v289, v296);
													v298 = any(&v297);
													if v298 {
														v301 = i6772d6296f8edbfb(cx, fp.wrapping_add(1536), v297, a0, v197, v193);
														v302 = bsl_r(v297, v301, v295);
														v305 = v302;
														break 'b67;
													} else {
														v305 = v295;
														break 'b67;
													}
												}
												'b72: {
													v306 = v305;
													v307 = and_r(v289, v306);
													v308 = any(&v307);
													if v308 {
														'b73: {
															v311 = lda_u64(add64(v197, splat64(72u64 as u64)), v307);
															v313 = ne64(v311, splat64(0u64 as u64));
															v314 = and_r(v307, v313);
															v315 = any(&v314);
															if v315 {
																{ let mut b = bits(&v314); if b != 0 { let a = l64(add64(v311, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																break 'b73;
															} else {
																break 'b73;
															}
														}
														v327 = orr_r(v287, v307);
														v318 = v327;
														break 'b72;
													} else {
														v318 = v287;
														break 'b72;
													}
												}
												v319 = bic_r(v289, v318);
												v320 = bic_r(v319, v148);
												v321 = any(&v320);
												if v321 {
													'b80: {
														v330 = lda_u32(add64(a0, splat64(308u64 as u64)), v320);
														v332 = lda_u32(add64(a0, splat64(312u64 as u64)), v320);
														v333 = ib89ec2f80d7a298e(cx, fp.wrapping_add(1536), v320, a0, v330, v332, v197, v193);
														v334 = v333;
														v335 = and_r(v320, v334);
														v336 = any(&v335);
														if v336 {
															'b81: {
																v340 = lda_u64(add64(v197, splat64(72u64 as u64)), v335);
																v342 = ne64(v340, splat64(0u64 as u64));
																v343 = and_r(v335, v342);
																v344 = any(&v343);
																if v344 {
																	{ let mut b = bits(&v343); if b != 0 { let a = l64(add64(v340, splat64(4u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
																	break 'b81;
																} else {
																	break 'b81;
																}
															}
															v357 = bsl_r(v335, v193, v149);
															v358 = orr_r(v148, v335);
															(v347, v348) = (v358, v357);
															break 'b80;
														} else {
															(v347, v348) = (v148, v149);
															break 'b80;
														}
													}
													v349 = bic_r(v320, v318);
													v350 = bic_r(v349, v347);
													v351 = any(&v350);
													if v351 {
														v361 = lda_u64(add64(v197, splat64(72u64 as u64)), v350);
														v363 = ne64(v361, splat64(0u64 as u64));
														v364 = and_r(v350, v363);
														v365 = any(&v364);
														if v365 {
															{ let mut b = bits(&v364); if b != 0 { let a = l64(add64(v361, splat64(8u64 as u64))); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
															(v266, v267) = (v347, v348);
															break 'b54;
														} else {
															(v266, v267) = (v347, v348);
															break 'b54;
														}
													} else {
														(v266, v267) = (v347, v348);
														break 'b54;
													}
												} else {
													(v266, v267) = (v148, v149);
													break 'b54;
												}
											} else {
												(v266, v267) = (v148, v149);
												break 'b54;
											}
										} else {
											(v266, v267) = (v148, v149);
											break 'b54;
										}
									}
									v268 = bic_r(v161, v266);
									(v147, v148, v149) = (v268, v266, v267);
									continue 'l13;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v152 = bic_r(v40, v148);
						v153 = any(&v152);
						if v153 {
							v372 = add64(a0, splat64(316u64 as u64));
							v373 = lda_u32(v372, v152);
							v375 = ceq_r(v373, splat(4294967295u32 as u32));
							v376 = and_r(v152, v375);
							v377 = bsl_r(v376, splat(4294967295u32 as u32), v149);
							v378 = orr_r(v148, v376);
							v379 = bic_r(v152, v378);
							v380 = any(&v379);
							if v380 {
								v383 = lda_u32(v372, v379);
								i719ccacbb9fcdee0(cx, fp.wrapping_add(1536), v379, a0, v383);
								(v142, v143) = (v378, v377);
								break 'b14;
							} else {
								(v142, v143) = (v378, v377);
								break 'b14;
							}
						} else {
							(v142, v143) = (v148, v149);
							break 'b14;
						}
					}
				} else {
					(v142, v143) = (v36, v37);
					break 'b14;
				}
			}
			v144 = bic_r(v31, v142);
			v145 = any(&v144);
			if v145 {
				(v31, v32, v33) = (v144, v142, v143);
				continue 'l1;
			} else {
				return v143;
			}
		}
	}
}

