//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `phase_gone`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic841fdcef0794373(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) {
	let mut v2: R<1>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v22: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v31: R<1>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<1>;
	let mut v70: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<2>;
	let mut v79: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<2>;
	let mut v84: R<1>;
	let mut v88: R<1>;
	let mut v89: R<1>;
	let mut v91: R<1>;
	'b3: {
		v2 = k;
		v15 = lda_u64(a1, v2);
		v16 = lda_u64(a1, v2);
		v18 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v20 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v22 = lda_u32(add64(v16, splat64(28u64 as u64)), v2);
		v24 = cne_r(v22, splat(0u32 as u32));
		v25 = bic_r(v2, v24);
		v26 = bsl_r(v25, v18, v20);
		v31 = lda_u32(add64(v15, cat_w(add_r(v26, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 1]))), v2);
		v32 = fla((cx.fp as u64).wrapping_add(9728), 24);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v31);
		v40 = lda_u32(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 1]))), v2);
		v41 = fla((cx.fp as u64).wrapping_add(10496), 24);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			i4554cc70ee44f76a(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, a1, v40);
			v49 = fla((cx.fp as u64).wrapping_add(15360), 24);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		} else {
			i818014822bf4736d(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v2, v42, v40);
			v53 = fla((cx.fp as u64).wrapping_add(15360), 24);
			cpyb((cx.fp as u64).wrapping_add(10496), (cx.fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		}
	}
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(10496), &v2, 24);
	v57 = ld_u32(((cx.fp as u64).wrapping_add(9728)) as *const u8, iota(0), 24);
	v58 = sub_r(a3, v57);
	v59 = fla((cx.fp as u64).wrapping_add(9744), 24);
	v60 = ld_u32(((cx.fp as u64).wrapping_add(9744)) as *const u8, iota(0), 24);
	v62 = cge_r(v58, v60);
	v63 = and_r(v2, v62);
	v64 = bic_r(v2, v63);
	v65 = any(&v64);
	if v65 {
		v67 = add64(a2, splat64(352u64 as u64));
		v68 = lda_u64(v67, v64);
		v69 = lo::<1, 2>(v68);
		v70 = fla((cx.fp as u64).wrapping_add(9748), 24);
		v71 = ld_u32(((cx.fp as u64).wrapping_add(9748)) as *const u8, iota(0), 24);
		v72 = add_r(v71, v58);
		v73 = ld_u32(((cx.fp as u64).wrapping_add(9728)) as *const u8, iota(0), 24);
		v74 = i3b21be06b19a4ae4(Cx { fp: cx.fp.wrapping_add(12288), ..cx }, v64, a0, a1, v73);
		v75 = add_r(v69, splat(40u32 as u32));
		v77 = i6c3a6102de66210b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v64, a2, v75, v72, 0u32, v74);
		v78 = lda_u64(v67, v64);
		v79 = lo::<1, 2>(v78);
		v80 = ld_u32(((cx.fp as u64).wrapping_add(9748)) as *const u8, iota(0), 24);
		v81 = add_r(v80, v58);
		v82 = lda_u64(a1, v64);
		v84 = lda_u32(add64(a1, splat64(44u64 as u64)), v64);
		v88 = lda_u32(add64(v82, cat_w(add_r(v84, v36), R([vdupq_n_u32(0); 1]))), v64);
		v89 = add_r(v79, splat(40u32 as u32));
		v91 = i6c3a6102de66210b(Cx { fp: cx.fp.wrapping_add(14336), ..cx }, v64, a2, v89, v81, 1u32, cat_w(v88, R([vdupq_n_u32(0); 1])));
		return ;
	} else {
		return ;
	}
}

/// `anti_rows_anti_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8724f8e0c7ef5fe(cx: Cx) {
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
	i8b3ecbaebb8ec36d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic882e737e5973b4d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v59: u32;
	let mut v63: u32;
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
	let mut v110: u32;
	let mut v111: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u32;
	let mut v118: u32;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v126: R<1>;
	let mut v142: R<1>;
	let mut v145: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v153: R<1>;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v163: bool;
	let mut v166: R<1>;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v10, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v10, v85);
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
		v96 = and_r(v10, v95);
		v97 = bic_r(v10, v96);
		v98 = any(&v97);
		if v98 {
			v110 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
			v111 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v110);
			v113 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v114 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v97, v53, v113);
			v116 = (((v111.wrapping_add(452u64) as u64)) as *const u32).read_unaligned();
			v118 = 336u32.wrapping_add(1704u32.wrapping_mul(v116));
			(v121, v122, v123) = (v97, splat(0u32 as u32), splat(0u32 as u32));
			'l11: loop {
				'b16: {
					v124 = any(&v121);
					if v124 {
						v135 = clt_r(v122, splat(v116 as u32));
						v136 = and_r(v121, v135);
						v137 = any(&v136);
						if v137 {
							'b19: {
								v142 = add_r(add_r(splat(336u32 as u32), mul_r(splat(1704u32 as u32), v122)), splat(416u32 as u32));
								v145 = ld_u32((0u64.wrapping_add((v114 as u64))) as *const u8, ix_on(v136, v142), 1);
								v147 = cne_r(v145, splat(0u32 as u32));
								v148 = and_r(v136, v147);
								v149 = any(&v148);
								if v149 {
									v153 = add_r(splat(v118 as u32), mul_r(splat(4u32 as u32), v123));
									{ let i = words1(v153); stj_u32(v148, v122, |j| ((0u64.wrapping_add((v114 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v158 = bsl_r(v148, add_r(v123, splat(1u32 as u32)), v123);
									v161 = v158;
									break 'b19;
								} else {
									v161 = v123;
									break 'b19;
								}
							}
							v162 = bic_r(v136, v96);
							v163 = any(&v162);
							if v163 {
								v166 = bsl_r(v162, add_r(v122, splat(1u32 as u32)), v122);
								(v121, v122, v123) = (v162, v166, v161);
								continue 'l11;
							} else {
								v126 = v161;
								break 'b16;
							}
						} else {
							v126 = v123;
							break 'b16;
						}
					} else {
						v126 = v123;
						break 'b16;
					}
				}
				(((v114.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v126)[last(&v97)] as u32));
				(((v114.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v114.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v116);
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_sketch_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic89d67b64282cd74(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v142: R<1>;
	let mut v145: R<1>;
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
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v68 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v60, v66);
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
								v142 = if09fcbbfe4c9b45c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), a3, v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = splat(v43 as u32);
								break 'b25;
							}
						}
						v147 = (words1(bsl_r(v133, splat(0u32 as u32), v145))[first(&v60) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, v88, a3, v147);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v60, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic8d3e4195c69d8a2(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v36: R<1>;
	let mut v34: R<1>;
	'b3: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = (l64(a1)[first(&v1) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v1, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v1) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i4e11b528e272a16f(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, a3);
			v26 = lo::<1, 2>(shr64(v24, (32u64 as u32) % 64));
			v28 = ic65aa92fb2df28ce(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v1, a0, a1, a2, v26, (lo::<1, 2>(v24)), 0u32, 1u32, a3);
			v30 = clt_r(v28, splat(1u32 as u32));
			v31 = bic_r(v1, v30);
			v32 = bsl_r(v31, v28, splat(1u32 as u32));
			v36 = v32;
			break 'b3;
		} else {
			v34 = idc5207f78c9ad5b2(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v1, v8, v12, v17, a3);
			v36 = v34;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic906f9107106cbaa(cx: Cx) {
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
	ia05f72c02c60734d(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v34, v35, v66, v67, v68);
	return;
}

/// `house_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic91abeb930459428(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `rl_find`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic91cb562959180e3(cx: Cx, k: R<1>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v10: u32;
	let mut v19: u32;
	let mut v15: u64;
	let mut v16: u32;
	let mut v21: R<1>;
	let mut v22: u32;
	let mut v23: u32;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v35: u32;
	let mut v31: u32;
	let mut v36: R<1>;
	let mut v37: u32;
	let mut v41: u32;
	let mut v42: R<1>;
	let mut v45: R<1>;
	let mut v46: u32;
	let mut v47: R<1>;
	let mut v48: bool;
	let mut v51: u32;
	let mut v54: u32;
	'b3: {
		v1 = k;
		v6 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		if ((a1 == 0u32)) {
			v19 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v15 = a0.wrapping_add(320u64);
				v16 = (((v15 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v16)) {
					(v21, v22, v23, v24) = (v1, 0u32, v10, v6);
					'l6: loop {
						'b10: {
							v31 = (((base_on(&v21, (a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v22).wrapping_add(0u32))) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
							if ((v31 == a1)) {
								v41 = if any(&v21) { v22 } else { v23 };
								v42 = orr_r(v24, v21);
								(v45, v46) = (v42, v41);
								break 'b10;
							} else {
								(v45, v46) = (v24, v23);
								break 'b10;
							}
						}
						v47 = bic_r(v21, v45);
						v48 = any(&v47);
						if v48 {
							v51 = if any(&v47) { v22.wrapping_add(1u32) } else { v22 };
							if v48 {
								v54 = (((v15 as u64)) as *const u32).read_unaligned();
								if ((v51 < v54)) {
									(v21, v22, v23, v24) = (v47, v51, v46, v45);
									continue 'l6;
								} else {
									(v34, v35) = (v45, v46);
									break 'b7;
								}
							} else {
								(v34, v35) = (v45, v46);
								break 'b7;
							}
						} else {
							(v34, v35) = (v45, v46);
							break 'b7;
						}
					}
				} else {
					(v34, v35) = (v6, v10);
					break 'b7;
				}
			}
			v36 = bic_r(v1, v34);
			v37 = if any(&v36) { 4294967295u32 } else { v35 };
			v19 = v37;
			break 'b3;
		}
	}
	return v19;
}

/// `ranged_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic92d1696663c95e0(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> R<2> {
	let mut v8: R<1>;
	let mut v21: i64;
	let mut v23: i32;
	let mut v29: u64;
	let mut v32: u64;
	let mut v35: i64;
	let mut v37: i32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v53: R<2>;
	let mut v74: R<2>;
	let mut v55: u32;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: R<2>;
	let mut v72: R<2>;
	'b3: {
		v8 = k;
		v21 = (((8u32 & ((!3u32)))) as i64);
		v23 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v29 = a0.wrapping_add(((((v21.wrapping_add((((v23 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = v29.wrapping_add(((a2.wrapping_mul(24u32) as u64)));
		v35 = (((16u32 & ((!7u32)))) as i64);
		v37 = (((v32.wrapping_add(16u64) as u64)) as *const i32).read_unaligned();
		v43 = v32.wrapping_add(((((v35.wrapping_add((((v37 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v44 = a1.wrapping_shr(12u32 as u32);
		v45 = (a1 & 4095u32);
		v47 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v47 == 1u32)) {
			v53 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v44.wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v74 = v53;
			break 'b3;
		} else {
			v55 = 2u32.wrapping_mul(v44);
			v59 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v64 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v8, v43.wrapping_add(((v55.wrapping_add(1u32).wrapping_mul(64u32) as u64))), splat(v45 as u32));
			v65 = v59;
			v67 = (((v32.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v68 = (v67 as u64);
			v69 = shl64(v65, (v68 as u32) % 64);
			v72 = orr_r(v69, v64);
			v74 = v72;
			break 'b3;
		}
	}
	return v74;
}

/// `enc_region`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic957bdc685004f76(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32, a3: u32, a4: u32, a5: u32, a6: u32, a7: u32) {
	let mut v0: R<1>;
	let mut v20: u64;
	let mut v22: u32;
	let mut v24: u64;
	let mut v25: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v38: u64;
	let mut v41: u64;
	let mut v42: u32;
	let mut v66: u32;
	v0 = k;
	v20 = (((a0 as u64)) as *const u64).read_unaligned();
	v22 = (((a0.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
	v24 = v20.wrapping_add(((v22 as u64)));
	v25 = (((v24 as u64)) as *const u32).read_unaligned();
	v26 = v22.wrapping_add(64u32);
	v28 = v26.wrapping_add(v25.wrapping_mul(32u32));
	(((v20.wrapping_add(((v28 as u64))) as u64)) as *mut u32).write_unaligned(a1);
	(((v20.wrapping_add(((v28.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a2);
	v38 = v20.wrapping_add(((v28.wrapping_add(8u32) as u64)));
	v41 = v20.wrapping_add(((v22.wrapping_add(4u32) as u64)));
	v42 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v38 as u64)) as *mut u32).write_unaligned(v42);
	(((v20.wrapping_add(((v28.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	(((v20.wrapping_add(((v28.wrapping_add(16u32) as u64))) as u64)) as *mut u32).write_unaligned(a4);
	(((v20.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *mut u32).write_unaligned(a5);
	(((v20.wrapping_add(((v28.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a6);
	(((v20.wrapping_add(((v28.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(a7);
	(((v24 as u64)) as *mut u32).write_unaligned(v25.wrapping_add(1u32));
	v66 = (((v41 as u64)) as *const u32).read_unaligned();
	(((v41 as u64)) as *mut u32).write_unaligned(v66.wrapping_add(a2));
	return ;
}

/// `layer_kills_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic95f4a92d04dfbd1(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: bool;
	let mut v9: u64;
	let mut v17: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	'b3: {
		v1 = k;
		v7 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v9 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		if v7 {
			v17 = 0u32;
			break 'b3;
		} else {
			v12 = i7cd30643281a2aba(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v1, v9);
			v14 = (((v9.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v15 = v12.wrapping_sub(v14);
			v17 = v15;
			break 'b3;
		}
	}
	return v17;
}

/// `po_rel`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98319bcfe9c402d(cx: Cx, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v8: u64;
	let mut v10: R<1>;
	let mut v11: R<1>;
	let mut v12: u64;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v20: R<1>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v42: R<2>;
	'b5: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = any(&v16);
		if v17 {
			'b6: {
				v20 = lda_u32(add64(a0, splat64(180u64 as u64)), v0);
				v22 = lda_u64(add64(a1, splat64(24u64 as u64)), v0);
				v24 = lda_u64(add64(a1, splat64(32u64 as u64)), v0);
				v25 = ibfc5808997a74f0b(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, a0, v22, v24, a2);
				v26 = i81ce5ac16251d0cb(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v20, v25);
				v27 = fla((cx.fp as u64).wrapping_add(16128), 80);
				v28 = any(&v11);
				if v28 {
					if842e3c820846fda(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, a0, v26);
					v35 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
					break 'b6;
				} else {
					ib0b75e66f1d9b0b6(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v8, v26);
					v39 = fla((cx.fp as u64).wrapping_add(28160), 80);
					cpyb((cx.fp as u64).wrapping_add(16128), (cx.fp as u64).wrapping_add(28160), &v0, 80);
					break 'b6;
				}
			}
			v42 = ief128bacd117ba22(Cx { fp: cx.fp.wrapping_add(19456), ..cx }, v0, v27, v25, splat(5u32 as u32));
			v32 = v42;
			break 'b5;
		} else {
			v30 = i8bf9c355de881c98(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v8, v12, a2);
			v32 = v30;
			break 'b5;
		}
	}
	return v32;
}

/// `cache_is_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic98f0d01f1d41dd3(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: u32, a4: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: R<2>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<1>;
	let mut v29: bool;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v33: R<1>;
	let mut v39: bool;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v52: R<2>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v72: R<1>;
	'b4: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 1])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ld_u32(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38) = (v28, splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }), v27);
			'l3: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v47 = clt_r(v36, splat(a3 as u32));
						v48 = and_r(v35, v47);
						v49 = any(&v48);
						if v49 {
							v52 = add64(v15, splat64(8u64 as u64));
							v56 = lda_u16(add64(v52, cat_w(mul_r(splat(2u32 as u32), v36), R([vdupq_n_u32(0); 1]))), v48);
							v57 = v56;
							v61 = lda_u32(add64(a4, mul64(cat_w(v36, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64))), v48);
							v63 = cne_r(v57, v61);
							v64 = and_r(v48, v63);
							v65 = bsl_r(v64, splat(if false { u32::MAX } else { 0 }), v37);
							v66 = orr_r(v38, v64);
							v67 = bic_r(v48, v66);
							v68 = any(&v67);
							if v68 {
								v72 = bsl_r(v67, add_r(v36, splat(1u32 as u32)), v36);
								(v35, v36, v37, v38) = (v67, v72, v65, v66);
								continue 'l3;
							} else {
								(v41, v42) = (v66, v65);
								break 'b9;
							}
						} else {
							(v41, v42) = (v38, v37);
							break 'b9;
						}
					} else {
						(v41, v42) = (v38, v37);
						break 'b9;
					}
				}
				v43 = bic_r(v28, v41);
				v44 = bsl_r(v43, splat(if true { u32::MAX } else { 0 }), v42);
				v33 = v44;
				break 'b4;
			}
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v33;
}

/// `wave_head_claim`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9b7a0397ace70a1(cx: Cx) {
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
	ia00aee8a8156deae(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_key_step`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9da46f07de99ffc(cx: Cx, k: R<1>, a0: u64, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v11: R<1>;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: bool;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v18: R<1>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v35: R<1>;
	v3 = k;
	v11 = if0aeb985810436d1(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v3, a0, a1, a2, true, (0i64 as i64), (0i64 as i64));
	(v13, v14, v15) = (v3, splat(0u32 as u32), v11);
	'l1: loop {
		'b6: {
			v16 = any(&v13);
			if v16 {
				v20 = clt_r(v14, a3);
				v23 = and_r(v20, cne_r(v15, splat(4294967295u32 as u32)));
				v24 = and_r(v13, v23);
				v25 = any(&v24);
				if v25 {
					v28 = ibd57bf154af6778e(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v29 = i5c15224620eab1ec(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, v15);
					v30 = i53c88010c013d2ad(Cx { fp: cx.fp.wrapping_add(8704), ..cx }, v24, a0, a1, a2, false, v28, v29);
					v31 = bsl_r(v24, v30, v15);
					if v25 {
						v35 = bsl_r(v24, add_r(v14, splat(1u32 as u32)), v14);
						(v13, v14, v15) = (v24, v35, v31);
						continue 'l1;
					} else {
						v18 = v31;
						break 'b6;
					}
				} else {
					v18 = v15;
					break 'b6;
				}
			} else {
				v18 = v15;
				break 'b6;
			}
		}
		return v18;
	}
}

/// `rr_number`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f79345acf0fa55(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>, a2: R<2>) -> R<1> {
	let mut v5: R<1>;
	let mut v17: u64;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: u64;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v28: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: bool;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<1>;
	let mut v60: R<2>;
	let mut v61: R<1>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<2>;
	let mut v78: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v82: R<1>;
	let mut v83: R<2>;
	let mut v85: R<1>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: R<1>;
	let mut v100: bool;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v114: R<1>;
	let mut v115: R<2>;
	let mut v116: R<1>;
	let mut v127: R<2>;
	let mut v130: R<1>;
	let mut v132: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v153: R<1>;
	let mut v156: R<1>;
	let mut v158: R<2>;
	let mut v162: R<1>;
	'b5: {
		v5 = k;
		v17 = (l64(a0)[first(&v5) & 7] as u64);
		v19 = eq64(a0, splat64(v17 as u64));
		v20 = bic_r(v5, v19);
		v21 = (l64(a2)[first(&v5) & 7] as u64);
		v23 = eq64(a2, splat64(v21 as u64));
		v24 = bic_r(v5, v23);
		v25 = orr_r(v20, v24);
		v26 = any(&v25);
		if v26 {
			v28 = i0ddf5173f80c0e2f(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v5, a0, a1);
			v31 = cne_r(and_r(v28, splat(65535u32 as u32)), splat(44u32 as u32));
			v32 = and_r(v5, v31);
			v33 = bic_r(v5, v32);
			v34 = any(&v33);
			if v34 {
				'b8: {
					v40 = fla((cx.fp as u64).wrapping_add(768), 24);
					v41 = fla((cx.fp as u64).wrapping_add(1536), 24);
					v42 = (l64(a0)[first(&v33) & 7] as u64);
					v44 = eq64(a0, splat64(v42 as u64));
					v45 = bic_r(v33, v44);
					v46 = any(&v45);
					if v46 {
						i16a5691501469292(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, a0, a1);
						v50 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					} else {
						ie26dd7d1eb53d9ea(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v33, v42, a1);
						v54 = fla((cx.fp as u64).wrapping_add(5632), 24);
						cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(5632), &v33, 24);
						break 'b8;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(768), (cx.fp as u64).wrapping_add(1536), &v33, 24);
				v58 = fla((cx.fp as u64).wrapping_add(776), 24);
				v59 = ld_u32(((cx.fp as u64).wrapping_add(776)) as *const u8, iota(0), 24);
				v60 = fla((cx.fp as u64).wrapping_add(780), 24);
				v61 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v62 = clt_r(v59, v61);
				v63 = v62;
				v64 = and_r(v33, v63);
				v65 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v66 = cat_w(v59, R([vdupq_n_u32(0); 1]));
				v68 = lda_u8(add64(v65, v66), v64);
				v71 = and_r(v62, ceq_r(v68, splat((45i64 as i32) as u32)));
				v72 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v73 = clt_r(v59, v72);
				v74 = v73;
				v75 = and_r(v33, v74);
				v76 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v78 = lda_u8(add64(v76, v66), v75);
				v80 = ceq_r(v78, splat((45i64 as i32) as u32));
				v81 = v80;
				v82 = bic_r(v75, v81);
				v83 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
				v85 = lda_u8(add64(v83, v66), v82);
				v90 = and_r(v73, orr_r(v80, ceq_r(v85, splat((43i64 as i32) as u32))));
				v91 = and_r(v33, v90);
				v93 = bsl_r(v91, add_r(v59, splat(1u32 as u32)), v59);
				v94 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
				v96 = ceq_r(v93, v94);
				v97 = and_r(v33, v96);
				v98 = orr_r(v32, v97);
				v99 = bic_r(v33, v98);
				v100 = any(&v99);
				if v100 {
					v102 = v71;
					v103 = bic_r(v99, v102);
					v104 = bsl_w(v103, splat64(9223372036854775807u64 as u64), splat64(9223372036854775808u64 as u64));
					(v107, v108, v109, v110, v111) = (v99, v93, splat64(0u64 as u64), splat(if false { u32::MAX } else { 0 }), v98);
					'l11: loop {
						'b16: {
							v112 = any(&v107);
							if v112 {
								v120 = ld_u32(((cx.fp as u64).wrapping_add(780)) as *const u8, iota(0), 24);
								v122 = clt_r(v108, v120);
								v123 = and_r(v107, v122);
								v124 = any(&v123);
								if v124 {
									v127 = ld_u64(((cx.fp as u64).wrapping_add(768)) as *const u8, iota(0), 24);
									v130 = lda_u8(add64(v127, cat_w(v108, R([vdupq_n_u32(0); 1]))), v123);
									v132 = sub_r(v130, splat(48u32 as u32));
									v133 = cgt_r(v132, splat(9u32 as u32));
									v134 = v133;
									v135 = bic_r(v123, v134);
									v136 = cat_w(v132, R([vdupq_n_u32(0); 1]));
									v137 = sub64(v104, v136);
									v141 = orr_r(v133, lt64(({ let w0 = l64(v137); let w1 = l64(splat64(10u64 as u64)); r64(core::array::from_fn(|j| ((((w0[j] as u64)) / ((w1[j] as u64))) as u64))) }), v109));
									v142 = and_r(v123, v141);
									v143 = bsl_r(v142, splat(if false { u32::MAX } else { 0 }), v110);
									v144 = orr_r(v111, v142);
									v145 = bic_r(v123, v144);
									v148 = bsl_w(v145, add64(mul64(v109, splat64(10u64 as u64)), v136), v109);
									v149 = any(&v145);
									if v149 {
										v153 = bsl_r(v145, add_r(v108, splat(1u32 as u32)), v108);
										(v107, v108, v109, v110, v111) = (v145, v153, v148, v143, v144);
										continue 'l11;
									} else {
										(v114, v115, v116) = (v144, v148, v143);
										break 'b16;
									}
								} else {
									(v114, v115, v116) = (v111, v109, v110);
									break 'b16;
								}
							} else {
								(v114, v115, v116) = (v111, v109, v110);
								break 'b16;
							}
						}
						v117 = bic_r(v99, v114);
						v118 = any(&v117);
						if v118 {
							v156 = bic_r(v117, v102);
							v158 = sub64(splat64(0u64 as u64), v115);
							sta_u64(a2, v117, bsl_w(v156, v115, v158));
							v162 = bsl_r(v117, splat(if true { u32::MAX } else { 0 }), v116);
							v38 = v162;
							break 'b5;
						} else {
							v38 = v116;
							break 'b5;
						}
					}
				} else {
					v38 = splat(if false { u32::MAX } else { 0 });
					break 'b5;
				}
			} else {
				v38 = splat(if false { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v36 = ic49b9932c3098f92(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v5, v17, a1, v21);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `ic_get`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ic9f8d201bb0106a8(cx: Cx, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v17: R<1>;
	let mut v29: u64;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v33: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v68: R<1>;
	let mut v69: u64;
	let mut v73: R<2>;
	let mut v75: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v96: R<2>;
	let mut v97: R<1>;
	let mut v100: R<1>;
	let mut v101: R<2>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v106: R<1>;
	let mut v107: R<1>;
	let mut v108: bool;
	let mut v112: R<1>;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v115: R<1>;
	let mut v116: R<2>;
	let mut v123: bool;
	let mut v117: R<1>;
	let mut v118: bool;
	let mut v168: R<1>;
	let mut v169: R<1>;
	let mut v170: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v177: R<1>;
	let mut v178: R<1>;
	let mut v179: R<1>;
	let mut v180: R<1>;
	let mut v181: R<1>;
	let mut v182: R<1>;
	let mut v125: R<1>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v131: R<1>;
	let mut v132: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: u64;
	let mut v140: R<2>;
	let mut v142: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v148: R<2>;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v163: R<2>;
	let mut v164: R<1>;
	let mut v192: R<1>;
	let mut v193: R<1>;
	let mut v194: bool;
	let mut v197: R<1>;
	let mut v198: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<1>;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: u64;
	let mut v214: R<2>;
	let mut v216: R<1>;
	let mut v218: R<1>;
	let mut v219: R<1>;
	let mut v222: R<2>;
	let mut v226: R<2>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v235: R<2>;
	let mut v238: R<2>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v262: R<1>;
	let mut v265: R<1>;
	let mut v266: R<1>;
	let mut v267: bool;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: R<1>;
	let mut v274: R<1>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v281: R<2>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v291: u64;
	let mut v295: R<2>;
	let mut v297: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v303: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v318: R<2>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v323: R<1>;
	let mut v324: R<1>;
	let mut v328: R<2>;
	let mut v330: R<1>;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v336: R<2>;
	let mut v340: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v348: R<2>;
	let mut v350: R<1>;
	let mut v351: R<2>;
	let mut v352: R<2>;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v357: R<2>;
	let mut v359: R<1>;
	let mut v360: R<1>;
	let mut v362: R<1>;
	let mut v363: R<1>;
	let mut v367: R<2>;
	let mut v369: R<1>;
	let mut v371: R<1>;
	let mut v372: R<1>;
	let mut v375: R<2>;
	let mut v379: R<2>;
	let mut v381: R<2>;
	let mut v382: R<2>;
	let mut v387: R<2>;
	let mut v389: R<2>;
	let mut v392: R<2>;
	let mut v393: R<1>;
	let mut v396: R<1>;
	let mut v397: R<2>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: u64;
	let mut v415: R<2>;
	let mut v417: R<1>;
	let mut v419: R<1>;
	let mut v420: R<1>;
	let mut v423: R<2>;
	let mut v427: R<2>;
	let mut v429: R<2>;
	let mut v430: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v438: R<2>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v448: R<2>;
	let mut v450: R<1>;
	let mut v452: R<1>;
	let mut v453: R<1>;
	let mut v456: R<2>;
	let mut v460: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v471: R<2>;
	'b5: {
		v17 = k;
		v29 = (l64(a0)[first(&v17) & 7] as u64);
		v31 = eq64(a0, splat64(v29 as u64));
		v32 = bic_r(v17, v31);
		v33 = any(&v32);
		if v33 {
			v36 = lda_u32(add64(a0, splat64(0u64 as u64)), v17);
			v38 = lda_u32(add64(a0, splat64(4u64 as u64)), v17);
			v40 = lda_u32(add64(a0, splat64(12u64 as u64)), v17);
			v42 = lda_u64(add64(a0, splat64(24u64 as u64)), v17);
			v44 = ceq_r(v36, splat(0u32 as u32));
			v45 = and_r(v17, v44);
			v46 = bic_r(v17, v45);
			v47 = any(&v46);
			if v47 {
				'b8: {
					v54 = ceq_r(v36, splat(1u32 as u32));
					v55 = and_r(v46, v54);
					v56 = any(&v55);
					if v56 {
						v59 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v55, a0);
						v60 = cat_w(a1, R([vdupq_n_u32(0); 1]));
						v61 = cat_w(v38, R([vdupq_n_u32(0); 1]));
						v62 = mul64(v60, v61);
						v64 = ceq_r(v38, splat(0u32 as u32));
						v65 = bic_r(v55, v64);
						v67 = cge_r(v38, splat(64u32 as u32));
						v68 = bic_r(v65, v67);
						v69 = (!0u64);
						v73 = bsl_w(v65, bsl_w(v68, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v61), splat(63))), splat64(1u64 as u64)), splat64(v69 as u64)), splat64(0u64 as u64));
						v75 = lo::<1, 2>(shr64(v62, (6u64 as u32) % 64));
						v77 = lo::<1, 2>(and_r(v62, splat64(63u64 as u64)));
						v78 = mul_r(splat(8u32 as u32), v75);
						v81 = lda_u64(add64(v59, cat_w(v78, R([vdupq_n_u32(0); 1]))), v55);
						v85 = lda_u64(add64(v59, cat_w(add_r(v78, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v55);
						v87 = shrv64(v81, and_r(lo::<1, 2>(cat_w(v77, R([vdupq_n_u32(0); 1]))), splat(63)));
						v88 = shl64(v85, (1u64 as u32) % 64);
						v96 = bsl_w(v55, add64(v42, and_r(orr_r(v87, shlv64(v88, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v77), R([vdupq_n_u32(0); 1]))), splat(63)))), v73)), v42);
						v97 = orr_r(v45, v55);
						(v100, v101) = (v97, v96);
						break 'b8;
					} else {
						(v100, v101) = (v45, v42);
						break 'b8;
					}
				}
				v102 = bic_r(v46, v100);
				v103 = any(&v102);
				if v103 {
					'b14: {
						v106 = ceq_r(v36, splat(2u32 as u32));
						v107 = and_r(v102, v106);
						v108 = any(&v107);
						if v108 {
							v112 = lda_u32(add64(a0, splat64(16u64 as u64)), v107);
							(v120, v121, v122) = (v107, v112, splat(0u32 as u32));
							'l13: loop {
								'b21: {
									v123 = any(&v120);
									if v123 {
										v168 = cgt_r(sub_r(v121, v122), splat(1u32 as u32));
										v169 = and_r(v120, v168);
										v170 = any(&v169);
										if v170 {
											v174 = R(core::array::from_fn(|r| vshlq_u32(add_r(v122, v121).0[r], vdupq_n_s32(-1))));
											v175 = i5ed6a955e0aedbcd(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v169, a0, v174);
											v177 = cle_r(v175, a1);
											v178 = and_r(v169, v177);
											v179 = bic_r(v169, v177);
											v180 = bsl_r(v178, v174, v122);
											v181 = bsl_r(v179, v174, v121);
											v182 = bic_r(v169, v100);
											(v120, v121, v122) = (v182, v181, v180);
											continue 'l13;
										} else {
											break 'b21;
										}
									} else {
										break 'b21;
									}
								}
								v125 = bic_r(v107, v100);
								v126 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v125, a0);
								v127 = cat_w(v122, R([vdupq_n_u32(0); 1]));
								v128 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v129 = mul64(v127, v128);
								v131 = ceq_r(v38, splat(0u32 as u32));
								v132 = bic_r(v125, v131);
								v134 = cge_r(v38, splat(64u32 as u32));
								v135 = bic_r(v132, v134);
								v136 = (!0u64);
								v140 = bsl_w(v132, bsl_w(v135, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v128), splat(63))), splat64(1u64 as u64)), splat64(v136 as u64)), splat64(0u64 as u64));
								v142 = lo::<1, 2>(shr64(v129, (6u64 as u32) % 64));
								v144 = lo::<1, 2>(and_r(v129, splat64(63u64 as u64)));
								v145 = mul_r(splat(8u32 as u32), v142);
								v148 = lda_u64(add64(v126, cat_w(v145, R([vdupq_n_u32(0); 1]))), v125);
								v152 = lda_u64(add64(v126, cat_w(add_r(v145, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v125);
								v154 = shrv64(v148, and_r(lo::<1, 2>(cat_w(v144, R([vdupq_n_u32(0); 1]))), splat(63)));
								v155 = shl64(v152, (1u64 as u32) % 64);
								v163 = bsl_w(v125, add64(v42, and_r(orr_r(v154, shlv64(v155, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v144), R([vdupq_n_u32(0); 1]))), splat(63)))), v140)), v101);
								v164 = orr_r(v100, v125);
								(v115, v116) = (v164, v163);
								break 'b14;
							}
						} else {
							(v115, v116) = (v100, v101);
							break 'b14;
						}
					}
					v117 = bic_r(v102, v115);
					v118 = any(&v117);
					if v118 {
						'b26: {
							v186 = ceq_r(v36, splat(3u32 as u32));
							v187 = and_r(v117, v186);
							v188 = any(&v187);
							if v188 {
								'b27: {
									v192 = ceq_r(v38, splat(0u32 as u32));
									v193 = bic_r(v187, v192);
									v194 = any(&v193);
									if v194 {
										v202 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v193, a0);
										v203 = cat_w(a1, R([vdupq_n_u32(0); 1]));
										v204 = cat_w(v38, R([vdupq_n_u32(0); 1]));
										v205 = mul64(v203, v204);
										v206 = bic_r(v193, v192);
										v208 = cge_r(v38, splat(64u32 as u32));
										v209 = bic_r(v206, v208);
										v210 = (!0u64);
										v214 = bsl_w(v206, bsl_w(v209, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v204), splat(63))), splat64(1u64 as u64)), splat64(v210 as u64)), splat64(0u64 as u64));
										v216 = lo::<1, 2>(shr64(v205, (6u64 as u32) % 64));
										v218 = lo::<1, 2>(and_r(v205, splat64(63u64 as u64)));
										v219 = mul_r(splat(8u32 as u32), v216);
										v222 = lda_u64(add64(v202, cat_w(v219, R([vdupq_n_u32(0); 1]))), v193);
										v226 = lda_u64(add64(v202, cat_w(add_r(v219, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v193);
										v228 = shrv64(v222, and_r(lo::<1, 2>(cat_w(v218, R([vdupq_n_u32(0); 1]))), splat(63)));
										v229 = shl64(v226, (1u64 as u32) % 64);
										v235 = bsl_w(v193, and_r(orr_r(v228, shlv64(v229, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v218), R([vdupq_n_u32(0); 1]))), splat(63)))), v214), splat64(0u64 as u64));
										v238 = v235;
										break 'b27;
									} else {
										v238 = splat64(0u64 as u64);
										break 'b27;
									}
								}
								v240 = lda_u64(add64(a0, splat64(32u64 as u64)), v187);
								v241 = v240;
								v242 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v243 = v241;
								v246 = mul64(v242, cat_w((lo::<1, 2>(v243)), R([vdupq_n_u32(0); 1])));
								v247 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v251 = shl64(mul64(v247, sar64(v243, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
								v255 = add64(v42, add64(v251, shr64(v246, (16u64 as u32) % 64)));
								v257 = lda_u64(add64(a0, splat64(40u64 as u64)), v187);
								v258 = add64(v255, v257);
								v261 = bsl_w(v187, add64(v258, v238), v116);
								v262 = orr_r(v115, v187);
								(v197, v198) = (v262, v261);
								break 'b26;
							} else {
								(v197, v198) = (v115, v116);
								break 'b26;
							}
						}
						v199 = bic_r(v117, v197);
						v200 = any(&v199);
						if v200 {
							'b32: {
								v265 = ceq_r(v36, splat(4u32 as u32));
								v266 = and_r(v199, v265);
								v267 = any(&v266);
								if v267 {
									v270 = i644b584957be9d9f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v271 = v270;
									v272 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32)))));
									v274 = lda_u32(add64(a0, splat64(16u64 as u64)), v266);
									v275 = cat_w(v274, R([vdupq_n_u32(0); 1]));
									v276 = cat_w(v38, R([vdupq_n_u32(0); 1]));
									v281 = mul64(add64(shr64(add64(mul64(v275, v276), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
									v282 = v271;
									v283 = cat_w(v272, R([vdupq_n_u32(0); 1]));
									v284 = mul64(v283, v276);
									v286 = ceq_r(v38, splat(0u32 as u32));
									v287 = bic_r(v266, v286);
									v289 = cge_r(v38, splat(64u32 as u32));
									v290 = bic_r(v287, v289);
									v291 = (!0u64);
									v295 = bsl_w(v287, bsl_w(v290, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v276), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v297 = lo::<1, 2>(shr64(v284, (6u64 as u32) % 64));
									v299 = lo::<1, 2>(and_r(v284, splat64(63u64 as u64)));
									v300 = mul_r(splat(8u32 as u32), v297);
									v303 = lda_u64(add64(v282, cat_w(v300, R([vdupq_n_u32(0); 1]))), v266);
									v307 = lda_u64(add64(v282, cat_w(add_r(v300, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v309 = shrv64(v303, and_r(lo::<1, 2>(cat_w(v299, R([vdupq_n_u32(0); 1]))), splat(63)));
									v310 = shl64(v307, (1u64 as u32) % 64);
									v315 = and_r(orr_r(v309, shlv64(v310, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v299), R([vdupq_n_u32(0); 1]))), splat(63)))), v295);
									v316 = cat_w(v40, R([vdupq_n_u32(0); 1]));
									v318 = add64(v281, mul64(v283, v316));
									v320 = ceq_r(v40, splat(0u32 as u32));
									v321 = bic_r(v266, v320);
									v323 = cge_r(v40, splat(64u32 as u32));
									v324 = bic_r(v321, v323);
									v328 = bsl_w(v321, bsl_w(v324, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v316), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v330 = lo::<1, 2>(shr64(v318, (6u64 as u32) % 64));
									v332 = lo::<1, 2>(and_r(v318, splat64(63u64 as u64)));
									v333 = mul_r(splat(8u32 as u32), v330);
									v336 = lda_u64(add64(v282, cat_w(v333, R([vdupq_n_u32(0); 1]))), v266);
									v340 = lda_u64(add64(v282, cat_w(add_r(v333, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v342 = shrv64(v336, and_r(lo::<1, 2>(cat_w(v332, R([vdupq_n_u32(0); 1]))), splat(63)));
									v343 = shl64(v340, (1u64 as u32) % 64);
									v348 = and_r(orr_r(v342, shlv64(v343, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v332), R([vdupq_n_u32(0); 1]))), splat(63)))), v328);
									v350 = lo::<1, 2>(and_r(v348, splat64(127u64 as u64)));
									v351 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v266, a0);
									v352 = shr64(v348, (7u64 as u32) % 64);
									v354 = cat_w(and_r(a1, splat(127u32 as u32)), R([vdupq_n_u32(0); 1]));
									v355 = cat_w(v350, R([vdupq_n_u32(0); 1]));
									v357 = add64(v352, mul64(v354, v355));
									v359 = ceq_r(v350, splat(0u32 as u32));
									v360 = bic_r(v266, v359);
									v362 = cge_r(v350, splat(64u32 as u32));
									v363 = bic_r(v360, v362);
									v367 = bsl_w(v360, bsl_w(v363, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v355), splat(63))), splat64(1u64 as u64)), splat64(v291 as u64)), splat64(0u64 as u64));
									v369 = lo::<1, 2>(shr64(v357, (6u64 as u32) % 64));
									v371 = lo::<1, 2>(and_r(v357, splat64(63u64 as u64)));
									v372 = mul_r(splat(8u32 as u32), v369);
									v375 = lda_u64(add64(v351, cat_w(v372, R([vdupq_n_u32(0); 1]))), v266);
									v379 = lda_u64(add64(v351, cat_w(add_r(v372, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v266);
									v381 = shrv64(v375, and_r(lo::<1, 2>(cat_w(v371, R([vdupq_n_u32(0); 1]))), splat(63)));
									v382 = shl64(v379, (1u64 as u32) % 64);
									v387 = and_r(orr_r(v381, shlv64(v382, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v371), R([vdupq_n_u32(0); 1]))), splat(63)))), v367);
									v389 = add64(v42, v315);
									v392 = bsl_w(v266, add64(v389, v387), v198);
									v393 = orr_r(v197, v266);
									(v396, v397) = (v393, v392);
									break 'b32;
								} else {
									(v396, v397) = (v197, v198);
									break 'b32;
								}
							}
							v398 = bic_r(v199, v396);
							v399 = any(&v398);
							if v399 {
								v401 = i1d1093a506059b97(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v402 = cat_w(a1, R([vdupq_n_u32(0); 1]));
								v403 = cat_w(v40, R([vdupq_n_u32(0); 1]));
								v404 = mul64(v402, v403);
								v406 = ceq_r(v40, splat(0u32 as u32));
								v407 = bic_r(v398, v406);
								v409 = cge_r(v40, splat(64u32 as u32));
								v410 = bic_r(v407, v409);
								v411 = (!0u64);
								v415 = bsl_w(v407, bsl_w(v410, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v403), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v417 = lo::<1, 2>(shr64(v404, (6u64 as u32) % 64));
								v419 = lo::<1, 2>(and_r(v404, splat64(63u64 as u64)));
								v420 = mul_r(splat(8u32 as u32), v417);
								v423 = lda_u64(add64(v401, cat_w(v420, R([vdupq_n_u32(0); 1]))), v398);
								v427 = lda_u64(add64(v401, cat_w(add_r(v420, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v398);
								v429 = shrv64(v423, and_r(lo::<1, 2>(cat_w(v419, R([vdupq_n_u32(0); 1]))), splat(63)));
								v430 = shl64(v427, (1u64 as u32) % 64);
								v435 = and_r(orr_r(v429, shlv64(v430, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v419), R([vdupq_n_u32(0); 1]))), splat(63)))), v415);
								v436 = i644b584957be9d9f(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v398, a0);
								v437 = cat_w(v38, R([vdupq_n_u32(0); 1]));
								v438 = mul64(v435, v437);
								v440 = ceq_r(v38, splat(0u32 as u32));
								v441 = bic_r(v398, v440);
								v443 = cge_r(v38, splat(64u32 as u32));
								v444 = bic_r(v441, v443);
								v448 = bsl_w(v441, bsl_w(v444, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<1, 2>(v437), splat(63))), splat64(1u64 as u64)), splat64(v411 as u64)), splat64(0u64 as u64));
								v450 = lo::<1, 2>(shr64(v438, (6u64 as u32) % 64));
								v452 = lo::<1, 2>(and_r(v438, splat64(63u64 as u64)));
								v453 = mul_r(splat(8u32 as u32), v450);
								v456 = lda_u64(add64(v436, cat_w(v453, R([vdupq_n_u32(0); 1]))), v398);
								v460 = lda_u64(add64(v436, cat_w(add_r(v453, splat(8u32 as u32)), R([vdupq_n_u32(0); 1]))), v398);
								v462 = shrv64(v456, and_r(lo::<1, 2>(cat_w(v452, R([vdupq_n_u32(0); 1]))), splat(63)));
								v463 = shl64(v460, (1u64 as u32) % 64);
								v471 = bsl_w(v398, add64(v42, and_r(orr_r(v462, shlv64(v463, and_r(lo::<1, 2>(cat_w(sub_r(splat(63u32 as u32), v452), R([vdupq_n_u32(0); 1]))), splat(63)))), v448)), v397);
								v51 = v471;
								break 'b5;
							} else {
								v51 = v397;
								break 'b5;
							}
						} else {
							v51 = v198;
							break 'b5;
						}
					} else {
						v51 = v116;
						break 'b5;
					}
				} else {
					v51 = v101;
					break 'b5;
				}
			} else {
				v51 = v42;
				break 'b5;
			}
		} else {
			v49 = i3bb3f741f79fbf2b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v17, v29, a1);
			v51 = v49;
			break 'b5;
		}
	}
	return v51;
}

/// `k0_atom`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica2c760e5a9f4fe9(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: R<1>, a4: R<2>, a5: R<1>, a6: u64) -> R<1> {
	let mut v0: R<1>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v23: i64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: i64;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: i64;
	let mut v33: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v40: bool;
	let mut v43: R<1>;
	let mut v45: R<1>;
	let mut v47: R<1>;
	let mut v48: R<1>;
	let mut v49: bool;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v56: R<1>;
	let mut v57: R<1>;
	'b5: {
		v0 = k;
		v14 = fla((cx.fp as u64).wrapping_add(1792), 8);
		v15 = idca5f9fdabb60408(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v0, splat64(a0 as u64), a5, v14, splat64(a6 as u64));
		v17 = cne_r(v15, splat(4294967295u32 as u32));
		v18 = and_r(v0, v17);
		v19 = bic_r(v0, v18);
		v20 = any(&v19);
		if v20 {
			v23 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v24 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v25 = sx64(a3);
			v26 = ((-1i64 as i32) as i64);
			v27 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			if5c8d699ba48dd6e(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a1, 1u32, v23, v24, v25, v26, a4, v27);
			v29 = ld64n((cx.fp as u64).wrapping_add(1792) as u64);
			v31 = (((a0.wrapping_add(184u64) as u64)) as *const i64).read_unaligned();
			v33 = ib12fb2bbaf3d417f(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v19, a0, a1, a2, a3, a5, v29, eq64(a4, splat64(v31 as u64)), a6);
			v35 = cne_r(v33, splat(4294967295u32 as u32));
			v36 = and_r(v19, v35);
			v37 = bsl_r(v36, v33, v15);
			v38 = orr_r(v18, v36);
			v39 = bic_r(v19, v38);
			v40 = any(&v39);
			if v40 {
				'b8: {
					v45 = i54e040c92e1025b9(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v39, a0, a5, 30u32);
					v47 = ceq_r(v45, splat(4294967295u32 as u32));
					v48 = bic_r(v39, v47);
					v49 = any(&v48);
					if v49 {
						v52 = ie0969a062a5032ee(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v48, a0, a1, a2, a3, v45, a6);
						v53 = bsl_r(v48, v52, splat(4294967295u32 as u32));
						v56 = v53;
						break 'b8;
					} else {
						v56 = splat(4294967295u32 as u32);
						break 'b8;
					}
				}
				v57 = bsl_r(v39, v56, v37);
				v43 = v57;
				break 'b5;
			} else {
				v43 = v37;
				break 'b5;
			}
		} else {
			v43 = v15;
			break 'b5;
		}
	}
	return v43;
}

/// `ic_data`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica69ee66a7f473ce(cx: Cx, k: R<1>, a0: u64) -> u64 {
	let mut v3: R<1>;
	let mut v8: i64;
	let mut v10: i32;
	v3 = k;
	v8 = (((48u32 & ((!7u32)))) as i64);
	v10 = (((a0.wrapping_add(48u64) as u64)) as *const i32).read_unaligned();
	return a0.wrapping_add(((((v8.wrapping_add((((v10 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
}

/// `k0_pass_keep_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica6fef7c41fc1efb(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
	let mut v16: R<1>;
	let mut v50: R<1>;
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
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v107: u64;
	let mut v112: u32;
	let mut v113: bool;
	let mut v127: R<1>;
	let mut v124: u32;
	let mut v125: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v131: u32;
	let mut v140: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v141: R<1>;
	let mut v153: u32;
	let mut v154: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: bool;
	let mut v218: R<1>;
	let mut v219: u32;
	let mut v220: R<1>;
	let mut v168: u64;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v173: bool;
	let mut v221: bool;
	let mut v177: R<1>;
	let mut v180: R<2>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v189: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: bool;
	let mut v228: R<1>;
	let mut v229: R<1>;
	let mut v230: bool;
	let mut v223: R<1>;
	let mut v202: R<1>;
	let mut v204: R<2>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v237: u32;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: R<1>;
	let mut v243: bool;
	let mut v224: R<1>;
	let mut v225: bool;
	let mut v247: u32;
	let mut v250: u64;
	let mut v252: u64;
	let mut v254: u64;
	let mut v256: u64;
	let mut v257: u32;
	let mut v262: u32;
	let mut v265: u32;
	let mut v268: R<1>;
	let mut v269: u32;
	let mut v270: u32;
	let mut v215: R<1>;
	let mut v271: bool;
	let mut v278: R<1>;
	let mut v279: R<1>;
	let mut v280: bool;
	let mut v273: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v293: R<1>;
	let mut v296: R<2>;
	let mut v299: R<1>;
	let mut v301: R<1>;
	let mut v304: R<1>;
	let mut v305: R<1>;
	let mut v306: R<1>;
	let mut v308: u32;
	let mut v310: u32;
	let mut v311: R<1>;
	let mut v312: bool;
	let mut v322: u32;
	let mut v315: u32;
	let mut v325: u32;
	let mut v326: R<1>;
	let mut v329: R<1>;
	let mut v335: u32;
	let mut v337: u32;
	let mut v339: u64;
	let mut v340: u32;
	let mut v349: u32;
	let mut v347: u32;
	let mut v351: R<1>;
	let mut v352: R<1>;
	let mut v355: u32;
	let mut v356: u64;
	let mut v357: u64;
	let mut v358: u64;
	let mut v360: u64;
	let mut v361: u32;
	let mut v362: u64;
	let mut v366: R<1>;
	let mut v367: R<1>;
	let mut v368: R<1>;
	let mut v370: u32;
	let mut v376: u32;
	let mut v383: R<1>;
	let mut v384: R<1>;
	let mut v385: bool;
	let mut v391: u64;
	let mut v393: u32;
	let mut v395: R<1>;
	let mut v396: u32;
	let mut v397: R<1>;
	let mut v398: R<1>;
	let mut v399: bool;
	let mut v403: R<1>;
	let mut v404: R<1>;
	let mut v405: bool;
	let mut v408: R<1>;
	let mut v409: R<1>;
	let mut v410: R<1>;
	let mut v411: R<1>;
	let mut v412: bool;
	let mut v418: R<1>;
	let mut v421: R<2>;
	let mut v424: R<1>;
	let mut v425: R<1>;
	let mut v426: R<1>;
	let mut v428: R<1>;
	let mut v431: R<1>;
	let mut v432: R<1>;
	let mut v435: R<1>;
	let mut v436: R<1>;
	let mut v437: R<1>;
	let mut v616: u64;
	let mut v617: u64;
	let mut v439: R<1>;
	let mut v440: R<2>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<1>;
	let mut v444: R<2>;
	let mut v446: R<2>;
	let mut v449: R<2>;
	let mut v450: R<2>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<2>;
	let mut v460: R<1>;
	let mut v462: R<1>;
	let mut v463: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v474: R<1>;
	let mut v475: R<1>;
	let mut v476: bool;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v481: bool;
	let mut v506: R<1>;
	let mut v507: R<1>;
	let mut v509: R<1>;
	let mut v510: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: R<1>;
	let mut v516: R<1>;
	let mut v520: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v527: R<1>;
	let mut v528: R<1>;
	let mut v545: R<1>;
	let mut v546: R<1>;
	let mut v484: u64;
	let mut v485: u64;
	let mut v486: u32;
	let mut v487: R<1>;
	let mut v495: u32;
	let mut v498: R<1>;
	let mut v499: bool;
	let mut v547: bool;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<2>;
	let mut v538: R<1>;
	let mut v540: R<1>;
	let mut v542: R<1>;
	let mut v543: bool;
	let mut v503: R<1>;
	let mut v561: R<1>;
	let mut v562: R<1>;
	let mut v563: bool;
	let mut v613: u32;
	let mut v568: R<2>;
	let mut v573: R<1>;
	let mut v574: bool;
	let mut v549: R<1>;
	let mut v550: R<1>;
	let mut v554: R<1>;
	let mut v558: bool;
	let mut v578: R<1>;
	let mut v581: u32;
	let mut v582: R<1>;
	let mut v583: u32;
	let mut v584: R<1>;
	let mut v586: R<2>;
	let mut v588: R<1>;
	let mut v589: R<1>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v601: u32;
	v16 = k;
	v50 = R([vdupq_n_u32(0); 1]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(8704);
	v76 = (cx.fp as u64).wrapping_add(14336);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(46592);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, a29);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, a5, a3, v81);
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
				v131 = (words1(bsl_r(v129, splat(0u32 as u32), splat(1u32 as u32)))[first(&v104) & 7] as u32);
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
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
			if ((v148 != 18446744073709551615u64)) {
				return ;
			} else {
				'b19: {
					v153 = (((v89.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v154 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v153);
					v156 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v157 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v16, v75, v156);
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
										v181 = lo::<1, 2>(v180);
										v182 = fla((cx.fp as u64).wrapping_add(30208), 16);
										zrob((cx.fp as u64).wrapping_add(30208), &v172, 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30208)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v185 = fla((cx.fp as u64).wrapping_add(30212), 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30212)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v187 = fla((cx.fp as u64).wrapping_add(30216), 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30216)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v189 = fla((cx.fp as u64).wrapping_add(30220), 16);
										{ let i = words1(iota(0)); stj_u32(v172, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(30220)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
										v191 = ib2f0b5195dce5d36(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v172, v154, v181, 0u32, v182);
										v193 = ceq_r(v191, splat(4294967295u32 as u32));
										v194 = and_r(v172, v193);
										v195 = bic_r(v172, v194);
										v196 = any(&v195);
										if v196 {
											{ let i = words1(v191); stj_u32(v195, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v202 = add_r(v191, splat(8u32 as u32));
											v204 = add64(splat64(v154 as u64), cat_w(v202, R([vdupq_n_u32(0); 1])));
											v205 = v154.wrapping_add(376u64);
											v206 = (((v205 as u64)) as *const u64).read_unaligned();
											{ let i = words1(v202); stj_u32(v195, splat(((v206 as u32)) as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											(((v205 as u64)) as *mut u64).write_unaligned((l64(cat_w(v191, R([vdupq_n_u32(0); 1])))[last(&v195)] as u64));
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
						v254 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(36352), ..cx }, v224, v250, ((v252 as u32)));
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
												v299 = i827790ebfec40e13(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v286, v154, (lo::<1, 2>(v296)));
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
										v308 = ibbeca374160d6f5f(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v279, bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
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
									v325 = i8735009c19aee29e(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v274, v154, v322);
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
									(((v117 as u64)) as *mut u32).write_unaligned((words1(v329)[last(&v274)] as u32));
									break 'b58;
								} else {
									break 'b58;
								}
							}
							'b61: {
								v335 = (((v117 as u64)) as *const u32).read_unaligned();
								v337 = i34998fc7a8e75290(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, v154, v322);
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
								v366 = id6a1981a3f0faec3(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, v100, 13u32, splat64(v360.wrapping_add(v362.wrapping_mul(((v265 as u64)))) as u64));
								v367 = v366;
								v368 = bic_r(v224, v367);
								v370 = i776cc07a2c411126(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v224, bsl_r(v368, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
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
											i2569a053c383b0e1(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v384, v154, v337, a30, a31);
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
															v424 = bsl_r(v411, (lo::<1, 2>(v421)), splat(0u32 as u32));
															v425 = i827790ebfec40e13(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v411, v154, v424);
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
														icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v404, v443, a30, a31, a27);
														v446 = fla((cx.fp as u64).wrapping_add(32768), 8);
														cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(32768), &v404, 8);
														cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(26880), &v404, 8);
														v449 = fla((cx.fp as u64).wrapping_add(27136), 8);
														v450 = fla((cx.fp as u64).wrapping_add(27392), 8);
														icb4824dbb1bfd719(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v404, v436, a30, a31, a27);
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
																		{ let i = words1(v487); stj_u32(v480, splat(v486 as u32), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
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
															{ let i = words1(v528); stj_u32(v411, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
															(v545, v546) = (v411, splat(0u32 as u32));
															'l95: loop {
																'b105: {
																	v547 = any(&v545);
																	if v547 {
																		v561 = clt_r(v546, splat(4u32 as u32));
																		v562 = and_r(v545, v561);
																		v563 = any(&v562);
																		if v563 {
																			v568 = add64(add64(splat64(v154 as u64), cat_w(v525, R([vdupq_n_u32(0); 1]))), splat64(8u64 as u64));
																			sta_u16(add64(v568, cat_w(mul_r(splat(2u32 as u32), v546), R([vdupq_n_u32(0); 1]))), v562, splat(0u16 as u32));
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
																	{ let i = words1(v550); stj_u32(v549, splat(9u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v554 = add_r(v525, splat(28u32 as u32));
																	{ let i = words1(v554); stj_u32(v549, splat(0u32 as u32), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	v558 = any(&v549);
																	if v558 {
																		v581 = 0u32;
																		'l110: loop {
																			v582 = add_r(v525, splat(32u32 as u32));
																			v583 = 4u32.wrapping_mul(v581);
																			v584 = add_r(v582, splat(v583 as u32));
																			v586 = add64(splat64(v154 as u64), cat_w(v584, R([vdupq_n_u32(0); 1])));
																			v588 = i11369e09ba5622f4(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v549, v146, v257, v262, add_r(v527, v436), v581);
																			v589 = i11369e09ba5622f4(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v549, v146, v257, v262, v527, v581);
																			{ let i = words1(v584); stj_u32(v549, sub_r(v588, v589), |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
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
																{ let i = words1(v525); stj_u32(v549, v437, |j| ((0u64.wrapping_add((v154 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																v596 = and_r(v549, v441);
																v597 = any(&v596);
																if v597 {
																	i23093c26a52ea121(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v596, v154, v525);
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

/// `k0_doc`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica865924c0c8c43b(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v21: u64;
	let mut v23: u64;
	let mut v29: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v43: u64;
	let mut v49: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v70: R<2>;
	let mut v72: R<2>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(17920), ..cx }, v1, a0, ((v55 as u32)));
	v58 = fla((cx.fp as u64).wrapping_add(19712), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v23.wrapping_add(((v29 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19712)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v62 = fla((cx.fp as u64).wrapping_add(19720), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v37.wrapping_add(((v43 as u64))) as u64), |j| (((cx.fp as u64).wrapping_add(19720)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v66 = fla((cx.fp as u64).wrapping_add(19728), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(v57 as u64), |j| (((cx.fp as u64).wrapping_add(19728)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v68 = fla((cx.fp as u64).wrapping_add(19736), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(a2 as u64), |j| (((cx.fp as u64).wrapping_add(19736)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v70 = fla((cx.fp as u64).wrapping_add(19744), 176);
	{ let i = words1(iota(0)); stj_u64(v1, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(19744)).wrapping_add(i[j] as u64 * 176)) as *mut u8); }
	v72 = ld_u64(((cx.fp as u64).wrapping_add(19720)) as *const u8, iota(0), 176);
	id8e2404e305d18e2(Cx { fp: cx.fp.wrapping_add(31232), ..cx }, v1, v72, splat64(v49 as u64), add64(v58, splat64(40u64 as u64)));
	v75 = fla((cx.fp as u64).wrapping_add(25600), 176);
	cpyb((cx.fp as u64).wrapping_add(25600), (cx.fp as u64).wrapping_add(19712), &v1, 176);
	v77 = fla((cx.fp as u64).wrapping_add(6400), 176);
	cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(25600), &v1, 176);
	v79 = fla((cx.fp as u64).wrapping_add(12288), 176);
	cpyb((cx.fp as u64).wrapping_add(12288), (cx.fp as u64).wrapping_add(6400), &v1, 176);
	return ;
}

/// `refs_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ica93a1f87769de8e(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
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
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v62: R<1>;
	let mut v63: R<1>;
	let mut v64: bool;
	let mut v76: u32;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v89: u32;
	let mut v90: bool;
	let mut v100: u32;
	let mut v101: bool;
	let mut v104: R<1>;
	let mut v115: R<1>;
	let mut v111: u32;
	let mut v113: R<1>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v107: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v134: u32;
	let mut v136: u32;
	let mut v139: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v46 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v46 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	core::ptr::copy((v44 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v50 = cne_r(a27, splat(0u32 as u32));
	v51 = and_r(v6, v50);
	v52 = bic_r(v6, v51);
	v53 = any(&v52);
	if v53 {
		'b7: {
			if ((v40 == 0u32)) {
				v58 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v52, 176);
				v60 = i56f75e17f462e4e4(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v58);
				v62 = ne64(v60, splat64(0u64 as u64));
				v63 = and_r(v52, v62);
				v64 = any(&v63);
				if v64 {
					sta_u32(add64(v60, splat64(0u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(4u64 as u64)), v63, splat(0u32 as u32));
					sta_u32(add64(v60, splat64(8u64 as u64)), v63, splat(0u32 as u32));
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
					v76 = 0u32;
					'l13: loop {
						'b18: {
							v82 = ((v76.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v83 = a4.wrapping_add(v82);
							v84 = a5.wrapping_add(v82);
							v89 = (((v83.wrapping_add((((32u32.wrapping_add(v40) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v90 = (v89 != 0u32);
							if v90 {
								'b19: {
									v100 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v101 = (v100 != 0u32);
									if v101 {
										v115 = splat(if v101 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v111 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v113 = bsl_r(v52, splat(if ((v111 != 0u32)) { u32::MAX } else { 0 }), splat(if v101 { u32::MAX } else { 0 }));
										v115 = v113;
										break 'b19;
									}
								}
								v117 = bsl_r(v52, ceq_r(v115, R([vdupq_n_u32(0); 1])), splat(if v90 { u32::MAX } else { 0 }));
								v104 = v117;
								break 'b18;
							} else {
								v104 = splat(if v90 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v105 = v104;
							v106 = and_r(v52, v105);
							v107 = any(&v106);
							if v107 {
								v122 = v83.wrapping_add((((160u32.wrapping_add(v40) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v52, v105);
							if v107 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v106, 176);
								v134 = 1u32;
								break 'b25;
							} else {
								v134 = v39;
								break 'b25;
							}
						}
						v136 = (words1(bsl_r(v128, splat(0u32 as u32), splat(v134 as u32)))[first(&v52) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v83, a3, v136);
						if v53 {
							v139 = v76.wrapping_add(1u32);
							if v53 {
								if ((v139 < v42)) {
									v76 = v139;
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn icac94383bb7dc26f(cx: Cx) {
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
	i91e6123d27ad9322(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

