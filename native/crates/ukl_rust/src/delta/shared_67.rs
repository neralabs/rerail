//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_outputs`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn iae5c9b4d809a586a(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u32, a11: u64, a12_0: uint32x4_t, a12_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a12 = R([a12_0, a12_1]);
	let mut v4: R<2>;
	let mut v18: R<2>;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v57: R<2>;
	let mut v58: u32;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: u32;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<4>;
	let mut v94: R<4>;
	let mut v95: u64;
	let mut v96: u64;
	let mut v103: R<2>;
	let mut v106: R<4>;
	let mut v107: R<4>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v115: R<4>;
	let mut v116: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v131: R<2>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v132: R<2>;
	let mut v188: bool;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v149: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: bool;
	let mut v190: R<2>;
	let mut v150: R<2>;
	let mut v151: bool;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v195: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v225: R<2>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v219: R<2>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 2]);
		v25 = 0u32;
		v36 = (((a6.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v37 = (fp as u64).wrapping_add(10240);
		v38 = (fp as u64).wrapping_add(71168);
		icdb71bb85820b513(cx, fp.wrapping_add(43520), v4[0], v4[1], a0, a1, a2, a3, a4, a6, a7, v37.wrapping_sub(v38));
		v41 = fla((fp as u64).wrapping_add(10240), 296);
		v42 = (l64(v41)[first(&v4) & 7] as u64);
		core::ptr::copy((v42 as u64) as *const u8, (v37 as u64) as *mut u8, 296);
		v46 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v47 = ceq_r(v46, splat(6u32 as u32));
		v50 = orr_r(v47, ceq_r(v46, splat(8u32 as u32)));
		v51 = and_r(v4, v50);
		v52 = any(&v51);
		if v52 {
			if ((a11 != 0u64)) {
				{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); i2a47b25f05f615a4(cx, fp.wrapping_add(43520), v51[0], v51[1], a7, a8[0], a8[1], a11, a12[0], a12[1], c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
				(v57, v58) = (v51, 1u32);
				break 'b5;
			} else {
				(v57, v58) = (v51, 1u32);
				break 'b5;
			}
		} else {
			(v57, v58) = (v18, v25);
			break 'b5;
		}
	}
	'b10: {
		v59 = bic_r(v4, v57);
		v60 = any(&v59);
		if v60 {
			'b11: {
				v65 = i4d3c8505c0814c6f(cx, fp.wrapping_add(43520), v59[0], v59[1], a1, a7, a8[0], a8[1], a9[0], a9[1]);
				v67 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
				v68 = and_r(v59, v67);
				v69 = any(&v68);
				if v69 {
					v74 = i0bd3eb71dab5ab2d(cx, fp.wrapping_add(43520), v68[0], v68[1], v37, a8[0], a8[1], a5, a9[0], a9[1], a10, a11, a12[0], a12[1]);
					v75 = bsl_r(v68, v74, splat(v58 as u32));
					v76 = orr_r(v57, v68);
					(v79, v80) = (v76, v75);
					break 'b11;
				} else {
					(v79, v80) = (v57, splat(v58 as u32));
					break 'b11;
				}
			}
			v81 = bic_r(v59, v79);
			v82 = any(&v81);
			if v82 {
				'b16: {
					v85 = (((a7.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v89 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v85 as u32), a8), splat(1u32 as u32))));
					v92 = ldg_u32_o((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v81, v89), 1);
					v93 = fla((fp as u64).wrapping_add(29440), 184);
					v94 = fla((fp as u64).wrapping_add(35328), 184);
					v95 = (fp as u64).wrapping_add(35328);
					v96 = (fp as u64).wrapping_add(61952);
					ie4f5a600354e3e9c(cx, fp.wrapping_add(43520), v81[0], v81[1], a0, a2, v92[0], v92[1], a3, v36, v95.wrapping_sub(v96));
					cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(35328), &v81, 184);
					v103 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v92), splat(0u32 as u32))));
					v106 = ldg_u64_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v81, v103), 1);
					v107 = v106;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v82 {
								'b30: {
									if ((a10 == 3u32)) {
										v166 = { let c0: R<4> = splat64(v37 as u64); i3aa95856d44fb1b4(cx, fp.wrapping_add(43520), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1]) };
										v167 = lo::<2, 4>(v166);
										v169 = lo::<2, 4>(shr64(v166, (32u64 as u32) % 64));
										v170 = ia53f88d99a2de7d3(cx, fp.wrapping_add(43520), v81[0], v81[1], v93[0], v93[1], v93[2], v93[3], v169[0], v169[1], v167[0], v167[1]);
										(v185, v186, v187) = (v81, v170, splat(if false { u32::MAX } else { 0 }));
										'l29: loop {
											'b42: {
												v188 = any(&v185);
												if v188 {
													v205 = cne_r(v186, splat(4294967295u32 as u32));
													v208 = and_r(v205, ceq_r(v187, R([vdupq_n_u32(0); 2])));
													v209 = and_r(v185, v208);
													v210 = any(&v209);
													if v210 {
														v213 = { let c0: R<4> = splat64(v37 as u64); ib0cc177b6a297df7(cx, fp.wrapping_add(43520), v209[0], v209[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1], v186[0], v186[1]) };
														v214 = bsl_r(v209, v213, v187);
														v215 = bic_r(v209, v79);
														v216 = any(&v215);
														if v216 {
															v219 = i9905545a93661909(cx, fp.wrapping_add(43520), v215[0], v215[1], v93[0], v93[1], v93[2], v93[3], v169[0], v169[1], v167[0], v167[1], v186[0], v186[1]);
															(v185, v186, v187) = (v215, v219, v214);
															continue 'l29;
														} else {
															v190 = v214;
															break 'b42;
														}
													} else {
														v190 = v187;
														break 'b42;
													}
												} else {
													v190 = v187;
													break 'b42;
												}
											}
											v191 = and_r(v190, splat(1));
											v192 = add_r(a9, splat(12u32 as u32));
											v195 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v192), 1);
											v201 = cne_r(v191, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v195.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
											v202 = bic_r(v81, v201);
											v203 = bsl_r(v202, splat(0u32 as u32), splat(1u32 as u32));
											v177 = v203;
											break 'b30;
										}
									} else {
										v172 = { let c0: R<4> = splat64(v37 as u64); i27ff87aa386ae6eb(cx, fp.wrapping_add(43520), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1]) };
										v173 = v172;
										v174 = bic_r(v81, v173);
										v175 = bsl_r(v174, splat(0u32 as u32), splat(1u32 as u32));
										v177 = v175;
										break 'b30;
									}
								}
								'b43: {
									v178 = ceq_r(v177, splat(1u32 as u32));
									v181 = and_r(v178, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
									v182 = and_r(v81, v181);
									v183 = any(&v182);
									if v183 {
										{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); i2a47b25f05f615a4(cx, fp.wrapping_add(43520), v182[0], v182[1], a7, a8[0], a8[1], a11, a12[0], a12[1], c0[0], c0[1], 4294967295u32, c1[0], c1[1]) };
										break 'b43;
									} else {
										break 'b43;
									}
								}
								v225 = bsl_r(v81, v177, v80);
								v72 = v225;
								break 'b10;
							} else {
								v72 = v80;
								break 'b10;
							}
						}
					}
				}
				v111 = add_r(a9, splat(24u32 as u32));
				v114 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v81, v111), 1);
				v115 = { let c0: R<4> = splat64(v37 as u64); i3aa95856d44fb1b4(cx, fp.wrapping_add(43520), v81[0], v81[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1]) };
				v116 = lo::<2, 4>(v115);
				v118 = lo::<2, 4>(shr64(v115, (32u64 as u32) % 64));
				v119 = ia53f88d99a2de7d3(cx, fp.wrapping_add(43520), v81[0], v81[1], v93[0], v93[1], v93[2], v93[3], v118[0], v118[1], v116[0], v116[1]);
				(v126, v127, v128) = (v81, v119, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v129 = any(&v126);
						if v129 {
							v135 = cne_r(v127, splat(4294967295u32 as u32));
							v136 = and_r(v126, v135);
							v137 = any(&v136);
							if v137 {
								'b39: {
									v140 = { let c0: R<4> = splat64(v37 as u64); ib0cc177b6a297df7(cx, fp.wrapping_add(43520), v136[0], v136[1], c0[0], c0[1], c0[2], c0[3], a8[0], a8[1], v93[0], v93[1], v93[2], v93[3], v107[0], v107[1], v107[2], v107[3], a9[0], a9[1], v127[0], v127[1]) };
									v141 = v140;
									v142 = and_r(v136, v141);
									v143 = any(&v142);
									if v143 {
										'b44: {
											if ((a11 != 0u64)) {
												{ let c0: R<2> = add_r(a12, v128); let c1: R<2> = splat((1i64 as i32) as u32); i5f6287f5ee350f73(cx, fp.wrapping_add(43520), v142[0], v142[1], a7, a8[0], a8[1], a11, c0[0], c0[1], c1[0], c1[1], v114[0], v114[1], v127[0], v127[1]) };
												break 'b44;
											} else {
												break 'b44;
											}
										}
										v158 = bsl_r(v142, add_r(v128, splat(1u32 as u32)), v128);
										v149 = v158;
										break 'b39;
									} else {
										v149 = v128;
										break 'b39;
									}
								}
								v150 = bic_r(v136, v79);
								v151 = any(&v150);
								if v151 {
									v160 = i9905545a93661909(cx, fp.wrapping_add(43520), v150[0], v150[1], v93[0], v93[1], v93[2], v93[3], v118[0], v118[1], v116[0], v116[1], v127[0], v127[1]);
									(v126, v127, v128) = (v150, v160, v149);
									continue 'l19;
								} else {
									v131 = v149;
									break 'b28;
								}
							} else {
								v131 = v128;
								break 'b28;
							}
						} else {
							v131 = v128;
							break 'b28;
						}
					}
					v132 = bsl_r(v81, v131, v80);
					v72 = v132;
					break 'b10;
				}
			} else {
				v72 = v80;
				break 'b10;
			}
		} else {
			v72 = splat(v58 as u32);
			break 'b10;
		}
	}
	return v72;
}

/// `clif_rel_group_row`, called.
pub(super) unsafe extern "C" fn iaeede52f6f082738(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: u32;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v3 = k;
		v12 = (l64(a0)[first(&v3) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = a1.wrapping_add(112u32);
			v21 = lda_u32_o(add64(a0, splat64(((v18 as u64)) as u64)), v3);
			v23 = v21;
			v25 = (v18 & ((18446744073709551608u64 as u32)));
			v27 = add_r(splat(v25 as u32), mul_r(v23, splat(8u32 as u32)));
			v30 = add_r(add_r(v27, mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
			v33 = lda_u32_o(add64(a0, cat_w(v30, R([vdupq_n_u32(0); 2]))), v3);
			v35 = v33;
			v37 = and_r(v30, splat(((18446744073709551612u64 as u32)) as u32));
			v39 = add_r(v37, mul_r(v35, splat(4u32 as u32)));
			v44 = lda_u32_o(add64(a0, cat_w(add_r(v39, mul_r(a3, splat(4u32 as u32))), R([vdupq_n_u32(0); 2]))), v3);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i0431ce63abcd48a9(cx, fp.wrapping_add(0), v3[0], v3[1], v12, a1, a2[0], a2[1], a3[0], a3[1]);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `ranged_get`, called.
pub(super) unsafe extern "C" fn iaf58395bae5c518e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: u32;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<4>;
	let mut v83: R<4>;
	let mut v88: R<4>;
	let mut v91: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = a1.wrapping_shr(12u32 as u32);
		v47 = (a1 & 4095u32);
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = { let c0: R<4> = add64(v45, splat64(((v46.wrapping_mul(64u32) as u64)) as u64)); let c1: R<2> = splat(v47 as u32); i90fb35fa7aeb0594(cx, fp.wrapping_add(3072), v52[0], v52[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = 2u32.wrapping_mul(v46);
			v70 = { let c0: R<4> = add64(v45, splat64(((v66.wrapping_mul(64u32) as u64)) as u64)); let c1: R<2> = splat(v47 as u32); i90fb35fa7aeb0594(cx, fp.wrapping_add(3072), v63[0], v63[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
			v75 = { let c0: R<4> = add64(v45, splat64(((v66.wrapping_add(1u32).wrapping_mul(64u32) as u64)) as u64)); let c1: R<2> = splat(v47 as u32); i90fb35fa7aeb0594(cx, fp.wrapping_add(3072), v63[0], v63[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1]) };
			v77 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v79 = cge_r(v77, splat(64u32 as u32));
			v80 = bic_r(v63, v79);
			v81 = v70;
			v83 = shlv64(v81, and_r(lo::<2, 4>(cat_w(v77, R([vdupq_n_u32(0); 2]))), splat(63)));
			v88 = bsl_w(v63, bsl_w(v80, orr_r(v83, v75), v70), v62);
			v91 = v88;
			break 'b6;
		} else {
			v91 = v62;
			break 'b6;
		}
	}
	return v91;
}

/// `clif_tape_end`, called.
pub(super) unsafe extern "C" fn iaf86a525c65ae320(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = iad4d9e189ade887f(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i702ddcb20a555c15(cx, fp.wrapping_add(1536), v0[0], v0[1], a0, a1, a2, a3[0], a3[1]);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `probe_cmp`, called.
pub(super) unsafe extern "C" fn iaf995d5eaea0b6e9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v12: i32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v22: u64;
	let mut v28: R<4>;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v44: R<2>;
	let mut v49: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19, v20) = (v1, 0u32, splat(v12 as u32), v7);
			'l3: loop {
				v22 = (((base_on(&v17, (a0.wrapping_add(280u64) as u64)) as u64)) as *const u64).read_unaligned();
				v28 = iadf76779889eaeb0(cx, fp.wrapping_add(4608), v17[0], v17[1], a1, a2, ((((v22.wrapping_shr(((4u32.wrapping_mul(v18) as u64)) as u32) as u32)) & 15u32)));
				v29 = i6362cfe443918932(cx, fp.wrapping_add(4608), v17[0], v17[1], a0, v18);
				v31 = ne64(v28, splat64(v29 as u64));
				v32 = and_r(v17, v31);
				v34 = lt64s(v28, splat64(v29 as u64));
				v35 = bic_r(v32, v34);
				v37 = bsl_r(v32, bsl_r(v35, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v19);
				v38 = orr_r(v20, v32);
				v39 = bic_r(v17, v38);
				v40 = any(&v39);
				if v40 {
					v49 = v18.wrapping_add(1u32);
					if v40 {
						if ((v49 < a3)) {
							(v17, v18, v19, v20) = (v39, v49, v37, v38);
							continue 'l3;
						} else {
							(v42, v43) = (v38, v37);
							break 'b4;
						}
					} else {
						(v42, v43) = (v38, v37);
						break 'b4;
					}
				} else {
					(v42, v43) = (v38, v37);
					break 'b4;
				}
			}
		} else {
			(v42, v43) = (v7, splat(v12 as u32));
			break 'b4;
		}
	}
	v44 = bic_r(v1, v42);
	return bsl_r(v44, splat((0i64 as i32) as u32), v43);
}

/// `sort_items`, called.
pub(super) unsafe extern "C" fn iaf996a846211e6ff(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v8: R<2>;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: bool;
	let mut v40: u32;
	'b3: {
		v8 = k;
		v16 = (((a1 as u64)) as *const u64).read_unaligned();
		v18 = (((a0.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v19 = if1872382aa5339e4(cx, fp.wrapping_add(9728), v8[0], v8[1], a0);
		if ((!v19)) {
			(((a2.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(1u32);
			v40 = 0u32;
			break 'b3;
		} else {
			(((v16.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(28u64) as u64)) as *mut u32).write_unaligned(0u32);
			(((v16.wrapping_add(32u64) as u64)) as *mut u32).write_unaligned(64u32);
			(((v16.wrapping_add(36u64) as u64)) as *mut u32).write_unaligned(0u32);
			v40 = v18;
			break 'b3;
		}
	}
	return v40;
}

/// `wv_crows`, called.
pub(super) unsafe extern "C" fn iaf9e52f29bd837b4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u32;
	let mut v16: i64;
	let mut v22: u32;
	let mut v25: i64;
	let mut v31: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	'b3: {
		v1 = k;
		v9 = 4u32.wrapping_mul(a1);
		v15 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v16 = (v15 as i64);
		v22 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v9.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v25 = v16.wrapping_add(((((v22 as i32)) as i64)));
		if ((v16 == v25)) {
			v31 = 0u32;
			break 'b3;
		} else {
			'b6: {
				if ((v16 > (0i64 as i64))) {
					v35 = 1u32;
					break 'b6;
				} else {
					v35 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				if ((v25 > (0i64 as i64))) {
					v40 = 1u32;
					break 'b9;
				} else {
					v40 = 0u32;
					break 'b9;
				}
			}
			v41 = v35.wrapping_add(v40);
			v31 = v41;
			break 'b3;
		}
	}
	return v31;
}

/// `wv_end_rel`, called.
pub(super) unsafe extern "C" fn iafca34f60cb4db6d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v13: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v28: u32;
	let mut v26: bool;
	let mut v33: u32;
	let mut v35: u32;
	let mut v42: u32;
	let mut v40: u32;
	let mut v43: u32;
	'b3: {
		v1 = k;
		v13 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v13.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v21 = ib7895ca422e7f5ad(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v20, a4);
		v22 = ie7243c39e06cbb82(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v20);
		if ((v22 == 0u32)) {
			v28 = 4294967295u32;
			break 'b3;
		} else {
			'b6: {
				v26 = i3687063f21585c01(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, v21);
				if v26 {
					v33 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v35 = v33.wrapping_sub(1u32).wrapping_add(0u32);
					v42 = v35;
					break 'b6;
				} else {
					v40 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = v40;
					break 'b6;
				}
			}
			v43 = i493c5b8bad199850(cx, fp.wrapping_add(2560), v1[0], v1[1], a1, v42);
			v28 = v43;
			break 'b3;
		}
	}
	return v28;
}

/// `sk_group_emit`, called.
pub(super) unsafe extern "C" fn iafd1a3eaa18f83c5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v9: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v36: u64;
	let mut v37: u32;
	let mut v38: u64;
	let mut v41: u32;
	let mut v42: u64;
	let mut v46: u32;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: u32;
	let mut v48: bool;
	let mut v52: u64;
	let mut v60: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v73: u64;
	let mut v76: u32;
	let mut v77: u64;
	let mut v78: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v84: u32;
	let mut v110: u32;
	let mut v111: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v99: R<4>;
	let mut v100: u64;
	let mut v103: R<2>;
	let mut v121: u64;
	let mut v125: R<2>;
	let mut v126: R<4>;
	let mut v128: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v107: R<2>;
	let mut v135: R<4>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v149: bool;
	let mut v140: R<2>;
	let mut v141: u64;
	let mut v142: u64;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v167: R<2>;
	let mut v158: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v162: R<4>;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v176: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: bool;
	let mut v184: u32;
	let mut v193: u64;
	let mut v194: u32;
	let mut v195: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v330: u64;
	let mut v331: u32;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v333: bool;
	let mut v202: u32;
	let mut v205: bool;
	let mut v338: bool;
	let mut v519: u64;
	let mut v523: u64;
	let mut v521: u64;
	let mut v209: u64;
	let mut v217: u32;
	let mut v218: u32;
	let mut v232: u32;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: bool;
	let mut v340: R<2>;
	let mut v219: u64;
	let mut v222: u64;
	let mut v224: i64;
	let mut v226: u64;
	let mut v229: u64;
	let mut v349: u64;
	let mut v352: R<4>;
	let mut v354: R<4>;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v359: R<4>;
	let mut v362: R<2>;
	let mut v363: R<2>;
	let mut v366: R<2>;
	let mut v341: u32;
	let mut v527: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v282: R<2>;
	let mut v285: R<2>;
	let mut v369: R<2>;
	let mut v372: R<2>;
	let mut v375: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v238: u32;
	let mut v242: i64;
	let mut v243: u64;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: bool;
	let mut v532: bool;
	let mut v248: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v291: R<2>;
	let mut v380: R<2>;
	let mut v382: R<2>;
	let mut v538: R<2>;
	let mut v539: R<2>;
	let mut v540: bool;
	let mut v534: R<2>;
	let mut v258: u32;
	let mut v262: u32;
	let mut v294: R<2>;
	let mut v327: R<2>;
	let mut v385: u64;
	let mut v546: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v552: R<2>;
	let mut v535: u32;
	let mut v266: u64;
	let mut v274: u32;
	let mut v296: R<2>;
	let mut v297: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v392: u32;
	let mut v555: R<2>;
	let mut v558: R<2>;
	let mut v561: R<2>;
	let mut v298: u64;
	let mut v301: u64;
	let mut v303: i64;
	let mut v305: u64;
	let mut v309: R<2>;
	let mut v311: i64;
	let mut v313: R<2>;
	let mut v390: u32;
	let mut v393: R<2>;
	let mut v562: R<2>;
	let mut v563: R<2>;
	let mut v564: bool;
	let mut v319: u32;
	let mut v398: u64;
	let mut v406: u32;
	let mut v407: R<2>;
	let mut v566: R<2>;
	let mut v568: R<2>;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: u64;
	let mut v415: R<4>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v420: R<2>;
	let mut v421: R<2>;
	let mut v422: R<4>;
	let mut v423: R<4>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: bool;
	let mut v575: i64;
	let mut v577: u64;
	let mut v581: R<2>;
	let mut v571: u64;
	let mut v433: R<4>;
	let mut v434: R<4>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v445: R<2>;
	let mut v437: R<2>;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: u32;
	let mut v446: bool;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v586: u32;
	let mut v453: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v448: R<2>;
	let mut v490: R<2>;
	let mut v592: u64;
	let mut v601: i64;
	let mut v603: u64;
	let mut v606: u64;
	let mut v610: u32;
	let mut v459: R<2>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v466: R<2>;
	let mut v467: R<4>;
	let mut v468: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: bool;
	let mut v616: u32;
	let mut v617: u64;
	let mut v613: u32;
	let mut v614: R<2>;
	let mut v463: R<4>;
	let mut v469: bool;
	let mut v495: R<2>;
	let mut v496: R<4>;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<4>;
	let mut v501: R<2>;
	let mut v502: R<4>;
	let mut v504: R<2>;
	let mut v618: u32;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: bool;
	let mut v471: R<2>;
	let mut v507: R<4>;
	let mut v508: R<2>;
	let mut v509: R<2>;
	let mut v622: u64;
	let mut v481: R<2>;
	let mut v472: R<2>;
	let mut v511: u32;
	let mut v485: R<4>;
	'b4: {
		v9 = k;
		v24 = 0u64;
		v25 = 0u32;
		v36 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v37 = (v36 as u32);
		v38 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((v38 >= 128u64)) {
			(v41, v42) = (1u32, v38);
			'l3: loop {
				v43 = v41.wrapping_add(1u32);
				v44 = any(&v9);
				if v44 {
					v52 = v42.wrapping_shr(7u64 as u32);
					if v44 {
						if ((v52 >= 128u64)) {
							(v41, v42) = (v43, v52);
							continue 'l3;
						} else {
							v46 = v43;
							break 'b4;
						}
					} else {
						v46 = v43;
						break 'b4;
					}
				} else {
					v46 = v43;
					break 'b4;
				}
			}
		} else {
			v46 = 1u32;
			break 'b4;
		}
	}
	'b11: {
		v47 = 2u32.wrapping_add(v46);
		v48 = (a1 != 0u64);
		if v48 {
			v60 = ceq_r(a3, splat(0u32 as u32));
			v63 = v60;
			break 'b11;
		} else {
			v63 = splat(if v48 { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	'b16: {
		v64 = v63;
		v65 = and_r(v9, v64);
		v66 = any(&v65);
		if v66 {
			(((a1.wrapping_add(((a2 as u64))) as u64)) as *mut u8).write_unaligned(1u8);
			v73 = a1.wrapping_add(((a2.wrapping_add(1u32) as u64)));
			(((v73 as u64)) as *mut u8).write_unaligned(((v37 as u8)));
			v76 = a2.wrapping_add(2u32);
			v77 = (((a0 as u64)) as *const u64).read_unaligned();
			v78 = i0815ca63a67e0b8b(cx, fp.wrapping_add(5120), v65[0], v65[1], a1, v76, v77);
			break 'b16;
		} else {
			break 'b16;
		}
	}
	'b20: {
		if v48 {
			(v86, v87) = (v9, a3);
			'l19: loop {
				v88 = any(&v86);
				if v88 {
					v91 = clt_r(v87, splat(256u32 as u32));
					v92 = and_r(v86, v91);
					v93 = any(&v92);
					if v93 {
						v96 = a2.wrapping_add(v47);
						v97 = add_r(splat(v96 as u32), v87);
						v99 = add64(splat64(a1 as u64), cat_w(v97, R([vdupq_n_u32(0); 2])));
						v100 = a0.wrapping_add(80u64);
						v103 = ld_u8((0u64.wrapping_add((v100 as u64))) as *const u8, ix_on(v92, v87), 1);
						{ let i = words2(v97); stj_u8(v92, v103, |j| ((0u64.wrapping_add((a1 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						if v93 {
							v107 = add_r(v87, splat(a4 as u32));
							(v86, v87) = (v92, v107);
							continue 'l19;
						} else {
							break 'b20;
						}
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
		} else {
			break 'b20;
		}
	}
	v84 = v47.wrapping_add(256u32);
	(v110, v111) = (0u32, splat(v84 as u32));
	'l23: loop {
		'b30: {
			v112 = add_r(splat(v110 as u32), a3);
			v113 = clt_r(v112, splat(256u32 as u32));
			v114 = v113;
			v115 = and_r(v9, v114);
			v116 = bic_r(v9, v114);
			v117 = any(&v115);
			if v117 {
				v121 = a0.wrapping_add(336u64);
				v125 = ld_u32((0u64.wrapping_add((v121 as u64))) as *const u8, ix_on(v115, v112), 4);
				v126 = sx64(v125);
				v128 = shl64(sx64(v125), (1u64 as u32) % 64);
				v131 = eor_r(v128, sar64(v126, ((63i64 as i64) as u32) % 64));
				v134 = v131;
				break 'b30;
			} else {
				v134 = splat64(v24 as u64);
				break 'b30;
			}
		}
		'b34: {
			v135 = bsl_w(v116, splat64(0u64 as u64), v134);
			if v117 {
				(v146, v147, v148) = (v115, v135, splat(1u32 as u32));
				'l33: loop {
					v149 = any(&v146);
					if v149 {
						v152 = ge64(v147, splat64(128u64 as u64));
						v153 = and_r(v146, v152);
						v154 = any(&v153);
						if v154 {
							v158 = bsl_r(v153, add_r(v148, splat(1u32 as u32)), v148);
							if v154 {
								v162 = bsl_w(v153, shr64(v147, (7u64 as u32) % 64), v147);
								(v146, v147, v148) = (v153, v162, v158);
								continue 'l33;
							} else {
								v139 = v158;
								break 'b34;
							}
						} else {
							v139 = v148;
							break 'b34;
						}
					} else {
						v139 = v148;
						break 'b34;
					}
				}
			} else {
				v139 = splat(v25 as u32);
				break 'b34;
			}
		}
		'b41: {
			v140 = bsl_r(v116, splat(0u32 as u32), v139);
			v141 = (fp as u64).wrapping_add(2816);
			v142 = (fp as u64).wrapping_add(8192);
			i7f14204c8602f79f(cx, fp.wrapping_add(5120), v9[0], v9[1], v140[0], v140[1], a3[0], a3[1], a4, a5, v141.wrapping_sub(v142));
			if v48 {
				v167 = v113;
				break 'b41;
			} else {
				v167 = splat(if v48 { u32::MAX } else { 0 });
				break 'b41;
			}
		}
		'b46: {
			v168 = v167;
			v169 = and_r(v9, v168);
			v170 = any(&v169);
			if v170 {
				v172 = add_r(splat(a2 as u32), v111);
				v173 = fla((fp as u64).wrapping_add(2816), 8);
				v174 = ld_u32(((fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				v176 = { let c0: R<2> = add_r(v172, v174); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v169[0], v169[1], a1, c0[0], c0[1], v135[0], v135[1], v135[2], v135[3]) };
				break 'b46;
			} else {
				break 'b46;
			}
		}
		'b51: {
			v179 = fla((fp as u64).wrapping_add(2820), 8);
			v180 = ld_u32(((fp as u64).wrapping_add(2820)) as *const u8, iota(0), 8);
			v181 = add_r(v111, v180);
			v182 = any(&v9);
			if v182 {
				v184 = v110.wrapping_add(a4);
				if v182 {
					if ((v184 < 256u32)) {
						(v110, v111) = (v184, v181);
						continue 'l23;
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
		'b126: {
			if ((v37 == 0u32)) {
				'b61: {
					v193 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
					v194 = (v193 as u32);
					v195 = (v194 as u64);
					if ((v195 >= 128u64)) {
						(v200, v201) = (1u32, v195);
						'l60: loop {
							v202 = v200.wrapping_add(1u32);
							if v182 {
								v209 = v201.wrapping_shr(7u64 as u32);
								if v182 {
									if ((v209 >= 128u64)) {
										(v200, v201) = (v202, v209);
										continue 'l60;
									} else {
										v204 = v202;
										break 'b61;
									}
								} else {
									v204 = v202;
									break 'b61;
								}
							} else {
								v204 = v202;
								break 'b61;
							}
						}
					} else {
						v204 = 1u32;
						break 'b61;
					}
				}
				'b75: {
					v205 = (0u32 < v194);
					if v205 {
						(v217, v218) = (0u32, v204);
						'l74: loop {
							'b93: {
								v219 = a0.wrapping_add(1360u64);
								v222 = v219.wrapping_add((((v217 as u64)).wrapping_mul(16u64)));
								v224 = (((v222.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
								v226 = ((v224 as u64)).wrapping_shl(1u64 as u32);
								v229 = (v226 ^ ((v224.wrapping_shr((63i64 as i64) as u32) as u64)));
								if ((v229 >= 128u64)) {
									(v236, v237) = (1u32, v229);
									'l92: loop {
										v238 = v236.wrapping_add(1u32);
										if v182 {
											v248 = v237.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v248 >= 128u64)) {
													(v236, v237) = (v238, v248);
													continue 'l92;
												} else {
													v240 = v238;
													break 'b93;
												}
											} else {
												v240 = v238;
												break 'b93;
											}
										} else {
											v240 = v238;
											break 'b93;
										}
									}
								} else {
									v240 = 1u32;
									break 'b93;
								}
							}
							'b110: {
								v242 = (((v222.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
								v243 = (v242 as u64);
								if ((v243 >= 128u64)) {
									(v256, v257) = (1u32, v243);
									'l109: loop {
										v258 = v256.wrapping_add(1u32);
										if v182 {
											v266 = v257.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v266 >= 128u64)) {
													(v256, v257) = (v258, v266);
													continue 'l109;
												} else {
													v260 = v258;
													break 'b110;
												}
											} else {
												v260 = v258;
												break 'b110;
											}
										} else {
											v260 = v258;
											break 'b110;
										}
									}
								} else {
									v260 = 1u32;
									break 'b110;
								}
							}
							v262 = v218.wrapping_add(v240.wrapping_add(v260));
							if v182 {
								v274 = v217.wrapping_add(1u32);
								if v182 {
									if ((v274 < v194)) {
										(v217, v218) = (v274, v262);
										continue 'l74;
									} else {
										v232 = v262;
										break 'b75;
									}
								} else {
									v232 = v262;
									break 'b75;
								}
							} else {
								v232 = v262;
								break 'b75;
							}
						}
					} else {
						v232 = v204;
						break 'b75;
					}
				}
				'b94: {
					if v48 {
						v282 = ceq_r(a3, splat(0u32 as u32));
						v285 = v282;
						break 'b94;
					} else {
						v285 = splat(if v48 { u32::MAX } else { 0 });
						break 'b94;
					}
				}
				'b113: {
					v286 = v285;
					v287 = and_r(v9, v286);
					v288 = any(&v287);
					if v288 {
						v291 = { let c0: R<2> = add_r(splat(a2 as u32), v181); i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v287[0], v287[1], a1, c0[0], c0[1], v195) };
						if v288 {
							if v205 {
								(v296, v297) = (v291, 0u32);
								'l137: loop {
									v298 = a0.wrapping_add(1360u64);
									v301 = v298.wrapping_add((((v297 as u64)).wrapping_mul(16u64)));
									v303 = (((v301.wrapping_add(0u64) as u64)) as *const i64).read_unaligned();
									v305 = ((v303 as u64)).wrapping_shl(1u64 as u32);
									v309 = { let c0: R<4> = splat64(((v305 ^ ((v303.wrapping_shr((63i64 as i64) as u32) as u64)))) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v287[0], v287[1], a1, v296[0], v296[1], c0[0], c0[1], c0[2], c0[3]) };
									v311 = (((v301.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
									v313 = { let c0: R<4> = splat64(((v311 as u64)) as u64); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v287[0], v287[1], a1, v309[0], v309[1], c0[0], c0[1], c0[2], c0[3]) };
									if v288 {
										v319 = v297.wrapping_add(1u32);
										if v288 {
											if ((v319 < v194)) {
												(v296, v297) = (v313, v319);
												continue 'l137;
											} else {
												break 'b113;
											}
										} else {
											break 'b113;
										}
									} else {
										break 'b113;
									}
								}
							} else {
								break 'b113;
							}
						} else {
							break 'b113;
						}
					} else {
						break 'b113;
					}
				}
				v294 = add_r(v181, splat(v232 as u32));
				v327 = v294;
				break 'b126;
			} else {
				if ((v37 == 2u32)) {
					v330 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
					v331 = (v330 as u32);
					(v335, v336, v337) = (v9, a3, splat(0u32 as u32));
					'l62: loop {
						'b78: {
							v338 = any(&v335);
							if v338 {
								v344 = clt_r(v336, splat(v331 as u32));
								v345 = and_r(v335, v344);
								v346 = any(&v345);
								if v346 {
									v349 = a0.wrapping_add(18768u64);
									v352 = add64(splat64(v349 as u64), mul64(cat_w(v336, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v354 = ld_u64((0u64.wrapping_add((v349 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v345, v336), 16);
									v355 = ne64(v354, splat64((-1i64 as i64) as u64));
									v356 = v355;
									v357 = and_r(v345, v356);
									v359 = ld_u64(base_on(&v357, 0u64.wrapping_add((v349 as u64)).wrapping_add(8u64)), ix_on(v357, v336), 16);
									v362 = and_r(v355, lt64s(splat64((0i64 as i64) as u64), v359));
									v363 = bic_r(v345, v362);
									v366 = bsl_r(v345, add_r(v337, bsl_r(v363, splat(0u32 as u32), splat(1u32 as u32))), v337);
									if v346 {
										v369 = add_r(v336, splat(a4 as u32));
										(v335, v336, v337) = (v345, v369, v366);
										continue 'l62;
									} else {
										v340 = v366;
										break 'b78;
									}
								} else {
									v340 = v337;
									break 'b78;
								}
							} else {
								v340 = v337;
								break 'b78;
							}
						}
						'b95: {
							v341 = ie37235c5b47f07a6(cx, fp.wrapping_add(5120), v9[0], v9[1], v340[0], v340[1], a3[0], a3[1], a4, a5);
							if v48 {
								v372 = ceq_r(a3, splat(0u32 as u32));
								v375 = v372;
								break 'b95;
							} else {
								v375 = splat(if v48 { u32::MAX } else { 0 });
								break 'b95;
							}
						}
						'b114: {
							v376 = v375;
							v377 = and_r(v9, v376);
							v378 = any(&v377);
							if v378 {
								v380 = add_r(splat(a2 as u32), v181);
								v382 = i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v377[0], v377[1], a1, v380[0], v380[1], ((v341 as u64)));
								break 'b114;
							} else {
								break 'b114;
							}
						}
						'b139: {
							v385 = (v341 as u64);
							if ((v385 >= 128u64)) {
								(v388, v389) = (1u32, v385);
								'l138: loop {
									v390 = v388.wrapping_add(1u32);
									if v182 {
										v398 = v389.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v398 >= 128u64)) {
												(v388, v389) = (v390, v398);
												continue 'l138;
											} else {
												v392 = v390;
												break 'b139;
											}
										} else {
											v392 = v390;
											break 'b139;
										}
									} else {
										v392 = v390;
										break 'b139;
									}
								}
							} else {
								v392 = 1u32;
								break 'b139;
							}
						}
						v393 = add_r(v181, splat(v392 as u32));
						if ((0u32 < v331)) {
							(v406, v407) = (0u32, v393);
							'l157: loop {
								'b170: {
									v408 = add_r(splat(v406 as u32), a3);
									v409 = clt_r(v408, splat(v331 as u32));
									v410 = v409;
									v411 = and_r(v9, v410);
									v412 = a0.wrapping_add(18768u64);
									v415 = add64(splat64(v412 as u64), mul64(cat_w(v408, R([vdupq_n_u32(0); 2])), splat64(16u64 as u64)));
									v416 = add64(v415, splat64(0u64 as u64));
									v417 = ld_u64(base_on(&v411, 0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)), ix_on(v411, v408), 16);
									v419 = and_r(v409, ne64(v417, splat64((-1i64 as i64) as u64)));
									v420 = v419;
									v421 = and_r(v9, v420);
									v422 = add64(v415, splat64(8u64 as u64));
									v423 = ld_u64(base_on(&v421, 0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)), ix_on(v421, v408), 16);
									v425 = and_r(v419, lt64s(splat64((0i64 as i64) as u64), v423));
									v426 = v425;
									v427 = and_r(v9, v426);
									v428 = bic_r(v9, v426);
									v429 = any(&v427);
									if v429 {
										v433 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v427, v408), 16);
										v434 = v433;
										(v443, v444, v445) = (v427, v434, splat(1u32 as u32));
										'l169: loop {
											'b183: {
												v446 = any(&v443);
												if v446 {
													v453 = ge64(v444, splat64(128u64 as u64));
													v454 = and_r(v443, v453);
													v455 = any(&v454);
													if v455 {
														v459 = bsl_r(v454, add_r(v445, splat(1u32 as u32)), v445);
														if v455 {
															v463 = bsl_w(v454, shr64(v444, (7u64 as u32) % 64), v444);
															(v443, v444, v445) = (v454, v463, v459);
															continue 'l169;
														} else {
															v448 = v459;
															break 'b183;
														}
													} else {
														v448 = v445;
														break 'b183;
													}
												} else {
													v448 = v445;
													break 'b183;
												}
											}
											v449 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v427, v408), 16);
											v450 = v449;
											(v466, v467, v468) = (v427, v450, splat(1u32 as u32));
											'l192: loop {
												'b205: {
													v469 = any(&v466);
													if v469 {
														v475 = ge64(v467, splat64(128u64 as u64));
														v476 = and_r(v466, v475);
														v477 = any(&v476);
														if v477 {
															v481 = bsl_r(v476, add_r(v468, splat(1u32 as u32)), v468);
															if v477 {
																v485 = bsl_w(v476, shr64(v467, (7u64 as u32) % 64), v467);
																(v466, v467, v468) = (v476, v485, v481);
																continue 'l192;
															} else {
																v471 = v481;
																break 'b205;
															}
														} else {
															v471 = v468;
															break 'b205;
														}
													} else {
														v471 = v468;
														break 'b205;
													}
												}
												v472 = add_r(v448, v471);
												v437 = v472;
												break 'b170;
											}
										}
									} else {
										v437 = splat(v25 as u32);
										break 'b170;
									}
								}
								'b184: {
									v438 = bsl_r(v428, splat(0u32 as u32), v437);
									v439 = (fp as u64).wrapping_add(3840);
									i7f14204c8602f79f(cx, fp.wrapping_add(5120), v9[0], v9[1], v438[0], v438[1], a3[0], a3[1], a4, a5, v439.wrapping_sub(v142));
									if v48 {
										v490 = v425;
										break 'b184;
									} else {
										v490 = splat(if v48 { u32::MAX } else { 0 });
										break 'b184;
									}
								}
								'b200: {
									v491 = v490;
									v492 = and_r(v9, v491);
									v493 = any(&v492);
									if v493 {
										v495 = add_r(splat(a2 as u32), v407);
										v496 = fla((fp as u64).wrapping_add(3840), 8);
										v497 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
										v498 = add_r(v495, v497);
										v499 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v492, v408), 16);
										v501 = i97c8c2f78560987a(cx, fp.wrapping_add(5120), v492[0], v492[1], a1, v498[0], v498[1], v499[0], v499[1], v499[2], v499[3]);
										v502 = ld_u64((0u64.wrapping_add((v412 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v492, v408), 16);
										v504 = i97c8c2f78560987a(cx, fp.wrapping_add(5120), v492[0], v492[1], a1, v501[0], v501[1], v502[0], v502[1], v502[2], v502[3]);
										break 'b200;
									} else {
										break 'b200;
									}
								}
								v507 = fla((fp as u64).wrapping_add(3844), 8);
								v508 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
								v509 = add_r(v407, v508);
								if v182 {
									v511 = v406.wrapping_add(a4);
									if v182 {
										if ((v511 < v331)) {
											(v406, v407) = (v511, v509);
											continue 'l157;
										} else {
											v327 = v509;
											break 'b126;
										}
									} else {
										v327 = v509;
										break 'b126;
									}
								} else {
									v327 = v509;
									break 'b126;
								}
							}
						} else {
							v327 = v393;
							break 'b126;
						}
					}
				} else {
					'b71: {
						v333 = (v37 == 1u32);
						if v333 {
							v519 = a0.wrapping_add(2384u64);
							v523 = v519;
							break 'b71;
						} else {
							v521 = a0.wrapping_add(51536u64);
							v523 = v521;
							break 'b71;
						}
					}
					'b91: {
						if v333 {
							v527 = 4096u32;
							break 'b91;
						} else {
							v527 = 8192u32;
							break 'b91;
						}
					}
					(v529, v530, v531) = (v9, a3, splat(0u32 as u32));
					'l96: loop {
						'b117: {
							v532 = any(&v529);
							if v532 {
								v538 = clt_r(v530, splat(v527 as u32));
								v539 = and_r(v529, v538);
								v540 = any(&v539);
								if v540 {
									v546 = ld_u32((0u64.wrapping_add((v523 as u64))) as *const u8, ix_on(v539, v530), 4);
									v548 = cne_r(v546, splat(0u32 as u32));
									v549 = bic_r(v539, v548);
									v552 = bsl_r(v539, add_r(v531, bsl_r(v549, splat(0u32 as u32), splat(1u32 as u32))), v531);
									if v540 {
										v555 = add_r(v530, splat(a4 as u32));
										(v529, v530, v531) = (v539, v555, v552);
										continue 'l96;
									} else {
										v534 = v552;
										break 'b117;
									}
								} else {
									v534 = v531;
									break 'b117;
								}
							} else {
								v534 = v531;
								break 'b117;
							}
						}
						'b140: {
							v535 = ie37235c5b47f07a6(cx, fp.wrapping_add(5120), v9[0], v9[1], v534[0], v534[1], a3[0], a3[1], a4, a5);
							if v48 {
								v558 = ceq_r(a3, splat(0u32 as u32));
								v561 = v558;
								break 'b140;
							} else {
								v561 = splat(if v48 { u32::MAX } else { 0 });
								break 'b140;
							}
						}
						'b160: {
							v562 = v561;
							v563 = and_r(v9, v562);
							v564 = any(&v563);
							if v564 {
								v566 = add_r(splat(a2 as u32), v181);
								v568 = i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v563[0], v563[1], a1, v566[0], v566[1], ((v535 as u64)));
								if v333 {
									v575 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
									v577 = ((v575 as u64)).wrapping_shl(1u64 as u32);
									v581 = i5b6c18df1f1fbd69(cx, fp.wrapping_add(5120), v563[0], v563[1], a1, v568[0], v568[1], ((v577 ^ ((v575.wrapping_shr((63i64 as i64) as u32) as u64)))));
									break 'b160;
								} else {
									break 'b160;
								}
							} else {
								break 'b160;
							}
						}
						'b172: {
							v571 = (v535 as u64);
							if ((v571 >= 128u64)) {
								(v584, v585) = (1u32, v571);
								'l171: loop {
									v586 = v584.wrapping_add(1u32);
									if v182 {
										v592 = v585.wrapping_shr(7u64 as u32);
										if v182 {
											if ((v592 >= 128u64)) {
												(v584, v585) = (v586, v592);
												continue 'l171;
											} else {
												v588 = v586;
												break 'b172;
											}
										} else {
											v588 = v586;
											break 'b172;
										}
									} else {
										v588 = v586;
										break 'b172;
									}
								}
							} else {
								v588 = 1u32;
								break 'b172;
							}
						}
						'b189: {
							if v333 {
								v601 = (((a0.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
								v603 = ((v601 as u64)).wrapping_shl(1u64 as u32);
								v606 = (v603 ^ ((v601.wrapping_shr((63i64 as i64) as u32) as u64)));
								if ((v606 >= 128u64)) {
									(v616, v617) = (1u32, v606);
									'l197: loop {
										v618 = v616.wrapping_add(1u32);
										if v182 {
											v622 = v617.wrapping_shr(7u64 as u32);
											if v182 {
												if ((v622 >= 128u64)) {
													(v616, v617) = (v618, v622);
													continue 'l197;
												} else {
													v610 = v618;
													break 'b189;
												}
											} else {
												v610 = v618;
												break 'b189;
											}
										} else {
											v610 = v618;
											break 'b189;
										}
									}
								} else {
									v610 = 1u32;
									break 'b189;
								}
							} else {
								v610 = 0u32;
								break 'b189;
							}
						}
						v613 = (words2(add_r(v181, splat(v588.wrapping_add(v610) as u32)))[first(&v9) & 7] as u32);
						v614 = i7745094efab239fb(cx, fp.wrapping_add(5120), v9[0], v9[1], v523, v527, a1, a2, v613, a3[0], a3[1], a4, a5);
						v327 = v614;
						break 'b126;
					}
				}
			}
		}
		return v327;
	}
}

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn iaff3dd19e1a7bf07(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u32;
	let mut v22: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	'b3: {
		v1 = k;
		v9 = i756ab22554008e31(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3);
		v10 = (v9 as u32);
		if ((v10 == 4294967295u32)) {
			v22 = splat(1u32 as u32);
			break 'b3;
		} else {
			v16 = i0e819a34cf4958a1(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, ((v9.wrapping_shr(32u64 as u32) as u32)), v10, 0u32, 1u32, a3);
			v18 = clt_r(v16, splat(1u32 as u32));
			v19 = bic_r(v1, v18);
			v20 = bsl_r(v19, v16, splat(1u32 as u32));
			v22 = v20;
			break 'b3;
		}
	}
	return v22;
}

/// `consolidate_open_items_inner`, called.
pub(super) unsafe extern "C" fn ib00f154195c254a6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `delta_guard`'s chunk of every lane.
pub(super) unsafe fn ib018c2b9bc1ca7d8(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i0aa99da17aef75b8(cx, fp.wrapping_add(8192), v1[0], v1[1], v61[0], v61[1]);
	return;
}

/// `po_drawn`, called.
pub(super) unsafe extern "C" fn ib01e1ede39becc71(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v20: u32;
	let mut v21: R<4>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v45: bool;
	let mut v47: u32;
	v4 = k;
	ide25f6e30bb81073(cx, fp.wrapping_add(3072), v4[0], v4[1], a0, a1[0], a1[1]);
	v17 = eor_r(splat64(a2 as u64), mul64(cat_w(a3, R([vdupq_n_u32(0); 2])), splat64(11400714819323198485u64 as u64)));
	(v19, v20) = (v17, 63u32);
	'l1: loop {
		v21 = add64(v19, splat64(11400714819323198485u64 as u64));
		v24 = mul64(eor_r(v21, shr64(v21, (30u64 as u32) % 64)), splat64(13787848793156543929u64 as u64));
		v27 = mul64(eor_r(v24, shr64(v24, (27u64 as u32) % 64)), splat64(10723151780598845931u64 as u64));
		v29 = eor_r(v27, shr64(v27, (31u64 as u32) % 64));
		v31 = (v20.wrapping_add(1u32) as u64);
		v33 = lo::<2, 4>(({ let w0 = l64(v29); let w1 = l64(splat64(v31 as u64)); let mut _o = [0u64; 8]; let mut _m = bits(&v4); while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; _o[j] = ((((w0[j] as u64)).checked_rem(((w1[j] as u64))).unwrap_or(0)) as u64); } r64(_o) }));
		v34 = add_r(a1, splat(24u32 as u32));
		v35 = add_r(v34, splat(v20 as u32));
		v37 = add64(splat64(a0 as u64), cat_w(v35, R([vdupq_n_u32(0); 2])));
		v38 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v35), 1);
		v39 = add_r(v34, v33);
		v41 = add64(splat64(a0 as u64), cat_w(v39, R([vdupq_n_u32(0); 2])));
		v42 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v39), 1);
		{ let i = words2(v35); stj_u8(v4, v42, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		{ let i = words2(v39); stj_u8(v4, v38, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		v45 = any(&v4);
		if v45 {
			v47 = v20.wrapping_sub(1u32);
			if v45 {
				if ((v47 >= 1u32)) {
					(v19, v20) = (v21, v47);
					continue 'l1;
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

/// `enc_sample_wraps`, called.
pub(super) unsafe extern "C" fn ib01e37e23d4fb88f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v26: bool;
	let mut v21: u32;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v38: u32;
	let mut v30: bool;
	let mut v31: u32;
	let mut v33: bool;
	let mut v34: bool;
	let mut v63: bool;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v59: u32;
	let mut v61: bool;
	let mut v79: u32;
	let mut v64: bool;
	let mut v66: u32;
	let mut v69: u32;
	let mut v74: u32;
	'b4: {
		v2 = k;
		v15 = a0.wrapping_add(248u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u32 < a2)) {
			(v19, v20) = (0u32, false);
			'l3: loop {
				'b7: {
					v21 = v19.checked_div(128u32).unwrap_or(0);
					v22 = v21.wrapping_mul(128u32);
					v23 = v19.wrapping_add(256u32);
					v24 = (v23 < a2);
					if v24 {
						v38 = v23;
						break 'b7;
					} else {
						v38 = a2;
						break 'b7;
					}
				}
				'b11: {
					if ((v22 < v38)) {
						(v30, v31) = (v20, v21);
						'l10: loop {
							'b16: {
								if v30 {
									v63 = v30;
									break 'b16;
								} else {
									v44 = (fp as u64).wrapping_add(13312);
									core::ptr::copy((v15 as u64) as *const u8, (v44 as u64) as *mut u8, 104);
									v46 = (fp as u64).wrapping_add(13348);
									v47 = (((v46 as u64)) as *const u32).read_unaligned();
									v48 = (fp as u64).wrapping_add(13400);
									v49 = (((v48 as u64)) as *const u32).read_unaligned();
									v59 = (((v16.wrapping_add(((v47.wrapping_add(a1.wrapping_mul(v49).wrapping_add(v31).wrapping_mul(6u32).wrapping_add(0u32).wrapping_mul(64u32)).wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v61 = (v59.wrapping_shr(16u32 as u32) != 0u32);
									v63 = v61;
									break 'b16;
								}
							}
							v64 = any(&v2);
							if v64 {
								v66 = v31.wrapping_add(1u32);
								if v64 {
									'b27: {
										v69 = v66.wrapping_mul(128u32);
										if v24 {
											v74 = v23;
											break 'b27;
										} else {
											v74 = a2;
											break 'b27;
										}
									}
									if ((v69 < v74)) {
										(v30, v31) = (v63, v66);
										continue 'l10;
									} else {
										v33 = v63;
										break 'b11;
									}
								} else {
									v33 = v63;
									break 'b11;
								}
							} else {
								v33 = v63;
								break 'b11;
							}
						}
					} else {
						v33 = v20;
						break 'b11;
					}
				}
				v34 = any(&v2);
				if v34 {
					v79 = v19.wrapping_add(2048u32);
					if v34 {
						if ((v79 < a2)) {
							(v19, v20) = (v79, v33);
							continue 'l3;
						} else {
							v26 = v33;
							break 'b4;
						}
					} else {
						v26 = v33;
						break 'b4;
					}
				} else {
					v26 = v33;
					break 'b4;
				}
			}
		} else {
			v26 = false;
			break 'b4;
		}
	}
	return v26;
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn ib030be64b7cfb721(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let mut v6: R<2>;
	let mut v13: R<2>;
	let mut v22: u64;
	let mut v30: u32;
	let mut v36: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v54: u32;
	let mut v58: u64;
	let mut v63: R<2>;
	let mut v64: u64;
	let mut v65: R<2>;
	let mut v66: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v68: bool;
	let mut v77: u32;
	let mut v86: u32;
	let mut v89: u64;
	let mut v91: u64;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v101: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u32;
	let mut v132: R<2>;
	let mut v123: u64;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v129: R<4>;
	let mut v130: R<2>;
	let mut v135: u64;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v141: R<4>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v155: R<2>;
	let mut v199: R<4>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v205: R<4>;
	let mut v206: R<4>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v213: R<4>;
	let mut v217: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v162: u32;
	let mut v166: u32;
	let mut v170: u64;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v176: R<4>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v183: R<4>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v236: R<2>;
	let mut v239: u64;
	let mut v246: u64;
	let mut v244: u64;
	let mut v248: R<4>;
	'b5: {
		v6 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v22 = 0u64;
		v30 = 4u32.wrapping_mul(a3);
		v36 = (((a1.wrapping_add((((44u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v42 = (((a1.wrapping_add((((60u32.wrapping_add(v30).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v43 = a4.wrapping_shr(10u32 as u32);
		v44 = v43.wrapping_mul(4u32);
		v45 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v6[0], v6[1], a0, v42, v44, 4u32);
		v46 = (v45 as u32);
		v48 = ia8e0026196548ce1(cx, fp.wrapping_add(10240), v6[0], v6[1], a0, v42, v44.wrapping_add(4u32), 4u32);
		v49 = (v48 as u32);
		v54 = (((a1.wrapping_add((((136u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 0u32)) {
			v58 = ((v36 as u64)).wrapping_add(8u64);
			if ((v58 > ((v54 as u64)))) {
				(v63, v64, v65, v66, v67) = (v13, 0u64, v6, v46, v49);
				break 'b5;
			} else {
				'b10: {
					v72 = v54.wrapping_sub(v36).wrapping_sub(8u32);
					if ((v49 < v72)) {
						v77 = v49;
						break 'b10;
					} else {
						v77 = v72;
						break 'b10;
					}
				}
				if ((v46 < v77)) {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v77);
					break 'b5;
				} else {
					(v63, v64, v65, v66, v67) = (v6, v22, v13, v77, v77);
					break 'b5;
				}
			}
		} else {
			(v63, v64, v65, v66, v67) = (v6, v22, v13, v46, v49);
			break 'b5;
		}
	}
	'b13: {
		v68 = any(&v63);
		if v68 {
			'b18: {
				v86 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v89 = (((v86 as u64)).wrapping_add(255u64)).wrapping_shr(8u64 as u32);
				v91 = ((v43 as u64)).wrapping_mul(4u64);
				if ((v89 > v91)) {
					'b19: {
						v97 = v89.wrapping_sub(v91);
						if ((4u64 < v97)) {
							v106 = 4u64;
							break 'b19;
						} else {
							v106 = v97;
							break 'b19;
						}
					}
					v107 = (v106 as u32);
					v101 = v107;
					break 'b18;
				} else {
					v101 = 0u32;
					break 'b18;
				}
			}
			if ((v101 == 0u32)) {
				v109 = if any(&v63) { 0u64 } else { v64 };
				v95 = splat64(v109 as u64);
				break 'b13;
			} else {
				if v68 {
					'b26: {
						v112 = (v66 as u64);
						v113 = (v67 as u64);
						v115 = (a4.wrapping_shr(8u32 as u32) & 3u32);
						if ((v115 == 0u32)) {
							v132 = splat(0u32 as u32);
							break 'b26;
						} else {
							v123 = v112.wrapping_add(2u64.wrapping_mul(((v115.wrapping_sub(1u32) as u64))));
							v125 = splat(if ((v123 < v113)) { u32::MAX } else { 0 });
							v126 = bic_r(v63, v125);
							v129 = { let c0: R<2> = splat(v36 as u32); let c1: R<2> = splat((((if any(&v126) { v113 } else { v123 }) as u32)) as u32); id7b3e245c1b726b4(cx, fp.wrapping_add(10240), v63[0], v63[1], a0, c0[0], c0[1], c1[0], c1[1], 2u32) };
							v130 = lo::<2, 4>(v129);
							v132 = v130;
							break 'b26;
						}
					}
					v135 = v112.wrapping_add(2u64.wrapping_mul(((v115 as u64))));
					v137 = splat(if ((v135 < v113)) { u32::MAX } else { 0 });
					v138 = bic_r(v63, v137);
					v141 = { let c0: R<2> = splat(v36 as u32); let c1: R<2> = splat((((if any(&v138) { v113 } else { v135 }) as u32)) as u32); id7b3e245c1b726b4(cx, fp.wrapping_add(10240), v63[0], v63[1], a0, c0[0], c0[1], c1[0], c1[1], 2u32) };
					v142 = lo::<2, 4>(v141);
					v145 = v112.wrapping_add(2u64.wrapping_mul(((v101 as u64))));
					v148 = ((((a4 & 255u32)) as u64)).wrapping_mul(72340172838076673u64);
					(v150, v151, v152) = (v63, v132, v132);
					'l27: loop {
						'b32: {
							v153 = any(&v150);
							if v153 {
								v193 = clt_r(v151, v142);
								v194 = and_r(v150, v193);
								v195 = any(&v194);
								if v195 {
									v199 = add64(splat64(v145 as u64), cat_w(v151, R([vdupq_n_u32(0); 2])));
									v201 = lt64(v199, splat64(v113 as u64));
									v202 = bic_r(v194, v201);
									v205 = { let c0: R<2> = splat(v36 as u32); let c1: R<2> = (lo::<2, 4>(bsl_w(v202, splat64(v113 as u64), v199))); id7b3e245c1b726b4(cx, fp.wrapping_add(10240), v194[0], v194[1], a0, c0[0], c0[1], c1[0], c1[1], 8u32) };
									v206 = orr_r(v205, splat64(9259542123273814144u64 as u64));
									v209 = sub64(v206, splat64(((v148 & ((!9259542123273814144u64)))) as u64));
									v211 = and_r(mvn_r(v205), splat64(v148 as u64));
									v213 = mvn_r(eor_r(v205, splat64(v148 as u64)));
									v217 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v211, and_r(v213, mvn_r(v209))));
									v218 = sub_r(v142, v151);
									v220 = cge_r(v218, splat(8u32 as u32));
									v221 = bic_r(v194, v220);
									v227 = bsl_w(v221, and_r(v217, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v218), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v217);
									v228 = { let w0 = l64(v227); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
									v231 = bsl_r(v194, add_r(v152, (lo::<2, 4>(v228))), v152);
									v232 = bic_r(v194, v65);
									v233 = any(&v232);
									if v233 {
										v236 = add_r(v151, splat(8u32 as u32));
										(v150, v151, v152) = (v232, v236, v231);
										continue 'l27;
									} else {
										v155 = v231;
										break 'b32;
									}
								} else {
									v155 = v152;
									break 'b32;
								}
							} else {
								v155 = v152;
								break 'b32;
							}
						}
						'b37: {
							v156 = bic_r(v63, v65);
							v157 = bsl_r(v156, v155, v132);
							v162 = (((base_on(&v156, (a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as u64)) as *const u32).read_unaligned();
							v166 = (v162.wrapping_shr(((v30.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
							v170 = v112.wrapping_add(2u64.wrapping_mul(((v101.wrapping_sub(1u32) as u64))));
							v172 = splat(if ((v170 < v113)) { u32::MAX } else { 0 });
							v173 = bic_r(v156, v172);
							v176 = { let c0: R<2> = splat(v36 as u32); let c1: R<2> = splat((((if any(&v173) { v113 } else { v170 }) as u32)) as u32); id7b3e245c1b726b4(cx, fp.wrapping_add(10240), v156[0], v156[1], a0, c0[0], c0[1], c1[0], c1[1], 2u32) };
							v179 = add64(splat64(v145 as u64), cat_w((lo::<2, 4>(v176)), R([vdupq_n_u32(0); 2])));
							v180 = cat_w(v157, R([vdupq_n_u32(0); 2]));
							v183 = add64(v179, mul64(v180, splat64(((v166 as u64)) as u64)));
							v185 = lt64(v183, splat64(v113 as u64));
							v186 = bic_r(v156, v185);
							v189 = { let c0: R<2> = splat(v36 as u32); let c1: R<2> = (lo::<2, 4>(bsl_w(v186, splat64(v113 as u64), v183))); id7b3e245c1b726b4(cx, fp.wrapping_add(10240), v156[0], v156[1], a0, c0[0], c0[1], c1[0], c1[1], 8u32) };
							if ((v166 >= 8u32)) {
								v239 = (!0u64);
								v246 = v239;
								break 'b37;
							} else {
								v244 = 1u64.wrapping_shl(((v166.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
								v246 = v244;
								break 'b37;
							}
						}
						v248 = bsl_w(v156, and_r(v189, splat64(v246 as u64)), splat64(v64 as u64));
						v95 = v248;
						break 'b13;
					}
				} else {
					v95 = splat64(v64 as u64);
					break 'b13;
				}
			}
		} else {
			v95 = splat64(v64 as u64);
			break 'b13;
		}
	}
	return v95;
}

/// `merge_ixplaces`'s chunk of every lane.
pub(super) unsafe fn ib0322f0ebb3bbea2(cx: Cx) {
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
	id9ac7ae5e6ffef0a(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `plan_order_patterns_items_inner`, called.
pub(super) unsafe extern "C" fn ib04fe991920a98de(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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

/// `room_add`, called.
pub(super) unsafe extern "C" fn ib06f61f5bc516724(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v65: R<4>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v68: R<4>;
	let mut v12: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: bool;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v47: u64;
	let mut v70: u64;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: u32;
	v0 = k;
	v65 = fla((fp as u64).wrapping_add(0), 4);
	v66 = (fp as u64).wrapping_add(0);
	v67 = a2.wrapping_sub(v66);
	v68 = add64(v65, splat64(v67 as u64));
	v12 = (fp as u64).wrapping_add(2560);
	core::ptr::write_bytes((v12 as u64) as *mut u8, 0, 16);
	(((v12 as u64)) as *mut u32).write_unaligned(0u32);
	v15 = (fp as u64).wrapping_add(2564);
	(((v15 as u64)) as *mut u32).write_unaligned(0u32);
	v17 = (fp as u64).wrapping_add(2568);
	(((v17 as u64)) as *mut u32).write_unaligned(0u32);
	v19 = (fp as u64).wrapping_add(2572);
	(((v19 as u64)) as *mut u32).write_unaligned(0u32);
	v21 = i48aebce3fde90ed3(cx, fp.wrapping_add(3584), v0[0], v0[1], a0, a1[0], a1[1], 0u32, v12);
	v23 = ceq_r(v21, splat(4294967295u32 as u32));
	v24 = and_r(v0, v23);
	v25 = bic_r(v0, v24);
	v26 = any(&v25);
	if v26 {
		v28 = add_r(v21, splat(24u32 as u32));
		v31 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v28), 1);
		(v34, v35) = (v25, 0u32);
		'l3: loop {
			v36 = any(&v34);
			if v36 {
				v38 = clt_r(splat(v35 as u32), v31);
				v41 = and_r(v38, splat(if ((v35 < 9u32)) { u32::MAX } else { 0 }));
				v42 = and_r(v34, v41);
				v43 = any(&v42);
				if v43 {
					v47 = ((v35 as u64)).wrapping_mul(4u64);
					v70 = v47.wrapping_shl(5u64 as u32);
					v48 = add64(v68, splat64(v70 as u64));
					v49 = add_r(v21, splat(32u32 as u32));
					v50 = 4u32.wrapping_mul(v35);
					v51 = add_r(v49, splat(v50 as u32));
					v54 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v51), 1);
					v55 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					{ let v = add_r(v55, v54); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v42, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v67 as u64)).wrapping_add((v70 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v58 = bic_r(v42, v24);
					v59 = any(&v58);
					if v59 {
						v62 = v35.wrapping_add(1u32);
						(v34, v35) = (v58, v62);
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
		return ;
	}
}

/// `ch_pv_of`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ib0717bf21f34396c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v29: u32;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v63: R<4>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v86: R<2>;
	let mut v91: R<2>;
	let mut v92: u32;
	let mut v93: R<2>;
	let mut v89: R<2>;
	let mut v94: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v96: R<2>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v130: u32;
	let mut v134: R<2>;
	let mut v139: R<2>;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v137: R<2>;
	let mut v143: bool;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v211: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v216: bool;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v158: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v219: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v235: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v261: R<4>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v268: R<2>;
	let mut v272: R<2>;
	let mut v274: R<2>;
	let mut v277: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: u32;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v287: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v298: R<4>;
	let mut v299: R<4>;
	let mut v300: R<4>;
	let mut v301: R<4>;
	let mut v302: R<4>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: u64;
	let mut v307: R<2>;
	let mut v308: R<2>;
	let mut v309: bool;
	let mut v312: u32;
	let mut v313: u64;
	let mut v314: u64;
	let mut v318: u32;
	let mut v319: u64;
	let mut v320: u64;
	let mut v324: R<4>;
	let mut v326: R<4>;
	let mut v329: R<2>;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: bool;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v335: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: bool;
	let mut v363: R<2>;
	let mut v368: R<2>;
	let mut v369: R<4>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v376: R<2>;
	let mut v378: R<2>;
	let mut v383: R<2>;
	let mut v384: bool;
	let mut v386: R<2>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v29 = 0u32;
		v40 = ic49f0eca3e3f5b8b(cx, fp.wrapping_add(34816), v3[0], v3[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v42 = ceq_r(v40, splat(4294967295u32 as u32));
		v43 = and_r(v3, v42);
		v44 = bic_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			v48 = add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), a2));
			v49 = add64(a0, splat64(176u64 as u64));
			v50 = lda_u32(v49, v44);
			v51 = { let c0: R<2> = splat(0u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(34816), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], v50[0], v50[1], a2[0], a2[1], c0[0], c0[1]) };
			sta_u64(a4, v44, v51);
			v53 = add64(a4, splat64(8u64 as u64));
			v54 = lda_u32(v49, v44);
			v55 = { let c0: R<2> = splat(1u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(34816), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], v54[0], v54[1], a2[0], a2[1], c0[0], c0[1]) };
			sta_u64(v53, v44, v55);
			v57 = add64(a4, splat64(16u64 as u64));
			v58 = lda_u32(v49, v44);
			v59 = { let c0: R<2> = splat(2u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(34816), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], v58[0], v58[1], a2[0], a2[1], c0[0], c0[1]) };
			sta_u64(v57, v44, v59);
			sta_u32(add64(a4, splat64(24u64 as u64)), v44, a2);
			v63 = add64(a4, splat64(40u64 as u64));
			v67 = lda_u32_o(add64(a1, cat_w(add_r(v48, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
			sta_u32(v63, v44, v67);
			v69 = add64(a4, splat64(36u64 as u64));
			v71 = lda_u32_o(add64(a1, splat64(584u64 as u64)), v44);
			v75 = lda_u32_o(add64(a1, cat_w(add_r(v48, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
			sta_u32(v69, v44, add_r(v71, mul_r(splat(184u32 as u32), v75)));
			v79 = add64(a4, splat64(28u64 as u64));
			sta_u32(v79, v44, splat(0u32 as u32));
			v81 = add64(a4, splat64(32u64 as u64));
			sta_u32(v81, v44, splat(0u32 as u32));
			v86 = lda_u32_o(add64(a1, cat_w(add_r(v48, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v44);
			(v91, v92, v93) = (v44, 0u32, splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v94 = any(&v91);
					if v94 {
						v103 = lda_u32(v63, v91);
						v105 = clt_r(splat(v92 as u32), v103);
						v106 = and_r(v91, v105);
						v107 = any(&v106);
						if v107 {
							v110 = lda_u32(v69, v106);
							v111 = 184u32.wrapping_mul(v92);
							v116 = lda_u32(add64(a1, cat_w(add_r(add_r(v110, splat(v111 as u32)), splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
							v117 = lda_u32(v69, v106);
							v122 = lda_u32(add64(a1, cat_w(add_r(add_r(v117, splat(v111 as u32)), splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
							v125 = bsl_r(v106, add_r(v93, add_r(v116, v122)), v93);
							v126 = bic_r(v106, v43);
							v127 = any(&v126);
							if v127 {
								v130 = v92.wrapping_add(1u32);
								(v91, v92, v93) = (v126, v130, v125);
								continue 'l3;
							} else {
								v96 = v125;
								break 'b9;
							}
						} else {
							v96 = v93;
							break 'b9;
						}
					} else {
						v96 = v93;
						break 'b9;
					}
				}
				'b15: {
					v97 = sub_r(v86, v96);
					v99 = cge_r(a3, v97);
					v100 = and_r(v44, v99);
					v101 = any(&v100);
					if v101 {
						v134 = bsl_r(v100, sub_r(a3, v97), a3);
						(v139, v140, v141, v142) = (v100, 0u32, v134, v10);
						'l14: loop {
							v143 = any(&v139);
							if v143 {
								v145 = lda_u32(v63, v139);
								v147 = clt_r(splat(v140 as u32), v145);
								v148 = and_r(v139, v147);
								v149 = any(&v148);
								if v149 {
									'b27: {
										v152 = lda_u32(v69, v148);
										v154 = add_r(v152, splat(184u32.wrapping_mul(v140) as u32));
										v158 = lda_u32(add64(a1, cat_w(add_r(v154, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v148);
										v162 = lda_u32(add64(a1, cat_w(add_r(v154, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v148);
										v164 = clt_r(v141, v158);
										v165 = and_r(v148, v164);
										v166 = any(&v165);
										if v166 {
											sta_u32(v79, v165, splat(1u32 as u32));
											sta_u32(v81, v165, v154);
											v171 = orr_r(v142, v165);
											v174 = v171;
											break 'b27;
										} else {
											v174 = v142;
											break 'b27;
										}
									}
									'b35: {
										v175 = bic_r(v148, v174);
										v176 = bic_r(v175, v43);
										v177 = any(&v176);
										if v177 {
											'b38: {
												v179 = add_r(v158, v162);
												v181 = clt_r(v141, v179);
												v182 = and_r(v176, v181);
												v183 = any(&v182);
												if v183 {
													sta_u32(v79, v182, splat(2u32 as u32));
													sta_u32(v81, v182, v154);
													v195 = bsl_r(v182, sub_r(v141, v158), v141);
													v196 = orr_r(v174, v182);
													(v199, v200) = (v196, v195);
													break 'b38;
												} else {
													(v199, v200) = (v174, v141);
													break 'b38;
												}
											}
											v201 = bic_r(v176, v199);
											v202 = bic_r(v201, v43);
											v204 = bsl_r(v202, sub_r(v200, v179), v200);
											(v186, v187) = (v199, v204);
											break 'b35;
										} else {
											(v186, v187) = (v174, v141);
											break 'b35;
										}
									}
									v188 = bic_r(v148, v186);
									v189 = bic_r(v188, v43);
									v190 = any(&v189);
									if v190 {
										v206 = v140.wrapping_add(1u32);
										(v139, v140, v141, v142) = (v189, v206, v187, v186);
										continue 'l14;
									} else {
										v137 = v187;
										break 'b15;
									}
								} else {
									v137 = v141;
									break 'b15;
								}
							} else {
								v137 = v141;
								break 'b15;
							}
						}
					} else {
						v137 = a3;
						break 'b15;
					}
				}
				if v45 {
					'b26: {
						sta_u32(add64(a4, splat64(44u64 as u64)), v44, v137);
						v211 = lda_u32(v79, v44);
						v213 = ceq_r(v211, splat(2u32 as u32));
						v214 = and_r(v44, v213);
						v215 = bic_r(v44, v213);
						v216 = any(&v214);
						if v216 {
							v219 = lda_u32(v81, v214);
							v223 = lda_u32_o(add64(a1, cat_w(add_r(v219, splat(44u32 as u32)), R([vdupq_n_u32(0); 2]))), v214);
							v226 = v223;
							break 'b26;
						} else {
							v226 = splat(v29 as u32);
							break 'b26;
						}
					}
					'b32: {
						v227 = bsl_r(v215, splat(0u32 as u32), v226);
						v228 = lda_u32(v79, v44);
						v230 = ceq_r(v228, splat(2u32 as u32));
						v231 = and_r(v44, v230);
						v232 = bic_r(v44, v230);
						v233 = any(&v231);
						if v233 {
							v235 = lda_u32(v81, v231);
							v239 = lda_u32_o(add64(a1, cat_w(add_r(v235, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v231);
							v242 = v239;
							break 'b32;
						} else {
							v242 = splat(v29 as u32);
							break 'b32;
						}
					}
					'b41: {
						v243 = bsl_r(v232, splat(0u32 as u32), v242);
						v244 = add64(a4, splat64(52u64 as u64));
						v247 = ceq_r(and_r(v227, splat(7u32 as u32)), splat(0u32 as u32));
						v248 = bic_r(v44, v247);
						v251 = ceq_r(add_r(v137, splat(2u32 as u32)), v243);
						v252 = bic_r(v248, v251);
						v255 = ceq_r(add_r(v137, splat(1u32 as u32)), v243);
						v256 = bic_r(v252, v255);
						sta_u32(v244, v44, bsl_r(v248, bsl_r(v252, bsl_r(v256, splat(0u32 as u32), splat(2u32 as u32)), splat(1u32 as u32)), splat(0u32 as u32)));
						v261 = add64(a4, splat64(48u64 as u64));
						v262 = lda_u32(v79, v44);
						v263 = ceq_r(v262, splat(2u32 as u32));
						v264 = v263;
						v265 = and_r(v44, v264);
						v266 = any(&v265);
						if v266 {
							v268 = lda_u32(v81, v265);
							v272 = lda_u32_o(add64(a1, cat_w(add_r(v268, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v265);
							v274 = bsl_r(v265, cne_r(v272, splat(0u32 as u32)), v263);
							v277 = v274;
							break 'b41;
						} else {
							v277 = v263;
							break 'b41;
						}
					}
					v278 = v277;
					v279 = and_r(v44, v278);
					v280 = lda_u32(v244, v279);
					v283 = and_r(v277, cne_r(v280, splat(1u32 as u32)));
					v284 = bic_r(v44, v283);
					sta_u32(v261, v44, bsl_r(v284, splat(0u32 as u32), splat(1u32 as u32)));
					v287 = lda_u32(v244, v44);
					v289 = ceq_r(v287, splat(2u32 as u32));
					v290 = and_r(v44, v289);
					v291 = bsl_r(v290, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v292 = orr_r(v43, v290);
					v293 = bic_r(v44, v292);
					v294 = any(&v293);
					if v294 {
						'b46: {
							v298 = cat_w(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v227, splat(1008u32 as u32)).0[r], vdupq_n_s32(-(((4u32 as u32) % 32) as i32))); r += 1; } R(_o) }), R([vdupq_n_u32(0); 2]));
							v299 = fla((fp as u64).wrapping_add(9472), 384);
							v300 = lda_u64(a4, v293);
							v301 = lda_u64(v53, v293);
							v302 = add64(a0, splat64(180u64 as u64));
							v303 = lda_u32(v302, v293);
							v304 = fla((fp as u64).wrapping_add(42240), 384);
							v305 = (l64(a0)[first(&v293) & 7] as u64);
							v307 = eq64(a0, splat64(v305 as u64));
							v308 = bic_r(v293, v307);
							v309 = any(&v308);
							if v309 {
								v312 = (words2(v303)[first(&v293) & 7] as u32);
								v313 = (fp as u64).wrapping_add(42240);
								v314 = (fp as u64).wrapping_add(98816);
								i1d7a63ac702823ed(cx, fp.wrapping_add(67072), v293[0], v293[1], a0[0], a0[1], a0[2], a0[3], v312, 0u32, v300[0], v300[1], v300[2], v300[3], 1u32, v301[0], v301[1], v301[2], v301[3], v313.wrapping_sub(v314));
								break 'b46;
							} else {
								v318 = (words2(v303)[first(&v293) & 7] as u32);
								v319 = (fp as u64).wrapping_add(42240);
								v320 = (fp as u64).wrapping_add(98816);
								i2b9ec4c6a092bf0a(cx, fp.wrapping_add(67072), v293[0], v293[1], v305, v318, 0u32, v300[0], v300[1], v300[2], v300[3], 1u32, v301[0], v301[1], v301[2], v301[3], v319.wrapping_sub(v320));
								break 'b46;
							}
						}
						v324 = fla((fp as u64).wrapping_add(54784), 4);
						v326 = fla((fp as u64).wrapping_add(21760), 4);
						cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(42240), &v293, 384);
						v329 = i287fc33d2de4e71c(cx, fp.wrapping_add(34816), v293[0], v293[1], v299[0], v299[1], v299[2], v299[3]);
						(v331, v332) = (v293, v329);
						'l47: loop {
							'b52: {
								v333 = any(&v331);
								if v333 {
									v338 = cne_r(v332, splat(4294967295u32 as u32));
									v339 = and_r(v331, v338);
									v340 = any(&v339);
									if v340 {
										'b57: {
											v343 = lda_u32(v79, v339);
											v344 = lda_u32(v81, v339);
											v345 = i5c6bf4ecc05917a5(cx, fp.wrapping_add(34816), v339[0], v339[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v343[0], v343[1], v344[0], v344[1], v332[0], v332[1]);
											v346 = v345;
											v347 = and_r(v339, v346);
											v348 = lda_u32(v261, v347);
											v350 = and_r(v345, clt_r(v348, splat(64u32 as u32)));
											v351 = v350;
											v352 = and_r(v339, v351);
											v353 = any(&v352);
											if v353 {
												'b58: {
													v356 = lda_u32(v244, v352);
													v357 = ceq_r(v356, splat(1u32 as u32));
													v358 = v357;
													v359 = and_r(v352, v358);
													v360 = any(&v359);
													if v360 {
														v368 = lda_u32(v302, v359);
														v369 = { let c0: R<2> = splat(3u32 as u32); i11d3dffd7bfad631(cx, fp.wrapping_add(42496), v359[0], v359[1], a0[0], a0[1], a0[2], a0[3], v368[0], v368[1], v332[0], v332[1], c0[0], c0[1]) };
														v371 = bsl_r(v359, eq64(v369, v298), v357);
														v374 = v371;
														break 'b58;
													} else {
														v374 = v357;
														break 'b58;
													}
												}
												v376 = bsl_r(v352, ceq_r(v374, R([vdupq_n_u32(0); 2])), v350);
												v363 = v376;
												break 'b57;
											} else {
												v363 = v350;
												break 'b57;
											}
										}
										'b61: {
											v364 = v363;
											v365 = and_r(v339, v364);
											v366 = any(&v365);
											if v366 {
												v378 = lda_u32(v261, v365);
												sta_u32(v261, v365, add_r(v378, splat(1u32 as u32)));
												break 'b61;
											} else {
												break 'b61;
											}
										}
										v383 = bic_r(v339, v292);
										v384 = any(&v383);
										if v384 {
											v386 = i287fc33d2de4e71c(cx, fp.wrapping_add(34816), v383[0], v383[1], v299[0], v299[1], v299[2], v299[3]);
											(v331, v332) = (v383, v386);
											continue 'l47;
										} else {
											break 'b52;
										}
									} else {
										break 'b52;
									}
								} else {
									break 'b52;
								}
							}
							v335 = bsl_r(v293, splat(if true { u32::MAX } else { 0 }), v291);
							v89 = v335;
							break 'b4;
						}
					} else {
						v89 = v291;
						break 'b4;
					}
				} else {
					v89 = splat(if false { u32::MAX } else { 0 });
					break 'b4;
				}
			}
		} else {
			v89 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v89;
}

/// `sk_sat_mul`, called.
pub(super) unsafe extern "C" fn ib07c3b36343fba2e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v7: R<4>;
	let mut v8: R<4>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: R<4>;
	'b3: {
		v2 = k;
		v7 = shr64(a0, (32u64 as u32) % 64);
		v8 = and_r(a0, splat64(4294967295u64 as u64));
		v9 = a1.wrapping_shr(32u64 as u32);
		v10 = (a1 & 4294967295u64);
		v11 = ne64(v7, splat64(0u64 as u64));
		v14 = and_r(v11, splat(if ((v9 != 0u64)) { u32::MAX } else { 0 }));
		v15 = and_r(v2, v14);
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = mul64(v7, splat64(v10 as u64));
			v21 = add64(v19, mul64(v8, splat64(v9 as u64)));
			v23 = lt64(splat64(4294967295u64 as u64), v21);
			v24 = and_r(v16, v23);
			v25 = orr_r(v15, v24);
			v26 = bic_r(v16, v25);
			v27 = mul64(v8, splat64(v10 as u64));
			v29 = add64(v27, shl64(v21, (32u64 as u32) % 64));
			v31 = lt64(v29, v27);
			v32 = bic_r(v26, v31);
			v34 = bsl_w(v26, bsl_w(v32, v29, splat64(18446744073709551615u64 as u64)), splat64(18446744073709551615u64 as u64));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat64(18446744073709551615u64 as u64);
			break 'b3;
		}
	}
	return v37;
}

/// `probe_of_words`, called.
pub(super) unsafe extern "C" fn ib099d99f23d39af4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v0: R<2>;
	let mut v11: R<4>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v37: R<2>;
	let mut v38: u32;
	let mut v39: R<4>;
	let mut v40: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: u64;
	let mut v57: R<4>;
	let mut v59: R<4>;
	let mut v42: R<4>;
	let mut v62: u32;
	'b3: {
		v0 = k;
		v11 = fla((fp as u64).wrapping_add(6656), 384);
		v12 = (l64(a0)[first(&v0) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = any(&v15);
		if v16 {
			v18 = (fp as u64).wrapping_add(6656);
			v19 = (fp as u64).wrapping_add(62464);
			i0ffc06e7adfb7bb8(cx, fp.wrapping_add(44032), v0[0], v0[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v18.wrapping_sub(v19));
			break 'b3;
		} else {
			v23 = (fp as u64).wrapping_add(6656);
			v24 = (fp as u64).wrapping_add(62464);
			iff83f045f382973f(cx, fp.wrapping_add(44032), v0[0], v0[1], v12, a1[0], a1[1], v23.wrapping_sub(v24));
			break 'b3;
		}
	}
	v29 = ld_u64(((fp as u64).wrapping_add(6656).wrapping_add(280u64)) as *const u8, iota(0), 384);
	v30 = fla((fp as u64).wrapping_add(6960), 384);
	stj_u32(v0, a4, |j| (((fp as u64).wrapping_add(6960)).wrapping_add(j as u64 * 384)) as *mut u8);
	v32 = fla((fp as u64).wrapping_add(6832), 384);
	stj_u64(v0, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(6832)).wrapping_add(j as u64 * 384)) as *mut u8);
	v34 = fla((fp as u64).wrapping_add(6956), 384);
	stj_u32(v0, a3, |j| (((fp as u64).wrapping_add(6956)).wrapping_add(j as u64 * 384)) as *mut u8);
	(v37, v38, v39) = (v0, 0u32, v29);
	'l4: loop {
		'b9: {
			v40 = any(&v37);
			if v40 {
				v47 = clt_r(splat(v38 as u32), a4);
				v48 = and_r(v37, v47);
				v49 = any(&v48);
				if v49 {
					v52 = fla((fp as u64).wrapping_add(6936), 384);
					v53 = (v38 as u64);
					v57 = orr_r(v39, splat64(v53.wrapping_shl(((4u32.wrapping_mul(v38) as u64)) as u32) as u64));
					stj_u64(v48, v57, |j| (((fp as u64).wrapping_add(6936)).wrapping_add(j as u64 * 384)) as *mut u8);
					v59 = bsl_w(v48, v57, v39);
					if v49 {
						v62 = v38.wrapping_add(1u32);
						(v37, v38, v39) = (v48, v62, v59);
						continue 'l4;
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
		v42 = fla((fp as u64).wrapping_add(31744), 384);
		cpyb((fp as u64).wrapping_add(31744).wrapping_add((a5 as u64)), (fp as u64).wrapping_add(6656), &v0, 384);
		return ;
	}
}

