//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `wv_present`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9aa3ab0f60e5e0d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>, a4: R<1>, a5: R<1>, a6: R<1>, a7: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v47: R<2>;
	let mut v49: R<1>;
	let mut v52: R<1>;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: bool;
	let mut v65: R<1>;
	let mut v66: u32;
	let mut v63: R<1>;
	let mut v67: bool;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v90: u64;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v94: R<1>;
	let mut v95: bool;
	let mut v69: R<2>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v98: u32;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v109: R<2>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v125: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v157: R<1>;
	let mut v159: R<1>;
	let mut v162: R<1>;
	let mut v163: R<1>;
	'b3: {
		v3 = k;
		v32 = lda_u32(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a3), splat(1u32 as u32)))), R([vdupq_n_u32(0); 1]))), v3);
		v33 = sub_r(v32, splat(1u32 as u32));
		v35 = lda_u32(add64(a2, splat64(44u64 as u64)), v3);
		v36 = ceq_r(v35, splat(4u32 as u32));
		v37 = v36;
		v38 = and_r(v3, v37);
		v40 = lda_u32(add64(a2, splat64(36u64 as u64)), v38);
		v42 = and_r(v36, ceq_r(v40, splat(1u32 as u32)));
		v43 = v42;
		v44 = and_r(v3, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v44, a0, a1, a3, a5, a6, v33);
			v49 = lda_u32(add64(a2, splat64(40u64 as u64)), v44);
			v52 = bsl_r(v44, ge64s(v47, cat_w(v49, R([vdupq_n_u32(0); 1]))), v42);
			v55 = v52;
			break 'b3;
		} else {
			v55 = v42;
			break 'b3;
		}
	}
	'b7: {
		v56 = v55;
		v57 = and_r(v3, v56);
		v58 = bic_r(v3, v57);
		v59 = any(&v58);
		if v59 {
			(v65, v66) = (v58, 0u32);
			'l6: loop {
				'b12: {
					v67 = any(&v65);
					if v67 {
						v83 = clt_r(splat(v66 as u32), v33);
						v84 = and_r(v65, v83);
						v85 = any(&v84);
						if v85 {
							v88 = fla((cx.fp as u64).wrapping_add(8960), 128);
							v90 = ((v66 as u64)).wrapping_mul(8u64);
							v91 = add64(v88, splat64(v90 as u64));
							v92 = i035c107e9d18b800(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v84, a0, a1, a3, a5, a6, splat(v66 as u32));
							{ let i = words1(iota(0)); stj_u64(v84, v92, |j| (((cx.fp as u64).wrapping_add(8960).wrapping_add((v90 as u64))).wrapping_add(i[j] as u64 * 128)) as *mut u8); }
							v94 = bic_r(v84, v57);
							v95 = any(&v94);
							if v95 {
								v98 = v66.wrapping_add(1u32);
								(v65, v66) = (v94, v98);
								continue 'l6;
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
				v69 = fla((cx.fp as u64).wrapping_add(8960), 128);
				v70 = i62dbf567115db44c(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v58, a0, a1, a2, a4, v69, v33);
				v71 = ceq_r(v70, splat(0u32 as u32));
				v75 = orr_r(v71, cne_r(and_r(v70, splat(2147483648u32 as u32)), splat(0u32 as u32)));
				v76 = and_r(v58, v75);
				v77 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v78 = orr_r(v57, v76);
				v79 = bic_r(v58, v78);
				v80 = any(&v79);
				if v80 {
					'b19: {
						v102 = sub_r(and_r(v70, splat(268435455u32 as u32)), splat(1u32 as u32));
						v103 = a7;
						v104 = and_r(v79, v103);
						v105 = any(&v104);
						if v105 {
							v109 = lda_u64(add64(a2, splat64(8u64 as u64)), v104);
							v114 = lda_u32(add64(v109, cat_w(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), R([vdupq_n_u32(0); 1]))), v104);
							v116 = bsl_r(v104, cge_r(v102, v114), a7);
							v119 = v116;
							break 'b19;
						} else {
							v119 = a7;
							break 'b19;
						}
					}
					'b22: {
						v120 = v119;
						v121 = and_r(v79, v120);
						v122 = any(&v121);
						if v122 {
							v125 = lda_u64(add64(a2, splat64(8u64 as u64)), v121);
							v131 = lda_u32(add64(v125, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a4)), splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v121);
							v133 = bsl_r(v121, clt_r(v102, v131), v119);
							v136 = v133;
							break 'b22;
						} else {
							v136 = v119;
							break 'b22;
						}
					}
					'b25: {
						v137 = v136;
						v138 = and_r(v79, v137);
						v139 = any(&v138);
						if v139 {
							v141 = lda_u64(a2, v138);
							v143 = lda_u32(add64(a2, splat64(24u64 as u64)), v138);
							v148 = lda_u32(add64(v141, mul64(cat_w(add_r(v143, a4), R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v138);
							v149 = i44cb3e68dadc189e(Cx { fp: cx.fp.wrapping_add(22528), ..cx }, v138, a0, v148);
							v151 = lda_u64(add64(v149, splat64(600u64 as u64)), v138);
							v157 = lda_u32(add64(v149, add64(v151, cat_w(mul_r(splat(4u32 as u32), v102), R([vdupq_n_u32(0); 1])))), v138);
							v159 = bsl_r(v138, R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v157.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v136);
							v162 = v159;
							break 'b25;
						} else {
							v162 = v136;
							break 'b25;
						}
					}
					v163 = bsl_r(v79, v162, v77);
					v63 = v163;
					break 'b7;
				} else {
					v63 = v77;
					break 'b7;
				}
			}
		} else {
			v63 = splat(if false { u32::MAX } else { 0 });
			break 'b7;
		}
	}
	return v63;
}

/// `replace_rows_replace`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9f4af74ec0898c4(cx: Cx) {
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
	ie2db66c22d16ef6a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa04cdd564fd0172(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
	let mut v4: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<1>;
	let mut v20: R<2>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v46: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v63: R<2>;
	'b5: {
		v4 = k;
		v13 = ceq_r(a3, splat(0u32 as u32));
		v14 = and_r(v4, v13);
		v15 = (4294967295u32 as u64);
		v16 = bic_r(v4, v14);
		v17 = any(&v16);
		if v17 {
			v19 = sub_r(a3, splat(1u32 as u32));
			v20 = ib5a2e03301e7cc3b(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v16, a0, a1, a2, 0u32, v19);
			v23 = eq64(and_r(v20, splat64(1u64 as u64)), splat64(0u64 as u64));
			v24 = and_r(v16, v23);
			v26 = bsl_w(v24, cat_w(v19, R([vdupq_n_u32(0); 1])), splat64(v15 as u64));
			v27 = orr_r(v14, v24);
			v28 = bic_r(v16, v27);
			v29 = any(&v28);
			if v29 {
				v35 = lo::<1, 2>(shr64(v20, (2u64 as u32) % 64));
				v38 = cge_r(sub_r(v35, splat(1u32 as u32)), a3);
				v39 = and_r(v28, v38);
				v40 = bsl_w(v39, splat64(v15 as u64), v26);
				v41 = orr_r(v27, v39);
				v42 = bic_r(v28, v41);
				v43 = any(&v42);
				if v43 {
					v46 = sub_r(a3, v35);
					v49 = ne64(and_r(v20, splat64(2u64 as u64)), splat64(0u64 as u64));
					v50 = and_r(v42, v49);
					v51 = cat_w(v46, R([vdupq_n_u32(0); 1]));
					v52 = bsl_w(v50, v51, v40);
					v53 = orr_r(v41, v50);
					v54 = bic_r(v42, v53);
					v56 = ceq_r(v46, splat(0u32 as u32));
					v57 = and_r(v54, v56);
					v58 = bsl_w(v57, splat64(v15 as u64), v52);
					v59 = orr_r(v53, v57);
					v60 = bic_r(v54, v59);
					v63 = bsl_w(v60, orr_r(splat64(1u64.wrapping_shl(32u64 as u32) as u64), v51), v58);
					v32 = v63;
					break 'b5;
				} else {
					v32 = v40;
					break 'b5;
				}
			} else {
				v32 = v26;
				break 'b5;
			}
		} else {
			v32 = splat64(v15 as u64);
			break 'b5;
		}
	}
	return v32;
}

/// `replace_rows_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa0b75dedaa63d1c(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa2c87c0865108ec(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: R<1>) -> R<1> {
	let mut v4: R<1>;
	let mut v18: R<1>;
	let mut v19: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v52: R<1>;
	let mut v53: u32;
	let mut v54: R<1>;
	let mut v55: bool;
	let mut v60: u64;
	let mut v61: u32;
	let mut v65: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: bool;
	let mut v76: R<1>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v94: R<2>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v106: u32;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v123: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v131: R<1>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v136: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: bool;
	let mut v151: R<1>;
	let mut v186: R<2>;
	let mut v187: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v202: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v197: R<1>;
	let mut v160: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v152: R<1>;
	let mut v203: bool;
	let mut v169: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: bool;
	let mut v205: R<1>;
	let mut v241: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<1>;
	let mut v216: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v230: R<1>;
	let mut v236: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v252: R<1>;
	'b5: {
		v4 = k;
		v18 = R([vdupq_n_u32(0); 1]);
		v19 = 0u32;
		v41 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v4, a9), 1);
		v42 = ceq_r(v41, splat(6u32 as u32));
		v45 = orr_r(v42, ceq_r(v41, splat(8u32 as u32)));
		v46 = and_r(v4, v45);
		v47 = any(&v46);
		if v47 {
			if ((a11 != 0u64)) {
				i4d1d3a4ed957179f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v46, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v52, v53) = (v46, 1u32);
				break 'b5;
			} else {
				(v52, v53) = (v46, 1u32);
				break 'b5;
			}
		} else {
			(v52, v53) = (v18, v19);
			break 'b5;
		}
	}
	'b10: {
		v54 = bic_r(v4, v52);
		v55 = any(&v54);
		if v55 {
			'b11: {
				v60 = a7.wrapping_add(324u64);
				v61 = (((v60 as u64)) as *const u32).read_unaligned();
				v65 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v61 as u32), a8), splat(0u32 as u32))));
				v68 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v54, v65), 1);
				v69 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v54, a1, v68);
				v71 = cne_r(v69, splat(0u32 as u32));
				v72 = and_r(v54, v71);
				v73 = any(&v72);
				if v73 {
					v78 = fla((cx.fp as u64).wrapping_add(39168), 248);
					cpy(at((cx.fp as u64).wrapping_add(39168), iota(0), 248), [(a0 as u64); 8], &v72, 176);
					v80 = add64(v78, splat64(200u64 as u64));
					cpy(at((cx.fp as u64).wrapping_add(39168).wrapping_add(200u64), iota(0), 248), [(a6 as u64); 8], &v72, 48);
					v82 = fla((cx.fp as u64).wrapping_add(47104), 248);
					v83 = add64(v82, splat64(0u64 as u64));
					cpy(at((cx.fp as u64).wrapping_add(47104).wrapping_add(0u64), iota(0), 248), at((cx.fp as u64).wrapping_add(39168).wrapping_add(0u64), iota(0), 248), &v72, 176);
					cpy(at((cx.fp as u64).wrapping_add(47104).wrapping_add(200u64), iota(0), 248), at((cx.fp as u64).wrapping_add(39168).wrapping_add(200u64), iota(0), 248), &v72, 48);
					{ let i = words1(iota(0)); stj_u64(v72, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(47104).wrapping_add(176u64)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u64(v72, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(47104).wrapping_add(184u64)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u64(v72, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(47104).wrapping_add(192u64)).wrapping_add(i[j] as u64 * 248)) as *mut u8); }
					v94 = fla((cx.fp as u64).wrapping_add(9984), 248);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(47104), &v72, 248);
					v96 = i591cc2ec76f9fb92(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v72, v94, a8, splat64(a5 as u64), a9, splat64(a11 as u64), a12);
					v97 = bsl_r(v72, v96, splat(v53 as u32));
					v98 = orr_r(v52, v72);
					(v101, v102) = (v98, v97);
					break 'b11;
				} else {
					(v101, v102) = (v52, splat(v53 as u32));
					break 'b11;
				}
			}
			v103 = bic_r(v54, v101);
			v104 = any(&v103);
			if v104 {
				'b16: {
					v106 = (((v60 as u64)) as *const u32).read_unaligned();
					v110 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v106 as u32), a8), splat(1u32 as u32))));
					v113 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v103, v110), 1);
					v114 = fla((cx.fp as u64).wrapping_add(18176), 168);
					v115 = fla((cx.fp as u64).wrapping_add(23552), 168);
					i08bca339298b47d1(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, a0, a2, v113, a3);
					v117 = fla((cx.fp as u64).wrapping_add(43008), 168);
					cpyb((cx.fp as u64).wrapping_add(23552), (cx.fp as u64).wrapping_add(43008), &v103, 168);
					cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(23552), &v103, 168);
					v123 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v113), splat(0u32 as u32))));
					v126 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v103, v123), 1);
					v127 = v126;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v104 {
								'b30: {
									if ((a10 == 3u32)) {
										v186 = i0745935a9654ebb9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, a1, v114, v127, a7, a8, a9);
										v187 = lo::<1, 2>(v186);
										v189 = lo::<1, 2>(shr64(v186, (32u64 as u32) % 64));
										v190 = ica2639bcc5423c5b(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, v114, v189, v187);
										(v199, v200, v201, v202) = (v103, v190, splat(if false { u32::MAX } else { 0 }), v18);
										'l29: loop {
											'b42: {
												v203 = any(&v199);
												if v203 {
													v208 = cne_r(v200, splat(4294967295u32 as u32));
													v209 = and_r(v199, v208);
													v210 = any(&v209);
													if v210 {
														v213 = iff15f77504b8ef4e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v209, a1, v114, v127, a7, a8, a9, v200);
														v214 = v213;
														v215 = and_r(v209, v214);
														v216 = bsl_r(v215, splat(if true { u32::MAX } else { 0 }), v201);
														v217 = orr_r(v202, v215);
														v218 = bic_r(v209, v217);
														v219 = bic_r(v218, v101);
														v220 = any(&v219);
														if v220 {
															v223 = ib432a3a2a06c30a2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v219, v114, v189, v187, v200);
															(v199, v200, v201, v202) = (v219, v223, v216, v217);
															continue 'l29;
														} else {
															v205 = v216;
															break 'b42;
														}
													} else {
														v205 = v201;
														break 'b42;
													}
												} else {
													v205 = v201;
													break 'b42;
												}
											}
											if v104 {
												v226 = and_r(v205, splat(1));
												v227 = add_r(a9, splat(12u32 as u32));
												v230 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v103, v227), 1);
												v236 = cne_r(v226, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v230.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v237 = bic_r(v103, v236);
												v238 = bsl_r(v237, splat(0u32 as u32), splat(1u32 as u32));
												v197 = v238;
												break 'b30;
											} else {
												v197 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v192 = i3536f3126c426e93(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, a1, v114, v127, a7, a8, a9);
										v193 = v192;
										v194 = bic_r(v103, v193);
										v195 = bsl_r(v194, splat(0u32 as u32), splat(1u32 as u32));
										v197 = v195;
										break 'b30;
									}
								}
								if v104 {
									'b52: {
										v241 = ceq_r(v197, splat(1u32 as u32));
										v244 = and_r(v241, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v245 = and_r(v103, v244);
										v246 = any(&v245);
										if v246 {
											i4d1d3a4ed957179f(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v245, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v252 = bsl_r(v103, v197, v102);
									v76 = v252;
									break 'b10;
								} else {
									v76 = v102;
									break 'b10;
								}
							} else {
								v76 = v102;
								break 'b10;
							}
						}
					}
				}
				v131 = add_r(a9, splat(24u32 as u32));
				v134 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v103, v131), 1);
				v135 = i0745935a9654ebb9(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, a1, v114, v127, a7, a8, a9);
				v136 = lo::<1, 2>(v135);
				v138 = lo::<1, 2>(shr64(v135, (32u64 as u32) % 64));
				v139 = ica2639bcc5423c5b(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v103, v114, v138, v136);
				(v146, v147, v148) = (v103, v139, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v149 = any(&v146);
						if v149 {
							v155 = cne_r(v147, splat(4294967295u32 as u32));
							v156 = and_r(v146, v155);
							v157 = any(&v156);
							if v157 {
								'b39: {
									v160 = iff15f77504b8ef4e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v156, a1, v114, v127, a7, a8, a9, v147);
									v161 = v160;
									v162 = and_r(v156, v161);
									v163 = any(&v162);
									if v163 {
										'b45: {
											if ((a11 != 0u64)) {
												ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v162, a7, a8, a11, add_r(a12, v148), splat((1i64 as i32) as u32), v134, v147);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v178 = bsl_r(v162, add_r(v148, splat(1u32 as u32)), v148);
										v169 = v178;
										break 'b39;
									} else {
										v169 = v148;
										break 'b39;
									}
								}
								v170 = bic_r(v156, v101);
								v171 = any(&v170);
								if v171 {
									v180 = ib432a3a2a06c30a2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v170, v114, v138, v136, v147);
									(v146, v147, v148) = (v170, v180, v169);
									continue 'l19;
								} else {
									v151 = v169;
									break 'b28;
								}
							} else {
								v151 = v148;
								break 'b28;
							}
						} else {
							v151 = v148;
							break 'b28;
						}
					}
					v152 = bsl_r(v103, v151, v102);
					v76 = v152;
					break 'b10;
				}
			} else {
				v76 = v102;
				break 'b10;
			}
		} else {
			v76 = splat(v53 as u32);
			break 'b10;
		}
	}
	return v76;
}

/// `consolidate_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa2f98df16fae67e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v223: u64;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = (cx.fp as u64).wrapping_add(19968);
				v113 = (cx.fp as u64).wrapping_add(26624);
				ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v67, v70, true);
				v115 = (cx.fp as u64).wrapping_add(116736);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
				core::ptr::copy((v113 as u64) as *const u8, (v112 as u64) as *mut u8, 208);
				v119 = (((v113.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v120 = (cx.fp as u64).wrapping_add(33280);
				v121 = v67.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v122);
				v124 = (cx.fp as u64).wrapping_add(35328);
				i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v123, v119);
				v126 = (cx.fp as u64).wrapping_add(100352);
				core::ptr::copy((v126 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				core::ptr::copy((v124 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v130 = (((v124.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v132 = (((v124.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v133 = (((v121 as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v133);
				v135 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v137 = (((v67.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v137);
				v139 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
				v141 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v143 = lda_u32(add64(v141, splat64(4u64 as u64)), v100);
				v144 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ifdb118156619a81e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v138, splat64(v112 as u64), v143);
				v146 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v100, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v100, 104);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(40960).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v152 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v154 = (((v130.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v156 = clt_r(v81, splat(v154 as u32));
				v157 = and_r(v100, v156);
				v158 = any(&v157);
				if v158 {
					i502c96ee10246dfd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v157, splat64(v112 as u64), splat64(v120 as u64), v135, v134, v81);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
				v165 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v167 = lda_u32(add64(v165, splat64(0u64 as u64)), v100);
				v169 = clt_r(v81, v167);
				v170 = and_r(v100, v169);
				v171 = any(&v170);
				if v171 {
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v170, 64);
					v174 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v175 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v176 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					v177 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v178 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					{ let i = words1(iota(0)); stj_u64(v170, v174, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v170, v176, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v170, v178, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v186 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v170, 16);
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v170, 64);
					v189 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(0u64 as u64)), v170);
					v192 = i07f0b2301aa76437(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v170, v186, v191, v81);
					v194 = add_r(splat(v132 as u32), mul_r(splat(4u32 as u32), v192));
					{ let i = words1(v194); stj_u32(v170, v81, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v200 = (cx.fp as u64).wrapping_add(44800);
			ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v112);
			v202 = (cx.fp as u64).wrapping_add(112640);
			core::ptr::copy((v202 as u64) as *const u8, (v200 as u64) as *mut u8, 216);
			v204 = (((v200 as u64)) as *const u32).read_unaligned();
			v205 = (cx.fp as u64).wrapping_add(51712);
			ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v112);
			core::ptr::copy((v202 as u64) as *const u8, (v205 as u64) as *mut u8, 216);
			v209 = (((v205.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v210 = v204.wrapping_add(v209);
			cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
			v212 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v214 = lda_u32(add64(v212, splat64(4u64 as u64)), v100);
			v217 = clt_r(v81, mul_r(splat(v210 as u32), v214));
			v218 = and_r(v100, v217);
			v219 = any(&v218);
			if v219 {
				v221 = fla((cx.fp as u64).wrapping_add(67584), 472);
				ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112, v134);
				v223 = (cx.fp as u64).wrapping_add(134144);
				cpy(at((cx.fp as u64).wrapping_add(67584), iota(0), 472), [(v223 as u64); 8], &v218, 472);
				v225 = fla((cx.fp as u64).wrapping_add(58624), 280);
				i0f00ebab37152021(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v135, v221, v134);
				v227 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v218, 280);
				v229 = fla((cx.fp as u64).wrapping_add(82688), 216);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112);
				cpy(at((cx.fp as u64).wrapping_add(82688), iota(0), 216), [(v202 as u64); 8], &v218, 216);
				v232 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v233 = fla((cx.fp as u64).wrapping_add(89600), 216);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112);
				cpy(at((cx.fp as u64).wrapping_add(89600), iota(0), 216), [(v202 as u64); 8], &v218, 216);
				v237 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v238 = add_r(v232, v237);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v218, 64);
				v240 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v242 = lda_u32(add64(v240, splat64(4u64 as u64)), v218);
				v244 = i69aaae625b50c45a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v225, mul_r(v238, v242), v81);
				sta_u32(add64(v150, cat_w(add_r(v152, mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 1]))), v218, v81);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `k0_pass_place_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa34fa4e7d52adc6(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v121: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
	let mut v139: u64;
	let mut v143: u32;
	let mut v144: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: u32;
	let mut v152: u32;
	v6 = k;
	v36 = 0u32;
	v44 = false;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(7680);
	v53 = (cx.fp as u64).wrapping_add(13312);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v69 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v61, v67);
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
								v121 = (words1(v120)[first(&v61) & 7] != 0);
								v123 = bsl_r(v61, splat(if ((!v121)) { u32::MAX } else { 0 }), splat(if v93 { u32::MAX } else { 0 }));
								(v107, v108) = (v123, v120);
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
								v128 = v86.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
								v129 = (((v128 as u64)) as *const u32).read_unaligned();
								(((v128 as u64)) as *mut u32).write_unaligned(v129.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v134 = bic_r(v61, v109);
							if v111 {
								v139 = a1.wrapping_add((((v77.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v143 = ic8d0ba37f5260261(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v110, v52, v139, a2.wrapping_add(((v77.wrapping_mul(v51) as u64))), a3, v86, v87);
								v144 = bsl_r(v110, splat(v143 as u32), v79);
								v147 = v144;
								break 'b25;
							} else {
								v147 = v79;
								break 'b25;
							}
						}
						v148 = bsl_r(v134, splat(0u32 as u32), v147);
						v149 = (words1(v148)[first(&v61) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, v86, a3, v149);
						if v62 {
							v152 = v77.wrapping_add(1u32);
							if v62 {
								if ((v152 < v47)) {
									(v77, v78, v79) = (v152, v108, v148);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v61, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `chains_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa39d8d45a2c412e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v5: R<1>;
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v114: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v123: u64;
	let mut v125: u64;
	let mut v128: u32;
	let mut v129: u64;
	v5 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (cx.fp as u64).wrapping_add(7936);
	v52 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v54 = (cx.fp as u64).wrapping_add(44032);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v57 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v61 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v5, a5, a3, v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v49) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v5, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v5, v96);
		v98 = bic_r(v5, v97);
		v99 = any(&v98);
		if v99 {
			v114 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v98, v76, 10u32, cat_w(add_r(splat(1200u32 as u32), mul_r(splat(16u32 as u32), add_r(v79, splat(1u32 as u32)))), R([vdupq_n_u32(0); 1])));
			v116 = ceq_r(v114, R([vdupq_n_u32(0); 1]));
			v117 = and_r(v98, v116);
			v118 = orr_r(v97, v117);
			v119 = bic_r(v98, v118);
			v120 = any(&v119);
			if v120 {
				v123 = (cx.fp as u64).wrapping_add(19968);
				icff40814113aaee5(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v68);
				v125 = (cx.fp as u64).wrapping_add(41472);
				core::ptr::copy((v125 as u64) as *const u8, (v123 as u64) as *mut u8, 208);
				v128 = (((v65.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v51, v128);
				i6fd997fab8e53907(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v119, v123, v129, v79);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f17_cell`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa3ad4e45058ba0e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: u32, a6: u32, a7: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v12: u32;
	let mut v19: u32;
	let mut v23: R<2>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v32: R<1>;
	let mut v37: bool;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<1>;
	let mut v47: R<1>;
	let mut v49: R<1>;
	'b4: {
		v0 = k;
		v12 = 0u32;
		v19 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v23 = i4fe43e6d8ebc1b10(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v0, a0, a3, 4u32.wrapping_add(a5.wrapping_mul(v19)).wrapping_add(a4), 1u32);
		v24 = lo::<1, 2>(v23);
		v26 = cne_r(v24, splat(255u32 as u32));
		v27 = bic_r(v0, v26);
		v28 = any(&v27);
		if v28 {
			(v34, v35, v36) = (v27, v27, splat(v12 as u32));
			'l3: loop {
				v37 = any(&v34);
				if v37 {
					v39 = iota(cx.lid0 % 32);
					v40 = (words1(v39)[first(&v34) & 7] as u32);
					v42 = ceq_r(v39, splat(v40 as u32));
					v43 = and_r(v34, v42);
					v44 = (words1(a7)[first(&v43) & 7] as u32);
					v45 = i14284b02300658c8(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v43, a0, a1, a2, a6, v44);
					v46 = bsl_r(v43, splat(v45 as u32), v36);
					v47 = bic_r(v34, v43);
					(v34, v35, v36) = (v47, v43, v46);
					continue 'l3;
				} else {
					v49 = bsl_r(v27, v36, v24);
					v32 = v49;
					break 'b4;
				}
			}
		} else {
			v32 = v24;
			break 'b4;
		}
	}
	return v32;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa9d0e442b7cb865(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = i3ec4894a4033e669(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaac08e5298d9c4b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v8: R<1>;
	let mut v47: i64;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<1>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v105: u32;
	let mut v114: R<1>;
	let mut v110: u32;
	let mut v112: R<1>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<1>;
	let mut v132: R<2>;
	let mut v134: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v167: R<1>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v157: u64;
	let mut v158: u32;
	let mut v179: u32;
	let mut v176: R<1>;
	let mut v181: u64;
	let mut v183: R<1>;
	let mut v184: u32;
	let mut v190: u64;
	let mut v191: u64;
	let mut v197: u32;
	v8 = k;
	v47 = 0i64;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (cx.fp as u64).wrapping_add(8704);
	v53 = (cx.fp as u64).wrapping_add(14336);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v55 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, a5, a3, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, a5, a3, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words1(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((cx.fp as u64).wrapping_add(22016), 32);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					{ let i = words1(iota(0)); stj_u32(v8, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(22016).wrapping_add((v134 as u64))).wrapping_add(i[j] as u64 * 32)) as *mut u8); }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 8u32)) {
								v131 = v143;
								continue 'l14;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152, v153) = (v8, a30, splat64(v47 as u64));
				'l22: loop {
					'b27: {
						v154 = any(&v151);
						if v154 {
							v161 = clt_r(v152, splat(v141 as u32));
							v162 = and_r(v151, v161);
							v163 = any(&v162);
							if v163 {
								v167 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v170 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v162, v167), 1);
								v171 = bsl_w(v162, v170, v153);
								ic5d0e2a5c56d35c0(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v162, v120, (lo::<1, 2>(v171)), v132);
								if v163 {
									v176 = add_r(v152, splat(a31 as u32));
									(v151, v152, v153) = (v162, v176, v171);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v157 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v158 = (v157 as u32);
					v179 = 0u32;
					'l30: loop {
						'b33: {
							v181 = ((v179 as u64)).wrapping_mul(4u64);
							v183 = ld_u32(((cx.fp as u64).wrapping_add(22016).wrapping_add((v181 as u64))) as *const u8, iota(0), 32);
							v184 = ic529f9b23fb6d082(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v8, v183, a30, a31, a27);
							if v79 {
								v190 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v179)) as u64)));
								v191 = (v184 as u64);
								(((v190 as u64)) as *mut u64).write_unaligned(v191.wrapping_add(((v158 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v197 = v179.wrapping_add(1u32);
							if v137 {
								if ((v197 < 8u32)) {
									v179 = v197;
									continue 'l30;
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
		}
	}
}

/// `ch_next_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabb5849bac3f5b85(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: bool, a4: i64, a5: i64) -> R<1> {
	let mut v1: R<1>;
	let mut v10: i64;
	let mut v15: bool;
	let mut v17: u32;
	let mut v29: R<1>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v27: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v47: R<1>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<1>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v67: R<1>;
	let mut v69: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: bool;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: bool;
	let mut v85: R<1>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v89: R<1>;
	let mut v90: R<1>;
	let mut v94: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<1>;
	'b3: {
		v1 = k;
		v10 = 0i64;
		v15 = false;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v29 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v21 = fla((cx.fp as u64).wrapping_add(8704), 352);
			v22 = fla((cx.fp as u64).wrapping_add(19968), 352);
			ia16845c7efec15ba(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, a0, v17, 0u32, a1, 1u32, a2);
			v24 = fla((cx.fp as u64).wrapping_add(62464), 352);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(62464), &v1, 352);
			cpyb((cx.fp as u64).wrapping_add(8704), (cx.fp as u64).wrapping_add(19968), &v1, 352);
			v27 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v1, v21);
			(v31, v32, v33, v34, v35, v36, v37, v38) = (v1, v27, splat64(v10 as u64), splat64(v10 as u64), splat(if v15 { u32::MAX } else { 0 }), splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v39 = any(&v31);
				if v39 {
					v42 = cne_r(v32, splat(4294967295u32 as u32));
					v43 = and_r(v31, v42);
					v44 = any(&v43);
					if v44 {
						'b11: {
							v47 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							v48 = fla((cx.fp as u64).wrapping_add(39168), 80);
							i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v47);
							v50 = fla((cx.fp as u64).wrapping_add(51200), 80);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v52 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(2u32 as u32));
							v53 = bsl_w(v43, v52, v33);
							v54 = ifd74ffb30fe17fb6(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), splat(v17 as u32), v32);
							i440a965f15109a5e(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, splat64(a0 as u64), v54);
							cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v43, 80);
							v57 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v43, v48, v32, splat(3u32 as u32));
							v58 = bsl_w(v43, v57, v34);
							v59 = (!a3);
							if v59 {
								v62 = lt64s(splat64(a4 as u64), v53);
								v63 = eq64(splat64(a4 as u64), v53);
								v67 = bsl_r(v43, orr_r(v62, and_r(v63, lt64s(splat64(a5 as u64), v58))), v35);
								v69 = bsl_r(v43, ceq_r(v67, R([vdupq_n_u32(0); 1])), splat(if v59 { u32::MAX } else { 0 }));
								(v72, v73) = (v69, v67);
								break 'b11;
							} else {
								(v72, v73) = (splat(if v59 { u32::MAX } else { 0 }), v35);
								break 'b11;
							}
						}
						'b16: {
							v74 = v72;
							v75 = and_r(v43, v74);
							v76 = bic_r(v43, v75);
							v77 = any(&v76);
							if v77 {
								'b17: {
									v79 = ceq_r(v36, splat(4294967295u32 as u32));
									v80 = v79;
									v81 = bic_r(v76, v80);
									v82 = any(&v81);
									if v82 {
										v89 = lt64s(v53, v37);
										v90 = eq64(v53, v37);
										v94 = bsl_r(v81, orr_r(v89, and_r(v90, lt64s(v58, v38))), v79);
										v97 = v94;
										break 'b17;
									} else {
										v97 = v79;
										break 'b17;
									}
								}
								v98 = v97;
								v99 = and_r(v76, v98);
								v100 = bsl_r(v99, v32, v36);
								v101 = bsl_w(v99, v53, v37);
								v102 = bsl_w(v99, v58, v38);
								(v85, v86, v87) = (v100, v101, v102);
								break 'b16;
							} else {
								(v85, v86, v87) = (v36, v37, v38);
								break 'b16;
							}
						}
						if v44 {
							v104 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v43, v21);
							(v31, v32, v33, v34, v35, v36, v37, v38) = (v43, v104, v53, v58, v73, v85, v86, v87);
							continue 'l4;
						} else {
							v29 = v85;
							break 'b3;
						}
					} else {
						v29 = v36;
						break 'b3;
					}
				} else {
					v29 = v36;
					break 'b3;
				}
			}
		}
	}
	return v29;
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac651882ecd91adb(cx: Cx) {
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
	i8fdaea93f2df1160(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `merge_ranks_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iacebef3a2047ffad(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v81: R<1>;
	let mut v86: u32;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<1>;
	let mut v109: R<1>;
	let mut v105: u32;
	let mut v107: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: R<1>;
	let mut v101: bool;
	let mut v110: R<1>;
	let mut v112: u64;
	let mut v113: u64;
	let mut v115: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u64;
	let mut v135: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v143: R<1>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v150: R<2>;
	let mut v152: R<1>;
	let mut v154: u32;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v165: R<2>;
	let mut v167: R<1>;
	let mut v169: R<1>;
	let mut v170: R<1>;
	let mut v171: bool;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<1>;
	let mut v177: R<2>;
	let mut v178: R<1>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v192: R<1>;
	let mut v194: R<1>;
	let mut v200: u64;
	let mut v202: u64;
	let mut v204: u32;
	let mut v205: u64;
	let mut v209: u32;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v214: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v219: bool;
	let mut v221: R<2>;
	let mut v223: u64;
	let mut v225: R<2>;
	let mut v227: R<2>;
	let mut v229: R<2>;
	let mut v232: R<1>;
	let mut v233: R<2>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v240: R<2>;
	let mut v242: R<1>;
	let mut v244: R<1>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i53bbbc8408bdf8c6(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(114176);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v6, v88);
			v90 = any(&v89);
			if v90 {
				'b8: {
					v93 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v94 = (v93 != 0u32);
					if v94 {
						v109 = splat(if v94 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v105 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v107 = bsl_r(v89, splat(if ((v105 != 0u32)) { u32::MAX } else { 0 }), splat(if v94 { u32::MAX } else { 0 }));
						v109 = v107;
						break 'b8;
					}
				}
				v110 = bsl_r(v89, v109, v87);
				v97 = v110;
				break 'b7;
			} else {
				v97 = v87;
				break 'b7;
			}
		}
		v98 = v97;
		v99 = and_r(v6, v98);
		v100 = bic_r(v6, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v112 = (cx.fp as u64).wrapping_add(19968);
				v113 = (cx.fp as u64).wrapping_add(26624);
				ia85649a163ea501c(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v67, v70, false);
				v115 = (cx.fp as u64).wrapping_add(116736);
				core::ptr::copy((v115 as u64) as *const u8, (v113 as u64) as *mut u8, 208);
				core::ptr::copy((v113 as u64) as *const u8, (v112 as u64) as *mut u8, 208);
				v119 = (((v113.wrapping_add(204u64) as u64)) as *const u32).read_unaligned();
				v120 = (cx.fp as u64).wrapping_add(33280);
				v121 = v67.wrapping_add(4u64);
				v122 = (((v121 as u64)) as *const u32).read_unaligned();
				v123 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v122);
				v124 = (cx.fp as u64).wrapping_add(35328);
				i9b44f4a20be17546(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v123, v119);
				v126 = (cx.fp as u64).wrapping_add(100352);
				core::ptr::copy((v126 as u64) as *const u8, (v124 as u64) as *mut u8, 64);
				core::ptr::copy((v124 as u64) as *const u8, (v120 as u64) as *mut u8, 64);
				v130 = (((v124.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
				v132 = (((v124.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				v133 = (((v121 as u64)) as *const u32).read_unaligned();
				v134 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v133);
				v135 = fla((cx.fp as u64).wrapping_add(37632), 104);
				v137 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v53, v137);
				v139 = fla((cx.fp as u64).wrapping_add(97280), 64);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
				v141 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v143 = lda_u32(add64(v141, splat64(4u64 as u64)), v100);
				v144 = fla((cx.fp as u64).wrapping_add(40960), 104);
				ifdb118156619a81e(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v138, splat64(v112 as u64), v143);
				v146 = fla((cx.fp as u64).wrapping_add(122880), 104);
				cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(122880), &v100, 104);
				cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v100, 104);
				v150 = ld_u64(((cx.fp as u64).wrapping_add(40960).wrapping_add(0u64)) as *const u8, iota(0), 104);
				v152 = ld_u32(((cx.fp as u64).wrapping_add(40960).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v154 = (((v130.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				v156 = clt_r(v81, splat(v154 as u32));
				v157 = and_r(v100, v156);
				v158 = any(&v157);
				if v158 {
					i502c96ee10246dfd(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v157, splat64(v112 as u64), splat64(v120 as u64), v135, v134, v81);
					break 'b13;
				} else {
					break 'b13;
				}
			}
			'b16: {
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
				v165 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v167 = lda_u32(add64(v165, splat64(0u64 as u64)), v100);
				v169 = clt_r(v81, v167);
				v170 = and_r(v100, v169);
				v171 = any(&v170);
				if v171 {
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v170, 64);
					v174 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v175 = fla((cx.fp as u64).wrapping_add(97304), 64);
					v176 = ld_u32(((cx.fp as u64).wrapping_add(97304)) as *const u8, iota(0), 64);
					v177 = fla((cx.fp as u64).wrapping_add(97324), 64);
					v178 = ld_u32(((cx.fp as u64).wrapping_add(97324)) as *const u8, iota(0), 64);
					v179 = fla((cx.fp as u64).wrapping_add(99840), 16);
					{ let i = words1(iota(0)); stj_u64(v170, v174, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(0u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v170, v176, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(8u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					{ let i = words1(iota(0)); stj_u32(v170, v178, |j| (((cx.fp as u64).wrapping_add(99840).wrapping_add(12u64)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
					v186 = fla((cx.fp as u64).wrapping_add(44288), 16);
					cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(99840), &v170, 16);
					cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v170, 64);
					v189 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
					v191 = lda_u32(add64(v189, splat64(0u64 as u64)), v170);
					v192 = i07f0b2301aa76437(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v170, v186, v191, v81);
					v194 = add_r(splat(v132 as u32), mul_r(splat(4u32 as u32), v192));
					{ let i = words1(v194); stj_u32(v170, v81, |j| ((0u64.wrapping_add((v130 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					break 'b16;
				} else {
					break 'b16;
				}
			}
			v200 = (cx.fp as u64).wrapping_add(44800);
			ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v112);
			v202 = (cx.fp as u64).wrapping_add(112640);
			core::ptr::copy((v202 as u64) as *const u8, (v200 as u64) as *mut u8, 216);
			v204 = (((v200 as u64)) as *const u32).read_unaligned();
			v205 = (cx.fp as u64).wrapping_add(51712);
			ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v100, v112);
			core::ptr::copy((v202 as u64) as *const u8, (v205 as u64) as *mut u8, 216);
			v209 = (((v205.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v210 = v204.wrapping_add(v209);
			cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v100, 64);
			v212 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
			v214 = lda_u32(add64(v212, splat64(4u64 as u64)), v100);
			v217 = clt_r(v81, mul_r(splat(v210 as u32), v214));
			v218 = and_r(v100, v217);
			v219 = any(&v218);
			if v219 {
				v221 = fla((cx.fp as u64).wrapping_add(67584), 472);
				ibc66fd9890672a98(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112, v134);
				v223 = (cx.fp as u64).wrapping_add(134144);
				cpy(at((cx.fp as u64).wrapping_add(67584), iota(0), 472), [(v223 as u64); 8], &v218, 472);
				v225 = fla((cx.fp as u64).wrapping_add(58624), 280);
				i0f00ebab37152021(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v135, v221, v134);
				v227 = fla((cx.fp as u64).wrapping_add(124928), 280);
				cpyb((cx.fp as u64).wrapping_add(58624), (cx.fp as u64).wrapping_add(124928), &v218, 280);
				v229 = fla((cx.fp as u64).wrapping_add(82688), 216);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112);
				cpy(at((cx.fp as u64).wrapping_add(82688), iota(0), 216), [(v202 as u64); 8], &v218, 216);
				v232 = ld_u32(((cx.fp as u64).wrapping_add(82688)) as *const u8, iota(0), 216);
				v233 = fla((cx.fp as u64).wrapping_add(89600), 216);
				ie0a18485499b7a60(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v112);
				cpy(at((cx.fp as u64).wrapping_add(89600), iota(0), 216), [(v202 as u64); 8], &v218, 216);
				v237 = ld_u32(((cx.fp as u64).wrapping_add(89600).wrapping_add(8u64)) as *const u8, iota(0), 216);
				v238 = add_r(v232, v237);
				cpy(at((cx.fp as u64).wrapping_add(97280), iota(0), 64), [(v120 as u64); 8], &v218, 64);
				v240 = ld_u64(((cx.fp as u64).wrapping_add(97280)) as *const u8, iota(0), 64);
				v242 = lda_u32(add64(v240, splat64(4u64 as u64)), v218);
				v244 = i69aaae625b50c45a(Cx { fp: cx.fp.wrapping_add(97280), ..cx }, v218, v225, mul_r(v238, v242), v81);
				sta_u32(add64(v150, cat_w(add_r(v152, mul_r(splat(4u32 as u32), v244)), R([vdupq_n_u32(0); 1]))), v218, v81);
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `clif_f16_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad128b7adb6e34b5(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: R<1>;
	let mut v16: R<2>;
	let mut v17: R<1>;
	let mut v22: u32;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v36: u32;
	let mut v40: R<1>;
	let mut v43: R<1>;
	'b3: {
		v2 = k;
		v14 = i9db702c17d04c86a(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v2, a0, a1, a2, 0u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))));
		v16 = i9e9dcfc9885bd09f(Cx { fp: cx.fp.wrapping_add(4608), ..cx }, v2, a0, v14, and_r(a3, splat(1023u32 as u32)), 1u32);
		v17 = lo::<1, 2>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = id040c4a4c1dba2f6(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v26, a0, a1, a2, 0u32, a3);
			v30 = lo::<1, 2>(v29);
			v31 = sub_r(v17, splat(v22 as u32));
			v36 = (((a1.wrapping_add((((80u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v40 = bsl_r(v26, add_r(add_r(splat(v22 as u32), mul_r(v31, splat(v36 as u32))), v30), v17);
			v43 = v40;
			break 'b3;
		} else {
			v43 = v17;
			break 'b3;
		}
	}
	return v43;
}

/// `house_adds`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iad7c22cdb37c9c0b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>, a4: u32, a5: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v18: bool;
	let mut v19: i64;
	let mut v20: i32;
	let mut v23: R<1>;
	let mut v24: u32;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: bool;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v53: R<1>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v109: R<1>;
	let mut v110: u32;
	let mut v111: R<1>;
	let mut v112: R<2>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v107: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: bool;
	let mut v115: bool;
	let mut v67: u32;
	let mut v68: u32;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v77: R<1>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v102: u32;
	let mut v123: R<1>;
	let mut v124: R<1>;
	let mut v125: bool;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: bool;
	let mut v129: u64;
	let mut v135: i32;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v94: u32;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: u32;
	let mut v143: R<2>;
	let mut v148: R<1>;
	let mut v149: R<2>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: R<1>;
	let mut v153: R<1>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v194: R<1>;
	let mut v160: i64;
	let mut v162: R<1>;
	let mut v163: u32;
	let mut v164: R<1>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v171: R<1>;
	let mut v174: R<1>;
	let mut v175: R<2>;
	let mut v188: u32;
	let mut v197: R<2>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v207: R<2>;
	let mut v210: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v176: R<1>;
	let mut v177: R<1>;
	let mut v178: bool;
	let mut v219: bool;
	let mut v180: u32;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v229: bool;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v223: R<1>;
	let mut v224: R<1>;
	let mut v234: R<1>;
	let mut v235: R<1>;
	let mut v236: u32;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v243: R<1>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v246: R<1>;
	let mut v247: R<1>;
	let mut v248: R<1>;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v251: R<1>;
	let mut v252: bool;
	let mut v256: R<1>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: u32;
	let mut v264: R<1>;
	let mut v267: R<2>;
	let mut v269: R<2>;
	let mut v271: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v289: R<1>;
	let mut v277: R<1>;
	let mut v278: R<1>;
	let mut v279: bool;
	let mut v281: u32;
	v3 = k;
	v11 = R([vdupq_n_u32(0); 1]);
	v18 = false;
	v19 = 0i64;
	v20 = 0i32;
	(v23, v24, v25, v26, v27, v28) = (v3, 0u32, splat64(v19 as u64), splat64(v19 as u64), v11, splat(if v18 { u32::MAX } else { 0 }));
	'l1: loop {
		'b6: {
			v29 = any(&v23);
			if v29 {
				v37 = clt_r(splat(v24 as u32), a5);
				v38 = and_r(v23, v37);
				v39 = any(&v38);
				if v39 {
					'b12: {
						if v39 {
							(v44, v45, v46, v47, v48) = (v38, splat(if true { u32::MAX } else { 0 }), 0u32, v25, v26);
							'l11: loop {
								'b21: {
									v49 = v45;
									v50 = and_r(v44, v49);
									v51 = any(&v50);
									if v51 {
										v67 = 320u32.wrapping_add(40u32.wrapping_mul(v24));
										v68 = 8u32.wrapping_mul(v46);
										v72 = (((a1.wrapping_add(((v67.wrapping_add(v68) as u64))) as u64)) as *const u64).read_unaligned();
										v74 = bsl_w(v50, splat64(((v72 as i64)) as u64), v47);
										v77 = add_r(add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5)), splat(v68 as u32));
										v80 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v50, v77), 1);
										v82 = bsl_w(v50, v80, v48);
										v84 = bsl_r(v50, eq64(v74, v82), v45);
										(v87, v88, v89) = (v84, v74, v82);
										break 'b21;
									} else {
										(v87, v88, v89) = (v45, v47, v48);
										break 'b21;
									}
								}
								v90 = bsl_r(v44, v87, v45);
								v91 = bic_r(v44, v27);
								v92 = any(&v91);
								if v92 {
									v94 = v46.wrapping_add(1u32);
									if v92 {
										if ((v94 < 4u32)) {
											(v44, v45, v46, v47, v48) = (v91, v90, v94, v88, v89);
											continue 'l11;
										} else {
											(v53, v54, v55) = (v90, v88, v89);
											break 'b12;
										}
									} else {
										(v53, v54, v55) = (v90, v88, v89);
										break 'b12;
									}
								} else {
									(v53, v54, v55) = (v90, v88, v89);
									break 'b12;
								}
							}
						} else {
							(v53, v54, v55) = (splat(if true { u32::MAX } else { 0 }), v25, v26);
							break 'b12;
						}
					}
					v56 = bic_r(v38, v27);
					v57 = v53;
					v58 = and_r(v56, v57);
					v59 = bsl_r(v58, splat(if false { u32::MAX } else { 0 }), v28);
					v60 = orr_r(v27, v58);
					v61 = bic_r(v38, v60);
					v62 = any(&v61);
					if v62 {
						v102 = v24.wrapping_add(1u32);
						(v23, v24, v25, v26, v27, v28) = (v61, v102, v54, v55, v60, v59);
						continue 'l1;
					} else {
						(v31, v32) = (v60, v59);
						break 'b6;
					}
				} else {
					(v31, v32) = (v27, v28);
					break 'b6;
				}
			} else {
				(v31, v32) = (v27, v28);
				break 'b6;
			}
		}
		'b14: {
			v33 = bic_r(v3, v31);
			v34 = any(&v33);
			if v34 {
				(v109, v110, v111, v112, v113, v114) = (v33, 0u32, splat(v20 as u32), splat64(v19 as u64), v31, v32);
				'l13: loop {
					'b24: {
						v115 = any(&v109);
						if v115 {
							v123 = clt_r(splat(v110 as u32), a3);
							v124 = and_r(v109, v123);
							v125 = any(&v124);
							if v125 {
								'b34: {
									v129 = (((a2.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
									v135 = (((a2.wrapping_add(((v129.wrapping_add(((4u32.wrapping_mul(v110) as u64))) as u64))) as u64)) as *const i32).read_unaligned();
									v136 = bsl_r(v124, splat(v135 as u32), v111);
									v137 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v136.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
									if v125 {
										(v140, v141, v142, v143) = (v124, v137, 0u32, v112);
										'l33: loop {
											'b45: {
												v144 = v141;
												v145 = and_r(v140, v144);
												v146 = any(&v145);
												if v146 {
													v160 = ib4a47c8dbde396a9(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v145, a2, v110, v142);
													v162 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
													v163 = 8u32.wrapping_mul(v142);
													v164 = add_r(v162, splat(v163 as u32));
													v167 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v145, v164), 1);
													v169 = bsl_w(v145, v167, v143);
													v171 = bsl_r(v145, eq64(splat64(v160 as u64), v169), v141);
													(v174, v175) = (v171, v169);
													break 'b45;
												} else {
													(v174, v175) = (v141, v143);
													break 'b45;
												}
											}
											v176 = bsl_r(v140, v174, v141);
											v177 = bic_r(v140, v113);
											v178 = any(&v177);
											if v178 {
												v180 = v142.wrapping_add(1u32);
												if v178 {
													if ((v180 < 4u32)) {
														(v140, v141, v142, v143) = (v177, v176, v180, v175);
														continue 'l33;
													} else {
														(v148, v149) = (v176, v175);
														break 'b34;
													}
												} else {
													(v148, v149) = (v176, v175);
													break 'b34;
												}
											} else {
												(v148, v149) = (v176, v175);
												break 'b34;
											}
										}
									} else {
										(v148, v149) = (v137, v112);
										break 'b34;
									}
								}
								v150 = bic_r(v124, v113);
								v151 = v148;
								v152 = and_r(v150, v151);
								v153 = bsl_r(v152, splat(if false { u32::MAX } else { 0 }), v114);
								v154 = orr_r(v113, v152);
								v155 = bic_r(v124, v154);
								v156 = any(&v155);
								if v156 {
									v188 = v110.wrapping_add(1u32);
									(v109, v110, v111, v112, v113, v114) = (v155, v188, v136, v149, v154, v153);
									continue 'l13;
								} else {
									(v117, v118) = (v154, v153);
									break 'b24;
								}
							} else {
								(v117, v118) = (v113, v114);
								break 'b24;
							}
						} else {
							(v117, v118) = (v113, v114);
							break 'b24;
						}
					}
					v119 = bic_r(v33, v117);
					v120 = any(&v119);
					if v120 {
						if ((a4 == 4294967295u32)) {
							v194 = bsl_r(v119, splat(if true { u32::MAX } else { 0 }), v118);
							v107 = v194;
							break 'b14;
						} else {
							if v120 {
								v197 = fla((cx.fp as u64).wrapping_add(6912), 352);
								v199 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), a5));
								v200 = add_r(v199, splat(0u32 as u32));
								v203 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v119, v200), 1);
								v204 = v203;
								v205 = fla((cx.fp as u64).wrapping_add(18176), 352);
								i351f3bbe1e68bd43(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v119, a0, a4, 0u32, v204);
								v207 = fla((cx.fp as u64).wrapping_add(59904), 352);
								cpyb((cx.fp as u64).wrapping_add(18176), (cx.fp as u64).wrapping_add(59904), &v119, 352);
								cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(18176), &v119, 352);
								v210 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v119, v197);
								(v213, v214, v215, v216, v217, v218) = (v119, v210, splat64(v19 as u64), splat64(v19 as u64), v117, v118);
								'l46: loop {
									'b55: {
										v219 = any(&v213);
										if v219 {
											v227 = cne_r(v214, splat(4294967295u32 as u32));
											v228 = and_r(v213, v227);
											v229 = any(&v228);
											if v229 {
												'b61: {
													if v229 {
														(v234, v235, v236, v237, v238) = (v228, splat(if true { u32::MAX } else { 0 }), 1u32, v215, v216);
														'l60: loop {
															'b66: {
																v239 = v235;
																v240 = and_r(v234, v239);
																v241 = any(&v240);
																if v241 {
																	v256 = i212108cf5a708271(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, a0, a4, v214);
																	v257 = fla((cx.fp as u64).wrapping_add(37120), 80);
																	if1bdfcb72010a4c0(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, a0, v256);
																	v259 = fla((cx.fp as u64).wrapping_add(49152), 80);
																	cpyb((cx.fp as u64).wrapping_add(37120), (cx.fp as u64).wrapping_add(49152), &v240, 80);
																	v261 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v240, v257, v214, splat(v236 as u32));
																	v262 = bsl_w(v240, v261, v237);
																	v263 = 8u32.wrapping_mul(v236);
																	v264 = add_r(v199, splat(v263 as u32));
																	v267 = ld_u64((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v240, v264), 1);
																	v269 = bsl_w(v240, v267, v238);
																	v271 = bsl_r(v240, eq64(v262, v269), v235);
																	(v274, v275, v276) = (v271, v262, v269);
																	break 'b66;
																} else {
																	(v274, v275, v276) = (v235, v237, v238);
																	break 'b66;
																}
															}
															v277 = bsl_r(v234, v274, v235);
															v278 = bic_r(v234, v217);
															v279 = any(&v278);
															if v279 {
																v281 = v236.wrapping_add(1u32);
																if v279 {
																	if ((v281 < 4u32)) {
																		(v234, v235, v236, v237, v238) = (v278, v277, v281, v275, v276);
																		continue 'l60;
																	} else {
																		(v243, v244, v245) = (v277, v275, v276);
																		break 'b61;
																	}
																} else {
																	(v243, v244, v245) = (v277, v275, v276);
																	break 'b61;
																}
															} else {
																(v243, v244, v245) = (v277, v275, v276);
																break 'b61;
															}
														}
													} else {
														(v243, v244, v245) = (splat(if true { u32::MAX } else { 0 }), v215, v216);
														break 'b61;
													}
												}
												v246 = bic_r(v228, v217);
												v247 = v243;
												v248 = and_r(v246, v247);
												v249 = bsl_r(v248, splat(if false { u32::MAX } else { 0 }), v218);
												v250 = orr_r(v217, v248);
												v251 = bic_r(v228, v250);
												v252 = any(&v251);
												if v252 {
													v289 = i00b1174609c456af(Cx { fp: cx.fp.wrapping_add(30720), ..cx }, v251, v197);
													(v213, v214, v215, v216, v217, v218) = (v251, v289, v244, v245, v250, v249);
													continue 'l46;
												} else {
													(v221, v222) = (v250, v249);
													break 'b55;
												}
											} else {
												(v221, v222) = (v217, v218);
												break 'b55;
											}
										} else {
											(v221, v222) = (v217, v218);
											break 'b55;
										}
									}
									v223 = bic_r(v119, v221);
									v224 = bsl_r(v223, splat(if true { u32::MAX } else { 0 }), v222);
									v107 = v224;
									break 'b14;
								}
							} else {
								v107 = v118;
								break 'b14;
							}
						}
					} else {
						v107 = v118;
						break 'b14;
					}
				}
			} else {
				v107 = v32;
				break 'b14;
			}
		}
		return v107;
	}
}

/// `wv_map_set`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadc31e482d7c8064(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: R<1>, a5: R<2>, a6: R<1>, a7: R<1>, a8: R<1>) {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v22: u64;
	let mut v24: u32;
	let mut v25: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v36: u64;
	let mut v37: R<1>;
	let mut v39: R<2>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v59: bool;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v98: u32;
	v2 = k;
	v14 = 0u32;
	v16 = R([vdupq_n_u32(0); 1]);
	v22 = (((a2.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
	v24 = (((v22.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
	v25 = v24.wrapping_sub(1u32);
	v26 = i62a6e334777eae21(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v2, a4, a5, a6);
	v27 = and_r(v26, splat(v25 as u32));
	if ((0u32 <= v25)) {
		(v30, v31, v32, v33, v34, v35) = (v2, v27, splat(v14 as u32), v16, splat(v14 as u32), 0u32);
		'l3: loop {
			'b8: {
				v36 = a3.wrapping_add(328u64);
				v37 = mul_r(splat(4u32 as u32), v31);
				v39 = add64(splat64(v36 as u64), cat_w(v37, R([vdupq_n_u32(0); 1])));
				v40 = a7;
				v41 = and_r(v30, v40);
				v42 = bic_r(v30, v40);
				v43 = any(&v41);
				if v43 {
					'b9: {
						v47 = { let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs1(o) };
						v48 = bsl_r(v41, v47, v32);
						v51 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v48.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
						v52 = v51;
						v53 = and_r(v41, v52);
						v54 = any(&v53);
						if v54 {
							v61 = i3677c4f42aa92c42(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v53, splat64(a0 as u64), splat64(a1 as u64), splat64(a2 as u64), a4, v48, a5, a6);
							v62 = bsl_r(v53, v61, v51);
							v65 = v62;
							break 'b9;
						} else {
							v65 = v51;
							break 'b9;
						}
					}
					v66 = v65;
					v67 = and_r(v41, v66);
					v68 = any(&v67);
					if v68 {
						{ let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = words1(a8); let ys = [0; 8]; let b = bits(&v67); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs1(o) };
						v71 = orr_r(v33, v67);
						(v57, v58) = (v71, v48);
						break 'b8;
					} else {
						(v57, v58) = (v33, v48);
						break 'b8;
					}
				} else {
					(v57, v58) = (v33, v32);
					break 'b8;
				}
			}
			'b14: {
				v59 = any(&v42);
				if v59 {
					v74 = { let a = at(0u64.wrapping_add((v36 as u64)), v37, 1); let xs = words1(splat(0u32 as u32)); let ys = words1(a8); let b = bits(&v42); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs1(o) };
					v75 = bsl_r(v42, v74, v34);
					v77 = ceq_r(v75, splat(4294967295u32 as u32));
					v78 = and_r(v42, v77);
					v79 = bic_r(v42, v78);
					v80 = bic_r(v79, v57);
					v82 = ceq_r(v75, splat(0u32 as u32));
					v83 = and_r(v80, v82);
					v84 = orr_r(v57, v83);
					(v87, v88, v89) = (v78, v84, v75);
					break 'b14;
				} else {
					(v87, v88, v89) = (v16, v57, v34);
					break 'b14;
				}
			}
			v90 = bic_r(v30, v87);
			v91 = bic_r(v90, v88);
			v94 = bsl_r(v91, and_r(add_r(v31, splat(1u32 as u32)), splat(v25 as u32)), v31);
			v95 = bic_r(v30, v88);
			v96 = any(&v95);
			if v96 {
				v98 = v35.wrapping_add(1u32);
				if v96 {
					if ((v98 <= v25)) {
						(v30, v31, v32, v33, v34, v35) = (v95, v94, v58, v88, v89, v98);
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

/// `wave_filter_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadc7d4960e0735d9(cx: Cx) {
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
	i6f0dd854ccf7ba8a(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_write_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadcd1beddc242a24(cx: Cx) {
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
	i8afa1913f9e21b42(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `atom_hash`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iadede66b9c986dea(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v2: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: bool;
	let mut v32: bool;
	let mut v35: bool;
	let mut v20: u32;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v28: u64;
	let mut v39: u32;
	let mut v40: u32;
	let mut v41: u64;
	let mut v42: u64;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v89: u64;
	let mut v92: u64;
	let mut v43: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v52: u64;
	let mut v58: bool;
	let mut v94: u64;
	let mut v62: u64;
	let mut v65: u64;
	let mut v66: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v67: bool;
	let mut v82: bool;
	let mut v85: bool;
	let mut v69: u32;
	let mut v70: u32;
	'b3: {
		v2 = k;
		v13 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = (cx.fp as u64).wrapping_add(1280);
		(((v14 as u64)) as *mut u32).write_unaligned(v13);
		v16 = (cx.fp as u64).wrapping_add(1536);
		v17 = ibe4fd5e60614d938(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
		v18 = (v17 != 0u32);
		if v18 {
			v32 = (v17 != 4294967295u32);
			v35 = v32;
			break 'b3;
		} else {
			v35 = v18;
			break 'b3;
		}
	}
	'b7: {
		if v35 {
			(v20, v21, v22, v23) = (v17, 0u32, 0u64, 2611923443488327891u64);
			'l6: loop {
				'b13: {
					if ((0u32 < v20)) {
						(v39, v40, v41, v42) = (0u32, v21, v22, v23);
						'l12: loop {
							'b19: {
								v43 = (((v16 as u64)) as *const u32).read_unaligned();
								v47 = (((v43.wrapping_shr(8u32.wrapping_mul(v39) as u32) & 255u32)) as u64);
								v48 = v40.checked_rem(8u32).unwrap_or(0);
								v52 = (v41 | v47.wrapping_shl(((8u32.wrapping_mul(v48) as u64)) as u32));
								if ((v48 == 7u32)) {
									v62 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v42, v52);
									(v65, v66) = (0u64, v62);
									break 'b19;
								} else {
									(v65, v66) = (v52, v42);
									break 'b19;
								}
							}
							v67 = any(&v2);
							if v67 {
								v69 = v39.wrapping_add(1u32);
								v70 = v40.wrapping_add(1u32);
								if v67 {
									if ((v69 < v20)) {
										(v39, v40, v41, v42) = (v69, v70, v65, v66);
										continue 'l12;
									} else {
										(v55, v56, v57) = (v70, v65, v66);
										break 'b13;
									}
								} else {
									(v55, v56, v57) = (v70, v65, v66);
									break 'b13;
								}
							} else {
								(v55, v56, v57) = (v40, v65, v66);
								break 'b13;
							}
						}
					} else {
						(v55, v56, v57) = (v21, v22, v23);
						break 'b13;
					}
				}
				v58 = any(&v2);
				if v58 {
					'b24: {
						v78 = ibe4fd5e60614d938(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a0, v14, v16);
						v79 = (v78 != 0u32);
						if v79 {
							v82 = (v78 != 4294967295u32);
							v85 = v82;
							break 'b24;
						} else {
							v85 = v79;
							break 'b24;
						}
					}
					if v85 {
						(v20, v21, v22, v23) = (v78, v55, v56, v57);
						continue 'l6;
					} else {
						(v26, v27, v28) = (v55, v57, v56);
						break 'b7;
					}
				} else {
					(v26, v27, v28) = (v55, v57, v56);
					break 'b7;
				}
			}
		} else {
			(v26, v27, v28) = (0u32, 2611923443488327891u64, 0u64);
			break 'b7;
		}
	}
	'b14: {
		if ((v26.checked_rem(8u32).unwrap_or(0) != 0u32)) {
			v89 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v27, v28);
			v92 = v89;
			break 'b14;
		} else {
			v92 = v27;
			break 'b14;
		}
	}
	v94 = ia935cbc36832cd5e(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v2, 0u64, 0u32, v92, ((v26 as u64)));
	return v94;
}

