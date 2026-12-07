//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `own_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8fb9a7385831ad10(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v53: bool;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v80: R<4>;
	let mut v81: R<4>;
	let mut v84: i64;
	let mut v86: R<2>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<4>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v77: R<2>;
	let mut v119: bool;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v186: R<2>;
	let mut v187: u32;
	let mut v188: R<4>;
	let mut v130: R<2>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v121: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v189: bool;
	let mut v146: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v191: R<4>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v207: R<2>;
	let mut v209: R<4>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v161: R<4>;
	let mut v163: R<2>;
	let mut v166: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v217: u32;
	let mut v224: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v231: R<4>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v239: R<4>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v181: R<2>;
	let mut v253: u32;
	'b5: {
		v8 = k;
		v20 = add64(a1, splat64(48u64 as u64));
		v21 = lda_u32(v20, v8);
		v22 = add64(a1, splat64(44u64 as u64));
		v23 = lda_u32(v22, v8);
		v25 = ceq_r(v21, v23);
		v26 = and_r(v8, v25);
		v27 = bic_r(v8, v26);
		v28 = any(&v27);
		if v28 {
			'b7: {
				v30 = lda_u64(a1, v27);
				v32 = lda_u32_o(add64(v30, splat64(36u64 as u64)), v27);
				v34 = ceq_r(v32, splat(0u32 as u32));
				v35 = and_r(v27, v34);
				v36 = any(&v35);
				if v36 {
					v41 = lda_u32(v22, v35);
					(v49, v50, v51, v52) = (v35, v41, splat(4294967295u32 as u32), v26);
					'l6: loop {
						'b14: {
							v53 = any(&v49);
							if v53 {
								v61 = lda_u32(v20, v49);
								v63 = clt_r(v50, v61);
								v64 = and_r(v49, v63);
								v65 = any(&v64);
								if v65 {
									v68 = ia4b70b9f679199bc(cx, fp.wrapping_add(12288), v64, a0, a1, v50, a2);
									v69 = v68;
									v70 = and_r(v64, v69);
									v71 = bsl_r(v70, v50, v51);
									v72 = orr_r(v52, v70);
									v73 = bic_r(v64, v72);
									v74 = any(&v73);
									if v74 {
										v77 = add_r(v50, splat(1u32 as u32));
										(v49, v50, v51, v52) = (v73, v77, v71, v72);
										continue 'l6;
									} else {
										(v55, v56) = (v72, v71);
										break 'b14;
									}
								} else {
									(v55, v56) = (v52, v51);
									break 'b14;
								}
							} else {
								(v55, v56) = (v52, v51);
								break 'b14;
							}
						}
						v57 = bic_r(v35, v55);
						v58 = bsl_r(v57, splat(4294967295u32 as u32), v56);
						v59 = orr_r(v55, v57);
						(v44, v45) = (v59, v58);
						break 'b7;
					}
				} else {
					(v44, v45) = (v26, splat(4294967295u32 as u32));
					break 'b7;
				}
			}
			v46 = bic_r(v27, v44);
			v47 = any(&v46);
			if v47 {
				'b20: {
					v80 = lda_u64(a1, v46);
					v81 = lda_u64(a1, v46);
					v84 = (((112u32 & ((!7u32)))) as i64);
					v86 = lda_u32_o(add64(v81, splat64(112u64 as u64)), v46);
					v92 = add64(v80, cat_w((lo::<2, 4>(add64(splat64(v84 as u64), mul64(sx64(v86), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
					v94 = lda_u32(add64(v92, splat64(0u64 as u64)), v46);
					v96 = lda_u32(add64(v92, splat64(4u64 as u64)), v46);
					v98 = cne_r(v96, splat(0u32 as u32));
					v99 = and_r(v46, v98);
					v100 = any(&v99);
					if v100 {
						v104 = lda_u16(add64(v92, splat64(8u64 as u64)), v99);
						v105 = v104;
						v106 = i8619f9e30916cf55(cx, fp.wrapping_add(12288), v99, a0, a2, v105);
						v107 = lda_u32(v22, v99);
						v108 = lda_u32(v20, v99);
						(v116, v117, v118) = (v99, v107, v108);
						'l19: loop {
							'b27: {
								v119 = any(&v116);
								if v119 {
									v124 = clt_r(v117, v118);
									v125 = and_r(v116, v124);
									v126 = any(&v125);
									if v126 {
										v130 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v117, v118).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
										v131 = i74bd6b5b7d04d110(cx, fp.wrapping_add(12288), v125, a1, v130, v105);
										v133 = lt64s(v131, v106);
										v134 = and_r(v125, v133);
										v135 = bic_r(v125, v133);
										v137 = bsl_r(v134, add_r(v130, splat(1u32 as u32)), v117);
										v138 = bsl_r(v135, v130, v118);
										v139 = bic_r(v125, v44);
										(v116, v117, v118) = (v139, v137, v138);
										continue 'l19;
									} else {
										break 'b27;
									}
								} else {
									break 'b27;
								}
							}
							v121 = bic_r(v99, v44);
							(v142, v143, v144, v145) = (v121, v117, v45, v44);
							'l29: loop {
								'b39: {
									v146 = any(&v142);
									if v146 {
										'b43: {
											v154 = lda_u32(v20, v142);
											v155 = clt_r(v143, v154);
											v156 = v155;
											v157 = and_r(v142, v156);
											v158 = any(&v157);
											if v158 {
												v161 = i74bd6b5b7d04d110(cx, fp.wrapping_add(12288), v157, a1, v143, v105);
												v163 = bsl_r(v157, eq64(v161, v106), v155);
												v166 = v163;
												break 'b43;
											} else {
												v166 = v155;
												break 'b43;
											}
										}
										v167 = v166;
										v168 = and_r(v142, v167);
										v169 = any(&v168);
										if v169 {
											v171 = ia4b70b9f679199bc(cx, fp.wrapping_add(12288), v168, a0, a1, v143, a2);
											v172 = v171;
											v173 = and_r(v168, v172);
											v174 = bsl_r(v173, v143, v144);
											v175 = orr_r(v145, v173);
											v176 = bic_r(v168, v175);
											v177 = any(&v176);
											if v177 {
												v181 = bsl_r(v176, add_r(v143, splat(1u32 as u32)), v143);
												(v142, v143, v144, v145) = (v176, v181, v174, v175);
												continue 'l29;
											} else {
												(v148, v149) = (v175, v174);
												break 'b39;
											}
										} else {
											(v148, v149) = (v145, v144);
											break 'b39;
										}
									} else {
										(v148, v149) = (v145, v144);
										break 'b39;
									}
								}
								v150 = bic_r(v121, v148);
								v151 = bsl_r(v150, splat(4294967295u32 as u32), v149);
								v152 = orr_r(v148, v150);
								(v111, v112) = (v152, v151);
								break 'b20;
							}
						}
					} else {
						(v111, v112) = (v44, v45);
						break 'b20;
					}
				}
				v113 = bic_r(v46, v111);
				v114 = any(&v113);
				if v114 {
					(v186, v187, v188) = (v113, 0u32, splat64(2611923443488327891u64 as u64));
					'l28: loop {
						'b36: {
							v189 = any(&v186);
							if v189 {
								v197 = clt_r(splat(v187 as u32), v94);
								v198 = and_r(v186, v197);
								v199 = any(&v198);
								if v199 {
									v202 = lda_u64(a1, v198);
									v203 = add64(v92, splat64(8u64 as u64));
									v207 = lda_u16(add64(v203, splat64(((2u32.wrapping_mul(v187) as u64)) as u64)), v198);
									v209 = i8619f9e30916cf55(cx, fp.wrapping_add(12288), v198, a0, a2, v207);
									v211 = i39677bf322b423d6(cx, fp.wrapping_add(12288), v198, v202, 0u32, v188, v209);
									v212 = bsl_w(v198, v211, v188);
									v213 = bic_r(v198, v111);
									v214 = any(&v213);
									if v214 {
										v217 = v187.wrapping_add(1u32);
										(v186, v187, v188) = (v213, v217, v212);
										continue 'l28;
									} else {
										v191 = v212;
										break 'b36;
									}
								} else {
									v191 = v188;
									break 'b36;
								}
							} else {
								v191 = v188;
								break 'b36;
							}
						}
						v192 = lda_u64(a1, v113);
						v193 = i9e3177730ae5fc3d(cx, fp.wrapping_add(12288), v113, v192, 0u32, 0u32, v191);
						v194 = v193;
						(v220, v221, v222, v223) = (v113, 0u32, v112, v111);
						'l42: loop {
							'b50: {
								v224 = any(&v220);
								if v224 {
									v231 = v194;
									v234 = clt_r(splat(v221 as u32), (lo::<2, 4>(v231)));
									v235 = and_r(v220, v234);
									v236 = any(&v235);
									if v236 {
										v239 = lda_u64(a1, v235);
										v243 = i2ebc8dd64660c3f8(cx, fp.wrapping_add(12288), v235, v239, 0u32, splat(0u32 as u32), add_r((lo::<2, 4>(shr64(v231, (32u64 as u32) % 64))), splat(v221 as u32)));
										v244 = ia4b70b9f679199bc(cx, fp.wrapping_add(12288), v235, a0, a1, v243, a2);
										v245 = v244;
										v246 = and_r(v235, v245);
										v247 = bsl_r(v246, v243, v222);
										v248 = orr_r(v223, v246);
										v249 = bic_r(v235, v248);
										v250 = any(&v249);
										if v250 {
											v253 = v221.wrapping_add(1u32);
											(v220, v221, v222, v223) = (v249, v253, v247, v248);
											continue 'l42;
										} else {
											(v226, v227) = (v248, v247);
											break 'b50;
										}
									} else {
										(v226, v227) = (v223, v222);
										break 'b50;
									}
								} else {
									(v226, v227) = (v223, v222);
									break 'b50;
								}
							}
							v228 = bic_r(v113, v226);
							v229 = bsl_r(v228, splat(4294967295u32 as u32), v227);
							v39 = v229;
							break 'b5;
						}
					}
				} else {
					v39 = v112;
					break 'b5;
				}
			} else {
				v39 = v45;
				break 'b5;
			}
		} else {
			v39 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v39;
}

/// `layer_kills`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i8fd6bfdff1ef12e6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: u32) -> bool {
	let mut v3: R<2>;
	let mut v17: u64;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v38: bool;
	let mut v27: u32;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v35: u32;
	let mut v40: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v43: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v71: u64;
	let mut v74: bool;
	let mut v54: u64;
	let mut v59: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: bool;
	'b3: {
		v3 = k;
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v19 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v22 = ie6a79517699ab975(cx, fp.wrapping_add(5120), v3, a0, a1);
		if ((v22 == 4294967295u32)) {
			v38 = false;
			break 'b3;
		} else {
			'b7: {
				v27 = (((v17.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v28 = idcd86c68e451f1d9(cx, fp.wrapping_add(6656), v3, v19, 0u32, v22, 5u32, 0u64);
				v31 = v27.wrapping_add(((((v28 as i64)) as u32)));
				v32 = idcd86c68e451f1d9(cx, fp.wrapping_add(6656), v3, v19, 0u32, v22, 3u32, 0u64);
				v35 = v31.wrapping_add(((((v32 as i64)) as u32)));
				if ((v31 < v35)) {
					(v40, v41) = (v31, v35);
					'l6: loop {
						'b12: {
							v43 = v40.wrapping_add(v41).checked_div(2u32).unwrap_or(0);
							if ((v21 != 0u64)) {
								{ let b = bits(&v3); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v21 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
								break 'b12;
							} else {
								break 'b12;
							}
						}
						'b15: {
							v54 = idcd86c68e451f1d9(cx, fp.wrapping_add(6656), v3, v17, 0u32, v43, 1u32, 0u64);
							if ((((((v54 as i64)) as u32)) < a2)) {
								v59 = v43.wrapping_add(1u32);
								(v62, v63) = (v59, v41);
								break 'b15;
							} else {
								(v62, v63) = (v40, v43);
								break 'b15;
							}
						}
						v64 = any(&v3);
						if v64 {
							if ((v62 < v63)) {
								(v40, v41) = (v62, v63);
								continue 'l6;
							} else {
								v46 = v62;
								break 'b7;
							}
						} else {
							v46 = v62;
							break 'b7;
						}
					}
				} else {
					v46 = v31;
					break 'b7;
				}
			}
			v47 = (v46 < v35);
			if v47 {
				v71 = idcd86c68e451f1d9(cx, fp.wrapping_add(6656), v3, v17, 0u32, v46, 1u32, 0u64);
				v74 = (((((v71 as i64)) as u32)) == a2);
				v38 = v74;
				break 'b3;
			} else {
				v38 = v47;
				break 'b3;
			}
		}
	}
	return v38;
}

/// `runs_net`, called.
#[inline]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90149b01491193a1(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v7: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	v1 = k;
	v6 = (((a0.wrapping_add(608u64) as u64)) as *const u64).read_unaligned();
	v7 = mul_r(splat(4u32 as u32), a1);
	v12 = ldg_u32_o((0u64.wrapping_add((v6 as u64)).wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v7), 1);
	v13 = ife7cbc0e779cd77a(cx, fp.wrapping_add(1024), v1, a0, v12);
	return v13;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i903a88d204c4038d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = add_r(add_r(splat(v21 as u32), mul_r(a2, splat(120u32 as u32))), splat(40u32 as u32));
	v27 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v24), 1);
	v29 = v27;
	v31 = and_r(v24, splat(((18446744073709551612u64 as u32)) as u32));
	v33 = add_r(v31, mul_r(v29, splat(4u32 as u32)));
	v35 = add_r(v33, mul_r(a3, splat(4u32 as u32)));
	v38 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v35), 1);
	return v38;
}

/// `state_first`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90bc7a833b59f0cc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<4>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v16: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v24: R<2>;
	v0 = k;
	v6 = fla((fp as u64).wrapping_add(6400), 368);
	v7 = (fp as u64).wrapping_add(37120);
	v8 = (fp as u64).wrapping_add(90624);
	i2c2076e3ed4e1b37(cx, fp.wrapping_add(72704), v0, a0, a1, v7.wrapping_sub(v8));
	v11 = fla((fp as u64).wrapping_add(37424), 368);
	stj_u32(v0, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37424)).wrapping_add(j as u64 * 368)) as *mut u8);
	v13 = fla((fp as u64).wrapping_add(37400), 368);
	stj_u64(v0, splat64(((a2 as u64)) as u64), |j| (((fp as u64).wrapping_add(37400)).wrapping_add(j as u64 * 368)) as *mut u8);
	v16 = fla((fp as u64).wrapping_add(37384), 368);
	stj_u64(v0, a3, |j| (((fp as u64).wrapping_add(37384)).wrapping_add(j as u64 * 368)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(37120), 368);
	v19 = fla((fp as u64).wrapping_add(60928), 4);
	v21 = fla((fp as u64).wrapping_add(18176), 4);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(37120), &v0, 368);
	v24 = i00c399487507e71c(cx, fp.wrapping_add(30720), v0, v6);
	return v24;
}

/// `merge_encsum_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i90cef786fdfaa2ab(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = ia7bca718bfbe23d3(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `wv_live`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91549de3ff54ec96(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v49: R<4>;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v107: R<4>;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<4>;
	let mut v152: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	'b5: {
		v2 = k;
		v21 = cle_r(a1, splat(1u32 as u32));
		v22 = and_r(v2, v21);
		v23 = bic_r(v2, v22);
		v24 = any(&v23);
		if v24 {
			'b8: {
				v27 = ceq_r(a1, splat(2u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					'b9: {
						v34 = i426f93f960738a2a(cx, fp.wrapping_add(3584), v28, a0, a2);
						v38 = cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(0u32 as u32));
						v39 = v38;
						v40 = and_r(v28, v39);
						v41 = any(&v40);
						if v41 {
							v49 = add64(a0, splat64(8u64 as u64));
							v50 = lda_u64(v49, v40);
							v51 = add64(a0, splat64(40u64 as u64));
							v52 = lda_u64(v49, v40);
							v53 = i9dd99e9cde5d3c23(cx, fp.wrapping_add(4096), v40, v50, v51, v52, a2);
							v55 = ceq_r(v53, splat(4294967295u32 as u32));
							v56 = bic_r(v40, v55);
							v59 = bsl_r(v40, cne_r(bsl_r(v56, v53, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v38);
							v62 = v59;
							break 'b9;
						} else {
							v62 = v38;
							break 'b9;
						}
					}
					v63 = bsl_r(v28, v62, splat(if true { u32::MAX } else { 0 }));
					v64 = orr_r(v22, v28);
					(v44, v45) = (v64, v63);
					break 'b8;
				} else {
					(v44, v45) = (v22, splat(if true { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v46 = bic_r(v23, v44);
			v47 = any(&v46);
			if v47 {
				'b16: {
					v67 = ceq_r(a1, splat(3u32 as u32));
					v68 = and_r(v46, v67);
					v69 = any(&v68);
					if v69 {
						'b17: {
							v72 = i6cc778e81e460250(cx, fp.wrapping_add(2560), v68, a0, a2);
							v73 = v72;
							v74 = and_r(v68, v73);
							v75 = any(&v74);
							if v75 {
								v83 = add64(a0, splat64(8u64 as u64));
								v84 = lda_u64(v83, v74);
								v85 = add64(a0, splat64(40u64 as u64));
								v86 = lda_u64(v83, v74);
								v87 = i9dd99e9cde5d3c23(cx, fp.wrapping_add(4096), v74, v84, v85, v86, a2);
								v89 = ceq_r(v87, splat(4294967295u32 as u32));
								v90 = bic_r(v74, v89);
								v93 = bsl_r(v74, cne_r(bsl_r(v90, v87, splat(4294967295u32 as u32)), splat(4294967295u32 as u32)), v72);
								v96 = v93;
								break 'b17;
							} else {
								v96 = v72;
								break 'b17;
							}
						}
						v97 = bsl_r(v68, v96, v45);
						v98 = orr_r(v44, v68);
						(v78, v79) = (v98, v97);
						break 'b16;
					} else {
						(v78, v79) = (v44, v45);
						break 'b16;
					}
				}
				v80 = bic_r(v46, v78);
				v81 = any(&v80);
				if v81 {
					'b22: {
						v101 = ceq_r(a1, splat(4u32 as u32));
						v102 = and_r(v80, v101);
						v103 = any(&v102);
						if v103 {
							v107 = lda_u64(add64(a0, splat64(16u64 as u64)), v102);
							v112 = lda_u32_o(add64(v107, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v102);
							v114 = bsl_r(v102, cne_r(v112, splat(0u32 as u32)), v79);
							v115 = orr_r(v78, v102);
							(v118, v119) = (v115, v114);
							break 'b22;
						} else {
							(v118, v119) = (v78, v79);
							break 'b22;
						}
					}
					v120 = bic_r(v80, v118);
					v121 = any(&v120);
					if v121 {
						'b29: {
							v124 = ceq_r(a1, splat(5u32 as u32));
							v125 = and_r(v120, v124);
							v126 = any(&v125);
							if v126 {
								'b30: {
									v129 = fla((fp as u64).wrapping_add(768), 4);
									v152 = (fp as u64).wrapping_add(768);
									{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v125, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v125, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(768)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
									v131 = id1f212af54630c3d(cx, fp.wrapping_add(2560), v125, a0, a2, v152);
									v132 = v131;
									v133 = bic_r(v125, v132);
									v134 = any(&v133);
									if v134 {
										v143 = fla((fp as u64).wrapping_add(1024), 24);
										v144 = i53c2e68c881686dc(cx, fp.wrapping_add(2560), v133, a0, a2, v143);
										v145 = bsl_r(v133, v144, v131);
										v148 = v145;
										break 'b30;
									} else {
										v148 = v131;
										break 'b30;
									}
								}
								v149 = bsl_r(v125, v148, v119);
								v150 = orr_r(v118, v125);
								(v137, v138) = (v150, v149);
								break 'b29;
							} else {
								(v137, v138) = (v118, v119);
								break 'b29;
							}
						}
						v139 = bic_r(v120, v137);
						v141 = bsl_r(v139, ceq_r(a2, splat(0u32 as u32)), v138);
						v32 = v141;
						break 'b5;
					} else {
						v32 = v119;
						break 'b5;
					}
				} else {
					v32 = v79;
					break 'b5;
				}
			} else {
				v32 = v45;
				break 'b5;
			}
		} else {
			v32 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v32;
}

/// `seq_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i918263256ef7700b(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i64 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v13: u32;
	let mut v14: i64;
	let mut v15: bool;
	let mut v17: bool;
	let mut v20: i64;
	let mut v24: bool;
	let mut v27: i64;
	let mut v30: i64;
	let mut v31: i64;
	'b5: {
		v1 = k;
		v9 = (((a1 as u64)) as *const u32).read_unaligned();
		v11 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v14 = ibe98c2cdaeef309d(cx, fp.wrapping_add(13824), v1, a0, a1, a2);
		v15 = (v9 == 0u32);
		if v15 {
			'b6: {
				v17 = (v11 >= 3u32);
				if v17 {
					v24 = v15;
					break 'b6;
				} else {
					v24 = v17;
					break 'b6;
				}
			}
			'b9: {
				if v24 {
					v27 = id76b3ce87f9eeb29(cx, fp.wrapping_add(27648), v1, a0, v13.wrapping_add(a2), 0u32);
					v30 = v27;
					break 'b9;
				} else {
					v30 = (0i64 as i64);
					break 'b9;
				}
			}
			v31 = i4cd228033115ee3e(cx, fp.wrapping_add(13824), v1, v11, v14, v30);
			v20 = v31;
			break 'b5;
		} else {
			v20 = v14;
			break 'b5;
		}
	}
	return v20;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i919c6eb12be9d486(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = i3ebc425619562a90(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `consolidate_count_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i91b57d405722c437(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v7: R<2>;
	let mut v45: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v69: u64;
	let mut v71: u64;
	let mut v84: u32;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v99: u32;
	let mut v100: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: R<2>;
	let mut v125: R<2>;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v127: R<2>;
	let mut v132: u64;
	let mut v133: u32;
	let mut v138: R<2>;
	let mut v143: u64;
	let mut v146: u64;
	let mut v147: u64;
	let mut v149: u64;
	let mut v150: u64;
	let mut v154: u32;
	let mut v155: R<2>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: u64;
	let mut v165: u32;
	let mut v166: R<2>;
	let mut v167: u32;
	let mut v168: u64;
	let mut v169: u32;
	let mut v172: u32;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: u32;
	let mut v179: u32;
	v7 = k;
	v45 = 0u32;
	v46 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v7, v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v7, v61);
	v63 = bic_r(v7, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if ((v46 == 0u32)) {
				v69 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v53 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
				v71 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v63, v69);
				if ((v71 != 0u64)) {
					(((v71.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v71.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v64 {
				if ((0u32 < v48)) {
					(v84, v85, v86) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l13: loop {
						'b18: {
							v92 = ((v84.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v93 = a4.wrapping_add(v92);
							v94 = a5.wrapping_add(v92);
							v99 = (((v93.wrapping_add((((32u32.wrapping_add(v46) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v100 = (v99 != 0u32);
							if v100 {
								'b19: {
									v110 = (((v94.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v111 = (v110 != 0u32);
									if v111 {
										v125 = splat(if v111 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v121 = (((v94.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v123 = bsl_r(v63, splat(if ((v121 != 0u32)) { u32::MAX } else { 0 }), splat(if v111 { u32::MAX } else { 0 }));
										v125 = v123;
										break 'b19;
									}
								}
								v127 = bsl_r(v63, ceq_r(v125, R([vdupq_n_u32(0); 2])), splat(if v100 { u32::MAX } else { 0 }));
								v114 = v127;
								break 'b18;
							} else {
								v114 = splat(if v100 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v115 = v114;
							v116 = and_r(v63, v115);
							v117 = any(&v116);
							if v117 {
								v132 = v93.wrapping_add((((160u32.wrapping_add(v46) as u64)).wrapping_mul(4u64)));
								v133 = (((v132 as u64)) as *const u32).read_unaligned();
								(((v132 as u64)) as *mut u32).write_unaligned(v133.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v138 = bic_r(v63, v115);
							if v117 {
								v143 = a1.wrapping_add((((v84.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
								v146 = a2.wrapping_add(((v84.wrapping_mul(v52) as u64)));
								v147 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v53 as u64) as *const u8, (v147 as u64) as *mut u8, 176);
								v149 = (fp as u64).wrapping_add(34816);
								v150 = (fp as u64).wrapping_add(66560);
								i8700638f15d95730(cx, fp.wrapping_add(46592), v116, v147, v143, v146, true, v149.wrapping_sub(v150));
								v154 = (((v149.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
								v155 = bsl_r(v116, splat(v154 as u32), v85);
								v156 = v143.wrapping_add(4u64);
								v157 = (((v156 as u64)) as *const u32).read_unaligned();
								v158 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v116, v147, v157);
								v159 = v154;
								v160 = (fp as u64).wrapping_add(43776);
								v161 = (fp as u64).wrapping_add(49664);
								i8b1c1eabb9d53f55(cx, fp.wrapping_add(46592), v116, v158, v159, v160.wrapping_sub(v161));
								v165 = (((v160.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v166 = bsl_r(v116, splat(v165 as u32), v86);
								v167 = (((v156 as u64)) as *const u32).read_unaligned();
								v168 = if4d177b29973b08b(cx, fp.wrapping_add(46592), v116, v147, v167);
								v169 = v165;
								(v172, v173, v174) = (v169, v155, v166);
								break 'b25;
							} else {
								(v172, v173, v174) = (v45, v85, v86);
								break 'b25;
							}
						}
						v176 = (words2(bsl_r(v138, splat(0u32 as u32), splat(v172 as u32)))[first(&v63) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v63, v93, v176);
						if v64 {
							v179 = v84.wrapping_add(1u32);
							if v64 {
								if ((v179 < v48)) {
									(v84, v85, v86) = (v179, v173, v174);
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v63);
		return ;
	} else {
		return ;
	}
}

/// `delta_first`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i925585ac77126ba2(cx: &Cx, fp: *mut u8, k: R<2>, a1: u64, a2: u32) -> u32 {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v20: u64;
	let mut v25: u64;
	let mut v29: u32;
	v4 = k;
	v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v13 = (((a1 as u64)) as *const u32).read_unaligned();
	v20 = a0.wrapping_add((((v12.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64)));
	v25 = v20.wrapping_add((((v13.wrapping_mul(36u32) as u64)).wrapping_mul(4u64))).wrapping_add(12u64);
	v29 = (((v25.wrapping_add((((a2 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return v29;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i92a77de643c91a0a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v11: R<2>;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v16: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v23: u64;
	let mut v24: u64;
	let mut v28: R<4>;
	'b5: {
		v0 = k;
		v5 = (l64(a0)[first(&v0) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v0, v7);
		v9 = any(&v8);
		if v9 {
			'b6: {
				v11 = i1896d81dab67b68e(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
				v12 = fla((fp as u64).wrapping_add(6400), 80);
				if v9 {
					v18 = (fp as u64).wrapping_add(6400);
					v19 = (fp as u64).wrapping_add(18432);
					ibf84db66cec597e9(cx, fp.wrapping_add(9728), v0, a0, v11, v18.wrapping_sub(v19));
					break 'b6;
				} else {
					v23 = (fp as u64).wrapping_add(6400);
					v24 = (fp as u64).wrapping_add(18432);
					i65c45821d81e97ad(cx, fp.wrapping_add(9728), v0, v5, v11, v23.wrapping_sub(v24));
					break 'b6;
				}
			}
			v28 = i74bd6b5b7d04d110(cx, fp.wrapping_add(9728), v0, v12, a2, a3);
			v16 = v28;
			break 'b5;
		} else {
			v14 = i874e253c314a16cf(cx, fp.wrapping_add(0), v0, v5, a1, a2, a3);
			v16 = v14;
			break 'b5;
		}
	}
	return v16;
}

/// `consolidate_encwords_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i92f66d8d579daec5(cx: Cx) {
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
	i3161498c59c57908(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `delta_net_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i92fcc1fabde5d854(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> i32 {
	let mut v4: R<2>;
	let mut v10: R<2>;
	let mut v16: i32;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: bool;
	let mut v22: u64;
	let mut v23: u32;
	let mut v29: u64;
	let mut v24: i64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v50: u32;
	let mut v51: R<2>;
	let mut v52: i32;
	let mut v42: u32;
	let mut v56: u32;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: i32;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v80: bool;
	let mut v103: u32;
	let mut v67: u32;
	let mut v75: bool;
	let mut v69: i64;
	let mut v70: i64;
	let mut v71: bool;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v76: R<2>;
	let mut v84: u32;
	let mut v97: i32;
	let mut v98: i32;
	let mut v99: R<2>;
	let mut v87: bool;
	let mut v90: bool;
	let mut v93: bool;
	'b4: {
		v4 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v16 = 0i32;
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (0u32 < v18);
		if v20 {
			(v22, v23) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v24 = i8c350adb5bcbacc3(cx, fp.wrapping_add(7680), v4, a1, a2, v23);
				v26 = id83468113ef9772d(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v22, ((v24 as u64)));
				v27 = any(&v4);
				if v27 {
					v42 = v23.wrapping_add(1u32);
					if v27 {
						if ((v42 < v18)) {
							(v22, v23) = (v26, v42);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v30 = id83468113ef9772d(cx, fp.wrapping_add(7680), v4, 0u64, 0u32, v29, 24301u64);
	v32 = (((v19.wrapping_add(616u64) as u64)) as *const u64).read_unaligned();
	v34 = v19.wrapping_add(((v32 as u64)));
	v36 = (((v19.wrapping_add(632u64) as u64)) as *const u32).read_unaligned();
	v38 = (((v30 as u32)) & v36);
	(v50, v51, v52) = (v38, v10, v16);
	'l7: loop {
		'b14: {
			v56 = (if true { AtomicU32::from_ptr((v34.wrapping_add((((v50 as u64)).wrapping_mul(4u64))) as u64) as *mut u32).load(Relaxed) } else { 0 }) as u32;
			if ((v56 == 0u32)) {
				v59 = orr_r(v51, v4);
				(v62, v63) = (v59, (0i64 as i32));
				break 'b14;
			} else {
				'b19: {
					if v20 {
						v80 = true;
						break 'b19;
					} else {
						v80 = v20;
						break 'b19;
					}
				}
				'b25: {
					if v80 {
						v67 = 0u32;
						'l24: loop {
							v69 = i2b0e86c58884f0fd(cx, fp.wrapping_add(7680), v4, v19, v56.wrapping_sub(1u32), v67);
							v70 = i8c350adb5bcbacc3(cx, fp.wrapping_add(7680), v4, a1, a2, v67);
							v71 = (v69 == v70);
							v72 = bic_r(v4, v51);
							v73 = any(&v72);
							if v73 {
								v84 = v67.wrapping_add(1u32);
								if v73 {
									'b34: {
										v87 = (v84 < v18);
										if v87 {
											v90 = if any(&v72) { v71 } else { v87 };
											v93 = v90;
											break 'b34;
										} else {
											v93 = v87;
											break 'b34;
										}
									}
									if v93 {
										v67 = v84;
										continue 'l24;
									} else {
										v75 = v71;
										break 'b25;
									}
								} else {
									v75 = v71;
									break 'b25;
								}
							} else {
								v75 = v71;
								break 'b25;
							}
						}
					} else {
						v75 = true;
						break 'b25;
					}
				}
				v76 = bic_r(v4, v51);
				if v75 {
					v97 = i8b7827c7e8b13de2(cx, fp.wrapping_add(7680), v76, v19, v50);
					v98 = if any(&v76) { v97 } else { v52 };
					v99 = orr_r(v51, v76);
					(v62, v63) = (v99, v98);
					break 'b14;
				} else {
					(v62, v63) = (v51, v52);
					break 'b14;
				}
			}
		}
		v64 = bic_r(v4, v62);
		v65 = any(&v64);
		if v65 {
			v103 = (v50.wrapping_add(1u32) & v36);
			if v65 {
				(v50, v51, v52) = (v103, v62, v63);
				continue 'l7;
			} else {
				return v63;
			}
		} else {
			return v63;
		}
	}
}

/// `wv_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i933ab1dc8549cd14(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: u32, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v63: R<2>;
	let mut v54: u32;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v76: u32;
	let mut v77: R<2>;
	let mut v65: bool;
	let mut v67: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v63 = splat(0u32 as u32);
						break 'b9;
					} else {
						v54 = (((v17 as u64)) as *const u32).read_unaligned();
						v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v54 as u32), a1), splat(v27 as u32))));
						v61 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v58), 1);
						v63 = v61;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v63, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v65 = any(&v2);
				if v65 {
					v67 = v27.wrapping_add(1u32);
					if v65 {
						if ((v67 < v18)) {
							v27 = v67;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	if ((a5 != 4294967295u32)) {
		v76 = 4u32.wrapping_mul(4u32.wrapping_add(a5));
		v77 = add_r(v24, splat(v76 as u32));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v77, 1, v2, a6);
		return ;
	} else {
		return ;
	}
}

/// `rr_text`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9371426311f70672(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v1: R<2>;
	let mut v7: u64;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v26: u64;
	v1 = k;
	v7 = (fp as u64).wrapping_add(512);
	core::ptr::write_bytes((v7 as u64) as *mut u8, 0, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	(((v7 as u64)) as *mut u64).write_unaligned(v9);
	v11 = (fp as u64).wrapping_add(520);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = ie48b98bbfbf35320(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	(((v11 as u64)) as *mut u32).write_unaligned(v16);
	v18 = (fp as u64).wrapping_add(524);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i29faf918e5e7d079(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	(((v18 as u64)) as *mut u32).write_unaligned(v21);
	v23 = (fp as u64).wrapping_add(528);
	(((v23 as u64)) as *mut u8).write_unaligned((false as u8));
	v25 = (fp as u64).wrapping_add(1536);
	v26 = a2.wrapping_add(v25);
	core::ptr::copy((v7 as u64) as *const u8, (v26 as u64) as *mut u8, 24);
	return ;
}

/// `sk_varint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93df8d3381dffd59(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> u64 {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v11: u64;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v16: u64;
	let mut v17: u8;
	let mut v18: u32;
	let mut v20: u64;
	let mut v23: u64;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	let mut v46: u64;
	let mut v49: u64;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v11 = 0u64;
	(v13, v14, v15, v16) = (0u32, 0u64, v5, v11);
	'l1: loop {
		'b4: {
			v17 = i522242e52e37414d(cx, fp.wrapping_add(1536), v2, a0);
			v18 = (v17 as u32);
			v20 = (((v18 & 127u32)) as u64);
			v23 = (v14 | v20.wrapping_shl(((v13 as u64)) as u32));
			if ((((v18 & 128u32)) == 0u32)) {
				v28 = orr_r(v15, v2);
				(v31, v32) = (v28, v23);
				break 'b4;
			} else {
				(v31, v32) = (v15, v16);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v2, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v13.wrapping_add(7u32);
				if v34 {
					if ((v36 < 64u32)) {
						(v13, v14, v15, v16) = (v36, v23, v31, v32);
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
		'b14: {
			if v34 {
				(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
				v46 = if any(&v33) { 0u64 } else { v32 };
				v49 = v46;
				break 'b14;
			} else {
				v49 = v32;
				break 'b14;
			}
		}
		return v49;
	}
}

/// `layer_serves`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i93eae3c0eb9d9b26(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v32: R<2>;
	let mut v37: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v39: R<2>;
	let mut v55: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v71: u32;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: R<4>;
	let mut v95: R<4>;
	let mut v97: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v118: R<2>;
	let mut v119: u32;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: u32;
	let mut v157: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v158: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v160: R<2>;
	let mut v176: R<4>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v183: u64;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v193: u32;
	let mut v196: u32;
	'b4: {
		v7 = k;
		v22 = ceq_r(a2, splat(0u32 as u32));
		v23 = and_r(v7, v22);
		v24 = bic_r(v7, v23);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u32(add64(a0, splat64(56u64 as u64)), v24);
			v29 = cle_r(a2, v28);
			(v34, v35, v36) = (v24, 0u32, v29);
			'l3: loop {
				'b9: {
					v37 = any(&v34);
					if v37 {
						v49 = and_r(clt_r(splat(v35 as u32), a2), v36);
						v50 = and_r(v34, v49);
						v51 = any(&v50);
						if v51 {
							v55 = lda_u64(add64(a0, splat64(24u64 as u64)), v50);
							v58 = lda_u8(add64(v55, splat64(((v35 as u64)) as u64)), v50);
							v59 = v58;
							v61 = (4u32.wrapping_mul(v35) as u64);
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<2, 4>(shr64(a1, (v61 as u32) % 64))), splat(15u32 as u32))), v36);
							v67 = bic_r(v50, v23);
							v68 = any(&v67);
							if v68 {
								v71 = v35.wrapping_add(1u32);
								(v34, v35, v36) = (v67, v71, v66);
								continue 'l3;
							} else {
								v39 = v66;
								break 'b9;
							}
						} else {
							v39 = v36;
							break 'b9;
						}
					} else {
						v39 = v36;
						break 'b9;
					}
				}
				v40 = v39;
				v41 = and_r(v24, v40);
				v42 = bsl_r(v41, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v43 = orr_r(v23, v41);
				v44 = bic_r(v24, v43);
				v45 = any(&v44);
				if v45 {
					'b16: {
						v74 = ceq_r(a2, splat(1u32 as u32));
						v75 = v74;
						v76 = and_r(v44, v75);
						v77 = add64(a0, splat64(32u64 as u64));
						v78 = lda_u64(v77, v76);
						v80 = and_r(v74, ne64(v78, splat64(0u64 as u64)));
						v81 = v80;
						v82 = and_r(v44, v81);
						v84 = lda_u32(add64(a0, splat64(40u64 as u64)), v82);
						v86 = and_r(v80, cne_r(v84, splat(2u32 as u32)));
						v87 = v86;
						v88 = and_r(v44, v87);
						v89 = any(&v88);
						if v89 {
							v92 = lda_u64(v77, v88);
							v95 = i2859f4fe16c9440d(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<2, 4>(a1)), splat(15u32 as u32)));
							v97 = bsl_r(v88, ne64(v95, splat64(0u64 as u64)), v86);
							v100 = v97;
							break 'b16;
						} else {
							v100 = v86;
							break 'b16;
						}
					}
					v101 = v100;
					v102 = and_r(v44, v101);
					v103 = bsl_r(v102, splat(if true { u32::MAX } else { 0 }), v42);
					v104 = orr_r(v43, v102);
					v105 = bic_r(v44, v104);
					v106 = any(&v105);
					if v106 {
						v109 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v105), R([vdupq_n_u32(0); 2]));
						v110 = v109;
						v111 = bic_r(v105, v110);
						v112 = lda_u64(a0, v111);
						v114 = lda_u32_o(add64(v112, splat64(36u64 as u64)), v111);
						v115 = bsl_r(v111, v114, splat(0u32 as u32));
						(v118, v119, v120, v121) = (v105, 0u32, v104, v103);
						'l19: loop {
							'b24: {
								v122 = any(&v118);
								if v122 {
									v130 = clt_r(splat(v119 as u32), v115);
									v131 = and_r(v118, v130);
									v132 = any(&v131);
									if v132 {
										v135 = ic20a5ce629f1123d(cx, fp.wrapping_add(5632), v131, a0, v119);
										v137 = lda_u32(add64(v135, splat64(0u64 as u64)), v131);
										v139 = lda_u32(add64(v135, splat64(4u64 as u64)), v131);
										v140 = ceq_r(v139, splat(2u32 as u32));
										v143 = orr_r(v140, ceq_r(v139, splat(3u32 as u32)));
										v144 = bic_r(v131, v143);
										v146 = and_r(cge_r(v137, a2), splat(1));
										v147 = ceq_r(v139, splat(0u32 as u32));
										v152 = cne_r(bsl_r(v144, and_r(and_r(v147, ceq_r(v137, a2)), splat(1)), v146), R([vdupq_n_u32(0); 2]));
										(v155, v156, v157) = (v131, 0u32, v152);
										'l25: loop {
											'b30: {
												v158 = any(&v155);
												if v158 {
													v171 = and_r(clt_r(splat(v156 as u32), a2), v157);
													v172 = and_r(v155, v171);
													v173 = any(&v172);
													if v173 {
														v176 = add64(v135, splat64(8u64 as u64));
														v180 = lda_u16(add64(v176, splat64(((2u32.wrapping_mul(v156) as u64)) as u64)), v172);
														v181 = v180;
														v183 = (4u32.wrapping_mul(v156) as u64);
														v188 = bsl_r(v172, ceq_r(v181, and_r((lo::<2, 4>(shr64(a1, (v183 as u32) % 64))), splat(15u32 as u32))), v157);
														v189 = bic_r(v172, v120);
														v190 = any(&v189);
														if v190 {
															v193 = v156.wrapping_add(1u32);
															(v155, v156, v157) = (v189, v193, v188);
															continue 'l25;
														} else {
															v160 = v188;
															break 'b30;
														}
													} else {
														v160 = v157;
														break 'b30;
													}
												} else {
													v160 = v157;
													break 'b30;
												}
											}
											v161 = bic_r(v131, v120);
											v162 = v160;
											v163 = and_r(v161, v162);
											v164 = bsl_r(v163, splat(if true { u32::MAX } else { 0 }), v121);
											v165 = orr_r(v120, v163);
											v166 = bic_r(v131, v165);
											v167 = any(&v166);
											if v167 {
												v196 = v119.wrapping_add(1u32);
												(v118, v119, v120, v121) = (v166, v196, v165, v164);
												continue 'l19;
											} else {
												(v124, v125) = (v165, v164);
												break 'b24;
											}
										}
									} else {
										(v124, v125) = (v120, v121);
										break 'b24;
									}
								} else {
									(v124, v125) = (v120, v121);
									break 'b24;
								}
							}
							v126 = bic_r(v105, v124);
							v127 = bsl_r(v126, splat(if false { u32::MAX } else { 0 }), v125);
							v32 = v127;
							break 'b4;
						}
					} else {
						v32 = v103;
						break 'b4;
					}
				} else {
					v32 = v42;
					break 'b4;
				}
			}
		} else {
			v32 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v32;
}

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i9423bd8e0afb4354(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: u64, a5: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: u64;
	let mut v67: u32;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v293: u64;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v301: u64;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v143: R<2>;
	let mut v344: bool;
	let mut v400: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: bool;
	let mut v154: R<4>;
	let mut v155: u64;
	let mut v156: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v412: bool;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: bool;
	let mut v164: u32;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v174: R<2>;
	let mut v177: R<2>;
	let mut v359: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v178: R<4>;
	let mut v179: R<4>;
	let mut v180: u64;
	let mut v181: u64;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v364: R<2>;
	let mut v415: R<2>;
	let mut v193: bool;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v376: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v437: R<4>;
	let mut v438: u64;
	let mut v439: u64;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v447: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v448: R<2>;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v397: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: R<2>;
	let mut v473: bool;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v478: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v482: R<4>;
	let mut v483: R<4>;
	let mut v484: u64;
	let mut v485: u64;
	let mut v489: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v495: R<2>;
	let mut v496: R<2>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v497: bool;
	let mut v548: u64;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v507: R<2>;
	let mut v508: R<2>;
	let mut v509: bool;
	let mut v499: R<2>;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v555: R<2>;
	let mut v556: bool;
	let mut v559: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v275: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: bool;
	let mut v502: R<2>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v562: R<4>;
	let mut v563: u64;
	let mut v564: u64;
	let mut v568: R<2>;
	let mut v569: R<2>;
	let mut v560: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v574: R<2>;
	let mut v575: R<2>;
	let mut v576: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v519: R<2>;
	let mut v521: R<2>;
	let mut v524: R<2>;
	let mut v577: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v529: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: bool;
	let mut v579: R<2>;
	let mut v580: R<2>;
	let mut v581: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v531: R<2>;
	let mut v532: R<2>;
	let mut v535: R<2>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v582: R<2>;
	let mut v583: bool;
	let mut v541: R<2>;
	let mut v542: R<2>;
	let mut v538: R<2>;
	let mut v539: bool;
	let mut v595: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: R<2>;
	let mut v648: R<2>;
	let mut v649: R<2>;
	let mut v650: bool;
	let mut v545: R<2>;
	let mut v598: R<2>;
	let mut v599: R<2>;
	let mut v600: R<2>;
	let mut v601: R<2>;
	let mut v602: bool;
	let mut v655: R<2>;
	let mut v656: R<2>;
	let mut v604: R<2>;
	let mut v606: R<2>;
	let mut v609: R<2>;
	let mut v657: bool;
	let mut v610: R<2>;
	let mut v611: R<2>;
	let mut v612: bool;
	let mut v664: R<2>;
	let mut v667: R<2>;
	let mut v668: R<2>;
	let mut v669: bool;
	let mut v614: R<2>;
	let mut v616: R<2>;
	let mut v619: R<2>;
	let mut v672: R<4>;
	let mut v673: u64;
	let mut v674: u64;
	let mut v678: R<2>;
	let mut v679: R<2>;
	let mut v680: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v662: bool;
	let mut v620: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: R<2>;
	let mut v624: bool;
	let mut v683: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v694: R<2>;
	let mut v695: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v686: R<2>;
	let mut v687: R<2>;
	let mut v688: R<2>;
	let mut v626: R<2>;
	let mut v627: R<2>;
	let mut v630: R<2>;
	let mut v631: R<2>;
	let mut v632: R<2>;
	let mut v698: bool;
	let mut v689: R<2>;
	let mut v690: bool;
	let mut v636: R<2>;
	let mut v637: R<2>;
	let mut v633: R<2>;
	let mut v634: bool;
	let mut v705: R<2>;
	let mut v706: R<2>;
	let mut v707: bool;
	let mut v808: R<2>;
	let mut v809: u32;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v640: R<2>;
	let mut v710: R<4>;
	let mut v711: R<4>;
	let mut v712: u64;
	let mut v713: u64;
	let mut v718: R<2>;
	let mut v719: R<2>;
	let mut v720: R<2>;
	let mut v723: R<2>;
	let mut v724: u32;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v700: R<2>;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v813: bool;
	let mut v728: bool;
	let mut v822: R<2>;
	let mut v823: R<2>;
	let mut v824: bool;
	let mut v815: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v737: R<2>;
	let mut v738: R<2>;
	let mut v739: bool;
	let mut v730: R<2>;
	let mut v731: R<2>;
	let mut v732: R<2>;
	let mut v818: R<2>;
	let mut v819: R<2>;
	let mut v733: R<2>;
	let mut v734: R<2>;
	let mut v831: R<2>;
	let mut v746: R<2>;
	let mut v834: R<2>;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v837: R<2>;
	let mut v838: bool;
	let mut v749: R<2>;
	let mut v750: R<2>;
	let mut v752: R<2>;
	let mut v753: R<2>;
	let mut v754: R<2>;
	let mut v755: bool;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v844: R<2>;
	let mut v757: R<2>;
	let mut v759: R<2>;
	let mut v762: R<2>;
	let mut v845: R<2>;
	let mut v846: R<2>;
	let mut v847: bool;
	let mut v763: R<2>;
	let mut v764: R<2>;
	let mut v765: bool;
	let mut v849: R<2>;
	let mut v851: R<2>;
	let mut v854: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v772: R<2>;
	let mut v855: R<2>;
	let mut v856: R<2>;
	let mut v857: bool;
	let mut v773: R<2>;
	let mut v774: R<2>;
	let mut v775: bool;
	let mut v859: R<2>;
	let mut v861: R<2>;
	let mut v864: R<2>;
	let mut v777: R<2>;
	let mut v779: R<2>;
	let mut v782: R<2>;
	let mut v865: R<2>;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v868: R<2>;
	let mut v869: bool;
	let mut v783: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v786: R<2>;
	let mut v787: bool;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v875: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v793: R<2>;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v881: R<2>;
	let mut v882: R<2>;
	let mut v878: R<2>;
	let mut v879: bool;
	let mut v799: R<2>;
	let mut v800: R<2>;
	let mut v796: R<2>;
	let mut v797: bool;
	let mut v885: u32;
	let mut v803: u32;
	'b5: {
		v3 = k;
		v15 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v38 = add_r(a2, splat(4u32 as u32));
		v41 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v38), 1);
		v42 = i99181a855574700e(cx, fp.wrapping_add(37376), v3, v33, v41);
		v44 = ceq_r(v42, splat(4294967295u32 as u32));
		v45 = and_r(v3, v44);
		v46 = bic_r(v3, v45);
		v47 = any(&v46);
		if v47 {
			'b8: {
				v49 = add_r(a2, splat(12u32 as u32));
				v51 = add64(splat64(v35 as u64), cat_w(v49, R([vdupq_n_u32(0); 2])));
				v52 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v46, v49), 1);
				v56 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v57 = and_r(v46, v56);
				v58 = any(&v57);
				if v58 {
					'b11: {
						v63 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v57, v49), 1);
						v65 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v63.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v66 = v37.wrapping_add(324u64);
						v67 = (((v66 as u64)) as *const u32).read_unaligned();
						v71 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v67 as u32), a1), splat(2u32 as u32))));
						v74 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v57, v71), 1);
						v76 = i88b888929a365d96(cx, fp.wrapping_add(37376), v57, a0, a1, v42, v65, v74);
						v77 = a0.wrapping_add(200u64);
						v78 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(37376), v57, v33, v77, v42);
						v80 = ceq_r(v76, splat(4294967295u32 as u32));
						v81 = and_r(v57, v80);
						v82 = any(&v81);
						if v82 {
							'b14: {
								v92 = cne_r(v78, splat(4294967295u32 as u32));
								v93 = and_r(v81, v92);
								v94 = bic_r(v81, v92);
								v95 = any(&v93);
								if v95 {
									v103 = i47c49d4869b68068(cx, fp.wrapping_add(37376), v93, a0, a1, a2, v78, a3, a4, a5, 0u32);
									v106 = v103;
									break 'b14;
								} else {
									v106 = splat(v15 as u32);
									break 'b14;
								}
							}
							v108 = bsl_r(v81, bsl_r(v94, splat(0u32 as u32), v106), splat(0u32 as u32));
							v109 = orr_r(v45, v81);
							(v98, v99) = (v109, v108);
							break 'b11;
						} else {
							(v98, v99) = (v45, splat(0u32 as u32));
							break 'b11;
						}
					}
					v100 = bic_r(v57, v98);
					v101 = any(&v100);
					if v101 {
						v111 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v100, v49), 1);
						v114 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v111.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v118 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v42), splat(2u32 as u32))));
						v121 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v100, v118), 1);
						v122 = ceq_r(v121, splat(4294967295u32 as u32));
						v124 = and_r(v114, v122);
						v125 = and_r(v100, v124);
						v126 = bsl_r(v125, splat(0u32 as u32), v99);
						v127 = orr_r(v98, v125);
						v128 = bic_r(v100, v127);
						v129 = any(&v128);
						if v129 {
							'b31: {
								v132 = v114;
								v133 = and_r(v128, v132);
								v134 = bic_r(v128, v132);
								v135 = any(&v133);
								if v135 {
									v138 = v122;
									v139 = bic_r(v133, v138);
									v140 = any(&v139);
									if v140 {
										v154 = fla((fp as u64).wrapping_add(43264), 80);
										v155 = (fp as u64).wrapping_add(43264);
										v156 = (fp as u64).wrapping_add(55296);
										i65c45821d81e97ad(cx, fp.wrapping_add(46592), v139, a0, v121, v155.wrapping_sub(v156));
										v160 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v161 = bsl_r(v139, v160, splat(0u32 as u32));
										v143 = v161;
										break 'b31;
									} else {
										v143 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v143 = splat(v15 as u32);
									break 'b31;
								}
							}
							'b42: {
								v144 = bsl_r(v134, splat(0u32 as u32), v143);
								v145 = ie5c5050b2e1a04c2(cx, fp.wrapping_add(37376), v128, v33, v77, v42);
								v146 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v128, v49), 1);
								v149 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v146.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v150 = v149;
								v151 = and_r(v128, v150);
								v152 = any(&v151);
								if v152 {
									v164 = (((v66 as u64)) as *const u32).read_unaligned();
									v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), a1), splat(2u32 as u32))));
									v171 = ldg_u32_o((0u64.wrapping_add((v37 as u64))) as *const u8, ix_on(v151, v168), 1);
									v174 = bsl_r(v151, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v171.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), v149);
									v177 = v174;
									break 'b42;
								} else {
									v177 = v149;
									break 'b42;
								}
							}
							v178 = fla((fp as u64).wrapping_add(12544), 368);
							v179 = fla((fp as u64).wrapping_add(24320), 368);
							v180 = (fp as u64).wrapping_add(24320);
							v181 = (fp as u64).wrapping_add(72192);
							i5d229adecc430f56(cx, fp.wrapping_add(37376), v128, a0, a1, a2, v42, v76, v180.wrapping_sub(v181));
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v128, 368);
							i2ac4c42211cf9d7d(cx, fp.wrapping_add(37376), v128, splat64(a0 as u64), a1, v178, v42, v145);
							v186 = i00c399487507e71c(cx, fp.wrapping_add(37376), v128, v178);
							(v188, v189, v190, v191, v192) = (v128, v186, v127, splat(0u32 as u32), v126);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v132);
												v208 = any(&v207);
												if v208 {
													'b80: {
														v211 = cge_r(v189, v144);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = i11d5c36aac997253(cx, fp.wrapping_add(37376), v213, a0, v121, v189);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 2])), v211);
															v229 = v226;
															break 'b80;
														} else {
															v229 = v211;
															break 'b80;
														}
													}
													v230 = bsl_r(v207, v229, v114);
													v217 = v230;
													break 'b74;
												} else {
													v217 = v114;
													break 'b74;
												}
											}
											'b89: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = i54efb4afcc5a9d2c(cx, fp.wrapping_add(37376), v221, a0, a1, a2, v42, v76, v189);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 2]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b104: {
															v248 = cne_r(v145, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = i33041f1c5126701d(cx, fp.wrapping_add(37376), v250, a0, v33, v77, v42, v145, v76, v189, v177);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 2])), v248);
																v259 = v256;
																break 'b104;
															} else {
																v259 = v248;
																break 'b104;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = i295545b170191ff7(cx, fp.wrapping_add(37376), v264, a0, a1, a2, v189, splat((1i64 as i32) as u32), a4, a5, v191);
															v268 = bsl_r(v264, v267, v191);
															if a3 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b89;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b89;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b89;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b89;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b89;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = i00c399487507e71c(cx, fp.wrapping_add(37376), v245, v178);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v128, v195);
								v199 = any(&v198);
								if v199 {
									'b83: {
										v279 = cne_r(v145, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = ib79544ec892a7a84(cx, fp.wrapping_add(37376), v280, a0, a1, a2, v145, a3, a4, a5, v196);
											v288 = v285;
											break 'b83;
										} else {
											v288 = splat(v15 as u32);
											break 'b83;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v85, v86, v87) = (v291, v290, v196);
									break 'b8;
								} else {
									(v85, v86, v87) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v85, v86, v87) = (v127, v126, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v85, v86, v87) = (v98, v99, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v85, v86, v87) = (v45, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v88 = bic_r(v46, v85);
			v89 = any(&v88);
			if v89 {
				'b23: {
					v293 = a0.wrapping_add(200u64);
					v294 = i34d4f18d5acc9d2f(cx, fp.wrapping_add(37376), v88, v33, v293, v42);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v88, v296);
					v298 = any(&v297);
					if v298 {
						v301 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v301 as u64) as *mut u8, 56);
						v303 = (fp as u64).wrapping_add(37384);
						v304 = (((v303 as u64)) as *const u64).read_unaligned();
						v306 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294));
						v309 = ldg_u32_o((0u64.wrapping_add((v304 as u64))) as *const u8, ix_on(v297, v306), 1);
						v310 = i274addb51d01e067(cx, fp.wrapping_add(37376), v297, v293, v294);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v86);
						v315 = orr_r(v85, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v293 as u64) as *const u8, (v326 as u64) as *mut u8, 56);
							v328 = (((v326 as u64)) as *const u64).read_unaligned();
							v329 = (fp as u64).wrapping_add(43040);
							v330 = (((v329 as u64)) as *const u32).read_unaligned();
							v331 = add_r(splat(v330 as u32), v294);
							v335 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = gather_u32((0u64.wrapping_add((v328 as u64))) as *const u32, v331.0[r], v316.0[r]); r += 1; } R(_o) };
							v336 = ie57194e366189d18(cx, fp.wrapping_add(45568), v316, a0, v335);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v87, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = ia238f23fa9a9e89a(cx, fp.wrapping_add(37376), v355, a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = i00a7a4b6874e35d2(cx, fp.wrapping_add(37376), v355, splat64(a0 as u64), a1, a2, v336, v340);
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 2]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 2])))), v372);
													v383 = i295545b170191ff7(cx, fp.wrapping_add(37376), v372, a0, a1, a2, v340, v382, a4, a5, v342);
													v384 = bsl_r(v372, v383, v342);
													if a3 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b62;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b62;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b62;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v87);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v85, v86, v87);
						break 'b23;
					}
				}
				v323 = bic_r(v88, v320);
				v324 = any(&v323);
				if v324 {
					'b41: {
						v400 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v400 as u64) as *mut u8, 56);
						v402 = (fp as u64).wrapping_add(37416);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = (v403 <= 1u32);
						if v404 {
							v412 = v404;
							break 'b41;
						} else {
							v408 = (fp as u64).wrapping_add(37420);
							v409 = (((v408 as u64)) as *const u32).read_unaligned();
							v410 = (v409 == 2u32);
							v412 = v410;
							break 'b41;
						}
					}
					if ((!v412)) {
						v415 = bsl_r(v323, splat(0u32 as u32), v321);
						v61 = v415;
						break 'b5;
					} else {
						if v324 {
							'b63: {
								v418 = mul_r(splat(8u32 as u32), v42);
								v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(2u32 as u32))));
								v424 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v421), 1);
								v427 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(3u32 as u32))));
								v430 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v427), 1);
								v431 = ceq_r(v424, splat(4294967295u32 as u32));
								v432 = v431;
								v433 = bic_r(v323, v432);
								v434 = any(&v433);
								if v434 {
									v437 = fla((fp as u64).wrapping_add(43264), 80);
									v438 = (fp as u64).wrapping_add(43264);
									v439 = (fp as u64).wrapping_add(55296);
									i65c45821d81e97ad(cx, fp.wrapping_add(46592), v433, a0, v424, v438.wrapping_sub(v439));
									v443 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v444 = bsl_r(v433, v443, splat(0u32 as u32));
									v447 = v444;
									break 'b63;
								} else {
									v447 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v448 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v323, v49), 1);
								v452 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v448.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v453 = bic_r(v323, v452);
								v455 = bsl_r(v453, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v456 = i52148e498745b5d3(cx, fp.wrapping_add(37376), v323, a0, a1);
								v457 = v455;
								v458 = i710cc2bcdc05281a(cx, fp.wrapping_add(37376), v323, v293, v457, v456);
								v459 = sub_r(R([vdupq_n_u32(0); 2]), v457);
								v460 = i710cc2bcdc05281a(cx, fp.wrapping_add(37376), v323, v293, v459, v456);
								v462 = ceq_r(v430, splat(4294967295u32 as u32));
								v463 = and_r(v323, v462);
								v464 = any(&v463);
								if v464 {
									v468 = orr_r(v431, ceq_r(v460, R([vdupq_n_u32(0); 2])));
									v469 = and_r(v463, v468);
									v470 = bsl_r(v469, splat(0u32 as u32), v321);
									v471 = orr_r(v320, v469);
									v472 = bic_r(v463, v471);
									v473 = any(&v472);
									if v473 {
										v482 = fla((fp as u64).wrapping_add(12800), 368);
										v483 = fla((fp as u64).wrapping_add(24576), 368);
										v484 = (fp as u64).wrapping_add(24576);
										v485 = (fp as u64).wrapping_add(55296);
										i37e4de58496ae7b5(cx, fp.wrapping_add(37376), v472, a0, v424, v484.wrapping_sub(v485));
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v472, 368);
										v489 = i00c399487507e71c(cx, fp.wrapping_add(37376), v472, v482);
										(v492, v493, v494, v495, v496) = (v472, v489, v471, v322, v470);
										'l84: loop {
											'b100: {
												v497 = any(&v492);
												if v497 {
													v507 = cne_r(v493, splat(4294967295u32 as u32));
													v508 = and_r(v492, v507);
													v509 = any(&v508);
													if v509 {
														'b110: {
															v512 = i54efb4afcc5a9d2c(cx, fp.wrapping_add(37376), v508, a0, a1, a2, v42, v424, v493);
															v513 = ceq_r(v512, R([vdupq_n_u32(0); 2]));
															v514 = v513;
															v515 = bic_r(v508, v514);
															v516 = any(&v515);
															if v516 {
																v519 = i2935ecb09526785a(cx, fp.wrapping_add(37376), v515, a0, a1, a2, v42, v493, (-1i64 as i32));
																v521 = bsl_r(v515, ceq_r(v519, R([vdupq_n_u32(0); 2])), v513);
																v524 = v521;
																break 'b110;
															} else {
																v524 = v513;
																break 'b110;
															}
														}
														'b122: {
															v525 = v524;
															v526 = and_r(v508, v525);
															v527 = bic_r(v508, v526);
															v528 = bic_r(v527, v494);
															v529 = any(&v528);
															if v529 {
																v531 = i295545b170191ff7(cx, fp.wrapping_add(37376), v528, a0, a1, a2, v493, v459, a4, a5, v495);
																v532 = bsl_r(v528, v531, v495);
																if a3 {
																	v541 = bsl_r(v528, v531, v496);
																	v542 = orr_r(v494, v528);
																	(v535, v536, v537) = (v542, v532, v541);
																	break 'b122;
																} else {
																	(v535, v536, v537) = (v494, v532, v496);
																	break 'b122;
																}
															} else {
																(v535, v536, v537) = (v494, v495, v496);
																break 'b122;
															}
														}
														v538 = bic_r(v508, v535);
														v539 = any(&v538);
														if v539 {
															v545 = i00c399487507e71c(cx, fp.wrapping_add(37376), v538, v482);
															(v492, v493, v494, v495, v496) = (v538, v545, v535, v536, v537);
															continue 'l84;
														} else {
															(v499, v500, v501) = (v535, v536, v537);
															break 'b100;
														}
													} else {
														(v499, v500, v501) = (v494, v495, v496);
														break 'b100;
													}
												} else {
													(v499, v500, v501) = (v494, v495, v496);
													break 'b100;
												}
											}
											v502 = bic_r(v472, v499);
											v503 = bsl_r(v502, v500, v501);
											v504 = orr_r(v499, v502);
											(v476, v477, v478) = (v504, v500, v503);
											break 'b79;
										}
									} else {
										(v476, v477, v478) = (v471, v322, v470);
										break 'b79;
									}
								} else {
									(v476, v477, v478) = (v320, v322, v321);
									break 'b79;
								}
							}
							v479 = bic_r(v323, v476);
							v480 = any(&v479);
							if v480 {
								'b103: {
									v548 = ia238f23fa9a9e89a(cx, fp.wrapping_add(37376), v479, a0);
									v549 = v458;
									v550 = and_r(v479, v549);
									v551 = bic_r(v479, v549);
									v552 = any(&v550);
									if v552 {
										v555 = bic_r(v550, v462);
										v556 = any(&v555);
										if v556 {
											v562 = fla((fp as u64).wrapping_add(43264), 80);
											v563 = (fp as u64).wrapping_add(43264);
											v564 = (fp as u64).wrapping_add(55296);
											i65c45821d81e97ad(cx, fp.wrapping_add(46592), v555, a0, v430, v563.wrapping_sub(v564));
											v568 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v569 = bsl_r(v555, v568, splat(0u32 as u32));
											v559 = v569;
											break 'b103;
										} else {
											v559 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v559 = splat(v15 as u32);
										break 'b103;
									}
								}
								v560 = bsl_r(v551, v447, v559);
								(v572, v573, v574, v575, v576) = (v479, v447, v476, v477, v478);
								'l107: loop {
									'b119: {
										v577 = any(&v572);
										if v577 {
											v586 = clt_r(v573, v560);
											v587 = and_r(v572, v586);
											v588 = any(&v587);
											if v588 {
												'b129: {
													if ((v548 != 0u64)) {
														{ let b = bits(&v587); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v598 = i11d5c36aac997253(cx, fp.wrapping_add(37376), v587, a0, v430, v573);
													v599 = ceq_r(v598, R([vdupq_n_u32(0); 2]));
													v600 = v599;
													v601 = bic_r(v587, v600);
													v602 = any(&v601);
													if v602 {
														v604 = i54efb4afcc5a9d2c(cx, fp.wrapping_add(37376), v601, a0, a1, a2, v42, v430, v573);
														v606 = bsl_r(v601, ceq_r(v604, R([vdupq_n_u32(0); 2])), v599);
														v609 = v606;
														break 'b135;
													} else {
														v609 = v599;
														break 'b135;
													}
												}
												'b143: {
													v610 = v609;
													v611 = bic_r(v587, v610);
													v612 = any(&v611);
													if v612 {
														v614 = i2935ecb09526785a(cx, fp.wrapping_add(37376), v611, a0, a1, a2, v42, v573, (1i64 as i32));
														v616 = bsl_r(v611, ceq_r(v614, R([vdupq_n_u32(0); 2])), v609);
														v619 = v616;
														break 'b143;
													} else {
														v619 = v609;
														break 'b143;
													}
												}
												'b152: {
													v620 = v619;
													v621 = and_r(v587, v620);
													v622 = bic_r(v587, v621);
													v623 = bic_r(v622, v574);
													v624 = any(&v623);
													if v624 {
														v626 = i295545b170191ff7(cx, fp.wrapping_add(37376), v623, a0, a1, a2, v573, v457, a4, a5, v575);
														v627 = bsl_r(v623, v626, v575);
														if a3 {
															v636 = bsl_r(v623, v626, v576);
															v637 = orr_r(v574, v623);
															(v630, v631, v632) = (v637, v627, v636);
															break 'b152;
														} else {
															(v630, v631, v632) = (v574, v627, v576);
															break 'b152;
														}
													} else {
														(v630, v631, v632) = (v574, v575, v576);
														break 'b152;
													}
												}
												v633 = bic_r(v587, v630);
												v634 = any(&v633);
												if v634 {
													v640 = add_r(v573, splat(1u32 as u32));
													(v572, v573, v574, v575, v576) = (v633, v640, v630, v631, v632);
													continue 'l107;
												} else {
													(v579, v580, v581) = (v630, v631, v632);
													break 'b119;
												}
											} else {
												(v579, v580, v581) = (v574, v575, v576);
												break 'b119;
											}
										} else {
											(v579, v580, v581) = (v574, v575, v576);
											break 'b119;
										}
									}
									v582 = bic_r(v479, v579);
									v583 = any(&v582);
									if v583 {
										v645 = orr_r(v431, ceq_r(v460, R([vdupq_n_u32(0); 2])));
										v646 = and_r(v582, v645);
										v647 = bsl_r(v646, v580, v581);
										v648 = orr_r(v579, v646);
										v649 = bic_r(v582, v648);
										v650 = any(&v649);
										if v650 {
											(v655, v656) = (v649, v430);
											'l134: loop {
												'b142: {
													v657 = any(&v655);
													if v657 {
														v664 = cne_r(v656, splat(4294967295u32 as u32));
														v667 = and_r(v664, cne_r(v656, v424));
														v668 = and_r(v655, v667);
														v669 = any(&v668);
														if v669 {
															v672 = fla((fp as u64).wrapping_add(13312), 80);
															v673 = (fp as u64).wrapping_add(13312);
															v674 = (fp as u64).wrapping_add(46080);
															i65c45821d81e97ad(cx, fp.wrapping_add(37376), v668, a0, v656, v673.wrapping_sub(v674));
															v678 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v679 = bsl_r(v668, v678, v656);
															v680 = bic_r(v668, v648);
															(v655, v656) = (v680, v679);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v660 = ceq_r(v656, v424);
													v661 = and_r(v649, v660);
													v662 = any(&v661);
													if v662 {
														v683 = bsl_r(v661, v430, v656);
														(v692, v693, v694, v695, v696, v697) = (v661, v683, splat(v15 as u32), v648, v580, v647);
														'l148: loop {
															'b161: {
																v698 = any(&v692);
																if v698 {
																	v705 = cne_r(v693, v424);
																	v706 = and_r(v692, v705);
																	v707 = any(&v706);
																	if v707 {
																		v710 = fla((fp as u64).wrapping_add(13312), 80);
																		v711 = fla((fp as u64).wrapping_add(15872), 80);
																		v712 = (fp as u64).wrapping_add(15872);
																		v713 = (fp as u64).wrapping_add(46080);
																		i65c45821d81e97ad(cx, fp.wrapping_add(37376), v706, a0, v693, v712.wrapping_sub(v713));
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v706, 80);
																		v718 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v719 = bsl_r(v706, v718, v694);
																		v720 = ib43c08829b080cd1(cx, fp.wrapping_add(37376), v706, v710);
																		(v723, v724, v725, v726, v727) = (v706, 0u32, v695, v696, v697);
																		'l163: loop {
																			'b173: {
																				v728 = any(&v723);
																				if v728 {
																					v737 = clt_r(splat(v724 as u32), v720);
																					v738 = and_r(v723, v737);
																					v739 = any(&v738);
																					if v739 {
																						'b179: {
																							if ((v548 != 0u64)) {
																								{ let b = bits(&v738); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v749 = i0db7a5844a0e012b(cx, fp.wrapping_add(37376), v738, splat64(a0 as u64), v710, splat(v724 as u32));
																							v750 = ceq_r(v749, splat(4294967295u32 as u32));
																							v752 = orr_r(v750, cge_r(v749, v447));
																							v753 = v752;
																							v754 = bic_r(v738, v753);
																							v755 = any(&v754);
																							if v755 {
																								v757 = i11d5c36aac997253(cx, fp.wrapping_add(37376), v754, a0, v719, v749);
																								v759 = bsl_r(v754, ceq_r(v757, R([vdupq_n_u32(0); 2])), v752);
																								v762 = v759;
																								break 'b185;
																							} else {
																								v762 = v752;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v763 = v762;
																							v764 = bic_r(v738, v763);
																							v765 = any(&v764);
																							if v765 {
																								v767 = i54efb4afcc5a9d2c(cx, fp.wrapping_add(37376), v764, a0, a1, a2, v42, v424, v749);
																								v769 = bsl_r(v764, ceq_r(v767, R([vdupq_n_u32(0); 2])), v762);
																								v772 = v769;
																								break 'b191;
																							} else {
																								v772 = v762;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v773 = v772;
																							v774 = bic_r(v738, v773);
																							v775 = any(&v774);
																							if v775 {
																								v777 = i2935ecb09526785a(cx, fp.wrapping_add(37376), v774, a0, a1, a2, v42, v749, (-1i64 as i32));
																								v779 = bsl_r(v774, ceq_r(v777, R([vdupq_n_u32(0); 2])), v772);
																								v782 = v779;
																								break 'b197;
																							} else {
																								v782 = v772;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v783 = v782;
																							v784 = and_r(v738, v783);
																							v785 = bic_r(v738, v784);
																							v786 = bic_r(v785, v725);
																							v787 = any(&v786);
																							if v787 {
																								v789 = i295545b170191ff7(cx, fp.wrapping_add(37376), v786, a0, a1, a2, v749, v459, a4, a5, v726);
																								v790 = bsl_r(v786, v789, v726);
																								if a3 {
																									v799 = bsl_r(v786, v789, v727);
																									v800 = orr_r(v725, v786);
																									(v793, v794, v795) = (v800, v790, v799);
																									break 'b207;
																								} else {
																									(v793, v794, v795) = (v725, v790, v727);
																									break 'b207;
																								}
																							} else {
																								(v793, v794, v795) = (v725, v726, v727);
																								break 'b207;
																							}
																						}
																						v796 = bic_r(v738, v793);
																						v797 = any(&v796);
																						if v797 {
																							v803 = v724.wrapping_add(1u32);
																							(v723, v724, v725, v726, v727) = (v796, v803, v793, v794, v795);
																							continue 'l163;
																						} else {
																							(v730, v731, v732) = (v793, v794, v795);
																							break 'b173;
																						}
																					} else {
																						(v730, v731, v732) = (v725, v726, v727);
																						break 'b173;
																					}
																				} else {
																					(v730, v731, v732) = (v725, v726, v727);
																					break 'b173;
																				}
																			}
																			v733 = bic_r(v706, v730);
																			v734 = bsl_r(v733, v719, v693);
																			(v692, v693, v694, v695, v696, v697) = (v733, v734, v719, v730, v731, v732);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v700 = bic_r(v661, v695);
															v701 = bsl_r(v700, v696, v697);
															v702 = orr_r(v695, v700);
															(v686, v687, v688) = (v702, v696, v701);
															break 'b149;
														}
													} else {
														(v686, v687, v688) = (v648, v580, v647);
														break 'b149;
													}
												}
												v689 = bic_r(v649, v686);
												v690 = any(&v689);
												if v690 {
													(v808, v809, v810, v811, v812) = (v689, 0u32, v686, v687, v688);
													'l162: loop {
														'b170: {
															v813 = any(&v808);
															if v813 {
																v822 = clt_r(splat(v809 as u32), v447);
																v823 = and_r(v808, v822);
																v824 = any(&v823);
																if v824 {
																	'b178: {
																		if ((v548 != 0u64)) {
																			{ let b = bits(&v823); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v548.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v834 = ibe7d45f8be428720(cx, fp.wrapping_add(37376), v823, a0, v424, v809);
																		v835 = ceq_r(v834, R([vdupq_n_u32(0); 2]));
																		v836 = v835;
																		v837 = bic_r(v823, v836);
																		v838 = any(&v837);
																		if v838 {
																			v840 = ibe7d45f8be428720(cx, fp.wrapping_add(37376), v837, a0, v430, v809);
																			v841 = bsl_r(v837, v840, v835);
																			v844 = v841;
																			break 'b184;
																		} else {
																			v844 = v835;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v845 = v844;
																		v846 = bic_r(v823, v845);
																		v847 = any(&v846);
																		if v847 {
																			v849 = i241655b48777fe4a(cx, fp.wrapping_add(37376), v846, a0, a1, a2, v42, v424, v809);
																			v851 = bsl_r(v846, ceq_r(v849, R([vdupq_n_u32(0); 2])), v844);
																			v854 = v851;
																			break 'b190;
																		} else {
																			v854 = v844;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v855 = v854;
																		v856 = bic_r(v823, v855);
																		v857 = any(&v856);
																		if v857 {
																			v859 = ib036a2c17dd0df17(cx, fp.wrapping_add(37376), v856, a0, a1, a2, v42, v809, (-1i64 as i32));
																			v861 = bsl_r(v856, ceq_r(v859, R([vdupq_n_u32(0); 2])), v854);
																			v864 = v861;
																			break 'b196;
																		} else {
																			v864 = v854;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v865 = v864;
																		v866 = and_r(v823, v865);
																		v867 = bic_r(v823, v866);
																		v868 = bic_r(v867, v810);
																		v869 = any(&v868);
																		if v869 {
																			v871 = i295545b170191ff7(cx, fp.wrapping_add(37376), v868, a0, a1, a2, splat(v809 as u32), v459, a4, a5, v811);
																			v872 = bsl_r(v868, v871, v811);
																			if a3 {
																				v881 = bsl_r(v868, v871, v812);
																				v882 = orr_r(v810, v868);
																				(v875, v876, v877) = (v882, v872, v881);
																				break 'b204;
																			} else {
																				(v875, v876, v877) = (v810, v872, v812);
																				break 'b204;
																			}
																		} else {
																			(v875, v876, v877) = (v810, v811, v812);
																			break 'b204;
																		}
																	}
																	v878 = bic_r(v823, v875);
																	v879 = any(&v878);
																	if v879 {
																		v885 = v809.wrapping_add(1u32);
																		(v808, v809, v810, v811, v812) = (v878, v885, v875, v876, v877);
																		continue 'l162;
																	} else {
																		(v815, v816, v817) = (v875, v876, v877);
																		break 'b170;
																	}
																} else {
																	(v815, v816, v817) = (v810, v811, v812);
																	break 'b170;
																}
															} else {
																(v815, v816, v817) = (v810, v811, v812);
																break 'b170;
															}
														}
														v818 = bic_r(v689, v815);
														v819 = bsl_r(v818, v816, v817);
														v61 = v819;
														break 'b5;
													}
												} else {
													v61 = v688;
													break 'b5;
												}
											}
										} else {
											v61 = v647;
											break 'b5;
										}
									} else {
										v61 = v581;
										break 'b5;
									}
								}
							} else {
								v61 = v478;
								break 'b5;
							}
						} else {
							v61 = v321;
							break 'b5;
						}
					}
				} else {
					v61 = v321;
					break 'b5;
				}
			} else {
				v61 = v86;
				break 'b5;
			}
		} else {
			v61 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v61;
}

