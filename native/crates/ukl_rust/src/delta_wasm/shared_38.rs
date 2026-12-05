//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::wasm::simd128::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::wasm::w8::*;
use super::shared::*;

/// `po_group_walk`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82cd0b6efdf9dc3b(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>, a4: R<4>) -> R<4> {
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
	let mut v31: R<2>;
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
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v238: R<4>;
	let mut v239: R<4>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<4>;
	let mut v246: R<4>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v80: R<2>;
	let mut v248: R<4>;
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
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v228: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: bool;
	let mut v121: R<2>;
	let mut v136: R<4>;
	let mut v138: u32;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: bool;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: R<2>;
	let mut v189: bool;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: bool;
	let mut v192: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v157: R<4>;
	let mut v158: u32;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v164: R<2>;
	let mut v202: R<4>;
	let mut v204: R<4>;
	let mut v206: R<4>;
	let mut v208: R<2>;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v211: R<4>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<4>;
	let mut v218: R<4>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v223: R<4>;
	let mut v224: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v17 = i4aeed85834cc45d9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(a2, R([vdupq_n_u32(0); 2]))), splat(63))));
			(v30, v31, v32, v33, v34) = (v20, splat(0u32 as u32), a4, splat64(0u64 as u64), splat(0u32 as u32));
			'l3: loop {
				'b9: {
					v35 = any(&v30);
					if v35 {
						v42 = lda_u32(add64(a1, splat64(52u64 as u64)), v30);
						v44 = clt_r(v31, v42);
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
								v55 = ceq_r(v31, a2);
								v60 = orr_r(v55, ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v31, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = if98fb5378ce75d9d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v62, a0, a1, v31);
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
									v76 = i4aeed85834cc45d9(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v73, a0, a1, v31);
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
									v85 = ica0108308ccdf627(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v82, a0, a1, v31, v49, v51);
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
									v97 = i12e29afbdf160363(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v94, a0, a1, v31, v25, v53);
									v98 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(4 * r))));
									v100 = ceq_r(v98, splat(0u32 as u32));
									v101 = and_r(v94, v100);
									v102 = orr_r(v92, v101);
									v103 = bic_r(v94, v102);
									v104 = bic_r(v103, v19);
									v105 = any(&v104);
									if v105 {
										(v116, v117, v118) = (v104, splat(0u32 as u32), splat(0u32 as u32));
										'l29: loop {
											'b36: {
												v119 = any(&v116);
												if v119 {
													v131 = clt_r(v117, v16);
													v132 = and_r(v116, v131);
													v133 = any(&v132);
													if v133 {
														'b41: {
															v136 = fla((cx.fp as u64).wrapping_add(12544), 8);
															{ let i = words2(iota(0)); stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v138 = (words2(v117)[first(&v132) & 7] as u32);
															v139 = i09b23338485d6462(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v132, a0, a1, a2, v138, v136);
															v140 = ceq_r(v139, splat(1u32 as u32));
															v141 = v140;
															v142 = and_r(v132, v141);
															v143 = any(&v142);
															if v143 {
																v146 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v147 = i1501065b85ae646d(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v142, a0, a1, v146, a3);
																v149 = bsl_r(v142, ceq_r(v147, R([vdupq_n_u32(0); 2])), v140);
																v152 = v149;
																break 'b41;
															} else {
																v152 = v140;
																break 'b41;
															}
														}
														'b48: {
															v153 = v152;
															v154 = and_r(v132, v153);
															v155 = any(&v154);
															if v155 {
																v157 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v158 = (words2(v31)[first(&v154) & 7] as u32);
																v159 = ie90390c5aa00b6c4(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v154, a0, a1, v158, v157);
																v161 = bsl_r(v154, ceq_r(v159, R([vdupq_n_u32(0); 2])), v152);
																v164 = v161;
																break 'b48;
															} else {
																v164 = v152;
																break 'b48;
															}
														}
														v165 = v164;
														v166 = and_r(v132, v165);
														v167 = bsl_r(v166, splat(1u32 as u32), v118);
														v168 = bic_r(v132, v19);
														v169 = any(&v168);
														if v169 {
															v172 = bsl_r(v168, add_r(v117, splat(1u32 as u32)), v117);
															(v116, v117, v118) = (v168, v172, v167);
															continue 'l29;
														} else {
															v121 = v167;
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
												v175 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v177 = cne_r(v175, splat(4294967295u32 as u32));
												v178 = and_r(v127, v177);
												v179 = bic_r(v127, v177);
												v180 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
												v181 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
												v182 = bsl_r(v179, v181, v180);
												v184 = ceq_r(v182, splat(4294967295u32 as u32));
												v185 = and_r(v127, v184);
												v186 = orr_r(v125, v185);
												v187 = bic_r(v127, v186);
												v188 = bic_r(v187, v19);
												v189 = any(&v188);
												if v189 {
													v192 = i12e29afbdf160363(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, a0, a1, v31, a3, v53);
													v194 = ceq_r(v192, splat(0u32 as u32));
													v195 = and_r(v188, v194);
													v196 = orr_r(v186, v195);
													v197 = bic_r(v188, v196);
													v198 = bic_r(v197, v19);
													v199 = any(&v198);
													if v199 {
														v202 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let i = words2(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v204 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let i = words2(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v206 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words2(iota(0)); stj_u64(v198, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v208 = i8e9ea459c9c177ed(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, a1, v31);
														v209 = i0d0049896d3fd8f1(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, v208, v192, v202);
														v210 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
														v211 = i9eb6a49e5c1304fd(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, v182, v209, v210, v206);
														v212 = i17c1611ffdb7ad6e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, v182, splat64(0u64 as u64), splat(0u32 as u32));
														v213 = i74d4cae74c7d2449(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, a1, v31, v182, v192, v212, v204);
														v215 = lt64(v213, v32);
														v216 = and_r(v198, v215);
														v217 = bsl_w(v216, v213, v32);
														v218 = add64(v33, v211);
														v220 = lt64(v218, v33);
														v221 = bic_r(v198, v220);
														v223 = bsl_w(v198, bsl_w(v221, v218, splat64(18446744073709551615u64 as u64)), v33);
														v224 = bsl_r(v198, splat(1u32 as u32), v34);
														(v108, v109, v110) = (v217, v223, v224);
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
								v228 = bsl_r(v111, add_r(v31, splat(1u32 as u32)), v31);
								(v30, v31, v32, v33, v34) = (v111, v228, v108, v109, v110);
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
						v232 = cne_r(v37, splat(0u32 as u32));
						v233 = and_r(v20, v232);
						v234 = bic_r(v20, v232);
						v235 = any(&v233);
						if v235 {
							v238 = i80773521b250bf55(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v233, v39, 65536u64);
							v239 = add64(v38, v238);
							v241 = lt64(v239, v38);
							v242 = bic_r(v233, v241);
							v243 = bsl_w(v242, v239, splat64(18446744073709551615u64 as u64));
							v246 = v243;
							break 'b19;
						} else {
							v246 = splat64(v12 as u64);
							break 'b19;
						}
					}
					v248 = bsl_w(v20, bsl_w(v234, splat64(18446744073709551615u64 as u64), v246), splat64(18446744073709551615u64 as u64));
					v28 = v248;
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

/// `replace_rows_clear_items_n`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i82f6b4923017ed0d(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v4, a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8323ad529055e68d(cx: Cx) {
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
	id2c461ab36f2878e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_map_write_items_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i832e10d386fe49e0(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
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
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v65 = i9998e6e77c67fdf5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v63);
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
								v143 = i84c1659e310c7803(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v111, v139, splat(v142 as u32));
								v145 = lda_u32(add64(v143, splat64(320u64 as u64)), v111);
								v148 = v145;
								break 'b25;
							} else {
								v148 = splat(v42 as u32);
								break 'b25;
							}
						}
						v150 = (words2(bsl_r(v133, splat(0u32 as u32), v148))[first(&v57) & 7] as u32);
						i917b8eeae670424b(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v88, a3, v150);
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
		i63f7d9c53b1abaac(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `live_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8351691ab6e2a829(cx: Cx, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v4: R<2>;
	let mut v6: u32;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v23: R<4>;
	let mut v24: R<4>;
	let mut v25: u64;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v14: R<2>;
	let mut v33: R<4>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v6 = 0u32;
	(v8, v9, v10, v11) = (v0, splat(a1 as u32), splat(v6 as u32), v4);
	'l1: loop {
		'b6: {
			v12 = any(&v8);
			if v12 {
				v18 = cne_r(v9, splat(4294967295u32 as u32));
				v19 = and_r(v8, v18);
				v20 = any(&v19);
				if v20 {
					'b9: {
						v23 = fla((cx.fp as u64).wrapping_add(7680), 80);
						v24 = fla((cx.fp as u64).wrapping_add(10240), 80);
						v25 = (l64(a0)[first(&v19) & 7] as u64);
						v27 = eq64(a0, splat64(v25 as u64));
						v28 = bic_r(v19, v27);
						v29 = any(&v28);
						if v29 {
							idde38e5e2da18c85(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, a0, v9);
							v33 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v19, 80);
							break 'b9;
						} else {
							i15ab0f9ccffd1cdf(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, v25, v9);
							v37 = fla((cx.fp as u64).wrapping_add(22528), 80);
							cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(22528), &v19, 80);
							break 'b9;
						}
					}
					'b12: {
						cpyb((cx.fp as u64).wrapping_add(7680), (cx.fp as u64).wrapping_add(10240), &v19, 80);
						v41 = i47a441ce51ab8070(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v19, a0, v23, a2);
						v42 = cne_r(v41, splat(4294967295u32 as u32));
						v43 = v42;
						v44 = and_r(v19, v43);
						v45 = any(&v44);
						if v45 {
							v47 = i03f593b67b546e3c(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v44, a0, splat(a1 as u32), v41);
							v48 = bsl_r(v44, v47, v42);
							v51 = v48;
							break 'b12;
						} else {
							v51 = v42;
							break 'b12;
						}
					}
					v52 = v51;
					v53 = and_r(v19, v52);
					v54 = bsl_r(v53, v41, v10);
					v55 = orr_r(v11, v53);
					v56 = bic_r(v19, v55);
					v57 = fla((cx.fp as u64).wrapping_add(7732), 80);
					v58 = ld_u32(((cx.fp as u64).wrapping_add(7732)) as *const u8, iota(0), 80);
					v59 = bsl_r(v56, v58, v9);
					(v8, v9, v10, v11) = (v56, v59, v54, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v14 = bic_r(v0, v11);
		return bsl_r(v14, splat(4294967295u32 as u32), v10);
	}
}

/// `wv_index`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i836c448c062c5102(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v22: R<4>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<4>;
	let mut v45: R<4>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(40u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = ia1b673dd59fafaa7(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
	(v16, v17, v18, v19) = (v1, v14, v5, splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v25 = cne_r(v17, splat(4294967295u32 as u32));
				v26 = and_r(v16, v25);
				v27 = any(&v26);
				if v27 {
					'b9: {
						v31 = ceq_r(v17, a2);
						v32 = and_r(v26, v31);
						v33 = orr_r(v18, v32);
						v34 = bic_r(v26, v33);
						v35 = any(&v34);
						if v35 {
							v38 = i149c42b8a462d8aa(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, v17);
							v39 = v38;
							v40 = and_r(v34, v39);
							v42 = bsl_w(v40, add64(v19, splat64((1i64 as i64) as u64)), v19);
							v45 = v42;
							break 'b9;
						} else {
							v45 = v19;
							break 'b9;
						}
					}
					if v35 {
						v47 = i3805ac45364654cf(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, a0, a1, v17);
						v48 = bsl_r(v34, v47, v17);
						(v16, v17, v18, v19) = (v34, v48, v33, v45);
						continue 'l1;
					} else {
						v22 = v45;
						break 'b6;
					}
				} else {
					v22 = v19;
					break 'b6;
				}
			} else {
				v22 = v19;
				break 'b6;
			}
		}
		return v22;
	}
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i839eedc78634f266(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v16: R<2>;
	let mut v50: R<2>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: bool;
	let mut v127: R<2>;
	let mut v124: u32;
	let mut v125: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: u32;
	let mut v140: R<2>;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v141: R<2>;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v218: R<2>;
	let mut v219: u32;
	let mut v220: R<2>;
	let mut v168: u64;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: bool;
	let mut v221: bool;
	let mut v177: R<2>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v182: R<4>;
	let mut v185: R<4>;
	let mut v187: R<4>;
	let mut v189: R<4>;
	let mut v191: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v223: R<2>;
	let mut v202: R<2>;
	let mut v204: R<4>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v237: u32;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: bool;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v257: u32;
	let mut v262: u32;
	let mut v265: u32;
	let mut v268: R<2>;
	let mut v269: u32;
	let mut v270: u32;
	let mut v215: R<2>;
	let mut v271: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: bool;
	let mut v273: u32;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v274: R<2>;
	let mut v275: bool;
	let mut v293: R<2>;
	let mut v296: R<4>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v308: u32;
	let mut v310: u32;
	let mut v311: R<2>;
	let mut v312: bool;
	let mut v322: u32;
	let mut v315: u32;
	let mut v325: u32;
	let mut v326: R<2>;
	let mut v329: R<2>;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: R<2>;
	let mut v367: R<2>;
	let mut v368: R<2>;
	let mut v370: u32;
	let mut v376: u32;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v385: bool;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<2>;
	let mut v396: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: R<2>;
	let mut v412: bool;
	let mut v418: R<2>;
	let mut v421: R<4>;
	let mut v424: R<2>;
	let mut v425: R<2>;
	let mut v426: R<2>;
	let mut v428: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v616: u64;
	let mut v617: u64;
	let mut v439: R<2>;
	let mut v440: R<4>;
	let mut v441: R<2>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v444: R<4>;
	let mut v446: R<4>;
	let mut v449: R<4>;
	let mut v450: R<4>;
	let mut v455: R<2>;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<4>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: bool;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: bool;
	let mut v479: R<2>;
	let mut v480: R<2>;
	let mut v481: bool;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: R<2>;
	let mut v515: R<2>;
	let mut v516: R<2>;
	let mut v520: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: R<2>;
	let mut v545: R<2>;
	let mut v546: R<2>;
	let mut v484: u64;
	let mut v485: u64;
	let mut v486: u32;
	let mut v487: R<2>;
	let mut v495: u32;
	let mut v498: R<2>;
	let mut v499: bool;
	let mut v547: bool;
	let mut v534: R<2>;
	let mut v536: R<2>;
	let mut v537: R<4>;
	let mut v538: R<2>;
	let mut v540: R<2>;
	let mut v542: R<2>;
	let mut v543: bool;
	let mut v503: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v563: bool;
	let mut v613: u32;
	let mut v568: R<4>;
	let mut v573: R<2>;
	let mut v574: bool;
	let mut v549: R<2>;
	let mut v550: R<2>;
	let mut v554: R<2>;
	let mut v558: bool;
	let mut v578: R<2>;
	let mut v581: u32;
	let mut v582: R<2>;
	let mut v583: u32;
	let mut v584: R<2>;
	let mut v586: R<4>;
	let mut v588: R<2>;
	let mut v589: R<2>;
	let mut v596: R<2>;
	let mut v597: bool;
	let mut v601: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(8704);
	v76 = (cx.fp as u64).wrapping_add(14336);
	ieb80a7aaea84a78f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = i347dbb2c26c3494f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i149bd986a7b181d1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v101 = a29.wrapping_sub(v85);
			v103 = ceq_r(a30, splat(0u32 as u32));
			v104 = and_r(v16, v103);
			v105 = any(&v104);
			if v105 {
				'b8: {
					v107 = a27.wrapping_add(0u64);
					v112 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v113 = (v101 >= v112);
					if v113 {
						v127 = splat(if v113 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v124 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v125 = (v124 != 0u32);
							if v125 {
								v140 = splat(if v125 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v136 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v138 = bsl_r(v104, splat(if ((v136 != 0u32)) { u32::MAX } else { 0 }), splat(if v125 { u32::MAX } else { 0 }));
								v140 = v138;
								break 'b13;
							}
						}
						v141 = bsl_r(v104, v140, splat(if v113 { u32::MAX } else { 0 }));
						v127 = v141;
						break 'b8;
					}
				}
				v128 = v127;
				v129 = bic_r(v104, v128);
				v131 = (words2(bsl_r(v129, splat(0u32 as u32), splat(1u32 as u32)))[first(&v104) & 7] as u32);
				(((v107 as u64)) as *mut u32).write_unaligned(v131);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v117 = a27.wrapping_add(0u64);
		v118 = (((v117 as u64)) as *const u32).read_unaligned();
		v119 = (v118 != 0u32);
		if v119 {
			return ;
		} else {
			v145 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v146 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v148 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v153 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v154 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v153);
					v156 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v157 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v156);
					if v105 {
						(v163, v164) = (v104, splat(0u32 as u32));
						'l18: loop {
							v165 = any(&v163);
							if v165 {
								v168 = (((v157.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v171 = clt_r(v164, splat(((v168 as u32)) as u32));
								v172 = and_r(v163, v171);
								v173 = any(&v172);
								if v173 {
									'b32: {
										v177 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v164));
										v180 = ld_u64((0u64.wrapping_add((v157 as u64))) as *const u8, ix_on(v172, v177), 1);
										v181 = lo::<2, 4>(v180);
										v182 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v172, 16);
										{ let i = words2(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words2(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v187 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words2(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v189 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words2(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v191 = i9b0c0abb05443550(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v172, v154, v181, 0u32, v182);
										v193 = ceq_r(v191, splat(4294967295u32 as u32));
										v194 = and_r(v172, v193);
										v195 = bic_r(v172, v194);
										v196 = any(&v195);
										if v196 {
											{ let i = words2(v191); stj_u32(v195, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v202 = add_r(v191, splat(8u32 as u32));
											v204 = add64(splat64(v154 as u64), cat_w(v202, R([vdupq_n_u32(0); 2])));
											v205 = v154.wrapping_add(376u64);
											v206 = (((v205 as u64)) as *const u64).read_unaligned();
											{ let i = words2(v202); stj_u32(v195, splat(((v206 as u32)) as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v205 as u64)) as *mut u64).write_unaligned((l64(cat_w(v191, R([vdupq_n_u32(0); 2])))[last(&v195)] as u64));
											break 'b32;
										} else {
											break 'b32;
										}
									}
									if v173 {
										v215 = bsl_r(v172, add_r(v164, splat(1u32 as u32)), v164);
										(v163, v164) = (v172, v215);
										continue 'l18;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							} else {
								break 'b19;
							}
						}
					} else {
						break 'b19;
					}
				}
				(v218, v219, v220) = (v16, 0u32, v50);
				'l22: loop {
					'b31: {
						v221 = any(&v218);
						if v221 {
							v228 = splat(if ((v219 < 9u32)) { u32::MAX } else { 0 });
							v229 = and_r(v218, v228);
							v230 = any(&v229);
							if v230 {
								v237 = (((v146.wrapping_add(((352u32.wrapping_add(4u32.wrapping_mul(v219)) as u64))) as u64)) as *const u32).read_unaligned();
								v239 = splat(if ((v237 == 4294967295u32)) { u32::MAX } else { 0 });
								v240 = and_r(v229, v239);
								v241 = orr_r(v220, v240);
								v242 = bic_r(v229, v241);
								v243 = any(&v242);
								if v243 {
									v247 = if any(&v242) { v219.wrapping_add(1u32) } else { v219 };
									(v218, v219, v220) = (v242, v247, v241);
									continue 'l22;
								} else {
									v223 = v241;
									break 'b31;
								}
							} else {
								v223 = v220;
								break 'b31;
							}
						} else {
							v223 = v220;
							break 'b31;
						}
					}
					v224 = bic_r(v16, v223);
					v225 = any(&v224);
					if v225 {
						v250 = (cx.fp as u64).wrapping_add(29696);
						core::ptr::copy((v75 as u64) as *const u8, (v250 as u64) as *mut u8, 176);
						v252 = (((v92 as u64)) as *const u64).read_unaligned();
						v254 = i05fa84e00920a837(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v224, v250, ((v252 as u32)));
						v256 = (((v254.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
						v257 = (v256 as u32);
						v262 = (((v146.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v257)) as u64))) as u64)) as *const u32).read_unaligned();
						v265 = 32u32.wrapping_add(((43u32 & ((!7u32)))));
						(v268, v269, v270) = (v224, 0u32, 0u32);
						'l39: loop {
							'b44: {
								v271 = any(&v268);
								if v271 {
									v278 = splat(if ((v269 < v257)) { u32::MAX } else { 0 });
									v279 = and_r(v268, v278);
									v280 = any(&v279);
									if v280 {
										'b49: {
											v283 = add_r(splat(v269 as u32), a30);
											v284 = clt_r(v283, splat(v257 as u32));
											v285 = v284;
											v286 = and_r(v279, v285);
											v287 = any(&v286);
											if v287 {
												v293 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v283), splat(0u32 as u32))));
												v296 = ld_u64((0u64.wrapping_add((v254 as u64))) as *const u8, ix_on(v286, v293), 1);
												v299 = id76a20a8dc522875(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v286, v154, (lo::<2, 4>(v296)));
												v301 = bsl_r(v286, ceq_r(v299, splat(4294967295u32 as u32)), v284);
												v304 = v301;
												break 'b49;
											} else {
												v304 = v284;
												break 'b49;
											}
										}
										v305 = v304;
										v306 = bic_r(v279, v305);
										v308 = if08e4cb8928bc00b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v279, bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
										v310 = if any(&v279) { v270.wrapping_add(v308) } else { v270 };
										v311 = bic_r(v279, v223);
										v312 = any(&v311);
										if v312 {
											v315 = if any(&v311) { v269.wrapping_add(a31) } else { v269 };
											(v268, v269, v270) = (v311, v315, v310);
											continue 'l39;
										} else {
											v273 = v310;
											break 'b44;
										}
									} else {
										v273 = v270;
										break 'b44;
									}
								} else {
									v273 = v270;
									break 'b44;
								}
							}
							'b50: {
								v274 = and_r(v224, v103);
								v275 = any(&v274);
								if v275 {
									(((v117 as u64)) as *mut u32).write_unaligned(v273);
									break 'b50;
								} else {
									break 'b50;
								}
							}
							'b55: {
								v322 = (((v117 as u64)) as *const u32).read_unaligned();
								if v275 {
									v325 = i5ed206230d679c95(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v274, v154, v322);
									v326 = bsl_r(v274, splat(v325 as u32), splat(0u32 as u32));
									v329 = v326;
									break 'b55;
								} else {
									v329 = splat(0u32 as u32);
									break 'b55;
								}
							}
							'b58: {
								if v275 {
									(((v117 as u64)) as *mut u32).write_unaligned((words2(v329)[last(&v274)] as u32));
									break 'b58;
								} else {
									break 'b58;
								}
							}
							'b61: {
								v335 = (((v117 as u64)) as *const u32).read_unaligned();
								v337 = icb16a222587bcba3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, v154, v322);
								v339 = (((v154.wrapping_add(360u64) as u64)) as *const u64).read_unaligned();
								v340 = (v339 as u32);
								if ((v340 == 0u32)) {
									v349 = 0u32;
									break 'b61;
								} else {
									v347 = (((v154.wrapping_add(((v340.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
									v349 = v347;
									break 'b61;
								}
							}
							'b64: {
								v351 = splat(if ((v337 != v349)) { u32::MAX } else { 0 });
								v352 = bic_r(v224, v351);
								v355 = if any(&v352) { 0u32 } else { 32u32.wrapping_add(4u32.wrapping_mul(v337)) };
								v356 = v154.wrapping_add(352u64);
								v357 = (((v356 as u64)) as *const u64).read_unaligned();
								v358 = 384u64.wrapping_add(v357);
								v360 = v358.wrapping_add(((v355 as u64)));
								v361 = v322.wrapping_sub(v335);
								v362 = (v361 as u64);
								v366 = ic2f5eafc92fb50b9(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, v100, 13u32, splat64(v360.wrapping_add(v362.wrapping_mul(((v265 as u64)))) as u64));
								v367 = v366;
								v368 = bic_r(v224, v367);
								v370 = i6d74c118b3ac03ed(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, bsl_r(v368, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
								if v275 {
									(((v117 as u64)) as *mut u32).write_unaligned(v370);
									break 'b64;
								} else {
									break 'b64;
								}
							}
							v376 = (((v117 as u64)) as *const u32).read_unaligned();
							if ((v376 == 0u32)) {
								return ;
							} else {
								if v225 {
									'b71: {
										v383 = splat(if ((v355 != 0u32)) { u32::MAX } else { 0 });
										v384 = and_r(v224, v383);
										v385 = any(&v384);
										if v385 {
											if2bafcb962a66b07(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v384, v154, v337, a30, a31);
											break 'b71;
										} else {
											break 'b71;
										}
									}
									v391 = (((v356 as u64)) as *const u64).read_unaligned();
									v393 = 384u32.wrapping_add(((v391 as u32)));
									(v395, v396, v397, v398) = (v224, 0u32, splat(0u32 as u32), splat(0u32 as u32));
									'l72: loop {
										'b77: {
											v399 = any(&v395);
											if v399 {
												v403 = splat(if ((v396 < v257)) { u32::MAX } else { 0 });
												v404 = and_r(v395, v403);
												v405 = any(&v404);
												if v405 {
													'b82: {
														v408 = add_r(splat(v396 as u32), a30);
														v409 = clt_r(v408, splat(v257 as u32));
														v410 = v409;
														v411 = and_r(v404, v410);
														v412 = any(&v411);
														if v412 {
															v418 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v408), splat(0u32 as u32))));
															v421 = ld_u64((0u64.wrapping_add((v254 as u64))) as *const u8, ix_on(v411, v418), 1);
															v424 = bsl_r(v411, (lo::<2, 4>(v421)), splat(0u32 as u32));
															v425 = id76a20a8dc522875(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v411, v154, v424);
															v426 = bsl_r(v411, v425, splat(4294967295u32 as u32));
															v428 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v408));
															v431 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v411, v428), 1);
															v432 = bsl_r(v411, v431, splat(0u32 as u32));
															(v435, v436, v437) = (v426, v432, v424);
															break 'b82;
														} else {
															(v435, v436, v437) = (splat(4294967295u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
															break 'b82;
														}
													}
													'b88: {
														v439 = and_r(v409, ceq_r(v435, splat(4294967295u32 as u32)));
														v440 = fla((cx.fp as u64).wrapping_add(26624), 8);
														v441 = v439;
														v442 = bic_r(v404, v441);
														v443 = bsl_r(v442, splat(0u32 as u32), splat(1u32 as u32));
														v444 = fla((cx.fp as u64).wrapping_add(26880), 8);
														i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v404, v443, a30, a31, a27);
														v446 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v404, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v404, 8);
														v449 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v450 = fla((cx.fp as u64).wrapping_add(27392), 8);
														i7a892ed65124b58b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v404, v436, a30, a31, a27);
														cpyb((cx.fp as u64).wrapping_add(27392), (cx.fp as u64).wrapping_add(32768), &v404, 8);
														cpyb((cx.fp as u64).wrapping_add(27136), (cx.fp as u64).wrapping_add(27392), &v404, 8);
														v455 = clt_r(v397, splat(v335 as u32));
														v456 = and_r(v404, v455);
														v457 = bic_r(v404, v455);
														v458 = sub_r(splat(v335 as u32), v397);
														v459 = fla((cx.fp as u64).wrapping_add(26628), 8);
														v460 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v462 = clt_r(v458, v460);
														v463 = bic_r(v456, v462);
														v464 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
														v466 = bsl_r(v457, splat(0u32 as u32), bsl_r(v463, v464, v458));
														v467 = and_r(v404, v103);
														v468 = any(&v467);
														if v468 {
															(v474, v475) = (v467, splat(0u32 as u32));
															'l87: loop {
																v476 = any(&v474);
																if v476 {
																	v479 = clt_r(v475, v466);
																	v480 = and_r(v474, v479);
																	v481 = any(&v480);
																	if v481 {
																		v484 = v154.wrapping_add(376u64);
																		v485 = (((v484 as u64)) as *const u64).read_unaligned();
																		v486 = (v485 as u32);
																		v487 = add_r(splat(1u32 as u32), v475);
																		{ let i = words2(v487); stj_u32(v480, splat(v486 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
																		v495 = (((v154.wrapping_add(((v486.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																		(((v484 as u64)) as *mut u64).write_unaligned(((v495 as u64)));
																		v498 = bic_r(v480, v223);
																		v499 = any(&v498);
																		if v499 {
																			v503 = bsl_r(v498, add_r(v475, splat(1u32 as u32)), v475);
																			(v474, v475) = (v498, v503);
																			continue 'l87;
																		} else {
																			break 'b88;
																		}
																	} else {
																		break 'b88;
																	}
																} else {
																	break 'b88;
																}
															}
														} else {
															break 'b88;
														}
													}
													'b96: {
														if v412 {
															v506 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v507 = add_r(v397, v506);
															v509 = cne_r(v435, splat(4294967295u32 as u32));
															v510 = bic_r(v411, v509);
															v512 = clt_r(v507, splat(v335 as u32));
															v513 = and_r(v510, v512);
															v514 = bic_r(v510, v512);
															v515 = ld_u32(((cx.fp as u64).wrapping_add(26624)) as *const u8, iota(0), 8);
															v516 = add_r(splat(1u32 as u32), v515);
															v520 = ld_u32(base_on(&v513, 0u64.wrapping_add((a28 as u64))), ix_on(v513, v516), 4);
															v525 = bsl_r(v510, bsl_r(v514, add_r(splat(v393 as u32), mul_r(sub_r(v507, splat(v335 as u32)), splat(v265 as u32))), v520), v435);
															v526 = ld_u32(((cx.fp as u64).wrapping_add(27136)) as *const u8, iota(0), 8);
															v527 = add_r(v398, v526);
															v528 = add_r(v525, splat(4u32 as u32));
															{ let i = words2(v528); stj_u32(v411, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v545, v546) = (v411, splat(0u32 as u32));
															'l95: loop {
																'b105: {
																	v547 = any(&v545);
																	if v547 {
																		v561 = clt_r(v546, splat(4u32 as u32));
																		v562 = and_r(v545, v561);
																		v563 = any(&v562);
																		if v563 {
																			v568 = add64(add64(splat64(v154 as u64), cat_w(v525, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
																			sta_u16(add64(v568, cat_w(mul_r(splat(2u32 as u32), v546), R([vdupq_n_u32(0); 2]))), v562, splat(0u16 as u32));
																			v573 = bic_r(v562, v223);
																			v574 = any(&v573);
																			if v574 {
																				v578 = bsl_r(v573, add_r(v546, splat(1u32 as u32)), v546);
																				(v545, v546) = (v573, v578);
																				continue 'l95;
																			} else {
																				break 'b105;
																			}
																		} else {
																			break 'b105;
																		}
																	} else {
																		break 'b105;
																	}
																}
																'b111: {
																	v549 = bic_r(v411, v223);
																	v550 = add_r(v525, splat(24u32 as u32));
																	{ let i = words2(v550); stj_u32(v549, splat(9u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v554 = add_r(v525, splat(28u32 as u32));
																	{ let i = words2(v554); stj_u32(v549, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v558 = any(&v549);
																	if v558 {
																		v581 = 0u32;
																		'l110: loop {
																			v582 = add_r(v525, splat(32u32 as u32));
																			v583 = 4u32.wrapping_mul(v581);
																			v584 = add_r(v582, splat(v583 as u32));
																			v586 = add64(splat64(v154 as u64), cat_w(v584, R([vdupq_n_u32(0); 2])));
																			v588 = i2b5bf4f29de8400a(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v549, v146, v257, v262, add_r(v527, v436), v581);
																			v589 = i2b5bf4f29de8400a(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v549, v146, v257, v262, v527, v581);
																			{ let i = words2(v584); stj_u32(v549, sub_r(v588, v589), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			if v558 {
																				v601 = v581.wrapping_add(1u32);
																				if v558 {
																					if ((v601 < 9u32)) {
																						v581 = v601;
																						continue 'l110;
																					} else {
																						break 'b111;
																					}
																				} else {
																					break 'b111;
																				}
																			} else {
																				break 'b111;
																			}
																		}
																	} else {
																		break 'b111;
																	}
																}
																{ let i = words2(v525); stj_u32(v549, v437, |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v596 = and_r(v549, v441);
																v597 = any(&v596);
																if v597 {
																	i58114e90b579ac47(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v596, v154, v525);
																	break 'b96;
																} else {
																	break 'b96;
																}
															}
														} else {
															break 'b96;
														}
													}
													v534 = ld_u32(((cx.fp as u64).wrapping_add(26628)) as *const u8, iota(0), 8);
													v536 = bsl_r(v404, add_r(v397, v534), v397);
													v537 = fla((cx.fp as u64).wrapping_add(27140), 8);
													v538 = ld_u32(((cx.fp as u64).wrapping_add(27140)) as *const u8, iota(0), 8);
													v540 = bsl_r(v404, add_r(v398, v538), v398);
													v542 = bic_r(v404, v223);
													v543 = any(&v542);
													if v543 {
														v613 = if any(&v542) { v396.wrapping_add(a31) } else { v396 };
														(v395, v396, v397, v398) = (v542, v613, v536, v540);
														continue 'l72;
													} else {
														break 'b77;
													}
												} else {
													break 'b77;
												}
											} else {
												break 'b77;
											}
										}
										if v275 {
											v616 = v154.wrapping_add(368u64);
											v617 = (((v616 as u64)) as *const u64).read_unaligned();
											(((v616 as u64)) as *mut u64).write_unaligned(v617.wrapping_add(((v322 as u64))));
											if ((v322 > v335)) {
												(((v356 as u64)) as *mut u64).write_unaligned(((v393.wrapping_add(v361.wrapping_mul(v265)).wrapping_sub(384u32) as u64)));
												return ;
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
						}
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `wv_rhead`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83d7874d77c0b955(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<2>) -> R<2> {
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
				v79 = i3066c8d1c17e1c2f(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v76, v17, a1, a2, a3);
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

/// `text_ok`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i83e54ed701f62aab(cx: Cx, k: R<2>, a0: u64) -> R<2> {
	let mut v2: R<2>;
	let mut v5: R<2>;
	let mut v8: u32;
	let mut v9: bool;
	let mut v11: u32;
	let mut v12: R<4>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v21: R<2>;
	v2 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v8 = 0u32;
	v9 = false;
	v11 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v12 = fla((cx.fp as u64).wrapping_add(768), 4);
	{ let i = words2(iota(0)); stj_u32(v2, splat(v11 as u32), |j| (((cx.fp as u64).wrapping_add(768)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
	(v15, v16, v17, v18) = (v2, splat(v8 as u32), splat(if v9 { u32::MAX } else { 0 }), v5);
	'l1: loop {
		'b6: {
			v19 = any(&v15);
			if v19 {
				v24 = fla((cx.fp as u64).wrapping_add(1024), 4);
				v25 = ia425a34a6e6db00d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v15, splat64(a0 as u64), v12, v24);
				v26 = bsl_r(v15, v25, v16);
				v28 = cne_r(v25, splat(0u32 as u32));
				v29 = and_r(v15, v28);
				v30 = any(&v29);
				if v30 {
					v34 = ceq_r(v26, splat(4294967295u32 as u32));
					v35 = and_r(v29, v34);
					v36 = bsl_r(v35, splat(if false { u32::MAX } else { 0 }), v17);
					v37 = orr_r(v18, v35);
					v38 = bic_r(v29, v37);
					(v15, v16, v17, v18) = (v38, v26, v36, v37);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v21 = bic_r(v2, v18);
		return bsl_r(v21, splat(if true { u32::MAX } else { 0 }), v17);
	}
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i843b48b224a10315(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = iec15f0ab17849efb(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, add_r(splat(v22 as u32), mul_r(a3, splat(776u32 as u32))), v12, a2);
	return v25;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84634076ed41b79f(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v22: u32;
	let mut v25: R<4>;
	v1 = k;
	v12 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v13 = a1.wrapping_add(24u32);
	v16 = (((a0.wrapping_add(((v13 as u64))) as u64)) as *const u32).read_unaligned();
	v18 = (((v16 as i32)) as u32);
	v20 = (v13 & ((18446744073709551608u64 as u32)));
	v22 = v20.wrapping_add(v18.wrapping_mul(8u32));
	v25 = id20c8faeb74ab45e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, a0, v22.wrapping_add(a3.wrapping_mul(776u32)), v12, a2);
	return v25;
}

/// `wv_xknown`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i8481ead1386bf2aa(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v11: bool;
	let mut v16: u64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	'b5: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v25 = add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a2))) as u32));
				v26 = add64(a0, splat64(176u64 as u64));
				v27 = lda_u64(v26, v1);
				v28 = cat_w(v25, R([vdupq_n_u32(0); 2]));
				v30 = lda_u32(add64(v27, v28), v1);
				v32 = ceq_r(v30, splat(1u32 as u32));
				v33 = and_r(v1, v32);
				v34 = any(&v33);
				if v34 {
					v40 = i31bc7a7d7359b8e9(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v33, a0, a2);
					v41 = cne_r(v40, splat(4294967295u32 as u32));
					(v44, v45) = (v33, v41);
					break 'b6;
				} else {
					(v44, v45) = (v5, splat(if v11 { u32::MAX } else { 0 }));
					break 'b6;
				}
			}
			v46 = bic_r(v1, v44);
			v47 = any(&v46);
			if v47 {
				v49 = ceq_r(v30, splat(2u32 as u32));
				v50 = v49;
				v51 = and_r(v46, v50);
				v52 = lda_u64(v26, v51);
				v56 = lda_u32(add64(v52, cat_w(add_r(v25, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v51);
				v57 = and_r(v56, splat(255u32 as u32));
				v59 = lda_u32(add64(a0, splat64(264u64 as u64)), v51);
				v62 = and_r(v49, ceq_r(v57, v59));
				v63 = and_r(v46, v62);
				v64 = bsl_r(v63, splat(if false { u32::MAX } else { 0 }), v45);
				v65 = orr_r(v44, v63);
				v66 = bic_r(v46, v65);
				v67 = any(&v66);
				if v67 {
					v70 = lda_u64(v26, v66);
					v72 = lda_u32(add64(v70, v28), v66);
					v73 = ceq_r(v72, splat(2u32 as u32));
					v75 = orr_r(v73, ceq_r(v72, splat(4u32 as u32)));
					v78 = bsl_r(v66, orr_r(v75, ceq_r(v72, splat(5u32 as u32))), v64);
					v38 = v78;
					break 'b5;
				} else {
					v38 = v64;
					break 'b5;
				}
			} else {
				v38 = v45;
				break 'b5;
			}
		} else {
			v36 = i227c2df7a15d91c0(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v16, a1, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `desc_row`, called.
#[target_feature(enable = "simd128")]
#[target_feature(enable = "simd128")]
pub(super) unsafe fn i84be5048195a8a43(cx: Cx, k: R<2>, a0: u64, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v22: R<4>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v9 = (((a0 as u64)) as *const u32).read_unaligned();
	v10 = a0.wrapping_add(8u64);
	(v12, v13, v14) = (v2, splat(0u32 as u32), splat(v9 as u32));
	'l1: loop {
		'b6: {
			v15 = any(&v12);
			if v15 {
				v31 = clt_r(v13, v14);
				v32 = and_r(v12, v31);
				v33 = any(&v32);
				if v33 {
					v37 = R(core::array::from_fn(|r| vshlq_u32(add_r(v13, v14).0[r], vdupq_n_s32(-1))));
					v41 = ld_u32((0u64.wrapping_add((v10 as u64))) as *const u8, ix_on(v32, v37), 32);
					v43 = clt_r(v41, a1);
					v44 = and_r(v32, v43);
					v45 = bic_r(v32, v43);
					v47 = bsl_r(v44, add_r(v37, splat(1u32 as u32)), v13);
					v48 = bsl_r(v45, v37, v14);
					(v12, v13, v14) = (v32, v47, v48);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v17 = clt_r(v13, splat(v9 as u32));
		v18 = v17;
		v19 = and_r(v2, v18);
		v22 = add64(splat64(v10 as u64), mul64(cat_w(v13, R([vdupq_n_u32(0); 2])), splat64(32u64 as u64)));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((v10 as u64))), ix_on(v19, v13), 32);
		v26 = and_r(v17, ceq_r(v23, a1));
		v27 = bic_r(v2, v26);
		return bsl_w(v27, splat64(0u64 as u64), v22);
	}
}

