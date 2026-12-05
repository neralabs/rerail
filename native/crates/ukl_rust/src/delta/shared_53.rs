//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `wv_given`, called.
pub(super) unsafe fn iaf16bd627941cf98(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: u64;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v68: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v87: R<4>;
	let mut v88: R<4>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v111: R<4>;
	let mut v118: R<2>;
	let mut v119: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v168: R<2>;
	let mut v169: R<4>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v181: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: bool;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v217: R<4>;
	let mut v221: R<2>;
	let mut v222: R<4>;
	let mut v226: R<2>;
	let mut v232: R<2>;
	let mut v235: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v242: R<2>;
	'b5: {
		v4 = k;
		v26 = (l64(a0)[first(&v4) & 7] as u64);
		v28 = eq64(a0, splat64(v26 as u64));
		v29 = bic_r(v4, v28);
		v30 = (l64(a1)[first(&v4) & 7] as u64);
		v32 = eq64(a1, splat64(v30 as u64));
		v33 = bic_r(v4, v32);
		v34 = orr_r(v29, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = add64(a0, splat64(184u64 as u64));
				v38 = lda_u64(v37, v4);
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v4);
				v44 = lda_u32(add64(v40, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v4);
				v45 = i1cd38c58c7b913f5(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v4, v38, v44);
				v46 = ceq_r(v45, splat(4294967295u32 as u32));
				v47 = v46;
				v48 = bic_r(v4, v47);
				v49 = any(&v48);
				if v49 {
					v55 = add64(a0, splat64(192u64 as u64));
					v56 = lda_u64(v55, v48);
					v57 = lda_u64(v55, v48);
					v59 = lda_u32(add64(a0, splat64(200u64 as u64)), v48);
					v61 = lda_u32(add64(v57, splat64(324u64 as u64)), v48);
					v68 = lda_u32(add64(v56, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v61, v59), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v75 = lda_u32(add64(a1, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v68), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v48);
					v77 = bsl_r(v48, cne_r(v75, v45), v46);
					v80 = v77;
					break 'b6;
				} else {
					v80 = v46;
					break 'b6;
				}
			}
			'b9: {
				v81 = v80;
				v82 = bic_r(v4, v81);
				v83 = any(&v82);
				if v83 {
					v85 = add64(a0, splat64(208u64 as u64));
					v86 = add64(a0, splat64(192u64 as u64));
					v87 = lda_u64(v86, v82);
					v88 = lda_u64(v86, v82);
					v90 = lda_u32(add64(a0, splat64(200u64 as u64)), v82);
					v92 = lda_u32(add64(v88, splat64(324u64 as u64)), v82);
					v99 = lda_u32(add64(v87, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v92, v90), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v82);
					v100 = i997a9f7b10b11140(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v82, v85, v99);
					v102 = bsl_r(v82, ceq_r(v100, R([vdupq_n_u32(0); 2])), v80);
					v105 = v102;
					break 'b9;
				} else {
					v105 = v80;
					break 'b9;
				}
			}
			v106 = v105;
			v107 = and_r(v4, v106);
			v108 = bic_r(v4, v107);
			v109 = any(&v108);
			if v109 {
				v111 = lda_u64(v37, v108);
				v118 = lda_u32(add64(v111, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v45), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v119 = add64(a0, splat64(192u64 as u64));
				v120 = lda_u64(v119, v108);
				v121 = lda_u64(v119, v108);
				v123 = lda_u32(add64(a0, splat64(200u64 as u64)), v108);
				v125 = lda_u32(add64(v121, splat64(324u64 as u64)), v108);
				v132 = lda_u32(add64(v120, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v125, v123), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v108);
				v134 = ceq_r(v118, splat(4294967295u32 as u32));
				v135 = and_r(v108, v134);
				v136 = orr_r(v107, v135);
				v137 = bic_r(v108, v136);
				v138 = any(&v137);
				if v138 {
					(v143, v144, v145, v146) = (v137, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v136);
					'l14: loop {
						'b19: {
							v147 = any(&v143);
							if v147 {
								v154 = lda_u64(v39, v143);
								v158 = lda_u32(add64(v154, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v143);
								v160 = clt_r(v144, v158);
								v161 = and_r(v143, v160);
								v162 = any(&v161);
								if v162 {
									'b22: {
										v168 = add_r(a2, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v144))));
										v169 = lda_u64(v39, v161);
										v172 = lda_u32(add64(v169, cat_w(v168, R([vdupq_n_u32(0); 2]))), v161);
										v173 = ceq_r(v172, splat(3u32 as u32));
										v174 = v173;
										v175 = and_r(v161, v174);
										v176 = any(&v175);
										if v176 {
											v179 = lda_u64(v37, v175);
											v180 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v179, v45, v118, v132, v144);
											v181 = lda_u64(v37, v175);
											v182 = lda_u64(v39, v175);
											v186 = lda_u32(add64(v182, cat_w(add_r(v168, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v175);
											v189 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v175, a0, v181, v45, v118, v132, and_r(R(core::array::from_fn(|r| vshlq_u32(v186.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32)));
											v191 = bsl_r(v175, ne64(v180, v189), v173);
											v194 = v191;
											break 'b22;
										} else {
											v194 = v173;
											break 'b22;
										}
									}
									'b27: {
										v195 = v194;
										v196 = and_r(v161, v195);
										v197 = bsl_r(v196, splat(if false { u32::MAX } else { 0 }), v145);
										v198 = orr_r(v146, v196);
										v199 = bic_r(v161, v198);
										v200 = any(&v199);
										if v200 {
											'b28: {
												v202 = ceq_r(v172, splat(4u32 as u32));
												v204 = orr_r(v202, ceq_r(v172, splat(5u32 as u32)));
												v205 = v204;
												v206 = and_r(v199, v205);
												v207 = any(&v206);
												if v207 {
													v215 = lda_u64(v37, v206);
													v216 = i0fcfa59e2136ae4d(Cx { fp: cx.fp.wrapping_add(11776), ..cx }, v206, a0, v215, v45, v118, v132, v144);
													v217 = lda_u64(v39, v206);
													v221 = lda_u32(add64(v217, cat_w(add_r(v168, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v222 = cat_w(v221, R([vdupq_n_u32(0); 2]));
													v226 = lda_u32(add64(v217, cat_w(add_r(v168, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v206);
													v232 = bsl_r(v206, ne64(v216, orr_r(v222, shl64(cat_w(v226, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v204);
													v235 = v232;
													break 'b28;
												} else {
													v235 = v204;
													break 'b28;
												}
											}
											v236 = v235;
											v237 = and_r(v199, v236);
											v238 = bsl_r(v237, splat(if false { u32::MAX } else { 0 }), v197);
											v239 = orr_r(v198, v237);
											(v210, v211) = (v239, v238);
											break 'b27;
										} else {
											(v210, v211) = (v198, v197);
											break 'b27;
										}
									}
									v212 = bic_r(v161, v210);
									v213 = any(&v212);
									if v213 {
										v242 = bsl_r(v212, add_r(v144, splat(1u32 as u32)), v144);
										(v143, v144, v145, v146) = (v212, v242, v211, v210);
										continue 'l14;
									} else {
										(v149, v150) = (v210, v211);
										break 'b19;
									}
								} else {
									(v149, v150) = (v146, v145);
									break 'b19;
								}
							} else {
								(v149, v150) = (v146, v145);
								break 'b19;
							}
						}
						v151 = bic_r(v137, v149);
						v152 = bsl_r(v151, splat(if true { u32::MAX } else { 0 }), v150);
						v53 = v152;
						break 'b5;
					}
				} else {
					v53 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v53 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v51 = i18f5be7241d2e39e(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v26, v30, a2);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `clif_f16_width`, called.
pub(super) unsafe fn iaf628212e35bb8a7(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v29: R<2>;
	let mut v30: u32;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v34: u32;
	'b3: {
		v0 = k;
		v9 = (l64(a0)[first(&v0) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v0, v11);
		v13 = (l64(a1)[first(&v0) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v0, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v0) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v0, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v29 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v30 = 4u32.wrapping_mul(a3);
			v32 = and_r(R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((v30 as u32) % 32) as i32))))), splat(15u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = ibf19862febecc379(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v9, v13, v18, a3);
			v36 = splat(v34 as u32);
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_digests`'s chunk of every lane.
pub(super) unsafe fn iaf6bf9906a393233(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i2e459e08593b6eff(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `wave_map_count_items_inner`, called.
pub(super) unsafe fn iafca5e5778e65171(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: bool;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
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
	let mut v139: R<4>;
	let mut v142: u32;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<2>;
	let mut v150: u32;
	let mut v153: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = cne_r(a27, splat(0u32 as u32));
	v56 = and_r(v7, v55);
	v57 = bic_r(v7, v56);
	v58 = any(&v57);
	if v58 {
		'b7: {
			if ((v43 == 0u32)) {
				v63 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v57, 176);
				v65 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
				v67 = ne64(v65, splat64(0u64 as u64));
				v68 = and_r(v57, v67);
				v69 = any(&v68);
				if v69 {
					sta_u32(add64(v65, splat64(0u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(4u64 as u64)), v68, splat(0u32 as u32));
					sta_u32(add64(v65, splat64(8u64 as u64)), v68, splat(0u32 as u32));
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v58 {
				if ((0u32 < v45)) {
					v81 = 0u32;
					'l13: loop {
						'b18: {
							v87 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v88 = a4.wrapping_add(v87);
							v89 = a5.wrapping_add(v87);
							v94 = (((v88.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
										v118 = bsl_r(v57, splat(if ((v116 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
										v120 = v118;
										break 'b19;
									}
								}
								v122 = bsl_r(v57, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
								v109 = v122;
								break 'b18;
							} else {
								v109 = splat(if v95 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v110 = v109;
							v111 = and_r(v57, v110);
							v112 = any(&v111);
							if v112 {
								v127 = v88.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v57, v110);
							if v112 {
								v138 = a1.wrapping_add((((v81.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
								v139 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 8], &v111, 176);
								v142 = (((v138.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v143 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
						if v58 {
							v153 = v81.wrapping_add(1u32);
							if v58 {
								if ((v153 < v45)) {
									v81 = v153;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_col_at`, called.
pub(super) unsafe fn iafcad3172f383bf4(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v3: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	v3 = k;
	v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
	v19 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v21 = cat_w(and_r(a2, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]));
	v23 = add64(shrv64(v19, and_r(lo::<2, 4>(v21), splat(63))), splat64(1u64 as u64));
	v24 = { let w0 = l64(v23); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
	v26 = sub_r(splat(63u32 as u32), (lo::<2, 4>(v24)));
	v32 = sub64(v19, shlv64(add64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(and_r(v26, splat(63u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(18446744073709551615u64 as u64)), and_r(lo::<2, 4>(v21), splat(63))));
	v33 = add_r(a2, v26);
	v35 = add_r(v33, splat(((18446744073709551614u64 as u32)) as u32));
	v36 = and_r(v35, splat(63u32 as u32));
	v39 = lo::<2, 4>(shrv64(v32, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))));
	v41 = add_r(R(core::array::from_fn(|r| vshlq_u32(v26.0[r], vdupq_n_s32((((2u32 as u32) % 32) as i32))))), v39);
	v43 = clt_r(v36, splat(32u32 as u32));
	v44 = bic_r(v3, v43);
	v47 = bsl_r(v44, splat(0u32 as u32), R(core::array::from_fn(|r| vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(and_r(v35, splat(31u32 as u32)).0[r], vdupq_n_u32(31)))))));
	v49 = add_r(v47, splat(((18446744073709551615u64 as u32)) as u32));
	v51 = and_r((lo::<2, 4>(v32)), v49);
	v54 = add_r(add_r(a1, R(core::array::from_fn(|r| vshlq_u32(v41.0[r], vdupq_n_s32((((3u32 as u32) % 32) as i32)))))), splat(8u32 as u32));
	v57 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v54), 1);
	v58 = add_r(a1, v57);
	return add_r(v58, mul_r(v51, v18));
}

/// `wave_seed_open`'s chunk of every lane.
pub(super) unsafe fn ib005302af4d1e978(cx: Cx) {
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
	if7ba3cb776cd0421(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_head_write_items`'s chunk of every lane.
pub(super) unsafe fn ib01a416849315721(cx: Cx) {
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
	ia335e534d7815a49(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `delta_tab`, called.
pub(super) unsafe fn ib020d43a798c8abd(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64) {
	let mut v0: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u64;
	v0 = k;
	v24 = (cx.fp as u64).wrapping_add(5632);
	(((v24 as u64)) as *mut u64).write_unaligned(a0);
	v26 = v24.wrapping_add(8u64);
	v27 = (cx.fp as u64).wrapping_add(11264);
	i0ea07549cc44b5a5(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v0, a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21);
	v29 = (cx.fp as u64).wrapping_add(33280);
	core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 168);
	core::ptr::copy((v27 as u64) as *const u8, (v26 as u64) as *mut u8, 168);
	v32 = (cx.fp as u64).wrapping_add(16896);
	core::ptr::copy((v24 as u64) as *const u8, (v32 as u64) as *mut u8, 176);
	return ;
}

/// `merge_segments_items`'s chunk of every lane.
pub(super) unsafe fn ib03d1287e5d9f6fb(cx: Cx) {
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
	i4fac560c408a5b87(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `intern_hash_items_inner`, called.
pub(super) unsafe fn ib03dcfe48282a72a(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v7: R<2>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v67: R<4>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v85: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v98: u32;
	let mut v99: bool;
	let mut v109: u32;
	let mut v110: bool;
	let mut v113: R<2>;
	let mut v124: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v126: R<2>;
	let mut v131: u64;
	let mut v132: u32;
	let mut v137: R<2>;
	let mut v142: u64;
	let mut v145: u64;
	let mut v146: R<4>;
	let mut v148: R<4>;
	let mut v151: u32;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v163: u32;
	let mut v166: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v61, 176);
				v69 = i01424d517342ba6b(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				v71 = ne64(v69, splat64(0u64 as u64));
				v72 = and_r(v61, v71);
				v73 = any(&v72);
				if v73 {
					sta_u32(add64(v69, splat64(0u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(4u64 as u64)), v72, splat(0u32 as u32));
					sta_u32(add64(v69, splat64(8u64 as u64)), v72, splat(0u32 as u32));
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
				if ((0u32 < v47)) {
					v85 = 0u32;
					'l13: loop {
						'b18: {
							v91 = ((v85.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v92 = a4.wrapping_add(v91);
							v93 = a5.wrapping_add(v91);
							v98 = (((v92.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								'b19: {
									v109 = (((v93.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v110 = (v109 != 0u32);
									if v110 {
										v124 = splat(if v110 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v120 = (((v93.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v122 = bsl_r(v61, splat(if ((v120 != 0u32)) { u32::MAX } else { 0 }), splat(if v110 { u32::MAX } else { 0 }));
										v124 = v122;
										break 'b19;
									}
								}
								v126 = bsl_r(v61, ceq_r(v124, R([vdupq_n_u32(0); 2])), splat(if v99 { u32::MAX } else { 0 }));
								v113 = v126;
								break 'b18;
							} else {
								v113 = splat(if v99 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v114 = v113;
							v115 = and_r(v61, v114);
							v116 = any(&v115);
							if v116 {
								v131 = v92.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v132 = (((v131 as u64)) as *const u32).read_unaligned();
								(((v131 as u64)) as *mut u32).write_unaligned(v132.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v137 = bic_r(v61, v114);
							if v116 {
								v142 = a1.wrapping_add((((v85.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v145 = a2.wrapping_add(((v85.wrapping_mul(v51) as u64)));
								v146 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v52 as u64); 8], &v115, 176);
								v148 = fla((cx.fp as u64).wrapping_add(27904), 32);
								cpy(at((cx.fp as u64).wrapping_add(27904), iota(0), 32), [(v145 as u64); 8], &v115, 32);
								v151 = (((v142.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v152 = i93e6dc94b91c9e64(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v115, v146, splat(v151 as u32));
								v153 = fla((cx.fp as u64).wrapping_add(27920), 32);
								v154 = ld_u64(((cx.fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v158 = lda_u32(add64(add64(v152, v154), splat64(24u64 as u64)), v115);
								v161 = v158;
								break 'b25;
							} else {
								v161 = splat(v44 as u32);
								break 'b25;
							}
						}
						v163 = (words2(bsl_r(v137, splat(0u32 as u32), v161))[first(&v61) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v92, a3, v163);
						if v62 {
							v166 = v85.wrapping_add(1u32);
							if v62 {
								if ((v166 < v47)) {
									v85 = v166;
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `sk_byte`, called.
pub(super) unsafe fn ib048dce55672c92e(cx: Cx, k: R<2>, a0: u64) -> u8 {
	let mut v2: R<2>;
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v25: u8;
	let mut v17: u64;
	let mut v18: u32;
	let mut v23: u8;
	'b3: {
		v2 = k;
		v8 = a0.wrapping_add(8u64);
		v9 = (((v8 as u64)) as *const u32).read_unaligned();
		v11 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((v9 >= v11)) {
			(((a0.wrapping_add(16u64) as u64)) as *mut u8).write_unaligned((false as u8));
			v25 = 0u8;
			break 'b3;
		} else {
			v17 = (((a0 as u64)) as *const u64).read_unaligned();
			v18 = (((v8 as u64)) as *const u32).read_unaligned();
			(((v8 as u64)) as *mut u32).write_unaligned(v18.wrapping_add(1u32));
			v23 = (((v17.wrapping_add(((v18 as u64))) as u64)) as *const u8).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	return v25;
}

/// `semi_change_semi_items`'s chunk of every lane.
pub(super) unsafe fn ib07553f89b8a5b8c(cx: Cx) {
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
	i7c0804c078eecff2(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `cache_hash`, called.
pub(super) unsafe fn ib0eac98b12e0fc14(cx: Cx, k: R<2>, a0: R<2>, a1: u32, a2: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v39: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v34: u64;
	let mut v36: R<4>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v50: R<2>;
	let mut v54: u32;
	'b5: {
		v4 = k;
		v14 = (l64(a2)[first(&v4) & 7] as u64);
		v16 = eq64(a2, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			'b7: {
				if ((0u32 < a1)) {
					(v26, v27) = (0u32, splat64(0u64 as u64));
					'l6: loop {
						v31 = lda_u32(add64(a2, splat64((((v26 as u64)).wrapping_mul(4u64)) as u64)), v4);
						v32 = cat_w(v31, R([vdupq_n_u32(0); 2]));
						v34 = (16u32.wrapping_mul(v26) as u64);
						v36 = orr_r(v27, shl64(v32, (v34 as u32) % 64));
						v37 = any(&v4);
						if v37 {
							v54 = v26.wrapping_add(1u32);
							if v37 {
								if ((v54 < a1)) {
									(v26, v27) = (v54, v36);
									continue 'l6;
								} else {
									v39 = v36;
									break 'b7;
								}
							} else {
								v39 = v36;
								break 'b7;
							}
						} else {
							v39 = v36;
							break 'b7;
						}
					}
				} else {
					v39 = splat64(0u64 as u64);
					break 'b7;
				}
			}
			v40 = cat_w(a0, R([vdupq_n_u32(0); 2]));
			v44 = mul64(eor_r(v40, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
			v46 = eor_r(v44, mul64(v39, splat64(14029467366897019727u64 as u64)));
			v50 = lo::<2, 4>(shr64(eor_r(v46, shr64(v46, (29u64 as u32) % 64)), (32u64 as u32) % 64));
			v24 = v50;
			break 'b5;
		} else {
			v22 = i9f249a47b5000a1b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, a0, a1, v14);
			v24 = v22;
			break 'b5;
		}
	}
	return v24;
}

/// `probe_price`, called.
pub(super) unsafe fn ib12430cc5e0a1e99(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<4>;
	let mut v16: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v45: R<4>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	v3 = k;
	(v13, v14, v15) = (v3, a1, splat64(0u64 as u64));
	'l1: loop {
		v16 = any(&v13);
		if v16 {
			v19 = cne_r(v14, splat(4294967295u32 as u32));
			v20 = and_r(v13, v19);
			v21 = any(&v20);
			if v21 {
				'b8: {
					v24 = fla((cx.fp as u64).wrapping_add(6912), 80);
					v25 = fla((cx.fp as u64).wrapping_add(9472), 80);
					ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v20, a0, v14);
					v27 = fla((cx.fp as u64).wrapping_add(22016), 80);
					cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(22016), &v20, 80);
					cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(9472), &v20, 80);
					v31 = and_r((lo::<2, 4>(a2)), splat(15u32 as u32));
					v32 = fla((cx.fp as u64).wrapping_add(6976), 80);
					v33 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6976)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
					v34 = v33;
					v35 = and_r(v20, v34);
					v36 = bic_r(v20, v34);
					v37 = cgt_r(a3, splat(0u32 as u32));
					v38 = v37;
					v39 = and_r(v35, v38);
					v40 = ld_u64(((cx.fp as u64).wrapping_add(6912)) as *const u8, iota(0), 80);
					v45 = lda_u64(add64(v40, cat_w(add_r(splat(648u32 as u32), mul_r(splat(8u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v39);
					v48 = and_r(and_r(v37, ne64(v45, splat64(0u64 as u64))), splat(1));
					v49 = any(&v36);
					if v49 {
						v52 = i09e8847cfbe10c27(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v36, v24, a2, a3);
						v54 = bsl_r(v36, and_r(v52, splat(1)), v48);
						v57 = v54;
						break 'b8;
					} else {
						v57 = v48;
						break 'b8;
					}
				}
				v59 = cne_r(v57, R([vdupq_n_u32(0); 2]));
				v60 = bic_r(v20, v59);
				v61 = fla((cx.fp as u64).wrapping_add(6960), 80);
				v62 = ld_u32(((cx.fp as u64).wrapping_add(6960)) as *const u8, iota(0), 80);
				v63 = fla((cx.fp as u64).wrapping_add(6956), 80);
				v64 = ld_u32(((cx.fp as u64).wrapping_add(6956)) as *const u8, iota(0), 80);
				v69 = bsl_w(v20, add64(v15, bsl_w(v60, cat_w(sub_r(v62, v64), R([vdupq_n_u32(0); 2])), splat64(1u64 as u64))), v15);
				v70 = fla((cx.fp as u64).wrapping_add(6964), 80);
				v71 = ld_u32(((cx.fp as u64).wrapping_add(6964)) as *const u8, iota(0), 80);
				v72 = bsl_r(v20, v71, v14);
				(v13, v14, v15) = (v20, v72, v69);
				continue 'l1;
			} else {
				return v15;
			}
		} else {
			return v15;
		}
	}
}

/// `enc_b`, called.
pub(super) unsafe fn ib13d432105be6e87(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v32: R<4>;
	let mut v35: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v41: R<4>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				v20 = a3;
				v21 = and_r(v1, v20);
				v22 = lda_u32(a1, v21);
				v25 = and_r(a3, ceq_r(v22, splat(0u32 as u32)));
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v35 = lda_u32(add64(a1, splat64(16u64 as u64)), v26);
					v37 = ife86544aec6f8fdb(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
					v40 = v37;
					break 'b6;
				} else {
					v40 = splat64(v8 as u64);
					break 'b6;
				}
			}
			v41 = bsl_w(v27, splat64((0i64 as i64) as u64), v40);
			v32 = v41;
			break 'b5;
		} else {
			v30 = i390b2c9854d232a0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `merge_pscan_inner`, called.
pub(super) unsafe fn ib174f54207d6cef4(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v7: R<2>;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u32;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v104: R<2>;
	let mut v101: u32;
	let mut v102: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v108: u32;
	let mut v117: R<2>;
	let mut v113: u32;
	let mut v115: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v127: R<4>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v130: u64;
	let mut v131: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v135: R<4>;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: R<4>;
	let mut v142: u32;
	let mut v143: u64;
	let mut v144: R<4>;
	let mut v146: R<4>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v118: R<2>;
	v7 = k;
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(63488);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v50) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v78 = a29.wrapping_sub(v62);
			v80 = ceq_r(a30, splat(0u32 as u32));
			v81 = and_r(v7, v80);
			v82 = any(&v81);
			if v82 {
				'b8: {
					v84 = a27.wrapping_add(0u64);
					v89 = (((v76.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v90 = (v78 >= v89);
					if v90 {
						v104 = splat(if v90 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v101 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v102 = (v101 != 0u32);
							if v102 {
								v117 = splat(if v102 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v113 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v115 = bsl_r(v81, splat(if ((v113 != 0u32)) { u32::MAX } else { 0 }), splat(if v102 { u32::MAX } else { 0 }));
								v117 = v115;
								break 'b13;
							}
						}
						v118 = bsl_r(v81, v117, splat(if v90 { u32::MAX } else { 0 }));
						v104 = v118;
						break 'b8;
					}
				}
				v105 = v104;
				v106 = bic_r(v81, v105);
				v108 = (words2(bsl_r(v106, splat(0u32 as u32), splat(1u32 as u32)))[first(&v81) & 7] as u32);
				(((v84 as u64)) as *mut u32).write_unaligned(v108);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v95 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v96 = (v95 != 0u32);
		if v96 {
			return ;
		} else {
			v121 = fla((cx.fp as u64).wrapping_add(20992), 216);
			v122 = fla((cx.fp as u64).wrapping_add(27904), 216);
			i910d46b8baf53b6f(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v66, v69, false);
			v124 = fla((cx.fp as u64).wrapping_add(66560), 216);
			cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(66560), &v7, 216);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27904), &v7, 216);
			v127 = fla((cx.fp as u64).wrapping_add(34816), 64);
			v128 = v66.wrapping_add(4u64);
			v129 = (((v128 as u64)) as *const u32).read_unaligned();
			v130 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v129);
			v131 = fla((cx.fp as u64).wrapping_add(21204), 216);
			v132 = ld_u32(((cx.fp as u64).wrapping_add(21204)) as *const u8, iota(0), 216);
			v133 = fla((cx.fp as u64).wrapping_add(36864), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v130, v132);
			v135 = fla((cx.fp as u64).wrapping_add(49664), 64);
			cpyb((cx.fp as u64).wrapping_add(36864), (cx.fp as u64).wrapping_add(49664), &v7, 64);
			cpyb((cx.fp as u64).wrapping_add(34816), (cx.fp as u64).wrapping_add(36864), &v7, 64);
			v138 = (((v128 as u64)) as *const u32).read_unaligned();
			v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v138);
			v140 = fla((cx.fp as u64).wrapping_add(39168), 104);
			v142 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v143 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v52, v142);
			v144 = fla((cx.fp as u64).wrapping_add(46592), 64);
			cpyb((cx.fp as u64).wrapping_add(46592), (cx.fp as u64).wrapping_add(34816), &v7, 64);
			v146 = ld_u64(((cx.fp as u64).wrapping_add(46592)) as *const u8, iota(0), 64);
			v148 = lda_u32(add64(v146, splat64(4u64 as u64)), v7);
			v149 = fla((cx.fp as u64).wrapping_add(42496), 104);
			i00c8dd84ede31406(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, splat64(v143 as u64), v121, v148);
			v151 = fla((cx.fp as u64).wrapping_add(72704), 104);
			cpyb((cx.fp as u64).wrapping_add(42496), (cx.fp as u64).wrapping_add(72704), &v7, 104);
			cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(42496), &v7, 104);
			i1e89563b8b5b18fa(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v127, v139, a30, a31, a27, v77);
			i78cd75a7cb6ea088(Cx { fp: cx.fp.wrapping_add(46592), ..cx }, v7, v127, v140, a30, a31, a28);
			return ;
		}
	}
}

/// `clif_f16_end`, called.
pub(super) unsafe fn ib182d8b15868d919(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	v0 = k;
	v8 = i03c719ff9d8ba8cc(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v9 = i22dfbd55f34746f5(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, a2, a3);
	v11 = clt_r(v9, v8);
	v12 = bic_r(v0, v11);
	v13 = bsl_r(v12, v9, v8);
	v18 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = clt_r(v13, splat(v18 as u32));
	v21 = bic_r(v0, v20);
	return bsl_r(v21, splat(v18 as u32), v13);
}

/// `rr_view`, called.
pub(super) unsafe fn ib18ae2316e1de6f3(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64) {
	let mut v24: R<2>;
	let mut v49: u32;
	let mut v54: bool;
	let mut v77: u32;
	let mut v56: u64;
	let mut v58: u32;
	let mut v64: u64;
	let mut v66: u32;
	let mut v68: u64;
	let mut v70: u32;
	let mut v74: u32;
	let mut v105: u32;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: bool;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v126: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v133: u64;
	let mut v86: u8;
	let mut v87: u32;
	let mut v89: u8;
	let mut v90: u32;
	let mut v92: u8;
	let mut v93: u32;
	let mut v95: u32;
	let mut v97: u32;
	let mut v99: u8;
	let mut v102: u32;
	let mut v158: u32;
	let mut v159: u32;
	let mut v143: u32;
	let mut v163: u8;
	let mut v164: u32;
	let mut v168: u32;
	let mut v145: u64;
	let mut v194: u32;
	let mut v149: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v183: u64;
	let mut v184: u32;
	let mut v186: u64;
	let mut v189: u64;
	let mut v191: u32;
	let mut v202: u32;
	let mut v151: u64;
	let mut v153: u32;
	let mut v156: u32;
	let mut v136: u32;
	let mut v206: u64;
	let mut v211: u32;
	let mut v137: u64;
	let mut v221: u32;
	let mut v231: u32;
	let mut v234: u32;
	let mut v214: u64;
	let mut v216: u32;
	let mut v219: u32;
	v24 = k;
	v49 = 0u32;
	'l1: loop {
		'b6: {
			(((a2.wrapping_add((((v49 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(0u32);
			v54 = any(&v24);
			if v54 {
				v77 = v49.wrapping_add(1u32);
				if v54 {
					if ((v77 < 34u32)) {
						v49 = v77;
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b29: {
			'b13: {
				v56 = a2.wrapping_add(4u64);
				v58 = (((a0.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				(((v56 as u64)) as *mut u32).write_unaligned(v58);
				(((a2.wrapping_add(76u64) as u64)) as *mut u32).write_unaligned(255u32);
				(((a2.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(14641u32);
				v64 = a2.wrapping_add(92u64);
				v66 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				(((v64 as u64)) as *mut u32).write_unaligned(v66);
				v68 = a2.wrapping_add(100u64);
				v70 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				(((v68 as u64)) as *mut u32).write_unaligned(v70.wrapping_add(1u32));
				v74 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				if ((v74 == 1414548820u32)) {
					v105 = (((a0.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v105 == 927092801u32)) {
						'b17: {
							v109 = a0.wrapping_add(60u64);
							v110 = (((v109 as u64)) as *const u32).read_unaligned();
							v111 = (v110 == 1u32);
							(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(17u32);
							v114 = a2.wrapping_add(20u64);
							v116 = (((a0.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
							(((v114 as u64)) as *mut u32).write_unaligned(v116);
							v118 = a2.wrapping_add(24u64);
							v120 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
							(((v118 as u64)) as *mut u32).write_unaligned(v120);
							v122 = a2.wrapping_add(28u64);
							v124 = (((a0.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
							(((v122 as u64)) as *mut u32).write_unaligned(v124);
							v126 = a2.wrapping_add(32u64);
							v127 = (((v109 as u64)) as *const u32).read_unaligned();
							(((v126 as u64)) as *mut u32).write_unaligned(v127);
							v129 = a2.wrapping_add(36u64);
							v131 = (((a0.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
							(((v129 as u64)) as *mut u32).write_unaligned(v131);
							v133 = a2.wrapping_add(40u64);
							if v111 {
								v143 = 12u32;
								break 'b17;
							} else {
								v143 = 15u32;
								break 'b17;
							}
						}
						'b25: {
							(((v133 as u64)) as *mut u32).write_unaligned(v143);
							v145 = a2.wrapping_add(44u64);
							if v111 {
								v149 = 2863311531u32;
								break 'b25;
							} else {
								v149 = 2290649225u32;
								break 'b25;
							}
						}
						(((v145 as u64)) as *mut u32).write_unaligned(v149);
						v151 = a2.wrapping_add(96u64);
						v153 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						(((v151 as u64)) as *mut u32).write_unaligned(v153);
						v156 = (((a0.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v136 = v156;
						break 'b29;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			}
			v86 = (((a0.wrapping_add(36u64) as u64)) as *const u8).read_unaligned();
			v87 = (v86 as u32);
			v89 = (((a0.wrapping_add(37u64) as u64)) as *const u8).read_unaligned();
			v90 = (v89 as u32);
			v92 = (((a0.wrapping_add(38u64) as u64)) as *const u8).read_unaligned();
			v93 = (v92 as u32);
			v95 = (v87 | v90.wrapping_shl(4u32 as u32));
			v97 = (v95 | v93.wrapping_shl(8u32 as u32));
			v99 = (((a0.wrapping_add(10u64) as u64)) as *const u8).read_unaligned();
			v102 = (v97 | (((v99 as u32)).wrapping_shl(12u32 as u32)));
			(v158, v159) = (0u32, v102);
			'l16: loop {
				'b24: {
					v163 = (((a0.wrapping_add(((32u32.wrapping_add(v158) as u64))) as u64)) as *const u8).read_unaligned();
					v164 = (v163 as u32);
					v168 = (v159 | v164.wrapping_shl(16u32.wrapping_add(4u32.wrapping_mul(v158)) as u32));
					if v54 {
						v194 = v158.wrapping_add(1u32);
						if v54 {
							if ((v194 < 4u32)) {
								(v158, v159) = (v194, v168);
								continue 'l16;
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
				(((a2.wrapping_add(12u64) as u64)) as *mut u32).write_unaligned(16u32);
				(((a2.wrapping_add(16u64) as u64)) as *mut u32).write_unaligned(v168);
				v174 = a2.wrapping_add(20u64);
				v176 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
				(((v174 as u64)) as *mut u32).write_unaligned(v176);
				(((a2.wrapping_add(24u64) as u64)) as *mut u32).write_unaligned(1u32);
				v180 = a2.wrapping_add(28u64);
				v181 = 1u32.wrapping_add(v87);
				(((v180 as u64)) as *mut u32).write_unaligned(v181);
				v183 = a2.wrapping_add(32u64);
				v184 = v181.wrapping_add(v90);
				(((v183 as u64)) as *mut u32).write_unaligned(v184);
				v186 = a2.wrapping_add(36u64);
				(((v186 as u64)) as *mut u32).write_unaligned(v184.wrapping_add(v93));
				v189 = a2.wrapping_add(40u64);
				v191 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v189 as u64)) as *mut u32).write_unaligned(v191);
				v202 = 0u32;
				'l28: loop {
					'b36: {
						v206 = a2.wrapping_add((((11u32.wrapping_add(v202) as u64)).wrapping_mul(4u64)));
						v211 = (((a0.wrapping_add(((48u32.wrapping_add(4u32.wrapping_mul(v202)) as u64))) as u64)) as *const u32).read_unaligned();
						(((v206 as u64)) as *mut u32).write_unaligned(v211);
						if v54 {
							v221 = v202.wrapping_add(1u32);
							if v54 {
								if ((v221 < 8u32)) {
									v202 = v221;
									continue 'l28;
								} else {
									break 'b36;
								}
							} else {
								break 'b36;
							}
						} else {
							break 'b36;
						}
					}
					v214 = a2.wrapping_add(96u64);
					v216 = (((a0.wrapping_add(80u64) as u64)) as *const u32).read_unaligned();
					(((v214 as u64)) as *mut u32).write_unaligned(v216);
					v219 = (((a0.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
					v136 = v219;
					break 'b29;
				}
			}
		}
		'b37: {
			v137 = a2.wrapping_add(120u64);
			if ((a1 > ((v136 as u64)))) {
				v231 = v136.wrapping_add(7u32).checked_div(8u32).unwrap_or(0).wrapping_mul(8u32);
				v234 = v231;
				break 'b37;
			} else {
				v234 = 0u32;
				break 'b37;
			}
		}
		(((v137 as u64)) as *mut u32).write_unaligned(v234);
		return ;
	}
}

/// `cache_commit_commit_items`'s chunk of every lane.
pub(super) unsafe fn ib1b3cee8e0e0f305(cx: Cx) {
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
	ib3cd43196f961eae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_retract_scan_inner`, called.
pub(super) unsafe fn ib1c26ad2ec12c350(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v10: R<2>;
	let mut v61: u32;
	let mut v63: u32;
	let mut v64: u32;
	let mut v65: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v106: bool;
	let mut v109: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v133: u32;
	let mut v134: u64;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v141: u32;
	let mut v143: u32;
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v161: bool;
	let mut v158: u32;
	let mut v159: bool;
	let mut v154: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<4>;
	let mut v169: u32;
	let mut v171: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v263: bool;
	let mut v176: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v265: R<4>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: bool;
	let mut v277: R<2>;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v184: R<2>;
	let mut v187: R<2>;
	let mut v189: R<4>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v281: bool;
	let mut v486: u64;
	let mut v487: u64;
	let mut v202: R<2>;
	let mut v205: R<2>;
	let mut v289: R<2>;
	let mut v290: R<2>;
	let mut v291: bool;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: bool;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v285: R<2>;
	let mut v286: bool;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v322: R<2>;
	let mut v323: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v339: R<4>;
	let mut v233: bool;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v342: R<2>;
	let mut v235: bool;
	let mut v334: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v353: bool;
	let mut v483: R<2>;
	let mut v242: R<2>;
	let mut v245: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v355: R<2>;
	let mut v359: R<2>;
	let mut v360: R<4>;
	let mut v361: u32;
	let mut v362: R<2>;
	let mut v364: R<2>;
	let mut v365: R<2>;
	let mut v366: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: bool;
	let mut v255: R<2>;
	let mut v369: u32;
	let mut v370: R<2>;
	let mut v371: R<4>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: R<2>;
	let mut v378: R<4>;
	let mut v379: bool;
	let mut v385: R<2>;
	let mut v386: R<2>;
	let mut v387: bool;
	let mut v381: R<2>;
	let mut v382: R<4>;
	let mut v390: R<2>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v395: R<2>;
	let mut v396: bool;
	let mut v399: R<2>;
	let mut v402: R<2>;
	let mut v405: R<2>;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v409: R<2>;
	let mut v410: bool;
	let mut v413: R<2>;
	let mut v414: R<4>;
	let mut v474: u32;
	let mut v419: R<2>;
	let mut v424: R<2>;
	let mut v422: R<2>;
	let mut v415: R<2>;
	let mut v416: bool;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v428: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v431: bool;
	let mut v471: R<2>;
	let mut v435: R<2>;
	let mut v438: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: bool;
	let mut v446: R<2>;
	let mut v452: bool;
	let mut v456: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v468: R<4>;
	v10 = k;
	v61 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3 as u64)) as *const u32).read_unaligned();
	v65 = (cx.fp as u64).wrapping_add(7936);
	v66 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v68 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v68 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	core::ptr::copy((v66 as u64) as *const u8, (v65 as u64) as *mut u8, 176);
	v71 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v75 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v61) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v63) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v93 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v98 = (((v89.wrapping_add((((0u32.wrapping_add(v64) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v93, splat(v98 as u32));
			v100 = v99;
			v101 = bic_r(v10, v100);
			v102 = any(&v101);
			if v102 {
				'b8: {
					v105 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v106 = (v105 != 0u32);
					if v106 {
						v121 = splat(if v106 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v119 = bsl_r(v101, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v106 { u32::MAX } else { 0 }));
						v121 = v119;
						break 'b8;
					}
				}
				v122 = bsl_r(v101, v121, v99);
				v109 = v122;
				break 'b7;
			} else {
				v109 = v99;
				break 'b7;
			}
		}
		v110 = v109;
		v111 = and_r(v10, v110);
		v112 = bic_r(v10, v111);
		v113 = any(&v112);
		if v113 {
			v125 = cne_r(v93, splat(0u32 as u32));
			v126 = and_r(v112, v125);
			v127 = orr_r(v111, v126);
			v128 = bic_r(v112, v127);
			v129 = any(&v128);
			if v129 {
				'b17: {
					v133 = (((v79.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v134 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v128, v65, v133);
					v136 = (((v79.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v137 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v128, v65, v136);
					v139 = (((v82.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v141 = (((v82.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v143 = (((v137.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v144 = (v141 == 4u32);
					if v144 {
						'b18: {
							v148 = (((v137.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v149 = (v148 == 0u32);
							if v149 {
								v161 = v149;
								break 'b18;
							} else {
								v158 = (((v137.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v159 = (v158 != 0u32);
								v161 = v159;
								break 'b18;
							}
						}
						v162 = splat(if v161 { u32::MAX } else { 0 });
						v163 = and_r(v128, v162);
						v164 = orr_r(v127, v163);
						v165 = bic_r(v128, v164);
						v166 = any(&v165);
						if v166 {
							v169 = (((v137.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
							v171 = (((v137.wrapping_add(368u64) as u64)) as *const u32).read_unaligned();
							(v174, v175) = (v165, splat(0u32 as u32));
							'l24: loop {
								v176 = any(&v174);
								if v176 {
									v179 = clt_r(v175, splat(v143 as u32));
									v180 = and_r(v174, v179);
									v181 = any(&v180);
									if v181 {
										'b41: {
											v184 = mul_r(splat(8u32 as u32), v175);
											v187 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v184, splat(5u32 as u32))));
											v189 = add64(splat64(v137 as u64), cat_w(v187, R([vdupq_n_u32(0); 2])));
											v190 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v180, v187), 1);
											v193 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v184, splat(2u32 as u32))));
											v196 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v180, v193), 1);
											v197 = cne_r(v196, splat(0u32 as u32));
											v198 = (v169 == 1u32);
											if v198 {
												v202 = bsl_r(v180, ceq_r(v190, splat(1u32 as u32)), splat(if v198 { u32::MAX } else { 0 }));
												v205 = v202;
												break 'b41;
											} else {
												v205 = splat(if v198 { u32::MAX } else { 0 });
												break 'b41;
											}
										}
										'b51: {
											v206 = v205;
											v207 = and_r(v180, v206);
											v210 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v184, splat(4u32 as u32))));
											v213 = ld_u32(base_on(&v207, 0u64.wrapping_add((v137 as u64))), ix_on(v207, v210), 1);
											v216 = and_r(v205, ceq_r(v213, splat(v171 as u32)));
											v217 = and_r(v180, v216);
											v218 = bic_r(v180, v216);
											v219 = any(&v217);
											if v219 {
												v222 = ceq_r(v197, R([vdupq_n_u32(0); 2]));
												v223 = bic_r(v217, v222);
												v226 = cle_r(sub_r(splat(4294967295u32 as u32), v196), splat(v171 as u32));
												v227 = bic_r(v223, v226);
												{ let i = words2(v187); stj_u32(v217, bsl_r(v223, bsl_r(v227, splat(7u32 as u32), splat(2u32 as u32)), splat(5u32 as u32)), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
												break 'b51;
											} else {
												break 'b51;
											}
										}
										'b65: {
											v233 = any(&v218);
											if v233 {
												'b68: {
													v235 = (v169 == 2u32);
													if v235 {
														v242 = bsl_r(v218, ceq_r(v190, splat(3u32 as u32)), splat(if v235 { u32::MAX } else { 0 }));
														v245 = v242;
														break 'b68;
													} else {
														v245 = splat(if v235 { u32::MAX } else { 0 });
														break 'b68;
													}
												}
												v247 = and_r(v245, v197);
												v248 = and_r(v218, v247);
												v249 = any(&v248);
												if v249 {
													{ let i = words2(v187); stj_u32(v248, splat(6u32 as u32), |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
													break 'b65;
												} else {
													break 'b65;
												}
											} else {
												break 'b65;
											}
										}
										v238 = bic_r(v180, v164);
										v239 = any(&v238);
										if v239 {
											v255 = bsl_r(v238, add_r(v175, splat(1u32 as u32)), v175);
											(v174, v175) = (v238, v255);
											continue 'l24;
										} else {
											(v152, v153) = (v165, v164);
											break 'b17;
										}
									} else {
										(v152, v153) = (v165, v164);
										break 'b17;
									}
								} else {
									(v152, v153) = (v165, v164);
									break 'b17;
								}
							}
						} else {
							(v152, v153) = (v165, v164);
							break 'b17;
						}
					} else {
						(v152, v153) = (v128, v127);
						break 'b17;
					}
				}
				v154 = any(&v152);
				if v154 {
					(v260, v261, v262) = (v152, splat(0u32 as u32), splat64(0u64 as u64));
					'l23: loop {
						'b31: {
							v263 = any(&v260);
							if v263 {
								v270 = clt_r(v261, splat(8u32 as u32));
								v271 = and_r(v260, v270);
								v272 = any(&v271);
								if v272 {
									(v277, v278, v279, v280) = (v271, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									'l34: loop {
										'b44: {
											v281 = any(&v277);
											if v281 {
												v289 = clt_r(v278, splat(v143 as u32));
												v290 = and_r(v277, v289);
												v291 = any(&v290);
												if v291 {
													'b52: {
														v294 = ia0f7e05dc79ddf6e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v290, v134, v137, v278, v139, v141);
														v296 = cne_r(v294, v261);
														v297 = and_r(v290, v296);
														v298 = bic_r(v290, v297);
														v299 = bic_r(v298, v153);
														v300 = any(&v299);
														if v300 {
															v306 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v278), splat(5u32 as u32))));
															v309 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v299, v306), 1);
															v311 = cne_r(v309, splat(6u32 as u32));
															v312 = bic_r(v299, v311);
															v313 = bsl_r(v312, splat(0u32 as u32), splat(1u32 as u32));
															v314 = ceq_r(v309, splat(6u32 as u32));
															v317 = orr_r(v314, ceq_r(v309, splat(7u32 as u32)));
															v318 = bic_r(v299, v317);
															v322 = bsl_r(v299, add_r(v279, add_r(v313, bsl_r(v318, splat(0u32 as u32), splat(1u32 as u32)))), v279);
															v323 = and_r(v299, v317);
															v325 = bsl_r(v323, add_r(v280, splat(1u32 as u32)), v280);
															(v328, v329) = (v322, v325);
															break 'b52;
														} else {
															(v328, v329) = (v279, v280);
															break 'b52;
														}
													}
													v330 = bic_r(v290, v153);
													v331 = any(&v330);
													if v331 {
														v334 = bsl_r(v330, add_r(v278, splat(1u32 as u32)), v278);
														(v277, v278, v279, v280) = (v330, v334, v328, v329);
														continue 'l34;
													} else {
														(v283, v284) = (v329, v328);
														break 'b44;
													}
												} else {
													(v283, v284) = (v280, v279);
													break 'b44;
												}
											} else {
												(v283, v284) = (v280, v279);
												break 'b44;
											}
										}
										'b55: {
											v285 = bic_r(v271, v153);
											v286 = any(&v285);
											if v286 {
												'b60: {
													if v144 {
														v342 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), v261));
														{ let i = words2(v342); stj_u32(v285, v283, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														break 'b60;
													} else {
														break 'b60;
													}
												}
												v349 = ceq_r(v284, splat(0u32 as u32));
												v350 = and_r(v285, v349);
												v351 = bic_r(v285, v350);
												v352 = bic_r(v351, v153);
												v353 = any(&v352);
												if v353 {
													v355 = add_r(splat(2u32 as u32), v261);
													v359 = ld_u32((0u64.wrapping_add((v79 as u64))) as *const u8, ix_on(v352, v355), 4);
													v360 = i947b070dd375b7ba(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v352, v65, v359);
													v361 = (words2(v284)[first(&v352) & 7] as u32);
													v362 = i909a05587015e102(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v352, v360, v361);
													v364 = ceq_r(v362, splat(4294967295u32 as u32));
													v365 = bic_r(v352, v364);
													v366 = bsl_r(v365, v362, splat(268435455u32 as u32));
													if v353 {
														(v369, v370, v371) = (0u32, v366, v262);
														'l75: loop {
															(v375, v376, v377, v378) = (v352, splat(0u32 as u32), v370, v371);
															'l76: loop {
																'b81: {
																	v379 = any(&v375);
																	if v379 {
																		v385 = clt_r(v376, splat(v143 as u32));
																		v386 = and_r(v375, v385);
																		v387 = any(&v386);
																		if v387 {
																			'b88: {
																				v390 = ia0f7e05dc79ddf6e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v386, v134, v137, v376, v139, v141);
																				v392 = cne_r(v390, v261);
																				v393 = and_r(v386, v392);
																				v394 = bic_r(v386, v393);
																				v395 = bic_r(v394, v153);
																				v396 = any(&v395);
																				if v396 {
																					'b91: {
																						v399 = mul_r(splat(8u32 as u32), v376);
																						v402 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v399, splat(5u32 as u32))));
																						v405 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v395, v402), 1);
																						v406 = cne_r(v405, splat(6u32 as u32));
																						v407 = ceq_r(v405, splat(6u32 as u32));
																						v409 = orr_r(v407, ceq_r(v405, splat(7u32 as u32)));
																						v410 = (v369 != 0u32);
																						if v410 {
																							v419 = and_r(ceq_r(v409, R([vdupq_n_u32(0); 2])), splat(1));
																							v424 = v419;
																							break 'b91;
																						} else {
																							v422 = and_r(ceq_r(v406, R([vdupq_n_u32(0); 2])), splat(1));
																							v424 = v422;
																							break 'b91;
																						}
																					}
																					v426 = cne_r(v424, R([vdupq_n_u32(0); 2]));
																					v427 = and_r(v395, v426);
																					v428 = orr_r(v393, v427);
																					v429 = bic_r(v395, v428);
																					v430 = bic_r(v429, v153);
																					v431 = any(&v430);
																					if v431 {
																						'b100: {
																							if v410 {
																								v435 = bsl_r(v430, v406, splat(if v410 { u32::MAX } else { 0 }));
																								v438 = v435;
																								break 'b100;
																							} else {
																								v438 = splat(if v410 { u32::MAX } else { 0 });
																								break 'b100;
																							}
																						}
																						'b103: {
																							v439 = v438;
																							v440 = and_r(v430, v439);
																							v441 = bic_r(v430, v439);
																							v442 = any(&v440);
																							if v442 {
																								v446 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v399, splat(6u32 as u32))));
																								{ let i = words2(v446); stj_u32(v440, v377, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								break 'b103;
																							} else {
																								break 'b103;
																							}
																						}
																						'b106: {
																							v452 = any(&v441);
																							if v452 {
																								v456 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v399, splat(3u32 as u32))));
																								{ let i = words2(v456); stj_u32(v441, v377, |j| ((0u64.wrapping_add((v137 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																								break 'b106;
																							} else {
																								break 'b106;
																							}
																						}
																						v463 = cne_r(v377, splat(268435455u32 as u32));
																						v464 = and_r(v430, v463);
																						v466 = bsl_r(v464, add_r(v377, splat(1u32 as u32)), v377);
																						v468 = bsl_w(v464, add64(v378, splat64(1u64 as u64)), v378);
																						(v413, v414) = (v466, v468);
																						break 'b88;
																					} else {
																						(v413, v414) = (v377, v378);
																						break 'b88;
																					}
																				} else {
																					(v413, v414) = (v377, v378);
																					break 'b88;
																				}
																			}
																			v415 = bic_r(v386, v153);
																			v416 = any(&v415);
																			if v416 {
																				v471 = bsl_r(v415, add_r(v376, splat(1u32 as u32)), v376);
																				(v375, v376, v377, v378) = (v415, v471, v413, v414);
																				continue 'l76;
																			} else {
																				(v381, v382) = (v413, v414);
																				break 'b81;
																			}
																		} else {
																			(v381, v382) = (v377, v378);
																			break 'b81;
																		}
																	} else {
																		(v381, v382) = (v377, v378);
																		break 'b81;
																	}
																}
																if v353 {
																	v474 = v369.wrapping_add(1u32);
																	if v353 {
																		if ((v474 < 2u32)) {
																			(v369, v370, v371) = (v474, v381, v382);
																			continue 'l75;
																		} else {
																			v339 = v382;
																			break 'b55;
																		}
																	} else {
																		v339 = v382;
																		break 'b55;
																	}
																} else {
																	v339 = v382;
																	break 'b55;
																}
															}
														}
													} else {
														v339 = v262;
														break 'b55;
													}
												} else {
													v339 = v262;
													break 'b55;
												}
											} else {
												v339 = v262;
												break 'b55;
											}
										}
										if v286 {
											v483 = bsl_r(v285, add_r(v261, splat(1u32 as u32)), v261);
											(v260, v261, v262) = (v285, v483, v339);
											continue 'l23;
										} else {
											v265 = v339;
											break 'b31;
										}
									}
								} else {
									v265 = v262;
									break 'b31;
								}
							} else {
								v265 = v262;
								break 'b31;
							}
						}
						v266 = bic_r(v152, v153);
						v267 = any(&v266);
						if v267 {
							v486 = v137.wrapping_add(344u64);
							v487 = (((v486 as u64)) as *const u64).read_unaligned();
							(((v486 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v487 as u64), v265))[last(&v266)] as u64));
							return ;
						} else {
							return ;
						}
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

/// `layer_kills_n`, called.
pub(super) unsafe fn ib1f84f8a683b9341(cx: Cx, k: R<2>, a0: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	'b5: {
		v1 = k;
		v6 = (l64(a0)[first(&v1) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 2]));
			v14 = v13;
			v15 = bic_r(v1, v14);
			v16 = any(&v15);
			if v16 {
				v22 = add64(a0, splat64(16u64 as u64));
				v23 = lda_u64(v22, v15);
				v24 = ic8d575705eb9a92a(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v15, v23);
				v25 = lda_u64(v22, v15);
				v27 = lda_u32(add64(v25, splat64(8u64 as u64)), v15);
				v29 = bsl_r(v15, sub_r(v24, v27), splat(0u32 as u32));
				v20 = v29;
				break 'b5;
			} else {
				v20 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v18 = i29b7045ec04d71fe(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6);
			v20 = splat(v18 as u32);
			break 'b5;
		}
	}
	return v20;
}

/// `po_colset`, called.
pub(super) unsafe fn ib202fb6e33304229(cx: Cx, k: R<2>, a0: R<2>, a1: R<2>, a2: R<4>) -> R<4> {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v16: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	v1 = k;
	sta_u32(a2, v1, splat(0u32 as u32));
	(v11, v12, v13) = (v1, splat(0u32 as u32), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v18 = clt_r(v12, a0);
				v21 = and_r(v18, clt_r(v12, splat(16u32 as u32)));
				v22 = and_r(v11, v21);
				v23 = any(&v22);
				if v23 {
					'b9: {
						v29 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v12.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
						v30 = and_r(v22, v29);
						v31 = any(&v30);
						if v31 {
							v34 = cat_w(v12, R([vdupq_n_u32(0); 2]));
							v35 = lda_u32(a2, v30);
							v40 = bsl_w(v30, orr_r(v13, shlv64(v34, and_r(lo::<2, 4>(cat_w(mul_r(splat(4u32 as u32), v35), R([vdupq_n_u32(0); 2]))), splat(63)))), v13);
							v41 = lda_u32(a2, v30);
							sta_u32(a2, v30, add_r(v41, splat(1u32 as u32)));
							v46 = v40;
							break 'b9;
						} else {
							v46 = v13;
							break 'b9;
						}
					}
					if v23 {
						v49 = bsl_r(v22, add_r(v12, splat(1u32 as u32)), v12);
						(v11, v12, v13) = (v22, v49, v46);
						continue 'l1;
					} else {
						v16 = v46;
						break 'b6;
					}
				} else {
					v16 = v13;
					break 'b6;
				}
			} else {
				v16 = v13;
				break 'b6;
			}
		}
		return v16;
	}
}

/// `wv_mode`, called.
pub(super) unsafe fn ib23e64e87f3a8c34(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<4>, a3: u64, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v6: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: u64;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<4>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<4>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v109: R<4>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: R<4>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v140: R<4>;
	let mut v141: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: u64;
	let mut v153: R<4>;
	let mut v154: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<2>;
	let mut v164: u32;
	let mut v167: R<4>;
	'b3: {
		v6 = k;
		v26 = add_r(a5, splat(12u32 as u32));
		v29 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v26), 1);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = (((a1.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v6, v34), 1);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i655cb78470945415(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v65, v82), 1);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i655cb78470945415(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, splat64(((v33 as i64)) as u64)));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v120, v83), 1);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = i655cb78470945415(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, splat64(((v33 as i64)) as u64)));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					'b22: {
						v159 = bic_r(v115, v157);
						if ((v33 == 0u32)) {
							v164 = 0u32;
							break 'b22;
						} else {
							v164 = 3u32;
							break 'b22;
						}
					}
					v167 = bsl_w(v159, splat64((((v164 as u64)).wrapping_shl(32u64 as u32)) as u64), v158);
					v69 = v167;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `enc_put`, called.
pub(super) unsafe fn ib2498bee15f97922(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u64, a4: u32, a5: u32, a6: u32, a7: u32, a8: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v33: u32;
	let mut v35: u32;
	let mut v37: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v45: i64;
	let mut v47: i64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v68: u32;
	let mut v88: u32;
	let mut v90: u32;
	let mut v106: R<2>;
	let mut v95: u32;
	let mut v96: u32;
	let mut v99: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v113: R<2>;
	let mut v120: R<2>;
	'b3: {
		v2 = k;
		v33 = (((a3 as u64)) as *const u32).read_unaligned();
		v35 = (((a3.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v37 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v41 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v43 = (((a3.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v45 = (((a3.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v47 = (((a3.wrapping_add(40u64) as u64)) as *const i64).read_unaligned();
		v49 = (((a3.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v51 = (((a3.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		(((a0.wrapping_add(((a2.wrapping_add(0u32) as u64))) as u64)) as *mut u32).write_unaligned(v33);
		(((a0.wrapping_add(((a2.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(v35);
		(((a0.wrapping_add(((a2.wrapping_add(8u32) as u64))) as u64)) as *mut u32).write_unaligned(v37);
		(((a0.wrapping_add(((a2.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(v39);
		v68 = a2.wrapping_add(16u32);
		(((a0.wrapping_add(((v68 as u64))) as u64)) as *mut u32).write_unaligned(v41);
		(((a0.wrapping_add(((v68.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
		(((a0.wrapping_add(((a2.wrapping_add(24u32) as u64))) as u64)) as *mut i64).write_unaligned(v43);
		(((a0.wrapping_add(((a2.wrapping_add(32u32) as u64))) as u64)) as *mut i64).write_unaligned(v45);
		(((a0.wrapping_add(((a2.wrapping_add(40u32) as u64))) as u64)) as *mut i64).write_unaligned(v47);
		v88 = a2.wrapping_add(48u32);
		i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v88, 0u32, 0u32, 8u32);
		v90 = a2.wrapping_add(56u32);
		i9138ecd1836eb6b6(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a0, v90, 0u32, 0u32, 8u32);
		if ((v33 == 0u32)) {
			v106 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v95 = (v49 as u32);
			v96 = (v51 as u32);
			v99 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v2, a8, 1u32, 8u32.wrapping_mul(v95.wrapping_add(v96)), 8u32);
			v101 = ceq_r(v99, splat(4294967295u32 as u32));
			v102 = and_r(v2, v101);
			v103 = bic_r(v2, v102);
			v104 = any(&v103);
			if v104 {
				i8f04f6fd7a8904ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v88, v99, v95, 8u32);
				i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v95, 0u32, a4, a5, a6, a7);
				if ((v96 == 0u32)) {
					v113 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					v106 = v113;
					break 'b3;
				} else {
					if v104 {
						i8f04f6fd7a8904ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a0, v90, add_r(v99, splat(8u32.wrapping_mul(v95) as u32)), v96, 8u32);
						i0bc5040a13468cb9(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v103, a1, a2, v96, 1u32, a4, a5, a6, a7);
						v120 = bsl_r(v103, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b3;
					} else {
						v106 = splat(if false { u32::MAX } else { 0 });
						break 'b3;
					}
				}
			} else {
				v106 = splat(if false { u32::MAX } else { 0 });
				break 'b3;
			}
		}
	}
	return v106;
}

/// `ic_run_start`, called.
pub(super) unsafe fn ib25f13895849d26e(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<2> {
	let mut v7: R<2>;
	let mut v11: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: bool;
	let mut v32: u64;
	let mut v33: R<4>;
	let mut v34: u64;
	let mut v35: R<4>;
	let mut v39: R<2>;
	let mut v44: u64;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<4>;
	let mut v66: R<2>;
	let mut v68: u64;
	let mut v71: u64;
	'b3: {
		v7 = k;
		v11 = 0u32;
		v16 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v20 = cge_r(a1, splat(v18 as u32));
		v21 = and_r(v7, v20);
		v22 = bic_r(v7, v20);
		v23 = any(&v21);
		if v23 {
			v26 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v26;
			break 'b3;
		} else {
			v29 = v11;
			break 'b3;
		}
	}
	'b8: {
		v30 = any(&v22);
		if v30 {
			'b9: {
				v32 = i41532665ed449ef5(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v22, a0);
				v33 = cat_w(a1, R([vdupq_n_u32(0); 2]));
				v34 = (v16 as u64);
				v35 = mul64(v33, splat64(v34 as u64));
				if ((v16 == 0u32)) {
					v44 = 0u64;
					break 'b9;
				} else {
					if ((v16 >= 64u32)) {
						v68 = (!0u64);
						v44 = v68;
						break 'b9;
					} else {
						v71 = 1u64.wrapping_shl(v34 as u32).wrapping_sub(1u64);
						v44 = v71;
						break 'b9;
					}
				}
			}
			v46 = lo::<2, 4>(shr64(v35, (6u64 as u32) % 64));
			v48 = lo::<2, 4>(and_r(v35, splat64(63u64 as u64)));
			v49 = mul_r(splat(8u32 as u32), v46);
			v52 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v49), 1);
			v53 = add_r(v49, splat(8u32 as u32));
			v56 = ld_u64((0u64.wrapping_add((v32 as u64))) as *const u8, ix_on(v22, v53), 1);
			v58 = shrv64(v52, and_r(lo::<2, 4>(cat_w(v48, R([vdupq_n_u32(0); 2]))), splat(63)));
			v59 = shl64(v56, (1u64 as u32) % 64);
			v66 = bsl_r(v22, (lo::<2, 4>(and_r(orr_r(v58, shlv64(v59, and_r(lo::<2, 4>(cat_w(sub_r(splat(63u32 as u32), v48), R([vdupq_n_u32(0); 2]))), splat(63)))), splat64(v44 as u64)))), splat(v29 as u32));
			v39 = v66;
			break 'b8;
		} else {
			v39 = splat(v29 as u32);
			break 'b8;
		}
	}
	return v39;
}

/// `rr_text`, called.
pub(super) unsafe fn ib27e6225865f0a65(cx: Cx, k: R<2>, a0: u64, a1: R<2>) {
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
	v6 = fla((cx.fp as u64).wrapping_add(512), 24);
	zrob((cx.fp as u64).wrapping_add(512), &v1, 24);
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	{ let i = words2(iota(0)); stj_u64(v1, splat64(v8 as u64), |j| (((cx.fp as u64).wrapping_add(512)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v10 = fla((cx.fp as u64).wrapping_add(520), 24);
	v11 = a0.wrapping_add(8u64);
	v12 = (((v11 as u64)) as *const u64).read_unaligned();
	v13 = a0.wrapping_add(40u64);
	v14 = (((v11 as u64)) as *const u64).read_unaligned();
	v15 = ica737b0b2a7a7f16(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v12, v13, v14, a1);
	{ let i = words2(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(520)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(524), 24);
	v18 = (((v11 as u64)) as *const u64).read_unaligned();
	v19 = (((v11 as u64)) as *const u64).read_unaligned();
	v20 = i4eff69dfb017dc8b(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v1, v18, v13, v19, a1);
	{ let i = words2(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(524)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v22 = fla((cx.fp as u64).wrapping_add(528), 24);
	{ let i = words2(iota(0)); stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(528)).wrapping_add(i[j] as u64 * 24)) as *mut u8); }
	v24 = fla((cx.fp as u64).wrapping_add(1536), 24);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `intern_made_scan`'s chunk of every lane.
pub(super) unsafe fn ib2be9b3874924fa8(cx: Cx) {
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
	ia22f981a744ae8b9(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wv_rhead`, called.
pub(super) unsafe fn ib2dfb50495877b6b(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: i32) -> R<2> {
	let mut v0: R<2>;
	let mut v7: R<2>;
	let mut v12: u32;
	let mut v17: u64;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v47: u32;
	let mut v48: bool;
	let mut v51: R<2>;
	let mut v58: bool;
	let mut v54: u64;
	let mut v55: u32;
	let mut v56: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v12 = 0u32;
		v17 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v18 = mul_r(splat(8u32 as u32), a1);
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(4u32 as u32))));
		v24 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v0, v21), 1);
		v26 = cne_r(v24, splat(4294967295u32 as u32));
		v27 = and_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			v32 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(2u32 as u32))));
			v35 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v27, v32), 1);
			(v38, v39) = (v27, v35);
			break 'b3;
		} else {
			(v38, v39) = (v7, splat(v12 as u32));
			break 'b3;
		}
	}
	'b8: {
		v40 = bic_r(v0, v38);
		v41 = any(&v40);
		if v41 {
			'b9: {
				v43 = a0.wrapping_add(208u64);
				v44 = (cx.fp as u64).wrapping_add(10752);
				core::ptr::copy((v43 as u64) as *const u8, (v44 as u64) as *mut u8, 56);
				v46 = (cx.fp as u64).wrapping_add(10792);
				v47 = (((v46 as u64)) as *const u32).read_unaligned();
				v48 = (v47 <= 1u32);
				if v48 {
					v58 = v48;
					break 'b9;
				} else {
					v54 = (cx.fp as u64).wrapping_add(10796);
					v55 = (((v54 as u64)) as *const u32).read_unaligned();
					v56 = (v55 == 2u32);
					v58 = v56;
					break 'b9;
				}
			}
			'b12: {
				v60 = splat(if ((!v58)) { u32::MAX } else { 0 });
				v61 = and_r(v40, v60);
				v62 = any(&v61);
				if v62 {
					v66 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v18, splat(3u32 as u32))));
					v69 = ld_u32((0u64.wrapping_add((v17 as u64))) as *const u8, ix_on(v61, v66), 1);
					v70 = bsl_r(v61, v69, v39);
					v71 = orr_r(v38, v61);
					(v74, v75) = (v71, v70);
					break 'b12;
				} else {
					(v74, v75) = (v38, v39);
					break 'b12;
				}
			}
			v76 = bic_r(v40, v74);
			v77 = any(&v76);
			if v77 {
				v79 = i7e4d62c3db61ef72(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, v17, a1, a2, a3);
				v80 = bsl_r(v76, v79, v75);
				v51 = v80;
				break 'b8;
			} else {
				v51 = v75;
				break 'b8;
			}
		} else {
			v51 = v39;
			break 'b8;
		}
	}
	return v51;
}

