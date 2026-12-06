//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `enc_open`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic728f4dcf44e20da(cx: Cx, k: R<2>, a0: R<4>, a1: u64, a2: u32, a3: u64) -> R<2> {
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
		v31 = lda_u32(add64(v29, splat64(0u64 as u64)), v3);
		v33 = cgt_r(v31, splat(1u32 as u32));
		v34 = bic_r(v3, v33);
		v35 = bsl_r(v34, splat(1u32 as u32), v31);
		v36 = lda_u64(v28, v3);
		v38 = lda_u32(add64(v36, splat64(12u64 as u64)), v3);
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
			v58 = iad05500c78143b95(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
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
						{ let i = words2(v94); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v98 = add_r(v58, splat(4u32 as u32));
						{ let i = words2(v98); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v138 = iad05500c78143b95(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, a3, 1u32, v137, 8u32);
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
													i45e27c0591ea18b7(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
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
								iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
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
				v190 = fla((cx.fp as u64).wrapping_add(8448), 216);
				v191 = (l64(a0)[first(&v52) & 7] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i949b3acaaca5da10(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
					v201 = fla((cx.fp as u64).wrapping_add(33280), 216);
					cpyb((cx.fp as u64).wrapping_add(8448), (cx.fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					i414158fc463613ce(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, v191);
					v205 = (cx.fp as u64).wrapping_add(33280);
					cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 216), [(v205 as u64); 8], &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((cx.fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = iad05500c78143b95(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i5a527464bdf9a12b(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v217, 8u32);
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
							{ let i = words2(v279); stj_u32(v228, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v283 = add_r(v214, splat(4u32 as u32));
							{ let i = words2(v283); stj_u32(v228, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v287 = add_r(v214, splat(8u32 as u32));
							{ let i = words2(v287); stj_u32(v228, v278, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												v363 = idd7b52ba479b4259(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v353, v362, splat(v338 as u32));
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
									{ let i = words2(v341); stj_u32(v228, v209, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									iab1bd1be48aa0dda(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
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

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic72e657a63ce464e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v17: R<2>;
	let mut v48: R<2>;
	let mut v60: bool;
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
	let mut v104: R<2>;
	let mut v109: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<2>;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v133: R<2>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<2>;
	let mut v175: u32;
	let mut v179: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: u64;
	let mut v185: u32;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v195: u32;
	let mut v196: u64;
	let mut v197: u64;
	let mut v199: u64;
	let mut v203: u32;
	let mut v204: u32;
	let mut v208: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: u32;
	let mut v225: u64;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v248: R<2>;
	let mut v333: u64;
	let mut v336: R<2>;
	let mut v338: R<4>;
	let mut v340: R<2>;
	let mut v343: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v344: bool;
	let mut v254: R<2>;
	let mut v255: u32;
	let mut v257: u32;
	let mut v259: u32;
	let mut v260: u32;
	let mut v262: R<2>;
	let mut v271: R<2>;
	let mut v272: u32;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v346: R<2>;
	let mut v348: R<2>;
	let mut v350: u32;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v363: R<2>;
	let mut v273: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v269: bool;
	let mut v369: u64;
	let mut v372: R<2>;
	let mut v374: R<4>;
	let mut v375: R<4>;
	let mut v378: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v367: bool;
	let mut v278: R<2>;
	let mut v281: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: bool;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: bool;
	let mut v511: u32;
	let mut v515: R<2>;
	let mut v288: u32;
	let mut v289: R<2>;
	let mut v291: R<4>;
	let mut v292: R<4>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v393: bool;
	let mut v298: u32;
	let mut v319: u32;
	let mut v396: R<4>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v414: bool;
	let mut v409: bool;
	let mut v417: R<2>;
	let mut v418: R<2>;
	let mut v419: R<2>;
	let mut v420: bool;
	let mut v423: R<2>;
	let mut v480: R<2>;
	let mut v481: R<2>;
	let mut v482: R<2>;
	let mut v483: bool;
	let mut v426: R<4>;
	let mut v431: R<2>;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v437: R<2>;
	let mut v440: R<2>;
	let mut v424: bool;
	let mut v486: R<2>;
	let mut v489: R<2>;
	let mut v490: R<4>;
	let mut v495: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v505: R<2>;
	let mut v508: R<2>;
	let mut v441: R<2>;
	let mut v444: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v509: R<2>;
	let mut v450: R<4>;
	let mut v452: R<4>;
	let mut v454: R<4>;
	let mut v455: R<4>;
	let mut v456: R<2>;
	let mut v461: R<2>;
	let mut v462: R<4>;
	let mut v464: R<2>;
	let mut v466: R<4>;
	let mut v472: R<2>;
	let mut v474: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 2]);
	v60 = false;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(50688);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v17, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v17, v111);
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
		v122 = and_r(v17, v121);
		v123 = bic_r(v17, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				'b17: {
					v171 = (((v93 as u64)) as *const u32).read_unaligned();
					v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v174 = if93b3ad50496045c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v175 = (((v153 as u64)) as *const u32).read_unaligned();
					v179 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v175 as u32), v104), splat(0u32 as u32))));
					v182 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v179), 1);
					v183 = i66f0d16b01f4045c(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v182, v171);
					v184 = v152.wrapping_add(320u64);
					v185 = (((v184 as u64)) as *const u32).read_unaligned();
					v186 = v185.wrapping_sub(1u32);
					v187 = (cx.fp as u64).wrapping_add(22784);
					v189 = (((v90.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v190 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v189);
					v192 = (((v90.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v193 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v192);
					v195 = (((v90.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v196 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v195);
					v197 = (cx.fp as u64).wrapping_add(24576);
					ifa8d67ca11f4601d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v90, v190, v193, 5u32, v173, 2u32, v196);
					v199 = (cx.fp as u64).wrapping_add(37376);
					core::ptr::copy((v199 as u64) as *const u8, (v197 as u64) as *mut u8, 56);
					core::ptr::copy((v197 as u64) as *const u8, (v187 as u64) as *mut u8, 56);
					v203 = (((v197.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v204 = (((v153 as u64)) as *const u32).read_unaligned();
					v208 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v204 as u32), v104), splat(2u32 as u32))));
					v211 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v167, v208), 1);
					v212 = v211;
					v213 = i479612f1637a5b49(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171);
					v214 = cne_r(v213, splat(4294967295u32 as u32));
					v215 = i9879ebed1b65d3c5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v137, v146, v149, v104, v171, v173);
					v216 = ie3fad5dad568405d(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v167, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215);
					v217 = and_r(v216, splat(v186 as u32));
					if v168 {
						if ((0u32 <= v186)) {
							(v220, v221, v222, v223, v224) = (v167, v217, splat(if false { u32::MAX } else { 0 }), v48, 0u32);
							'l18: loop {
								'b25: {
									v225 = v152.wrapping_add(384u64);
									v226 = mul_r(splat(16u32 as u32), v221);
									v228 = add64(splat64(v225 as u64), cat_w(v226, R([vdupq_n_u32(0); 2])));
									v229 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v220); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
									v231 = ceq_r(v229, splat(0u32 as u32));
									v232 = and_r(v220, v231);
									v233 = any(&v232);
									if v233 {
										v244 = { let a = at(0u64.wrapping_add((v225 as u64)), v226, 1); let xs = words2(splat(0u32 as u32)); let ys = words2(add_r(v104, splat(1u32 as u32))); let b = bits(&v232); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
										v245 = bsl_r(v232, v244, v229);
										v248 = v245;
										break 'b25;
									} else {
										v248 = v229;
										break 'b25;
									}
								}
								'b32: {
									v250 = ceq_r(v248, splat(0u32 as u32));
									v251 = and_r(v220, v250);
									v252 = any(&v251);
									if v252 {
										v254 = bsl_r(v251, splat(if true { u32::MAX } else { 0 }), v222);
										v255 = (((v184 as u64)) as *const u32).read_unaligned();
										v257 = 384u32.wrapping_add(16u32.wrapping_mul(v255));
										v259 = (((v152.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v260 = 8u32.wrapping_mul(v259);
										v262 = add_r(splat(v257 as u32), mul_r(splat(v260 as u32), v221));
										(v271, v272) = (v251, 0u32);
										'l31: loop {
											'b45: {
												v273 = any(&v271);
												if v273 {
													v278 = add_r(v183, splat(8u32 as u32));
													v281 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v271, v278), 1);
													v283 = clt_r(splat(v272 as u32), v281);
													v284 = and_r(v271, v283);
													v285 = any(&v284);
													if v285 {
														v288 = 8u32.wrapping_mul(v272);
														v289 = add_r(v262, splat(v288 as u32));
														v291 = add64(splat64(v152 as u64), cat_w(v289, R([vdupq_n_u32(0); 2])));
														v292 = i98dfab0e79b5b8b5(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v284, v76, v137, v140, v143, v146, v187, v149, v104, v183, v272);
														{ let i = words2(v289); stj_u64(v284, v292, |j| ((0u64.wrapping_add((v152 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v294 = bic_r(v284, v166);
														v295 = any(&v294);
														if v295 {
															v298 = v272.wrapping_add(1u32);
															(v271, v272) = (v294, v298);
															continue 'l31;
														} else {
															break 'b45;
														}
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											v275 = bic_r(v251, v166);
											v276 = orr_r(v223, v275);
											(v265, v266) = (v276, v254);
											break 'b32;
										}
									} else {
										(v265, v266) = (v223, v222);
										break 'b32;
									}
								}
								'b46: {
									v267 = bic_r(v220, v265);
									v268 = bic_r(v267, v166);
									v269 = any(&v268);
									if v269 {
										v302 = ic0620847a7fa0d7f(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v268, v76, v137, v140, v143, v146, v187, v149, v104, v183, v215, sub_r(v248, splat(1u32 as u32)), v171, v173);
										v303 = v302;
										v304 = and_r(v268, v303);
										v305 = orr_r(v265, v304);
										v306 = bic_r(v268, v305);
										v307 = bic_r(v306, v166);
										v310 = bsl_r(v307, and_r(add_r(v221, splat(1u32 as u32)), splat(v186 as u32)), v221);
										(v313, v314) = (v305, v310);
										break 'b46;
									} else {
										(v313, v314) = (v265, v221);
										break 'b46;
									}
								}
								v315 = bic_r(v220, v313);
								v316 = bic_r(v315, v166);
								v317 = any(&v316);
								if v317 {
									v319 = v224.wrapping_add(1u32);
									if v317 {
										if ((v319 <= v186)) {
											(v220, v221, v222, v223, v224) = (v316, v314, v266, v313, v319);
											continue 'l18;
										} else {
											(v235, v236) = (v314, v266);
											break 'b17;
										}
									} else {
										(v235, v236) = (v314, v266);
										break 'b17;
									}
								} else {
									(v235, v236) = (v314, v266);
									break 'b17;
								}
							}
						} else {
							(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
							break 'b17;
						}
					} else {
						(v235, v236) = (v217, splat(if false { u32::MAX } else { 0 }));
						break 'b17;
					}
				}
				if v168 {
					'b26: {
						v327 = v214;
						v328 = and_r(v167, v327);
						v329 = bic_r(v167, v327);
						v330 = any(&v328);
						if v330 {
							v333 = v152.wrapping_add(384u64);
							v336 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(1u32 as u32)));
							v338 = add64(splat64(v333 as u64), cat_w(v336, R([vdupq_n_u32(0); 2])));
							{ let a = at(0u64.wrapping_add((v333 as u64)), v336, 1); let xs = words2(v212); let ys = [0; 8]; let b = bits(&v328); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v343 = v236;
							break 'b26;
						} else {
							v343 = splat(if v60 { u32::MAX } else { 0 });
							break 'b26;
						}
					}
					'b35: {
						v344 = any(&v329);
						if v344 {
							'b40: {
								v346 = and_r(v215, splat(2147483647u32 as u32));
								v348 = add_r(splat(v173.wrapping_mul(8u32) as u32), v346);
								v350 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v353 = add_r(add_r(splat(v350 as u32), mul_r(splat(128u32 as u32), v348)), splat(8u32 as u32));
								v356 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v329, v353), 1);
								v357 = cne_r(v356, splat(0u32 as u32));
								v358 = v357;
								v359 = and_r(v329, v358);
								v360 = any(&v359);
								if v360 {
									v369 = v152.wrapping_add(384u64);
									v372 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v235), splat(2u32 as u32)));
									v374 = add64(splat64(v369 as u64), cat_w(v372, R([vdupq_n_u32(0); 2])));
									v375 = ic61ab5750345f0a2(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v359, v76, v137, v146, v187, v149, v104);
									{ let a = at(0u64.wrapping_add((v369 as u64)), v372, 1); let xs = words2(sub_r(splat(4294967295u32 as u32), (lo::<2, 4>(v375)))); let ys = [0; 8]; let b = bits(&v359); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs2(o) };
									break 'b40;
								} else {
									break 'b40;
								}
							}
							v382 = ceq_r(v236, R([vdupq_n_u32(0); 2]));
							v383 = and_r(v329, v382);
							v384 = bic_r(v329, v382);
							v385 = bsl_r(v383, splat(if false { u32::MAX } else { 0 }), v343);
							v386 = any(&v384);
							if v386 {
								'b59: {
									v390 = and_r(v357, splat(if ((v203 != 0u32)) { u32::MAX } else { 0 }));
									v391 = and_r(v384, v390);
									v392 = bic_r(v384, v390);
									v393 = any(&v391);
									if v393 {
										v396 = fla((cx.fp as u64).wrapping_add(28416), 128);
										v397 = idbb22c6ccab068e3(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v137 as u64), splat64(v140 as u64), splat64(v143 as u64), splat64(v146 as u64), splat64(v187 as u64), splat64(v149 as u64), v104, v183, v396);
										v398 = ic207e02404a15b91(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v391, splat64(v76 as u64), splat64(v146 as u64), splat64(v187 as u64), v346, v396, v397);
										v400 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
										v401 = and_r(v391, v400);
										v402 = bic_r(v391, v400);
										v403 = ceq_r(v398, splat(0u32 as u32));
										v404 = bsl_r(v401, v403, v385);
										v405 = any(&v402);
										if v405 {
											'b68: {
												v411 = v403;
												v412 = and_r(v402, v411);
												v413 = bic_r(v402, v411);
												v414 = any(&v412);
												if v414 {
													'b71: {
														v417 = ceq_r(v174, splat(4294967295u32 as u32));
														v418 = v417;
														v419 = bic_r(v412, v418);
														v420 = any(&v419);
														if v420 {
															v426 = fla((cx.fp as u64).wrapping_add(33792), 176);
															cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v419, 176);
															v431 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
															v434 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v419, v431), 1);
															v435 = i5280f16599d97edd(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v419, v426, splat64(v152 as u64), v235, v397, v434);
															v437 = bsl_r(v419, ceq_r(v435, splat(4294967295u32 as u32)), v417);
															v440 = v437;
															break 'b71;
														} else {
															v440 = v417;
															break 'b71;
														}
													}
													v441 = bsl_r(v412, v440, v404);
													v423 = v441;
													break 'b68;
												} else {
													v423 = v404;
													break 'b68;
												}
											}
											v424 = any(&v413);
											if v424 {
												'b77: {
													v444 = ceq_r(and_r(v398, splat(2147483648u32 as u32)), splat(0u32 as u32));
													v445 = v444;
													v446 = and_r(v413, v445);
													v447 = any(&v446);
													if v447 {
														v450 = fla((cx.fp as u64).wrapping_add(33792), 176);
														cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v446, 176);
														v452 = fla((cx.fp as u64).wrapping_add(39424), 56);
														cpy(at((cx.fp as u64).wrapping_add(39424), iota(0), 56), [(v187 as u64); 8], &v446, 56);
														v454 = ld_u64(((cx.fp as u64).wrapping_add(39424)) as *const u8, iota(0), 56);
														v455 = fla((cx.fp as u64).wrapping_add(39456), 56);
														v456 = ld_u32(((cx.fp as u64).wrapping_add(39456)) as *const u8, iota(0), 56);
														v461 = lda_u32(add64(v454, mul64(cat_w(add_r(v456, v346), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v446);
														v462 = i0c0edd6368663eca(Cx { fp: cx.fp.wrapping_add(41984), ..cx }, v446, v450, v461);
														v464 = sub_r(and_r(v398, splat(268435455u32 as u32)), splat(1u32 as u32));
														v466 = lda_u64(add64(v462, splat64(600u64 as u64)), v446);
														v472 = lda_u32(add64(v462, add64(v466, cat_w(mul_r(splat(4u32 as u32), v464), R([vdupq_n_u32(0); 2])))), v446);
														v474 = bsl_r(v446, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v472.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v444);
														v477 = v474;
														break 'b77;
													} else {
														v477 = v444;
														break 'b77;
													}
												}
												v478 = bsl_r(v413, v477, v423);
												v408 = v478;
												break 'b59;
											} else {
												v408 = v423;
												break 'b59;
											}
										} else {
											v408 = v404;
											break 'b59;
										}
									} else {
										v408 = v385;
										break 'b59;
									}
								}
								v409 = any(&v392);
								if v409 {
									'b74: {
										v480 = ceq_r(v174, splat(4294967295u32 as u32));
										v481 = v480;
										v482 = bic_r(v392, v481);
										v483 = any(&v482);
										if v483 {
											v486 = add_r(v183, splat(8u32 as u32));
											v489 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v482, v486), 1);
											v490 = fla((cx.fp as u64).wrapping_add(33792), 176);
											cpy(at((cx.fp as u64).wrapping_add(33792), iota(0), 176), [(v76 as u64); 8], &v482, 176);
											v495 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v174), splat(2u32 as u32))));
											v498 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v482, v495), 1);
											v499 = i5280f16599d97edd(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v482, v490, splat64(v152 as u64), v235, v489, v498);
											v500 = cne_r(v499, splat(4294967295u32 as u32));
											v501 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v212.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v502 = and_r(v500, splat(1));
											v505 = bsl_r(v482, ceq_r(v502, and_r(v501, splat(1))), v480);
											v508 = v505;
											break 'b74;
										} else {
											v508 = v480;
											break 'b74;
										}
									}
									v509 = bsl_r(v392, v508, v408);
									v363 = v509;
									break 'b35;
								} else {
									v363 = v408;
									break 'b35;
								}
							} else {
								v363 = v385;
								break 'b35;
							}
						} else {
							v363 = v343;
							break 'b35;
						}
					}
					v365 = ceq_r(v363, R([vdupq_n_u32(0); 2]));
					v366 = and_r(v167, v365);
					v367 = any(&v366);
					if v367 {
						v511 = (((v153 as u64)) as *const u32).read_unaligned();
						v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v511 as u32), v104), splat(3u32 as u32))));
						{ let i = words2(v515); stj_u32(v366, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v149 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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

/// `po_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic73dd1e7b03c9731(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = i3f2b7ee449f960ab(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v10 as u64), splat64(v12 as u64), a2);
	v16 = i9bea87cd6bbac53e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v14, v15);
	v17 = fla((cx.fp as u64).wrapping_add(24320), 80);
	i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v16);
	v19 = fla((cx.fp as u64).wrapping_add(36352), 80);
	cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
	v21 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v17, v15, splat(2u32 as u32));
	v22 = i9bea87cd6bbac53e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v14, v15);
	i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v22);
	cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
	v25 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v17, v15, splat(3u32 as u32));
	v26 = i77dcd96d07a704d9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v10 as u64), splat64(v12 as u64), v21, v25);
	return v26;
}

/// `drop_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic7bf5da938db672e(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: u64, a4: R<2>, a5: i32) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: u32;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v79: bool;
	let mut v47: R<4>;
	let mut v51: R<4>;
	let mut v97: R<2>;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<4>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v65: bool;
	let mut v81: R<2>;
	let mut v82: u32;
	let mut v83: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v67: u32;
	let mut v84: R<4>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: R<4>;
	let mut v88: R<2>;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v148: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v152: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v178: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<4>;
	let mut v129: R<4>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v185: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v138: R<2>;
	let mut v140: u32;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v211: R<2>;
	let mut v212: u32;
	let mut v213: bool;
	let mut v209: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: bool;
	let mut v215: R<2>;
	let mut v217: u64;
	let mut v218: R<2>;
	let mut v241: u32;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v19 = 0u32;
		v20 = (l64(a0)[first(&v3) & 7] as u64);
		v22 = eq64(a0, splat64(v20 as u64));
		v23 = bic_r(v3, v22);
		v24 = any(&v23);
		if v24 {
			'b7: {
				v26 = (0u32 < a1);
				if v26 {
					v32 = 0u32;
					'l6: loop {
						'b12: {
							v33 = fla((cx.fp as u64).wrapping_add(18944), 8);
							v34 = (v32 as u64);
							v36 = add64(a0, splat64(v34.wrapping_mul(80u64) as u64));
							v37 = fla((cx.fp as u64).wrapping_add(19200), 8);
							v38 = (l64(v36)[first(&v3) & 7] as u64);
							v40 = eq64(v36, splat64(v38 as u64));
							v41 = bic_r(v3, v40);
							v42 = any(&v41);
							if v42 {
								i920347dcbc55b68d(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v36, a2);
								v47 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							} else {
								ica61a04320ee2fa0(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v3, v38, a2);
								v51 = fla((cx.fp as u64).wrapping_add(23552), 8);
								cpyb((cx.fp as u64).wrapping_add(19200), (cx.fp as u64).wrapping_add(23552), &v3, 8);
								break 'b12;
							}
						}
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19200), &v3, 8);
						v55 = fla((cx.fp as u64).wrapping_add(1536), 260);
						v56 = v34.wrapping_mul(4u64);
						v57 = add64(v55, splat64(v56 as u64));
						v58 = ld_u32(((cx.fp as u64).wrapping_add(18944)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v3, v58, |j| (((cx.fp as u64).wrapping_add(1536).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v60 = fla((cx.fp as u64).wrapping_add(9984), 260);
						v61 = add64(v60, splat64(v56 as u64));
						v62 = fla((cx.fp as u64).wrapping_add(18948), 8);
						v63 = ld_u32(((cx.fp as u64).wrapping_add(18948)) as *const u8, iota(0), 8);
						{ let i = words2(iota(0)); stj_u32(v3, v63, |j| (((cx.fp as u64).wrapping_add(9984).wrapping_add((v56 as u64))).wrapping_add(i[j] as u64 * 260)) as *mut u8); }
						v65 = any(&v3);
						if v65 {
							v67 = v32.wrapping_add(1u32);
							if v65 {
								if ((v67 < a1)) {
									v32 = v67;
									continue 'l6;
								} else {
									(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
									break 'b7;
								}
							} else {
								(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
								break 'b7;
							}
						} else {
							(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
							break 'b7;
						}
					}
				} else {
					(v75, v76, v77, v78) = (v3, v10, splat(0u32 as u32), splat(v19 as u32));
					break 'b7;
				}
			}
			'l7: loop {
				'b15: {
					v79 = any(&v75);
					if v79 {
						if v26 {
							(v81, v82, v83) = (v75, 0u32, splat(4294967295u32 as u32));
							'l18: loop {
								'b32: {
									v84 = fla((cx.fp as u64).wrapping_add(1536), 260);
									v85 = (v82 as u64);
									v86 = v85.wrapping_mul(4u64);
									v87 = add64(v84, splat64(v86 as u64));
									v88 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v89 = fla((cx.fp as u64).wrapping_add(9984), 260);
									v91 = ld_u32(((cx.fp as u64).wrapping_add(9984).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
									v92 = clt_r(v88, v91);
									v93 = v92;
									v94 = and_r(v81, v93);
									v95 = any(&v94);
									if v95 {
										'b38: {
											v111 = ceq_r(v83, splat(4294967295u32 as u32));
											v112 = v111;
											v113 = bic_r(v94, v112);
											v114 = any(&v113);
											if v114 {
												v125 = add64(a0, splat64(v85.wrapping_mul(80u64) as u64));
												v126 = ld_u32(((cx.fp as u64).wrapping_add(1536).wrapping_add((v86 as u64))) as *const u8, iota(0), 260);
												v127 = cat_w(v83, R([vdupq_n_u32(0); 2]));
												v129 = add64(a0, mul64(v127, splat64(80u64 as u64)));
												v132 = lda_u32(add64(v84, mul64(v127, splat64(4u64 as u64))), v113);
												v133 = i4d546d7dc197f7e7(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v113, v125, v126, v129, v132);
												v134 = bsl_r(v113, v133, v111);
												v137 = v134;
												break 'b38;
											} else {
												v137 = v111;
												break 'b38;
											}
										}
										v138 = bsl_r(v94, v137, v92);
										v117 = v138;
										break 'b32;
									} else {
										v117 = v92;
										break 'b32;
									}
								}
								v118 = v117;
								v119 = and_r(v81, v118);
								v120 = bsl_r(v119, splat(v82 as u32), v83);
								v121 = bic_r(v81, v76);
								v122 = any(&v121);
								if v122 {
									v140 = v82.wrapping_add(1u32);
									if v122 {
										if ((v140 < a1)) {
											(v81, v82, v83) = (v121, v140, v120);
											continue 'l18;
										} else {
											v97 = v120;
											break 'b15;
										}
									} else {
										v97 = v120;
										break 'b15;
									}
								} else {
									v97 = v120;
									break 'b15;
								}
							}
						} else {
							v97 = splat(4294967295u32 as u32);
							break 'b15;
						}
					} else {
						v97 = splat(4294967295u32 as u32);
						break 'b15;
					}
				}
				'b27: {
					v98 = bic_r(v75, v76);
					v100 = ceq_r(v97, splat(4294967295u32 as u32));
					v101 = and_r(v98, v100);
					v102 = bsl_r(v101, v77, v78);
					v103 = orr_r(v76, v101);
					v104 = bic_r(v98, v103);
					v105 = any(&v104);
					if v105 {
						'b35: {
							v148 = fla((cx.fp as u64).wrapping_add(1536), 260);
							v149 = cat_w(v97, R([vdupq_n_u32(0); 2]));
							v151 = add64(v148, mul64(v149, splat64(4u64 as u64)));
							v152 = lda_u32(v151, v104);
							sta_u32(v151, v104, add_r(v152, splat(1u32 as u32)));
							v156 = add64(a0, mul64(v149, splat64(80u64 as u64)));
							v158 = cne_r(lda_u8(add64(v156, splat64(64u64 as u64)), v104), R([vdupq_n_u32(0); 2]));
							v159 = v158;
							v160 = and_r(v104, v159);
							v161 = any(&v160);
							if v161 {
								'b41: {
									v168 = fla((cx.fp as u64).wrapping_add(19968), 80);
									cpy(at((cx.fp as u64).wrapping_add(19968), iota(0), 80), l64(v156), &v160, 80);
									v170 = fla((cx.fp as u64).wrapping_add(20028), 80);
									v171 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
									v173 = ceq_r(v171, splat(4294967295u32 as u32));
									v174 = bic_r(v160, v173);
									v175 = any(&v174);
									if v175 {
										v185 = ld_u32(((cx.fp as u64).wrapping_add(20028)) as *const u8, iota(0), 80);
										v186 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v174, v168, v152, v185);
										v187 = bsl_w(v174, v186, splat64((0i64 as i64) as u64));
										v190 = v187;
										break 'b41;
									} else {
										v190 = splat64((0i64 as i64) as u64);
										break 'b41;
									}
								}
								v192 = bsl_r(v160, ne64(v190, a2), v158);
								v178 = v192;
								break 'b35;
							} else {
								v178 = v158;
								break 'b35;
							}
						}
						v179 = v178;
						v180 = and_r(v104, v179);
						v181 = bic_r(v104, v180);
						v182 = bic_r(v181, v103);
						v183 = any(&v182);
						if v183 {
							v194 = ie3de365758ba2d5a(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v182, a0, v97, a2, v152);
							v195 = v194;
							v196 = and_r(v182, v195);
							v197 = orr_r(v180, v196);
							v198 = bic_r(v182, v197);
							v199 = bic_r(v198, v103);
							v200 = any(&v199);
							if v200 {
								'b53: {
									if ((a3 != 0u64)) {
										(v211, v212) = (v199, 0u32);
										'l52: loop {
											'b58: {
												v213 = any(&v211);
												if v213 {
													v227 = lda_u32(add64(v156, splat64(56u64 as u64)), v211);
													v229 = clt_r(splat(v212 as u32), v227);
													v230 = and_r(v211, v229);
													v231 = any(&v230);
													if v231 {
														v234 = add_r(a4, v77);
														v235 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, v156, v152, splat(v212 as u32));
														i3d21a24947d8d024(Cx { fp: cx.fp.wrapping_add(19968), ..cx }, v230, a3, v234, v212, v235);
														v237 = bic_r(v230, v103);
														v238 = any(&v237);
														if v238 {
															v241 = v212.wrapping_add(1u32);
															(v211, v212) = (v237, v241);
															continue 'l52;
														} else {
															break 'b58;
														}
													} else {
														break 'b58;
													}
												} else {
													break 'b58;
												}
											}
											v215 = add_r(a4, v77);
											v217 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
											v218 = mul_r(splat(4u32 as u32), v215);
											{ let i = words2(v218); stj_u32(v199, splat(a5 as u32), |j| ((0u64.wrapping_add((v217 as u64)).wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											iabbda8f7fff373a8(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v199, a3, v215, a5);
											break 'b53;
										}
									} else {
										break 'b53;
									}
								}
								v209 = bsl_r(v199, add_r(v77, splat(1u32 as u32)), v77);
								v164 = v209;
								break 'b27;
							} else {
								v164 = v77;
								break 'b27;
							}
						} else {
							v164 = v77;
							break 'b27;
						}
					} else {
						v164 = v77;
						break 'b27;
					}
				}
				v165 = bic_r(v75, v103);
				v166 = any(&v165);
				if v166 {
					(v75, v76, v77, v78) = (v165, v103, v164, v102);
					continue 'l7;
				} else {
					v30 = v102;
					break 'b5;
				}
			}
		} else {
			v28 = i1e7d4a08428b0bb3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v20, a1, a2, a3, a4, a5);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `enc_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic80de565a557fce3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> bool {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: u32;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i72f2f749e911b8f2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i72f2f749e911b8f2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v102 = true;
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i3211ef578d1eca71(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			if ((v99 == 4294967295u32)) {
				v102 = false;
				break 'b3;
			} else {
				i72f2f749e911b8f2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, v99, v95, 8u32);
				i6a72e6060fd78ebd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v102 = true;
					break 'b3;
				} else {
					i72f2f749e911b8f2(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, v99.wrapping_add(8u32.wrapping_mul(v95)), v96, 8u32);
					i6a72e6060fd78ebd(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a1, a2, v96, 1u32, a4, a5, a6, a7);
					v102 = true;
					break 'b3;
				}
			}
		}
	}
	return v102;
}

/// `merge_encsum_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic82ee6b68f34023f(cx: Cx) {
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
	i52804ae4c0bf7fe8(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic83bcdeb049d9f01(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: i64;
	let mut v12: i64;
	let mut v14: u32;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	v0 = k;
	v10 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
	v12 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
	v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v15 = i52316576a9f0c3c1(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v10 as u64), splat64(v12 as u64), a2);
	v16 = i9bea87cd6bbac53e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v14, v15);
	v17 = fla((cx.fp as u64).wrapping_add(24320), 80);
	i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v16);
	v19 = fla((cx.fp as u64).wrapping_add(36352), 80);
	cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
	v21 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v17, v15, splat(2u32 as u32));
	v22 = i9bea87cd6bbac53e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v14, v15);
	i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, a0, v22);
	cpyb((cx.fp as u64).wrapping_add(24320), (cx.fp as u64).wrapping_add(36352), &v0, 80);
	v25 = i5c34867c4219767c(Cx { fp: cx.fp.wrapping_add(27648), ..cx }, v0, v17, v15, splat(3u32 as u32));
	v26 = i77dcd96d07a704d9(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v0, a0, splat64(v10 as u64), splat64(v12 as u64), v21, v25);
	return v26;
}

/// `clif_bloom_hash`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic847bfa09397d346(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<4> {
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	v9 = lo::<2, 4>(a2);
	v11 = lo::<2, 4>(shr64(a2, (32u64 as u32) % 64));
	v14 = eor_r(v9, mul_r(v11, splat(((18446744072069020081u64 as u32)) as u32)));
	v16 = eor_r(v14, R(core::array::from_fn(|r| vshlq_u32(v14.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v18 = mul_r(v16, splat(((18446744071661406827u64 as u32)) as u32));
	v20 = eor_r(v18, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
	v22 = mul_r(v20, splat(((18446744072681074229u64 as u32)) as u32));
	v24 = eor_r(v22, R(core::array::from_fn(|r| vshlq_u32(v22.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
	v25 = mul_r(v24, splat(668265263u32 as u32));
	v27 = eor_r(v25, R(core::array::from_fn(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	v28 = cat_w(v24, R([vdupq_n_u32(0); 2]));
	return orr_r(shl64(cat_w(v27, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64), v28);
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic8505738756499af(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v130: u32;
	let mut v131: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v143: R<2>;
	let mut v144: u32;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v159: u32;
	let mut v166: u32;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v196: u32;
	let mut v186: R<2>;
	let mut v190: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v207: u32;
	let mut v202: u32;
	let mut v203: u64;
	let mut v205: u32;
	let mut v192: u32;
	let mut v208: u64;
	let mut v209: u32;
	let mut v210: u64;
	let mut v212: u32;
	let mut v213: u32;
	let mut v218: u64;
	let mut v219: bool;
	let mut v228: u64;
	let mut v229: bool;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v249: R<2>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v264: u64;
	let mut v265: u32;
	let mut v272: u32;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v282: bool;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v290: u32;
	let mut v296: u64;
	let mut v301: R<2>;
	let mut v303: u32;
	let mut v309: u64;
	let mut v314: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v316: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(41984);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			v122 = cne_r(v90, splat(0u32 as u32));
			v123 = and_r(v109, v122);
			v124 = orr_r(v108, v123);
			v125 = bic_r(v109, v124);
			v126 = any(&v125);
			if v126 {
				v130 = (((v76.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v131 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v130);
				v133 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v134 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v133);
				v136 = (((v134.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v138 = (((v131.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
				v139 = 4u32.wrapping_add(v138);
				v140 = (((v79 as u64)) as *const u32).read_unaligned();
				(v143, v144, v145, v146) = (v125, 0u32, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v147 = any(&v143);
						if v147 {
							v153 = splat(if ((v144 < v136)) { u32::MAX } else { 0 });
							v154 = and_r(v143, v153);
							v155 = any(&v154);
							if v155 {
								'b25: {
									v159 = (((v134.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v166 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v159.wrapping_mul(v144).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v169 = splat(if ((v166.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
									v170 = and_r(v154, v169);
									v171 = bic_r(v154, v170);
									v172 = bic_r(v171, v124);
									v173 = any(&v172);
									if v173 {
										v176 = icee40999488831e1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v172, v131, v134, v144, v140);
										if v176 {
											v186 = bsl_r(v172, add_r(v145, splat(((v166 & 268435455u32)) as u32)), v145);
											(v179, v180) = (v186, v146);
											break 'b25;
										} else {
											v190 = bsl_r(v172, add_r(v146, splat(((v166 & 268435455u32)) as u32)), v146);
											(v179, v180) = (v145, v190);
											break 'b25;
										}
									} else {
										(v179, v180) = (v145, v146);
										break 'b25;
									}
								}
								v181 = bic_r(v154, v124);
								v182 = any(&v181);
								if v182 {
									v192 = v144.wrapping_add(1u32);
									(v143, v144, v145, v146) = (v181, v192, v179, v180);
									continue 'l13;
								} else {
									(v149, v150) = (v180, v179);
									break 'b18;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b18;
							}
						} else {
							(v149, v150) = (v146, v145);
							break 'b18;
						}
					}
					if v126 {
						'b30: {
							v196 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							if ((v196 != 0u32)) {
								v207 = 0u32;
								break 'b30;
							} else {
								v202 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v203 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v202);
								v205 = (((v203.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
								v207 = v205;
								break 'b30;
							}
						}
						v208 = v76.wrapping_add(28u64);
						v209 = (((v208 as u64)) as *const u32).read_unaligned();
						v210 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v209);
						v212 = (((v210.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v213 = 4u32.wrapping_mul(v139);
						v218 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v207 as u32), v149))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
						v219 = i0749433bd1feba87(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 4u32, v218);
						if ((!v219)) {
							return ;
						} else {
							if v126 {
								v228 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v213 as u32), add_r(splat(v212 as u32), v150))), R([vdupq_n_u32(0); 2])))[first(&v125) & 7] as u64);
								v229 = i0749433bd1feba87(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v87, 7u32, v228);
								if ((!v229)) {
									return ;
								} else {
									if v126 {
										v236 = (((v76.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
										v237 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v236);
										i5fb76a95c48ef339(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v131, v134, v237, v136, v140, 5u32);
										v240 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
										v241 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v240);
										v242 = (((v208 as u64)) as *const u32).read_unaligned();
										v243 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v242);
										v245 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
										v246 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v125, v62, v245);
										(v249, v250, v251, v252) = (v125, 0u32, splat(v212 as u32), splat(v207 as u32));
										'l39: loop {
											'b44: {
												v253 = any(&v249);
												if v253 {
													v259 = splat(if ((v250 < v136)) { u32::MAX } else { 0 });
													v260 = and_r(v249, v259);
													v261 = any(&v260);
													if v261 {
														'b51: {
															v264 = v134.wrapping_add(324u64);
															v265 = (((v264 as u64)) as *const u32).read_unaligned();
															v272 = (((v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v265.wrapping_mul(v250).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v275 = splat(if ((v272.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
															v276 = and_r(v260, v275);
															v277 = bic_r(v260, v276);
															v278 = bic_r(v277, v124);
															v279 = any(&v278);
															if v279 {
																v282 = icee40999488831e1(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v278, v131, v134, v250, v140);
																if v282 {
																	v290 = (((v264 as u64)) as *const u32).read_unaligned();
																	v296 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v290.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v296 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v251))[last(&v278)] as u32));
																	v301 = bsl_r(v278, add_r(v251, splat(((v272 & 268435455u32)) as u32)), v251);
																	(v285, v286) = (v301, v252);
																	break 'b51;
																} else {
																	v303 = (((v264 as u64)) as *const u32).read_unaligned();
																	v309 = v134.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v303.wrapping_mul(v250).wrapping_add(3u32))) as u64)));
																	(((v309 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(1342177280u32 as u32), v252))[last(&v278)] as u32));
																	v314 = bsl_r(v278, add_r(v252, splat(((v272 & 268435455u32)) as u32)), v252);
																	(v285, v286) = (v251, v314);
																	break 'b51;
																}
															} else {
																(v285, v286) = (v251, v252);
																break 'b51;
															}
														}
														v287 = bic_r(v260, v124);
														v288 = any(&v287);
														if v288 {
															v316 = v250.wrapping_add(1u32);
															(v249, v250, v251, v252) = (v287, v316, v285, v286);
															continue 'l39;
														} else {
															(v255, v256) = (v286, v285);
															break 'b44;
														}
													} else {
														(v255, v256) = (v252, v251);
														break 'b44;
													}
												} else {
													(v255, v256) = (v252, v251);
													break 'b44;
												}
											}
											if v126 {
												(((v241.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v255)[last(&v125)] as u32));
												(((v241.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												(((v243.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v256)[last(&v125)] as u32));
												(((v243.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v139);
												return ;
											} else {
												return ;
											}
										}
									} else {
										return ;
									}
								}
							} else {
								return ;
							}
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
}

/// `consolidate_sort_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic874e0538c2fb0c5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v66: u64;
	let mut v68: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v94: u32;
	let mut v95: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v122: R<2>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v138: u64;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	let mut v150: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = iffbaf2d70bffb8ba(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
				if ((v68 != 0u64)) {
					(((v68.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v68.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v61 {
				if ((0u32 < v46)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v95 = (v94 != 0u32);
							if v95 {
								'b19: {
									v105 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v106 = (v105 != 0u32);
									if v106 {
										v120 = splat(if v106 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v118 = bsl_r(v60, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v60, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v60, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v142 = idb9a08e113f62b4c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i20a37d332bbbba89(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
						if v61 {
							v150 = v81.wrapping_add(1u32);
							if v61 {
								if ((v150 < v46)) {
									v81 = v150;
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
		i426fca0a437b39bc(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_encruns_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic88fc553e8ac08db(cx: Cx) {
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
	iaab02c5e4b75d0fd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_outputs`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic8c31645ae8c33e7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<4>, a8: R<2>, a9: R<2>, a10: u32, a11: R<4>, a12: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v55: u32;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v77: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v91: u64;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: u64;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: u64;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v124: R<4>;
	let mut v128: R<4>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v131: R<4>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v151: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: u64;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: u64;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: u64;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v174: R<4>;
	let mut v178: R<4>;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v195: R<2>;
	let mut v196: R<4>;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v212: R<2>;
	let mut v250: R<4>;
	let mut v251: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v213: R<2>;
	let mut v267: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v269: R<2>;
	let mut v305: R<2>;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v310: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: bool;
	let mut v242: R<2>;
	let mut v244: R<2>;
	let mut v287: R<2>;
	let mut v290: R<2>;
	let mut v294: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v316: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v40 = lda_u32(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v6);
		v41 = ceq_r(v40, splat(6u32 as u32));
		v44 = orr_r(v41, ceq_r(v40, splat(8u32 as u32)));
		v45 = and_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			v49 = ne64(a11, splat64(0u64 as u64));
			v50 = and_r(v45, v49);
			v51 = any(&v50);
			if v51 {
				ib884c60e822b6374(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v50, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
				(v54, v55) = (v45, 1u32);
				break 'b5;
			} else {
				(v54, v55) = (v45, 1u32);
				break 'b5;
			}
		} else {
			(v54, v55) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			'b13: {
				v62 = add64(a7, splat64(324u64 as u64));
				v63 = lda_u32(v62, v56);
				v70 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v63, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v56);
				v72 = lda_u32(add64(a1, splat64(488u64 as u64)), v56);
				v77 = lda_u32(add64(a1, cat_w(add_r(v72, mul_r(splat(4u32 as u32), v70)), R([vdupq_n_u32(0); 2]))), v56);
				v81 = lda_u32(add64(a1, cat_w(add_r(v77, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v56);
				v83 = cne_r(v81, splat(0u32 as u32));
				v84 = and_r(v56, v83);
				v85 = any(&v84);
				if v85 {
					'b14: {
						v90 = fla((cx.fp as u64).wrapping_add(41728), 288);
						v91 = (l64(a0)[first(&v84) & 7] as u64);
						v93 = eq64(a0, splat64(v91 as u64));
						v94 = bic_r(v84, v93);
						v95 = (l64(a1)[first(&v84) & 7] as u64);
						v97 = eq64(a1, splat64(v95 as u64));
						v98 = bic_r(v84, v97);
						v99 = orr_r(v94, v98);
						v100 = (l64(a4)[first(&v84) & 7] as u64);
						v102 = eq64(a4, splat64(v100 as u64));
						v103 = bic_r(v84, v102);
						v104 = orr_r(v99, v103);
						v105 = (l64(a7)[first(&v84) & 7] as u64);
						v107 = eq64(a7, splat64(v105 as u64));
						v108 = bic_r(v84, v107);
						v109 = orr_r(v104, v108);
						v110 = (l64(a6)[first(&v84) & 7] as u64);
						v112 = eq64(a6, splat64(v110 as u64));
						v113 = bic_r(v84, v112);
						v114 = orr_r(v109, v113);
						v115 = any(&v114);
						if v115 {
							i77948760e448f983(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v84, a0, a1, a4, a7, a8, a6, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v124 = fla((cx.fp as u64).wrapping_add(79872), 288);
							cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v84, 288);
							break 'b14;
						} else {
							iebac8453f48f06b6(Cx { fp: cx.fp.wrapping_add(60416), ..cx }, v84, v91, v95, v100, v105, a8, v110, splat(4294967295u32 as u32), splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(4294967295u32 as u32));
							v128 = fla((cx.fp as u64).wrapping_add(79872), 288);
							cpyb((cx.fp as u64).wrapping_add(41728), (cx.fp as u64).wrapping_add(79872), &v84, 288);
							break 'b14;
						}
					}
					v131 = fla((cx.fp as u64).wrapping_add(51200), 288);
					cpyb((cx.fp as u64).wrapping_add(51200), (cx.fp as u64).wrapping_add(41728), &v84, 288);
					v133 = fla((cx.fp as u64).wrapping_add(10240), 288);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(51200), &v84, 288);
					v135 = i2faedd93319011bc(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v84, v133, a5, a9, a11, a12);
					v136 = bsl_r(v84, v135, splat(v55 as u32));
					v137 = orr_r(v54, v84);
					(v118, v119) = (v137, v136);
					break 'b13;
				} else {
					(v118, v119) = (v54, splat(v55 as u32));
					break 'b13;
				}
			}
			v120 = bic_r(v56, v118);
			v121 = any(&v120);
			if v121 {
				'b19: {
					v139 = lda_u32(v62, v120);
					v146 = lda_u32(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v139, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v120);
					v147 = fla((cx.fp as u64).wrapping_add(19712), 176);
					v149 = lda_u64(add64(a6, splat64(24u64 as u64)), v120);
					v150 = fla((cx.fp as u64).wrapping_add(25344), 176);
					v151 = (l64(a0)[first(&v120) & 7] as u64);
					v153 = eq64(a0, splat64(v151 as u64));
					v154 = bic_r(v120, v153);
					v155 = (l64(a2)[first(&v120) & 7] as u64);
					v157 = eq64(a2, splat64(v155 as u64));
					v158 = bic_r(v120, v157);
					v159 = orr_r(v154, v158);
					v160 = (l64(a3)[first(&v120) & 7] as u64);
					v162 = eq64(a3, splat64(v160 as u64));
					v163 = bic_r(v120, v162);
					v164 = orr_r(v159, v163);
					v165 = (l64(v149)[first(&v120) & 7] as u64);
					v167 = eq64(v149, splat64(v165 as u64));
					v168 = bic_r(v120, v167);
					v169 = orr_r(v164, v168);
					v170 = any(&v169);
					if v170 {
						idd54d2f58d3be861(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a0, a2, v146, a3, v149);
						v174 = fla((cx.fp as u64).wrapping_add(51200), 176);
						cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v120, 176);
						break 'b19;
					} else {
						i6f138bab5b809ede(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, splat64(v151 as u64), v155, v146, v160, v165);
						v178 = fla((cx.fp as u64).wrapping_add(51200), 176);
						cpyb((cx.fp as u64).wrapping_add(25344), (cx.fp as u64).wrapping_add(51200), &v120, 176);
						break 'b19;
					}
				}
				'b22: {
					cpyb((cx.fp as u64).wrapping_add(19712), (cx.fp as u64).wrapping_add(25344), &v120, 176);
					v188 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v146), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v120);
					v189 = v188;
					if ((a10 == 1u32)) {
						break 'b22;
					} else {
						if ((a10 == 2u32)) {
							break 'b22;
						} else {
							if v121 {
								'b36: {
									if ((a10 == 3u32)) {
										v250 = i2def7db6ad1d5ca3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
										v251 = lo::<2, 4>(v250);
										v253 = lo::<2, 4>(shr64(v250, (32u64 as u32) % 64));
										v254 = i8ca40205168dce28(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, v147, v253, v251);
										(v263, v264, v265, v266) = (v120, v254, splat(if false { u32::MAX } else { 0 }), v20);
										'l35: loop {
											'b48: {
												v267 = any(&v263);
												if v267 {
													v272 = cne_r(v264, splat(4294967295u32 as u32));
													v273 = and_r(v263, v272);
													v274 = any(&v273);
													if v274 {
														v277 = i36f318a23656a476(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v273, a1, v147, v189, a7, a8, a9, v264);
														v278 = v277;
														v279 = and_r(v273, v278);
														v280 = bsl_r(v279, splat(if true { u32::MAX } else { 0 }), v265);
														v281 = orr_r(v266, v279);
														v282 = bic_r(v273, v281);
														v283 = bic_r(v282, v118);
														v284 = any(&v283);
														if v284 {
															v287 = i9412b28f943ac887(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v283, v147, v253, v251, v264);
															(v263, v264, v265, v266) = (v283, v287, v280, v281);
															continue 'l35;
														} else {
															v269 = v280;
															break 'b48;
														}
													} else {
														v269 = v265;
														break 'b48;
													}
												} else {
													v269 = v265;
													break 'b48;
												}
											}
											if v121 {
												v290 = and_r(v269, splat(1));
												v294 = lda_u32(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v120);
												v300 = cne_r(v290, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v294.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v301 = bic_r(v120, v300);
												v302 = bsl_r(v301, splat(0u32 as u32), splat(1u32 as u32));
												v261 = v302;
												break 'b36;
											} else {
												v261 = splat(0u32 as u32);
												break 'b36;
											}
										}
									} else {
										v256 = i5d1b9f5005bc97c0(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
										v257 = v256;
										v258 = bic_r(v120, v257);
										v259 = bsl_r(v258, splat(0u32 as u32), splat(1u32 as u32));
										v261 = v259;
										break 'b36;
									}
								}
								if v121 {
									'b58: {
										v305 = ceq_r(v261, splat(1u32 as u32));
										v308 = and_r(v305, ne64(a11, splat64(0u64 as u64)));
										v309 = and_r(v120, v308);
										v310 = any(&v309);
										if v310 {
											ib884c60e822b6374(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v309, a7, a8, a11, a12, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
											break 'b58;
										} else {
											break 'b58;
										}
									}
									v316 = bsl_r(v120, v261, v119);
									v88 = v316;
									break 'b10;
								} else {
									v88 = v119;
									break 'b10;
								}
							} else {
								v88 = v119;
								break 'b10;
							}
						}
					}
				}
				v195 = lda_u32(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v120);
				v196 = i2def7db6ad1d5ca3(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, a1, v147, v189, a7, a8, a9);
				v197 = lo::<2, 4>(v196);
				v199 = lo::<2, 4>(shr64(v196, (32u64 as u32) % 64));
				v200 = i8ca40205168dce28(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v120, v147, v199, v197);
				(v207, v208, v209) = (v120, v200, splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v210 = any(&v207);
						if v210 {
							v216 = cne_r(v208, splat(4294967295u32 as u32));
							v217 = and_r(v207, v216);
							v218 = any(&v217);
							if v218 {
								'b45: {
									v221 = i36f318a23656a476(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v217, a1, v147, v189, a7, a8, a9, v208);
									v222 = v221;
									v223 = and_r(v217, v222);
									v224 = any(&v223);
									if v224 {
										'b51: {
											v228 = ne64(a11, splat64(0u64 as u64));
											v229 = and_r(v223, v228);
											v230 = any(&v229);
											if v230 {
												ib884c60e822b6374(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v229, a7, a8, a11, add_r(a12, v209), splat((1i64 as i32) as u32), v195, v208);
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v242 = bsl_r(v223, add_r(v209, splat(1u32 as u32)), v209);
										v233 = v242;
										break 'b45;
									} else {
										v233 = v209;
										break 'b45;
									}
								}
								v234 = bic_r(v217, v118);
								v235 = any(&v234);
								if v235 {
									v244 = i9412b28f943ac887(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v234, v147, v199, v197, v208);
									(v207, v208, v209) = (v234, v244, v233);
									continue 'l25;
								} else {
									v212 = v233;
									break 'b34;
								}
							} else {
								v212 = v209;
								break 'b34;
							}
						} else {
							v212 = v209;
							break 'b34;
						}
					}
					v213 = bsl_r(v120, v212, v119);
					v88 = v213;
					break 'b10;
				}
			} else {
				v88 = v119;
				break 'b10;
			}
		} else {
			v88 = splat(v55 as u32);
			break 'b10;
		}
	}
	return v88;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic8cacc11185fd13f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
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
	let mut v76: R<2>;
	let mut v81: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v110: R<4>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<4>;
	let mut v121: R<4>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<4>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	iea5046d70a4e8990(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i84fa93e355e4e6a5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i6d82be474b5b26e9(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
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
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i336bbff64355aa4c(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(76800), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(76800), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i62afef9efb2db290(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59904), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(59904), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(38144), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i164b16597aeabb3d(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56832), 64);
			cpyb((cx.fp as u64).wrapping_add(56832), (cx.fp as u64).wrapping_add(33792), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(41472), 104);
			i788ef6c257ab5062(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, splat64(v129 as u64), v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(82944), 104);
			cpyb((cx.fp as u64).wrapping_add(41472), (cx.fp as u64).wrapping_add(82944), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(38144), (cx.fp as u64).wrapping_add(41472), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44800), 360);
			i58c09679b489bb41(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v107, v115, splat64(v125 as u64), v126);
			v142 = fla((cx.fp as u64).wrapping_add(89088), 360);
			cpyb((cx.fp as u64).wrapping_add(44800), (cx.fp as u64).wrapping_add(89088), &v95, 360);
			ia1261170eb0d18a5(Cx { fp: cx.fp.wrapping_add(56832), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `ix_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic90d7c2d4ab3f2cf(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v14: R<4>;
	let mut v17: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v10 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v11 = add_r(v10, splat(112u32 as u32));
	v14 = cat_w(and_r(v11, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v17 = lda_u32(add64(a0, cat_w(v11, R([vdupq_n_u32(0); 2]))), v2);
	v21 = lo::<2, 4>(add64(v14, mul64(sx64(v17), splat64((8i64 as i64) as u64))));
	return add_r(v21, mul_r(a2, splat(120u32 as u32)));
}

/// `cand_id`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ic91c22a9ae00f46f(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v12: bool;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v12 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u32).read_unaligned();
		if v12 {
			v30 = a2;
			break 'b3;
		} else {
			v22 = v14.wrapping_sub(v16);
			v24 = clt_r(a2, splat(v22 as u32));
			v25 = and_r(v0, v24);
			v26 = add_r(splat(v16 as u32), a2);
			v27 = bic_r(v0, v25);
			v28 = any(&v27);
			if v28 {
				v32 = sub_r(a2, splat(v22 as u32));
				(v35, v36, v37, v38, v39, v40) = (v27, splat(v18 as u32), splat(v7 as u32), v32, v26, v25);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v19 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla((cx.fp as u64).wrapping_add(6912), 80);
									v55 = fla((cx.fp as u64).wrapping_add(9472), 80);
									i3c7835495efc858e(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, a0, v36);
									v57 = fla((cx.fp as u64).wrapping_add(22016), 80);
									cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v50, 80);
									cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v50, 80);
									v61 = ld_u32(((cx.fp as u64).wrapping_add(9472).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v62 = bsl_r(v50, v61, v37);
									v63 = i70d934b5109173b2(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v50, v54);
									v65 = clt_r(v38, v63);
									v66 = and_r(v50, v65);
									v67 = any(&v66);
									if v67 {
										v70 = i914aad02c9b5f755(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v66, splat64(a0 as u64), v54, v38);
										v72 = clt_r(v70, splat(v16 as u32));
										v73 = bic_r(v66, v72);
										v75 = bsl_r(v66, bsl_r(v73, splat(4294967295u32 as u32), v70), v39);
										v76 = orr_r(v40, v66);
										(v79, v80) = (v76, v75);
										break 'b14;
									} else {
										(v79, v80) = (v40, v39);
										break 'b14;
									}
								}
								v81 = bic_r(v50, v79);
								v83 = bsl_r(v81, sub_r(v38, v63), v38);
								v84 = bsl_r(v81, v62, v36);
								(v35, v36, v37, v38, v39, v40) = (v81, v84, v62, v83, v80, v79);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v27, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v30 = v44;
					break 'b3;
				}
			} else {
				v30 = v26;
				break 'b3;
			}
		}
	}
	return v30;
}

