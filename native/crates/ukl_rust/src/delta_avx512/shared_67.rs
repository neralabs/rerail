//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_settled`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id98e9af548324234(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: u32, a4: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v18: R<1>;
	let mut v24: R<1>;
	let mut v31: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v63: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v86: R<1>;
	let mut v89: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v91: R<1>;
	'b5: {
		v0 = k;
		v13 = 0u32;
		v18 = mul_r(splat(8u32 as u32), a2);
		v24 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v31 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v24), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v37 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
		v38 = ceq_r(v31, splat(4294967295u32 as u32));
		v39 = v38;
		v40 = bic_r(v0, v39);
		v44 = orr_r(v38, cne_r(R([{ let r = 0usize; vshlq_u32(v31.0[r], vdupq_n_s32(-3)) }]), splat(a3 as u32)));
		v45 = and_r(v0, v44);
		v46 = bic_r(v0, v45);
		v47 = any(&v46);
		if v47 {
			'b6: {
				if ((a4 == 4u32)) {
					v54 = ceq_r(v37, splat(5u32 as u32));
					v56 = orr_r(v54, ceq_r(v37, splat(6u32 as u32)));
					v59 = and_r(orr_r(v56, ceq_r(v37, splat(7u32 as u32))), splat(1));
					v63 = v59;
					break 'b6;
				} else {
					'b11: {
						v61 = (a4 == 3u32);
						if v61 {
							v70 = ceq_r(v37, splat(0u32 as u32));
							v73 = v70;
							break 'b11;
						} else {
							v73 = splat(if v61 { u32::MAX } else { 0 });
							break 'b11;
						}
					}
					v74 = v73;
					v75 = and_r(v46, v74);
					v81 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v75);
					v84 = and_r(and_r(v73, ceq_r(v81, splat(0u32 as u32))), splat(1));
					v63 = v84;
					break 'b6;
				}
			}
			'b12: {
				v65 = cne_r(v63, R([vdupq_n_u32(0); 1]));
				v66 = and_r(v46, v65);
				v67 = bic_r(v46, v65);
				v68 = any(&v66);
				if v68 {
					v86 = and_r(v31, splat(7));
					v89 = v86;
					break 'b12;
				} else {
					v89 = splat(v13 as u32);
					break 'b12;
				}
			}
			v91 = bsl_r(v46, bsl_r(v67, splat(4294967295u32 as u32), v89), splat(4294967295u32 as u32));
			v52 = v91;
			break 'b5;
		} else {
			v52 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v52;
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9a5a1b5fbbbce8e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v12: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: u32;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v198: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v201: R<2>;
	let mut v205: R<2>;
	let mut v73: bool;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v233: R<1>;
	let mut v234: u32;
	let mut v81: R<1>;
	let mut v92: bool;
	let mut v235: bool;
	let mut v87: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v252: R<1>;
	let mut v253: u32;
	let mut v109: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v243: R<1>;
	let mut v254: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v249: u32;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v262: R<1>;
	let mut v273: bool;
	let mut v135: u32;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v126: R<1>;
	let mut v127: bool;
	let mut v268: u32;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v298: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v283: R<1>;
	let mut v287: R<1>;
	let mut v307: R<1>;
	let mut v308: u32;
	let mut v153: bool;
	let mut v304: u32;
	let mut v309: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v312: R<1>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v337: R<1>;
	let mut v338: u32;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v319: R<2>;
	let mut v321: u64;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v339: bool;
	let mut v178: u32;
	let mut v334: u32;
	let mut v352: R<1>;
	let mut v353: R<1>;
	let mut v354: bool;
	let mut v357: u32;
	let mut v359: R<1>;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v363: R<1>;
	let mut v365: R<1>;
	let mut v366: bool;
	let mut v341: R<1>;
	let mut v349: R<1>;
	let mut v369: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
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
			v58 = i34451a7278878ad4(cx, fp.wrapping_add(17408), v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i2f225670a87e8256(cx, fp.wrapping_add(17408), v41, a3, 1u32, v59, 4u32);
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
								{ let i = words1(v81); stj_u32(v77, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(v109); stj_u32(v105, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v138 = i34451a7278878ad4(cx, fp.wrapping_add(17408), v131, a3, 1u32, v137, 8u32);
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
																{ let i = words1(v172); stj_u32(v168, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
													{ let i = words1(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words1(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													ib066ee683a53d67d(cx, fp.wrapping_add(17408), v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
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
								i4bd09bf1fd30154d(cx, fp.wrapping_add(17408), v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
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
				v191 = (l64(a0)[first(&v52) & 15] as u64);
				v193 = eq64(a0, splat64(v191 as u64));
				v194 = bic_r(v52, v193);
				v195 = any(&v194);
				if v195 {
					i736addff963a34b2(cx, fp.wrapping_add(17408), v52, a0);
					v201 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				} else {
					ie910b696f65a9074(cx, fp.wrapping_add(17408), v52, v191);
					v205 = fla((fp as u64).wrapping_add(33280), 216);
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(33280), &v52, 216);
					break 'b15;
				}
			}
			v209 = ld_u32(((fp as u64).wrapping_add(8448).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v211 = cgt_r(v209, splat(1u32 as u32));
			v212 = bic_r(v52, v211);
			v213 = bsl_r(v212, splat(1u32 as u32), v209);
			v214 = i34451a7278878ad4(cx, fp.wrapping_add(17408), v52, a3, 1u32, 112u32, 8u32);
			v215 = mul_r(splat(136u32 as u32), v35);
			v216 = i2f225670a87e8256(cx, fp.wrapping_add(17408), v52, a3, 1u32, v215, 8u32);
			v217 = mul_r(splat(200u32 as u32), v213);
			v218 = i2f225670a87e8256(cx, fp.wrapping_add(17408), v52, a3, 1u32, v217, 8u32);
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
								{ let i = words1(v243); stj_u32(v239, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									{ let i = words1(v262); stj_u32(v258, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
										{ let i = words1(v298); stj_u32(v294, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
											v319 = add64(add64(splat64(a1 as u64), cat_w(v214, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v321 = (2u32.wrapping_mul(v308) as u64);
											v322 = add64(v319, splat64(v321 as u64));
											v323 = lda_u64(v28, v313);
											v327 = lda_u8(add64(v323, splat64(((48u32.wrapping_add(v308) as u64)) as u64)), v313);
											{ let i = words1(v214); stj_u16(v313, v327, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v321 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
												v361 = add64(splat64(a1 as u64), cat_w(v359, R([vdupq_n_u32(0); 1])));
												v362 = lda_u64(v28, v353);
												v363 = i569017fa3d5ea84c(cx, fp.wrapping_add(17408), v353, v362, splat(v338 as u32));
												{ let i = words1(v359); stj_u32(v353, v363, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
									i4bd09bf1fd30154d(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(32u32 as u32)), v216, v31, 8u32);
									i4bd09bf1fd30154d(cx, fp.wrapping_add(17408), v228, a1, add_r(v214, splat(40u32 as u32)), v218, v209, 8u32);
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

/// `phase_enc`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9b5b21fc62e6714(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v6: R<1>;
	let mut v20: i64;
	let mut v27: u64;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<2>;
	let mut v498: u64;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v111: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: bool;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v153: R<2>;
	let mut v164: R<1>;
	let mut v165: u32;
	let mut v162: R<2>;
	let mut v166: bool;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v174: R<2>;
	let mut v175: u64;
	let mut v176: u64;
	let mut v500: u64;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v502: u64;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v186: R<2>;
	let mut v504: u64;
	let mut v189: R<2>;
	let mut v506: u64;
	let mut v190: R<2>;
	let mut v191: i64;
	let mut v193: R<2>;
	let mut v508: u64;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v510: u64;
	let mut v198: R<2>;
	let mut v201: R<2>;
	let mut v512: u64;
	let mut v204: R<2>;
	let mut v514: u64;
	let mut v207: R<2>;
	let mut v516: u64;
	let mut v210: R<2>;
	let mut v211: u64;
	let mut v518: u64;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v229: bool;
	let mut v218: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v231: R<1>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v399: R<1>;
	let mut v400: u32;
	let mut v251: R<2>;
	let mut v252: R<1>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v401: bool;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v272: u32;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: bool;
	let mut v277: bool;
	let mut v409: R<2>;
	let mut v411: R<2>;
	let mut v412: R<1>;
	let mut v413: R<2>;
	let mut v414: R<1>;
	let mut v420: R<1>;
	let mut v421: R<2>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v425: u64;
	let mut v426: u64;
	let mut v541: u64;
	let mut v428: R<2>;
	let mut v430: R<2>;
	let mut v433: R<2>;
	let mut v434: R<2>;
	let mut v543: u64;
	let mut v436: R<2>;
	let mut v438: R<2>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v545: u64;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v547: u64;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v549: u64;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v551: u64;
	let mut v468: R<2>;
	let mut v470: R<2>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: u64;
	let mut v553: u64;
	let mut v477: R<1>;
	let mut v478: bool;
	let mut v288: R<1>;
	let mut v289: R<1>;
	let mut v290: bool;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v481: R<1>;
	let mut v484: R<1>;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: u64;
	let mut v296: u64;
	let mut v520: u64;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<2>;
	let mut v305: R<2>;
	let mut v522: u64;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v315: u64;
	let mut v524: u64;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<2>;
	let mut v526: u64;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v332: R<2>;
	let mut v539: u64;
	let mut v333: R<2>;
	let mut v528: u64;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v530: u64;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v341: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v532: u64;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v534: u64;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v536: u64;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v538: u64;
	let mut v361: R<2>;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v366: R<2>;
	let mut v370: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v485: R<1>;
	let mut v486: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v393: u32;
	let mut v396: R<1>;
	let mut v493: u32;
	v6 = k;
	v20 = 0i64;
	v27 = 0u64;
	v35 = add64(a0, splat64(336u64 as u64));
	v36 = lda_u32(v35, v6);
	v37 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v36); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v38 = lda_u32(v35, v6);
	v39 = bsl_r(v6, { let w0 = words1(a1); let w1 = words1(v38); regs1({ let mut _o = [0u32; 16]; let mut j = 0usize; while j < 16 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 1]));
	v40 = add64(a0, splat64(248u64 as u64));
	v42 = lda_u64(add64(a0, splat64(216u64 as u64)), v6);
	v43 = i51f2d092324c7b7e(cx, fp.wrapping_add(37376), v6, v40, v42, v37);
	v45 = ceq_r(v43, splat(0u32 as u32));
	v46 = and_r(v6, v45);
	v47 = bic_r(v6, v46);
	v48 = any(&v47);
	if v48 {
		'b5: {
			v50 = fla((fp as u64).wrapping_add(12544), 4);
			v498 = (fp as u64).wrapping_add(12544);
			v52 = lda_u32(add64(a0, splat64(320u64 as u64)), v47);
			v54 = ceq_r(v52, splat(2u32 as u32));
			v55 = bic_r(v47, v54);
			v56 = mul_r(v39, splat(128u32 as u32));
			v58 = bsl_r(v55, splat(0u32 as u32), R([{ let r = 0usize; vshlq_u32(v56.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32))) }]));
			v59 = fla((fp as u64).wrapping_add(13568), 4);
			v60 = (l64(v40)[first(&v47) & 15] as u64);
			v62 = eq64(v40, splat64(v60 as u64));
			v63 = bic_r(v47, v62);
			v64 = any(&v63);
			if v64 {
				icae1fcf730273b6f(cx, fp.wrapping_add(37376), v47, v40, v37, splat(0u32 as u32), v58);
				v68 = fla((fp as u64).wrapping_add(42496), 4);
				cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			} else {
				ib63d5a973613dc4b(cx, fp.wrapping_add(37376), v47, v60, v37, 0u32, v58);
				v72 = fla((fp as u64).wrapping_add(42496), 4);
				cpyw((fp as u64).wrapping_add(13568), (fp as u64).wrapping_add(42496), &v47, 32);
				break 'b5;
			}
		}
		'b8: {
			cpyw((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(13568), &v47, 32);
			v77 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v79 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(13568).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v80 = sub_r(v56, v77);
			v81 = add_r(v80, splat(128u32 as u32));
			v83 = clt_r(v79, v81);
			v84 = bic_r(v47, v83);
			v85 = bsl_r(v84, v81, v79);
			v86 = ceq_r(v43, splat(6u32 as u32));
			v87 = i0c60d8fe4e3988b5(cx, fp.wrapping_add(37376), v47, a0, v498, splat(0u32 as u32));
			v88 = fla((fp as u64).wrapping_add(48896), 4);
			cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v47, 32);
			v90 = v86;
			v91 = and_r(v47, v90);
			v92 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v95 = and_r(v86, ceq_r(v92, splat(0u32 as u32)));
			v96 = and_r(v47, v95);
			v97 = bic_r(v47, v95);
			v98 = any(&v96);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(49408), 4);
				v101 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v103 = i7e1d66d9a7ccf09c(cx, fp.wrapping_add(51200), v96, a0, add_r(v101, splat(0u32 as u32)), splat(0u32 as u32));
				v106 = v103;
				break 'b8;
			} else {
				v106 = splat64(v20 as u64);
				break 'b8;
			}
		}
		'b11: {
			v107 = bsl_w(v97, splat64((0i64 as i64) as u64), v106);
			v108 = sub_r(v79, splat(1u32 as u32));
			v109 = i0c60d8fe4e3988b5(cx, fp.wrapping_add(37376), v47, a0, v498, v108);
			cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v47, 32);
			v111 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v114 = and_r(v86, ceq_r(v111, splat(0u32 as u32)));
			v115 = and_r(v47, v114);
			v116 = bic_r(v47, v114);
			v117 = any(&v115);
			if v117 {
				v119 = fla((fp as u64).wrapping_add(49408), 4);
				v120 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v122 = i7e1d66d9a7ccf09c(cx, fp.wrapping_add(51200), v115, a0, add_r(v120, v108), splat(0u32 as u32));
				v125 = v122;
				break 'b11;
			} else {
				v125 = splat64(v20 as u64);
				break 'b11;
			}
		}
		'b14: {
			v126 = bsl_w(v116, splat64((0i64 as i64) as u64), v125);
			v127 = cgt_r(v80, splat(0u32 as u32));
			v128 = v127;
			v129 = and_r(v47, v128);
			v130 = bic_r(v47, v128);
			v131 = any(&v129);
			if v131 {
				v134 = i0c60d8fe4e3988b5(cx, fp.wrapping_add(37376), v129, a0, v498, sub_r(v80, splat(1u32 as u32)));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat64(v20 as u64);
				break 'b14;
			}
		}
		'b19: {
			v138 = bsl_w(v130, splat64((0i64 as i64) as u64), v137);
			if v131 {
				'b20: {
					v140 = sub_r(v80, splat(1u32 as u32));
					cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v129, 32);
					v142 = and_r(v129, v90);
					v143 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(16 * r)) }]);
					v146 = and_r(v86, ceq_r(v143, splat(0u32 as u32)));
					v147 = and_r(v129, v146);
					v148 = bic_r(v129, v146);
					v149 = any(&v147);
					if v149 {
						v155 = fla((fp as u64).wrapping_add(49408), 4);
						v156 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(16 * r)) }]);
						v158 = i7e1d66d9a7ccf09c(cx, fp.wrapping_add(51200), v147, a0, add_r(v156, v140), splat(0u32 as u32));
						v161 = v158;
						break 'b20;
					} else {
						v161 = splat64(v20 as u64);
						break 'b20;
					}
				}
				v162 = bsl_w(v148, splat64((0i64 as i64) as u64), v161);
				v152 = v162;
				break 'b19;
			} else {
				v152 = splat64(v20 as u64);
				break 'b19;
			}
		}
		v153 = bsl_w(v130, splat64((0i64 as i64) as u64), v152);
		(v164, v165) = (v47, 0u32);
		'l21: loop {
			'b26: {
				v166 = any(&v164);
				if v166 {
					v169 = clt_r(splat(v165 as u32), v43);
					v170 = and_r(v164, v169);
					v171 = any(&v170);
					if v171 {
						v174 = fla((fp as u64).wrapping_add(15360), 4);
						v175 = (v165 as u64);
						v176 = v175.wrapping_mul(8u64);
						v500 = v176.wrapping_shl(5u64 as u32);
						v177 = add64(v174, splat64(v500 as u64));
						v178 = i95c5a7e21c579cf5(cx, fp.wrapping_add(37376), v170, v165, v87, v107);
						{ let v: R<2> = v178; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v180 = fla((fp as u64).wrapping_add(16896), 4);
						v502 = v176.wrapping_shl(5u64 as u32);
						v181 = add64(v180, splat64(v502 as u64));
						v182 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v500 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
						v183 = i95c5a7e21c579cf5(cx, fp.wrapping_add(37376), v170, v165, v109, v126);
						v184 = i5870d73a42a0ea17(cx, fp.wrapping_add(37376), v170, v182, v183, v79);
						{ let v: R<2> = v184; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v502 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v186 = fla((fp as u64).wrapping_add(18432), 4);
						v504 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v504 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v189 = fla((fp as u64).wrapping_add(19968), 4);
						v506 = v176.wrapping_shl(5u64 as u32);
						v190 = add64(v189, splat64(v506 as u64));
						v191 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
						{ let v: R<2> = splat64(v191 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v506 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v193 = fla((fp as u64).wrapping_add(21504), 4);
						v508 = v176.wrapping_shl(5u64 as u32);
						v194 = add64(v193, splat64(v508 as u64));
						v195 = i95c5a7e21c579cf5(cx, fp.wrapping_add(37376), v170, v165, v138, v153);
						{ let v: R<2> = v195; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v508 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v197 = fla((fp as u64).wrapping_add(23040), 4);
						v510 = v176.wrapping_shl(5u64 as u32);
						v198 = add64(v197, splat64(v510 as u64));
						{ let v: R<2> = splat64(((!0u64)) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v510 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v201 = fla((fp as u64).wrapping_add(26112), 4);
						v512 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64((9223372036854775807i64 as i64) as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v512 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v204 = fla((fp as u64).wrapping_add(24576), 4);
						v514 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64(0u64 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v514 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v207 = fla((fp as u64).wrapping_add(27648), 4);
						v516 = v176.wrapping_shl(5u64 as u32);
						{ let v: R<2> = splat64(v191 as u64); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v516 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
						v210 = fla((fp as u64).wrapping_add(29184), 4);
						v211 = v175.wrapping_mul(4u64);
						v518 = v211.wrapping_shl(5u64 as u32);
						{ let v = splat(0u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v518 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v170, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v518 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
						v214 = bic_r(v170, v46);
						v215 = any(&v214);
						if v215 {
							v218 = v165.wrapping_add(1u32);
							(v164, v165) = (v214, v218);
							continue 'l21;
						} else {
							(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
							break 'b26;
						}
					} else {
						(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
						break 'b26;
					}
				} else {
					(v221, v222, v223, v224, v225, v226, v227, v228) = (v47, v80, splat(if false { u32::MAX } else { 0 }), v127, splat64(v27 as u64), splat64(v20 as u64), splat64(v27 as u64), splat64(v20 as u64));
					break 'b26;
				}
			}
			'l26: loop {
				'b33: {
					v229 = any(&v221);
					if v229 {
						v234 = clt_r(v222, v85);
						v235 = and_r(v221, v234);
						v236 = any(&v235);
						if v236 {
							'b37: {
								v239 = i0c60d8fe4e3988b5(cx, fp.wrapping_add(37376), v235, a0, v498, v222);
								cpyw((fp as u64).wrapping_add(48896), (fp as u64).wrapping_add(12544), &v235, 32);
								v241 = and_r(v235, v90);
								v242 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(48896)).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v245 = and_r(v86, ceq_r(v242, splat(0u32 as u32)));
								v246 = and_r(v235, v245);
								v247 = bic_r(v235, v245);
								v248 = any(&v246);
								if v248 {
									v251 = fla((fp as u64).wrapping_add(49408), 4);
									v252 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(49408)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v254 = i7e1d66d9a7ccf09c(cx, fp.wrapping_add(51200), v246, a0, add_r(v252, v222), splat(0u32 as u32));
									v257 = v254;
									break 'b37;
								} else {
									v257 = splat64(v20 as u64);
									break 'b37;
								}
							}
							v258 = bsl_w(v247, splat64((0i64 as i64) as u64), v257);
							v259 = v239;
							v262 = sub64(v259, v258);
							v263 = eor_r(v239, v258);
							v269 = bsl_r(v235, orr_r(v223, and_r(v86, lt64s(and_r(v263, eor_r(v239, v262)), splat64((0i64 as i64) as u64)))), v223);
							(v271, v272, v273, v274, v275, v276) = (v235, 0u32, v225, v226, v227, v228);
							'l40: loop {
								'b49: {
									v277 = any(&v271);
									if v277 {
										v288 = clt_r(splat(v272 as u32), v43);
										v289 = and_r(v271, v288);
										v290 = any(&v289);
										if v290 {
											v293 = i95c5a7e21c579cf5(cx, fp.wrapping_add(37376), v289, v272, v239, v258);
											v294 = fla((fp as u64).wrapping_add(18432), 4);
											v295 = (v272 as u64);
											v296 = v295.wrapping_mul(8u64);
											v520 = v296.wrapping_shl(5u64 as u32);
											v297 = add64(v294, splat64(v520 as u64));
											v298 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v300 = lt64s(v293, v298);
											v301 = bic_r(v289, v300);
											v302 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											{ let v: R<2> = bsl_w(v301, v302, v293); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v520 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v305 = fla((fp as u64).wrapping_add(19968), 4);
											v522 = v296.wrapping_shl(5u64 as u32);
											v306 = add64(v305, splat64(v522 as u64));
											v307 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v309 = lt64s(v307, v293);
											v310 = bic_r(v289, v309);
											v311 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											{ let v: R<2> = bsl_w(v310, v311, v293); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v522 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v314 = fla((fp as u64).wrapping_add(29184), 4);
											v315 = v295.wrapping_mul(4u64);
											v524 = v315.wrapping_shl(5u64 as u32);
											v316 = add64(v314, splat64(v524 as u64));
											v317 = ceq_r(v224, R([vdupq_n_u32(0); 1]));
											v318 = v317;
											v319 = bic_r(v289, v318);
											v320 = fla((fp as u64).wrapping_add(21504), 4);
											v526 = v296.wrapping_shl(5u64 as u32);
											v321 = add64(v320, splat64(v526 as u64));
											v322 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v325 = orr_r(v317, ne64(v293, v322));
											v326 = bic_r(v289, v325);
											v327 = bsl_r(v326, splat(0u32 as u32), splat(1u32 as u32));
											v328 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v524 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
											{ let v = add_r(v328, v327); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v524 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v524 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v293; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(21504).wrapping_add((v526 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v332 = fla((fp as u64).wrapping_add(33536), 4);
											v539 = (fp as u64).wrapping_add(33536);
											v333 = fla((fp as u64).wrapping_add(15360), 4);
											v528 = v296.wrapping_shl(5u64 as u32);
											v335 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v528 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(15360).wrapping_add((v528 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v336 = fla((fp as u64).wrapping_add(16896), 4);
											v530 = v296.wrapping_shl(5u64 as u32);
											v338 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v530 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(16896).wrapping_add((v530 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v339 = fla((fp as u64).wrapping_add(34048), 4);
											ia72e736cf304e046(cx, fp.wrapping_add(37376), v289, v293, v335, v222, v338);
											v341 = fla((fp as u64).wrapping_add(41984), 4);
											cpyw((fp as u64).wrapping_add(33536), (fp as u64).wrapping_add(41984), &v289, 16);
											v344 = fla((fp as u64).wrapping_add(34560), 16);
											v345 = fla((fp as u64).wrapping_add(23040), 4);
											v532 = v296.wrapping_shl(5u64 as u32);
											v346 = add64(v345, splat64(v532 as u64));
											v347 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											stj_u64(v289, v347, |j| (((fp as u64).wrapping_add(34560)).wrapping_add(j as u64 * 16)) as *mut u8);
											v349 = fla((fp as u64).wrapping_add(34568), 16);
											v350 = fla((fp as u64).wrapping_add(26112), 4);
											v534 = v296.wrapping_shl(5u64 as u32);
											v351 = add64(v350, splat64(v534 as u64));
											v352 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											stj_u64(v289, v352, |j| (((fp as u64).wrapping_add(34568)).wrapping_add(j as u64 * 16)) as *mut u8);
											v354 = fla((fp as u64).wrapping_add(35072), 16);
											v355 = fla((fp as u64).wrapping_add(24576), 4);
											v536 = v296.wrapping_shl(5u64 as u32);
											v356 = add64(v355, splat64(v536 as u64));
											v357 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											stj_u64(v289, v357, |j| (((fp as u64).wrapping_add(35072)).wrapping_add(j as u64 * 16)) as *mut u8);
											v359 = fla((fp as u64).wrapping_add(35080), 16);
											v360 = fla((fp as u64).wrapping_add(27648), 4);
											v538 = v296.wrapping_shl(5u64 as u32);
											v361 = add64(v360, splat64(v538 as u64));
											v362 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											stj_u64(v289, v362, |j| (((fp as u64).wrapping_add(35080)).wrapping_add(j as u64 * 16)) as *mut u8);
											v364 = fla((fp as u64).wrapping_add(35584), 16);
											ibd83a817c91927e6(cx, fp.wrapping_add(37376), v289, v344, v539);
											v366 = fla((fp as u64).wrapping_add(38912), 16);
											cpyb((fp as u64).wrapping_add(35584), (fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((fp as u64).wrapping_add(34560), (fp as u64).wrapping_add(38912), &v289, 16);
											v370 = ld_u64(((fp as u64).wrapping_add(35584).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v372 = ld_u64(((fp as u64).wrapping_add(35584).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v373 = bsl_w(v289, v370, v273);
											v374 = bsl_w(v289, v372, v274);
											v375 = fla((fp as u64).wrapping_add(36096), 16);
											i0c3e6781063a6d64(cx, fp.wrapping_add(37376), v289, v354, v539);
											cpyb((fp as u64).wrapping_add(36096), (fp as u64).wrapping_add(38912), &v289, 16);
											cpyb((fp as u64).wrapping_add(35072), (fp as u64).wrapping_add(38912), &v289, 16);
											v380 = ld_u64(((fp as u64).wrapping_add(36096).wrapping_add(0u64)) as *const u8, iota(0), 16);
											v382 = ld_u64(((fp as u64).wrapping_add(36096).wrapping_add(8u64)) as *const u8, iota(0), 16);
											v383 = bsl_w(v289, v380, v275);
											v384 = bsl_w(v289, v382, v276);
											{ let v: R<2> = v373; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v532 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v374; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v534 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v383; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v536 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											{ let v: R<2> = v384; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v289, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v538 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v389 = bic_r(v289, v46);
											v390 = any(&v389);
											if v390 {
												v393 = v272.wrapping_add(1u32);
												(v271, v272, v273, v274, v275, v276) = (v389, v393, v373, v374, v383, v384);
												continue 'l40;
											} else {
												(v279, v280, v281, v282) = (v373, v374, v383, v384);
												break 'b49;
											}
										} else {
											(v279, v280, v281, v282) = (v273, v274, v275, v276);
											break 'b49;
										}
									} else {
										(v279, v280, v281, v282) = (v273, v274, v275, v276);
										break 'b49;
									}
								}
								v283 = bic_r(v235, v46);
								v284 = bsl_r(v283, splat(if true { u32::MAX } else { 0 }), v224);
								v285 = any(&v283);
								if v285 {
									v396 = add_r(v222, splat(1u32 as u32));
									(v221, v222, v223, v224, v225, v226, v227, v228) = (v283, v396, v269, v284, v279, v280, v281, v282);
									continue 'l26;
								} else {
									v231 = v269;
									break 'b33;
								}
							}
						} else {
							v231 = v223;
							break 'b33;
						}
					} else {
						v231 = v223;
						break 'b33;
					}
				}
				(v399, v400) = (v47, 0u32);
				'l36: loop {
					v401 = any(&v399);
					if v401 {
						v404 = clt_r(splat(v400 as u32), v43);
						v405 = and_r(v399, v404);
						v406 = any(&v405);
						if v406 {
							'b50: {
								v409 = fla((fp as u64).wrapping_add(37376), 104);
								cpy(at((fp as u64).wrapping_add(37376), iota(0), 104), l64(v40), &v405, 104);
								v411 = fla((fp as u64).wrapping_add(37412), 104);
								v412 = ld_u32(((fp as u64).wrapping_add(37412)) as *const u8, iota(0), 104);
								v413 = fla((fp as u64).wrapping_add(37464), 104);
								v414 = ld_u32(((fp as u64).wrapping_add(37464)) as *const u8, iota(0), 104);
								v420 = add_r(v412, mul_r(add_r(mul_r(add_r(mul_r(v37, v414), v39), splat(6u32 as u32)), splat(v400 as u32)), splat(64u32 as u32)));
								v421 = lda_u64(v40, v405);
								v423 = add64(v421, cat_w(v420, R([vdupq_n_u32(0); 1])));
								v424 = fla((fp as u64).wrapping_add(18432), 4);
								v425 = (v400 as u64);
								v426 = v425.wrapping_mul(8u64);
								v541 = v426.wrapping_shl(5u64 as u32);
								v428 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v541 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(18432).wrapping_add((v541 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								sta_u64(v423, v405, v428);
								v430 = lda_u64(v40, v405);
								v433 = add64(v430, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 1])));
								v434 = fla((fp as u64).wrapping_add(19968), 4);
								v543 = v426.wrapping_shl(5u64 as u32);
								v436 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v543 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(19968).wrapping_add((v543 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								sta_u64(v433, v405, v436);
								v438 = lda_u64(v40, v405);
								v441 = add64(v438, cat_w(add_r(v420, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
								v442 = fla((fp as u64).wrapping_add(23040), 4);
								v545 = v426.wrapping_shl(5u64 as u32);
								v444 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v545 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(23040).wrapping_add((v545 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								sta_u64(v441, v405, v444);
								v446 = lda_u64(v40, v405);
								v449 = add64(v446, cat_w(add_r(v420, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
								v450 = fla((fp as u64).wrapping_add(26112), 4);
								v547 = v426.wrapping_shl(5u64 as u32);
								v452 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v547 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(26112).wrapping_add((v547 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								sta_u64(v449, v405, v452);
								v454 = lda_u64(v40, v405);
								v457 = add64(v454, cat_w(add_r(v420, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
								v458 = fla((fp as u64).wrapping_add(24576), 4);
								v549 = v426.wrapping_shl(5u64 as u32);
								v460 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v549 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(24576).wrapping_add((v549 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								sta_u64(v457, v405, v460);
								v462 = lda_u64(v40, v405);
								v465 = add64(v462, cat_w(add_r(v420, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
								v466 = fla((fp as u64).wrapping_add(27648), 4);
								v551 = v426.wrapping_shl(5u64 as u32);
								v468 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v551 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(27648).wrapping_add((v551 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
								sta_u64(v465, v405, v468);
								v470 = lda_u64(v40, v405);
								v473 = add64(v470, cat_w(add_r(v420, splat(56u32 as u32)), R([vdupq_n_u32(0); 1])));
								v474 = fla((fp as u64).wrapping_add(29184), 4);
								v475 = v425.wrapping_mul(4u64);
								v553 = v475.wrapping_shl(5u64 as u32);
								v477 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(29184).wrapping_add((v553 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
								v478 = (v400 == 0u32);
								if v478 {
									v481 = bsl_r(v405, v231, splat(if v478 { u32::MAX } else { 0 }));
									v484 = v481;
									break 'b50;
								} else {
									v484 = splat(if v478 { u32::MAX } else { 0 });
									break 'b50;
								}
							}
							v485 = v484;
							v486 = bic_r(v405, v485);
							sta_u32(v473, v405, orr_r(v477, bsl_r(v486, splat(0u32 as u32), splat(65536u32 as u32))));
							v490 = bic_r(v405, v46);
							v491 = any(&v490);
							if v491 {
								v493 = v400.wrapping_add(1u32);
								(v399, v400) = (v490, v493);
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
			}
		}
	} else {
		return ;
	}
}

/// `by_cols`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9e51b907a9fa0cb(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v33: R<2>;
	let mut v35: u64;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v21: R<1>;
	let mut v51: u32;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((fp as u64).wrapping_add(0), 104);
	cpy(at((fp as u64).wrapping_add(0), iota(0), 104), l64(a0), &v0, 104);
	(v13, v14, v15, v16) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v17 = any(&v13);
			if v17 {
				v25 = fla((fp as u64).wrapping_add(96), 104);
				v26 = ld_u32(((fp as u64).wrapping_add(96)) as *const u8, iota(0), 104);
				v28 = clt_r(splat(v14 as u32), v26);
				v29 = and_r(v13, v28);
				v30 = any(&v29);
				if v30 {
					v33 = add64(v10, splat64(80u64 as u64));
					v35 = ((v14 as u64)).wrapping_mul(4u64);
					v36 = add64(v33, splat64(v35 as u64));
					v37 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v38 = i68e35512911ef231(cx, fp.wrapping_add(5120), v29, v10, a1, v37);
					v39 = ld_u32(((fp as u64).wrapping_add(0).wrapping_add(80u64).wrapping_add((v35 as u64))) as *const u8, iota(0), 104);
					v40 = i68e35512911ef231(cx, fp.wrapping_add(5120), v29, v10, a2, v39);
					v42 = ne64(v38, v40);
					v43 = and_r(v29, v42);
					v45 = bsl_r(v43, lt64s(v38, v40), v15);
					v46 = orr_r(v16, v43);
					v47 = bic_r(v29, v46);
					v48 = any(&v47);
					if v48 {
						v51 = v14.wrapping_add(1u32);
						(v13, v14, v15, v16) = (v47, v51, v45, v46);
						continue 'l1;
					} else {
						(v19, v20) = (v46, v45);
						break 'b6;
					}
				} else {
					(v19, v20) = (v16, v15);
					break 'b6;
				}
			} else {
				(v19, v20) = (v16, v15);
				break 'b6;
			}
		}
		v21 = bic_r(v0, v19);
		return bsl_r(v21, clt_r(a1, a2), v20);
	}
}

/// `doc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida3bab81b7201a20(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: R<2>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	v3 = k;
	v9 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v9 as u64) as *mut u8, 32);
	v12 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v13 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v12);
	v14 = (((v9 as u64)) as *const u64).read_unaligned();
	v16 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v17 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v16);
	v18 = (fp as u64).wrapping_add(6160);
	v19 = (((v18 as u64)) as *const u64).read_unaligned();
	v20 = (fp as u64).wrapping_add(6168);
	v21 = (((v20 as u64)) as *const u64).read_unaligned();
	v23 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v24 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v23);
	v26 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = icf4e1a1928d3c175(cx, fp.wrapping_add(18432), v3, a0, v26);
	v28 = fla((fp as u64).wrapping_add(20224), 176);
	stj_u64(v3, splat64(v13.wrapping_add(((v14 as u64))) as u64), |j| (((fp as u64).wrapping_add(20224)).wrapping_add(j as u64 * 176)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(20232), 176);
	stj_u64(v3, splat64(v17.wrapping_add(((v19 as u64))) as u64), |j| (((fp as u64).wrapping_add(20232)).wrapping_add(j as u64 * 176)) as *mut u8);
	v36 = fla((fp as u64).wrapping_add(20240), 176);
	stj_u64(v3, splat64(v24 as u64), |j| (((fp as u64).wrapping_add(20240)).wrapping_add(j as u64 * 176)) as *mut u8);
	v38 = fla((fp as u64).wrapping_add(20248), 176);
	stj_u64(v3, splat64(v27 as u64), |j| (((fp as u64).wrapping_add(20248)).wrapping_add(j as u64 * 176)) as *mut u8);
	v40 = fla((fp as u64).wrapping_add(20256), 176);
	stj_u64(v3, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(20256)).wrapping_add(j as u64 * 176)) as *mut u8);
	v42 = ld_u64(((fp as u64).wrapping_add(20232)) as *const u8, iota(0), 176);
	id8ea2ff8939861fd(cx, fp.wrapping_add(31744), v3, v42, splat64(v21 as u64), add64(v28, splat64(40u64 as u64)));
	v45 = fla((fp as u64).wrapping_add(26112), 4);
	v47 = fla((fp as u64).wrapping_add(7168), 4);
	v49 = fla((fp as u64).wrapping_add(12800), 176);
	cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(20224), &v3, 176);
	return ;
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida478b7614a4dc6d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v30: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v61: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	'b6: {
		'b3: {
			v0 = k;
			v13 = 0u32;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v35 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
						v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v35), 1);
						v30 = v38;
						break 'b6;
					} else {
						'b11: {
							v41 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
							v42 = and_r(v0, v41);
							v43 = bic_r(v0, v41);
							v44 = any(&v42);
							if v44 {
								v49 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
								v52 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v49), 1);
								v55 = v52;
								break 'b11;
							} else {
								v55 = splat(v13 as u32);
								break 'b11;
							}
						}
						v56 = any(&v43);
						if v56 {
							v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32))));
							v64 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v43, v61), 1);
							v65 = bsl_r(v43, v64, v55);
							v30 = v65;
							break 'b6;
						} else {
							v30 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v19 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32))));
		v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v19), 1);
		v30 = v22;
		break 'b6;
	}
	return v30;
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idac2919422dc8e6f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: R<1>;
	let mut v20: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ib229c6082f20d022(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ice212f28a58d1b2e(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `scan_gather`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf4e2facdd607b3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: R<1>, a3: R<1>, a4: u32, a5: u64, a6: R<1>, a7: u32, a8: u64) -> u64 {
	let mut v2: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v26: u64;
	let mut v27: u32;
	let mut v34: u32;
	let mut v36: bool;
	let mut v54: bool;
	let mut v57: bool;
	let mut v38: u32;
	let mut v39: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v50: u64;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: u32;
	let mut v106: u32;
	let mut v103: u32;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v131: u32;
	let mut v133: bool;
	let mut v135: bool;
	let mut v138: bool;
	let mut v141: bool;
	'b3: {
		v2 = k;
		v17 = ceq_r(a6, splat(0u32 as u32));
		v18 = and_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(((a8.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a4);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v26 = a8.wrapping_add(0u64);
		v27 = (((v26 as u64)) as *const u32).read_unaligned();
		if v19 {
			(((v26 as u64)) as *mut u32).write_unaligned((words1(a3)[last(&v18)] as u32));
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v34 = (((v26 as u64)) as *const u32).read_unaligned();
		v36 = (0u32 < a7);
		if v36 {
			v54 = (v27 < v34);
			v57 = v54;
			break 'b9;
		} else {
			v57 = v36;
			break 'b9;
		}
	}
	'b13: {
		if v57 {
			(v38, v39) = (v27, 0u32);
			'l12: loop {
				'b16: {
					v40 = add_r(splat(v38 as u32), a6);
					v41 = clt_r(v40, a3);
					v42 = v41;
					v43 = and_r(v2, v42);
					v44 = any(&v43);
					if v44 {
						v61 = ibb438b97890e7776(cx, fp.wrapping_add(5120), v43, a0, a1, a2, v40);
						v62 = bsl_r(v43, v61, v41);
						v65 = v62;
						break 'b16;
					} else {
						v65 = v41;
						break 'b16;
					}
				}
				'b19: {
					v66 = fla((fp as u64).wrapping_add(3584), 8);
					v67 = v65;
					v68 = bic_r(v2, v67);
					v69 = bsl_r(v68, splat(0u32 as u32), splat(1u32 as u32));
					v70 = fla((fp as u64).wrapping_add(3840), 4);
					i94594d00166cdb52(cx, fp.wrapping_add(5120), v2, v69, a6, a7, a8);
					v72 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(8192), &v2, 8);
					v75 = and_r(v2, v67);
					v76 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v80 = and_r(v65, clt_r(add_r(splat(v39 as u32), v76), splat(a7 as u32)));
					v81 = and_r(v2, v80);
					v82 = any(&v81);
					if v82 {
						v84 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
						v85 = add_r(splat(v39 as u32), v84);
						{ let (v, ix, km): (R<1>, R<1>, R<1>) = (v40, v85, v81); for r in 0..1 { scatter_u32((0u64.wrapping_add((a5 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
						break 'b19;
					} else {
						break 'b19;
					}
				}
				'b22: {
					v92 = ld_u32(((fp as u64).wrapping_add(3584)) as *const u8, iota(0), 8);
					v96 = and_r(v65, cge_r(add_r(splat(v39 as u32), v92), splat(a7 as u32)));
					v97 = bic_r(v2, v96);
					v99 = i4374342fc72ace2b(cx, fp.wrapping_add(5120), v2, bsl_r(v97, splat(4294967295u32 as u32), v40), a6, a7, a8);
					if ((v99 != 4294967295u32)) {
						v106 = v99;
						break 'b22;
					} else {
						v103 = v38.wrapping_add(a7);
						if ((v103 < v34)) {
							v106 = v103;
							break 'b22;
						} else {
							v106 = v34;
							break 'b22;
						}
					}
				}
				'b27: {
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned(v106);
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v114 = (((v26 as u64)) as *const u32).read_unaligned();
					v116 = fla((fp as u64).wrapping_add(3588), 8);
					v117 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v120 = clt_r(add_r(splat(v39 as u32), v117), splat(a7 as u32));
					v121 = and_r(v2, v120);
					v122 = bic_r(v2, v120);
					v123 = ld_u32(((fp as u64).wrapping_add(3588)) as *const u8, iota(0), 8);
					v125 = bsl_r(v122, splat(a7 as u32), add_r(splat(v39 as u32), v123));
					if v19 {
						(((v26 as u64)) as *mut u32).write_unaligned((words1(v125)[last(&v18)] as u32));
						break 'b30;
					} else {
						break 'b30;
					}
				}
				v131 = (((v26 as u64)) as *const u32).read_unaligned();
				v133 = any(&v2);
				if v133 {
					'b35: {
						v135 = (v131 < a7);
						if v135 {
							v138 = (v114 < v34);
							v141 = v138;
							break 'b35;
						} else {
							v141 = v135;
							break 'b35;
						}
					}
					if v141 {
						(v38, v39) = (v114, v131);
						continue 'l12;
					} else {
						(v46, v47) = (v114, v131);
						break 'b13;
					}
				} else {
					(v46, v47) = (v114, v131);
					break 'b13;
				}
			}
		} else {
			(v46, v47) = (v27, 0u32);
			break 'b13;
		}
	}
	v50 = ((v46 as u64)).wrapping_shl(32u64 as u32);
	return ((v50 | ((v47 as u64))));
}

/// `ch_fn_pattern`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idaf6ff6a43f8b624(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v162: R<2>;
	let mut v163: u64;
	let mut v164: u64;
	let mut v165: R<2>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v48: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v86: u32;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v122: R<1>;
	let mut v123: u32;
	let mut v125: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v154: u32;
	'b5: {
		v0 = k;
		v162 = fla((fp as u64).wrapping_add(0), 4);
		v163 = (fp as u64).wrapping_add(0);
		v164 = a5.wrapping_sub(v163);
		v165 = add64(v162, splat64(v164 as u64));
		{ let v = splat(4294967295u32 as u32); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
		v18 = ceq_r(a2, splat(0u32 as u32));
		v19 = and_r(v0, v18);
		v20 = bic_r(v0, v19);
		v21 = any(&v20);
		if v21 {
			v23 = sub_r(a2, splat(1u32 as u32));
			v24 = icc0aab229225920a(cx, fp.wrapping_add(4096), v20, a0, a1, v23);
			{ let v = v24; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v20, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } }
			v26 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v20, v28);
			v30 = orr_r(v19, v29);
			v31 = bic_r(v20, v30);
			v32 = any(&v31);
			if v32 {
				v37 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
				v38 = i1b83bfcf535f4353(cx, fp.wrapping_add(4096), v31, a0, v37);
				v40 = sub_r(R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31)))) }]), splat(1u32 as u32));
				(v43, v44, v45) = (v31, 0u32, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v46 = any(&v43);
						if v46 {
							v58 = clt_r(splat(v44 as u32), v23);
							v59 = and_r(v43, v58);
							v60 = any(&v59);
							if v60 {
								'b16: {
									v66 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(a3.0[r], vdupq_n_s32(-(((v44 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
									v67 = and_r(v59, v66);
									v68 = any(&v67);
									if v68 {
										v73 = and_r(v38, splat(if ((v44 < 2u32)) { u32::MAX } else { 0 }));
										v74 = bic_r(v67, v73);
										v79 = bsl_r(v67, orr_r(v45, R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(bsl_r(v74, splat(v44 as u32), splat(1u32.wrapping_sub(v44) as u32)).0[r], vdupq_n_u32(31)))) }])), v45);
										v82 = v79;
										break 'b16;
									} else {
										v82 = v45;
										break 'b16;
									}
								}
								v83 = bic_r(v59, v30);
								v84 = any(&v83);
								if v84 {
									v86 = v44.wrapping_add(1u32);
									(v43, v44, v45) = (v83, v86, v82);
									continue 'l6;
								} else {
									v48 = v82;
									break 'b11;
								}
							} else {
								v48 = v45;
								break 'b11;
							}
						} else {
							v48 = v45;
							break 'b11;
						}
					}
					v51 = cne_r(and_r(a4, v40), splat(0u32 as u32));
					v52 = and_r(v31, v51);
					v53 = orr_r(v30, v52);
					v54 = bic_r(v31, v53);
					v55 = any(&v54);
					if v55 {
						v89 = and_r(v48, v40);
						v91 = ceq_r(v89, v40);
						v92 = and_r(v54, v91);
						v93 = bsl_r(v92, splat(0u32 as u32), splat(4294967295u32 as u32));
						v94 = orr_r(v53, v92);
						v95 = bic_r(v54, v94);
						v96 = any(&v95);
						if v96 {
							v100 = and_r(v40, mvn_r(v48));
							v103 = ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(a3.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v23.0[r], vdupq_n_u32(31))))) }]), splat(1u32 as u32)), splat(0u32 as u32));
							v108 = orr_r(v103, cne_r(and_r(v100, sub_r(v100, splat(1u32 as u32))), splat(0u32 as u32)));
							v109 = and_r(v95, v108);
							v110 = bsl_r(v109, splat(4294967295u32 as u32), v93);
							v111 = orr_r(v94, v109);
							v112 = bic_r(v95, v111);
							v113 = any(&v112);
							if v113 {
								'b26: {
									if v113 {
										(v118, v119, v120, v121) = (v112, 1u32, v110, v111);
										'l25: loop {
											v122 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v164 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]);
											v123 = 1u32.wrapping_add(v119);
											v125 = add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), v122));
											v130 = lda_u32(add64(a0, cat_w(add_r(v125, splat(4u32.wrapping_mul(v123) as u32)), R([vdupq_n_u32(0); 1]))), v118);
											v131 = cne_r(v130, splat(0u32 as u32));
											v134 = and_r(v131, ceq_r(and_r(v130, splat(15u32 as u32)), v89));
											v140 = and_r(v134, ceq_r(v100, R([{ let r = 0usize; vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(R([{ let r = 0usize; vshlq_u32(v130.0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))) }]), splat(15u32 as u32)).0[r], vdupq_n_u32(31)))) }])));
											v141 = and_r(v118, v140);
											v142 = bsl_r(v141, splat(v119 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v118, v143);
											v145 = any(&v144);
											if v145 {
												v154 = v119.wrapping_add(1u32);
												if v145 {
													if ((v154 < 3u32)) {
														(v118, v119, v120, v121) = (v144, v154, v142, v143);
														continue 'l25;
													} else {
														(v147, v148) = (v143, v142);
														break 'b26;
													}
												} else {
													(v147, v148) = (v143, v142);
													break 'b26;
												}
											} else {
												(v147, v148) = (v143, v142);
												break 'b26;
											}
										}
									} else {
										(v147, v148) = (v111, v110);
										break 'b26;
									}
								}
								v149 = bic_r(v112, v147);
								v150 = bsl_r(v149, splat(4294967295u32 as u32), v148);
								v35 = v150;
								break 'b5;
							} else {
								v35 = v110;
								break 'b5;
							}
						} else {
							v35 = v93;
							break 'b5;
						}
					} else {
						v35 = splat(4294967295u32 as u32);
						break 'b5;
					}
				}
			} else {
				v35 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v35 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `docs_of_docs_of`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb16c65121591a34(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
		v34 = (cx.tg as u64).wrapping_add(0);
		v35 = (cx.tg as u64).wrapping_add(272);
		if ((v29 != 0)) {
			v38 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v42 = (((v29.wrapping_add((((v30 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v38 >= v42)) {
				return;
			} else {
				v47 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v52 = (((v29.wrapping_add((((v30.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 >= v52)) {
					return;
				} else {
					v56 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v61 = (((v29.wrapping_add((((v30.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v56 >= v61)) {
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
	v66 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v67 = iota(cx.lid0);
	v68 = (if (0u32 as usize) < 3 { cx.l.block[(0u32 as usize)] } else { 1 }) as u32;
	i876fdd89bf3b38cd(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

