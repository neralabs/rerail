//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `wv_given`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebc007bb6f8d2896(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v53: R<1>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v96: R<2>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v130: R<1>;
	let mut v131: u32;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v141: R<2>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v155: R<1>;
	let mut v156: R<2>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v173: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v189: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v213: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: u32;
	'b3: {
		v4 = k;
		v26 = add64(a0, splat64(184u64 as u64));
		v27 = lda_u64(v26, v4);
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v4);
		v33 = lda_u32_o(add64(v29, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v4);
		v34 = ic9a7e615e60473cf(cx, fp.wrapping_add(11776), v4, v27, v33);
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
			v53 = lda_u32_o(add64(v41, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v46, v44), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
			v60 = lda_u32_o(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v53), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v37);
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
			v84 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v77, v75), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v67);
			v85 = i4c78632baca7f4ad(cx, fp.wrapping_add(11776), v67, v70, v84);
			v87 = bsl_r(v67, ceq_r(v85, R([vdupq_n_u32(0); 1])), v65);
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
			v103 = lda_u32_o(add64(v96, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v34), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v93);
			v104 = add64(a0, splat64(192u64 as u64));
			v105 = lda_u64(v104, v93);
			v106 = lda_u64(v104, v93);
			v108 = lda_u32(add64(a0, splat64(200u64 as u64)), v93);
			v110 = lda_u32_o(add64(v106, splat64(324u64 as u64)), v93);
			v117 = lda_u32_o(add64(v105, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v110, v108), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v93);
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
							v145 = lda_u32(add64(v141, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v130);
							v147 = clt_r(splat(v131 as u32), v145);
							v148 = and_r(v130, v147);
							v149 = any(&v148);
							if v149 {
								'b20: {
									v155 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v131))) as u32));
									v156 = lda_u64(v28, v148);
									v159 = lda_u32(add64(v156, cat_w(v155, R([vdupq_n_u32(0); 1]))), v148);
									v160 = ceq_r(v159, splat(3u32 as u32));
									v161 = v160;
									v162 = and_r(v148, v161);
									v163 = any(&v162);
									if v163 {
										v166 = lda_u64(v26, v162);
										v167 = i88d1633724352f0c(cx, fp.wrapping_add(11776), v162, a0, v166, v34, v103, v117, splat(v131 as u32));
										v168 = lda_u64(v26, v162);
										v169 = lda_u64(v28, v162);
										v173 = lda_u32(add64(v169, cat_w(add_r(v155, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v162);
										v176 = i88d1633724352f0c(cx, fp.wrapping_add(11776), v162, a0, v168, v34, v103, v117, and_r(R([{ let r = 0usize; vshlq_u32(v173.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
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
												v203 = i88d1633724352f0c(cx, fp.wrapping_add(11776), v193, a0, v202, v34, v103, v117, splat(v131 as u32));
												v204 = lda_u64(v28, v193);
												v208 = lda_u32(add64(v204, cat_w(add_r(v155, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
												v209 = cat_w(v208, R([vdupq_n_u32(0); 1]));
												v213 = lda_u32(add64(v204, cat_w(add_r(v155, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
												v219 = bsl_r(v193, ne64(v203, orr_r(v209, shl64(cat_w(v213, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v191);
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

/// `layer_end`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iebf145cb4b7e0191(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64) -> u32 {
	let mut v6: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v17: u32;
	let mut v34: u32;
	let mut v26: u32;
	let mut v27: u64;
	let mut v31: u32;
	let mut v32: u32;
	'b6: {
		'b3: {
			v6 = k;
			v10 = (((a0.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v12 = a0.wrapping_add(((v10 as u64)));
			v14 = (((a0.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			if ((v14 == 0u32)) {
				break 'b3;
			} else {
				v20 = a0.wrapping_add(392u64);
				v21 = (((v20 as u64)) as *const u64).read_unaligned();
				if ((v21 == 0u64)) {
					break 'b3;
				} else {
					v26 = (((v12.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v27 = (((v20 as u64)) as *const u64).read_unaligned();
					v31 = (((a0.wrapping_add(((v27 as u64))).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v32 = v26.wrapping_add(v31);
					v34 = v32;
					break 'b6;
				}
			}
		}
		v17 = i02fd7ca20066cd41(cx, fp.wrapping_add(1536), v6, v12);
		v34 = v17;
		break 'b6;
	}
	return v34;
}

/// `house_hash_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec192596c4690b2c(cx: Cx) {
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
	i1827b4afd931fe8c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_digests`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec350ce624e9e02f(cx: Cx) {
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
	i9084ec1ff4b71d2b(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `ic_data`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec448a3eff235e95(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v3: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<1>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<1, 2>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 1])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i235bd4e8db1c3139(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `killed_above`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec52a11ba31c1167(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v13: R<2>;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v23: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: R<2>;
	let mut v49: u64;
	let mut v50: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v69: u32;
	'b4: {
		v2 = k;
		v13 = add64(splat64(a0 as u64), mul64(cat_w(a1, R([vdupq_n_u32(0); 1])), splat64(80u64 as u64)));
		v14 = i057094fec86a5302(cx, fp.wrapping_add(2048), v2, v13, a3);
		v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
		v17 = and_r(v2, v16);
		v18 = bic_r(v2, v17);
		v19 = any(&v18);
		if v19 {
			(v25, v26, v27, v28) = (v18, 0u32, splat(if true { u32::MAX } else { 0 }), v17);
			'l3: loop {
				'b9: {
					v29 = any(&v25);
					if v29 {
						v37 = clt_r(splat(v26 as u32), a1);
						v38 = and_r(v25, v37);
						v39 = any(&v38);
						if v39 {
							'b12: {
								v44 = a0.wrapping_add((((v26 as u64)).wrapping_mul(80u64)));
								v45 = (fp as u64).wrapping_add(2048);
								core::ptr::copy((v44 as u64) as *const u8, (v45 as u64) as *mut u8, 80);
								v47 = fla((fp as u64).wrapping_add(4608), 80);
								cpy(at((fp as u64).wrapping_add(4608), iota(0), 80), at(0u64.wrapping_add((a0 as u64)), a1, 80), &v38, 80);
								v49 = (fp as u64).wrapping_add(2112);
								v50 = ((((v49 as u64)) as *const u8).read_unaligned() != 0);
								if v50 {
									v53 = ib2871e8d7b46ed43(cx, fp.wrapping_add(8192), v38, splat64(v45 as u64), v47, a3);
									v55 = and_r(R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(v53.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), splat(1));
									v60 = v55;
									break 'b12;
								} else {
									v57 = i7681f8d06a8ecc60(cx, fp.wrapping_add(8192), v38, v45, a2, a3);
									v58 = and_r(v57, splat(1));
									v60 = v58;
									break 'b12;
								}
							}
							v62 = cne_r(v60, R([vdupq_n_u32(0); 1]));
							v63 = and_r(v38, v62);
							v64 = bsl_r(v63, splat(if true { u32::MAX } else { 0 }), v27);
							v65 = orr_r(v28, v63);
							v66 = bic_r(v38, v65);
							v67 = any(&v66);
							if v67 {
								v69 = v26.wrapping_add(1u32);
								(v25, v26, v27, v28) = (v66, v69, v64, v65);
								continue 'l3;
							} else {
								(v31, v32) = (v65, v64);
								break 'b9;
							}
						} else {
							(v31, v32) = (v28, v27);
							break 'b9;
						}
					} else {
						(v31, v32) = (v28, v27);
						break 'b9;
					}
				}
				v33 = bic_r(v18, v31);
				v34 = bsl_r(v33, splat(if false { u32::MAX } else { 0 }), v32);
				v23 = v34;
				break 'b4;
			}
		} else {
			v23 = splat(if true { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v23;
}

/// `wv_xoutputs`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iec758ad89119d51f(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<1>) -> R<1> {
	let mut v5: R<1>;
	let mut v12: R<1>;
	let mut v15: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v86: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v94: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v111: R<2>;
	let mut v115: R<1>;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v102: R<2>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v198: R<2>;
	let mut v200: R<1>;
	let mut v128: R<2>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v136: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: bool;
	let mut v157: R<2>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<2>;
	let mut v164: R<1>;
	let mut v168: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v177: bool;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	'b3: {
		v5 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v28 = add64(a0, splat64(176u64 as u64));
		v29 = lda_u64(v28, v5);
		v32 = lda_u32_o(add64(v29, cat_w(a2, R([vdupq_n_u32(0); 1]))), v5);
		v33 = fla((fp as u64).wrapping_add(10752), 4);
		{ let p = ((fp as u64).wrapping_add(10752)) as *mut u32; let v: R<1> = splat(0u32 as u32); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v5.0[r], v.0[r], o)); } }
		v35 = ceq_r(v32, splat(2u32 as u32));
		v36 = v35;
		v37 = and_r(v5, v36);
		v38 = bic_r(v5, v36);
		v39 = any(&v37);
		if v39 {
			v41 = fla((fp as u64).wrapping_add(10496), 4);
			v42 = ia67bc15fd19fbd4b(cx, fp.wrapping_add(11776), v37, a0, a2, v41, v33);
			v45 = v42;
			break 'b3;
		} else {
			v45 = splat(v15 as u32);
			break 'b3;
		}
	}
	'b6: {
		v46 = bsl_r(v38, splat(4294967295u32 as u32), v45);
		v48 = cne_r(v46, splat(4294967295u32 as u32));
		v49 = and_r(v5, v48);
		v50 = any(&v49);
		if v50 {
			v52 = i7ad55cc205b8c4b6(cx, fp.wrapping_add(11776), v49, a0, a2, v46, a3, a4);
			(v55, v56) = (v49, v52);
			break 'b6;
		} else {
			(v55, v56) = (v12, splat(v15 as u32));
			break 'b6;
		}
	}
	'b11: {
		v57 = bic_r(v5, v55);
		v58 = any(&v57);
		if v58 {
			'b12: {
				v62 = orr_r(ceq_r(v32, splat(1u32 as u32)), v35);
				v63 = and_r(v57, v62);
				v64 = any(&v63);
				if v64 {
					v69 = i4a812b72124ff78e(cx, fp.wrapping_add(11776), v63, a0, a2, false, a3, a4);
					v70 = bsl_r(v63, v69, v56);
					v71 = orr_r(v55, v63);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v55, v56);
					break 'b12;
				}
			}
			v76 = bic_r(v57, v74);
			v77 = any(&v76);
			if v77 {
				'b17: {
					v80 = ceq_r(v32, splat(7u32 as u32));
					v81 = and_r(v76, v80);
					v82 = bic_r(v76, v80);
					v83 = any(&v81);
					if v83 {
						v86 = fla((fp as u64).wrapping_add(10496), 4);
						v87 = iebc007bb6f8d2896(cx, fp.wrapping_add(11776), v81, a0, a1, a2);
						v88 = v87;
						v89 = bic_r(v81, v88);
						{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v89, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v81.0[r], v.0[r], o)); } }
						break 'b17;
					} else {
						break 'b17;
					}
				}
				'b22: {
					v94 = any(&v82);
					if v94 {
						'b23: {
							v96 = ceq_r(v32, splat(4u32 as u32));
							v97 = v96;
							v98 = and_r(v82, v97);
							v99 = any(&v98);
							if v99 {
								v111 = lda_u64(v28, v98);
								v115 = lda_u32_o(add64(v111, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v98);
								v119 = bsl_r(v98, ceq_r(and_r(R([{ let r = 0usize; vshlq_u32(v115.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)), splat(4u32 as u32)), v96);
								v122 = v119;
								break 'b23;
							} else {
								v122 = v96;
								break 'b23;
							}
						}
						'b31: {
							v123 = v122;
							v124 = and_r(v82, v123);
							v125 = bic_r(v82, v123);
							v126 = any(&v124);
							if v126 {
								'b32: {
									v128 = fla((fp as u64).wrapping_add(10496), 4);
									v129 = ieaeb4ba87f42c8e8(cx, fp.wrapping_add(11776), v124, a0, a2, 0u32);
									v130 = ceq_r(v129, R([vdupq_n_u32(0); 1]));
									v131 = v130;
									v132 = and_r(v124, v131);
									v133 = any(&v132);
									if v133 {
										v138 = ieaeb4ba87f42c8e8(cx, fp.wrapping_add(11776), v132, a0, a2, 1u32);
										v140 = bsl_r(v132, ceq_r(v138, R([vdupq_n_u32(0); 1])), v130);
										v143 = v140;
										break 'b32;
									} else {
										v143 = v130;
										break 'b32;
									}
								}
								v144 = v143;
								v145 = bic_r(v124, v144);
								{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v145, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v124.0[r], v.0[r], o)); } }
								break 'b31;
							} else {
								break 'b31;
							}
						}
						v136 = any(&v125);
						if v136 {
							'b37: {
								v151 = orr_r(ceq_r(v32, splat(3u32 as u32)), v96);
								v152 = and_r(v125, v151);
								v153 = bic_r(v125, v151);
								v154 = any(&v152);
								if v154 {
									v157 = fla((fp as u64).wrapping_add(10496), 4);
									v158 = i4a812b72124ff78e(cx, fp.wrapping_add(11776), v152, a0, a2, true, splat64(0u64 as u64), splat(0u32 as u32));
									v159 = cgt_r(v158, splat(0u32 as u32));
									v160 = lda_u64(v28, v152);
									v164 = lda_u32_o(add64(v160, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v152);
									v168 = and_r(cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v164.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32)), splat(1));
									v171 = cne_r(and_r(v159, splat(1)), v168);
									v172 = bic_r(v152, v171);
									{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v172, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v152.0[r], v.0[r], o)); } }
									break 'b37;
								} else {
									break 'b37;
								}
							}
							v177 = any(&v153);
							if v177 {
								v179 = fla((fp as u64).wrapping_add(10496), 4);
								v180 = lda_u64(v28, v153);
								v184 = lda_u32_o(add64(v180, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v153);
								v185 = and_r(v184, splat(255u32 as u32));
								v187 = i490bc4934c71d66d(cx, fp.wrapping_add(11776), v153, a0, add_r(a2, splat(32u32 as u32)));
								v189 = i490bc4934c71d66d(cx, fp.wrapping_add(11776), v153, a0, add_r(a2, splat(48u32 as u32)));
								v190 = ia9b09659d7a3c5dd(cx, fp.wrapping_add(11776), v153, v185, v187, v189);
								v191 = v190;
								v192 = bic_r(v153, v191);
								{ let p = ((fp as u64).wrapping_add(10496)) as *mut u32; let v: R<1> = bsl_r(v192, splat(0u32 as u32), splat(1u32 as u32)); for r in 0..1 { let o = vld1q_u32(p.add(16 * r)); vst1q_u32(p.add(16 * r), vbslq_u32(v153.0[r], v.0[r], o)); } }
								break 'b22;
							} else {
								break 'b22;
							}
						} else {
							break 'b22;
						}
					} else {
						break 'b22;
					}
				}
				'b28: {
					v102 = fla((fp as u64).wrapping_add(10496), 4);
					v103 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(16 * r)) }]);
					v104 = ceq_r(v103, splat(1u32 as u32));
					v107 = and_r(v104, ne64(a3, splat64(0u64 as u64)));
					v108 = and_r(v76, v107);
					v109 = any(&v108);
					if v109 {
						v198 = lda_u64(add64(a0, splat64(192u64 as u64)), v108);
						v200 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
						if8059a7af7b4025e(cx, fp.wrapping_add(11776), v108, v198, v200, a3, a4, splat((1i64 as i32) as u32), splat(4294967295u32 as u32), splat(0u32 as u32));
						break 'b28;
					} else {
						break 'b28;
					}
				}
				v204 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10496)) as *const u32).add(16 * r)) }]);
				v205 = bsl_r(v76, v204, v75);
				v67 = v205;
				break 'b11;
			} else {
				v67 = v75;
				break 'b11;
			}
		} else {
			v67 = v56;
			break 'b11;
		}
	}
	return v67;
}

/// `clif_f17_end_of`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieca228bcf710578b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v5 = if748fb97547ba4e9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
	v6 = i37c35e2594783700(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3, v5);
	return v6;
}

/// `phase_scan`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecad5155625571c3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v44: R<2>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v52: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	v2 = k;
	v13 = lda_u64(a0, v2);
	v14 = add64(a0, splat64(28u64 as u64));
	v15 = lda_u32(v14, v2);
	v16 = add64(a0, splat64(12u64 as u64));
	v17 = lda_u32(v16, v2);
	v18 = (l64(v13)[first(&v2) & 15] as u64);
	v19 = (words1(v15)[first(&v2) & 15] as u32);
	v20 = (words1(v17)[first(&v2) & 15] as u32);
	v21 = i253bddeab70e5ac0(cx, fp.wrapping_add(4096), v2, v18, v19, v20, a1, a2, a3);
	v22 = lda_u64(a0, v2);
	v23 = add64(a0, splat64(32u64 as u64));
	v24 = lda_u32(v23, v2);
	v25 = lda_u32(v16, v2);
	v26 = (l64(v22)[first(&v2) & 15] as u64);
	v27 = (words1(v24)[first(&v2) & 15] as u32);
	v28 = (words1(v25)[first(&v2) & 15] as u32);
	v29 = i253bddeab70e5ac0(cx, fp.wrapping_add(4096), v2, v26, v27, v28, a1, a2, a3);
	v31 = cne_r(a1, splat(0u32 as u32));
	v32 = and_r(v2, v31);
	v33 = bic_r(v2, v32);
	v34 = any(&v33);
	if v34 {
		v36 = lda_u64(a0, v33);
		v37 = lda_u32(v14, v33);
		v38 = lda_u32(v16, v33);
		sta_u32_o(add64(v36, cat_w(add_r(v37, mul_r(splat(4u32 as u32), v38)), R([vdupq_n_u32(0); 1]))), v33, v21);
		v44 = lda_u64(a0, v33);
		v45 = lda_u32(v23, v33);
		v46 = lda_u32(v16, v33);
		sta_u32_o(add64(v44, cat_w(add_r(v45, mul_r(splat(4u32 as u32), v46)), R([vdupq_n_u32(0); 1]))), v33, v29);
		v52 = lda_u64(a0, v33);
		sta_u32_o(add64(v52, splat64(0u64 as u64)), v33, v21);
		v55 = lda_u64(a0, v33);
		sta_u32_o(add64(v55, splat64(4u64 as u64)), v33, v29);
		v58 = lda_u64(a0, v33);
		v60 = lda_u32(add64(a0, splat64(48u64 as u64)), v33);
		sta_u32_o(add64(v58, cat_w(add_r(v60, mul_r(splat(4u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v33, v29);
		return ;
	} else {
		return ;
	}
}

/// `merge_seal_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iecd33e683f6de626(cx: Cx) {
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
	ie15fdb917ee8ea58(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `docs_of_docs_of_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied08bdf42ddab5b3(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v46: u64;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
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
	let mut v101: R<1>;
	let mut v112: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v114: R<1>;
	let mut v119: u64;
	let mut v120: u32;
	let mut v125: R<1>;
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
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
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
				v60 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v52, v58);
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
								v114 = bsl_r(v52, ceq_r(v112, R([vdupq_n_u32(0); 1])), splat(if v87 { u32::MAX } else { 0 }));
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
						v133 = (words1(bsl_r(v125, splat(0u32 as u32), splat(v131 as u32)))[first(&v52) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v52, v80, v133);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v52);
		return ;
	} else {
		return ;
	}
}

/// `wave_seed_seed`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied0c5d8d22017111(cx: Cx) {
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
	ib0724dd47c80589a(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `probe_may`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied4c3711386f62f3(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v8: R<1>;
	let mut v12: R<1>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v97: u32;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<1>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v23 = icf4e1a1928d3c175(cx, fp.wrapping_add(4096), v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(304u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4096), v88, a0, 0u32);
								v119 = a0.wrapping_add(304u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = ifb0ebf1c9554a379(cx, fp.wrapping_add(4096), v88, a0, v134);
													v137 = if2ef533121e3cbef(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = if2ef533121e3cbef(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = i0a21ec77b25a2f12(cx, fp.wrapping_add(4096), v88, 0u64, 0u32, ((v126 as u64)));
							v130 = i33826cc5bcf28977(cx, fp.wrapping_add(4096), v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `po_close`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied7c307bafad6959(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v184: u64;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: u64;
	let mut v192: u64;
	let mut v193: R<2>;
	let mut v10: R<1>;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: u32;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v59: R<2>;
	let mut v60: u64;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v194: u64;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v92: R<1>;
	let mut v95: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v177: u32;
	let mut v103: R<2>;
	let mut v197: u64;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: u64;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: R<2>;
	let mut v123: R<2>;
	let mut v128: R<2>;
	let mut v130: R<1>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v169: R<2>;
	let mut v171: u64;
	let mut v172: R<2>;
	let mut v175: R<1>;
	v4 = k;
	v182 = fla((fp as u64).wrapping_add(0), 4);
	v183 = (fp as u64).wrapping_add(0);
	v184 = a2.wrapping_sub(v183);
	v185 = add64(v182, splat64(v184 as u64));
	v186 = fla((fp as u64).wrapping_add(0), 4);
	v187 = (fp as u64).wrapping_add(0);
	v188 = a3.wrapping_sub(v187);
	v189 = add64(v186, splat64(v188 as u64));
	v190 = fla((fp as u64).wrapping_add(0), 4);
	v191 = (fp as u64).wrapping_add(0);
	v192 = a4.wrapping_sub(v191);
	v193 = add64(v190, splat64(v192 as u64));
	v10 = R([vdupq_n_u32(0); 1]);
	v18 = 0u64;
	v19 = 0u32;
	v20 = false;
	(v22, v23, v24, v25, v26) = (v4, v10, splat64(v18 as u64), splat(v19 as u32), splat(if v20 { u32::MAX } else { 0 }));
	'l1: loop {
		(v28, v29, v30, v31, v32, v33, v34) = (v22, 0u32, v23, v24, v25, v26, splat(if false { u32::MAX } else { 0 }));
		'l2: loop {
			'b7: {
				v35 = any(&v28);
				if v35 {
					v52 = lda_u32(add64(a1, splat64(52u64 as u64)), v28);
					v54 = clt_r(splat(v29 as u32), v52);
					v55 = and_r(v28, v54);
					v56 = any(&v55);
					if v56 {
						'b14: {
							v59 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							v60 = (v29 as u64);
							v64 = ne64(and_r(shr64(v59, (v60 as u32) % 64), splat64(1u64 as u64)), splat64(0u64 as u64));
							v65 = and_r(v55, v64);
							v66 = bic_r(v55, v65);
							v67 = bic_r(v66, v30);
							v68 = any(&v67);
							if v68 {
								'b15: {
									v71 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v72 = fla((fp as u64).wrapping_add(10240), 4);
									v194 = (fp as u64).wrapping_add(10240);
									v73 = i047b787ad0f0a113(cx, fp.wrapping_add(14336), v67, a0, a1, splat(v29 as u32), v71, v194);
									v74 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(10240)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v75 = ceq_r(v74, splat(0u32 as u32));
									v76 = v75;
									v77 = bic_r(v67, v76);
									v78 = any(&v77);
									if v78 {
										v89 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v90 = i88e9e8c36e4c4dc6(cx, fp.wrapping_add(14336), v77, a0, a1, splat(v29 as u32), v89);
										v92 = bsl_r(v77, ceq_r(v90, R([vdupq_n_u32(0); 1])), v75);
										v95 = v92;
										break 'b15;
									} else {
										v95 = v75;
										break 'b15;
									}
								}
								v96 = v95;
								v97 = and_r(v67, v96);
								v98 = orr_r(v65, v97);
								v99 = bic_r(v67, v98);
								v100 = bic_r(v99, v30);
								v101 = any(&v100);
								if v101 {
									'b22: {
										v103 = fla((fp as u64).wrapping_add(10496), 4);
										v197 = (fp as u64).wrapping_add(10496);
										v104 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										v105 = fla((fp as u64).wrapping_add(12032), 4);
										v106 = (l64(a0)[first(&v100) & 15] as u64);
										v108 = eq64(a0, splat64(v106 as u64));
										v109 = bic_r(v100, v108);
										v110 = (l64(a1)[first(&v100) & 15] as u64);
										v112 = eq64(a1, splat64(v110 as u64));
										v113 = bic_r(v100, v112);
										v114 = orr_r(v109, v113);
										v115 = any(&v114);
										if v115 {
											if2effc71987c7760(cx, fp.wrapping_add(14336), v100, a0, a1, splat(v29 as u32), v104);
											v119 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										} else {
											i1b32aeed9bae73a5(cx, fp.wrapping_add(14336), v100, v106, v110, v29, v104);
											v123 = fla((fp as u64).wrapping_add(28672), 4);
											cpyw((fp as u64).wrapping_add(12032), (fp as u64).wrapping_add(28672), &v100, 48);
											break 'b22;
										}
									}
									cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(12032), &v100, 48);
									v128 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
									v130 = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(12032).wrapping_add(1408u64)).wrapping_add(0) as *const u32).add(16 * r)) }]);
									v131 = bsl_w(v100, v128, v31);
									v132 = bsl_r(v100, v130, v32);
									v134 = ceq_r(v132, splat(0u32 as u32));
									v135 = and_r(v100, v134);
									v136 = bsl_r(v135, splat(if false { u32::MAX } else { 0 }), v33);
									v137 = orr_r(v30, v135);
									v138 = bic_r(v100, v98);
									v139 = bic_r(v138, v137);
									v140 = any(&v139);
									if v140 {
										'b27: {
											v142 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v143 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v144 = i3eb939ef2350089a(cx, fp.wrapping_add(14336), v139, v197, v142, v143);
											{ let v: R<2> = v144; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v188 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
											v146 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
											v147 = ge64(splat64(4294967295u64 as u64), v146);
											v150 = and_r(v147, ge64(splat64(4294967295u64 as u64), v131));
											v151 = and_r(v139, v150);
											v153 = shr64(mul64(v146, v131), (16u64 as u32) % 64);
											v154 = bic_r(v139, v98);
											v155 = bic_r(v154, v151);
											v156 = any(&v155);
											if v156 {
												v160 = ge64(v146, v131);
												v161 = bic_r(v155, v160);
												v162 = bsl_w(v161, v131, v146);
												v163 = bsl_w(v161, v146, v131);
												v165 = i7c6e1ab0a97d014c(cx, fp.wrapping_add(15872), v155, shr64(v162, (16u64 as u32) % 64), v163);
												v166 = bsl_w(v155, v165, v153);
												v169 = v166;
												break 'b27;
											} else {
												v169 = v153;
												break 'b27;
											}
										}
										{ let v: R<2> = v169; let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v192 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v171 = 1u64.wrapping_shl(v60 as u32);
										v172 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
										{ let v: R<2> = orr_r(v172, splat64(v171 as u64)); let lo: R<1> = R([{ let r = 0usize; v.0[r] }]); let hi: R<1> = R([{ let r = 0usize; v.0[r + 1] }]); { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, lo, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(0) as *mut u32).add(16 * r), w.0[r]); } } { let o: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *const u32).add(16 * r)) }]); let w: R<1> = bsl_r(v139, hi, o); for r in 0..1 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v184 as u64))).wrapping_add(128) as *mut u32).add(16 * r), w.0[r]); } } }
										v175 = bsl_r(v139, splat(if true { u32::MAX } else { 0 }), v34);
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v175);
										break 'b14;
									} else {
										(v81, v82, v83, v84, v85) = (v137, v131, v132, v136, v34);
										break 'b14;
									}
								} else {
									(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
									break 'b14;
								}
							} else {
								(v81, v82, v83, v84, v85) = (v30, v31, v32, v33, v34);
								break 'b14;
							}
						}
						v86 = bic_r(v55, v81);
						v87 = any(&v86);
						if v87 {
							v177 = v29.wrapping_add(1u32);
							(v28, v29, v30, v31, v32, v33, v34) = (v86, v177, v81, v82, v83, v84, v85);
							continue 'l2;
						} else {
							(v37, v38, v39, v40, v41) = (v81, v85, v84, v82, v83);
							break 'b7;
						}
					} else {
						(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
						break 'b7;
					}
				} else {
					(v37, v38, v39, v40, v41) = (v30, v34, v33, v31, v32);
					break 'b7;
				}
			}
			v42 = bic_r(v22, v37);
			v44 = ceq_r(v38, R([vdupq_n_u32(0); 1]));
			v45 = and_r(v42, v44);
			v46 = bsl_r(v45, splat(if true { u32::MAX } else { 0 }), v39);
			v47 = orr_r(v37, v45);
			v48 = bic_r(v22, v47);
			v49 = any(&v48);
			if v49 {
				(v22, v23, v24, v25, v26) = (v48, v47, v40, v41, v46);
				continue 'l1;
			} else {
				return v46;
			}
		}
	}
}

/// `uglycl_op`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ied8907f6e25c4a92(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32, a1: u32, a2: u32) -> u32 {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v5: u32;
	let mut v71: u32;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: R<1>;
	let mut v16: u32;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: u32;
	let mut v31: R<1>;
	let mut v32: u32;
	let mut v35: R<1>;
	let mut v36: u32;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v47: R<1>;
	let mut v48: u32;
	let mut v51: R<1>;
	let mut v52: u32;
	let mut v55: R<1>;
	let mut v56: u32;
	let mut v59: R<1>;
	let mut v60: u32;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v13: bool;
	let mut v17: bool;
	let mut v21: bool;
	let mut v25: bool;
	let mut v29: bool;
	let mut v33: bool;
	let mut v37: bool;
	let mut v41: bool;
	let mut v45: bool;
	let mut v49: bool;
	let mut v53: bool;
	let mut v57: bool;
	let mut v61: bool;
	let mut v65: bool;
	let mut v69: bool;
	let mut v89: u32;
	let mut v9: u32;
	let mut v93: u32;
	let mut v185: bool;
	let mut v199: bool;
	let mut v213: u32;
	let mut v102: u32;
	let mut v100: u32;
	let mut v113: u32;
	let mut v109: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v142: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v166: u32;
	let mut v174: u32;
	let mut v182: u32;
	let mut v189: bool;
	let mut v192: bool;
	let mut v206: bool;
	let mut v204: bool;
	let mut v103: u32;
	let mut v114: u32;
	let mut v118: u32;
	let mut v127: u32;
	let mut v135: u32;
	let mut v143: u32;
	let mut v151: u32;
	let mut v159: u32;
	let mut v167: u32;
	let mut v175: u32;
	let mut v183: u32;
	let mut v119: u32;
	let mut v196: u32;
	let mut v210: u32;
	let mut v197: u32;
	let mut v211: u32;
	'b62: {
		'b31: {
			'b30: {
				'b29: {
					'b28: {
						'b27: {
							'b26: {
								'b25: {
									'b24: {
										'b23: {
											'b22: {
												'b21: {
													'b20: {
														'b19: {
															'b18: {
																'b17: {
																	v0 = k;
																	v4 = R([vdupq_n_u32(0); 1]);
																	v5 = 0u32;
																	match a0 {
																		4u32 => {
																			v71 = a1.wrapping_add(a2);
																			(v11, v12) = (v4, v71);
																			break 'b17;
																		}
																		5u32 => {
																			(v11, v12) = (v0, v5);
																			break 'b17;
																		}
																		6u32 => {
																			(v15, v16) = (v0, v5);
																			break 'b18;
																		}
																		7u32 => {
																			(v19, v20) = (v0, v5);
																			break 'b19;
																		}
																		8u32 => {
																			(v23, v24) = (v0, v5);
																			break 'b20;
																		}
																		9u32 => {
																			(v27, v28) = (v0, v5);
																			break 'b21;
																		}
																		10u32 => {
																			(v31, v32) = (v0, v5);
																			break 'b22;
																		}
																		11u32 => {
																			(v35, v36) = (v0, v5);
																			break 'b23;
																		}
																		12u32 => {
																			(v39, v40) = (v0, v5);
																			break 'b24;
																		}
																		13u32 => {
																			(v43, v44) = (v0, v5);
																			break 'b25;
																		}
																		14u32 => {
																			(v47, v48) = (v0, v5);
																			break 'b26;
																		}
																		15u32 => {
																			(v51, v52) = (v0, v5);
																			break 'b27;
																		}
																		16u32 => {
																			(v55, v56) = (v0, v5);
																			break 'b28;
																		}
																		17u32 => {
																			(v59, v60) = (v0, v5);
																			break 'b29;
																		}
																		18u32 => {
																			(v63, v64) = (v0, v5);
																			break 'b30;
																		}
																		_ => {
																			(v67, v68) = (v0, v5);
																			break 'b31;
																		}
																	}
																}
																v13 = any(&v11);
																if v13 {
																	v89 = if any(&v11) { a1.wrapping_sub(a2) } else { v12 };
																	(v15, v16) = (v4, v89);
																	break 'b18;
																} else {
																	v9 = v12;
																	break 'b62;
																}
															}
															v17 = any(&v15);
															if v17 {
																v93 = if any(&v15) { a1.wrapping_mul(a2) } else { v16 };
																(v19, v20) = (v4, v93);
																break 'b19;
															} else {
																v9 = v16;
																break 'b62;
															}
														}
														v21 = any(&v19);
														if v21 {
															'b87: {
																if ((a2 == 0u32)) {
																	v102 = 0u32;
																	break 'b87;
																} else {
																	v100 = a1.checked_div(a2).unwrap_or(0);
																	v102 = v100;
																	break 'b87;
																}
															}
															v103 = if any(&v19) { v102 } else { v20 };
															(v23, v24) = (v4, v103);
															break 'b20;
														} else {
															v9 = v20;
															break 'b62;
														}
													}
													v25 = any(&v23);
													if v25 {
														'b88: {
															if ((a2 == 0u32)) {
																v113 = 0u32;
																break 'b88;
															} else {
																'b101: {
																	v109 = a1.checked_div(a2).unwrap_or(0);
																	if ((a1.checked_rem(a2).unwrap_or(0) != 0u32)) {
																		v118 = 1u32;
																		break 'b101;
																	} else {
																		v118 = 0u32;
																		break 'b101;
																	}
																}
																v119 = v109.wrapping_add(v118);
																v113 = v119;
																break 'b88;
															}
														}
														v114 = if any(&v23) { v113 } else { v24 };
														(v27, v28) = (v4, v114);
														break 'b21;
													} else {
														v9 = v24;
														break 'b62;
													}
												}
												v29 = any(&v27);
												if v29 {
													'b91: {
														if ((a1 < a2)) {
															v126 = a1;
															break 'b91;
														} else {
															v126 = a2;
															break 'b91;
														}
													}
													v127 = if any(&v27) { v126 } else { v28 };
													(v31, v32) = (v4, v127);
													break 'b22;
												} else {
													v9 = v28;
													break 'b62;
												}
											}
											v33 = any(&v31);
											if v33 {
												'b92: {
													if ((a1 > a2)) {
														v134 = a1;
														break 'b92;
													} else {
														v134 = a2;
														break 'b92;
													}
												}
												v135 = if any(&v31) { v134 } else { v32 };
												(v35, v36) = (v4, v135);
												break 'b23;
											} else {
												v9 = v32;
												break 'b62;
											}
										}
										v37 = any(&v35);
										if v37 {
											'b93: {
												if ((a1 < a2)) {
													v142 = 1u32;
													break 'b93;
												} else {
													v142 = 0u32;
													break 'b93;
												}
											}
											v143 = if any(&v35) { v142 } else { v36 };
											(v39, v40) = (v4, v143);
											break 'b24;
										} else {
											v9 = v36;
											break 'b62;
										}
									}
									v41 = any(&v39);
									if v41 {
										'b94: {
											if ((a1 <= a2)) {
												v150 = 1u32;
												break 'b94;
											} else {
												v150 = 0u32;
												break 'b94;
											}
										}
										v151 = if any(&v39) { v150 } else { v40 };
										(v43, v44) = (v4, v151);
										break 'b25;
									} else {
										v9 = v40;
										break 'b62;
									}
								}
								v45 = any(&v43);
								if v45 {
									'b95: {
										if ((a1 == a2)) {
											v158 = 1u32;
											break 'b95;
										} else {
											v158 = 0u32;
											break 'b95;
										}
									}
									v159 = if any(&v43) { v158 } else { v44 };
									(v47, v48) = (v4, v159);
									break 'b26;
								} else {
									v9 = v44;
									break 'b62;
								}
							}
							v49 = any(&v47);
							if v49 {
								'b96: {
									if ((a1 != a2)) {
										v166 = 1u32;
										break 'b96;
									} else {
										v166 = 0u32;
										break 'b96;
									}
								}
								v167 = if any(&v47) { v166 } else { v48 };
								(v51, v52) = (v4, v167);
								break 'b27;
							} else {
								v9 = v48;
								break 'b62;
							}
						}
						v53 = any(&v51);
						if v53 {
							'b97: {
								if ((a1 > a2)) {
									v174 = 1u32;
									break 'b97;
								} else {
									v174 = 0u32;
									break 'b97;
								}
							}
							v175 = if any(&v51) { v174 } else { v52 };
							(v55, v56) = (v4, v175);
							break 'b28;
						} else {
							v9 = v52;
							break 'b62;
						}
					}
					v57 = any(&v55);
					if v57 {
						'b98: {
							if ((a1 >= a2)) {
								v182 = 1u32;
								break 'b98;
							} else {
								v182 = 0u32;
								break 'b98;
							}
						}
						v183 = if any(&v55) { v182 } else { v56 };
						(v59, v60) = (v4, v183);
						break 'b29;
					} else {
						v9 = v56;
						break 'b62;
					}
				}
				v61 = any(&v59);
				if v61 {
					'b99: {
						v185 = (a1 != 0u32);
						if v185 {
							v189 = if any(&v59) { ((a2 != 0u32)) } else { v185 };
							v192 = v189;
							break 'b99;
						} else {
							v192 = v185;
							break 'b99;
						}
					}
					'b106: {
						if v192 {
							v196 = 1u32;
							break 'b106;
						} else {
							v196 = 0u32;
							break 'b106;
						}
					}
					v197 = if any(&v59) { v196 } else { v60 };
					(v63, v64) = (v4, v197);
					break 'b30;
				} else {
					v9 = v60;
					break 'b62;
				}
			}
			v65 = any(&v63);
			if v65 {
				'b100: {
					v199 = (a1 != 0u32);
					if v199 {
						v206 = v199;
						break 'b100;
					} else {
						v204 = if any(&v63) { ((a2 != 0u32)) } else { v199 };
						v206 = v204;
						break 'b100;
					}
				}
				'b107: {
					if v206 {
						v210 = 1u32;
						break 'b107;
					} else {
						v210 = 0u32;
						break 'b107;
					}
				}
				v211 = if any(&v63) { v210 } else { v64 };
				(v67, v68) = (v4, v211);
				break 'b31;
			} else {
				v9 = v64;
				break 'b62;
			}
		}
		v69 = any(&v67);
		if v69 {
			v213 = if any(&v67) { 0u32 } else { v68 };
			v9 = v213;
			break 'b62;
		} else {
			v9 = v68;
			break 'b62;
		}
	}
	return v9;
}

/// `one_chunk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd23de515ab0417(cx: &Cx, fp: *mut u8, k: R<1>, a0: u32) -> u32 {
	let mut v0: R<1>;
	let mut v6: bool;
	let mut v18: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v10: bool;
	let mut v13: u32;
	let mut v23: u32;
	let mut v35: u32;
	let mut v28: u32;
	'b3: {
		v0 = k;
		v6 = (a0 > 1u32);
		if v6 {
			v18 = a0;
			break 'b3;
		} else {
			v18 = 1u32;
			break 'b3;
		}
	}
	'b7: {
		if ((1u32 < v18)) {
			v8 = 0u32;
			'l6: loop {
				v9 = v8.wrapping_add(1u32);
				v10 = any(&v0);
				if v10 {
					'b15: {
						v23 = 1u32.wrapping_shl(v9 as u32);
						if v6 {
							v28 = a0;
							break 'b15;
						} else {
							v28 = 1u32;
							break 'b15;
						}
					}
					if ((v23 < v28)) {
						v8 = v9;
						continue 'l6;
					} else {
						v12 = v9;
						break 'b7;
					}
				} else {
					v12 = v9;
					break 'b7;
				}
			}
		} else {
			v12 = 0u32;
			break 'b7;
		}
	}
	'b14: {
		v13 = v12.wrapping_add(2u32);
		if ((v13 > 4u32)) {
			v35 = v13;
			break 'b14;
		} else {
			v35 = 4u32;
			break 'b14;
		}
	}
	return v35;
}

/// `replace_rows_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iedd357caff204f6a(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<1>;
	let mut v101: u32;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = if762121b01fc084b(cx, fp.wrapping_add(20480), v6, a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = id2ad57e00e046617(cx, fp.wrapping_add(20480), v6, v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(16u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v105, v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v105, v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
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
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = icf4e1a1928d3c175(cx, fp.wrapping_add(20480), v105, v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i40caffad00e5e5f7(cx, fp.wrapping_add(20480), v105, v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i8fe207f9aba3f23a(cx, fp.wrapping_add(20480), v105, v138, v142);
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

/// `sk_group_add_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee26434b1509e6ac(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: R<1>, a4: u32, a5: u64) {
	let mut v7: R<1>;
	let mut v16: i64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v27: u32;
	let mut v28: R<1>;
	let mut v30: u64;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v48: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: u64;
	let mut v67: i64;
	let mut v68: R<2>;
	let mut v69: i64;
	let mut v70: R<1>;
	let mut v72: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v80: R<1>;
	let mut v89: u32;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v105: u32;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: u32;
	let mut v150: u32;
	let mut v148: u32;
	let mut v96: bool;
	let mut v115: u32;
	let mut v169: u32;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v152: u32;
	let mut v128: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u64;
	let mut v153: R<2>;
	let mut v161: u32;
	v7 = k;
	v16 = 0i64;
	v21 = 0u64;
	v24 = i5f97b0cd2e68171c(cx, fp.wrapping_add(12800), v7, a1);
	if ((0u32 < v24)) {
		v27 = 0u32;
		'l3: loop {
			'b6: {
				v28 = add_r(splat(v27 as u32), a3);
				v30 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
				v31 = (v30 as u32);
				v33 = clt_r(v28, splat(v24 as u32));
				v34 = and_r(v7, v33);
				v35 = bic_r(v7, v33);
				v36 = any(&v34);
				if v36 {
					v40 = i7193ff5094f54a0d(cx, fp.wrapping_add(12800), v34, a1, v28, a2);
					v43 = v40;
					break 'b6;
				} else {
					v43 = splat64(v16 as u64);
					break 'b6;
				}
			}
			'b9: {
				v44 = bsl_w(v35, splat64((0i64 as i64) as u64), v43);
				v45 = (v31 == 3u32);
				if v45 {
					v50 = splat(if v45 { u32::MAX } else { 0 });
					break 'b9;
				} else {
					v48 = (v31 == 1u32);
					if v48 {
						v60 = cge_r(v28, splat(v24 as u32));
						v61 = v60;
						v62 = bic_r(v7, v61);
						v63 = any(&v62);
						if v63 {
							v66 = a0.wrapping_add(24u64);
							v67 = (((v66 as u64)) as *const i64).read_unaligned();
							v68 = sub64(v44, splat64(v67 as u64));
							v69 = (((v66 as u64)) as *const i64).read_unaligned();
							v70 = ge64s(v44, splat64(v69 as u64));
							v72 = and_r(v70, ge64s(v68, splat64((0i64 as i64) as u64)));
							v75 = and_r(v72, lt64s(v68, splat64((4096i64 as i64) as u64)));
							v76 = bic_r(v62, v75);
							v80 = bsl_r(v62, cne_r(bsl_r(v76, splat(4294967295u32 as u32), (lo::<1, 2>(v68))), splat(4294967295u32 as u32)), v60);
							v50 = v80;
							break 'b9;
						} else {
							v50 = v60;
							break 'b9;
						}
					} else {
						v50 = splat(if v48 { u32::MAX } else { 0 });
						break 'b9;
					}
				}
			}
			'b16: {
				v51 = v50;
				v52 = bic_r(v7, v51);
				v54 = i4374342fc72ace2b(cx, fp.wrapping_add(12800), v7, bsl_r(v52, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
				v56 = ceq_r(a3, splat(0u32 as u32));
				v57 = and_r(v7, v56);
				v58 = any(&v57);
				if v58 {
					(((a5.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v54);
					break 'b16;
				} else {
					break 'b16;
				}
			}
			'b26: {
				v89 = (((a5.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v89 != 0u32)) {
					'b23: {
						if v36 {
							v98 = ibeb3b12d9757a70e(cx, fp.wrapping_add(12800), v34, a0, v44);
							v101 = v98;
							break 'b23;
						} else {
							v101 = splat64(v21 as u64);
							break 'b23;
						}
					}
					v102 = bsl_w(v35, splat64(0u64 as u64), v101);
					v105 = i761eaf2154378788(cx, fp.wrapping_add(12800), v7, (lo::<1, 2>(and_r(v102, splat64(65535u64 as u64)))), a3, a4, a5);
					v108 = i761eaf2154378788(cx, fp.wrapping_add(12800), v7, (lo::<1, 2>(shr64(v102, (16u64 as u32) % 64))), a3, a4, a5);
					v110 = eq64(v102, splat64(1u64 as u64));
					v111 = bic_r(v7, v110);
					v113 = i761eaf2154378788(cx, fp.wrapping_add(12800), v7, bsl_r(v111, splat(0u32 as u32), splat(1u32 as u32)), a3, a4, a5);
					if v58 {
						'b38: {
							v115 = v24.wrapping_sub(v27);
							if ((v115 < a4)) {
								v121 = v115;
								break 'b38;
							} else {
								v121 = a4;
								break 'b38;
							}
						}
						v122 = (v121 as u64);
						v123 = (((a0 as u64)) as *const u64).read_unaligned();
						(((a0 as u64)) as *mut u64).write_unaligned(v123.wrapping_add(v122));
						if ((v31 == 1u32)) {
							v128 = a0.wrapping_add(40u64);
							v129 = (v105 as u64);
							v132 = v129.wrapping_add((((v108 as u64)).wrapping_shl(16u64 as u32)));
							v133 = (((v128 as u64)) as *const u64).read_unaligned();
							(((v128 as u64)) as *mut u64).write_unaligned(v133.wrapping_add(v132));
							v136 = a0.wrapping_add(32u64);
							v137 = (v113 as u64);
							v138 = (((v136 as u64)) as *const u64).read_unaligned();
							(((v136 as u64)) as *mut u64).write_unaligned(v138.wrapping_add(v137));
							break 'b26;
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				} else {
					if v58 {
						'b29: {
							if ((v24.wrapping_sub(v27) < a4)) {
								v150 = v24;
								break 'b29;
							} else {
								v148 = v27.wrapping_add(a4);
								v150 = v148;
								break 'b29;
							}
						}
						if v58 {
							if ((v27 < v150)) {
								v152 = v27;
								'l45: loop {
									v153 = if954fa15047d5c8e(cx, fp.wrapping_add(22528), v57, a1, v152, a2);
									i1b8c25997b6f3d74(cx, fp.wrapping_add(22528), v57, a0, v153, 1u64);
									if v58 {
										v161 = v152.wrapping_add(1u32);
										if v58 {
											if ((v161 < v150)) {
												v152 = v161;
												continue 'l45;
											} else {
												break 'b26;
											}
										} else {
											break 'b26;
										}
									} else {
										break 'b26;
									}
								}
							} else {
								break 'b26;
							}
						} else {
							break 'b26;
						}
					} else {
						break 'b26;
					}
				}
			}
			v96 = any(&v7);
			if v96 {
				v169 = v27.wrapping_add(a4);
				if v96 {
					if ((v169 < v24)) {
						v27 = v169;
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

/// `clif_f16_get`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee436a579d2339f7(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: u32, a4: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: u64;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v13 = (l64(a0)[first(&v4) & 15] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v4, v15);
		v17 = (l64(a1)[first(&v4) & 15] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v4, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a2)[first(&v4) & 15] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v29 = i776812aaffedcc9f(cx, fp.wrapping_add(3072), v4, a0, a1, a2, a3);
				v30 = 1u32.wrapping_add(a3);
				v32 = i0f9d375755eb343e(cx, fp.wrapping_add(3072), v4, a0, a1, a2, v30, R([{ let r = 0usize; vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))) }]));
				v34 = cge_r(v29, splat(8u32 as u32));
				v35 = bic_r(v4, v34);
				v36 = (!0u64);
				v41 = bsl_w(v35, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(mul_r(v29, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(v36 as u64));
				v44 = iff8aaf5e1644254b(cx, fp.wrapping_add(5120), v4, a0, v32, mul_r(and_r(a4, splat(1023u32 as u32)), v29), 8u32);
				v45 = and_r(v44, v41);
				v47 = eq64(v45, v41);
				v48 = and_r(v4, v47);
				v49 = bic_r(v4, v47);
				v50 = any(&v48);
				if v50 {
					v57 = i90bf0fa01c45ae65(cx, fp.wrapping_add(3072), v48, a0, a1, a2, a3.wrapping_add(1u32), a4);
					v60 = v57;
					break 'b6;
				} else {
					v60 = splat64(v12 as u64);
					break 'b6;
				}
			}
			v61 = bsl_w(v49, v45, v60);
			v54 = v61;
			break 'b5;
		} else {
			v52 = icc101867dc09508d(cx, fp.wrapping_add(0), v4, v13, v17, v22, a3, a4);
			v54 = v52;
			break 'b5;
		}
	}
	return v54;
}

/// `layer_serves`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee5ef26c938a1541(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v7: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v39: R<1>;
	let mut v55: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: u64;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v71: u32;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v84: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v119: u32;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v135: R<2>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v152: R<1>;
	let mut v155: R<1>;
	let mut v156: u32;
	let mut v157: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v158: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v160: R<1>;
	let mut v176: R<2>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v183: u64;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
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
							v66 = bsl_r(v50, ceq_r(v59, and_r((lo::<1, 2>(shr64(a1, (v61 as u32) % 64))), splat(15u32 as u32))), v36);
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
							v95 = i6706a8d0c988bf7b(cx, fp.wrapping_add(5632), v88, v92, and_r((lo::<1, 2>(a1)), splat(15u32 as u32)));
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
						v109 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v105), R([vdupq_n_u32(0); 1]));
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
										v135 = ia753f02077f7267c(cx, fp.wrapping_add(5632), v131, a0, v119);
										v137 = lda_u32(add64(v135, splat64(0u64 as u64)), v131);
										v139 = lda_u32(add64(v135, splat64(4u64 as u64)), v131);
										v140 = ceq_r(v139, splat(2u32 as u32));
										v143 = orr_r(v140, ceq_r(v139, splat(3u32 as u32)));
										v144 = bic_r(v131, v143);
										v146 = and_r(cge_r(v137, a2), splat(1));
										v147 = ceq_r(v139, splat(0u32 as u32));
										v152 = cne_r(bsl_r(v144, and_r(and_r(v147, ceq_r(v137, a2)), splat(1)), v146), R([vdupq_n_u32(0); 1]));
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
														v188 = bsl_r(v172, ceq_r(v181, and_r((lo::<1, 2>(shr64(a1, (v183 as u32) % 64))), splat(15u32 as u32))), v157);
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

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iee9670ae01b24017(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) {
	let mut v16: R<1>;
	let mut v37: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v44: u32;
	let mut v45: bool;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v70: bool;
	let mut v122: u64;
	let mut v123: bool;
	let mut v126: bool;
	let mut v73: u32;
	let mut v76: u32;
	let mut v129: u64;
	let mut v131: u64;
	let mut v134: u64;
	let mut v77: u32;
	let mut v79: u32;
	let mut v81: u32;
	let mut v135: u32;
	let mut v137: u32;
	let mut v86: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v87: u32;
	let mut v88: u64;
	let mut v89: u32;
	let mut v91: u32;
	let mut v92: u64;
	let mut v93: u64;
	let mut v146: u64;
	let mut v147: u32;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	v16 = k;
	v37 = icf4e1a1928d3c175(cx, fp.wrapping_add(11264), v16, a0, a1);
	v38 = i5cbde5dde234a015(cx, fp.wrapping_add(11264), v16, a0);
	v40 = (((v37.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
	if ((v40 == 810440018u32)) {
		'b7: {
			v44 = (((v37.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v45 = (v44 == 809911634u32);
			if v45 {
				v66 = (((v37.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
				v67 = (v66 > 0u32);
				v70 = v67;
				break 'b7;
			} else {
				v70 = v45;
				break 'b7;
			}
		}
		'b13: {
			if v70 {
				v73 = (((v37.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
				v76 = v73;
				break 'b13;
			} else {
				v76 = 4294967295u32;
				break 'b13;
			}
		}
		'b19: {
			v77 = i16abea909a749ef3(cx, fp.wrapping_add(11264), v16, a0, v76);
			v79 = (((v37.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
			v81 = (((v37.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
			if ((v79 < v81)) {
				v86 = v79;
				break 'b19;
			} else {
				v86 = v81;
				break 'b19;
			}
		}
		v87 = v77.wrapping_add(v86);
		v88 = v37.wrapping_add(344u64);
		v89 = (((v88 as u64)) as *const u32).read_unaligned();
		v91 = (((v37.wrapping_add(348u64) as u64)) as *const u32).read_unaligned();
		v92 = v88.wrapping_add(48u64);
		v93 = (fp as u64).wrapping_add(8704);
		(((v93.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v37);
		(((v93.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v92);
		(((v93.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(0u64);
		(((v93.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(0u32);
		(((v93.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v77);
		(((v93.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v87);
		(((v93.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v76);
		(((v93.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v89);
		(((v93.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v91);
		(((v93.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((true as u8));
		(((v93.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	} else {
		'b8: {
			v48 = (((v37.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v50 = v37.wrapping_add(((v48 as u64)));
			v52 = (((v37.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
			v54 = v37.wrapping_add(((v52 as u64)));
			v56 = (((v37.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
			v58 = v37.wrapping_add(((v56 as u64)));
			v60 = (((v50.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v62 = (((v37.wrapping_add(444u64) as u64)) as *const u32).read_unaligned();
			v63 = (v62 != 0u32);
			if v63 {
				v122 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v123 = (v122 != 0u64);
				v126 = v123;
				break 'b8;
			} else {
				v126 = v63;
				break 'b8;
			}
		}
		'b14: {
			if v126 {
				v129 = (((v37.wrapping_add(392u64) as u64)) as *const u64).read_unaligned();
				v131 = v37.wrapping_add(((v129 as u64)));
				v134 = v131;
				break 'b14;
			} else {
				v134 = 0u64;
				break 'b14;
			}
		}
		'b20: {
			v135 = iebf145cb4b7e0191(cx, fp.wrapping_add(11264), v16, v37);
			v137 = (((v50.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			if ((((v137 & 64u32)) != 0u32)) {
				v142 = (((v50.wrapping_add(208u64) as u64)) as *const u32).read_unaligned();
				v145 = v142;
				break 'b20;
			} else {
				v145 = 4294967295u32;
				break 'b20;
			}
		}
		v146 = v37.wrapping_add(432u64);
		v147 = (((v146 as u64)) as *const u32).read_unaligned();
		v149 = (((v37.wrapping_add(436u64) as u64)) as *const u32).read_unaligned();
		v150 = v146.wrapping_add(48u64);
		v151 = (fp as u64).wrapping_add(8704);
		(((v151.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v50);
		(((v151.wrapping_add(8u64) as u64)) as *mut u64).write_unaligned(v54);
		(((v151.wrapping_add(16u64) as u64)) as *mut u64).write_unaligned(v58);
		(((v151.wrapping_add(24u64) as u64)) as *mut u64).write_unaligned(v150);
		(((v151.wrapping_add(32u64) as u64)) as *mut u64).write_unaligned(v134);
		(((v151.wrapping_add(40u64) as u64)) as *mut u32).write_unaligned(v62);
		(((v151.wrapping_add(44u64) as u64)) as *mut u32).write_unaligned(v60);
		(((v151.wrapping_add(48u64) as u64)) as *mut u32).write_unaligned(v135);
		(((v151.wrapping_add(52u64) as u64)) as *mut u32).write_unaligned(v145);
		(((v151.wrapping_add(56u64) as u64)) as *mut u32).write_unaligned(v147);
		(((v151.wrapping_add(60u64) as u64)) as *mut u32).write_unaligned(v149);
		(((v151.wrapping_add(64u64) as u64)) as *mut u8).write_unaligned((false as u8));
		(((v151.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v38);
		return ;
	}
}

/// `src_item`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ieeabedd5a037c599(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: u64, a3: u64) {
	let mut v2: R<1>;
	let mut v13: R<1>;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v40: R<1>;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u32;
	let mut v44: u32;
	let mut v49: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v62: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v68: u32;
	let mut v86: R<1>;
	let mut v87: u32;
	let mut v88: u32;
	let mut v89: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v71: u32;
	let mut v74: u64;
	let mut v76: u32;
	let mut v80: u32;
	let mut v78: u32;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v82: u64;
	let mut v84: R<1>;
	let mut v95: u32;
	v2 = k;
	v13 = R([vdupq_n_u32(0); 1]);
	v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
	v19 = (((a0.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
	v20 = (fp as u64).wrapping_add(7680);
	v21 = (fp as u64).wrapping_add(10240);
	iee9670ae01b24017(cx, fp.wrapping_add(18944), v2, a0, v17);
	v23 = (fp as u64).wrapping_add(27648);
	core::ptr::copy((v23 as u64) as *const u8, (v21 as u64) as *mut u8, 80);
	core::ptr::copy((v21 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
	v27 = (((v21.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v29 = (((v21.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
	v31 = (((v21.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
	v33 = (((v21.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
	(v35, v36, v37, v38, v39, v40, v41) = (v31, v29, a1, 0u32, v27, v13, v33);
	'l1: loop {
		'b9: {
			'b4: {
				v42 = v35.wrapping_sub(v36);
				v43 = ibdf787f1c8a321eb(cx, fp.wrapping_add(18944), v2, v20);
				v44 = v42.wrapping_add(v43);
				if ((v37 < v44)) {
					break 'b4;
				} else {
					if ((v38.wrapping_add(1u32) == v19)) {
						break 'b4;
					} else {
						v56 = v37.wrapping_sub(v44);
						v57 = (fp as u64).wrapping_add(13568);
						iee9670ae01b24017(cx, fp.wrapping_add(18944), v2, a0, v41);
						core::ptr::copy((v23 as u64) as *const u8, (v57 as u64) as *mut u8, 80);
						core::ptr::copy((v57 as u64) as *const u8, (v20 as u64) as *mut u8, 80);
						v62 = (((v57.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
						v64 = (((v57.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v66 = (((v57.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v68 = (((v57.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
						(v86, v87, v88, v89, v90, v91) = (v40, v66, v64, v56, v62, v68);
						break 'b9;
					}
				}
			}
			'b10: {
				(((a3 as u64)) as *mut u8).write_unaligned((((v37 >= v42)) as u8));
				v49 = ((((a3 as u64)) as *const u8).read_unaligned() != 0);
				if v49 {
					v71 = (((v39.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v74 = i1693462925f426ae(cx, fp.wrapping_add(20480), v2, v39, 0u32, v71.wrapping_add(v37).wrapping_sub(v42), 1u32, 0u64);
					v76 = (((v74 as i64)) as u32);
					v80 = v76;
					break 'b10;
				} else {
					v78 = v36.wrapping_add(v37);
					v80 = v78;
					break 'b10;
				}
			}
			(((a2 as u64)) as *mut u32).write_unaligned(v80);
			v82 = (fp as u64).wrapping_add(16384);
			core::ptr::copy((v20 as u64) as *const u8, (v82 as u64) as *mut u8, 80);
			v84 = orr_r(v40, v2);
			(v86, v87, v88, v89, v90, v91) = (v84, v35, v36, v37, v39, v41);
			break 'b9;
		}
		v92 = bic_r(v2, v86);
		v93 = any(&v92);
		if v93 {
			v95 = v38.wrapping_add(1u32);
			if v93 {
				(v35, v36, v37, v38, v39, v40, v41) = (v87, v88, v89, v95, v90, v86, v91);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

