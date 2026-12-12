//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_xwalk`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f0c77fc4f7b837c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: bool, a4: R<2>, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v24: i32;
	let mut v28: u64;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: u64;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v51: R<1>;
	let mut v53: R<1>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: bool;
	let mut v112: R<1>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v146: R<1>;
	let mut v149: R<1>;
	let mut v141: bool;
	let mut v150: R<1>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<1>;
	let mut v163: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v169: R<1>;
	let mut v172: R<1>;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v177: bool;
	let mut v179: R<1>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	'b5: {
		v3 = k;
		v10 = R([vdupq_n_u32(0); 1]);
		v15 = 0u32;
		v24 = 0i32;
		v28 = (l64(a0)[first(&v3) & 7] as u64);
		v30 = eq64(a0, splat64(v28 as u64));
		v31 = bic_r(v3, v30);
		v32 = (l64(a4)[first(&v3) & 7] as u64);
		v34 = eq64(a4, splat64(v32 as u64));
		v35 = bic_r(v3, v34);
		v36 = orr_r(v31, v35);
		v37 = any(&v36);
		if v37 {
			'b6: {
				v39 = add64(a0, splat64(176u64 as u64));
				v40 = lda_u64(v39, v3);
				v42 = cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]));
				v44 = lda_u32_o(add64(v40, v42), v3);
				v47 = ceq_r(and_r(v44, splat(536870912u32 as u32)), splat(0u32 as u32));
				v48 = and_r(v3, v47);
				v49 = any(&v48);
				if v49 {
					v55 = i088e32fc70df2348(cx, fp.wrapping_add(12288), v48, a0, a1, a2, a3, a4, a5, false);
					(v58, v59) = (v48, v55);
					break 'b6;
				} else {
					(v58, v59) = (v10, splat(v15 as u32));
					break 'b6;
				}
			}
			v60 = bic_r(v3, v58);
			v61 = any(&v60);
			if v61 {
				v63 = lda_u64(v39, v60);
				v65 = lda_u32_o(add64(v63, v42), v60);
				v67 = and_r(R([{ let r = 0usize; vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
				v69 = lda_u64(add64(a0, splat64(184u64 as u64)), v60);
				v70 = lda_u64(v39, v60);
				v74 = lda_u32_o(add64(v70, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v60);
				v75 = idebbd5fad8a1e61e(cx, fp.wrapping_add(12288), v60, v69, v74);
				v77 = ceq_r(v75, splat(4294967295u32 as u32));
				v78 = and_r(v60, v77);
				v79 = bsl_r(v78, splat(0u32 as u32), v59);
				v80 = orr_r(v58, v78);
				v81 = bic_r(v60, v80);
				v82 = any(&v81);
				if v82 {
					'b13: {
						v86 = ceq_r(v67, splat(2u32 as u32));
						v87 = and_r(v81, v86);
						v88 = any(&v87);
						if v88 {
							v91 = i088e32fc70df2348(cx, fp.wrapping_add(12288), v87, a0, a1, a2, a3, a4, a5, true);
							v92 = bsl_r(v87, v91, v79);
							v93 = orr_r(v80, v87);
							(v96, v97) = (v93, v92);
							break 'b13;
						} else {
							(v96, v97) = (v80, v79);
							break 'b13;
						}
					}
					v98 = bic_r(v81, v96);
					v99 = any(&v98);
					if v99 {
						'b18: {
							v101 = i088e32fc70df2348(cx, fp.wrapping_add(12288), v98, a0, a1, a2, a3, a4, a5, false);
							if a3 {
								v104 = cgt_r(v101, splat(0u32 as u32));
								v107 = v104;
								break 'b18;
							} else {
								v107 = splat(if a3 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b21: {
							v108 = v107;
							v109 = bic_r(v98, v108);
							v110 = any(&v109);
							if v110 {
								v112 = i29940b8a87e8beef(cx, fp.wrapping_add(12288), v109, a0, a1, a2);
								v114 = bsl_r(v109, ceq_r(v112, R([vdupq_n_u32(0); 1])), v107);
								v117 = v114;
								break 'b21;
							} else {
								v117 = v107;
								break 'b21;
							}
						}
						v118 = v117;
						v119 = and_r(v98, v118);
						v120 = bsl_r(v119, v101, v97);
						v121 = orr_r(v96, v119);
						v122 = bic_r(v98, v121);
						v123 = any(&v122);
						if v123 {
							'b28: {
								v126 = ceq_r(v67, splat(4u32 as u32));
								v127 = and_r(v122, v126);
								v128 = bic_r(v122, v126);
								v129 = any(&v127);
								if v129 {
									'b29: {
										v132 = i963c4cc828d1f90a(cx, fp.wrapping_add(12288), v127, a0, a1, v75, splat(1u32 as u32), splat((1i64 as i32) as u32));
										v133 = i9e476a9a5f748a2a(cx, fp.wrapping_add(12288), v127, a0, a1, a2, v75, v132, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
										v134 = ceq_r(v133, R([vdupq_n_u32(0); 1]));
										v135 = v134;
										v136 = and_r(v127, v135);
										v137 = any(&v136);
										if v137 {
											v143 = i963c4cc828d1f90a(cx, fp.wrapping_add(12288), v136, a0, a1, v75, splat(0u32 as u32), splat((1i64 as i32) as u32));
											v144 = i9e476a9a5f748a2a(cx, fp.wrapping_add(12288), v136, a0, a1, a2, v75, v143, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
											v146 = bsl_r(v136, ceq_r(v144, R([vdupq_n_u32(0); 1])), v134);
											v149 = v146;
											break 'b29;
										} else {
											v149 = v134;
											break 'b29;
										}
									}
									v150 = and_r(v149, splat(1));
									v140 = v150;
									break 'b28;
								} else {
									v140 = splat(v24 as u32);
									break 'b28;
								}
							}
							'b32: {
								v141 = any(&v128);
								if v141 {
									v152 = add64(a0, splat64(192u64 as u64));
									v153 = lda_u64(v152, v128);
									v154 = lda_u64(v152, v128);
									v156 = lda_u32_o(add64(v154, splat64(324u64 as u64)), v128);
									v163 = lda_u32_o(add64(v153, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v156, a1), splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v128);
									v165 = i963c4cc828d1f90a(cx, fp.wrapping_add(12288), v128, a0, a1, v75, v67, v163);
									v166 = i9e476a9a5f748a2a(cx, fp.wrapping_add(12288), v128, a0, a1, a2, v75, v165, splat(4294967295u32 as u32), splat(4294967295u32 as u32));
									v169 = bsl_r(v128, and_r(ceq_r(v166, R([vdupq_n_u32(0); 1])), splat(1)), v140);
									v172 = v169;
									break 'b32;
								} else {
									v172 = v140;
									break 'b32;
								}
							}
							'b35: {
								v174 = cne_r(v172, R([vdupq_n_u32(0); 1]));
								v175 = and_r(v122, v174);
								v176 = bic_r(v122, v174);
								v177 = any(&v175);
								if v177 {
									v179 = i73fc007295305bc5(cx, fp.wrapping_add(12288), v175, a0, a1, a2, splat(2147483647u32 as u32), splat((1i64 as i32) as u32), a4, a5, v101);
									v182 = v179;
									break 'b35;
								} else {
									v182 = splat(v15 as u32);
									break 'b35;
								}
							}
							v184 = bsl_r(v122, bsl_r(v176, v101, v182), v120);
							v53 = v184;
							break 'b5;
						} else {
							v53 = v120;
							break 'b5;
						}
					} else {
						v53 = v97;
						break 'b5;
					}
				} else {
					v53 = v79;
					break 'b5;
				}
			} else {
				v53 = v59;
				break 'b5;
			}
		} else {
			v51 = i07a6a1639c4d8d6f(cx, fp.wrapping_add(0), v3, v28, a1, a2, a3, v32, a5);
			v53 = v51;
			break 'b5;
		}
	}
	return v53;
}

/// `wave_filter_scan_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f1d97b53fe00919(cx: Cx) {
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
	i1808618e1171e491(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_stats_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f28ccaff749e154(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v14: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v56: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u64;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u32;
	let mut v54: u32;
	'b3: {
		v2 = k;
		v9 = (fp as u64).wrapping_add(7424);
		v10 = (fp as u64).wrapping_add(55296);
		ic1330ad1bec6ca81(cx, fp.wrapping_add(35328), v2, a0, a1, a2, false, v9.wrapping_sub(v10));
		v14 = (((v9.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v15 = a1.wrapping_add(4u64);
		v16 = (((v15 as u64)) as *const u32).read_unaligned();
		v17 = i3da52405010071fc(cx, fp.wrapping_add(35328), v2, a0, v16);
		v18 = (fp as u64).wrapping_add(21248);
		v19 = (fp as u64).wrapping_add(38400);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(35328), v2, v17, v14, v18.wrapping_sub(v19));
		v22 = (((v15 as u64)) as *const u32).read_unaligned();
		v23 = i3da52405010071fc(cx, fp.wrapping_add(35328), v2, a0, v22);
		v24 = (fp as u64).wrapping_add(35328);
		core::ptr::copy((v18 as u64) as *const u8, (v24 as u64) as *mut u8, 64);
		v26 = (((v24 as u64)) as *const u64).read_unaligned();
		v28 = (((v26.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v28 != 0u32)) {
			v56 = 0u32;
			break 'b3;
		} else {
			v32 = (fp as u64).wrapping_add(25600);
			v33 = (fp as u64).wrapping_add(60416);
			i198dfdc27c6e68f2(cx, fp.wrapping_add(35328), v2, v9, v23, v32.wrapping_sub(v33));
			v36 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v32 as u64) as *const u8, (v36 as u64) as *mut u8, 288);
			v38 = (fp as u64).wrapping_add(35340);
			v39 = (((v38 as u64)) as *const u32).read_unaligned();
			v40 = (fp as u64).wrapping_add(35352);
			v41 = (((v40 as u64)) as *const u32).read_unaligned();
			v42 = v39.wrapping_mul(v41);
			v43 = (fp as u64).wrapping_add(35344);
			v44 = (((v43 as u64)) as *const u32).read_unaligned();
			v45 = (fp as u64).wrapping_add(35356);
			v46 = (((v45 as u64)) as *const u32).read_unaligned();
			v48 = v42.wrapping_add(v44.wrapping_mul(v46));
			v49 = (fp as u64).wrapping_add(35348);
			v50 = (((v49 as u64)) as *const u32).read_unaligned();
			v51 = (fp as u64).wrapping_add(35360);
			v52 = (((v51 as u64)) as *const u32).read_unaligned();
			v54 = v48.wrapping_add(v50.wrapping_mul(v52));
			v56 = v54;
			break 'b3;
		}
	}
	return v56;
}

/// `ch_rank_seen`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f2b507d78d7f220(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<1>, a6: R<1>, a7: u32, a8: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v14: R<1>;
	let mut v16: bool;
	let mut v22: u32;
	let mut v25: R<1>;
	let mut v26: u32;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: bool;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: u32;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v70: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v73: R<1>;
	let mut v79: bool;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: bool;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v92: R<2>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v99: R<2>;
	let mut v101: R<1>;
	let mut v104: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v114: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v134: R<1>;
	'b4: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 1]);
		v16 = false;
		v22 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a7)) {
			(v25, v26, v27, v28) = (v3, 0u32, splat(if v16 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				v29 = fla((fp as u64).wrapping_add(9216), 8);
				v30 = i771149c48bbe91de(cx, fp.wrapping_add(34304), v25, splat64(a0 as u64), splat64(a1 as u64), a2, a3, a6, splat(v26 as u32), v29);
				v31 = ceq_r(v30, splat(1u32 as u32));
				v32 = v31;
				v33 = and_r(v25, v32);
				v34 = ld64n((fp as u64).wrapping_add(9216) as u64);
				v37 = and_r(v31, eq64(v34, a8));
				v38 = and_r(v25, v37);
				v39 = bsl_r(v38, splat(if true { u32::MAX } else { 0 }), v27);
				v40 = orr_r(v28, v38);
				v41 = bic_r(v25, v40);
				v42 = any(&v41);
				if v42 {
					v51 = v26.wrapping_add(1u32);
					if v42 {
						if ((v51 < a7)) {
							(v25, v26, v27, v28) = (v41, v51, v39, v40);
							continue 'l3;
						} else {
							(v44, v45) = (v40, v39);
							break 'b4;
						}
					} else {
						(v44, v45) = (v40, v39);
						break 'b4;
					}
				} else {
					(v44, v45) = (v40, v39);
					break 'b4;
				}
			}
		} else {
			(v44, v45) = (v14, splat(if v16 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b12: {
		v46 = bic_r(v3, v44);
		v47 = any(&v46);
		if v47 {
			v59 = fla((fp as u64).wrapping_add(8960), 384);
			v60 = fla((fp as u64).wrapping_add(41728), 384);
			v61 = (fp as u64).wrapping_add(41728);
			v62 = (fp as u64).wrapping_add(98304);
			i5141742507aeb56d(cx, fp.wrapping_add(66560), v46, a0, v22, 0u32, a2, 1u32, a3, v61.wrapping_sub(v62));
			v65 = fla((fp as u64).wrapping_add(54272), 4);
			v67 = fla((fp as u64).wrapping_add(21248), 4);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(41728), &v46, 384);
			v70 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34304), v46, v59);
			(v75, v76, v77, v78) = (v46, v70, v45, v44);
			'l11: loop {
				'b19: {
					v79 = any(&v75);
					if v79 {
						v87 = cne_r(v76, splat(4294967295u32 as u32));
						v88 = and_r(v75, v87);
						v89 = any(&v88);
						if v89 {
							'b22: {
								v92 = ia3704515e25cf298(cx, fp.wrapping_add(41984), v88, a0, v22, v76, 2u32);
								v93 = eq64(v92, a4);
								v94 = v93;
								v95 = and_r(v88, v94);
								v96 = any(&v95);
								if v96 {
									v99 = ia3704515e25cf298(cx, fp.wrapping_add(41984), v95, a0, v22, v76, 3u32);
									v101 = bsl_r(v95, ge64s(v99, splat64((0i64 as i64) as u64)), v93);
									v104 = v101;
									break 'b22;
								} else {
									v104 = v93;
									break 'b22;
								}
							}
							'b25: {
								v106 = and_r(v104, cne_r(v76, a5));
								v107 = v106;
								v108 = and_r(v88, v107);
								v109 = any(&v108);
								if v109 {
									v111 = ia3704515e25cf298(cx, fp.wrapping_add(41984), v108, a0, v22, v76, 3u32);
									v112 = ia3704515e25cf298(cx, fp.wrapping_add(41984), v108, a0, v22, a6, 3u32);
									v114 = bsl_r(v108, lt64s(v111, v112), v106);
									v117 = v114;
									break 'b25;
								} else {
									v117 = v106;
									break 'b25;
								}
							}
							'b28: {
								v118 = v117;
								v119 = and_r(v88, v118);
								v120 = any(&v119);
								if v120 {
									v122 = i461224b8b6369f63(cx, fp.wrapping_add(34304), v119, a0, a1, a2, a3, v76, a8);
									v123 = bsl_r(v119, v122, v117);
									v126 = v123;
									break 'b28;
								} else {
									v126 = v117;
									break 'b28;
								}
							}
							v127 = v126;
							v128 = and_r(v88, v127);
							v129 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v77);
							v130 = orr_r(v78, v128);
							v131 = bic_r(v88, v130);
							v132 = any(&v131);
							if v132 {
								v134 = i5ab5cf44c6e2029e(cx, fp.wrapping_add(34304), v131, v59);
								(v75, v76, v77, v78) = (v131, v134, v129, v130);
								continue 'l11;
							} else {
								(v81, v82) = (v130, v129);
								break 'b19;
							}
						} else {
							(v81, v82) = (v78, v77);
							break 'b19;
						}
					} else {
						(v81, v82) = (v78, v77);
						break 'b19;
					}
				}
				v83 = bic_r(v46, v81);
				v84 = bsl_r(v83, splat(if false { u32::MAX } else { 0 }), v82);
				v73 = v84;
				break 'b12;
			}
		} else {
			v73 = v45;
			break 'b12;
		}
	}
	return v73;
}

/// `sk_vput`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f3368ef287933d1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v2: R<1>;
	let mut v8: R<1>;
	let mut v9: R<2>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: bool;
	let mut v13: R<1>;
	let mut v27: R<1>;
	let mut v29: R<2>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v36: R<2>;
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
					v29 = add64(splat64(a0 as u64), cat_w(v10, R([vdupq_n_u32(0); 1])));
					{ let i = words1(v10); stj_u8(v22, and_r(lo::<1, 2>(orr_r(v9, splat64(128u64 as u64))), splat(0xff)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
		v16 = add64(splat64(a0 as u64), cat_w(v13, R([vdupq_n_u32(0); 1])));
		stg_u8_o((0u64.wrapping_add((a0 as u64))) as *mut u8, v13, 1, v2, and_r(lo::<1, 2>(v9), splat(0xff)));
		return v14;
	}
}

/// `wave_gate_gate_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8f89128415a1bacd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v19: R<1>;
	let mut v50: R<1>;
	let mut v71: u32;
	let mut v73: u32;
	let mut v74: u32;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<2>;
	let mut v80: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v102: u64;
	let mut v103: u32;
	let mut v104: bool;
	let mut v111: bool;
	let mut v108: u32;
	let mut v109: bool;
	let mut v116: R<1>;
	let mut v121: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v126: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v133: bool;
	let mut v137: u32;
	let mut v138: u32;
	let mut v146: u32;
	let mut v147: u64;
	let mut v149: u32;
	let mut v153: bool;
	let mut v142: R<1>;
	let mut v143: bool;
	let mut v165: u32;
	let mut v166: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v181: u32;
	let mut v362: u32;
	let mut v363: u64;
	let mut v365: u32;
	let mut v367: u32;
	let mut v368: u32;
	let mut v370: u32;
	let mut v186: u64;
	let mut v187: u32;
	let mut v375: u32;
	let mut v376: u64;
	let mut v378: u64;
	let mut v380: u32;
	let mut v381: bool;
	let mut v385: u32;
	let mut v386: bool;
	let mut v389: bool;
	let mut v192: u64;
	let mut v193: u32;
	let mut v390: R<1>;
	let mut v391: R<1>;
	let mut v393: u32;
	let mut v202: R<1>;
	let mut v203: u32;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v219: R<1>;
	let mut v220: R<1>;
	let mut v207: u32;
	let mut v209: u32;
	let mut v215: u32;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v232: bool;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v238: u32;
	let mut v239: u64;
	let mut v241: u32;
	let mut v242: bool;
	let mut v287: u32;
	let mut v246: u32;
	let mut v248: u32;
	let mut v252: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v308: R<1>;
	let mut v257: u32;
	let mut v260: u32;
	let mut v309: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v262: u32;
	let mut v265: u64;
	let mut v266: u32;
	let mut v313: u64;
	let mut v314: u32;
	let mut v269: R<1>;
	let mut v272: R<1>;
	let mut v318: u64;
	let mut v319: u32;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v327: bool;
	let mut v332: u64;
	let mut v329: R<1>;
	let mut v339: R<1>;
	let mut v342: R<1>;
	let mut v275: R<1>;
	let mut v278: R<1>;
	let mut v330: bool;
	let mut v343: R<1>;
	let mut v344: R<1>;
	let mut v346: u32;
	let mut v351: R<1>;
	let mut v356: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (fp as u64).wrapping_add(7936);
	v76 = (fp as u64).wrapping_add(40960);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(24064), v19, v75.wrapping_sub(v76));
	v79 = fla((fp as u64).wrapping_add(7936), 176);
	v80 = (l64(v79)[first(&v19) & 7] as u64);
	core::ptr::copy((v80 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v82 = i1589d6829c219f01(cx, fp.wrapping_add(24064), v19, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v86 = i31c96e1c255d59d3(cx, fp.wrapping_add(24064), v19, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v73) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v102 = v101.wrapping_add(360u64);
			v103 = (((v102 as u64)) as *const u32).read_unaligned();
			v104 = (v103 != 0u32);
			if v104 {
				v111 = v104;
				break 'b5;
			} else {
				v108 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v109 = (v108 != 0u32);
				v111 = v109;
				break 'b5;
			}
		}
		if v111 {
			return ;
		} else {
			v116 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v121 = (((v100.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v123 = cge_r(v116, splat(v121 as u32));
			v124 = and_r(v19, v123);
			v125 = bic_r(v19, v124);
			v126 = any(&v125);
			if v126 {
				v129 = cne_r(v116, splat(0u32 as u32));
				v130 = and_r(v125, v129);
				v131 = orr_r(v124, v130);
				v132 = bic_r(v125, v131);
				v133 = any(&v132);
				if v133 {
					'b20: {
						'b19: {
							'b14: {
								v137 = (((v93.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v138 = (((v93 as u64)) as *const u32).read_unaligned();
								if ((v138 == 4u32)) {
									break 'b14;
								} else {
									if ((v138 == 3u32)) {
										break 'b14;
									} else {
										break 'b19;
									}
								}
							}
							v146 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v147 = i3da52405010071fc(cx, fp.wrapping_add(24064), v132, v75, v146);
							v149 = (((v147.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v153 = i420471b791297785(cx, fp.wrapping_add(24064), v132, v101, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v149)) as u64)));
							if ((!v153)) {
								break 'b20;
							} else {
								if v133 {
									v165 = (((v90.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v166 = i3da52405010071fc(cx, fp.wrapping_add(24064), v132, v75, v165);
									(((v166.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
									if ((v138 == 3u32)) {
										break 'b20;
									} else {
										break 'b19;
									}
								} else {
									break 'b19;
								}
							}
						}
						if v133 {
							v175 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v176 = i3da52405010071fc(cx, fp.wrapping_add(24064), v132, v75, v175);
							v178 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v179 = i3da52405010071fc(cx, fp.wrapping_add(24064), v132, v75, v178);
							v180 = v179.wrapping_add(352u64);
							v181 = (((v180 as u64)) as *const u32).read_unaligned();
							if ((v181 == 0u32)) {
								break 'b20;
							} else {
								v186 = v179.wrapping_add(356u64);
								v187 = (((v186 as u64)) as *const u32).read_unaligned();
								if ((v187 != 0u32)) {
									break 'b20;
								} else {
									if v133 {
										v192 = v179.wrapping_add(324u64);
										v193 = (((v192 as u64)) as *const u32).read_unaligned();
										if ((v193 != 0u32)) {
											(((v186 as u64)) as *mut u32).write_unaligned(1u32);
											break 'b20;
										} else {
											if v133 {
												'b47: {
													if v133 {
														(v202, v203, v204, v205) = (v132, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														'l46: loop {
															'b52: {
																v207 = v137.wrapping_mul(8u32).wrapping_add(v203);
																v209 = (((base_on(&v202, (v176.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
																v215 = (((base_on(&v202, (v176.wrapping_add(((v209.wrapping_add(128u32.wrapping_mul(v207)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																if ((!((v215 != 0u32)))) {
																	(v226, v227) = (v204, v205);
																	break 'b52;
																} else {
																	v232 = any(&v202);
																	if v232 {
																		'b67: {
																			v238 = (((v90.wrapping_add((((2u32.wrapping_add(v203) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																			v239 = i3da52405010071fc(cx, fp.wrapping_add(24064), v202, v75, v238);
																			v241 = (((v239.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																			v242 = (v241 == 810440018u32);
																			if v242 {
																				v246 = (((v239.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																				v248 = (((v239.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																				if ((v246 < v248)) {
																					v252 = v246;
																					break 'b67;
																				} else {
																					v252 = v248;
																					break 'b67;
																				}
																			} else {
																				v252 = 0u32;
																				break 'b67;
																			}
																		}
																		'b75: {
																			if v242 {
																				v257 = (((v239.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																				v260 = v257;
																				break 'b75;
																			} else {
																				v260 = 0u32;
																				break 'b75;
																			}
																		}
																		'b82: {
																			v262 = 384u32.wrapping_add(8u32.wrapping_mul(v203));
																			v265 = v179.wrapping_add(((v262.wrapping_add(4u32) as u64)));
																			v266 = (((v265 as u64)) as *const u32).read_unaligned();
																			if ((v260 > 0u32)) {
																				v269 = bsl_r(v202, splat(if true { u32::MAX } else { 0 }), v204);
																				v272 = v269;
																				break 'b82;
																			} else {
																				v272 = v204;
																				break 'b82;
																			}
																		}
																		'b91: {
																			if ((v252 > v266)) {
																				v275 = bsl_r(v202, splat(if true { u32::MAX } else { 0 }), v205);
																				v278 = v275;
																				break 'b91;
																			} else {
																				v278 = v205;
																				break 'b91;
																			}
																		}
																		if ((v138 == 2u32)) {
																			(((v179.wrapping_add(((v262 as u64))) as u64)) as *mut u32).write_unaligned(v266);
																			(((v265 as u64)) as *mut u32).write_unaligned(v252);
																			(v226, v227) = (v272, v278);
																			break 'b52;
																		} else {
																			(v226, v227) = (v272, v278);
																			break 'b52;
																		}
																	} else {
																		(v226, v227) = (v204, v205);
																		break 'b52;
																	}
																}
															}
															v228 = bic_r(v202, v131);
															v229 = any(&v228);
															if v229 {
																v287 = v203.wrapping_add(1u32);
																if v229 {
																	if ((v287 < 8u32)) {
																		(v202, v203, v204, v205) = (v228, v287, v226, v227);
																		continue 'l46;
																	} else {
																		(v219, v220) = (v226, v227);
																		break 'b47;
																	}
																} else {
																	(v219, v220) = (v226, v227);
																	break 'b47;
																}
															} else {
																(v219, v220) = (v226, v227);
																break 'b47;
															}
														}
													} else {
														(v219, v220) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
														break 'b47;
													}
												}
												v221 = bic_r(v132, v131);
												v222 = any(&v221);
												if v222 {
													if ((v138 == 2u32)) {
														break 'b20;
													} else {
														if v222 {
															'b74: {
																v300 = v219;
																v301 = and_r(v221, v300);
																v302 = any(&v301);
																if v302 {
																	(((v186 as u64)) as *mut u32).write_unaligned(2u32);
																	v308 = v301;
																	break 'b74;
																} else {
																	v308 = v50;
																	break 'b74;
																}
															}
															v309 = bic_r(v221, v308);
															v310 = bic_r(v309, v131);
															v311 = any(&v310);
															if v311 {
																'b89: {
																	v313 = v179.wrapping_add(364u64);
																	v314 = (((v313 as u64)) as *const u32).read_unaligned();
																	if ((v314 == 1u32)) {
																		v318 = v179.wrapping_add(372u64);
																		v319 = (((v318 as u64)) as *const u32).read_unaligned();
																		(((v318 as u64)) as *mut u32).write_unaligned(0u32);
																		if ((v319 != 0u32)) {
																			v332 = v179.wrapping_add(368u64);
																			(((v332 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v319));
																			v329 = v310;
																			break 'b89;
																		} else {
																			(((v313 as u64)) as *mut u32).write_unaligned(2u32);
																			v329 = v310;
																			break 'b89;
																		}
																	} else {
																		'b90: {
																			(((v313 as u64)) as *mut u32).write_unaligned(0u32);
																			v325 = ceq_r(v220, R([vdupq_n_u32(0); 1]));
																			v326 = and_r(v310, v325);
																			v327 = any(&v326);
																			if v327 {
																				(((v186 as u64)) as *mut u32).write_unaligned(1u32);
																				v339 = orr_r(v308, v326);
																				v342 = v339;
																				break 'b90;
																			} else {
																				v342 = v308;
																				break 'b90;
																			}
																		}
																		v343 = bic_r(v310, v342);
																		v344 = bic_r(v343, v131);
																		v329 = v344;
																		break 'b89;
																	}
																}
																v330 = any(&v329);
																if v330 {
																	v346 = (((v180 as u64)) as *const u32).read_unaligned();
																	if ((v346 >= 1024u32)) {
																		(((v186 as u64)) as *mut u32).write_unaligned(1u32);
																		{ let mut b = bits(&v329); if b != 0 { let a = [(v192 as u64); 8]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(6u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																		(((v102 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																		break 'b20;
																	} else {
																		if v330 {
																			v356 = (((v180 as u64)) as *const u32).read_unaligned();
																			(((v180 as u64)) as *mut u32).write_unaligned(v356.wrapping_add(1u32));
																			break 'b20;
																		} else {
																			break 'b20;
																		}
																	}
																} else {
																	break 'b20;
																}
															} else {
																break 'b20;
															}
														} else {
															break 'b20;
														}
													}
												} else {
													break 'b20;
												}
											} else {
												break 'b20;
											}
										}
									} else {
										break 'b20;
									}
								}
							}
						} else {
							break 'b20;
						}
					}
					v142 = bic_r(v132, v131);
					v143 = any(&v142);
					if v143 {
						v362 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v363 = i3da52405010071fc(cx, fp.wrapping_add(24064), v142, v75, v362);
						v365 = (((v93.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v367 = 320u32.wrapping_add(4u32.wrapping_mul(v365));
						v368 = v367.wrapping_add(4u32);
						v370 = (((v101.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						if ((v368 <= v370)) {
							'b39: {
								v375 = (((v90.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
								v376 = i3da52405010071fc(cx, fp.wrapping_add(24064), v142, v75, v375);
								v378 = v376.wrapping_add(((v367 as u64)));
								v380 = (((v363.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v381 = (v380 != 0u32);
								if v381 {
									v385 = (((v363.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
									v386 = (v385 == 0u32);
									v389 = v386;
									break 'b39;
								} else {
									v389 = v381;
									break 'b39;
								}
							}
							v390 = splat(if v389 { u32::MAX } else { 0 });
							v391 = bic_r(v142, v390);
							v393 = (words1(bsl_r(v391, splat(0u32 as u32), splat(1u32 as u32)))[first(&v142) & 7] as u32);
							(((v378 as u64)) as *mut u32).write_unaligned(v393);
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
			} else {
				return ;
			}
		}
	}
}

/// `wv_count_before`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fa02777e4306869(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v24: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	'b3: {
		v1 = k;
		v16 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a5), splat(2u32 as u32))));
		v19 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v1, v16), 1);
		v20 = i392ca9ffc67f56bc(cx, fp.wrapping_add(8192), v1, a0, a2, a3, a4, v19);
		v22 = ceq_r(v20, splat(4294967295u32 as u32));
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			v26 = i39a77b21ccc7692f(cx, fp.wrapping_add(8192), v23, a0, v19, v20, a4);
			v27 = bsl_w(v23, v26, splat64((0i64 as i64) as u64));
			v30 = v27;
			break 'b3;
		} else {
			v30 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v30;
}

/// `wave_join_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fca0625150ab260(cx: Cx) {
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
	i957ccf36dc91cf43(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `order_rank_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fdbcaa37d8c9aad(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v4: R<1>;
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<2>;
	let mut v53: u64;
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
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: R<2>;
	let mut v102: u64;
	let mut v103: u64;
	let mut v107: R<1>;
	let mut v109: u32;
	let mut v110: u64;
	let mut v111: R<1>;
	let mut v112: u32;
	let mut v113: R<1>;
	let mut v115: R<1>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<1>;
	v4 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(47104);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(30208), v4, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v4) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(30208), v4, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(30208), v4, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v46) as u64)));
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
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v4, v96);
			v98 = bic_r(v4, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 144);
				v102 = (fp as u64).wrapping_add(19968);
				v103 = (fp as u64).wrapping_add(44544);
				id94f34cb3c64bd07(cx, fp.wrapping_add(30208), v98, v48, v63, v66, v102.wrapping_sub(v103));
				v107 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(108u64)) as *const u8, iota(0), 144);
				v109 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v110 = i3da52405010071fc(cx, fp.wrapping_add(30208), v98, v48, v109);
				v111 = id8aef058566fb315(cx, fp.wrapping_add(30208), v98, v101);
				v112 = (((fp as u64).wrapping_add(19968).wrapping_add(108u64).wrapping_add(first(&v98) as u64 * 144)) as *const u32).read_unaligned();
				v113 = ibc1ab84006f5a0bc(cx, fp.wrapping_add(30208), v98, v101, v112, v89);
				v115 = add_r(v111, mul_r(splat(4u32 as u32), v113));
				v117 = add64(splat64(v110 as u64), cat_w(v115, R([vdupq_n_u32(0); 1])));
				v118 = fla((fp as u64).wrapping_add(20012), 144);
				v119 = ld_u32(((fp as u64).wrapping_add(20012)) as *const u8, iota(0), 144);
				stg_u32_o((0u64.wrapping_add((v110 as u64))) as *mut u8, v115, 1, v98, add_r(v119, v89));
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wave_retract_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8fe3210131e887ff(cx: Cx) {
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
	id7614693e0a70c56(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_xdoc`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i902cc8681bbc3287(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v33: R<1>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: u64;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v52: u64;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v63: u64;
	let mut v64: u64;
	let mut v68: u64;
	let mut v69: u64;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v16 = (l64(a0)[first(&v1) & 7] as u64);
		v18 = eq64(a0, splat64(v16 as u64));
		v19 = bic_r(v1, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = add64(a0, splat64(192u64 as u64));
				v23 = lda_u64(v22, v1);
				v24 = lda_u64(v22, v1);
				v26 = lda_u32_o(add64(v24, splat64(324u64 as u64)), v1);
				v33 = lda_u32_o(add64(v23, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v26, a1), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
				v34 = fla((fp as u64).wrapping_add(10240), 184);
				v35 = add64(a0, splat64(280u64 as u64));
				v36 = lda_u64(v35, v1);
				v38 = lda_u64(add64(a0, splat64(288u64 as u64)), v1);
				v40 = lda_u64(add64(a0, splat64(224u64 as u64)), v1);
				v41 = fla((fp as u64).wrapping_add(16128), 184);
				v42 = (l64(v36)[first(&v1) & 7] as u64);
				v44 = eq64(v36, splat64(v42 as u64));
				v45 = bic_r(v1, v44);
				v46 = orr_r(v19, v45);
				v47 = (l64(v38)[first(&v1) & 7] as u64);
				v49 = eq64(v38, splat64(v47 as u64));
				v50 = bic_r(v1, v49);
				v51 = orr_r(v46, v50);
				v52 = (l64(v40)[first(&v1) & 7] as u64);
				v54 = eq64(v40, splat64(v52 as u64));
				v55 = bic_r(v1, v54);
				v56 = orr_r(v51, v55);
				v57 = any(&v56);
				if v57 {
					v63 = (fp as u64).wrapping_add(16128);
					v64 = (fp as u64).wrapping_add(40960);
					i10304f121ca3ae62(cx, fp.wrapping_add(22528), v1, a0, v36, v33, v38, v40, v63.wrapping_sub(v64));
					break 'b6;
				} else {
					v68 = (fp as u64).wrapping_add(16128);
					v69 = (fp as u64).wrapping_add(40960);
					idfde787c0dc8e9a7(cx, fp.wrapping_add(22528), v1, v16, v42, v33, v47, v52, v68.wrapping_sub(v69));
					break 'b6;
				}
			}
			cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(16128), &v1, 184);
			v75 = lda_u64(add64(a0, splat64(176u64 as u64)), v1);
			v76 = lda_u64(v35, v1);
			v83 = lda_u64_o(add64(v76, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v33), splat(0u32 as u32)))), R([vdupq_n_u32(0); 1]))), v1);
			v84 = v83;
			v85 = lda_u64(v22, v1);
			v86 = ida1ff352dbc9f1fd(cx, fp.wrapping_add(22528), v1, v75, v34, v84, v85, a1, a2);
			v61 = v86;
			break 'b5;
		} else {
			v59 = ifd4c629a2a2e2812(cx, fp.wrapping_add(0), v1, v16, a1, a2);
			v61 = v59;
			break 'b5;
		}
	}
	return v61;
}

/// `semi_change_clear`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i908e27220f22eed8(cx: Cx) {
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
	ief2db216352bb9d0(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i909786a8fc876058(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: bool;
	let mut v16: R<1>;
	let mut v22: R<1>;
	let mut v23: u32;
	let mut v24: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v25: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v27: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v28: R<2>;
	let mut v42: u32;
	'b4: {
		v3 = k;
		v9 = (l64(a0)[first(&v3) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v3, v11);
		v13 = any(&v12);
		if v13 {
			v16 = lda_u32_o(add64(a0, splat64(344u64 as u64)), v3);
			(v22, v23, v24) = (v3, 0u32, splat64(2611923443488327891u64 as u64));
			'l3: loop {
				'b9: {
					v25 = any(&v22);
					if v25 {
						v31 = clt_r(splat(v23 as u32), v16);
						v32 = and_r(v22, v31);
						v33 = any(&v32);
						if v33 {
							v36 = ie0d6af2f688b4a7e(cx, fp.wrapping_add(2048), v32, a0, a1, splat(v23 as u32));
							v38 = i6d9471bc24792f2c(cx, fp.wrapping_add(2048), v32, 0u64, 0u32, v24, v36);
							v39 = bsl_w(v32, v38, v24);
							if v33 {
								v42 = v23.wrapping_add(1u32);
								(v22, v23, v24) = (v32, v42, v39);
								continue 'l3;
							} else {
								v27 = v39;
								break 'b9;
							}
						} else {
							v27 = v24;
							break 'b9;
						}
					} else {
						v27 = v24;
						break 'b9;
					}
				}
				v28 = i86097075667e1903(cx, fp.wrapping_add(2048), v3, 0u64, 0u32, v27, 24301u64);
				v20 = v28;
				break 'b4;
			}
		} else {
			v18 = i8b07daad1d1ca7ed(cx, fp.wrapping_add(0), v3, v9, a1);
			v20 = v18;
			break 'b4;
		}
	}
	return v20;
}

/// `clif_bloom_mask`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90cc3aab01dcb0d5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v23: R<2>;
	let mut v30: R<2>;
	let mut v37: R<2>;
	let mut v44: R<2>;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v53: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v23 = orr_r(splat64(0u64 as u64), shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (0u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v30 = orr_r(v23, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (6u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v37 = orr_r(v30, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (12u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v44 = orr_r(v37, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (18u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v51 = orr_r(v44, shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(cat_w(and_r(and_r((lo::<1, 2>(shr64(a2, (24u64 as u32) % 64))), splat(63u32 as u32)), splat(63u32 as u32)), R([vdupq_n_u32(0); 1]))), splat(63))));
			v55 = v51;
			break 'b3;
		} else {
			v53 = i7fed760ccd6e7ad1(cx, fp.wrapping_add(0), v4, v11, a1, a2);
			v55 = v53;
			break 'b3;
		}
	}
	return v55;
}

/// `wn_heap`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i90ec9d2c8287e219(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u64) {
	let mut v2: R<1>;
	let mut v10: R<2>;
	let mut v12: u32;
	let mut v13: u32;
	let mut v14: R<1>;
	let mut v16: u32;
	let mut v17: u32;
	let mut v19: R<1>;
	let mut v22: R<1>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	v2 = k;
	v10 = fla((fp as u64).wrapping_add(768), 8);
	v12 = (((a0.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	v13 = 384u32.wrapping_add(v12);
	v14 = add_r(a1, splat(8u32 as u32));
	v16 = (((a0.wrapping_add(384u64) as u64)) as *const u32).read_unaligned();
	v17 = 8u32.wrapping_mul(v16);
	v19 = add_r(add_r(v14, splat(v17 as u32)), splat(12u32 as u32));
	v22 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v19), 1);
	stj_u32(v2, add_r(splat(v13 as u32), v22), |j| (((fp as u64).wrapping_add(768)).wrapping_add(j as u64 * 8)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(772), 8);
	stj_u32(v2, a2, |j| (((fp as u64).wrapping_add(772)).wrapping_add(j as u64 * 8)) as *mut u8);
	v27 = fla((fp as u64).wrapping_add(1024), 8);
	cpyb((fp as u64).wrapping_add(1024).wrapping_add((a3 as u64)), (fp as u64).wrapping_add(768), &v2, 8);
	return ;
}

/// `wv_ends_here`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9109b34ddf5ae2c4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u32, a3: u32) -> bool {
	let mut v1: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: u32;
	let mut v24: bool;
	let mut v29: bool;
	let mut v27: bool;
	'b3: {
		v1 = k;
		v12 = (((a1.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v12.wrapping_mul(a2).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v20 = id4db7cafcfdc378e(cx, fp.wrapping_add(1536), v1, a0, v19, a3);
		v23 = (((a0.wrapping_add(((v20 as u64))) as u64)) as *const u32).read_unaligned();
		v24 = (v23 == 6u32);
		if v24 {
			v29 = v24;
			break 'b3;
		} else {
			v27 = (v23 == 8u32);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `change_rows_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91765f2966cf80d9(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v81: u32;
	let mut v82: bool;
	let mut v89: bool;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: R<1>;
	let mut v99: u32;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: u32;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7936), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v60 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v6, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v6, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v49) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v81 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v82 = (v81 != 0u32);
			if v82 {
				v89 = v82;
				break 'b5;
			} else {
				v86 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v87 = (v86 != 0u32);
				v89 = v87;
				break 'b5;
			}
		}
		if v89 {
			return ;
		} else {
			v94 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v107 = (((v71.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v107.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v113 = v68.wrapping_add(4u64);
					v114 = (((v113 as u64)) as *const u32).read_unaligned();
					v115 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v51, v114);
					v117 = (((v71.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v119 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v51, ((v117 as u32)));
					ia68689ccfdca79f0(cx, fp.wrapping_add(20480), v103, v115, v119);
					v121 = (((v113 as u64)) as *const u32).read_unaligned();
					v122 = i3da52405010071fc(cx, fp.wrapping_add(20480), v103, v51, v121);
					v123 = (((v113 as u64)) as *const u32).read_unaligned();
					v124 = i8dbd44ffb7156cf1(cx, fp.wrapping_add(20480), v103, v59, v123);
					v126 = (((v124.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i768f3e9b3b350051(cx, fp.wrapping_add(20480), v103, v122, v126);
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

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i918aa6c2e6972413(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
				if ((v61 != 0u64)) {
					(((v61.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v61.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v42)) {
					v74 = 0u32;
					'l13: loop {
						'b18: {
							v80 = ((v74.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v81 = a4.wrapping_add(v80);
							v82 = a5.wrapping_add(v80);
							v87 = (((v81.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v88 = (v87 != 0u32);
							if v88 {
								'b19: {
									v98 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v99 = (v98 != 0u32);
									if v99 {
										v113 = splat(if v99 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v120 = v81.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v121 = (((v120 as u64)) as *const u32).read_unaligned();
								(((v120 as u64)) as *mut u32).write_unaligned(v121.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
								if ((v137 < v42)) {
									v74 = v137;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

/// `sk_varint`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i919159514861af8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v2: R<1>;
	let mut v4: R<1>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v19: u64;
	let mut v21: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v31: R<2>;
	let mut v32: u64;
	let mut v35: R<2>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v48: u32;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v58: R<2>;
	'b4: {
		v2 = k;
		v4 = R([vdupq_n_u32(0); 1]);
		v10 = 0u64;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(0u64 as u64), splat64(v10 as u64), v4);
			'l3: loop {
				'b9: {
					v28 = ic0eee471cd76d712(cx, fp.wrapping_add(1536), v23, a0);
					v29 = v28;
					v31 = cat_w(and_r(v29, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
					v32 = (v24 as u64);
					v35 = bsl_w(v23, orr_r(v25, shl64(v31, (v32 as u32) % 64)), v25);
					v38 = ceq_r(and_r(v29, splat(128u32 as u32)), splat(0u32 as u32));
					v39 = and_r(v23, v38);
					v40 = bsl_w(v39, v35, v26);
					v41 = orr_r(v27, v39);
					v42 = bic_r(v23, v41);
					v43 = any(&v42);
					if v43 {
						v48 = v24.wrapping_add(7u32);
						if v43 {
							if ((v48 < 64u32)) {
								(v23, v24, v25, v26, v27) = (v42, v48, v35, v40, v41);
								continue 'l3;
							} else {
								break 'b9;
							}
						} else {
							break 'b9;
						}
					} else {
						break 'b9;
					}
				}
				v45 = bic_r(v2, v41);
				v46 = any(&v45);
				if v46 {
					sta_u8_o(add64(a0, splat64(16u64 as u64)), v45, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
					v58 = bsl_w(v45, splat64(0u64 as u64), v40);
					v21 = v58;
					break 'b4;
				} else {
					v21 = v40;
					break 'b4;
				}
			}
		} else {
			v19 = ib553a954b8d9f8c5(cx, fp.wrapping_add(0), v2, v12);
			v21 = splat64(v19 as u64);
			break 'b4;
		}
	}
	return v21;
}

/// `consolidate_enc_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i91cbbf3675a98e94(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = ib7622d25288826ef(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `merge_pscan_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9200e8edee9b5ba8(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v67: u64;
	let mut v69: u64;
	let mut v82: u32;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v96: bool;
	let mut v106: u32;
	let mut v107: bool;
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v146: u32;
	let mut v148: u32;
	let mut v151: u32;
	v6 = k;
	v43 = 0u32;
	v44 = (((a3 as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7680);
	v52 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
	v55 = fla((fp as u64).wrapping_add(7680), 176);
	v56 = (l64(v55)[first(&v6) & 7] as u64);
	core::ptr::copy((v56 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v6, v59);
	v61 = bic_r(v6, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v44 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v51 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
				if ((v69 != 0u64)) {
					(((v69.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(0u32);
					(((v69.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v46)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v44) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v96 = (v95 != 0u32);
							if v96 {
								'b19: {
									v106 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v107 = (v106 != 0u32);
									if v107 {
										v121 = splat(if v107 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v117 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v119 = bsl_r(v61, splat(if ((v117 != 0u32)) { u32::MAX } else { 0 }), splat(if v107 { u32::MAX } else { 0 }));
										v121 = v119;
										break 'b19;
									}
								}
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
								v110 = v123;
								break 'b18;
							} else {
								v110 = splat(if v96 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v111 = v110;
							v112 = and_r(v61, v111);
							v113 = any(&v112);
							if v113 {
								v128 = v89.wrapping_add((((160u32.wrapping_add(v44) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v111);
							if v113 {
								v139 = a1.wrapping_add((((v82.wrapping_mul(v48) as u64)).wrapping_mul(4u64)));
								v143 = if725f27dee128ad2(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
						if v62 {
							v151 = v82.wrapping_add(1u32);
							if v62 {
								if ((v151 < v46)) {
									v82 = v151;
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `probe_val`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i924faa1ecbb7d1f6(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i55d2704a3a1bac32(cx, fp.wrapping_add(1024), v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `wv_find`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9261b1f4aad586ed(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: R<1>, a11: u32, a12: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v21: u32;
	let mut v23: u32;
	let mut v24: u32;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v51: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: bool;
	let mut v74: u32;
	'b4: {
		v1 = k;
		v17 = R([vdupq_n_u32(0); 1]);
		v21 = 0u32;
		v23 = (((a7.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
		v24 = v23.wrapping_sub(1u32);
		v25 = ie66c98f1dc85310a(cx, fp.wrapping_add(11776), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10);
		v26 = and_r(v25, splat(v24 as u32));
		if ((0u32 <= v24)) {
			(v29, v30, v31, v32, v33) = (v1, v26, splat(v21 as u32), v17, 0u32);
			'l3: loop {
				'b7: {
					v37 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v30), splat(0u32 as u32))));
					v40 = ld_u32(base_on(&v29, 0u64.wrapping_add((a7 as u64))), ix_on(v29, v37), 1);
					v42 = ceq_r(v40, splat(0u32 as u32));
					v43 = and_r(v29, v42);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v31);
					v45 = orr_r(v32, v43);
					v46 = bic_r(v29, v45);
					v47 = any(&v46);
					if v47 {
						v57 = i43f943806fd7e63a(cx, fp.wrapping_add(11776), v46, a0, a1, a2, a3, a4, a5, a6, a8, a9, a10, sub_r(v40, splat(1u32 as u32)), a11, a12);
						v58 = v57;
						v59 = and_r(v46, v58);
						v60 = bsl_r(v59, v30, v44);
						v61 = orr_r(v45, v59);
						v62 = bic_r(v46, v61);
						v65 = bsl_r(v62, and_r(add_r(v30, splat(1u32 as u32)), splat(v24 as u32)), v30);
						(v68, v69, v70) = (v61, v65, v60);
						break 'b7;
					} else {
						(v68, v69, v70) = (v45, v30, v44);
						break 'b7;
					}
				}
				v71 = bic_r(v29, v68);
				v72 = any(&v71);
				if v72 {
					v74 = v33.wrapping_add(1u32);
					if v72 {
						if ((v74 <= v24)) {
							(v29, v30, v31, v32, v33) = (v71, v69, v70, v68, v74);
							continue 'l3;
						} else {
							(v49, v50) = (v68, v70);
							break 'b4;
						}
					} else {
						(v49, v50) = (v68, v70);
						break 'b4;
					}
				} else {
					(v49, v50) = (v68, v70);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v17, splat(v21 as u32));
			break 'b4;
		}
	}
	v51 = bic_r(v1, v49);
	return bsl_r(v51, splat(4294967295u32 as u32), v50);
}

/// `layer_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92962890b03ced1b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v15: u64;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: u32;
	let mut v22: u64;
	let mut v24: u32;
	let mut v27: R<1>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	'b3: {
		v2 = k;
		v15 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v17 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v18 = (((a0 as u64)) as *const u64).read_unaligned();
		v20 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v22 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
		if ((v15 != 0u64)) {
			{ let b = bits(&v2); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v15 as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		if v17 {
			v32 = i444c28474b8b5ac1(cx, fp.wrapping_add(3584), v2, v18, sub_r(a1, splat(v20 as u32)), a2);
			v36 = v32;
			break 'b6;
		} else {
			if ((v22 == 0u64)) {
				v38 = ica071c308dd8474e(cx, fp.wrapping_add(5120), v2, v18, 0u32, a1, a2, 0u64);
				v39 = v38;
				v36 = v39;
				break 'b6;
			} else {
				if ((v24 == 2u32)) {
					v44 = i201c04e4793a164d(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v44;
					break 'b6;
				} else {
					v47 = i34f02944c5d0bbaa(cx, fp.wrapping_add(3584), v2, v22, sub_r(a1, splat(v20 as u32)), a2);
					v36 = v47;
					break 'b6;
				}
			}
		}
	}
	return v36;
}

/// `wv_gput`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92a35352c7d480cd(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>, a7: R<2>, a8: R<1>, a9: R<1>, a10: R<2>, a11: u32, a12: u32) {
	let mut v1: R<1>;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<2>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: u32;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: bool;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: bool;
	let mut v71: R<1>;
	let mut v72: u32;
	let mut v67: R<1>;
	let mut v73: bool;
	let mut v68: R<1>;
	let mut v69: bool;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v160: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v85: R<1>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: u64;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: u64;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: u64;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: u64;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: u64;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: u64;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: u64;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v168: u32;
	let mut v142: R<2>;
	let mut v144: R<1>;
	let mut v145: bool;
	let mut v147: u32;
	v1 = k;
	v19 = R([vdupq_n_u32(0); 1]);
	v23 = lda_u32_o(add64(a7, splat64(328u64 as u64)), v1);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = add64(a10, splat64(4u64 as u64));
	v26 = lda_u32(v25, v1);
	v27 = add64(a10, splat64(16u64 as u64));
	v28 = lda_u32(v27, v1);
	v29 = i7194f6c74155b796(cx, fp.wrapping_add(12800), v1, a0, a1, a2, a3, a4, a5, a6, a8, a9, v26, v28);
	v30 = and_r(v29, v24);
	(v32, v33, v34, v35) = (v1, 0u32, v30, v19);
	'l1: loop {
		v36 = any(&v32);
		if v36 {
			v39 = cle_r(splat(v33 as u32), v24);
			v40 = and_r(v32, v39);
			v41 = any(&v40);
			if v41 {
				'b8: {
					v44 = i2f3134f6c76c3998(cx, fp.wrapping_add(12800), v40, a7, v34, 0u32);
					v46 = add64(a7, cat_w(v44, R([vdupq_n_u32(0); 1])));
					v47 = { let mut b = bits(&v40); let mut o = [0; 8]; if b != 0 { let a = l64(v46);   while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
					v49 = ceq_r(v47, splat(0u32 as u32));
					v50 = and_r(v40, v49);
					v51 = any(&v50);
					if v51 {
						v55 = { let mut b = bits(&v50); let mut o = [0; 8]; if b != 0 { let a = l64(v46); let xs = words1(splat(0u32 as u32)); let ys = words1(add_r(a8, splat(1u32 as u32))); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
						v56 = bsl_r(v50, v55, v47);
						v59 = v56;
						break 'b8;
					} else {
						v59 = v47;
						break 'b8;
					}
				}
				'b12: {
					v61 = ceq_r(v59, splat(0u32 as u32));
					v62 = and_r(v40, v61);
					v63 = any(&v62);
					if v63 {
						(v71, v72) = (v62, 0u32);
						'l11: loop {
							'b19: {
								v73 = any(&v71);
								if v73 {
									v78 = lda_u32(v25, v71);
									v80 = clt_r(splat(v72 as u32), v78);
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										'b25: {
											v85 = icebda01ad32e0f0c(cx, fp.wrapping_add(12800), v81, a7, v34);
											v89 = add64(a7, cat_w(add_r(v85, splat(8u32.wrapping_mul(v72) as u32)), R([vdupq_n_u32(0); 1])));
											v90 = fla((fp as u64).wrapping_add(22272), 296);
											v91 = (l64(a0)[first(&v81) & 7] as u64);
											v93 = eq64(a0, splat64(v91 as u64));
											v94 = bic_r(v81, v93);
											v95 = (l64(a1)[first(&v81) & 7] as u64);
											v97 = eq64(a1, splat64(v95 as u64));
											v98 = bic_r(v81, v97);
											v99 = orr_r(v94, v98);
											v100 = (l64(a2)[first(&v81) & 7] as u64);
											v102 = eq64(a2, splat64(v100 as u64));
											v103 = bic_r(v81, v102);
											v104 = orr_r(v99, v103);
											v105 = (l64(a3)[first(&v81) & 7] as u64);
											v107 = eq64(a3, splat64(v105 as u64));
											v108 = bic_r(v81, v107);
											v109 = orr_r(v104, v108);
											v110 = (l64(a4)[first(&v81) & 7] as u64);
											v112 = eq64(a4, splat64(v110 as u64));
											v113 = bic_r(v81, v112);
											v114 = orr_r(v109, v113);
											v115 = (l64(a5)[first(&v81) & 7] as u64);
											v117 = eq64(a5, splat64(v115 as u64));
											v118 = bic_r(v81, v117);
											v119 = orr_r(v114, v118);
											v120 = (l64(a6)[first(&v81) & 7] as u64);
											v122 = eq64(a6, splat64(v120 as u64));
											v123 = bic_r(v81, v122);
											v124 = orr_r(v119, v123);
											v125 = any(&v124);
											if v125 {
												v128 = (fp as u64).wrapping_add(22272);
												v129 = (fp as u64).wrapping_add(59904);
												i9a65f384a09a7f93(cx, fp.wrapping_add(32256), v81, a0, a1, a2, a3, a4, a5, a6, v128.wrapping_sub(v129));
												break 'b25;
											} else {
												v133 = (fp as u64).wrapping_add(22272);
												v134 = (fp as u64).wrapping_add(59904);
												i034482c08bcce23d(cx, fp.wrapping_add(32256), v81, v91, v95, v100, v105, v110, v115, v120, v133.wrapping_sub(v134));
												break 'b25;
											}
										}
										v142 = i6086090d394f9930(cx, fp.wrapping_add(32256), v81, v90, a8, add_r(a9, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v72))) as u32)));
										sta_u64(v89, v81, v142);
										v144 = bic_r(v81, v35);
										v145 = any(&v144);
										if v145 {
											v147 = v72.wrapping_add(1u32);
											(v71, v72) = (v144, v147);
											continue 'l11;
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
							v75 = bic_r(v62, v35);
							v76 = orr_r(v35, v75);
							v67 = v76;
							break 'b12;
						}
					} else {
						v67 = v35;
						break 'b12;
					}
				}
				'b20: {
					v68 = bic_r(v40, v67);
					v69 = any(&v68);
					if v69 {
						v150 = lda_u32(v25, v68);
						v151 = lda_u32(v27, v68);
						v153 = i9eeefaa621f52091(cx, fp.wrapping_add(12800), v68, a0, a1, a2, a3, a4, a5, a6, a8, a9, v150, v151, sub_r(v59, splat(1u32 as u32)), a11, a12);
						v154 = v153;
						v155 = and_r(v68, v154);
						v156 = orr_r(v67, v155);
						v157 = bic_r(v68, v156);
						v160 = bsl_r(v157, and_r(add_r(v34, splat(1u32 as u32)), v24), v34);
						(v163, v164) = (v156, v160);
						break 'b20;
					} else {
						(v163, v164) = (v67, v34);
						break 'b20;
					}
				}
				v165 = bic_r(v40, v163);
				v166 = any(&v165);
				if v166 {
					v168 = v33.wrapping_add(1u32);
					(v32, v33, v34, v35) = (v165, v168, v164, v163);
					continue 'l1;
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

/// `wv_given`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i92a74e1187c197af(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: u32;
	let mut v47: R<1>;
	let mut v50: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	let mut v59: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v79: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: R<1>;
	let mut v86: bool;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v96: u32;
	let mut v100: R<1>;
	let mut v103: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: bool;
	let mut v112: R<1>;
	let mut v116: R<1>;
	let mut v117: u32;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: bool;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v139: u32;
	let mut v140: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: bool;
	let mut v124: R<1>;
	let mut v125: R<1>;
	let mut v150: R<2>;
	let mut v151: R<1>;
	let mut v154: R<1>;
	let mut v157: R<2>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v170: R<1>;
	let mut v172: R<1>;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v175: bool;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v183: R<2>;
	let mut v184: R<1>;
	let mut v187: R<1>;
	let mut v188: R<2>;
	let mut v189: R<1>;
	let mut v192: R<1>;
	let mut v198: R<1>;
	let mut v201: R<1>;
	let mut v180: R<1>;
	let mut v181: bool;
	let mut v202: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: R<1>;
	let mut v207: u32;
	'b3: {
		v4 = k;
		v27 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v32 = add_r(a3, splat(4u32 as u32));
		v35 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v4, v32), 1);
		v36 = i66bf22d8191d49a1(cx, fp.wrapping_add(12288), v4, v27, v35);
		v37 = ceq_r(v36, splat(4294967295u32 as u32));
		v38 = v37;
		v39 = bic_r(v4, v38);
		v40 = any(&v39);
		if v40 {
			v43 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v47 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v43 as u32), a1), splat(1u32 as u32))));
			v50 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v39, v47), 1);
			v54 = add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v50), splat(0u32 as u32))));
			v57 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v39, v54), 1);
			v59 = bsl_r(v39, cne_r(v57, v36), v37);
			v62 = v59;
			break 'b3;
		} else {
			v62 = v37;
			break 'b3;
		}
	}
	'b6: {
		v63 = v62;
		v64 = bic_r(v4, v63);
		v65 = any(&v64);
		if v65 {
			v67 = a0.wrapping_add(200u64);
			v69 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v73 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v69 as u32), a1), splat(1u32 as u32))));
			v76 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v64, v73), 1);
			v77 = i3b28df901432a594(cx, fp.wrapping_add(12288), v64, v67, v76);
			v79 = bsl_r(v64, ceq_r(v77, R([vdupq_n_u32(0); 1])), v62);
			v82 = v79;
			break 'b6;
		} else {
			v82 = v62;
			break 'b6;
		}
	}
	'b11: {
		v83 = v82;
		v84 = and_r(v4, v83);
		v85 = bic_r(v4, v84);
		v86 = any(&v85);
		if v86 {
			v91 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v36), splat(2u32 as u32))));
			v94 = ldg_u32_o((0u64.wrapping_add((v27 as u64))) as *const u8, ix_on(v85, v91), 1);
			v96 = (((v31.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v100 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v96 as u32), a1), splat(4u32 as u32))));
			v103 = ldg_u32_o((0u64.wrapping_add((v31 as u64))) as *const u8, ix_on(v85, v100), 1);
			v105 = ceq_r(v94, splat(4294967295u32 as u32));
			v106 = and_r(v85, v105);
			v107 = orr_r(v84, v106);
			v108 = bic_r(v85, v107);
			v109 = any(&v108);
			if v109 {
				(v116, v117, v118, v119) = (v108, 0u32, splat(if false { u32::MAX } else { 0 }), v107);
				'l12: loop {
					'b17: {
						v120 = any(&v116);
						if v120 {
							v127 = add_r(a3, splat(8u32 as u32));
							v130 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v116, v127), 1);
							v132 = clt_r(splat(v117 as u32), v130);
							v133 = and_r(v116, v132);
							v134 = any(&v133);
							if v134 {
								'b20: {
									v139 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v117)));
									v140 = add_r(a3, splat(v139 as u32));
									v143 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v133, v140), 1);
									v144 = ceq_r(v143, splat(3u32 as u32));
									v145 = v144;
									v146 = and_r(v133, v145);
									v147 = any(&v146);
									if v147 {
										v150 = i0fb63423ff161ce3(cx, fp.wrapping_add(12288), v146, a0, v27, v36, v94, v103, v117);
										v151 = add_r(v140, splat(4u32 as u32));
										v154 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v146, v151), 1);
										v157 = i51703446e5a1ccb5(cx, fp.wrapping_add(12288), v146, a0, v27, v36, v94, v103, and_r(R([{ let r = 0usize; vshlq_u32(v154.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32)));
										v159 = bsl_r(v146, ne64(v150, v157), v144);
										v162 = v159;
										break 'b20;
									} else {
										v162 = v144;
										break 'b20;
									}
								}
								'b25: {
									v163 = v162;
									v164 = and_r(v133, v163);
									v165 = bsl_r(v164, splat(if false { u32::MAX } else { 0 }), v118);
									v166 = orr_r(v119, v164);
									v167 = bic_r(v133, v166);
									v168 = any(&v167);
									if v168 {
										'b26: {
											v170 = ceq_r(v143, splat(4u32 as u32));
											v172 = orr_r(v170, ceq_r(v143, splat(5u32 as u32)));
											v173 = v172;
											v174 = and_r(v167, v173);
											v175 = any(&v174);
											if v175 {
												v183 = i0fb63423ff161ce3(cx, fp.wrapping_add(12288), v174, a0, v27, v36, v94, v103, v117);
												v184 = add_r(v140, splat(8u32 as u32));
												v187 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v184), 1);
												v188 = cat_w(v187, R([vdupq_n_u32(0); 1]));
												v189 = add_r(v140, splat(12u32 as u32));
												v192 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v174, v189), 1);
												v198 = bsl_r(v174, ne64(v183, orr_r(v188, shl64(cat_w(v192, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64))), v172);
												v201 = v198;
												break 'b26;
											} else {
												v201 = v172;
												break 'b26;
											}
										}
										v202 = v201;
										v203 = and_r(v167, v202);
										v204 = bsl_r(v203, splat(if false { u32::MAX } else { 0 }), v165);
										v205 = orr_r(v166, v203);
										(v178, v179) = (v205, v204);
										break 'b25;
									} else {
										(v178, v179) = (v166, v165);
										break 'b25;
									}
								}
								v180 = bic_r(v133, v178);
								v181 = any(&v180);
								if v181 {
									v207 = v117.wrapping_add(1u32);
									(v116, v117, v118, v119) = (v180, v207, v179, v178);
									continue 'l12;
								} else {
									(v122, v123) = (v178, v179);
									break 'b17;
								}
							} else {
								(v122, v123) = (v119, v118);
								break 'b17;
							}
						} else {
							(v122, v123) = (v119, v118);
							break 'b17;
						}
					}
					v124 = bic_r(v108, v122);
					v125 = bsl_r(v124, splat(if true { u32::MAX } else { 0 }), v123);
					v112 = v125;
					break 'b11;
				}
			} else {
				v112 = splat(if false { u32::MAX } else { 0 });
				break 'b11;
			}
		} else {
			v112 = splat(if false { u32::MAX } else { 0 });
			break 'b11;
		}
	}
	return v112;
}

