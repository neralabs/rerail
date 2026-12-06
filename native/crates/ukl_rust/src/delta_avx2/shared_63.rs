//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `rx_feed`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf865ac9e2b08b6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) {
	let mut v10: R<1>;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v69: bool;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v97: bool;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v125: bool;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v143: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: bool;
	let mut v152: R<2>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v182: R<1>;
	let mut v185: R<1>;
	let mut v188: R<1>;
	let mut v180: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v215: R<1>;
	let mut v208: bool;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<2>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: bool;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v227: R<1>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v231: R<2>;
	let mut v232: R<1>;
	let mut v253: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v251: bool;
	let mut v263: R<1>;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v275: bool;
	let mut v278: R<1>;
	let mut v281: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v284: bool;
	let mut v290: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v299: R<2>;
	let mut v300: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v310: bool;
	'b3: {
		v10 = k;
		v38 = add64(a0, splat64(40u64 as u64));
		v39 = lda_u32(v38, v10);
		v41 = ceq_r(v39, splat(0u32 as u32));
		v42 = and_r(v10, v41);
		v43 = bic_r(v10, v41);
		v44 = any(&v42);
		if v44 {
			ifb98385c3873ea35(cx, fp.wrapping_add(3584), v42, a0, a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v49 = any(&v43);
	if v49 {
		'b8: {
			v52 = ceq_r(v39, splat(1u32 as u32));
			v53 = and_r(v43, v52);
			v54 = bic_r(v43, v52);
			v55 = any(&v53);
			if v55 {
				v58 = add64(a0, splat64(56u64 as u64));
				v59 = cge_r(a1, splat(48u32 as u32));
				v62 = and_r(and_r(v59, cle_r(a1, splat(57u32 as u32))), splat(1));
				v63 = lda_u32(v58, v53);
				sta_u32(v58, v53, orr_r(v63, v62));
				sta_u32(v38, v53, splat(0u32 as u32));
				break 'b8;
			} else {
				break 'b8;
			}
		}
		v69 = any(&v54);
		if v69 {
			'b13: {
				v71 = ceq_r(v39, splat(2u32 as u32));
				v74 = and_r(v71, ceq_r(a1, splat(63u32 as u32)));
				v75 = and_r(v54, v74);
				v76 = bic_r(v54, v74);
				v77 = any(&v75);
				if v77 {
					sta_u32(v38, v75, splat(3u32 as u32));
					break 'b13;
				} else {
					break 'b13;
				}
			}
			v83 = any(&v76);
			if v83 {
				'b18: {
					v85 = ceq_r(v39, splat(3u32 as u32));
					v88 = and_r(v85, ceq_r(a1, splat(80u32 as u32)));
					v89 = and_r(v76, v88);
					v90 = bic_r(v76, v88);
					v91 = any(&v89);
					if v91 {
						sta_u32(v38, v89, splat(4u32 as u32));
						break 'b18;
					} else {
						break 'b18;
					}
				}
				v97 = any(&v90);
				if v97 {
					'b23: {
						v99 = ceq_r(v39, splat(4u32 as u32));
						v100 = orr_r(v85, v99);
						v103 = and_r(v100, ceq_r(a1, splat(60u32 as u32)));
						v104 = and_r(v90, v103);
						v105 = bic_r(v90, v103);
						v106 = any(&v104);
						if v106 {
							sta_u32(v38, v104, splat(5u32 as u32));
							break 'b23;
						} else {
							break 'b23;
						}
					}
					v112 = any(&v105);
					if v112 {
						'b28: {
							v116 = orr_r(orr_r(v71, v85), v99);
							v117 = and_r(v105, v116);
							v118 = bic_r(v105, v116);
							v119 = any(&v117);
							if v119 {
								ifb98385c3873ea35(cx, fp.wrapping_add(3584), v117, a0, a1);
								break 'b28;
							} else {
								break 'b28;
							}
						}
						v125 = any(&v118);
						if v125 {
							'b33: {
								v127 = ceq_r(v39, splat(5u32 as u32));
								v128 = ceq_r(a1, splat(61u32 as u32));
								v130 = orr_r(v128, ceq_r(a1, splat(33u32 as u32)));
								v131 = ceq_r(a1, splat(62u32 as u32));
								v134 = and_r(v127, orr_r(v130, v131));
								v135 = and_r(v118, v134);
								v136 = bic_r(v118, v134);
								v137 = any(&v135);
								if v137 {
									sta_u32(v38, v135, splat(0u32 as u32));
									break 'b33;
								} else {
									break 'b33;
								}
							}
							v143 = any(&v136);
							if v143 {
								'b40: {
									v145 = v127;
									v146 = and_r(v136, v145);
									v147 = bic_r(v136, v145);
									v148 = any(&v146);
									if v148 {
										'b41: {
											sta_u32(v38, v146, splat(6u32 as u32));
											v152 = fla((fp as u64).wrapping_add(4352), 40);
											cpy(at((fp as u64).wrapping_add(4352), iota(0), 40), l64(a2), &v146, 24);
											v155 = lda_u32_o(add64(a2, splat64(8u64 as u64)), v146);
											v156 = fla((fp as u64).wrapping_add(5632), 40);
											v157 = add64(v156, splat64(0u64 as u64));
											cpy(at((fp as u64).wrapping_add(5632).wrapping_add(0u64), iota(0), 40), at((fp as u64).wrapping_add(4352).wrapping_add(0u64), iota(0), 40), &v146, 24);
											stj_u32(v146, v155, |j| (((fp as u64).wrapping_add(5632).wrapping_add(24u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(28u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(32u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											stj_u32(v146, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(5632).wrapping_add(36u64)).wrapping_add(j as u64 * 40)) as *mut u8);
											v168 = fla((fp as u64).wrapping_add(1536), 4);
											cpy(l64(a0), at((fp as u64).wrapping_add(5632), iota(0), 40), &v146, 40);
											v171 = add64(a0, splat64(60u64 as u64));
											sta_u32(v171, v146, splat(1u32 as u32));
											v173 = lda_u32(v171, v146);
											v174 = cne_r(v173, splat(0u32 as u32));
											v175 = v174;
											v176 = and_r(v146, v175);
											v177 = any(&v176);
											if v177 {
												v182 = i50c446480e91a949(cx, fp.wrapping_add(4608), v176, a0);
												v185 = bsl_r(v176, ceq_r(v182, a1), v174);
												v188 = v185;
												break 'b41;
											} else {
												v188 = v174;
												break 'b41;
											}
										}
										sta_u32(v171, v146, and_r(v188, splat(1)));
										break 'b40;
									} else {
										break 'b40;
									}
								}
								v180 = any(&v147);
								if v180 {
									'b48: {
										v192 = ceq_r(v39, splat(6u32 as u32));
										v194 = and_r(v192, v131);
										v195 = and_r(v147, v194);
										v196 = bic_r(v147, v194);
										v197 = any(&v195);
										if v197 {
											'b49: {
												v201 = lda_u32(add64(a0, splat64(60u64 as u64)), v195);
												v202 = cne_r(v201, splat(0u32 as u32));
												v203 = v202;
												v204 = and_r(v195, v203);
												v205 = any(&v204);
												if v205 {
													v210 = i50c446480e91a949(cx, fp.wrapping_add(3584), v204, a0);
													v212 = bsl_r(v204, ceq_r(v210, splat((-1i64 as i32) as u32)), v202);
													v215 = v212;
													break 'b49;
												} else {
													v215 = v202;
													break 'b49;
												}
											}
											'b56: {
												v216 = v215;
												v217 = and_r(v195, v216);
												v218 = add64(a0, splat64(52u64 as u64));
												v219 = lda_u32(v218, v217);
												v222 = and_r(v215, ceq_r(v219, splat(4294967295u32 as u32)));
												v223 = and_r(v195, v222);
												v224 = any(&v223);
												if v224 {
													v227 = lda_u32(add64(a0, splat64(48u64 as u64)), v223);
													sta_u32(v218, v223, v227);
													break 'b56;
												} else {
													break 'b56;
												}
											}
											v231 = add64(a0, splat64(48u64 as u64));
											v232 = lda_u32(v231, v195);
											sta_u32(v231, v195, add_r(v232, splat(1u32 as u32)));
											sta_u32(v38, v195, splat(0u32 as u32));
											break 'b48;
										} else {
											break 'b48;
										}
									}
									v208 = any(&v196);
									if v208 {
										'b59: {
											v237 = v192;
											v238 = and_r(v196, v237);
											v239 = bic_r(v196, v237);
											v240 = any(&v238);
											if v240 {
												'b60: {
													v243 = add64(a0, splat64(60u64 as u64));
													v244 = lda_u32(v243, v238);
													v245 = cne_r(v244, splat(0u32 as u32));
													v246 = v245;
													v247 = and_r(v238, v246);
													v248 = any(&v247);
													if v248 {
														v253 = i50c446480e91a949(cx, fp.wrapping_add(4608), v247, a0);
														v256 = bsl_r(v247, ceq_r(v253, a1), v245);
														v259 = v256;
														break 'b60;
													} else {
														v259 = v245;
														break 'b60;
													}
												}
												sta_u32(v243, v238, and_r(v259, splat(1)));
												break 'b59;
											} else {
												break 'b59;
											}
										}
										v251 = any(&v239);
										if v251 {
											'b65: {
												v263 = ceq_r(v39, splat(7u32 as u32));
												v266 = and_r(v263, ceq_r(a1, splat(94u32 as u32)));
												v267 = and_r(v239, v266);
												v268 = bic_r(v239, v266);
												v269 = any(&v267);
												if v269 {
													sta_u32(v38, v267, splat(8u32 as u32));
													break 'b65;
												} else {
													break 'b65;
												}
											}
											v275 = any(&v268);
											if v275 {
												'b70: {
													v278 = orr_r(v263, ceq_r(v39, splat(8u32 as u32)));
													v281 = and_r(v278, ceq_r(a1, splat(93u32 as u32)));
													v282 = and_r(v268, v281);
													v283 = bic_r(v268, v281);
													v284 = any(&v282);
													if v284 {
														sta_u32(v38, v282, splat(9u32 as u32));
														break 'b70;
													} else {
														break 'b70;
													}
												}
												v290 = any(&v283);
												if v290 {
													'b75: {
														v293 = ceq_r(v39, splat(10u32 as u32));
														v294 = and_r(v283, v293);
														v295 = bic_r(v283, v293);
														v296 = any(&v294);
														if v296 {
															v299 = add64(a0, splat64(56u64 as u64));
															v300 = cge_r(a1, splat(48u32 as u32));
															v303 = and_r(and_r(v300, cle_r(a1, splat(57u32 as u32))), splat(1));
															v304 = lda_u32(v299, v294);
															sta_u32(v299, v294, orr_r(v304, v303));
															sta_u32(v38, v294, splat(9u32 as u32));
															break 'b75;
														} else {
															break 'b75;
														}
													}
													v310 = any(&v295);
													if v310 {
														i765ba445de5abb68(cx, fp.wrapping_add(3584), v295, a0, a1);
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

/// `layer_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf935a467d784e4e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v64: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<2>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v139: R<2>;
	let mut v140: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<1>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	'b3: {
		v16 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v38 = i1a9b9e697edaab4d(cx, fp.wrapping_add(11264), v16, a0, a1);
		v39 = i7078b09201ec8cd3(cx, fp.wrapping_add(11264), v16, a0);
		v41 = lda_u32(add64(v38, splat64(328u64 as u64)), v16);
		v43 = ceq_r(v41, splat(810440018u32 as u32));
		v44 = and_r(v16, v43);
		v45 = any(&v44);
		if v45 {
			v48 = lda_u32(add64(v38, splat64(64u64 as u64)), v44);
			v49 = ceq_r(v48, splat(809911634u32 as u32));
			v50 = v49;
			v51 = and_r(v44, v50);
			v53 = lda_u32(add64(v38, splat64(68u64 as u64)), v51);
			v56 = and_r(v49, cgt_r(v53, splat(0u32 as u32)));
			v57 = and_r(v44, v56);
			v58 = bic_r(v44, v56);
			v60 = lda_u32(add64(v38, splat64(72u64 as u64)), v57);
			v61 = bsl_r(v58, splat(4294967295u32 as u32), v60);
			v62 = i6d90942915068ce0(cx, fp.wrapping_add(11264), v44, a0, v61);
			v64 = lda_u32(add64(v38, splat64(336u64 as u64)), v44);
			v66 = lda_u32(add64(v38, splat64(332u64 as u64)), v44);
			v68 = clt_r(v64, v66);
			v69 = bic_r(v44, v68);
			v71 = add_r(v62, bsl_r(v69, v66, v64));
			v72 = add64(v38, splat64(344u64 as u64));
			v73 = lda_u32(v72, v44);
			v75 = lda_u32(add64(v38, splat64(348u64 as u64)), v44);
			v76 = add64(v72, splat64(48u64 as u64));
			v77 = fla((fp as u64).wrapping_add(8704), 80);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v38, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v76, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v62, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v71, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v61, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v73, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u32(v44, v75, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u8(v44, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			stj_u64(v44, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
			v106 = v44;
			break 'b3;
		} else {
			v106 = v19;
			break 'b3;
		}
	}
	v107 = bic_r(v16, v106);
	v108 = any(&v107);
	if v108 {
		v111 = lda_u64(add64(v38, splat64(336u64 as u64)), v107);
		v113 = add64(v38, v111);
		v115 = lda_u64(add64(v38, splat64(344u64 as u64)), v107);
		v117 = add64(v38, v115);
		v119 = lda_u64(add64(v38, splat64(352u64 as u64)), v107);
		v121 = add64(v38, v119);
		v123 = lda_u32(add64(v113, splat64(8u64 as u64)), v107);
		v125 = lda_u32(add64(v38, splat64(444u64 as u64)), v107);
		v126 = cne_r(v125, splat(0u32 as u32));
		v127 = v126;
		v128 = and_r(v107, v127);
		v129 = add64(v38, splat64(392u64 as u64));
		v130 = lda_u64(v129, v128);
		v133 = and_r(v126, ne64(v130, splat64(0u64 as u64)));
		v134 = and_r(v107, v133);
		v135 = bic_r(v107, v133);
		v136 = lda_u64(v129, v134);
		v139 = bsl_w(v135, splat64(0u64 as u64), add64(v38, v136));
		v140 = i7acbdd3063e0bc19(cx, fp.wrapping_add(11264), v107, v38);
		v142 = lda_u32(add64(v113, splat64(4u64 as u64)), v107);
		v145 = cne_r(and_r(v142, splat(64u32 as u32)), splat(0u32 as u32));
		v146 = and_r(v107, v145);
		v147 = bic_r(v107, v145);
		v149 = lda_u32(add64(v113, splat64(208u64 as u64)), v146);
		v150 = bsl_r(v147, splat(4294967295u32 as u32), v149);
		v151 = add64(v38, splat64(432u64 as u64));
		v152 = lda_u32(v151, v107);
		v154 = lda_u32(add64(v38, splat64(436u64 as u64)), v107);
		v155 = add64(v151, splat64(48u64 as u64));
		v156 = fla((fp as u64).wrapping_add(8704), 80);
		stj_u64(v107, v113, |j| (((fp as u64).wrapping_add(8704).wrapping_add(0u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v117, |j| (((fp as u64).wrapping_add(8704).wrapping_add(8u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v121, |j| (((fp as u64).wrapping_add(8704).wrapping_add(16u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v155, |j| (((fp as u64).wrapping_add(8704).wrapping_add(24u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v139, |j| (((fp as u64).wrapping_add(8704).wrapping_add(32u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v125, |j| (((fp as u64).wrapping_add(8704).wrapping_add(40u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v123, |j| (((fp as u64).wrapping_add(8704).wrapping_add(44u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v140, |j| (((fp as u64).wrapping_add(8704).wrapping_add(48u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v150, |j| (((fp as u64).wrapping_add(8704).wrapping_add(52u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v152, |j| (((fp as u64).wrapping_add(8704).wrapping_add(56u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u32(v107, v154, |j| (((fp as u64).wrapping_add(8704).wrapping_add(60u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u8(v107, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(8704).wrapping_add(64u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		stj_u64(v107, v39, |j| (((fp as u64).wrapping_add(8704).wrapping_add(72u64)).wrapping_add(j as u64 * 80)) as *mut u8);
		return ;
	} else {
		return ;
	}
}

/// `plan_lines_fold_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf9e5f78bd519881(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v8: R<1>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<1>;
	let mut v98: u32;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v130: u64;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(27648), v8);
	v56 = (fp as u64).wrapping_add(44544);
	core::ptr::copy((v56 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i1589d6829c219f01(cx, fp.wrapping_add(27648), v8, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i31c96e1c255d59d3(cx, fp.wrapping_add(27648), v8, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v8, v100);
			v102 = bic_r(v8, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
				if ((v106 != 0u64)) {
					v111 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v112 = i3da52405010071fc(cx, fp.wrapping_add(27648), v102, v53, v111);
					ia55a5d7a8b2c156f(cx, fp.wrapping_add(27648), v102, v112, add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v93)));
					return ;
				} else {
					if v103 {
						v118 = fla((fp as u64).wrapping_add(19968), 216);
						i6f8299296417a097(cx, fp.wrapping_add(27648), v102, splat64(v53 as u64), splat64(v70 as u64));
						v120 = fla((fp as u64).wrapping_add(43008), 216);
						cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(43008), &v102, 216);
						v123 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v124 = i3da52405010071fc(cx, fp.wrapping_add(27648), v102, v53, v123);
						v126 = (((v67.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v127 = i3da52405010071fc(cx, fp.wrapping_add(27648), v102, v53, v126);
						v129 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						v130 = i3da52405010071fc(cx, fp.wrapping_add(27648), v102, v53, v129);
						ib9cb112547d92585(cx, fp.wrapping_add(27648), v102, v118, v124, v127, v130, v93);
						return ;
					} else {
						return ;
					}
				}
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_passes_again_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icff7b87912cd4a21(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v5: R<1>;
	let mut v35: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v64: u32;
	let mut v70: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: bool;
	let mut v92: R<1>;
	let mut v89: u32;
	let mut v90: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v103: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v109: R<1>;
	let mut v104: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v117: u64;
	let mut v120: u64;
	let mut v121: bool;
	let mut v126: u32;
	let mut v145: u32;
	let mut v132: u64;
	let mut v133: u32;
	let mut v139: u32;
	let mut v142: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 1]);
	v44 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7680);
	v51 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v5);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = cne_r(a27, splat(0u32 as u32));
	v58 = and_r(v5, v57);
	v59 = bic_r(v5, v58);
	v60 = any(&v59);
	if v60 {
		'b7: {
			if v60 {
				if ((0u32 < v44)) {
					v64 = 0u32;
					'l8: loop {
						'b13: {
							v70 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v71 = a4.wrapping_add(v70);
							v72 = a5.wrapping_add(v70);
							v76 = v71.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
							v77 = (((v76 as u64)) as *const u32).read_unaligned();
							v78 = (v77 == 0u32);
							if v78 {
								v92 = splat(if v78 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v89 = (((v72.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v90 = (v89 != 0u32);
									if v90 {
										v103 = splat(if v90 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v99 = (((v72.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v101 = bsl_r(v59, splat(if ((v99 != 0u32)) { u32::MAX } else { 0 }), splat(if v90 { u32::MAX } else { 0 }));
										v103 = v101;
										break 'b18;
									}
								}
								v104 = bsl_r(v59, v103, splat(if v78 { u32::MAX } else { 0 }));
								v92 = v104;
								break 'b13;
							}
						}
						'b19: {
							v93 = v92;
							v94 = and_r(v59, v93);
							v95 = any(&v94);
							if v95 {
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v94, v71, 0u32);
								v109 = v94;
								break 'b19;
							} else {
								v109 = v35;
								break 'b19;
							}
						}
						'b24: {
							v110 = bic_r(v59, v109);
							v111 = bic_r(v110, v58);
							v112 = any(&v111);
							if v112 {
								'b25: {
									v117 = a1.wrapping_add((((v64.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
									v120 = a2.wrapping_add(((v64.wrapping_mul(v49) as u64)));
									v121 = ia9b0e2f3dc887939(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
									if v121 {
										v126 = 1u32;
										break 'b25;
									} else {
										v126 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v76 as u64)) as *mut u32).write_unaligned(v126);
									if v121 {
										v132 = v71.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
										v133 = (((v132 as u64)) as *const u32).read_unaligned();
										(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v121 {
										v139 = icb1878784a27fd6a(cx, fp.wrapping_add(20480), v111, v50, v117, v120, v71, v72);
										v142 = v139;
										break 'b37;
									} else {
										v142 = 0u32;
										break 'b37;
									}
								}
								i85a55303f8996ecd(cx, fp.wrapping_add(20480), v111, v71, v142);
								break 'b24;
							} else {
								break 'b24;
							}
						}
						if v60 {
							v145 = v64.wrapping_add(1u32);
							if v60 {
								if ((v145 < v44)) {
									v64 = v145;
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
		if v60 {
			if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v59);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `clif_f17_end_stated`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id08dbbad7983a83f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: u64;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v25: R<1>;
	'b3: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = (l64(a1)[first(&v0) & 7] as u64);
		v11 = eq64(a1, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = orr_r(v8, v12);
		v14 = (l64(a2)[first(&v0) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			v21 = i34338321aa247f55(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v22 = i3759386d3aa499e0(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v23 = add_r(v21, v22);
			v27 = v23;
			break 'b3;
		} else {
			v25 = i8f2bc3188ba318b1(cx, fp.wrapping_add(0), v0, v5, v9, v14, a3);
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `rr_entry`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id09516735a995677(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v29: R<1>;
	let mut v27: R<1>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = ie1abab6c2413b165(cx, fp.wrapping_add(1024), v0, v17, v18, v19, a1);
			v25 = lda_u32_o(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = ifd89d7f4b90916b7(cx, fp.wrapping_add(0), v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id09d285dfbe573e3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	'b5: {
		v1 = k;
		v14 = (l64(a0)[first(&v1) & 7] as u64);
		v16 = eq64(a0, splat64(v14 as u64));
		v17 = bic_r(v1, v16);
		v18 = (l64(a5)[first(&v1) & 7] as u64);
		v20 = eq64(a5, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			'b6: {
				v26 = ne64(a5, splat64(0u64 as u64));
				v27 = and_r(v1, v26);
				v28 = any(&v27);
				if v28 {
					v35 = lda_u64(add64(a0, splat64(192u64 as u64)), v27);
					v36 = add_r(a6, a7);
					v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v27);
					v42 = lda_u32_o(add64(v38, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 1]))), v27);
					ie6df6516aec065d4(cx, fp.wrapping_add(11264), v27, v35, a1, a5, v36, a4, v42, a3);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v46 = add_r(a7, splat(1u32 as u32));
			v32 = v46;
			break 'b5;
		} else {
			v30 = i4b983a1cd69bf120(cx, fp.wrapping_add(0), v1, v14, a1, a2, a3, a4, v18, a6, a7);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `ow_same`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0ad6e0f0cc87fd3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: R<1>;
	let mut v12: bool;
	let mut v14: R<1>;
	let mut v15: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v22: R<1>;
	let mut v47: u32;
	v2 = k;
	v9 = R([vdupq_n_u32(0); 1]);
	v12 = false;
	(v14, v15, v16, v17) = (v2, 0u32, splat(if v12 { u32::MAX } else { 0 }), v9);
	'l1: loop {
		'b6: {
			v18 = any(&v14);
			if v18 {
				v26 = clt_r(splat(v15 as u32), a4);
				v27 = and_r(v14, v26);
				v28 = any(&v27);
				if v28 {
					v33 = add64(a3, splat64((((v15 as u64)).wrapping_mul(4u64)) as u64));
					v34 = lda_u32(v33, v27);
					v35 = id8d9c3bf4f4dc9d5(cx, fp.wrapping_add(9728), v27, a0, a1, v34);
					v36 = lda_u32(v33, v27);
					v37 = id8d9c3bf4f4dc9d5(cx, fp.wrapping_add(9728), v27, a0, a2, v36);
					v39 = ne64(v35, v37);
					v40 = and_r(v27, v39);
					v41 = bsl_r(v40, splat(if false { u32::MAX } else { 0 }), v16);
					v42 = orr_r(v17, v40);
					v43 = bic_r(v27, v42);
					v44 = any(&v43);
					if v44 {
						v47 = v15.wrapping_add(1u32);
						(v14, v15, v16, v17) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v20, v21) = (v42, v41);
						break 'b6;
					}
				} else {
					(v20, v21) = (v17, v16);
					break 'b6;
				}
			} else {
				(v20, v21) = (v17, v16);
				break 'b6;
			}
		}
		v22 = bic_r(v2, v20);
		return bsl_r(v22, splat(if true { u32::MAX } else { 0 }), v21);
	}
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0ada85bff31fcd8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = i182ec8666a6bef86(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `probe_next`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0c8a175eb66c699(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v25: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v41: u64;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v50: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v60: i32;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v83: u64;
	let mut v85: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v138: R<1>;
	let mut v139: u32;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v89: u32;
	let mut v90: i64;
	let mut v92: i64;
	let mut v93: bool;
	let mut v96: bool;
	let mut v154: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v123: u32;
	let mut v124: bool;
	let mut v143: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v127: u32;
	let mut v129: bool;
	let mut v132: bool;
	let mut v100: u32;
	let mut v102: u32;
	let mut v103: bool;
	let mut v146: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v106: u64;
	let mut v110: u64;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v173: u32;
	let mut v178: u32;
	let mut v175: u32;
	let mut v313: u32;
	let mut v314: R<1>;
	let mut v114: R<1>;
	let mut v120: R<1>;
	let mut v179: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v187: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v196: u32;
	let mut v198: u32;
	let mut v317: u32;
	let mut v117: R<1>;
	let mut v163: R<1>;
	let mut v164: u32;
	let mut v219: u32;
	let mut v201: u64;
	let mut v203: u32;
	let mut v205: u64;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: i64;
	let mut v213: u32;
	let mut v215: u32;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v223: bool;
	let mut v301: u32;
	let mut v302: u32;
	let mut v225: u32;
	let mut v230: u32;
	let mut v231: i32;
	let mut v235: u32;
	let mut v241: u32;
	let mut v242: i32;
	let mut v251: u64;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: bool;
	let mut v247: u64;
	let mut v257: u32;
	let mut v258: i64;
	let mut v260: i64;
	let mut v262: bool;
	let mut v265: bool;
	let mut v270: R<1>;
	let mut v274: u32;
	let mut v276: u32;
	let mut v277: bool;
	let mut v281: u64;
	let mut v286: R<1>;
	let mut v293: u64;
	let mut v289: u32;
	let mut v290: R<1>;
	let mut v298: R<1>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v25 = 0u32;
	(v33, v34) = (v4, v25);
	'l1: loop {
		'b4: {
			v35 = a0.wrapping_add(320u64);
			v36 = (((v35 as u64)) as *const u32).read_unaligned();
			v37 = (v36 == 3u32);
			if v37 {
				v69 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
				v70 = (v69 != 0u32);
				v73 = v70;
				break 'b4;
			} else {
				v73 = v37;
				break 'b4;
			}
		}
		'b8: {
			if v73 {
				(v39, v40) = (v33, v34);
				'l7: loop {
					'b13: {
						v41 = a0.wrapping_add(328u64);
						v42 = (((v41 as u64)) as *const u32).read_unaligned();
						v43 = v42.wrapping_sub(1u32);
						v44 = a0.wrapping_add(184u64);
						v46 = (((v44.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v47 = v46.wrapping_add(v43);
						v48 = (((v44 as u64)) as *const u64).read_unaligned();
						v50 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
						v56 = (((v48.wrapping_add(((v50.wrapping_add(((4u32.wrapping_mul(v43) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
						(((v41 as u64)) as *mut u32).write_unaligned(v56);
						v59 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v60 = i2032b3530aa5753e(cx, fp.wrapping_add(1536), v2, a0, v44, v47, v59);
						if ((v60 != (0i64 as i32))) {
							(v77, v78) = (v39, v40);
							break 'b13;
						} else {
							'b21: {
								v83 = (fp as u64).wrapping_add(1792);
								core::ptr::copy((v44 as u64) as *const u8, (v83 as u64) as *mut u8, 80);
								v85 = a0.wrapping_add(352u64);
								v86 = (((v85 as u64)) as *const u32).read_unaligned();
								v87 = (v86 != 4294967295u32);
								if v87 {
									v89 = (((v85 as u64)) as *const u32).read_unaligned();
									v90 = if6753f5de551142e(cx, fp.wrapping_add(5120), v2, v83, v47, v89);
									v92 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
									v93 = (v90 >= v92);
									v96 = v93;
									break 'b21;
								} else {
									v96 = v87;
									break 'b21;
								}
							}
							if v96 {
								(v77, v78) = (v39, v40);
								break 'b13;
							} else {
								v100 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
								v102 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
								v103 = ia4262a24ea27925b(cx, fp.wrapping_add(1536), v2, a0, v100, v102, v44, v47);
								if v103 {
									'b52: {
										v106 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
										if ((v106 != 0u64)) {
											{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v106.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v117 = orr_r(v39, v2);
									(v77, v78) = (v117, v47);
									break 'b13;
								} else {
									v110 = (((v44.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v110 != 0u64)) {
										{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v110.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
										(v77, v78) = (v39, v40);
										break 'b13;
									} else {
										(v77, v78) = (v39, v40);
										break 'b13;
									}
								}
							}
						}
					}
					v79 = bic_r(v2, v77);
					v80 = any(&v79);
					if v80 {
						'b34: {
							v123 = (((v35 as u64)) as *const u32).read_unaligned();
							v124 = (v123 == 3u32);
							if v124 {
								v127 = (((v41 as u64)) as *const u32).read_unaligned();
								v129 = if any(&v79) { ((v127 != 0u32)) } else { v124 };
								v132 = v129;
								break 'b34;
							} else {
								v132 = v124;
								break 'b34;
							}
						}
						if v132 {
							(v39, v40) = (v77, v78);
							continue 'l7;
						} else {
							(v63, v64) = (v77, v78);
							break 'b8;
						}
					} else {
						(v63, v64) = (v77, v78);
						break 'b8;
					}
				}
			} else {
				(v63, v64) = (v33, v34);
				break 'b8;
			}
		}
		'b18: {
			v65 = bic_r(v2, v63);
			v66 = any(&v65);
			if v66 {
				'b24: {
					if v66 {
						v154 = a0.wrapping_add(328u64);
						v155 = (((v154 as u64)) as *const u32).read_unaligned();
						v156 = a0.wrapping_add(332u64);
						v157 = (((v156 as u64)) as *const u32).read_unaligned();
						if ((v155 < v157)) {
							(v143, v144, v145) = (v65, v64, v63);
							'l31: loop {
								'b47: {
									v146 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
									if ((v146 == 1u32)) {
										v169 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
										v171 = (((base_on(&v143, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
										v172 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
										v173 = i893ae4bf4e20288b(cx, fp.wrapping_add(1536), v143, v169, 0u32, v171, v172);
										v178 = v173;
										break 'b47;
									} else {
										v175 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v175 == 4u32)) {
											v187 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
											v189 = (((base_on(&v143, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v191 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
											v196 = (((base_on(&v143, (v189.wrapping_add(((v191.wrapping_add(4u32.wrapping_mul(v187)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
											v178 = v196;
											break 'b47;
										} else {
											v198 = (((base_on(&v143, (v35 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v198 == 5u32)) {
												v201 = a0.wrapping_add(184u64);
												v203 = (((base_on(&v143, (v201.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
												v205 = (((base_on(&v143, (v201.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
												v207 = (((base_on(&v143, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v209 = v205.wrapping_add(((v207 as u64)));
												v210 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v211 = if0d75ac059785aa6(cx, fp.wrapping_add(1536), v143, v209, v210);
												v213 = v203.wrapping_add(((v211 as u32)));
												v178 = v213;
												break 'b47;
											} else {
												v215 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
												v178 = v215;
												break 'b47;
											}
										}
									}
								}
								'b57: {
									v179 = (((base_on(&v143, (v154 as u64)) as u64)) as *const u32).read_unaligned();
									if any(&v143) { (((v154 as u64)) as *mut u32).write_unaligned(v179.wrapping_add(1u32)); }
									v182 = a0.wrapping_add(184u64);
									v184 = (((base_on(&v143, (v182.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
									if ((v178 < v184)) {
										(v163, v164) = (v145, v144);
										break 'b57;
									} else {
										v219 = (((base_on(&v143, (v182.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
										if ((v178 >= v219)) {
											(v163, v164) = (v145, v144);
											break 'b57;
										} else {
											v223 = any(&v143);
											if v223 {
												'b70: {
													v225 = (((v35 as u64)) as *const u32).read_unaligned();
													if ((v225 == 0u32)) {
														v230 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
														v231 = i2032b3530aa5753e(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v230);
														if ((v231 != (0i64 as i32))) {
															v235 = (((v156 as u64)) as *const u32).read_unaligned();
															(((v154 as u64)) as *mut u32).write_unaligned(v235);
															(v163, v164) = (v145, v144);
															break 'b57;
														} else {
															break 'b70;
														}
													} else {
														break 'b70;
													}
												}
												if v223 {
													'b75: {
														v241 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
														v242 = i2032b3530aa5753e(cx, fp.wrapping_add(1536), v143, a0, v182, v178, v241);
														if ((v242 != (0i64 as i32))) {
															break 'b75;
														} else {
															'b80: {
																v251 = (fp as u64).wrapping_add(1792);
																core::ptr::copy((v182 as u64) as *const u8, (v251 as u64) as *mut u8, 80);
																v253 = a0.wrapping_add(352u64);
																v254 = (((v253 as u64)) as *const u32).read_unaligned();
																v255 = (v254 != 4294967295u32);
																if v255 {
																	v257 = (((v253 as u64)) as *const u32).read_unaligned();
																	v258 = if6753f5de551142e(cx, fp.wrapping_add(5120), v143, v251, v178, v257);
																	v260 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																	v262 = if any(&v143) { ((v258 >= v260)) } else { v255 };
																	v265 = v262;
																	break 'b80;
																} else {
																	v265 = v255;
																	break 'b80;
																}
															}
															if v265 {
																break 'b75;
															} else {
																if v223 {
																	v274 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
																	v276 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
																	v277 = ia4262a24ea27925b(cx, fp.wrapping_add(1536), v143, a0, v274, v276, v182, v178);
																	if v277 {
																		'b91: {
																			v281 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v281 != 0u64)) {
																				{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v281.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																				break 'b91;
																			} else {
																				break 'b91;
																			}
																		}
																		v289 = if any(&v143) { v178 } else { v144 };
																		v290 = orr_r(v145, v143);
																		(v163, v164) = (v290, v289);
																		break 'b57;
																	} else {
																		if v223 {
																			v293 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																			if ((v293 != 0u64)) {
																				{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v293.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			} else {
																				(v163, v164) = (v145, v144);
																				break 'b57;
																			}
																		} else {
																			(v163, v164) = (v145, v144);
																			break 'b57;
																		}
																	}
																} else {
																	(v163, v164) = (v145, v144);
																	break 'b57;
																}
															}
														}
													}
													v247 = (((v182.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
													if ((v247 != 0u64)) {
														{ let b = bits(&v143); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v247.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														(v163, v164) = (v145, v144);
														break 'b57;
													} else {
														(v163, v164) = (v145, v144);
														break 'b57;
													}
												} else {
													(v163, v164) = (v145, v144);
													break 'b57;
												}
											} else {
												(v163, v164) = (v145, v144);
												break 'b57;
											}
										}
									}
								}
								v165 = bic_r(v143, v163);
								v166 = any(&v165);
								if v166 {
									v301 = (((v154 as u64)) as *const u32).read_unaligned();
									v302 = (((v156 as u64)) as *const u32).read_unaligned();
									if ((v301 < v302)) {
										(v143, v144, v145) = (v165, v164, v163);
										continue 'l31;
									} else {
										(v149, v150) = (v163, v164);
										break 'b24;
									}
								} else {
									(v149, v150) = (v163, v164);
									break 'b24;
								}
							}
						} else {
							(v149, v150) = (v63, v64);
							break 'b24;
						}
					} else {
						(v149, v150) = (v63, v64);
						break 'b24;
					}
				}
				v151 = bic_r(v65, v149);
				v152 = any(&v151);
				if v152 {
					v308 = a0.wrapping_add(316u64);
					v309 = (((v308 as u64)) as *const u32).read_unaligned();
					if ((v309 == 4294967295u32)) {
						v313 = if any(&v151) { 4294967295u32 } else { v150 };
						v314 = orr_r(v149, v151);
						(v138, v139) = (v314, v313);
						break 'b18;
					} else {
						if v152 {
							v317 = (((v308 as u64)) as *const u32).read_unaligned();
							i324bcf18cad40f3e(cx, fp.wrapping_add(1536), v151, a0, v317);
							(v138, v139) = (v149, v150);
							break 'b18;
						} else {
							(v138, v139) = (v149, v150);
							break 'b18;
						}
					}
				} else {
					(v138, v139) = (v149, v150);
					break 'b18;
				}
			} else {
				(v138, v139) = (v63, v64);
				break 'b18;
			}
		}
		v140 = bic_r(v2, v138);
		v141 = any(&v140);
		if v141 {
			(v33, v34) = (v138, v139);
			continue 'l1;
		} else {
			return v139;
		}
	}
}

/// `layer_part`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0d98293c94d3a42(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v43: R<1>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v15 = add64(a0, splat64(8u64 as u64));
			v16 = lda_u64(v15, v1);
			v18 = lda_u32_o(add64(v16, splat64(8u64 as u64)), v1);
			v19 = lda_u64(v15, v1);
			v20 = i9312600e2c3a4a18(cx, fp.wrapping_add(4608), v1, v19);
			(v26, v27, v28) = (v1, v18, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v37 = clt_r(v27, v28);
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							v43 = R([{ let r = 0usize; vshlq_u32(add_r(v27, v28).0[r], vdupq_n_s32(-1)) }]);
							v44 = lda_u64(v15, v38);
							v45 = i35979185d866a8a7(cx, fp.wrapping_add(6144), v38, v44, 0u32, v43, splat(0u32 as u32), 0u64);
							v48 = lt64s(v45, a1);
							v49 = and_r(v38, v48);
							v50 = bic_r(v38, v48);
							v52 = bsl_r(v49, add_r(v43, splat(1u32 as u32)), v27);
							v53 = bsl_r(v50, v43, v28);
							(v26, v27, v28) = (v38, v52, v53);
							continue 'l3;
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				'b12: {
					v31 = clt_r(v27, v20);
					v32 = v31;
					v33 = and_r(v1, v32);
					v34 = any(&v33);
					if v34 {
						v56 = lda_u64(v15, v33);
						v57 = i35979185d866a8a7(cx, fp.wrapping_add(6144), v33, v56, 0u32, v27, splat(0u32 as u32), 0u64);
						v60 = bsl_r(v33, eq64(v57, a1), v31);
						v63 = v60;
						break 'b12;
					} else {
						v63 = v31;
						break 'b12;
					}
				}
				v64 = v63;
				v65 = bic_r(v1, v64);
				v66 = bsl_r(v65, splat(4294967295u32 as u32), v27);
				v24 = v66;
				break 'b4;
			}
		} else {
			v22 = i0f5f79440767c67c(cx, fp.wrapping_add(0), v1, v9, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `ch_term`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0dfc3aca341ed2f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v11: u32;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: R<2>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v52: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: u32;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	'b3: {
		v1 = k;
		v8 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		sta_u64(a3, v1, splat64((0i64 as i64) as u64));
		v20 = add64(a0, splat64(188u64 as u64));
		v21 = lda_u32(v20, v1);
		v22 = (words1(v21)[first(&v1) & 7] as u32);
		v23 = i1167a6e8f5835de5(cx, fp.wrapping_add(8704), v1, a0, v22, a1, a2);
		v25 = cne_r(v23, splat(4294967295u32 as u32));
		v26 = and_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			v29 = lda_u32(v20, v26);
			v30 = iaaef0555156b2dbf(cx, fp.wrapping_add(8704), v26, a0, v29, v23, splat(2u32 as u32));
			sta_u64(a3, v26, v30);
			(v34, v35) = (v26, 1u32);
			break 'b3;
		} else {
			(v34, v35) = (v8, v11);
			break 'b3;
		}
	}
	'b8: {
		v36 = bic_r(v1, v34);
		v37 = any(&v36);
		if v37 {
			'b9: {
				v39 = add64(a0, splat64(192u64 as u64));
				v40 = lda_u32(v39, v36);
				v41 = (words1(v40)[first(&v36) & 7] as u32);
				v42 = i1167a6e8f5835de5(cx, fp.wrapping_add(8704), v36, a0, v41, a1, a2);
				v44 = cne_r(v42, splat(4294967295u32 as u32));
				v45 = and_r(v36, v44);
				v46 = any(&v45);
				if v46 {
					v51 = lda_u32(v39, v45);
					v52 = iaaef0555156b2dbf(cx, fp.wrapping_add(8704), v45, a0, v51, v42, splat(2u32 as u32));
					sta_u64(a3, v45, v52);
					v54 = bsl_r(v45, splat(4u32 as u32), splat(v35 as u32));
					v55 = orr_r(v34, v45);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v34, splat(v35 as u32));
					break 'b9;
				}
			}
			v60 = bic_r(v36, v58);
			v61 = any(&v60);
			if v61 {
				'b14: {
					v63 = add64(a0, splat64(196u64 as u64));
					v64 = lda_u32(v63, v60);
					v65 = (words1(v64)[first(&v60) & 7] as u32);
					v66 = i1167a6e8f5835de5(cx, fp.wrapping_add(8704), v60, a0, v65, a1, a2);
					v68 = cne_r(v66, splat(4294967295u32 as u32));
					v69 = and_r(v60, v68);
					v70 = any(&v69);
					if v70 {
						v73 = lda_u32(v63, v69);
						v74 = iaaef0555156b2dbf(cx, fp.wrapping_add(8704), v69, a0, v73, v66, splat(2u32 as u32));
						sta_u64(a3, v69, v74);
						v76 = bsl_r(v69, splat(5u32 as u32), v59);
						v77 = orr_r(v58, v69);
						(v80, v81) = (v77, v76);
						break 'b14;
					} else {
						(v80, v81) = (v58, v59);
						break 'b14;
					}
				}
				v82 = bic_r(v60, v80);
				v83 = any(&v82);
				if v83 {
					v86 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v87 = (words1(v86)[first(&v82) & 7] as u32);
					v88 = i1167a6e8f5835de5(cx, fp.wrapping_add(8704), v82, a0, v87, a1, a2);
					v90 = cne_r(v88, splat(4294967295u32 as u32));
					v91 = and_r(v82, v90);
					v92 = bsl_r(v91, splat(6u32 as u32), v81);
					v93 = orr_r(v80, v91);
					v94 = bic_r(v82, v93);
					v95 = bsl_r(v94, splat(0u32 as u32), v92);
					v49 = v95;
					break 'b8;
				} else {
					v49 = v81;
					break 'b8;
				}
			} else {
				v49 = v59;
				break 'b8;
			}
		} else {
			v49 = splat(v35 as u32);
			break 'b8;
		}
	}
	return v49;
}

/// `merge_encplan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id13c737fd7d67bce(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i2a65e354c8445799(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i8db0f733a47ca883(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1aa5b9e521a3d2c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v44: u32;
	let mut v37: u64;
	let mut v39: u64;
	let mut v40: u64;
	let mut v42: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(14336);
		ic8dff97a8b583b75(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false);
		v13 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v13 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i2aad52c6f8475174(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(26112), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v18 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v44 = 0u32;
			break 'b3;
		} else {
			v37 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v37 as u64) as *mut u8, 216);
			v39 = (fp as u64).wrapping_add(26296);
			v40 = (((v39 as u64)) as *const u64).read_unaligned();
			v42 = (((v40.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `part_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id216abf5d161c10b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v0: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<2>;
	v0 = k;
	v13 = lda_u64(a0, v0);
	v14 = add64(a0, splat64(56u64 as u64));
	v15 = lda_u32(v14, v0);
	v20 = lda_u32_o(add64(v13, cat_w(add_r(v15, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
	v21 = lda_u64(a0, v0);
	v22 = lda_u32(v14, v0);
	v28 = lda_u32_o(add64(v21, cat_w(add_r(v22, mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
	v29 = lda_u64(a0, v0);
	v30 = add64(a0, splat64(48u64 as u64));
	v31 = lda_u32(v30, v0);
	v36 = lda_u32_o(add64(v29, cat_w(add_r(v31, mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 1]))), v0);
	v37 = lda_u64(a0, v0);
	v38 = lda_u32(v30, v0);
	v43 = lda_u32_o(add64(v37, cat_w(add_r(v38, mul_r(splat(4u32 as u32), v28)), R([vdupq_n_u32(0); 1]))), v0);
	v44 = sub_r(v43, v36);
	v46 = sub_r(sub_r(v28, v20), v44);
	v47 = sub_r(v20, v36);
	v48 = fla((fp as u64).wrapping_add(3072), 4);
	{ let v = v20; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v28; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v36; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v44; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(384u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v46; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(512u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	{ let v = v47; { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(8 * r)) }]); let w: R<1> = bsl_r(v0, v, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(3072).wrapping_add(640u64)).wrapping_add(0) as *mut u32).add(8 * r), w.0[r]); } } }
	return ;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id24781b02cadfc4a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v5: R<1>;
	let mut v36: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v115: u32;
	let mut v134: R<1>;
	let mut v121: u32;
	let mut v123: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v373: bool;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: bool;
	let mut v164: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: bool;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: bool;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: bool;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v282: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v214: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v211: bool;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: bool;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: bool;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v312: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v310: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<1>;
	let mut v261: bool;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v325: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: bool;
	let mut v264: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v278: R<1>;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v342: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v352: R<1>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<1>;
	let mut v360: R<2>;
	let mut v362: R<1>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v348: R<1>;
	let mut v349: R<1>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 1]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i2a65e354c8445799(cx, fp.wrapping_add(25088), v5);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v5, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = v82.wrapping_add(360u64);
			v84 = (((v83 as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v5, v104);
			v106 = bic_r(v5, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (((v74 as u64)) as *const u32).read_unaligned();
					v111 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v113 = 320u32.wrapping_add(4u32.wrapping_mul(v109));
					v115 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v113 > v115)) {
						v134 = splat(4u32 as u32);
						break 'b12;
					} else {
						v121 = 320u32.wrapping_add(4u32.wrapping_mul(v111));
						v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v121 > v123)) {
							v134 = splat(4u32 as u32);
							break 'b12;
						} else {
							v128 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v129 = i3da52405010071fc(cx, fp.wrapping_add(25088), v106, v57, v128);
							v131 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v132 = i3da52405010071fc(cx, fp.wrapping_add(25088), v106, v57, v131);
							(v136, v137, v138, v139, v140) = (v106, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
							'l17: loop {
								v141 = any(&v136);
								if v141 {
									v144 = clt_r(v137, splat(v109 as u32));
									v145 = and_r(v136, v144);
									v146 = any(&v145);
									if v146 {
										'b28: {
											v150 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v137));
											v153 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v145, v150), 1);
											v154 = ceq_r(v153, splat(1u32 as u32));
											v155 = ceq_r(v153, splat(2u32 as u32));
											v156 = orr_r(v154, v155);
											v157 = ceq_r(v153, splat(3u32 as u32));
											v159 = orr_r(v156, v157);
											v160 = and_r(v145, v159);
											v161 = any(&v160);
											if v161 {
												v164 = add_r(v137, splat(1u32 as u32));
												v166 = cge_r(v164, splat(v109 as u32));
												v167 = and_r(v160, v166);
												v168 = bsl_r(v167, splat(2u32 as u32), v138);
												v169 = orr_r(v139, v167);
												v170 = bic_r(v160, v169);
												v171 = bic_r(v170, v105);
												v172 = any(&v171);
												if v172 {
													'b35: {
														v186 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v164));
														v189 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v186), 1);
														v191 = bsl_r(v171, add_r(v137, splat(2u32 as u32)), v137);
														v192 = v157;
														v193 = and_r(v171, v192);
														v194 = bic_r(v171, v192);
														v195 = any(&v193);
														if v195 {
															v199 = ceq_r(v140, splat(0u32 as u32));
															v200 = and_r(v193, v199);
															v201 = bsl_r(v200, splat(3u32 as u32), v168);
															v202 = orr_r(v169, v200);
															v203 = bic_r(v193, v202);
															v204 = bic_r(v203, v105);
															v205 = any(&v204);
															if v205 {
																v214 = bsl_r(v204, sub_r(v140, splat(1u32 as u32)), v140);
																v216 = cge_r(v189, splat(v111 as u32));
																v217 = and_r(v204, v216);
																v218 = bsl_r(v217, splat(4u32 as u32), v201);
																v219 = orr_r(v202, v217);
																v220 = bic_r(v204, v219);
																v221 = bic_r(v220, v105);
																v222 = any(&v221);
																if v222 {
																	v226 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v228 = add64(splat64(v132 as u64), cat_w(v226, R([vdupq_n_u32(0); 1])));
																	v229 = fla((fp as u64).wrapping_add(21248), 4);
																	v231 = mul64(cat_w(v214, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v233 = lda_u32(add64(v229, shl64(v231, (5u64 as u32) % 64)), v221);
																	{ let i = words1(v226); stj_u32(v221, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																} else {
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																}
															} else {
																(v208, v209, v210) = (v140, v201, v202);
																break 'b35;
															}
														} else {
															(v208, v209, v210) = (v140, v168, v169);
															break 'b35;
														}
													}
													'b48: {
														v211 = any(&v194);
														if v211 {
															v238 = ceq_r(v208, splat(16u32 as u32));
															v239 = and_r(v194, v238);
															v240 = bsl_r(v239, splat(3u32 as u32), v209);
															v241 = orr_r(v210, v239);
															v242 = bic_r(v194, v241);
															v243 = bic_r(v242, v105);
															v244 = any(&v243);
															if v244 {
																v255 = and_r(v155, cge_r(v189, splat(v111 as u32)));
																v256 = and_r(v243, v255);
																v257 = bsl_r(v256, splat(4u32 as u32), v240);
																v258 = orr_r(v241, v256);
																v259 = bic_r(v243, v258);
																v260 = bic_r(v259, v105);
																v261 = any(&v260);
																if v261 {
																	v264 = fla((fp as u64).wrapping_add(21248), 4);
																	v266 = mul64(cat_w(v208, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																	v267 = add64(v264, shl64(v266, (5u64 as u32) % 64));
																	v268 = v154;
																	v269 = bic_r(v260, v268);
																	v271 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v274 = ld_u32(base_on(&v269, 0u64.wrapping_add((v132 as u64))), ix_on(v269, v271), 1);
																	{ let v = bsl_r(v269, v274, v189); sta_u32(v267, v260, v); }
																	v278 = bsl_r(v260, add_r(v208, splat(1u32 as u32)), v208);
																	(v247, v248, v249) = (v258, v278, v257);
																	break 'b48;
																} else {
																	(v247, v248, v249) = (v258, v208, v257);
																	break 'b48;
																}
															} else {
																(v247, v248, v249) = (v241, v208, v240);
																break 'b48;
															}
														} else {
															(v247, v248, v249) = (v210, v208, v209);
															break 'b48;
														}
													}
													v250 = bic_r(v171, v247);
													v251 = bic_r(v250, v105);
													(v175, v176, v177, v178, v179) = (v247, v251, v191, v248, v249);
													break 'b28;
												} else {
													(v175, v176, v177, v178, v179) = (v169, v36, v137, v140, v168);
													break 'b28;
												}
											} else {
												(v175, v176, v177, v178, v179) = (v139, v36, v137, v140, v138);
												break 'b28;
											}
										}
										'b38: {
											v180 = bic_r(v145, v175);
											v181 = bic_r(v180, v176);
											v182 = bic_r(v181, v105);
											v183 = any(&v182);
											if v183 {
												'b45: {
													v282 = bsl_r(v182, add_r(v177, splat(1u32 as u32)), v177);
													v284 = ceq_r(v153, splat(19u32 as u32));
													v285 = and_r(v182, v284);
													v286 = bic_r(v182, v284);
													v287 = any(&v285);
													if v287 {
														v298 = ceq_r(v178, splat(0u32 as u32));
														v299 = and_r(v285, v298);
														v300 = bsl_r(v299, splat(3u32 as u32), v179);
														v301 = orr_r(v175, v299);
														v302 = bic_r(v285, v301);
														v303 = bic_r(v302, v176);
														v304 = bic_r(v303, v105);
														v305 = any(&v304);
														if v305 {
															v312 = fla((fp as u64).wrapping_add(21248), 4);
															v315 = mul64(cat_w(sub_r(v178, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
															v316 = add64(v312, shl64(v315, (5u64 as u32) % 64));
															v317 = lda_u32(v316, v304);
															v319 = ceq_r(v317, splat(0u32 as u32));
															v320 = bic_r(v304, v319);
															{ let v = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32)); sta_u32(v316, v304, v); }
															(v308, v309) = (v300, v301);
															break 'b45;
														} else {
															(v308, v309) = (v300, v301);
															break 'b45;
														}
													} else {
														(v308, v309) = (v179, v175);
														break 'b45;
													}
												}
												v310 = any(&v286);
												if v310 {
													'b57: {
														v325 = cge_r(v153, splat(4u32 as u32));
														v328 = and_r(v325, cle_r(v153, splat(18u32 as u32)));
														v329 = and_r(v286, v328);
														v330 = bic_r(v286, v328);
														v331 = any(&v329);
														if v331 {
															v335 = clt_r(v178, splat(2u32 as u32));
															v336 = and_r(v329, v335);
															v337 = bsl_r(v336, splat(3u32 as u32), v308);
															v338 = orr_r(v309, v336);
															v339 = bic_r(v329, v338);
															v340 = bic_r(v339, v176);
															v341 = bic_r(v340, v105);
															v342 = any(&v341);
															if v342 {
																v352 = bsl_r(v341, sub_r(v178, splat(1u32 as u32)), v178);
																v353 = fla((fp as u64).wrapping_add(21248), 4);
																v356 = mul64(cat_w(sub_r(v352, splat(1u32 as u32)), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																v357 = add64(v353, shl64(v356, (5u64 as u32) % 64));
																v358 = lda_u32(v357, v341);
																v360 = mul64(cat_w(v352, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
																v362 = lda_u32(add64(v353, shl64(v360, (5u64 as u32) % 64)), v341);
																v363 = (words1(v153)[first(&v341) & 7] as u32);
																v364 = (words1(v358)[first(&v341) & 7] as u32);
																v365 = (words1(v362)[first(&v341) & 7] as u32);
																v366 = ib7be6f6affccec88(cx, fp.wrapping_add(25088), v341, v363, v364, v365);
																{ let v = splat(v366 as u32); sta_u32(v357, v341, v); }
																(v345, v346, v347) = (v337, v338, v352);
																break 'b57;
															} else {
																(v345, v346, v347) = (v337, v338, v178);
																break 'b57;
															}
														} else {
															(v345, v346, v347) = (v308, v309, v178);
															break 'b57;
														}
													}
													v348 = bsl_r(v330, splat(1u32 as u32), v345);
													v349 = orr_r(v346, v330);
													(v290, v291, v292, v293) = (v349, v282, v348, v347);
													break 'b38;
												} else {
													(v290, v291, v292, v293) = (v309, v282, v308, v178);
													break 'b38;
												}
											} else {
												(v290, v291, v292, v293) = (v175, v177, v179, v178);
												break 'b38;
											}
										}
										v294 = bic_r(v145, v290);
										v295 = bic_r(v294, v105);
										(v136, v137, v138, v139, v140) = (v295, v291, v292, v290, v293);
										continue 'l17;
									} else {
										v134 = v138;
										break 'b12;
									}
								} else {
									v134 = v138;
									break 'b12;
								}
							}
						}
					}
				}
				if v107 {
					v371 = cne_r(v134, splat(0u32 as u32));
					v372 = and_r(v106, v371);
					v373 = any(&v372);
					if v373 {
						(((v83 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v134))[last(&v372)] as u32));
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
		}
	}
}

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id25fb7aaa25a2579(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v159: u32;
	let mut v162: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32_o(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i35979185d866a8a7(cx, fp.wrapping_add(34816), v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = ifbc35744496247e8(cx, fp.wrapping_add(33280), v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i8f09c859031d3867(cx, fp.wrapping_add(33280), v60, v64, a2);
						v67 = bsl_r(v60, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((fp as u64).wrapping_add(8448), 368);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((fp as u64).wrapping_add(20224), 368);
						v85 = (l64(a0)[first(&v75) & 7] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 7] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							i5e99fbf3d44a9dce(cx, fp.wrapping_add(33280), v75, a0, v80, v81, a2, v83);
							v98 = fla((fp as u64).wrapping_add(52224), 368);
							cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						} else {
							i530edc3c08faf832(cx, fp.wrapping_add(33280), v75, v85, v80, v89, a2, v83);
							v102 = fla((fp as u64).wrapping_add(52224), 368);
							cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						}
					}
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20224), &v75, 368);
					v106 = ic9aa805bd7720dc1(cx, fp.wrapping_add(33280), v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(splat(v128 as u32), v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i2c82e3d3c14eba47(cx, fp.wrapping_add(33280), v145, add64(v78, splat64(184u64 as u64)), v109, splat(v128 as u32));
													v151 = lda_u64(a1, v145);
													v152 = ic3769cb257134eb6(cx, fp.wrapping_add(33280), v145, v151, a2, splat(v128 as u32));
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v159 = v128.wrapping_add(1u32);
														(v127, v128, v129) = (v155, v159, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v162 = ic9aa805bd7720dc1(cx, fp.wrapping_add(33280), v138, v78);
											(v108, v109, v110, v111) = (v138, v162, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i4d6b9e9e49dab57d(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

