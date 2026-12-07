//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `fx_rounds_own`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf403a0db325eb28(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v16: bool;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: u32;
	let mut v26: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v36: bool;
	let mut v40: u32;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v15 = ieac98bca97f27fe0(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
		v16 = (v15 != 4294967295u32);
		if v16 {
			v18 = (v12 != 0u32);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v16;
			break 'b3;
		}
	}
	'b6: {
		if v21 {
			v24 = v14.wrapping_mul(8u32).wrapping_add(v15);
			v26 = (((a0.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v32 = (((a0.wrapping_add(((v26.wrapping_add(128u32.wrapping_mul(v24)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
			v33 = (v32 != 0u32);
			v36 = v33;
			break 'b6;
		} else {
			v36 = v21;
			break 'b6;
		}
	}
	'b9: {
		if v36 {
			v40 = v15;
			break 'b9;
		} else {
			v40 = 4294967295u32;
			break 'b9;
		}
	}
	return v40;
}

/// `state_owner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf407f187bdb1c6c(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v9: u32;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v14: u32;
	let mut v30: R<1>;
	let mut v31: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v32: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v42: u32;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v43: R<1>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v9);
			'l3: loop {
				'b9: {
					v15 = (fp as u64).wrapping_add(8960);
					v16 = (fp as u64).wrapping_add(20992);
					if9fb45c3361d9b6d(cx, fp.wrapping_add(12288), v0, a0, v12, v15.wrapping_sub(v16));
					v19 = fla((fp as u64).wrapping_add(8960), 80);
					v20 = (l64(v19)[first(&v0) & 7] as u64);
					core::ptr::copy((v20 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v23 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v25 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v23)) {
						'b10: {
							if ((a2 < v25)) {
								v42 = v12;
								break 'b10;
							} else {
								v42 = 4294967295u32;
								break 'b10;
							}
						}
						v43 = orr_r(v13, v0);
						(v45, v46, v47) = (v43, v12, v42);
						break 'b9;
					} else {
						(v45, v46, v47) = (v13, v27, v14);
						break 'b9;
					}
				}
				v48 = bic_r(v0, v45);
				v49 = any(&v48);
				if v49 {
					if ((v46 != 4294967295u32)) {
						(v12, v13, v14) = (v46, v45, v47);
						continue 'l3;
					} else {
						(v30, v31) = (v45, v47);
						break 'b4;
					}
				} else {
					(v30, v31) = (v45, v47);
					break 'b4;
				}
			}
		} else {
			(v30, v31) = (v4, v9);
			break 'b4;
		}
	}
	v32 = bic_r(v0, v30);
	return (if any(&v32) { 4294967295u32 } else { v31 });
}

/// `ic_lower_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf4c922136e47557(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) -> u32 {
	let mut v1: R<1>;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v18: u32;
	let mut v14: u32;
	let mut v15: i64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v27: bool;
	'b4: {
		v1 = k;
		v8 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, v8);
			'l3: loop {
				'b7: {
					v14 = v11.wrapping_add(v12).checked_div(2u32).unwrap_or(0);
					v15 = if0d75ac059785aa6(cx, fp.wrapping_add(2048), v1, a0, v14);
					if ((v15 < a1)) {
						v22 = v14.wrapping_add(1u32);
						(v25, v26) = (v22, v12);
						break 'b7;
					} else {
						(v25, v26) = (v11, v14);
						break 'b7;
					}
				}
				v27 = any(&v1);
				if v27 {
					if ((v25 < v26)) {
						(v11, v12) = (v25, v26);
						continue 'l3;
					} else {
						v18 = v25;
						break 'b4;
					}
				} else {
					v18 = v25;
					break 'b4;
				}
			}
		} else {
			v18 = 0u32;
			break 'b4;
		}
	}
	return v18;
}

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

/// `k0_pass_stmts_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfbc30aab584c215(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = i31b9e7e0ef1cfb55(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `ch_kderived`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfdac097d8d66812(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v31: R<1>;
	'b3: {
		v0 = k;
		v10 = cne_r(a2, splat(4294967295u32 as u32));
		v13 = and_r(v10, splat(if ((a3 < 64u32)) { u32::MAX } else { 0 }));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v17 = add_r(add_r(a2, splat(2712u32 as u32)), splat(a3 as u32));
		v20 = ldg_u8_o(base_on(&v14, 0u64.wrapping_add((a1 as u64))), ix_on(v14, v17), 1);
		v23 = and_r(cne_r(v20, splat(0u32 as u32)), splat(1));
		v24 = any(&v15);
		if v24 {
			v26 = i4da80409901c91b8(cx, fp.wrapping_add(8704), v15, a0, a4);
			v28 = bsl_r(v15, and_r(v26, splat(1)), v23);
			v31 = v28;
			break 'b3;
		} else {
			v31 = v23;
			break 'b3;
		}
	}
	return cne_r(v31, R([vdupq_n_u32(0); 1]));
}

/// `parts_seal`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id022879ecbc327b8(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u32, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: u32;
	let mut v31: u32;
	let mut v35: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: bool;
	let mut v141: u32;
	let mut v142: R<1>;
	let mut v51: u32;
	let mut v147: bool;
	let mut v144: R<1>;
	let mut v54: u32;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v156: R<1>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v166: R<1>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: u64;
	let mut v177: u64;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v138: u32;
	let mut v185: R<2>;
	let mut v186: R<1>;
	let mut v189: R<1>;
	let mut v203: u64;
	let mut v208: u64;
	let mut v65: bool;
	let mut v195: R<2>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v200: u32;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v81: R<1>;
	let mut v87: R<1>;
	let mut v85: R<1>;
	let mut v92: R<1>;
	let mut v96: R<1>;
	let mut v94: R<1>;
	let mut v130: u32;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: R<1>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v124: R<1>;
	'b3: {
		v4 = k;
		v17 = ceq_r(a2, splat(0u32 as u32));
		v18 = and_r(v4, v17);
		v19 = any(&v18);
		if v19 {
			(((a4.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(a1);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b7: {
		v27 = (((a4.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		if ((1u32 < v27)) {
			v31 = 1u32;
			'l6: loop {
				v32 = v31.wrapping_shl(1u32 as u32);
				v33 = any(&v4);
				if v33 {
					if ((v32 < v27)) {
						v31 = v32;
						continue 'l6;
					} else {
						v35 = v32;
						break 'b7;
					}
				} else {
					v35 = v32;
					break 'b7;
				}
			}
		} else {
			v35 = 1u32;
			break 'b7;
		}
	}
	v44 = 2u32;
	'l10: loop {
		'b17: {
			v45 = any(&v4);
			if v45 {
				v48 = ((v44 <= v35));
				if v48 {
					'b24: {
						v51 = v44.wrapping_shr(1u32 as u32);
						if v45 {
							if ((v51 > 0u32)) {
								v54 = v51;
								'l28: loop {
									(v63, v64) = (v4, a2);
									'l35: loop {
										'b43: {
											v65 = any(&v63);
											if v65 {
												v70 = clt_r(v64, splat(v35.checked_div(2u32).unwrap_or(0) as u32));
												v71 = and_r(v63, v70);
												v72 = any(&v71);
												if v72 {
													'b48: {
														v75 = { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v71); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
														v76 = { let w0 = words1(v64); let w1 = words1(splat(v54 as u32)); let mut _o = [0u32; 8]; let mut _m = bits(&v71); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); } regs1(_o) };
														v77 = (v54 == v51);
														if v77 {
															v81 = add_r(mul_r(v75, splat(v44 as u32)), v76);
															v87 = v81;
															break 'b48;
														} else {
															v85 = add_r(mul_r(mul_r(v75, splat(2u32 as u32)), splat(v54 as u32)), v76);
															v87 = v85;
															break 'b48;
														}
													}
													'b54: {
														if v77 {
															v92 = sub_r(sub_r(add_r(mul_r(v75, splat(v44 as u32)), splat(v44 as u32)), splat(1u32 as u32)), v76);
															v96 = v92;
															break 'b54;
														} else {
															v94 = add_r(v87, splat(v54 as u32));
															v96 = v94;
															break 'b54;
														}
													}
													'b63: {
														v98 = cge_r(v96, splat(v27 as u32));
														v99 = and_r(v71, v98);
														v100 = bic_r(v71, v99);
														v101 = any(&v100);
														if v101 {
															v104 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v87));
															v106 = add64(splat64(a0 as u64), cat_w(v104, R([vdupq_n_u32(0); 1])));
															v107 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v104), 1);
															v109 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v96));
															v111 = add64(splat64(a0 as u64), cat_w(v109, R([vdupq_n_u32(0); 1])));
															v112 = ld_u64((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v100, v109), 1);
															v114 = lt64s(v112, v107);
															v115 = and_r(v100, v114);
															v116 = any(&v115);
															if v116 {
																{ let i = words1(v104); stj_u64(v115, v112, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																{ let i = words1(v109); stj_u64(v115, v107, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																break 'b63;
															} else {
																break 'b63;
															}
														} else {
															break 'b63;
														}
													}
													if v72 {
														v124 = add_r(v64, splat(a3 as u32));
														(v63, v64) = (v71, v124);
														continue 'l35;
													} else {
														break 'b43;
													}
												} else {
													break 'b43;
												}
											} else {
												break 'b43;
											}
										}
										'b49: {
											if v45 {
												break 'b49;
											} else {
												break 'b49;
											}
										}
										if v45 {
											v130 = v54.wrapping_shr(1u32 as u32);
											if v45 {
												if ((v130 > 0u32)) {
													v54 = v130;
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
								}
							} else {
								break 'b24;
							}
						} else {
							break 'b24;
						}
					}
					if v45 {
						v138 = v44.wrapping_shl(1u32 as u32);
						v44 = v138;
						continue 'l10;
					} else {
						(v141, v142) = (0u32, splat(0u32 as u32));
						break 'b17;
					}
				} else {
					(v141, v142) = (0u32, splat(0u32 as u32));
					break 'b17;
				}
			} else {
				(v141, v142) = (0u32, splat(0u32 as u32));
				break 'b17;
			}
		}
		'l17: loop {
			'b27: {
				if v45 {
					v147 = ((v141 < v27));
					if v147 {
						'b36: {
							v150 = add_r(splat(v141 as u32), a2);
							v151 = clt_r(v150, splat(v27 as u32));
							v152 = v151;
							v153 = and_r(v4, v152);
							v154 = bic_r(v4, v152);
							v156 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v150));
							v159 = ld_u64(base_on(&v153, 0u64.wrapping_add((a0 as u64))), ix_on(v153, v156), 1);
							v160 = bsl_w(v154, splat64((0i64 as i64) as u64), v159);
							v161 = ceq_r(v150, splat(0u32 as u32));
							v162 = v161;
							v163 = bic_r(v153, v162);
							v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), sub_r(v150, splat(1u32 as u32))));
							v169 = ld_u64(base_on(&v163, 0u64.wrapping_add((a0 as u64))), ix_on(v163, v166), 1);
							v173 = and_r(v151, orr_r(v161, ne64(v169, v160)));
							v174 = bic_r(v4, v173);
							v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
							v176 = (fp as u64).wrapping_add(3840);
							v177 = (fp as u64).wrapping_add(8192);
							icabe9f72f5ce9c33(cx, fp.wrapping_add(5120), v4, v175, a2, a3, a4, v176.wrapping_sub(v177));
							v181 = and_r(v4, v173);
							v182 = any(&v181);
							if v182 {
								v185 = fla((fp as u64).wrapping_add(3840), 8);
								v186 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
								v189 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), add_r(v142, v186)));
								{ let i = words1(v189); stj_u64(v181, v160, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b36;
							} else {
								break 'b36;
							}
						}
						v195 = fla((fp as u64).wrapping_add(3844), 8);
						v196 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
						v197 = add_r(v142, v196);
						if v45 {
							v200 = v141.wrapping_add(a3);
							(v141, v142) = (v200, v197);
							continue 'l17;
						} else {
							v144 = v197;
							break 'b27;
						}
					} else {
						v144 = v142;
						break 'b27;
					}
				} else {
					v144 = v142;
					break 'b27;
				}
			}
			if v19 {
				v203 = a0.wrapping_add(320u64);
				(((v203 as u64)) as *mut u64).write_unaligned((l64(cat_w(add_r(splat(16u32 as u32), mul_r(splat(8u32 as u32), v144)), R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				v208 = a0.wrapping_add(328u64);
				(((v208 as u64)) as *mut u64).write_unaligned((l64(cat_w(v144, R([vdupq_n_u32(0); 1])))[last(&v18)] as u64));
				return v144;
			} else {
				return v144;
			}
		}
	}
}

/// `merge_ranges_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0567268a6a25a5b(cx: Cx) {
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
	id85857582c908ab6(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_seal_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id05bb44be6afc615(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v57: R<2>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u64;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: u64;
	let mut v133: u64;
	let mut v135: u32;
	let mut v145: u64;
	let mut v147: u32;
	let mut v151: u64;
	let mut v153: u64;
	let mut v159: u64;
	let mut v161: u32;
	let mut v165: u32;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(55808);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(38912), v8, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v8) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(38912), v8, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(38912), v8, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = v79.wrapping_add(360u64);
			v81 = (((v80 as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v8, v101);
			v103 = bic_r(v8, v102);
			v104 = any(&v103);
			if v104 {
				v107 = cne_r(v94, splat(0u32 as u32));
				v108 = and_r(v103, v107);
				v109 = orr_r(v102, v108);
				v110 = bic_r(v103, v109);
				v111 = any(&v110);
				if v111 {
					'b14: {
						v114 = (fp as u64).wrapping_add(19968);
						v115 = (fp as u64).wrapping_add(58880);
						i1a24eaf414c40895(cx, fp.wrapping_add(38912), v110, v53, v68, v71, false, v114.wrapping_sub(v115));
						v119 = (((v114.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v120 = v68.wrapping_add(4u64);
						v121 = (((v120 as u64)) as *const u32).read_unaligned();
						v122 = i3da52405010071fc(cx, fp.wrapping_add(38912), v110, v53, v121);
						v123 = (fp as u64).wrapping_add(33792);
						v124 = (fp as u64).wrapping_add(41984);
						i7e58f0dc5a9ddae0(cx, fp.wrapping_add(38912), v110, v122, v119, v123.wrapping_sub(v124));
						v128 = (((v123.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v129 = (((v120 as u64)) as *const u32).read_unaligned();
						v130 = i3da52405010071fc(cx, fp.wrapping_add(38912), v110, v53, v129);
						v131 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v133 = (((v131 as u64)) as *const u64).read_unaligned();
						v135 = (((v133.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v135 != 0u32)))) {
							ie87627a6b30b2089(cx, fp.wrapping_add(38912), v110, v114, v130);
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						idc05c17ea595cf45(cx, fp.wrapping_add(38912), v110, v114, v123, v130, 0u64);
						core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
						v145 = (((v131 as u64)) as *const u64).read_unaligned();
						v147 = (((v145.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v147 != 0u32)))) {
							v151 = v79.wrapping_add(372u64);
							v153 = (((v130.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v151 as u64)) as *mut u32).write_unaligned(((v153 as u32)));
							break 'b17;
						} else {
							break 'b17;
						}
					}
					core::ptr::copy((v123 as u64) as *const u8, (v131 as u64) as *mut u8, 64);
					v159 = (((v131 as u64)) as *const u64).read_unaligned();
					v161 = (((v159.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v161 != 0u32)) {
						v165 = (((v128.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v80 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v165)));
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

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id091aad7e728209c(cx: Cx) {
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
		v35 = (cx.tg as u64).wrapping_add(528);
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
	ib31cb94eff54fb56(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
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

/// `wave_gate_gate`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0d4f75bf708d76f(cx: Cx) {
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
	i8f89128415a1bacd(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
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

/// `chains_names_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0dca88de485e2c2(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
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
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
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
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0de472d7ffa907f(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: u32, a6: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v20: i64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v37: R<1>;
	let mut v46: bool;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v66: R<1>;
	let mut v69: u32;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: u64;
	let mut v143: u64;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v165: bool;
	let mut v107: bool;
	let mut v137: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v167: R<1>;
	let mut v109: R<1>;
	let mut v112: R<1>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v168: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v190: R<1>;
	let mut v191: u32;
	let mut v192: R<1>;
	let mut v186: R<1>;
	let mut v193: bool;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v200: R<1>;
	let mut v203: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v195: R<1>;
	let mut v289: R<1>;
	let mut v213: u32;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v225: R<2>;
	let mut v226: R<1>;
	let mut v229: R<1>;
	let mut v232: R<2>;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v240: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v253: R<2>;
	let mut v254: R<1>;
	let mut v257: R<1>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v271: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v272: bool;
	let mut v286: u32;
	let mut v275: R<1>;
	let mut v276: R<1>;
	let mut v277: bool;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v283: R<1>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = ceq_r(a6, splat(4294967295u32 as u32));
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43, v44, v45) = (v32, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v46 = any(&v39);
					if v46 {
						v54 = add_r(a2, splat(8u32 as u32));
						v57 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v39, v54), 1);
						v58 = clt_r(splat(v40 as u32), v57);
						v61 = and_r(v58, clt_r(v41, splat(2u32 as u32)));
						v62 = and_r(v39, v61);
						v63 = any(&v62);
						if v63 {
							'b16: {
								v66 = i1fbf4fccf61dfe87(cx, fp.wrapping_add(37376), v62, v28, a3, v40);
								v69 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v40)));
								v70 = add_r(a2, splat(v69 as u32));
								v73 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v62, v70), 1);
								v74 = ceq_r(v66, splat(4294967295u32 as u32));
								v75 = cne_r(v73, splat(1u32 as u32));
								v77 = and_r(v75, cne_r(v73, splat(4u32 as u32)));
								v81 = orr_r(v74, and_r(v77, cne_r(v73, splat(5u32 as u32))));
								v82 = and_r(v62, v81);
								v83 = bic_r(v62, v82);
								v84 = bic_r(v83, v31);
								v85 = any(&v84);
								if v85 {
									'b18: {
										v89 = ceq_r(v73, splat(1u32 as u32));
										v90 = and_r(v84, v89);
										v91 = bic_r(v84, v89);
										v92 = any(&v90);
										if v92 {
											v103 = i1fba7519e54b3963(cx, fp.wrapping_add(37376), v90, a0, v28, a3, a4, a5, v40);
											v106 = v103;
											break 'b18;
										} else {
											v106 = splat64(v20 as u64);
											break 'b18;
										}
									}
									'b28: {
										v107 = any(&v91);
										if v107 {
											v109 = add_r(v70, splat(8u32 as u32));
											v112 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v109), 1);
											v113 = cat_w(v112, R([vdupq_n_u32(0); 1]));
											v114 = add_r(v70, splat(12u32 as u32));
											v117 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v91, v114), 1);
											v122 = bsl_w(v91, orr_r(v113, shl64(cat_w(v117, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), v106);
											v125 = v122;
											break 'b28;
										} else {
											v125 = v106;
											break 'b28;
										}
									}
									v127 = ceq_r(v41, splat(0u32 as u32));
									v128 = and_r(v84, v127);
									v129 = bic_r(v84, v127);
									v130 = bsl_r(v128, v66, v42);
									v131 = bsl_w(v128, v125, v43);
									v132 = bsl_r(v129, v66, v44);
									v133 = bsl_w(v129, v125, v45);
									v135 = bsl_r(v84, add_r(v41, splat(1u32 as u32)), v41);
									(v95, v96, v97, v98, v99) = (v135, v130, v131, v132, v133);
									break 'b16;
								} else {
									(v95, v96, v97, v98, v99) = (v41, v42, v43, v44, v45);
									break 'b16;
								}
							}
							v100 = bic_r(v62, v31);
							v101 = any(&v100);
							if v101 {
								v137 = v40.wrapping_add(1u32);
								(v39, v40, v41, v42, v43, v44, v45) = (v100, v137, v95, v96, v97, v98, v99);
								continue 'l3;
							} else {
								(v48, v49, v50, v51, v52) = (v95, v96, v98, v97, v99);
								break 'b9;
							}
						} else {
							(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
							break 'b9;
						}
					} else {
						(v48, v49, v50, v51, v52) = (v41, v42, v44, v43, v45);
						break 'b9;
					}
				}
				if v33 {
					v140 = fla((fp as u64).wrapping_add(11776), 368);
					v141 = fla((fp as u64).wrapping_add(23552), 368);
					v142 = (fp as u64).wrapping_add(23552);
					v143 = (fp as u64).wrapping_add(55296);
					ia4566d0e3873dd41(cx, fp.wrapping_add(37376), v32, a0, a6, v142.wrapping_sub(v143));
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v32, 368);
					v147 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v32, v48, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v149 = fla((fp as u64).wrapping_add(12056), 368);
					v150 = cat_w(v49, R([vdupq_n_u32(0); 1]));
					stj_u64(v32, orr_r(v150, shl64(cat_w(v50, R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v155 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v32, v51, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v157 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v32, v52, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v159 = i8af6f65f4756175c(cx, fp.wrapping_add(37376), v32, v140);
					(v162, v163, v164) = (v32, v159, splat(4294967295u32 as u32));
					'l17: loop {
						'b27: {
							v165 = any(&v162);
							if v165 {
								v171 = cne_r(v163, splat(4294967295u32 as u32));
								v172 = and_r(v162, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = cge_r(v163, v164);
										v178 = and_r(v172, v177);
										v179 = bic_r(v172, v178);
										v180 = bic_r(v179, v31);
										v181 = any(&v180);
										if v181 {
											(v190, v191, v192) = (v180, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l31: loop {
												'b39: {
													v193 = any(&v190);
													if v193 {
														v200 = add_r(a2, splat(8u32 as u32));
														v203 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v190, v200), 1);
														v206 = and_r(clt_r(splat(v191 as u32), v203), v192);
														v207 = and_r(v190, v206);
														v208 = any(&v207);
														if v208 {
															'b42: {
																v213 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v191)));
																v214 = add_r(a2, splat(v213 as u32));
																v217 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v207, v214), 1);
																v219 = ceq_r(v217, splat(3u32 as u32));
																v220 = and_r(v207, v219);
																v221 = bic_r(v207, v219);
																v222 = any(&v220);
																if v222 {
																	v225 = i842aab9cff69ff0a(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, v191);
																	v226 = add_r(v214, splat(4u32 as u32));
																	v229 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v220, v226), 1);
																	v232 = i38b7a009ffc25c1a(cx, fp.wrapping_add(37376), v220, a0, v28, a3, a6, v163, and_r(R([{ let r = 0usize; vshlq_u32(v229.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
																	v234 = bsl_r(v220, eq64(v225, v232), v192);
																	v237 = v234;
																	break 'b42;
																} else {
																	v237 = v192;
																	break 'b42;
																}
															}
															'b47: {
																v238 = any(&v221);
																if v238 {
																	'b48: {
																		v240 = ceq_r(v217, splat(4u32 as u32));
																		v243 = orr_r(v240, ceq_r(v217, splat(5u32 as u32)));
																		v244 = and_r(v221, v243);
																		v245 = bic_r(v221, v243);
																		v246 = any(&v244);
																		if v246 {
																			v253 = i842aab9cff69ff0a(cx, fp.wrapping_add(37376), v244, a0, v28, a3, a6, v163, v191);
																			v254 = add_r(v214, splat(8u32 as u32));
																			v257 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v254), 1);
																			v258 = cat_w(v257, R([vdupq_n_u32(0); 1]));
																			v259 = add_r(v214, splat(12u32 as u32));
																			v262 = ld_u32((0u64.wrapping_add((v26 as u64))) as *const u8, ix_on(v244, v259), 1);
																			v268 = bsl_r(v244, eq64(v253, orr_r(v258, shl64(cat_w(v262, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v237);
																			v271 = v268;
																			break 'b48;
																		} else {
																			v271 = v237;
																			break 'b48;
																		}
																	}
																	v272 = any(&v245);
																	if v272 {
																		v275 = ceq_r(v217, splat(1u32 as u32));
																		v276 = and_r(v245, v275);
																		v277 = any(&v276);
																		if v277 {
																			v280 = i842aab9cff69ff0a(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a6, v163, v191);
																			v281 = i1fba7519e54b3963(cx, fp.wrapping_add(37376), v276, a0, v28, a3, a4, a5, v191);
																			v283 = bsl_r(v276, eq64(v280, v281), v271);
																			v249 = v283;
																			break 'b47;
																		} else {
																			v249 = v271;
																			break 'b47;
																		}
																	} else {
																		v249 = v271;
																		break 'b47;
																	}
																} else {
																	v249 = v237;
																	break 'b47;
																}
															}
															v250 = bic_r(v207, v31);
															v251 = any(&v250);
															if v251 {
																v286 = v191.wrapping_add(1u32);
																(v190, v191, v192) = (v250, v286, v249);
																continue 'l31;
															} else {
																v195 = v249;
																break 'b39;
															}
														} else {
															v195 = v192;
															break 'b39;
														}
													} else {
														v195 = v192;
														break 'b39;
													}
												}
												v196 = v195;
												v197 = and_r(v180, v196);
												v198 = bsl_r(v197, v163, v164);
												v186 = v198;
												break 'b32;
											}
										} else {
											v186 = v164;
											break 'b32;
										}
									}
									v187 = bic_r(v172, v31);
									v188 = any(&v187);
									if v188 {
										v289 = i8af6f65f4756175c(cx, fp.wrapping_add(37376), v187, v140);
										(v162, v163, v164) = (v187, v289, v186);
										continue 'l17;
									} else {
										v167 = v186;
										break 'b27;
									}
								} else {
									v167 = v164;
									break 'b27;
								}
							} else {
								v167 = v164;
								break 'b27;
							}
						}
						v168 = bsl_r(v32, v167, splat(4294967295u32 as u32));
						v37 = v168;
						break 'b4;
					}
				} else {
					v37 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `consolidate_xpasses_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id139e5146f604102(cx: Cx) {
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
	i839ef70905ddcdfa(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id14e504e4781464d(cx: Cx) {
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
	ib5d3bd5835417e59(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `order_fences_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1510def32074da3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v41: bool;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v58: R<2>;
	let mut v59: u64;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v70: u64;
	let mut v72: u64;
	let mut v85: u32;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u64;
	let mut v100: u32;
	let mut v101: bool;
	let mut v111: u32;
	let mut v112: bool;
	let mut v115: R<1>;
	let mut v126: R<1>;
	let mut v122: u32;
	let mut v124: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v128: R<1>;
	let mut v133: u64;
	let mut v134: u32;
	let mut v139: R<1>;
	let mut v144: u64;
	let mut v147: u64;
	let mut v148: u64;
	let mut v150: u64;
	let mut v151: u64;
	let mut v155: u32;
	let mut v157: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v161: u32;
	let mut v162: u64;
	let mut v163: bool;
	let mut v166: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v174: u32;
	let mut v170: u32;
	let mut v176: u32;
	v6 = k;
	v41 = false;
	v46 = 0u32;
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7680);
	v55 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v54.wrapping_sub(v55));
	v58 = fla((fp as u64).wrapping_add(7680), 176);
	v59 = (l64(v58)[first(&v6) & 7] as u64);
	core::ptr::copy((v59 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v62 = cne_r(a27, splat(0u32 as u32));
	v63 = and_r(v6, v62);
	v64 = bic_r(v6, v63);
	v65 = any(&v64);
	if v65 {
		'b7: {
			if ((v47 == 0u32)) {
				v70 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v54 as u64) as *const u8, (v70 as u64) as *mut u8, 176);
				v72 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v64, v70);
				if ((v72 != 0u64)) {
					(((v72.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v72.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v65 {
				if ((0u32 < v49)) {
					(v85, v86, v87) = (0u32, splat(v46 as u32), splat(if v41 { u32::MAX } else { 0 }));
					'l13: loop {
						'b18: {
							v93 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v94 = a4.wrapping_add(v93);
							v95 = a5.wrapping_add(v93);
							v100 = (((v94.wrapping_add((((32u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v101 = (v100 != 0u32);
							if v101 {
								'b19: {
									v111 = (((v95.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v112 = (v111 != 0u32);
									if v112 {
										v126 = splat(if v112 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v122 = (((v95.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v124 = bsl_r(v64, splat(if ((v122 != 0u32)) { u32::MAX } else { 0 }), splat(if v112 { u32::MAX } else { 0 }));
										v126 = v124;
										break 'b19;
									}
								}
								v128 = bsl_r(v64, ceq_r(v126, R([vdupq_n_u32(0); 1])), splat(if v101 { u32::MAX } else { 0 }));
								v115 = v128;
								break 'b18;
							} else {
								v115 = splat(if v101 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v116 = v115;
							v117 = and_r(v64, v116);
							v118 = any(&v117);
							if v118 {
								v133 = v94.wrapping_add((((160u32.wrapping_add(v47) as u64)).wrapping_mul(4u64)));
								v134 = (((v133 as u64)) as *const u32).read_unaligned();
								(((v133 as u64)) as *mut u32).write_unaligned(v134.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b27: {
							v139 = bic_r(v64, v116);
							if v118 {
								v144 = a1.wrapping_add((((v85.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
								v147 = a2.wrapping_add(((v85.wrapping_mul(v53) as u64)));
								v148 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v54 as u64) as *const u8, (v148 as u64) as *mut u8, 176);
								v150 = (fp as u64).wrapping_add(32512);
								v151 = (fp as u64).wrapping_add(52224);
								if23eb1d1ccae4e69(cx, fp.wrapping_add(37888), v117, v148, v144, v147, v150.wrapping_sub(v151));
								v155 = (((v150.wrapping_add(112u64) as u64)) as *const u32).read_unaligned();
								v157 = ((((v150.wrapping_add(136u64) as u64)) as *const u8).read_unaligned() != 0);
								v158 = bsl_r(v117, splat(v155 as u32), v86);
								v159 = bsl_r(v117, splat(if v157 { u32::MAX } else { 0 }), v87);
								v161 = (((v144.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v162 = i3da52405010071fc(cx, fp.wrapping_add(37888), v117, v148, v161);
								v163 = v157;
								if v163 {
									(v166, v167, v168) = (0u32, v158, v159);
									break 'b27;
								} else {
									v174 = v155;
									(v166, v167, v168) = (v174, v158, v159);
									break 'b27;
								}
							} else {
								(v166, v167, v168) = (v46, v86, v87);
								break 'b27;
							}
						}
						v170 = (words1(bsl_r(v139, splat(0u32 as u32), splat(v166 as u32)))[first(&v64) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v64, v94, v170);
						if v65 {
							v176 = v85.wrapping_add(1u32);
							if v65 {
								if ((v176 < v49)) {
									(v85, v86, v87) = (v176, v167, v168);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v64);
		return ;
	} else {
		return ;
	}
}

/// `probe_cmp_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1631048b1045f52(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v16: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = add64(a0, splat64(184u64 as u64));
			v14 = lda_u64(v13, v0);
			v16 = lda_u32(add64(a0, splat64(340u64 as u64)), v0);
			v21 = lda_u32_o(add64(v14, cat_w(add_r(v16, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v22 = i40539b7e6fcfa6cc(cx, fp.wrapping_add(1536), v0, a0, v13, v21, a2);
			v26 = v22;
			break 'b3;
		} else {
			v24 = icbca61ba59d940f1(cx, fp.wrapping_add(0), v0, v7, a1, a2);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ch_single`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id169f6ef96028f77(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v8: R<1>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v36: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v124: u64;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v121: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<2>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	v3 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	v16 = false;
	v18 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v19 = if508d75249e34360(cx, fp.wrapping_add(10752), v3, a0, a2, a3, true, (0i64 as i64), (0i64 as i64));
	(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v3, v19, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v8, splat(if v16 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v31 = any(&v21);
			if v31 {
				v40 = cne_r(v22, splat(4294967295u32 as u32));
				v41 = and_r(v21, v40);
				v42 = any(&v41);
				if v42 {
					'b11: {
						v45 = i4145d414ea34cd4f(cx, fp.wrapping_add(18432), v41, a0, splat(v18 as u32), v22, splat(2u32 as u32));
						v46 = bsl_w(v41, v45, v23);
						v47 = i4145d414ea34cd4f(cx, fp.wrapping_add(18432), v41, a0, splat(v18 as u32), v22, splat(3u32 as u32));
						v48 = bsl_w(v41, v47, v24);
						v49 = bsl_r(v41, splat(if false { u32::MAX } else { 0 }), v25);
						v50 = i4145d414ea34cd4f(cx, fp.wrapping_add(10752), v41, a0, splat(v18 as u32), v22, splat(4u32 as u32));
						v51 = i52b4a07ff3b4ea73(cx, fp.wrapping_add(10752), v41, a1, v50);
						v52 = v51;
						v53 = and_r(v41, v52);
						v54 = bic_r(v41, v53);
						v55 = bic_r(v54, v26);
						v56 = any(&v55);
						if v56 {
							v59 = i4145d414ea34cd4f(cx, fp.wrapping_add(10752), v55, a0, splat(v18 as u32), v22, splat(5u32 as u32));
							v60 = i17a1e2434edb61cd(cx, fp.wrapping_add(10752), v55, a0, a2, a3, v46, v48);
							v61 = i067df48eef16ca5c(cx, fp.wrapping_add(10752), v55, a1, v59, v60);
							v63 = ceq_r(v61, splat(4294967295u32 as u32));
							v64 = and_r(v55, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v27);
							v66 = orr_r(v26, v64);
							v67 = bic_r(v55, v53);
							v68 = bic_r(v67, v66);
							v69 = any(&v68);
							if v69 {
								v80 = iffc896f9e559c414(cx, fp.wrapping_add(10752), v68, a0, a2, a3, v46, v48, (0i64 as i64));
								v82 = ceq_r(v80, splat(4294967295u32 as u32));
								v83 = and_r(v68, v82);
								v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v65);
								v85 = orr_r(v66, v83);
								v86 = bic_r(v68, v53);
								v87 = bic_r(v86, v85);
								v88 = any(&v87);
								if v88 {
									v91 = cat_w(v80, R([vdupq_n_u32(0); 1]));
									v92 = fla((fp as u64).wrapping_add(9728), 4);
									v124 = (fp as u64).wrapping_add(9728);
									v93 = i00e56dcb5c53030a(cx, fp.wrapping_add(10752), v87, splat64(a0 as u64), a2, v91, v124);
									v95 = cne_r(v93, splat(1u32 as u32));
									v96 = and_r(v87, v95);
									v97 = bsl_r(v96, splat(if false { u32::MAX } else { 0 }), v84);
									v98 = orr_r(v85, v96);
									v99 = bic_r(v87, v53);
									v100 = bic_r(v99, v98);
									v101 = any(&v100);
									if v101 {
										v104 = v28;
										v105 = and_r(v100, v104);
										v106 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v109 = and_r(v28, ne64(v29, v106));
										v110 = and_r(v100, v109);
										v111 = bsl_r(v110, splat(if false { u32::MAX } else { 0 }), v97);
										v112 = orr_r(v98, v110);
										v113 = bic_r(v100, v53);
										v114 = bic_r(v113, v112);
										v115 = bsl_r(v114, splat(if true { u32::MAX } else { 0 }), v30);
										v116 = bsl_r(v114, splat(if true { u32::MAX } else { 0 }), v28);
										v117 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(0) as *const u32).add(8 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(9728)).wrapping_add(128) as *const u32).add(8 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v118 = bsl_w(v114, v117, v29);
										(v72, v73, v74, v75, v76) = (v112, v111, v116, v118, v115);
										break 'b11;
									} else {
										(v72, v73, v74, v75, v76) = (v98, v97, v28, v29, v30);
										break 'b11;
									}
								} else {
									(v72, v73, v74, v75, v76) = (v85, v84, v28, v29, v30);
									break 'b11;
								}
							} else {
								(v72, v73, v74, v75, v76) = (v66, v65, v28, v29, v30);
								break 'b11;
							}
						} else {
							(v72, v73, v74, v75, v76) = (v26, v27, v28, v29, v30);
							break 'b11;
						}
					}
					v77 = bic_r(v41, v72);
					v78 = any(&v77);
					if v78 {
						v121 = ied41616763bc5718(cx, fp.wrapping_add(10752), v77, a0, a2, a3, v49, v46, v48);
						(v21, v22, v23, v24, v25, v26, v27, v28, v29, v30) = (v77, v121, v46, v48, v49, v72, v73, v74, v75, v76);
						continue 'l1;
					} else {
						(v33, v34, v35) = (v72, v76, v73);
						break 'b6;
					}
				} else {
					(v33, v34, v35) = (v26, v30, v27);
					break 'b6;
				}
			} else {
				(v33, v34, v35) = (v26, v30, v27);
				break 'b6;
			}
		}
		v36 = bic_r(v3, v33);
		return bsl_r(v36, v34, v35);
	}
}

/// `ord_place_pass`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id18d24bbd2eabb66(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: R<1>) {
	let mut v0: R<1>;
	let mut v13: u64;
	let mut v14: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v0 = k;
		v13 = a1.wrapping_add(((a2.wrapping_add(4u32) as u64)));
		v14 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v14 != 0u32)) {
			v19 = a5;
			break 'b3;
		} else {
			v19 = a4;
			break 'b3;
		}
	}
	'b6: {
		v20 = (((v13 as u64)) as *const u32).read_unaligned();
		if ((v20 != 0u32)) {
			v25 = a4;
			break 'b6;
		} else {
			v25 = a5;
			break 'b6;
		}
	}
	v28 = (((a1.wrapping_add(((a2 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = i1a534be7628428ac(cx, fp.wrapping_add(6144), v0, a0, a3, v19, a6, v28, a7);
	v31 = add_r(splat(v25 as u32), mul_r(splat(4u32 as u32), v29));
	v33 = add64(splat64(a3 as u64), cat_w(v31, R([vdupq_n_u32(0); 1])));
	v35 = add_r(splat(v19 as u32), mul_r(splat(4u32 as u32), a7));
	v38 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v0, v35), 1);
	stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v31, 1, v0, v38);
	return ;
}

/// `merge_encwords_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1a5584ae364c757(cx: &Cx, fp: *mut u8, k: R<1>, a3: R<2>, a27: u32, a28: R<1>) {
	let a0: u64 = (*cx.argv.add(0) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(1) as *const u64).read_unaligned();
	let a2: u64 = (*cx.argv.add(2) as *const u64).read_unaligned();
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
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: R<2>;
	let mut v49: u64;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v58: u32;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<2>;
	let mut v67: R<1>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v131: u64;
	let mut v132: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v141: R<1>;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v159: u64;
	v6 = k;
	v44 = (fp as u64).wrapping_add(7936);
	v45 = (fp as u64).wrapping_add(73728);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(56832), v6, v44.wrapping_sub(v45));
	v48 = fla((fp as u64).wrapping_add(7936), 176);
	v49 = (l64(v48)[first(&v6) & 7] as u64);
	core::ptr::copy((v49 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = if873a0907899c359(cx, fp.wrapping_add(56832), v6, a3, a27);
	v53 = ceq_r(v51, splat(4294967295u32 as u32));
	v54 = and_r(v6, v53);
	v55 = bic_r(v6, v54);
	v56 = any(&v55);
	if v56 {
		v58 = (words1(v51)[first(&v55) & 7] as u32);
		v59 = i27891ce86ca6cef4(cx, fp.wrapping_add(56832), v55, a3, v58);
		v61 = lda_u32(add64(a3, splat64(12u64 as u64)), v55);
		v62 = mul_r(v51, v61);
		v65 = add64(splat64(a1 as u64), mul64(cat_w(v62, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
		v67 = lda_u32(add64(a3, splat64(16u64 as u64)), v55);
		v70 = add64(splat64(a2 as u64), cat_w(mul_r(v51, v67), R([vdupq_n_u32(0); 1])));
		v74 = mul_r(v51, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
		v76 = mul64(cat_w(v74, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
		v77 = add64(splat64(a4 as u64), v76);
		v78 = add64(splat64(a5 as u64), v76);
		v80 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u32, v74.0[r], v55.0[r]) }]);
		v81 = cne_r(v80, splat(0u32 as u32));
		v82 = v81;
		v83 = bic_r(v55, v82);
		v85 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)) as *const u32, v74.0[r], v83.0[r]) }]);
		v88 = orr_r(v81, cne_r(v85, splat(0u32 as u32)));
		v89 = and_r(v55, v88);
		v90 = orr_r(v54, v89);
		v91 = bic_r(v55, v90);
		v92 = any(&v91);
		if v92 {
			v97 = add_r(mul_r(sub_r(splat(a27 as u32), v59), splat(8u32 as u32)), a28);
			v98 = lda_u32(a3, v91);
			v103 = lda_u32_o(add64(v77, mul64(cat_w(add_r(splat(0u32 as u32), v98), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v91);
			v105 = cge_r(v97, v103);
			v106 = and_r(v91, v105);
			v107 = orr_r(v90, v106);
			v108 = bic_r(v91, v107);
			v109 = any(&v108);
			if v109 {
				'b9: {
					v112 = fla((fp as u64).wrapping_add(19968), 216);
					v113 = (l64(v65)[first(&v108) & 7] as u64);
					v114 = (l64(v70)[first(&v108) & 7] as u64);
					v115 = (fp as u64).wrapping_add(19968);
					v116 = (fp as u64).wrapping_add(76800);
					i141ad6184d17b940(cx, fp.wrapping_add(56832), v108, v44, v113, v114, false, v115.wrapping_sub(v116));
					v120 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
					v121 = add64(v65, splat64(4u64 as u64));
					v122 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v62.0[r], v108.0[r]) }]);
					v123 = i6c2029adf23c09f0(cx, fp.wrapping_add(56832), v108, v44, v122);
					v124 = (l64(v123)[first(&v108) & 7] as u64);
					v126 = eq64(v123, splat64(v124 as u64));
					v127 = bic_r(v108, v126);
					v128 = any(&v127);
					if v128 {
						v131 = (fp as u64).wrapping_add(33792);
						v132 = (fp as u64).wrapping_add(59904);
						ic40d464542a5e34a(cx, fp.wrapping_add(56832), v108, v123, v120, v131.wrapping_sub(v132));
						break 'b9;
					} else {
						v136 = (fp as u64).wrapping_add(33792);
						v137 = (fp as u64).wrapping_add(59904);
						i4cdf4086ec01e68d(cx, fp.wrapping_add(56832), v108, v124, v120, v136.wrapping_sub(v137));
						break 'b9;
					}
				}
				v141 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u32, v62.0[r], v108.0[r]) }]);
				v142 = i6c2029adf23c09f0(cx, fp.wrapping_add(56832), v108, v44, v141);
				v144 = R([{ let r = 0usize; gather_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(8u64)) as *const u32, v62.0[r], v108.0[r]) }]);
				v145 = i6c2029adf23c09f0(cx, fp.wrapping_add(56832), v108, v44, v144);
				v146 = fla((fp as u64).wrapping_add(33792), 64);
				v147 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v108, 64);
				v149 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v151 = lda_u32_o(add64(v149, splat64(4u64 as u64)), v108);
				v152 = (fp as u64).wrapping_add(38144);
				v153 = (fp as u64).wrapping_add(70656);
				ib3774b2d662f427b(cx, fp.wrapping_add(56832), v108, v145, v112, v151, v152.wrapping_sub(v153));
				v156 = fla((fp as u64).wrapping_add(38144), 104);
				v157 = fla((fp as u64).wrapping_add(44800), 360);
				v158 = (fp as u64).wrapping_add(44800);
				v159 = (fp as u64).wrapping_add(89088);
				ic77230b1a267c3bd(cx, fp.wrapping_add(56832), v108, v112, v146, v142, v156, v158.wrapping_sub(v159));
				ia1b1afb689b5e30f(cx, fp.wrapping_add(56832), v108, v157, v142, v97);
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

/// `merge_sort_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id1afc34e506b1077(cx: Cx) {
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
	i7dd8debc734faee9(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

