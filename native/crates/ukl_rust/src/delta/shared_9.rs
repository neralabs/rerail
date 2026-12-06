//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_cell`, called.
pub(super) unsafe fn i2c4585d7588e83e1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: R<2>, a4: R<2>, a5: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v40: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: bool;
	let mut v44: u32;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v91: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<4>;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v111: R<2>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v117: R<2>;
	let mut v118: R<4>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: i64;
	let mut v138: R<4>;
	let mut v139: R<2>;
	let mut v142: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: i64;
	let mut v184: bool;
	let mut v187: R<2>;
	let mut v188: R<4>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v196: R<4>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v207: R<4>;
	let mut v212: R<2>;
	let mut v214: R<4>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v230: R<4>;
	let mut v261: u64;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<4>;
	let mut v236: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v248: R<4>;
	let mut v255: R<2>;
	let mut v257: R<4>;
	let mut v258: R<2>;
	let mut v244: R<2>;
	let mut v246: R<4>;
	'b3: {
		v2 = k;
		if ((a5 == 0u32)) {
			v40 = a2;
			break 'b3;
		} else {
			'b6: {
				v34 = ceq_r(a3, splat(6u32 as u32));
				v35 = and_r(v2, v34);
				v36 = add64(a1, splat64(16u64 as u64));
				v37 = lda_u64(v36, v35);
				v38 = (a5 == 1u32);
				if v38 {
					v44 = 320u32;
					break 'b6;
				} else {
					v44 = 324u32;
					break 'b6;
				}
			}
			v47 = lda_u32_o(add64(v37, splat64(((v44 as u64)) as u64)), v35);
			v48 = cat_w(v47, R([vdupq_n_u32(0); 2]));
			v49 = bic_r(v2, v35);
			v50 = any(&v49);
			if v50 {
				'b11: {
					v52 = cle_r(a3, splat(1u32 as u32));
					v53 = (a5 == 2u32);
					v55 = and_r(v52, splat(if v53 { u32::MAX } else { 0 }));
					v56 = and_r(v49, v55);
					v57 = any(&v56);
					if v57 {
						v60 = i04dc46ec79cb4058(cx, fp.wrapping_add(3584), v56, a1, a4);
						v63 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), and_r(v60, splat(65535u32 as u32))));
						v66 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v56, v63), 1);
						v68 = bsl_w(v56, cat_w(v66, R([vdupq_n_u32(0); 2])), v48);
						v69 = orr_r(v35, v56);
						(v72, v73) = (v69, v68);
						break 'b11;
					} else {
						(v72, v73) = (v35, v48);
						break 'b11;
					}
				}
				v74 = bic_r(v49, v72);
				v75 = any(&v74);
				if v75 {
					'b16: {
						v77 = ceq_r(a3, splat(0u32 as u32));
						v78 = (a5 == 3u32);
						v80 = and_r(v77, splat(if v78 { u32::MAX } else { 0 }));
						v81 = and_r(v74, v80);
						v82 = any(&v81);
						if v82 {
							v85 = add64(a1, splat64(8u64 as u64));
							v86 = lda_u64(v85, v81);
							v87 = add64(a1, splat64(32u64 as u64));
							v88 = lda_u64(v85, v81);
							v89 = i628756fb12323c52(cx, fp.wrapping_add(2560), v81, v86, v87, v88, a4);
							v91 = bsl_w(v81, cat_w(v89, R([vdupq_n_u32(0); 2])), v73);
							v92 = orr_r(v72, v81);
							(v95, v96) = (v92, v91);
							break 'b16;
						} else {
							(v95, v96) = (v72, v73);
							break 'b16;
						}
					}
					v97 = bic_r(v74, v95);
					v98 = any(&v97);
					if v98 {
						'b21: {
							v102 = and_r(v77, splat(if ((a5 == 4u32)) { u32::MAX } else { 0 }));
							v103 = and_r(v97, v102);
							v104 = any(&v103);
							if v104 {
								v107 = add64(a1, splat64(8u64 as u64));
								v108 = lda_u64(v107, v103);
								v109 = add64(a1, splat64(32u64 as u64));
								v110 = lda_u64(v107, v103);
								v111 = ia43b12ea1f06ca0e(cx, fp.wrapping_add(2560), v103, v108, v109, v110, a4);
								v113 = bsl_w(v103, cat_w(v111, R([vdupq_n_u32(0); 2])), v96);
								v114 = orr_r(v95, v103);
								(v117, v118) = (v114, v113);
								break 'b21;
							} else {
								(v117, v118) = (v95, v96);
								break 'b21;
							}
						}
						v119 = bic_r(v97, v117);
						v120 = any(&v119);
						if v120 {
							'b26: {
								v122 = ceq_r(a3, splat(2u32 as u32));
								v123 = ceq_r(a3, splat(3u32 as u32));
								v126 = and_r(orr_r(v122, v123), splat(if v38 { u32::MAX } else { 0 }));
								v127 = and_r(v119, v126);
								v128 = any(&v127);
								if v128 {
									v131 = i31242939625b00fe(cx, fp.wrapping_add(2560), v127, a1, a4);
									v133 = ceq_r(v131, splat(4294967295u32 as u32));
									v134 = bic_r(v127, v133);
									v135 = ((-1i64 as i32) as i64);
									v138 = bsl_w(v127, bsl_w(v134, cat_w(v131, R([vdupq_n_u32(0); 2])), splat64(v135 as u64)), v118);
									v139 = orr_r(v117, v127);
									(v142, v143) = (v139, v138);
									break 'b26;
								} else {
									(v142, v143) = (v117, v118);
									break 'b26;
								}
							}
							v144 = bic_r(v119, v142);
							v145 = any(&v144);
							if v145 {
								'b31: {
									v148 = and_r(v122, splat(if v53 { u32::MAX } else { 0 }));
									v149 = and_r(v144, v148);
									v150 = any(&v149);
									if v150 {
										v153 = i04dc46ec79cb4058(cx, fp.wrapping_add(3584), v149, a1, a4);
										v159 = add_r(splat(576u32 as u32), mul_r(splat(4u32 as u32), add_r(splat(111u32 as u32), R(core::array::from_fn(|r| vshlq_u32(and_r(v153, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))))));
										v162 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v149, v159), 1);
										v164 = bsl_w(v149, cat_w(v162, R([vdupq_n_u32(0); 2])), v143);
										v165 = orr_r(v142, v149);
										(v168, v169) = (v165, v164);
										break 'b31;
									} else {
										(v168, v169) = (v142, v143);
										break 'b31;
									}
								}
								v170 = bic_r(v144, v168);
								v171 = any(&v170);
								if v171 {
									'b38: {
										v174 = and_r(v123, splat(if v78 { u32::MAX } else { 0 }));
										v175 = and_r(v170, v174);
										v176 = any(&v175);
										if v176 {
											'b39: {
												v179 = i31242939625b00fe(cx, fp.wrapping_add(2560), v175, a1, a4);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = bic_r(v175, v181);
												v183 = ((-1i64 as i32) as i64);
												v184 = any(&v182);
												if v184 {
													v192 = idaab102ebc9b4273(cx, fp.wrapping_add(2560), v182, a1, v179, a4);
													v193 = bsl_w(v182, v192, splat64(v183 as u64));
													v196 = v193;
													break 'b39;
												} else {
													v196 = splat64(v183 as u64);
													break 'b39;
												}
											}
											v197 = bsl_w(v175, v196, v169);
											v198 = orr_r(v168, v175);
											(v187, v188) = (v198, v197);
											break 'b38;
										} else {
											(v187, v188) = (v168, v169);
											break 'b38;
										}
									}
									v189 = bic_r(v170, v187);
									v190 = any(&v189);
									if v190 {
										'b44: {
											v202 = and_r(ceq_r(a3, splat(4u32 as u32)), splat(if v53 { u32::MAX } else { 0 }));
											v203 = and_r(v189, v202);
											v204 = any(&v203);
											if v204 {
												v207 = lda_u64(v36, v203);
												v212 = lda_u32_o(add64(v207, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2]))), v203);
												v214 = bsl_w(v203, cat_w(v212, R([vdupq_n_u32(0); 2])), v188);
												v215 = orr_r(v187, v203);
												(v218, v219) = (v215, v214);
												break 'b44;
											} else {
												(v218, v219) = (v187, v188);
												break 'b44;
											}
										}
										v220 = bic_r(v189, v218);
										v221 = any(&v220);
										if v221 {
											'b51: {
												v225 = and_r(ceq_r(a3, splat(5u32 as u32)), splat(if v53 { u32::MAX } else { 0 }));
												v226 = and_r(v220, v225);
												v227 = any(&v226);
												if v227 {
													v230 = fla((fp as u64).wrapping_add(1536), 4);
													v261 = (fp as u64).wrapping_add(1536);
													{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = R(core::array::from_fn(|r| v.0[r])); let hi: R<2> = R(core::array::from_fn(|r| v.0[r + 2])); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v226, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v226, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
													v232 = i8e250dc4e85d62f2(cx, fp.wrapping_add(2560), v226, a1, a4, v261);
													v233 = v232;
													v234 = and_r(v226, v233);
													v235 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
													v236 = bsl_w(v234, v235, v219);
													v237 = orr_r(v218, v234);
													v238 = bic_r(v226, v237);
													v239 = any(&v238);
													if v239 {
														v248 = lda_u64(v36, v238);
														v255 = lda_u32_o(add64(v248, add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v238);
														v257 = bsl_w(v238, cat_w(v255, R([vdupq_n_u32(0); 2])), v236);
														v258 = orr_r(v237, v238);
														(v242, v243) = (v258, v257);
														break 'b51;
													} else {
														(v242, v243) = (v237, v236);
														break 'b51;
													}
												} else {
													(v242, v243) = (v218, v219);
													break 'b51;
												}
											}
											v244 = bic_r(v220, v242);
											v246 = bsl_w(v244, cat_w(a4, R([vdupq_n_u32(0); 2])), v243);
											v40 = v246;
											break 'b3;
										} else {
											v40 = v219;
											break 'b3;
										}
									} else {
										v40 = v188;
										break 'b3;
									}
								} else {
									v40 = v169;
									break 'b3;
								}
							} else {
								v40 = v143;
								break 'b3;
							}
						} else {
							v40 = v118;
							break 'b3;
						}
					} else {
						v40 = v96;
						break 'b3;
					}
				} else {
					v40 = v73;
					break 'b3;
				}
			} else {
				v40 = v48;
				break 'b3;
			}
		}
	}
	return v40;
}

/// `bloom_x`, called.
pub(super) unsafe fn i2c4bd81cbf6acf25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u32;
	let mut v6: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v43: R<2>;
	let mut v48: u32;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v5 = 0u32;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = a0.wrapping_add(24u64);
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16, v17, v18, v19, v20) = (v1, 0u32, splat(v5 as u32), a1, splat(v5 as u32), v6);
			'l3: loop {
				v25 = (((base_on(&v15, (a0.wrapping_add(((64u32.wrapping_add(v16.wrapping_mul(16u32)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
				v26 = bsl_r(v15, splat(v25 as u32), v17);
				v27 = ceq_r(v26, splat(16u32 as u32));
				v28 = v27;
				v29 = and_r(v15, v28);
				v31 = bsl_r(v29, sub_r(v18, splat(1u32 as u32)), v18);
				v34 = bsl_r(v29, ceq_r(v18, splat(0u32 as u32)), v27);
				v35 = and_r(v15, v34);
				v36 = bsl_r(v35, splat(v16 as u32), v19);
				v37 = orr_r(v20, v35);
				v38 = bic_r(v15, v37);
				v39 = any(&v38);
				if v39 {
					v48 = v16.wrapping_add(1u32);
					if v39 {
						v51 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v48 < v51)) {
							(v15, v16, v17, v18, v19, v20) = (v38, v48, v26, v31, v36, v37);
							continue 'l3;
						} else {
							(v41, v42) = (v37, v36);
							break 'b4;
						}
					} else {
						(v41, v42) = (v37, v36);
						break 'b4;
					}
				} else {
					(v41, v42) = (v37, v36);
					break 'b4;
				}
			}
		} else {
			(v41, v42) = (v6, splat(v5 as u32));
			break 'b4;
		}
	}
	v43 = bic_r(v1, v41);
	return bsl_r(v43, splat(4294967295u32 as u32), v42);
}

/// `clif_col_sealed`, called.
#[inline(never)]
pub(super) unsafe fn i2c5b6771a2c94b8a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> u64 {
	let mut v8: R<2>;
	let mut v32: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u64;
	let mut v44: u64;
	let mut v48: u64;
	let mut v55: u64;
	let mut v75: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u32;
	let mut v70: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v81: u32;
	let mut v83: u32;
	let mut v86: u64;
	let mut v90: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v101: u64;
	let mut v107: u64;
	let mut v108: u64;
	let mut v113: u64;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v127: i32;
	let mut v128: u64;
	let mut v163: u64;
	let mut v140: u32;
	let mut v142: u32;
	let mut v144: u32;
	let mut v147: u64;
	let mut v151: u64;
	let mut v154: u64;
	let mut v155: u64;
	let mut v161: u64;
	let mut v171: u32;
	let mut v172: u64;
	let mut v176: u64;
	let mut v166: u64;
	let mut v135: u64;
	let mut v190: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v293: u64;
	let mut v301: u32;
	let mut v302: u64;
	let mut v306: u64;
	let mut v136: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v196: u32;
	let mut v199: u32;
	let mut v201: u32;
	let mut v202: u32;
	let mut v204: u32;
	let mut v206: u64;
	let mut v207: u64;
	let mut v313: u64;
	let mut v375: u64;
	let mut v208: u64;
	let mut v314: u64;
	let mut v316: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v323: u64;
	let mut v327: u64;
	let mut v330: u64;
	let mut v331: u64;
	let mut v337: u64;
	let mut v338: u32;
	let mut v341: u32;
	let mut v343: u32;
	let mut v344: u32;
	let mut v346: u32;
	let mut v347: u64;
	let mut v349: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v356: u64;
	let mut v360: u64;
	let mut v363: u64;
	let mut v364: u64;
	let mut v371: u64;
	let mut v185: u64;
	let mut v379: u32;
	let mut v380: u64;
	let mut v381: u32;
	let mut v384: u32;
	let mut v386: u32;
	let mut v387: u32;
	let mut v389: u32;
	let mut v394: u64;
	let mut v395: u64;
	let mut v396: u64;
	let mut v398: u32;
	let mut v400: u32;
	let mut v402: u32;
	let mut v405: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v413: u64;
	let mut v419: u64;
	let mut v421: u64;
	let mut v423: u32;
	let mut v425: u32;
	let mut v427: u32;
	let mut v430: u64;
	let mut v434: u64;
	let mut v437: u64;
	let mut v438: u64;
	let mut v444: u64;
	let mut v445: u64;
	let mut v446: u64;
	let mut v449: u64;
	let mut v454: u64;
	let mut v217: u64;
	let mut v218: u64;
	let mut v220: u32;
	let mut v222: u32;
	let mut v224: u32;
	let mut v227: u64;
	let mut v231: u64;
	let mut v234: u64;
	let mut v235: u64;
	let mut v244: bool;
	let mut v213: u64;
	let mut v186: u64;
	let mut v461: u64;
	let mut v249: u64;
	let mut v214: bool;
	let mut v463: u32;
	let mut v465: u32;
	let mut v467: u32;
	let mut v470: u64;
	let mut v474: u64;
	let mut v477: u64;
	let mut v478: u64;
	let mut v484: u64;
	let mut v486: u64;
	let mut v258: u64;
	let mut v260: u32;
	let mut v262: u32;
	let mut v264: u32;
	let mut v267: u64;
	let mut v271: u64;
	let mut v274: u64;
	let mut v275: u64;
	let mut v282: u64;
	let mut v253: u64;
	let mut v254: bool;
	'b3: {
		v8 = k;
		v32 = (a2 as u64);
		v35 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v39 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = (v39 as u64);
		v44 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
		v48 = 1u64.wrapping_shl(((((v39 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
		if ((((((v40 >= 64u64)) as i32)) != (0i64 as i32))) {
			v55 = 18446744073709551615u64;
			break 'b3;
		} else {
			v55 = v48;
			break 'b3;
		}
	}
	'b6: {
		if ((((((v35 == 0u32)) as i32)) != (0i64 as i32))) {
			v75 = v44;
			break 'b6;
		} else {
			'b9: {
				v61 = a1.wrapping_add(48u32);
				v64 = (((a0.wrapping_add(((v61 as u64))) as u64)) as *const u32).read_unaligned();
				v66 = (((v64 as i32)) as u32);
				v67 = (18446744073709551608u64 as u32);
				v68 = (v61 & v67);
				v70 = v68.wrapping_add(v66.wrapping_mul(8u32));
				if ((((((v35 == 1u32)) as i32)) != (0i64 as i32))) {
					v77 = v32.wrapping_mul(v40);
					v79 = (v77.wrapping_shr(6u64 as u32) as u32);
					v81 = (((v77 as u32)) & 63u32);
					v83 = v70.wrapping_add(v79.wrapping_shl(3u32 as u32));
					v86 = (((a0.wrapping_add(((v83 as u64))) as u64)) as *const u64).read_unaligned();
					v90 = (((a0.wrapping_add(((v83.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
					v93 = v86.wrapping_shr(((((v81 & 63u32)) as u64)) as u32);
					v94 = v90.wrapping_shl(1u64 as u32);
					v101 = v44.wrapping_add(((((v93 | v94.wrapping_shl(((((63u32.wrapping_sub(v81) & 63u32)) as u64)) as u32))) & v55)));
					v107 = v101;
					break 'b9;
				} else {
					'b21: {
						if ((((((v35 == 3u32)) as i32)) != (0i64 as i32))) {
							'b16: {
								v113 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
								v117 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const u64).read_unaligned();
								v120 = ((((v113 as i64)).wrapping_shr((16i64 as i64) as u32)) as u64);
								v121 = (v113 & 65535u64);
								v122 = v32.wrapping_mul(v120);
								v125 = v122.wrapping_add(v32.wrapping_mul(v121).wrapping_shr(16u64 as u32));
								v127 = (((v40 == 0u64)) as i32);
								v128 = v32.wrapping_mul(v40);
								if ((v127 != (0i64 as i32))) {
									v163 = 0u64;
									break 'b16;
								} else {
									v140 = (v128.wrapping_shr(6u64 as u32) as u32);
									v142 = (((v128 as u32)) & 63u32);
									v144 = v70.wrapping_add(v140.wrapping_shl(3u32 as u32));
									v147 = (((a0.wrapping_add(((v144 as u64))) as u64)) as *const u64).read_unaligned();
									v151 = (((a0.wrapping_add(((v144.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
									v154 = v147.wrapping_shr(((((v142 & 63u32)) as u64)) as u32);
									v155 = v151.wrapping_shl(1u64 as u32);
									v161 = (((v154 | v155.wrapping_shl(((((63u32.wrapping_sub(v142) & 63u32)) as u64)) as u32))) & v55);
									v163 = v161;
									break 'b16;
								}
							}
							v166 = v44.wrapping_add(v125).wrapping_add(v117).wrapping_add(v163);
							v135 = v166;
							break 'b21;
						} else {
							'b32: {
								if ((((((v35 == 2u32)) as i32)) != (0i64 as i32))) {
									'b22: {
										v171 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v172 = (v171 as u64);
										v176 = 1u64.wrapping_shl(((((v171 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
										if ((((((v172 >= 64u64)) as i32)) != (0i64 as i32))) {
											v190 = 18446744073709551615u64;
											break 'b22;
										} else {
											v190 = v176;
											break 'b22;
										}
									}
									v194 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
									v195 = (v194 as u64);
									v196 = a1.wrapping_add(56u32);
									v199 = (((a0.wrapping_add(((v196 as u64))) as u64)) as *const u32).read_unaligned();
									v201 = (((v199 as i32)) as u32);
									v202 = (v196 & v67);
									v204 = v202.wrapping_add(v201.wrapping_mul(8u32));
									(v206, v207) = (v195, 0u64);
									'l27: loop {
										'b37: {
											v208 = v206.wrapping_sub(v207);
											if ((((((v208 > 1u64)) as i32)) != (0i64 as i32))) {
												'b39: {
													v217 = v207.wrapping_add(v208.wrapping_shr(1u64 as u32));
													v218 = v217.wrapping_mul(v172);
													v220 = (v218.wrapping_shr(6u64 as u32) as u32);
													v222 = (((v218 as u32)) & 63u32);
													v224 = v204.wrapping_add(v220.wrapping_shl(3u32 as u32));
													v227 = (((a0.wrapping_add(((v224 as u64))) as u64)) as *const u64).read_unaligned();
													v231 = (((a0.wrapping_add(((v224.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
													v234 = v227.wrapping_shr(((((v222 & 63u32)) as u64)) as u32);
													v235 = v231.wrapping_shl(1u64 as u32);
													v244 = (((((((((v234 | v235.wrapping_shl(((((63u32.wrapping_sub(v222) & 63u32)) as u64)) as u32))) & v190)) <= v32)) as i32)) != (0i64 as i32));
													if v244 {
														v249 = v217;
														break 'b39;
													} else {
														v249 = v207;
														break 'b39;
													}
												}
												'b44: {
													if v244 {
														v253 = v206;
														break 'b44;
													} else {
														v253 = v217;
														break 'b44;
													}
												}
												v254 = any(&v8);
												if v254 {
													(v206, v207) = (v253, v249);
													continue 'l27;
												} else {
													v213 = 0u64;
													break 'b37;
												}
											} else {
												v213 = v207;
												break 'b37;
											}
										}
										v214 = any(&v8);
										if v214 {
											v258 = v213.wrapping_mul(v40);
											v260 = (v258.wrapping_shr(6u64 as u32) as u32);
											v262 = (((v258 as u32)) & 63u32);
											v264 = v70.wrapping_add(v260.wrapping_shl(3u32 as u32));
											v267 = (((a0.wrapping_add(((v264 as u64))) as u64)) as *const u64).read_unaligned();
											v271 = (((a0.wrapping_add(((v264.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v274 = v267.wrapping_shr(((((v262 & 63u32)) as u64)) as u32);
											v275 = v271.wrapping_shl(1u64 as u32);
											v282 = v44.wrapping_add(((((v274 | v275.wrapping_shl(((((63u32.wrapping_sub(v262) & 63u32)) as u64)) as u32))) & v55)));
											v185 = v282;
											break 'b32;
										} else {
											v185 = 0u64;
											break 'b32;
										}
									}
								} else {
									if ((((((v35 == 5u32)) as i32)) != (0i64 as i32))) {
										'b28: {
											v288 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v289 = (v288 as u64);
											v293 = 1u64.wrapping_shl(((((v288 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v289 >= 64u64)) as i32)) != (0i64 as i32))) {
												v313 = 18446744073709551615u64;
												break 'b28;
											} else {
												v313 = v293;
												break 'b28;
											}
										}
										v314 = v32.wrapping_mul(v289);
										v316 = (v314.wrapping_shr(6u64 as u32) as u32);
										v318 = (((v314 as u32)) & 63u32);
										v320 = v70.wrapping_add(v316.wrapping_shl(3u32 as u32));
										v323 = (((a0.wrapping_add(((v320 as u64))) as u64)) as *const u64).read_unaligned();
										v327 = (((a0.wrapping_add(((v320.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v330 = v323.wrapping_shr(((((v318 & 63u32)) as u64)) as u32);
										v331 = v327.wrapping_shl(1u64 as u32);
										v337 = (((v330 | v331.wrapping_shl(((((63u32.wrapping_sub(v318) & 63u32)) as u64)) as u32))) & v313);
										v338 = a1.wrapping_add(56u32);
										v341 = (((a0.wrapping_add(((v338 as u64))) as u64)) as *const u32).read_unaligned();
										v343 = (((v341 as i32)) as u32);
										v344 = (v338 & v67);
										v346 = v344.wrapping_add(v343.wrapping_mul(8u32));
										v347 = v337.wrapping_mul(v40);
										v349 = (v347.wrapping_shr(6u64 as u32) as u32);
										v351 = (((v347 as u32)) & 63u32);
										v353 = v346.wrapping_add(v349.wrapping_shl(3u32 as u32));
										v356 = (((a0.wrapping_add(((v353 as u64))) as u64)) as *const u64).read_unaligned();
										v360 = (((a0.wrapping_add(((v353.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v363 = v356.wrapping_shr(((((v351 & 63u32)) as u64)) as u32);
										v364 = v360.wrapping_shl(1u64 as u32);
										v371 = v44.wrapping_add(((((v363 | v364.wrapping_shl(((((63u32.wrapping_sub(v351) & 63u32)) as u64)) as u32))) & v55)));
										v185 = v371;
										break 'b32;
									} else {
										'b29: {
											v301 = (((a0.wrapping_add(((a1.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
											v302 = (v301 as u64);
											v306 = 1u64.wrapping_shl(((((v301 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v302 >= 64u64)) as i32)) != (0i64 as i32))) {
												v375 = 18446744073709551615u64;
												break 'b29;
											} else {
												v375 = v306;
												break 'b29;
											}
										}
										'b38: {
											v379 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
											v380 = (v379 as u64);
											v381 = a1.wrapping_add(56u32);
											v384 = (((a0.wrapping_add(((v381 as u64))) as u64)) as *const u32).read_unaligned();
											v386 = (((v384 as i32)) as u32);
											v387 = (v381 & v67);
											v389 = v387.wrapping_add(v386.wrapping_mul(8u32));
											v394 = v380.wrapping_mul(v40).wrapping_add(63u64).wrapping_shr(6u64 as u32).wrapping_add(1u64).wrapping_shl(6u64 as u32);
											v395 = v32.wrapping_shr(7u64 as u32);
											v396 = v395.wrapping_mul(v40);
											v398 = (v396.wrapping_shr(6u64 as u32) as u32);
											v400 = (((v396 as u32)) & 63u32);
											v402 = v389.wrapping_add(v398.wrapping_shl(3u32 as u32));
											v405 = (((a0.wrapping_add(((v402 as u64))) as u64)) as *const u64).read_unaligned();
											v409 = (((a0.wrapping_add(((v402.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v412 = v405.wrapping_shr(((((v400 & 63u32)) as u64)) as u32);
											v413 = v409.wrapping_shl(1u64 as u32);
											v419 = (((v412 | v413.wrapping_shl(((((63u32.wrapping_sub(v400) & 63u32)) as u64)) as u32))) & v55);
											v421 = v394.wrapping_add(v395.wrapping_mul(v302));
											v423 = (v421.wrapping_shr(6u64 as u32) as u32);
											v425 = (((v421 as u32)) & 63u32);
											v427 = v389.wrapping_add(v423.wrapping_shl(3u32 as u32));
											v430 = (((a0.wrapping_add(((v427 as u64))) as u64)) as *const u64).read_unaligned();
											v434 = (((a0.wrapping_add(((v427.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
											v437 = v430.wrapping_shr(((((v425 & 63u32)) as u64)) as u32);
											v438 = v434.wrapping_shl(1u64 as u32);
											v444 = (((v437 | v438.wrapping_shl(((((63u32.wrapping_sub(v425) & 63u32)) as u64)) as u32))) & v375);
											v445 = (v444 & 127u64);
											v446 = v444.wrapping_shr(7u64 as u32);
											v449 = v446.wrapping_add((((v32 & 127u64)).wrapping_mul(v445)));
											v454 = 1u64.wrapping_shl(((((((v445 as u32)) & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64);
											if ((((((v445 >= 64u64)) as i32)) != (0i64 as i32))) {
												v461 = 18446744073709551615u64;
												break 'b38;
											} else {
												v461 = v454;
												break 'b38;
											}
										}
										v463 = (v449.wrapping_shr(6u64 as u32) as u32);
										v465 = (((v449 as u32)) & 63u32);
										v467 = v70.wrapping_add(v463.wrapping_shl(3u32 as u32));
										v470 = (((a0.wrapping_add(((v467 as u64))) as u64)) as *const u64).read_unaligned();
										v474 = (((a0.wrapping_add(((v467.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
										v477 = v470.wrapping_shr(((((v465 & 63u32)) as u64)) as u32);
										v478 = v474.wrapping_shl(1u64 as u32);
										v484 = (((v477 | v478.wrapping_shl(((((63u32.wrapping_sub(v465) & 63u32)) as u64)) as u32))) & v461);
										v486 = v44.wrapping_add(v419).wrapping_add(v484);
										v185 = v486;
										break 'b32;
									}
								}
							}
							v186 = if any(&v8) { v185 } else { 0u64 };
							v135 = v186;
							break 'b21;
						}
					}
					v136 = if any(&v8) { v135 } else { 0u64 };
					v107 = v136;
					break 'b9;
				}
			}
			v108 = if any(&v8) { v107 } else { 0u64 };
			v75 = v108;
			break 'b6;
		}
	}
	return v75;
}

/// `clif_rows_get`, called.
pub(super) unsafe fn i2c918170914284a3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u64 {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: u64;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = i3557775d2fe26697(cx, fp.wrapping_add(3072), v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `wv_of_stratum`, called.
pub(super) unsafe fn i2ca3e83af13cc850(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<2>;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `chains_finish_inner`, called.
pub(super) unsafe fn i2cd0a0068be2f63b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v28: R<2>;
	let mut v58: u32;
	let mut v69: bool;
	let mut v87: i64;
	let mut v90: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v94: u64;
	let mut v95: u64;
	let mut v97: u64;
	let mut v100: u32;
	let mut v104: u32;
	let mut v108: u64;
	let mut v111: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u64;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: bool;
	let mut v129: bool;
	let mut v126: u32;
	let mut v127: bool;
	let mut v134: R<2>;
	let mut v139: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v154: u64;
	let mut v156: u64;
	let mut v159: u32;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: u32;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u32;
	let mut v174: u32;
	let mut v175: R<2>;
	let mut v177: u32;
	let mut v180: u32;
	let mut v184: u32;
	let mut v188: u32;
	let mut v212: R<2>;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v204: u32;
	let mut v208: u32;
	let mut v209: bool;
	let mut v215: u64;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v240: u32;
	let mut v243: u64;
	let mut v244: u32;
	let mut v224: bool;
	let mut v225: R<2>;
	let mut v228: u32;
	let mut v256: u32;
	let mut v261: u32;
	let mut v265: u32;
	let mut v266: R<2>;
	let mut v267: u32;
	let mut v268: bool;
	let mut v269: R<2>;
	let mut v270: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v289: u32;
	let mut v290: R<2>;
	let mut v273: u32;
	let mut v292: u32;
	let mut v296: u32;
	let mut v297: bool;
	let mut v281: u32;
	let mut v309: u32;
	let mut v311: R<2>;
	let mut v314: R<2>;
	let mut v337: u32;
	let mut v315: R<2>;
	let mut v316: bool;
	let mut v339: u32;
	let mut v343: u32;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v318: bool;
	let mut v368: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v323: u64;
	let mut v324: u32;
	let mut v379: u32;
	let mut v382: u32;
	let mut v386: u32;
	let mut v390: u32;
	let mut v561: R<2>;
	let mut v563: R<2>;
	let mut v565: R<2>;
	let mut v329: u32;
	let mut v360: u32;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: R<2>;
	let mut v418: bool;
	let mut v602: R<2>;
	let mut v603: R<2>;
	let mut v604: R<2>;
	let mut v605: R<2>;
	let mut v606: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v414: R<2>;
	let mut v415: bool;
	let mut v420: bool;
	let mut v568: R<2>;
	let mut v569: u32;
	let mut v570: R<2>;
	let mut v571: R<4>;
	let mut v572: R<4>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v582: R<2>;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: R<2>;
	let mut v586: R<2>;
	let mut v609: R<2>;
	let mut v610: bool;
	let mut v552: u32;
	let mut v588: u32;
	let mut v591: u32;
	let mut v595: u32;
	let mut v599: u32;
	let mut v1057: R<2>;
	let mut v1058: R<2>;
	let mut v1059: bool;
	let mut v423: R<2>;
	let mut v424: u32;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v638: R<2>;
	let mut v639: u64;
	let mut v641: u32;
	let mut v642: u64;
	let mut v644: u64;
	let mut v646: i64;
	let mut v647: R<4>;
	let mut v649: i32;
	let mut v651: u32;
	let mut v654: i64;
	let mut v655: R<4>;
	let mut v657: u32;
	let mut v658: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v665: R<2>;
	let mut v666: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: R<2>;
	let mut v617: R<2>;
	let mut v618: R<4>;
	let mut v619: R<4>;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v625: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v633: R<2>;
	let mut v671: bool;
	let mut v438: u32;
	let mut v442: u32;
	let mut v634: R<2>;
	let mut v635: bool;
	let mut v673: bool;
	let mut v1070: u64;
	let mut v1072: u32;
	let mut v1076: R<2>;
	let mut v1077: R<2>;
	let mut v1078: bool;
	let mut v450: R<2>;
	let mut v454: R<2>;
	let mut v455: R<2>;
	let mut v1023: u32;
	let mut v457: R<2>;
	let mut v462: u32;
	let mut v676: R<2>;
	let mut v677: u32;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v681: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v473: R<2>;
	let mut v476: R<2>;
	let mut v465: R<2>;
	let mut v469: R<2>;
	let mut v467: R<2>;
	let mut v689: u32;
	let mut v694: u32;
	let mut v698: u32;
	let mut v699: u32;
	let mut v703: u32;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v470: R<2>;
	let mut v711: R<2>;
	let mut v715: R<2>;
	let mut v716: R<2>;
	let mut v484: R<2>;
	let mut v485: R<2>;
	let mut v486: R<2>;
	let mut v488: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v500: R<2>;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v718: R<2>;
	let mut v723: u32;
	let mut v520: u32;
	let mut v524: u32;
	let mut v525: bool;
	let mut v528: R<2>;
	let mut v529: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v734: R<2>;
	let mut v737: R<2>;
	let mut v726: R<2>;
	let mut v730: R<2>;
	let mut v728: R<2>;
	let mut v539: R<2>;
	let mut v536: bool;
	let mut v537: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v544: u32;
	let mut v738: R<2>;
	let mut v739: R<2>;
	let mut v740: R<2>;
	let mut v741: R<2>;
	let mut v742: bool;
	let mut v731: R<2>;
	let mut v540: R<2>;
	let mut v541: bool;
	let mut v542: R<2>;
	let mut v746: u64;
	let mut v747: u32;
	let mut v762: R<2>;
	let mut v763: u32;
	let mut v764: R<2>;
	let mut v750: R<2>;
	let mut v751: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: R<2>;
	let mut v756: R<2>;
	let mut v757: R<2>;
	let mut v758: R<2>;
	let mut v765: bool;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v794: bool;
	let mut v767: R<2>;
	let mut v1015: u32;
	let mut v798: R<2>;
	let mut v801: R<2>;
	let mut v768: R<2>;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v776: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v782: u64;
	let mut v783: u32;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: u32;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v802: R<2>;
	let mut v803: R<2>;
	let mut v804: bool;
	let mut v829: R<2>;
	let mut v831: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v814: u32;
	let mut v821: R<2>;
	let mut v841: R<2>;
	let mut v842: R<2>;
	let mut v843: R<2>;
	let mut v844: bool;
	let mut v847: R<2>;
	let mut v848: R<2>;
	let mut v849: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v818: R<2>;
	let mut v822: R<2>;
	let mut v823: bool;
	let mut v855: R<2>;
	let mut v857: R<2>;
	let mut v863: R<2>;
	let mut v852: bool;
	let mut v825: u32;
	let mut v864: bool;
	let mut v969: R<2>;
	let mut v970: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v934: R<2>;
	let mut v935: R<2>;
	let mut v936: R<2>;
	let mut v937: u32;
	let mut v971: R<2>;
	let mut v875: u32;
	let mut v876: u32;
	let mut v877: bool;
	let mut v880: R<2>;
	let mut v881: R<2>;
	let mut v940: R<2>;
	let mut v941: R<2>;
	let mut v944: R<2>;
	let mut v945: R<2>;
	let mut v948: R<2>;
	let mut v949: R<2>;
	let mut v952: R<2>;
	let mut v953: R<2>;
	let mut v956: R<2>;
	let mut v957: R<2>;
	let mut v959: R<2>;
	let mut v962: R<2>;
	let mut v964: R<2>;
	let mut v965: R<2>;
	let mut v966: R<2>;
	let mut v967: bool;
	let mut v1007: R<2>;
	let mut v1009: R<4>;
	let mut v1010: R<2>;
	let mut v891: R<2>;
	let mut v888: bool;
	let mut v889: R<2>;
	let mut v882: R<2>;
	let mut v883: R<2>;
	let mut v884: R<2>;
	let mut v885: bool;
	let mut v979: R<2>;
	let mut v980: u32;
	let mut v981: u32;
	let mut v982: bool;
	let mut v983: R<2>;
	let mut v986: R<2>;
	let mut v892: R<2>;
	let mut v893: bool;
	let mut v894: R<2>;
	let mut v897: R<2>;
	let mut v899: R<2>;
	let mut v905: R<2>;
	let mut v987: R<2>;
	let mut v988: R<2>;
	let mut v990: R<2>;
	let mut v995: R<2>;
	let mut v996: R<2>;
	let mut v997: bool;
	let mut v906: bool;
	let mut v999: u32;
	let mut v908: R<2>;
	let mut v909: R<2>;
	let mut v910: bool;
	let mut v914: R<2>;
	let mut v916: R<2>;
	let mut v922: R<2>;
	let mut v923: bool;
	let mut v926: R<2>;
	let mut v928: R<2>;
	v28 = k;
	v58 = 0u32;
	v69 = false;
	v87 = 0i64;
	v90 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v92 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v93 = (((a3 as u64)) as *const u32).read_unaligned();
	v94 = (fp as u64).wrapping_add(7936);
	v95 = (fp as u64).wrapping_add(13568);
	ie93a7da91bb09a58(cx, fp.wrapping_add(45568), v28, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v97 = (fp as u64).wrapping_add(62464);
	core::ptr::copy((v97 as u64) as *const u8, (v95 as u64) as *mut u8, 176);
	core::ptr::copy((v95 as u64) as *const u8, (v94 as u64) as *mut u8, 176);
	v100 = i8cf16ad617cd3884(cx, fp.wrapping_add(45568), v28, a5, a3, a27);
	if ((v100 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v104 = i17089158143bacd6(cx, fp.wrapping_add(45568), v28, a5, a3, v100);
			v108 = a1.wrapping_add((((v100.wrapping_mul(v90) as u64)).wrapping_mul(4u64)));
			v111 = a2.wrapping_add(((v100.wrapping_mul(v92) as u64)));
			v117 = ((v100.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v118 = a4.wrapping_add(v117);
			v119 = a5.wrapping_add(v117);
			v120 = v119.wrapping_add(360u64);
			v121 = (((v120 as u64)) as *const u32).read_unaligned();
			v122 = (v121 != 0u32);
			if v122 {
				v129 = v122;
				break 'b5;
			} else {
				v126 = (((v119.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v127 = (v126 != 0u32);
				v129 = v127;
				break 'b5;
			}
		}
		if v129 {
			return ;
		} else {
			v134 = add_r(splat(a27.wrapping_sub(v104).wrapping_mul(8u32) as u32), a28);
			v139 = (((v118.wrapping_add((((0u32.wrapping_add(v93) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v141 = cge_r(v134, splat(v139 as u32));
			v142 = and_r(v28, v141);
			v143 = bic_r(v28, v142);
			v144 = any(&v143);
			if v144 {
				v147 = cne_r(v134, splat(0u32 as u32));
				v148 = and_r(v143, v147);
				v149 = orr_r(v142, v148);
				v150 = bic_r(v143, v149);
				v151 = any(&v150);
				if v151 {
					'b16: {
						v154 = (fp as u64).wrapping_add(26624);
						ib35a4bc0b87e3f67(cx, fp.wrapping_add(45568), v150, v94, v111);
						v156 = (fp as u64).wrapping_add(59904);
						core::ptr::copy((v156 as u64) as *const u8, (v154 as u64) as *mut u8, 208);
						v159 = (((v154.wrapping_add(176u64) as u64)) as *const u32).read_unaligned();
						v161 = (((v108.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v162 = ifa2d98e645295ed8(cx, fp.wrapping_add(45568), v150, v94, v161);
						v163 = ieac4c9bba2be132c(cx, fp.wrapping_add(45568), v150, v94, v111);
						v165 = (((v162.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
						v167 = (((v162.wrapping_add(480u64) as u64)) as *const u32).read_unaligned();
						v169 = (((v162.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
						v170 = v162.wrapping_add(504u64);
						v171 = (((v170 as u64)) as *const u32).read_unaligned();
						if v151 {
							if ((0u32 < v163)) {
								(v174, v175) = (0u32, splat(v58 as u32));
								'l17: loop {
									'b27: {
										v177 = 1200u32.wrapping_add(16u32.wrapping_mul(v174));
										v180 = (((v162.wrapping_add(((v177 as u64))) as u64)) as *const u32).read_unaligned();
										v184 = (((v162.wrapping_add(((v177.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v188 = (((v162.wrapping_add(((v177.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v188 == 0u32)) {
											if ((v184 > 0u32)) {
												v204 = (((v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v180)) as u64))) as u64)) as *const u32).read_unaligned();
												v208 = (((v162.wrapping_add(((v204.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v209 = (v208 != 0u32);
												if v209 {
													v224 = ie48f92d82f3e3ca6(cx, fp.wrapping_add(45568), v150, v162, v204);
													v225 = bsl_r(v150, splat(if v224 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
													v212 = v225;
													break 'b27;
												} else {
													v212 = splat(if v209 { u32::MAX } else { 0 });
													break 'b27;
												}
											} else {
												v212 = splat(if false { u32::MAX } else { 0 });
												break 'b27;
											}
										} else {
											v212 = splat(if false { u32::MAX } else { 0 });
											break 'b27;
										}
									}
									v215 = v162.wrapping_add(((v177.wrapping_add(8u32) as u64)));
									v216 = v212;
									v217 = and_r(v150, v216);
									v218 = bic_r(v150, v216);
									v220 = bsl_r(v218, splat(0u32 as u32), bsl_r(v217, splat(1u32 as u32), v175));
									v221 = (words2(v220)[first(&v150) & 7] as u32);
									(((v215 as u64)) as *mut u32).write_unaligned(v221);
									if v151 {
										v228 = v174.wrapping_add(1u32);
										if v151 {
											if ((v228 < v163)) {
												(v174, v175) = (v228, v220);
												continue 'l17;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					'b24: {
						if v151 {
							if ((0u32 < v163)) {
								(v236, v237, v238) = (0u32, splat(v58 as u32), splat(if v69 { u32::MAX } else { 0 }));
								'l28: loop {
									'b44: {
										v240 = 1200u32.wrapping_add(16u32.wrapping_mul(v236));
										v243 = v162.wrapping_add(((v240.wrapping_add(8u32) as u64)));
										v244 = (((v243 as u64)) as *const u32).read_unaligned();
										if ((((v244 & 1u32)) != 0u32)) {
											v256 = (((v162.wrapping_add(((v240 as u64))) as u64)) as *const u32).read_unaligned();
											v261 = (((v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v256)) as u64))) as u64)) as *const u32).read_unaligned();
											v265 = (((v162.wrapping_add(((v261.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
											v266 = bsl_r(v150, splat(v265 as u32), v237);
											v267 = v265;
											v268 = iea37613909a7004a(cx, fp.wrapping_add(47616), v150, v162, v163, v169, v267, v267);
											v269 = bsl_r(v150, splat(if v268 { u32::MAX } else { 0 }), v238);
											v270 = v268;
											if v270 {
												v273 = (((v243 as u64)) as *const u32).read_unaligned();
												(((v243 as u64)) as *mut u32).write_unaligned(((v273 | 2u32)));
												(v278, v279) = (v266, v269);
												break 'b44;
											} else {
												(v278, v279) = (v266, v269);
												break 'b44;
											}
										} else {
											(v278, v279) = (v237, v238);
											break 'b44;
										}
									}
									if v151 {
										v281 = v236.wrapping_add(1u32);
										if v151 {
											if ((v281 < v163)) {
												(v236, v237, v238) = (v281, v278, v279);
												continue 'l28;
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
					'b39: {
						if v151 {
							if ((0u32 < v163)) {
								(v289, v290) = (0u32, splat(if v69 { u32::MAX } else { 0 }));
								'l45: loop {
									'b59: {
										v292 = 1200u32.wrapping_add(16u32.wrapping_mul(v289));
										v296 = (((v162.wrapping_add(((v292.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v297 = (v296 == 0u32);
										if v297 {
											v309 = (((v162.wrapping_add(((v292.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
											v311 = bsl_r(v150, splat(if ((v309 > 0u32)) { u32::MAX } else { 0 }), splat(if v297 { u32::MAX } else { 0 }));
											v314 = v311;
											break 'b59;
										} else {
											v314 = splat(if v297 { u32::MAX } else { 0 });
											break 'b59;
										}
									}
									'b74: {
										v315 = bsl_r(v150, v314, v290);
										v316 = (words2(v315)[first(&v150) & 7] != 0);
										if v316 {
											v318 = i6bc2e9fa12a6623e(cx, fp.wrapping_add(45568), v150, v162, v163, v169, v289);
											if v318 {
												v323 = v162.wrapping_add(((v292.wrapping_add(8u32) as u64)));
												v324 = (((v323 as u64)) as *const u32).read_unaligned();
												(((v323 as u64)) as *mut u32).write_unaligned(((v324 | 8u32)));
												break 'b74;
											} else {
												break 'b74;
											}
										} else {
											break 'b74;
										}
									}
									if v151 {
										v329 = v289.wrapping_add(1u32);
										if v151 {
											if ((v329 < v163)) {
												(v289, v290) = (v329, v315);
												continue 'l45;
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
							} else {
								break 'b39;
							}
						} else {
							break 'b39;
						}
					}
					'b56: {
						if v151 {
							if ((0u32 < v163)) {
								v337 = 0u32;
								'l60: loop {
									'b75: {
										v339 = 1200u32.wrapping_add(16u32.wrapping_mul(v337));
										v343 = (((v162.wrapping_add(((v339.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
										if ((((v343 & 8u32)) != 0u32)) {
											(((v162.wrapping_add(((v339.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
											break 'b75;
										} else {
											break 'b75;
										}
									}
									if v151 {
										v360 = v337.wrapping_add(1u32);
										if v151 {
											if ((v360 < v163)) {
												v337 = v360;
												continue 'l60;
											} else {
												break 'b56;
											}
										} else {
											break 'b56;
										}
									} else {
										break 'b56;
									}
								}
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					'b71: {
						if v151 {
							if ((0u32 < v163)) {
								(v368, v369, v370, v371, v372, v373, v374, v375, v376, v377) = (v150, 0u32, splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l76: loop {
									'b91: {
										v379 = 1200u32.wrapping_add(16u32.wrapping_mul(v369));
										v382 = (((base_on(&v368, (v162.wrapping_add(((v379 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v386 = (((base_on(&v368, (v162.wrapping_add(((v379.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										v390 = (((base_on(&v368, (v162.wrapping_add(((v379.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v390 != 0u32)) {
											(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
											break 'b91;
										} else {
											v418 = any(&v368);
											if v418 {
												v420 = i9f03993586f74433(cx, fp.wrapping_add(45568), v368, v162, v163, v169, v369);
												if v418 {
													if ((0u32 < v386)) {
														(v423, v424, v425, v426, v427, v428, v429, v430, v431, v432) = (v368, 0u32, v370, v371, v372, v373, v374, v375, v376, v377);
														'l118: loop {
															'b131: {
																v438 = (((base_on(&v423, (v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v382.wrapping_add(v424))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																v442 = (((base_on(&v423, (v162.wrapping_add(((v438.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((v442 == 0u32)) {
																	v450 = bsl_r(v423, splat(0u32 as u32), v425);
																	(v454, v455) = (v450, v426);
																	break 'b131;
																} else {
																	if ((v442 == 2u32)) {
																		v457 = bsl_r(v423, splat(3u32 as u32), v425);
																		(v454, v455) = (v457, v426);
																		break 'b131;
																	} else {
																		'b146: {
																			v462 = (((base_on(&v423, (v162.wrapping_add(((v438.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																			if ((v462 == 4294967295u32)) {
																				v465 = bsl_r(v423, splat(1u32 as u32), v426);
																				v469 = v465;
																				break 'b146;
																			} else {
																				v467 = bsl_r(v423, splat(2u32 as u32), v426);
																				v469 = v467;
																				break 'b146;
																			}
																		}
																		v470 = bsl_r(v423, v469, v425);
																		(v454, v455) = (v470, v469);
																		break 'b131;
																	}
																}
															}
															'b145: {
																if v420 {
																	v473 = bsl_r(v423, ceq_r(v454, splat(3u32 as u32)), splat(if v420 { u32::MAX } else { 0 }));
																	v476 = v473;
																	break 'b145;
																} else {
																	v476 = splat(if v420 { u32::MAX } else { 0 });
																	break 'b145;
																}
															}
															'b156: {
																v477 = v476;
																v478 = and_r(v423, v477);
																v479 = bic_r(v423, v478);
																v480 = bic_r(v479, v149);
																v481 = any(&v480);
																if v481 {
																	'b163: {
																		v484 = ceq_r(v454, splat(0u32 as u32));
																		v485 = and_r(v480, v484);
																		v486 = bic_r(v480, v484);
																		v488 = bsl_r(v485, add_r(v427, splat(1u32 as u32)), v427);
																		v490 = ceq_r(v454, splat(1u32 as u32));
																		v491 = and_r(v486, v490);
																		v492 = bic_r(v486, v490);
																		v494 = bsl_r(v491, add_r(v428, splat(1u32 as u32)), v428);
																		v495 = ceq_r(v454, splat(2u32 as u32));
																		v496 = v495;
																		v497 = and_r(v492, v496);
																		v498 = bic_r(v492, v496);
																		v500 = bsl_r(v497, add_r(v429, splat(1u32 as u32)), v429);
																		v502 = bsl_r(v498, add_r(v430, splat(1u32 as u32)), v430);
																		v503 = and_r(v480, v496);
																		v504 = any(&v503);
																		if v504 {
																			'b168: {
																				v520 = (((v162.wrapping_add(((v438.wrapping_add(48u32).wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v524 = (((v162.wrapping_add(((v438.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																				v525 = (v520 == v524);
																				if v525 {
																					v539 = splat(if v525 { u32::MAX } else { 0 });
																					break 'b168;
																				} else {
																					v536 = iea37613909a7004a(cx, fp.wrapping_add(47616), v503, v162, v163, v169, v520, v524);
																					v537 = bsl_r(v503, splat(if v536 { u32::MAX } else { 0 }), splat(if v525 { u32::MAX } else { 0 }));
																					v539 = v537;
																					break 'b168;
																				}
																			}
																			v540 = bsl_r(v503, v539, v431);
																			v541 = (words2(v540)[first(&v503) & 7] != 0);
																			v542 = bsl_r(v503, splat(if v541 { u32::MAX } else { 0 }), v495);
																			(v528, v529) = (v542, v540);
																			break 'b163;
																		} else {
																			(v528, v529) = (v495, v431);
																			break 'b163;
																		}
																	}
																	v530 = v528;
																	v531 = and_r(v480, v530);
																	v533 = bsl_r(v531, add_r(v432, splat(1u32 as u32)), v432);
																	(v507, v508, v509, v510, v511, v512) = (v488, v494, v500, v502, v529, v533);
																	break 'b156;
																} else {
																	(v507, v508, v509, v510, v511, v512) = (v427, v428, v429, v430, v431, v432);
																	break 'b156;
																}
															}
															v513 = bic_r(v423, v149);
															v514 = any(&v513);
															if v514 {
																v544 = v424.wrapping_add(1u32);
																if v514 {
																	if ((v544 < v386)) {
																		(v423, v424, v425, v426, v427, v428, v429, v430, v431, v432) = (v513, v544, v454, v455, v507, v508, v509, v510, v511, v512);
																		continue 'l118;
																	} else {
																		(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																		break 'b91;
																	}
																} else {
																	(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																	break 'b91;
																}
															} else {
																(v406, v407, v408, v409, v410, v411, v412, v413) = (v454, v455, v507, v508, v509, v510, v511, v512);
																break 'b91;
															}
														}
													} else {
														(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
														break 'b91;
													}
												} else {
													(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
													break 'b91;
												}
											} else {
												(v406, v407, v408, v409, v410, v411, v412, v413) = (v370, v371, v372, v373, v374, v375, v376, v377);
												break 'b91;
											}
										}
									}
									v414 = bic_r(v368, v149);
									v415 = any(&v414);
									if v415 {
										v552 = v369.wrapping_add(1u32);
										if v415 {
											if ((v552 < v163)) {
												(v368, v369, v370, v371, v372, v373, v374, v375, v376, v377) = (v414, v552, v406, v407, v408, v409, v410, v411, v412, v413);
												continue 'l76;
											} else {
												(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
												break 'b71;
											}
										} else {
											(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
											break 'b71;
										}
									} else {
										(v393, v394, v395, v396, v397) = (v408, v409, v410, v413, v411);
										break 'b71;
									}
								}
							} else {
								(v393, v394, v395, v396, v397) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
								break 'b71;
							}
						} else {
							(v393, v394, v395, v396, v397) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
							break 'b71;
						}
					}
					v398 = bic_r(v150, v149);
					v399 = any(&v398);
					if v399 {
						'b96: {
							v561 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v393));
							v563 = add_r(v561, mul_r(splat(4u32 as u32), v394));
							v565 = add_r(v563, mul_r(splat(4u32 as u32), v395));
							if v399 {
								if ((0u32 < v163)) {
									(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v398, 0u32, splat(0u32 as u32), splat64(v87 as u64), splat64(v87 as u64), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(v58 as u32), splat(v58 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(if v69 { u32::MAX } else { 0 }), splat(0u32 as u32), v396, splat(0u32 as u32), splat(0u32 as u32));
									'l105: loop {
										'b119: {
											v588 = 1200u32.wrapping_add(16u32.wrapping_mul(v569));
											v591 = (((base_on(&v568, (v162.wrapping_add(((v588 as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v595 = (((base_on(&v568, (v162.wrapping_add(((v588.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v599 = (((base_on(&v568, (v162.wrapping_add(((v588.wrapping_add(12u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											if ((v599 != 0u32)) {
												v638 = bsl_r(v568, add_r(v570, splat(1u32 as u32)), v570);
												v639 = (fp as u64).wrapping_add(45568);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v641 = i6c68376051571c23(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												v642 = (fp as u64).wrapping_add(51968);
												i5d1d9a9440688cd9(cx, fp.wrapping_add(55296), v568, v639, v641);
												v644 = (fp as u64).wrapping_add(64000);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v646 = iada90c5efabf67d7(cx, fp.wrapping_add(55296), v568, v642, v569, 0u32);
												v647 = bsl_w(v568, splat64(v646 as u64), v571);
												v649 = (words2((lo::<2, 4>(v647)))[first(&v568) & 7] as i32);
												if any(&v568) { core::ptr::copy((v94 as u64) as *const u8, (v639 as u64) as *mut u8, 176); }
												v651 = i6c68376051571c23(cx, fp.wrapping_add(55296), v568, v639, v159, v569);
												i5d1d9a9440688cd9(cx, fp.wrapping_add(55296), v568, v639, v651);
												if any(&v568) { core::ptr::copy((v644 as u64) as *const u8, (v642 as u64) as *mut u8, 80); }
												v654 = iada90c5efabf67d7(cx, fp.wrapping_add(55296), v568, v642, v569, 1u32);
												v655 = bsl_w(v568, splat64(v654 as u64), v572);
												v657 = (words2((lo::<2, 4>(v655)))[first(&v568) & 7] as u32);
												v658 = ceq_r(v573, splat(0u32 as u32));
												v660 = orr_r(v658, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(splat(v649 as u32).0[r]), vreinterpretq_s32_u32(v574.0[r])))));
												v661 = ceq_r(splat(v649 as u32), v574);
												v665 = orr_r(v660, and_r(v661, clt_r(splat(v657 as u32), v575)));
												v666 = and_r(v568, v665);
												v667 = bsl_r(v666, splat(v649 as u32), v574);
												v668 = bsl_r(v666, splat(v657 as u32), v575);
												v669 = bsl_r(v666, splat(v599 as u32), v573);
												(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v638, v647, v655, v669, v667, v668, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
												break 'b119;
											} else {
												v671 = any(&v568);
												if v671 {
													v673 = i9f03993586f74433(cx, fp.wrapping_add(45568), v568, v162, v163, v169, v569);
													if v671 {
														if ((0u32 < v595)) {
															(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v568, 0u32, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
															'l144: loop {
																'b151: {
																	v689 = v591.wrapping_add(v677);
																	v694 = (((base_on(&v676, (v162.wrapping_add(((v169.wrapping_add(4u32.wrapping_mul(v689)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v698 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(24u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	v699 = v694.wrapping_add(48u32);
																	v703 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(20u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																	if ((v703 == 0u32)) {
																		v711 = bsl_r(v676, splat(0u32 as u32), v678);
																		(v715, v716) = (v711, v679);
																		break 'b151;
																	} else {
																		if ((v703 == 2u32)) {
																			v718 = bsl_r(v676, splat(3u32 as u32), v678);
																			(v715, v716) = (v718, v679);
																			break 'b151;
																		} else {
																			'b167: {
																				v723 = (((base_on(&v676, (v162.wrapping_add(((v694.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				if ((v723 == 4294967295u32)) {
																					v726 = bsl_r(v676, splat(1u32 as u32), v679);
																					v730 = v726;
																					break 'b167;
																				} else {
																					v728 = bsl_r(v676, splat(2u32 as u32), v679);
																					v730 = v728;
																					break 'b167;
																				}
																			}
																			v731 = bsl_r(v676, v730, v678);
																			(v715, v716) = (v731, v730);
																			break 'b151;
																		}
																	}
																}
																'b166: {
																	if v673 {
																		v734 = bsl_r(v676, ceq_r(v715, splat(3u32 as u32)), splat(if v673 { u32::MAX } else { 0 }));
																		v737 = v734;
																		break 'b166;
																	} else {
																		v737 = splat(if v673 { u32::MAX } else { 0 });
																		break 'b166;
																	}
																}
																'b176: {
																	v738 = v737;
																	v739 = and_r(v676, v738);
																	v740 = bic_r(v676, v739);
																	v741 = bic_r(v740, v149);
																	v742 = any(&v741);
																	if v742 {
																		v746 = v162.wrapping_add(((v694.wrapping_add(8u32) as u64)));
																		v747 = (((v746 as u64)) as *const u32).read_unaligned();
																		(v762, v763, v764) = (v741, 0u32, splat(4294967295u32 as u32));
																		'l175: loop {
																			'b183: {
																				v765 = any(&v762);
																				if v765 {
																					'b186: {
																						v794 = (v763 < 8u32);
																						if v794 {
																							v798 = bsl_r(v762, ceq_r(v764, splat(4294967295u32 as u32)), splat(if v794 { u32::MAX } else { 0 }));
																							v801 = v798;
																							break 'b186;
																						} else {
																							v801 = splat(if v794 { u32::MAX } else { 0 });
																							break 'b186;
																						}
																					}
																					v802 = v801;
																					v803 = and_r(v762, v802);
																					v804 = any(&v803);
																					if v804 {
																						'b200: {
																							if ((v747 != 0u32)) {
																								v814 = (((v162.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v763))) as u64))) as u64)) as *const u32).read_unaligned();
																								if ((v814 == v747)) {
																									v818 = bsl_r(v803, splat(v763 as u32), v764);
																									v821 = v818;
																									break 'b200;
																								} else {
																									v821 = v764;
																									break 'b200;
																								}
																							} else {
																								v821 = v764;
																								break 'b200;
																							}
																						}
																						v822 = bic_r(v803, v149);
																						v823 = any(&v822);
																						if v823 {
																							v825 = v763.wrapping_add(1u32);
																							(v762, v763, v764) = (v822, v825, v821);
																							continue 'l175;
																						} else {
																							v767 = v821;
																							break 'b183;
																						}
																					} else {
																						v767 = v764;
																						break 'b183;
																					}
																				} else {
																					v767 = v764;
																					break 'b183;
																				}
																			}
																			'b193: {
																				v768 = bic_r(v741, v149);
																				if any(&v768) { (((v162.wrapping_add(((v694.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words2(v767)[last(&v768)] as u32)); }
																				v773 = ceq_r(v767, splat(4294967295u32 as u32));
																				v774 = ceq_r(v715, splat(0u32 as u32));
																				v776 = and_r(v773, v774);
																				v777 = and_r(v768, v776);
																				v779 = bsl_r(v777, add_r(v680, splat(1u32 as u32)), v680);
																				v782 = v162.wrapping_add(((v694.wrapping_add(28u32) as u64)));
																				v783 = (((base_on(&v768, (v782 as u64)) as u64)) as *const u32).read_unaligned();
																				v785 = cgt_r(splat(v783 as u32), v681);
																				v786 = and_r(v768, v785);
																				v787 = (((base_on(&v786, (v782 as u64)) as u64)) as *const u32).read_unaligned();
																				v788 = bsl_r(v786, splat(v787 as u32), v681);
																				v789 = v774;
																				v790 = and_r(v768, v789);
																				v791 = bic_r(v768, v789);
																				v792 = any(&v790);
																				if v792 {
																					v829 = bsl_r(v790, add_r(v682, splat(1u32 as u32)), v682);
																					v831 = add_r(splat(v171 as u32), mul_r(splat(4u32 as u32), v682));
																					{ let i = words2(v831); stj_u32(v790, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v837 = v829;
																					break 'b193;
																				} else {
																					v837 = v682;
																					break 'b193;
																				}
																			}
																			'b203: {
																				v838 = any(&v791);
																				if v838 {
																					'b206: {
																						v841 = ceq_r(v715, splat(1u32 as u32));
																						v842 = and_r(v791, v841);
																						v843 = bic_r(v791, v841);
																						v844 = any(&v842);
																						if v844 {
																							v855 = bsl_r(v842, add_r(v683, splat(1u32 as u32)), v683);
																							v857 = add_r(v561, mul_r(splat(4u32 as u32), v683));
																							{ let i = words2(v857); stj_u32(v842, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																							v863 = v855;
																							break 'b206;
																						} else {
																							v863 = v683;
																							break 'b206;
																						}
																					}
																					v864 = any(&v843);
																					if v864 {
																						'b221: {
																							v866 = ceq_r(v715, splat(2u32 as u32));
																							v867 = v866;
																							v868 = and_r(v843, v867);
																							v869 = any(&v868);
																							if v869 {
																								'b224: {
																									v875 = (((v162.wrapping_add(((v699.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																									v876 = (((v746 as u64)) as *const u32).read_unaligned();
																									v877 = (v875 == v876);
																									if v877 {
																										v891 = splat(if v877 { u32::MAX } else { 0 });
																										break 'b224;
																									} else {
																										v888 = iea37613909a7004a(cx, fp.wrapping_add(47616), v868, v162, v163, v169, v875, v876);
																										v889 = bsl_r(v868, splat(if v888 { u32::MAX } else { 0 }), splat(if v877 { u32::MAX } else { 0 }));
																										v891 = v889;
																										break 'b224;
																									}
																								}
																								v892 = bsl_r(v868, v891, v684);
																								v893 = (words2(v892)[first(&v868) & 7] != 0);
																								v894 = bsl_r(v868, splat(if v893 { u32::MAX } else { 0 }), v866);
																								(v880, v881) = (v894, v892);
																								break 'b221;
																							} else {
																								(v880, v881) = (v866, v684);
																								break 'b221;
																							}
																						}
																						'b228: {
																							v882 = v880;
																							v883 = and_r(v843, v882);
																							v884 = bic_r(v843, v882);
																							v885 = any(&v883);
																							if v885 {
																								v897 = bsl_r(v883, add_r(v685, splat(1u32 as u32)), v685);
																								v899 = add_r(v563, mul_r(splat(4u32 as u32), v685));
																								{ let i = words2(v899); stj_u32(v883, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								v905 = v897;
																								break 'b228;
																							} else {
																								v905 = v685;
																								break 'b228;
																							}
																						}
																						v906 = any(&v884);
																						if v906 {
																							'b239: {
																								v908 = and_r(v884, v867);
																								v909 = bic_r(v884, v867);
																								v910 = any(&v908);
																								if v910 {
																									v914 = bsl_r(v908, add_r(v686, splat(1u32 as u32)), v686);
																									v916 = add_r(v563, mul_r(splat(4u32 as u32), v686));
																									{ let i = words2(v916); stj_u32(v908, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v922 = v914;
																									break 'b239;
																								} else {
																									v922 = v686;
																									break 'b239;
																								}
																							}
																							v923 = any(&v909);
																							if v923 {
																								v926 = bsl_r(v909, add_r(v687, splat(1u32 as u32)), v687);
																								v928 = add_r(v565, mul_r(splat(4u32 as u32), v687));
																								{ let i = words2(v928); stj_u32(v909, splat(v689 as u32), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								(v847, v848, v849, v850, v851) = (v863, v881, v905, v922, v926);
																								break 'b203;
																							} else {
																								(v847, v848, v849, v850, v851) = (v863, v881, v905, v922, v687);
																								break 'b203;
																							}
																						} else {
																							(v847, v848, v849, v850, v851) = (v863, v881, v905, v686, v687);
																							break 'b203;
																						}
																					} else {
																						(v847, v848, v849, v850, v851) = (v863, v684, v685, v686, v687);
																						break 'b203;
																					}
																				} else {
																					(v847, v848, v849, v850, v851) = (v683, v684, v685, v686, v687);
																					break 'b203;
																				}
																			}
																			'b213: {
																				v852 = any(&v768);
																				if v852 {
																					if ((0u32 < v698)) {
																						(v934, v935, v936, v937) = (v768, splat(v699 as u32), v688, 0u32);
																						'l216: loop {
																							'b227: {
																								v940 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v935), 1);
																								v941 = add_r(v935, splat(4u32 as u32));
																								v944 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v941), 1);
																								v945 = add_r(v935, splat(8u32 as u32));
																								v948 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v945), 1);
																								v949 = add_r(v935, splat(12u32 as u32));
																								v952 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v949), 1);
																								v953 = add_r(v935, splat(28u32 as u32));
																								v956 = ld_u32(base_on(&v934, 0u64.wrapping_add((v162 as u64))), ix_on(v934, v953), 1);
																								v957 = cne_r(v940, splat(5u32 as u32));
																								v959 = and_r(v957, cne_r(v940, splat(7u32 as u32)));
																								v962 = and_r(v959, ceq_r(and_r(v952, splat(255u32 as u32)), splat(255u32 as u32)));
																								v964 = and_r(v962, cne_r(v956, splat(0u32 as u32)));
																								v965 = v964;
																								v966 = and_r(v934, v965);
																								v967 = any(&v966);
																								if v967 {
																									v979 = orr_r(v948, R(core::array::from_fn(|r| vshlq_u32(v956.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																									v980 = (words2(v944)[first(&v966) & 7] as u32);
																									v981 = (words2(v979)[first(&v966) & 7] as u32);
																									v982 = i4c965c83795800aa(cx, fp.wrapping_add(45568), v966, v162, v165, v167, v980, v981);
																									v983 = bsl_r(v966, splat(if v982 { u32::MAX } else { 0 }), v964);
																									v986 = v983;
																									break 'b227;
																								} else {
																									v986 = v964;
																									break 'b227;
																								}
																							}
																							v987 = v986;
																							v988 = and_r(v934, v987);
																							v990 = bsl_r(v988, add_r(v936, splat(1u32 as u32)), v936);
																							v995 = bsl_r(v934, add_r(v935, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v948)))), v935);
																							v996 = bic_r(v934, v149);
																							v997 = any(&v996);
																							if v997 {
																								v999 = v937.wrapping_add(1u32);
																								if v997 {
																									if ((v999 < v698)) {
																										(v934, v935, v936, v937) = (v996, v995, v990, v999);
																										continue 'l216;
																									} else {
																										(v969, v970) = (v995, v990);
																										break 'b213;
																									}
																								} else {
																									(v969, v970) = (v995, v990);
																									break 'b213;
																								}
																							} else {
																								(v969, v970) = (v995, v990);
																								break 'b213;
																							}
																						}
																					} else {
																						(v969, v970) = (splat(v699 as u32), v688);
																						break 'b213;
																					}
																				} else {
																					(v969, v970) = (splat(v699 as u32), v688);
																					break 'b213;
																				}
																			}
																			v971 = bic_r(v768, v149);
																			if v673 {
																				v1007 = add_r(v969, splat(12u32 as u32));
																				v1009 = add64(splat64(v162 as u64), cat_w(v1007, R([vdupq_n_u32(0); 2])));
																				v1010 = ld_u32(base_on(&v971, 0u64.wrapping_add((v162 as u64))), ix_on(v971, v1007), 1);
																				{ let i = words2(v1007); stj_u32(v971, orr_r(v1010, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v162 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																				(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v779, v788, v837, v847, v848, v849, v850, v851, v970);
																				break 'b176;
																			} else {
																				(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v779, v788, v837, v847, v848, v849, v850, v851, v970);
																				break 'b176;
																			}
																		}
																	} else {
																		(v750, v751, v752, v753, v754, v755, v756, v757, v758) = (v680, v681, v682, v683, v684, v685, v686, v687, v688);
																		break 'b176;
																	}
																}
																v759 = bic_r(v676, v149);
																v760 = any(&v759);
																if v760 {
																	v1015 = v677.wrapping_add(1u32);
																	if v760 {
																		if ((v1015 < v595)) {
																			(v676, v677, v678, v679, v680, v681, v682, v683, v684, v685, v686, v687, v688) = (v759, v1015, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																			continue 'l144;
																		} else {
																			(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																			break 'b119;
																		}
																	} else {
																		(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																		break 'b119;
																	}
																} else {
																	(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v715, v716, v750, v751, v752, v753, v754, v755, v756, v757, v758);
																	break 'b119;
																}
															}
														} else {
															(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
															break 'b119;
														}
													} else {
														(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
														break 'b119;
													}
												} else {
													(v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633) = (v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586);
													break 'b119;
												}
											}
										}
										v634 = bic_r(v568, v149);
										v635 = any(&v634);
										if v635 {
											v1023 = v569.wrapping_add(1u32);
											if v635 {
												if ((v1023 < v163)) {
													(v568, v569, v570, v571, v572, v573, v574, v575, v576, v577, v578, v579, v580, v581, v582, v583, v584, v585, v586) = (v634, v1023, v617, v618, v619, v620, v621, v622, v623, v624, v625, v626, v627, v628, v629, v630, v631, v632, v633);
													continue 'l105;
												} else {
													(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
													break 'b96;
												}
											} else {
												(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
												break 'b96;
											}
										} else {
											(v602, v603, v604, v605, v606, v607, v608) = (v633, v617, v626, v625, v620, v621, v622);
											break 'b96;
										}
									}
								} else {
									(v602, v603, v604, v605, v606, v607, v608) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
									break 'b96;
								}
							} else {
								(v602, v603, v604, v605, v606, v607, v608) = (splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32));
								break 'b96;
							}
						}
						v609 = bic_r(v398, v149);
						v610 = any(&v609);
						if v610 {
							'b122: {
								(((v162.wrapping_add(476u64) as u64)) as *mut u32).write_unaligned((words2(v602)[last(&v609)] as u32));
								(((v162.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words2(v603)[last(&v609)] as u32));
								(((v162.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words2(v604)[last(&v609)] as u32));
								(((v162.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words2(v393)[last(&v609)] as u32));
								(((v170 as u64)) as *mut u32).write_unaligned(v171);
								(((v162.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words2(v394)[last(&v609)] as u32));
								(((v162.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words2(v561)[last(&v609)] as u32));
								(((v162.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words2(v395)[last(&v609)] as u32));
								(((v162.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words2(v563)[last(&v609)] as u32));
								(((v162.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words2(v397)[last(&v609)] as u32));
								(((v162.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words2(v565)[last(&v609)] as u32));
								(((v162.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words2(v605)[last(&v609)] as u32));
								(((v162.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words2(v396)[last(&v609)] as u32));
								v1057 = cne_r(v606, splat(0u32 as u32));
								v1058 = and_r(v609, v1057);
								v1059 = any(&v1058);
								if v1059 {
									(((v162.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words2(v606)[last(&v1058)] as u32));
									(((v162.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words2(v607)[last(&v1058)] as i32));
									(((v162.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words2(v608)[last(&v1058)] as u32));
									break 'b122;
								} else {
									break 'b122;
								}
							}
							v1070 = v119.wrapping_add(408u64);
							v1072 = (((v162.wrapping_add(492u64) as u64)) as *const u32).read_unaligned();
							(((v1070 as u64)) as *mut u32).write_unaligned(v1072.wrapping_sub(320u32));
							v1076 = cne_r(v603, splat(0u32 as u32));
							v1077 = and_r(v609, v1076);
							v1078 = any(&v1077);
							if v1078 {
								(((v120 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v606))[last(&v1077)] as u32));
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
			} else {
				return ;
			}
		}
	}
}

/// `state_live`, called.
pub(super) unsafe fn i2d180f861e5119db(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: bool;
	let mut v8: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v15: R<2>;
	'b3: {
		v0 = k;
		v5 = i6c68376051571c23(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
		v6 = (v5 != 4294967295u32);
		if v6 {
			v8 = (fp as u64).wrapping_add(6400);
			i5d1d9a9440688cd9(cx, fp.wrapping_add(9728), v0, a0, v5);
			v10 = (fp as u64).wrapping_add(18432);
			core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 80);
			v12 = i237750b0599cdeb5(cx, fp.wrapping_add(9728), v0, a0, a1, v5, v8, a2);
			v15 = v12;
			break 'b3;
		} else {
			v15 = splat(if v6 { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v15;
}

/// `runs_get`, called.
pub(super) unsafe fn i2d5fcda90007b2c1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32) -> i64 {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v17: u8;
	let mut v26: i64;
	let mut v36: i64;
	let mut v33: i32;
	let mut v34: i64;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
		if ((((v17 as u32)) != 0u32)) {
			v26 = (((a0.wrapping_add(((v13.wrapping_add(((8u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i64).read_unaligned();
			v36 = v26;
			break 'b3;
		} else {
			v33 = (((a0.wrapping_add(((v13.wrapping_add(((4u32.wrapping_mul(a1) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
			v34 = (v33 as i64);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `part_at`, called.
pub(super) unsafe fn i2d89d088d58d811c(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v0: R<2>;
	let mut v13: u64;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	v0 = k;
	v13 = (((a0 as u64)) as *const u64).read_unaligned();
	v15 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v17 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v19 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a1));
	v22 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v19), 1);
	v25 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32))));
	v28 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v25), 1);
	v30 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v22));
	v33 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v30), 1);
	v35 = add_r(splat(v17 as u32), mul_r(splat(4u32 as u32), v28));
	v38 = ldg_u32_o((0u64.wrapping_add((v13 as u64))) as *const u8, ix_on(v0, v35), 1);
	v39 = sub_r(v38, v33);
	v41 = sub_r(sub_r(v28, v22), v39);
	v42 = sub_r(v22, v33);
	v43 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v22; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v33; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v39; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v41; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	{ let v = v42; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v0, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	return ;
}

/// `clif_f16_end_of`, called.
#[inline]
pub(super) unsafe fn i2d953b26fc64d1d6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: u32;
	let mut v6: u32;
	v0 = k;
	v5 = i7304d7649cd1933e(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i4e2c429b3d4fd118(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `merge_digests_inner`, called.
pub(super) unsafe fn i2de8a66788f0f064(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v132: u32;
	let mut v133: u64;
	let mut v134: u64;
	let mut v136: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u64;
	let mut v119: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(14336);
	ie93a7da91bb09a58(cx, fp.wrapping_add(46080), v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (fp as u64).wrapping_add(62976);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i8cf16ad617cd3884(cx, fp.wrapping_add(46080), v7, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i17089158143bacd6(cx, fp.wrapping_add(46080), v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v7, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = (fp as u64).wrapping_add(20992);
			v123 = (fp as u64).wrapping_add(27648);
			i4eeece30cb59cf33(cx, fp.wrapping_add(46080), v7, v53, v67, v70, false);
			v125 = (fp as u64).wrapping_add(65536);
			core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
			core::ptr::copy((v123 as u64) as *const u8, (v122 as u64) as *mut u8, 208);
			v129 = (((v123.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
			v130 = (fp as u64).wrapping_add(34304);
			v131 = v67.wrapping_add(4u64);
			v132 = (((v131 as u64)) as *const u32).read_unaligned();
			v133 = ifa2d98e645295ed8(cx, fp.wrapping_add(46080), v7, v53, v132);
			v134 = (fp as u64).wrapping_add(36352);
			i38ca121796d51ba9(cx, fp.wrapping_add(46080), v7, v133, v129);
			v136 = (fp as u64).wrapping_add(49152);
			core::ptr::copy((v136 as u64) as *const u8, (v134 as u64) as *mut u8, 64);
			core::ptr::copy((v134 as u64) as *const u8, (v130 as u64) as *mut u8, 64);
			v139 = (((v131 as u64)) as *const u32).read_unaligned();
			v140 = ifa2d98e645295ed8(cx, fp.wrapping_add(46080), v7, v53, v139);
			v141 = (fp as u64).wrapping_add(38656);
			v143 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v144 = ifa2d98e645295ed8(cx, fp.wrapping_add(46080), v7, v53, v143);
			v145 = (fp as u64).wrapping_add(46080);
			core::ptr::copy((v130 as u64) as *const u8, (v145 as u64) as *mut u8, 64);
			v147 = (((v145 as u64)) as *const u64).read_unaligned();
			v149 = (((v147.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v150 = (fp as u64).wrapping_add(41984);
			i1923748f0f2a6b7c(cx, fp.wrapping_add(46080), v7, v144, v122, v149);
			v152 = (fp as u64).wrapping_add(71680);
			core::ptr::copy((v152 as u64) as *const u8, (v150 as u64) as *mut u8, 104);
			core::ptr::copy((v150 as u64) as *const u8, (v141 as u64) as *mut u8, 104);
			i30ada58e1788df80(cx, fp.wrapping_add(46080), v7, v122, v130, v141, v79, a30, a31, a28);
			return ;
		}
	}
}

/// `packed_col`, called.
#[inline]
pub(super) unsafe fn i2e0e5347d1269163(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v10: i64;
	let mut v12: i32;
	let mut v18: u64;
	v3 = k;
	v10 = (((32u32 & ((!7u32)))) as i64);
	v12 = (((a0.wrapping_add(32u64) as u64)) as *const i32).read_unaligned();
	v18 = a0.wrapping_add(((((v10.wrapping_add((((v12 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return add64(splat64(v18 as u64), cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
}

/// `sk_add`, called.
pub(super) unsafe fn i2e1316ebc80419cb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u64) {
	let mut v11: R<2>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v42: u32;
	let mut v44: u64;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: bool;
	let mut v55: u32;
	let mut v56: u64;
	let mut v58: u64;
	let mut v59: u8;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v94: u32;
	let mut v84: i64;
	let mut v86: u64;
	let mut v89: u64;
	let mut v99: u64;
	let mut v100: u32;
	let mut v101: u32;
	let mut v105: bool;
	let mut v107: u64;
	let mut v111: i64;
	let mut v113: u32;
	let mut v189: bool;
	let mut v191: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: bool;
	let mut v195: bool;
	let mut v295: bool;
	let mut v126: u32;
	let mut v197: bool;
	let mut v200: bool;
	let mut v122: u64;
	let mut v123: u64;
	let mut v134: u32;
	let mut v203: u64;
	let mut v204: bool;
	let mut v207: bool;
	let mut v135: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v140: i64;
	let mut v169: u32;
	let mut v148: u64;
	let mut v149: i64;
	let mut v170: u64;
	let mut v172: u64;
	let mut v173: u8;
	let mut v230: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v153: i64;
	let mut v154: i64;
	let mut v181: u32;
	let mut v231: u64;
	let mut v235: u32;
	let mut v236: u64;
	let mut v215: u64;
	let mut v220: bool;
	let mut v159: u32;
	let mut v222: u32;
	let mut v162: u64;
	let mut v163: u64;
	let mut v240: bool;
	let mut v245: i64;
	let mut v251: i64;
	let mut v256: u32;
	let mut v266: bool;
	let mut v269: i64;
	let mut v271: u32;
	let mut v272: u64;
	let mut v273: u64;
	let mut v275: u64;
	let mut v276: u8;
	let mut v279: u64;
	let mut v287: u32;
	v11 = k;
	if ((a2 == 0u64)) {
		return ;
	} else {
		'b6: {
			v37 = (a1 as u64);
			v38 = id7ec3550cbed25e4(cx, fp.wrapping_add(4096), v11, 0u64, 0u32, v37);
			v40 = (((v38 as i64)) as u64);
			v42 = (v40.wrapping_shr(56u64 as u32) as u32);
			v44 = (v40.wrapping_shl(8u64 as u32) | 128u64);
			if ((((v44 & 9223372036854775808u64)) == 0u64)) {
				(v48, v49) = (v44, 0u32);
				'l5: loop {
					v50 = v48.wrapping_shl(1u64 as u32);
					v51 = v49.wrapping_add(1u32);
					v52 = any(&v11);
					if v52 {
						if ((((v50 & 9223372036854775808u64)) == 0u64)) {
							(v48, v49) = (v50, v51);
							continue 'l5;
						} else {
							v54 = v51;
							break 'b6;
						}
					} else {
						v54 = v51;
						break 'b6;
					}
				}
			} else {
				v54 = 0u32;
				break 'b6;
			}
		}
		'b13: {
			v55 = v54.wrapping_add(1u32);
			v56 = a0.wrapping_add(80u64);
			v58 = v56.wrapping_add(((v42 as u64)));
			v59 = (((v58 as u64)) as *const u8).read_unaligned();
			if ((v55 > ((v59 as u32)))) {
				(((v58 as u64)) as *mut u8).write_unaligned(((v55 as u8)));
				break 'b13;
			} else {
				break 'b13;
			}
		}
		'b18: {
			v75 = a0.wrapping_add(8u64);
			v76 = (((v75 as u64)) as *const u64).read_unaligned();
			if ((v76 == 3u64)) {
				'b19: {
					v79 = a0.wrapping_add(51536u64);
					v80 = v42.wrapping_mul(32u32);
					if ((v55 < 32u32)) {
						v94 = v55;
						break 'b19;
					} else {
						v94 = 32u32;
						break 'b19;
					}
				}
				v99 = v79.wrapping_add((((v80.wrapping_add(v94).wrapping_sub(1u32) as u64)).wrapping_mul(4u64)));
				v100 = (a2 as u32);
				v101 = (((v99 as u64)) as *const u32).read_unaligned();
				(((v99 as u64)) as *mut u32).write_unaligned(v101.wrapping_add(v100));
				break 'b18;
			} else {
				break 'b18;
			}
		}
		v84 = (a2 as i64);
		id9e04b10c8b2f404(cx, fp.wrapping_add(3072), v11, a0, v38, v84);
		v86 = (((a0 as u64)) as *const u64).read_unaligned();
		(((a0 as u64)) as *mut u64).write_unaligned(v86.wrapping_add(a2));
		v89 = (((v75 as u64)) as *const u64).read_unaligned();
		if ((v89 == 2u64)) {
			v105 = ie3f9fcdccaa1c0d7(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
			if v105 {
				return ;
			} else {
				v111 = (a0 as i64);
				v113 = 0u32;
				'l26: loop {
					'b39: {
						v114 = (v111 as u64);
						v115 = v114.wrapping_add(51536u64);
						(((v115.wrapping_add((((v113 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
						v120 = any(&v11);
						if v120 {
							v126 = v113.wrapping_add(1u32);
							if v120 {
								if ((v126 < 8192u32)) {
									v113 = v126;
									continue 'l26;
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
					'b48: {
						v122 = a0.wrapping_add(48u64);
						v123 = (((v122 as u64)) as *const u64).read_unaligned();
						if ((0u64 < v123)) {
							v134 = 0u32;
							'l47: loop {
								'b57: {
									v135 = a0.wrapping_add(18768u64);
									v138 = v135.wrapping_add((((v134 as u64)).wrapping_mul(16u64)));
									v139 = v138.wrapping_add(0u64);
									v140 = (((v139 as u64)) as *const i64).read_unaligned();
									if ((v140 != (-1i64 as i64))) {
										v148 = v138.wrapping_add(8u64);
										v149 = (((v148 as u64)) as *const i64).read_unaligned();
										if ((v149 > (0i64 as i64))) {
											v153 = (((v139 as u64)) as *const i64).read_unaligned();
											v154 = (((v148 as u64)) as *const i64).read_unaligned();
											ib4ae0ef08797dd31(cx, fp.wrapping_add(3072), v11, a0, v153, ((v154 as u64)));
											break 'b57;
										} else {
											break 'b57;
										}
									} else {
										break 'b57;
									}
								}
								if v120 {
									v159 = v134.wrapping_add(1u32);
									if v120 {
										v162 = (v159 as u64);
										v163 = (((v122 as u64)) as *const u64).read_unaligned();
										if ((v162 < v163)) {
											v134 = v159;
											continue 'l47;
										} else {
											break 'b48;
										}
									} else {
										break 'b48;
									}
								} else {
									break 'b48;
								}
							}
						} else {
							break 'b48;
						}
					}
					ib4ae0ef08797dd31(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
					v169 = 0u32;
					'l52: loop {
						'b66: {
							v170 = v114.wrapping_add(80u64);
							v172 = v170.wrapping_add(((v169 as u64)));
							v173 = iff82ffc3177f5c6b(cx, fp.wrapping_add(4096), v11, v114, v169);
							(((v172 as u64)) as *mut u8).write_unaligned(v173);
							if v120 {
								v181 = v169.wrapping_add(1u32);
								if v120 {
									if ((v181 < 256u32)) {
										v169 = v181;
										continue 'l52;
									} else {
										break 'b66;
									}
								} else {
									break 'b66;
								}
							} else {
								break 'b66;
							}
						}
						(((v114.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
						(((v114.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
						return ;
					}
				}
			}
		} else {
			v107 = (((v75 as u64)) as *const u64).read_unaligned();
			if ((v107 == 1u64)) {
				v189 = idb7d178070d5f7f8(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
				if v189 {
					return ;
				} else {
					'b40: {
						v195 = (a1 >= (0i64 as i64));
						if v195 {
							v197 = (v37 < 4294967296u64);
							v200 = v197;
							break 'b40;
						} else {
							v200 = v195;
							break 'b40;
						}
					}
					'b49: {
						if v200 {
							v203 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
							v204 = (v203 < 1024u64);
							v207 = v204;
							break 'b49;
						} else {
							v207 = v200;
							break 'b49;
						}
					}
					'b60: {
						if v207 {
							ic23f9168974a717f(cx, fp.wrapping_add(3072), v11, a0);
							v230 = 0u32;
							break 'b60;
						} else {
							v211 = (a0 as i64);
							v213 = 0u32;
							'l61: loop {
								v215 = ((v211 as u64)).wrapping_add(51536u64);
								(((v215.wrapping_add((((v213 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
								v220 = any(&v11);
								if v220 {
									v222 = v213.wrapping_add(1u32);
									if v220 {
										if ((v222 < 8192u32)) {
											v213 = v222;
											continue 'l61;
										} else {
											v230 = 0u32;
											break 'b60;
										}
									} else {
										v230 = 0u32;
										break 'b60;
									}
								} else {
									v230 = 0u32;
									break 'b60;
								}
							}
						}
					}
					'l60: loop {
						'b75: {
							v231 = a0.wrapping_add(2384u64);
							v235 = (((v231.wrapping_add((((v230 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v236 = (v235 as u64);
							if ((v236 == 0u64)) {
								break 'b75;
							} else {
								if v207 {
									v245 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									i616e7fd8941109c3(cx, fp.wrapping_add(3072), v11, a0, v245.wrapping_add(((v230 as i64))), v236);
									break 'b75;
								} else {
									v251 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									ib4ae0ef08797dd31(cx, fp.wrapping_add(3072), v11, a0, v251.wrapping_add(((v230 as i64))), v236);
									break 'b75;
								}
							}
						}
						'b88: {
							v240 = any(&v11);
							if v240 {
								v256 = v230.wrapping_add(1u32);
								if v240 {
									if ((v256 < 4096u32)) {
										v230 = v256;
										continue 'l60;
									} else {
										break 'b88;
									}
								} else {
									break 'b88;
								}
							} else {
								break 'b88;
							}
						}
						if v240 {
							if v207 {
								v266 = ie3f9fcdccaa1c0d7(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
								return ;
							} else {
								'b98: {
									ib4ae0ef08797dd31(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
									v269 = (a0 as i64);
									if v240 {
										v271 = 0u32;
										'l97: loop {
											v272 = (v269 as u64);
											v273 = v272.wrapping_add(80u64);
											v275 = v273.wrapping_add(((v271 as u64)));
											v276 = iff82ffc3177f5c6b(cx, fp.wrapping_add(4096), v11, v272, v271);
											(((v275 as u64)) as *mut u8).write_unaligned(v276);
											if v240 {
												v287 = v271.wrapping_add(1u32);
												if v240 {
													if ((v287 < 256u32)) {
														v271 = v287;
														continue 'l97;
													} else {
														break 'b98;
													}
												} else {
													break 'b98;
												}
											} else {
												break 'b98;
											}
										}
									} else {
										break 'b98;
									}
								}
								v279 = (v269 as u64);
								(((v279.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(3u64);
								(((v279.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(18446744073709551615u64);
								return ;
							}
						} else {
							return ;
						}
					}
				}
			} else {
				v191 = (((v75 as u64)) as *const u64).read_unaligned();
				if ((v191 == 0u64)) {
					v295 = ica33d59d01c8c974(cx, fp.wrapping_add(3072), v11, a0, a1, v84);
					if ((!v295)) {
						ib29ff833413d93e1(cx, fp.wrapping_add(3072), v11, a0, a1, a2);
						return ;
					} else {
						return ;
					}
				} else {
					return ;
				}
			}
		}
	}
}

