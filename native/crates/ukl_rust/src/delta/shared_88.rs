//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_agg`, called.
pub(super) unsafe extern "C" fn iece2c420efa0a4c0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v13: u32;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v95: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: i64;
	let mut v102: R<4>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<4>;
	let mut v109: bool;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v124: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: bool;
	let mut v170: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v188: R<4>;
	let mut v189: R<4>;
	let mut v190: R<4>;
	let mut v191: R<4>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v213: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v222: R<4>;
	let mut v261: u64;
	let mut v223: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v236: R<2>;
	let mut v237: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v258: R<2>;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	'b3: {
		v1 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v35 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], 34u32);
		v36 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], 36u32);
		v37 = cne_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = and_r(v1, v38);
		v40 = any(&v39);
		if v40 {
			v42 = i2cf810f0bf2b27cc(cx, fp.wrapping_add(6656), v39[0], v39[1], a0[0], a0[1], a0[2], a0[3], v36[0], v36[1]);
			v45 = bsl_r(v39, ceq_r(and_r(v42, splat(65535u32 as u32)), splat(35u32 as u32)), v37);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v37;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = bic_r(v1, v49);
		v51 = bsl_r(v50, v35, v36);
		v52 = bsl_r(v50, v36, v35);
		v54 = ceq_r(v52, splat(4294967295u32 as u32));
		v55 = and_r(v1, v54);
		v56 = any(&v55);
		if v56 {
			sta_u32(a5, v55, a4);
			(v61, v62) = (v55, 12u32);
			break 'b6;
		} else {
			(v61, v62) = (v11, v13);
			break 'b6;
		}
	}
	'b11: {
		v63 = bic_r(v1, v61);
		v64 = any(&v63);
		if v64 {
			'b12: {
				v66 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v63[0], v63[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], 41u32);
				v67 = cne_r(v66, splat(4294967295u32 as u32));
				v68 = v67;
				v69 = bic_r(v63, v68);
				v70 = any(&v69);
				if v70 {
					v75 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v69[0], v69[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], 42u32);
					v77 = bsl_r(v69, cne_r(v75, splat(4294967295u32 as u32)), v67);
					v80 = v77;
					break 'b12;
				} else {
					v80 = v67;
					break 'b12;
				}
			}
			'b15: {
				v81 = v80;
				v82 = and_r(v63, v81);
				v83 = any(&v82);
				if v83 {
					sta_u32(a5, v82, v51);
					v86 = bsl_r(v82, splat(21u32 as u32), splat(v62 as u32));
					v87 = orr_r(v61, v82);
					(v90, v91) = (v87, v86);
					break 'b15;
				} else {
					(v90, v91) = (v61, splat(v62 as u32));
					break 'b15;
				}
			}
			v92 = bic_r(v63, v90);
			v93 = any(&v92);
			if v93 {
				'b20: {
					v95 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], 35u32);
					v96 = add64(a0, splat64(184u64 as u64));
					v97 = lda_u64(v96, v92);
					v98 = cat_w(a2, R([vdupq_n_u32(0); 2]));
					v99 = sx64(a3);
					v100 = ((-1i64 as i32) as i64);
					v102 = lda_u64(add64(a0, splat64(256u64 as u64)), v92);
					v104 = ceq_r(v95, splat(4294967295u32 as u32));
					v105 = and_r(v92, v104);
					v106 = bic_r(v92, v104);
					v108 = lda_u64(add64(a0, splat64(264u64 as u64)), v105);
					v109 = any(&v106);
					if v109 {
						v112 = i246e0d7886573441(cx, fp.wrapping_add(5632), v106[0], v106[1], a0[0], a0[1], a0[2], a0[3], v95[0], v95[1]);
						v113 = bsl_w(v106, v112, v108);
						v116 = v113;
						break 'b20;
					} else {
						v116 = v108;
						break 'b20;
					}
				}
				'b23: {
					{ let c0: R<4> = splat64(v100 as u64); i71173c1646986a9b(cx, fp.wrapping_add(5632), v92[0], v92[1], a1[0], a1[1], a1[2], a1[3], 1u32, v97[0], v97[1], v97[2], v97[3], v98[0], v98[1], v98[2], v98[3], v99[0], v99[1], v99[2], v99[3], c0[0], c0[1], c0[2], c0[3], v102[0], v102[1], v102[2], v102[3], v116[0], v116[1], v116[2], v116[3]) };
					v118 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], 11u32);
					v120 = cne_r(v118, splat(4294967295u32 as u32));
					v121 = and_r(v92, v120);
					v122 = any(&v121);
					if v122 {
						v124 = lda_u64(v96, v121);
						{ let c0: R<4> = splat64(v100 as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = cat_w(v118, R([vdupq_n_u32(0); 2])); i71173c1646986a9b(cx, fp.wrapping_add(5632), v121[0], v121[1], a1[0], a1[1], a1[2], a1[3], 2u32, v124[0], v124[1], v124[2], v124[3], v98[0], v98[1], v98[2], v98[3], v99[0], v99[1], v99[2], v99[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
						v127 = i2fc98c8c3669aadf(cx, fp.wrapping_add(5632), v121[0], v121[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v118[0], v118[1], a5[0], a5[1], a5[2], a5[3]);
						v129 = cne_r(v127, splat(4294967295u32 as u32));
						v130 = and_r(v121, v129);
						v131 = bsl_r(v130, v127, v91);
						v132 = orr_r(v90, v130);
						(v135, v136) = (v132, v131);
						break 'b23;
					} else {
						(v135, v136) = (v90, v91);
						break 'b23;
					}
				}
				v137 = bic_r(v92, v135);
				v138 = any(&v137);
				if v138 {
					v140 = lda_u64(v96, v137);
					{ let c0: R<4> = splat64(v100 as u64); let c1: R<4> = splat64(v100 as u64); let c2: R<4> = cat_w(v52, R([vdupq_n_u32(0); 2])); i71173c1646986a9b(cx, fp.wrapping_add(5632), v137[0], v137[1], a1[0], a1[1], a1[2], a1[3], 2u32, v140[0], v140[1], v140[2], v140[3], v98[0], v98[1], v98[2], v98[3], v99[0], v99[1], v99[2], v99[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
					v143 = i2fc98c8c3669aadf(cx, fp.wrapping_add(5632), v137[0], v137[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v52[0], v52[1], a5[0], a5[1], a5[2], a5[3]);
					v145 = cne_r(v143, splat(4294967295u32 as u32));
					v146 = and_r(v137, v145);
					v147 = bsl_r(v146, v143, v136);
					v148 = orr_r(v135, v146);
					v149 = bic_r(v137, v148);
					v150 = any(&v149);
					if v150 {
						'b30: {
							v153 = i4164b5b6711125c3(cx, fp.wrapping_add(5632), v149[0], v149[1], a0[0], a0[1], a0[2], a0[3], v51[0], v51[1], 27u32);
							v155 = ceq_r(v153, splat(4294967295u32 as u32));
							v156 = and_r(v149, v155);
							v157 = any(&v156);
							if v157 {
								sta_u32(a5, v156, v51);
								v161 = bsl_r(v156, splat(22u32 as u32), v147);
								v162 = orr_r(v148, v156);
								(v165, v166) = (v162, v161);
								break 'b30;
							} else {
								(v165, v166) = (v148, v147);
								break 'b30;
							}
						}
						v167 = bic_r(v149, v165);
						v168 = any(&v167);
						if v168 {
							'b35: {
								v170 = i2cf810f0bf2b27cc(cx, fp.wrapping_add(6656), v167[0], v167[1], a0[0], a0[1], a0[2], a0[3], v153[0], v153[1]);
								v173 = cne_r(and_r(v170, splat(65535u32 as u32)), splat(23u32 as u32));
								v174 = and_r(v167, v173);
								v175 = any(&v174);
								if v175 {
									sta_u32(a5, v174, v153);
									v179 = bsl_r(v174, splat(8u32 as u32), v166);
									v180 = orr_r(v165, v174);
									(v183, v184) = (v180, v179);
									break 'b35;
								} else {
									(v183, v184) = (v165, v166);
									break 'b35;
								}
							}
							v185 = bic_r(v167, v183);
							v186 = any(&v185);
							if v186 {
								v188 = add64(a0, splat64(8u64 as u64));
								v189 = lda_u64(v188, v185);
								v190 = add64(a0, splat64(40u64 as u64));
								v191 = lda_u64(v188, v185);
								v192 = ia95017a6ebd50c41(cx, fp.wrapping_add(6656), v185[0], v185[1], v189[0], v189[1], v189[2], v189[3], v190[0], v190[1], v190[2], v190[3], v191[0], v191[1], v191[2], v191[3], v153[0], v153[1]);
								(v195, v196, v197, v198, v199) = (v185, v192, v183, splat((0i64 as i32) as u32), v184);
								'l38: loop {
									'b43: {
										v200 = any(&v195);
										if v200 {
											v208 = cne_r(v196, splat(4294967295u32 as u32));
											v209 = and_r(v195, v208);
											v210 = any(&v209);
											if v210 {
												'b48: {
													v213 = iea14d0a879f6f929(cx, fp.wrapping_add(5632), v209[0], v209[1], a0[0], a0[1], a0[2], a0[3], v196[0], v196[1]);
													v215 = ceq_r(v213, R([vdupq_n_u32(0); 2]));
													v216 = and_r(v209, v215);
													v217 = bic_r(v209, v216);
													v218 = bic_r(v217, v197);
													v219 = any(&v218);
													if v219 {
														v222 = fla((fp as u64).wrapping_add(4352), 4);
														v261 = (fp as u64).wrapping_add(4352);
														v223 = i5881b275a89103ac(cx, fp.wrapping_add(5632), v218[0], v218[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], v198[0], v198[1], v196[0], v196[1], v261, a5[0], a5[1], a5[2], a5[3]);
														v225 = cne_r(v223, splat(4294967295u32 as u32));
														v226 = and_r(v218, v225);
														v227 = bsl_r(v226, v223, v199);
														v228 = orr_r(v197, v226);
														v229 = bic_r(v218, v228);
														v230 = any(&v229);
														if v230 {
															'b53: {
																v239 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(4352)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
																v241 = cne_r(v239, splat(4294967295u32 as u32));
																v242 = and_r(v229, v241);
																v243 = any(&v242);
																if v243 {
																	sta_u32(a5, v242, v196);
																	v247 = bsl_r(v242, splat(19u32 as u32), v227);
																	v248 = orr_r(v228, v242);
																	(v251, v252) = (v248, v247);
																	break 'b53;
																} else {
																	(v251, v252) = (v228, v227);
																	break 'b53;
																}
															}
															v253 = bic_r(v229, v216);
															v254 = bic_r(v253, v251);
															v256 = bsl_r(v254, add_r(v198, splat((1i64 as i32) as u32)), v198);
															(v233, v234, v235) = (v251, v256, v252);
															break 'b48;
														} else {
															(v233, v234, v235) = (v228, v198, v227);
															break 'b48;
														}
													} else {
														(v233, v234, v235) = (v197, v198, v199);
														break 'b48;
													}
												}
												v236 = bic_r(v209, v233);
												v237 = any(&v236);
												if v237 {
													v258 = i445cd71769ad5813(cx, fp.wrapping_add(5632), v236[0], v236[1], a0[0], a0[1], a0[2], a0[3], v153[0], v153[1], v196[0], v196[1]);
													(v195, v196, v197, v198, v199) = (v236, v258, v233, v234, v235);
													continue 'l38;
												} else {
													(v202, v203) = (v233, v235);
													break 'b43;
												}
											} else {
												(v202, v203) = (v197, v199);
												break 'b43;
											}
										} else {
											(v202, v203) = (v197, v199);
											break 'b43;
										}
									}
									v204 = bic_r(v185, v202);
									v205 = bsl_r(v204, splat(4294967295u32 as u32), v203);
									v73 = v205;
									break 'b11;
								}
							} else {
								v73 = v184;
								break 'b11;
							}
						} else {
							v73 = v166;
							break 'b11;
						}
					} else {
						v73 = v147;
						break 'b11;
					}
				} else {
					v73 = v136;
					break 'b11;
				}
			} else {
				v73 = v91;
				break 'b11;
			}
		} else {
			v73 = splat(v62 as u32);
			break 'b11;
		}
	}
	return v73;
}

/// `clif_f16_parent`, called.
pub(super) unsafe extern "C" fn iece80442ece65134(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v36: u32;
	let mut v38: u64;
	let mut v44: R<2>;
	let mut v45: bool;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v14 = i94fc696489118720(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, a2, a3);
		v15 = 1u64.wrapping_shl(32u64 as u32);
		if ((((v14 & v15)) != 0u64)) {
			(v19, v20, v21, v22) = (0u32, v9, v14, v13);
			'l3: loop {
				'b7: {
					if ((v19 >= 8u32)) {
						v34 = orr_r(v20, v3);
						(v40, v41, v42, v43) = (v34, v21, v19, 4294967295u32);
						break 'b7;
					} else {
						v36 = v19.wrapping_add(1u32);
						v38 = i94fc696489118720(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, a2, ((v21 as u32)));
						(v40, v41, v42, v43) = (v20, v38, v36, v22);
						break 'b7;
					}
				}
				v44 = bic_r(v3, v40);
				v45 = any(&v44);
				if v45 {
					if ((((v41 & v15)) != 0u64)) {
						(v19, v20, v21, v22) = (v42, v40, v41, v43);
						continue 'l3;
					} else {
						(v25, v26, v27) = (v40, v41, v43);
						break 'b4;
					}
				} else {
					(v25, v26, v27) = (v40, v41, v43);
					break 'b4;
				}
			}
		} else {
			(v25, v26, v27) = (v9, v14, v13);
			break 'b4;
		}
	}
	v28 = bic_r(v3, v25);
	return (if any(&v28) { ((v26 as u32)) } else { v27 });
}

/// `consolidate_header`'s chunk of every lane.
pub(super) unsafe fn ied078c9795dde6d0(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i2dad2ea2a1902dfe(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `chains_count_items`'s chunk of every lane.
pub(super) unsafe fn ied2926336fbc926e(cx: Cx) {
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
	i8c3d4bd731d046a6(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `wv_known_mask`, called.
pub(super) unsafe extern "C" fn ied535ed4be035a85(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v12: u32;
	let mut v15: u32;
	let mut v16: u32;
	let mut v26: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v33: bool;
	let mut v31: bool;
	let mut v38: bool;
	let mut v36: bool;
	let mut v41: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v47: u32;
	let mut v50: u32;
	'b4: {
		v0 = k;
		v11 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v12 = (((v11 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v12)) {
			(v15, v16) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v23 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v15)))) as u64))) as u64)) as *const u32).read_unaligned();
					v24 = (v23 == 2u32);
					if v24 {
						v33 = v24;
						break 'b7;
					} else {
						v31 = (v23 == 4u32);
						v33 = v31;
						break 'b7;
					}
				}
				'b10: {
					if v33 {
						v38 = v33;
						break 'b10;
					} else {
						v36 = (v23 == 5u32);
						v38 = v36;
						break 'b10;
					}
				}
				'b13: {
					if v38 {
						v41 = (v16 | 1u32.wrapping_shl(v15 as u32));
						v44 = v41;
						break 'b13;
					} else {
						v44 = v16;
						break 'b13;
					}
				}
				v45 = any(&v0);
				if v45 {
					v47 = v15.wrapping_add(1u32);
					if v45 {
						v50 = (((v11 as u64)) as *const u32).read_unaligned();
						if ((v47 < v50)) {
							(v15, v16) = (v47, v44);
							continue 'l3;
						} else {
							v26 = v44;
							break 'b4;
						}
					} else {
						v26 = v44;
						break 'b4;
					}
				} else {
					v26 = v44;
					break 'b4;
				}
			}
		} else {
			v26 = 0u32;
			break 'b4;
		}
	}
	return v26;
}

/// `xt_full`, called.
pub(super) unsafe extern "C" fn iedc0047267d84efd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: u32, a6: u32, a7: u32, a8: u32, a9: u32, a10: u32, a11: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v32: R<4>;
	v0 = k;
	v26 = fla((fp as u64).wrapping_add(9728), 296);
	cpy(at((fp as u64).wrapping_add(9728), iota(0), 296), l64(a0), &v0, 176);
	v28 = add64(v26, splat64(200u64 as u64));
	cpy(at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 296), l64(a4), &v0, 56);
	v30 = fla((fp as u64).wrapping_add(19456), 296);
	v31 = add64(splat64(a11 as u64), v30);
	v32 = add64(v31, splat64(0u64 as u64));
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(0u64), iota(0), 296), at((fp as u64).wrapping_add(9728).wrapping_add(0u64), iota(0), 296), &v0, 176);
	cpy(at((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(200u64), iota(0), 296), at((fp as u64).wrapping_add(9728).wrapping_add(200u64), iota(0), 296), &v0, 56);
	stj_u64(v0, a1, |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(176u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, a2, |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(184u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(192u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a5 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(256u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a6 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(260u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a7 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(264u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a8 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(268u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a9 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(272u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u32(v0, splat(a10 as u32), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(276u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(280u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	stj_u64(v0, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(19456).wrapping_add((a11 as u64)).wrapping_add(288u64)).wrapping_add(j as u64 * 296)) as *mut u8);
	return ;
}

/// `rr_of`, called.
pub(super) unsafe extern "C" fn iedc014d03ddf6545(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: u64, a6: u64, a7: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v1: R<2>;
	let mut v11: R<4>;
	let mut v15: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	v1 = k;
	v11 = fla((fp as u64).wrapping_add(1792), 184);
	stj_u64(v1, add64(splat64(a0 as u64), a1), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 184)) as *mut u8);
	v15 = fla((fp as u64).wrapping_add(1800), 184);
	stj_u64(v1, add64(splat64(a2 as u64), a3), |j| (((fp as u64).wrapping_add(1800)).wrapping_add(j as u64 * 184)) as *mut u8);
	v19 = fla((fp as u64).wrapping_add(1808), 184);
	stj_u64(v1, splat64(a5 as u64), |j| (((fp as u64).wrapping_add(1808)).wrapping_add(j as u64 * 184)) as *mut u8);
	v21 = fla((fp as u64).wrapping_add(1816), 184);
	stj_u64(v1, splat64(a6 as u64), |j| (((fp as u64).wrapping_add(1816)).wrapping_add(j as u64 * 184)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(1824), 184);
	stj_u64(v1, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(1824)).wrapping_add(j as u64 * 184)) as *mut u8);
	v25 = ld_u64(((fp as u64).wrapping_add(1800)) as *const u8, iota(0), 184);
	{ let c0: R<4> = add64(v11, splat64(40u64 as u64)); i044155c26c03d0cc(cx, fp.wrapping_add(13824), v1[0], v1[1], v25[0], v25[1], v25[2], v25[3], a4[0], a4[1], a4[2], a4[3], c0[0], c0[1], c0[2], c0[3]) };
	v28 = fla((fp as u64).wrapping_add(7680), 184);
	cpyb((fp as u64).wrapping_add(7680).wrapping_add((a7 as u64)), (fp as u64).wrapping_add(1792), &v1, 184);
	return ;
}

/// `wave_source_scan_items_inner`, called.
pub(super) unsafe extern "C" fn iedcd3d64e9fa4143(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `ch_is_test`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn iedcd58713308ec9a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10_0: uint32x4_t, a10_1: uint32x4_t, a11_0: uint32x4_t, a11_1: uint32x4_t, a11_2: uint32x4_t, a11_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a10 = R([a10_0, a10_1]);
	let a11 = R([a11_0, a11_1, a11_2, a11_3]);
	let mut v5: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v211: u64;
	let mut v47: R<4>;
	let mut v212: u64;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<4>;
	let mut v213: u64;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v101: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: bool;
	let mut v183: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v191: R<2>;
	let mut v184: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v201: R<2>;
	let mut v193: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v202: R<2>;
	let mut v209: R<2>;
	'b5: {
		v5 = k;
		v24 = i2ca24cb9d47d1837(cx, fp.wrapping_add(14336), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a8[0], a8[1], a3[0], a3[1], a4[0], a4[1]);
		v26 = cne_r(v24, splat(2u32 as u32));
		v27 = and_r(v5, v26);
		v28 = ceq_r(v24, splat(1u32 as u32));
		v29 = bic_r(v5, v27);
		v30 = any(&v29);
		if v30 {
			'b8: {
				v32 = { let c0: R<2> = splat(a7 as u32); if5a4b455f4184d59(cx, fp.wrapping_add(14336), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], a8[0], a8[1]) };
				v33 = { let c0: R<2> = splat(a7 as u32); ie8f48e4d3a0ee8f4(cx, fp.wrapping_add(14336), v29[0], v29[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], a8[0], a8[1]) };
				v35 = lda_u32(add64(a1, splat64(428u64 as u64)), v29);
				v38 = eq64(v32, cat_w(v35, R([vdupq_n_u32(0); 2])));
				v39 = and_r(v29, v38);
				v40 = any(&v39);
				if v40 {
					v45 = { let c0: R<2> = splat(a7 as u32); i3c2556354f96313b(cx, fp.wrapping_add(14336), v39[0], v39[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], a8[0], a8[1]) };
					v46 = fla((fp as u64).wrapping_add(12288), 4);
					v211 = (fp as u64).wrapping_add(12288);
					v47 = fla((fp as u64).wrapping_add(12544), 4);
					v212 = (fp as u64).wrapping_add(12544);
					v48 = { let c0: R<2> = splat(a7 as u32); ibf15ef40d13a158e(cx, fp.wrapping_add(14336), v39[0], v39[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], a8[0], a8[1], v45[0], v45[1], v211, v212) };
					v50 = ceq_r(v48, R([vdupq_n_u32(0); 2]));
					v51 = and_r(v39, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v28);
					v53 = orr_r(v27, v51);
					v54 = bic_r(v39, v53);
					v55 = any(&v54);
					if v55 {
						v63 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12288)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v64 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v65 = fla((fp as u64).wrapping_add(12800), 4);
						v213 = (fp as u64).wrapping_add(12800);
						v66 = i472de7c1742b33ae(cx, fp.wrapping_add(14336), v54[0], v54[1], a1[0], a1[1], a1[2], a1[3], v33[0], v33[1], v33[2], v33[3], v45[0], v45[1], v63[0], v63[1], v64[0], v64[1], v213);
						v68 = bsl_r(v54, cne_r(v66, splat(4294967295u32 as u32)), v52);
						v69 = orr_r(v53, v54);
						(v58, v59) = (v69, v68);
						break 'b8;
					} else {
						(v58, v59) = (v53, v52);
						break 'b8;
					}
				} else {
					(v58, v59) = (v27, v28);
					break 'b8;
				}
			}
			v60 = bic_r(v29, v58);
			v61 = any(&v60);
			if v61 {
				v72 = fla((fp as u64).wrapping_add(12544), 4);
				{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v60, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				v74 = fla((fp as u64).wrapping_add(12800), 4);
				v75 = { let c0: R<2> = splat(a7 as u32); i3c2556354f96313b(cx, fp.wrapping_add(14336), v60[0], v60[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], a8[0], a8[1]) };
				{ let v = v75; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v60, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				(v79, v80, v81, v82, v83) = (v60, v59, v58, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				'l11: loop {
					'b16: {
						v84 = any(&v79);
						if v84 {
							v93 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v94 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v96 = clt_r(v93, v94);
							v97 = and_r(v79, v96);
							v98 = any(&v97);
							if v98 {
								'b23: {
									v101 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v102 = fla((fp as u64).wrapping_add(13056), 8);
									v103 = { let c0: R<2> = splat(a7 as u32); i9646c184d3b00891(cx, fp.wrapping_add(14336), v97[0], v97[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], a8[0], a8[1], v101[0], v101[1], v102[0], v102[1], v102[2], v102[3]) };
									v104 = ceq_r(v103, splat(0u32 as u32));
									v107 = orr_r(v104, ceq_r(v103, splat(254u32 as u32)));
									v108 = and_r(v97, v107);
									v109 = bsl_r(v108, splat(if false { u32::MAX } else { 0 }), v80);
									v110 = orr_r(v81, v108);
									v111 = bic_r(v97, v110);
									v112 = any(&v111);
									if v112 {
										'b26: {
											v115 = ceq_r(v103, splat(1u32 as u32));
											v116 = v115;
											v117 = and_r(v111, v116);
											v118 = any(&v117);
											if v118 {
												v124 = ld64n((fp as u64).wrapping_add(13056) as u64);
												v125 = ib0f11a9e51c19e3c(cx, fp.wrapping_add(14336), v117[0], v117[1], a1[0], a1[1], a1[2], a1[3], a3[0], a3[1], a4[0], a4[1], v124[0], v124[1], v124[2], v124[3]);
												v127 = bsl_r(v117, ceq_r(v125, splat(4294967295u32 as u32)), v115);
												v130 = v127;
												break 'b26;
											} else {
												v130 = v115;
												break 'b26;
											}
										}
										v131 = v130;
										v132 = and_r(v111, v131);
										v133 = bsl_r(v132, splat(if true { u32::MAX } else { 0 }), v82);
										v135 = ceq_r(v103, splat(6u32 as u32));
										v136 = and_r(v111, v135);
										v137 = bsl_r(v136, splat(if true { u32::MAX } else { 0 }), v83);
										(v121, v122) = (v133, v137);
										break 'b23;
									} else {
										(v121, v122) = (v82, v83);
										break 'b23;
									}
								}
								if v112 {
									v139 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									{ let v = add_r(v139, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v111, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12544)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
									(v79, v80, v81, v82, v83) = (v111, v109, v110, v121, v122);
									continue 'l11;
								} else {
									(v86, v87, v88, v89) = (v110, v121, v109, v122);
									break 'b16;
								}
							} else {
								(v86, v87, v88, v89) = (v81, v82, v80, v83);
								break 'b16;
							}
						} else {
							(v86, v87, v88, v89) = (v81, v82, v80, v83);
							break 'b16;
						}
					}
					v90 = bic_r(v60, v86);
					v91 = any(&v90);
					if v91 {
						v144 = v87;
						v145 = and_r(v90, v144);
						v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v88);
						v147 = orr_r(v86, v145);
						v148 = bic_r(v90, v147);
						v149 = any(&v148);
						if v149 {
							v153 = lda_u32(add64(a1, splat64(424u64 as u64)), v148);
							v156 = eq64(v32, cat_w(v153, R([vdupq_n_u32(0); 2])));
							v157 = and_r(v148, v156);
							v159 = bsl_r(v157, ceq_r(v89, R([vdupq_n_u32(0); 2])), v146);
							v160 = orr_r(v147, v157);
							v161 = bic_r(v148, v160);
							v162 = any(&v161);
							if v162 {
								'b35: {
									v166 = lda_u32(add64(a1, splat64(420u64 as u64)), v161);
									v168 = eq64(v32, cat_w(v166, R([vdupq_n_u32(0); 2])));
									v169 = v168;
									v170 = bic_r(v161, v169);
									v171 = any(&v170);
									if v171 {
										'b38: {
											v174 = ceq_r(a9, R([vdupq_n_u32(0); 2]));
											v175 = and_r(v89, v174);
											v177 = and_r(v175, ceq_r(a10, R([vdupq_n_u32(0); 2])));
											v178 = v177;
											v179 = bic_r(v170, v178);
											v180 = any(&v179);
											if v180 {
												'b41: {
													v186 = v174;
													v187 = and_r(v179, v186);
													v188 = any(&v187);
													if v188 {
														'b42: {
															v195 = eq64(v33, a11);
															v196 = v195;
															v197 = bic_r(v187, v196);
															v198 = any(&v197);
															if v198 {
																v204 = { let c0: R<2> = splat(a7 as u32); i0cc67c00886797a1(cx, fp.wrapping_add(14336), v197[0], v197[1], a0[0], a0[1], a0[2], a0[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], c0[0], c0[1], v33[0], v33[1], v33[2], v33[3]) };
																v205 = bsl_r(v197, v204, v195);
																v208 = v205;
																break 'b42;
															} else {
																v208 = v195;
																break 'b42;
															}
														}
														v209 = bsl_r(v187, v208, v174);
														v201 = v209;
														break 'b41;
													} else {
														v201 = v174;
														break 'b41;
													}
												}
												v202 = bsl_r(v179, v201, v177);
												v191 = v202;
												break 'b38;
											} else {
												v191 = v177;
												break 'b38;
											}
										}
										v193 = bsl_r(v170, ceq_r(v191, R([vdupq_n_u32(0); 2])), v168);
										v183 = v193;
										break 'b35;
									} else {
										v183 = v168;
										break 'b35;
									}
								}
								v184 = bsl_r(v161, v183, v159);
								v43 = v184;
								break 'b5;
							} else {
								v43 = v159;
								break 'b5;
							}
						} else {
							v43 = v146;
							break 'b5;
						}
					} else {
						v43 = v88;
						break 'b5;
					}
				}
			} else {
				v43 = v59;
				break 'b5;
			}
		} else {
			v43 = v28;
			break 'b5;
		}
	}
	return v43;
}

/// `wave_head_scan_items`'s chunk of every lane.
pub(super) unsafe fn iee6b23fb39a79397(cx: Cx) {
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
	i87e849d4b57b2d28(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `po_free`, called.
pub(super) unsafe extern "C" fn ieeb9c5350fcd4ded(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i53e3d274b8282a1a(cx, fp.wrapping_add(12800), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((fp as u64).wrapping_add(12032), 8);
					{ let o = ld64n((fp as u64).wrapping_add(12032) as u64); st64n((fp as u64).wrapping_add(12032) as u64, bsl_w(v20, splat64((0i64 as i64) as u64), o)); }
					v26 = i475f8bf791389513(cx, fp.wrapping_add(12800), v20[0], v20[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v11, v24[0], v24[1], v24[2], v24[3]);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `rl_col`, called.
pub(super) unsafe extern "C" fn ieedcf983b93db33c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v17: u32;
	let mut v23: u32;
	'b3: {
		v0 = k;
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v17 != 1u32)) {
			v23 = a2;
			break 'b3;
		} else {
			if ((a2 == 0u32)) {
				v23 = 0u32;
				break 'b3;
			} else {
				if ((a2 == 1u32)) {
					v23 = 1u32;
					break 'b3;
				} else {
					v23 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v23;
}

/// `wv_adder`, called.
pub(super) unsafe extern "C" fn ieeec6ce514dff585(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v9: u32;
	let mut v13: u32;
	let mut v15: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v32: R<2>;
	let mut v55: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	v13 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
	v15 = add_r(splat(v13 as u32), mul_r(splat(4u32 as u32), a1));
	v18 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v15), 1);
	v19 = add_r(v18, splat(24u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v19), 1);
	(v24, v25, v26, v27) = (v1, 0u32, splat(v9 as u32), v5);
	'l1: loop {
		'b6: {
			v28 = any(&v24);
			if v28 {
				v36 = cle_r(splat(v25 as u32), v22);
				v37 = and_r(v24, v36);
				v38 = any(&v37);
				if v38 {
					v41 = if74594e327578f6f(cx, fp.wrapping_add(2048), v37[0], v37[1], a0, a1[0], a1[1], v25);
					v42 = add_r(v41, splat(24u32 as u32));
					v45 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v37, v42), 1);
					v47 = ceq_r(v45, a2);
					v48 = and_r(v37, v47);
					v49 = bsl_r(v48, v41, v26);
					v50 = orr_r(v27, v48);
					v51 = bic_r(v37, v50);
					v52 = any(&v51);
					if v52 {
						v55 = v25.wrapping_add(1u32);
						(v24, v25, v26, v27) = (v51, v55, v49, v50);
						continue 'l1;
					} else {
						(v30, v31) = (v50, v49);
						break 'b6;
					}
				} else {
					(v30, v31) = (v27, v26);
					break 'b6;
				}
			} else {
				(v30, v31) = (v27, v26);
				break 'b6;
			}
		}
		v32 = bic_r(v1, v30);
		return bsl_r(v32, splat(4294967295u32 as u32), v31);
	}
}

/// `atoms_place`, called.
pub(super) unsafe extern "C" fn ieef9513ed49e73e1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v9: R<2>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u32;
	let mut v23: i64;
	let mut v26: i32;
	let mut v30: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u64;
	let mut v43: u32;
	let mut v46: u64;
	let mut v47: R<2>;
	let mut v48: u32;
	let mut v52: R<2>;
	let mut v53: u32;
	let mut v49: u64;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: u32;
	let mut v62: u32;
	let mut v80: u32;
	let mut v83: u64;
	let mut v88: u64;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v73: u32;
	'b4: {
		v3 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v18 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = v18.wrapping_add(80u32);
		v23 = (((v20 & ((!7u32)))) as i64);
		v26 = (((v19.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v30 = (v23.wrapping_add((((v26 as i64)).wrapping_mul((8i64 as i64)))) as u32);
		v34 = (((v19.wrapping_add(((v18.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v36 = (((a2 as u32)) & v34);
		v38 = ((v34 as u64)).wrapping_add(1u64);
		v43 = (((v19.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v36)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			(v46, v47, v48) = (0u64, v9, v36);
			'l3: loop {
				'b9: {
					v49 = v46.wrapping_add(1u64);
					if ((v49 >= v38)) {
						v59 = orr_r(v47, v3);
						(v64, v65) = (v59, v48);
						break 'b9;
					} else {
						v62 = (v48.wrapping_add(1u32) & v34);
						(v64, v65) = (v47, v62);
						break 'b9;
					}
				}
				v66 = bic_r(v3, v64);
				v67 = any(&v66);
				if v67 {
					v73 = (((v19.wrapping_add(((v30.wrapping_add(8u32.wrapping_mul(v65)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v73 != 0u32)) {
						(v46, v47, v48) = (v49, v64, v65);
						continue 'l3;
					} else {
						(v52, v53) = (v64, v65);
						break 'b4;
					}
				} else {
					(v52, v53) = (v64, v65);
					break 'b4;
				}
			}
		} else {
			(v52, v53) = (v9, v36);
			break 'b4;
		}
	}
	v54 = bic_r(v3, v52);
	v55 = any(&v54);
	if v55 {
		v80 = v30.wrapping_add(8u32.wrapping_mul(v53));
		v83 = v19.wrapping_add(((v80.wrapping_add(4u32) as u64)));
		(((v83 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
		v88 = v19.wrapping_add(((v80 as u64)));
		(((v88 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
		return ;
	} else {
		return ;
	}
}

/// `probe_order`, called.
pub(super) unsafe extern "C" fn ieefaba0c25e07ca2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v7: R<2>;
	let mut v10: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v76: R<4>;
	let mut v79: R<2>;
	let mut v83: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v110: bool;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v195: R<2>;
	let mut v196: u32;
	let mut v197: R<4>;
	let mut v191: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v139: bool;
	let mut v198: bool;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v200: R<4>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v134: R<2>;
	let mut v174: R<4>;
	let mut v175: R<4>;
	let mut v177: R<2>;
	let mut v180: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v220: R<4>;
	let mut v224: R<4>;
	let mut v203: R<4>;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v340: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v227: u32;
	let mut v234: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v186: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v236: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v365: bool;
	let mut v247: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v252: bool;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: bool;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v378: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v384: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v281: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v268: R<2>;
	let mut v289: bool;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v297: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: bool;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v307: R<2>;
	let mut v312: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v321: R<2>;
	let mut v323: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v332: R<2>;
	v7 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v27 = (l64(a0)[first(&v7) & 7] as u64);
	v29 = eq64(a0, splat64(v27 as u64));
	v30 = bic_r(v7, v29);
	v31 = (l64(a1)[first(&v7) & 7] as u64);
	v33 = eq64(a1, splat64(v31 as u64));
	v34 = bic_r(v7, v33);
	v35 = orr_r(v30, v34);
	v36 = any(&v35);
	if v36 {
		'b6: {
			v39 = lda_u64(add64(a0, splat64(184u64 as u64)), v7);
			v40 = a1;
			v42 = sub64(v40, v39);
			v44 = lo::<2, 4>(({ let w0 = l64(v42); let w1 = l64(splat64((1i64 as i64) as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)) / ((w1[j] as i64))) as u64); j += 1; } _o }) }));
			v45 = add_r(v44, splat(40u32 as u32));
			v49 = lda_u32_o(add64(v39, cat_w(add_r(v45, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
			v50 = add_r(v44, splat(56u32 as u32));
			v54 = lda_u32_o(add64(v39, cat_w(add_r(v50, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
			v55 = add64(a0, splat64(340u64 as u64));
			v58 = cat_w(and_r(v45, splat(((!3u32)) as u32)), R([vdupq_n_u32(0); 2]));
			v61 = lda_u32_o(add64(v39, cat_w(v45, R([vdupq_n_u32(0); 2]))), v7);
			sta_u32(v55, v7, (lo::<2, 4>(add64(v58, mul64(sx64(v61), splat64((4i64 as i64) as u64))))));
			v68 = cne_r(v54, splat(0u32 as u32));
			v69 = and_r(v7, v68);
			v70 = any(&v69);
			if v70 {
				v76 = cat_w(and_r(v50, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
				v79 = lda_u32_o(add64(v39, cat_w(v50, R([vdupq_n_u32(0); 2]))), v69);
				v83 = lo::<2, 4>(add64(v76, mul64(sx64(v79), splat64((8i64 as i64) as u64))));
				(v108, v109) = (v69, splat(0u32 as u32));
				'l5: loop {
					'b13: {
						v110 = any(&v108);
						if v110 {
							'b16: {
								v112 = clt_r(v109, v54);
								v113 = v112;
								v114 = and_r(v108, v113);
								v115 = any(&v114);
								if v115 {
									v122 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v109)), R([vdupq_n_u32(0); 2]))), v114);
									v123 = i3ca84a5b48307990(cx, fp.wrapping_add(4608), v114[0], v114[1], a0[0], a0[1], a0[2], a0[3], 0u32);
									v125 = bsl_r(v114, lt64s(v122, v123), v112);
									v128 = v125;
									break 'b16;
								} else {
									v128 = v112;
									break 'b16;
								}
							}
							v129 = v128;
							v130 = and_r(v108, v129);
							v131 = any(&v130);
							if v131 {
								v134 = bsl_r(v130, add_r(v109, splat(1u32 as u32)), v109);
								(v108, v109) = (v130, v134);
								continue 'l5;
							} else {
								(v137, v138) = (v69, v109);
								break 'b13;
							}
						} else {
							(v137, v138) = (v69, v109);
							break 'b13;
						}
					}
					'l13: loop {
						'b27: {
							v139 = any(&v137);
							if v139 {
								'b32: {
									v164 = clt_r(v138, v54);
									v165 = v164;
									v166 = and_r(v137, v165);
									v167 = any(&v166);
									if v167 {
										v174 = lda_u64(add64(v39, cat_w(add_r(v83, mul_r(splat(8u32 as u32), v138)), R([vdupq_n_u32(0); 2]))), v166);
										v175 = i3ca84a5b48307990(cx, fp.wrapping_add(4608), v166[0], v166[1], a0[0], a0[1], a0[2], a0[3], 0u32);
										v177 = bsl_r(v166, eq64(v174, v175), v164);
										v180 = v177;
										break 'b32;
									} else {
										v180 = v164;
										break 'b32;
									}
								}
								v181 = v180;
								v182 = and_r(v137, v181);
								v183 = any(&v182);
								if v183 {
									v186 = bsl_r(v182, add_r(v138, splat(1u32 as u32)), v138);
									(v137, v138) = (v182, v186);
									continue 'l13;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						}
						v142 = cgt_r(v109, splat(0u32 as u32));
						v143 = bic_r(v69, v142);
						v147 = mul64(cat_w(bsl_r(v143, splat(0u32 as u32), sub_r(v109, splat(1u32 as u32))), R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v149 = mul64(cat_w(v138, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
						v150 = cat_w(v49, R([vdupq_n_u32(0); 2]));
						v152 = lt64(v147, v150);
						v153 = bic_r(v69, v152);
						v156 = bsl_r(v69, bsl_r(v153, v49, (lo::<2, 4>(v147))), splat(0u32 as u32));
						v158 = lt64(v149, v150);
						v159 = bic_r(v69, v158);
						v162 = bsl_r(v69, bsl_r(v159, v49, (lo::<2, 4>(v149))), v49);
						(v86, v87) = (v162, v156);
						break 'b6;
					}
				}
			} else {
				(v86, v87) = (v49, splat(0u32 as u32));
				break 'b6;
			}
		}
		'b15: {
			v89 = lda_u32_o(add64(a1, splat64(0u64 as u64)), v7);
			v90 = add_r(v44, splat(72u32 as u32));
			v94 = lda_u32_o(add64(v39, cat_w(add_r(v90, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
			v95 = cne_r(v94, splat(0u32 as u32));
			v97 = and_r(v95, cle_r(v86, v94));
			v98 = v97;
			v99 = and_r(v7, v98);
			v100 = add64(a0, splat64(304u64 as u64));
			v101 = lda_u32(v100, v99);
			v104 = and_r(v97, cge_r(v101, v89));
			v105 = and_r(v7, v104);
			v106 = any(&v105);
			if v106 {
				(v195, v196, v197) = (v105, 0u32, splat64(2685821657736338717u64 as u64));
				'l14: loop {
					'b30: {
						v198 = any(&v195);
						if v198 {
							v215 = clt_r(splat(v196 as u32), v89);
							v216 = and_r(v195, v215);
							v217 = any(&v216);
							if v217 {
								v220 = i3ca84a5b48307990(cx, fp.wrapping_add(4608), v216[0], v216[1], a0[0], a0[1], a0[2], a0[3], v196);
								v224 = bsl_w(v216, mul64(eor_r(v197, v220), splat64(15485907386658061715u64 as u64)), v197);
								if v217 {
									v227 = v196.wrapping_add(1u32);
									(v195, v196, v197) = (v216, v227, v224);
									continue 'l14;
								} else {
									v200 = v224;
									break 'b30;
								}
							} else {
								v200 = v197;
								break 'b30;
							}
						} else {
							v200 = v197;
							break 'b30;
						}
					}
					v203 = cat_w(and_r(v90, splat(((!0u32)) as u32)), R([vdupq_n_u32(0); 2]));
					v206 = lda_u32_o(add64(v39, cat_w(v90, R([vdupq_n_u32(0); 2]))), v105);
					v210 = lo::<2, 4>(add64(v203, mul64(sx64(v206), splat64((1i64 as i64) as u64))));
					v212 = lo::<2, 4>(shr64(v200, (56u64 as u32) % 64));
					(v230, v231, v232, v233) = (v105, v87, v86, v10);
					'l35: loop {
						'b47: {
							v234 = any(&v230);
							if v234 {
								v239 = clt_r(v231, v86);
								v240 = and_r(v230, v239);
								v241 = any(&v240);
								if v241 {
									'b57: {
										v247 = lda_u8(add64(v39, cat_w(add_r(v210, v231), R([vdupq_n_u32(0); 2]))), v240);
										v249 = ceq_r(v247, v212);
										v250 = v249;
										v251 = and_r(v240, v250);
										v252 = any(&v251);
										if v252 {
											v255 = i8284a7dd5ef7f1d8(cx, fp.wrapping_add(4608), v251[0], v251[1], a0[0], a0[1], a0[2], a0[3], v231[0], v231[1], v89[0], v89[1]);
											v257 = bsl_r(v251, ceq_r(v255, splat((0i64 as i32) as u32)), v249);
											v260 = v257;
											break 'b57;
										} else {
											v260 = v249;
											break 'b57;
										}
									}
									v261 = v260;
									v262 = and_r(v240, v261);
									v263 = bsl_r(v262, v231, v232);
									v264 = orr_r(v233, v262);
									v265 = bic_r(v240, v264);
									v266 = any(&v265);
									if v266 {
										v268 = add_r(v231, splat(1u32 as u32));
										(v230, v231, v232, v233) = (v265, v268, v263, v264);
										continue 'l35;
									} else {
										v236 = v263;
										break 'b47;
									}
								} else {
									v236 = v232;
									break 'b47;
								}
							} else {
								v236 = v232;
								break 'b47;
							}
						}
						if v106 {
							'b64: {
								v272 = clt_r(v236, v86);
								v273 = and_r(v105, v272);
								v274 = any(&v273);
								if v274 {
									v277 = add_r(v236, splat(1u32 as u32));
									v278 = bsl_r(v273, v277, v236);
									(v287, v288) = (v273, v278);
									'l63: loop {
										'b71: {
											v289 = any(&v287);
											if v289 {
												v291 = clt_r(v288, v86);
												v292 = v291;
												v293 = and_r(v287, v292);
												v297 = lda_u8(add64(v39, cat_w(add_r(v210, v288), R([vdupq_n_u32(0); 2]))), v293);
												v301 = and_r(v291, ceq_r(v297, v212));
												v302 = and_r(v287, v301);
												v303 = any(&v302);
												if v303 {
													v307 = bsl_r(v302, add_r(v288, splat(1u32 as u32)), v288);
													(v287, v288) = (v302, v307);
													continue 'l63;
												} else {
													(v310, v311) = (v273, v288);
													break 'b71;
												}
											} else {
												(v310, v311) = (v273, v288);
												break 'b71;
											}
										}
										'l71: loop {
											v312 = any(&v310);
											if v312 {
												'b76: {
													v314 = cgt_r(v311, v277);
													v315 = v314;
													v316 = and_r(v310, v315);
													v317 = any(&v316);
													if v317 {
														v321 = { let c0: R<2> = sub_r(v311, splat(1u32 as u32)); i8284a7dd5ef7f1d8(cx, fp.wrapping_add(4608), v316[0], v316[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1], v89[0], v89[1]) };
														v323 = bsl_r(v316, cne_r(v321, splat((0i64 as i32) as u32)), v314);
														v326 = v323;
														break 'b76;
													} else {
														v326 = v314;
														break 'b76;
													}
												}
												v327 = v326;
												v328 = and_r(v310, v327);
												v329 = any(&v328);
												if v329 {
													v332 = bsl_r(v328, sub_r(v311, splat(1u32 as u32)), v311);
													(v310, v311) = (v328, v332);
													continue 'l71;
												} else {
													v281 = v311;
													break 'b64;
												}
											} else {
												v281 = v311;
												break 'b64;
											}
										}
									}
								} else {
									v281 = v236;
									break 'b64;
								}
							}
							sta_u32(add64(a0, splat64(328u64 as u64)), v105, v236);
							sta_u32(add64(a0, splat64(332u64 as u64)), v105, v281);
							v191 = v105;
							break 'b15;
						} else {
							v191 = v10;
							break 'b15;
						}
					}
				}
			} else {
				v191 = v10;
				break 'b15;
			}
		}
		v192 = bic_r(v7, v191);
		v193 = any(&v192);
		if v193 {
			(v337, v338, v339) = (v192, v87, v86);
			'l31: loop {
				'b44: {
					v340 = any(&v337);
					if v340 {
						v343 = clt_r(v338, v339);
						v344 = and_r(v337, v343);
						v345 = any(&v344);
						if v345 {
							v350 = add_r(v338, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(v339, v338).0[r], vdupq_n_s32(-(((1u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
							v351 = lda_u32(v100, v344);
							v352 = i8284a7dd5ef7f1d8(cx, fp.wrapping_add(4608), v344[0], v344[1], a0[0], a0[1], a0[2], a0[3], v350[0], v350[1], v351[0], v351[1]);
							v354 = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v352.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) });
							v355 = and_r(v344, v354);
							v356 = bic_r(v344, v354);
							v358 = bsl_r(v355, add_r(v350, splat(1u32 as u32)), v338);
							v359 = bsl_r(v356, v350, v339);
							v360 = bic_r(v344, v191);
							(v337, v338, v339) = (v360, v358, v359);
							continue 'l31;
						} else {
							(v363, v364) = (v192, v338);
							break 'b44;
						}
					} else {
						(v363, v364) = (v192, v338);
						break 'b44;
					}
				}
				'l44: loop {
					'b56: {
						v365 = any(&v363);
						if v365 {
							'b60: {
								v372 = clt_r(v364, v49);
								v373 = v372;
								v374 = and_r(v363, v373);
								v375 = any(&v374);
								if v375 {
									v378 = lda_u32(v100, v374);
									v379 = i8284a7dd5ef7f1d8(cx, fp.wrapping_add(4608), v374[0], v374[1], a0[0], a0[1], a0[2], a0[3], v364[0], v364[1], v378[0], v378[1]);
									v381 = bsl_r(v374, ceq_r(v379, splat((0i64 as i32) as u32)), v372);
									v384 = v381;
									break 'b60;
								} else {
									v384 = v372;
									break 'b60;
								}
							}
							v385 = v384;
							v386 = and_r(v363, v385);
							v387 = any(&v386);
							if v387 {
								v390 = bsl_r(v386, add_r(v364, splat(1u32 as u32)), v364);
								v391 = bic_r(v386, v191);
								(v363, v364) = (v391, v390);
								continue 'l44;
							} else {
								break 'b56;
							}
						} else {
							break 'b56;
						}
					}
					sta_u32(add64(a0, splat64(328u64 as u64)), v192, v338);
					sta_u32(add64(a0, splat64(332u64 as u64)), v192, v364);
					return ;
				}
			}
		} else {
			return ;
		}
	} else {
		i08263d181d9902d3(cx, fp.wrapping_add(0), v7[0], v7[1], v27, v31);
		return ;
	}
}

/// `ch_step_term`, called.
pub(super) unsafe extern "C" fn ief193da2587506fd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	'b3: {
		v1 = k;
		v11 = i7d87085e27a2d167(cx, fp.wrapping_add(9216), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a3[2], a3[3], a4[0], a4[1], a5[0], a5[1]);
		sta_u64_o(a6, v1, splat64((0i64 as i64) as u64));
		v14 = ceq_r(v11, splat(4294967295u32 as u32));
		v15 = bic_r(v1, v14);
		v16 = any(&v15);
		if v16 {
			v19 = { let c0: R<4> = cat_w(v11, R([vdupq_n_u32(0); 2])); if618431f8f56b4a1(cx, fp.wrapping_add(9216), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], c0[0], c0[1], c0[2], c0[3], a6[0], a6[1], a6[2], a6[3]) };
			v20 = bsl_r(v15, v19, splat(0u32 as u32));
			v23 = v20;
			break 'b3;
		} else {
			v23 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v23;
}

/// `fx_wants`, called.
pub(super) unsafe extern "C" fn ief2e172a2250b6f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v12 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		if ((v12 == 0u32)) {
			v20 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			if ((v12 == 1u32)) {
				v22 = ceq_r(a2, R([vdupq_n_u32(0); 2]));
				v24 = orr_r(v22, splat(if ((v14 != 1u32)) { u32::MAX } else { 0 }));
				v26 = orr_r(v24, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
				v20 = v26;
				break 'b3;
			} else {
				v29 = and_r(a2, splat(if ((v14 == 2u32)) { u32::MAX } else { 0 }));
				v31 = and_r(v29, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcgtq_s32(vreinterpretq_s32_u32(a1.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }));
				v20 = v31;
				break 'b3;
			}
		}
	}
	return v20;
}

/// `ch_pv_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ief3f63e2ae19fd7e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<4>;
	let mut v89: R<2>;
	let mut v93: R<2>;
	let mut v96: R<4>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<2>;
	let mut v170: R<4>;
	let mut v171: R<2>;
	'b5: {
		v3 = k;
		v23 = (l64(a0)[first(&v3) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v3, v25);
		v27 = (l64(a1)[first(&v3) & 7] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v3, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v3) & 7] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a2, splat64(28u64 as u64));
				v40 = lda_u32(v39, v3);
				v41 = ceq_r(v40, splat(2u32 as u32));
				v42 = v41;
				v43 = and_r(v3, v42);
				v44 = any(&v43);
				if v44 {
					v51 = lda_u32(add64(a2, splat64(32u64 as u64)), v43);
					v55 = lda_u32_o(add64(a1, cat_w(add_r(v51, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v43);
					v57 = bsl_r(v43, cne_r(v55, splat(0u32 as u32)), v41);
					v60 = v57;
					break 'b6;
				} else {
					v60 = v41;
					break 'b6;
				}
			}
			v61 = v60;
			v62 = and_r(v3, v61);
			v63 = add64(a2, splat64(52u64 as u64));
			v64 = lda_u32(v63, v62);
			v67 = and_r(v60, cne_r(v64, splat(1u32 as u32)));
			v68 = and_r(v3, v67);
			v70 = ceq_r(a3, splat(0u32 as u32));
			v71 = and_r(v68, v70);
			v72 = bic_r(v68, v71);
			v74 = bsl_r(v72, sub_r(a3, splat(1u32 as u32)), a3);
			v75 = bic_r(v3, v71);
			v76 = any(&v75);
			if v76 {
				v78 = lda_u32(v63, v75);
				v80 = ceq_r(v78, splat(2u32 as u32));
				v81 = and_r(v75, v80);
				v82 = bsl_r(v81, splat(4294967295u32 as u32), splat(4294967294u32 as u32));
				v83 = orr_r(v71, v81);
				v84 = bic_r(v75, v83);
				v85 = any(&v84);
				if v85 {
					v88 = add64(a2, splat64(32u64 as u64));
					v89 = lda_u32(v88, v84);
					v93 = lda_u32_o(add64(a1, cat_w(add_r(v89, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v84);
					v96 = cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v93, splat(1008u32 as u32)).0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2]));
					v97 = lda_u64(a2, v84);
					v98 = add64(a2, splat64(8u64 as u64));
					v99 = lda_u64(v98, v84);
					v100 = { let c0: R<2> = splat(if true { u32::MAX } else { 0 }); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); i5faa0c8780b5e68e(cx, fp.wrapping_add(10752), v84[0], v84[1], a0[0], a0[1], a0[2], a0[3], v97[0], v97[1], v97[2], v97[3], v99[0], v99[1], v99[2], v99[3], c0[0], c0[1], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
					(v103, v104, v105, v106, v107) = (v84, v100, v83, v74, v82);
					'l11: loop {
						'b16: {
							v108 = any(&v103);
							if v108 {
								v116 = cne_r(v104, splat(4294967295u32 as u32));
								v117 = and_r(v103, v116);
								v118 = any(&v117);
								if v118 {
									'b21: {
										v121 = lda_u32(v39, v117);
										v122 = lda_u32(v88, v117);
										v123 = i5c6bf4ecc05917a5(cx, fp.wrapping_add(10752), v117[0], v117[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v121[0], v121[1], v122[0], v122[1], v104[0], v104[1]);
										v124 = ceq_r(v123, R([vdupq_n_u32(0); 2]));
										v125 = v124;
										v126 = bic_r(v117, v125);
										v127 = any(&v126);
										if v127 {
											'b22: {
												v130 = lda_u32(v63, v126);
												v131 = ceq_r(v130, splat(1u32 as u32));
												v132 = v131;
												v133 = and_r(v126, v132);
												v134 = any(&v133);
												if v134 {
													v155 = lda_u32(add64(a0, splat64(180u64 as u64)), v133);
													v156 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(18432), v133[0], v133[1], a0[0], a0[1], a0[2], a0[3], v155[0], v155[1], v104[0], v104[1], c0[0], c0[1]) };
													v158 = bsl_r(v133, eq64(v156, v96), v131);
													v161 = v158;
													break 'b22;
												} else {
													v161 = v131;
													break 'b22;
												}
											}
											v162 = bsl_r(v126, v161, v124);
											v137 = v162;
											break 'b21;
										} else {
											v137 = v124;
											break 'b21;
										}
									}
									v138 = v137;
									v139 = and_r(v117, v138);
									v140 = bic_r(v117, v139);
									v141 = bic_r(v140, v105);
									v143 = ceq_r(v106, splat(0u32 as u32));
									v144 = and_r(v141, v143);
									v145 = bsl_r(v144, v104, v107);
									v146 = orr_r(v105, v144);
									v147 = bic_r(v141, v139);
									v148 = bic_r(v147, v146);
									v150 = bsl_r(v148, sub_r(v106, splat(1u32 as u32)), v106);
									v151 = bic_r(v117, v146);
									v152 = any(&v151);
									if v152 {
										v164 = lda_u64(a2, v151);
										v165 = lda_u64(v98, v151);
										v166 = add64(a0, splat64(180u64 as u64));
										v167 = lda_u32(v166, v151);
										v168 = { let c0: R<2> = splat(2u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(18432), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], v167[0], v167[1], v104[0], v104[1], c0[0], c0[1]) };
										v169 = lda_u32(v166, v151);
										v170 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(18432), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], v169[0], v169[1], v104[0], v104[1], c0[0], c0[1]) };
										v171 = { let c0: R<2> = splat(if false { u32::MAX } else { 0 }); i5faa0c8780b5e68e(cx, fp.wrapping_add(10752), v151[0], v151[1], a0[0], a0[1], a0[2], a0[3], v164[0], v164[1], v164[2], v164[3], v165[0], v165[1], v165[2], v165[3], c0[0], c0[1], v168[0], v168[1], v168[2], v168[3], v170[0], v170[1], v170[2], v170[3]) };
										(v103, v104, v105, v106, v107) = (v151, v171, v146, v150, v145);
										continue 'l11;
									} else {
										(v110, v111) = (v146, v145);
										break 'b16;
									}
								} else {
									(v110, v111) = (v105, v107);
									break 'b16;
								}
							} else {
								(v110, v111) = (v105, v107);
								break 'b16;
							}
						}
						v112 = bic_r(v84, v110);
						v113 = bsl_r(v112, splat(4294967295u32 as u32), v111);
						v48 = v113;
						break 'b5;
					}
				} else {
					v48 = v82;
					break 'b5;
				}
			} else {
				v48 = splat(4294967294u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i697024119d56a2b1(cx, fp.wrapping_add(0), v3[0], v3[1], v23, v27, v32, a3[0], a3[1]);
			v48 = v46;
			break 'b5;
		}
	}
	return v48;
}

/// `layer_get`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ief75dd37d7f8eca2(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: i64;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v93: R<4>;
	let mut v95: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v101: R<4>;
	let mut v102: R<4>;
	'b5: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v16 = (l64(a0)[first(&v2) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v2, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v23 = lda_u64(add64(a0, splat64(72u64 as u64)), v2);
				v25 = ne64(v23, splat64(0u64 as u64));
				v26 = and_r(v2, v25);
				v27 = any(&v26);
				if v27 {
					{ let mut b = bits(&v26); if b != 0 { let a = l64(v23); let xs = words2(splat(1u32 as u32));  while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed); } } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			'b9: {
				v37 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v2), R([vdupq_n_u32(0); 2]));
				v38 = v37;
				v39 = and_r(v2, v38);
				v40 = any(&v39);
				if v40 {
					v42 = lda_u64(a0, v39);
					v44 = lda_u32(add64(a0, splat64(44u64 as u64)), v39);
					v46 = { let c0: R<2> = sub_r(a1, v44); i8cfc09f404f41556(cx, fp.wrapping_add(3584), v39[0], v39[1], v42[0], v42[1], v42[2], v42[3], c0[0], c0[1], a2[0], a2[1]) };
					(v49, v50) = (v39, v46);
					break 'b9;
				} else {
					(v49, v50) = (v6, splat64(v11 as u64));
					break 'b9;
				}
			}
			v51 = bic_r(v2, v49);
			v52 = any(&v51);
			if v52 {
				'b14: {
					v54 = add64(a0, splat64(32u64 as u64));
					v55 = lda_u64(v54, v51);
					v57 = eq64(v55, splat64(0u64 as u64));
					v58 = and_r(v51, v57);
					v59 = any(&v58);
					if v59 {
						v62 = lda_u64(a0, v58);
						v63 = i7a5619d6731fdf73(cx, fp.wrapping_add(5120), v58[0], v58[1], v62[0], v62[1], v62[2], v62[3], 0u32, a1[0], a1[1], a2[0], a2[1], 0u64);
						v65 = bsl_w(v58, v63, v50);
						v66 = orr_r(v49, v58);
						(v69, v70) = (v66, v65);
						break 'b14;
					} else {
						(v69, v70) = (v49, v50);
						break 'b14;
					}
				}
				v71 = bic_r(v51, v69);
				v72 = any(&v71);
				if v72 {
					'b19: {
						v75 = lda_u32(add64(a0, splat64(40u64 as u64)), v71);
						v77 = ceq_r(v75, splat(2u32 as u32));
						v78 = and_r(v71, v77);
						v79 = bic_r(v71, v77);
						v80 = any(&v78);
						if v80 {
							v83 = lda_u64(v54, v78);
							v85 = lda_u32(add64(a0, splat64(44u64 as u64)), v78);
							v87 = { let c0: R<2> = sub_r(a1, v85); id2ca95fc307b8424(cx, fp.wrapping_add(3584), v78[0], v78[1], v83[0], v83[1], v83[2], v83[3], c0[0], c0[1], a2[0], a2[1]) };
							v90 = v87;
							break 'b19;
						} else {
							v90 = splat64(v11 as u64);
							break 'b19;
						}
					}
					'b22: {
						v91 = any(&v79);
						if v91 {
							v93 = lda_u64(v54, v79);
							v95 = lda_u32(add64(a0, splat64(44u64 as u64)), v79);
							v97 = { let c0: R<2> = sub_r(a1, v95); i484da4262ba3fe88(cx, fp.wrapping_add(3584), v79[0], v79[1], v93[0], v93[1], v93[2], v93[3], c0[0], c0[1], a2[0], a2[1]) };
							v98 = bsl_w(v79, v97, v90);
							v101 = v98;
							break 'b22;
						} else {
							v101 = v90;
							break 'b22;
						}
					}
					v102 = bsl_w(v71, v101, v70);
					v31 = v102;
					break 'b5;
				} else {
					v31 = v70;
					break 'b5;
				}
			} else {
				v31 = v50;
				break 'b5;
			}
		} else {
			v29 = i66598410ebdce7f2(cx, fp.wrapping_add(0), v2[0], v2[1], v16, a1[0], a1[1], a2[0], a2[1]);
			v31 = v29;
			break 'b5;
		}
	}
	return v31;
}

/// `clif_f17_end_stated`, called.
pub(super) unsafe extern "C" fn ief874a4e52d88a37(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	'b3: {
		v1 = k;
		v10 = i68f878073d18c831(cx, fp.wrapping_add(1536), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
		v11 = ia5cb58a73e8dcb0e(cx, fp.wrapping_add(3584), v1[0], v1[1], a0, a1, a2, a3[0], a3[1]);
		v12 = lo::<2, 4>(v11);
		v14 = ceq_r(v12, splat(4294967295u32 as u32));
		v15 = and_r(v1, v14);
		v16 = bic_r(v1, v15);
		v17 = any(&v16);
		if v17 {
			v21 = { let c0: R<2> = (lo::<2, 4>(shr64(v11, (32u64 as u32) % 64))); i84257d2f564981d7(cx, fp.wrapping_add(3584), v16[0], v16[1], a0, a1, a2, c0[0], c0[1], v12[0], v12[1], 2u32, 3u32, a3[0], a3[1]) };
			v22 = bsl_r(v16, v21, splat(0u32 as u32));
			v25 = v22;
			break 'b3;
		} else {
			v25 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return add_r(v10, v25);
}

/// `ch_parts_chains`, called.
pub(super) unsafe extern "C" fn ief9b8be2c3e0c308(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: u32;
	let mut v27: u32;
	let mut v14: u32;
	let mut v18: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v25: bool;
	let mut v31: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				v14 = a1.wrapping_add(184u32.wrapping_mul(v11));
				v18 = (((a0.wrapping_add(((v14.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
				v22 = (((a0.wrapping_add(((v14.wrapping_add(36u32) as u64))) as u64)) as *const u32).read_unaligned();
				v24 = v12.wrapping_add(v18.wrapping_add(v22));
				v25 = any(&v0);
				if v25 {
					v31 = v11.wrapping_add(1u32);
					if v25 {
						if ((v31 < a2)) {
							(v11, v12) = (v31, v24);
							continue 'l3;
						} else {
							v27 = v24;
							break 'b4;
						}
					} else {
						v27 = v24;
						break 'b4;
					}
				} else {
					v27 = v24;
					break 'b4;
				}
			}
		} else {
			v27 = 0u32;
			break 'b4;
		}
	}
	return v27;
}

/// `consolidate_encwords_items_n`, called.
pub(super) unsafe extern "C" fn iefa0490c9e1b2858(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v37: u64;
	let mut v38: u64;
	let mut v42: u64;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u64;
	let mut v50: u32;
	let mut v56: u32;
	let mut v61: u32;
	'b3: {
		v3 = k;
		v14 = (fp as u64).wrapping_add(7424);
		v15 = (fp as u64).wrapping_add(52736);
		i5e64a34832f4e649(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true, v14.wrapping_sub(v15));
		v19 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v20 = a1.wrapping_add(4u64);
		v21 = (((v20 as u64)) as *const u32).read_unaligned();
		v22 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v21);
		v23 = (fp as u64).wrapping_add(21248);
		v24 = (fp as u64).wrapping_add(35840);
		i155a4e818b410361(cx, fp.wrapping_add(32768), v3[0], v3[1], v22, v19, v23.wrapping_sub(v24));
		v27 = (((v20 as u64)) as *const u32).read_unaligned();
		v28 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v27);
		v30 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v30);
		v32 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v34 = (((v32 as u64)) as *const u64).read_unaligned();
		v36 = (((v34.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (fp as u64).wrapping_add(28928);
		v38 = (fp as u64).wrapping_add(46592);
		if2c714872097bb09(cx, fp.wrapping_add(32768), v3[0], v3[1], v31, v14, v36, v37.wrapping_sub(v38));
		v42 = (((v37.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v44 = (((v37.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v37.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v23 as u64) as *const u8, (v32 as u64) as *mut u8, 64);
		v48 = (((v32 as u64)) as *const u64).read_unaligned();
		v50 = (((v48.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v50 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			if ((v46 != 0u32)) {
				v61 = (((v42.wrapping_add(((v44.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v56 = v61;
				break 'b3;
			} else {
				v56 = 0u32;
				break 'b3;
			}
		}
	}
	return v56;
}

/// `merge_xpasses_again_inner`, called.
pub(super) unsafe extern "C" fn iefb5d28562b640c6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = (*cx.argv.add(4) as *const u64).read_unaligned();
	let a5: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a6: u64 = (*cx.argv.add(6) as *const u64).read_unaligned();
	let a7: u64 = (*cx.argv.add(7) as *const u64).read_unaligned();
	let a8: u64 = (*cx.argv.add(8) as *const u64).read_unaligned();
	let a9: u64 = (*cx.argv.add(9) as *const u64).read_unaligned();
	let a10: u64 = (*cx.argv.add(10) as *const u64).read_unaligned();
	let a11: u64 = (*cx.argv.add(11) as *const u64).read_unaligned();
	let a12: u64 = (*cx.argv.add(12) as *const u64).read_unaligned();
	let a13: u64 = (*cx.argv.add(13) as *const u64).read_unaligned();
	let a14: u64 = (*cx.argv.add(14) as *const u64).read_unaligned();
	let a15: u64 = (*cx.argv.add(15) as *const u64).read_unaligned();
	let a16: u64 = (*cx.argv.add(16) as *const u64).read_unaligned();
	let a17: u64 = (*cx.argv.add(17) as *const u64).read_unaligned();
	let a18: u64 = (*cx.argv.add(18) as *const u64).read_unaligned();
	let a19: u64 = (*cx.argv.add(19) as *const u64).read_unaligned();
	let a20: u64 = (*cx.argv.add(20) as *const u64).read_unaligned();
	let a21: u64 = (*cx.argv.add(21) as *const u64).read_unaligned();
	let a22: u64 = (*cx.argv.add(22) as *const u64).read_unaligned();
	let a23: u64 = (*cx.argv.add(23) as *const u64).read_unaligned();
	let a24: u64 = (*cx.argv.add(24) as *const u64).read_unaligned();
	let a25: u64 = (*cx.argv.add(25) as *const u64).read_unaligned();
	let a26: u64 = (*cx.argv.add(26) as *const u64).read_unaligned();
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v65: u32;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v93: R<2>;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v104: R<2>;
	let mut v100: u32;
	let mut v102: R<2>;
	let mut v110: R<2>;
	let mut v105: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v118: u64;
	let mut v121: u64;
	let mut v122: bool;
	let mut v127: u32;
	let mut v146: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u32;
	let mut v143: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7680), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v5, v58);
	v60 = bic_r(v5, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if v61 {
				if ((0u32 < v44)) {
					v65 = 0u32;
					'l8: loop {
						'b13: {
							v71 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v72 = a4.wrapping_add(v71);
							v73 = a5.wrapping_add(v71);
							v77 = v72.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v78 = (((v77 as u64)) as *const u32).read_unaligned();
							v79 = (v78 == 0u32);
							if v79 {
								v93 = splat(if v79 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v90 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 0u32);
									if v91 {
										v104 = splat(if v91 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v102 = bsl_r(v60, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
										v104 = v102;
										break 'b18;
									}
								}
								v105 = bsl_r(v60, v104, splat(if v79 { u32::MAX } else { 0 }));
								v93 = v105;
								break 'b13;
							}
						}
						'b19: {
							v94 = v93;
							v95 = and_r(v60, v94);
							v96 = any(&v95);
							if v96 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v95[0], v95[1], v72, 0u32);
								v110 = v95;
								break 'b19;
							} else {
								v110 = v35;
								break 'b19;
							}
						}
						'b24: {
							v111 = bic_r(v60, v110);
							v112 = bic_r(v111, v59);
							v113 = any(&v112);
							if v113 {
								'b25: {
									v118 = a1.wrapping_add((((v65.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v121 = a2.wrapping_add(((v65.wrapping_mul(v49) as u64)));
									v122 = i27dcbf82ac3d3bc3(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
									if v122 {
										v127 = 1u32;
										break 'b25;
									} else {
										v127 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v77 as u64)) as *mut u32).write_unaligned(v127);
									if v122 {
										v133 = v72.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v134 = (((v133 as u64)) as *const u32).read_unaligned();
										(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v122 {
										v140 = i2efae386745bf020(cx, fp.wrapping_add(20480), v112[0], v112[1], v50, v118, v121, v72, v73);
										v143 = v140;
										break 'b37;
									} else {
										v143 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v112[0], v112[1], v72, v143);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v61 {
							v146 = v65.wrapping_add(1u32);
							if v61 {
								if ((v146 < v44)) {
									v65 = v146;
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v61 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_places_items`'s chunk of every lane.
pub(super) unsafe fn ieffe687bf3ee5af5(cx: Cx) {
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
	i320f5490ff34fe95(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `clif_tape_parent`, called.
pub(super) unsafe extern "C" fn if0461f2a8606db2d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = if6808aba60d154be(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = iece80442ece65134(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

