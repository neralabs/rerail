//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `text_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id88dd56b0e938f1d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v12: u32;
	let mut v23: u64;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v92: bool;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v110: R<2>;
	let mut v111: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v128: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v149: R<2>;
	let mut v150: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v165: u32;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v197: bool;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v174: bool;
	let mut v178: bool;
	let mut v186: bool;
	let mut v182: bool;
	let mut v190: bool;
	let mut v195: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v12 = 0u32;
		v23 = (l64(a0)[first(&v5) & 15] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v5, v25);
		v27 = (l64(a1)[first(&v5) & 15] as u64);
		v29 = eq64(a1, splat64(v27 as u64));
		v30 = bic_r(v5, v29);
		v31 = orr_r(v26, v30);
		v32 = (l64(a2)[first(&v5) & 15] as u64);
		v34 = eq64(a2, splat64(v32 as u64));
		v35 = bic_r(v5, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			v39 = lda_u32(a1, v5);
			v40 = add64(a0, splat64(12u64 as u64));
			v41 = lda_u32(v40, v5);
			v43 = cge_r(v39, v41);
			v44 = and_r(v5, v43);
			v45 = bic_r(v5, v44);
			v46 = any(&v45);
			if v46 {
				'b9: {
					v52 = lda_u64(a0, v45);
					v53 = lda_u32(a1, v45);
					sta_u32(a1, v45, add_r(v53, splat(1u32 as u32)));
					v58 = lda_u8(add64(v52, cat_w(v53, R([vdupq_n_u32(0); 1]))), v45);
					v59 = v58;
					v61 = cne_r(lda_u8(add64(a0, splat64(16u64 as u64)), v45), R([vdupq_n_u32(0); 1]));
					v62 = ceq_r(v61, R([vdupq_n_u32(0); 1]));
					v65 = orr_r(v62, cne_r(v59, splat(92u32 as u32)));
					v66 = and_r(v45, v65);
					v67 = any(&v66);
					if v67 {
						v71 = clt_r(v59, splat(128u32 as u32));
						v72 = bic_r(v66, v71);
						v74 = clt_r(v59, splat(224u32 as u32));
						v75 = bic_r(v72, v74);
						v77 = clt_r(v59, splat(240u32 as u32));
						v78 = bic_r(v75, v77);
						v81 = bsl_r(v72, bsl_r(v75, bsl_r(v78, splat(4u32 as u32), splat(3u32 as u32)), splat(2u32 as u32)), splat(1u32 as u32));
						sta_u32(a2, v66, v59);
						(v90, v91) = (v66, splat(1u32 as u32));
						'l8: loop {
							'b16: {
								v92 = any(&v90);
								if v92 {
									v98 = clt_r(v91, v81);
									v99 = v98;
									v100 = and_r(v90, v99);
									v101 = lda_u32(a1, v100);
									v102 = lda_u32(v40, v100);
									v105 = and_r(v98, clt_r(v101, v102));
									v106 = and_r(v90, v105);
									v107 = any(&v106);
									if v107 {
										v110 = lda_u64(a0, v106);
										v111 = lda_u32(a1, v106);
										sta_u32(a1, v106, add_r(v111, splat(1u32 as u32)));
										v116 = lda_u8(add64(v110, cat_w(v111, R([vdupq_n_u32(0); 1]))), v106);
										v117 = v116;
										v119 = R(core::array::from_fn(|r| vshlq_u32(v117.0[r], vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v91).0[r], vdupq_n_u32(31))))));
										v120 = lda_u32(a2, v106);
										sta_u32(a2, v106, orr_r(v120, v119));
										v123 = bic_r(v106, v44);
										v124 = any(&v123);
										if v124 {
											v128 = bsl_r(v123, add_r(v91, splat(1u32 as u32)), v91);
											(v90, v91) = (v123, v128);
											continue 'l8;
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
							v94 = bic_r(v66, v44);
							v95 = bsl_r(v94, v81, splat(0u32 as u32));
							v96 = orr_r(v44, v94);
							(v85, v86) = (v96, v95);
							break 'b9;
						}
					} else {
						(v85, v86) = (v44, splat(0u32 as u32));
						break 'b9;
					}
				}
				v87 = bic_r(v45, v85);
				v88 = any(&v87);
				if v88 {
					'b21: {
						v131 = lda_u32(a1, v87);
						v132 = lda_u32(v40, v87);
						v134 = cge_r(v131, v132);
						v135 = and_r(v87, v134);
						v136 = any(&v135);
						if v136 {
							v139 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v135, splat(92u32 as u32), a2);
							v140 = bsl_r(v135, v139, v86);
							v141 = orr_r(v85, v135);
							(v144, v145) = (v141, v140);
							break 'b21;
						} else {
							(v144, v145) = (v85, v86);
							break 'b21;
						}
					}
					v146 = bic_r(v87, v144);
					v147 = any(&v146);
					if v147 {
						v149 = lda_u64(a0, v146);
						v150 = lda_u32(a1, v146);
						sta_u32(a1, v146, add_r(v150, splat(1u32 as u32)));
						v155 = lda_u8(add64(v149, cat_w(v150, R([vdupq_n_u32(0); 1]))), v146);
						v156 = v155;
						(v159, v160, v161, v162) = (v146, v146, v145, splat(v12 as u32));
						'l24: loop {
							v163 = any(&v159);
							if v163 {
								'b41: {
									'b40: {
										'b38: {
											'b39: {
												'b37: {
													'b36: {
														v165 = (words1(v156)[first(&v159) & 15] as u32);
														v167 = ceq_r(v156, splat(v165 as u32));
														v168 = and_r(v159, v167);
														v169 = bic_r(v159, v168);
														match v165 {
															34u32 => {
																v197 = any(&v168);
																if v197 {
																	v205 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v168, splat(34u32 as u32), a2);
																	v206 = bsl_r(v168, v205, v161);
																	(v172, v173) = (v9, v206);
																	break 'b36;
																} else {
																	(v159, v160, v161, v162) = (v169, v168, v161, v162);
																	continue 'l24;
																}
															}
															92u32 => {
																(v172, v173) = (v168, v161);
																break 'b36;
															}
															110u32 => {
																(v176, v177) = (v168, v161);
																break 'b37;
															}
															114u32 => {
																(v184, v185) = (v168, v161);
																break 'b38;
															}
															116u32 => {
																(v180, v181) = (v168, v161);
																break 'b39;
															}
															117u32 => {
																(v188, v189) = (v168, v161);
																break 'b40;
															}
															_ => {
																(v192, v193, v194) = (v168, v161, v162);
																break 'b41;
															}
														}
													}
													v174 = any(&v172);
													if v174 {
														v209 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v172, splat(92u32 as u32), a2);
														v210 = bsl_r(v172, v209, v173);
														(v176, v177) = (v9, v210);
														break 'b37;
													} else {
														(v159, v160, v161, v162) = (v169, v172, v173, v162);
														continue 'l24;
													}
												}
												v178 = any(&v176);
												if v178 {
													v213 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v176, splat(10u32 as u32), a2);
													v214 = bsl_r(v176, v213, v177);
													(v180, v181) = (v9, v214);
													break 'b39;
												} else {
													(v159, v160, v161, v162) = (v169, v176, v177, v162);
													continue 'l24;
												}
											}
											v182 = any(&v180);
											if v182 {
												v217 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v180, splat(9u32 as u32), a2);
												v218 = bsl_r(v180, v217, v181);
												(v184, v185) = (v9, v218);
												break 'b38;
											} else {
												(v159, v160, v161, v162) = (v169, v180, v181, v162);
												continue 'l24;
											}
										}
										v186 = any(&v184);
										if v186 {
											v221 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v184, splat(13u32 as u32), a2);
											v222 = bsl_r(v184, v221, v185);
											(v188, v189) = (v9, v222);
											break 'b40;
										} else {
											(v159, v160, v161, v162) = (v169, v184, v185, v162);
											continue 'l24;
										}
									}
									v190 = any(&v188);
									if v190 {
										'b56: {
											v225 = icb00f55747f46282(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v188, a0, a1);
											v227 = ceq_r(v225, splat(4294967295u32 as u32));
											v228 = and_r(v188, v227);
											v229 = bic_r(v188, v227);
											v230 = bsl_r(v228, splat(4294967295u32 as u32), v162);
											v231 = any(&v229);
											if v231 {
												v234 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v229, v225, a2);
												v235 = bsl_r(v229, v234, v230);
												v238 = v235;
												break 'b56;
											} else {
												v238 = v230;
												break 'b56;
											}
										}
										v239 = bsl_r(v188, v238, v189);
										(v192, v193, v194) = (v9, v239, v238);
										break 'b41;
									} else {
										(v159, v160, v161, v162) = (v169, v188, v189, v162);
										continue 'l24;
									}
								}
								v195 = any(&v192);
								if v195 {
									v241 = lda_u32(a1, v192);
									sta_u32(a1, v192, sub_r(v241, splat(1u32 as u32)));
									v244 = i331ab2e03d6fab9f(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v192, splat(92u32 as u32), a2);
									v245 = bsl_r(v192, v244, v193);
									(v159, v160, v161, v162) = (v169, v9, v245, v194);
									continue 'l24;
								} else {
									(v159, v160, v161, v162) = (v169, v192, v193, v194);
									continue 'l24;
								}
							} else {
								v50 = v161;
								break 'b5;
							}
						}
					} else {
						v50 = v145;
						break 'b5;
					}
				} else {
					v50 = v86;
					break 'b5;
				}
			} else {
				v50 = splat(0u32 as u32);
				break 'b5;
			}
		} else {
			v48 = i27a9a7acd6bc869b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v23, v27, v32);
			v50 = v48;
			break 'b5;
		}
	}
	return v50;
}

/// `house_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b6c8d375b1f2e3(cx: Cx) {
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
	iec673d65c12560e4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8bb56ec79588066(cx: Cx, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v7: u32;
	let mut v13: R<2>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v49: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v92: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v94: R<2>;
	let mut v57: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v67: R<2>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	v2 = k;
	v7 = 0u32;
	v13 = fla((cx.fp as u64).wrapping_add(1280), 4);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v2);
	{ let i = words1(iota(0)); stj_u32(v2, v15, |j| (((cx.fp as u64).wrapping_add(1280)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v18, v19, v20, v21, v22) = (v2, splat(v7 as u32), splat(0u32 as u32), splat64(0u64 as u64), splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v23 = any(&v18);
			if v23 {
				v31 = fla((cx.fp as u64).wrapping_add(1536), 4);
				v32 = id88dd56b0e938f1d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v18, a0, v13, v31);
				v33 = bsl_r(v18, v32, v19);
				v34 = cne_r(v32, splat(0u32 as u32));
				v37 = and_r(v34, cne_r(v33, splat(4294967295u32 as u32)));
				v38 = and_r(v18, v37);
				v39 = any(&v38);
				if v39 {
					(v44, v45, v46, v47, v48) = (v38, splat(0u32 as u32), v20, v21, v22);
					'l7: loop {
						v49 = any(&v44);
						if v49 {
							v52 = clt_r(v45, v33);
							v53 = and_r(v44, v52);
							v54 = any(&v53);
							if v54 {
								'b17: {
									v57 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(1536)) as *const u32).add(16 * r))));
									v61 = cat_w(and_r(R(core::array::from_fn(|r| vshlq_u32(v57.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(mul_r(splat(8u32 as u32), v45).0[r], vdupq_n_u32(31))))))), splat(255u32 as u32)), R([vdupq_n_u32(0); 1]));
									v62 = and_r(v46, splat(7));
									v67 = bsl_w(v53, orr_r(v47, shlv64(v61, and_r(lo::<1, 2>(cat_w(mul_r(splat(8u32 as u32), v62), R([vdupq_n_u32(0); 1]))), splat(63)))), v47);
									v69 = ceq_r(v62, splat(7u32 as u32));
									v70 = and_r(v53, v69);
									v71 = any(&v70);
									if v71 {
										v74 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v70, 0u64, 0u32, v48, v67);
										v75 = bsl_w(v70, v74, v48);
										v76 = bsl_w(v70, splat64(0u64 as u64), v67);
										(v79, v80) = (v76, v75);
										break 'b17;
									} else {
										(v79, v80) = (v67, v48);
										break 'b17;
									}
								}
								if v54 {
									v83 = bsl_r(v53, add_r(v45, splat(1u32 as u32)), v45);
									v85 = bsl_r(v53, add_r(v46, splat(1u32 as u32)), v46);
									(v44, v45, v46, v47, v48) = (v53, v83, v85, v79, v80);
									continue 'l7;
								} else {
									(v18, v19, v20, v21, v22) = (v38, v33, v46, v79, v80);
									continue 'l1;
								}
							} else {
								(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
								continue 'l1;
							}
						} else {
							(v18, v19, v20, v21, v22) = (v38, v33, v46, v47, v48);
							continue 'l1;
						}
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b12: {
			v27 = cne_r(and_r(v20, splat(7)), splat(0u32 as u32));
			v28 = and_r(v2, v27);
			v29 = any(&v28);
			if v29 {
				v88 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v28, 0u64, 0u32, v22, v21);
				v89 = bsl_w(v28, v88, v22);
				v92 = v89;
				break 'b12;
			} else {
				v92 = v22;
				break 'b12;
			}
		}
		v94 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, cat_w(v20, R([vdupq_n_u32(0); 1])));
		return v94;
	}
}

/// `fx_checked_here`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8e01de2f93067b4(cx: Cx, k: R<1>, a0: u64, a1: u32) -> bool {
	let mut v0: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v22: u32;
	let mut v28: u32;
	let mut v29: bool;
	let mut v34: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v47: bool;
	let mut v49: bool;
	let mut v51: bool;
	'b10: {
		'b5: {
			v0 = k;
			v15 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
			v17 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v19 = (((a0.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v21 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			v22 = 8u32.wrapping_mul(a1);
			v28 = (((v15.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(5u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v17 == 4u32);
			if v29 {
				if ((v19 == 1u32)) {
					v34 = (v28 == 1u32);
					if v34 {
						v43 = (((v15.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v22.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v44 = (v43 == v21);
						v47 = v44;
						break 'b10;
					} else {
						v47 = v34;
						break 'b10;
					}
				} else {
					break 'b5;
				}
			} else {
				break 'b5;
			}
		}
		if v29 {
			v49 = (v28 == 3u32);
			v47 = v49;
			break 'b10;
		} else {
			v51 = (v28 == 0u32);
			v47 = v51;
			break 'b10;
		}
	}
	return v47;
}

/// `consolidate_pscan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9084f3a13e1c7a5(cx: Cx) {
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
	i8fb9f1badac3d213(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `cache_hash`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id95f822006b66a4e(cx: Cx, k: R<1>, a0: R<1>, a1: u32, a2: u64) -> R<1> {
	let mut v4: R<1>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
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
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = cat_w(a0, R([vdupq_n_u32(0); 1]));
	v34 = mul64(eor_r(v30, splat64((((a1 as u64)).wrapping_shl(40u64 as u32)) as u64)), splat64(11400714819323198485u64 as u64));
	v36 = eor_r(v34, splat64(v29.wrapping_mul(14029467366897019727u64) as u64));
	return (lo::<1, 2>(shr64(eor_r(v36, shr64(v36, (29u64 as u32) % 64)), (32u64 as u32) % 64)));
}

/// `wv_held_before`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id96368dde0f13372(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: R<1>, a8: R<1>, a9: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	v0 = k;
	v18 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a9), splat(2u32 as u32))));
	v21 = ld_u32((0u64.wrapping_add((a4 as u64))) as *const u8, ix_on(v0, v18), 1);
	v22 = if9c2bb7531dbf9ac(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, a1, a2, a3, a4, a5, a6, a7, a8, v21);
	return v22;
}

/// `wave_source_count`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id966e5deda4bf12b(cx: Cx) {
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
	i5caec85ec184f612(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_passes_more`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9f87a8b6958293b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, false);
		v13 = fla((cx.fp as u64).wrapping_add(45056), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(45056), &v3, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v3, 208);
		v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(28672), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(28672), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v27);
		v29 = ld_u64(((cx.fp as u64).wrapping_add(20736)) as *const u8, iota(0), 64);
		v30 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v31 = add64(v29, splat64(12u64 as u64));
		v32 = lda_u32(v31, v3);
		v34 = cge_r(v32, v30);
		v35 = and_r(v3, v34);
		v36 = bic_r(v3, v35);
		v37 = any(&v36);
		if v37 {
			v39 = mul_r(splat(16u32 as u32), v32);
			sta_u32(v31, v36, v39);
			v41 = add64(v29, splat64(16u64 as u64));
			v42 = lda_u32(v41, v36);
			sta_u32(v41, v36, eor_r(v42, splat(1u32 as u32)));
			v46 = bsl_r(v36, clt_r(v39, v30), splat(if false { u32::MAX } else { 0 }));
			v49 = v46;
			break 'b3;
		} else {
			v49 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v49;
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida4069a83a57f3bc(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v13: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	'b5: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 15] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = any(&v10);
		if v11 {
			v13 = i4b3f522a4906baf6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
			v16 = ceq_r(cne_r(and_r(v13, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
			v17 = v16;
			v18 = and_r(v0, v17);
			v19 = any(&v18);
			if v19 {
				v25 = i4b3f522a4906baf6(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v18, a0, a1);
				v28 = bsl_r(v18, clt_r(and_r(v25, splat(65535u32 as u32)), splat(51u32 as u32)), v16);
				v23 = v28;
				break 'b5;
			} else {
				v23 = v16;
				break 'b5;
			}
		} else {
			v21 = idc70af45fcc1e9e3(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `k0_pass_header`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida5e5469b7636c73(cx: Cx) {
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
	iac18d9dd4a410f53(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_places_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida7aab661bfdefd8(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v36: u32;
	let mut v44: bool;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v77: u32;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
	let mut v138: u64;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
				if ((v69 != 0u64)) {
					(((v69 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v77, v78, v79) = (0u32, splat(if v44 { u32::MAX } else { 0 }), splat(v36 as u32));
					'l13: loop {
						'b18: {
							v85 = ((v77.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v119 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v61, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v120 = bsl_r(v61, v119, v78);
								v122 = bsl_r(v61, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v122, v120);
								break 'b18;
							} else {
								(v107, v108) = (splat(if v93 { u32::MAX } else { 0 }), v78);
								break 'b18;
							}
						}
						'b22: {
							v109 = v107;
							v110 = and_r(v61, v109);
							v111 = any(&v110);
							if v111 {
								v127 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v128 = (((v127 as u64)) as *const u32).read_unaligned();
								(((v127 as u64)) as *mut u32).write_unaligned(v128.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v133 = bic_r(v61, v109);
							if v111 {
								v138 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = i73086511d8436f7f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v138, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v143 = bsl_r(v110, v142, v79);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v79;
								break 'b25;
							}
						}
						v147 = bsl_r(v133, splat(0u32 as u32), v146);
						v148 = (words1(v147)[first(&v61) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v148);
						if v62 {
							v151 = v77.wrapping_add(1u32);
							if v62 {
								if ((v151 < v47)) {
									(v77, v78, v79) = (v151, v108, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encruns_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ida86588d5b1b4467(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: R<2>;
	let mut v21: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: R<2>;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	'b3: {
		v3 = k;
		v10 = fla((cx.fp as u64).wrapping_add(7424), 208);
		v11 = fla((cx.fp as u64).wrapping_add(14080), 208);
		i43055bf988ab0966(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, a1, a2, true);
		v13 = fla((cx.fp as u64).wrapping_add(51712), 208);
		cpyb((cx.fp as u64).wrapping_add(14080), (cx.fp as u64).wrapping_add(51712), &v3, 208);
		cpyb((cx.fp as u64).wrapping_add(7424), (cx.fp as u64).wrapping_add(14080), &v3, 208);
		v16 = fla((cx.fp as u64).wrapping_add(20736), 64);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v18);
		v20 = fla((cx.fp as u64).wrapping_add(7628), 208);
		v21 = ld_u32(((cx.fp as u64).wrapping_add(7628)) as *const u8, iota(0), 208);
		v22 = fla((cx.fp as u64).wrapping_add(22784), 64);
		i60f7a03eac8ee2a1(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v19, v21);
		v24 = fla((cx.fp as u64).wrapping_add(35328), 64);
		cpyb((cx.fp as u64).wrapping_add(22784), (cx.fp as u64).wrapping_add(35328), &v3, 64);
		cpyb((cx.fp as u64).wrapping_add(20736), (cx.fp as u64).wrapping_add(22784), &v3, 64);
		v27 = (((v17 as u64)) as *const u32).read_unaligned();
		v28 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v27);
		v29 = fla((cx.fp as u64).wrapping_add(25088), 104);
		v31 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v32 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, a0, v31);
		v33 = fla((cx.fp as u64).wrapping_add(32256), 64);
		cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v3, 64);
		v35 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
		v37 = lda_u32(add64(v35, splat64(4u64 as u64)), v3);
		v38 = fla((cx.fp as u64).wrapping_add(28416), 104);
		idf24261849d5900e(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v3, v32, v10, v37);
		v40 = fla((cx.fp as u64).wrapping_add(57856), 104);
		cpyb((cx.fp as u64).wrapping_add(28416), (cx.fp as u64).wrapping_add(57856), &v3, 104);
		cpyb((cx.fp as u64).wrapping_add(25088), (cx.fp as u64).wrapping_add(28416), &v3, 104);
		cpyb((cx.fp as u64).wrapping_add(32256), (cx.fp as u64).wrapping_add(20736), &v3, 64);
		v44 = ld_u64(((cx.fp as u64).wrapping_add(32256)) as *const u8, iota(0), 64);
		v46 = lda_u32(add64(v44, splat64(8u64 as u64)), v3);
		v48 = cne_r(v46, splat(0u32 as u32));
		v49 = bic_r(v3, v48);
		v50 = any(&v49);
		if v50 {
			v52 = fla((cx.fp as u64).wrapping_add(25168), 104);
			v53 = ld_u32(((cx.fp as u64).wrapping_add(25168)) as *const u8, iota(0), 104);
			v54 = fla((cx.fp as u64).wrapping_add(25176), 104);
			v55 = ld_u32(((cx.fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
			v57 = cgt_r(v55, splat(1u32 as u32));
			v58 = and_r(v49, v57);
			v59 = bic_r(v49, v57);
			v60 = ld_u32(((cx.fp as u64).wrapping_add(25176)) as *const u8, iota(0), 104);
			v63 = bsl_r(v49, mul_r(v53, bsl_r(v59, splat(1u32 as u32), v60)), splat(0u32 as u32));
			v66 = v63;
			break 'b3;
		} else {
			v66 = splat(0u32 as u32);
			break 'b3;
		}
	}
	return v66;
}

/// `semi_change_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idb28a2cb9aee9efa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `k0_pass_docs_items_n`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idbcce1f774537cab(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v4: u64;
	let mut v6: u64;
	let mut v8: u64;
	v1 = k;
	v4 = (((a2 as u64)) as *const u64).read_unaligned();
	v6 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v1, a0, ((v4 as u32)));
	v8 = (((v6.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	return ((v8 as u32));
}

/// `phase_enckeys`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc26b187351244b8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) {
	let mut v3: R<1>;
	let mut v7: u32;
	let mut v12: i64;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v69: R<2>;
	let mut v70: i64;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v99: u64;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v200: R<1>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v205: R<2>;
	let mut v208: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v217: R<1>;
	let mut v218: bool;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<2>;
	let mut v124: R<1>;
	let mut v128: R<1>;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v222: R<1>;
	'b3: {
		v3 = k;
		v7 = 0u32;
		v12 = 0i64;
		v23 = add64(a0, splat64(332u64 as u64));
		v24 = lda_u32(v23, v3);
		v25 = bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v24); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]));
		v26 = lda_u32(v23, v3);
		v28 = and_r(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v26); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])), splat(1));
		v29 = lda_u32(v23, v3);
		v31 = R(core::array::from_fn(|r| vshlq_u32(bsl_r(v3, { let w0 = words1(a1); let w1 = words1(v29); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])).0[r], vdupq_n_s32(-1))));
		v32 = fla((cx.fp as u64).wrapping_add(12288), 32);
		v33 = add64(a0, splat64(240u64 as u64));
		v34 = fla((cx.fp as u64).wrapping_add(13312), 32);
		v35 = (l64(v33)[first(&v3) & 15] as u64);
		v37 = eq64(v33, splat64(v35 as u64));
		v38 = bic_r(v3, v37);
		v39 = any(&v38);
		if v39 {
			i239ec118486d7ffc(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v33, v31, v28);
			v42 = fla((cx.fp as u64).wrapping_add(26624), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
			break 'b3;
		} else {
			i06d1c4855d57ac1e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v3, v35, v31, v28);
			v46 = fla((cx.fp as u64).wrapping_add(26624), 32);
			cpyb((cx.fp as u64).wrapping_add(13312), (cx.fp as u64).wrapping_add(26624), &v3, 32);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(13312), &v3, 32);
	v50 = mul_r(v25, splat(128u32 as u32));
	v51 = fla((cx.fp as u64).wrapping_add(12308), 32);
	v52 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
	v53 = add_r(v50, splat(128u32 as u32));
	v55 = clt_r(v52, v53);
	v56 = bic_r(v3, v55);
	v57 = bsl_r(v56, v53, v52);
	v59 = cge_r(v50, v57);
	v60 = and_r(v3, v59);
	v61 = bic_r(v3, v60);
	v62 = any(&v61);
	if v62 {
		'b8: {
			v64 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, a0, v32, splat(0u32 as u32));
			v65 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v67 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, a0, v32, sub_r(v65, splat(1u32 as u32)));
			v68 = ld_u32(((cx.fp as u64).wrapping_add(12308)) as *const u8, iota(0), 32);
			v69 = ie33903d831e780bb(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v61, v64, v67, v68);
			v70 = (-9223372036854775807i64 as i64).wrapping_sub((1i64 as i64));
			v72 = cgt_r(v50, splat(0u32 as u32));
			v73 = and_r(v61, v72);
			v74 = bic_r(v61, v72);
			v75 = any(&v73);
			if v75 {
				v79 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v73, a0, v32, sub_r(v50, splat(1u32 as u32)));
				v82 = v79;
				break 'b8;
			} else {
				v82 = splat64(v12 as u64);
				break 'b8;
			}
		}
		v83 = bsl_w(v74, splat64((0i64 as i64) as u64), v82);
		v84 = fla((cx.fp as u64).wrapping_add(16128), 16);
		v85 = (cx.fp as u64).wrapping_add(21504);
		(((v85 as u64)) as *mut u64).write_unaligned(((!0u64)));
		v88 = (cx.fp as u64).wrapping_add(21512);
		(((v88 as u64)) as *mut i64).write_unaligned((9223372036854775807i64 as i64));
		v90 = (cx.fp as u64).wrapping_add(22016);
		core::ptr::copy((v85 as u64) as *const u8, (v90 as u64) as *mut u8, 16);
		v92 = (cx.fp as u64).wrapping_add(16640);
		core::ptr::copy((v90 as u64) as *const u8, (v92 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(16128), iota(0), 16), [(v92 as u64); 16], &v61, 16);
		v95 = fla((cx.fp as u64).wrapping_add(17152), 16);
		(((v85 as u64)) as *mut u64).write_unaligned(0u64);
		(((v88 as u64)) as *mut i64).write_unaligned(v70);
		core::ptr::copy((v85 as u64) as *const u8, (v90 as u64) as *mut u8, 16);
		v99 = (cx.fp as u64).wrapping_add(17664);
		core::ptr::copy((v90 as u64) as *const u8, (v99 as u64) as *mut u8, 16);
		cpy(at((cx.fp as u64).wrapping_add(17152), iota(0), 16), [(v99 as u64); 16], &v61, 16);
		(v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v61, v50, splat64((9223372036854775807i64 as i64) as u64), splat64(v12 as u64), splat64(v70 as u64), splat64(v12 as u64), v83, splat(v7 as u32), splat(0u32 as u32));
		'l9: loop {
			'b14: {
				v112 = any(&v103);
				if v112 {
					v171 = clt_r(v104, v57);
					v172 = and_r(v103, v171);
					v173 = any(&v172);
					if v173 {
						v176 = i27b42ee2b608b4a4(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, a0, v32, v104);
						v178 = lt64s(v176, v105);
						v179 = and_r(v172, v178);
						v180 = bic_r(v172, v178);
						v182 = bsl_w(v180, v105, bsl_w(v179, v176, v106));
						v183 = bsl_w(v172, v182, v105);
						v185 = lt64s(v107, v176);
						v186 = and_r(v172, v185);
						v187 = bic_r(v172, v185);
						v189 = bsl_w(v187, v107, bsl_w(v186, v176, v108));
						v190 = bsl_w(v172, v189, v107);
						v191 = ceq_r(v104, splat(0u32 as u32));
						v194 = orr_r(v191, ne64(v176, v109));
						v195 = and_r(v172, v194);
						v196 = bic_r(v172, v194);
						v198 = bsl_r(v196, splat(0u32 as u32), bsl_r(v195, splat(1u32 as u32), v110));
						v200 = bsl_r(v172, add_r(v111, v198), v111);
						v201 = bsl_w(v172, v176, v109);
						v202 = fla((cx.fp as u64).wrapping_add(18944), 16);
						v203 = fla((cx.fp as u64).wrapping_add(19456), 16);
						ia43dc5d3aa87cd5e(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v176, v64, v104, v69);
						v205 = fla((cx.fp as u64).wrapping_add(26112), 16);
						cpyb((cx.fp as u64).wrapping_add(19456), (cx.fp as u64).wrapping_add(26112), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(18944), (cx.fp as u64).wrapping_add(19456), &v172, 16);
						v208 = fla((cx.fp as u64).wrapping_add(19968), 16);
						if2a88eae280a157c(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v84, v202);
						v210 = fla((cx.fp as u64).wrapping_add(23040), 16);
						cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(23040), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(19968), &v172, 16);
						v213 = fla((cx.fp as u64).wrapping_add(20480), 16);
						i6b6259689c1a1a78(Cx { fp: cx.fp.wrapping_add(21504), ..cx }, v172, v95, v202);
						cpyb((cx.fp as u64).wrapping_add(20480), (cx.fp as u64).wrapping_add(23040), &v172, 16);
						cpyb((cx.fp as u64).wrapping_add(17152), (cx.fp as u64).wrapping_add(20480), &v172, 16);
						v217 = bic_r(v172, v60);
						v218 = any(&v217);
						if v218 {
							v222 = bsl_r(v217, add_r(v104, splat(1u32 as u32)), v104);
							(v103, v104, v105, v106, v107, v108, v109, v110, v111) = (v217, v222, v183, v182, v190, v189, v201, v198, v200);
							continue 'l9;
						} else {
							(v114, v115, v116) = (v183, v190, v200);
							break 'b14;
						}
					} else {
						(v114, v115, v116) = (v105, v107, v111);
						break 'b14;
					}
				} else {
					(v114, v115, v116) = (v105, v107, v111);
					break 'b14;
				}
			}
			v117 = fla((cx.fp as u64).wrapping_add(21504), 104);
			cpy(at((cx.fp as u64).wrapping_add(21504), iota(0), 104), l64(v33), &v61, 104);
			v119 = fla((cx.fp as u64).wrapping_add(21548), 104);
			v120 = ld_u32(((cx.fp as u64).wrapping_add(21548)) as *const u8, iota(0), 104);
			v122 = add_r(mul_r(splat(2u32 as u32), v31), v28);
			v123 = fla((cx.fp as u64).wrapping_add(21596), 104);
			v124 = ld_u32(((cx.fp as u64).wrapping_add(21596)) as *const u8, iota(0), 104);
			v128 = add_r(v120, mul_r(add_r(mul_r(v122, v124), v25), splat(64u32 as u32)));
			v129 = lda_u64(v33, v61);
			sta_u64(add64(v129, cat_w(v128, R([vdupq_n_u32(0); 1]))), v61, v114);
			v133 = lda_u64(v33, v61);
			sta_u64(add64(v133, cat_w(add_r(v128, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v61, v115);
			v138 = lda_u64(v33, v61);
			v141 = add64(v138, cat_w(add_r(v128, splat(16u32 as u32)), R([vdupq_n_u32(0); 1])));
			v142 = ld_u64(((cx.fp as u64).wrapping_add(16128)) as *const u8, iota(0), 16);
			sta_u64(v141, v61, v142);
			v144 = lda_u64(v33, v61);
			v147 = add64(v144, cat_w(add_r(v128, splat(24u32 as u32)), R([vdupq_n_u32(0); 1])));
			v148 = fla((cx.fp as u64).wrapping_add(16136), 16);
			v149 = ld_u64(((cx.fp as u64).wrapping_add(16136)) as *const u8, iota(0), 16);
			sta_u64(v147, v61, v149);
			v151 = lda_u64(v33, v61);
			v154 = add64(v151, cat_w(add_r(v128, splat(32u32 as u32)), R([vdupq_n_u32(0); 1])));
			v155 = ld_u64(((cx.fp as u64).wrapping_add(17152)) as *const u8, iota(0), 16);
			sta_u64(v154, v61, v155);
			v157 = lda_u64(v33, v61);
			v160 = add64(v157, cat_w(add_r(v128, splat(40u32 as u32)), R([vdupq_n_u32(0); 1])));
			v161 = fla((cx.fp as u64).wrapping_add(17160), 16);
			v162 = ld_u64(((cx.fp as u64).wrapping_add(17160)) as *const u8, iota(0), 16);
			sta_u64(v160, v61, v162);
			v164 = lda_u64(v33, v61);
			sta_u32(add64(v164, cat_w(add_r(v128, splat(56u32 as u32)), R([vdupq_n_u32(0); 1]))), v61, v116);
			return ;
		}
	} else {
		return ;
	}
}

/// `enc_b`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc4ed82b3867dd3c(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v8: i64;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	'b5: {
		v1 = k;
		v8 = 0i64;
		v9 = (l64(a0)[first(&v1) & 15] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 15] as u64);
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
					v37 = ie76d2a0798ce5e4b(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v26, a0, add_r(v35, a2), splat(0u32 as u32));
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
			v30 = ia472e9cc2438c414(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v9, v13, a2, a3);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `layer_part_rows`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc651dd973a36094(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>) {
	let mut v1: R<1>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v54: R<1>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	v1 = k;
	v13 = fla((cx.fp as u64).wrapping_add(2816), 8);
	zrob((cx.fp as u64).wrapping_add(2816), &v1, 8);
	v15 = add64(a0, splat64(44u64 as u64));
	v16 = lda_u32(v15, v1);
	{ let i = words1(iota(0)); stj_u32(v1, v16, |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v18 = fla((cx.fp as u64).wrapping_add(2820), 8);
	v20 = lda_u32(add64(a0, splat64(48u64 as u64)), v1);
	{ let i = words1(iota(0)); stj_u32(v1, v20, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
	v23 = lda_u32(add64(a0, splat64(60u64 as u64)), v1);
	v24 = ceq_r(v23, splat(4294967295u32 as u32));
	v25 = v24;
	v26 = bic_r(v1, v25);
	v28 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v26), R([vdupq_n_u32(0); 1]));
	v30 = orr_r(v24, v28);
	v31 = and_r(v1, v30);
	v32 = fla((cx.fp as u64).wrapping_add(3584), 8);
	cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v31, 8);
	v34 = bic_r(v1, v31);
	v35 = any(&v34);
	if v35 {
		'b5: {
			v37 = i3676e223168c31ea(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v34, a0, a1);
			v39 = ceq_r(v37, splat(4294967295u32 as u32));
			v40 = and_r(v34, v39);
			v41 = any(&v40);
			if v41 {
				v44 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
				{ let i = words1(iota(0)); stj_u32(v40, v44, |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v40, 8);
				v47 = orr_r(v31, v40);
				v50 = v47;
				break 'b5;
			} else {
				v50 = v31;
				break 'b5;
			}
		}
		v51 = bic_r(v34, v50);
		v52 = any(&v51);
		if v52 {
			v54 = lda_u32(v15, v51);
			v55 = add64(a0, splat64(8u64 as u64));
			v56 = lda_u64(v55, v51);
			v57 = ibf0248ebebc29c47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v56, 0u32, v37, splat(4u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v54, (lo::<1, 2>(v57))), |j| (((cx.fp as u64).wrapping_add(2816)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			v62 = ld_u32(((cx.fp as u64).wrapping_add(2816)) as *const u8, iota(0), 8);
			v63 = lda_u64(v55, v51);
			v64 = ibf0248ebebc29c47(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v51, v63, 0u32, v37, splat(2u32 as u32), 0u64);
			{ let i = words1(iota(0)); stj_u32(v51, add_r(v62, (lo::<1, 2>(v64))), |j| (((cx.fp as u64).wrapping_add(2820)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
			cpyb((cx.fp as u64).wrapping_add(3584), (cx.fp as u64).wrapping_add(2816), &v51, 8);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `wave_head_size_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc6daca22b3b1689(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rr_counted`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc70af45fcc1e9e3(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	'b3: {
		v0 = k;
		v7 = i37681c8fd484acda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1);
		v10 = ceq_r(cne_r(and_r(v7, splat(2147483648u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v11 = v10;
		v12 = and_r(v0, v11);
		v13 = any(&v12);
		if v13 {
			v15 = i37681c8fd484acda(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v12, a0, a1);
			v18 = bsl_r(v12, clt_r(and_r(v15, splat(65535u32 as u32)), splat(51u32 as u32)), v10);
			v21 = v18;
			break 'b3;
		} else {
			v21 = v10;
			break 'b3;
		}
	}
	return v21;
}

/// `change_rows_header_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idc788cb53c44ea69(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: u32;
	let mut v140: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v53, 176);
				v61 = if76af3583975c8dd(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v59);
				v63 = ne64(v61, splat64(0u64 as u64));
				v64 = and_r(v53, v63);
				v65 = any(&v64);
				if v65 {
					sta_u32(v61, v64, splat(0u32 as u32));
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
				if ((0u32 < v43)) {
					(v72, v73, v74) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v80 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v114 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v110 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v112 = bsl_r(v53, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v114 = v112;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, v114, v73);
								v117 = bsl_r(v53, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								(v102, v103) = (v117, v115);
								break 'b18;
							} else {
								(v102, v103) = (splat(if v88 { u32::MAX } else { 0 }), v73);
								break 'b18;
							}
						}
						'b22: {
							v104 = v102;
							v105 = and_r(v53, v104);
							v106 = any(&v105);
							if v106 {
								v122 = v81.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v104);
							if v106 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 16], &v105, 176);
								v132 = bsl_r(v105, splat(1u32 as u32), v74);
								v135 = v132;
								break 'b25;
							} else {
								v135 = v74;
								break 'b25;
							}
						}
						v136 = bsl_r(v128, splat(0u32 as u32), v135);
						v137 = (words1(v136)[first(&v53) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v81, a3, v137);
						if v54 {
							v140 = v72.wrapping_add(1u32);
							if v54 {
								if ((v140 < v43)) {
									(v72, v73, v74) = (v140, v103, v136);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `enc_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcb702c5305f2e58(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v1: R<1>;
	let mut v10: u64;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v23: u64;
	let mut v25: u32;
	let mut v30: u32;
	let mut v32: u64;
	'b3: {
		v1 = k;
		v10 = (((a1 as u64)) as *const u64).read_unaligned();
		v12 = (((a3.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v14 = (((a3.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = (cx.fp as u64).wrapping_add(12288);
		v16 = (cx.fp as u64).wrapping_add(23552);
		i6645eece194e1d00(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v1, a0, a2);
		v18 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 240);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 240);
		v21 = v15.wrapping_add(240u64);
		core::ptr::copy((a3 as u64) as *const u8, (v21 as u64) as *mut u8, 104);
		v23 = (cx.fp as u64).wrapping_add(12632);
		v25 = (((v10.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((v25 != 0u32)) {
			v30 = v14;
			break 'b3;
		} else {
			v30 = v12;
			break 'b3;
		}
	}
	(((v23 as u64)) as *mut u32).write_unaligned(v30);
	v32 = (cx.fp as u64).wrapping_add(31232);
	core::ptr::copy((v15 as u64) as *const u8, (v32 as u64) as *mut u8, 352);
	return ;
}

/// `keys_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcd791811c813085(cx: Cx, k: R<1>, a0: u64) {
	let mut v4: R<1>;
	let mut v8: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v31: u32;
	let mut v32: bool;
	let mut v41: bool;
	let mut v37: u32;
	let mut v38: u32;
	let mut v42: bool;
	let mut v46: bool;
	let mut v50: bool;
	let mut v116: bool;
	let mut v47: bool;
	let mut v52: u64;
	let mut v53: u32;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: R<1>;
	let mut v62: u32;
	let mut v63: bool;
	let mut v119: bool;
	let mut v122: bool;
	let mut v108: u32;
	let mut v64: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v66: bool;
	let mut v133: R<1>;
	let mut v134: u32;
	let mut v91: u32;
	let mut v94: u64;
	let mut v98: u32;
	let mut v100: bool;
	let mut v68: bool;
	let mut v69: u64;
	let mut v70: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v135: bool;
	let mut v129: u64;
	let mut v130: u32;
	let mut v104: u32;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v158: u64;
	let mut v159: u32;
	let mut v162: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v173: u32;
	let mut v174: u32;
	let mut v170: u32;
	let mut v179: u32;
	let mut v180: u32;
	let mut v224: u64;
	let mut v192: u64;
	let mut v193: u32;
	let mut v198: u64;
	let mut v199: u32;
	let mut v202: u64;
	let mut v203: u64;
	let mut v204: u32;
	let mut v208: u32;
	let mut v210: u32;
	let mut v228: u32;
	let mut v229: u32;
	let mut v230: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v238: u32;
	let mut v216: u32;
	let mut v232: u32;
	let mut v233: bool;
	let mut v278: u32;
	let mut v249: u32;
	let mut v250: u32;
	let mut v252: bool;
	let mut v255: bool;
	let mut v256: u32;
	let mut v281: u64;
	let mut v258: u32;
	let mut v262: u32;
	let mut v260: u32;
	let mut v263: u32;
	let mut v268: u32;
	'b4: {
		v4 = k;
		v8 = 0u32;
		v21 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v22 = (cx.fp as u64).wrapping_add(6656);
		(((v22 as u64)) as *mut u32).write_unaligned(0u32);
		v25 = (((v21.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v27 = (((v21.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		v28 = (0u32 < v27);
		if v28 {
			(v30, v31, v32) = (0u32, v8, false);
			'l3: loop {
				'b9: {
					v37 = (((v21.wrapping_add(((64u32.wrapping_add(v30.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					v38 = if any(&v4) { v37 } else { v31 };
					if ((v38 != 8u32)) {
						v46 = v32;
						break 'b9;
					} else {
						v50 = any(&v4);
						if v50 {
							v52 = v22.wrapping_add(56u64);
							v53 = (((v22 as u64)) as *const u32).read_unaligned();
							v57 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v30, v52.wrapping_add((((v53 as u64)).wrapping_mul(32u64))));
							v58 = (v57 == v25);
							(v61, v62, v63) = (v4, 0u32, v58);
							'l16: loop {
								'b28: {
									v64 = any(&v61);
									if v64 {
										v86 = splat(if ((((v62 < v57)) & v63)) { u32::MAX } else { 0 });
										v87 = and_r(v61, v86);
										v88 = any(&v87);
										if v88 {
											v91 = (((v22 as u64)) as *const u32).read_unaligned();
											v94 = v52.wrapping_add((((v91 as u64)).wrapping_mul(32u64)));
											v98 = (((v94.wrapping_add((((v62 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
											v100 = if any(&v87) { ((v98 == v62)) } else { v63 };
											if v88 {
												v104 = if any(&v87) { v62.wrapping_add(1u32) } else { v62 };
												(v61, v62, v63) = (v87, v104, v100);
												continue 'l16;
											} else {
												v66 = v100;
												break 'b28;
											}
										} else {
											v66 = v63;
											break 'b28;
										}
									} else {
										v66 = v63;
										break 'b28;
									}
								}
								v68 = if any(&v4) { ((v32 | v66)) } else { v32 };
								v69 = v22.wrapping_add(36u64);
								v70 = (((v22 as u64)) as *const u32).read_unaligned();
								(((v69.wrapping_add((((v70 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
								v75 = v22.wrapping_add(16u64);
								v76 = (((v22 as u64)) as *const u32).read_unaligned();
								(((v22 as u64)) as *mut u32).write_unaligned(v76.wrapping_add(1u32));
								(((v75.wrapping_add((((v76 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v57);
								v46 = v68;
								break 'b9;
							}
						} else {
							v46 = v32;
							break 'b9;
						}
					}
				}
				v47 = any(&v4);
				if v47 {
					v108 = if any(&v4) { v30.wrapping_add(1u32) } else { v30 };
					if v47 {
						if ((v108 < v27)) {
							(v30, v31, v32) = (v108, v38, v46);
							continue 'l3;
						} else {
							v41 = v46;
							break 'b4;
						}
					} else {
						v41 = v46;
						break 'b4;
					}
				} else {
					v41 = v46;
					break 'b4;
				}
			}
		} else {
			v41 = false;
			break 'b4;
		}
	}
	v42 = any(&v4);
	if v42 {
		'b17: {
			v116 = (v25 <= 8u32);
			if v116 {
				v119 = (!v41);
				v122 = v119;
				break 'b17;
			} else {
				v122 = v116;
				break 'b17;
			}
		}
		'b30: {
			v123 = splat(if v122 { u32::MAX } else { 0 });
			v124 = and_r(v4, v123);
			v125 = any(&v124);
			if v125 {
				(v133, v134) = (v124, 0u32);
				'l29: loop {
					'b39: {
						v135 = any(&v133);
						if v135 {
							v153 = splat(if ((v134 < v25)) { u32::MAX } else { 0 });
							v154 = and_r(v133, v153);
							v155 = any(&v154);
							if v155 {
								v158 = v22.wrapping_add(56u64);
								v159 = (((v22 as u64)) as *const u32).read_unaligned();
								v162 = v158.wrapping_add((((v159 as u64)).wrapping_mul(32u64)));
								(((v162.wrapping_add((((v134 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v134);
								if v155 {
									v170 = if any(&v154) { v134.wrapping_add(1u32) } else { v134 };
									(v133, v134) = (v154, v170);
									continue 'l29;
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
					v137 = v22.wrapping_add(36u64);
					v138 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v137.wrapping_add((((v138 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(8u32);
					v143 = v22.wrapping_add(16u64);
					v144 = (((v22 as u64)) as *const u32).read_unaligned();
					(((v22 as u64)) as *mut u32).write_unaligned(v144.wrapping_add(1u32));
					(((v143.wrapping_add((((v144 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v25);
					break 'b30;
				}
			} else {
				break 'b30;
			}
		}
		'b42: {
			v129 = (cx.fp as u64).wrapping_add(6660);
			v130 = (((v22 as u64)) as *const u32).read_unaligned();
			(((v129 as u64)) as *mut u32).write_unaligned(v130);
			if v42 {
				if v28 {
					(v173, v174) = (0u32, v8);
					'l45: loop {
						'b52: {
							v179 = (((v21.wrapping_add(((64u32.wrapping_add(v173.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
							v180 = if any(&v4) { v179 } else { v174 };
							if ((((v180 & 1u32)) == 0u32)) {
								break 'b52;
							} else {
								if v42 {
									v192 = v22.wrapping_add(36u64);
									v193 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v192.wrapping_add((((v193 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v180);
									v198 = v22.wrapping_add(16u64);
									v199 = (((v22 as u64)) as *const u32).read_unaligned();
									v202 = v198.wrapping_add((((v199 as u64)).wrapping_mul(4u64)));
									v203 = v22.wrapping_add(56u64);
									v204 = (((v22 as u64)) as *const u32).read_unaligned();
									v208 = i6175dc28ff3981b6(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v4, v21, v173, v203.wrapping_add((((v204 as u64)).wrapping_mul(32u64))));
									(((v202 as u64)) as *mut u32).write_unaligned(v208);
									v210 = (((v22 as u64)) as *const u32).read_unaligned();
									(((v22 as u64)) as *mut u32).write_unaligned(v210.wrapping_add(1u32));
									break 'b52;
								} else {
									break 'b52;
								}
							}
						}
						if v42 {
							v216 = if any(&v4) { v173.wrapping_add(1u32) } else { v173 };
							if v42 {
								if ((v216 < v27)) {
									(v173, v174) = (v216, v180);
									continue 'l45;
								} else {
									break 'b42;
								}
							} else {
								break 'b42;
							}
						} else {
							break 'b42;
						}
					}
				} else {
					break 'b42;
				}
			} else {
				break 'b42;
			}
		}
		if v42 {
			'b57: {
				v224 = (cx.fp as u64).wrapping_add(6668);
				(((v224 as u64)) as *mut u32).write_unaligned(0u32);
				if v42 {
					if v28 {
						(v228, v229, v230) = (0u32, v8, v8);
						'l60: loop {
							'b70: {
								v232 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v233 = (v232 != 0u32);
								if v233 {
									v249 = (((v21.wrapping_add(((64u32.wrapping_add(v228.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
									v250 = if any(&v4) { v249 } else { v229 };
									v252 = if any(&v4) { ((v250 == 32u32)) } else { v233 };
									(v255, v256) = (v252, v250);
									break 'b70;
								} else {
									(v255, v256) = (v233, v229);
									break 'b70;
								}
							}
							'b73: {
								if v255 {
									v258 = if any(&v4) { 1u32 } else { v230 };
									v262 = v258;
									break 'b73;
								} else {
									v260 = if any(&v4) { 0u32 } else { v230 };
									v262 = v260;
									break 'b73;
								}
							}
							v263 = (((v224 as u64)) as *const u32).read_unaligned();
							(((v224 as u64)) as *mut u32).write_unaligned(v263.wrapping_add(v262));
							if v42 {
								v268 = if any(&v4) { v228.wrapping_add(1u32) } else { v228 };
								if v42 {
									if ((v268 < v27)) {
										(v228, v229, v230) = (v268, v256, v262);
										continue 'l60;
									} else {
										break 'b57;
									}
								} else {
									break 'b57;
								}
							} else {
								break 'b57;
							}
						}
					} else {
						break 'b57;
					}
				} else {
					break 'b57;
				}
			}
			'b67: {
				v235 = (cx.fp as u64).wrapping_add(6664);
				v236 = (((v224 as u64)) as *const u32).read_unaligned();
				v238 = (((v21.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				if ((v238 == 3u32)) {
					v278 = v25;
					break 'b67;
				} else {
					v278 = 0u32;
					break 'b67;
				}
			}
			(((v235 as u64)) as *mut u32).write_unaligned(v236.wrapping_add(v278));
			v281 = (cx.fp as u64).wrapping_add(15360);
			core::ptr::copy((v22 as u64) as *const u8, (v281 as u64) as *mut u8, 216);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `consolidate_open_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idcf7b21edc6277cb(cx: Cx) {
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
	iaadfea0a3ab794d7(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_of_stratum`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd0228e56226f6a4(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v10: u32;
	let mut v11: bool;
	let mut v27: R<1>;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	'b3: {
		v2 = k;
		v10 = (((a1.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
		v11 = (v10 == 4294967295u32);
		if v11 {
			v27 = splat(if v11 { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = (((a0.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
			v17 = add_r(splat(v15 as u32), mul_r(splat(4u32 as u32), a2));
			v20 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v17), 1);
			v21 = add_r(v20, splat(12u32 as u32));
			v24 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v21), 1);
			v25 = ceq_r(v24, splat(v10 as u32));
			v27 = v25;
			break 'b3;
		}
	}
	return v27;
}

/// `layer_of`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd053d03638f465b(cx: Cx, k: R<1>, a0: u64, a1: R<1>) {
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v66: R<2>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<1>;
	let mut v86: R<2>;
	let mut v88: R<1>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v105: R<2>;
	let mut v107: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v134: R<2>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<2>;
	let mut v151: R<2>;
	let mut v152: R<1>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<1>;
	let mut v172: R<2>;
	let mut v174: R<1>;
	let mut v176: R<2>;
	let mut v179: R<2>;
	'b3: {
		v21 = k;
		v24 = R([vdupq_n_u32(0); 1]);
		v30 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0, a1);
		v31 = fla((cx.fp as u64).wrapping_add(6216), 80);
		v32 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v21, a0);
		{ let i = words1(iota(0)); stj_u64(v21, splat64(v32 as u64), |j| (((cx.fp as u64).wrapping_add(6216)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v35 = lda_u32(add64(v30, splat64(328u64 as u64)), v21);
		v37 = ceq_r(v35, splat(810440018u32 as u32));
		v38 = and_r(v21, v37);
		v39 = any(&v38);
		if v39 {
			v41 = fla((cx.fp as u64).wrapping_add(6208), 80);
			{ let i = words1(iota(0)); stj_u8(v38, and_r(splat(if true { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v43 = fla((cx.fp as u64).wrapping_add(6144), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v45 = fla((cx.fp as u64).wrapping_add(6152), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v47 = fla((cx.fp as u64).wrapping_add(6160), 80);
			{ let i = words1(iota(0)); stj_u64(v38, v30, |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v49 = fla((cx.fp as u64).wrapping_add(6196), 80);
			v51 = lda_u32(add64(v30, splat64(64u64 as u64)), v38);
			v52 = ceq_r(v51, splat(809911634u32 as u32));
			v53 = v52;
			v54 = and_r(v38, v53);
			v56 = lda_u32(add64(v30, splat64(68u64 as u64)), v54);
			v59 = and_r(v52, cgt_r(v56, splat(0u32 as u32)));
			v60 = and_r(v38, v59);
			v61 = bic_r(v38, v59);
			v63 = lda_u32(add64(v30, splat64(72u64 as u64)), v60);
			{ let i = words1(iota(0)); stj_u32(v38, bsl_r(v61, splat(4294967295u32 as u32), v63), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v66 = fla((cx.fp as u64).wrapping_add(6188), 80);
			v67 = ld_u32(((cx.fp as u64).wrapping_add(6196)) as *const u8, iota(0), 80);
			v68 = i10bf2097af403e40(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v38, a0, v67);
			{ let i = words1(iota(0)); stj_u32(v38, v68, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v70 = fla((cx.fp as u64).wrapping_add(6192), 80);
			v71 = ld_u32(((cx.fp as u64).wrapping_add(6188)) as *const u8, iota(0), 80);
			v73 = lda_u32(add64(v30, splat64(336u64 as u64)), v38);
			v75 = lda_u32(add64(v30, splat64(332u64 as u64)), v38);
			v77 = clt_r(v73, v75);
			v78 = bic_r(v38, v77);
			{ let i = words1(iota(0)); stj_u32(v38, add_r(v71, bsl_r(v78, v75, v73)), |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v82 = fla((cx.fp as u64).wrapping_add(6200), 80);
			v83 = add64(v30, splat64(344u64 as u64));
			v84 = lda_u32(v83, v38);
			{ let i = words1(iota(0)); stj_u32(v38, v84, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v86 = fla((cx.fp as u64).wrapping_add(6204), 80);
			v88 = lda_u32(add64(v30, splat64(348u64 as u64)), v38);
			{ let i = words1(iota(0)); stj_u32(v38, v88, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v90 = fla((cx.fp as u64).wrapping_add(6168), 80);
			{ let i = words1(iota(0)); stj_u64(v38, add64(v83, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v93 = fla((cx.fp as u64).wrapping_add(6176), 80);
			{ let i = words1(iota(0)); stj_u64(v38, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v95 = fla((cx.fp as u64).wrapping_add(6184), 80);
			{ let i = words1(iota(0)); stj_u32(v38, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
			v97 = fla((cx.fp as u64).wrapping_add(8704), 80);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v38, 80);
			v101 = v38;
			break 'b3;
		} else {
			v101 = v24;
			break 'b3;
		}
	}
	v102 = bic_r(v21, v101);
	v103 = any(&v102);
	if v103 {
		v105 = fla((cx.fp as u64).wrapping_add(6208), 80);
		{ let i = words1(iota(0)); stj_u8(v102, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((cx.fp as u64).wrapping_add(6208)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v107 = fla((cx.fp as u64).wrapping_add(6144), 80);
		v109 = lda_u64(add64(v30, splat64(336u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v109), |j| (((cx.fp as u64).wrapping_add(6144)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v113 = fla((cx.fp as u64).wrapping_add(6152), 80);
		v115 = lda_u64(add64(v30, splat64(344u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v115), |j| (((cx.fp as u64).wrapping_add(6152)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v119 = fla((cx.fp as u64).wrapping_add(6160), 80);
		v121 = lda_u64(add64(v30, splat64(352u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v30, v121), |j| (((cx.fp as u64).wrapping_add(6160)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v125 = fla((cx.fp as u64).wrapping_add(6188), 80);
		v126 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v128 = lda_u32(add64(v126, splat64(8u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v128, |j| (((cx.fp as u64).wrapping_add(6188)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v130 = fla((cx.fp as u64).wrapping_add(6184), 80);
		v132 = lda_u32(add64(v30, splat64(444u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v132, |j| (((cx.fp as u64).wrapping_add(6184)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v134 = fla((cx.fp as u64).wrapping_add(6176), 80);
		v135 = ld_u32(((cx.fp as u64).wrapping_add(6184)) as *const u8, iota(0), 80);
		v136 = cne_r(v135, splat(0u32 as u32));
		v137 = v136;
		v138 = and_r(v102, v137);
		v139 = add64(v30, splat64(392u64 as u64));
		v140 = lda_u64(v139, v138);
		v143 = and_r(v136, ne64(v140, splat64(0u64 as u64)));
		v144 = and_r(v102, v143);
		v145 = bic_r(v102, v143);
		v146 = lda_u64(v139, v144);
		{ let i = words1(iota(0)); stj_u64(v102, bsl_w(v145, splat64(0u64 as u64), add64(v30, v146)), |j| (((cx.fp as u64).wrapping_add(6176)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v151 = fla((cx.fp as u64).wrapping_add(6192), 80);
		v152 = i2321f89629675331(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v102, v30);
		{ let i = words1(iota(0)); stj_u32(v102, v152, |j| (((cx.fp as u64).wrapping_add(6192)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v154 = fla((cx.fp as u64).wrapping_add(6196), 80);
		v155 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v157 = lda_u32(add64(v155, splat64(4u64 as u64)), v102);
		v160 = cne_r(and_r(v157, splat(64u32 as u32)), splat(0u32 as u32));
		v161 = and_r(v102, v160);
		v162 = bic_r(v102, v160);
		v163 = ld_u64(((cx.fp as u64).wrapping_add(6144)) as *const u8, iota(0), 80);
		v165 = lda_u32(add64(v163, splat64(208u64 as u64)), v161);
		{ let i = words1(iota(0)); stj_u32(v102, bsl_r(v162, splat(4294967295u32 as u32), v165), |j| (((cx.fp as u64).wrapping_add(6196)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v168 = fla((cx.fp as u64).wrapping_add(6200), 80);
		v169 = add64(v30, splat64(432u64 as u64));
		v170 = lda_u32(v169, v102);
		{ let i = words1(iota(0)); stj_u32(v102, v170, |j| (((cx.fp as u64).wrapping_add(6200)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v172 = fla((cx.fp as u64).wrapping_add(6204), 80);
		v174 = lda_u32(add64(v30, splat64(436u64 as u64)), v102);
		{ let i = words1(iota(0)); stj_u32(v102, v174, |j| (((cx.fp as u64).wrapping_add(6204)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v176 = fla((cx.fp as u64).wrapping_add(6168), 80);
		{ let i = words1(iota(0)); stj_u64(v102, add64(v169, splat64(48u64 as u64)), |j| (((cx.fp as u64).wrapping_add(6168)).wrapping_add(i[j] as u64 * 80)) as *mut u8); }
		v179 = fla((cx.fp as u64).wrapping_add(8704), 80);
		cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(6144), &v102, 80);
		return ;
	} else {
		return ;
	}
}

/// `intern_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn idd12b3b1074895df(cx: Cx) {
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
	i0be8bafb93996cae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

