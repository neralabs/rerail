//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `wv_given`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieb81d55a9de012ed(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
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
		v33 = lda_u32(add64(v29, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
		v34 = i24d97a396c04279d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v27, v33);
		v35 = ceq_r(v34, splat(4294967295u32 as u32));
		v36 = v35;
		v37 = bic_r(v4, v36);
		v38 = any(&v37);
		if v38 {
			v40 = add64(a0, splat64(192u64 as u64));
			v41 = lda_u64(v40, v37);
			v42 = lda_u64(v40, v37);
			v44 = lda_u32(add64(a0, splat64(200u64 as u64)), v37);
			v46 = lda_u32(add64(v42, splat64(324u64 as u64)), v37);
			v53 = lda_u32(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
			v60 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v37);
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
			v77 = lda_u32(add64(v73, splat64(324u64 as u64)), v67);
			v84 = lda_u32(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, v75), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v67);
			v85 = i248bfa58eec4f1f7(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v67, v70, v84);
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
			v103 = lda_u32(add64(v96, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v93);
			v104 = add64(a0, splat64(192u64 as u64));
			v105 = lda_u64(v104, v93);
			v106 = lda_u64(v104, v93);
			v108 = lda_u32(add64(a0, splat64(200u64 as u64)), v93);
			v110 = lda_u32(add64(v106, splat64(324u64 as u64)), v93);
			v117 = lda_u32(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, v108), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v93);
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
										v167 = i36db29720640152a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v162, a0, v166, v34, v103, v117, splat(v131 as u32));
										v168 = lda_u64(v26, v162);
										v169 = lda_u64(v28, v162);
										v173 = lda_u32(add64(v169, cat_w(add_r(v155, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v162);
										v176 = i36db29720640152a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v162, a0, v168, v34, v103, v117, and_r(R(core::array::from_fn(|r| vshlq_u32(v173.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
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
												v203 = i36db29720640152a(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v193, a0, v202, v34, v103, v117, splat(v131 as u32));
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

/// `merge_passes_again`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iec6d634facc10055(cx: Cx) {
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
	ib524c6f5e270fb35(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `po_group_walk`, called.
#[inline(never)]
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iec7fa9633bd53a59(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
	let mut v4: R<2>;
	let mut v12: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v25: R<4>;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v28: R<4>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v49: R<4>;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v234: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<4>;
	let mut v242: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v244: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v108: R<4>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v116: R<2>;
	let mut v117: u32;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v224: u32;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v145: R<4>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v156: R<4>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v162: R<2>;
	let mut v199: R<4>;
	let mut v201: R<4>;
	let mut v203: R<4>;
	let mut v205: R<2>;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v208: R<4>;
	let mut v209: R<4>;
	let mut v210: R<4>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<4>;
	let mut v215: R<4>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<4>;
	let mut v221: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: bool;
	let mut v169: u32;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = ibed4d8ac877660d3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v17 = i7593b4d4e1ff20b3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, 0u32, a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(splat(v31 as u32), v42);
						v45 = and_r(v30, v44);
						v46 = any(&v45);
						if v46 {
							'b14: {
								v49 = fla((cx.fp as u64).wrapping_add(11264), 4);
								{ let i = words2(iota(0)); stj_u32(v45, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v51 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let i = words2(iota(0)); stj_u32(v45, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v53 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let i = words2(iota(0)); stj_u32(v45, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v55 = ceq_r(splat(v31 as u32), a2);
								v56 = (v31 as u64);
								v60 = orr_r(v55, ne64(and_r(shr64(a3, (v56 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = i7f45305740415b59(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v62, a0, a1, splat(v31 as u32));
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 2])), v60);
									v71 = v68;
									break 'b14;
								} else {
									v71 = v60;
									break 'b14;
								}
							}
							'b20: {
								v72 = v71;
								v73 = bic_r(v45, v72);
								v74 = any(&v73);
								if v74 {
									v76 = i7593b4d4e1ff20b3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v73, a0, a1, splat(v31 as u32));
									v77 = bsl_r(v73, v76, v71);
									v80 = v77;
									break 'b20;
								} else {
									v80 = v71;
									break 'b20;
								}
							}
							'b23: {
								v81 = v80;
								v82 = bic_r(v45, v81);
								v83 = any(&v82);
								if v83 {
									v85 = i345c4da826cfb8e2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v82, a0, a1, splat(v31 as u32), v49, v51);
									v87 = bsl_r(v82, ceq_r(v85, splat(4294967295u32 as u32)), v80);
									v90 = v87;
									break 'b23;
								} else {
									v90 = v80;
									break 'b23;
								}
							}
							'b28: {
								v91 = v90;
								v92 = and_r(v45, v91);
								v93 = bic_r(v45, v92);
								v94 = bic_r(v93, v19);
								v95 = any(&v94);
								if v95 {
									v97 = i6ab2f43effc93014(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v94, a0, a1, splat(v31 as u32), v25, v53);
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, 0u32, splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(splat(v117 as u32), v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words2(iota(0)); stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v138 = idbc859e47c53acec(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v132, a0, a1, a2, v117, v136);
															v139 = ceq_r(v138, splat(1u32 as u32));
															v140 = v139;
															v141 = and_r(v132, v140);
															v142 = any(&v141);
															if v142 {
																v145 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v146 = ibc5ebe5af834a4d5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v141, a0, a1, v145, a3);
																v148 = bsl_r(v141, ceq_r(v146, R([vdupq_n_u32(0); 2])), v139);
																v151 = v148;
																break 'b41;
															} else {
																v151 = v139;
																break 'b41;
															}
														}
														'b48: {
															v152 = v151;
															v153 = and_r(v132, v152);
															v154 = any(&v153);
															if v154 {
																v156 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v157 = i0b8594fa6542eb01(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v153, a0, a1, v31, v156);
																v159 = bsl_r(v153, ceq_r(v157, R([vdupq_n_u32(0); 2])), v151);
																v162 = v159;
																break 'b48;
															} else {
																v162 = v151;
																break 'b48;
															}
														}
														v163 = v162;
														v164 = and_r(v132, v163);
														v165 = bsl_r(v164, splat(1u32 as u32), v118);
														v166 = bic_r(v132, v19);
														v167 = any(&v166);
														if v167 {
															v169 = v117.wrapping_add(1u32);
															(v116, v117, v118) = (v166, v169, v165);
															continue 'l29;
														} else {
															v121 = v165;
															break 'b36;
														}
													} else {
														v121 = v118;
														break 'b36;
													}
												} else {
													v121 = v118;
													break 'b36;
												}
											}
											v123 = cne_r(v121, splat(0u32 as u32));
											v124 = and_r(v104, v123);
											v125 = orr_r(v102, v124);
											v126 = bic_r(v104, v125);
											v127 = bic_r(v126, v19);
											v128 = any(&v127);
											if v128 {
												v172 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v174 = cne_r(v172, splat(4294967295u32 as u32));
												v175 = and_r(v127, v174);
												v176 = bic_r(v127, v174);
												v177 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v178 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
												v179 = bsl_r(v176, v178, v177);
												v181 = ceq_r(v179, splat(4294967295u32 as u32));
												v182 = and_r(v127, v181);
												v183 = orr_r(v125, v182);
												v184 = bic_r(v127, v183);
												v185 = bic_r(v184, v19);
												v186 = any(&v185);
												if v186 {
													v189 = i6ab2f43effc93014(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v185, a0, a1, splat(v31 as u32), a3, v53);
													v191 = ceq_r(v189, splat(0u32 as u32));
													v192 = and_r(v185, v191);
													v193 = orr_r(v183, v192);
													v194 = bic_r(v185, v193);
													v195 = bic_r(v194, v19);
													v196 = any(&v195);
													if v196 {
														v199 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let i = words2(iota(0)); stj_u32(v195, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v201 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let i = words2(iota(0)); stj_u32(v195, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v203 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words2(iota(0)); stj_u64(v195, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v205 = ibed4d8ac877660d3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, a1, splat(v31 as u32));
														v206 = i46c35b77b41b059a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, v205, v189, v199);
														v207 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
														v208 = ic6f0e4714763a201(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, v179, v206, v207, v203);
														v209 = i3009caa4533308c1(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, v179, splat64(0u64 as u64), splat(0u32 as u32));
														v210 = i4b64ec4a8de70ed4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v195, a0, a1, splat(v31 as u32), v179, v189, v209, v201);
														v212 = lt64(v210, v32);
														v213 = and_r(v195, v212);
														v214 = bsl_w(v213, v210, v32);
														v215 = add64(v33, v208);
														v217 = lt64(v215, v33);
														v218 = bic_r(v195, v217);
														v220 = bsl_w(v195, bsl_w(v218, v215, splat64(18446744073709551615u64 as u64)), v33);
														v221 = bsl_r(v195, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v214, v220, v221);
														break 'b28;
													} else {
														(v108, v109, v110) = (v32, v33, v34);
														break 'b28;
													}
												} else {
													(v108, v109, v110) = (v32, v33, v34);
													break 'b28;
												}
											} else {
												(v108, v109, v110) = (v32, v33, v34);
												break 'b28;
											}
										}
									} else {
										(v108, v109, v110) = (v32, v33, v34);
										break 'b28;
									}
								} else {
									(v108, v109, v110) = (v32, v33, v34);
									break 'b28;
								}
							}
							v111 = bic_r(v45, v19);
							v112 = any(&v111);
							if v112 {
								v224 = v31.wrapping_add(1u32);
								(v30, v31, v32, v33, v34) = (v111, v224, v108, v109, v110);
								continue 'l3;
							} else {
								(v37, v38, v39) = (v110, v108, v109);
								break 'b9;
							}
						} else {
							(v37, v38, v39) = (v34, v32, v33);
							break 'b9;
						}
					} else {
						(v37, v38, v39) = (v34, v32, v33);
						break 'b9;
					}
				}
				if v21 {
					'b19: {
						v228 = cne_r(v37, splat(0u32 as u32));
						v229 = and_r(v20, v228);
						v230 = bic_r(v20, v228);
						v231 = any(&v229);
						if v231 {
							v234 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v229, v39, 65536u64);
							v235 = add64(v38, v234);
							v237 = lt64(v235, v38);
							v238 = bic_r(v229, v237);
							v239 = bsl_w(v238, v235, splat64(18446744073709551615u64 as u64));
							v242 = v239;
							break 'b19;
						} else {
							v242 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v244 = bsl_w(v20, bsl_w(v230, splat64(18446744073709551615u64 as u64), v242), splat64(18446744073709551615u64 as u64));
					v28 = v244;
					break 'b4;
				} else {
					v28 = splat64(18446744073709551615u64 as u64);
					break 'b4;
				}
			}
		} else {
			v28 = splat64(18446744073709551615u64 as u64);
			break 'b4;
		}
	}
	return v28;
}

/// `wave_retract_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iec856715cff41ab2(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v12: R<2>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v65: u64;
	let mut v68: u32;
	let mut v72: u32;
	let mut v76: u64;
	let mut v79: u64;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v119: R<2>;
	let mut v121: u64;
	let mut v122: u32;
	let mut v129: u32;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v140: u32;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: bool;
	let mut v146: u64;
	let mut v147: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v152: u32;
	let mut v154: R<2>;
	let mut v160: u32;
	let mut v166: u32;
	let mut v167: u64;
	let mut v169: u32;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v177: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v183: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v189: u32;
	let mut v191: R<2>;
	let mut v197: u32;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v214: u32;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v220: u64;
	let mut v221: u32;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v226: u32;
	let mut v228: R<2>;
	let mut v234: u32;
	let mut v240: u32;
	let mut v241: u64;
	let mut v243: u32;
	let mut v244: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v251: u32;
	let mut v253: R<2>;
	let mut v254: R<2>;
	let mut v255: bool;
	let mut v257: u64;
	let mut v258: u32;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v263: u32;
	let mut v265: R<2>;
	let mut v271: u32;
	let mut v277: u32;
	let mut v278: u64;
	let mut v280: u32;
	let mut v281: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v288: u32;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: bool;
	let mut v294: u64;
	let mut v295: u32;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v300: u32;
	let mut v302: R<2>;
	let mut v308: u32;
	let mut v314: u32;
	let mut v315: u64;
	let mut v317: u32;
	let mut v318: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v325: u32;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v331: u64;
	let mut v332: u32;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v337: u32;
	let mut v339: R<2>;
	let mut v345: u32;
	let mut v351: u32;
	let mut v352: u64;
	let mut v354: u32;
	let mut v355: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v362: u32;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: bool;
	let mut v368: u64;
	let mut v369: u32;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v374: u32;
	let mut v376: R<2>;
	let mut v382: u32;
	let mut v388: u32;
	let mut v389: u64;
	let mut v391: u32;
	let mut v392: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v399: u32;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: bool;
	let mut v405: u64;
	let mut v406: u32;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v411: u32;
	let mut v413: R<2>;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (cx.fp as u64).wrapping_add(7936);
	v63 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v65 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v65 as u64) as *const u8, (v63 as u64) as *mut u8, 176);
	core::ptr::copy((v63 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v68 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, a27);
	if ((v68 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v72 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v12, a5, a3, v68);
			v76 = a1.wrapping_add((((v68.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v79 = a2.wrapping_add(((v68.wrapping_mul(v60) as u64)));
			v85 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v86 = a4.wrapping_add(v85);
			v87 = a5.wrapping_add(v85);
			v90 = add_r(splat(a27.wrapping_sub(v72).wrapping_mul(8u32) as u32), a28);
			v95 = (((v86.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v90, splat(v95 as u32));
			v97 = v96;
			v98 = bic_r(v12, v97);
			v99 = any(&v98);
			if v99 {
				'b8: {
					v102 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v103 = (v102 != 0u32);
					if v103 {
						v118 = splat(if v103 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v116 = bsl_r(v98, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
						v118 = v116;
						break 'b8;
					}
				}
				v119 = bsl_r(v98, v118, v96);
				v106 = v119;
				break 'b7;
			} else {
				v106 = v96;
				break 'b7;
			}
		}
		v107 = v106;
		v108 = and_r(v12, v107);
		v109 = bic_r(v12, v108);
		v110 = any(&v109);
		if v110 {
			'b13: {
				v121 = v79.wrapping_add(20u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v122.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v129 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v130 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v129);
					v132 = (((v130.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v133 = 320u32.wrapping_add(v132);
					v135 = (((v130.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v137 = v133.wrapping_sub(v135).checked_div(4u32).unwrap_or(0);
					v140 = v137;
					break 'b13;
				} else {
					v140 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v142 = clt_r(v90, splat(v140 as u32));
				v143 = and_r(v109, v142);
				v144 = any(&v143);
				if v144 {
					v146 = v76.wrapping_add(8u64);
					v147 = (((v146 as u64)) as *const u32).read_unaligned();
					v148 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v147);
					v149 = (((v146 as u64)) as *const u32).read_unaligned();
					v150 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v143, v62, v149);
					v152 = (((v150.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v154 = add_r(splat(v152 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v154); stj_u32(v143, splat(0u32 as u32), |j| ((0u64.wrapping_add((v148 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v160 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v160.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v166 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v167 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v166);
					v169 = (((v167.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = 320u32.wrapping_add(v169);
					v172 = (((v167.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v174 = v170.wrapping_sub(v172).checked_div(4u32).unwrap_or(0);
					v177 = v174;
					break 'b19;
				} else {
					v177 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v179 = clt_r(v90, splat(v177 as u32));
				v180 = and_r(v109, v179);
				v181 = any(&v180);
				if v181 {
					v183 = v76.wrapping_add(12u64);
					v184 = (((v183 as u64)) as *const u32).read_unaligned();
					v185 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v184);
					v186 = (((v183 as u64)) as *const u32).read_unaligned();
					v187 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v180, v62, v186);
					v189 = (((v187.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v191 = add_r(splat(v189 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v191); stj_u32(v180, splat(0u32 as u32), |j| ((0u64.wrapping_add((v185 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v197 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v197.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v203 = (((v76.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v204 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v203);
					v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v207 = 320u32.wrapping_add(v206);
					v209 = (((v204.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v211 = v207.wrapping_sub(v209).checked_div(4u32).unwrap_or(0);
					v214 = v211;
					break 'b25;
				} else {
					v214 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v216 = clt_r(v90, splat(v214 as u32));
				v217 = and_r(v109, v216);
				v218 = any(&v217);
				if v218 {
					v220 = v76.wrapping_add(16u64);
					v221 = (((v220 as u64)) as *const u32).read_unaligned();
					v222 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v221);
					v223 = (((v220 as u64)) as *const u32).read_unaligned();
					v224 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v217, v62, v223);
					v226 = (((v224.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v228 = add_r(splat(v226 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v228); stj_u32(v217, splat(0u32 as u32), |j| ((0u64.wrapping_add((v222 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v234 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v234.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v240 = (((v76.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v241 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v240);
					v243 = (((v241.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v244 = 320u32.wrapping_add(v243);
					v246 = (((v241.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v248 = v244.wrapping_sub(v246).checked_div(4u32).unwrap_or(0);
					v251 = v248;
					break 'b31;
				} else {
					v251 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v253 = clt_r(v90, splat(v251 as u32));
				v254 = and_r(v109, v253);
				v255 = any(&v254);
				if v255 {
					v257 = v76.wrapping_add(20u64);
					v258 = (((v257 as u64)) as *const u32).read_unaligned();
					v259 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v258);
					v260 = (((v257 as u64)) as *const u32).read_unaligned();
					v261 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v254, v62, v260);
					v263 = (((v261.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v265 = add_r(splat(v263 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v265); stj_u32(v254, splat(0u32 as u32), |j| ((0u64.wrapping_add((v259 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v271 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v271.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v277 = (((v76.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v278 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v277);
					v280 = (((v278.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v281 = 320u32.wrapping_add(v280);
					v283 = (((v278.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v285 = v281.wrapping_sub(v283).checked_div(4u32).unwrap_or(0);
					v288 = v285;
					break 'b37;
				} else {
					v288 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v290 = clt_r(v90, splat(v288 as u32));
				v291 = and_r(v109, v290);
				v292 = any(&v291);
				if v292 {
					v294 = v76.wrapping_add(24u64);
					v295 = (((v294 as u64)) as *const u32).read_unaligned();
					v296 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v295);
					v297 = (((v294 as u64)) as *const u32).read_unaligned();
					v298 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v291, v62, v297);
					v300 = (((v298.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v302 = add_r(splat(v300 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v302); stj_u32(v291, splat(0u32 as u32), |j| ((0u64.wrapping_add((v296 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v308 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v308.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v314 = (((v76.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v315 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v314);
					v317 = (((v315.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v318 = 320u32.wrapping_add(v317);
					v320 = (((v315.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v322 = v318.wrapping_sub(v320).checked_div(4u32).unwrap_or(0);
					v325 = v322;
					break 'b43;
				} else {
					v325 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v327 = clt_r(v90, splat(v325 as u32));
				v328 = and_r(v109, v327);
				v329 = any(&v328);
				if v329 {
					v331 = v76.wrapping_add(28u64);
					v332 = (((v331 as u64)) as *const u32).read_unaligned();
					v333 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v332);
					v334 = (((v331 as u64)) as *const u32).read_unaligned();
					v335 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v328, v62, v334);
					v337 = (((v335.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v339 = add_r(splat(v337 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v339); stj_u32(v328, splat(0u32 as u32), |j| ((0u64.wrapping_add((v333 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v345 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v345.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v351 = (((v76.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v352 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v351);
					v354 = (((v352.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v355 = 320u32.wrapping_add(v354);
					v357 = (((v352.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v359 = v355.wrapping_sub(v357).checked_div(4u32).unwrap_or(0);
					v362 = v359;
					break 'b49;
				} else {
					v362 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v364 = clt_r(v90, splat(v362 as u32));
				v365 = and_r(v109, v364);
				v366 = any(&v365);
				if v366 {
					v368 = v76.wrapping_add(32u64);
					v369 = (((v368 as u64)) as *const u32).read_unaligned();
					v370 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v369);
					v371 = (((v368 as u64)) as *const u32).read_unaligned();
					v372 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v365, v62, v371);
					v374 = (((v372.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v376 = add_r(splat(v374 as u32), mul_r(splat(4u32 as u32), v90));
					{ let i = words2(v376); stj_u32(v365, splat(0u32 as u32), |j| ((0u64.wrapping_add((v370 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v382 = (((v121 as u64)) as *const u32).read_unaligned();
				if ((((v382.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v388 = (((v76.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v389 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v109, v62, v388);
					v391 = (((v389.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v392 = 320u32.wrapping_add(v391);
					v394 = (((v389.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v396 = v392.wrapping_sub(v394).checked_div(4u32).unwrap_or(0);
					v399 = v396;
					break 'b55;
				} else {
					v399 = 0u32;
					break 'b55;
				}
			}
			v401 = clt_r(v90, splat(v399 as u32));
			v402 = and_r(v109, v401);
			v403 = any(&v402);
			if v403 {
				v405 = v76.wrapping_add(36u64);
				v406 = (((v405 as u64)) as *const u32).read_unaligned();
				v407 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v406);
				v408 = (((v405 as u64)) as *const u32).read_unaligned();
				v409 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v402, v62, v408);
				v411 = (((v409.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v413 = add_r(splat(v411 as u32), mul_r(splat(4u32 as u32), v90));
				{ let i = words2(v413); stj_u32(v402, splat(0u32 as u32), |j| ((0u64.wrapping_add((v407 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_pick`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iecbed8d90ec5d1cb(cx: Cx, k: R<2>, a0: u64) {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: u64;
	let mut v12: bool;
	let mut v14: u64;
	let mut v15: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u32;
	let mut v21: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v27: u64;
	let mut v28: u64;
	let mut v29: u64;
	let mut v30: u64;
	let mut v31: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v37: u64;
	let mut v38: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v56: u64;
	let mut v61: u64;
	let mut v62: u64;
	let mut v63: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v67: u32;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u64;
	let mut v85: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u32;
	let mut v101: u64;
	let mut v102: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v107: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: u64;
	let mut v115: u64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v124: u64;
	let mut v125: u64;
	let mut v126: i64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v130: i64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: i64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v139: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v148: u64;
	let mut v149: u64;
	let mut v151: u64;
	v1 = k;
	v9 = (cx.fp as u64).wrapping_add(0);
	core::ptr::copy((a0 as u64) as *const u8, (v9 as u64) as *mut u8, 248);
	v11 = (cx.fp as u64).wrapping_add(88);
	v12 = ((((v11 as u64)) as *const u8).read_unaligned() != 0);
	if v12 {
		v14 = v9.wrapping_add(96u64);
		v15 = (cx.fp as u64).wrapping_add(12800);
		core::ptr::copy((v14 as u64) as *const u8, (v15 as u64) as *mut u8, 64);
		return ;
	} else {
		'b5: {
			v18 = (cx.fp as u64).wrapping_add(7936);
			v19 = (cx.fp as u64).wrapping_add(84);
			v20 = (((v19 as u64)) as *const u32).read_unaligned();
			v21 = (((v9 as u64)) as *const i64).read_unaligned();
			v22 = (cx.fp as u64).wrapping_add(9984);
			id65f9b1e20fb02d6(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, v20, v21);
			v24 = (cx.fp as u64).wrapping_add(17408);
			core::ptr::copy((v24 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
			core::ptr::copy((v22 as u64) as *const u8, (v18 as u64) as *mut u8, 64);
			v27 = (cx.fp as u64).wrapping_add(200);
			v28 = (((v27 as u64)) as *const u64).read_unaligned();
			v29 = (cx.fp as u64).wrapping_add(208);
			v30 = (((v29 as u64)) as *const u64).read_unaligned();
			v31 = v28.wrapping_add(v30);
			v32 = (cx.fp as u64).wrapping_add(216);
			v33 = (((v32 as u64)) as *const u64).read_unaligned();
			v34 = (cx.fp as u64).wrapping_add(224);
			v35 = (((v34 as u64)) as *const u64).read_unaligned();
			v36 = v33.wrapping_add(v35);
			v37 = (cx.fp as u64).wrapping_add(192);
			v38 = (((v37 as u64)) as *const u64).read_unaligned();
			if ((v31 < v38)) {
				v43 = v31;
				break 'b5;
			} else {
				v43 = v38;
				break 'b5;
			}
		}
		'b8: {
			v44 = (cx.fp as u64).wrapping_add(232);
			v45 = (((v44 as u64)) as *const u64).read_unaligned();
			if ((v45 < v43)) {
				v48 = (((v44 as u64)) as *const u64).read_unaligned();
				v51 = v48;
				break 'b8;
			} else {
				v51 = v43;
				break 'b8;
			}
		}
		'b13: {
			v52 = (cx.fp as u64).wrapping_add(240);
			v53 = (((v52 as u64)) as *const u64).read_unaligned();
			if ((v53 == v36)) {
				v56 = (((v52 as u64)) as *const u64).read_unaligned();
				if ((v56 < v51)) {
					(((v18 as u64)) as *mut u32).write_unaligned(4u32);
					v61 = (cx.fp as u64).wrapping_add(7940);
					v62 = (cx.fp as u64).wrapping_add(168);
					v63 = (((v62 as u64)) as *const u32).read_unaligned();
					(((v61 as u64)) as *mut u32).write_unaligned(v63);
					v65 = (cx.fp as u64).wrapping_add(7944);
					v66 = (cx.fp as u64).wrapping_add(172);
					v67 = (((v66 as u64)) as *const u32).read_unaligned();
					(((v65 as u64)) as *mut u32).write_unaligned(v67);
					v69 = (cx.fp as u64).wrapping_add(7948);
					v70 = (((v19 as u64)) as *const u32).read_unaligned();
					(((v69 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(128u32).wrapping_sub(1u32).wrapping_shr(7u32 as u32));
					v75 = (cx.fp as u64).wrapping_add(7984);
					v76 = (((v32 as u64)) as *const u64).read_unaligned();
					(((v75 as u64)) as *mut u64).write_unaligned(v76);
					v78 = (cx.fp as u64).wrapping_add(7992);
					v79 = (((v34 as u64)) as *const u64).read_unaligned();
					(((v78 as u64)) as *mut u64).write_unaligned(v79);
					v81 = (cx.fp as u64).wrapping_add(12800);
					core::ptr::copy((v18 as u64) as *const u8, (v81 as u64) as *mut u8, 64);
					return ;
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		}
		v85 = (((v52 as u64)) as *const u64).read_unaligned();
		if ((v85 == v31)) {
			(((v18 as u64)) as *mut u32).write_unaligned(2u32);
			v89 = (cx.fp as u64).wrapping_add(7940);
			v90 = (cx.fp as u64).wrapping_add(160);
			v91 = (((v90 as u64)) as *const u32).read_unaligned();
			(((v89 as u64)) as *mut u32).write_unaligned(v91);
			v93 = (cx.fp as u64).wrapping_add(7944);
			v94 = (cx.fp as u64).wrapping_add(164);
			v95 = (((v94 as u64)) as *const u32).read_unaligned();
			(((v93 as u64)) as *mut u32).write_unaligned(v95);
			v97 = (cx.fp as u64).wrapping_add(7948);
			v98 = (cx.fp as u64).wrapping_add(80);
			v99 = (((v98 as u64)) as *const u32).read_unaligned();
			(((v97 as u64)) as *mut u32).write_unaligned(v99);
			v101 = (cx.fp as u64).wrapping_add(7984);
			v102 = (((v27 as u64)) as *const u64).read_unaligned();
			(((v101 as u64)) as *mut u64).write_unaligned(v102);
			v104 = (cx.fp as u64).wrapping_add(7992);
			v105 = (((v29 as u64)) as *const u64).read_unaligned();
			(((v104 as u64)) as *mut u64).write_unaligned(v105);
			v107 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v107 as u64) as *mut u8, 64);
			return ;
		} else {
			'b20: {
				v110 = (((v52 as u64)) as *const u64).read_unaligned();
				v111 = (((v44 as u64)) as *const u64).read_unaligned();
				if ((v110 == v111)) {
					v114 = (((v44 as u64)) as *const u64).read_unaligned();
					v115 = (((v37 as u64)) as *const u64).read_unaligned();
					if ((v114 < v115)) {
						(((v18 as u64)) as *mut u32).write_unaligned(3u32);
						v120 = (cx.fp as u64).wrapping_add(7940);
						v121 = (cx.fp as u64).wrapping_add(176);
						v122 = (((v121 as u64)) as *const u32).read_unaligned();
						(((v120 as u64)) as *mut u32).write_unaligned(v122);
						v124 = (cx.fp as u64).wrapping_add(7960);
						v125 = (cx.fp as u64).wrapping_add(24);
						v126 = (((v125 as u64)) as *const i64).read_unaligned();
						(((v124 as u64)) as *mut i64).write_unaligned(v126);
						v128 = (cx.fp as u64).wrapping_add(7968);
						v129 = (cx.fp as u64).wrapping_add(32);
						v130 = (((v129 as u64)) as *const i64).read_unaligned();
						(((v128 as u64)) as *mut i64).write_unaligned(v130);
						v132 = (cx.fp as u64).wrapping_add(7976);
						v133 = (cx.fp as u64).wrapping_add(184);
						v134 = (((v133 as u64)) as *const i64).read_unaligned();
						(((v132 as u64)) as *mut i64).write_unaligned(v134);
						v136 = (cx.fp as u64).wrapping_add(7984);
						v137 = (((v44 as u64)) as *const u64).read_unaligned();
						(((v136 as u64)) as *mut u64).write_unaligned(v137);
						v139 = (cx.fp as u64).wrapping_add(12800);
						core::ptr::copy((v18 as u64) as *const u8, (v139 as u64) as *mut u8, 64);
						return ;
					} else {
						break 'b20;
					}
				} else {
					break 'b20;
				}
			}
			(((v18 as u64)) as *mut u32).write_unaligned(1u32);
			v144 = (cx.fp as u64).wrapping_add(7940);
			v145 = (cx.fp as u64).wrapping_add(160);
			v146 = (((v145 as u64)) as *const u32).read_unaligned();
			(((v144 as u64)) as *mut u32).write_unaligned(v146);
			v148 = (cx.fp as u64).wrapping_add(7984);
			v149 = (((v37 as u64)) as *const u64).read_unaligned();
			(((v148 as u64)) as *mut u64).write_unaligned(v149);
			v151 = (cx.fp as u64).wrapping_add(12800);
			core::ptr::copy((v18 as u64) as *const u8, (v151 as u64) as *mut u8, 64);
			return ;
		}
	}
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iecc22caaf0f2f552(cx: Cx) {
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
	i6db14ed686e59b9c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `drop_parts_header_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieccf920158352422(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v80: R<2>;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v109: R<2>;
	let mut v112: u32;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v58 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v48) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v80 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v85 = (((v76.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v86 = cge_r(v80, splat(v85 as u32));
			v87 = v86;
			v88 = bic_r(v5, v87);
			v89 = any(&v88);
			if v89 {
				'b8: {
					v92 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v93 = (v92 != 0u32);
					if v93 {
						v108 = splat(if v93 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v104 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v106 = bsl_r(v88, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
						v108 = v106;
						break 'b8;
					}
				}
				v109 = bsl_r(v88, v108, v86);
				v96 = v109;
				break 'b7;
			} else {
				v96 = v86;
				break 'b7;
			}
		}
		v97 = v96;
		v98 = and_r(v5, v97);
		v99 = bic_r(v5, v98);
		v100 = any(&v99);
		if v100 {
			v112 = (((v69.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			if ((((v112.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v118 = v66.wrapping_add(8u64);
				v119 = (((v118 as u64)) as *const u32).read_unaligned();
				v120 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, v119);
				v122 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v124 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, ((v122 as u32)));
				i49d3670a81770050(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v120, v124);
				v126 = (((v118 as u64)) as *const u32).read_unaligned();
				v127 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v50, v126);
				v128 = (((v118 as u64)) as *const u32).read_unaligned();
				v129 = i743c6535af34b353(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v57, v128);
				v131 = (((v129.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				if696b246a1d95bf0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v99, v127, v131);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `delta_start`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iecd15d15f85220a2(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v6: R<2>;
	let mut v9: R<2>;
	let mut v13: u32;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v31: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<4>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b4: {
		v6 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v13 = 0u32;
		v15 = (l64(a0)[first(&v6) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v6, v17);
		v19 = any(&v18);
		if v19 {
			(v26, v27, v28, v29, v30) = (v6, a1, splat(0u32 as u32), splat(v13 as u32), v9);
			'l3: loop {
				'b9: {
					v31 = any(&v26);
					if v31 {
						v37 = cne_r(v27, splat(4294967295u32 as u32));
						v38 = and_r(v26, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v42 = ib422d85650ff4e46(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v38, a0, v27);
								v44 = lda_u32(add64(v42, splat64(328u64 as u64)), v38);
								v47 = ceq_r(ceq_r(v44, splat(810440018u32 as u32)), R([vdupq_n_u32(0); 2]));
								v48 = and_r(v38, v47);
								v49 = any(&v48);
								if v49 {
									v52 = i4862526078395e82(Cx { fp: cx.fp.wrapping_add(7168), ..cx }, v48, v42);
									v54 = bsl_r(v48, add_r(v28, v52), v29);
									v55 = orr_r(v30, v48);
									(v58, v59) = (v55, v54);
									break 'b12;
								} else {
									(v58, v59) = (v30, v29);
									break 'b12;
								}
							}
							v60 = bic_r(v38, v58);
							v61 = any(&v60);
							if v61 {
								v64 = lda_u32(add64(v42, splat64(336u64 as u64)), v60);
								v66 = lda_u32(add64(v42, splat64(332u64 as u64)), v60);
								v68 = clt_r(v64, v66);
								v69 = bic_r(v60, v68);
								v72 = bsl_r(v60, add_r(v28, bsl_r(v69, v66, v64)), v28);
								v74 = lda_u32(add64(v42, splat64(64u64 as u64)), v60);
								v75 = ceq_r(v74, splat(809911634u32 as u32));
								v76 = v75;
								v77 = and_r(v60, v76);
								v79 = lda_u32(add64(v42, splat64(68u64 as u64)), v77);
								v82 = and_r(v75, cgt_r(v79, splat(0u32 as u32)));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v82);
								v86 = lda_u32(add64(v42, splat64(72u64 as u64)), v83);
								v88 = bsl_r(v60, bsl_r(v84, splat(4294967295u32 as u32), v86), v27);
								(v26, v27, v28, v29, v30) = (v60, v88, v72, v59, v58);
								continue 'l3;
							} else {
								(v26, v27, v28, v29, v30) = (v60, v27, v28, v59, v58);
								continue 'l3;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v33 = bic_r(v6, v30);
				v34 = bsl_r(v33, v28, v29);
				v24 = v34;
				break 'b4;
			}
		} else {
			v22 = i61a312b7cf614c6d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v6, v15, a1);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `k0_pass_clear_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iecdaf6492755d1d5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v67: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v116: u32;
	let mut v118: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v121: R<2>;
	let mut v123: u64;
	let mut v124: u32;
	let mut v131: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v139: u32;
	let mut v142: u32;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v156: R<2>;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v185: u64;
	let mut v186: u32;
	let mut v187: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v191: u32;
	let mut v193: R<2>;
	let mut v199: u32;
	let mut v205: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v209: u32;
	let mut v211: u32;
	let mut v213: u32;
	let mut v216: u32;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: bool;
	let mut v222: u64;
	let mut v223: u32;
	let mut v224: u64;
	let mut v225: u32;
	let mut v226: u64;
	let mut v228: u32;
	let mut v230: R<2>;
	let mut v236: u32;
	let mut v242: u32;
	let mut v243: u64;
	let mut v245: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v250: u32;
	let mut v253: u32;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v259: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v262: u32;
	let mut v263: u64;
	let mut v265: u32;
	let mut v267: R<2>;
	let mut v273: u32;
	let mut v279: u32;
	let mut v280: u64;
	let mut v282: u32;
	let mut v283: u32;
	let mut v285: u32;
	let mut v287: u32;
	let mut v290: u32;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v296: u64;
	let mut v297: u32;
	let mut v298: u64;
	let mut v299: u32;
	let mut v300: u64;
	let mut v302: u32;
	let mut v304: R<2>;
	let mut v310: u32;
	let mut v316: u32;
	let mut v317: u64;
	let mut v319: u32;
	let mut v320: u32;
	let mut v322: u32;
	let mut v324: u32;
	let mut v327: u32;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v333: u64;
	let mut v334: u32;
	let mut v335: u64;
	let mut v336: u32;
	let mut v337: u64;
	let mut v339: u32;
	let mut v341: R<2>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: u64;
	let mut v356: u32;
	let mut v357: u32;
	let mut v359: u32;
	let mut v361: u32;
	let mut v364: u32;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: bool;
	let mut v370: u64;
	let mut v371: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v376: u32;
	let mut v378: R<2>;
	let mut v384: u32;
	let mut v390: u32;
	let mut v391: u64;
	let mut v393: u32;
	let mut v394: u32;
	let mut v396: u32;
	let mut v398: u32;
	let mut v401: u32;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v407: u64;
	let mut v408: u32;
	let mut v409: u64;
	let mut v410: u32;
	let mut v411: u64;
	let mut v413: u32;
	let mut v415: R<2>;
	let mut v421: u32;
	let mut v427: u32;
	let mut v428: u64;
	let mut v430: u32;
	let mut v431: u32;
	let mut v433: u32;
	let mut v435: u32;
	let mut v438: u32;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v444: u64;
	let mut v445: u32;
	let mut v446: u64;
	let mut v447: u32;
	let mut v448: u64;
	let mut v450: u32;
	let mut v452: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (cx.fp as u64).wrapping_add(7936);
	v65 = (cx.fp as u64).wrapping_add(13568);
	i0481b8215dde34d6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v67 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v67 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	core::ptr::copy((v65 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v70 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, a27);
	if ((v70 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v74 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v14, a5, a3, v70);
			v78 = a1.wrapping_add((((v70.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v81 = a2.wrapping_add(((v70.wrapping_mul(v62) as u64)));
			v87 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v88 = a4.wrapping_add(v87);
			v89 = a5.wrapping_add(v87);
			v92 = add_r(splat(a27.wrapping_sub(v74).wrapping_mul(8u32) as u32), a28);
			v97 = (((v88.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v92, splat(v97 as u32));
			v99 = v98;
			v100 = bic_r(v14, v99);
			v101 = any(&v100);
			if v101 {
				'b8: {
					v104 = (((v89.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v105 = (v104 != 0u32);
					if v105 {
						v120 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v116 = (((v89.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v118 = bsl_r(v100, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
						v120 = v118;
						break 'b8;
					}
				}
				v121 = bsl_r(v100, v120, v98);
				v108 = v121;
				break 'b7;
			} else {
				v108 = v98;
				break 'b7;
			}
		}
		v109 = v108;
		v110 = and_r(v14, v109);
		v111 = bic_r(v14, v110);
		v112 = any(&v111);
		if v112 {
			'b13: {
				v123 = v81.wrapping_add(20u64);
				v124 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v124.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v131 = (((v78.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v132 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v131);
					v134 = (((v132.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v135 = 320u32.wrapping_add(v134);
					v137 = (((v132.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v139 = v135.wrapping_sub(v137).checked_div(4u32).unwrap_or(0);
					v142 = v139;
					break 'b13;
				} else {
					v142 = 0u32;
					break 'b13;
				}
			}
			'b16: {
				v144 = clt_r(v92, splat(v142 as u32));
				v145 = and_r(v111, v144);
				v146 = any(&v145);
				if v146 {
					v148 = v78.wrapping_add(16u64);
					v149 = (((v148 as u64)) as *const u32).read_unaligned();
					v150 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v149);
					v151 = (((v148 as u64)) as *const u32).read_unaligned();
					v152 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v145, v64, v151);
					v154 = (((v152.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v156 = add_r(splat(v154 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v156); stj_u32(v145, splat(0u32 as u32), |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b19: {
				v162 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v162.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
					v168 = (((v78.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v169 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v168);
					v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v172 = 320u32.wrapping_add(v171);
					v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
					v179 = v176;
					break 'b19;
				} else {
					v179 = 0u32;
					break 'b19;
				}
			}
			'b22: {
				v181 = clt_r(v92, splat(v179 as u32));
				v182 = and_r(v111, v181);
				v183 = any(&v182);
				if v183 {
					v185 = v78.wrapping_add(20u64);
					v186 = (((v185 as u64)) as *const u32).read_unaligned();
					v187 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v186);
					v188 = (((v185 as u64)) as *const u32).read_unaligned();
					v189 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v182, v64, v188);
					v191 = (((v189.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v193 = add_r(splat(v191 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v193); stj_u32(v182, splat(0u32 as u32), |j| ((0u64.wrapping_add((v187 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b22;
				} else {
					break 'b22;
				}
			}
			'b25: {
				v199 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v199.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
					v205 = (((v78.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
					v206 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v205);
					v208 = (((v206.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v209 = 320u32.wrapping_add(v208);
					v211 = (((v206.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v213 = v209.wrapping_sub(v211).checked_div(4u32).unwrap_or(0);
					v216 = v213;
					break 'b25;
				} else {
					v216 = 0u32;
					break 'b25;
				}
			}
			'b28: {
				v218 = clt_r(v92, splat(v216 as u32));
				v219 = and_r(v111, v218);
				v220 = any(&v219);
				if v220 {
					v222 = v78.wrapping_add(24u64);
					v223 = (((v222 as u64)) as *const u32).read_unaligned();
					v224 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v223);
					v225 = (((v222 as u64)) as *const u32).read_unaligned();
					v226 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v219, v64, v225);
					v228 = (((v226.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v230 = add_r(splat(v228 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v230); stj_u32(v219, splat(0u32 as u32), |j| ((0u64.wrapping_add((v224 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b28;
				} else {
					break 'b28;
				}
			}
			'b31: {
				v236 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v236.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
					v242 = (((v78.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
					v243 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v242);
					v245 = (((v243.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v246 = 320u32.wrapping_add(v245);
					v248 = (((v243.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v250 = v246.wrapping_sub(v248).checked_div(4u32).unwrap_or(0);
					v253 = v250;
					break 'b31;
				} else {
					v253 = 0u32;
					break 'b31;
				}
			}
			'b34: {
				v255 = clt_r(v92, splat(v253 as u32));
				v256 = and_r(v111, v255);
				v257 = any(&v256);
				if v257 {
					v259 = v78.wrapping_add(28u64);
					v260 = (((v259 as u64)) as *const u32).read_unaligned();
					v261 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v260);
					v262 = (((v259 as u64)) as *const u32).read_unaligned();
					v263 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v256, v64, v262);
					v265 = (((v263.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v267 = add_r(splat(v265 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v267); stj_u32(v256, splat(0u32 as u32), |j| ((0u64.wrapping_add((v261 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b34;
				} else {
					break 'b34;
				}
			}
			'b37: {
				v273 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v273.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
					v279 = (((v78.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v280 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v279);
					v282 = (((v280.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v283 = 320u32.wrapping_add(v282);
					v285 = (((v280.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v287 = v283.wrapping_sub(v285).checked_div(4u32).unwrap_or(0);
					v290 = v287;
					break 'b37;
				} else {
					v290 = 0u32;
					break 'b37;
				}
			}
			'b40: {
				v292 = clt_r(v92, splat(v290 as u32));
				v293 = and_r(v111, v292);
				v294 = any(&v293);
				if v294 {
					v296 = v78.wrapping_add(32u64);
					v297 = (((v296 as u64)) as *const u32).read_unaligned();
					v298 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v297);
					v299 = (((v296 as u64)) as *const u32).read_unaligned();
					v300 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v293, v64, v299);
					v302 = (((v300.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v304 = add_r(splat(v302 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v304); stj_u32(v293, splat(0u32 as u32), |j| ((0u64.wrapping_add((v298 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b40;
				} else {
					break 'b40;
				}
			}
			'b43: {
				v310 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v310.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
					v316 = (((v78.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
					v317 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v316);
					v319 = (((v317.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v320 = 320u32.wrapping_add(v319);
					v322 = (((v317.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v324 = v320.wrapping_sub(v322).checked_div(4u32).unwrap_or(0);
					v327 = v324;
					break 'b43;
				} else {
					v327 = 0u32;
					break 'b43;
				}
			}
			'b46: {
				v329 = clt_r(v92, splat(v327 as u32));
				v330 = and_r(v111, v329);
				v331 = any(&v330);
				if v331 {
					v333 = v78.wrapping_add(36u64);
					v334 = (((v333 as u64)) as *const u32).read_unaligned();
					v335 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v334);
					v336 = (((v333 as u64)) as *const u32).read_unaligned();
					v337 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v330, v64, v336);
					v339 = (((v337.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v341 = add_r(splat(v339 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v341); stj_u32(v330, splat(0u32 as u32), |j| ((0u64.wrapping_add((v335 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b46;
				} else {
					break 'b46;
				}
			}
			'b49: {
				v347 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v347.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
					v353 = (((v78.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v354 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v353);
					v356 = (((v354.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v357 = 320u32.wrapping_add(v356);
					v359 = (((v354.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v361 = v357.wrapping_sub(v359).checked_div(4u32).unwrap_or(0);
					v364 = v361;
					break 'b49;
				} else {
					v364 = 0u32;
					break 'b49;
				}
			}
			'b52: {
				v366 = clt_r(v92, splat(v364 as u32));
				v367 = and_r(v111, v366);
				v368 = any(&v367);
				if v368 {
					v370 = v78.wrapping_add(40u64);
					v371 = (((v370 as u64)) as *const u32).read_unaligned();
					v372 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v371);
					v373 = (((v370 as u64)) as *const u32).read_unaligned();
					v374 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v367, v64, v373);
					v376 = (((v374.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v378 = add_r(splat(v376 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v378); stj_u32(v367, splat(0u32 as u32), |j| ((0u64.wrapping_add((v372 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b52;
				} else {
					break 'b52;
				}
			}
			'b55: {
				v384 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v384.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
					v390 = (((v78.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v391 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v390);
					v393 = (((v391.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v394 = 320u32.wrapping_add(v393);
					v396 = (((v391.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v398 = v394.wrapping_sub(v396).checked_div(4u32).unwrap_or(0);
					v401 = v398;
					break 'b55;
				} else {
					v401 = 0u32;
					break 'b55;
				}
			}
			'b58: {
				v403 = clt_r(v92, splat(v401 as u32));
				v404 = and_r(v111, v403);
				v405 = any(&v404);
				if v405 {
					v407 = v78.wrapping_add(44u64);
					v408 = (((v407 as u64)) as *const u32).read_unaligned();
					v409 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v408);
					v410 = (((v407 as u64)) as *const u32).read_unaligned();
					v411 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v404, v64, v410);
					v413 = (((v411.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v415 = add_r(splat(v413 as u32), mul_r(splat(4u32 as u32), v92));
					{ let i = words2(v415); stj_u32(v404, splat(0u32 as u32), |j| ((0u64.wrapping_add((v409 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b58;
				} else {
					break 'b58;
				}
			}
			'b61: {
				v421 = (((v123 as u64)) as *const u32).read_unaligned();
				if ((((v421.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
					v427 = (((v78.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v428 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v64, v427);
					v430 = (((v428.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v431 = 320u32.wrapping_add(v430);
					v433 = (((v428.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v435 = v431.wrapping_sub(v433).checked_div(4u32).unwrap_or(0);
					v438 = v435;
					break 'b61;
				} else {
					v438 = 0u32;
					break 'b61;
				}
			}
			v440 = clt_r(v92, splat(v438 as u32));
			v441 = and_r(v111, v440);
			v442 = any(&v441);
			if v442 {
				v444 = v78.wrapping_add(48u64);
				v445 = (((v444 as u64)) as *const u32).read_unaligned();
				v446 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v64, v445);
				v447 = (((v444 as u64)) as *const u32).read_unaligned();
				v448 = i0d0a986972a1ace4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v441, v64, v447);
				v450 = (((v448.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v452 = add_r(splat(v450 as u32), mul_r(splat(4u32 as u32), v92));
				{ let i = words2(v452); stj_u32(v441, splat(0u32 as u32), |j| ((0u64.wrapping_add((v446 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `po_key`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ied01ebff30187da6(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v13 = clt_r(a2, splat(64u32 as u32));
		v14 = and_r(v0, v13);
		v15 = bic_r(v0, v13);
		v16 = any(&v14);
		if v16 {
			v19 = lda_u64(add64(a1, splat64(16u64 as u64)), v14);
			v21 = lda_u32(add64(a1, splat64(56u64 as u64)), v14);
			v22 = add_r(v21, splat(1704u32 as u32));
			v27 = lda_u32(add64(v19, cat_w(add_r(v22, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v14);
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat(v9 as u32);
			break 'b3;
		}
	}
	'b6: {
		v31 = any(&v15);
		if v31 {
			v34 = lda_u64(add64(a1, splat64(24u64 as u64)), v15);
			v36 = lda_u64(add64(a1, splat64(32u64 as u64)), v15);
			v37 = i005094c82ed4f19b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v15, a0, v34, v36, a2);
			v38 = bsl_r(v15, v37, v30);
			v41 = v38;
			break 'b6;
		} else {
			v41 = v30;
			break 'b6;
		}
	}
	return v41;
}

/// `merge_place_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ied1180172f657760(cx: Cx) {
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
	i5785eb7e90c109dd(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `k0_shape`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn ieda3889dffb710d5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v24: u32;
	let mut v40: u32;
	let mut v43: u32;
	let mut v72: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v67: u32;
	let mut v69: u32;
	let mut v73: bool;
	let mut v78: u64;
	let mut v79: u32;
	let mut v82: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v89: u32;
	let mut v91: u32;
	let mut v97: u32;
	let mut v98: bool;
	let mut v129: R<2>;
	let mut v100: bool;
	let mut v103: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u64;
	let mut v108: u32;
	let mut v113: u32;
	let mut v134: u32;
	let mut v132: u32;
	let mut v140: R<2>;
	let mut v141: u32;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v145: u64;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<4>;
	let mut v169: R<4>;
	let mut v170: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v172: R<2>;
	let mut v173: R<4>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: bool;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v194: u64;
	let mut v195: u64;
	let mut v196: u64;
	let mut v197: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v303: u64;
	let mut v304: i64;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: i64;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: u64;
	let mut v314: i64;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<2>;
	let mut v318: i64;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v218: u64;
	let mut v219: u64;
	let mut v220: u64;
	let mut v221: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v230: R<2>;
	let mut v231: bool;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<4>;
	let mut v238: R<4>;
	let mut v337: R<2>;
	let mut v338: bool;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v340: u64;
	let mut v341: u64;
	let mut v342: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v291: u64;
	let mut v292: u64;
	let mut v293: R<2>;
	let mut v294: u64;
	let mut v295: u64;
	let mut v296: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v348: bool;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: bool;
	let mut v353: R<2>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v260: u64;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v267: R<4>;
	let mut v270: R<4>;
	let mut v358: R<2>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v350: R<2>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v366: u64;
	let mut v367: u64;
	let mut v368: u64;
	let mut v369: R<2>;
	let mut v371: R<2>;
	let mut v374: R<2>;
	let mut v379: R<2>;
	let mut v382: R<2>;
	let mut v277: u64;
	let mut v279: R<2>;
	let mut v282: R<2>;
	let mut v284: R<4>;
	let mut v287: R<4>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v289: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: bool;
	let mut v395: R<2>;
	let mut v400: i64;
	let mut v401: i64;
	let mut v403: u64;
	let mut v405: R<2>;
	let mut v408: R<2>;
	let mut v409: R<4>;
	let mut v396: R<2>;
	let mut v397: bool;
	let mut v415: R<2>;
	let mut v417: u64;
	let mut v418: u64;
	let mut v419: R<2>;
	let mut v420: u64;
	let mut v421: u64;
	let mut v422: R<2>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	'b4: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 2]);
		v24 = 0u32;
		v40 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v40 > 0u32)) {
			v43 = v40;
			'l3: loop {
				v44 = a0.wrapping_add(272u64);
				v45 = (((v44 as u64)) as *const u64).read_unaligned();
				v46 = a0.wrapping_add(280u64);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v50 = 436u32.wrapping_add(4u32.wrapping_mul(v47.wrapping_add(1u32)));
				v51 = (((v44 as u64)) as *const u64).read_unaligned();
				v52 = (((v46 as u64)) as *const u32).read_unaligned();
				v57 = (((v51.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v52)) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v50.wrapping_add(36u32.wrapping_mul(v57));
				v60 = v43.wrapping_sub(1u32);
				v61 = 2u32.wrapping_mul(v60);
				v67 = (((v45.wrapping_add(((v59.wrapping_add(4u32.wrapping_mul(v61.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v69 = (((a0.wrapping_add(288u64) as u64)) as *const u32).read_unaligned();
				if ((v67 != v69)) {
					v72 = 4294967295u32;
					break 'b4;
				} else {
					v78 = (((v44 as u64)) as *const u64).read_unaligned();
					v79 = (((v46 as u64)) as *const u32).read_unaligned();
					v82 = 436u32.wrapping_add(4u32.wrapping_mul(v79.wrapping_add(1u32)));
					v83 = (((v44 as u64)) as *const u64).read_unaligned();
					v84 = (((v46 as u64)) as *const u32).read_unaligned();
					v89 = (((v83.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v84)) as u64))) as u64)) as *const u32).read_unaligned();
					v91 = v82.wrapping_add(36u32.wrapping_mul(v89));
					v97 = (((v78.wrapping_add(((v91.wrapping_add(4u32.wrapping_mul(v61.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v98 = ia4633d48b28a70d2(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v97);
					if v98 {
						v100 = any(&v3);
						if v100 {
							if v100 {
								if ((v60 > 0u32)) {
									v43 = v60;
									continue 'l3;
								} else {
									v72 = 4294967295u32;
									break 'b4;
								}
							} else {
								v72 = 4294967295u32;
								break 'b4;
							}
						} else {
							v72 = 4294967295u32;
							break 'b4;
						}
					} else {
						v103 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
						v104 = a0.wrapping_add(8u64);
						v105 = (((v104 as u64)) as *const u64).read_unaligned();
						v106 = a0.wrapping_add(40u64);
						v107 = (((v104 as u64)) as *const u64).read_unaligned();
						v108 = ie9d144d0429d4f4f(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v3, v105, v106, v107, v97);
						v113 = (((v103.wrapping_add(((336u32.wrapping_add(4u32.wrapping_mul(v108)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((((v113 & 65535u32)) == 21u32)) {
							v72 = v97;
							break 'b4;
						} else {
							v72 = 4294967295u32;
							break 'b4;
						}
					}
				}
			}
		} else {
			v72 = 4294967295u32;
			break 'b4;
		}
	}
	'b13: {
		v73 = any(&v3);
		if v73 {
			'b18: {
				if ((v72 == 4294967295u32)) {
					v134 = 4294967295u32;
					break 'b18;
				} else {
					v132 = i66cf2614b8faf144(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v3, a0, v72, 26u32);
					v134 = v132;
					break 'b18;
				}
			}
			'b25: {
				if ((v134 == 4294967295u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v140, v141, v142) = (v10, 14u32, v3);
					break 'b25;
				} else {
					(v140, v141, v142) = (v3, v24, v10);
					break 'b25;
				}
			}
			v143 = any(&v140);
			if v143 {
				v145 = (cx.fp as u64).wrapping_add(1536);
				v146 = i19f2e19c13fa29ba(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v140, splat64(a0 as u64), splat(v134 as u32), splat64(v145 as u64), splat64(a3 as u64));
				v148 = cne_r(v146, splat(4294967295u32 as u32));
				v149 = and_r(v140, v148);
				v150 = bsl_r(v149, v146, splat(v141 as u32));
				v151 = orr_r(v142, v149);
				v152 = bic_r(v140, v151);
				v153 = any(&v152);
				if v153 {
					v156 = a0.wrapping_add(8u64);
					v157 = (((v156 as u64)) as *const u64).read_unaligned();
					v158 = a0.wrapping_add(40u64);
					v159 = (((v156 as u64)) as *const u64).read_unaligned();
					v160 = i2313f3cc6a26cdaf(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v152, splat64(v157 as u64), splat64(v158 as u64), splat64(v159 as u64), splat(a2 as u32));
					(v163, v164, v165, v166, v167, v168, v169) = (v152, v160, v151, v150, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l30: loop {
						'b35: {
							v170 = any(&v163);
							if v170 {
								v181 = cne_r(v164, splat(4294967295u32 as u32));
								v182 = and_r(v163, v181);
								v183 = any(&v182);
								if v183 {
									'b40: {
										v186 = icb9f8b8c3bc5dff6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v182, splat64(a0 as u64), v164);
										v187 = ceq_r(v186, R([vdupq_n_u32(0); 2]));
										v188 = v187;
										v189 = bic_r(v182, v188);
										v190 = any(&v189);
										if v190 {
											v194 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
											v195 = (((v156 as u64)) as *const u64).read_unaligned();
											v196 = (((v156 as u64)) as *const u64).read_unaligned();
											v197 = i35442d3e9788e8d6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v189, splat64(v195 as u64), splat64(v158 as u64), splat64(v196 as u64), v164);
											v199 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v197));
											v202 = ld_u32((0u64.wrapping_add((v194 as u64))) as *const u8, ix_on(v189, v199), 1);
											v207 = bsl_r(v189, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v202, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v187);
											v210 = v207;
											break 'b40;
										} else {
											v210 = v187;
											break 'b40;
										}
									}
									'b48: {
										v211 = v210;
										v212 = and_r(v182, v211);
										v213 = bic_r(v182, v212);
										v214 = bic_r(v213, v165);
										v215 = any(&v214);
										if v215 {
											'b51: {
												v218 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
												v219 = (((v156 as u64)) as *const u64).read_unaligned();
												v220 = (((v156 as u64)) as *const u64).read_unaligned();
												v221 = i35442d3e9788e8d6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v214, splat64(v219 as u64), splat64(v158 as u64), splat64(v220 as u64), v164);
												v223 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v221));
												v226 = ld_u32((0u64.wrapping_add((v218 as u64))) as *const u8, ix_on(v214, v223), 1);
												v229 = cne_r(and_r(v226, splat(65535u32 as u32)), splat(41u32 as u32));
												v230 = and_r(v214, v229);
												v231 = any(&v230);
												if v231 {
													(((a3 as u64)) as *mut u32).write_unaligned(a2);
													v243 = bsl_r(v230, splat(15u32 as u32), v166);
													v244 = orr_r(v165, v230);
													(v247, v248) = (v244, v243);
													break 'b51;
												} else {
													(v247, v248) = (v165, v166);
													break 'b51;
												}
											}
											v249 = bic_r(v214, v212);
											v250 = bic_r(v249, v247);
											v251 = any(&v250);
											if v251 {
												'b64: {
													v254 = ceq_r(v167, splat(0u32 as u32));
													v255 = and_r(v250, v254);
													v256 = any(&v255);
													if v256 {
														v260 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
														v262 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v164));
														v265 = ld_u32((0u64.wrapping_add((v260 as u64))) as *const u8, ix_on(v255, v262), 1);
														v267 = bsl_w(v255, cat_w(v265, R([vdupq_n_u32(0); 2])), v168);
														v270 = v267;
														break 'b64;
													} else {
														v270 = v168;
														break 'b64;
													}
												}
												'b70: {
													v272 = ceq_r(v167, splat(1u32 as u32));
													v273 = and_r(v250, v272);
													v274 = any(&v273);
													if v274 {
														v277 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
														v279 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v164));
														v282 = ld_u32((0u64.wrapping_add((v277 as u64))) as *const u8, ix_on(v273, v279), 1);
														v284 = bsl_w(v273, cat_w(v282, R([vdupq_n_u32(0); 2])), v169);
														v287 = v284;
														break 'b70;
													} else {
														v287 = v169;
														break 'b70;
													}
												}
												v289 = bsl_r(v250, add_r(v167, splat(1u32 as u32)), v167);
												(v234, v235, v236, v237, v238) = (v247, v248, v289, v270, v287);
												break 'b48;
											} else {
												(v234, v235, v236, v237, v238) = (v247, v248, v167, v168, v169);
												break 'b48;
											}
										} else {
											(v234, v235, v236, v237, v238) = (v165, v166, v167, v168, v169);
											break 'b48;
										}
									}
									v239 = bic_r(v182, v234);
									v240 = any(&v239);
									if v240 {
										v291 = (((v156 as u64)) as *const u64).read_unaligned();
										v292 = (((v156 as u64)) as *const u64).read_unaligned();
										v293 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v239, splat64(v291 as u64), splat64(v158 as u64), splat64(v292 as u64), v164);
										v294 = (((v156 as u64)) as *const u64).read_unaligned();
										v295 = (((v156 as u64)) as *const u64).read_unaligned();
										v296 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v239, splat64(v294 as u64), splat64(v158 as u64), splat64(v295 as u64), splat(a2 as u32));
										v298 = clt_r(v293, v296);
										v299 = bic_r(v239, v298);
										v300 = bsl_r(v299, splat(4294967295u32 as u32), v293);
										(v163, v164, v165, v166, v167, v168, v169) = (v239, v300, v234, v235, v236, v237, v238);
										continue 'l30;
									} else {
										(v172, v173, v174, v175, v176) = (v234, v238, v236, v235, v237);
										break 'b35;
									}
								} else {
									(v172, v173, v174, v175, v176) = (v165, v169, v167, v166, v168);
									break 'b35;
								}
							} else {
								(v172, v173, v174, v175, v176) = (v165, v169, v167, v166, v168);
								break 'b35;
							}
						}
						v177 = bic_r(v152, v172);
						v178 = any(&v177);
						if v178 {
							'b45: {
								v303 = a0.wrapping_add(232u64);
								v304 = (((v303 as u64)) as *const i64).read_unaligned();
								v305 = eq64(v173, splat64(v304 as u64));
								v306 = v305;
								v307 = and_r(v177, v306);
								v308 = (((base_on(&v307, (v303 as u64)) as u64)) as *const i64).read_unaligned();
								v310 = and_r(v305, splat(if ((v308 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v312 = and_r(v310, ceq_r(v174, splat(3u32 as u32)));
								v313 = a0.wrapping_add(240u64);
								v314 = (((v313 as u64)) as *const i64).read_unaligned();
								v315 = eq64(v173, splat64(v314 as u64));
								v316 = v315;
								v317 = and_r(v177, v316);
								v318 = (((base_on(&v317, (v313 as u64)) as u64)) as *const i64).read_unaligned();
								v320 = and_r(v315, splat(if ((v318 != (0i64 as i64))) { u32::MAX } else { 0 }));
								v321 = clt_r(v174, splat(3u32 as u32));
								v325 = orr_r(v321, ceq_r(orr_r(v312, v320), R([vdupq_n_u32(0); 2])));
								v326 = and_r(v177, v325);
								v327 = any(&v326);
								if v327 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v331 = bsl_r(v326, splat(15u32 as u32), v175);
									v332 = orr_r(v172, v326);
									(v335, v336) = (v332, v331);
									break 'b45;
								} else {
									(v335, v336) = (v172, v175);
									break 'b45;
								}
							}
							v337 = bic_r(v177, v335);
							v338 = any(&v337);
							if v338 {
								v340 = (((v156 as u64)) as *const u64).read_unaligned();
								v341 = (((v156 as u64)) as *const u64).read_unaligned();
								v342 = i2313f3cc6a26cdaf(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v337, splat64(v340 as u64), splat64(v158 as u64), splat64(v341 as u64), splat(a2 as u32));
								(v345, v346, v347) = (v337, v342, splat(0u32 as u32));
								'l54: loop {
									'b63: {
										v348 = any(&v345);
										if v348 {
											v353 = cne_r(v346, splat(4294967295u32 as u32));
											v354 = and_r(v345, v353);
											v355 = any(&v354);
											if v355 {
												'b69: {
													v358 = icb9f8b8c3bc5dff6(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v354, splat64(a0 as u64), v346);
													v359 = ceq_r(v358, R([vdupq_n_u32(0); 2]));
													v360 = v359;
													v361 = bic_r(v354, v360);
													v362 = any(&v361);
													if v362 {
														v366 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
														v367 = (((v156 as u64)) as *const u64).read_unaligned();
														v368 = (((v156 as u64)) as *const u64).read_unaligned();
														v369 = i35442d3e9788e8d6(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v361, splat64(v367 as u64), splat64(v158 as u64), splat64(v368 as u64), v346);
														v371 = add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v369));
														v374 = ld_u32((0u64.wrapping_add((v366 as u64))) as *const u8, ix_on(v361, v371), 1);
														v379 = bsl_r(v361, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v374, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v359);
														v382 = v379;
														break 'b69;
													} else {
														v382 = v359;
														break 'b69;
													}
												}
												'b75: {
													v383 = v382;
													v384 = and_r(v354, v383);
													v385 = bic_r(v354, v384);
													v386 = bic_r(v385, v335);
													v387 = any(&v386);
													if v387 {
														'b76: {
															v390 = cge_r(v347, splat(2u32 as u32));
															v391 = and_r(v386, v390);
															v392 = any(&v391);
															if v392 {
																v400 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
																v401 = (((v145 as u64)) as *const i64).read_unaligned();
																v403 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
																v405 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v346));
																v408 = ld_u32((0u64.wrapping_add((v403 as u64))) as *const u8, ix_on(v391, v405), 1);
																v409 = cat_w(v408, R([vdupq_n_u32(0); 2]));
																i85b203b3ecd09b79(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v391, splat64(a1 as u64), 8u32, splat64(v400 as u64), splat64(v401 as u64), v176, v173, v409, splat64(((a2 as i64)) as u64));
																break 'b76;
															} else {
																break 'b76;
															}
														}
														v415 = bsl_r(v386, add_r(v347, splat(1u32 as u32)), v347);
														v395 = v415;
														break 'b75;
													} else {
														v395 = v347;
														break 'b75;
													}
												}
												v396 = bic_r(v354, v335);
												v397 = any(&v396);
												if v397 {
													v417 = (((v156 as u64)) as *const u64).read_unaligned();
													v418 = (((v156 as u64)) as *const u64).read_unaligned();
													v419 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v396, splat64(v417 as u64), splat64(v158 as u64), splat64(v418 as u64), v346);
													v420 = (((v156 as u64)) as *const u64).read_unaligned();
													v421 = (((v156 as u64)) as *const u64).read_unaligned();
													v422 = i491980d904e1cfd7(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v396, splat64(v420 as u64), splat64(v158 as u64), splat64(v421 as u64), splat(a2 as u32));
													v424 = clt_r(v419, v422);
													v425 = bic_r(v396, v424);
													v426 = bsl_r(v425, splat(4294967295u32 as u32), v419);
													(v345, v346, v347) = (v396, v426, v395);
													continue 'l54;
												} else {
													break 'b63;
												}
											} else {
												break 'b63;
											}
										} else {
											break 'b63;
										}
									}
									v350 = bsl_r(v337, splat(4294967295u32 as u32), v336);
									v129 = v350;
									break 'b13;
								}
							} else {
								v129 = v336;
								break 'b13;
							}
						} else {
							v129 = v175;
							break 'b13;
						}
					}
				} else {
					v129 = v150;
					break 'b13;
				}
			} else {
				v129 = splat(v141 as u32);
				break 'b13;
			}
		} else {
			v129 = splat(v24 as u32);
			break 'b13;
		}
	}
	return v129;
}

/// `state_owner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iedf897a987b56c20(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v9: u32;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v29: R<2>;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v39: u32;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v40: R<2>;
	'b4: {
		v0 = k;
		v4 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, v4, v9);
			'l3: loop {
				'b9: {
					v15 = (cx.fp as u64).wrapping_add(8960);
					i52a6df75ff574d7e(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v0, a0, v12);
					v17 = (cx.fp as u64).wrapping_add(20992);
					core::ptr::copy((v17 as u64) as *const u8, (v15 as u64) as *mut u8, 80);
					v20 = (((v15.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v22 = (((v15.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
					v24 = (((v15.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					if ((a2 >= v20)) {
						'b10: {
							if ((a2 < v22)) {
								v39 = v12;
								break 'b10;
							} else {
								v39 = 4294967295u32;
								break 'b10;
							}
						}
						v40 = orr_r(v13, v0);
						(v42, v43, v44) = (v40, v12, v39);
						break 'b9;
					} else {
						(v42, v43, v44) = (v13, v24, v14);
						break 'b9;
					}
				}
				v45 = bic_r(v0, v42);
				v46 = any(&v45);
				if v46 {
					if ((v43 != 4294967295u32)) {
						(v12, v13, v14) = (v43, v42, v44);
						continue 'l3;
					} else {
						(v27, v28) = (v42, v44);
						break 'b4;
					}
				} else {
					(v27, v28) = (v42, v44);
					break 'b4;
				}
			}
		} else {
			(v27, v28) = (v4, v9);
			break 'b4;
		}
	}
	v29 = bic_r(v0, v27);
	return (if any(&v29) { 4294967295u32 } else { v28 });
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn iee37d5992fecf248(cx: Cx) {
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
	i74be8fa426745d59(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

