//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `po_group_walk`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aab6049d0326581(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>, a4: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v12: u64;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v55: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v79: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v93: R<1>;
	let mut v261: R<2>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v132: bool;
	let mut v241: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v134: R<1>;
	let mut v149: R<2>;
	let mut v151: u32;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v159: R<2>;
	let mut v160: R<1>;
	let mut v162: R<1>;
	let mut v165: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: bool;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v205: R<1>;
	let mut v207: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: bool;
	let mut v170: R<2>;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v177: R<1>;
	let mut v215: R<2>;
	let mut v217: R<2>;
	let mut v219: R<2>;
	let mut v221: R<1>;
	let mut v222: R<2>;
	let mut v223: R<1>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v236: R<2>;
	let mut v237: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: bool;
	let mut v185: R<1>;
	'b5: {
		v4 = k;
		v12 = 0u64;
		v16 = (l64(a0)[first(&v4)] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v4, v18);
		v20 = (l64(a1)[first(&v4)] as u64);
		v22 = eq64(a1, splat64(v20 as u64));
		v23 = bic_r(v4, v22);
		v24 = orr_r(v19, v23);
		v25 = any(&v24);
		if v25 {
			v27 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
			v28 = i530b1b1f8ad91252(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v4, a0, a1, a2);
			v29 = v28;
			v30 = and_r(v4, v29);
			v31 = bic_r(v4, v30);
			v32 = any(&v31);
			if v32 {
				v40 = orr_r(a3, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(a2, R([vdupq_n_u32(0); 1]))), splat(63))));
				(v43, v44, v45, v46, v47) = (v31, splat(0u32 as u32), a4, splat64(0u64 as u64), splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v48 = any(&v43);
						if v48 {
							v55 = lda_u32(add64(a1, splat64(52u64 as u64)), v43);
							v57 = clt_r(v44, v55);
							v58 = and_r(v43, v57);
							v59 = any(&v58);
							if v59 {
								'b16: {
									v62 = fla(cx.fp as u64 + 11264, 4);
									{ let i = words1(iota(0)); stj_u32(v58, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11264)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v64 = fla(cx.fp as u64 + 11520, 4);
									{ let i = words1(iota(0)); stj_u32(v58, splat(4294967295u32 as u32), |j| (((cx.fp as u64 + 11520)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v66 = fla(cx.fp as u64 + 11776, 4);
									{ let i = words1(iota(0)); stj_u32(v58, splat(0u32 as u32), |j| (((cx.fp as u64 + 11776)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v68 = ceq_r(v44, a2);
									v73 = orr_r(v68, ne64(and_r(shrv64(a3, and_r(lo::<1, 2>(cat_w(v44, R([vdupq_n_u32(0); 1]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)));
									v74 = v73;
									v75 = bic_r(v58, v74);
									v76 = any(&v75);
									if v76 {
										v79 = i6575b266e96be025(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v75, a0, a1, v44);
										v81 = bsl_r(v75, ceq_r(v79, R([vdupq_n_u32(0); 1])), v73);
										v84 = v81;
										break 'b16;
									} else {
										v84 = v73;
										break 'b16;
									}
								}
								'b22: {
									v85 = v84;
									v86 = bic_r(v58, v85);
									v87 = any(&v86);
									if v87 {
										v89 = i530b1b1f8ad91252(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v86, a0, a1, v44);
										v90 = bsl_r(v86, v89, v84);
										v93 = v90;
										break 'b22;
									} else {
										v93 = v84;
										break 'b22;
									}
								}
								'b25: {
									v94 = v93;
									v95 = bic_r(v58, v94);
									v96 = any(&v95);
									if v96 {
										v98 = i09ee20f8e32a922f(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v95, a0, a1, v44, v62, v64);
										v100 = bsl_r(v95, ceq_r(v98, splat(4294967295u32 as u32)), v93);
										v103 = v100;
										break 'b25;
									} else {
										v103 = v93;
										break 'b25;
									}
								}
								'b30: {
									v104 = v103;
									v105 = and_r(v58, v104);
									v106 = bic_r(v58, v105);
									v107 = bic_r(v106, v30);
									v108 = any(&v107);
									if v108 {
										v110 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v107, a0, a1, v44, v40, v66);
										v111 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11776)) as *const u32).add(8 * r))));
										v113 = ceq_r(v111, splat(0u32 as u32));
										v114 = and_r(v107, v113);
										v115 = orr_r(v105, v114);
										v116 = bic_r(v107, v115);
										v117 = bic_r(v116, v30);
										v118 = any(&v117);
										if v118 {
											(v129, v130, v131) = (v117, splat(0u32 as u32), splat(0u32 as u32));
											'l31: loop {
												'b38: {
													v132 = any(&v129);
													if v132 {
														v144 = clt_r(v130, v27);
														v145 = and_r(v129, v144);
														v146 = any(&v145);
														if v146 {
															'b43: {
																v149 = fla(cx.fp as u64 + 12544, 8);
																{ let i = words1(iota(0)); stj_u64(v145, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64 + 12544)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
																v151 = (words1(v130)[first(&v145)] as u32);
																v152 = i1d78fc713efa0a57(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v145, a0, a1, a2, v151, v149);
																v153 = ceq_r(v152, splat(1u32 as u32));
																v154 = v153;
																v155 = and_r(v145, v154);
																v156 = any(&v155);
																if v156 {
																	v159 = ld64n((cx.fp as u64 + 12544) as u64);
																	v160 = i4f4adf8a3dc864a3(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v155, a0, a1, v159, a3);
																	v162 = bsl_r(v155, ceq_r(v160, R([vdupq_n_u32(0); 1])), v153);
																	v165 = v162;
																	break 'b43;
																} else {
																	v165 = v153;
																	break 'b43;
																}
															}
															'b50: {
																v166 = v165;
																v167 = and_r(v145, v166);
																v168 = any(&v167);
																if v168 {
																	v170 = ld64n((cx.fp as u64 + 12544) as u64);
																	v171 = (words1(v44)[first(&v167)] as u32);
																	v172 = i6e31a9f998e1202a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v167, a0, a1, v171, v170);
																	v174 = bsl_r(v167, ceq_r(v172, R([vdupq_n_u32(0); 1])), v165);
																	v177 = v174;
																	break 'b50;
																} else {
																	v177 = v165;
																	break 'b50;
																}
															}
															v178 = v177;
															v179 = and_r(v145, v178);
															v180 = bsl_r(v179, splat(1u32 as u32), v131);
															v181 = bic_r(v145, v30);
															v182 = any(&v181);
															if v182 {
																v185 = bsl_r(v181, add_r(v130, splat(1u32 as u32)), v130);
																(v129, v130, v131) = (v181, v185, v180);
																continue 'l31;
															} else {
																v134 = v180;
																break 'b38;
															}
														} else {
															v134 = v131;
															break 'b38;
														}
													} else {
														v134 = v131;
														break 'b38;
													}
												}
												v136 = cne_r(v134, splat(0u32 as u32));
												v137 = and_r(v117, v136);
												v138 = orr_r(v115, v137);
												v139 = bic_r(v117, v138);
												v140 = bic_r(v139, v30);
												v141 = any(&v140);
												if v141 {
													v188 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
													v190 = cne_r(v188, splat(4294967295u32 as u32));
													v191 = and_r(v140, v190);
													v192 = bic_r(v140, v190);
													v193 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11520)) as *const u32).add(8 * r))));
													v194 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 11264)) as *const u32).add(8 * r))));
													v195 = bsl_r(v192, v194, v193);
													v197 = ceq_r(v195, splat(4294967295u32 as u32));
													v198 = and_r(v140, v197);
													v199 = orr_r(v138, v198);
													v200 = bic_r(v140, v199);
													v201 = bic_r(v200, v30);
													v202 = any(&v201);
													if v202 {
														v205 = i67c9eea966aa4722(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v201, a0, a1, v44, a3, v66);
														v207 = ceq_r(v205, splat(0u32 as u32));
														v208 = and_r(v201, v207);
														v209 = orr_r(v199, v208);
														v210 = bic_r(v201, v209);
														v211 = bic_r(v210, v30);
														v212 = any(&v211);
														if v212 {
															v215 = fla(cx.fp as u64 + 12800, 4);
															{ let i = words1(iota(0)); stj_u32(v211, splat(0u32 as u32), |j| (((cx.fp as u64 + 12800)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v217 = fla(cx.fp as u64 + 13056, 4);
															{ let i = words1(iota(0)); stj_u32(v211, splat(0u32 as u32), |j| (((cx.fp as u64 + 13056)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
															v219 = fla(cx.fp as u64 + 13312, 8);
															{ let i = words1(iota(0)); stj_u64(v211, splat64(0u64 as u64), |j| (((cx.fp as u64 + 13312)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
															v221 = i2075be578262df09(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, a1, v44);
															v222 = i8e9b3ea99df132b5(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, v221, v205, v215);
															v223 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 12800)) as *const u32).add(8 * r))));
															v224 = iee5ec6016a56228a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, v195, v222, v223, v219);
															v225 = i413350abd7c330be(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, v195, splat64(0u64 as u64), splat(0u32 as u32));
															v226 = ibe18cd6280ab1334(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v211, a0, a1, v44, v195, v205, v225, v217);
															v228 = lt64(v226, v45);
															v229 = and_r(v211, v228);
															v230 = bsl_w(v229, v226, v45);
															v231 = add64(v46, v224);
															v233 = lt64(v231, v46);
															v234 = bic_r(v211, v233);
															v236 = bsl_w(v211, bsl_w(v234, v231, splat64(18446744073709551615u64 as u64)), v46);
															v237 = bsl_r(v211, splat(1u32 as u32), v47);
															(v121, v122, v123) = (v230, v236, v237);
															break 'b30;
														} else {
															(v121, v122, v123) = (v45, v46, v47);
															break 'b30;
														}
													} else {
														(v121, v122, v123) = (v45, v46, v47);
														break 'b30;
													}
												} else {
													(v121, v122, v123) = (v45, v46, v47);
													break 'b30;
												}
											}
										} else {
											(v121, v122, v123) = (v45, v46, v47);
											break 'b30;
										}
									} else {
										(v121, v122, v123) = (v45, v46, v47);
										break 'b30;
									}
								}
								v124 = bic_r(v58, v30);
								v125 = any(&v124);
								if v125 {
									v241 = bsl_r(v124, add_r(v44, splat(1u32 as u32)), v44);
									(v43, v44, v45, v46, v47) = (v124, v241, v121, v122, v123);
									continue 'l6;
								} else {
									(v50, v51, v52) = (v123, v121, v122);
									break 'b11;
								}
							} else {
								(v50, v51, v52) = (v47, v45, v46);
								break 'b11;
							}
						} else {
							(v50, v51, v52) = (v47, v45, v46);
							break 'b11;
						}
					}
					if v32 {
						'b21: {
							v245 = cne_r(v50, splat(0u32 as u32));
							v246 = and_r(v31, v245);
							v247 = bic_r(v31, v245);
							v248 = any(&v246);
							if v248 {
								v251 = if9ce2b55a6d1101a(Cx { fp: cx.fp.wrapping_add(14848), ..cx }, v246, v52, 65536u64);
								v252 = add64(v51, v251);
								v254 = lt64(v252, v51);
								v255 = bic_r(v246, v254);
								v256 = bsl_w(v255, v252, splat64(18446744073709551615u64 as u64));
								v259 = v256;
								break 'b21;
							} else {
								v259 = splat64(v12 as u64);
								break 'b21;
							}
						}
						v261 = bsl_w(v31, bsl_w(v247, splat64(18446744073709551615u64 as u64), v259), splat64(18446744073709551615u64 as u64));
						v36 = v261;
						break 'b5;
					} else {
						v36 = splat64(18446744073709551615u64 as u64);
						break 'b5;
					}
				}
			} else {
				v36 = splat64(18446744073709551615u64 as u64);
				break 'b5;
			}
		} else {
			v34 = i88e9b31af68cf859(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v16, v20, a2, a3, a4);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `claim`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aac3bafc79ba964(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v25: R<1>;
	let mut v26: R<2>;
	let mut v29: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 1]));
			v29 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 1]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 1]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words1(v18); let ys = words1(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `phase_ixopen`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5aad512c04c5b8d7(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64) {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: u64;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v34: u32;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: bool;
	let mut v41: R<1>;
	let mut v42: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v73: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v57: R<1>;
	let mut v58: u64;
	let mut v59: u32;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v91: R<1>;
	let mut v94: u64;
	let mut v96: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: bool;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v111: u64;
	let mut v112: u32;
	let mut v115: u32;
	let mut v118: u32;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v119: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v136: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: u64;
	let mut v162: u32;
	let mut v166: u32;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: u32;
	let mut v175: u16;
	let mut v176: u32;
	let mut v177: u64;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v189: R<1>;
	let mut v145: R<1>;
	let mut v149: R<1>;
	let mut v150: u32;
	let mut v193: R<1>;
	let mut v197: R<1>;
	let mut v200: R<1>;
	let mut v190: R<1>;
	let mut v191: bool;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: bool;
	let mut v254: R<1>;
	let mut v205: u64;
	let mut v206: u32;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v211: u32;
	let mut v215: u32;
	let mut v218: u32;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v231: R<1>;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v238: R<1>;
	let mut v239: u32;
	let mut v242: R<1>;
	let mut v243: u32;
	let mut v245: R<1>;
	let mut v246: u32;
	let mut v248: R<1>;
	let mut v249: u32;
	v2 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v17 = 0u32;
	v26 = (cx.fp as u64 + 256);
	{ let f = [(a1 as u64); 8]; core::ptr::copy(f[first(&v2)] as *const u8, (v26 as u64) as *mut u8, 480); }
	(v29, v30, v31) = (v2, splat(0u32 as u32), v7);
	'l1: loop {
		v32 = any(&v29);
		if v32 {
			v34 = (((v26 as u64)) as *const u32).read_unaligned();
			v36 = clt_r(v30, splat(v34 as u32));
			v37 = and_r(v29, v36);
			v38 = any(&v37);
			if v38 {
				v41 = i8ebf4c75820cf63d(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v37, splat64(a0 as u64), splat64(v26 as u64), v30);
				v42 = v26.wrapping_add(16u64);
				v43 = cat_w(v30, R([vdupq_n_u32(0); 1]));
				v44 = mul64(v43, splat64(4u64 as u64));
				v46 = ld_u32((0u64.wrapping_add((v42 as u64))) as *const u8, ix_on(v37, v30), 4);
				v47 = add_r(v41, splat(0u32 as u32));
				{ let i = words1(v47); stj_u32(v37, v46, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				(v53, v54) = (v37, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v55 = any(&v53);
						if v55 {
							v66 = clt_r(v54, v46);
							v67 = and_r(v53, v66);
							v68 = any(&v67);
							if v68 {
								v73 = add64(add64(splat64(a0 as u64), cat_w(v41, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
								v76 = add64(v73, cat_w(mul_r(splat(2u32 as u32), v54), R([vdupq_n_u32(0); 1])));
								v77 = v26.wrapping_add(56u64);
								v79 = add64(splat64(v77 as u64), mul64(v43, splat64(32u64 as u64)));
								v83 = lda_u32(add64(v79, mul64(cat_w(v54, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v67);
								sta_u16(v76, v67, and_r(v83, splat(0xffff)));
								v86 = bic_r(v67, v31);
								v87 = any(&v86);
								if v87 {
									v91 = bsl_r(v86, add_r(v54, splat(1u32 as u32)), v54);
									(v53, v54) = (v86, v91);
									continue 'l6;
								} else {
									break 'b11;
								}
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					'b18: {
						v57 = bic_r(v37, v31);
						v58 = (cx.fp as u64 + 260);
						v59 = (((base_on(&v57, (v58 as u64)) as u64)) as *const u32).read_unaligned();
						v61 = cge_r(v30, splat(v59 as u32));
						v62 = and_r(v57, v61);
						v63 = any(&v62);
						if v63 {
							'b19: {
								v94 = v26.wrapping_add(36u64);
								v96 = ld_u32((0u64.wrapping_add((v94 as u64))) as *const u8, ix_on(v62, v30), 4);
								v99 = cne_r(and_r(v96, splat(2u32 as u32)), splat(0u32 as u32));
								v100 = and_r(v62, v99);
								v101 = bic_r(v62, v99);
								v102 = any(&v100);
								if v102 {
									v111 = (cx.fp as u64 + 476);
									v112 = (((v111 as u64)) as *const u32).read_unaligned();
									v115 = v112.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
									v118 = v115;
									break 'b19;
								} else {
									v118 = v17;
									break 'b19;
								}
							}
							v119 = bsl_r(v101, splat(0u32 as u32), splat(v118 as u32));
							v122 = cne_r(and_r(v96, splat(4u32 as u32)), splat(0u32 as u32));
							v123 = and_r(v62, v122);
							v124 = bic_r(v62, v122);
							v125 = (cx.fp as u64 + 476);
							v126 = (((base_on(&v123, (v125 as u64)) as u64)) as *const u32).read_unaligned();
							v127 = bsl_r(v124, splat(0u32 as u32), splat(v126 as u32));
							v128 = (((v125 as u64)) as *const u32).read_unaligned();
							v130 = i5aac3bafc79ba964(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, splat(4u32.wrapping_mul(v128) as u32), splat(8u32 as u32));
							v132 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, mul_r(splat(8u32 as u32), v119), 8u32);
							v133 = i4a7541f60362b280(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v62, a2, 1u32, v127, 8u32);
							v134 = ceq_r(v130, splat(4294967295u32 as u32));
							v136 = orr_r(v134, ceq_r(v132, splat(4294967295u32 as u32)));
							v139 = orr_r(v136, ceq_r(v133, splat(4294967295u32 as u32)));
							v140 = and_r(v62, v139);
							v141 = orr_r(v31, v140);
							v142 = bic_r(v62, v141);
							v143 = any(&v142);
							if v143 {
								v145 = add_r(v41, splat(4u32 as u32));
								{ let i = words1(v145); stj_u32(v142, splat(2u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								v149 = add_r(v41, splat(40u32 as u32));
								v150 = (((v125 as u64)) as *const u32).read_unaligned();
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v142, a0, v149, v130, splat(v150 as u32), 4u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v142, a0, add_r(v41, splat(56u32 as u32)), v132, v119, 8u32);
								i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v142, a0, add_r(v41, splat(72u32 as u32)), v133, v127, 1u32);
								(v105, v106) = (v142, v141);
								break 'b18;
							} else {
								(v105, v106) = (v7, v141);
								break 'b18;
							}
						} else {
							(v105, v106) = (v7, v31);
							break 'b18;
						}
					}
					'b26: {
						v107 = bic_r(v57, v105);
						v108 = bic_r(v107, v106);
						v109 = any(&v108);
						if v109 {
							'b27: {
								v158 = ceq_r(v46, splat(1u32 as u32));
								v159 = v158;
								v160 = and_r(v108, v159);
								v161 = (cx.fp as u64 + 472);
								v162 = (((base_on(&v160, (v161 as u64)) as u64)) as *const u32).read_unaligned();
								v166 = (((base_on(&v160, (a0.wrapping_add(((v162.wrapping_add(32u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
								v168 = and_r(v158, splat(if ((v166 == 1u32)) { u32::MAX } else { 0 }));
								v169 = v168;
								v170 = and_r(v108, v169);
								v171 = (((base_on(&v170, (v161 as u64)) as u64)) as *const u32).read_unaligned();
								v175 = (((base_on(&v170, (a0.wrapping_add(((v171 as u64))).wrapping_add(16u64) as u64)) as u64)) as *const u16).read_unaligned();
								v176 = (v175 as u32);
								v177 = v26.wrapping_add(56u64);
								v181 = ld_u32(base_on(&v170, 0u64.wrapping_add((v177 as u64)).wrapping_add(0u64)), ix_on(v170, v30), 32);
								v184 = and_r(v168, ceq_r(splat(v176 as u32), v181));
								v185 = and_r(v108, v184);
								v186 = any(&v185);
								if v186 {
									v193 = add_r(v41, splat(4u32 as u32));
									{ let i = words1(v193); stj_u32(v185, splat(1u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v197 = orr_r(v105, v185);
									v200 = v197;
									break 'b27;
								} else {
									v200 = v105;
									break 'b27;
								}
							}
							v201 = bic_r(v108, v200);
							v202 = bic_r(v201, v106);
							v203 = any(&v202);
							if v203 {
								'b34: {
									v205 = (cx.fp as u64 + 484);
									v206 = (((v205 as u64)) as *const u32).read_unaligned();
									v209 = i5aac3bafc79ba964(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v202, a2, 1u32, splat(4u32.wrapping_mul(v206.wrapping_add(1u32)) as u32), splat(8u32 as u32));
									v210 = (cx.fp as u64 + 476);
									v211 = (((v210 as u64)) as *const u32).read_unaligned();
									if ((v211 > 1u32)) {
										v215 = (((v210 as u64)) as *const u32).read_unaligned();
										v218 = v215;
										break 'b34;
									} else {
										v218 = 1u32;
										break 'b34;
									}
								}
								v220 = i5aac3bafc79ba964(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v202, a2, 1u32, splat(8u32.wrapping_mul(v218) as u32), splat(8u32 as u32));
								v221 = ceq_r(v209, splat(4294967295u32 as u32));
								v224 = orr_r(v221, ceq_r(v220, splat(4294967295u32 as u32)));
								v225 = and_r(v202, v224);
								v226 = orr_r(v106, v225);
								v227 = bic_r(v202, v200);
								v228 = bic_r(v227, v226);
								v229 = any(&v228);
								if v229 {
									v231 = add_r(v41, splat(24u32 as u32));
									v233 = add64(splat64(a0 as u64), cat_w(v231, R([vdupq_n_u32(0); 1])));
									v234 = (((v205 as u64)) as *const u32).read_unaligned();
									{ let i = words1(v231); stj_u64(v228, splat64(((v234.wrapping_sub(1u32) as u64)) as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v238 = add_r(v41, splat(32u32 as u32));
									v239 = (((v205 as u64)) as *const u32).read_unaligned();
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v228, a0, v238, v209, splat(v239.wrapping_add(1u32) as u32), 4u32);
									v242 = add_r(v41, splat(40u32 as u32));
									v243 = (((v210 as u64)) as *const u32).read_unaligned();
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v228, a0, v242, v220, splat(v243 as u32), 4u32);
									v245 = add_r(v41, splat(48u32 as u32));
									v246 = (((v210 as u64)) as *const u32).read_unaligned();
									v248 = add_r(v220, splat(4u32.wrapping_mul(v246) as u32));
									v249 = (((v210 as u64)) as *const u32).read_unaligned();
									i0b61c03d86004227(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v228, a0, v245, v248, splat(v249 as u32), 4u32);
									v189 = v226;
									break 'b26;
								} else {
									v189 = v226;
									break 'b26;
								}
							} else {
								v189 = v106;
								break 'b26;
							}
						} else {
							v189 = v106;
							break 'b26;
						}
					}
					v190 = bic_r(v37, v189);
					v191 = any(&v190);
					if v191 {
						v254 = bsl_r(v190, add_r(v30, splat(1u32 as u32)), v30);
						(v29, v30, v31) = (v190, v254, v189);
						continue 'l1;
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

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5ac4453a29a158f2(cx: Cx) {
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
	ibb1e4f2af8ade6f0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_memo_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b00107b28049993(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v1: R<1>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: bool;
	let mut v56: bool;
	let mut v97: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u64;
	let mut v65: u32;
	let mut v72: u32;
	let mut v70: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: bool;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: u64;
	let mut v87: u64;
	let mut v94: u32;
	let mut v92: u32;
	v1 = k;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			v27 = 0u32;
			'l5: loop {
				'b8: {
					v28 = a1.wrapping_add(324u64);
					v29 = (((v28 as u64)) as *const u32).read_unaligned();
					v36 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(v27).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v37 = (((v28 as u64)) as *const u32).read_unaligned();
					v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v27).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36.wrapping_shr(28u32 as u32) != a5)) {
						break 'b8;
					} else {
						if ((v44 == 4294967295u32)) {
							break 'b8;
						} else {
							v56 = any(&v1);
							if v56 {
								'b21: {
									v59 = 336u32.wrapping_add(1704u32.wrapping_mul(v44));
									v61 = v59.wrapping_add(4u32.wrapping_mul(a4));
									v64 = a2.wrapping_add(((v61.wrapping_add(424u32) as u64)));
									v65 = (((v64 as u64)) as *const u32).read_unaligned();
									if ((v65 == 4294967295u32)) {
										v72 = v65;
										break 'b21;
									} else {
										v70 = v65.wrapping_add(1u32);
										v72 = v70;
										break 'b21;
									}
								}
								(((v64 as u64)) as *mut u32).write_unaligned(v72);
								v74 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, splat64(a0 as u64), splat64(a1 as u64), splat(v27 as u32), a4);
								v76 = ceq_r(v74, R([vdupq_n_u32(0); 1]));
								v77 = and_r(v1, v76);
								v78 = any(&v77);
								if v78 {
									'b26: {
										v82 = a2.wrapping_add(((v61.wrapping_add(680u32) as u64)));
										v83 = (((v82 as u64)) as *const u32).read_unaligned();
										v84 = (v83 as u64);
										v87 = v84.wrapping_add(((((v36 & 268435455u32)) as u64)));
										if ((v87 > 4294967295u64)) {
											v94 = 4294967295u32;
											break 'b26;
										} else {
											v92 = (v87 as u32);
											v94 = v92;
											break 'b26;
										}
									}
									(((v82 as u64)) as *mut u32).write_unaligned(v94);
									break 'b8;
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					}
				}
				v50 = any(&v1);
				if v50 {
					v97 = v27.wrapping_add(1u32);
					if v50 {
						if ((v97 < a3)) {
							v27 = v97;
							continue 'l5;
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
}

/// `wv_own_set_chain`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b070f759bc91f4d(cx: Cx, k: R<1>, a0: u64) -> bool {
	let mut v3: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v26: u64;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v54: u32;
	let mut v73: bool;
	let mut v61: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v79: u32;
	let mut v77: u32;
	let mut v80: bool;
	let mut v83: u32;
	let mut v85: u32;
	let mut v91: u32;
	let mut v92: bool;
	'b3: {
		v3 = k;
		v22 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v26 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(236u64) as u64)) as *const u32).read_unaligned();
		v32 = (((v22.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v39 = (((v22.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v32.wrapping_mul(v24).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v41 = (((v26.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
		v46 = (((v26.wrapping_add(((v41.wrapping_add(4u32.wrapping_mul(v39)) as u64))) as u64)) as *const u32).read_unaligned();
		v50 = (((v26.wrapping_add(((v46.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
		v51 = ibafaaae5abfab76a(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v26, v39, v50);
		v54 = (((v26.wrapping_add(((v51 as u64))) as u64)) as *const u32).read_unaligned();
		if ((v54 != 6u32)) {
			v73 = false;
			break 'b3;
		} else {
			v61 = (((v26.wrapping_add(((v51.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((((v61 & 16777216u32)) != 0u32)) {
				v73 = false;
				break 'b3;
			} else {
				'b8: {
					v69 = (((v26.wrapping_add(((v51.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v70 = ic91cb562959180e3(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, v69);
					if ((v70 == 4294967295u32)) {
						v79 = 4294967295u32;
						break 'b8;
					} else {
						v77 = i8a634453ac9d7830(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v3, v28, a0.wrapping_add(208u64), v70);
						v79 = v77;
						break 'b8;
					}
				}
				v80 = (v79 != 4294967295u32);
				if v80 {
					v83 = v30.wrapping_mul(8u32).wrapping_add(v79);
					v85 = (((v28.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v91 = (((v28.wrapping_add(((v85.wrapping_add(128u32.wrapping_mul(v83)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					v73 = v92;
					break 'b3;
				} else {
					v73 = v80;
					break 'b3;
				}
			}
		}
	}
	return v73;
}

/// `ix_rank`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b537c3580ada32c(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: bool;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v29: bool;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	'b4: {
		v1 = k;
		v8 = (l64(a0)[first(&v1)] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			v15 = and_r(a2, splat(((!63u32)) as u32));
			v16 = add_r(v15, splat(64u32 as u32));
			v18 = clt_r(v16, a1);
			v19 = bic_r(v1, v18);
			v20 = bsl_r(v19, a1, v16);
			(v26, v27, v28) = (v1, v15, v15);
			'l3: loop {
				v29 = any(&v26);
				if v29 {
					v32 = clt_r(v27, v20);
					v33 = and_r(v26, v32);
					v34 = any(&v33);
					if v34 {
						'b11: {
							v37 = cne_r(v27, a2);
							v38 = v37;
							v39 = and_r(v33, v38);
							v40 = any(&v39);
							if v40 {
								v43 = ie4cc74909d2d3738(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v39, a0, v27, a2);
								v44 = bsl_r(v39, v43, v37);
								v47 = v44;
								break 'b11;
							} else {
								v47 = v37;
								break 'b11;
							}
						}
						v48 = v47;
						v49 = bic_r(v33, v48);
						v52 = bsl_r(v33, add_r(v28, bsl_r(v49, splat(0u32 as u32), splat(1u32 as u32))), v28);
						if v34 {
							v55 = bsl_r(v33, add_r(v27, splat(1u32 as u32)), v27);
							(v26, v27, v28) = (v33, v55, v52);
							continue 'l3;
						} else {
							v24 = v52;
							break 'b4;
						}
					} else {
						v24 = v28;
						break 'b4;
					}
				} else {
					v24 = v28;
					break 'b4;
				}
			}
		} else {
			v22 = i87e1eda9bc20c18d(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `wave_join_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5b658982340e503c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v59: u32;
	let mut v61: u32;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v91: R<1>;
	let mut v96: u32;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v120: R<1>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v131: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v195: u32;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v206: u32;
	let mut v201: u32;
	let mut v202: u64;
	let mut v204: u32;
	let mut v191: R<1>;
	let mut v207: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v211: u32;
	let mut v212: u32;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: R<1>;
	let mut v256: bool;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v267: u64;
	let mut v268: u32;
	let mut v272: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v288: R<1>;
	let mut v289: bool;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v340: u64;
	let mut v341: R<2>;
	let mut v342: u64;
	let mut v297: u32;
	let mut v301: R<1>;
	let mut v303: R<2>;
	let mut v308: R<1>;
	let mut v311: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v312: bool;
	let mut v329: R<1>;
	let mut v314: u32;
	let mut v318: R<1>;
	let mut v320: R<2>;
	let mut v325: R<1>;
	v13 = k;
	v59 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3 as u64)) as *const u32).read_unaligned();
	v63 = (cx.fp as u64 + 7936);
	v64 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v66 = (cx.fp as u64 + 41984);
	{ let f = [(v66 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v64 as u64) as *mut u8, 176); }
	{ let f = [(v64 as u64); 8]; core::ptr::copy(f[first(&v13)] as *const u8, (v63 as u64) as *mut u8, 176); }
	v69 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v73 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v13, a5, a3, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v59) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v61) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v91 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v96 = (((v87.wrapping_add((((0u32.wrapping_add(v62) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v91, splat(v96 as u32));
			v98 = v97;
			v99 = bic_r(v13, v98);
			v100 = any(&v99);
			if v100 {
				'b8: {
					v103 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v104 = (v103 != 0u32);
					if v104 {
						v119 = splat(if v104 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v117 = bsl_r(v99, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
						v119 = v117;
						break 'b8;
					}
				}
				v120 = bsl_r(v99, v119, v97);
				v107 = v120;
				break 'b7;
			} else {
				v107 = v97;
				break 'b7;
			}
		}
		v108 = v107;
		v109 = and_r(v13, v108);
		v110 = bic_r(v13, v109);
		v111 = any(&v110);
		if v111 {
			v123 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v123);
			v126 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v127 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v126);
			v129 = (((v127.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v131 = (((v124.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
			v132 = 4u32.wrapping_add(v131);
			v133 = (((v80 as u64)) as *const u32).read_unaligned();
			(v136, v137, v138, v139, v140) = (v110, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v141 = any(&v136);
					if v141 {
						v148 = clt_r(v137, splat(v129 as u32));
						v149 = and_r(v136, v148);
						v150 = any(&v149);
						if v150 {
							'b21: {
								v154 = (((v127.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v137), splat(3u32 as u32))));
								v161 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v149, v158), 1);
								v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
								v165 = and_r(v149, v164);
								v166 = bic_r(v149, v165);
								v167 = bic_r(v166, v109);
								v168 = any(&v167);
								if v168 {
									v171 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v167, splat64(v124 as u64), splat64(v127 as u64), v137, v133);
									v172 = v171;
									v173 = and_r(v167, v172);
									v174 = bic_r(v167, v172);
									v175 = and_r(v161, splat(268435455u32 as u32));
									v177 = bsl_r(v173, add_r(v138, v175), v138);
									v179 = bsl_r(v174, add_r(v139, v175), v139);
									v181 = bsl_r(v174, add_r(v140, splat(1u32 as u32)), v140);
									(v184, v185, v186) = (v177, v179, v181);
									break 'b21;
								} else {
									(v184, v185, v186) = (v138, v139, v140);
									break 'b21;
								}
							}
							v187 = bic_r(v149, v109);
							v188 = any(&v187);
							if v188 {
								v191 = bsl_r(v187, add_r(v137, splat(1u32 as u32)), v137);
								(v136, v137, v138, v139, v140) = (v187, v191, v184, v185, v186);
								continue 'l11;
							} else {
								(v143, v144, v145) = (v185, v184, v186);
								break 'b16;
							}
						} else {
							(v143, v144, v145) = (v139, v138, v140);
							break 'b16;
						}
					} else {
						(v143, v144, v145) = (v139, v138, v140);
						break 'b16;
					}
				}
				if v111 {
					'b26: {
						v195 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						if ((v195 != 0u32)) {
							v206 = 0u32;
							break 'b26;
						} else {
							v201 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v202 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v201);
							v204 = (((v202.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v206 = v204;
							break 'b26;
						}
					}
					v207 = v77.wrapping_add(28u64);
					v208 = (((v207 as u64)) as *const u32).read_unaligned();
					v209 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v63, v208);
					v211 = (((v209.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v212 = 4u32.wrapping_mul(v132);
					v217 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v110, v88, 4u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v206 as u32), v143))), R([vdupq_n_u32(0); 1])));
					v219 = ceq_r(v217, R([vdupq_n_u32(0); 1]));
					v220 = and_r(v110, v219);
					v221 = orr_r(v109, v220);
					v222 = bic_r(v110, v221);
					v223 = any(&v222);
					if v223 {
						v229 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v222, v88, 7u32, cat_w(add_r(splat(384u32 as u32), mul_r(splat(v212 as u32), add_r(splat(v211 as u32), v144))), R([vdupq_n_u32(0); 1])));
						v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
						v232 = and_r(v222, v231);
						v233 = orr_r(v221, v232);
						v234 = bic_r(v222, v233);
						v235 = any(&v234);
						if v235 {
							v239 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
							v240 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v63, v239);
							i5b00107b28049993(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v124, v127, v240, v129, v133, 2u32);
							v243 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
							v244 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v63, v243);
							v245 = (((v207 as u64)) as *const u32).read_unaligned();
							v246 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v63, v245);
							v248 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
							v249 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v234, v63, v248);
							(v252, v253, v254, v255) = (v234, splat(0u32 as u32), splat(v211 as u32), splat(v206 as u32));
							'l31: loop {
								'b36: {
									v256 = any(&v252);
									if v256 {
										v262 = clt_r(v253, splat(v129 as u32));
										v263 = and_r(v252, v262);
										v264 = any(&v263);
										if v264 {
											'b43: {
												v267 = v127.wrapping_add(324u64);
												v268 = (((v267 as u64)) as *const u32).read_unaligned();
												v272 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v268 as u32), v253), splat(3u32 as u32))));
												v275 = ld_u32((0u64.wrapping_add((v127 as u64))) as *const u8, ix_on(v263, v272), 1);
												v278 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v275.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(2u32 as u32));
												v279 = and_r(v263, v278);
												v280 = bic_r(v263, v279);
												v281 = bic_r(v280, v233);
												v282 = any(&v281);
												if v282 {
													'b44: {
														v285 = i6c19bf87272dd174(Cx { fp: cx.fp.wrapping_add(25088), ..cx }, v281, splat64(v124 as u64), splat64(v127 as u64), v253, v133);
														v286 = v285;
														v287 = and_r(v281, v286);
														v288 = bic_r(v281, v286);
														v289 = any(&v287);
														if v289 {
															v297 = (((v267 as u64)) as *const u32).read_unaligned();
															v301 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v297 as u32), v253), splat(3u32 as u32))));
															v303 = add64(splat64(v127 as u64), cat_w(v301, R([vdupq_n_u32(0); 1])));
															{ let i = words1(v301); stj_u32(v287, orr_r(splat(536870912u32 as u32), v254), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															v308 = bsl_r(v287, add_r(v254, and_r(v275, splat(268435455u32 as u32))), v254);
															v311 = v308;
															break 'b44;
														} else {
															v311 = v254;
															break 'b44;
														}
													}
													v312 = any(&v288);
													if v312 {
														v314 = (((v267 as u64)) as *const u32).read_unaligned();
														v318 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v314 as u32), v253), splat(3u32 as u32))));
														v320 = add64(splat64(v127 as u64), cat_w(v318, R([vdupq_n_u32(0); 1])));
														{ let i = words1(v318); stj_u32(v288, orr_r(splat(536870912u32 as u32), v255), |j| ((0u64.wrapping_add((v127 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v325 = bsl_r(v288, add_r(v255, and_r(v275, splat(268435455u32 as u32))), v255);
														(v292, v293) = (v311, v325);
														break 'b43;
													} else {
														(v292, v293) = (v311, v255);
														break 'b43;
													}
												} else {
													(v292, v293) = (v254, v255);
													break 'b43;
												}
											}
											v294 = bic_r(v263, v233);
											v295 = any(&v294);
											if v295 {
												v329 = bsl_r(v294, add_r(v253, splat(1u32 as u32)), v253);
												(v252, v253, v254, v255) = (v294, v329, v292, v293);
												continue 'l31;
											} else {
												(v258, v259) = (v293, v292);
												break 'b36;
											}
										} else {
											(v258, v259) = (v255, v254);
											break 'b36;
										}
									} else {
										(v258, v259) = (v255, v254);
										break 'b36;
									}
								}
								if v235 {
									(((v244.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v258)[last(&v234)] as u32));
									(((v244.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									(((v246.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v259)[last(&v234)] as u32));
									(((v246.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v132);
									v340 = v249.wrapping_add(336u64);
									v341 = cat_w(v145, R([vdupq_n_u32(0); 1]));
									v342 = (((v340 as u64)) as *const u64).read_unaligned();
									(((v340 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v342 as u64), v341))[last(&v234)] as u64));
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
		} else {
			return ;
		}
	}
}

/// `wave_head_claim_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bba052ac41bd295(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v17: R<1>;
	let mut v48: R<1>;
	let mut v60: bool;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v80: u32;
	let mut v84: u32;
	let mut v88: u64;
	let mut v91: u64;
	let mut v97: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v102: R<1>;
	let mut v107: u32;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v114: u32;
	let mut v115: bool;
	let mut v118: R<1>;
	let mut v130: R<1>;
	let mut v126: u32;
	let mut v128: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v131: R<1>;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v151: u64;
	let mut v152: u32;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v169: u32;
	let mut v171: u32;
	let mut v172: R<1>;
	let mut v173: u32;
	let mut v177: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: u64;
	let mut v183: u32;
	let mut v184: u32;
	let mut v185: R<2>;
	let mut v187: u32;
	let mut v188: u64;
	let mut v190: u32;
	let mut v191: u64;
	let mut v192: R<2>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v204: R<2>;
	let mut v208: u64;
	let mut v212: u32;
	let mut v216: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v243: u64;
	let mut v244: R<1>;
	let mut v246: R<2>;
	let mut v247: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: bool;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v259: R<1>;
	let mut v336: R<1>;
	let mut v337: R<1>;
	let mut v338: R<1>;
	let mut v339: bool;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v342: u64;
	let mut v345: R<1>;
	let mut v347: R<2>;
	let mut v349: R<1>;
	let mut v352: R<1>;
	let mut v265: R<1>;
	let mut v266: u32;
	let mut v268: u32;
	let mut v270: u32;
	let mut v271: u32;
	let mut v273: R<1>;
	let mut v282: R<1>;
	let mut v283: R<1>;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v353: bool;
	let mut v284: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v359: u32;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v369: bool;
	let mut v372: R<1>;
	let mut v289: R<1>;
	let mut v292: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v296: bool;
	let mut v315: R<1>;
	let mut v316: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v378: u64;
	let mut v381: R<1>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<1>;
	let mut v374: R<1>;
	let mut v375: R<1>;
	let mut v376: bool;
	let mut v300: R<1>;
	let mut v302: R<2>;
	let mut v303: u32;
	let mut v304: R<2>;
	let mut v306: R<1>;
	let mut v307: bool;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: bool;
	let mut v391: R<1>;
	let mut v392: R<1>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v523: u32;
	let mut v527: R<1>;
	let mut v311: R<1>;
	let mut v333: R<1>;
	let mut v397: R<1>;
	let mut v398: R<2>;
	let mut v399: R<1>;
	let mut v402: R<1>;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<2>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v416: R<1>;
	let mut v417: bool;
	let mut v420: R<1>;
	let mut v423: R<1>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: bool;
	let mut v421: bool;
	let mut v429: R<1>;
	let mut v430: R<1>;
	let mut v431: R<1>;
	let mut v432: bool;
	let mut v435: R<1>;
	let mut v492: R<1>;
	let mut v493: R<1>;
	let mut v494: R<1>;
	let mut v495: bool;
	let mut v438: R<2>;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v447: R<1>;
	let mut v449: R<1>;
	let mut v452: R<1>;
	let mut v436: bool;
	let mut v498: R<1>;
	let mut v501: R<1>;
	let mut v502: R<2>;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v517: R<1>;
	let mut v520: R<1>;
	let mut v453: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: bool;
	let mut v521: R<1>;
	let mut v462: R<2>;
	let mut v464: R<2>;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<1>;
	let mut v473: R<1>;
	let mut v474: R<2>;
	let mut v476: R<1>;
	let mut v478: R<2>;
	let mut v484: R<1>;
	let mut v486: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	v17 = k;
	v48 = R([vdupq_n_u32(0); 1]);
	v60 = false;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (cx.fp as u64 + 7936);
	v75 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v77 = (cx.fp as u64 + 50176);
	{ let f = [(v77 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v75 as u64) as *mut u8, 176); }
	{ let f = [(v75 as u64); 8]; core::ptr::copy(f[first(&v17)] as *const u8, (v74 as u64) as *mut u8, 176); }
	v80 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, a27);
	if ((v80 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v84 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v17, a5, a3, v80);
			v88 = a1.wrapping_add((((v80.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v91 = a2.wrapping_add(((v80.wrapping_mul(v72) as u64)));
			v97 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v98 = a4.wrapping_add(v97);
			v99 = a5.wrapping_add(v97);
			v102 = add_r(splat(a27.wrapping_sub(v84).wrapping_mul(8u32) as u32), a28);
			v107 = (((v98.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v108 = cge_r(v102, splat(v107 as u32));
			v109 = v108;
			v110 = bic_r(v17, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v114 = (((v99.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v115 = (v114 != 0u32);
					if v115 {
						v130 = splat(if v115 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v126 = (((v99.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v128 = bsl_r(v110, splat(if ((v126 != 0u32)) { u32::MAX } else { 0 }), splat(if v115 { u32::MAX } else { 0 }));
						v130 = v128;
						break 'b8;
					}
				}
				v131 = bsl_r(v110, v130, v108);
				v118 = v131;
				break 'b7;
			} else {
				v118 = v108;
				break 'b7;
			}
		}
		v119 = v118;
		v120 = and_r(v17, v119);
		v121 = bic_r(v17, v120);
		v122 = any(&v121);
		if v122 {
			v134 = (((v88.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v135 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v134);
			v137 = (((v88.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v137);
			v140 = (((v88.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v140);
			v143 = (((v88.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v144 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v143);
			v146 = (((v88.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v147 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v146);
			v149 = (((v88.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v150 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v121, v74, v149);
			v151 = v147.wrapping_add(324u64);
			v152 = (((v151 as u64)) as *const u32).read_unaligned();
			v156 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v152 as u32), v102), splat(3u32 as u32))));
			v159 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v121, v156), 1);
			v162 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v159.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v163 = and_r(v121, v162);
			v164 = orr_r(v120, v163);
			v165 = bic_r(v121, v164);
			v166 = any(&v165);
			if v166 {
				'b15: {
					v169 = (((v91 as u64)) as *const u32).read_unaligned();
					v171 = (((v91.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v172 = i564a118471375f25(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169);
					v173 = (((v151 as u64)) as *const u32).read_unaligned();
					v177 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v173 as u32), v102), splat(0u32 as u32))));
					v180 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v177), 1);
					v181 = iedd46a58f2e87c9f(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), v180, splat(v169 as u32));
					v182 = v150.wrapping_add(320u64);
					v183 = (((v182 as u64)) as *const u32).read_unaligned();
					v184 = v183.wrapping_sub(1u32);
					v185 = fla(cx.fp as u64 + 22784, 48);
					v187 = (((v88.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
					v188 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v187);
					v190 = (((v88.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
					v191 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v74, v190);
					v192 = fla(cx.fp as u64 + 24320, 48);
					v194 = splat(if ((v188 == v188)) { u32::MAX } else { 0 });
					v195 = bic_r(v165, v194);
					v197 = splat(if ((v191 == v191)) { u32::MAX } else { 0 });
					v198 = bic_r(v165, v197);
					v199 = orr_r(v195, v198);
					v200 = any(&v199);
					if v200 {
						i86601d59d354c50b(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, splat64(v188 as u64), splat64(v191 as u64), 5u32, v171, 2u32);
						v204 = fla(cx.fp as u64 + 36352, 48);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), at((cx.fp as u64 + 36352), iota(0), 48), &v165, 48);
						break 'b15;
					} else {
						ie817c06355020cf6(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, v88, v188, v191, 5u32, v171, 2u32);
						v208 = (cx.fp as u64 + 36352);
						cpy(at((cx.fp as u64 + 24320), iota(0), 48), [(v208 as u64); 8], &v165, 48);
						break 'b15;
					}
				}
				cpy(at((cx.fp as u64 + 22784), iota(0), 48), at((cx.fp as u64 + 24320), iota(0), 48), &v165, 48);
				v212 = (((v151 as u64)) as *const u32).read_unaligned();
				v216 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v212 as u32), v102), splat(2u32 as u32))));
				v219 = ld_u32((0u64.wrapping_add((v147 as u64))) as *const u8, ix_on(v165, v216), 1);
				v220 = v219;
				v221 = ibaf8291a6c1f4d9e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169);
				v222 = cne_r(v221, splat(4294967295u32 as u32));
				v223 = i01cf2ddc27594109(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v135 as u64), splat64(v144 as u64), splat64(v147 as u64), v102, v169, v171);
				v224 = i96be207f264ff31c(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v165, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v223);
				v225 = and_r(v224, splat(v184 as u32));
				(v227, v228, v229, v230, v231) = (v165, splat(0u32 as u32), v225, splat(if false { u32::MAX } else { 0 }), v48);
				'l16: loop {
					'b21: {
						v232 = any(&v227);
						if v232 {
							v238 = cle_r(v228, splat(v184 as u32));
							v239 = and_r(v227, v238);
							v240 = any(&v239);
							if v240 {
								'b26: {
									v243 = v150.wrapping_add(384u64);
									v244 = mul_r(splat(16u32 as u32), v229);
									v246 = add64(splat64(v243 as u64), cat_w(v244, R([vdupq_n_u32(0); 1])));
									v247 = { let a = at(0u64.wrapping_add((v243 as u64)), v244, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v239); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
									v249 = ceq_r(v247, splat(0u32 as u32));
									v250 = and_r(v239, v249);
									v251 = any(&v250);
									if v251 {
										v255 = { let a = at(0u64.wrapping_add((v243 as u64)), v244, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(v102, splat(1u32 as u32))); let b = bits(&v250); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
										v256 = bsl_r(v250, v255, v247);
										v259 = v256;
										break 'b26;
									} else {
										v259 = v247;
										break 'b26;
									}
								}
								'b33: {
									v261 = ceq_r(v259, splat(0u32 as u32));
									v262 = and_r(v239, v261);
									v263 = any(&v262);
									if v263 {
										v265 = bsl_r(v262, splat(if true { u32::MAX } else { 0 }), v230);
										v266 = (((v182 as u64)) as *const u32).read_unaligned();
										v268 = 384u32.wrapping_add(16u32.wrapping_mul(v266));
										v270 = (((v150.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v271 = 8u32.wrapping_mul(v270);
										v273 = add_r(splat(v268 as u32), mul_r(splat(v271 as u32), v229));
										(v282, v283) = (v262, splat(0u32 as u32));
										'l32: loop {
											'b45: {
												v284 = any(&v282);
												if v284 {
													v289 = add_r(v181, splat(8u32 as u32));
													v292 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v282, v289), 1);
													v294 = clt_r(v283, v292);
													v295 = and_r(v282, v294);
													v296 = any(&v295);
													if v296 {
														v300 = add_r(v273, mul_r(splat(8u32 as u32), v283));
														v302 = add64(splat64(v150 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
														v303 = (words1(v283)[first(&v295)] as u32);
														v304 = i4372b048686add20(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v295, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v303);
														{ let i = words1(v300); stj_u64(v295, v304, |j| ((0u64.wrapping_add((v150 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														v306 = bic_r(v295, v164);
														v307 = any(&v306);
														if v307 {
															v311 = bsl_r(v306, add_r(v283, splat(1u32 as u32)), v283);
															(v282, v283) = (v306, v311);
															continue 'l32;
														} else {
															break 'b45;
														}
													} else {
														break 'b45;
													}
												} else {
													break 'b45;
												}
											}
											v286 = bic_r(v262, v164);
											v287 = orr_r(v231, v286);
											(v276, v277) = (v287, v265);
											break 'b33;
										}
									} else {
										(v276, v277) = (v231, v230);
										break 'b33;
									}
								}
								'b46: {
									v278 = bic_r(v239, v276);
									v279 = bic_r(v278, v164);
									v280 = any(&v279);
									if v280 {
										v315 = i345e9b30fedfb0c1(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v279, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v223, sub_r(v259, splat(1u32 as u32)), v169, v171);
										v316 = v315;
										v317 = and_r(v279, v316);
										v318 = orr_r(v276, v317);
										v319 = bic_r(v279, v318);
										v320 = bic_r(v319, v164);
										v323 = bsl_r(v320, and_r(add_r(v229, splat(1u32 as u32)), splat(v184 as u32)), v229);
										(v326, v327) = (v318, v323);
										break 'b46;
									} else {
										(v326, v327) = (v276, v229);
										break 'b46;
									}
								}
								v328 = bic_r(v239, v326);
								v329 = bic_r(v328, v164);
								v330 = any(&v329);
								if v330 {
									v333 = bsl_r(v329, add_r(v228, splat(1u32 as u32)), v228);
									(v227, v228, v229, v230, v231) = (v329, v333, v327, v277, v326);
									continue 'l16;
								} else {
									(v234, v235) = (v327, v277);
									break 'b21;
								}
							} else {
								(v234, v235) = (v229, v230);
								break 'b21;
							}
						} else {
							(v234, v235) = (v229, v230);
							break 'b21;
						}
					}
					if v166 {
						'b31: {
							v336 = v222;
							v337 = and_r(v165, v336);
							v338 = bic_r(v165, v336);
							v339 = any(&v337);
							if v339 {
								v342 = v150.wrapping_add(384u64);
								v345 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(1u32 as u32)));
								v347 = add64(splat64(v342 as u64), cat_w(v345, R([vdupq_n_u32(0); 1])));
								{ let a = at(0u64.wrapping_add((v342 as u64)), v345, 1); let xs = words1(v220); let ys = [0; 8]; let b = bits(&v337); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
								v352 = v235;
								break 'b31;
							} else {
								v352 = splat(if v60 { u32::MAX } else { 0 });
								break 'b31;
							}
						}
						'b42: {
							v353 = any(&v338);
							if v353 {
								'b47: {
									v355 = and_r(v223, splat(2147483647u32 as u32));
									v357 = add_r(splat(v171.wrapping_mul(8u32) as u32), v355);
									v359 = (((v144.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v362 = add_r(add_r(splat(v359 as u32), mul_r(splat(128u32 as u32), v357)), splat(8u32 as u32));
									v365 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v338, v362), 1);
									v366 = cne_r(v365, splat(0u32 as u32));
									v367 = v366;
									v368 = and_r(v338, v367);
									v369 = any(&v368);
									if v369 {
										v378 = v150.wrapping_add(384u64);
										v381 = mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v234), splat(2u32 as u32)));
										v383 = add64(splat64(v378 as u64), cat_w(v381, R([vdupq_n_u32(0); 1])));
										v384 = i0c9c36f31ce3577e(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v368, splat64(v74 as u64), splat64(v135 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102);
										{ let a = at(0u64.wrapping_add((v378 as u64)), v381, 1); let xs = words1(sub_r(splat(4294967295u32 as u32), (lo::<1, 2>(v384)))); let ys = [0; 8]; let b = bits(&v368); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_max((xs[j] as u32), Relaxed) as _; } } regs1(o) };
										break 'b47;
									} else {
										break 'b47;
									}
								}
								v391 = ceq_r(v235, R([vdupq_n_u32(0); 1]));
								v392 = and_r(v338, v391);
								v393 = bic_r(v338, v391);
								v394 = bsl_r(v392, splat(if false { u32::MAX } else { 0 }), v352);
								v395 = any(&v393);
								if v395 {
									'b60: {
										v397 = and_r(v393, v367);
										v398 = fla(cx.fp as u64 + 22816, 48);
										v399 = ld_u32(((cx.fp as u64 + 22816)) as *const u8, iota(0), 48);
										v402 = and_r(v366, cne_r(v399, splat(0u32 as u32)));
										v403 = and_r(v393, v402);
										v404 = bic_r(v393, v402);
										v405 = any(&v403);
										if v405 {
											v408 = fla(cx.fp as u64 + 27904, 128);
											v409 = i47c0d2aea6f105ce(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v403, splat64(v74 as u64), splat64(v135 as u64), splat64(v138 as u64), splat64(v141 as u64), splat64(v144 as u64), v185, splat64(v147 as u64), v102, v181, v408);
											v410 = ie733e91c6c812c6a(Cx { fp: cx.fp.wrapping_add(33280), ..cx }, v403, splat64(v74 as u64), splat64(v144 as u64), v185, v355, v408, v409);
											v412 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
											v413 = and_r(v403, v412);
											v414 = bic_r(v403, v412);
											v415 = ceq_r(v410, splat(0u32 as u32));
											v416 = bsl_r(v413, v415, v394);
											v417 = any(&v414);
											if v417 {
												'b67: {
													v423 = v415;
													v424 = and_r(v414, v423);
													v425 = bic_r(v414, v423);
													v426 = any(&v424);
													if v426 {
														'b70: {
															v429 = ceq_r(v172, splat(4294967295u32 as u32));
															v430 = v429;
															v431 = bic_r(v424, v430);
															v432 = any(&v431);
															if v432 {
																v438 = fla(cx.fp as u64 + 33280, 176);
																cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 8], &v431, 176);
																v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
																v446 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v431, v443), 1);
																v447 = i208777c4101dedc7(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v431, v438, splat64(v150 as u64), v234, v409, v446);
																v449 = bsl_r(v431, ceq_r(v447, splat(4294967295u32 as u32)), v429);
																v452 = v449;
																break 'b70;
															} else {
																v452 = v429;
																break 'b70;
															}
														}
														v453 = bsl_r(v424, v452, v416);
														v435 = v453;
														break 'b67;
													} else {
														v435 = v416;
														break 'b67;
													}
												}
												v436 = any(&v425);
												if v436 {
													'b76: {
														v456 = ceq_r(and_r(v410, splat(2147483648u32 as u32)), splat(0u32 as u32));
														v457 = v456;
														v458 = and_r(v425, v457);
														v459 = any(&v458);
														if v459 {
															v462 = fla(cx.fp as u64 + 33280, 176);
															cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 8], &v458, 176);
															v464 = fla(cx.fp as u64 + 38912, 48);
															cpy(at((cx.fp as u64 + 38912), iota(0), 48), at((cx.fp as u64 + 22784), iota(0), 48), &v458, 48);
															v466 = ld_u64(((cx.fp as u64 + 38912)) as *const u8, iota(0), 48);
															v467 = fla(cx.fp as u64 + 38936, 48);
															v468 = ld_u32(((cx.fp as u64 + 38936)) as *const u8, iota(0), 48);
															v473 = lda_u32(add64(v466, mul64(cat_w(add_r(v468, v355), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v458);
															v474 = i393e4b4721ef7293(Cx { fp: cx.fp.wrapping_add(41472), ..cx }, v458, v462, v473);
															v476 = sub_r(and_r(v410, splat(268435455u32 as u32)), splat(1u32 as u32));
															v478 = lda_u64(add64(v474, splat64(600u64 as u64)), v458);
															v484 = lda_u32(add64(v474, add64(v478, cat_w(mul_r(splat(4u32 as u32), v476), R([vdupq_n_u32(0); 1])))), v458);
															v486 = bsl_r(v458, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v484.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v456);
															v489 = v486;
															break 'b76;
														} else {
															v489 = v456;
															break 'b76;
														}
													}
													v490 = bsl_r(v425, v489, v435);
													v420 = v490;
													break 'b60;
												} else {
													v420 = v435;
													break 'b60;
												}
											} else {
												v420 = v416;
												break 'b60;
											}
										} else {
											v420 = v394;
											break 'b60;
										}
									}
									v421 = any(&v404);
									if v421 {
										'b73: {
											v492 = ceq_r(v172, splat(4294967295u32 as u32));
											v493 = v492;
											v494 = bic_r(v404, v493);
											v495 = any(&v494);
											if v495 {
												v498 = add_r(v181, splat(8u32 as u32));
												v501 = ld_u32((0u64.wrapping_add((v135 as u64))) as *const u8, ix_on(v494, v498), 1);
												v502 = fla(cx.fp as u64 + 33280, 176);
												cpy(at((cx.fp as u64 + 33280), iota(0), 176), [(v74 as u64); 8], &v494, 176);
												v507 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v172), splat(2u32 as u32))));
												v510 = ld_u32((0u64.wrapping_add((v144 as u64))) as *const u8, ix_on(v494, v507), 1);
												v511 = i208777c4101dedc7(Cx { fp: cx.fp.wrapping_add(40960), ..cx }, v494, v502, splat64(v150 as u64), v234, v501, v510);
												v512 = cne_r(v511, splat(4294967295u32 as u32));
												v513 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v220.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
												v514 = and_r(v512, splat(1));
												v517 = bsl_r(v494, ceq_r(v514, and_r(v513, splat(1))), v492);
												v520 = v517;
												break 'b73;
											} else {
												v520 = v492;
												break 'b73;
											}
										}
										v521 = bsl_r(v404, v520, v420);
										v372 = v521;
										break 'b42;
									} else {
										v372 = v420;
										break 'b42;
									}
								} else {
									v372 = v394;
									break 'b42;
								}
							} else {
								v372 = v352;
								break 'b42;
							}
						}
						v374 = ceq_r(v372, R([vdupq_n_u32(0); 1]));
						v375 = and_r(v165, v374);
						v376 = any(&v375);
						if v376 {
							v523 = (((v151 as u64)) as *const u32).read_unaligned();
							v527 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v523 as u32), v102), splat(3u32 as u32))));
							{ let i = words1(v527); stj_u32(v375, splat(1879048191u32 as u32), |j| ((0u64.wrapping_add((v147 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
	}
}

/// `ukl_atomic_add_at`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5bbf7ee7d3712829(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	v0 = k;
	v6 = { let a = l64(add64(splat64(a0 as u64), a1)); let xs = words1(splat(a2 as u32)); let ys = [0; 8]; let b = bits(&v0); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
	return v6;
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c5b81863c277ffc(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v21: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<2>;
	let mut v37: R<1>;
	let mut v44: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v48: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v49: R<1>;
	let mut v51: R<1>;
	let mut v95: R<1>;
	'b4: {
		v4 = k;
		v16 = clt_r(a1, a2);
		v17 = v16;
		v18 = and_r(v4, v17);
		v21 = ld_u8(base_on(&v18, 0u64.wrapping_add((a0 as u64))), ix_on(v18, a1), 1);
		v25 = and_r(v16, ceq_r(v21, splat((43i64 as i32) as u32)));
		v26 = and_r(v4, v25);
		v28 = bsl_r(v26, add_r(a1, splat(1u32 as u32)), a1);
		v30 = ceq_r(v28, a2);
		v31 = and_r(v4, v30);
		v32 = bic_r(v4, v31);
		v33 = any(&v32);
		if v33 {
			(v39, v40, v41, v42, v43) = (v32, v28, splat(4294967295u32 as u32), v31, splat64(0u64 as u64));
			'l3: loop {
				'b9: {
					v44 = any(&v39);
					if v44 {
						v54 = clt_r(v40, a2);
						v55 = and_r(v39, v54);
						v56 = any(&v55);
						if v56 {
							v61 = ld_u8((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v55, v40), 1);
							v62 = v61;
							v63 = sub_r(v62, splat(48u32 as u32));
							v65 = clt_r(v63, splat(10u32 as u32));
							v66 = bic_r(v55, v65);
							v68 = sub_r(orr_r(v62, splat(32u32 as u32)), splat(97u32 as u32));
							v70 = clt_r(v68, splat(6u32 as u32));
							v71 = bic_r(v66, v70);
							v74 = bsl_r(v66, bsl_r(v71, splat(16u32 as u32), add_r(v68, splat(10u32 as u32))), v63);
							v76 = ceq_r(v74, splat(16u32 as u32));
							v77 = and_r(v55, v76);
							v78 = bsl_r(v77, splat(4294967295u32 as u32), v41);
							v79 = orr_r(v42, v77);
							v80 = bic_r(v55, v79);
							v81 = mul64(v43, splat64(16u64 as u64));
							v84 = bsl_w(v80, add64(v81, cat_w(v74, R([vdupq_n_u32(0); 1]))), v43);
							v86 = lt64(splat64(4294967295u64 as u64), v84);
							v87 = and_r(v80, v86);
							v88 = bsl_r(v87, splat(4294967295u32 as u32), v78);
							v89 = orr_r(v79, v87);
							v90 = bic_r(v55, v89);
							v91 = any(&v90);
							if v91 {
								v95 = bsl_r(v90, add_r(v40, splat(1u32 as u32)), v40);
								(v39, v40, v41, v42, v43) = (v90, v95, v88, v89, v84);
								continue 'l3;
							} else {
								(v46, v47, v48) = (v89, v84, v88);
								break 'b9;
							}
						} else {
							(v46, v47, v48) = (v42, v43, v41);
							break 'b9;
						}
					} else {
						(v46, v47, v48) = (v42, v43, v41);
						break 'b9;
					}
				}
				v49 = bic_r(v32, v46);
				v51 = bsl_r(v49, (lo::<1, 2>(v47)), v48);
				v37 = v51;
				break 'b4;
			}
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v37;
}

/// `wv_index`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5c8bdaa52afb781d(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v5: R<1>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v22: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 1]);
	v10 = a0.wrapping_add(8u64);
	v11 = (((v10 as u64)) as *const u64).read_unaligned();
	v12 = a0.wrapping_add(32u64);
	v13 = (((v10 as u64)) as *const u64).read_unaligned();
	v14 = i9006433d3ff736fd(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v11, v12, v13, a1);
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
							v38 = ib304a0b874d30743(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), v17);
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
						v47 = ic0aeae3cfc7de20d(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v34, splat64(a0 as u64), a1, v17);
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

/// `wv_flips`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cb596211b8d260e(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: i32) -> R<1> {
	let mut v1: R<1>;
	let mut v21: u64;
	let mut v23: u64;
	let mut v24: R<1>;
	let mut v27: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v37: bool;
	let mut v40: R<1>;
	let mut v44: u32;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v55: u32;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v68: R<1>;
	let mut v70: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	'b5: {
		v1 = k;
		v21 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v23 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v24 = add_r(a1, splat(12u32 as u32));
		v27 = ld_u32((0u64.wrapping_add((v21 as u64))) as *const u8, ix_on(v1, v24), 1);
		v32 = ceq_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1]));
		v33 = and_r(v1, v32);
		v34 = bic_r(v1, v33);
		v35 = any(&v34);
		if v35 {
			'b6: {
				v37 = (a4 > (0i64 as i32));
				if v37 {
					v44 = 3u32;
					break 'b6;
				} else {
					v44 = 2u32;
					break 'b6;
				}
			}
			'b9: {
				v45 = mul_r(splat(8u32 as u32), a2);
				v48 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v44 as u32))));
				v51 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v48), 1);
				if v37 {
					v55 = 2u32;
					break 'b9;
				} else {
					v55 = 3u32;
					break 'b9;
				}
			}
			'b12: {
				v58 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v45, splat(v55 as u32))));
				v61 = ld_u32((0u64.wrapping_add((v23 as u64))) as *const u8, ix_on(v34, v58), 1);
				v62 = if82ff4c1c15c347c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v34, a0, a1, a2, v51, a3, v61);
				v63 = ceq_r(v62, splat(4294967295u32 as u32));
				v64 = v63;
				v65 = and_r(v34, v64);
				v66 = any(&v65);
				if v66 {
					v68 = if82ff4c1c15c347c(Cx { fp: cx.fp.wrapping_add(11264), ..cx }, v65, a0, a1, a2, v51, a3, v51);
					v70 = bsl_r(v65, ceq_r(v68, a3), v63);
					v73 = v70;
					break 'b12;
				} else {
					v73 = v63;
					break 'b12;
				}
			}
			v74 = bsl_r(v34, v73, splat(if true { u32::MAX } else { 0 }));
			v40 = v74;
			break 'b5;
		} else {
			v40 = splat(if true { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v40;
}

/// `consolidate_ranges_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5cc92cb6fef4c5b0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
	let mut v67: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<1>;
	let mut v83: u32;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<1>;
	let mut v106: R<1>;
	let mut v102: u32;
	let mut v104: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v107: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v129: R<2>;
	let mut v133: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v148: R<2>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: u64;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v160: R<2>;
	let mut v164: R<2>;
	let mut v168: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v180: R<2>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: bool;
	let mut v196: R<2>;
	let mut v200: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v206: R<2>;
	let mut v210: R<2>;
	let mut v213: R<1>;
	let mut v214: R<2>;
	let mut v217: R<2>;
	let mut v221: R<2>;
	let mut v225: R<1>;
	let mut v226: R<1>;
	let mut v228: R<2>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v237: R<2>;
	let mut v238: u64;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v250: R<2>;
	let mut v254: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	v7 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64 + 7936);
	v51 = (cx.fp as u64 + 13568);
	if23a25e12a490af9(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64 + 100864);
	{ let f = [(v53 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v51 as u64) as *mut u8, 176); }
	{ let f = [(v51 as u64); 8]; core::ptr::copy(f[first(&v7)] as *const u8, (v50 as u64) as *mut u8, 176); }
	v56 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v7, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
			v87 = any(&v86);
			if v87 {
				'b8: {
					v90 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v91 = (v90 != 0u32);
					if v91 {
						v106 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v102 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v104 = bsl_r(v86, splat(if ((v102 != 0u32)) { u32::MAX } else { 0 }), splat(if v91 { u32::MAX } else { 0 }));
						v106 = v104;
						break 'b8;
					}
				}
				v107 = bsl_r(v86, v106, v84);
				v94 = v107;
				break 'b7;
			} else {
				v94 = v84;
				break 'b7;
			}
		}
		v95 = v94;
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			'b13: {
				v109 = fla(cx.fp as u64 + 19968, 216);
				v110 = fla(cx.fp as u64 + 26880, 216);
				if20d92db9daf396e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v64, v67, true);
				v112 = fla(cx.fp as u64 + 103936, 216);
				cpy(at((cx.fp as u64 + 26880), iota(0), 216), at((cx.fp as u64 + 103936), iota(0), 216), &v97, 216);
				cpy(at((cx.fp as u64 + 19968), iota(0), 216), at((cx.fp as u64 + 26880), iota(0), 216), &v97, 216);
				v115 = fla(cx.fp as u64 + 33792, 64);
				v116 = v64.wrapping_add(4u64);
				v117 = (((v116 as u64)) as *const u32).read_unaligned();
				v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v117);
				v119 = fla(cx.fp as u64 + 20180, 216);
				v120 = ld_u32(((cx.fp as u64 + 20180)) as *const u8, iota(0), 216);
				v121 = fla(cx.fp as u64 + 35840, 64);
				v123 = splat(if ((v118 == v118)) { u32::MAX } else { 0 });
				v124 = bic_r(v97, v123);
				v125 = any(&v124);
				if v125 {
					iefd2d4daf2b7c6eb(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v118 as u64), v120);
					v129 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				} else {
					i397cdc4a037c37d1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v118, v120);
					v133 = fla(cx.fp as u64 + 87040, 64);
					cpy(at((cx.fp as u64 + 35840), iota(0), 64), at((cx.fp as u64 + 87040), iota(0), 64), &v97, 64);
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64 + 33792), iota(0), 64), at((cx.fp as u64 + 35840), iota(0), 64), &v97, 64);
				v137 = (((v116 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v137);
				v139 = fla(cx.fp as u64 + 38144, 104);
				v141 = (((v64.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v142 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v50, v141);
				v143 = fla(cx.fp as u64 + 83968, 64);
				cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
				v145 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
				v147 = lda_u32(add64(v145, splat64(4u64 as u64)), v97);
				v148 = fla(cx.fp as u64 + 41472, 104);
				v150 = splat(if ((v142 == v142)) { u32::MAX } else { 0 });
				v151 = bic_r(v97, v150);
				v152 = (l64(v109)[first(&v97)] as u64);
				v154 = eq64(v109, splat64(v152 as u64));
				v155 = bic_r(v97, v154);
				v156 = orr_r(v151, v155);
				v157 = any(&v156);
				if v157 {
					i3b6b2e2f49651e66(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, splat64(v142 as u64), v109, v147);
					v160 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				} else {
					ia81e598fd0e9409a(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v142, v152, v147);
					v164 = fla(cx.fp as u64 + 110080, 104);
					cpy(at((cx.fp as u64 + 41472), iota(0), 104), at((cx.fp as u64 + 110080), iota(0), 104), &v97, 104);
					break 'b16;
				}
			}
			'b21: {
				cpy(at((cx.fp as u64 + 38144), iota(0), 104), at((cx.fp as u64 + 41472), iota(0), 104), &v97, 104);
				v168 = fla(cx.fp as u64 + 83968, 216);
				cpy(at((cx.fp as u64 + 83968), iota(0), 216), at((cx.fp as u64 + 19968), iota(0), 216), &v97, 216);
				v170 = fla(cx.fp as u64 + 84152, 216);
				v171 = ld_u64(((cx.fp as u64 + 84152)) as *const u8, iota(0), 216);
				v173 = lda_u32(add64(v171, splat64(0u64 as u64)), v97);
				v176 = clt_r(v78, add_r(v173, splat(8u32 as u32)));
				v177 = and_r(v97, v176);
				v178 = any(&v177);
				if v178 {
					'b22: {
						v180 = fla(cx.fp as u64 + 44800, 288);
						v181 = (l64(v109)[first(&v177)] as u64);
						v183 = eq64(v109, splat64(v181 as u64));
						v184 = bic_r(v177, v183);
						v186 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
						v187 = bic_r(v177, v186);
						v188 = orr_r(v184, v187);
						v189 = any(&v188);
						if v189 {
							i14b86ea956d4d611(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v109, splat64(v138 as u64));
							v196 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						} else {
							icc6e3a4e719ce27f(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, v181, v138);
							v200 = fla(cx.fp as u64 + 109056, 288);
							cpy(at((cx.fp as u64 + 44800), iota(0), 288), at((cx.fp as u64 + 109056), iota(0), 288), &v177, 288);
							break 'b22;
						}
					}
					i9d211fede7ead361(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v177, splat64(v138 as u64), v139, v180, v78);
					break 'b21;
				} else {
					break 'b21;
				}
			}
			'b25: {
				v192 = fla(cx.fp as u64 + 54016, 216);
				v193 = any(&v155);
				if v193 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v206 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v210 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 54016), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b25;
				}
			}
			'b28: {
				v213 = ld_u32(((cx.fp as u64 + 54016)) as *const u8, iota(0), 216);
				v214 = fla(cx.fp as u64 + 60928, 216);
				if v193 {
					i17ca2c23161cefb1(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v109);
					v217 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				} else {
					ibf30ed86f3689131(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v97, v152);
					v221 = fla(cx.fp as u64 + 99840, 216);
					cpy(at((cx.fp as u64 + 60928), iota(0), 216), at((cx.fp as u64 + 99840), iota(0), 216), &v97, 216);
					break 'b28;
				}
			}
			v225 = ld_u32(((cx.fp as u64 + 60928).wrapping_add(8u64)) as *const u8, iota(0), 216);
			v226 = add_r(v213, v225);
			cpy(at((cx.fp as u64 + 83968), iota(0), 64), at((cx.fp as u64 + 33792), iota(0), 64), &v97, 64);
			v228 = ld_u64(((cx.fp as u64 + 83968)) as *const u8, iota(0), 64);
			v230 = lda_u32(add64(v228, splat64(4u64 as u64)), v97);
			v233 = clt_r(v78, mul_r(v226, v230));
			v234 = and_r(v97, v233);
			v235 = any(&v234);
			if v235 {
				'b33: {
					v237 = fla(cx.fp as u64 + 67840, 480);
					v238 = (l64(v109)[first(&v234)] as u64);
					v240 = eq64(v109, splat64(v238 as u64));
					v241 = bic_r(v234, v240);
					v243 = splat(if ((v138 == v138)) { u32::MAX } else { 0 });
					v244 = bic_r(v234, v243);
					v245 = orr_r(v241, v244);
					v246 = any(&v245);
					if v246 {
						ic817f7fc93b63451(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v109, splat64(v138 as u64));
						v250 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					} else {
						ia3098607c2406c0e(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, v238, v138);
						v254 = fla(cx.fp as u64 + 121344, 480);
						cpy(at((cx.fp as u64 + 67840), iota(0), 480), at((cx.fp as u64 + 121344), iota(0), 480), &v234, 480);
						break 'b33;
					}
				}
				v257 = ld_u64(((cx.fp as u64 + 33792)) as *const u8, iota(0), 64);
				v258 = fla(cx.fp as u64 + 38168, 104);
				v259 = ld_u32(((cx.fp as u64 + 38168)) as *const u8, iota(0), 104);
				v260 = fla(cx.fp as u64 + 38172, 104);
				v261 = ld_u32(((cx.fp as u64 + 38172)) as *const u8, iota(0), 104);
				v263 = lda_u32(add64(v257, splat64(36u64 as u64)), v234);
				v265 = cne_r(v263, splat(0u32 as u32));
				v266 = bic_r(v234, v265);
				ic7d44779d44ebc40(Cx { fp: cx.fp.wrapping_add(83968), ..cx }, v234, splat64(v138 as u64), v139, v237, bsl_r(v266, v259, v261), v78);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d6e90a40530df0f(cx: Cx) {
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
	i47d2707eb67c720e(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wv_wave`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5d834b8bb1a14319(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<1>;
	let mut v18: R<1>;
	let mut v22: R<1>;
	let mut v26: R<1>;
	let mut v24: R<1>;
	'b3: {
		v1 = k;
		v6 = (l64(a0)[first(&v1)] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v1, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u32(add64(a0, splat64(488u64 as u64)), v1);
			v18 = lda_u32(add64(a0, cat_w(add_r(v13, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v1);
			v22 = lda_u32(add64(a0, cat_w(add_r(v18, splat(20u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v26 = v22;
			break 'b3;
		} else {
			v24 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v6, a1);
			v26 = v24;
			break 'b3;
		}
	}
	return v26;
}

/// `ch_arity`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dc2eebb001d90f1(cx: Cx, k: R<1>, a0: u64, a1: i64, a2: i64, a3: i64, a4: i64) -> R<1> {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v25: R<1>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: u64;
	let mut v23: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v45: R<2>;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v25 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla(cx.fp as u64 + 8192, 368);
			v18 = (cx.fp as u64 + 19968);
			icf8f75c62a4db939(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, a0, v13, 0u32, a1, 1u32, a2);
			v20 = (cx.fp as u64 + 63488);
			{ let f = [(v20 as u64); 8]; core::ptr::copy(f[first(&v0)] as *const u8, (v18 as u64) as *mut u8, 368); }
			cpy(at((cx.fp as u64 + 8192), iota(0), 368), [(v18 as u64); 8], &v0, 368);
			v23 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v0, v17);
			(v27, v28, v29) = (v0, v23, splat(0u32 as u32));
			'l4: loop {
				v30 = any(&v27);
				if v30 {
					v33 = cne_r(v28, splat(4294967295u32 as u32));
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, a0, v13, v28, 2u32);
							v39 = eq64(v38, splat64(a3 as u64));
							v40 = v39;
							v41 = and_r(v34, v40);
							v42 = any(&v41);
							if v42 {
								v45 = i164860b659c58f33(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v41, a0, v13, v28, 3u32);
								v47 = bsl_r(v41, eq64(v45, splat64(a4 as u64)), v39);
								v50 = v47;
								break 'b11;
							} else {
								v50 = v39;
								break 'b11;
							}
						}
						v51 = v50;
						v52 = and_r(v34, v51);
						v54 = bsl_r(v52, add_r(v29, splat(1u32 as u32)), v29);
						if v35 {
							v56 = ib0935d2230b8273f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v34, v17);
							v57 = bsl_r(v34, v56, v28);
							(v27, v28, v29) = (v34, v57, v54);
							continue 'l4;
						} else {
							v25 = v54;
							break 'b3;
						}
					} else {
						v25 = v29;
						break 'b3;
					}
				} else {
					v25 = v29;
					break 'b3;
				}
			}
		}
	}
	return v25;
}

/// `layer_reading`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i5dddd7ddc304ae1d(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v4: u64;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v7: R<1>;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v18: R<1>;
	'b3: {
		v0 = k;
		v4 = (((a0 as u64)) as *const u64).read_unaligned();
		v5 = fla(cx.fp as u64 + 3072, 4);
		v6 = fla(cx.fp as u64 + 3328, 4);
		v7 = i456b4ef908a9156d(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v0, splat64(a0 as u64), a1, v5, v6);
		v8 = v7;
		v9 = and_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v12 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 3072)) as *const u32).add(8 * r))));
			v13 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64 + 3328)) as *const u32).add(8 * r))));
			v14 = i859720ac13c9c060(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v9, v4, v12, v13, a2);
			v15 = bsl_r(v9, v14, v7);
			v18 = v15;
			break 'b3;
		} else {
			v18 = v7;
			break 'b3;
		}
	}
	return v18;
}

