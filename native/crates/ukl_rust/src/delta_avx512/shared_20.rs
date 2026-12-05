//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `px_hash_row`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i522af1cc5d1e9e2c(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
						continue 'l1;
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
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i524ad337d7112c67(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12288);
		v16 = (cx.fp as u64).wrapping_add(23552);
		if5031ccb1b267c6f(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 240);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 240);
		v21 = v15.wrapping_add(240u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12632);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(31232);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 352);
	return ;
}

/// `enc_open`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i525a351591d45a99(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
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
	let mut v192: R<2>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v218: R<1>;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v222: R<1>;
	let mut v223: u32;
	let mut v73: bool;
	let mut v224: bool;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v90: R<1>;
	let mut v91: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v81: R<1>;
	let mut v92: bool;
	let mut v232: R<1>;
	let mut v243: bool;
	let mut v87: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v238: u32;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v260: R<1>;
	let mut v261: u32;
	let mut v109: R<1>;
	let mut v94: R<1>;
	let mut v98: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v251: R<1>;
	let mut v262: bool;
	let mut v115: u32;
	let mut v122: bool;
	let mut v257: u32;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v287: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v272: R<1>;
	let mut v276: R<1>;
	let mut v296: R<1>;
	let mut v297: u32;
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
	let mut v293: u32;
	let mut v298: bool;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v326: R<1>;
	let mut v327: u32;
	let mut v153: bool;
	let mut v308: R<2>;
	let mut v310: u64;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v316: R<1>;
	let mut v319: R<1>;
	let mut v320: bool;
	let mut v328: bool;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v181: u32;
	let mut v323: u32;
	let mut v341: R<1>;
	let mut v342: R<1>;
	let mut v343: bool;
	let mut v172: R<1>;
	let mut v155: R<1>;
	let mut v159: R<1>;
	let mut v346: u32;
	let mut v348: R<1>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<1>;
	let mut v354: R<1>;
	let mut v355: bool;
	let mut v330: R<1>;
	let mut v338: R<1>;
	let mut v178: u32;
	let mut v358: u32;
	'b5: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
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
			v58 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, 16u32, 4u32);
			v59 = mul_r(splat(24u32 as u32), v35);
			v60 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v41, a3, 1u32, v59, 4u32);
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
						'b36: {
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
										break 'b36;
									}
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						}
						v94 = add_r(v58, splat(0u32 as u32));
						{ let i = words1(v94); stj_u32(v66, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						v98 = add_r(v58, splat(4u32 as u32));
						{ let i = words1(v98); stj_u32(v66, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						(v118, v119, v120, v121) = (v66, 0u32, splat(4294967295u32 as u32), v65);
						'l42: loop {
							'b54: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v31);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										'b65: {
											v135 = v119.wrapping_mul(24u32);
											v136 = add_r(v60, splat(v135 as u32));
											v137 = 64u32.wrapping_mul(v57);
											v138 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v131, a3, 1u32, v137, 8u32);
											v140 = ceq_r(v138, splat(4294967295u32 as u32));
											v141 = and_r(v131, v140);
											v142 = bsl_r(v141, splat(4294967295u32 as u32), v120);
											v143 = orr_r(v121, v141);
											v144 = bic_r(v131, v143);
											v145 = any(&v144);
											if v145 {
												(v151, v152) = (v144, 0u32);
												'l64: loop {
													'b79: {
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
																	continue 'l64;
																} else {
																	break 'b79;
																}
															} else {
																break 'b79;
															}
														} else {
															break 'b79;
														}
													}
													v155 = add_r(v136, splat(0u32 as u32));
													{ let i = words1(v155); stj_u32(v144, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													v159 = add_r(v136, splat(8u32 as u32));
													{ let i = words1(v159); stj_u32(v144, splat(1u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													i5ee344bfe84cbff9(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v144, a1, add_r(v136, splat(16u32 as u32)), v138, v46, 8u32);
													break 'b65;
												}
											} else {
												break 'b65;
											}
										}
										if v145 {
											v181 = v119.wrapping_add(1u32);
											(v118, v119, v120, v121) = (v144, v181, v142, v143);
											continue 'l42;
										} else {
											(v124, v125) = (v143, v142);
											break 'b54;
										}
									} else {
										(v124, v125) = (v121, v120);
										break 'b54;
									}
								} else {
									(v124, v125) = (v121, v120);
									break 'b54;
								}
							}
							v126 = bic_r(v66, v124);
							v127 = any(&v126);
							if v127 {
								ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v126, a1, add_r(v58, splat(8u32 as u32)), v60, v31, 4u32);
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
			(v50, v51) = (v8, splat(v11 as u32));
			break 'b5;
		}
	}
	'b13: {
		v52 = bic_r(v3, v50);
		v53 = any(&v52);
		if v53 {
			v190 = fla((cx.fp as u64).wrapping_add(8192), 216);
			i427e7b16e60bf5dd(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a0);
			v192 = fla((cx.fp as u64).wrapping_add(32768), 216);
			cpyb((cx.fp as u64).wrapping_add(8192), (cx.fp as u64).wrapping_add(32768), &v52, 216);
			v195 = ld_u32(((cx.fp as u64).wrapping_add(8192).wrapping_add(12u64)) as *const u8, iota(0), 216);
			v197 = cgt_r(v195, splat(1u32 as u32));
			v198 = bic_r(v52, v197);
			v199 = bsl_r(v198, splat(1u32 as u32), v195);
			v200 = i17e42f4adafc5751(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, 112u32, 8u32);
			v201 = mul_r(splat(136u32 as u32), v35);
			v202 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v201, 8u32);
			v203 = mul_r(splat(200u32 as u32), v199);
			v204 = i7caa12d1a3f24fa3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v52, a3, 1u32, v203, 8u32);
			v205 = ceq_r(v200, splat(4294967295u32 as u32));
			v207 = orr_r(v205, ceq_r(v202, splat(4294967295u32 as u32)));
			v210 = orr_r(v207, ceq_r(v204, splat(4294967295u32 as u32)));
			v211 = and_r(v52, v210);
			v212 = bsl_r(v211, splat(4294967295u32 as u32), v51);
			v213 = orr_r(v50, v211);
			v214 = bic_r(v52, v213);
			v215 = any(&v214);
			if v215 {
				(v222, v223) = (v214, 0u32);
				'l15: loop {
					'b25: {
						v224 = any(&v222);
						if v224 {
							v227 = splat(if ((v223 < 112u32)) { u32::MAX } else { 0 });
							v228 = and_r(v222, v227);
							v229 = any(&v228);
							if v229 {
								v232 = add_r(v200, splat(v223 as u32));
								{ let i = words1(v232); stj_u32(v228, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								if v229 {
									v238 = v223.wrapping_add(4u32);
									(v222, v223) = (v228, v238);
									continue 'l15;
								} else {
									(v241, v242) = (v214, 0u32);
									break 'b25;
								}
							} else {
								(v241, v242) = (v214, 0u32);
								break 'b25;
							}
						} else {
							(v241, v242) = (v214, 0u32);
							break 'b25;
						}
					}
					'l25: loop {
						'b39: {
							v243 = any(&v241);
							if v243 {
								v246 = clt_r(splat(v242 as u32), v201);
								v247 = and_r(v241, v246);
								v248 = any(&v247);
								if v248 {
									v251 = add_r(v202, splat(v242 as u32));
									{ let i = words1(v251); stj_u32(v247, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									if v248 {
										v257 = v242.wrapping_add(4u32);
										(v241, v242) = (v247, v257);
										continue 'l25;
									} else {
										(v260, v261) = (v214, 0u32);
										break 'b39;
									}
								} else {
									(v260, v261) = (v214, 0u32);
									break 'b39;
								}
							} else {
								(v260, v261) = (v214, 0u32);
								break 'b39;
							}
						}
						'l39: loop {
							'b51: {
								v262 = any(&v260);
								if v262 {
									v282 = clt_r(splat(v261 as u32), v203);
									v283 = and_r(v260, v282);
									v284 = any(&v283);
									if v284 {
										v287 = add_r(v204, splat(v261 as u32));
										{ let i = words1(v287); stj_u32(v283, splat(0u32 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v284 {
											v293 = v261.wrapping_add(4u32);
											(v260, v261) = (v283, v293);
											continue 'l39;
										} else {
											break 'b51;
										}
									} else {
										break 'b51;
									}
								} else {
									break 'b51;
								}
							}
							v265 = clt_r(v31, splat(8u32 as u32));
							v266 = bic_r(v214, v265);
							v267 = bsl_r(v266, splat(8u32 as u32), v31);
							v268 = add_r(v200, splat(0u32 as u32));
							{ let i = words1(v268); stj_u32(v214, v31, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v272 = add_r(v200, splat(4u32 as u32));
							{ let i = words1(v272); stj_u32(v214, splat(a2 as u32), |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							v276 = add_r(v200, splat(8u32 as u32));
							{ let i = words1(v276); stj_u32(v214, v267, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							(v296, v297) = (v214, 0u32);
							'l57: loop {
								'b68: {
									v298 = any(&v296);
									if v298 {
										v301 = clt_r(splat(v297 as u32), v267);
										v302 = and_r(v296, v301);
										v303 = any(&v302);
										if v303 {
											v308 = add64(add64(splat64(a1 as u64), cat_w(v200, R([vdupq_n_u32(0); 1]))), splat64(16u64 as u64));
											v310 = (2u32.wrapping_mul(v297) as u64);
											v311 = add64(v308, splat64(v310 as u64));
											v312 = lda_u64(v28, v302);
											v316 = lda_u8(add64(v312, splat64(((48u32.wrapping_add(v297) as u64)) as u64)), v302);
											{ let i = words1(v200); stj_u16(v302, v316, |j| ((0u64.wrapping_add((a1 as u64)).wrapping_add(16u64).wrapping_add((v310 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v319 = bic_r(v302, v213);
											v320 = any(&v319);
											if v320 {
												v323 = v297.wrapping_add(1u32);
												(v296, v297) = (v319, v323);
												continue 'l57;
											} else {
												(v326, v327) = (v214, 0u32);
												break 'b68;
											}
										} else {
											(v326, v327) = (v214, 0u32);
											break 'b68;
										}
									} else {
										(v326, v327) = (v214, 0u32);
										break 'b68;
									}
								}
								'l68: loop {
									'b82: {
										v328 = any(&v326);
										if v328 {
											v341 = clt_r(splat(v327 as u32), v195);
											v342 = and_r(v326, v341);
											v343 = any(&v342);
											if v343 {
												v346 = v327.wrapping_mul(200u32);
												v348 = add_r(add_r(v204, splat(v346 as u32)), splat(0u32 as u32));
												v350 = add64(splat64(a1 as u64), cat_w(v348, R([vdupq_n_u32(0); 1])));
												v351 = lda_u64(v28, v342);
												v352 = i9e9a4ac86aead0ac(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v342, v351, splat(v327 as u32));
												{ let i = words1(v348); stj_u32(v342, v352, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												v354 = bic_r(v342, v213);
												v355 = any(&v354);
												if v355 {
													v358 = v327.wrapping_add(1u32);
													(v326, v327) = (v354, v358);
													continue 'l68;
												} else {
													break 'b82;
												}
											} else {
												break 'b82;
											}
										} else {
											break 'b82;
										}
									}
									v330 = add_r(v200, splat(12u32 as u32));
									{ let i = words1(v330); stj_u32(v214, v195, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v214, a1, add_r(v200, splat(32u32 as u32)), v202, v31, 8u32);
									ief814ff520c789c3(Cx { fp: cx.fp.wrapping_add(17408), ..cx }, v214, a1, add_r(v200, splat(40u32 as u32)), v204, v195, 8u32);
									v338 = bsl_r(v214, v200, v212);
									v218 = v338;
									break 'b13;
								}
							}
						}
					}
				}
			} else {
				v218 = v212;
				break 'b13;
			}
		} else {
			v218 = v51;
			break 'b13;
		}
	}
	return v218;
}

/// `src_place_pass`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i529008b25e8ca5d4(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: u32, a3: R<2>, a4: u32, a5: R<1>, a6: R<1>, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v31: R<2>;
	let mut v36: R<1>;
	v0 = k;
	v13 = add64(a1, splat64(((a2.wrapping_add(4u32) as u64)) as u64));
	v14 = lda_u32(v13, v0);
	v16 = cne_r(v14, splat(0u32 as u32));
	v17 = bic_r(v0, v16);
	v18 = bsl_r(v17, splat(a4 as u32), a5);
	v19 = lda_u32(v13, v0);
	v21 = cne_r(v19, splat(0u32 as u32));
	v22 = bic_r(v0, v21);
	v23 = bsl_r(v22, a5, splat(a4 as u32));
	v26 = lda_u32(add64(a1, splat64(((a2 as u64)) as u64)), v0);
	v27 = i23a58575f616819a(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a3, v18, a6, v26, a7);
	v31 = add64(a3, cat_w(add_r(v23, mul_r(splat(4u32 as u32), v27)), R([vdupq_n_u32(0); 1])));
	v36 = lda_u32(add64(a3, cat_w(add_r(v18, mul_r(splat(4u32 as u32), a7)), R([vdupq_n_u32(0); 1]))), v0);
	sta_u32(v31, v0, v36);
	return ;
}

/// `merge_xpasses_again`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52f0dda4fabaa47c(cx: Cx) {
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
	i0a1f19045a580dfb(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `runs_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i52f74d54cf634409(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v10: bool;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v36: u32;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v10 = false;
		v12 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18) = (v3, 0u32, splat(if v10 { u32::MAX } else { 0 }), v8);
			'l3: loop {
				v19 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a1, v16);
				v20 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, a0, a2, v16);
				v22 = ne64(v19, v20);
				v23 = and_r(v15, v22);
				v24 = bsl_r(v23, splat(if false { u32::MAX } else { 0 }), v17);
				v25 = orr_r(v18, v23);
				v26 = bic_r(v15, v25);
				v27 = any(&v26);
				if v27 {
					v36 = v16.wrapping_add(1u32);
					if v27 {
						if ((v36 < v12)) {
							(v15, v16, v17, v18) = (v26, v36, v24, v25);
							continue 'l3;
						} else {
							(v29, v30) = (v25, v24);
							break 'b4;
						}
					} else {
						(v29, v30) = (v25, v24);
						break 'b4;
					}
				} else {
					(v29, v30) = (v25, v24);
					break 'b4;
				}
			}
		} else {
			(v29, v30) = (v8, splat(if v10 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v31 = bic_r(v3, v29);
	return bsl_r(v31, splat(if true { u32::MAX } else { 0 }), v30);
}

/// `clif_f17_end_stated`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i539b3b9e5916178f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = i85fae82afd91bfb6(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v6 = i2db2688285d9dcef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	return add_r(v5, v6);
}

/// `consolidate_ranks_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53a05c41700b30e8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v25: u64;
	let mut v29: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v48: u32;
	let mut v41: u32;
	let mut v43: u64;
	let mut v45: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v57: u32;
	let mut v58: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v65: u64;
	let mut v67: u32;
	let mut v68: u32;
	'b3: {
		v2 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		ibd99d4745754a7b9(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(58880);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v18 = (((v12.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
		v19 = (cx.fp as u64).wrapping_add(20736);
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v21);
		v23 = (cx.fp as u64).wrapping_add(22784);
		idef47040e179673a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v22, v18);
		v25 = (cx.fp as u64).wrapping_add(42496);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
		v29 = (((v23.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v30 = (((v20 as u64)) as *const u32).read_unaligned();
		v31 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, a0, v30);
		v32 = (cx.fp as u64).wrapping_add(39424);
		core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v36 != 0u32)) {
			v48 = 0u32;
			break 'b3;
		} else {
			'b6: {
				v41 = (((v29.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
				v43 = (((v32 as u64)) as *const u64).read_unaligned();
				v45 = (((v43.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v41 > v45)) {
					v52 = v41;
					break 'b6;
				} else {
					v52 = v45;
					break 'b6;
				}
			}
			v53 = (cx.fp as u64).wrapping_add(25088);
			i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v11);
			v55 = (cx.fp as u64).wrapping_add(54784);
			core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 216);
			v57 = (((v53 as u64)) as *const u32).read_unaligned();
			v58 = (cx.fp as u64).wrapping_add(32000);
			i7fb044739737f25a(Cx { fp: cx.fp.wrapping_add(39424), ..cx }, v2, v11);
			core::ptr::copy((v55 as u64) as *const u8, (v58 as u64) as *mut u8, 216);
			v62 = (((v58.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v63 = v57.wrapping_add(v62);
			core::ptr::copy((v19 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
			v65 = (((v32 as u64)) as *const u64).read_unaligned();
			v67 = (((v65.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = v63.wrapping_mul(v67);
			if ((v52 > v68)) {
				v48 = v52;
				break 'b3;
			} else {
				v48 = v68;
				break 'b3;
			}
		}
	}
	return v48;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53c6e0c68fea14e4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u32;
	v1 = k;
	v8 = (cx.fp as u64).wrapping_add(7424);
	v9 = (cx.fp as u64).wrapping_add(14080);
	ibd99d4745754a7b9(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, false);
	v11 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v11 as u64) as *const u8, (v9 as u64) as *mut u8, 208);
	core::ptr::copy((v9 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	v15 = (((v9.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v16 = (cx.fp as u64).wrapping_add(20736);
	v17 = a1.wrapping_add(4u64);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v18);
	v20 = (cx.fp as u64).wrapping_add(22784);
	idef47040e179673a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v19, v15);
	v22 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
	core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
	v25 = (((v17 as u64)) as *const u32).read_unaligned();
	v26 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v25);
	v27 = i8001fc7989b94c01(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v8, v16, a5);
	return v27;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53c829fe82eaa28b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 15] as u64);
				v62 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 15] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_leaf`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i53cee6926e019e3d(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v8 = i658e973a1ae567c4(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v11 = ceq_r(cne_r(and_r(v8, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v12 = v11;
		v13 = and_r(v0, v12);
		v14 = any(&v13);
		if v14 {
			v16 = a0.wrapping_add(8u64);
			v17 = (((v16 as u64)) as *const u64).read_unaligned();
			v18 = a0.wrapping_add(32u64);
			v19 = (((v16 as u64)) as *const u64).read_unaligned();
			v20 = i44343a99d78143a6(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v13, v17, v18, v19, a1);
			v22 = bsl_r(v13, ceq_r(v20, splat(4294967295u32 as u32)), v11);
			v25 = v22;
			break 'b3;
		} else {
			v25 = v11;
			break 'b3;
		}
	}
	return v25;
}

/// `clif_f17_first_child`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i545204bb686230dc(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: R<1>;
	let mut v10: R<1>;
	v0 = k;
	v7 = i7fc16b1b05f9c199(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v9 = cgt_r(v7, splat(1u32 as u32));
	v10 = bic_r(v0, v9);
	return bsl_r(v10, splat(4294967295u32 as u32), splat(a3.wrapping_add(1u32) as u32));
}

/// `clif_tape_number`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i548a610512074b99(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ibb39d3ac544f20db(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = ibc11714265dae4ab(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `wv_first`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i548eff0c5e54be4d(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: R<1>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	'b5: {
		v0 = k;
		v12 = ceq_r(a1, splat(1u32 as u32));
		v13 = and_r(v0, v12);
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			'b6: {
				v18 = ceq_r(a1, splat(2u32 as u32));
				v19 = and_r(v14, v18);
				v20 = any(&v19);
				if v20 {
					v25 = add64(a0, splat64(8u64 as u64));
					v26 = lda_u64(v25, v19);
					v27 = add64(a0, splat64(32u64 as u64));
					v28 = lda_u64(v25, v19);
					v29 = i7e51b2b9c132e280(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v19, v26, v27, v28, a2);
					v30 = bsl_r(v19, v29, a2);
					v31 = orr_r(v13, v19);
					(v34, v35) = (v31, v30);
					break 'b6;
				} else {
					(v34, v35) = (v13, a2);
					break 'b6;
				}
			}
			v36 = bic_r(v14, v34);
			v38 = ceq_r(a1, splat(3u32 as u32));
			v39 = and_r(v36, v38);
			v40 = bsl_r(v39, splat(0u32 as u32), v35);
			v41 = orr_r(v34, v39);
			v42 = bic_r(v36, v41);
			v43 = bsl_r(v42, splat(4294967295u32 as u32), v40);
			v23 = v43;
			break 'b5;
		} else {
			v23 = a2;
			break 'b5;
		}
	}
	return v23;
}

/// `text_same`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54d18ed16253ad08(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v4: R<1>;
	let mut v9: bool;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v31: R<1>;
	let mut v37: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words1(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i90f584225690f26d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i90f584225690f26d(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i54e54d3cf97f5df5(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v15: i64;
	let mut v20: i32;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v36: u32;
	let mut v38: u32;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v65: R<1>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v74: u64;
	let mut v75: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v114: R<2>;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: R<1>;
	let mut v129: R<2>;
	let mut v130: i32;
	let mut v115: R<1>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v139: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v15 = 0i64;
		v20 = 0i32;
		v22 = i4795b617dad4b1ae(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v4, a0, a1, a2);
		v24 = ceq_r(v22, R([vdupq_n_u32(0); 1]));
		v25 = and_r(v4, v24);
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, a1, a2);
				v30 = fla((cx.fp as u64).wrapping_add(15616), 80);
				id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, a0, v29);
				v32 = fla((cx.fp as u64).wrapping_add(27648), 80);
				cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v26, 80);
				v34 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v26, v30, a2, splat(a5 as u32));
				v36 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v38 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v36 < v38)) {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v36 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				} else {
					(v46, v47, v48, v49, v50, v51, v52) = (v26, splat(0u32 as u32), splat(v38 as u32), splat(v20 as u32), splat(0u32 as u32), v25, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v53 = any(&v46);
					if v53 {
						v59 = clt_r(v47, v48);
						v60 = and_r(v46, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v65 = R(core::array::from_fn(|r| vshlq_u32(add_r(v47, v48).0[r], vdupq_n_s32(-1))));
								v66 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v60, a3, v65, 0u32);
								v68 = eq64(v66, v34);
								v69 = and_r(v60, v68);
								v70 = any(&v69);
								if v70 {
									v74 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v75 = mul_r(splat(4u32 as u32), v65);
									v80 = ld_u32((0u64.wrapping_add((v74 as u64)).wrapping_add((a3 as u64))) as *const u8, ix_on(v69, v75), 1);
									v81 = bsl_r(v69, v80, v49);
									v83 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v81.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v84 = and_r(v69, v83);
									v85 = bsl_r(v84, splat(0u32 as u32), v50);
									v86 = orr_r(v51, v84);
									v87 = bic_r(v69, v52);
									v88 = bic_r(v87, v86);
									v89 = orr_r(v52, v88);
									(v92, v93, v94, v95) = (v89, v86, v81, v85);
									break 'b16;
								} else {
									(v92, v93, v94, v95) = (v52, v51, v49, v50);
									break 'b16;
								}
							}
							v96 = bic_r(v60, v92);
							v97 = bic_r(v96, v93);
							v99 = lt64s(v66, v34);
							v100 = and_r(v97, v99);
							v101 = bic_r(v97, v99);
							v103 = bsl_r(v100, add_r(v65, splat(1u32 as u32)), v47);
							v104 = bsl_r(v101, v65, v48);
							(v46, v47, v48, v49, v50, v51, v52) = (v97, v103, v104, v94, v95, v93, v92);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v55 = bic_r(v26, v51);
				v56 = any(&v55);
				if v56 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v56 {
									if ((0u32 < a4)) {
										(v113, v114) = (0u32, splat64(v15 as u64));
										'l25: loop {
											v115 = iba1d3cf2a8f84e71(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, a1, a2);
											id98c688f34de3d9f(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, a0, v115);
											cpyb((cx.fp as u64).wrapping_add(15616), (cx.fp as u64).wrapping_add(27648), &v55, 80);
											v118 = i3b1bd2a7b64b9d52(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v55, v30, a2, splat(v113 as u32));
											v119 = bsl_w(v55, v118, v114);
											ic5aab574a8154650(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v55, a6, a7, v113, v119);
											if v56 {
												v139 = v113.wrapping_add(1u32);
												if v56 {
													if ((v139 < a4)) {
														(v113, v114) = (v139, v119);
														continue 'l25;
													} else {
														break 'b24;
													}
												} else {
													break 'b24;
												}
											} else {
												break 'b24;
											}
										}
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v122 = ((-1i64 as i32) as u32);
							v124 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							v125 = mul_r(splat(4u32 as u32), a7);
							v129 = add64(splat64(a6 as u64), add64(splat64(v124 as u64), cat_w(v125, R([vdupq_n_u32(0); 1]))));
							v130 = (v122 as i32);
							{ let i = words1(v125); stj_u32(v55, splat(v130 as u32), |j| ((0u64.wrapping_add((v124 as u64)).wrapping_add((a6 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							idf2e2a7f33fd5edb(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v55, a6, a7, v130);
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v111 = bsl_r(v55, splat(1u32 as u32), v50);
					v42 = v111;
					break 'b5;
				} else {
					v42 = v50;
					break 'b5;
				}
			}
		} else {
			v42 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v42;
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5503adca4bb191ac(cx: Cx) {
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
	idb72ef77f508886b(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `state_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i554de3fe39b2dfd5(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	'b3: {
		v0 = k;
		v5 = i7cd9a24cf6452819(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2);
		v6 = cne_r(v5, splat(4294967295u32 as u32));
		v7 = v6;
		v8 = and_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			v11 = fla((cx.fp as u64).wrapping_add(6400), 80);
			i4e0d217c59440f5d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, v5);
			v13 = fla((cx.fp as u64).wrapping_add(18432), 80);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(18432), &v8, 80);
			v15 = i22ec5f5d08cdbf9d(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v8, a0, a1, v5, v11, a2);
			v16 = bsl_r(v8, v15, v6);
			v19 = v16;
			break 'b3;
		} else {
			v19 = v6;
			break 'b3;
		}
	}
	return v19;
}

/// `wv_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55992c2acb1c34c5(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v14: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v29: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v47: R<1>;
	let mut v50: u32;
	v2 = k;
	v12 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
	v14 = add_r(splat(v12 as u32), mul_r(splat(4u32 as u32), a1));
	v17 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v14), 1);
	v18 = add_r(v17, splat(24u32 as u32));
	v21 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v18), 1);
	v22 = add_r(v17, splat(48u32 as u32));
	(v24, v25, v26) = (v2, 0u32, v22);
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v31 = clt_r(splat(v25 as u32), a2);
				v34 = and_r(v31, clt_r(splat(v25 as u32), v21));
				v35 = and_r(v24, v34);
				v36 = any(&v35);
				if v36 {
					v39 = add_r(v26, splat(8u32 as u32));
					v42 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v35, v39), 1);
					v47 = bsl_r(v35, add_r(v26, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v42)))), v26);
					if v36 {
						v50 = v25.wrapping_add(1u32);
						(v24, v25, v26) = (v35, v50, v47);
						continue 'l1;
					} else {
						v29 = v47;
						break 'b6;
					}
				} else {
					v29 = v26;
					break 'b6;
				}
			} else {
				v29 = v26;
				break 'b6;
			}
		}
		return v29;
	}
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i55ba5c3d4a2c0461(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, true);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			ia698202e575b341e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i904f1d1403e2a1e6(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v115, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			i26a49d461d06a696(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `order_rank_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i561fb33e0e1baaeb(cx: Cx) {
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
	ia980efd44cb3e339(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i562cf4d020bb24c1(cx: Cx) {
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
	i74721ef17c4d9331(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i563f66b09f8f3e48(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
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
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55296);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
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
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			ibd58b3390a360c94(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(57856), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(57856), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26624).wrapping_add(204u64)) as *const u8, iota(0), 208);
			v115 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(41472), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(41472), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v48, v124);
			ib8b4de1bb43efd15(Cx { fp: cx.fp.wrapping_add(38400), ..cx }, v95, v107, v115, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56785de57f68f73a(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, a0, a1, splat(v23 as u32));
							v38 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = ic85e1d3ee3fc890c(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `sk_few_remove`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56d6be4a92dc47e0(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: i64) -> R<2> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v14: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v24: u64;
	let mut v27: u64;
	let mut v29: i64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v39: R<1>;
	let mut v45: u64;
	let mut v46: i64;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v61: i64;
	let mut v78: u32;
	let mut v66: i64;
	let mut v68: R<2>;
	let mut v72: R<2>;
	let mut v70: R<2>;
	let mut v81: u64;
	let mut v82: u64;
	let mut v74: i64;
	let mut v75: R<2>;
	let mut v76: R<1>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v14 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22, v23) = (v3, 0u32, v8, splat64(v14 as u64), splat64(v14 as u64));
			'l3: loop {
				'b9: {
					v24 = a0.wrapping_add(1360u64);
					v27 = v24.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v29 = (((base_on(&v19, (v27.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v31 = ne64(splat64(v29 as u64), a1);
					v32 = and_r(v19, v31);
					v33 = bic_r(v19, v32);
					v34 = bic_r(v33, v21);
					v35 = any(&v34);
					if v35 {
						v45 = v27.wrapping_add(8u64);
						v46 = (((v45 as u64)) as *const i64).read_unaligned();
						if ((v46 <= (0i64 as i64))) {
							v57 = bsl_w(v34, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v58 = orr_r(v21, v34);
							(v50, v51, v52) = (v58, v57, v23);
							break 'b9;
						} else {
							if v35 {
								'b18: {
									v61 = (((v45 as u64)) as *const i64).read_unaligned();
									if ((v61.wrapping_sub(a2) > (0i64 as i64))) {
										v66 = (((v45 as u64)) as *const i64).read_unaligned();
										v68 = bsl_w(v34, splat64(v66.wrapping_sub(a2) as u64), v23);
										v72 = v68;
										break 'b18;
									} else {
										v70 = bsl_w(v34, splat64((0i64 as i64) as u64), v23);
										v72 = v70;
										break 'b18;
									}
								}
								(((v45 as u64)) as *mut i64).write_unaligned((l64(v72)[last(&v34)] as i64));
								v74 = (((v45 as u64)) as *const i64).read_unaligned();
								v75 = bsl_w(v34, splat64(v74 as u64), v22);
								v76 = orr_r(v21, v34);
								(v50, v51, v52) = (v76, v75, v72);
								break 'b9;
							} else {
								(v50, v51, v52) = (v21, v22, v23);
								break 'b9;
							}
						}
					} else {
						(v50, v51, v52) = (v21, v22, v23);
						break 'b9;
					}
				}
				v53 = bic_r(v19, v50);
				v54 = any(&v53);
				if v54 {
					v78 = v20.wrapping_add(1u32);
					if v54 {
						v81 = (v78 as u64);
						v82 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v81 < v82)) {
							(v19, v20, v21, v22, v23) = (v53, v78, v50, v51, v52);
							continue 'l3;
						} else {
							(v37, v38) = (v50, v51);
							break 'b4;
						}
					} else {
						(v37, v38) = (v50, v51);
						break 'b4;
					}
				} else {
					(v37, v38) = (v50, v51);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v8, splat64(v14 as u64));
			break 'b4;
		}
	}
	v39 = bic_r(v3, v37);
	return bsl_w(v39, splat64((((-1i64 as i32) as i64)) as u64), v38);
}

/// `k0_pass_docs_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56e42ef9f539e992(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v11: R<1>;
	let mut v43: u32;
	let mut v56: u32;
	let mut v58: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: u32;
	let mut v70: u32;
	let mut v74: u64;
	let mut v77: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v92: u64;
	let mut v97: u32;
	let mut v98: bool;
	let mut v112: R<1>;
	let mut v109: u32;
	let mut v110: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v116: u32;
	let mut v125: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u64;
	let mut v147: bool;
	let mut v126: R<1>;
	let mut v151: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v163: u64;
	let mut v164: R<2>;
	let mut v167: R<2>;
	let mut v169: u32;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v186: R<1>;
	let mut v187: u32;
	let mut v188: R<1>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v184: u32;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v189: R<2>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v197: R<2>;
	let mut v200: R<2>;
	let mut v201: R<1>;
	let mut v205: u64;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v211: R<1>;
	let mut v228: bool;
	let mut v216: u32;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: bool;
	let mut v230: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	let mut v246: R<1>;
	let mut v231: u32;
	let mut v249: R<1>;
	v11 = k;
	v43 = 0u32;
	v56 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v58 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v59 = (((a3 as u64)) as *const u32).read_unaligned();
	v60 = (cx.fp as u64).wrapping_add(8704);
	v61 = (cx.fp as u64).wrapping_add(14336);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(51200);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, a29);
	if ((v66 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v70 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, a5, a3, v66);
			v74 = a1.wrapping_add((((v66.wrapping_mul(v56) as u64)).wrapping_mul(4u64)));
			v77 = a2.wrapping_add(((v66.wrapping_mul(v58) as u64)));
			v83 = ((v66.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v84 = a4.wrapping_add(v83);
			v85 = a5.wrapping_add(v83);
			v86 = a29.wrapping_sub(v70);
			v87 = ceq_r(a30, splat(0u32 as u32));
			v88 = v87;
			v89 = and_r(v11, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v92 = a27.wrapping_add(0u64);
					v97 = (((v84.wrapping_add((((0u32.wrapping_add(v59) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v98 = (v86 >= v97);
					if v98 {
						v112 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v109 = (((v85.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v110 = (v109 != 0u32);
							if v110 {
								v125 = splat(if v110 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v121 = (((v85.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v123 = bsl_r(v89, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
								v125 = v123;
								break 'b13;
							}
						}
						v126 = bsl_r(v89, v125, splat(if v98 { u32::MAX } else { 0 }));
						v112 = v126;
						break 'b8;
					}
				}
				v113 = v112;
				v114 = bic_r(v89, v113);
				v116 = (words1(bsl_r(v114, splat(0u32 as u32), splat(1u32 as u32)))[first(&v89) & 15] as u32);
				(((v92 as u64)) as *mut u32).write_unaligned(v116);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v103 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v104 = (v103 != 0u32);
		if v104 {
			return ;
		} else {
			v130 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v131 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v130);
			v132 = (cx.fp as u64).wrapping_add(34304);
			core::ptr::copy((v60 as u64) as *const u8, (v132 as u64) as *mut u8, 176);
			v134 = (((v77 as u64)) as *const u64).read_unaligned();
			v136 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v11, v132, ((v134 as u32)));
			v138 = (((v74.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v138);
			v141 = (((v136.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v147 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v85, 2u32, ((400u32.wrapping_add(4u32.wrapping_mul((((v141 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v147)) {
				return ;
			} else {
				'b18: {
					v151 = (v86 == 0u32);
					if v151 {
						v155 = v87;
						break 'b18;
					} else {
						v155 = splat(if v151 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v156 = v155;
					v157 = and_r(v11, v156);
					v158 = any(&v157);
					if v158 {
						v160 = fla((cx.fp as u64).wrapping_add(22016), 16);
						v162 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v60, v162);
						v164 = fla((cx.fp as u64).wrapping_add(34560), 16);
						zrob((cx.fp as u64).wrapping_add(34560), &v157, 16);
						{ let i = words1(iota(0)); stj_u64(v157, splat64(v163 as u64), |j| (((cx.fp as u64).wrapping_add(34560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v167 = fla((cx.fp as u64).wrapping_add(34568), 16);
						v169 = (((v163.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						{ let i = words1(iota(0)); stj_u32(v157, splat(v169 as u32), |j| (((cx.fp as u64).wrapping_add(34568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
						v171 = fla((cx.fp as u64).wrapping_add(35328), 16);
						cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(34560), &v157, 16);
						v173 = fla((cx.fp as u64).wrapping_add(22528), 16);
						cpyb((cx.fp as u64).wrapping_add(22528), (cx.fp as u64).wrapping_add(35328), &v157, 16);
						cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(22528), &v157, 16);
						if v158 {
							(v186, v187, v188) = (splat(v43 as u32), 0u32, splat(v43 as u32));
							'l24: loop {
								v189 = fla((cx.fp as u64).wrapping_add(23296), 24);
								v191 = (((v139.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
								v192 = bsl_r(v157, splat(v191 as u32), v186);
								v194 = add_r(sub_r(v192, splat(3u32 as u32)), splat(v187 as u32));
								v195 = fla((cx.fp as u64).wrapping_add(24064), 24);
								iaf02a7dbb201c995(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v139, v194);
								v197 = fla((cx.fp as u64).wrapping_add(36864), 24);
								cpyb((cx.fp as u64).wrapping_add(24064), (cx.fp as u64).wrapping_add(36864), &v157, 24);
								cpyb((cx.fp as u64).wrapping_add(23296), (cx.fp as u64).wrapping_add(24064), &v157, 24);
								v200 = if9715a01de6901c2(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v189);
								v201 = i19da23e929c590b1(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v157, v160, v189, v200);
								v205 = v131.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v187)) as u64)));
								v207 = ceq_r(v201, splat(4294967295u32 as u32));
								v208 = and_r(v157, v207);
								v209 = bic_r(v157, v207);
								v211 = bsl_r(v209, v201, bsl_r(v208, splat(0u32 as u32), v188));
								(((v205 as u64)) as *mut u32).write_unaligned((words1(v211)[last(&v157)] as u32));
								if v158 {
									v216 = v187.wrapping_add(1u32);
									if v158 {
										if ((v216 < 3u32)) {
											(v186, v187, v188) = (v192, v216, v211);
											continue 'l24;
										} else {
											break 'b23;
										}
									} else {
										break 'b23;
									}
								} else {
									break 'b23;
								}
							}
						} else {
							break 'b23;
						}
					} else {
						break 'b23;
					}
				}
				v178 = fla((cx.fp as u64).wrapping_add(22016), 168);
				v179 = fla((cx.fp as u64).wrapping_add(27392), 168);
				i7be085742c49610a(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v136, v139, v86);
				v181 = fla((cx.fp as u64).wrapping_add(46080), 168);
				cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(46080), &v11, 168);
				cpyb((cx.fp as u64).wrapping_add(22016), (cx.fp as u64).wrapping_add(27392), &v11, 168);
				v184 = ibd84c6eacd6b073d(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v60, v136, v86);
				(v224, v225, v226, v227) = (v11, a30, splat(v43 as u32), splat(0u32 as u32));
				'l25: loop {
					'b34: {
						v228 = any(&v224);
						if v228 {
							v234 = clt_r(v225, splat(v184 as u32));
							v235 = and_r(v224, v234);
							v236 = any(&v235);
							if v236 {
								v239 = i308153ff31245035(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v235, v178, v225);
								v240 = v239;
								v241 = and_r(v235, v240);
								v242 = bic_r(v235, v240);
								v244 = bsl_r(v242, splat(0u32 as u32), bsl_r(v241, splat(1u32 as u32), v226));
								v246 = bsl_r(v235, add_r(v227, v244), v227);
								if v236 {
									v249 = add_r(v225, splat(a31 as u32));
									(v224, v225, v226, v227) = (v235, v249, v244, v246);
									continue 'l25;
								} else {
									v230 = v246;
									break 'b34;
								}
							} else {
								v230 = v227;
								break 'b34;
							}
						} else {
							v230 = v227;
							break 'b34;
						}
					}
					v231 = i9e4f6d1bdc0cedb9(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v11, v230, a30, a31, a27);
					if v90 {
						(((v131.wrapping_add(((400u32.wrapping_add(4u32.wrapping_mul(v86)) as u64))) as u64)) as *mut u32).write_unaligned(v231);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `scan_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i56efe0c554f4ec46(cx: Cx, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v4: R<1>;
	let mut v11: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: u64;
	let mut v39: R<2>;
	let mut v42: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v50: R<1>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v94: u32;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v111: R<2>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: u64;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v185: R<2>;
	let mut v189: R<2>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v199: R<1>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	'b3: {
		v4 = k;
		v11 = R([vdupq_n_u32(0); 1]);
		v22 = fla((cx.fp as u64).wrapping_add(1304), 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v24 = fla((cx.fp as u64).wrapping_add(1305), 32);
		{ let i = words1(iota(0)); stj_u8(v4, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v26 = fla((cx.fp as u64).wrapping_add(1308), 32);
		{ let i = words1(iota(0)); stj_u32(v4, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
		v29 = clt_r(a4, a3);
		v30 = and_r(v4, v29);
		v31 = any(&v30);
		if v31 {
			v33 = fla((cx.fp as u64).wrapping_add(1280), 32);
			v35 = lda_u64(add64(a0, splat64(24u64 as u64)), v30);
			v36 = fla((cx.fp as u64).wrapping_add(2304), 24);
			v37 = (l64(v35)[first(&v30) & 15] as u64);
			iaf02a7dbb201c995(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v30, v37, a4);
			v39 = fla((cx.fp as u64).wrapping_add(11264), 24);
			cpyb((cx.fp as u64).wrapping_add(2304), (cx.fp as u64).wrapping_add(11264), &v30, 24);
			cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2304), iota(0), 24), &v30, 24);
			v42 = fla((cx.fp as u64).wrapping_add(7680), 32);
			cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v30, 32);
			v46 = v30;
			break 'b3;
		} else {
			v46 = v11;
			break 'b3;
		}
	}
	v47 = bic_r(v4, v46);
	v48 = any(&v47);
	if v48 {
		'b8: {
			v50 = sub_r(a4, a3);
			v52 = (((a2.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v54 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v56 = ceq_r(v50, splat(0u32 as u32));
			v57 = and_r(v47, v56);
			v58 = any(&v57);
			if v58 {
				v61 = fla((cx.fp as u64).wrapping_add(1280), 32);
				v62 = 328u32.wrapping_add(v52);
				v63 = fla((cx.fp as u64).wrapping_add(9472), 24);
				zrob((cx.fp as u64).wrapping_add(9472), &v57, 24);
				{ let i = words1(iota(0)); stj_u64(v57, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v66 = fla((cx.fp as u64).wrapping_add(9480), 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(328u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v68 = fla((cx.fp as u64).wrapping_add(9484), 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(v62 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v70 = fla((cx.fp as u64).wrapping_add(9488), 24);
				{ let i = words1(iota(0)); stj_u8(v57, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
				v72 = fla((cx.fp as u64).wrapping_add(10240), 24);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v57, 24);
				v74 = fla((cx.fp as u64).wrapping_add(2816), 24);
				cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v57, 24);
				cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v57, 24);
				{ let i = words1(iota(0)); stj_u32(v57, splat(320u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
				v78 = fla((cx.fp as u64).wrapping_add(7680), 32);
				cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v57, 32);
				v80 = orr_r(v46, v57);
				v83 = v80;
				break 'b8;
			} else {
				v83 = v46;
				break 'b8;
			}
		}
		v84 = bic_r(v47, v83);
		v85 = any(&v84);
		if v85 {
			'b13: {
				v88 = ceq_r(v50, splat(1u32 as u32));
				v89 = and_r(v84, v88);
				v90 = any(&v89);
				if v90 {
					v93 = fla((cx.fp as u64).wrapping_add(1280), 32);
					v94 = 328u32.wrapping_add(v52);
					v95 = v94.wrapping_add(v54);
					v96 = fla((cx.fp as u64).wrapping_add(9472), 24);
					zrob((cx.fp as u64).wrapping_add(9472), &v89, 24);
					{ let i = words1(iota(0)); stj_u64(v89, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v99 = fla((cx.fp as u64).wrapping_add(9480), 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v94 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v101 = fla((cx.fp as u64).wrapping_add(9484), 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(v95 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v103 = fla((cx.fp as u64).wrapping_add(9488), 24);
					{ let i = words1(iota(0)); stj_u8(v89, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
					v105 = fla((cx.fp as u64).wrapping_add(10240), 24);
					cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v89, 24);
					v107 = fla((cx.fp as u64).wrapping_add(2816), 24);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(10240), &v89, 24);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(2816), iota(0), 24), &v89, 24);
					{ let i = words1(iota(0)); stj_u32(v89, splat(324u32 as u32), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v111 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v89, 32);
					v113 = orr_r(v83, v89);
					v116 = v113;
					break 'b13;
				} else {
					v116 = v83;
					break 'b13;
				}
			}
			v117 = bic_r(v84, v116);
			v118 = any(&v117);
			if v118 {
				'b18: {
					v120 = sub_r(v50, splat(2u32 as u32));
					v121 = R(core::array::from_fn(|r| vshlq_u32(v120.0[r], vdupq_n_s32(-1))));
					v123 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v121));
					v124 = and_r(v120, splat(1));
					v126 = add_r(v123, mul_r(splat(4u32 as u32), v124));
					v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v117, v126), 1);
					v130 = ceq_r(v124, splat(1u32 as u32));
					v131 = v130;
					v132 = bic_r(v117, v131);
					{ let i = words1(iota(0)); stj_u32(v117, add_r(v123, bsl_r(v132, splat(0u32 as u32), splat(4u32 as u32))), |j| (((cx.fp as u64).wrapping_add(1308)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v136 = ceq_r(v129, splat(4294967295u32 as u32));
					v137 = and_r(v136, splat(1));
					{ let i = words1(iota(0)); stj_u8(v117, and_r(cne_r(bsl_r(v132, and_r(orr_r(v136, ceq_r(v129, splat(4294967294u32 as u32))), splat(1)), v137), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v144 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(1304)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
					v146 = ceq_r(v144, R([vdupq_n_u32(0); 1]));
					v147 = and_r(v117, v146);
					v148 = any(&v147);
					if v148 {
						v151 = fla((cx.fp as u64).wrapping_add(1280), 32);
						v152 = fla((cx.fp as u64).wrapping_add(9472), 24);
						zrob((cx.fp as u64).wrapping_add(9472), &v147, 24);
						{ let i = words1(iota(0)); stj_u64(v147, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v155 = fla((cx.fp as u64).wrapping_add(9480), 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v157 = fla((cx.fp as u64).wrapping_add(9484), 24);
						{ let i = words1(iota(0)); stj_u32(v147, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9484)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v159 = fla((cx.fp as u64).wrapping_add(9488), 24);
						{ let i = words1(iota(0)); stj_u8(v147, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
						v161 = fla((cx.fp as u64).wrapping_add(10240), 24);
						cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(9472), &v147, 24);
						v163 = fla((cx.fp as u64).wrapping_add(3840), 24);
						cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(10240), &v147, 24);
						cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), at((cx.fp as u64).wrapping_add(3840), iota(0), 24), &v147, 24);
						v166 = fla((cx.fp as u64).wrapping_add(7680), 32);
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v147, 32);
						v168 = orr_r(v116, v147);
						v171 = v168;
						break 'b18;
					} else {
						v171 = v116;
						break 'b18;
					}
				}
				v172 = bic_r(v117, v171);
				v173 = any(&v172);
				if v173 {
					'b23: {
						v175 = fla((cx.fp as u64).wrapping_add(3840), 56);
						v176 = fla((cx.fp as u64).wrapping_add(5632), 56);
						v177 = (l64(a0)[first(&v172) & 15] as u64);
						v179 = eq64(a0, splat64(v177 as u64));
						v180 = bic_r(v172, v179);
						v181 = any(&v180);
						if v181 {
							i389cec5c9b7ed9f8(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, a0, v121);
							v185 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						} else {
							iddfd7260cc34c5e1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v172, v177, v121);
							v189 = fla((cx.fp as u64).wrapping_add(12288), 56);
							cpyb((cx.fp as u64).wrapping_add(5632), (cx.fp as u64).wrapping_add(12288), &v172, 56);
							break 'b23;
						}
					}
					cpyb((cx.fp as u64).wrapping_add(3840), (cx.fp as u64).wrapping_add(5632), &v172, 56);
					v193 = and_r(v172, v131);
					v194 = bic_r(v172, v131);
					v195 = fla((cx.fp as u64).wrapping_add(3890), 56);
					v196 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3890)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					v197 = and_r(v196, splat(1));
					v198 = fla((cx.fp as u64).wrapping_add(3888), 56);
					v199 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(3888)) as *const u8, iota(0), 56), R([vdupq_n_u32(0); 1]));
					{ let i = words1(iota(0)); stj_u8(v172, and_r(cne_r(bsl_r(v194, and_r(v199, splat(1)), v197), R([vdupq_n_u32(0); 1])), splat(1)), |j| (((cx.fp as u64).wrapping_add(1304)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u8(v172, and_r(orr_r(v130, v136), splat(1)), |j| (((cx.fp as u64).wrapping_add(1305)).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v206 = fla((cx.fp as u64).wrapping_add(1280), 32);
					cpy(at((cx.fp as u64).wrapping_add(1280), iota(0), 32), l64(bsl_w(v194, v175, add64(v175, splat64(24u64 as u64)))), &v172, 24);
					v210 = fla((cx.fp as u64).wrapping_add(7680), 32);
					cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(1280), &v172, 32);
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

