//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `po_group_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7050ad4f1992300(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v28: R<2>;
	let mut v35: bool;
	let mut v42: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v37: R<1>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<1>;
	let mut v248: R<2>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: bool;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v119: bool;
	let mut v228: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v121: R<1>;
	let mut v136: R<2>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: bool;
	let mut v146: R<2>;
	let mut v147: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: bool;
	let mut v157: R<2>;
	let mut v158: u32;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v206: R<2>;
	let mut v208: R<1>;
	let mut v209: R<2>;
	let mut v210: R<1>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<2>;
	let mut v224: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: bool;
	let mut v172: R<1>;
	'b4: {
		v4 = k;
		v12 = 0u64;
		v16 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v17 = i6fd551248f865200(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
		v18 = v17;
		v19 = and_r(v4, v18);
		v20 = bic_r(v4, v19);
		v21 = any(&v20);
		if v21 {
			v25 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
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
								{ let i = words1(iota(0)); stj_u32(v45, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v51 = fla((cx.fp as u64).wrapping_add(11520), 4);
								{ let i = words1(iota(0)); stj_u32(v45, splat(4294967295u32 as u32), |j| (((cx.fp as u64).wrapping_add(11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v53 = fla((cx.fp as u64).wrapping_add(11776), 4);
								{ let i = words1(iota(0)); stj_u32(v45, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								v55 = ceq_r(v31, a2);
								v60 = orr_r(v55, ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v31, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
								v61 = v60;
								v62 = bic_r(v45, v61);
								v63 = any(&v62);
								if v63 {
									v66 = i392283d633fb7faa(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v62, a0, a1, v31);
									v68 = bsl_r(v62, ceq_r(v66, R([vdupq_n_u32(0); 1])), v60);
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
									v76 = i6fd551248f865200(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v73, a0, a1, v31);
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
									v85 = if2099b42b2ac75b2(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v82, a0, a1, v31, v49, v51);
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
									v97 = iaf4e5b05989a9f94(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v94, a0, a1, v31, v25, v53);
									v98 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11776)) as *const u32).add(16 * r))));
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
															{ let i = words1(iota(0)); stj_u64(v132, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v138 = (words1(v117)[first(&v132) & 15] as u32);
															v139 = i7ae7806ada3973be(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v132, a0, a1, a2, v138, v136);
															v140 = ceq_r(v139, splat(1u32 as u32));
															v141 = v140;
															v142 = and_r(v132, v141);
															v143 = any(&v142);
															if v143 {
																v146 = ld64n((cx.fp as u64).wrapping_add(12544) as u64);
																v147 = ib915ba546009af07(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v142, a0, a1, v146, a3);
																v149 = bsl_r(v142, ceq_r(v147, R([vdupq_n_u32(0); 1])), v140);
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
																v158 = (words1(v31)[first(&v154) & 15] as u32);
																v159 = i8f5a88027900f370(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v154, a0, a1, v158, v157);
																v161 = bsl_r(v154, ceq_r(v159, R([vdupq_n_u32(0); 1])), v152);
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
												v175 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(16 * r))));
												v177 = cne_r(v175, splat(4294967295u32 as u32));
												v178 = and_r(v127, v177);
												v179 = bic_r(v127, v177);
												v180 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(16 * r))));
												v181 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(16 * r))));
												v182 = bsl_r(v179, v181, v180);
												v184 = ceq_r(v182, splat(4294967295u32 as u32));
												v185 = and_r(v127, v184);
												v186 = orr_r(v125, v185);
												v187 = bic_r(v127, v186);
												v188 = bic_r(v187, v19);
												v189 = any(&v188);
												if v189 {
													v192 = iaf4e5b05989a9f94(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v188, a0, a1, v31, a3, v53);
													v194 = ceq_r(v192, splat(0u32 as u32));
													v195 = and_r(v188, v194);
													v196 = orr_r(v186, v195);
													v197 = bic_r(v188, v196);
													v198 = bic_r(v197, v19);
													v199 = any(&v198);
													if v199 {
														v202 = fla((cx.fp as u64).wrapping_add(12800), 4);
														{ let i = words1(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v204 = fla((cx.fp as u64).wrapping_add(13056), 4);
														{ let i = words1(iota(0)); stj_u32(v198, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
														v206 = fla((cx.fp as u64).wrapping_add(13312), 8);
														{ let i = words1(iota(0)); stj_u64(v198, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
														v208 = ia71e92bed91b8be6(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, a1, v31);
														v209 = i7ddcc91b6e47382e(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, v208, v192, v202);
														v210 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(16 * r))));
														v211 = i3427b49031168236(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, v182, v209, v210, v206);
														v212 = ie52affabfe7f9d26(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, v182, splat64(0u64 as u64), splat(0u32 as u32));
														v213 = ia7de270bd0a9c174(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v198, a0, a1, v31, v182, v192, v212, v204);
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
							v238 = i8138009e0c9e266c(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v233, v39, 65536u64);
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

/// `consolidate_segments`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic73a442bba9efc02(cx: Cx) {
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
	if6d4217ecceeecbe(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic73bf69b33b9467d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v61: u64;
	let mut v64: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v75: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v86: R<1>;
	let mut v91: u32;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v115: R<1>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u64;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: R<1>;
	let mut v164: u32;
	let mut v168: R<1>;
	let mut v170: R<2>;
	v10 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (cx.fp as u64).wrapping_add(7936);
	v59 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v61 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v61 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
	core::ptr::copy((v59 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v64 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v64 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v68 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v64);
			v72 = a1.wrapping_add((((v64.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v75 = a2.wrapping_add(((v64.wrapping_mul(v56) as u64)));
			v81 = ((v64.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v82 = a4.wrapping_add(v81);
			v83 = a5.wrapping_add(v81);
			v86 = add_r(splat(a27.wrapping_sub(v68).wrapping_mul(16u32) as u32), a28);
			v91 = (((v82.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v92 = cge_r(v86, splat(v91 as u32));
			v93 = v92;
			v94 = bic_r(v10, v93);
			v95 = any(&v94);
			if v95 {
				'b8: {
					v98 = (((v83.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v99 = (v98 != 0u32);
					if v99 {
						v114 = splat(if v99 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v110 = (((v83.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v112 = bsl_r(v94, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
						v114 = v112;
						break 'b8;
					}
				}
				v115 = bsl_r(v94, v114, v92);
				v102 = v115;
				break 'b7;
			} else {
				v102 = v92;
				break 'b7;
			}
		}
		v103 = v102;
		v104 = and_r(v10, v103);
		v105 = bic_r(v10, v104);
		v106 = any(&v105);
		if v106 {
			v118 = (((v72.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v119 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v118);
			v121 = (((v72.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v122 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v121);
			v123 = v72.wrapping_add(20u64);
			v124 = (((v123 as u64)) as *const u32).read_unaligned();
			v125 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v58, v124);
			v126 = (((v75 as u64)) as *const u32).read_unaligned();
			v127 = id3b10584f4b290cf(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v105, v119, v125, v122, v86, v126, 1u32);
			v129 = ceq_r(v127, splat(4294967295u32 as u32));
			v130 = and_r(v105, v129);
			v131 = orr_r(v104, v130);
			v132 = bic_r(v105, v131);
			v133 = any(&v132);
			if v133 {
				v136 = (cx.fp as u64).wrapping_add(20736);
				v137 = v72.wrapping_add(24u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v138);
				v141 = (((v72.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v142 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v141);
				v144 = (((v75.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v146 = (((v75.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v147 = (cx.fp as u64).wrapping_add(22272);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v72, v139, v142, 8u32, v144, v146);
				v149 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v149 as u64) as *const u8, (v147 as u64) as *mut u8, 48);
				core::ptr::copy((v147 as u64) as *const u8, (v136 as u64) as *mut u8, 48);
				v153 = (((v72.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v153);
				v156 = (((v72.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v156);
				v158 = (((v123 as u64)) as *const u32).read_unaligned();
				v159 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v158);
				v160 = (((v137 as u64)) as *const u32).read_unaligned();
				v161 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v160);
				v162 = i00444c04760dcc3c(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v132, v58, v119, v154, v157, v159, v161, v136, v122, v86, v127, 1u32);
				v164 = (((v122.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v168 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v164 as u32), v86), splat(3u32 as u32))));
				v170 = add64(splat64(v122 as u64), cat_w(v168, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v168); stj_u32(v132, orr_r(splat(268435456u32 as u32), v162), |j| ((0u64.wrapping_add((v122 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic75b357c9a7b31de(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v11: u32;
	let mut v15: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v30: R<1>;
	let mut v33: R<1>;
	'b3: {
		v0 = k;
		v9 = 0u32;
		v11 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v15 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32))));
		v18 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v15), 1);
		v19 = cne_r(v18, splat(4294967295u32 as u32));
		v20 = v19;
		v21 = and_r(v0, v20);
		v25 = and_r(v19, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-3)))), splat(v11 as u32)));
		v26 = and_r(v0, v25);
		v27 = bic_r(v0, v25);
		v28 = any(&v26);
		if v28 {
			v30 = and_r(v18, splat(7));
			v33 = v30;
			break 'b3;
		} else {
			v33 = splat(v9 as u32);
			break 'b3;
		}
	}
	return bsl_r(v27, splat(4294967295u32 as u32), v33);
}

/// `wv_held_in`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7b5f3a1b37cf06a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v18: R<2>;
	let mut v20: u32;
	let mut v22: u32;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v37: R<1>;
	'b3: {
		v3 = k;
		v13 = ceq_r(a4, splat(4294967295u32 as u32));
		v14 = and_r(v3, v13);
		v15 = bic_r(v3, v14);
		v16 = any(&v15);
		if v16 {
			v18 = fla((cx.fp as u64).wrapping_add(6656), 368);
			v20 = (((a1.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v22 = 384u32.wrapping_add(16u32.wrapping_mul(v20));
			v24 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v27 = add_r(splat(v22 as u32), mul_r(splat(8u32.wrapping_mul(v24) as u32), a2));
			v28 = fla((cx.fp as u64).wrapping_add(18432), 368);
			ic64600cfa0f2ec11(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, a0, a4, a1, v27, a3);
			v30 = fla((cx.fp as u64).wrapping_add(61440), 368);
			cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(61440), &v15, 368);
			cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(18432), &v15, 368);
			v33 = i0dc43cf5463cfc0c(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v15, v18);
			v34 = bsl_r(v15, v33, splat(4294967295u32 as u32));
			v37 = v34;
			break 'b3;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b3;
		}
	}
	return v37;
}

/// `change_rows_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7c38b57577e18cd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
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
	let mut v109: R<1>;
	let mut v120: R<1>;
	let mut v116: u32;
	let mut v118: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v122: R<1>;
	let mut v127: u64;
	let mut v128: u32;
	let mut v133: R<1>;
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
	v51 = (cx.fp as u64).wrapping_add(7680);
	v52 = (cx.fp as u64).wrapping_add(13312);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = cne_r(a27, splat(0u32 as u32));
	v59 = and_r(v6, v58);
	v60 = bic_r(v6, v59);
	v61 = any(&v60);
	if v61 {
		'b7: {
			if ((v44 == 0u32)) {
				v66 = (cx.fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
				v68 = i34885a9e8ddb7d15(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 1])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i2e1a8f37d4a523b0(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `own_live`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic7e0472e917a8b81(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u64, a4: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v12: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v23: R<1>;
	let mut v28: R<2>;
	let mut v26: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<2>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	'b5: {
		v3 = k;
		v12 = (((a3.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v13 = id51bdd7ac8ed395a(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v3, a3, a4);
		v15 = ceq_r(v13, R([vdupq_n_u32(0); 1]));
		v16 = and_r(v3, v15);
		v17 = bic_r(v3, v16);
		v18 = any(&v17);
		if v18 {
			'b6: {
				if ((v12 == 4294967295u32)) {
					v28 = splat64((0i64 as i64) as u64);
					break 'b6;
				} else {
					v26 = if9e9a71cd8acc6a1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v17, a3, a4, v12);
					v28 = v26;
					break 'b6;
				}
			}
			(v30, v31, v32, v33) = (v17, splat(a1 as u32), splat(if false { u32::MAX } else { 0 }), v16);
			'l7: loop {
				'b12: {
					v34 = any(&v30);
					if v34 {
						v40 = cne_r(v31, splat(a2 as u32));
						v41 = and_r(v30, v40);
						v42 = any(&v41);
						if v42 {
							v45 = fla((cx.fp as u64).wrapping_add(9472), 80);
							v46 = fla((cx.fp as u64).wrapping_add(12032), 80);
							ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, a0, v31);
							v48 = fla((cx.fp as u64).wrapping_add(24064), 80);
							cpyb((cx.fp as u64).wrapping_add(12032), (cx.fp as u64).wrapping_add(24064), &v41, 80);
							cpyb((cx.fp as u64).wrapping_add(9472), (cx.fp as u64).wrapping_add(12032), &v41, 80);
							v51 = i4cf394ea38a40bf1(Cx { fp: cx.fp.wrapping_add(15360), ..cx }, v41, v45, splat64(a3 as u64), v28, a4);
							v52 = v51;
							v53 = and_r(v41, v52);
							v54 = bsl_r(v53, splat(if false { u32::MAX } else { 0 }), v32);
							v55 = orr_r(v33, v53);
							v56 = bic_r(v41, v55);
							v57 = fla((cx.fp as u64).wrapping_add(9524), 80);
							v58 = ld_u32(((cx.fp as u64).wrapping_add(9524)) as *const u8, iota(0), 80);
							v59 = bsl_r(v56, v58, v31);
							(v30, v31, v32, v33) = (v56, v59, v54, v55);
							continue 'l7;
						} else {
							break 'b12;
						}
					} else {
						break 'b12;
					}
				}
				v36 = bic_r(v17, v33);
				v37 = bsl_r(v36, splat(if true { u32::MAX } else { 0 }), v32);
				v23 = v37;
				break 'b5;
			}
		} else {
			v23 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v23;
}

/// `consolidate_places_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic83c2fdcfd3b56b8(cx: Cx) {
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
	ie086bca8bf7b5b7c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `probe_cmp`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic84bf8b54301ae6b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v12: i32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v34: u64;
	let mut v40: R<2>;
	let mut v41: u32;
	let mut v42: i64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v24: R<1>;
	let mut v57: R<1>;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v12 = 0i32;
	(v16, v17, v18, v19) = (v1, splat(0u32 as u32), splat(v12 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v28 = clt_r(v17, a3);
				v29 = and_r(v16, v28);
				v30 = any(&v29);
				if v30 {
					v34 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
					v40 = ib5b2d4952030868f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a1, a2, and_r((lo::<1, 2>(shrv64(splat64(v34 as u64), and_r(lo::<1, 2>(cat_w(mul_r(splat(4u32 as u32), v17), R([vdupq_n_u32(0); 1]))), splat(63))))), splat(15u32 as u32)));
					v41 = (words1(v17)[first(&v29) & 15] as u32);
					v42 = i353b3e71095f28a5(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v29, a0, v41);
					v44 = ne64(v40, splat64(v42 as u64));
					v45 = and_r(v29, v44);
					v47 = lt64s(v40, splat64(v42 as u64));
					v48 = bic_r(v45, v47);
					v50 = bsl_r(v45, bsl_r(v48, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32)), v18);
					v51 = orr_r(v19, v45);
					v52 = bic_r(v29, v51);
					v53 = any(&v52);
					if v53 {
						v57 = bsl_r(v52, add_r(v17, splat(1u32 as u32)), v17);
						(v16, v17, v18, v19) = (v52, v57, v50, v51);
						continue 'l1;
					} else {
						(v22, v23) = (v51, v50);
						break 'b6;
					}
				} else {
					(v22, v23) = (v19, v18);
					break 'b6;
				}
			} else {
				(v22, v23) = (v19, v18);
				break 'b6;
			}
		}
		v24 = bic_r(v1, v22);
		return bsl_r(v24, splat((0i64 as i32) as u32), v23);
	}
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic85e1d3ee3fc890c(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i30d0b6efbffa2ea9(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = i9396a7b51992598c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `state_reading`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8602a8f79785bce(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v1: R<1>;
	let mut v8: R<1>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v37: R<2>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: bool;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v70: R<1>;
	v1 = k;
	v8 = R([vdupq_n_u32(0); 1]);
	sta_u64(a3, v1, splat64(0u64 as u64));
	v11 = add64(a3, splat64(8u64 as u64));
	sta_u64(v11, v1, splat64(0u64 as u64));
	v13 = add64(a3, splat64(16u64 as u64));
	sta_u64(v13, v1, splat64(0u64 as u64));
	(v16, v17, v18) = (v1, a1, v8);
	'l1: loop {
		v19 = any(&v16);
		if v19 {
			v22 = cne_r(v17, splat(4294967295u32 as u32));
			v23 = and_r(v16, v22);
			v24 = any(&v23);
			if v24 {
				'b8: {
					v27 = fla((cx.fp as u64).wrapping_add(6656), 80);
					v28 = fla((cx.fp as u64).wrapping_add(9216), 80);
					v29 = (l64(a0)[first(&v23) & 15] as u64);
					v31 = eq64(a0, splat64(v29 as u64));
					v32 = bic_r(v23, v31);
					v33 = any(&v32);
					if v33 {
						i25c6997ab6ef93cd(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, a0, v17);
						v37 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v23, 80);
						break 'b8;
					} else {
						ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v23, v29, v17);
						v41 = fla((cx.fp as u64).wrapping_add(20992), 80);
						cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(20992), &v23, 80);
						break 'b8;
					}
				}
				'b13: {
					cpyb((cx.fp as u64).wrapping_add(6656), (cx.fp as u64).wrapping_add(9216), &v23, 80);
					v45 = fla((cx.fp as u64).wrapping_add(6720), 80);
					v46 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(6720)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 1]));
					v48 = ceq_r(v46, R([vdupq_n_u32(0); 1]));
					v49 = and_r(v23, v48);
					v50 = any(&v49);
					if v50 {
						'b14: {
							v52 = ic29f372855bdb58c(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v49, v27, a2, a3);
							v54 = ceq_r(v52, R([vdupq_n_u32(0); 1]));
							v55 = and_r(v49, v54);
							v56 = any(&v55);
							if v56 {
								sta_u64(a3, v55, splat64(0u64 as u64));
								sta_u64(v11, v55, splat64(0u64 as u64));
								sta_u64(v13, v55, splat64(0u64 as u64));
								break 'b14;
							} else {
								break 'b14;
							}
						}
						v70 = orr_r(v18, v49);
						v59 = v70;
						break 'b13;
					} else {
						v59 = v18;
						break 'b13;
					}
				}
				v60 = bic_r(v23, v59);
				v61 = fla((cx.fp as u64).wrapping_add(6708), 80);
				v62 = ld_u32(((cx.fp as u64).wrapping_add(6708)) as *const u8, iota(0), 80);
				v63 = bsl_r(v60, v62, v17);
				(v16, v17, v18) = (v60, v63, v59);
				continue 'l1;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8c1ded728b5e60f(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v97: R<1>;
	let mut v126: R<1>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = i52edb60c1ad7c5b5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = i52edb60c1ad7c5b5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v126 = bsl_r(v120, add_r(v88, splat(1u32 as u32)), v88);
							(v87, v88, v89, v90, v91, v92) = (v120, v126, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `src_get`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d4cb842ccfed96(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: i64;
	let mut v9: u64;
	let mut v11: u32;
	let mut v14: R<2>;
	let mut v30: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v9 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v11 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		if ((v9 != 0u64)) {
			v14 = if04dad1af271f43a(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, v9, a1, a2);
			v30 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = fla((cx.fp as u64).wrapping_add(7936), 80);
				v17 = fla((cx.fp as u64).wrapping_add(7424), 4);
				v18 = fla((cx.fp as u64).wrapping_add(7680), 1);
				v19 = fla((cx.fp as u64).wrapping_add(10496), 80);
				i8c7dc4838e3f0412(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v1, splat64(a0 as u64), a1, v17, v18);
				v21 = fla((cx.fp as u64).wrapping_add(30208), 80);
				cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(30208), &v1, 80);
				cpyb((cx.fp as u64).wrapping_add(7936), (cx.fp as u64).wrapping_add(10496), &v1, 80);
				v24 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7680)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 1]));
				v25 = v24;
				v26 = and_r(v1, v25);
				v27 = bic_r(v1, v25);
				v28 = any(&v26);
				if v28 {
					v32 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(16 * r))));
					v33 = i810342b2d365a4d8(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v11, v32);
					v34 = fla((cx.fp as u64).wrapping_add(20224), 80);
					ie26bbe7c9045f4e9(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, a0, v33);
					v36 = fla((cx.fp as u64).wrapping_add(32256), 80);
					cpyb((cx.fp as u64).wrapping_add(20224), (cx.fp as u64).wrapping_add(32256), &v26, 80);
					v38 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(23552), ..cx }, v26, v34, v32, splat(a2 as u32));
					v41 = v38;
					break 'b6;
				} else {
					v41 = splat64(v7 as u64);
					break 'b6;
				}
			}
			v42 = any(&v27);
			if v42 {
				v44 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7424)) as *const u32).add(16 * r))));
				v45 = i50a99939fcac8b8e(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v27, v16, v44, splat(a2 as u32));
				v46 = bsl_w(v27, v45, v41);
				v30 = v46;
				break 'b3;
			} else {
				v30 = v41;
				break 'b3;
			}
		}
	}
	return v30;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d65d4911e41dfa(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v24: R<1>;
	let mut v81: u32;
	let mut v83: u32;
	let mut v84: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v91: u32;
	let mut v95: u32;
	let mut v99: u64;
	let mut v102: u64;
	let mut v108: u64;
	let mut v109: u64;
	let mut v110: u64;
	let mut v113: R<1>;
	let mut v118: u32;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: u32;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v141: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v170: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v175: u64;
	let mut v176: u64;
	let mut v177: u32;
	let mut v178: u64;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u64;
	let mut v184: u64;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: bool;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: bool;
	let mut v194: R<1>;
	let mut v210: u32;
	let mut v211: u32;
	let mut v212: bool;
	let mut v195: u32;
	let mut v196: u64;
	let mut v198: u32;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v235: u64;
	let mut v236: bool;
	let mut v238: R<1>;
	let mut v241: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v228: R<1>;
	let mut v248: u32;
	let mut v249: u64;
	let mut v251: u32;
	let mut v252: bool;
	let mut v256: u32;
	let mut v257: bool;
	let mut v260: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v267: R<1>;
	let mut v275: bool;
	let mut v268: R<1>;
	let mut v269: bool;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v289: R<1>;
	let mut v291: u32;
	let mut v294: R<1>;
	let mut v297: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v781: u32;
	let mut v782: R<2>;
	let mut v784: R<2>;
	let mut v307: R<1>;
	let mut v308: R<1>;
	let mut v312: R<1>;
	let mut v313: R<2>;
	let mut v315: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v320: R<1>;
	let mut v322: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v788: R<1>;
	let mut v789: R<1>;
	let mut v790: R<1>;
	let mut v327: R<1>;
	let mut v328: bool;
	let mut v339: bool;
	let mut v791: bool;
	let mut v954: R<1>;
	let mut v955: R<1>;
	let mut v956: R<1>;
	let mut v331: R<1>;
	let mut v347: u32;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v351: bool;
	let mut v341: R<1>;
	let mut v802: R<1>;
	let mut v803: R<1>;
	let mut v804: bool;
	let mut v793: R<1>;
	let mut v957: bool;
	let mut v354: R<1>;
	let mut v357: R<1>;
	let mut v360: R<1>;
	let mut v361: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v807: R<1>;
	let mut v808: R<1>;
	let mut v809: R<1>;
	let mut v810: R<1>;
	let mut v811: bool;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v797: R<1>;
	let mut v798: R<1>;
	let mut v799: bool;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: bool;
	let mut v959: R<1>;
	let mut v373: u32;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v381: R<1>;
	let mut v384: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v814: R<1>;
	let mut v818: R<1>;
	let mut v821: R<1>;
	let mut v824: R<1>;
	let mut v827: R<1>;
	let mut v850: u32;
	let mut v851: u64;
	let mut v852: u32;
	let mut v853: R<1>;
	let mut v855: R<1>;
	let mut v856: R<1>;
	let mut v857: R<1>;
	let mut v862: R<1>;
	let mut v863: R<1>;
	let mut v864: R<1>;
	let mut v865: R<2>;
	let mut v860: R<2>;
	let mut v967: u32;
	let mut v968: u32;
	let mut v969: bool;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v412: bool;
	let mut v828: R<1>;
	let mut v829: R<1>;
	let mut v830: bool;
	let mut v866: bool;
	let mut v977: R<1>;
	let mut v973: R<1>;
	let mut v975: R<1>;
	let mut v391: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v397: R<1>;
	let mut v400: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v429: bool;
	let mut v832: u32;
	let mut v833: u32;
	let mut v835: R<1>;
	let mut v838: R<1>;
	let mut v869: R<1>;
	let mut v870: R<1>;
	let mut v871: bool;
	let mut v944: u32;
	let mut v978: R<1>;
	let mut v979: R<1>;
	let mut v980: R<1>;
	let mut v981: R<1>;
	let mut v982: bool;
	let mut v1010: u32;
	let mut v1011: R<2>;
	let mut v1013: R<2>;
	let mut v401: R<1>;
	let mut v402: bool;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v414: R<1>;
	let mut v416: R<1>;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v420: u32;
	let mut v422: u32;
	let mut v423: u32;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v839: R<1>;
	let mut v840: bool;
	let mut v874: R<1>;
	let mut v875: R<1>;
	let mut v876: R<1>;
	let mut v877: R<1>;
	let mut v878: bool;
	let mut v985: u32;
	let mut v989: R<1>;
	let mut v991: R<2>;
	let mut v995: R<1>;
	let mut v998: R<1>;
	let mut v1017: R<1>;
	let mut v1018: R<1>;
	let mut v1019: R<1>;
	let mut v405: R<1>;
	let mut v441: bool;
	let mut v843: R<1>;
	let mut v881: R<1>;
	let mut v885: R<1>;
	let mut v888: R<1>;
	let mut v891: R<1>;
	let mut v894: R<1>;
	let mut v999: R<1>;
	let mut v1000: bool;
	let mut v1020: bool;
	let mut v1138: u64;
	let mut v1139: u64;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v1003: R<1>;
	let mut v1031: R<1>;
	let mut v1032: R<1>;
	let mut v1033: bool;
	let mut v1022: R<1>;
	let mut v453: u32;
	let mut v454: u32;
	let mut v456: u32;
	let mut v461: u32;
	let mut v465: u32;
	let mut v468: R<1>;
	let mut v469: R<1>;
	let mut v470: R<1>;
	let mut v471: R<1>;
	let mut v445: bool;
	let mut v899: u32;
	let mut v900: u32;
	let mut v902: R<1>;
	let mut v905: R<1>;
	let mut v1036: u32;
	let mut v1037: u32;
	let mut v1038: bool;
	let mut v1024: R<1>;
	let mut v1025: R<1>;
	let mut v1026: R<1>;
	let mut v1027: R<1>;
	let mut v1028: bool;
	let mut v472: bool;
	let mut v554: R<1>;
	let mut v555: R<1>;
	let mut v556: bool;
	let mut v906: R<1>;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: R<1>;
	let mut v910: bool;
	let mut v1041: R<1>;
	let mut v1043: R<1>;
	let mut v1046: R<1>;
	let mut v1062: u32;
	let mut v1063: u64;
	let mut v1064: u32;
	let mut v1065: R<1>;
	let mut v1067: R<1>;
	let mut v1068: R<1>;
	let mut v1069: R<1>;
	let mut v1074: R<1>;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<2>;
	let mut v1072: R<2>;
	let mut v480: R<1>;
	let mut v481: R<1>;
	let mut v482: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v560: R<1>;
	let mut v561: u64;
	let mut v564: R<1>;
	let mut v567: R<1>;
	let mut v915: R<1>;
	let mut v920: R<1>;
	let mut v921: R<1>;
	let mut v922: bool;
	let mut v925: R<1>;
	let mut v926: R<2>;
	let mut v1047: R<1>;
	let mut v1048: R<1>;
	let mut v1050: R<1>;
	let mut v1051: R<1>;
	let mut v1052: bool;
	let mut v1078: bool;
	let mut v485: u32;
	let mut v486: u32;
	let mut v487: u32;
	let mut v476: R<1>;
	let mut v477: bool;
	let mut v568: R<1>;
	let mut v569: bool;
	let mut v930: u32;
	let mut v931: u32;
	let mut v933: R<1>;
	let mut v934: u32;
	let mut v937: R<2>;
	let mut v927: R<1>;
	let mut v928: bool;
	let mut v1055: R<1>;
	let mut v1081: R<1>;
	let mut v1082: R<1>;
	let mut v1083: bool;
	let mut v1130: u32;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v492: bool;
	let mut v550: R<1>;
	let mut v572: u64;
	let mut v573: bool;
	let mut v941: R<1>;
	let mut v1086: u32;
	let mut v1087: u32;
	let mut v1088: bool;
	let mut v499: R<1>;
	let mut v500: bool;
	let mut v577: R<1>;
	let mut v1095: R<1>;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v546: R<1>;
	let mut v508: u32;
	let mut v509: u64;
	let mut v511: u32;
	let mut v580: u32;
	let mut v581: u64;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v1096: R<1>;
	let mut v1097: R<1>;
	let mut v1098: R<1>;
	let mut v1099: R<1>;
	let mut v1100: bool;
	let mut v516: u32;
	let mut v519: u32;
	let mut v586: bool;
	let mut v1103: u32;
	let mut v1107: R<1>;
	let mut v1109: R<2>;
	let mut v1113: R<1>;
	let mut v1114: R<1>;
	let mut v1116: R<1>;
	let mut v1118: R<2>;
	let mut v1121: R<1>;
	let mut v1122: R<2>;
	let mut v521: R<1>;
	let mut v522: R<1>;
	let mut v595: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v1123: R<1>;
	let mut v1124: bool;
	let mut v523: bool;
	let mut v601: R<1>;
	let mut v605: R<1>;
	let mut v606: bool;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v1127: R<1>;
	let mut v535: R<1>;
	let mut v536: R<1>;
	let mut v537: bool;
	let mut v610: R<1>;
	let mut v617: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v525: R<1>;
	let mut v527: R<1>;
	let mut v531: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: bool;
	let mut v626: u32;
	let mut v627: u32;
	let mut v629: u32;
	let mut v634: u32;
	let mut v638: u32;
	let mut v641: R<1>;
	let mut v642: R<1>;
	let mut v643: R<1>;
	let mut v644: R<1>;
	let mut v645: bool;
	let mut v653: R<1>;
	let mut v654: R<1>;
	let mut v655: bool;
	let mut v647: R<1>;
	let mut v648: R<1>;
	let mut v658: u32;
	let mut v659: u32;
	let mut v660: u32;
	let mut v649: R<1>;
	let mut v650: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v665: bool;
	let mut v772: R<1>;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v768: R<1>;
	let mut v675: u32;
	let mut v676: u32;
	let mut v678: R<1>;
	let mut v683: u32;
	let mut v684: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v694: u32;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v705: R<1>;
	let mut v707: R<2>;
	let mut v710: R<1>;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v755: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v764: R<1>;
	v24 = k;
	v81 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v83 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3 as u64)) as *const u32).read_unaligned();
	v85 = (cx.fp as u64).wrapping_add(7936);
	v86 = (cx.fp as u64).wrapping_add(13568);
	i34f7e666dc05b777(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v88 = (cx.fp as u64).wrapping_add(48640);
	core::ptr::copy((v88 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	core::ptr::copy((v86 as u64) as *const u8, (v85 as u64) as *mut u8, 176);
	v91 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, a27);
	if ((v91 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v95 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v24, a5, a3, v91);
			v99 = a1.wrapping_add((((v91.wrapping_mul(v81) as u64)).wrapping_mul(4u64)));
			v102 = a2.wrapping_add(((v91.wrapping_mul(v83) as u64)));
			v108 = ((v91.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v109 = a4.wrapping_add(v108);
			v110 = a5.wrapping_add(v108);
			v113 = add_r(splat(a27.wrapping_sub(v95).wrapping_mul(16u32) as u32), a28);
			v118 = (((v109.wrapping_add((((0u32.wrapping_add(v84) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v119 = cge_r(v113, splat(v118 as u32));
			v120 = v119;
			v121 = bic_r(v24, v120);
			v122 = any(&v121);
			if v122 {
				'b8: {
					v125 = (((v110.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v126 = (v125 != 0u32);
					if v126 {
						v141 = splat(if v126 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v137 = (((v110.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v139 = bsl_r(v121, splat(if ((v137 != 0u32)) { u32::MAX } else { 0 }), splat(if v126 { u32::MAX } else { 0 }));
						v141 = v139;
						break 'b8;
					}
				}
				v142 = bsl_r(v121, v141, v119);
				v129 = v142;
				break 'b7;
			} else {
				v129 = v119;
				break 'b7;
			}
		}
		v130 = v129;
		v131 = and_r(v24, v130);
		v132 = bic_r(v24, v131);
		v133 = any(&v132);
		if v133 {
			v145 = cne_r(v113, splat(0u32 as u32));
			v146 = and_r(v132, v145);
			v147 = orr_r(v131, v146);
			v148 = bic_r(v132, v147);
			v149 = any(&v148);
			if v149 {
				v153 = (((v99.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v154 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v153);
				v156 = (((v99.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v157 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v156);
				v159 = (((v99.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v160 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v159);
				v162 = (((v99.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
				v163 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v162);
				v165 = (((v99.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v166 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v165);
				v168 = (((v99.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v169 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v168);
				v170 = (((v102 as u64)) as *const u32).read_unaligned();
				v172 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = (((v166.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
				v175 = (cx.fp as u64).wrapping_add(22528);
				v176 = v99.wrapping_add(56u64);
				v177 = (((v176 as u64)) as *const u32).read_unaligned();
				v178 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v177);
				v179 = v99.wrapping_add(60u64);
				v180 = (((v179 as u64)) as *const u32).read_unaligned();
				v181 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v180);
				v182 = (cx.fp as u64).wrapping_add(24064);
				i9455de3e6e5dc828(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v99, v178, v181, 5u32, v172, 2u32);
				v184 = (cx.fp as u64).wrapping_add(34816);
				core::ptr::copy((v184 as u64) as *const u8, (v182 as u64) as *mut u8, 48);
				core::ptr::copy((v182 as u64) as *const u8, (v175 as u64) as *mut u8, 48);
				(v189, v190, v191) = (v148, splat(0u32 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v192 = any(&v189);
						if v192 {
							v205 = clt_r(v190, splat(v174 as u32));
							v206 = and_r(v189, v205);
							v207 = any(&v206);
							if v207 {
								'b23: {
									v210 = (words1(v190)[first(&v206) & 15] as u32);
									v211 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v206, v154, v163, v166, v210, v170, v172);
									v212 = (v211 != 4294967295u32);
									if v212 {
										v215 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v206, v154, v163, v166, v210, v170);
										v216 = bsl_r(v206, v215, splat(if v212 { u32::MAX } else { 0 }));
										v219 = v216;
										break 'b23;
									} else {
										v219 = splat(if v212 { u32::MAX } else { 0 });
										break 'b23;
									}
								}
								v220 = v219;
								v221 = and_r(v206, v220);
								v223 = bsl_r(v221, add_r(v191, splat(1u32 as u32)), v191);
								v224 = bic_r(v206, v147);
								v225 = any(&v224);
								if v225 {
									v228 = bsl_r(v224, add_r(v190, splat(1u32 as u32)), v190);
									(v189, v190, v191) = (v224, v228, v223);
									continue 'l13;
								} else {
									v194 = v223;
									break 'b18;
								}
							} else {
								v194 = v191;
								break 'b18;
							}
						} else {
							v194 = v191;
							break 'b18;
						}
					}
					'b24: {
						v195 = (((v176 as u64)) as *const u32).read_unaligned();
						v196 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v148, v85, v195);
						v198 = (((v196.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v199 = cgt_r(v194, splat(0u32 as u32));
						v200 = v199;
						v201 = and_r(v148, v200);
						v202 = any(&v201);
						if v202 {
							v235 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v198 as u32), v194))), R([vdupq_n_u32(0); 1])))[first(&v201) & 15] as u64);
							v236 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v201, v110, 14u32, v235);
							v238 = bsl_r(v201, splat(if ((!v236)) { u32::MAX } else { 0 }), v199);
							v241 = v238;
							break 'b24;
						} else {
							v241 = v199;
							break 'b24;
						}
					}
					v242 = v241;
					v243 = and_r(v148, v242);
					v244 = orr_r(v147, v243);
					v245 = bic_r(v148, v244);
					v246 = any(&v245);
					if v246 {
						'b31: {
							v248 = (((v176 as u64)) as *const u32).read_unaligned();
							v249 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v245, v85, v248);
							v251 = (((v249.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v252 = (v251 != 0u32);
							if v252 {
								v256 = (((v249.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
								v257 = (v256 == 0u32);
								v260 = v257;
								break 'b31;
							} else {
								v260 = v252;
								break 'b31;
							}
						}
						'b35: {
							v261 = splat(if v260 { u32::MAX } else { 0 });
							v262 = and_r(v245, v261);
							v263 = any(&v262);
							if v263 {
								(v271, v272, v273, v274) = (v262, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
								'l34: loop {
									'b42: {
										v275 = any(&v271);
										if v275 {
											v283 = clt_r(v272, splat(8u32 as u32));
											v284 = and_r(v271, v283);
											v285 = any(&v284);
											if v285 {
												'b51: {
													v289 = add_r(splat(v172.wrapping_mul(8u32) as u32), v272);
													v291 = (((v163.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
													v294 = add_r(add_r(splat(v291 as u32), mul_r(splat(128u32 as u32), v289)), splat(8u32 as u32));
													v297 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v284, v294), 1);
													v300 = ceq_r(cne_r(v297, splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
													v301 = and_r(v284, v300);
													v302 = bic_r(v284, v301);
													v303 = bic_r(v302, v244);
													v304 = any(&v303);
													if v304 {
														v307 = bsl_r(v303, splat(if true { u32::MAX } else { 0 }), v273);
														v308 = add_r(splat(5u32 as u32), v272);
														v312 = ld_u32((0u64.wrapping_add((v99 as u64))) as *const u8, ix_on(v303, v308), 4);
														v313 = ia25dfec88abe61aa(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v303, v85, v312);
														v315 = lda_u32(add64(v313, splat64(328u64 as u64)), v303);
														v317 = ceq_r(v315, splat(810440018u32 as u32));
														v318 = and_r(v303, v317);
														v320 = lda_u32(add64(v313, splat64(332u64 as u64)), v318);
														v322 = bsl_r(v318, add_r(v274, v320), v274);
														(v325, v326) = (v307, v322);
														break 'b51;
													} else {
														(v325, v326) = (v273, v274);
														break 'b51;
													}
												}
												v327 = bic_r(v284, v244);
												v328 = any(&v327);
												if v328 {
													v331 = bsl_r(v327, add_r(v272, splat(1u32 as u32)), v272);
													(v271, v272, v273, v274) = (v327, v331, v325, v326);
													continue 'l34;
												} else {
													(v277, v278) = (v326, v325);
													break 'b42;
												}
											} else {
												(v277, v278) = (v274, v273);
												break 'b42;
											}
										} else {
											(v277, v278) = (v274, v273);
											break 'b42;
										}
									}
									v279 = bic_r(v262, v244);
									v280 = any(&v279);
									if v280 {
										(v336, v337, v338) = (v279, splat(0u32 as u32), v277);
										'l52: loop {
											'b65: {
												v339 = any(&v336);
												if v339 {
													v347 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v349 = clt_r(v337, splat(v347 as u32));
													v350 = and_r(v336, v349);
													v351 = any(&v350);
													if v351 {
														'b82: {
															v354 = mul_r(splat(8u32 as u32), v337);
															v357 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v354, splat(4u32 as u32))));
															v360 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v350, v357), 1);
															v361 = cne_r(v360, splat(4294967295u32 as u32));
															v362 = v361;
															v363 = and_r(v350, v362);
															v366 = and_r(v361, ceq_r(R(core::array::from_fn(|r| vshlq_u32(v360.0[r], vdupq_n_s32(-3)))), splat(v172 as u32)));
															v367 = v366;
															v368 = and_r(v350, v367);
															v369 = any(&v368);
															if v369 {
																v373 = (((v163.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v376 = add_r(add_r(splat(v373 as u32), mul_r(splat(128u32 as u32), v360)), splat(8u32 as u32));
																v379 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v368, v376), 1);
																v381 = bsl_r(v368, cne_r(v379, splat(0u32 as u32)), v366);
																v384 = v381;
																break 'b82;
															} else {
																v384 = v366;
																break 'b82;
															}
														}
														'b104: {
															v385 = v384;
															v386 = and_r(v350, v385);
															v387 = any(&v386);
															if v387 {
																v391 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v354, splat(2u32 as u32))));
																v394 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v386, v391), 1);
																v395 = ie455c75107f9554f(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v386, v85, v394);
																v397 = bsl_r(v386, add_r(v338, v395), v338);
																v400 = v397;
																break 'b104;
															} else {
																v400 = v338;
																break 'b104;
															}
														}
														v401 = bic_r(v350, v244);
														v402 = any(&v401);
														if v402 {
															v405 = bsl_r(v401, add_r(v337, splat(1u32 as u32)), v337);
															(v336, v337, v338) = (v401, v405, v400);
															continue 'l52;
														} else {
															v341 = v400;
															break 'b65;
														}
													} else {
														v341 = v338;
														break 'b65;
													}
												} else {
													v341 = v338;
													break 'b65;
												}
											}
											v342 = v278;
											v343 = and_r(v279, v342);
											v344 = any(&v343);
											if v344 {
												(v410, v411) = (v343, splat(16u32 as u32));
												'l83: loop {
													'b107: {
														v412 = any(&v410);
														if v412 {
															v427 = clt_r(v411, mul_r(splat(2u32 as u32), v341));
															v428 = and_r(v410, v427);
															v429 = any(&v428);
															if v429 {
																v433 = bsl_r(v428, mul_r(v411, splat(2u32 as u32)), v411);
																v434 = bic_r(v428, v244);
																(v410, v411) = (v434, v433);
																continue 'l83;
															} else {
																break 'b107;
															}
														} else {
															break 'b107;
														}
													}
													v414 = bic_r(v343, v244);
													v416 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v411));
													v417 = add_r(v416, splat(4u32 as u32));
													v418 = add_r(v417, splat(160u32 as u32));
													v420 = (((base_on(&v414, (v154.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v422 = (((base_on(&v414, (v154.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v423 = v420.wrapping_add(v422);
													(v437, v438, v439, v440) = (v414, splat(0u32 as u32), splat(0u32 as u32), v418);
													'l119: loop {
														'b139: {
															v441 = any(&v437);
															if v441 {
																v448 = clt_r(v438, splat(v423 as u32));
																v449 = and_r(v437, v448);
																v450 = any(&v449);
																if v450 {
																	v453 = (words1(v438)[first(&v449) & 15] as u32);
																	v454 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v449, v154, v453);
																	v456 = (((v154.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v461 = (((v154.wrapping_add(((v456.wrapping_add(4u32.wrapping_mul(v454)) as u64))) as u64)) as *const u32).read_unaligned();
																	v465 = (((v154.wrapping_add(((v461.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v468, v469, v470, v471) = (v449, splat(1u32 as u32), v439, v440);
																	'l145: loop {
																		'b164: {
																			v472 = any(&v468);
																			if v472 {
																				v480 = clt_r(v469, splat(v465 as u32));
																				v481 = and_r(v468, v480);
																				v482 = any(&v481);
																				if v482 {
																					'b187: {
																						v485 = (words1(v438)[first(&v481) & 15] as u32);
																						v486 = (words1(v469)[first(&v481) & 15] as u32);
																						v487 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v481, v154, v163, v172, v485, v486);
																						if ((v487 == 0u32)) {
																							(v497, v498) = (v470, v471);
																							break 'b187;
																						} else {
																							v492 = i2a2460c34f1a4bb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v481, v154, v163, v172, v485, v486, v487);
																							if ((!v492)) {
																								(v497, v498) = (v470, v471);
																								break 'b187;
																							} else {
																								if v482 {
																									'b208: {
																										v508 = (((v99.wrapping_add((((5u32.wrapping_add(((v487.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v509 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v481, v85, v508);
																										v511 = (((v509.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v511 == 810440018u32)) {
																											v516 = (((v509.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v519 = v516;
																											break 'b208;
																										} else {
																											v519 = 0u32;
																											break 'b208;
																										}
																									}
																									(v521, v522) = (v481, splat(16u32 as u32));
																									'l212: loop {
																										'b225: {
																											v523 = any(&v521);
																											if v523 {
																												v535 = clt_r(v522, splat(2u32.wrapping_mul(v519) as u32));
																												v536 = and_r(v521, v535);
																												v537 = any(&v536);
																												if v537 {
																													v541 = bsl_r(v536, mul_r(v522, splat(2u32 as u32)), v522);
																													v542 = bic_r(v536, v244);
																													(v521, v522) = (v542, v541);
																													continue 'l212;
																												} else {
																													break 'b225;
																												}
																											} else {
																												break 'b225;
																											}
																										}
																										v525 = bic_r(v481, v244);
																										v527 = bsl_r(v525, add_r(v470, splat(1u32 as u32)), v470);
																										v531 = bsl_r(v525, add_r(v471, mul_r(splat(4u32 as u32), add_r(v522, splat(v519 as u32)))), v471);
																										(v497, v498) = (v527, v531);
																										break 'b187;
																									}
																								} else {
																									(v497, v498) = (v470, v471);
																									break 'b187;
																								}
																							}
																						}
																					}
																					v499 = bic_r(v481, v244);
																					v500 = any(&v499);
																					if v500 {
																						v546 = bsl_r(v499, add_r(v469, splat(1u32 as u32)), v469);
																						(v468, v469, v470, v471) = (v499, v546, v497, v498);
																						continue 'l145;
																					} else {
																						(v474, v475) = (v497, v498);
																						break 'b164;
																					}
																				} else {
																					(v474, v475) = (v470, v471);
																					break 'b164;
																				}
																			} else {
																				(v474, v475) = (v470, v471);
																				break 'b164;
																			}
																		}
																		v476 = bic_r(v449, v244);
																		v477 = any(&v476);
																		if v477 {
																			v550 = bsl_r(v476, add_r(v438, splat(1u32 as u32)), v438);
																			(v437, v438, v439, v440) = (v476, v550, v474, v475);
																			continue 'l119;
																		} else {
																			(v443, v444) = (v474, v475);
																			break 'b139;
																		}
																	}
																} else {
																	(v443, v444) = (v439, v440);
																	break 'b139;
																}
															} else {
																(v443, v444) = (v439, v440);
																break 'b139;
															}
														}
														v445 = any(&v414);
														if v445 {
															'b165: {
																v554 = cgt_r(v443, splat(8u32 as u32));
																v555 = and_r(v414, v554);
																v556 = any(&v555);
																if v556 {
																	{ let a = [(v249.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); let b = bits(&v555); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
																	v561 = v110.wrapping_add(360u64);
																	(((v561 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v564 = orr_r(v244, v555);
																	v567 = v564;
																	break 'b165;
																} else {
																	v567 = v244;
																	break 'b165;
																}
															}
															v568 = bic_r(v414, v567);
															v569 = any(&v568);
															if v569 {
																v572 = (l64(cat_w(v444, R([vdupq_n_u32(0); 1])))[first(&v568) & 15] as u64);
																v573 = i6bf9d7499bcf8061(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v568, v110, 15u32, v572);
																if ((!v573)) {
																	v577 = orr_r(v567, v568);
																	v267 = v577;
																	break 'b35;
																} else {
																	if v569 {
																		v580 = (((v179 as u64)) as *const u32).read_unaligned();
																		v581 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v568, v85, v580);
																		(v584, v585) = (v568, splat(0u32 as u32));
																		'l205: loop {
																			'b215: {
																				v586 = any(&v584);
																				if v586 {
																					v595 = clt_r(v585, v411);
																					v596 = and_r(v584, v595);
																					v597 = any(&v596);
																					if v597 {
																						v601 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v585));
																						{ let i = words1(v601); stj_u32(v596, splat(0u32 as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																						v605 = bic_r(v596, v567);
																						v606 = any(&v605);
																						if v606 {
																							v610 = bsl_r(v605, add_r(v585, splat(1u32 as u32)), v585);
																							(v584, v585) = (v605, v610);
																							continue 'l205;
																						} else {
																							break 'b215;
																						}
																					} else {
																						break 'b215;
																					}
																				} else {
																					break 'b215;
																				}
																			}
																			(((v581.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v411)[last(&v568)] as u32));
																			{ let i = words1(v416); stj_u32(v568, v443, |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																			(v613, v614, v615, v616) = (v568, splat(0u32 as u32), splat(0u32 as u32), v418);
																			'l222: loop {
																				'b230: {
																					v617 = any(&v613);
																					if v617 {
																						v621 = clt_r(v614, splat(v423 as u32));
																						v622 = and_r(v613, v621);
																						v623 = any(&v622);
																						if v623 {
																							v626 = (words1(v614)[first(&v622) & 15] as u32);
																							v627 = i8eceebd61bdc33d2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v622, v154, v626);
																							v629 = (((v154.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v634 = (((v154.wrapping_add(((v629.wrapping_add(4u32.wrapping_mul(v627)) as u64))) as u64)) as *const u32).read_unaligned();
																							v638 = (((v154.wrapping_add(((v634.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v641, v642, v643, v644) = (v622, splat(1u32 as u32), v615, v616);
																							'l231: loop {
																								'b238: {
																									v645 = any(&v641);
																									if v645 {
																										v653 = clt_r(v642, splat(v638 as u32));
																										v654 = and_r(v641, v653);
																										v655 = any(&v654);
																										if v655 {
																											'b243: {
																												v658 = (words1(v614)[first(&v654) & 15] as u32);
																												v659 = (words1(v642)[first(&v654) & 15] as u32);
																												v660 = if76b9a5a5321bbc6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v654, v154, v163, v172, v658, v659);
																												if ((v660 == 0u32)) {
																													(v670, v671) = (v643, v644);
																													break 'b243;
																												} else {
																													v665 = i2a2460c34f1a4bb9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v654, v154, v163, v172, v658, v659, v660);
																													if ((!v665)) {
																														(v670, v671) = (v643, v644);
																														break 'b243;
																													} else {
																														if v655 {
																															'b252: {
																																v675 = v660.wrapping_sub(1u32);
																																v676 = (v675 & 255u32);
																																v678 = add_r(v417, mul_r(splat(20u32 as u32), v643));
																																v683 = (((v99.wrapping_add((((5u32.wrapping_add(v676) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v684 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v654, v85, v683);
																																v686 = (((v684.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v686 == 810440018u32)) {
																																	v691 = (((v684.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v694 = v691;
																																	break 'b252;
																																} else {
																																	v694 = 0u32;
																																	break 'b252;
																																}
																															}
																															(v696, v697) = (v654, splat(16u32 as u32));
																															'l253: loop {
																																'b258: {
																																	v698 = any(&v696);
																																	if v698 {
																																		v727 = clt_r(v697, splat(2u32.wrapping_mul(v694) as u32));
																																		v728 = and_r(v696, v727);
																																		v729 = any(&v728);
																																		if v729 {
																																			v733 = bsl_r(v728, mul_r(v697, splat(2u32 as u32)), v697);
																																			v734 = bic_r(v728, v567);
																																			(v696, v697) = (v734, v733);
																																			continue 'l253;
																																		} else {
																																			break 'b258;
																																		}
																																	} else {
																																		break 'b258;
																																	}
																																}
																																v700 = bic_r(v654, v567);
																																v701 = add_r(v678, splat(0u32 as u32));
																																{ let i = words1(v701); stj_u32(v700, splat(v676 as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v705 = add_r(v678, splat(4u32 as u32));
																																v707 = add64(splat64(v581 as u64), cat_w(v705, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v705); stj_u32(v700, splat(v675.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v710 = add_r(v678, splat(8u32 as u32));
																																{ let i = words1(v710); stj_u32(v700, v697, |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v678, splat(12u32 as u32));
																																{ let i = words1(v714); stj_u32(v700, v644, |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v678, splat(16u32 as u32));
																																v720 = add64(splat64(v581 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v718); stj_u32(v700, add_r(v644, mul_r(splat(4u32 as u32), v697)), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v737, v738) = (v700, splat(0u32 as u32));
																																'l259: loop {
																																	'b264: {
																																		v739 = any(&v737);
																																		if v739 {
																																			v749 = clt_r(v738, v697);
																																			v750 = and_r(v737, v749);
																																			v751 = any(&v750);
																																			if v751 {
																																				v755 = add_r(v644, mul_r(splat(4u32 as u32), v738));
																																				{ let i = words1(v755); stj_u32(v750, splat(0u32 as u32), |j| ((0u64.wrapping_add((v581 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v759 = bic_r(v750, v567);
																																				v760 = any(&v759);
																																				if v760 {
																																					v764 = bsl_r(v759, add_r(v738, splat(1u32 as u32)), v738);
																																					(v737, v738) = (v759, v764);
																																					continue 'l259;
																																				} else {
																																					break 'b264;
																																				}
																																			} else {
																																				break 'b264;
																																			}
																																		} else {
																																			break 'b264;
																																		}
																																	}
																																	v744 = bsl_r(v700, add_r(v644, mul_r(splat(4u32 as u32), add_r(v697, splat(v694 as u32)))), v644);
																																	v746 = bsl_r(v700, add_r(v643, splat(1u32 as u32)), v643);
																																	(v670, v671) = (v746, v744);
																																	break 'b243;
																																}
																															}
																														} else {
																															(v670, v671) = (v643, v644);
																															break 'b243;
																														}
																													}
																												}
																											}
																											v672 = bic_r(v654, v567);
																											v673 = any(&v672);
																											if v673 {
																												v768 = bsl_r(v672, add_r(v642, splat(1u32 as u32)), v642);
																												(v641, v642, v643, v644) = (v672, v768, v670, v671);
																												continue 'l231;
																											} else {
																												(v647, v648) = (v670, v671);
																												break 'b238;
																											}
																										} else {
																											(v647, v648) = (v643, v644);
																											break 'b238;
																										}
																									} else {
																										(v647, v648) = (v643, v644);
																										break 'b238;
																									}
																								}
																								v649 = bic_r(v622, v567);
																								v650 = any(&v649);
																								if v650 {
																									v772 = bsl_r(v649, add_r(v614, splat(1u32 as u32)), v614);
																									(v613, v614, v615, v616) = (v649, v772, v647, v648);
																									continue 'l222;
																								} else {
																									break 'b230;
																								}
																							}
																						} else {
																							break 'b230;
																						}
																					} else {
																						break 'b230;
																					}
																				}
																				if v569 {
																					(((v249.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v411)[last(&v568)] as u32));
																					v267 = v567;
																					break 'b35;
																				} else {
																					v267 = v567;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v267 = v567;
																		break 'b35;
																	}
																}
															} else {
																v267 = v567;
																break 'b35;
															}
														} else {
															v267 = v244;
															break 'b35;
														}
													}
												}
											} else {
												v267 = v244;
												break 'b35;
											}
										}
									} else {
										v267 = v244;
										break 'b35;
									}
								}
							} else {
								v267 = v244;
								break 'b35;
							}
						}
						v268 = bic_r(v245, v267);
						v269 = any(&v268);
						if v269 {
							'b50: {
								if v269 {
									(v781, v782) = (0u32, splat64(0u64 as u64));
									'l49: loop {
										(v788, v789, v790) = (v268, splat(0u32 as u32), splat(0u32 as u32));
										'l53: loop {
											'b68: {
												v791 = any(&v788);
												if v791 {
													v802 = clt_r(v789, splat(v174 as u32));
													v803 = and_r(v788, v802);
													v804 = any(&v803);
													if v804 {
														'b84: {
															v807 = ifbb3d27ba6084794(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v803, v85, v154, v157, v160, v163, v175, v166, v169, v789, v170, v172);
															v808 = cne_r(v807, splat(4294967295u32 as u32));
															v809 = v808;
															v810 = and_r(v803, v809);
															v811 = any(&v810);
															if v811 {
																v814 = ia6c0a9f0cfe37ce6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v810, v154, v163, v166, v789, v170);
																v818 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v814), splat(4u32 as u32))));
																v821 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v810, v818), 1);
																v824 = bsl_r(v810, ceq_r(and_r(v821, splat(7)), splat(v781 as u32)), v808);
																v827 = v824;
																break 'b84;
															} else {
																v827 = v808;
																break 'b84;
															}
														}
														'b108: {
															v828 = v827;
															v829 = and_r(v803, v828);
															v830 = any(&v829);
															if v830 {
																v832 = (words1(v807)[first(&v829) & 15] as u32);
																v833 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v829, v169, v832);
																v835 = bsl_r(v829, add_r(v790, splat(v833 as u32)), v790);
																v838 = v835;
																break 'b108;
															} else {
																v838 = v790;
																break 'b108;
															}
														}
														v839 = bic_r(v803, v267);
														v840 = any(&v839);
														if v840 {
															v843 = bsl_r(v839, add_r(v789, splat(1u32 as u32)), v789);
															(v788, v789, v790) = (v839, v843, v838);
															continue 'l53;
														} else {
															v793 = v838;
															break 'b68;
														}
													} else {
														v793 = v790;
														break 'b68;
													}
												} else {
													v793 = v790;
													break 'b68;
												}
											}
											'b86: {
												v795 = ceq_r(v793, splat(0u32 as u32));
												v796 = and_r(v268, v795);
												v797 = bic_r(v268, v796);
												v798 = bic_r(v797, v267);
												v799 = any(&v798);
												if v799 {
													v850 = (((v99.wrapping_add((((5u32.wrapping_add(v781) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v851 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v798, v85, v850);
													v852 = (words1(v793)[first(&v798) & 15] as u32);
													v853 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v798, v851, v852);
													v855 = ceq_r(v853, splat(4294967295u32 as u32));
													v856 = bic_r(v798, v855);
													v857 = bsl_r(v856, v853, splat(268435455u32 as u32));
													(v862, v863, v864, v865) = (v798, splat(0u32 as u32), v857, v782);
													'l85: loop {
														v866 = any(&v862);
														if v866 {
															v869 = clt_r(v863, splat(v174 as u32));
															v870 = and_r(v862, v869);
															v871 = any(&v870);
															if v871 {
																'b132: {
																	v874 = ifbb3d27ba6084794(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v870, v85, v154, v157, v160, v163, v175, v166, v169, v863, v170, v172);
																	v875 = ceq_r(v874, splat(4294967295u32 as u32));
																	v876 = v875;
																	v877 = bic_r(v870, v876);
																	v878 = any(&v877);
																	if v878 {
																		v881 = ia6c0a9f0cfe37ce6(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v877, v154, v163, v166, v863, v170);
																		v885 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v881), splat(4u32 as u32))));
																		v888 = ld_u32((0u64.wrapping_add((v163 as u64))) as *const u8, ix_on(v877, v885), 1);
																		v891 = bsl_r(v877, cne_r(and_r(v888, splat(7)), splat(v781 as u32)), v875);
																		v894 = v891;
																		break 'b132;
																	} else {
																		v894 = v875;
																		break 'b132;
																	}
																}
																'b148: {
																	v895 = v894;
																	v896 = bic_r(v870, v895);
																	v897 = any(&v896);
																	if v897 {
																		v899 = (words1(v874)[first(&v896) & 15] as u32);
																		v900 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v896, v169, v899);
																		v902 = bsl_r(v896, splat(if ((v900 == 0u32)) { u32::MAX } else { 0 }), v894);
																		v905 = v902;
																		break 'b148;
																	} else {
																		v905 = v894;
																		break 'b148;
																	}
																}
																'b168: {
																	v906 = v905;
																	v907 = and_r(v870, v906);
																	v908 = bic_r(v870, v907);
																	v909 = bic_r(v908, v267);
																	v910 = any(&v909);
																	if v910 {
																		v915 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v874), splat(3u32 as u32))));
																		{ let i = words1(v915); stj_u32(v909, v864, |j| ((0u64.wrapping_add((v169 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																		v920 = cne_r(v864, splat(268435455u32 as u32));
																		v921 = and_r(v909, v920);
																		v922 = any(&v921);
																		if v922 {
																			v930 = (words1(v874)[first(&v921) & 15] as u32);
																			v931 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, v169, v930);
																			v933 = bsl_r(v921, add_r(v864, splat(v931 as u32)), v864);
																			v934 = i1f78e07c8ea099b8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v921, v169, v930);
																			v937 = bsl_w(v921, add64(v865, splat64(((v934 as u64)) as u64)), v865);
																			(v925, v926) = (v933, v937);
																			break 'b168;
																		} else {
																			(v925, v926) = (v864, v865);
																			break 'b168;
																		}
																	} else {
																		(v925, v926) = (v864, v865);
																		break 'b168;
																	}
																}
																v927 = bic_r(v870, v267);
																v928 = any(&v927);
																if v928 {
																	v941 = bsl_r(v927, add_r(v863, splat(1u32 as u32)), v863);
																	(v862, v863, v864, v865) = (v927, v941, v925, v926);
																	continue 'l85;
																} else {
																	v860 = v926;
																	break 'b86;
																}
															} else {
																v860 = v865;
																break 'b86;
															}
														} else {
															v860 = v865;
															break 'b86;
														}
													}
												} else {
													v860 = v782;
													break 'b86;
												}
											}
											if v269 {
												v944 = v781.wrapping_add(1u32);
												if v269 {
													if ((v944 < 8u32)) {
														(v781, v782) = (v944, v860);
														continue 'l49;
													} else {
														v784 = v860;
														break 'b50;
													}
												} else {
													v784 = v860;
													break 'b50;
												}
											} else {
												v784 = v860;
												break 'b50;
											}
										}
									}
								} else {
									v784 = splat64(0u64 as u64);
									break 'b50;
								}
							}
							if v269 {
								(v954, v955, v956) = (v268, splat(0u32 as u32), splat(v198 as u32));
								'l62: loop {
									'b81: {
										v957 = any(&v954);
										if v957 {
											v962 = clt_r(v955, splat(v174 as u32));
											v963 = and_r(v954, v962);
											v964 = any(&v963);
											if v964 {
												'b101: {
													v967 = (words1(v955)[first(&v963) & 15] as u32);
													v968 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v154, v163, v166, v967, v170, v172);
													v969 = (v968 == 4294967295u32);
													if v969 {
														v977 = splat(if v969 { u32::MAX } else { 0 });
														break 'b101;
													} else {
														v973 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v963, v154, v163, v166, v967, v170);
														v975 = bsl_r(v963, ceq_r(v973, R([vdupq_n_u32(0); 1])), splat(if v969 { u32::MAX } else { 0 }));
														v977 = v975;
														break 'b101;
													}
												}
												'b126: {
													v978 = v977;
													v979 = and_r(v963, v978);
													v980 = bic_r(v963, v979);
													v981 = bic_r(v980, v267);
													v982 = any(&v981);
													if v982 {
														v985 = (((v166.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
														v989 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v985 as u32), v955), splat(3u32 as u32))));
														v991 = add64(splat64(v166 as u64), cat_w(v989, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v989); stj_u32(v981, orr_r(splat(1610612736u32 as u32), v956), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v995 = bsl_r(v981, add_r(v956, splat(1u32 as u32)), v956);
														v998 = v995;
														break 'b126;
													} else {
														v998 = v956;
														break 'b126;
													}
												}
												v999 = bic_r(v963, v267);
												v1000 = any(&v999);
												if v1000 {
													v1003 = bsl_r(v999, add_r(v955, splat(1u32 as u32)), v955);
													(v954, v955, v956) = (v999, v1003, v998);
													continue 'l62;
												} else {
													v959 = v998;
													break 'b81;
												}
											} else {
												v959 = v956;
												break 'b81;
											}
										} else {
											v959 = v956;
											break 'b81;
										}
									}
									if v269 {
										'b116: {
											(((v249.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v959)[last(&v268)] as u32));
											if v269 {
												(v1010, v1011) = (0u32, v784);
												'l115: loop {
													(v1017, v1018, v1019) = (v268, splat(0u32 as u32), splat(0u32 as u32));
													'l127: loop {
														'b144: {
															v1020 = any(&v1017);
															if v1020 {
																v1031 = clt_r(v1018, splat(v174 as u32));
																v1032 = and_r(v1017, v1031);
																v1033 = any(&v1032);
																if v1033 {
																	'b159: {
																		v1036 = (words1(v1018)[first(&v1032) & 15] as u32);
																		v1037 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1032, v154, v163, v166, v1036, v170, v172);
																		v1038 = (v1037 == v1010);
																		if v1038 {
																			v1041 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1032, v154, v163, v166, v1036, v170);
																			v1043 = bsl_r(v1032, ceq_r(v1041, R([vdupq_n_u32(0); 1])), splat(if v1038 { u32::MAX } else { 0 }));
																			v1046 = v1043;
																			break 'b159;
																		} else {
																			v1046 = splat(if v1038 { u32::MAX } else { 0 });
																			break 'b159;
																		}
																	}
																	v1047 = v1046;
																	v1048 = and_r(v1032, v1047);
																	v1050 = bsl_r(v1048, add_r(v1019, splat(1u32 as u32)), v1019);
																	v1051 = bic_r(v1032, v267);
																	v1052 = any(&v1051);
																	if v1052 {
																		v1055 = bsl_r(v1051, add_r(v1018, splat(1u32 as u32)), v1018);
																		(v1017, v1018, v1019) = (v1051, v1055, v1050);
																		continue 'l127;
																	} else {
																		v1022 = v1050;
																		break 'b144;
																	}
																} else {
																	v1022 = v1019;
																	break 'b144;
																}
															} else {
																v1022 = v1019;
																break 'b144;
															}
														}
														'b161: {
															v1024 = ceq_r(v1022, splat(0u32 as u32));
															v1025 = and_r(v268, v1024);
															v1026 = bic_r(v268, v1025);
															v1027 = bic_r(v1026, v267);
															v1028 = any(&v1027);
															if v1028 {
																v1062 = (((v99.wrapping_add((((5u32.wrapping_add(v1010) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																v1063 = i474306e41b4ef5f3(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1027, v85, v1062);
																v1064 = (words1(v1022)[first(&v1027) & 15] as u32);
																v1065 = iee9044bbf773ab57(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1027, v1063, v1064);
																v1067 = ceq_r(v1065, splat(4294967295u32 as u32));
																v1068 = bic_r(v1027, v1067);
																v1069 = bsl_r(v1068, v1065, splat(268435455u32 as u32));
																(v1074, v1075, v1076, v1077) = (v1027, splat(0u32 as u32), v1069, v1011);
																'l160: loop {
																	v1078 = any(&v1074);
																	if v1078 {
																		v1081 = clt_r(v1075, splat(v174 as u32));
																		v1082 = and_r(v1074, v1081);
																		v1083 = any(&v1082);
																		if v1083 {
																			'b202: {
																				v1086 = (words1(v1075)[first(&v1082) & 15] as u32);
																				v1087 = i68602cecf9639ebb(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, v154, v163, v166, v1086, v170, v172);
																				v1088 = (v1087 != v1010);
																				if v1088 {
																					v1095 = splat(if v1088 { u32::MAX } else { 0 });
																					break 'b202;
																				} else {
																					v1092 = id7af24ddf44d3330(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v1082, v154, v163, v166, v1086, v170);
																					v1093 = bsl_r(v1082, v1092, splat(if v1088 { u32::MAX } else { 0 }));
																					v1095 = v1093;
																					break 'b202;
																				}
																			}
																			'b211: {
																				v1096 = v1095;
																				v1097 = and_r(v1082, v1096);
																				v1098 = bic_r(v1082, v1097);
																				v1099 = bic_r(v1098, v267);
																				v1100 = any(&v1099);
																				if v1100 {
																					v1103 = (((v166.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																					v1107 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v1103 as u32), v1075), splat(3u32 as u32))));
																					v1109 = add64(splat64(v166 as u64), cat_w(v1107, R([vdupq_n_u32(0); 1])));
																					{ let i = words1(v1107); stj_u32(v1099, orr_r(splat(1610612736u32 as u32), v1076), |j| ((0u64.wrapping_add((v166 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																					v1113 = cne_r(v1076, splat(268435455u32 as u32));
																					v1114 = and_r(v1099, v1113);
																					v1116 = bsl_r(v1114, add_r(v1076, splat(1u32 as u32)), v1076);
																					v1118 = bsl_w(v1114, add64(v1077, splat64(1u64 as u64)), v1077);
																					(v1121, v1122) = (v1116, v1118);
																					break 'b211;
																				} else {
																					(v1121, v1122) = (v1076, v1077);
																					break 'b211;
																				}
																			}
																			v1123 = bic_r(v1082, v267);
																			v1124 = any(&v1123);
																			if v1124 {
																				v1127 = bsl_r(v1123, add_r(v1075, splat(1u32 as u32)), v1075);
																				(v1074, v1075, v1076, v1077) = (v1123, v1127, v1121, v1122);
																				continue 'l160;
																			} else {
																				v1072 = v1122;
																				break 'b161;
																			}
																		} else {
																			v1072 = v1077;
																			break 'b161;
																		}
																	} else {
																		v1072 = v1077;
																		break 'b161;
																	}
																}
															} else {
																v1072 = v1011;
																break 'b161;
															}
														}
														if v269 {
															v1130 = v1010.wrapping_add(1u32);
															if v269 {
																if ((v1130 < 8u32)) {
																	(v1010, v1011) = (v1130, v1072);
																	continue 'l115;
																} else {
																	v1013 = v1072;
																	break 'b116;
																}
															} else {
																v1013 = v1072;
																break 'b116;
															}
														} else {
															v1013 = v1072;
															break 'b116;
														}
													}
												}
											} else {
												v1013 = v784;
												break 'b116;
											}
										}
										if v269 {
											v1138 = v249.wrapping_add(344u64);
											v1139 = (((v1138 as u64)) as *const u64).read_unaligned();
											(((v1138 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1139 as u64), v1013))[last(&v268)] as u64));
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
		} else {
			return ;
		}
	}
}

