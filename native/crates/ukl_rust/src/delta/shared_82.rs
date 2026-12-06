//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `ic_runs`, called.
pub(super) unsafe extern "C" fn iff154f27b436fcf9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((56u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(56u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i729336f92c7873b8(cx, fp.wrapping_add(0), v3[0], v3[1], v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `house_adds`, called.
pub(super) unsafe extern "C" fn iff3c2d22161442e4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v12: R<2>;
	let mut v19: bool;
	let mut v22: R<2>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v48: R<2>;
	let mut v98: R<2>;
	let mut v99: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v96: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v102: bool;
	let mut v60: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v66: i64;
	let mut v69: R<2>;
	let mut v72: R<4>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v91: u32;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v116: u64;
	let mut v122: i32;
	let mut v123: bool;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v83: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v133: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v176: R<2>;
	let mut v144: i64;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v151: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v170: u32;
	let mut v179: R<4>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v190: u64;
	let mut v193: R<4>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v204: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v211: bool;
	let mut v162: u32;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v228: u32;
	let mut v233: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v244: R<2>;
	let mut v245: R<4>;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v250: u32;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v257: R<2>;
	let mut v260: R<2>;
	let mut v273: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: bool;
	let mut v265: u32;
	v4 = k;
	v12 = R([vdupq_n_u32(0); 2]);
	v19 = false;
	(v22, v23, v24, v25) = (v4, 0u32, v12, splat(if v19 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v26 = any(&v22);
			if v26 {
				v34 = clt_r(splat(v23 as u32), a5);
				v35 = and_r(v22, v34);
				v36 = any(&v35);
				if v36 {
					'b12: {
						if v36 {
							(v41, v42, v43) = (v35, splat(if true { u32::MAX } else { 0 }), 0u32);
							'l11: loop {
								'b21: {
									v44 = v42;
									v45 = and_r(v41, v44);
									v46 = any(&v45);
									if v46 {
										v60 = 320u32.wrapping_add(40u32.wrapping_mul(v23));
										v61 = 8u32.wrapping_mul(v43);
										v65 = (((a1.wrapping_add(((v60.wrapping_add(v61) as u64))) as u64)) as *const u64).read_unaligned();
										v66 = (v65 as i64);
										v69 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v61 as u32));
										v72 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v45, v69), 1);
										v75 = bsl_r(v45, eq64(splat64(v66 as u64), v72), v42);
										v78 = v75;
										break 'b21;
									} else {
										v78 = v42;
										break 'b21;
									}
								}
								v79 = bsl_r(v41, v78, v42);
								v80 = bic_r(v41, v24);
								v81 = any(&v80);
								if v81 {
									v83 = v43.wrapping_add(1u32);
									if v81 {
										if ((v83 < 4u32)) {
											(v41, v42, v43) = (v80, v79, v83);
											continue 'l11;
										} else {
											v48 = v79;
											break 'b12;
										}
									} else {
										v48 = v79;
										break 'b12;
									}
								} else {
									v48 = v79;
									break 'b12;
								}
							}
						} else {
							v48 = splat(if true { u32::MAX } else { 0 });
							break 'b12;
						}
					}
					v49 = bic_r(v35, v24);
					v50 = v48;
					v51 = and_r(v49, v50);
					v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v25);
					v53 = orr_r(v24, v51);
					v54 = bic_r(v35, v53);
					v55 = any(&v54);
					if v55 {
						v91 = v23.wrapping_add(1u32);
						(v22, v23, v24, v25) = (v54, v91, v53, v52);
						continue 'l1;
					} else {
						(v28, v29) = (v53, v52);
						break 'b6;
					}
				} else {
					(v28, v29) = (v24, v25);
					break 'b6;
				}
			} else {
				(v28, v29) = (v24, v25);
				break 'b6;
			}
		}
		'b14: {
			v30 = bic_r(v4, v28);
			v31 = any(&v30);
			if v31 {
				(v98, v99, v100, v101) = (v30, 0u32, v28, v29);
				'l13: loop {
					'b24: {
						v102 = any(&v98);
						if v102 {
							v110 = clt_r(splat(v99 as u32), a3);
							v111 = and_r(v98, v110);
							v112 = any(&v111);
							if v112 {
								'b34: {
									v116 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v122 = (((a2.wrapping_add(((v116.wrapping_add(((4u32.wrapping_mul(v99) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v123 = (v122 > (0i64 as i32));
									if v112 {
										(v126, v127, v128) = (v111, splat(if v123 { u32::MAX } else { 0 }), 0u32);
										'l33: loop {
											'b45: {
												v129 = v127;
												v130 = and_r(v126, v129);
												v131 = any(&v130);
												if v131 {
													v144 = i02046eb0ff24ad87(cx, fp.wrapping_add(31744), v130[0], v130[1], a2, v99, v128);
													v146 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v147 = 8u32.wrapping_mul(v128);
													v148 = add_r(v146, splat(v147 as u32));
													v151 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v130, v148), 1);
													v154 = bsl_r(v130, eq64(splat64(v144 as u64), v151), v127);
													v157 = v154;
													break 'b45;
												} else {
													v157 = v127;
													break 'b45;
												}
											}
											v158 = bsl_r(v126, v157, v127);
											v159 = bic_r(v126, v100);
											v160 = any(&v159);
											if v160 {
												v162 = v128.wrapping_add(1u32);
												if v160 {
													if ((v162 < 4u32)) {
														(v126, v127, v128) = (v159, v158, v162);
														continue 'l33;
													} else {
														v133 = v158;
														break 'b34;
													}
												} else {
													v133 = v158;
													break 'b34;
												}
											} else {
												v133 = v158;
												break 'b34;
											}
										}
									} else {
										v133 = splat(if v123 { u32::MAX } else { 0 });
										break 'b34;
									}
								}
								v134 = bic_r(v111, v100);
								v135 = v133;
								v136 = and_r(v134, v135);
								v137 = bsl_r(v136, splat(if false { u32::MAX } else { 0 }), v101);
								v138 = orr_r(v100, v136);
								v139 = bic_r(v111, v138);
								v140 = any(&v139);
								if v140 {
									v170 = v99.wrapping_add(1u32);
									(v98, v99, v100, v101) = (v139, v170, v138, v137);
									continue 'l13;
								} else {
									(v104, v105) = (v138, v137);
									break 'b24;
								}
							} else {
								(v104, v105) = (v100, v101);
								break 'b24;
							}
						} else {
							(v104, v105) = (v100, v101);
							break 'b24;
						}
					}
					v106 = bic_r(v30, v104);
					v107 = any(&v106);
					if v107 {
						if ((a4 == 4294967295u32)) {
							v176 = bsl_r(v106, splat(if true { u32::MAX } else { 0 }), v105);
							v96 = v176;
							break 'b14;
						} else {
							if v107 {
								v179 = fla((fp as u64).wrapping_add(6912), 368);
								v181 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v182 = add_r(v181, splat(0u32 as u32));
								v185 = ldg_u64_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v106, v182), 1);
								v186 = v185;
								v187 = fla((fp as u64).wrapping_add(38144), 368);
								v188 = (fp as u64).wrapping_add(49920);
								i297acb71bf87cbcb(cx, fp.wrapping_add(73728), v106[0], v106[1], a0, a4);
								v190 = (fp as u64).wrapping_add(91648);
								core::ptr::copy((v190 as u64) as *const u8, (v188 as u64) as *mut u8, 368);
								cpy(at((fp as u64).wrapping_add(38144), iota(0), 368), [(v188 as u64); 8], &v106, 368);
								v193 = fla((fp as u64).wrapping_add(38448), 368);
								stj_u32(v106, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 368)) as *mut u8);
								v195 = fla((fp as u64).wrapping_add(38424), 368);
								stj_u64(v106, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 368)) as *mut u8);
								v197 = fla((fp as u64).wrapping_add(38408), 368);
								stj_u64(v106, v186, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 368)) as *mut u8);
								v199 = fla((fp as u64).wrapping_add(61952), 368);
								cpyb((fp as u64).wrapping_add(61952), (fp as u64).wrapping_add(38144), &v106, 368);
								v201 = fla((fp as u64).wrapping_add(18688), 368);
								cpyb((fp as u64).wrapping_add(18688), (fp as u64).wrapping_add(61952), &v106, 368);
								cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(18688), &v106, 368);
								v204 = i2d6f0d54302efa84(cx, fp.wrapping_add(31744), v106[0], v106[1], v179[0], v179[1], v179[2], v179[3]);
								(v207, v208, v209, v210) = (v106, v204, v104, v105);
								'l46: loop {
									'b55: {
										v211 = any(&v207);
										if v211 {
											v219 = cne_r(v208, splat(4294967295u32 as u32));
											v220 = and_r(v207, v219);
											v221 = any(&v220);
											if v221 {
												'b61: {
													if v221 {
														(v226, v227, v228) = (v220, splat(if true { u32::MAX } else { 0 }), 1u32);
														'l60: loop {
															'b66: {
																v229 = v227;
																v230 = and_r(v226, v229);
																v231 = any(&v230);
																if v231 {
																	v244 = i51b96a358c13a205(cx, fp.wrapping_add(41472), v230[0], v230[1], a0, a4, v208[0], v208[1]);
																	v245 = fla((fp as u64).wrapping_add(38144), 80);
																	icf939e100a32448a(cx, fp.wrapping_add(41472), v230[0], v230[1], a0, v244[0], v244[1]);
																	v247 = fla((fp as u64).wrapping_add(50176), 80);
																	cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v230, 80);
																	v249 = { let c0: R<2> = splat(v228 as u32); i8c3c517900a67799(cx, fp.wrapping_add(41472), v230[0], v230[1], v245[0], v245[1], v245[2], v245[3], v208[0], v208[1], c0[0], c0[1]) };
																	v250 = 8u32.wrapping_mul(v228);
																	v251 = add_r(v181, splat(v250 as u32));
																	v254 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v230, v251), 1);
																	v257 = bsl_r(v230, eq64(v249, v254), v227);
																	v260 = v257;
																	break 'b66;
																} else {
																	v260 = v227;
																	break 'b66;
																}
															}
															v261 = bsl_r(v226, v260, v227);
															v262 = bic_r(v226, v209);
															v263 = any(&v262);
															if v263 {
																v265 = v228.wrapping_add(1u32);
																if v263 {
																	if ((v265 < 4u32)) {
																		(v226, v227, v228) = (v262, v261, v265);
																		continue 'l60;
																	} else {
																		v233 = v261;
																		break 'b61;
																	}
																} else {
																	v233 = v261;
																	break 'b61;
																}
															} else {
																v233 = v261;
																break 'b61;
															}
														}
													} else {
														v233 = splat(if true { u32::MAX } else { 0 });
														break 'b61;
													}
												}
												v234 = bic_r(v220, v209);
												v235 = v233;
												v236 = and_r(v234, v235);
												v237 = bsl_r(v236, splat(if false { u32::MAX } else { 0 }), v210);
												v238 = orr_r(v209, v236);
												v239 = bic_r(v220, v238);
												v240 = any(&v239);
												if v240 {
													v273 = i2d6f0d54302efa84(cx, fp.wrapping_add(31744), v239[0], v239[1], v179[0], v179[1], v179[2], v179[3]);
													(v207, v208, v209, v210) = (v239, v273, v238, v237);
													continue 'l46;
												} else {
													(v213, v214) = (v238, v237);
													break 'b55;
												}
											} else {
												(v213, v214) = (v209, v210);
												break 'b55;
											}
										} else {
											(v213, v214) = (v209, v210);
											break 'b55;
										}
									}
									v215 = bic_r(v106, v213);
									v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v214);
									v96 = v216;
									break 'b14;
								}
							} else {
								v96 = v105;
								break 'b14;
							}
						}
					} else {
						v96 = v105;
						break 'b14;
					}
				}
			} else {
				v96 = v29;
				break 'b14;
			}
		}
		return v96;
	}
}

/// `k0_regex`, called.
pub(super) unsafe extern "C" fn iff5597f93518553b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let mut v2: R<2>;
	let mut v11: R<2>;
	let mut v17: u32;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: u64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: u64;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v88: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<4>;
	let mut v75: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v113: R<2>;
	let mut v114: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v107: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v138: R<2>;
	let mut v139: R<4>;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<4>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: bool;
	let mut v173: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v194: R<4>;
	let mut v195: R<4>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v211: bool;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v206: R<2>;
	let mut v224: R<4>;
	let mut v225: R<4>;
	let mut v226: u64;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v237: R<4>;
	let mut v241: R<4>;
	let mut v233: R<2>;
	let mut v234: bool;
	let mut v244: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v307: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: bool;
	let mut v260: R<2>;
	let mut v274: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: bool;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: bool;
	let mut v282: R<4>;
	let mut v283: R<4>;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v297: R<4>;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: i64;
	let mut v302: R<4>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v293: R<2>;
	'b5: {
		v2 = k;
		v11 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v30 = (l64(a0)[first(&v2) & 7] as u64);
		v32 = eq64(a0, splat64(v30 as u64));
		v33 = bic_r(v2, v32);
		v34 = (l64(a1)[first(&v2) & 7] as u64);
		v36 = eq64(a1, splat64(v34 as u64));
		v37 = bic_r(v2, v36);
		v38 = orr_r(v33, v37);
		v39 = (l64(a7)[first(&v2) & 7] as u64);
		v41 = eq64(a7, splat64(v39 as u64));
		v42 = bic_r(v2, v41);
		v43 = orr_r(v38, v42);
		v44 = any(&v43);
		if v44 {
			'b7: {
				v46 = icf669a3aba02dee7(cx, fp.wrapping_add(6656), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], 30u32);
				v48 = cne_r(v46, splat(4294967295u32 as u32));
				v49 = and_r(v2, v48);
				v50 = any(&v49);
				if v50 {
					v56 = add64(a0, splat64(8u64 as u64));
					v57 = lda_u64(v56, v49);
					v58 = add64(a0, splat64(40u64 as u64));
					v59 = lda_u64(v56, v49);
					v60 = ic4332ea1b626b1f4(cx, fp.wrapping_add(7680), v49[0], v49[1], v57[0], v57[1], v57[2], v57[3], v58[0], v58[1], v58[2], v58[3], v59[0], v59[1], v59[2], v59[3], v46[0], v46[1]);
					(v84, v85, v86, v87) = (v49, v60, splat(0u32 as u32), splat(4294967295u32 as u32));
					'l6: loop {
						v88 = any(&v84);
						if v88 {
							v91 = cne_r(v85, splat(4294967295u32 as u32));
							v92 = and_r(v84, v91);
							v93 = any(&v92);
							if v93 {
								v96 = i45c27892c1db0fa5(cx, fp.wrapping_add(6656), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v85[0], v85[1]);
								v97 = v96;
								v98 = and_r(v92, v97);
								v100 = ceq_r(v86, splat(0u32 as u32));
								v101 = and_r(v98, v100);
								v102 = bsl_r(v101, v85, v87);
								v104 = bsl_r(v98, add_r(v86, splat(1u32 as u32)), v86);
								if v93 {
									v107 = ibcd2ee86a41c20c1(cx, fp.wrapping_add(6656), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], v85[0], v85[1]);
									(v84, v85, v86, v87) = (v92, v107, v104, v102);
									continue 'l6;
								} else {
									(v63, v64) = (v104, v102);
									break 'b7;
								}
							} else {
								(v63, v64) = (v86, v87);
								break 'b7;
							}
						} else {
							(v63, v64) = (v86, v87);
							break 'b7;
						}
					}
				} else {
					(v63, v64) = (splat(0u32 as u32), splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			'b14: {
				v65 = ne64(a5, splat64((0i64 as i64) as u64));
				v66 = v65;
				v67 = and_r(v2, v66);
				v69 = lda_u64(add64(a0, splat64(264u64 as u64)), v67);
				v70 = eq64(a5, v69);
				v71 = v70;
				v72 = bic_r(v67, v71);
				v73 = add64(a0, splat64(256u64 as u64));
				v74 = lda_u64(v73, v72);
				v75 = eq64(a5, v74);
				v80 = and_r(v65, orr_r(v70, and_r(v75, ceq_r(v63, splat(3u32 as u32)))));
				v81 = and_r(v2, v80);
				v82 = any(&v81);
				if v82 {
					sta_u32(a7, v81, a4);
					(v113, v114) = (v81, 19u32);
					break 'b14;
				} else {
					(v113, v114) = (v11, v17);
					break 'b14;
				}
			}
			v115 = bic_r(v2, v113);
			v116 = any(&v115);
			if v116 {
				'b21: {
					v118 = ceq_r(v64, splat(4294967295u32 as u32));
					v119 = v118;
					v120 = bic_r(v115, v119);
					v121 = any(&v120);
					if v121 {
						v124 = fla((fp as u64).wrapping_add(3072), 24);
						v125 = i1b06ea013f1b38c9(cx, fp.wrapping_add(6656), v120[0], v120[1], a0[0], a0[1], a0[2], a0[3], v64[0], v64[1], v124[0], v124[1], v124[2], v124[3]);
						v127 = bsl_r(v120, ceq_r(v125, R([vdupq_n_u32(0); 2])), v118);
						v130 = v127;
						break 'b21;
					} else {
						v130 = v118;
						break 'b21;
					}
				}
				v131 = v130;
				v132 = and_r(v115, v131);
				v133 = bsl_r(v132, splat(4294967295u32 as u32), splat(v114 as u32));
				v134 = orr_r(v113, v132);
				v135 = bic_r(v115, v134);
				v136 = any(&v135);
				if v136 {
					'b26: {
						v138 = and_r(v135, v66);
						v139 = add64(a0, splat64(248u64 as u64));
						v140 = lda_u64(v139, v138);
						v141 = eq64(a5, v140);
						v142 = v141;
						v143 = bic_r(v138, v142);
						v144 = lda_u64(v73, v143);
						v147 = and_r(v65, orr_r(v141, eq64(a5, v144)));
						v148 = v147;
						v149 = and_r(v135, v148);
						v150 = any(&v149);
						if v150 {
							v153 = fla((fp as u64).wrapping_add(3072), 24);
							v154 = i3b5c71055dd646d3(cx, fp.wrapping_add(6656), v149[0], v149[1], v153[0], v153[1], v153[2], v153[3]);
							v155 = bsl_r(v149, v154, v147);
							v158 = v155;
							break 'b26;
						} else {
							v158 = v147;
							break 'b26;
						}
					}
					'b29: {
						v159 = v158;
						v160 = and_r(v135, v159);
						v161 = any(&v160);
						if v161 {
							sta_u32(a7, v160, a4);
							v164 = bsl_r(v160, splat(20u32 as u32), v133);
							v165 = orr_r(v134, v160);
							(v168, v169) = (v165, v164);
							break 'b29;
						} else {
							(v168, v169) = (v134, v133);
							break 'b29;
						}
					}
					v170 = bic_r(v135, v168);
					v171 = any(&v170);
					if v171 {
						v173 = ceq_r(a6, R([vdupq_n_u32(0); 2]));
						v175 = orr_r(v173, eq64(a5, splat64((0i64 as i64) as u64)));
						v176 = v175;
						v177 = bic_r(v170, v176);
						v178 = lda_u64(v139, v177);
						v179 = ne64(a5, v178);
						v180 = v179;
						v181 = and_r(v177, v180);
						v182 = lda_u64(v73, v181);
						v186 = orr_r(v175, and_r(v179, ne64(a5, v182)));
						v187 = and_r(v170, v186);
						v188 = bsl_r(v187, splat(4294967295u32 as u32), v169);
						v189 = orr_r(v168, v187);
						v190 = bic_r(v170, v189);
						v191 = any(&v190);
						if v191 {
							v194 = add64(a0, splat64(8u64 as u64));
							v195 = lda_u64(v194, v190);
							v196 = add64(a0, splat64(40u64 as u64));
							v197 = lda_u64(v194, v190);
							v198 = i4ee5e931336d8817(cx, fp.wrapping_add(6656), v190[0], v190[1], v195[0], v195[1], v195[2], v195[3], v196[0], v196[1], v196[2], v196[3], v197[0], v197[1], v197[2], v197[3], a2[0], a2[1]);
							v199 = add_r(a2, splat(1u32 as u32));
							(v202, v203) = (v190, v199);
							'l34: loop {
								'b39: {
									v204 = any(&v202);
									if v204 {
										v209 = clt_r(v203, v198);
										v210 = and_r(v202, v209);
										v211 = any(&v210);
										if v211 {
											'b44: {
												v214 = i8ced04db4b4ca061(cx, fp.wrapping_add(7680), v210[0], v210[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1]);
												v217 = cne_r(and_r(v214, splat(65535u32 as u32)), splat(42u32 as u32));
												v218 = and_r(v210, v217);
												v219 = bic_r(v210, v218);
												v220 = bic_r(v219, v189);
												v221 = any(&v220);
												if v221 {
													'b45: {
														v224 = fla((fp as u64).wrapping_add(3072), 24);
														v225 = fla((fp as u64).wrapping_add(4608), 24);
														v226 = (l64(a0)[first(&v220) & 7] as u64);
														v228 = eq64(a0, splat64(v226 as u64));
														v229 = bic_r(v220, v228);
														v230 = any(&v229);
														if v230 {
															i60d93b9a1d43acac(cx, fp.wrapping_add(6656), v220[0], v220[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1]);
															v237 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														} else {
															ie519aa54dc5c7edf(cx, fp.wrapping_add(6656), v220[0], v220[1], v226, v203[0], v203[1]);
															v241 = fla((fp as u64).wrapping_add(8192), 24);
															cpyb((fp as u64).wrapping_add(4608), (fp as u64).wrapping_add(8192), &v220, 24);
															break 'b45;
														}
													}
													v244 = i439339435123b4fc(cx, fp.wrapping_add(6656), v220[0], v220[1], v224[0], v224[1], v224[2], v224[3], v225[0], v225[1], v225[2], v225[3]);
													v246 = ceq_r(v244, splat(4294967295u32 as u32));
													v247 = and_r(v220, v246);
													v248 = orr_r(v218, v247);
													v249 = bic_r(v220, v248);
													v250 = bic_r(v249, v189);
													v251 = any(&v250);
													if v251 {
														(v255, v256, v257) = (v250, v199, splat(if false { u32::MAX } else { 0 }));
														'l50: loop {
															'b55: {
																v258 = any(&v255);
																if v258 {
																	v266 = clt_r(v256, v203);
																	v269 = and_r(v266, ceq_r(v257, R([vdupq_n_u32(0); 2])));
																	v270 = and_r(v255, v269);
																	v271 = any(&v270);
																	if v271 {
																		'b60: {
																			v274 = i8ced04db4b4ca061(cx, fp.wrapping_add(7680), v270[0], v270[1], a0[0], a0[1], a0[2], a0[3], v256[0], v256[1]);
																			v276 = ceq_r(and_r(v274, splat(65535u32 as u32)), splat(42u32 as u32));
																			v277 = v276;
																			v278 = and_r(v270, v277);
																			v279 = any(&v278);
																			if v279 {
																				v282 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6656), v278[0], v278[1], a0[0], a0[1], a0[2], a0[3], v256[0], v256[1]);
																				v283 = i1a276ea6f79cdcc6(cx, fp.wrapping_add(6656), v278[0], v278[1], a0[0], a0[1], a0[2], a0[3], v203[0], v203[1]);
																				v285 = bsl_r(v278, eq64(v282, v283), v276);
																				v288 = v285;
																				break 'b60;
																			} else {
																				v288 = v276;
																				break 'b60;
																			}
																		}
																		v289 = bsl_r(v270, v288, v257);
																		v290 = bic_r(v270, v189);
																		v291 = any(&v290);
																		if v291 {
																			v293 = add_r(v256, splat(1u32 as u32));
																			(v255, v256, v257) = (v290, v293, v289);
																			continue 'l50;
																		} else {
																			v260 = v289;
																			break 'b55;
																		}
																	} else {
																		v260 = v257;
																		break 'b55;
																	}
																} else {
																	v260 = v257;
																	break 'b55;
																}
															}
															v262 = ceq_r(v260, R([vdupq_n_u32(0); 2]));
															v263 = and_r(v250, v262);
															v264 = any(&v263);
															if v264 {
																v297 = lda_u64(add64(a0, splat64(176u64 as u64)), v263);
																v298 = cat_w(a2, R([vdupq_n_u32(0); 2]));
																v299 = sx64(a3);
																v300 = ((-1i64 as i32) as i64);
																v302 = cat_w(add_r(v63, v244), R([vdupq_n_u32(0); 2]));
																{ let c0: R<4> = splat64(v300 as u64); let c1: R<4> = cat_w(v203, R([vdupq_n_u32(0); 2])); i930219a40adca78a(cx, fp.wrapping_add(6656), v263[0], v263[1], a1[0], a1[1], a1[2], a1[3], 2u32, v297[0], v297[1], v297[2], v297[3], v298[0], v298[1], v298[2], v298[3], v299[0], v299[1], v299[2], v299[3], c0[0], c0[1], c0[2], c0[3], v302[0], v302[1], v302[2], v302[3], c1[0], c1[1], c1[2], c1[3]) };
																break 'b44;
															} else {
																break 'b44;
															}
														}
													} else {
														break 'b44;
													}
												} else {
													break 'b44;
												}
											}
											v233 = bic_r(v210, v189);
											v234 = any(&v233);
											if v234 {
												v307 = add_r(v203, splat(1u32 as u32));
												(v202, v203) = (v233, v307);
												continue 'l34;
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
								v206 = bsl_r(v190, splat(4294967295u32 as u32), v188);
								v54 = v206;
								break 'b5;
							}
						} else {
							v54 = v188;
							break 'b5;
						}
					} else {
						v54 = v169;
						break 'b5;
					}
				} else {
					v54 = v133;
					break 'b5;
				}
			} else {
				v54 = splat(v114 as u32);
				break 'b5;
			}
		} else {
			v52 = i2ba0f6d6177245bf(cx, fp.wrapping_add(0), v2[0], v2[1], v30, v34, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], v39);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `clif_tape_start`, called.
pub(super) unsafe extern "C" fn iff91ebbd6e33acd1(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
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
			v16 = i86de7c62a1e19df2(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i6e026451dc8ebf54(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `enc_dict`, called.
pub(super) unsafe extern "C" fn iffb482ed915aecf0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: bool;
	let mut v20: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v30: u64;
	let mut v39: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v47: u64;
	let mut v48: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v71: u64;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const i64).read_unaligned();
		v18 = ((((a0.wrapping_add(88u64) as u64)) as *const u8).read_unaligned() != 0);
		v20 = (((a0.wrapping_add(160u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(240u64) as u64)) as *const u64).read_unaligned();
		v23 = (fp as u64).wrapping_add(8192);
		v24 = (fp as u64).wrapping_add(10240);
		ieceaa7421b606322(cx, fp.wrapping_add(15360), v3[0], v3[1], v15, v16);
		v26 = (fp as u64).wrapping_add(17920);
		core::ptr::copy((v26 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		core::ptr::copy((v24 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		if v18 {
			break 'b3;
		} else {
			if ((a1 < 2u32)) {
				break 'b3;
			} else {
				v39 = (((a1.wrapping_sub(1u32) as u64)).leading_zeros() as u64);
				v41 = 64u32.wrapping_sub(((v39 as u32)));
				v42 = (v15 as u64);
				v47 = v42.wrapping_mul(((v41 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				v48 = (a1 as u64);
				v53 = v48.wrapping_mul(((v20 as u64))).wrapping_add(63u64).checked_div(64u64).unwrap_or(0).wrapping_add(1u64);
				if ((v47.wrapping_add(v53) >= v22)) {
					v57 = (fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 64);
					return ;
				} else {
					(((v23 as u64)) as *mut u32).write_unaligned(5u32);
					v61 = (fp as u64).wrapping_add(8196);
					(((v61 as u64)) as *mut u32).write_unaligned(v20);
					v63 = (fp as u64).wrapping_add(8200);
					(((v63 as u64)) as *mut u32).write_unaligned(v41);
					v65 = (fp as u64).wrapping_add(8204);
					(((v65 as u64)) as *mut u32).write_unaligned(a1);
					v67 = (fp as u64).wrapping_add(8240);
					(((v67 as u64)) as *mut u64).write_unaligned(v47);
					v69 = (fp as u64).wrapping_add(8248);
					(((v69 as u64)) as *mut u64).write_unaligned(v53);
					v71 = (fp as u64).wrapping_add(13312);
					core::ptr::copy((v23 as u64) as *const u8, (v71 as u64) as *mut u8, 64);
					return ;
				}
			}
		}
	}
	v30 = (fp as u64).wrapping_add(13312);
	core::ptr::copy((v23 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
	return ;
}

/// `clif_f17_length`, called.
#[inline]
pub(super) unsafe extern "C" fn ifff614a880728ab9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	v1 = k;
	v8 = i427126a955b2d47f(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3);
	v10 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = i876a113f88796471(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, v10, ((v8 as u32)), 2u32, 3u32, a3);
	return v12;
}

