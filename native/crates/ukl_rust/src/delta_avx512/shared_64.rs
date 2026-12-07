//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `consolidate_enckeys_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id5f4f3b925e5b492(cx: Cx) {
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
	i46f94f3f93389e6f(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_holds_key`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id607b70c4cf3eee3(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<1>, a4: R<1>, a5: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v14: u32;
	let mut v19: i64;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: u64;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<1>;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v74: R<1>;
	let mut v80: R<2>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v99: R<2>;
	let mut v102: R<2>;
	let mut v97: R<2>;
	let mut v103: bool;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v120: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v126: bool;
	let mut v137: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v152: R<1>;
	let mut v153: u32;
	let mut v154: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v155: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v157: R<1>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v158: R<1>;
	let mut v159: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: bool;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v202: R<1>;
	let mut v186: bool;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v193: R<2>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: bool;
	let mut v199: u32;
	'b5: {
		v4 = k;
		v14 = 0u32;
		v19 = 0i64;
		v21 = ceq_r(a3, splat(4294967295u32 as u32));
		v22 = and_r(v4, v21);
		v23 = bic_r(v4, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = lda_u64(add64(a0, splat64(176u64 as u64)), v23);
				v31 = lda_u32_o(add64(v27, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v23);
				v32 = sub_r(v31, splat(1u32 as u32));
				v33 = fla((fp as u64).wrapping_add(10752), 384);
				v34 = fla((fp as u64).wrapping_add(23040), 384);
				v35 = (l64(a0)[first(&v23) & 15] as u64);
				v37 = eq64(a0, splat64(v35 as u64));
				v38 = bic_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					ie5ef9dc081695975(cx, fp.wrapping_add(36864), v23, a0, a3);
					v45 = fla((fp as u64).wrapping_add(55296), 384);
					cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(55296), &v23, 384);
					break 'b6;
				} else {
					i7cf265f09f9c6356(cx, fp.wrapping_add(36864), v23, v35, a3);
					v49 = fla((fp as u64).wrapping_add(55296), 384);
					cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(55296), &v23, 384);
					break 'b6;
				}
			}
			'b9: {
				cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(23040), &v23, 384);
				v53 = fla((fp as u64).wrapping_add(11056), 384);
				v55 = clt_r(v32, splat(2u32 as u32));
				v56 = bic_r(v23, v55);
				stj_u32(v23, bsl_r(v56, splat(2u32 as u32), v32), |j| (((fp as u64).wrapping_add(11056)).wrapping_add(j as u64 * 384)) as *mut u8);
				v59 = fla((fp as u64).wrapping_add(11032), 384);
				v60 = add64(a0, splat64(184u64 as u64));
				v61 = lda_u64(v60, v23);
				v62 = ifc51fee8fee337db(cx, fp.wrapping_add(36864), v23, v61, a2, splat(0u32 as u32));
				v63 = cat_w(v62, R([vdupq_n_u32(0); 1]));
				v65 = cgt_r(v32, splat(1u32 as u32));
				v66 = and_r(v23, v65);
				v67 = bic_r(v23, v65);
				v68 = any(&v66);
				if v68 {
					v70 = lda_u64(v60, v66);
					v71 = ifc51fee8fee337db(cx, fp.wrapping_add(36864), v66, v70, a2, splat(1u32 as u32));
					v74 = v71;
					break 'b9;
				} else {
					v74 = splat(v14 as u32);
					break 'b9;
				}
			}
			'b14: {
				stj_u64(v23, orr_r(v63, shl64(cat_w(bsl_r(v67, splat(0u32 as u32), v74), R([vdupq_n_u32(0); 1])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11032)).wrapping_add(j as u64 * 384)) as *mut u8);
				v80 = fla((fp as u64).wrapping_add(11016), 384);
				v82 = cgt_r(v32, splat(0u32 as u32));
				v83 = and_r(v23, v82);
				v84 = bic_r(v23, v82);
				v85 = any(&v83);
				if v85 {
					'b15: {
						v88 = ceq_r(a5, splat(4294967295u32 as u32));
						v89 = and_r(v83, v88);
						v90 = bic_r(v83, v88);
						v91 = any(&v89);
						if v91 {
							v99 = i028b49640aba88e9(cx, fp.wrapping_add(48128), v89, a0, a1, splat(0u32 as u32));
							v102 = v99;
							break 'b15;
						} else {
							v102 = splat64(v19 as u64);
							break 'b15;
						}
					}
					v103 = any(&v90);
					if v103 {
						v105 = lda_u64(v60, v90);
						v106 = i0c401b239532e388(cx, fp.wrapping_add(48128), v90, a0, v105, a2, a4, a5, splat(0u32 as u32));
						v107 = bsl_w(v90, v106, v102);
						v94 = v107;
						break 'b14;
					} else {
						v94 = v102;
						break 'b14;
					}
				} else {
					v94 = splat64(v19 as u64);
					break 'b14;
				}
			}
			'b22: {
				stj_u64(v23, bsl_w(v84, splat64((0i64 as i64) as u64), v94), |j| (((fp as u64).wrapping_add(11016)).wrapping_add(j as u64 * 384)) as *mut u8);
				v97 = fla((fp as u64).wrapping_add(11024), 384);
				if v68 {
					'b23: {
						v111 = ceq_r(a5, splat(4294967295u32 as u32));
						v112 = and_r(v66, v111);
						v113 = bic_r(v66, v111);
						v114 = any(&v112);
						if v114 {
							v122 = i028b49640aba88e9(cx, fp.wrapping_add(48128), v112, a0, a1, splat(1u32 as u32));
							v125 = v122;
							break 'b23;
						} else {
							v125 = splat64(v19 as u64);
							break 'b23;
						}
					}
					v126 = any(&v113);
					if v126 {
						v128 = lda_u64(v60, v113);
						v129 = i0c401b239532e388(cx, fp.wrapping_add(48128), v113, a0, v128, a2, a4, a5, splat(1u32 as u32));
						v130 = bsl_w(v113, v129, v125);
						v117 = v130;
						break 'b22;
					} else {
						v117 = v125;
						break 'b22;
					}
				} else {
					v117 = splat64(v19 as u64);
					break 'b22;
				}
			}
			stj_u64(v23, bsl_w(v67, splat64((0i64 as i64) as u64), v117), |j| (((fp as u64).wrapping_add(11024)).wrapping_add(j as u64 * 384)) as *mut u8);
			v120 = ie3d6360d3941fab9(cx, fp.wrapping_add(36864), v23, v33);
			(v133, v134, v135, v136) = (v23, v120, v22, splat(if false { u32::MAX } else { 0 }));
			'l24: loop {
				'b31: {
					v137 = any(&v133);
					if v137 {
						v145 = cne_r(v134, splat(4294967295u32 as u32));
						v146 = and_r(v133, v145);
						v147 = any(&v146);
						if v147 {
							(v152, v153, v154) = (v146, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l32: loop {
								'b37: {
									v155 = any(&v152);
									if v155 {
										v168 = and_r(clt_r(splat(v153 as u32), v32), v154);
										v169 = and_r(v152, v168);
										v170 = any(&v169);
										if v170 {
											'b42: {
												v173 = lda_u64(v60, v169);
												v174 = i0c401b239532e388(cx, fp.wrapping_add(36864), v169, a0, v173, a2, a3, v134, splat(v153 as u32));
												v176 = ceq_r(a5, splat(4294967295u32 as u32));
												v177 = and_r(v169, v176);
												v178 = bic_r(v169, v176);
												v179 = any(&v177);
												if v179 {
													v182 = i028b49640aba88e9(cx, fp.wrapping_add(48128), v177, a0, a1, splat(v153 as u32));
													v185 = v182;
													break 'b42;
												} else {
													v185 = splat64(v19 as u64);
													break 'b42;
												}
											}
											'b45: {
												v186 = any(&v178);
												if v186 {
													v188 = lda_u64(v60, v178);
													v189 = i0c401b239532e388(cx, fp.wrapping_add(48128), v178, a0, v188, a2, a4, a5, splat(v153 as u32));
													v190 = bsl_w(v178, v189, v185);
													v193 = v190;
													break 'b45;
												} else {
													v193 = v185;
													break 'b45;
												}
											}
											v195 = bsl_r(v169, eq64(v174, v193), v154);
											v196 = bic_r(v169, v135);
											v197 = any(&v196);
											if v197 {
												v199 = v153.wrapping_add(1u32);
												(v152, v153, v154) = (v196, v199, v195);
												continue 'l32;
											} else {
												v157 = v195;
												break 'b37;
											}
										} else {
											v157 = v154;
											break 'b37;
										}
									} else {
										v157 = v154;
										break 'b37;
									}
								}
								v158 = bic_r(v146, v135);
								v159 = v157;
								v160 = and_r(v158, v159);
								v161 = bsl_r(v160, splat(if true { u32::MAX } else { 0 }), v136);
								v162 = orr_r(v135, v160);
								v163 = bic_r(v146, v162);
								v164 = any(&v163);
								if v164 {
									v202 = ie3d6360d3941fab9(cx, fp.wrapping_add(36864), v163, v33);
									(v133, v134, v135, v136) = (v163, v202, v162, v161);
									continue 'l24;
								} else {
									(v139, v140) = (v162, v161);
									break 'b31;
								}
							}
						} else {
							(v139, v140) = (v135, v136);
							break 'b31;
						}
					} else {
						(v139, v140) = (v135, v136);
						break 'b31;
					}
				}
				v141 = bic_r(v23, v139);
				v142 = bsl_r(v141, splat(if false { u32::MAX } else { 0 }), v140);
				v42 = v142;
				break 'b5;
			}
		} else {
			v42 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v42;
}

/// `wave_semi_write_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id634082e70fad910(cx: Cx) {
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
	i37b78372535b6bd5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `k0_pass_header_items`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id64a0c1ed2a81fd6(cx: Cx) {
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
	i1a1a0ddaa6cd8a2b(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `chains_measure`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id68ec2f91918d42e(cx: Cx) {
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
	i7d2e1c0f8b51c914(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_refer`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id6dba1216e557066(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32) {
	let mut v4: R<1>;
	let mut v20: u32;
	let mut v21: u32;
	let mut v29: u32;
	let mut v22: u32;
	let mut v25: u64;
	let mut v26: u32;
	let mut v30: bool;
	let mut v34: u32;
	let mut v35: bool;
	let mut v41: u32;
	let mut v44: u64;
	let mut v45: u32;
	let mut v49: u64;
	let mut v54: u32;
	let mut v56: u32;
	let mut v58: u32;
	'b4: {
		v4 = k;
		(((a0.wrapping_add(64u64) as u64)) as *mut u32).write_unaligned(809911634u32);
		if ((0u32 < a2)) {
			(v20, v21) = (0u32, 0u32);
			'l3: loop {
				'b9: {
					v22 = 2u32.wrapping_mul(v20);
					v25 = a1.wrapping_add((((v22 as u64)).wrapping_mul(4u64)));
					v26 = (((v25 as u64)) as *const u32).read_unaligned();
					if ((v26 == 4294967295u32)) {
						v34 = v21;
						break 'b9;
					} else {
						if ((v21 >= 30u32)) {
							v34 = v21;
							break 'b9;
						} else {
							v41 = 8u32.wrapping_mul(v21);
							v44 = a0.wrapping_add(((72u32.wrapping_add(v41) as u64)));
							v45 = (((v25 as u64)) as *const u32).read_unaligned();
							(((v44 as u64)) as *mut u32).write_unaligned(v45);
							v49 = a0.wrapping_add(((76u32.wrapping_add(v41) as u64)));
							v54 = (((a1.wrapping_add((((v22.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							(((v49 as u64)) as *mut u32).write_unaligned(v54);
							v56 = v21.wrapping_add(1u32);
							v34 = v56;
							break 'b9;
						}
					}
				}
				v35 = any(&v4);
				if v35 {
					v58 = v20.wrapping_add(1u32);
					if v35 {
						if ((v58 < a2)) {
							(v20, v21) = (v58, v34);
							continue 'l3;
						} else {
							v29 = v34;
							break 'b4;
						}
					} else {
						v29 = v34;
						break 'b4;
					}
				} else {
					v29 = v34;
					break 'b4;
				}
			}
		} else {
			v29 = 0u32;
			break 'b4;
		}
	}
	v30 = any(&v4);
	if v30 {
		(((a0.wrapping_add(68u64) as u64)) as *mut u32).write_unaligned(v29);
		return ;
	} else {
		return ;
	}
}

/// `wv_rbound`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id76772e0b3f1008d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v54: R<1>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v67: bool;
	let mut v90: R<1>;
	let mut v91: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v115: R<1>;
	let mut v117: R<1>;
	let mut v124: R<1>;
	let mut v126: R<1>;
	let mut v127: R<2>;
	let mut v129: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<2>;
	let mut v101: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v146: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: bool;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v212: R<1>;
	let mut v213: R<2>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v226: R<2>;
	let mut v227: u64;
	let mut v229: R<1>;
	let mut v230: R<1>;
	let mut v231: bool;
	let mut v234: R<1>;
	let mut v161: R<2>;
	let mut v168: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v255: R<2>;
	let mut v259: R<2>;
	let mut v235: R<2>;
	let mut v237: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<2>;
	let mut v246: R<1>;
	let mut v248: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: bool;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: R<1>;
	let mut v277: R<1>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: u64;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: bool;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: u64;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v191: R<2>;
	let mut v195: R<2>;
	let mut v291: R<2>;
	let mut v295: R<2>;
	let mut v303: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: bool;
	let mut v200: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v313: R<1>;
	let mut v324: R<2>;
	let mut v325: u64;
	let mut v327: R<1>;
	let mut v328: R<1>;
	let mut v329: bool;
	let mut v332: R<1>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v333: R<1>;
	let mut v349: R<1>;
	let mut v350: R<1>;
	let mut v344: R<1>;
	let mut v345: R<1>;
	let mut v351: bool;
	let mut v362: R<1>;
	let mut v365: R<1>;
	let mut v366: R<1>;
	let mut v367: bool;
	let mut v370: R<2>;
	let mut v371: u64;
	let mut v373: R<1>;
	let mut v374: R<1>;
	let mut v375: bool;
	let mut v354: R<1>;
	let mut v355: R<1>;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v379: R<2>;
	let mut v383: R<2>;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v387: R<1>;
	let mut v388: R<1>;
	let mut v389: R<1>;
	let mut v396: bool;
	let mut v401: R<1>;
	let mut v402: R<1>;
	let mut v403: bool;
	let mut v406: R<2>;
	let mut v407: R<2>;
	let mut v408: u64;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v398: R<1>;
	let mut v416: R<2>;
	let mut v420: R<2>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v429: R<1>;
	let mut v430: R<1>;
	'b5: {
		v1 = k;
		v12 = 0u32;
		v25 = add64(a0, splat64(184u64 as u64));
		v26 = lda_u64(v25, v1);
		v27 = add64(a0, splat64(176u64 as u64));
		v28 = lda_u64(v27, v1);
		v32 = lda_u32_o(add64(v28, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
		v33 = ic9a7e615e60473cf(cx, fp.wrapping_add(36864), v1, v26, v32);
		v34 = lda_u64(v27, v1);
		v36 = cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
		v38 = lda_u32_o(add64(v34, v36), v1);
		v40 = and_r(R([{ let r = 0usize; vshlq_u32(v38.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v42 = ceq_r(v33, splat(4294967295u32 as u32));
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			'b8: {
				v48 = ceq_r(v40, splat(2u32 as u32));
				v49 = and_r(v44, v48);
				v50 = bic_r(v44, v48);
				v51 = any(&v49);
				if v51 {
					'b9: {
						v56 = lda_u64(v25, v49);
						v57 = add64(a0, splat64(208u64 as u64));
						v58 = id8b1a8ca46ccb34e(cx, fp.wrapping_add(36864), v49, v56, v57, v33);
						v60 = cne_r(v58, splat(4294967295u32 as u32));
						v61 = and_r(v49, v60);
						v62 = any(&v61);
						if v62 {
							v69 = fla((fp as u64).wrapping_add(36864), 56);
							cpy(at((fp as u64).wrapping_add(36864), iota(0), 56), l64(v57), &v61, 56);
							v71 = fla((fp as u64).wrapping_add(36872), 56);
							v72 = ld_u64(((fp as u64).wrapping_add(36872)) as *const u8, iota(0), 56);
							v77 = lda_u32_o(add64(v72, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v58)), R([vdupq_n_u32(0); 1]))), v61);
							v78 = ib5fb9ede14fc3752(cx, fp.wrapping_add(36864), v61, v57, v58);
							v80 = clt_r(v77, v78);
							v81 = bic_r(v61, v80);
							v84 = bsl_r(v61, bsl_r(v81, splat(0u32 as u32), sub_r(v78, v77)), splat(0u32 as u32));
							v85 = orr_r(v43, v61);
							(v88, v89) = (v85, v84);
							break 'b9;
						} else {
							(v88, v89) = (v43, splat(0u32 as u32));
							break 'b9;
						}
					}
					v90 = bic_r(v49, v88);
					v91 = any(&v90);
					if v91 {
						v93 = fla((fp as u64).wrapping_add(36864), 56);
						cpy(at((fp as u64).wrapping_add(36864), iota(0), 56), l64(v57), &v90, 56);
						v95 = fla((fp as u64).wrapping_add(36904), 56);
						v96 = ld_u32(((fp as u64).wrapping_add(36904)) as *const u8, iota(0), 56);
						v97 = cle_r(v96, splat(1u32 as u32));
						v98 = v97;
						v99 = bic_r(v90, v98);
						v100 = fla((fp as u64).wrapping_add(36908), 56);
						v101 = ld_u32(((fp as u64).wrapping_add(36908)) as *const u8, iota(0), 56);
						v105 = ceq_r(orr_r(v97, ceq_r(v101, splat(2u32 as u32))), R([vdupq_n_u32(0); 1]));
						v106 = and_r(v90, v105);
						v107 = bsl_r(v106, splat(0u32 as u32), v89);
						v108 = orr_r(v88, v106);
						(v65, v66) = (v107, v108);
						break 'b8;
					} else {
						(v65, v66) = (v89, v88);
						break 'b8;
					}
				} else {
					(v65, v66) = (splat(0u32 as u32), v43);
					break 'b8;
				}
			}
			'b16: {
				v67 = any(&v50);
				if v67 {
					'b17: {
						v111 = add64(a0, splat64(192u64 as u64));
						v112 = lda_u64(v111, v50);
						v113 = lda_u64(v111, v50);
						v115 = lda_u32(add64(a0, splat64(200u64 as u64)), v50);
						v117 = lda_u32_o(add64(v113, splat64(324u64 as u64)), v50);
						v124 = lda_u32_o(add64(v112, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v117, v115), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v50);
						v126 = i24059c2d64deb6b7(cx, fp.wrapping_add(36864), v50, a0, v33, v40, v124);
						v127 = lda_u64(v25, v50);
						v129 = i92fb7283ebae96bd(cx, fp.wrapping_add(36864), v50, v127, add64(a0, splat64(208u64 as u64)), v33);
						v131 = cne_r(v129, splat(4294967295u32 as u32));
						v132 = and_r(v50, v131);
						v133 = bic_r(v50, v131);
						v134 = any(&v132);
						if v134 {
							v142 = i9bd9b6af60fb1c2a(cx, fp.wrapping_add(36864), v132, a0, a1, v129);
							v145 = v142;
							break 'b17;
						} else {
							v145 = splat(v12 as u32);
							break 'b17;
						}
					}
					v146 = bsl_r(v133, splat(0u32 as u32), v145);
					v148 = ceq_r(v126, splat(4294967295u32 as u32));
					v149 = and_r(v50, v148);
					v150 = bsl_r(v149, v146, v65);
					v151 = orr_r(v66, v149);
					v152 = bic_r(v50, v151);
					v153 = any(&v152);
					if v153 {
						'b29: {
							v155 = ceq_r(v40, splat(4u32 as u32));
							v156 = v155;
							v157 = and_r(v152, v156);
							v158 = any(&v157);
							if v158 {
								v161 = lda_u64(v25, v157);
								v168 = lda_u32_o(add64(v161, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v157);
								v170 = bsl_r(v157, ceq_r(v168, splat(4294967295u32 as u32)), v155);
								v173 = v170;
								break 'b29;
							} else {
								v173 = v155;
								break 'b29;
							}
						}
						v174 = v173;
						v175 = and_r(v152, v174);
						v176 = bsl_r(v175, splat(0u32 as u32), v150);
						v177 = orr_r(v151, v175);
						v178 = bic_r(v152, v177);
						v179 = any(&v178);
						if v179 {
							'b44: {
								v181 = fla((fp as u64).wrapping_add(10752), 384);
								v182 = fla((fp as u64).wrapping_add(23040), 384);
								v183 = (l64(a0)[first(&v178) & 15] as u64);
								v185 = eq64(a0, splat64(v183 as u64));
								v186 = bic_r(v178, v185);
								v187 = any(&v186);
								if v187 {
									id4ea76c0351a1214(cx, fp.wrapping_add(36864), v178, a0, a1, v33, v126);
									v191 = fla((fp as u64).wrapping_add(72704), 384);
									cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(72704), &v178, 384);
									break 'b44;
								} else {
									i33e885a97650e974(cx, fp.wrapping_add(36864), v178, v183, a1, v33, v126);
									v195 = fla((fp as u64).wrapping_add(72704), 384);
									cpyb((fp as u64).wrapping_add(23040), (fp as u64).wrapping_add(72704), &v178, 384);
									break 'b44;
								}
							}
							cpyb((fp as u64).wrapping_add(10752), (fp as u64).wrapping_add(23040), &v178, 384);
							i0844a5145ec2eab9(cx, fp.wrapping_add(36864), v178, a0, v181, a1, v33, v129);
							v200 = i89d381a12117c9a1(cx, fp.wrapping_add(36864), v178, v181);
							v202 = bsl_r(v178, add_r(v200, v146), v176);
							v203 = orr_r(v177, v178);
							(v137, v138) = (v203, v202);
							break 'b16;
						} else {
							(v137, v138) = (v177, v176);
							break 'b16;
						}
					} else {
						(v137, v138) = (v151, v150);
						break 'b16;
					}
				} else {
					(v137, v138) = (v66, v65);
					break 'b16;
				}
			}
			v139 = bic_r(v44, v137);
			v140 = any(&v139);
			if v140 {
				'b28: {
					v205 = lda_u64(v25, v139);
					v206 = mul_r(splat(8u32 as u32), v33);
					v212 = lda_u32_o(add64(v205, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v139);
					v213 = lda_u64(v25, v139);
					v219 = lda_u32_o(add64(v213, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v206, splat(3u32 as u32)))), R([vdupq_n_u32(0); 1]))), v139);
					v220 = ceq_r(v212, splat(4294967295u32 as u32));
					v221 = v220;
					v222 = bic_r(v139, v221);
					v223 = any(&v222);
					if v223 {
						'b30: {
							v226 = fla((fp as u64).wrapping_add(42752), 80);
							v227 = (l64(a0)[first(&v222) & 15] as u64);
							v229 = eq64(a0, splat64(v227 as u64));
							v230 = bic_r(v222, v229);
							v231 = any(&v230);
							if v231 {
								i190f618913fd0243(cx, fp.wrapping_add(46080), v222, a0, v212);
								v255 = fla((fp as u64).wrapping_add(54784), 80);
								cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54784), &v222, 80);
								break 'b30;
							} else {
								i4a01fd341d1b4231(cx, fp.wrapping_add(46080), v222, v227, v212);
								v259 = fla((fp as u64).wrapping_add(54784), 80);
								cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54784), &v222, 80);
								break 'b30;
							}
						}
						v263 = ld_u32(((fp as u64).wrapping_add(42752).wrapping_add(48u64)) as *const u8, iota(0), 80);
						v264 = bsl_r(v222, v263, splat(0u32 as u32));
						v234 = v264;
						break 'b28;
					} else {
						v234 = splat(0u32 as u32);
						break 'b28;
					}
				}
				'b37: {
					v235 = lda_u64(v27, v139);
					v237 = lda_u32_o(add64(v235, v36), v139);
					v241 = cne_r(and_r(R([{ let r = 0usize; vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(1u32 as u32)), splat(0u32 as u32));
					v242 = bic_r(v139, v241);
					v243 = bsl_r(v242, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
					v244 = i2122446fdbbd2823(cx, fp.wrapping_add(36864), v139, a0);
					v245 = add64(a0, splat64(208u64 as u64));
					v246 = i97ab522f3ca61eed(cx, fp.wrapping_add(36864), v139, v245, v243, v244);
					v248 = i97ab522f3ca61eed(cx, fp.wrapping_add(36864), v139, v245, sub_r(R([vdupq_n_u32(0); 1]), v243), v244);
					v250 = ceq_r(v219, splat(4294967295u32 as u32));
					v251 = and_r(v139, v250);
					v252 = any(&v251);
					if v252 {
						v268 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
						v269 = and_r(v251, v268);
						v270 = bsl_r(v269, splat(0u32 as u32), v138);
						v271 = orr_r(v137, v269);
						v272 = bic_r(v251, v271);
						v273 = any(&v272);
						if v273 {
							'b45: {
								v281 = fla((fp as u64).wrapping_add(11776), 384);
								v282 = fla((fp as u64).wrapping_add(24064), 384);
								v283 = (l64(a0)[first(&v272) & 15] as u64);
								v285 = eq64(a0, splat64(v283 as u64));
								v286 = bic_r(v272, v285);
								v287 = any(&v286);
								if v287 {
									ie5ef9dc081695975(cx, fp.wrapping_add(36864), v272, a0, v212);
									v291 = fla((fp as u64).wrapping_add(55296), 384);
									cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(55296), &v272, 384);
									break 'b45;
								} else {
									i7cf265f09f9c6356(cx, fp.wrapping_add(36864), v272, v283, v212);
									v295 = fla((fp as u64).wrapping_add(55296), 384);
									cpyb((fp as u64).wrapping_add(24064), (fp as u64).wrapping_add(55296), &v272, 384);
									break 'b45;
								}
							}
							cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(24064), &v272, 384);
							v299 = i89d381a12117c9a1(cx, fp.wrapping_add(36864), v272, v281);
							v300 = bsl_r(v272, v299, v270);
							v301 = orr_r(v271, v272);
							(v276, v277) = (v301, v300);
							break 'b37;
						} else {
							(v276, v277) = (v271, v270);
							break 'b37;
						}
					} else {
						(v276, v277) = (v137, v138);
						break 'b37;
					}
				}
				v278 = bic_r(v139, v276);
				v279 = any(&v278);
				if v279 {
					'b50: {
						v303 = v246;
						v304 = and_r(v278, v303);
						v305 = bic_r(v278, v303);
						v306 = any(&v304);
						if v306 {
							'b53: {
								v309 = bic_r(v304, v250);
								v310 = any(&v309);
								if v310 {
									'b56: {
										v324 = fla((fp as u64).wrapping_add(42752), 80);
										v325 = (l64(a0)[first(&v309) & 15] as u64);
										v327 = eq64(a0, splat64(v325 as u64));
										v328 = bic_r(v309, v327);
										v329 = any(&v328);
										if v329 {
											i190f618913fd0243(cx, fp.wrapping_add(46080), v309, a0, v219);
											v336 = fla((fp as u64).wrapping_add(54784), 80);
											cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54784), &v309, 80);
											break 'b56;
										} else {
											i4a01fd341d1b4231(cx, fp.wrapping_add(46080), v309, v325, v219);
											v340 = fla((fp as u64).wrapping_add(54784), 80);
											cpyb((fp as u64).wrapping_add(42752), (fp as u64).wrapping_add(54784), &v309, 80);
											break 'b56;
										}
									}
									v344 = ld_u32(((fp as u64).wrapping_add(42752).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v345 = bsl_r(v309, v344, splat(0u32 as u32));
									v332 = v345;
									break 'b53;
								} else {
									v332 = splat(0u32 as u32);
									break 'b53;
								}
							}
							v333 = sub_r(v332, v234);
							v313 = v333;
							break 'b50;
						} else {
							v313 = splat(v12 as u32);
							break 'b50;
						}
					}
					v314 = bsl_r(v305, splat(0u32 as u32), v313);
					v317 = orr_r(v220, ceq_r(v248, R([vdupq_n_u32(0); 1])));
					v318 = and_r(v278, v317);
					v319 = bsl_r(v318, v314, v277);
					v320 = orr_r(v276, v318);
					v321 = bic_r(v278, v320);
					v322 = any(&v321);
					if v322 {
						(v349, v350) = (v321, v219);
						'l57: loop {
							'b62: {
								v351 = any(&v349);
								if v351 {
									v362 = cne_r(v350, splat(4294967295u32 as u32));
									v365 = and_r(v362, cne_r(v350, v212));
									v366 = and_r(v349, v365);
									v367 = any(&v366);
									if v367 {
										'b67: {
											v370 = fla((fp as u64).wrapping_add(12288), 80);
											v371 = (l64(a0)[first(&v366) & 15] as u64);
											v373 = eq64(a0, splat64(v371 as u64));
											v374 = bic_r(v366, v373);
											v375 = any(&v374);
											if v375 {
												i190f618913fd0243(cx, fp.wrapping_add(36864), v366, a0, v350);
												v379 = fla((fp as u64).wrapping_add(45568), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(45568), &v366, 80);
												break 'b67;
											} else {
												i4a01fd341d1b4231(cx, fp.wrapping_add(36864), v366, v371, v350);
												v383 = fla((fp as u64).wrapping_add(45568), 80);
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(45568), &v366, 80);
												break 'b67;
											}
										}
										v387 = ld_u32(((fp as u64).wrapping_add(12288).wrapping_add(52u64)) as *const u8, iota(0), 80);
										v388 = bsl_r(v366, v387, v350);
										v389 = bic_r(v366, v320);
										(v349, v350) = (v389, v388);
										continue 'l57;
									} else {
										break 'b62;
									}
								} else {
									break 'b62;
								}
							}
							v354 = cne_r(v350, v212);
							v355 = and_r(v321, v354);
							v357 = bsl_r(v355, add_r(v314, v234), v319);
							v358 = orr_r(v320, v355);
							v359 = bic_r(v321, v358);
							v360 = any(&v359);
							if v360 {
								(v393, v394, v395) = (v359, v219, v314);
								'l68: loop {
									'b73: {
										v396 = any(&v393);
										if v396 {
											v401 = cne_r(v394, v212);
											v402 = and_r(v393, v401);
											v403 = any(&v402);
											if v403 {
												'b76: {
													v406 = fla((fp as u64).wrapping_add(12288), 80);
													v407 = fla((fp as u64).wrapping_add(14848), 80);
													v408 = (l64(a0)[first(&v402) & 15] as u64);
													v410 = eq64(a0, splat64(v408 as u64));
													v411 = bic_r(v402, v410);
													v412 = any(&v411);
													if v412 {
														i190f618913fd0243(cx, fp.wrapping_add(36864), v402, a0, v394);
														v416 = fla((fp as u64).wrapping_add(45568), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(45568), &v402, 80);
														break 'b76;
													} else {
														i4a01fd341d1b4231(cx, fp.wrapping_add(36864), v402, v408, v394);
														v420 = fla((fp as u64).wrapping_add(45568), 80);
														cpyb((fp as u64).wrapping_add(14848), (fp as u64).wrapping_add(45568), &v402, 80);
														break 'b76;
													}
												}
												cpyb((fp as u64).wrapping_add(12288), (fp as u64).wrapping_add(14848), &v402, 80);
												v425 = ld_u32(((fp as u64).wrapping_add(14848).wrapping_add(52u64)) as *const u8, iota(0), 80);
												v426 = ib38e7e47e2b6fc85(cx, fp.wrapping_add(36864), v402, v406);
												v428 = bsl_r(v402, add_r(v395, v426), v395);
												v429 = bsl_r(v402, v425, v394);
												v430 = bic_r(v402, v358);
												(v393, v394, v395) = (v430, v429, v428);
												continue 'l68;
											} else {
												break 'b73;
											}
										} else {
											break 'b73;
										}
									}
									v398 = bsl_r(v359, v395, v357);
									v54 = v398;
									break 'b5;
								}
							} else {
								v54 = v357;
								break 'b5;
							}
						}
					} else {
						v54 = v319;
						break 'b5;
					}
				} else {
					v54 = v277;
					break 'b5;
				}
			} else {
				v54 = v138;
				break 'b5;
			}
		} else {
			v54 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v54;
}

/// `replace_rows_replace_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id7760f235abf1457(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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

/// `fx_own`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8b1a8ca46ccb34e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: u64;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v33: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 15] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 15] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32_o(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 1]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R([{ let r = 0usize; vshlq_u32(v27.0[r], vdupq_n_s32(-3)) }]);
				v33 = lda_u32_o(add64(a1, splat64(36u64 as u64)), v30);
				v36 = and_r(v28, ceq_r(v31, v33));
				v37 = and_r(v0, v36);
				v38 = bic_r(v0, v36);
				v39 = any(&v37);
				if v39 {
					v45 = and_r(v27, splat(7));
					v48 = v45;
					break 'b6;
				} else {
					v48 = splat(v9 as u32);
					break 'b6;
				}
			}
			v49 = bsl_r(v38, splat(4294967295u32 as u32), v48);
			v43 = v49;
			break 'b5;
		} else {
			v41 = i8db82a96d881f4f6(cx, fp.wrapping_add(0), v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `merge_encwords_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id8ee50f9945047b8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(13312);
	ia00a3a82d2e474a1(cx, fp.wrapping_add(20480), v6);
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
				v68 = i5cbde5dde234a015(cx, fp.wrapping_add(27136), v60, v66);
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
								v142 = ieecf3c16a81169a6(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 15] as u32);
						i0473b65f59e811e9(cx, fp.wrapping_add(20480), v60, v88, v147);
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
		i0fe80873dfae2586(cx, fp.wrapping_add(20480), v60);
		return ;
	} else {
		return ;
	}
}

/// `k0_walk`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id934adbcfd572eb2(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u64) -> R<1> {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v15: u32;
	let mut v32: bool;
	let mut v34: R<1>;
	let mut v40: R<1>;
	let mut v36: u32;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u32;
	let mut v48: bool;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v53: u64;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: bool;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v77: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v88: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v95: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: R<1>;
	let mut v106: bool;
	let mut v108: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v125: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: bool;
	let mut v154: i64;
	let mut v155: i64;
	let mut v156: i64;
	let mut v158: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: bool;
	let mut v165: R<1>;
	let mut v167: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v185: bool;
	let mut v188: R<1>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v193: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: bool;
	let mut v206: u64;
	let mut v207: u64;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: bool;
	let mut v224: R<1>;
	let mut v225: R<1>;
	let mut v226: bool;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v229: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v234: R<1>;
	let mut v235: bool;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v238: u64;
	let mut v239: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v255: u32;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v259: u32;
	let mut v260: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v264: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v275: R<1>;
	let mut v273: R<1>;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v32 = i363cb4861331fa7f(cx, fp.wrapping_add(4096), v1, a0, a2);
		if v32 {
			v34 = ied142ee5e7b7abb0(cx, fp.wrapping_add(4096), v1, a0, a1, a2, a3);
			v40 = v34;
			break 'b3;
		} else {
			'b6: {
				v36 = i57f3a98c60676c78(cx, fp.wrapping_add(5120), v1, a0, a2);
				if ((((v36 & 65535u32)) != 21u32)) {
					(((a3 as u64)) as *mut u32).write_unaligned(a2);
					(v45, v46, v47) = (v6, v1, 4u32);
					break 'b6;
				} else {
					(v45, v46, v47) = (v1, v6, v15);
					break 'b6;
				}
			}
			v48 = any(&v45);
			if v48 {
				v50 = a0.wrapping_add(8u64);
				v51 = (((v50 as u64)) as *const u64).read_unaligned();
				v52 = a0.wrapping_add(40u64);
				v53 = (((v50 as u64)) as *const u64).read_unaligned();
				v54 = ib11dc2fc9f9ebfdf(cx, fp.wrapping_add(5120), v45, v51, v52, v53, splat(a2 as u32));
				(v57, v58, v59, v60) = (v45, v54, splat(0u32 as u32), splat(4294967295u32 as u32));
				'l9: loop {
					'b14: {
						v61 = any(&v57);
						if v61 {
							v72 = cne_r(v58, splat(4294967295u32 as u32));
							v73 = and_r(v57, v72);
							v74 = any(&v73);
							if v74 {
								v77 = ib34fd3e0ebfa796f(cx, fp.wrapping_add(5120), v73, a0, v58);
								v82 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v77, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(26u32 as u32));
								v83 = and_r(v73, v82);
								v85 = ceq_r(v59, splat(0u32 as u32));
								v86 = bic_r(v83, v85);
								v88 = bsl_r(v83, bsl_r(v86, v60, v58), v60);
								v90 = bsl_r(v83, add_r(v59, splat(1u32 as u32)), v59);
								v91 = bic_r(v73, v46);
								v92 = any(&v91);
								if v92 {
									v95 = i3730a4d4ffa17378(cx, fp.wrapping_add(4096), v91, a0, a2, v58);
									(v57, v58, v59, v60) = (v91, v95, v90, v88);
									continue 'l9;
								} else {
									(v63, v64) = (v90, v88);
									break 'b14;
								}
							} else {
								(v63, v64) = (v59, v60);
								break 'b14;
							}
						} else {
							(v63, v64) = (v59, v60);
							break 'b14;
						}
					}
					'b19: {
						v65 = bic_r(v45, v46);
						v67 = cne_r(v63, splat(1u32 as u32));
						v68 = and_r(v65, v67);
						v69 = any(&v68);
						if v69 {
							(((a3 as u64)) as *mut u32).write_unaligned(a2);
							v99 = bsl_r(v68, splat(5u32 as u32), splat(v47 as u32));
							v100 = orr_r(v46, v68);
							(v103, v104) = (v100, v99);
							break 'b19;
						} else {
							(v103, v104) = (v46, splat(v47 as u32));
							break 'b19;
						}
					}
					v105 = bic_r(v65, v103);
					v106 = any(&v105);
					if v106 {
						'b24: {
							v108 = i36821595916f33a1(cx, fp.wrapping_add(4096), v105, a0, v64, 29u32);
							v110 = cne_r(v108, splat(4294967295u32 as u32));
							v111 = and_r(v105, v110);
							v112 = any(&v111);
							if v112 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(v64)[last(&v111)] as u32));
								v116 = bsl_r(v111, splat(6u32 as u32), v104);
								v117 = orr_r(v103, v111);
								(v120, v121) = (v117, v116);
								break 'b24;
							} else {
								(v120, v121) = (v103, v104);
								break 'b24;
							}
						}
						v122 = bic_r(v105, v120);
						v123 = any(&v122);
						if v123 {
							'b29: {
								v125 = i0a09b479d9e098c0(cx, fp.wrapping_add(4096), v122, a0, a2, 28u32);
								v127 = cne_r(v125, splat(4294967295u32 as u32));
								v128 = and_r(v122, v127);
								v129 = any(&v128);
								if v129 {
									(((a3 as u64)) as *mut u32).write_unaligned(a2);
									v133 = bsl_r(v128, splat(7u32 as u32), v121);
									v134 = orr_r(v120, v128);
									(v137, v138) = (v134, v133);
									break 'b29;
								} else {
									(v137, v138) = (v120, v121);
									break 'b29;
								}
							}
							v139 = bic_r(v122, v137);
							v140 = any(&v139);
							if v140 {
								v142 = (fp as u64).wrapping_add(1792);
								v143 = ic4c165cb3deae33b(cx, fp.wrapping_add(4096), v139, splat64(a0 as u64), v64, v142, splat64(a3 as u64));
								v145 = cne_r(v143, splat(4294967295u32 as u32));
								v146 = and_r(v139, v145);
								v147 = bsl_r(v146, v143, v138);
								v148 = orr_r(v137, v146);
								v149 = bic_r(v139, v148);
								v150 = any(&v149);
								if v150 {
									'b36: {
										v154 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
										v155 = (a2 as i64);
										v156 = (((v142 as u64)) as *const i64).read_unaligned();
										i3f7109eec22158aa(cx, fp.wrapping_add(4096), v149, a1, 0u32, splat64(v154 as u64), splat64(v155 as u64), splat64(v156 as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
										v158 = i36821595916f33a1(cx, fp.wrapping_add(4096), v149, a0, v64, 30u32);
										v160 = cne_r(v158, splat(4294967295u32 as u32));
										v161 = and_r(v149, v160);
										v162 = any(&v161);
										if v162 {
											v165 = ib54080db55f6b358(cx, fp.wrapping_add(4096), v161, a0, a1, splat(a2 as u32), splat((-1i64 as i32) as u32), splat((-1i64 as i32) as u32), v158, a3);
											v167 = cne_r(v165, splat(4294967295u32 as u32));
											v168 = and_r(v161, v167);
											v169 = bsl_r(v168, v165, v147);
											v170 = orr_r(v148, v168);
											(v173, v174) = (v170, v169);
											break 'b36;
										} else {
											(v173, v174) = (v148, v147);
											break 'b36;
										}
									}
									v175 = bic_r(v149, v173);
									v176 = any(&v175);
									if v176 {
										v178 = i0a09b479d9e098c0(cx, fp.wrapping_add(4096), v175, a0, a2, 27u32);
										v180 = ceq_r(v178, splat(4294967295u32 as u32));
										v181 = and_r(v175, v180);
										v182 = bsl_r(v181, splat(4294967295u32 as u32), v174);
										v183 = orr_r(v173, v181);
										v184 = bic_r(v175, v183);
										v185 = any(&v184);
										if v185 {
											'b43: {
												v188 = ib34fd3e0ebfa796f(cx, fp.wrapping_add(5120), v184, a0, v178);
												v191 = cne_r(and_r(v188, splat(65535u32 as u32)), splat(23u32 as u32));
												v192 = and_r(v184, v191);
												v193 = any(&v192);
												if v193 {
													(((a3 as u64)) as *mut u32).write_unaligned((words1(v178)[last(&v192)] as u32));
													v197 = bsl_r(v192, splat(8u32 as u32), v182);
													v198 = orr_r(v183, v192);
													(v201, v202) = (v198, v197);
													break 'b43;
												} else {
													(v201, v202) = (v183, v182);
													break 'b43;
												}
											}
											v203 = bic_r(v184, v201);
											v204 = any(&v203);
											if v204 {
												v206 = (((v50 as u64)) as *const u64).read_unaligned();
												v207 = (((v50 as u64)) as *const u64).read_unaligned();
												v208 = ib11dc2fc9f9ebfdf(cx, fp.wrapping_add(5120), v203, v206, v52, v207, v178);
												(v211, v212, v213, v214, v215) = (v203, v208, v201, splat((0i64 as i32) as u32), v202);
												'l46: loop {
													'b51: {
														v216 = any(&v211);
														if v216 {
															v224 = cne_r(v212, splat(4294967295u32 as u32));
															v225 = and_r(v211, v224);
															v226 = any(&v225);
															if v226 {
																'b56: {
																	v229 = i3bfdb471a1784724(cx, fp.wrapping_add(4096), v225, a0, v212);
																	v231 = ceq_r(v229, R([vdupq_n_u32(0); 1]));
																	v232 = and_r(v225, v231);
																	v233 = bic_r(v225, v232);
																	v234 = bic_r(v233, v213);
																	v235 = any(&v234);
																	if v235 {
																		v238 = (fp as u64).wrapping_add(3072);
																		v239 = i818ad1263d34a126(cx, fp.wrapping_add(4096), v234, a0, a1, splat(a2 as u32), v214, splat((-1i64 as i32) as u32), v212, v238, a3);
																		v241 = cne_r(v239, splat(4294967295u32 as u32));
																		v242 = and_r(v234, v241);
																		v243 = bsl_r(v242, v239, v215);
																		v244 = orr_r(v213, v242);
																		v245 = bic_r(v234, v244);
																		v246 = any(&v245);
																		if v246 {
																			'b61: {
																				v255 = (((v238 as u64)) as *const u32).read_unaligned();
																				if ((v255 != 4294967295u32)) {
																					v259 = (((v238 as u64)) as *const u32).read_unaligned();
																					v260 = ic26307397e08930a(cx, fp.wrapping_add(4096), v245, a0, a1, splat(a2 as u32), v214, splat(v259 as u32), a3);
																					v262 = cne_r(v260, splat(4294967295u32 as u32));
																					v263 = and_r(v245, v262);
																					v264 = bsl_r(v263, v260, v243);
																					v265 = orr_r(v244, v263);
																					v266 = bic_r(v245, v265);
																					(v269, v270, v271) = (v266, v265, v264);
																					break 'b61;
																				} else {
																					(v269, v270, v271) = (v245, v244, v243);
																					break 'b61;
																				}
																			}
																			v273 = bsl_r(v269, add_r(v214, splat((1i64 as i32) as u32)), v214);
																			(v249, v250, v251) = (v270, v273, v271);
																			break 'b56;
																		} else {
																			(v249, v250, v251) = (v244, v214, v243);
																			break 'b56;
																		}
																	} else {
																		(v249, v250, v251) = (v213, v214, v215);
																		break 'b56;
																	}
																}
																v252 = bic_r(v225, v249);
																v253 = any(&v252);
																if v253 {
																	v275 = ic3e7da96abae128c(cx, fp.wrapping_add(4096), v252, a0, v178, v212);
																	(v211, v212, v213, v214, v215) = (v252, v275, v249, v250, v251);
																	continue 'l46;
																} else {
																	(v218, v219) = (v249, v251);
																	break 'b51;
																}
															} else {
																(v218, v219) = (v213, v215);
																break 'b51;
															}
														} else {
															(v218, v219) = (v213, v215);
															break 'b51;
														}
													}
													v220 = bic_r(v203, v218);
													v221 = bsl_r(v220, splat(4294967295u32 as u32), v219);
													v40 = v221;
													break 'b3;
												}
											} else {
												v40 = v202;
												break 'b3;
											}
										} else {
											v40 = v182;
											break 'b3;
										}
									} else {
										v40 = v174;
										break 'b3;
									}
								} else {
									v40 = v147;
									break 'b3;
								}
							} else {
								v40 = v138;
								break 'b3;
							}
						} else {
							v40 = v121;
							break 'b3;
						}
					} else {
						v40 = v104;
						break 'b3;
					}
				}
			} else {
				v40 = splat(v47 as u32);
				break 'b3;
			}
		}
	}
	return v40;
}

/// `wv_xemit`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id941a4eb709120aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>, a4: u64, a5: R<1>, a6: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v15: u64;
	let mut v17: u32;
	let mut v19: u64;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	'b3: {
		v1 = k;
		v15 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v17 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		if ((a4 != 0u64)) {
			v22 = add_r(a5, a6);
			v23 = add_r(a1, splat(24u32 as u32));
			v26 = ldg_u32_o((0u64.wrapping_add((v19 as u64))) as *const u8, ix_on(v1, v23), 1);
			i5fb19439cb61b425(cx, fp.wrapping_add(11264), v1, v15, v17, a4, v22, a3, v26, a2);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	return add_r(a6, splat(1u32 as u32));
}

/// `unheld_one`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9522386d6f57e29(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<1>, a3: u64, a4: u32, a5: u32, a6: u64, a7: u32) -> R<1> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v27: R<2>;
	let mut v29: u32;
	let mut v31: u32;
	let mut v35: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: bool;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v66: u64;
	let mut v72: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v101: R<1>;
	let mut v103: u32;
	let mut v108: u64;
	let mut v104: R<2>;
	let mut v122: u32;
	'b5: {
		v4 = k;
		v13 = R([vdupq_n_u32(0); 1]);
		v20 = i9f7c4de7e6e2c6ef(cx, fp.wrapping_add(9216), v4, a0, a1, a2);
		v22 = ceq_r(v20, R([vdupq_n_u32(0); 1]));
		v23 = and_r(v4, v22);
		v24 = bic_r(v4, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v27 = ie68c4c765a5a1558(cx, fp.wrapping_add(9216), v24, a0, a1, a2, a5);
				v29 = (((a3.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
				v31 = (((a3.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
				if ((v29 < v31)) {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v29 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				} else {
					(v39, v40, v41, v42, v43, v44) = (v24, splat(0u32 as u32), splat(v31 as u32), splat(0u32 as u32), v23, v13);
					break 'b6;
				}
			}
			'l6: loop {
				'b11: {
					v45 = any(&v39);
					if v45 {
						v51 = clt_r(v40, v41);
						v52 = and_r(v39, v51);
						v53 = any(&v52);
						if v53 {
							'b16: {
								v57 = R([{ let r = 0usize; vshlq_u32(add_r(v40, v41).0[r], vdupq_n_s32(-1)) }]);
								v58 = ic22dbe6eea361a41(cx, fp.wrapping_add(9216), v52, a3, v57, splat(0u32 as u32));
								v60 = eq64(v58, v27);
								v61 = and_r(v52, v60);
								v62 = any(&v61);
								if v62 {
									v66 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v72 = lda_u32(add64(splat64(a3 as u64), add64(splat64(v66 as u64), mul64(splat64(4u64 as u64), cat_w(v57, R([vdupq_n_u32(0); 1]))))), v61);
									v74 = R([{ let r = 0usize; vcgtq_s32(vreinterpretq_s32_u32(v72.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]);
									v75 = and_r(v61, v74);
									v76 = bsl_r(v75, splat(0u32 as u32), v42);
									v77 = orr_r(v43, v75);
									v78 = bic_r(v61, v44);
									v79 = bic_r(v78, v77);
									v80 = orr_r(v44, v79);
									(v83, v84, v85) = (v80, v77, v76);
									break 'b16;
								} else {
									(v83, v84, v85) = (v44, v43, v42);
									break 'b16;
								}
							}
							v86 = bic_r(v52, v83);
							v87 = bic_r(v86, v84);
							v89 = lt64s(v58, v27);
							v90 = and_r(v87, v89);
							v91 = bic_r(v87, v89);
							v93 = bsl_r(v90, add_r(v57, splat(1u32 as u32)), v40);
							v94 = bsl_r(v91, v57, v41);
							(v39, v40, v41, v42, v43, v44) = (v87, v93, v94, v85, v84, v83);
							continue 'l6;
						} else {
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v47 = bic_r(v24, v43);
				v48 = any(&v47);
				if v48 {
					'b21: {
						if ((a6 != 0u64)) {
							'b24: {
								if v48 {
									if ((0u32 < a4)) {
										v103 = 0u32;
										'l25: loop {
											v104 = ie68c4c765a5a1558(cx, fp.wrapping_add(9216), v47, a0, a1, a2, v103);
											ia8a66623873dc10f(cx, fp.wrapping_add(9216), v47, a6, a7, v103, v104);
											if v48 {
												v122 = v103.wrapping_add(1u32);
												if v48 {
													if ((v122 < a4)) {
														v103 = v122;
														continue 'l25;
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
									} else {
										break 'b24;
									}
								} else {
									break 'b24;
								}
							}
							v108 = (((a6.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
							(((a6.wrapping_add(((v108.wrapping_add(4u64.wrapping_mul(((a7 as u64)))) as u64))) as u64)) as *mut i32).write_unaligned((-1i64 as i32));
							i01b2ff83b017efd7(cx, fp.wrapping_add(10752), v47, a6, a7, (-1i64 as i32));
							break 'b21;
						} else {
							break 'b21;
						}
					}
					v101 = bsl_r(v47, splat(1u32 as u32), v42);
					v35 = v101;
					break 'b5;
				} else {
					v35 = v42;
					break 'b5;
				}
			}
		} else {
			v35 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v35;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id972e81e1e14d985(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<2>) {
	let mut v0: R<1>;
	let mut v12: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v35: bool;
	let mut v41: R<2>;
	'b3: {
		v0 = k;
		v12 = add_r(splat(472u32 as u32), mul_r(splat(8u32 as u32), a2));
		v15 = ldg_u64_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v12), 1);
		v16 = add_r(splat(376u32 as u32), a2);
		v19 = ldg_u8_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v0, v16), 1);
		v22 = cne_r(v19, splat(0u32 as u32));
		v23 = and_r(v0, v22);
		v24 = bic_r(v0, v22);
		v25 = any(&v23);
		if v25 {
			sta_u64_o(add64(splat64(a0 as u64), add64(v15, mul64(splat64(8u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1]))))), v23, a3);
			break 'b3;
		} else {
			break 'b3;
		}
	}
	v35 = any(&v24);
	if v35 {
		v41 = add64(splat64(a0 as u64), add64(v15, mul64(splat64(4u64 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])))));
		sta_u32_o(v41, v24, (lo::<1, 2>(a3)));
		return ;
	} else {
		return ;
	}
}

/// `rr_view`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn id9a9dddeab06a175(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>) {
	let mut v25: R<1>;
	let mut v51: u64;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: bool;
	let mut v65: u32;
	let mut v70: bool;
	let mut v86: u32;
	let mut v72: u32;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: bool;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	let mut v106: R<2>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v137: R<2>;
	let mut v139: R<1>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v145: R<2>;
	let mut v147: R<1>;
	let mut v151: R<2>;
	let mut v153: R<1>;
	let mut v155: R<2>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<2>;
	let mut v163: R<2>;
	let mut v165: R<1>;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v183: R<1>;
	let mut v184: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v202: R<1>;
	let mut v199: bool;
	let mut v206: R<1>;
	let mut v207: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v215: R<1>;
	let mut v217: R<1>;
	let mut v219: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v229: R<1>;
	let mut v230: u32;
	let mut v231: R<1>;
	let mut v245: R<1>;
	let mut v226: R<1>;
	let mut v227: bool;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v246: R<1>;
	let mut v251: R<2>;
	let mut v253: R<1>;
	let mut v257: R<2>;
	let mut v258: R<1>;
	let mut v260: R<2>;
	let mut v261: R<1>;
	let mut v263: R<2>;
	let mut v266: R<2>;
	let mut v268: R<1>;
	let mut v270: bool;
	let mut v312: R<2>;
	let mut v314: R<1>;
	let mut v315: R<1>;
	let mut v316: bool;
	let mut v274: u32;
	let mut v282: u32;
	let mut v320: R<1>;
	let mut v323: R<1>;
	let mut v286: R<2>;
	let mut v291: R<1>;
	let mut v294: R<2>;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v324: R<1>;
	let mut v325: bool;
	let mut v304: u32;
	let mut v327: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<1>;
	let mut v334: R<1>;
	let mut v335: R<1>;
	v25 = k;
	v51 = (l64(a0)[first(&v25) & 15] as u64);
	v53 = eq64(a0, splat64(v51 as u64));
	v54 = bic_r(v25, v53);
	v55 = (l64(a2)[first(&v25) & 15] as u64);
	v57 = eq64(a2, splat64(v55 as u64));
	v58 = bic_r(v25, v57);
	v59 = orr_r(v54, v58);
	v60 = any(&v59);
	if v60 {
		v65 = 0u32;
		'l3: loop {
			'b8: {
				sta_u32(add64(a2, splat64((((v65 as u64)).wrapping_mul(4u64)) as u64)), v25, splat(0u32 as u32));
				v70 = any(&v25);
				if v70 {
					v86 = v65.wrapping_add(1u32);
					if v70 {
						if ((v86 < 35u32)) {
							v65 = v86;
							continue 'l3;
						} else {
							v72 = v86;
							break 'b8;
						}
					} else {
						v72 = v86;
						break 'b8;
					}
				} else {
					v72 = v65;
					break 'b8;
				}
			}
			v73 = add64(a2, splat64(136u64 as u64));
			v75 = lt64(splat64(4294967295u64 as u64), a1);
			v76 = bic_r(v25, v75);
			sta_u32(v73, v25, (lo::<1, 2>(bsl_w(v76, a1, splat64(4294967295u64 as u64)))));
			v81 = lt64(a1, splat64(128u64 as u64));
			v82 = and_r(v25, v81);
			v83 = bic_r(v25, v82);
			v84 = any(&v83);
			if v84 {
				'b15: {
					v94 = add64(a2, splat64(4u64 as u64));
					v96 = lda_u32(add64(a0, splat64(24u64 as u64)), v83);
					sta_u32(v94, v83, v96);
					sta_u32(add64(a2, splat64(76u64 as u64)), v83, splat(255u32 as u32));
					sta_u32(add64(a2, splat64(80u64 as u64)), v83, splat(14641u32 as u32));
					v102 = add64(a2, splat64(92u64 as u64));
					v104 = lda_u32(add64(a0, splat64(16u64 as u64)), v83);
					sta_u32(v102, v83, v104);
					v106 = add64(a2, splat64(100u64 as u64));
					v108 = lda_u32(add64(a0, splat64(12u64 as u64)), v83);
					sta_u32(v106, v83, add_r(v108, splat(1u32 as u32)));
					v112 = lda_u32(add64(a0, splat64(0u64 as u64)), v83);
					v113 = ceq_r(v112, splat(1414548820u32 as u32));
					v114 = v113;
					v115 = and_r(v83, v114);
					v116 = any(&v115);
					if v116 {
						v120 = lda_u32(add64(a0, splat64(4u64 as u64)), v115);
						v122 = bsl_r(v115, ceq_r(v120, splat(927092801u32 as u32)), v113);
						v125 = v122;
						break 'b15;
					} else {
						v125 = v113;
						break 'b15;
					}
				}
				'b20: {
					v126 = v125;
					v127 = and_r(v83, v126);
					v128 = bic_r(v83, v126);
					v129 = any(&v127);
					if v129 {
						v132 = lda_u32(add64(a0, splat64(60u64 as u64)), v127);
						v133 = ceq_r(v132, splat(1u32 as u32));
						v134 = and_r(v133, splat(1));
						sta_u32(add64(a2, splat64(12u64 as u64)), v127, splat(17u32 as u32));
						v137 = add64(a2, splat64(20u64 as u64));
						v139 = lda_u32(add64(a0, splat64(32u64 as u64)), v127);
						sta_u32(v137, v127, v139);
						v141 = add64(a2, splat64(24u64 as u64));
						v143 = lda_u32(add64(a0, splat64(36u64 as u64)), v127);
						sta_u32(v141, v127, v143);
						v145 = add64(a2, splat64(28u64 as u64));
						v147 = lda_u32(add64(a0, splat64(56u64 as u64)), v127);
						sta_u32(v145, v127, v147);
						sta_u32(add64(a2, splat64(32u64 as u64)), v127, v134);
						v151 = add64(a2, splat64(36u64 as u64));
						v153 = lda_u32(add64(a0, splat64(64u64 as u64)), v127);
						sta_u32(v151, v127, v153);
						v155 = add64(a2, splat64(40u64 as u64));
						v156 = v133;
						v157 = bic_r(v127, v156);
						sta_u32(v155, v127, bsl_r(v157, splat(15u32 as u32), splat(12u32 as u32)));
						v160 = add64(a2, splat64(44u64 as u64));
						sta_u32(v160, v127, bsl_r(v157, splat(2290649225u32 as u32), splat(2863311531u32 as u32)));
						v163 = add64(a2, splat64(96u64 as u64));
						v165 = lda_u32(add64(a0, splat64(40u64 as u64)), v127);
						sta_u32(v163, v127, v165);
						v168 = lda_u32(add64(a0, splat64(48u64 as u64)), v127);
						v169 = bsl_r(v127, v168, splat(v72 as u32));
						v170 = lda_u32(v137, v127);
						v171 = cgt_r(v170, v169);
						v172 = v171;
						v173 = bic_r(v127, v172);
						v174 = lda_u32(v141, v173);
						v176 = orr_r(v171, cgt_r(v174, v169));
						v177 = v176;
						v178 = bic_r(v127, v177);
						v179 = lda_u32(v145, v178);
						v181 = orr_r(v176, cgt_r(v179, v169));
						v182 = v181;
						v183 = bic_r(v127, v182);
						v184 = lda_u32(v151, v183);
						v186 = orr_r(v181, cgt_r(v184, v169));
						v187 = v186;
						v188 = bic_r(v127, v187);
						v189 = lda_u32(v163, v188);
						v192 = orr_r(v186, cgt_r(v189, v169));
						v193 = and_r(v127, v192);
						v194 = any(&v193);
						if v194 {
							sta_u32(v94, v193, splat(0u32 as u32));
							v202 = orr_r(v82, v193);
							(v197, v198) = (v202, v169);
							break 'b20;
						} else {
							(v197, v198) = (v82, v169);
							break 'b20;
						}
					} else {
						(v197, v198) = (v82, splat(v72 as u32));
						break 'b20;
					}
				}
				'b25: {
					v199 = any(&v128);
					if v199 {
						'b27: {
							v206 = lda_u8(add64(a0, splat64(36u64 as u64)), v128);
							v207 = v206;
							v209 = lda_u8(add64(a0, splat64(37u64 as u64)), v128);
							v210 = v209;
							v212 = lda_u8(add64(a0, splat64(38u64 as u64)), v128);
							v213 = v212;
							v215 = orr_r(v207, R([{ let r = 0usize; vshlq_u32(v210.0[r], vdupq_n_s32((((4u32 as u32) % 32) as i32))) }]));
							v217 = orr_r(v215, R([{ let r = 0usize; vshlq_u32(v213.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))) }]));
							v219 = lda_u8(add64(a0, splat64(10u64 as u64)), v128);
							v222 = orr_r(v217, R([{ let r = 0usize; vshlq_u32(v219.0[r], vdupq_n_s32((((12u32 as u32) % 32) as i32))) }]));
							if v199 {
								(v229, v230, v231) = (v128, 0u32, v222);
								'l26: loop {
									v235 = lda_u8(add64(a0, splat64(((32u32.wrapping_add(v230) as u64)) as u64)), v229);
									v236 = v235;
									v238 = 16u32.wrapping_add(4u32.wrapping_mul(v230));
									v241 = bsl_r(v229, orr_r(v231, R([{ let r = 0usize; vshlq_u32(v236.0[r], vdupq_n_s32((((v238 as u32) % 32) as i32))) }])), v231);
									v242 = bic_r(v229, v197);
									v243 = any(&v242);
									if v243 {
										v274 = v230.wrapping_add(1u32);
										if v243 {
											if ((v274 < 4u32)) {
												(v229, v230, v231) = (v242, v274, v241);
												continue 'l26;
											} else {
												v245 = v241;
												break 'b27;
											}
										} else {
											v245 = v241;
											break 'b27;
										}
									} else {
										v245 = v241;
										break 'b27;
									}
								}
							} else {
								v245 = v222;
								break 'b27;
							}
						}
						'b39: {
							v246 = bic_r(v128, v197);
							sta_u32(add64(a2, splat64(12u64 as u64)), v246, splat(16u32 as u32));
							sta_u32(add64(a2, splat64(16u64 as u64)), v246, v245);
							v251 = add64(a2, splat64(20u64 as u64));
							v253 = lda_u32(add64(a0, splat64(44u64 as u64)), v246);
							sta_u32(v251, v246, v253);
							sta_u32(add64(a2, splat64(24u64 as u64)), v246, splat(1u32 as u32));
							v257 = add64(a2, splat64(28u64 as u64));
							v258 = add_r(splat(1u32 as u32), v207);
							sta_u32(v257, v246, v258);
							v260 = add64(a2, splat64(32u64 as u64));
							v261 = add_r(v258, v210);
							sta_u32(v260, v246, v261);
							v263 = add64(a2, splat64(36u64 as u64));
							sta_u32(v263, v246, add_r(v261, v213));
							v266 = add64(a2, splat64(40u64 as u64));
							v268 = lda_u32(add64(a0, splat64(40u64 as u64)), v246);
							sta_u32(v266, v246, v268);
							v270 = any(&v246);
							if v270 {
								v282 = 0u32;
								'l38: loop {
									v286 = add64(a2, splat64((((11u32.wrapping_add(v282) as u64)).wrapping_mul(4u64)) as u64));
									v291 = lda_u32(add64(a0, splat64(((48u32.wrapping_add(4u32.wrapping_mul(v282)) as u64)) as u64)), v246);
									sta_u32(v286, v246, v291);
									if v270 {
										v304 = v282.wrapping_add(1u32);
										if v270 {
											if ((v304 < 8u32)) {
												v282 = v304;
												continue 'l38;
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
							} else {
								break 'b39;
							}
						}
						v294 = add64(a2, splat64(96u64 as u64));
						v296 = lda_u32(add64(a0, splat64(80u64 as u64)), v246);
						sta_u32(v294, v246, v296);
						v299 = lda_u32(add64(a0, splat64(84u64 as u64)), v246);
						v300 = bsl_r(v246, v299, v198);
						v225 = v300;
						break 'b25;
					} else {
						v225 = v198;
						break 'b25;
					}
				}
				v226 = bic_r(v83, v197);
				v227 = any(&v226);
				if v227 {
					'b40: {
						v312 = cat_w(v225, R([vdupq_n_u32(0); 1]));
						v314 = lt64(a1, v312);
						v315 = and_r(v226, v314);
						v316 = any(&v315);
						if v316 {
							sta_u32(v94, v315, splat(0u32 as u32));
							v320 = orr_r(v197, v315);
							v323 = v320;
							break 'b40;
						} else {
							v323 = v197;
							break 'b40;
						}
					}
					v324 = bic_r(v226, v323);
					v325 = any(&v324);
					if v325 {
						v327 = add64(v312, splat64(7u64 as u64));
						v329 = and_r(v327, splat64(((!7u64)) as u64));
						v330 = add64(a2, splat64(120u64 as u64));
						v331 = lt64(v312, a1);
						v334 = and_r(v331, ge64(splat64(4294967295u64 as u64), v329));
						v335 = bic_r(v324, v334);
						sta_u32(v330, v324, bsl_r(v335, splat(0u32 as u32), (lo::<1, 2>(v329))));
						return ;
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
		i09f9ae91ea8571fd(cx, fp.wrapping_add(0), v25, v51, a1, v55);
		return ;
	}
}

