//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_given`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ida9c0c1098329a23(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: R<4>;
	let mut v41: R<4>;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v53: R<2>;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v73: R<4>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v96: R<4>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v106: R<4>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v131: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v141: R<4>;
	let mut v145: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v155: R<2>;
	let mut v156: R<4>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v173: R<2>;
	let mut v176: R<4>;
	let mut v178: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v202: R<4>;
	let mut v203: R<4>;
	let mut v204: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v213: R<2>;
	let mut v219: R<2>;
	let mut v222: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32_o(add64(v29, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
		v34 = i8096fd2ab1584026(cx, fp.wrapping_add(11776), v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v37);
			v46 = lda_u32_o(add64(v42, splat64(324u64 as u64)), v37);
			v53 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v60 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v62 = bsl_r(v37, cne_r(v60, v34), v35);
			v65 = v62;
			break 'b3;
		} else {
			v65 = v35;
			break 'b3;
		}
	}
	'b6: {
		v66 = v65;
		v67 = bic_r(v4, v66);
		v68 = any(&v67);
		if v68 {
			v70 = add64(a0, splat64(208u64 as u64));
			v71 = add64(a0, splat64(192u64 as u64));
			v72 = lda_u64(v71, v67);
			v73 = lda_u64(v71, v67);
			v75 = lda_u32(add64(a0, splat64(200u64 as u64)), v67);
			v77 = lda_u32_o(add64(v73, splat64(324u64 as u64)), v67);
			v84 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, v75), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
			v85 = i6a4d59365a296a3e(cx, fp.wrapping_add(11776), v67, v70, v84);
			v87 = bsl_r(v67, ceq_r(v85, R([vdupq_n_u32(0); 2])), v65);
			v90 = v87;
			break 'b6;
		} else {
			v90 = v65;
			break 'b6;
		}
	}
	'b11: {
		v91 = v90;
		v92 = and_r(v4, v91);
		v93 = bic_r(v4, v92);
		v94 = any(&v93);
		if v94 {
			v96 = lda_u64(v26, v93);
			v103 = lda_u32_o(add64(v96, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v93);
			v104 = add64(a0, splat64(192u64 as u64));
			v105 = lda_u64(v104, v93);
			v106 = lda_u64(v104, v93);
			v108 = lda_u32(add64(a0, splat64(200u64 as u64)), v93);
			v110 = lda_u32_o(add64(v106, splat64(324u64 as u64)), v93);
			v117 = lda_u32_o(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, v108), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v93);
			v119 = ceq_r(v103, splat(4294967295u32 as u32));
			v120 = and_r(v93, v119);
			v121 = orr_r(v92, v120);
			v122 = bic_r(v93, v121);
			v123 = any(&v122);
			if v123 {
				(v130, v131, v132, v133) = (v122, 0u32, splat(if false { u32::MAX } else { 0 }), v121);
				'l12: loop {
					'b17: {
						v134 = any(&v130);
						if v134 {
							v141 = lda_u64(v28, v130);
							v145 = lda_u32(add64(v141, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v130);
							v147 = clt_r(splat(v131 as u32), v145);
							v148 = and_r(v130, v147);
							v149 = any(&v148);
							if v149 {
								'b20: {
									v155 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v131))) as u32));
									v156 = lda_u64(v28, v148);
									v159 = lda_u32(add64(v156, cat_w(v155, R([vdupq_n_u32(0); 2]))), v148);
									v160 = ceq_r(v159, splat(3u32 as u32));
									v161 = v160;
									v162 = and_r(v148, v161);
									v163 = any(&v162);
									if v163 {
										v166 = lda_u64(v26, v162);
										v167 = icaaf39b23d70f159(cx, fp.wrapping_add(11776), v162, a0, v166, v34, v103, v117, splat(v131 as u32));
										v168 = lda_u64(v26, v162);
										v169 = lda_u64(v28, v162);
										v173 = lda_u32(add64(v169, cat_w(add_r(v155, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v176 = icaaf39b23d70f159(cx, fp.wrapping_add(11776), v162, a0, v168, v34, v103, v117, and_r(R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
										v178 = bsl_r(v162, ne64(v167, v176), v160);
										v181 = v178;
										break 'b20;
									} else {
										v181 = v160;
										break 'b20;
									}
								}
								'b25: {
									v182 = v181;
									v183 = and_r(v148, v182);
									v184 = bsl_r(v183, splat(if false { u32::MAX } else { 0 }), v132);
									v185 = orr_r(v133, v183);
									v186 = bic_r(v148, v185);
									v187 = any(&v186);
									if v187 {
										'b26: {
											v189 = ceq_r(v159, splat(4u32 as u32));
											v191 = orr_r(v189, ceq_r(v159, splat(5u32 as u32)));
											v192 = v191;
											v193 = and_r(v186, v192);
											v194 = any(&v193);
											if v194 {
												v202 = lda_u64(v26, v193);
												v203 = icaaf39b23d70f159(cx, fp.wrapping_add(11776), v193, a0, v202, v34, v103, v117, splat(v131 as u32));
												v204 = lda_u64(v28, v193);
												v208 = lda_u32(add64(v204, cat_w(add_r(v155, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
												v209 = cat_w(v208, R([vdupq_n_u32(0); 2]));
												v213 = lda_u32(add64(v204, cat_w(add_r(v155, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v193);
												v219 = bsl_r(v193, ne64(v203, orr_r(v209, shl64(cat_w(v213, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v191);
												v222 = v219;
												break 'b26;
											} else {
												v222 = v191;
												break 'b26;
											}
										}
										v223 = v222;
										v224 = and_r(v186, v223);
										v225 = bsl_r(v224, splat(if false { u32::MAX } else { 0 }), v184);
										v226 = orr_r(v185, v224);
										(v197, v198) = (v226, v225);
										break 'b25;
									} else {
										(v197, v198) = (v185, v184);
										break 'b25;
									}
								}
								v199 = bic_r(v148, v197);
								v200 = any(&v199);
								if v200 {
									v228 = v131.wrapping_add(1u32);
									(v130, v131, v132, v133) = (v199, v228, v198, v197);
									continue 'l12;
								} else {
									(v136, v137) = (v197, v198);
									break 'b17;
								}
							} else {
								(v136, v137) = (v133, v132);
								break 'b17;
							}
						} else {
							(v136, v137) = (v133, v132);
							break 'b17;
						}
					}
					v138 = bic_r(v122, v136);
					v139 = bsl_r(v138, splat(if true { u32::MAX } else { 0 }), v137);
					v126 = v139;
					break 'b11;
				}
			} else {
				v126 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v126 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v126;
}

/// `plan_lines_fold_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idaafa86b6b2cc62b(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i3861d699ee41bcfb(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_group_work`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idac17cb3afafbc27(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: u32;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v34: u32;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b3: {
		v2 = k;
		v18 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v2, a6), 1);
		v19 = cne_r(v18, splat(2u32 as u32));
		v20 = v19;
		v21 = bic_r(v2, v20);
		v22 = any(&v21);
		if v22 {
			v25 = (((a4.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v29 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v25 as u32), a5), splat(0u32 as u32))));
			v32 = ldg_u32_o((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v21, v29), 1);
			v34 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v36 = add_r(splat(v34 as u32), mul_r(splat(4u32 as u32), v32));
			v39 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v36), 1);
			v40 = add_r(v39, splat(20u32 as u32));
			v43 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v21, v40), 1);
			v45 = bsl_r(v21, ceq_r(v43, splat(0u32 as u32)), v19);
			v48 = v45;
			break 'b3;
		} else {
			v48 = v19;
			break 'b3;
		}
	}
	'b6: {
		v49 = v48;
		v50 = and_r(v2, v49);
		v51 = bic_r(v2, v50);
		v52 = any(&v51);
		if v52 {
			v54 = fla((fp as u64).wrapping_add(8704), 4);
			{ let p = ((fp as u64).wrapping_add(8704)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v56 = fla((fp as u64).wrapping_add(8960), 4);
			{ let p = ((fp as u64).wrapping_add(8960)) as *mut u32; let v: R<2> = splat(0u32 as u32); for r in 0..2 { let o = vld1q_u32(p.add(4 * r)); vst1q_u32(p.add(4 * r), vbslq_u32(v51.0[r], v.0[r], o)); } }
			v58 = fla((fp as u64).wrapping_add(27904), 288);
			i708422408aae6328(cx, fp.wrapping_add(46592), v51, a0, a1, a2, a4, a5, a3, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v60 = fla((fp as u64).wrapping_add(66048), 288);
			cpyb((fp as u64).wrapping_add(27904), (fp as u64).wrapping_add(66048), &v51, 288);
			v62 = fla((fp as u64).wrapping_add(37376), 288);
			cpyb((fp as u64).wrapping_add(37376), (fp as u64).wrapping_add(27904), &v51, 288);
			v64 = fla((fp as u64).wrapping_add(9472), 288);
			cpyb((fp as u64).wrapping_add(9472), (fp as u64).wrapping_add(37376), &v51, 288);
			v66 = i01b23769bcce1772(cx, fp.wrapping_add(19456), v51, v64, a6, v54, v56);
			v67 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8960)) as *const u32).add(4 * r))));
			v69 = cne_r(v66, splat(4294967295u32 as u32));
			v70 = and_r(v51, v69);
			v71 = bic_r(v51, v69);
			v72 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(8704)) as *const u32).add(4 * r))));
			v75 = bsl_r(v51, add_r(v67, bsl_r(v71, splat(0u32 as u32), v72)), splat(0u32 as u32));
			v78 = v75;
			break 'b6;
		} else {
			v78 = splat(0u32 as u32);
			break 'b6;
		}
	}
	return v78;
}

/// `ch_key_step`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idac3cc9e930c4d25(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: i64, a2: i64, a3: u32) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: bool;
	let mut v23: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: u32;
	v3 = k;
	v15 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
	v16 = ie32c1c6d0da2bd4e(cx, fp.wrapping_add(8704), v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v18, v19, v20) = (v3, 0u32, v16);
	'l1: loop {
		'b6: {
			v21 = any(&v18);
			if v21 {
				'b7: {
					v25 = (v19 < a3);
					if v25 {
						v29 = bsl_r(v18, cne_r(v20, splat(4294967295u32 as u32)), splat(if v25 { u32::MAX } else { 0 }));
						v32 = v29;
						break 'b7;
					} else {
						v32 = splat(if v25 { u32::MAX } else { 0 });
						break 'b7;
					}
				}
				v33 = v32;
				v34 = and_r(v18, v33);
				v35 = any(&v34);
				if v35 {
					v37 = i524a7ec76b00e513(cx, fp.wrapping_add(26112), v34, a0, splat(v15 as u32), v20);
					v38 = fla((fp as u64).wrapping_add(22784), 80);
					i80cee7536588d98e(cx, fp.wrapping_add(26112), v34, a0, v37);
					v40 = fla((fp as u64).wrapping_add(34816), 80);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v34, 80);
					v42 = i0fdde157ebb648bb(cx, fp.wrapping_add(26112), v34, v38, v20, splat(2u32 as u32));
					v43 = i524a7ec76b00e513(cx, fp.wrapping_add(26112), v34, a0, splat(v15 as u32), v20);
					i80cee7536588d98e(cx, fp.wrapping_add(26112), v34, a0, v43);
					cpyb((fp as u64).wrapping_add(22784), (fp as u64).wrapping_add(34816), &v34, 80);
					v46 = i0fdde157ebb648bb(cx, fp.wrapping_add(26112), v34, v38, v20, splat(3u32 as u32));
					v47 = i1833bb159e560d7e(cx, fp.wrapping_add(8704), v34, a0, a1, a2, false, v42, v46);
					v48 = bsl_r(v34, v47, v20);
					if v35 {
						v51 = v19.wrapping_add(1u32);
						(v18, v19, v20) = (v34, v51, v48);
						continue 'l1;
					} else {
						v23 = v48;
						break 'b6;
					}
				} else {
					v23 = v20;
					break 'b6;
				}
			} else {
				v23 = v20;
				break 'b6;
			}
		}
		return v23;
	}
}

/// `sk_vput`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idaca70592dabdca0(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<4>) -> R<2> {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v11: bool;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v13: R<2>;
	let mut v27: R<2>;
	let mut v29: R<4>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v36: R<4>;
	v2 = k;
	(v8, v9, v10) = (v2, a2, a1);
	'l1: loop {
		'b6: {
			v11 = any(&v8);
			if v11 {
				v21 = ge64(v9, splat64(128u64 as u64));
				v22 = and_r(v8, v21);
				v23 = any(&v22);
				if v23 {
					v27 = bsl_r(v22, add_r(v10, splat(1u32 as u32)), v10);
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 2])));
					{ let i = words2(v10); stj_u8(v22, and_r(lo::<2, 4>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v23 {
						v36 = bsl_w(v22, shr64(v9, (7u64 as u32) % 64), v9);
						(v8, v9, v10) = (v22, v36, v27);
						continue 'l1;
					} else {
						v13 = v27;
						break 'b6;
					}
				} else {
					v13 = v10;
					break 'b6;
				}
			} else {
				v13 = v10;
				break 'b6;
			}
		}
		v14 = add_r(v13, splat(1u32 as u32));
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 2])));
		stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v13, 1, v2, and_r(lo::<2, 4>(v9), splat(0xff)));
		return v14;
	}
}

/// `wv_room_entry`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idae23045843a1f61(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u64, a5: u64) -> bool {
	let mut v3: R<2>;
	let mut v19: u64;
	let mut v20: u32;
	let mut v27: u32;
	let mut v50: bool;
	let mut v36: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v47: u32;
	let mut v55: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v71: u32;
	'b3: {
		v3 = k;
		v19 = a1.wrapping_add(324u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v20.wrapping_mul(a2).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v27.wrapping_shr(28u32 as u32) != 9u32)) {
			v50 = false;
			break 'b3;
		} else {
			if ((((v27 & 268435455u32)) == 0u32)) {
				v50 = false;
				break 'b3;
			} else {
				v36 = (((v19 as u64)) as *const u32).read_unaligned();
				v43 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v36.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v44 = i9d6ae28b94ead122(cx, fp.wrapping_add(2560), v3, a0, v43, a3);
				v47 = (((a0.wrapping_add(((v44 as u64))) as u64)) as *const u32).read_unaligned();
				if ((v47 != 9u32)) {
					v50 = false;
					break 'b3;
				} else {
					v55 = a0.wrapping_add(((v44.wrapping_add(24u32) as u64)));
					v56 = (((v55 as u64)) as *const u32).read_unaligned();
					if ((v56 == 4294967295u32)) {
						v50 = false;
						break 'b3;
					} else {
						v60 = (((v55 as u64)) as *const u32).read_unaligned();
						(((a4 as u64)) as *mut u32).write_unaligned(v60);
						v62 = (((a4 as u64)) as *const u32).read_unaligned();
						v63 = 4u32.wrapping_add(v62);
						v64 = (((v19 as u64)) as *const u32).read_unaligned();
						v71 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v64.wrapping_mul(a2).wrapping_add(v63))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a5 as u64)) as *mut u32).write_unaligned(v71);
						v50 = true;
						break 'b3;
					}
				}
			}
		}
	}
	return v50;
}

/// `probe_cmp`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idaf22a422f5b0d1e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32) -> i32 {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v14: i32;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: i32;
	let mut v31: R<2>;
	let mut v32: i32;
	let mut v21: u64;
	let mut v27: i64;
	let mut v28: i64;
	let mut v33: R<2>;
	let mut v41: R<2>;
	let mut v42: i32;
	let mut v48: i32;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v49: R<2>;
	let mut v51: u32;
	'b4: {
		v1 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v14 = 0i32;
		if ((0u32 < a3)) {
			(v17, v18, v19) = (0u32, v7, v14);
			'l3: loop {
				'b9: {
					v21 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v27 = ia4d6e5b30ec6221a(cx, fp.wrapping_add(4608), v1, a1, a2, ((((v21.wrapping_shr(((4u32.wrapping_mul(v17) as u64)) as u32) as u32)) & 15u32)));
					v28 = i68d48602704be2a7(cx, fp.wrapping_add(4608), v1, a0, v17);
					if ((v27 != v28)) {
						'b10: {
							if ((v27 < v28)) {
								v48 = (-1i64 as i32);
								break 'b10;
							} else {
								v48 = (1i64 as i32);
								break 'b10;
							}
						}
						v49 = orr_r(v18, v1);
						(v41, v42) = (v49, v48);
						break 'b9;
					} else {
						(v41, v42) = (v18, v19);
						break 'b9;
					}
				}
				v43 = bic_r(v1, v41);
				v44 = any(&v43);
				if v44 {
					v51 = v17.wrapping_add(1u32);
					if v44 {
						if ((v51 < a3)) {
							(v17, v18, v19) = (v51, v41, v42);
							continue 'l3;
						} else {
							(v31, v32) = (v41, v42);
							break 'b4;
						}
					} else {
						(v31, v32) = (v41, v42);
						break 'b4;
					}
				} else {
					(v31, v32) = (v41, v42);
					break 'b4;
				}
			}
		} else {
			(v31, v32) = (v7, v14);
			break 'b4;
		}
	}
	v33 = bic_r(v1, v31);
	return (if any(&v33) { (0i64 as i32) } else { v32 });
}

/// `probe_next`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb3f5448845374a3(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v4: R<2>;
	let mut v23: u32;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v46: u32;
	let mut v47: bool;
	let mut v51: u32;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v70: u64;
	let mut v76: u32;
	let mut v79: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v172: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: u32;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v157: R<2>;
	let mut v158: bool;
	let mut v87: u64;
	let mut v89: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v101: u32;
	let mut v102: R<4>;
	let mut v104: i64;
	let mut v106: R<2>;
	let mut v109: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v163: u64;
	let mut v164: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v115: u32;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u32;
	let mut v186: u32;
	let mut v191: u32;
	let mut v188: u32;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v127: u64;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v124: R<2>;
	let mut v192: u32;
	let mut v195: u64;
	let mut v197: u32;
	let mut v198: bool;
	let mut v200: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v375: u32;
	let mut v138: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v236: R<2>;
	let mut v232: u32;
	let mut v234: R<2>;
	let mut v214: u64;
	let mut v216: u32;
	let mut v218: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: i64;
	let mut v226: u32;
	let mut v228: u32;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v145: u64;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v150: R<2>;
	let mut v243: u32;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v253: u32;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: bool;
	let mut v359: u32;
	let mut v360: u32;
	let mut v264: u32;
	let mut v266: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v275: u32;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v283: u64;
	let mut v285: u64;
	let mut v286: u32;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v295: u32;
	let mut v296: R<4>;
	let mut v298: i64;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: bool;
	let mut v304: R<2>;
	let mut v307: u64;
	let mut v311: R<2>;
	let mut v317: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: bool;
	let mut v320: R<2>;
	let mut v323: u32;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v333: u64;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v344: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: bool;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v351: u64;
	let mut v356: R<2>;
	v2 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v23 = 0u32;
	(v33, v34, v35) = (v2, v4, splat(v23 as u32));
	'l1: loop {
		(v37, v38, v39) = (v33, v34, v35);
		'l2: loop {
			'b7: {
				v40 = any(&v37);
				if v40 {
					'b8: {
						v46 = (((a0.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v47 = (v46 == 3u32);
						if v47 {
							v51 = (((a0.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
							v53 = bsl_r(v37, splat(if ((v51 != 0u32)) { u32::MAX } else { 0 }), splat(if v47 { u32::MAX } else { 0 }));
							v56 = v53;
							break 'b8;
						} else {
							v56 = splat(if v47 { u32::MAX } else { 0 });
							break 'b8;
						}
					}
					v57 = v56;
					v58 = and_r(v37, v57);
					v59 = any(&v58);
					if v59 {
						'b25: {
							v61 = a0.wrapping_add(328u64);
							v62 = (((v61 as u64)) as *const u32).read_unaligned();
							v63 = v62.wrapping_sub(1u32);
							v64 = a0.wrapping_add(184u64);
							v66 = (((v64.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v67 = v66.wrapping_add(v63);
							v68 = (((v64 as u64)) as *const u64).read_unaligned();
							v70 = (((a0.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
							v76 = (((v68.wrapping_add(((v70.wrapping_add(((4u32.wrapping_mul(v63) as u64))) as u64))) as u64)) as *const u32).read_unaligned();
							(((v61 as u64)) as *mut u32).write_unaligned(v76);
							v79 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
							v80 = iac5e1cae863eded5(cx, fp.wrapping_add(1536), v58, a0, v64, v67, v79);
							v81 = cne_r(v80, splat((0i64 as i32) as u32));
							v82 = v81;
							v83 = bic_r(v58, v82);
							v84 = any(&v83);
							if v84 {
								'b29: {
									v87 = (fp as u64).wrapping_add(1792);
									core::ptr::copy((v64 as u64) as *const u8, (v87 as u64) as *mut u8, 80);
									v89 = a0.wrapping_add(352u64);
									v90 = (((v89 as u64)) as *const u32).read_unaligned();
									v91 = (v90 != 4294967295u32);
									if v91 {
										v101 = (((v89 as u64)) as *const u32).read_unaligned();
										v102 = i309792ed0c1ee754(cx, fp.wrapping_add(5120), v83, v87, splat(v67 as u32), splat(v101 as u32));
										v104 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
										v106 = bsl_r(v83, ge64s(v102, splat64(v104 as u64)), splat(if v91 { u32::MAX } else { 0 }));
										v109 = v106;
										break 'b29;
									} else {
										v109 = splat(if v91 { u32::MAX } else { 0 });
										break 'b29;
									}
								}
								v110 = bsl_r(v83, v109, v81);
								v94 = v110;
								break 'b25;
							} else {
								v94 = v81;
								break 'b25;
							}
						}
						'b38: {
							v95 = v94;
							v96 = and_r(v58, v95);
							v97 = bic_r(v58, v96);
							v98 = bic_r(v97, v38);
							v99 = any(&v98);
							if v99 {
								'b46: {
									v113 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
									v115 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
									v116 = i61d72c005fbf5ad7(cx, fp.wrapping_add(1536), v98, a0, v113, v115, v64, v67);
									v117 = v116;
									v118 = and_r(v98, v117);
									v119 = any(&v118);
									if v119 {
										'b51: {
											v127 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
											if ((v127 != 0u64)) {
												{ let b = bits(&v118); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v127.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
												break 'b51;
											} else {
												break 'b51;
											}
										}
										v141 = bsl_r(v118, splat(v67 as u32), v39);
										v142 = orr_r(v38, v118);
										(v131, v132) = (v142, v141);
										break 'b46;
									} else {
										(v131, v132) = (v38, v39);
										break 'b46;
									}
								}
								v133 = bic_r(v98, v96);
								v134 = bic_r(v133, v131);
								v135 = any(&v134);
								if v135 {
									v145 = (((v64.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
									if ((v145 != 0u64)) {
										{ let b = bits(&v134); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v145.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
										(v122, v123) = (v131, v132);
										break 'b38;
									} else {
										(v122, v123) = (v131, v132);
										break 'b38;
									}
								} else {
									(v122, v123) = (v131, v132);
									break 'b38;
								}
							} else {
								(v122, v123) = (v38, v39);
								break 'b38;
							}
						}
						v124 = bic_r(v58, v122);
						(v37, v38, v39) = (v124, v122, v123);
						continue 'l2;
					} else {
						break 'b7;
					}
				} else {
					break 'b7;
				}
			}
			'b15: {
				v42 = bic_r(v33, v38);
				v43 = any(&v42);
				if v43 {
					'b20: {
						if v43 {
							v172 = a0.wrapping_add(328u64);
							v173 = (((v172 as u64)) as *const u32).read_unaligned();
							v174 = a0.wrapping_add(332u64);
							v175 = (((v174 as u64)) as *const u32).read_unaligned();
							if ((v173 < v175)) {
								(v160, v161, v162) = (v42, v38, v39);
								'l26: loop {
									'b39: {
										v163 = a0.wrapping_add(320u64);
										v164 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
										if ((v164 == 1u32)) {
											v182 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
											v184 = (((base_on(&v160, (a0.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
											v185 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
											v186 = i86c0cc4ca36c71d4(cx, fp.wrapping_add(1536), v160, v182, 0u32, v184, v185);
											v191 = v186;
											break 'b39;
										} else {
											v188 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
											if ((v188 == 4u32)) {
												v200 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
												v202 = (((base_on(&v160, (a0.wrapping_add(184u64) as u64)) as u64)) as *const u64).read_unaligned();
												v204 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
												v209 = (((base_on(&v160, (v202.wrapping_add(((v204.wrapping_add(4u32.wrapping_mul(v200)) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v191 = v209;
												break 'b39;
											} else {
												v211 = (((base_on(&v160, (v163 as u64)) as u64)) as *const u32).read_unaligned();
												if ((v211 == 5u32)) {
													v214 = a0.wrapping_add(184u64);
													v216 = (((base_on(&v160, (v214.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
													v218 = (((base_on(&v160, (v214.wrapping_add(32u64) as u64)) as u64)) as *const u64).read_unaligned();
													v220 = (((base_on(&v160, (a0.wrapping_add(340u64) as u64)) as u64)) as *const u32).read_unaligned();
													v222 = v218.wrapping_add(((v220 as u64)));
													v223 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v224 = i178f3d10b8974fa4(cx, fp.wrapping_add(1536), v160, v222, v223);
													v226 = v216.wrapping_add(((v224 as u32)));
													v191 = v226;
													break 'b39;
												} else {
													v228 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
													v191 = v228;
													break 'b39;
												}
											}
										}
									}
									'b54: {
										v192 = (((base_on(&v160, (v172 as u64)) as u64)) as *const u32).read_unaligned();
										if any(&v160) { (((v172 as u64)) as *mut u32).write_unaligned(v192.wrapping_add(1u32)); }
										v195 = a0.wrapping_add(184u64);
										v197 = (((base_on(&v160, (v195.wrapping_add(44u64) as u64)) as u64)) as *const u32).read_unaligned();
										v198 = (v191 < v197);
										if v198 {
											v236 = splat(if v198 { u32::MAX } else { 0 });
											break 'b54;
										} else {
											v232 = (((base_on(&v160, (v195.wrapping_add(48u64) as u64)) as u64)) as *const u32).read_unaligned();
											v234 = bsl_r(v160, splat(if ((v191 >= v232)) { u32::MAX } else { 0 }), splat(if v198 { u32::MAX } else { 0 }));
											v236 = v234;
											break 'b54;
										}
									}
									'b61: {
										v237 = v236;
										v238 = and_r(v160, v237);
										v239 = bic_r(v160, v238);
										v240 = bic_r(v239, v161);
										v241 = any(&v240);
										if v241 {
											'b62: {
												v243 = (((v163 as u64)) as *const u32).read_unaligned();
												v244 = (v243 == 0u32);
												if v244 {
													v253 = (((a0.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
													v254 = iac5e1cae863eded5(cx, fp.wrapping_add(1536), v240, a0, v195, v191, v253);
													v256 = bsl_r(v240, cne_r(v254, splat((0i64 as i32) as u32)), splat(if v244 { u32::MAX } else { 0 }));
													v259 = v256;
													break 'b62;
												} else {
													v259 = splat(if v244 { u32::MAX } else { 0 });
													break 'b62;
												}
											}
											'b69: {
												v260 = v259;
												v261 = and_r(v240, v260);
												v262 = any(&v261);
												if v262 {
													v264 = (((v174 as u64)) as *const u32).read_unaligned();
													(((v172 as u64)) as *mut u32).write_unaligned(v264);
													v266 = orr_r(v238, v261);
													v269 = v266;
													break 'b69;
												} else {
													v269 = v238;
													break 'b69;
												}
											}
											v270 = bic_r(v240, v269);
											v271 = bic_r(v270, v161);
											v272 = any(&v271);
											if v272 {
												'b76: {
													v275 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
													v276 = iac5e1cae863eded5(cx, fp.wrapping_add(1536), v271, a0, v195, v191, v275);
													v277 = cne_r(v276, splat((0i64 as i32) as u32));
													v278 = v277;
													v279 = bic_r(v271, v278);
													v280 = any(&v279);
													if v280 {
														'b77: {
															v283 = (fp as u64).wrapping_add(1792);
															core::ptr::copy((v195 as u64) as *const u8, (v283 as u64) as *mut u8, 80);
															v285 = a0.wrapping_add(352u64);
															v286 = (((v285 as u64)) as *const u32).read_unaligned();
															v287 = (v286 != 4294967295u32);
															if v287 {
																v295 = (((v285 as u64)) as *const u32).read_unaligned();
																v296 = i309792ed0c1ee754(cx, fp.wrapping_add(5120), v279, v283, splat(v191 as u32), splat(v295 as u32));
																v298 = (((a0.wrapping_add(360u64) as u64)) as *const i64).read_unaligned();
																v300 = bsl_r(v279, ge64s(v296, splat64(v298 as u64)), splat(if v287 { u32::MAX } else { 0 }));
																v303 = v300;
																break 'b77;
															} else {
																v303 = splat(if v287 { u32::MAX } else { 0 });
																break 'b77;
															}
														}
														v304 = bsl_r(v279, v303, v277);
														v290 = v304;
														break 'b76;
													} else {
														v290 = v277;
														break 'b76;
													}
												}
												'b82: {
													v291 = v290;
													v292 = and_r(v271, v291);
													v293 = any(&v292);
													if v293 {
														'b83: {
															v307 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
															if ((v307 != 0u64)) {
																{ let b = bits(&v292); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v307.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																break 'b83;
															} else {
																break 'b83;
															}
														}
														v320 = orr_r(v269, v292);
														v311 = v320;
														break 'b82;
													} else {
														v311 = v269;
														break 'b82;
													}
												}
												v312 = bic_r(v271, v311);
												v313 = bic_r(v312, v161);
												v314 = any(&v313);
												if v314 {
													'b90: {
														v323 = (((a0.wrapping_add(308u64) as u64)) as *const u32).read_unaligned();
														v325 = (((a0.wrapping_add(312u64) as u64)) as *const u32).read_unaligned();
														v326 = i61d72c005fbf5ad7(cx, fp.wrapping_add(1536), v313, a0, v323, v325, v195, v191);
														v327 = v326;
														v328 = and_r(v313, v327);
														v329 = any(&v328);
														if v329 {
															'b91: {
																v333 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
																if ((v333 != 0u64)) {
																	{ let b = bits(&v328); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v333.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
																	break 'b91;
																} else {
																	break 'b91;
																}
															}
															v347 = bsl_r(v328, splat(v191 as u32), v162);
															v348 = orr_r(v161, v328);
															(v337, v338) = (v348, v347);
															break 'b90;
														} else {
															(v337, v338) = (v161, v162);
															break 'b90;
														}
													}
													v339 = bic_r(v313, v311);
													v340 = bic_r(v339, v337);
													v341 = any(&v340);
													if v341 {
														v351 = (((v195.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
														if ((v351 != 0u64)) {
															{ let b = bits(&v340); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v351.wrapping_add(8u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2(core::array::from_fn(|j| o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())))) };
															(v247, v248) = (v337, v338);
															break 'b61;
														} else {
															(v247, v248) = (v337, v338);
															break 'b61;
														}
													} else {
														(v247, v248) = (v337, v338);
														break 'b61;
													}
												} else {
													(v247, v248) = (v161, v162);
													break 'b61;
												}
											} else {
												(v247, v248) = (v161, v162);
												break 'b61;
											}
										} else {
											(v247, v248) = (v161, v162);
											break 'b61;
										}
									}
									v249 = bic_r(v160, v247);
									v250 = any(&v249);
									if v250 {
										v359 = (((v172 as u64)) as *const u32).read_unaligned();
										v360 = (((v174 as u64)) as *const u32).read_unaligned();
										if ((v359 < v360)) {
											(v160, v161, v162) = (v249, v247, v248);
											continue 'l26;
										} else {
											(v167, v168) = (v247, v248);
											break 'b20;
										}
									} else {
										(v167, v168) = (v247, v248);
										break 'b20;
									}
								}
							} else {
								(v167, v168) = (v38, v39);
								break 'b20;
							}
						} else {
							(v167, v168) = (v38, v39);
							break 'b20;
						}
					}
					v169 = bic_r(v42, v167);
					v170 = any(&v169);
					if v170 {
						v366 = a0.wrapping_add(316u64);
						v367 = (((v366 as u64)) as *const u32).read_unaligned();
						if ((v367 == 4294967295u32)) {
							v371 = bsl_r(v169, splat(4294967295u32 as u32), v168);
							v372 = orr_r(v167, v169);
							(v155, v156) = (v372, v371);
							break 'b15;
						} else {
							if v170 {
								v375 = (((v366 as u64)) as *const u32).read_unaligned();
								ia61c1235498bd336(cx, fp.wrapping_add(1536), v169, a0, v375);
								(v155, v156) = (v167, v168);
								break 'b15;
							} else {
								(v155, v156) = (v167, v168);
								break 'b15;
							}
						}
					} else {
						(v155, v156) = (v167, v168);
						break 'b15;
					}
				} else {
					(v155, v156) = (v38, v39);
					break 'b15;
				}
			}
			v157 = bic_r(v33, v155);
			v158 = any(&v157);
			if v158 {
				(v33, v34, v35) = (v157, v155, v156);
				continue 'l1;
			} else {
				return v156;
			}
		}
	}
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb4338303055d19f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v101: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v118: R<2>;
	'b5: {
		v8 = k;
		v23 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32)))));
		v24 = i16df713095c89965(cx, fp.wrapping_add(3584), v8, a0, a1, a2, v23);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i681405df16653ef1(cx, fp.wrapping_add(3584), v31, a0, a1, a2, 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = i3dd214cd01a93dce(cx, fp.wrapping_add(3584), v37, a0, a1, a2, 2u32, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
					v46 = ib8073c7da1c39060(cx, fp.wrapping_add(5632), v37, a0, v44, and_r(v25, splat(1023u32 as u32)), 8u32);
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<2, 4>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = i47130b8a2d379aea(cx, fp.wrapping_add(3584), v107, a0, a1, a2, 1u32, v97);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<2, 4>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `rr_text`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb6c9119232e9867(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>) {
	let mut v1: R<2>;
	let mut v6: R<4>;
	let mut v8: u64;
	let mut v10: R<4>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	v1 = k;
	v6 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v8 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v10 = fla((fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = i9de33fc533e567f8(cx, fp.wrapping_add(2560), v1, v12, v13, v14, a1);
	stj_u32(v1, v15, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v17 = fla((fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = i1b0570f93dfb360a(cx, fp.wrapping_add(2560), v1, v18, v13, v19, a1);
	stj_u32(v1, v20, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v22 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v24 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `wave_semi_scan_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb6d76d6ea5034f8(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: u64;
	let mut v60: u64;
	let mut v73: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<2>;
	let mut v112: R<2>;
	let mut v108: u32;
	let mut v110: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v114: R<2>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<2>;
	let mut v127: u64;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v46 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
				v60 = i81472c7df5287549(cx, fp.wrapping_add(27136), v52, v58);
				if ((v60 != 0u64)) {
					(((v60.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v60.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v53 {
				if ((0u32 < v42)) {
					v73 = 0u32;
					'l13: loop {
						'b18: {
							v79 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v112 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v108 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v110 = bsl_r(v52, splat(if ((v108 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v112 = v110;
										break 'b19;
									}
								}
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 2])), splat(if v87 { u32::MAX } else { 0 }));
								v101 = v114;
								break 'b18;
							} else {
								v101 = splat(if v87 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v102 = v101;
							v103 = and_r(v52, v102);
							v104 = any(&v103);
							if v104 {
								v119 = v80.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								(((v119 as u64)) as *mut u32).write_unaligned(v120.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v125 = bic_r(v52, v102);
							if v104 {
								v127 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v127 as u64) as *mut u8, 176);
								v131 = 1u32;
								break 'b25;
							} else {
								v131 = v39;
								break 'b25;
							}
						}
						v133 = (words2(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v52, v80, v133);
						if v53 {
							v136 = v73.wrapping_add(1u32);
							if v53 {
								if ((v136 < v42)) {
									v73 = v136;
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `runs_net_at`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idb703380005cb876(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: u64;
	let mut v7: R<2>;
	let mut v8: R<2>;
	let mut v9: bool;
	let mut v12: R<4>;
	let mut v14: R<4>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v1 = k;
		v5 = (l64(a0)[first(&v1) & 7] as u64);
		v7 = eq64(a0, splat64(v5 as u64));
		v8 = bic_r(v1, v7);
		v9 = any(&v8);
		if v9 {
			v12 = lda_u64_o(add64(a0, splat64(624u64 as u64)), v1);
			v14 = add64(a0, v12);
			v18 = { let a = l64(add64(v14, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)))); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v1); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
			v19 = v18;
			v23 = v19;
			break 'b3;
		} else {
			v21 = i4ed460922375999a(cx, fp.wrapping_add(0), v1, v5, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idbe7fb2a9754f1e1(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	i37f034e2b89f9f23(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i81472c7df5287549(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = i028e2c0391127f64(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						i07574266ea5c7eb2(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		ie395cab76a6cdbfe(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_sketch_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc0db0b57dbdcb7a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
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
		i78eecf5362c5ce7c(cx, fp.wrapping_add(26112), v3, a0, a1, a2, true);
		v13 = (fp as u64).wrapping_add(46080);
		core::ptr::copy((v13 as u64) as *const u8, (v11 as u64) as *mut u8, 216);
		core::ptr::copy((v11 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v17 = (((v11.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = (fp as u64).wrapping_add(21248);
		v19 = a1.wrapping_add(4u64);
		v20 = (((v19 as u64)) as *const u32).read_unaligned();
		v21 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v3, a0, v20);
		v22 = (fp as u64).wrapping_add(23296);
		i758f36ddf6f7b765(cx, fp.wrapping_add(26112), v3, v21, v17);
		v24 = (fp as u64).wrapping_add(29184);
		core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
		core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
		v27 = (((v19 as u64)) as *const u32).read_unaligned();
		v28 = i658f86c8e68d155d(cx, fp.wrapping_add(26112), v3, a0, v27);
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

/// `merge_encplan_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc22756d7068b9b7(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
	let a0: u64 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
	let a1: u64 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
	let a2: u64 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let a4: u64 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
	let a5: u64 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
	let a6: u64 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
	let a7: u64 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
	let a8: u64 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
	let a9: u64 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
	let a10: u64 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
	let a11: u64 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
	let a12: u64 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
	let a13: u64 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
	let a14: u64 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
	let a15: u64 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
	let a16: u64 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
	let a17: u64 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
	let a18: u64 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
	let a19: u64 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
	let a20: u64 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
	let a21: u64 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
	let a22: u64 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
	let a23: u64 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
	let a24: u64 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
	let a25: u64 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
	let a26: u64 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
	let mut v6: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v76: u32;
	let mut v77: bool;
	let mut v84: bool;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u64;
	let mut v110: u64;
	let mut v112: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v123: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u64;
	let mut v142: u64;
	let mut v144: u64;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	i37f034e2b89f9f23(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ic2c17aa8155b9af3(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = ib9bd12cf59c960a7(cx, fp.wrapping_add(56832), v6, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
			v72 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v76 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v77 = (v76 != 0u32);
			if v77 {
				v84 = v77;
				break 'b5;
			} else {
				v81 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v82 = (v81 != 0u32);
				v84 = v82;
				break 'b5;
			}
		}
		if v84 {
			return ;
		} else {
			v89 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v102 = cne_r(v89, splat(0u32 as u32));
				v103 = and_r(v98, v102);
				v104 = orr_r(v97, v103);
				v105 = bic_r(v98, v104);
				v106 = any(&v105);
				if v106 {
					v109 = (fp as u64).wrapping_add(19968);
					v110 = (fp as u64).wrapping_add(26880);
					i78eecf5362c5ce7c(cx, fp.wrapping_add(56832), v105, v49, v63, v66, false);
					v112 = (fp as u64).wrapping_add(76800);
					core::ptr::copy((v112 as u64) as *const u8, (v110 as u64) as *mut u8, 216);
					core::ptr::copy((v110 as u64) as *const u8, (v109 as u64) as *mut u8, 216);
					v116 = (((v110.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
					v117 = (fp as u64).wrapping_add(33792);
					v118 = v63.wrapping_add(4u64);
					v119 = (((v118 as u64)) as *const u32).read_unaligned();
					v120 = i658f86c8e68d155d(cx, fp.wrapping_add(56832), v105, v49, v119);
					v121 = (fp as u64).wrapping_add(35840);
					i758f36ddf6f7b765(cx, fp.wrapping_add(56832), v105, v120, v116);
					v123 = (fp as u64).wrapping_add(59904);
					core::ptr::copy((v123 as u64) as *const u8, (v121 as u64) as *mut u8, 64);
					core::ptr::copy((v121 as u64) as *const u8, (v117 as u64) as *mut u8, 64);
					v126 = (((v118 as u64)) as *const u32).read_unaligned();
					v127 = i658f86c8e68d155d(cx, fp.wrapping_add(56832), v105, v49, v126);
					v128 = (fp as u64).wrapping_add(38144);
					v130 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v131 = i658f86c8e68d155d(cx, fp.wrapping_add(56832), v105, v49, v130);
					v132 = (fp as u64).wrapping_add(56832);
					core::ptr::copy((v117 as u64) as *const u8, (v132 as u64) as *mut u8, 64);
					v134 = (((v132 as u64)) as *const u64).read_unaligned();
					v136 = (((v134.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = (fp as u64).wrapping_add(41472);
					if3594141d02f52bd(cx, fp.wrapping_add(56832), v105, v131, v109, v136);
					v139 = (fp as u64).wrapping_add(82944);
					core::ptr::copy((v139 as u64) as *const u8, (v137 as u64) as *mut u8, 104);
					core::ptr::copy((v137 as u64) as *const u8, (v128 as u64) as *mut u8, 104);
					v142 = (fp as u64).wrapping_add(44800);
					i17585bb1c809014f(cx, fp.wrapping_add(56832), v105, v109, v117, v127, v128);
					v144 = (fp as u64).wrapping_add(89088);
					core::ptr::copy((v144 as u64) as *const u8, (v142 as u64) as *mut u8, 360);
					ie71c83a696e4eb36(cx, fp.wrapping_add(56832), v105, v142, v127, v74);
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

/// `ch_is_test`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc295671d1be476a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<4>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>, a9: R<4>) -> R<2> {
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v22: bool;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v48: R<4>;
	let mut v50: u32;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v57: R<2>;
	let mut v58: R<4>;
	let mut v237: u64;
	let mut v59: R<4>;
	let mut v238: u64;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<4>;
	let mut v239: u64;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v82: R<4>;
	let mut v84: R<4>;
	let mut v85: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v89: R<2>;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v125: R<4>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v179: u32;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v153: R<2>;
	let mut v156: R<2>;
	let mut v165: R<2>;
	let mut v192: u32;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v210: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v227: R<2>;
	let mut v219: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v234: R<2>;
	let mut v228: R<2>;
	let mut v235: R<2>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v28 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v29 = i1ddf45c4ddd01ca0(cx, fp.wrapping_add(30208), v5, a0, v28, a6);
		v30 = fla((fp as u64).wrapping_add(26880), 80);
		i80cee7536588d98e(cx, fp.wrapping_add(30208), v5, a0, v29);
		v32 = fla((fp as u64).wrapping_add(38912), 80);
		cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
		v34 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v5, v30, a6, splat(2u32 as u32));
		v35 = i1ddf45c4ddd01ca0(cx, fp.wrapping_add(30208), v5, a0, v28, a6);
		i80cee7536588d98e(cx, fp.wrapping_add(30208), v5, a0, v35);
		cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(38912), &v5, 80);
		v38 = i0fdde157ebb648bb(cx, fp.wrapping_add(30208), v5, v30, a6, splat(3u32 as u32));
		v39 = i1ddf45c4ddd01ca0(cx, fp.wrapping_add(22528), v5, a0, v28, a6);
		v40 = fla((fp as u64).wrapping_add(19200), 80);
		i80cee7536588d98e(cx, fp.wrapping_add(22528), v5, a0, v39);
		v42 = fla((fp as u64).wrapping_add(31232), 80);
		cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
		v44 = i0fdde157ebb648bb(cx, fp.wrapping_add(22528), v5, v40, a6, splat(4u32 as u32));
		v45 = i1ddf45c4ddd01ca0(cx, fp.wrapping_add(22528), v5, a0, v28, a6);
		i80cee7536588d98e(cx, fp.wrapping_add(22528), v5, a0, v45);
		cpyb((fp as u64).wrapping_add(19200), (fp as u64).wrapping_add(31232), &v5, 80);
		v48 = i0fdde157ebb648bb(cx, fp.wrapping_add(22528), v5, v40, a6, splat(5u32 as u32));
		v50 = (((a1.wrapping_add(440u64) as u64)) as *const u32).read_unaligned();
		v53 = eq64(v44, splat64(((v50 as i64)) as u64));
		v54 = and_r(v5, v53);
		v55 = any(&v54);
		if v55 {
			v57 = ib8a0cc270921f8f7(cx, fp.wrapping_add(12800), v54, a0, a4, a5, v34, v38);
			v58 = fla((fp as u64).wrapping_add(10496), 4);
			v237 = (fp as u64).wrapping_add(10496);
			v59 = fla((fp as u64).wrapping_add(10752), 4);
			v238 = (fp as u64).wrapping_add(10752);
			v60 = i0961790c6018aea2(cx, fp.wrapping_add(12800), v54, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a4, a5, a6, v57, v237, v238);
			v62 = ceq_r(v60, R([vdupq_n_u32(0); 2]));
			v63 = and_r(v54, v62);
			v64 = bic_r(v54, v63);
			v65 = any(&v64);
			if v65 {
				v73 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r))));
				v74 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
				v75 = fla((fp as u64).wrapping_add(11008), 4);
				v239 = (fp as u64).wrapping_add(11008);
				v76 = i2988fe0e2ef384b6(cx, fp.wrapping_add(12800), v64, splat64(a1 as u64), v48, v57, v73, v74, v239);
				v78 = bsl_r(v64, cne_r(v76, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v79 = orr_r(v63, v64);
				(v68, v69) = (v79, v78);
				break 'b5;
			} else {
				(v68, v69) = (v63, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v68, v69) = (v16, splat(if v22 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b9: {
		v70 = bic_r(v5, v68);
		v71 = any(&v70);
		if v71 {
			v82 = fla((fp as u64).wrapping_add(10752), 4);
			{ let v = splat(0u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v70, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v84 = fla((fp as u64).wrapping_add(11008), 4);
			v85 = ib8a0cc270921f8f7(cx, fp.wrapping_add(12800), v70, a0, a4, a5, v34, v38);
			{ let v = v85; { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v70, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			(v91, v92, v93, v94, v95) = (v70, v69, v68, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l8: loop {
				'b14: {
					v96 = any(&v91);
					if v96 {
						v105 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
						v106 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r))));
						v108 = clt_r(v105, v106);
						v109 = and_r(v91, v108);
						v110 = any(&v109);
						if v110 {
							'b21: {
								v113 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
								v115 = i194038dfb962a91e(cx, fp.wrapping_add(12800), v109, a0, a4, a5, v34, v38, cat_w(v113, R([vdupq_n_u32(0); 2])));
								v117 = ceq_r(v115, splat(4294967295u32 as u32));
								v118 = and_r(v109, v117);
								v119 = bsl_r(v118, splat(if false { u32::MAX } else { 0 }), v92);
								v120 = orr_r(v93, v118);
								v121 = bic_r(v109, v120);
								v122 = any(&v121);
								if v122 {
									v125 = cat_w(v115, R([vdupq_n_u32(0); 2]));
									v126 = fla((fp as u64).wrapping_add(11520), 8);
									v127 = i100c14a9c2b1c6a8(cx, fp.wrapping_add(12800), v121, splat64(a0 as u64), a4, v125, v126);
									v129 = ceq_r(v127, splat(0u32 as u32));
									v130 = and_r(v121, v129);
									v131 = bsl_r(v130, splat(if false { u32::MAX } else { 0 }), v119);
									v132 = orr_r(v120, v130);
									v133 = bic_r(v121, v132);
									v134 = any(&v133);
									if v134 {
										'b30: {
											v144 = ceq_r(v127, splat(1u32 as u32));
											v145 = v144;
											v146 = and_r(v133, v145);
											v147 = any(&v146);
											if v147 {
												v150 = ld64n((fp as u64).wrapping_add(11520) as u64);
												v151 = ic17a712a4daf8197(cx, fp.wrapping_add(12800), v146, splat64(a1 as u64), a2, a3, v150);
												v153 = bsl_r(v146, ceq_r(v151, splat(4294967295u32 as u32)), v144);
												v156 = v153;
												break 'b30;
											} else {
												v156 = v144;
												break 'b30;
											}
										}
										v157 = v156;
										v158 = and_r(v133, v157);
										v159 = bsl_r(v158, splat(if true { u32::MAX } else { 0 }), v94);
										v161 = ceq_r(v127, splat(6u32 as u32));
										v162 = and_r(v133, v161);
										v163 = bsl_r(v162, splat(if true { u32::MAX } else { 0 }), v95);
										(v137, v138, v139, v140) = (v132, v131, v159, v163);
										break 'b21;
									} else {
										(v137, v138, v139, v140) = (v132, v131, v94, v95);
										break 'b21;
									}
								} else {
									(v137, v138, v139, v140) = (v120, v119, v94, v95);
									break 'b21;
								}
							}
							v141 = bic_r(v109, v137);
							v142 = any(&v141);
							if v142 {
								v165 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r))));
								{ let v = add_r(v165, splat(1u32 as u32)); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v141, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								(v91, v92, v93, v94, v95) = (v141, v138, v137, v139, v140);
								continue 'l8;
							} else {
								(v98, v99, v100, v101) = (v137, v139, v138, v140);
								break 'b14;
							}
						} else {
							(v98, v99, v100, v101) = (v93, v94, v92, v95);
							break 'b14;
						}
					} else {
						(v98, v99, v100, v101) = (v93, v94, v92, v95);
						break 'b14;
					}
				}
				v102 = bic_r(v70, v98);
				v103 = any(&v102);
				if v103 {
					v170 = v99;
					v171 = and_r(v102, v170);
					v172 = bsl_r(v171, splat(if false { u32::MAX } else { 0 }), v100);
					v173 = orr_r(v98, v171);
					v174 = bic_r(v102, v173);
					v175 = any(&v174);
					if v175 {
						v179 = (((a1.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
						v182 = eq64(v44, splat64(((v179 as i64)) as u64));
						v183 = and_r(v174, v182);
						v185 = bsl_r(v183, ceq_r(v101, R([vdupq_n_u32(0); 2])), v172);
						v186 = orr_r(v173, v183);
						v187 = bic_r(v174, v186);
						v188 = any(&v187);
						if v188 {
							'b35: {
								v192 = (((a1.wrapping_add(432u64) as u64)) as *const u32).read_unaligned();
								v194 = eq64(v44, splat64(((v192 as i64)) as u64));
								v195 = v194;
								v196 = bic_r(v187, v195);
								v197 = any(&v196);
								if v197 {
									'b38: {
										v200 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
										v201 = and_r(v101, v200);
										v203 = and_r(v201, ceq_r(a8, R([vdupq_n_u32(0); 2])));
										v204 = v203;
										v205 = bic_r(v196, v204);
										v206 = any(&v205);
										if v206 {
											'b41: {
												v212 = v200;
												v213 = and_r(v205, v212);
												v214 = any(&v213);
												if v214 {
													'b42: {
														v221 = eq64(v48, a9);
														v222 = v221;
														v223 = bic_r(v213, v222);
														v224 = any(&v223);
														if v224 {
															v230 = i18f2bcdb4cc5eb62(cx, fp.wrapping_add(12800), v223, splat64(a0 as u64), v48);
															v231 = bsl_r(v223, v230, v221);
															v234 = v231;
															break 'b42;
														} else {
															v234 = v221;
															break 'b42;
														}
													}
													v235 = bsl_r(v213, v234, v200);
													v227 = v235;
													break 'b41;
												} else {
													v227 = v200;
													break 'b41;
												}
											}
											v228 = bsl_r(v205, v227, v203);
											v217 = v228;
											break 'b38;
										} else {
											v217 = v203;
											break 'b38;
										}
									}
									v219 = bsl_r(v196, ceq_r(v217, R([vdupq_n_u32(0); 2])), v194);
									v209 = v219;
									break 'b35;
								} else {
									v209 = v194;
									break 'b35;
								}
							}
							v210 = bsl_r(v187, v209, v185);
							v89 = v210;
							break 'b9;
						} else {
							v89 = v185;
							break 'b9;
						}
					} else {
						v89 = v172;
						break 'b9;
					}
				} else {
					v89 = v100;
					break 'b9;
				}
			}
		} else {
			v89 = v69;
			break 'b9;
		}
	}
	return v89;
}

/// `ix_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc314f5147c37154(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>) {
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v26: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(7168), 480);
		v14 = fla((fp as u64).wrapping_add(22528), 216);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			i3f9da4aec561e000(cx, fp.wrapping_add(52736), v1, a0);
			v22 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			ifb929bde3b3be0aa(cx, fp.wrapping_add(52736), v1, v15);
			v26 = (fp as u64).wrapping_add(68608);
			cpy(at((fp as u64).wrapping_add(22528), iota(0), 216), [(v26 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v31 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v32 = lo::<2, 4>(v31);
		v33 = add64(v13, splat64(232u64 as u64));
		v34 = fla((fp as u64).wrapping_add(29440), 248);
		v35 = (l64(a1)[first(&v1) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v18, v38);
		v40 = any(&v39);
		if v40 {
			i23475c0304561807(cx, fp.wrapping_add(52736), v1, a0, a1);
			v43 = fla((fp as u64).wrapping_add(70144), 248);
			cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			ib4e394bd5cb304a5(cx, fp.wrapping_add(52736), v1, v15, v35);
			v47 = (fp as u64).wrapping_add(70144);
			cpy(at((fp as u64).wrapping_add(29440), iota(0), 248), [(v47 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v51 = ia16a2e87b04ca48e(cx, fp.wrapping_add(52736), v1, v33);
	v55 = lda_u32_o(add64(a1, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v57, v58) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v59 = any(&v57);
			if v59 {
				v77 = clt_r(v58, v51);
				v78 = and_r(v57, v77);
				v79 = any(&v78);
				if v79 {
					v83 = bsl_r(v78, mul_r(v58, splat(2u32 as u32)), v58);
					(v57, v58) = (v78, v83);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v61 = fla((fp as u64).wrapping_add(37376), 480);
		v62 = add64(v61, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v32, |j| (((fp as u64).wrapping_add(37376).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(37376).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v55, |j| (((fp as u64).wrapping_add(37376).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v58, |j| (((fp as u64).wrapping_add(37376).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc4f2d15b404d121(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i70a707da98da23e0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc991a4095b5d030(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v13: u32;
	let mut v14: u32;
	let mut v16: R<2>;
	let mut v19: u64;
	let mut v26: u64;
	let mut v24: u64;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<4>;
	let mut v41: R<4>;
	'b3: {
		v4 = k;
		v12 = 0u64;
		v13 = i6e20e4672312c072(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
		v14 = 1u32.wrapping_add(a3);
		v16 = iebe073e210e7773e(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v14, R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		if ((v13 >= 8u32)) {
			v19 = (!0u64);
			v26 = v19;
			break 'b3;
		} else {
			v24 = 1u64.wrapping_shl(((v13.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
			v26 = v24;
			break 'b3;
		}
	}
	'b6: {
		v29 = i7d1b1da7f474d6dc(cx, fp.wrapping_add(5120), v4, a0, v16, mul_r(and_r(a4, splat(1023u32 as u32)), splat(v13 as u32)), 8u32);
		v30 = and_r(v29, splat64(v26 as u64));
		v32 = eq64(v30, splat64(v26 as u64));
		v33 = and_r(v4, v32);
		v34 = bic_r(v4, v32);
		v35 = any(&v33);
		if v35 {
			v38 = i43c28f250a02f7aa(cx, fp.wrapping_add(3072), v33, a0, a1, a2, a3.wrapping_add(1u32), a4);
			v41 = v38;
			break 'b6;
		} else {
			v41 = splat64(v12 as u64);
			break 'b6;
		}
	}
	return bsl_w(v34, v30, v41);
}

/// `work_of`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idc9d7ffdb36bb1e5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) {
	let mut v1: R<2>;
	let mut v23: u32;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	v1 = k;
	v23 = (!63u32);
	v26 = add64(a0, splat64(((((623u32 & v23)) as u64)) as u64));
	v29 = R(core::array::from_fn::<_, 2, _>(|r| vshlq_u32(sub_r(add_r(a1, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6))));
	v30 = mul_r(splat(4u32 as u32), a1);
	v33 = and_r(add_r(add_r(splat(64u32 as u32), v30), splat(63u32 as u32)), splat(v23 as u32));
	v36 = and_r(add_r(add_r(v33, v30), splat(63u32 as u32)), splat(v23 as u32));
	v39 = and_r(add_r(add_r(v36, v30), splat(63u32 as u32)), splat(v23 as u32));
	v41 = mul_r(splat(4u32 as u32), add_r(v29, splat(1u32 as u32)));
	v44 = and_r(add_r(add_r(v39, v41), splat(63u32 as u32)), splat(v23 as u32));
	v47 = and_r(add_r(add_r(v44, v41), splat(63u32 as u32)), splat(v23 as u32));
	v50 = and_r(add_r(add_r(v47, v30), splat(63u32 as u32)), splat(v23 as u32));
	v53 = and_r(add_r(add_r(v50, v30), splat(63u32 as u32)), splat(v23 as u32));
	v56 = and_r(add_r(add_r(v53, v30), splat(63u32 as u32)), splat(v23 as u32));
	v58 = mul_r(splat(4u32 as u32), add_r(a1, splat(1u32 as u32)));
	v61 = and_r(add_r(add_r(v56, v58), splat(63u32 as u32)), splat(v23 as u32));
	v64 = and_r(add_r(add_r(v61, v30), splat(63u32 as u32)), splat(v23 as u32));
	v67 = and_r(add_r(add_r(v64, v58), splat(63u32 as u32)), splat(v23 as u32));
	v68 = fla((fp as u64).wrapping_add(3072), 64);
	stj_u64(v1, v26, |j| (((fp as u64).wrapping_add(3072).wrapping_add(0u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, a1, |j| (((fp as u64).wrapping_add(3072).wrapping_add(8u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v29, |j| (((fp as u64).wrapping_add(3072).wrapping_add(12u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, splat(64u32 as u32), |j| (((fp as u64).wrapping_add(3072).wrapping_add(16u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v33, |j| (((fp as u64).wrapping_add(3072).wrapping_add(20u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v36, |j| (((fp as u64).wrapping_add(3072).wrapping_add(24u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v39, |j| (((fp as u64).wrapping_add(3072).wrapping_add(28u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v44, |j| (((fp as u64).wrapping_add(3072).wrapping_add(32u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v47, |j| (((fp as u64).wrapping_add(3072).wrapping_add(36u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v50, |j| (((fp as u64).wrapping_add(3072).wrapping_add(40u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v53, |j| (((fp as u64).wrapping_add(3072).wrapping_add(44u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v56, |j| (((fp as u64).wrapping_add(3072).wrapping_add(48u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v61, |j| (((fp as u64).wrapping_add(3072).wrapping_add(52u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v64, |j| (((fp as u64).wrapping_add(3072).wrapping_add(56u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	stj_u32(v1, v67, |j| (((fp as u64).wrapping_add(3072).wrapping_add(60u64)).wrapping_add(j as u64 * 64)) as *mut u8);
	return ;
}

/// `consolidate_enc`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn idcb50f2cedf9b1f4(cx: Cx) {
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
		v2 = ((*cx.argv.add(0) as *const usize).read_unaligned() as u64);
		v3 = ((*cx.argv.add(1) as *const usize).read_unaligned() as u64);
		v4 = ((*cx.argv.add(2) as *const usize).read_unaligned() as u64);
		v5 = (*cx.argv.add(3) as u64);
		v6 = ((*cx.argv.add(4) as *const usize).read_unaligned() as u64);
		v7 = ((*cx.argv.add(5) as *const usize).read_unaligned() as u64);
		v8 = ((*cx.argv.add(6) as *const usize).read_unaligned() as u64);
		v9 = ((*cx.argv.add(7) as *const usize).read_unaligned() as u64);
		v10 = ((*cx.argv.add(8) as *const usize).read_unaligned() as u64);
		v11 = ((*cx.argv.add(9) as *const usize).read_unaligned() as u64);
		v12 = ((*cx.argv.add(10) as *const usize).read_unaligned() as u64);
		v13 = ((*cx.argv.add(11) as *const usize).read_unaligned() as u64);
		v14 = ((*cx.argv.add(12) as *const usize).read_unaligned() as u64);
		v15 = ((*cx.argv.add(13) as *const usize).read_unaligned() as u64);
		v16 = ((*cx.argv.add(14) as *const usize).read_unaligned() as u64);
		v17 = ((*cx.argv.add(15) as *const usize).read_unaligned() as u64);
		v18 = ((*cx.argv.add(16) as *const usize).read_unaligned() as u64);
		v19 = ((*cx.argv.add(17) as *const usize).read_unaligned() as u64);
		v20 = ((*cx.argv.add(18) as *const usize).read_unaligned() as u64);
		v21 = ((*cx.argv.add(19) as *const usize).read_unaligned() as u64);
		v22 = ((*cx.argv.add(20) as *const usize).read_unaligned() as u64);
		v23 = ((*cx.argv.add(21) as *const usize).read_unaligned() as u64);
		v24 = ((*cx.argv.add(22) as *const usize).read_unaligned() as u64);
		v25 = ((*cx.argv.add(23) as *const usize).read_unaligned() as u64);
		v26 = ((*cx.argv.add(24) as *const usize).read_unaligned() as u64);
		v27 = ((*cx.argv.add(25) as *const usize).read_unaligned() as u64);
		v28 = ((*cx.argv.add(26) as *const usize).read_unaligned() as u64);
		v29 = ((*cx.argv.add(27) as *const usize).read_unaligned() as u64);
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
	i0b536d6c7d5db561(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

