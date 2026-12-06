//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `ch_is_test`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd0f27e32fadf273(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>, a9: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v16: R<1>;
	let mut v22: bool;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<1>;
	let mut v35: R<2>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v44: R<1>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v76: R<1>;
	let mut v83: bool;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v157: R<1>;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v137: R<2>;
	let mut v138: R<1>;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v152: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v196: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v204: R<1>;
	let mut v197: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v214: R<1>;
	let mut v206: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v215: R<1>;
	let mut v222: R<1>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 1]);
		v22 = false;
		v27 = add64(a0, splat64(180u64 as u64));
		v28 = lda_u32(v27, v5);
		v29 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, v28, a6, splat(2u32 as u32));
		v30 = lda_u32(v27, v5);
		v31 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v5, a0, v30, a6, splat(3u32 as u32));
		v32 = lda_u32(v27, v5);
		v33 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, v32, a6, splat(4u32 as u32));
		v34 = lda_u32(v27, v5);
		v35 = id865d4f34f0c8584(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v5, a0, v34, a6, splat(5u32 as u32));
		v37 = lda_u32(add64(a1, splat64(440u64 as u64)), v5);
		v40 = eq64(v33, cat_w(v37, R([vdupq_n_u32(0); 1])));
		v41 = and_r(v5, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v41, a0, a4, a5, v29, v31);
			v45 = fla((cx.fp as u64).wrapping_add(10496), 4);
			v46 = fla((cx.fp as u64).wrapping_add(10752), 4);
			v47 = i138261b4fe35b7e7(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v41, a0, a1, a2, a3, a4, a5, a6, v44, v45, v46);
			v49 = ceq_r(v47, R([vdupq_n_u32(0); 1]));
			v50 = and_r(v41, v49);
			v51 = bic_r(v41, v50);
			v52 = any(&v51);
			if v52 {
				v60 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10496)) as *const u32).add(16 * r))));
				v61 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
				v62 = fla((cx.fp as u64).wrapping_add(11008), 4);
				v63 = i81e3de12b61ed2c1(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v51, a1, v35, v44, v60, v61, v62);
				v65 = bsl_r(v51, cne_r(v63, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
				v66 = orr_r(v50, v51);
				(v55, v56) = (v66, v65);
				break 'b5;
			} else {
				(v55, v56) = (v50, splat(if false { u32::MAX } else { 0 }));
				break 'b5;
			}
		} else {
			(v55, v56) = (v16, splat(if v22 { u32::MAX } else { 0 }));
			break 'b5;
		}
	}
	'b9: {
		v57 = bic_r(v5, v55);
		v58 = any(&v57);
		if v58 {
			v69 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words1(iota(0)); stj_u32(v57, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v71 = fla((cx.fp as u64).wrapping_add(11008), 4);
			v72 = i8e52061ce7b80010(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v57, a0, a4, a5, v29, v31);
			{ let i = words1(iota(0)); stj_u32(v57, v72, |j| (((cx.fp as u64).wrapping_add(11008)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			(v78, v79, v80, v81, v82) = (v57, v56, v55, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
			'l8: loop {
				'b14: {
					v83 = any(&v78);
					if v83 {
						v92 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
						v93 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11008)) as *const u32).add(16 * r))));
						v95 = clt_r(v92, v93);
						v96 = and_r(v78, v95);
						v97 = any(&v96);
						if v97 {
							'b21: {
								v100 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
								v102 = ib72dab857cc60ed3(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v96, a0, a4, a5, v29, v31, cat_w(v100, R([vdupq_n_u32(0); 1])));
								v104 = ceq_r(v102, splat(4294967295u32 as u32));
								v105 = and_r(v96, v104);
								v106 = bsl_r(v105, splat(if false { u32::MAX } else { 0 }), v79);
								v107 = orr_r(v80, v105);
								v108 = bic_r(v96, v107);
								v109 = any(&v108);
								if v109 {
									v112 = cat_w(v102, R([vdupq_n_u32(0); 1]));
									v113 = fla((cx.fp as u64).wrapping_add(11520), 8);
									v114 = i34dbff918d7ddb4a(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v108, a0, a4, v112, v113);
									v116 = ceq_r(v114, splat(0u32 as u32));
									v117 = and_r(v108, v116);
									v118 = bsl_r(v117, splat(if false { u32::MAX } else { 0 }), v106);
									v119 = orr_r(v107, v117);
									v120 = bic_r(v108, v119);
									v121 = any(&v120);
									if v121 {
										'b30: {
											v131 = ceq_r(v114, splat(1u32 as u32));
											v132 = v131;
											v133 = and_r(v120, v132);
											v134 = any(&v133);
											if v134 {
												v137 = ld64n((cx.fp as u64).wrapping_add(11520) as u64);
												v138 = i167b020594134d1e(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v133, a1, a2, a3, v137);
												v140 = bsl_r(v133, ceq_r(v138, splat(4294967295u32 as u32)), v131);
												v143 = v140;
												break 'b30;
											} else {
												v143 = v131;
												break 'b30;
											}
										}
										v144 = v143;
										v145 = and_r(v120, v144);
										v146 = bsl_r(v145, splat(if true { u32::MAX } else { 0 }), v81);
										v148 = ceq_r(v114, splat(6u32 as u32));
										v149 = and_r(v120, v148);
										v150 = bsl_r(v149, splat(if true { u32::MAX } else { 0 }), v82);
										(v124, v125, v126, v127) = (v119, v118, v146, v150);
										break 'b21;
									} else {
										(v124, v125, v126, v127) = (v119, v118, v81, v82);
										break 'b21;
									}
								} else {
									(v124, v125, v126, v127) = (v107, v106, v81, v82);
									break 'b21;
								}
							}
							v128 = bic_r(v96, v124);
							v129 = any(&v128);
							if v129 {
								v152 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
								{ let i = words1(iota(0)); stj_u32(v128, add_r(v152, splat(1u32 as u32)), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
								(v78, v79, v80, v81, v82) = (v128, v125, v124, v126, v127);
								continue 'l8;
							} else {
								(v85, v86, v87, v88) = (v124, v126, v125, v127);
								break 'b14;
							}
						} else {
							(v85, v86, v87, v88) = (v80, v81, v79, v82);
							break 'b14;
						}
					} else {
						(v85, v86, v87, v88) = (v80, v81, v79, v82);
						break 'b14;
					}
				}
				v89 = bic_r(v57, v85);
				v90 = any(&v89);
				if v90 {
					v157 = v86;
					v158 = and_r(v89, v157);
					v159 = bsl_r(v158, splat(if false { u32::MAX } else { 0 }), v87);
					v160 = orr_r(v85, v158);
					v161 = bic_r(v89, v160);
					v162 = any(&v161);
					if v162 {
						v166 = lda_u32(add64(a1, splat64(436u64 as u64)), v161);
						v169 = eq64(v33, cat_w(v166, R([vdupq_n_u32(0); 1])));
						v170 = and_r(v161, v169);
						v172 = bsl_r(v170, ceq_r(v88, R([vdupq_n_u32(0); 1])), v159);
						v173 = orr_r(v160, v170);
						v174 = bic_r(v161, v173);
						v175 = any(&v174);
						if v175 {
							'b35: {
								v179 = lda_u32(add64(a1, splat64(432u64 as u64)), v174);
								v181 = eq64(v33, cat_w(v179, R([vdupq_n_u32(0); 1])));
								v182 = v181;
								v183 = bic_r(v174, v182);
								v184 = any(&v183);
								if v184 {
									'b38: {
										v187 = ceq_r(a7, R([vdupq_n_u32(0); 1]));
										v188 = and_r(v88, v187);
										v190 = and_r(v188, ceq_r(a8, R([vdupq_n_u32(0); 1])));
										v191 = v190;
										v192 = bic_r(v183, v191);
										v193 = any(&v192);
										if v193 {
											'b41: {
												v199 = v187;
												v200 = and_r(v192, v199);
												v201 = any(&v200);
												if v201 {
													'b42: {
														v208 = eq64(v35, a9);
														v209 = v208;
														v210 = bic_r(v200, v209);
														v211 = any(&v210);
														if v211 {
															v217 = i1fe9c2e28d4b27d3(Cx { fp: cx.fp.wrapping_add(12800), ..cx }, v210, a0, v35);
															v218 = bsl_r(v210, v217, v208);
															v221 = v218;
															break 'b42;
														} else {
															v221 = v208;
															break 'b42;
														}
													}
													v222 = bsl_r(v200, v221, v187);
													v214 = v222;
													break 'b41;
												} else {
													v214 = v187;
													break 'b41;
												}
											}
											v215 = bsl_r(v192, v214, v190);
											v204 = v215;
											break 'b38;
										} else {
											v204 = v190;
											break 'b38;
										}
									}
									v206 = bsl_r(v183, ceq_r(v204, R([vdupq_n_u32(0); 1])), v181);
									v196 = v206;
									break 'b35;
								} else {
									v196 = v181;
									break 'b35;
								}
							}
							v197 = bsl_r(v174, v196, v172);
							v76 = v197;
							break 'b9;
						} else {
							v76 = v172;
							break 'b9;
						}
					} else {
						v76 = v159;
						break 'b9;
					}
				} else {
					v76 = v87;
					break 'b9;
				}
			}
		} else {
			v76 = v56;
			break 'b9;
		}
	}
	return v76;
}

/// `plan_lines_fold_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icd5de44578d301ef(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v8: R<1>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v64: R<2>;
	let mut v66: u64;
	let mut v67: u64;
	let mut v80: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v104: u32;
	let mut v105: bool;
	let mut v108: R<1>;
	let mut v119: R<1>;
	let mut v115: u32;
	let mut v117: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v121: R<1>;
	let mut v126: u64;
	let mut v127: u32;
	let mut v132: R<1>;
	let mut v137: u64;
	let mut v138: R<2>;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v148: u32;
	let mut v150: u32;
	let mut v153: u32;
	v8 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (cx.fp as u64).wrapping_add(7680);
	v50 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v52 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v56 = cne_r(a27, splat(0u32 as u32));
	v57 = and_r(v8, v56);
	v58 = bic_r(v8, v57);
	v59 = any(&v58);
	if v59 {
		'b7: {
			if ((v44 == 0u32)) {
				v64 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v58, 176);
				v66 = (l64(v64)[first(&v58) & 15] as u64);
				v67 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v58, v66);
				if ((v67 != 0u64)) {
					(((v67.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v67.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
					break 'b7;
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		'b12: {
			if v59 {
				if ((0u32 < v46)) {
					v80 = 0u32;
					'l13: loop {
						'b18: {
							v86 = ((v80.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v87 = a4.wrapping_add(v86);
							v88 = a5.wrapping_add(v86);
							v93 = (((v87.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v94 = (v93 != 0u32);
							if v94 {
								'b19: {
									v104 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v105 = (v104 != 0u32);
									if v105 {
										v119 = splat(if v105 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v115 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v117 = bsl_r(v58, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v105 { u32::MAX } else { 0 }));
										v119 = v117;
										break 'b19;
									}
								}
								v121 = bsl_r(v58, ceq_r(v119, R([vdupq_n_u32(0); 1])), splat(if v94 { u32::MAX } else { 0 }));
								v108 = v121;
								break 'b18;
							} else {
								v108 = splat(if v94 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v109 = v108;
							v110 = and_r(v58, v109);
							v111 = any(&v110);
							if v111 {
								v126 = v87.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v127 = (((v126 as u64)) as *const u32).read_unaligned();
								(((v126 as u64)) as *mut u32).write_unaligned(v127.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v132 = bic_r(v58, v109);
							if v111 {
								v137 = a1.wrapping_add((((v80.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v138 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v49 as u64); 16], &v110, 176);
								v141 = (((v137.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v142 = (l64(v138)[first(&v110) & 15] as u64);
								v143 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(28672), ..cx }, v110, v142, v141);
								v145 = (((v143.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
								v148 = v145;
								break 'b25;
							} else {
								v148 = v43;
								break 'b25;
							}
						}
						v150 = (words1(bsl_r(v132, splat(0u32 as u32), splat(v148 as u32)))[first(&v58) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, v87, a3, v150);
						if v59 {
							v153 = v80.wrapping_add(1u32);
							if v59 {
								if ((v153 < v46)) {
									v80 = v153;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v58, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `merge_segments_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icdcbd172cf79f9bd(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v58: u32;
	let mut v62: u64;
	let mut v65: u64;
	let mut v71: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: u64;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v5, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v5, v93);
		v95 = bic_r(v5, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v108 = fla((cx.fp as u64).wrapping_add(26880), 216);
			i730500f4f1d11f52(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v95, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v95, 216);
			v114 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v115 = fla((cx.fp as u64).wrapping_add(33792), 64);
			v116 = v62.wrapping_add(4u64);
			v117 = (((v116 as u64)) as *const u32).read_unaligned();
			v118 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v117);
			v119 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i6ffc1a6bd12ee7a2(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v118, v114);
			v121 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33792), (cx.fp as u64).wrapping_add(35840), &v95, 64);
			v124 = (((v116 as u64)) as *const u32).read_unaligned();
			v125 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v48, v124);
			i47fecfd4507eb4f5(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v95, v107, v115, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icddd7b450fa1db79(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v9: u64;
	let mut v11: u32;
	let mut v13: u32;
	let mut v18: u32;
	let mut v21: u32;
	let mut v24: u32;
	'b3: {
		v1 = k;
		v9 = i1ec06c078bd0d199(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, a3);
		v11 = (v9.wrapping_shr(32u64 as u32) as u32);
		v13 = i973bc2c86ddd31e3(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v1, a0, a1, a2, v11, ((v9 as u32)), 0u32, 1u32, a3);
		if ((v13 < 1u32)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v18 = v13;
			break 'b3;
		}
	}
	'b6: {
		if ((v18 > 1u32)) {
			v21 = a3.wrapping_add(1u32);
			v24 = v21;
			break 'b6;
		} else {
			v24 = 4294967295u32;
			break 'b6;
		}
	}
	return v24;
}

/// `ic_run_start`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icde6337d67bb60cf(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v7: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u64;
	let mut v34: u64;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v42: u64;
	let mut v46: u64;
	let mut v48: u64;
	let mut v49: u64;
	let mut v55: u32;
	let mut v57: u64;
	let mut v60: u64;
	'b3: {
		v7 = k;
		v15 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if ((a1 >= v17)) {
			v21 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v29 = v21;
			break 'b3;
		} else {
			'b6: {
				v23 = ie43f0ca3111f43ba(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v7, a0);
				v24 = (a1 as u64);
				v25 = (v15 as u64);
				v26 = v24.wrapping_mul(v25);
				if ((v15 == 0u32)) {
					v34 = 0u64;
					break 'b6;
				} else {
					if ((v15 >= 64u32)) {
						v57 = (!0u64);
						v34 = v57;
						break 'b6;
					} else {
						v60 = 1u64.wrapping_shl(v25 as u32).wrapping_sub(1u64);
						v34 = v60;
						break 'b6;
					}
				}
			}
			v36 = (v26.wrapping_shr(6u64 as u32) as u32);
			v38 = (((v26 & 63u64)) as u32);
			v39 = 8u32.wrapping_mul(v36);
			v42 = (((v23.wrapping_add(((v39 as u64))) as u64)) as *const u64).read_unaligned();
			v46 = (((v23.wrapping_add(((v39.wrapping_add(8u32) as u64))) as u64)) as *const u64).read_unaligned();
			v48 = v42.wrapping_shr(((v38 as u64)) as u32);
			v49 = v46.wrapping_shl(1u64 as u32);
			v55 = (((((v48 | v49.wrapping_shl(((63u32.wrapping_sub(v38) as u64)) as u32))) & v34)) as u32);
			v29 = v55;
			break 'b3;
		}
	}
	return v29;
}

/// `wave_semi_scan`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice1502e9fd5f78dd(cx: Cx) {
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
	ib4738da35aeb4dd0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `house_clear_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice574464c14b9d01(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = id3a0e3a40cadf745(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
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

/// `wv_next`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ice6dda9d2a3af491(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v6: R<1>;
	let mut v9: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: R<1>;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v46: R<1>;
	let mut v49: u32;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v15 = ceq_r(a1, splat(2u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			v19 = a0.wrapping_add(8u64);
			v20 = (((v19 as u64)) as *const u64).read_unaligned();
			v21 = a0.wrapping_add(40u64);
			v22 = (((v19 as u64)) as *const u64).read_unaligned();
			v23 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v20, v21, v22, a3);
			v24 = (((v19 as u64)) as *const u64).read_unaligned();
			v25 = (((v19 as u64)) as *const u64).read_unaligned();
			v26 = ib2880aa895eac78d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v16, v24, v21, v25, a2);
			v28 = clt_r(v23, v26);
			v29 = bic_r(v16, v28);
			v30 = bsl_r(v29, splat(4294967295u32 as u32), v23);
			(v33, v34) = (v16, v30);
			break 'b3;
		} else {
			(v33, v34) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v35 = bic_r(v0, v33);
		v36 = any(&v35);
		if v36 {
			'b9: {
				v39 = ceq_r(a1, splat(3u32 as u32));
				v40 = and_r(v35, v39);
				v41 = any(&v40);
				if v41 {
					v46 = add_r(a3, splat(1u32 as u32));
					v49 = (((a0.wrapping_add(40u64).wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v51 = clt_r(v46, splat(v49 as u32));
					v52 = bic_r(v40, v51);
					v54 = bsl_r(v40, bsl_r(v52, splat(4294967295u32 as u32), v46), v34);
					v55 = orr_r(v33, v40);
					(v58, v59) = (v55, v54);
					break 'b9;
				} else {
					(v58, v59) = (v33, v34);
					break 'b9;
				}
			}
			v60 = bic_r(v35, v58);
			v61 = bsl_r(v60, splat(4294967295u32 as u32), v59);
			v44 = v61;
			break 'b8;
		} else {
			v44 = v34;
			break 'b8;
		}
	}
	return v44;
}

/// `due_to_merge`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef1722b9de22c34(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v2: R<1>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: u32;
	let mut v24: u32;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v29: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u64;
	let mut v36: u32;
	let mut v37: bool;
	'b4: {
		v2 = k;
		if ((a1 != 4294967295u32)) {
			(v12, v13, v14) = (a1, a2, 1u32);
			'l3: loop {
				v15 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v12);
				v17 = (((v15.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
				v19 = (((v15.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v20 = v17.wrapping_add(v19);
				if ((v13 <= v20.checked_div(2u32).unwrap_or(0))) {
					v24 = v14;
					break 'b4;
				} else {
					v29 = v13.wrapping_add(v20);
					v30 = v14.wrapping_add(1u32);
					v31 = (cx.fp as u64).wrapping_add(7424);
					ie476e0c9e6f69196(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a0, v12);
					v33 = (cx.fp as u64).wrapping_add(19456);
					core::ptr::copy((v33 as u64) as *const u8, (v31 as u64) as *mut u8, 80);
					v36 = (((v31.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v37 = any(&v2);
					if v37 {
						if ((v36 != 4294967295u32)) {
							(v12, v13, v14) = (v36, v29, v30);
							continue 'l3;
						} else {
							v24 = v30;
							break 'b4;
						}
					} else {
						v24 = v30;
						break 'b4;
					}
				}
			}
		} else {
			v24 = 1u32;
			break 'b4;
		}
	}
	return v24;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icef96f3409db49cc(cx: Cx) {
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
	i610988c4b0f9dea1(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `house_header_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf4342227be10cfb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v36: R<1>;
	let mut v82: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v86: u64;
	let mut v87: u64;
	let mut v89: u64;
	let mut v93: u64;
	let mut v94: u32;
	let mut v98: u32;
	let mut v102: u64;
	let mut v105: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v128: u32;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v144: R<1>;
	let mut v140: u32;
	let mut v142: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: bool;
	let mut v145: R<1>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v153: u32;
	let mut v159: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u32;
	let mut v165: u64;
	let mut v168: u32;
	let mut v169: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v176: u32;
	let mut v177: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v188: u32;
	let mut v189: u64;
	let mut v192: u32;
	let mut v193: u64;
	let mut v196: u32;
	let mut v197: u64;
	let mut v200: u32;
	let mut v201: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v208: u32;
	let mut v209: u64;
	let mut v212: u32;
	let mut v213: u64;
	let mut v216: u32;
	let mut v217: u64;
	let mut v220: u32;
	let mut v221: u64;
	let mut v224: u32;
	let mut v225: u64;
	let mut v228: u32;
	let mut v229: u64;
	let mut v232: u32;
	let mut v233: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v240: u32;
	let mut v241: u64;
	let mut v244: u32;
	let mut v245: u64;
	let mut v248: u32;
	let mut v249: u64;
	let mut v252: u32;
	let mut v253: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v260: u32;
	let mut v261: u64;
	let mut v264: u32;
	let mut v265: u64;
	let mut v268: u32;
	let mut v269: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v276: u32;
	let mut v277: u64;
	let mut v280: u32;
	let mut v281: u64;
	let mut v284: u32;
	let mut v285: u64;
	let mut v288: u32;
	let mut v289: u64;
	let mut v290: u32;
	let mut v291: u64;
	let mut v293: u64;
	v36 = k;
	v82 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v84 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3 as u64)) as *const u32).read_unaligned();
	v86 = (cx.fp as u64).wrapping_add(7936);
	v87 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v89 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v89 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	core::ptr::copy((v87 as u64) as *const u8, (v86 as u64) as *mut u8, 176);
	v93 = (((v87.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v94 = i46b0026be3ff77b2(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, a27);
	if ((v94 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v98 = ibd779f6dbb644542(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v36, a5, a3, v94);
			v102 = a1.wrapping_add((((v94.wrapping_mul(v82) as u64)).wrapping_mul(4u64)));
			v105 = a2.wrapping_add(((v94.wrapping_mul(v84) as u64)));
			v111 = ((v94.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v112 = a4.wrapping_add(v111);
			v113 = a5.wrapping_add(v111);
			v116 = add_r(splat(a27.wrapping_sub(v98).wrapping_mul(16u32) as u32), a28);
			v121 = (((v112.wrapping_add((((0u32.wrapping_add(v85) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v116, splat(v121 as u32));
			v123 = v122;
			v124 = bic_r(v36, v123);
			v125 = any(&v124);
			if v125 {
				'b8: {
					v128 = (((v113.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v129 = (v128 != 0u32);
					if v129 {
						v144 = splat(if v129 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v140 = (((v113.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v142 = bsl_r(v124, splat(if ((v140 != 0u32)) { u32::MAX } else { 0 }), splat(if v129 { u32::MAX } else { 0 }));
						v144 = v142;
						break 'b8;
					}
				}
				v145 = bsl_r(v124, v144, v122);
				v132 = v145;
				break 'b7;
			} else {
				v132 = v122;
				break 'b7;
			}
		}
		v133 = v132;
		v134 = and_r(v36, v133);
		v135 = bic_r(v36, v134);
		v136 = any(&v135);
		if v136 {
			v148 = (((v102.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v149 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v148);
			ib1f9efbc795e6d07(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v149, v105.wrapping_add(16u64), 16u32);
			v153 = (((v105.wrapping_add(144u64) as u64)) as *const u32).read_unaligned();
			if ((((v153.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
				v159 = v102.wrapping_add(8u64);
				v160 = (((v159 as u64)) as *const u32).read_unaligned();
				v161 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v160);
				(((v161.wrapping_add(344u64) as u64)) as *mut u32).write_unaligned(7u32);
				v164 = (((v159 as u64)) as *const u32).read_unaligned();
				v165 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v164);
				(((v165.wrapping_add(348u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
				v168 = (((v159 as u64)) as *const u32).read_unaligned();
				v169 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v168);
				(((v169.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(0u32);
				v172 = (((v159 as u64)) as *const u32).read_unaligned();
				v173 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v172);
				(((v173.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
				v176 = (((v159 as u64)) as *const u32).read_unaligned();
				v177 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v176);
				(((v177.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
				v180 = (((v159 as u64)) as *const u32).read_unaligned();
				v181 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v180);
				(((v181.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(0u32);
				v184 = (((v159 as u64)) as *const u32).read_unaligned();
				v185 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v184);
				(((v185.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
				v188 = (((v159 as u64)) as *const u32).read_unaligned();
				v189 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v188);
				(((v189.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
				v192 = (((v159 as u64)) as *const u32).read_unaligned();
				v193 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v192);
				(((v193.wrapping_add(376u64) as u64)) as *mut u32).write_unaligned(16843009u32);
				v196 = (((v159 as u64)) as *const u32).read_unaligned();
				v197 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v196);
				(((v197.wrapping_add(380u64) as u64)) as *mut u32).write_unaligned(65792u32);
				v200 = (((v159 as u64)) as *const u32).read_unaligned();
				v201 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v200);
				(((v201.wrapping_add(384u64) as u64)) as *mut u32).write_unaligned(0u32);
				v204 = (((v159 as u64)) as *const u32).read_unaligned();
				v205 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v204);
				(((v205.wrapping_add(388u64) as u64)) as *mut u32).write_unaligned(0u32);
				v208 = (((v159 as u64)) as *const u32).read_unaligned();
				v209 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v208);
				(((v209.wrapping_add(392u64) as u64)) as *mut u32).write_unaligned(50462976u32);
				v212 = (((v159 as u64)) as *const u32).read_unaligned();
				v213 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v212);
				(((v213.wrapping_add(396u64) as u64)) as *mut u32).write_unaligned(394500u32);
				v216 = (((v159 as u64)) as *const u32).read_unaligned();
				v217 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v216);
				(((v217.wrapping_add(400u64) as u64)) as *mut u32).write_unaligned(0u32);
				v220 = (((v159 as u64)) as *const u32).read_unaligned();
				v221 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v220);
				(((v221.wrapping_add(404u64) as u64)) as *mut u32).write_unaligned(0u32);
				v224 = (((v159 as u64)) as *const u32).read_unaligned();
				v225 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v224);
				(((v225.wrapping_add(408u64) as u64)) as *mut u32).write_unaligned(0u32);
				v228 = (((v159 as u64)) as *const u32).read_unaligned();
				v229 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v228);
				(((v229.wrapping_add(412u64) as u64)) as *mut u32).write_unaligned(0u32);
				v232 = (((v159 as u64)) as *const u32).read_unaligned();
				v233 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v232);
				(((v233.wrapping_add(416u64) as u64)) as *mut u32).write_unaligned(0u32);
				v236 = (((v159 as u64)) as *const u32).read_unaligned();
				v237 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v236);
				(((v237.wrapping_add(420u64) as u64)) as *mut u32).write_unaligned(0u32);
				v240 = (((v159 as u64)) as *const u32).read_unaligned();
				v241 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v240);
				(((v241.wrapping_add(424u64) as u64)) as *mut u32).write_unaligned(0u32);
				v244 = (((v159 as u64)) as *const u32).read_unaligned();
				v245 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v244);
				(((v245.wrapping_add(428u64) as u64)) as *mut u32).write_unaligned(0u32);
				v248 = (((v159 as u64)) as *const u32).read_unaligned();
				v249 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v248);
				(((v249.wrapping_add(432u64) as u64)) as *mut u32).write_unaligned(0u32);
				v252 = (((v159 as u64)) as *const u32).read_unaligned();
				v253 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v252);
				(((v253.wrapping_add(436u64) as u64)) as *mut u32).write_unaligned(0u32);
				v256 = (((v159 as u64)) as *const u32).read_unaligned();
				v257 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v256);
				(((v257.wrapping_add(440u64) as u64)) as *mut u32).write_unaligned(0u32);
				v260 = (((v159 as u64)) as *const u32).read_unaligned();
				v261 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v260);
				(((v261.wrapping_add(444u64) as u64)) as *mut u32).write_unaligned(0u32);
				v264 = (((v159 as u64)) as *const u32).read_unaligned();
				v265 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v264);
				(((v265.wrapping_add(448u64) as u64)) as *mut u32).write_unaligned(0u32);
				v268 = (((v159 as u64)) as *const u32).read_unaligned();
				v269 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v268);
				(((v269.wrapping_add(452u64) as u64)) as *mut u32).write_unaligned(0u32);
				v272 = (((v159 as u64)) as *const u32).read_unaligned();
				v273 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v272);
				(((v273.wrapping_add(456u64) as u64)) as *mut u32).write_unaligned(0u32);
				v276 = (((v159 as u64)) as *const u32).read_unaligned();
				v277 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v276);
				(((v277.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned(0u32);
				v280 = (((v159 as u64)) as *const u32).read_unaligned();
				v281 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v280);
				(((v281.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned(0u32);
				v284 = (((v159 as u64)) as *const u32).read_unaligned();
				v285 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v284);
				(((v285.wrapping_add(468u64) as u64)) as *mut u32).write_unaligned(0u32);
				v288 = (((v159 as u64)) as *const u32).read_unaligned();
				v289 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v86, v288);
				v290 = (((v159 as u64)) as *const u32).read_unaligned();
				v291 = i0c21385287542a36(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v93, v290);
				v293 = (((v291.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
				i329c01642d368504(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v135, v289, v293);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `rl_head`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf4b386c694f1739(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v11: u32;
	let mut v15: u64;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	'b5: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 1]);
		v11 = 0u32;
		v15 = (l64(a0)[first(&v0) & 15] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v21 = ceq_r(a2, splat(0u32 as u32));
				v24 = orr_r(v21, ceq_r(a2, splat(4u32 as u32)));
				v25 = and_r(v0, v24);
				v26 = any(&v25);
				if v26 {
					v38 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v25);
					(v41, v42) = (v25, v38);
					break 'b6;
				} else {
					(v41, v42) = (v5, splat(v11 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v0, v41);
			v44 = any(&v43);
			if v44 {
				'b11: {
					v47 = ceq_r(a2, splat(1u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v58 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v48);
						v59 = bsl_r(v48, v58, v42);
						v60 = orr_r(v41, v48);
						(v63, v64) = (v60, v59);
						break 'b11;
					} else {
						(v63, v64) = (v41, v42);
						break 'b11;
					}
				}
				v65 = bic_r(v43, v63);
				v66 = any(&v65);
				if v66 {
					'b16: {
						v69 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(a3.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
						v70 = and_r(v65, v69);
						v71 = bic_r(v65, v69);
						v72 = any(&v70);
						if v72 {
							v81 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v70);
							v84 = v81;
							break 'b16;
						} else {
							v84 = splat(v11 as u32);
							break 'b16;
						}
					}
					'b19: {
						v85 = any(&v71);
						if v85 {
							v93 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v71);
							v94 = bsl_r(v71, v93, v84);
							v97 = v94;
							break 'b19;
						} else {
							v97 = v84;
							break 'b19;
						}
					}
					v98 = bsl_r(v65, v97, v64);
					v30 = v98;
					break 'b5;
				} else {
					v30 = v64;
					break 'b5;
				}
			} else {
				v30 = v42;
				break 'b5;
			}
		} else {
			v28 = if76ff275e43a7095(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v15, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `k0_shape`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf5e18a8cff376ea(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v16: u32;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v48: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<2>;
	let mut v68: R<1>;
	let mut v73: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v94: R<2>;
	let mut v95: R<1>;
	let mut v98: R<1>;
	let mut v99: R<2>;
	let mut v100: R<1>;
	let mut v105: R<1>;
	let mut v107: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v152: R<1>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<1>;
	let mut v137: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v161: R<1>;
	let mut v162: u32;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v166: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v177: R<1>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: bool;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: bool;
	let mut v195: R<1>;
	let mut v196: R<2>;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<2>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: bool;
	let mut v200: R<1>;
	let mut v201: bool;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<1>;
	let mut v225: R<1>;
	let mut v230: R<1>;
	let mut v233: R<1>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<1>;
	let mut v329: R<1>;
	let mut v330: R<1>;
	let mut v331: R<2>;
	let mut v333: R<1>;
	let mut v335: R<1>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<1>;
	let mut v339: R<1>;
	let mut v340: R<1>;
	let mut v341: R<2>;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<1>;
	let mut v249: R<1>;
	let mut v252: R<1>;
	let mut v253: R<1>;
	let mut v254: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v360: R<1>;
	let mut v361: bool;
	let mut v266: R<1>;
	let mut v267: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v262: R<1>;
	let mut v263: bool;
	let mut v363: R<2>;
	let mut v364: R<2>;
	let mut v365: R<1>;
	let mut v368: R<1>;
	let mut v369: R<1>;
	let mut v370: R<1>;
	let mut v272: R<1>;
	let mut v273: R<1>;
	let mut v274: bool;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<1>;
	let mut v317: R<2>;
	let mut v318: R<2>;
	let mut v319: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v371: bool;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v376: R<1>;
	let mut v377: R<1>;
	let mut v378: bool;
	let mut v283: R<2>;
	let mut v288: R<1>;
	let mut v290: R<2>;
	let mut v293: R<2>;
	let mut v381: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v373: R<1>;
	let mut v295: R<1>;
	let mut v296: R<1>;
	let mut v297: bool;
	let mut v389: R<2>;
	let mut v390: R<2>;
	let mut v391: R<2>;
	let mut v392: R<1>;
	let mut v397: R<1>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v300: R<2>;
	let mut v305: R<1>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: bool;
	let mut v312: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: bool;
	let mut v418: R<1>;
	let mut v423: R<2>;
	let mut v424: R<2>;
	let mut v426: R<2>;
	let mut v431: R<1>;
	let mut v432: R<2>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v438: R<1>;
	let mut v440: R<2>;
	let mut v441: R<2>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: R<2>;
	let mut v445: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v16 = 0u32;
	v40 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v42, v43, v44, v45) = (v3, v40, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v46 = any(&v42);
			if v46 {
				v55 = cgt_r(v43, splat(0u32 as u32));
				v56 = and_r(v42, v55);
				v57 = any(&v56);
				if v57 {
					'b13: {
						v60 = add64(a0, splat64(272u64 as u64));
						v61 = lda_u64(v60, v56);
						v62 = add64(a0, splat64(280u64 as u64));
						v63 = lda_u32(v62, v56);
						v66 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v63, splat(1u32 as u32))));
						v67 = lda_u64(v60, v56);
						v68 = lda_u32(v62, v56);
						v73 = lda_u32(add64(v67, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v68)), R([vdupq_n_u32(0); 1]))), v56);
						v75 = add_r(v66, mul_r(splat(36u32 as u32), v73));
						v76 = sub_r(v43, splat(1u32 as u32));
						v77 = mul_r(splat(2u32 as u32), v76);
						v83 = lda_u32(add64(v61, cat_w(add_r(v75, mul_r(splat(4u32 as u32), add_r(v77, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v56);
						v85 = lda_u32(add64(a0, splat64(288u64 as u64)), v56);
						v87 = cne_r(v83, v85);
						v88 = and_r(v56, v87);
						v89 = orr_r(v44, v88);
						v90 = bic_r(v56, v89);
						v91 = any(&v90);
						if v91 {
							v94 = lda_u64(v60, v90);
							v95 = lda_u32(v62, v90);
							v98 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v95, splat(1u32 as u32))));
							v99 = lda_u64(v60, v90);
							v100 = lda_u32(v62, v90);
							v105 = lda_u32(add64(v99, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v100)), R([vdupq_n_u32(0); 1]))), v90);
							v107 = add_r(v98, mul_r(splat(36u32 as u32), v105));
							v113 = lda_u32(add64(v94, cat_w(add_r(v107, mul_r(splat(4u32 as u32), add_r(v77, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v90);
							v114 = i43564bab807be190(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v90, a0, v113);
							v115 = v114;
							v116 = and_r(v90, v115);
							v117 = bic_r(v90, v116);
							v118 = any(&v117);
							if v118 {
								v127 = lda_u64(add64(a0, splat64(24u64 as u64)), v117);
								v128 = add64(a0, splat64(8u64 as u64));
								v129 = lda_u64(v128, v117);
								v130 = add64(a0, splat64(40u64 as u64));
								v131 = lda_u64(v128, v117);
								v132 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v117, v129, v130, v131, v113);
								v137 = lda_u32(add64(v127, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v132)), R([vdupq_n_u32(0); 1]))), v117);
								v140 = ceq_r(and_r(v137, splat(65535u32 as u32)), splat(21u32 as u32));
								v141 = and_r(v117, v140);
								v142 = bsl_r(v141, v113, v45);
								v143 = orr_r(v89, v117);
								(v121, v122) = (v143, v142);
								break 'b13;
							} else {
								(v121, v122) = (v89, v45);
								break 'b13;
							}
						} else {
							(v121, v122) = (v89, v45);
							break 'b13;
						}
					}
					v123 = bic_r(v56, v121);
					v124 = any(&v123);
					if v124 {
						(v42, v43, v44, v45) = (v123, v76, v121, v122);
						continue 'l1;
					} else {
						v48 = v122;
						break 'b6;
					}
				} else {
					v48 = v45;
					break 'b6;
				}
			} else {
				v48 = v45;
				break 'b6;
			}
		}
		'b14: {
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = bic_r(v3, v50);
			v52 = any(&v51);
			if v52 {
				v148 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v51, a0, v48, 26u32);
				v149 = bsl_r(v51, v148, splat(4294967295u32 as u32));
				v152 = v149;
				break 'b14;
			} else {
				v152 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v154 = ceq_r(v152, splat(4294967295u32 as u32));
			v155 = and_r(v3, v154);
			v156 = any(&v155);
			if v156 {
				sta_u32(a3, v155, a2);
				(v161, v162) = (v155, 14u32);
				break 'b19;
			} else {
				(v161, v162) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v163 = bic_r(v3, v161);
			v164 = any(&v163);
			if v164 {
				v166 = fla((cx.fp as u64).wrapping_add(1536), 8);
				v167 = icf71eb1f40564d61(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v163, a0, v152, v166, a3);
				v169 = cne_r(v167, splat(4294967295u32 as u32));
				v170 = and_r(v163, v169);
				v171 = bsl_r(v170, v167, splat(v162 as u32));
				v172 = orr_r(v161, v170);
				v173 = bic_r(v163, v172);
				v174 = any(&v173);
				if v174 {
					v179 = add64(a0, splat64(8u64 as u64));
					v180 = lda_u64(v179, v173);
					v181 = add64(a0, splat64(40u64 as u64));
					v182 = lda_u64(v179, v173);
					v183 = i11c7a65a345bdbb8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v173, v180, v181, v182, a2);
					(v186, v187, v188, v189, v190, v191, v192) = (v173, v183, v172, v171, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v193 = any(&v186);
							if v193 {
								v204 = cne_r(v187, splat(4294967295u32 as u32));
								v205 = and_r(v186, v204);
								v206 = any(&v205);
								if v206 {
									'b35: {
										v209 = i1f80888bc75805c1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v205, a0, v187);
										v210 = ceq_r(v209, R([vdupq_n_u32(0); 1]));
										v211 = v210;
										v212 = bic_r(v205, v211);
										v213 = any(&v212);
										if v213 {
											v217 = lda_u64(add64(a0, splat64(24u64 as u64)), v212);
											v218 = lda_u64(v179, v212);
											v219 = lda_u64(v179, v212);
											v220 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v212, v218, v181, v219, v187);
											v225 = lda_u32(add64(v217, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v220)), R([vdupq_n_u32(0); 1]))), v212);
											v230 = bsl_r(v212, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v225, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v210);
											v233 = v230;
											break 'b35;
										} else {
											v233 = v210;
											break 'b35;
										}
									}
									'b43: {
										v234 = v233;
										v235 = and_r(v205, v234);
										v236 = bic_r(v205, v235);
										v237 = bic_r(v236, v188);
										v238 = any(&v237);
										if v238 {
											'b46: {
												v241 = lda_u64(add64(a0, splat64(24u64 as u64)), v237);
												v242 = lda_u64(v179, v237);
												v243 = lda_u64(v179, v237);
												v244 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v237, v242, v181, v243, v187);
												v249 = lda_u32(add64(v241, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 1]))), v237);
												v252 = cne_r(and_r(v249, splat(65535u32 as u32)), splat(41u32 as u32));
												v253 = and_r(v237, v252);
												v254 = any(&v253);
												if v254 {
													sta_u32(a3, v253, a2);
													v266 = bsl_r(v253, splat(15u32 as u32), v189);
													v267 = orr_r(v188, v253);
													(v270, v271) = (v267, v266);
													break 'b46;
												} else {
													(v270, v271) = (v188, v189);
													break 'b46;
												}
											}
											v272 = bic_r(v237, v235);
											v273 = bic_r(v272, v270);
											v274 = any(&v273);
											if v274 {
												'b59: {
													v277 = ceq_r(v190, splat(0u32 as u32));
													v278 = and_r(v273, v277);
													v279 = any(&v278);
													if v279 {
														v283 = lda_u64(add64(a0, splat64(16u64 as u64)), v278);
														v288 = lda_u32(add64(v283, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v278);
														v290 = bsl_w(v278, cat_w(v288, R([vdupq_n_u32(0); 1])), v191);
														v293 = v290;
														break 'b59;
													} else {
														v293 = v191;
														break 'b59;
													}
												}
												'b65: {
													v295 = ceq_r(v190, splat(1u32 as u32));
													v296 = and_r(v273, v295);
													v297 = any(&v296);
													if v297 {
														v300 = lda_u64(add64(a0, splat64(16u64 as u64)), v296);
														v305 = lda_u32(add64(v300, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v187)), R([vdupq_n_u32(0); 1]))), v296);
														v307 = bsl_w(v296, cat_w(v305, R([vdupq_n_u32(0); 1])), v192);
														v310 = v307;
														break 'b65;
													} else {
														v310 = v192;
														break 'b65;
													}
												}
												v312 = bsl_r(v273, add_r(v190, splat(1u32 as u32)), v190);
												(v257, v258, v259, v260, v261) = (v270, v271, v312, v293, v310);
												break 'b43;
											} else {
												(v257, v258, v259, v260, v261) = (v270, v271, v190, v191, v192);
												break 'b43;
											}
										} else {
											(v257, v258, v259, v260, v261) = (v188, v189, v190, v191, v192);
											break 'b43;
										}
									}
									v262 = bic_r(v205, v257);
									v263 = any(&v262);
									if v263 {
										v314 = lda_u64(v179, v262);
										v315 = lda_u64(v179, v262);
										v316 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v262, v314, v181, v315, v187);
										v317 = lda_u64(v179, v262);
										v318 = lda_u64(v179, v262);
										v319 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v262, v317, v181, v318, a2);
										v321 = clt_r(v316, v319);
										v322 = bic_r(v262, v321);
										v323 = bsl_r(v322, splat(4294967295u32 as u32), v316);
										(v186, v187, v188, v189, v190, v191, v192) = (v262, v323, v257, v258, v259, v260, v261);
										continue 'l25;
									} else {
										(v195, v196, v197, v198, v199) = (v257, v261, v259, v258, v260);
										break 'b30;
									}
								} else {
									(v195, v196, v197, v198, v199) = (v188, v192, v190, v189, v191);
									break 'b30;
								}
							} else {
								(v195, v196, v197, v198, v199) = (v188, v192, v190, v189, v191);
								break 'b30;
							}
						}
						v200 = bic_r(v173, v195);
						v201 = any(&v200);
						if v201 {
							'b40: {
								v326 = add64(a0, splat64(232u64 as u64));
								v327 = lda_u64(v326, v200);
								v328 = eq64(v196, v327);
								v329 = v328;
								v330 = and_r(v200, v329);
								v331 = lda_u64(v326, v330);
								v333 = and_r(v328, ne64(v331, splat64((0i64 as i64) as u64)));
								v335 = and_r(v333, ceq_r(v197, splat(3u32 as u32)));
								v336 = add64(a0, splat64(240u64 as u64));
								v337 = lda_u64(v336, v200);
								v338 = eq64(v196, v337);
								v339 = v338;
								v340 = and_r(v200, v339);
								v341 = lda_u64(v336, v340);
								v343 = and_r(v338, ne64(v341, splat64((0i64 as i64) as u64)));
								v344 = clt_r(v197, splat(3u32 as u32));
								v348 = orr_r(v344, ceq_r(orr_r(v335, v343), R([vdupq_n_u32(0); 1])));
								v349 = and_r(v200, v348);
								v350 = any(&v349);
								if v350 {
									sta_u32(a3, v349, a2);
									v354 = bsl_r(v349, splat(15u32 as u32), v198);
									v355 = orr_r(v195, v349);
									(v358, v359) = (v355, v354);
									break 'b40;
								} else {
									(v358, v359) = (v195, v198);
									break 'b40;
								}
							}
							v360 = bic_r(v200, v358);
							v361 = any(&v360);
							if v361 {
								v363 = lda_u64(v179, v360);
								v364 = lda_u64(v179, v360);
								v365 = i11c7a65a345bdbb8(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v360, v363, v181, v364, a2);
								(v368, v369, v370) = (v360, v365, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v371 = any(&v368);
										if v371 {
											v376 = cne_r(v369, splat(4294967295u32 as u32));
											v377 = and_r(v368, v376);
											v378 = any(&v377);
											if v378 {
												'b64: {
													v381 = i1f80888bc75805c1(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v377, a0, v369);
													v382 = ceq_r(v381, R([vdupq_n_u32(0); 1]));
													v383 = v382;
													v384 = bic_r(v377, v383);
													v385 = any(&v384);
													if v385 {
														v389 = lda_u64(add64(a0, splat64(24u64 as u64)), v384);
														v390 = lda_u64(v179, v384);
														v391 = lda_u64(v179, v384);
														v392 = i4c7e7695d96a9aec(Cx { fp: cx.fp.wrapping_add(6144), ..cx }, v384, v390, v181, v391, v369);
														v397 = lda_u32(add64(v389, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v392)), R([vdupq_n_u32(0); 1]))), v384);
														v402 = bsl_r(v384, cne_r(R(core::array::from_fn(|r| vshlq_u32(and_r(v397, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(12u32 as u32)), v382);
														v405 = v402;
														break 'b64;
													} else {
														v405 = v382;
														break 'b64;
													}
												}
												'b70: {
													v406 = v405;
													v407 = and_r(v377, v406);
													v408 = bic_r(v377, v407);
													v409 = bic_r(v408, v358);
													v410 = any(&v409);
													if v410 {
														'b71: {
															v413 = cge_r(v370, splat(2u32 as u32));
															v414 = and_r(v409, v413);
															v415 = any(&v414);
															if v415 {
																v423 = lda_u64(add64(a0, splat64(176u64 as u64)), v414);
																v424 = ld64n((cx.fp as u64).wrapping_add(1536) as u64);
																v426 = lda_u64(add64(a0, splat64(16u64 as u64)), v414);
																v431 = lda_u32(add64(v426, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v369)), R([vdupq_n_u32(0); 1]))), v414);
																v432 = cat_w(v431, R([vdupq_n_u32(0); 1]));
																i397f77a5a1bfdbe7(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v414, a1, 8u32, v423, v424, v199, v196, v432, cat_w(a2, R([vdupq_n_u32(0); 1])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v438 = bsl_r(v409, add_r(v370, splat(1u32 as u32)), v370);
														v418 = v438;
														break 'b70;
													} else {
														v418 = v370;
														break 'b70;
													}
												}
												v419 = bic_r(v377, v358);
												v420 = any(&v419);
												if v420 {
													v440 = lda_u64(v179, v419);
													v441 = lda_u64(v179, v419);
													v442 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v419, v440, v181, v441, v369);
													v443 = lda_u64(v179, v419);
													v444 = lda_u64(v179, v419);
													v445 = i97979435d9041535(Cx { fp: cx.fp.wrapping_add(5632), ..cx }, v419, v443, v181, v444, a2);
													v447 = clt_r(v442, v445);
													v448 = bic_r(v419, v447);
													v449 = bsl_r(v448, splat(4294967295u32 as u32), v442);
													(v368, v369, v370) = (v419, v449, v418);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v373 = bsl_r(v360, splat(4294967295u32 as u32), v359);
									v177 = v373;
									break 'b24;
								}
							} else {
								v177 = v359;
								break 'b24;
							}
						} else {
							v177 = v198;
							break 'b24;
						}
					}
				} else {
					v177 = v171;
					break 'b24;
				}
			} else {
				v177 = splat(v162 as u32);
				break 'b24;
			}
		}
		return v177;
	}
}

/// `k0_relation`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf71eb1f40564d61(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>, a3: R<2>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: R<1>;
	let mut v9: u32;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v28: R<2>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v39: R<1>;
	'b3: {
		v0 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v9 = 0u32;
		v13 = ie395b7b85736f80a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v0, a0, a1, 7u32);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = and_r(v0, v15);
		v17 = any(&v16);
		if v17 {
			sta_u32(a3, v16, a1);
			(v22, v23) = (v16, 3u32);
			break 'b3;
		} else {
			(v22, v23) = (v7, v9);
			break 'b3;
		}
	}
	'b6: {
		v24 = bic_r(v0, v22);
		v25 = any(&v24);
		if v25 {
			v28 = lda_u64(add64(a0, splat64(16u64 as u64)), v24);
			v33 = lda_u32(add64(v28, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), v13)), R([vdupq_n_u32(0); 1]))), v24);
			sta_u64(a2, v24, cat_w(v33, R([vdupq_n_u32(0); 1])));
			v36 = bsl_r(v24, splat(4294967295u32 as u32), splat(v23 as u32));
			v39 = v36;
			break 'b6;
		} else {
			v39 = splat(v23 as u32);
			break 'b6;
		}
	}
	return v39;
}

/// `ukl_tg_min`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icf7e59d117a7c558(cx: Cx, k: R<1>, a0: R<1>, a1: R<1>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<1>;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v23: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v38: R<1>;
	let mut v50: R<2>;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v58: R<1>;
	let mut v39: u32;
	let mut v61: R<1>;
	'b3: {
		v0 = k;
		v10 = and_r(a1, splat(15));
		v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-4))));
		v12 = a2.checked_div(16u32).unwrap_or(0);
		if ((v12 <= 1u32)) {
			v15 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
			v23 = v15;
			break 'b3;
		} else {
			'b6: {
				v17 = { let v = words1(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v19 = ceq_r(v10, splat(0u32 as u32));
				v20 = and_r(v0, v19);
				v21 = any(&v20);
				if v21 {
					{ let i = words1(v11); stj_u32(v20, splat(v17 as u32), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v33, v34, v35) = (v0, v10, splat(4294967295u32 as u32));
			'l7: loop {
				'b12: {
					v36 = any(&v33);
					if v36 {
						v43 = clt_r(v34, splat(v12 as u32));
						v44 = and_r(v33, v43);
						v45 = any(&v44);
						if v45 {
							v50 = add64(splat64(a3 as u64), mul64(cat_w(v34, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v51 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v44, v34), 4);
							v53 = clt_r(v51, v35);
							v54 = and_r(v44, v53);
							v55 = bic_r(v44, v53);
							v56 = ld_u32(base_on(&v54, 0u64.wrapping_add((a3 as u64))), ix_on(v54, v34), 4);
							v58 = bsl_r(v44, bsl_r(v55, v35, v56), v35);
							if v45 {
								v61 = add_r(v34, splat(16u32 as u32));
								(v33, v34, v35) = (v44, v61, v58);
								continue 'l7;
							} else {
								v38 = v58;
								break 'b12;
							}
						} else {
							v38 = v35;
							break 'b12;
						}
					} else {
						v38 = v35;
						break 'b12;
					}
				}
				v39 = { let v = words1(v38); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..16 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.min(x), None => x }); } } r.unwrap_or(0u32) };
				v23 = v39;
				break 'b3;
			}
		}
	}
	return v23;
}

/// `wave_retract_write_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icfc14175e4a06afb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v8: R<1>;
	let mut v60: u64;
	let mut v61: u64;
	let mut v63: u64;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: bool;
	let mut v73: u32;
	let mut v74: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<2>;
	let mut v89: R<1>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v118: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: R<2>;
	let mut v135: R<1>;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: bool;
	let mut v162: R<2>;
	let mut v163: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v176: R<1>;
	let mut v182: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v208: bool;
	let mut v215: R<1>;
	let mut v216: R<2>;
	let mut v219: R<1>;
	let mut v220: u32;
	let mut v221: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v233: R<2>;
	let mut v234: u32;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: bool;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v241: R<2>;
	let mut v243: u64;
	let mut v280: u32;
	let mut v282: R<2>;
	let mut v287: R<2>;
	let mut v288: i32;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: bool;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: bool;
	let mut v298: R<2>;
	let mut v255: R<1>;
	let mut v256: R<1>;
	let mut v257: bool;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: R<1>;
	let mut v312: R<1>;
	let mut v313: bool;
	let mut v260: R<1>;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v268: R<1>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: R<1>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: u64;
	let mut v322: R<1>;
	let mut v323: R<1>;
	let mut v324: u64;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v275: R<1>;
	let mut v276: bool;
	let mut v332: u64;
	let mut v333: u32;
	let mut v334: u32;
	let mut v336: R<2>;
	let mut v339: u64;
	let mut v340: u32;
	let mut v341: u32;
	let mut v343: u64;
	let mut v347: R<1>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<1>;
	let mut v351: R<1>;
	let mut v355: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v361: R<1>;
	let mut v362: R<2>;
	let mut v364: R<1>;
	v8 = k;
	v60 = (cx.fp as u64).wrapping_add(7936);
	v61 = (cx.fp as u64).wrapping_add(13568);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v63 = (cx.fp as u64).wrapping_add(49152);
	core::ptr::copy((v63 as u64) as *const u8, (v61 as u64) as *mut u8, 176);
	core::ptr::copy((v61 as u64) as *const u8, (v60 as u64) as *mut u8, 176);
	v66 = i7ba4b6e0ce22ac45(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v8, a5, a3, a27);
	v68 = ceq_r(v66, splat(4294967295u32 as u32));
	v69 = and_r(v8, v68);
	v70 = bic_r(v8, v69);
	v71 = any(&v70);
	if v71 {
		'b5: {
			v73 = (words1(v66)[first(&v70) & 15] as u32);
			v74 = if1262ca77a0d9f08(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v70, a5, a3, v73);
			v76 = lda_u32(add64(a3, splat64(12u64 as u64)), v70);
			v77 = mul_r(v66, v76);
			v80 = add64(splat64(a1 as u64), mul64(cat_w(v77, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
			v82 = lda_u32(add64(a3, splat64(16u64 as u64)), v70);
			v83 = mul_r(v66, v82);
			v85 = add64(splat64(a2 as u64), cat_w(v83, R([vdupq_n_u32(0); 1])));
			v89 = mul_r(v66, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32));
			v91 = mul64(cat_w(v89, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
			v92 = add64(splat64(a4 as u64), v91);
			v93 = add64(splat64(a5 as u64), v91);
			v96 = add_r(mul_r(sub_r(splat(a27 as u32), v74), splat(16u32 as u32)), a28);
			v97 = lda_u32(a3, v70);
			v102 = lda_u32(add64(v92, mul64(cat_w(add_r(splat(0u32 as u32), v97), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v70);
			v103 = cge_r(v96, v102);
			v104 = v103;
			v105 = bic_r(v70, v104);
			v106 = any(&v105);
			if v106 {
				v110 = ld_u32((0u64.wrapping_add((a5 as u64)).wrapping_add(360u64)) as *const u8, ix_on(v105, v89), 4);
				v111 = cne_r(v110, splat(0u32 as u32));
				v112 = v111;
				v113 = bic_r(v105, v112);
				v115 = ld_u32(base_on(&v113, 0u64.wrapping_add((a5 as u64)).wrapping_add(364u64)), ix_on(v113, v89), 4);
				v118 = bsl_r(v105, orr_r(v111, cne_r(v115, splat(0u32 as u32))), v103);
				v121 = v118;
				break 'b5;
			} else {
				v121 = v103;
				break 'b5;
			}
		}
		v122 = v121;
		v123 = and_r(v70, v122);
		v124 = orr_r(v69, v123);
		v125 = bic_r(v70, v124);
		v126 = any(&v125);
		if v126 {
			v129 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(0u64)) as *const u8, ix_on(v125, v77), 4);
			v130 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v60, v129);
			v132 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v125, v77), 4);
			v133 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v60, v132);
			v135 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(12u64)) as *const u8, ix_on(v125, v83), 1);
			v137 = ld_u32((0u64.wrapping_add((a2 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v125, v83), 1);
			v138 = (words1(v135)[first(&v125) & 15] as u32);
			v139 = (words1(v137)[first(&v125) & 15] as u32);
			v140 = i329e58e02a050a24(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v125, v130, v133, v96, v138, v139);
			v141 = mul_r(splat(8u32 as u32), v96);
			v147 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v125);
			v148 = ceq_r(v140, splat(4294967295u32 as u32));
			v151 = orr_r(v148, ceq_r(v147, splat(268435455u32 as u32)));
			v152 = and_r(v125, v151);
			v153 = orr_r(v124, v152);
			v154 = bic_r(v125, v153);
			v155 = any(&v154);
			if v155 {
				v162 = add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(5u32 as u32)))), R([vdupq_n_u32(0); 1])));
				v163 = lda_u32(v162, v154);
				v169 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v170 = mul_r(splat(8u32 as u32), v169);
				v176 = lda_u32(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v182 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v188 = lda_u32(add64(v130, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v170, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v154);
				v189 = cne_r(v163, splat(6u32 as u32));
				v190 = ceq_r(v163, splat(6u32 as u32));
				v191 = ceq_r(v163, splat(7u32 as u32));
				v192 = orr_r(v190, v191);
				v193 = v191;
				v194 = and_r(v154, v193);
				v195 = bic_r(v154, v193);
				v201 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(6u32 as u32)))), R([vdupq_n_u32(0); 1]))), v194);
				v202 = bsl_r(v195, v147, v201);
				v204 = ceq_r(v202, splat(268435455u32 as u32));
				v205 = and_r(v154, v204);
				v206 = orr_r(v153, v205);
				v207 = bic_r(v154, v206);
				v208 = any(&v207);
				if v208 {
					v215 = lda_u32(add64(v80, mul64(cat_w(add_r(splat(2u32 as u32), v140), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v207);
					v216 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v207, v60, v215);
					(v219, v220) = (v207, 0u32);
					'l12: loop {
						'b17: {
							v221 = any(&v219);
							if v221 {
								v228 = clt_r(splat(v220 as u32), v188);
								v229 = and_r(v219, v228);
								v230 = any(&v229);
								if v230 {
									'b22: {
										v233 = idc32a63bafe44b84(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v229, v60, v176, v182, v220);
										v234 = v220.wrapping_add(1u32);
										v236 = clt_r(splat(v234 as u32), v188);
										v237 = and_r(v229, v236);
										v238 = any(&v237);
										if v238 {
											v241 = fla((cx.fp as u64).wrapping_add(23808), 128);
											v243 = ((v220 as u64)).wrapping_mul(8u64);
											{ let i = words1(iota(0)); stj_u64(v237, v233, |j| (((cx.fp as u64).wrapping_add(23808).wrapping_add((v243 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
											break 'b22;
										} else {
											break 'b22;
										}
									}
									'b28: {
										v248 = v189;
										v249 = and_r(v229, v248);
										v250 = any(&v249);
										if v250 {
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v249, v216, v147, splat(v220 as u32), v233);
											break 'b28;
										} else {
											break 'b28;
										}
									}
									'b34: {
										v255 = v192;
										v256 = and_r(v229, v255);
										v257 = any(&v256);
										if v257 {
											v260 = ceq_r(splat(v234 as u32), v188);
											v261 = and_r(v256, v260);
											v262 = bic_r(v256, v260);
											v268 = lda_u32(add64(v133, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v141, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v261);
											iacd89418600048fe(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v256, v216, v202, splat(v220 as u32), bsl_w(v262, v233, cat_w(sub_r(splat(4294967295u32 as u32), v268), R([vdupq_n_u32(0); 1]))));
											break 'b34;
										} else {
											break 'b34;
										}
									}
									v275 = bic_r(v229, v206);
									v276 = any(&v275);
									if v276 {
										(v219, v220) = (v275, v234);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						'b23: {
							v223 = v189;
							v224 = and_r(v207, v223);
							v225 = any(&v224);
							if v225 {
								v280 = ((-1i64 as i32) as u32);
								v282 = lda_u64(add64(v216, splat64(600u64 as u64)), v224);
								v287 = add64(v216, add64(v282, cat_w(mul_r(splat(4u32 as u32), v147), R([vdupq_n_u32(0); 1]))));
								v288 = (v280 as i32);
								sta_u32(v287, v224, splat(v288 as u32));
								i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v224, v216, v147, splat(v288 as u32));
								break 'b23;
							} else {
								break 'b23;
							}
						}
						'b29: {
							v293 = v192;
							v294 = and_r(v207, v293);
							v295 = any(&v294);
							if v295 {
								v298 = lda_u64(add64(v216, splat64(600u64 as u64)), v294);
								sta_u32(add64(v216, add64(v298, cat_w(mul_r(splat(4u32 as u32), v202), R([vdupq_n_u32(0); 1])))), v294, splat((1i64 as i32) as u32));
								i2fc7c8a74da78389(Cx { fp: cx.fp.wrapping_add(33792), ..cx }, v294, v216, v202, splat((1i64 as i32) as u32));
								break 'b29;
							} else {
								break 'b29;
							}
						}
						v309 = cne_r(v137, splat(4u32 as u32));
						v310 = and_r(v207, v309);
						v311 = orr_r(v206, v310);
						v312 = bic_r(v207, v311);
						v313 = any(&v312);
						if v313 {
							'b39: {
								v315 = fla((cx.fp as u64).wrapping_add(27904), 56);
								v316 = add64(v80, splat64(40u64 as u64));
								v317 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v312, v77), 4);
								v318 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v60, v317);
								v319 = fla((cx.fp as u64).wrapping_add(29696), 56);
								v320 = (l64(v133)[first(&v312) & 15] as u64);
								v322 = eq64(v133, splat64(v320 as u64));
								v323 = bic_r(v312, v322);
								v324 = (l64(v318)[first(&v312) & 15] as u64);
								v326 = eq64(v318, splat64(v324 as u64));
								v327 = bic_r(v312, v326);
								v328 = orr_r(v323, v327);
								v329 = any(&v328);
								if v329 {
									v332 = (l64(v80)[first(&v312) & 15] as u64);
									v333 = (words1(v135)[first(&v312) & 15] as u32);
									v334 = (words1(v137)[first(&v312) & 15] as u32);
									i0c55db8ec0da99a8(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v332, v133, v318, 2u32, v333, v334, splat64(0u64 as u64));
									v336 = fla((cx.fp as u64).wrapping_add(35840), 56);
									cpyb((cx.fp as u64).wrapping_add(29696), (cx.fp as u64).wrapping_add(35840), &v312, 56);
									break 'b39;
								} else {
									v339 = (l64(v80)[first(&v312) & 15] as u64);
									v340 = (words1(v135)[first(&v312) & 15] as u32);
									v341 = (words1(v137)[first(&v312) & 15] as u32);
									idaa67baeb7248e54(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v339, v320, v324, 2u32, v340, v341, 0u64);
									v343 = (cx.fp as u64).wrapping_add(35840);
									cpy(at((cx.fp as u64).wrapping_add(29696), iota(0), 56), [(v343 as u64); 16], &v312, 56);
									break 'b39;
								}
							}
							cpyb((cx.fp as u64).wrapping_add(27904), (cx.fp as u64).wrapping_add(29696), &v312, 56);
							v347 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v312, v77), 4);
							v348 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, v60, v347);
							v349 = fla((cx.fp as u64).wrapping_add(23808), 128);
							v350 = sub_r(v188, splat(1u32 as u32));
							v351 = R(core::array::from_fn(|r| vshlq_u32(v140.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
							i1365cfd7fc4425ea(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v312, splat64(v60 as u64), v130, v315, v348, v140, v349, v350, splat(if true { u32::MAX } else { 0 }), orr_r(v351, add_r(v202, splat(1u32 as u32))));
							v355 = bic_r(v312, v293);
							sta_u32(v162, v312, bsl_r(v355, splat(3u32 as u32), splat(4u32 as u32)));
							v358 = and_r(v312, v293);
							v359 = any(&v358);
							if v359 {
								v361 = ld_u32((0u64.wrapping_add((a1 as u64)).wrapping_add(40u64)) as *const u8, ix_on(v358, v77), 4);
								v362 = i0d3b0546cbf0df77(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v358, v60, v361);
								v364 = lda_u32(add64(v133, splat64(360u64 as u64)), v358);
								i839150ee747cbbc7(Cx { fp: cx.fp.wrapping_add(32256), ..cx }, v358, v362, v364, v140, v216, v202);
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
	} else {
		return ;
	}
}

/// `wv_run_walk`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id0209dee87a32c8b(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v70: R<1>;
	let mut v71: R<2>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<2>;
	let mut v78: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v100: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v129: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v159: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v186: R<1>;
	let mut v190: R<1>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	'b5: {
		v3 = k;
		v23 = add64(a0, splat64(208u64 as u64));
		v24 = fla((cx.fp as u64).wrapping_add(13824), 56);
		cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v3, 56);
		v26 = fla((cx.fp as u64).wrapping_add(13876), 56);
		v27 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
		v28 = ceq_r(v27, splat(2u32 as u32));
		v29 = v28;
		v30 = and_r(v3, v29);
		v31 = fla((cx.fp as u64).wrapping_add(13868), 56);
		v32 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
		v34 = and_r(v28, ceq_r(v32, splat(1u32 as u32)));
		v35 = v34;
		v36 = and_r(v3, v35);
		v37 = fla((cx.fp as u64).wrapping_add(13864), 56);
		v38 = ld_u32(((cx.fp as u64).wrapping_add(13864)) as *const u8, iota(0), 56);
		v41 = and_r(v34, cne_r(v38, splat(0u32 as u32)));
		v42 = and_r(v3, v41);
		v43 = bic_r(v3, v42);
		v44 = any(&v43);
		if v44 {
			v46 = fla((cx.fp as u64).wrapping_add(10752), 4);
			{ let i = words1(iota(0)); stj_u32(v43, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(10752)).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
			v48 = i9af4b02fe48cab70(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v43, a0, a1, a2, v46);
			v50 = ceq_r(v48, splat(4294967295u32 as u32));
			v51 = and_r(v43, v50);
			v52 = orr_r(v42, v51);
			v53 = bic_r(v43, v52);
			v54 = any(&v53);
			if v54 {
				v60 = lda_u64(add64(a0, splat64(224u64 as u64)), v53);
				v61 = fla((cx.fp as u64).wrapping_add(19456), 56);
				cpy(at((cx.fp as u64).wrapping_add(19456), iota(0), 56), l64(v23), &v53, 56);
				v63 = ld_u64(((cx.fp as u64).wrapping_add(19456)) as *const u8, iota(0), 56);
				v64 = fla((cx.fp as u64).wrapping_add(19488), 56);
				v65 = ld_u32(((cx.fp as u64).wrapping_add(19488)) as *const u8, iota(0), 56);
				v70 = lda_u32(add64(v63, mul64(cat_w(add_r(v65, a2), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v53);
				v71 = idadf84a92e250d3b(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v53, a0, v70);
				v73 = lda_u32(add64(v71, splat64(344u64 as u64)), v53);
				v74 = sub_r(v73, splat(1u32 as u32));
				v75 = i9735e93a7e73f567(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v53, a0);
				v78 = lda_u32(add64(v60, cat_w(v48, R([vdupq_n_u32(0); 1]))), v53);
				(v81, v82, v83, v84, v85) = (v53, v78, v52, a6, a6);
				'l6: loop {
					'b11: {
						v86 = any(&v81);
						if v86 {
							v95 = cne_r(v82, splat(0u32 as u32));
							v96 = and_r(v81, v95);
							v97 = any(&v96);
							if v97 {
								'b16: {
									v100 = sub_r(v82, splat(1u32 as u32));
									v101 = i0b94128e0dc9d441(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v96, a0, a1, v71, v100);
									v102 = v101;
									v103 = and_r(v96, v102);
									v104 = any(&v103);
									if v104 {
										v108 = ne64(v75, splat64(0u64 as u64));
										v109 = and_r(v103, v108);
										v110 = any(&v109);
										if v110 {
											{ let a = l64(add64(v75, splat64(4u64 as u64))); let xs = words1(splat(1u32 as u32)); let ys = [0; 16]; let b = bits(&v109); let mut o = [0; 16]; for j in 0..16 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).fetch_add((xs[j] as u32), Relaxed) as _; } } regs1(o) };
											break 'b16;
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
								'b21: {
									v114 = lda_u64(add64(v71, splat64(600u64 as u64)), v96);
									v115 = mul_r(splat(4u32 as u32), v100);
									v120 = lda_u32(add64(v71, add64(v114, cat_w(v115, R([vdupq_n_u32(0); 1])))), v96);
									v122 = R(core::array::from_fn(|r| vcleq_s32(vreinterpretq_s32_u32(v120.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									v123 = and_r(v96, v122);
									v124 = bic_r(v96, v123);
									v125 = bic_r(v124, v83);
									v126 = any(&v125);
									if v126 {
										'b22: {
											cpy(at((cx.fp as u64).wrapping_add(13824), iota(0), 56), l64(v23), &v125, 56);
											v133 = ld_u32(((cx.fp as u64).wrapping_add(13876)) as *const u8, iota(0), 56);
											v134 = ceq_r(v133, splat(4u32 as u32));
											v135 = v134;
											v136 = and_r(v125, v135);
											v137 = ld_u32(((cx.fp as u64).wrapping_add(13868)) as *const u8, iota(0), 56);
											v139 = and_r(v134, ceq_r(v137, splat(1u32 as u32)));
											v140 = v139;
											v141 = and_r(v125, v140);
											v142 = any(&v141);
											if v142 {
												v151 = i83065181902e7d68(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v141, v71, v100, v74);
												v153 = lda_u32(add64(a0, splat64(256u64 as u64)), v141);
												v156 = bsl_r(v141, lt64s(cat_w(v153, R([vdupq_n_u32(0); 1])), v151), v139);
												v159 = v156;
												break 'b22;
											} else {
												v159 = v139;
												break 'b22;
											}
										}
										v160 = v159;
										v161 = and_r(v125, v160);
										v162 = orr_r(v123, v161);
										v163 = bic_r(v125, v162);
										v164 = bic_r(v163, v83);
										v165 = any(&v164);
										if v165 {
											v167 = i756d1a6f8b625952(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v164, a0, a1, v71, v100);
											v169 = ceq_r(v167, R([vdupq_n_u32(0); 1]));
											v170 = and_r(v164, v169);
											v171 = orr_r(v162, v170);
											v172 = bic_r(v164, v171);
											v173 = bic_r(v172, v83);
											v174 = any(&v173);
											if v174 {
												v178 = ib11983535d72b011(Cx { fp: cx.fp.wrapping_add(13824), ..cx }, v173, a0, a1, orr_r(v100, splat(2147483648u32 as u32)), splat((1i64 as i32) as u32), a4, a5, v84);
												v179 = bsl_r(v173, v178, v84);
												if a3 {
													v182 = bsl_r(v173, v178, v85);
													v183 = orr_r(v83, v173);
													(v145, v146, v147) = (v183, v179, v182);
													break 'b21;
												} else {
													(v145, v146, v147) = (v83, v179, v85);
													break 'b21;
												}
											} else {
												(v145, v146, v147) = (v83, v84, v85);
												break 'b21;
											}
										} else {
											(v145, v146, v147) = (v83, v84, v85);
											break 'b21;
										}
									} else {
										(v145, v146, v147) = (v83, v84, v85);
										break 'b21;
									}
								}
								v148 = bic_r(v96, v145);
								v149 = any(&v148);
								if v149 {
									v186 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(10752)) as *const u32).add(16 * r))));
									v190 = lda_u32(add64(v60, cat_w(add_r(v186, v115), R([vdupq_n_u32(0); 1]))), v148);
									(v81, v82, v83, v84, v85) = (v148, v190, v145, v146, v147);
									continue 'l6;
								} else {
									(v88, v89, v90) = (v145, v146, v147);
									break 'b11;
								}
							} else {
								(v88, v89, v90) = (v83, v84, v85);
								break 'b11;
							}
						} else {
							(v88, v89, v90) = (v83, v84, v85);
							break 'b11;
						}
					}
					v91 = bic_r(v53, v88);
					v92 = bsl_r(v91, v89, v90);
					v57 = v92;
					break 'b5;
				}
			} else {
				v57 = a6;
				break 'b5;
			}
		} else {
			v57 = a6;
			break 'b5;
		}
	}
	return v57;
}

/// `merge_seal`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id04e8cdccd22b8d6(cx: Cx) {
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
	i539114056a359242(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `k0_pass_docs_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id06ede9a6dae969f(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v7: R<1>;
	let mut v42: u32;
	let mut v43: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v51: u64;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: bool;
	let mut v63: R<2>;
	let mut v65: u64;
	let mut v66: u64;
	let mut v79: u32;
	let mut v85: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v103: u32;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v118: R<1>;
	let mut v114: u32;
	let mut v116: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v120: R<1>;
	let mut v125: u64;
	let mut v126: u32;
	let mut v131: R<1>;
	let mut v135: u64;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: u64;
	let mut v146: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v154: u32;
	v7 = k;
	v42 = 0u32;
	v43 = (((a3 as u64)) as *const u32).read_unaligned();
	v45 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7680);
	v49 = (cx.fp as u64).wrapping_add(13312);
	i90027e66aae944ab(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v57, 176);
				v65 = (l64(v63)[first(&v57) & 15] as u64);
				v66 = iaa91ebe6f01ebd58(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v57, v65);
				if ((v66 != 0u64)) {
					(((v66.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v66.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
					v79 = 0u32;
					'l13: loop {
						'b18: {
							v85 = ((v79.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v86 = a4.wrapping_add(v85);
							v87 = a5.wrapping_add(v85);
							v92 = (((v86.wrapping_add((((32u32.wrapping_add(v43) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v93 = (v92 != 0u32);
							if v93 {
								'b19: {
									v103 = (((v87.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v104 = (v103 != 0u32);
									if v104 {
										v118 = splat(if v104 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v114 = (((v87.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v116 = bsl_r(v57, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
										v118 = v116;
										break 'b19;
									}
								}
								v120 = bsl_r(v57, ceq_r(v118, R([vdupq_n_u32(0); 1])), splat(if v93 { u32::MAX } else { 0 }));
								v107 = v120;
								break 'b18;
							} else {
								v107 = splat(if v93 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v108 = v107;
							v109 = and_r(v57, v108);
							v110 = any(&v109);
							if v110 {
								v125 = v86.wrapping_add((((160u32.wrapping_add(v43) as u64)).wrapping_mul(4u64)));
								v126 = (((v125 as u64)) as *const u32).read_unaligned();
								(((v125 as u64)) as *mut u32).write_unaligned(v126.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v131 = bic_r(v57, v108);
							if v110 {
								v135 = a2.wrapping_add(((v79.wrapping_mul(v47) as u64)));
								v136 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v48 as u64); 16], &v109, 176);
								v138 = fla((cx.fp as u64).wrapping_add(28672), 176);
								cpyb((cx.fp as u64).wrapping_add(28672), (cx.fp as u64).wrapping_add(20480), &v109, 176);
								v140 = (((v135 as u64)) as *const u64).read_unaligned();
								v141 = (v140 as u32);
								v142 = (l64(v138)[first(&v109) & 15] as u64);
								v143 = i11be2fa113c414de(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v109, v142, v141);
								v145 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
								v146 = (v145 as u32);
								v149 = v146;
								break 'b25;
							} else {
								v149 = v42;
								break 'b25;
							}
						}
						v151 = (words1(bsl_r(v131, splat(0u32 as u32), splat(v149 as u32)))[first(&v57) & 15] as u32);
						i3162c420fef433e4(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, v86, a3, v151);
						if v58 {
							v154 = v79.wrapping_add(1u32);
							if v58 {
								if ((v154 < v45)) {
									v79 = v154;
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
		i7e9a1fe775a52a1f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v57, a5, a3);
		return ;
	} else {
		return ;
	}
}

