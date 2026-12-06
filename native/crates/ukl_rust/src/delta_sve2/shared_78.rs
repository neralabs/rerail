//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `rg_read`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifd1e8762b373e6ab(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: u64, a4: u64) -> R<2> {
	let mut v3: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v80: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v153: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v165: R<2>;
	let mut v169: R<2>;
	'b3: {
		v3 = k;
		v24 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v3);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = lda_u32_o(add64(a0, cat_w(a2, R([vdupq_n_u32(0); 2]))), v27);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v40 = lda_u32_o(add64(a0, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
			v41 = and_r(v40, splat(255u32 as u32));
			v42 = cge_r(v41, splat(2u32 as u32));
			v46 = bsl_r(v34, ceq_r(and_r(v42, cle_r(v41, splat(5u32 as u32))), R([vdupq_n_u32(0); 2])), v32);
			v49 = v46;
			break 'b3;
		} else {
			v49 = v32;
			break 'b3;
		}
	}
	'b8: {
		v50 = v49;
		v51 = and_r(v3, v50);
		v52 = bic_r(v3, v51);
		v53 = any(&v52);
		if v53 {
			v55 = add_r(a2, splat(32u32 as u32));
			v56 = add_r(v55, splat(16u32 as u32));
			v59 = lda_u32_o(add64(a0, cat_w(v55, R([vdupq_n_u32(0); 2]))), v52);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v66 = lda_u32_o(add64(a0, cat_w(add_r(v55, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v62);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = lda_u32_o(add64(a0, cat_w(v56, R([vdupq_n_u32(0); 2]))), v52);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v80 = lda_u32_o(add64(a0, cat_w(add_r(v56, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
			v86 = ceq_r(v70, and_r(and_r(v74, ceq_r(and_r(v80, splat(255u32 as u32)), v24)), splat(1)));
			v87 = and_r(v52, v86);
			v88 = orr_r(v51, v87);
			v89 = bic_r(v52, v88);
			v90 = any(&v89);
			if v90 {
				v95 = v69;
				v96 = bic_r(v89, v95);
				v97 = bsl_r(v96, v56, v55);
				v98 = bsl_r(v96, v55, v56);
				v101 = lda_u32_o(add64(a0, cat_w(v98, R([vdupq_n_u32(0); 2]))), v89);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v113 = lda_u32_o(add64(a0, cat_w(add_r(v98, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v109);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v121 = lda_u32_o(add64(a0, cat_w(add_r(v97, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v89);
				v123 = and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v130 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v126);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v146 = lda_u32_o(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123)))), R([vdupq_n_u32(0); 2]))), v136);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v153 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(28u32 as u32)), R([vdupq_n_u32(0); 2]))), v149);
					v158 = orr_r(v147, cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v153.0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(v123.0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32)));
					v159 = and_r(v136, v158);
					v160 = orr_r(v135, v159);
					v161 = bic_r(v136, v160);
					v162 = any(&v161);
					if v162 {
						v165 = bic_r(v161, v95);
						(((a3 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v165, splat(1u32 as u32), splat(0u32 as u32)))[last(&v161)] as u32));
						(((a4 as u64)) as *mut u32).write_unaligned((words2(v123)[last(&v161)] as u32));
						v169 = bsl_r(v161, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
						v93 = v169;
						break 'b8;
					} else {
						v93 = splat(if false { u32::MAX } else { 0 });
						break 'b8;
					}
				} else {
					v93 = splat(if false { u32::MAX } else { 0 });
					break 'b8;
				}
			} else {
				v93 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v93 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v93;
}

/// `consolidate_ranks_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifd6a15448121a4a8(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i29fb53419478b4f0(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_of_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifd9aaf57df686708(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>) {
	let mut v1: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v13: R<4>;
	let mut v14: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v16: R<4>;
	let mut v46: u64;
	let mut v51: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v54: u32;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v41 = clt_r(splat(v12 as u32), a4);
				v42 = and_r(v11, v41);
				v43 = any(&v42);
				if v43 {
					v46 = (v12 as u64);
					v51 = bsl_w(v42, orr_r(v13, splat64(v46.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v43 {
						v54 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v42, v54, v51);
						continue 'l1;
					} else {
						v16 = v51;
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
		v17 = fla((fp as u64).wrapping_add(38144), 376);
		v18 = fla((fp as u64).wrapping_add(50176), 376);
		i7888dccf5d0f6cd9(cx, fp.wrapping_add(74752), v1, a0, a1);
		v20 = fla((fp as u64).wrapping_add(92672), 376);
		cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
		cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v1, 376);
		v23 = fla((fp as u64).wrapping_add(38448), 376);
		stj_u32(v1, a4, |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
		v25 = fla((fp as u64).wrapping_add(38320), 376);
		stj_u64(v1, splat64(a2 as u64), |j| (((fp as u64).wrapping_add(38320)).wrapping_add(j as u64 * 376)) as *mut u8);
		v27 = fla((fp as u64).wrapping_add(38440), 376);
		stj_u32(v1, a3, |j| (((fp as u64).wrapping_add(38440)).wrapping_add(j as u64 * 376)) as *mut u8);
		v29 = fla((fp as u64).wrapping_add(38424), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
		v31 = fla((fp as u64).wrapping_add(38432), 376);
		stj_u64(v1, v16, |j| (((fp as u64).wrapping_add(38432)).wrapping_add(j as u64 * 376)) as *mut u8);
		v33 = fla((fp as u64).wrapping_add(62464), 376);
		cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v1, 376);
		v35 = fla((fp as u64).wrapping_add(6912), 376);
		cpyb((fp as u64).wrapping_add(6912), (fp as u64).wrapping_add(62464), &v1, 376);
		v37 = fla((fp as u64).wrapping_add(18944), 376);
		cpyb((fp as u64).wrapping_add(18944), (fp as u64).wrapping_add(6912), &v1, 376);
		return ;
	}
}

/// `delta_instance`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifdfb7ef6cf0b2619(cx: &Cx, fp: *mut u8, k: R<2>, a1: R<4>, a2: u32) -> R<2> {
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	let mut v48: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v58: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v56: R<2>;
	'b5: {
		v4 = k;
		v14 = (l64(a1)[first(&v4) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v4, v16);
		v18 = any(&v17);
		if v18 {
			v20 = add64(a1, splat64(8u64 as u64));
			v21 = lda_u32(v20, v4);
			v28 = add64(splat64(a0 as u64), mul64(cat_w(mul_r(v21, splat((((137u32 & ((!15u32)))).wrapping_add(192u32)) as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
			v29 = lda_u32(a1, v4);
			v34 = add64(add64(v28, mul64(cat_w(mul_r(v29, splat(36u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), splat64(12u64 as u64));
			v35 = lda_u32(v20, v4);
			v39 = lda_u32_o(add64(v34, mul64(cat_w(v35, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v4);
			v41 = cge_r(splat(a2 as u32), v39);
			v42 = and_r(v4, v41);
			v43 = bic_r(v4, v42);
			v44 = any(&v43);
			if v44 {
				(v52, v53) = (v43, splat(0u32 as u32));
				'l6: loop {
					'b11: {
						v54 = any(&v52);
						if v54 {
							v58 = add_r(v53, splat(1u32 as u32));
							v62 = lda_u32(add64(v34, mul64(cat_w(v58, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v52);
							v64 = cle_r(v62, splat(a2 as u32));
							v65 = and_r(v52, v64);
							v66 = any(&v65);
							if v66 {
								v69 = bsl_r(v65, v58, v53);
								v70 = bic_r(v65, v42);
								(v52, v53) = (v70, v69);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v56 = bsl_r(v43, v53, splat(4294967295u32 as u32));
					v48 = v56;
					break 'b5;
				}
			} else {
				v48 = splat(4294967295u32 as u32);
				break 'b5;
			}
		} else {
			v46 = i04dc3976ac7fd46e(cx, fp.wrapping_add(0), v4, v14, a2);
			v48 = splat(v46 as u32);
			break 'b5;
		}
	}
	return v48;
}

/// `wv_head_col`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife550075d34e1002(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u32, a8: u32, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v25: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v58: R<4>;
	let mut v88: R<4>;
	let mut v60: u32;
	let mut v67: u32;
	let mut v68: u64;
	let mut v69: u64;
	let mut v71: u64;
	let mut v80: u64;
	let mut v81: i64;
	let mut v86: i64;
	'b3: {
		v2 = k;
		v23 = (((a5.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v24 = a6.wrapping_add(324u64);
		v25 = (((v24 as u64)) as *const u32).read_unaligned();
		v32 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v25.wrapping_mul(a7).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v34 = (((a1.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		v39 = (((a1.wrapping_add(((v34.wrapping_add(4u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		v43 = (((a1.wrapping_add(((v39.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v43 != 0u32)) {
			v46 = (fp as u64).wrapping_add(39168);
			i9ac0e1c567772411(cx, fp.wrapping_add(57856), v2, a0, a1, a4, a6, a7, a5, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
			v48 = (fp as u64).wrapping_add(77312);
			core::ptr::copy((v48 as u64) as *const u8, (v46 as u64) as *mut u8, 288);
			v50 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v46 as u64) as *const u8, (v50 as u64) as *mut u8, 288);
			v52 = (fp as u64).wrapping_add(9472);
			core::ptr::copy((v50 as u64) as *const u8, (v52 as u64) as *mut u8, 288);
			v58 = i1139bff79d110e8d(cx, fp.wrapping_add(30720), v2, v52, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = v58;
			break 'b3;
		} else {
			v60 = (((v24 as u64)) as *const u32).read_unaligned();
			v67 = (((a6.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v60.wrapping_mul(a7).wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v68 = (fp as u64).wrapping_add(18944);
			v69 = (fp as u64).wrapping_add(24576);
			i6c1a22091d719e55(cx, fp.wrapping_add(30720), v2, a0, a2, v67, a3, v23);
			v71 = (fp as u64).wrapping_add(48640);
			core::ptr::copy((v71 as u64) as *const u8, (v69 as u64) as *mut u8, 176);
			core::ptr::copy((v69 as u64) as *const u8, (v68 as u64) as *mut u8, 176);
			v80 = (((a2.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v67).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
			v81 = (v80 as i64);
			v86 = i801f98c2c84e6e02(cx, fp.wrapping_add(30720), v2, a1, v68, v81, a6, a7, a8.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9)))));
			v88 = splat64(v86 as u64);
			break 'b3;
		}
	}
	return v88;
}

/// `ch_ctx_var`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife5bc35905c883b8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v20: R<2>;
	let mut v26: R<2>;
	let mut v27: u32;
	let mut v28: R<2>;
	let mut v22: R<4>;
	let mut v24: R<4>;
	let mut v29: bool;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v31: R<2>;
	let mut v55: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v45: R<4>;
	let mut v58: u32;
	'b4: {
		v0 = k;
		v11 = (l64(a0)[first(&v0) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = any(&v14);
		if v15 {
			v20 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
			(v26, v27, v28) = (v0, 0u32, v20);
			'l3: loop {
				'b9: {
					v29 = any(&v26);
					if v29 {
						v48 = clt_r(splat(v27 as u32), a2);
						v49 = and_r(v26, v48);
						v50 = any(&v49);
						if v50 {
							v55 = bsl_r(v49, and_r(v28, sub_r(v28, splat(1u32 as u32))), v28);
							if v50 {
								v58 = v27.wrapping_add(1u32);
								(v26, v27, v28) = (v49, v58, v55);
								continue 'l3;
							} else {
								v31 = v55;
								break 'b9;
							}
						} else {
							v31 = v28;
							break 'b9;
						}
					} else {
						v31 = v28;
						break 'b9;
					}
				}
				v33 = ceq_r(v31, splat(0u32 as u32));
				v34 = bic_r(v0, v33);
				v37 = R(core::array::from_fn(|r| vclzq_u32(and_r(v31, sub_r(splat(0u32 as u32), v31)).0[r])));
				v39 = bsl_r(v34, sub_r(splat(31u32 as u32), v37), splat(32u32 as u32));
				v40 = add_r(a1, splat(40u32 as u32));
				v45 = lda_u64_o(add64(a0, cat_w(add_r(v40, mul_r(splat(8u32 as u32), v39)), R([vdupq_n_u32(0); 2]))), v0);
				v24 = v45;
				break 'b4;
			}
		} else {
			v22 = i7733e2da993d6443(cx, fp.wrapping_add(0), v0, v11, a1, a2);
			v24 = v22;
			break 'b4;
		}
	}
	return v24;
}

/// `cache_is_key`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife86d45e0a0732ad(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: u32, a4: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v33: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v39: R<4>;
	let mut v41: u64;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v67: u32;
	'b5: {
		v3 = k;
		v15 = add64(splat64(a0 as u64), cat_w(a1, R([vdupq_n_u32(0); 2])));
		v16 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, a1), 1);
		v17 = cne_r(v16, a2);
		v18 = v17;
		v19 = bic_r(v3, v18);
		v20 = add_r(a1, splat(4u32 as u32));
		v23 = ldg_u32_o(base_on(&v19, 0u64.wrapping_add((a0 as u64))), ix_on(v19, v20), 1);
		v26 = orr_r(v17, cne_r(v23, splat(a3 as u32)));
		v27 = and_r(v3, v26);
		v28 = bic_r(v3, v27);
		v29 = any(&v28);
		if v29 {
			'b8: {
				if v29 {
					if ((0u32 < a3)) {
						(v35, v36, v37, v38) = (v28, 0u32, splat(if false { u32::MAX } else { 0 }), v27);
						'l9: loop {
							v39 = add64(v15, splat64(8u64 as u64));
							v41 = (2u32.wrapping_mul(v36) as u64);
							v43 = ld_u16(base_on(&v35, 0u64.wrapping_add((a0 as u64)).wrapping_add(8u64).wrapping_add((v41 as u64))), ix_on(v35, a1), 1);
							v44 = v43;
							v48 = lda_u32(add64(a4, splat64((((v36 as u64)).wrapping_mul(4u64)) as u64)), v35);
							v50 = cne_r(v44, v48);
							v51 = and_r(v35, v50);
							v52 = bsl_r(v51, splat(if false { u32::MAX } else { 0 }), v37);
							v53 = orr_r(v38, v51);
							v54 = bic_r(v35, v53);
							v55 = any(&v54);
							if v55 {
								v67 = v36.wrapping_add(1u32);
								if v55 {
									if ((v67 < a3)) {
										(v35, v36, v37, v38) = (v54, v67, v52, v53);
										continue 'l9;
									} else {
										(v57, v58) = (v53, v52);
										break 'b8;
									}
								} else {
									(v57, v58) = (v53, v52);
									break 'b8;
								}
							} else {
								(v57, v58) = (v53, v52);
								break 'b8;
							}
						}
					} else {
						(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v57, v58) = (v27, splat(if false { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v59 = bic_r(v28, v57);
			v60 = bsl_r(v59, splat(if true { u32::MAX } else { 0 }), v58);
			v33 = v60;
			break 'b5;
		} else {
			v33 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v33;
}

/// `enc_word`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ife8a0441203beda0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: u64, a4: R<2>, a5: R<2>, a6: R<2>) -> R<4> {
	let mut v7: R<2>;
	let mut v885: R<4>;
	let mut v886: u64;
	let mut v887: u64;
	let mut v888: R<4>;
	let mut v24: R<2>;
	let mut v26: u64;
	let mut v28: u32;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v53: R<2>;
	let mut v57: R<2>;
	let mut v61: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v91: R<4>;
	let mut v92: R<4>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v97: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v109: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v189: R<4>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: bool;
	let mut v111: R<4>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v196: R<4>;
	let mut v197: R<4>;
	let mut v199: R<2>;
	let mut v200: R<4>;
	let mut v202: R<4>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v208: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<4>;
	let mut v211: R<2>;
	let mut v212: R<4>;
	let mut v213: R<4>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v220: bool;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v130: R<4>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v140: R<4>;
	let mut v145: R<4>;
	let mut v148: R<4>;
	let mut v151: R<4>;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v222: R<4>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v168: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: bool;
	let mut v223: R<2>;
	let mut v224: R<4>;
	let mut v225: R<2>;
	let mut v286: R<4>;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v293: R<2>;
	let mut v294: R<4>;
	let mut v295: R<4>;
	let mut v180: R<2>;
	let mut v239: R<4>;
	let mut v240: R<4>;
	let mut v242: R<4>;
	let mut v245: R<4>;
	let mut v300: R<4>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<4>;
	let mut v296: R<2>;
	let mut v297: bool;
	let mut v247: R<4>;
	let mut v249: R<4>;
	let mut v251: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v264: R<4>;
	let mut v272: R<4>;
	let mut v273: R<2>;
	let mut v274: bool;
	let mut v312: bool;
	let mut v306: R<2>;
	let mut v307: bool;
	let mut v685: R<2>;
	let mut v686: R<2>;
	let mut v687: bool;
	let mut v276: R<2>;
	let mut v318: R<2>;
	let mut v319: R<2>;
	let mut v320: bool;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v691: R<4>;
	let mut v693: R<2>;
	let mut v695: R<4>;
	let mut v696: R<2>;
	let mut v698: R<2>;
	let mut v701: R<4>;
	let mut v703: R<2>;
	let mut v704: R<2>;
	let mut v705: bool;
	let mut v708: R<2>;
	let mut v709: R<4>;
	let mut v324: R<2>;
	let mut v326: R<2>;
	let mut v328: R<2>;
	let mut v334: R<4>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v314: R<2>;
	let mut v344: R<2>;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<4>;
	let mut v496: R<4>;
	let mut v497: R<4>;
	let mut v499: R<2>;
	let mut v500: R<4>;
	let mut v502: R<4>;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v508: R<2>;
	let mut v530: R<2>;
	let mut v531: R<2>;
	let mut v532: R<4>;
	let mut v511: R<4>;
	let mut v714: R<4>;
	let mut v715: R<4>;
	let mut v717: R<2>;
	let mut v718: R<4>;
	let mut v720: R<4>;
	let mut v723: R<2>;
	let mut v724: R<2>;
	let mut v726: R<2>;
	let mut v735: R<2>;
	let mut v736: R<2>;
	let mut v737: R<4>;
	let mut v729: R<2>;
	let mut v730: R<4>;
	let mut v731: R<4>;
	let mut v710: R<2>;
	let mut v711: R<4>;
	let mut v348: bool;
	let mut v533: bool;
	let mut v512: R<4>;
	let mut v518: R<4>;
	let mut v520: R<4>;
	let mut v521: R<4>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<4>;
	let mut v526: R<2>;
	let mut v527: R<2>;
	let mut v528: bool;
	let mut v738: bool;
	let mut v732: R<2>;
	let mut v733: bool;
	let mut v355: R<2>;
	let mut v356: R<2>;
	let mut v357: bool;
	let mut v350: R<4>;
	let mut v536: R<2>;
	let mut v537: R<2>;
	let mut v538: bool;
	let mut v586: R<2>;
	let mut v587: R<2>;
	let mut v588: R<2>;
	let mut v589: bool;
	let mut v746: R<2>;
	let mut v747: R<2>;
	let mut v748: bool;
	let mut v740: R<4>;
	let mut v791: R<4>;
	let mut v792: R<4>;
	let mut v794: R<2>;
	let mut v795: R<4>;
	let mut v797: R<4>;
	let mut v800: R<2>;
	let mut v801: R<2>;
	let mut v803: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v808: R<4>;
	let mut v361: R<2>;
	let mut v363: R<2>;
	let mut v365: R<2>;
	let mut v369: R<4>;
	let mut v370: R<4>;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v375: R<2>;
	let mut v376: R<2>;
	let mut v377: bool;
	let mut v351: R<4>;
	let mut v352: R<2>;
	let mut v542: R<4>;
	let mut v544: R<2>;
	let mut v546: R<2>;
	let mut v551: R<4>;
	let mut v552: R<4>;
	let mut v554: R<4>;
	let mut v556: R<2>;
	let mut v560: R<2>;
	let mut v561: R<2>;
	let mut v562: R<2>;
	let mut v564: R<2>;
	let mut v565: R<2>;
	let mut v569: R<4>;
	let mut v577: R<4>;
	let mut v578: R<2>;
	let mut v579: bool;
	let mut v592: R<4>;
	let mut v593: R<4>;
	let mut v595: R<2>;
	let mut v598: R<2>;
	let mut v752: R<4>;
	let mut v756: R<4>;
	let mut v757: R<4>;
	let mut v759: R<4>;
	let mut v761: R<2>;
	let mut v765: R<2>;
	let mut v766: R<2>;
	let mut v767: R<2>;
	let mut v769: R<2>;
	let mut v770: R<2>;
	let mut v774: R<4>;
	let mut v782: R<4>;
	let mut v783: R<2>;
	let mut v784: bool;
	let mut v741: R<2>;
	let mut v742: R<4>;
	let mut v743: R<2>;
	let mut v809: bool;
	let mut v382: R<4>;
	let mut v386: R<4>;
	let mut v387: R<4>;
	let mut v388: R<4>;
	let mut v389: R<4>;
	let mut v390: R<4>;
	let mut v392: R<2>;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v396: R<2>;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: R<2>;
	let mut v401: R<2>;
	let mut v402: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v405: bool;
	let mut v408: R<4>;
	let mut v582: R<2>;
	let mut v599: R<2>;
	let mut v601: R<4>;
	let mut v602: R<4>;
	let mut v605: R<2>;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: R<2>;
	let mut v611: R<2>;
	let mut v612: R<2>;
	let mut v613: R<4>;
	let mut v787: R<2>;
	let mut v816: R<2>;
	let mut v817: R<2>;
	let mut v818: bool;
	let mut v811: R<4>;
	let mut v411: R<2>;
	let mut v412: R<2>;
	let mut v413: bool;
	let mut v614: bool;
	let mut v821: R<4>;
	let mut v822: R<4>;
	let mut v825: R<2>;
	let mut v826: R<2>;
	let mut v827: R<2>;
	let mut v812: R<4>;
	let mut v813: R<2>;
	let mut v416: R<4>;
	let mut v417: R<4>;
	let mut v420: R<2>;
	let mut v423: R<2>;
	let mut v486: R<2>;
	let mut v621: R<2>;
	let mut v622: R<2>;
	let mut v623: bool;
	let mut v616: R<4>;
	let mut v828: bool;
	let mut v424: R<4>;
	let mut v425: R<4>;
	let mut v426: R<4>;
	let mut v429: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v435: R<2>;
	let mut v436: R<2>;
	let mut v437: R<2>;
	let mut v439: R<2>;
	let mut v440: R<2>;
	let mut v441: R<4>;
	let mut v627: R<2>;
	let mut v629: R<2>;
	let mut v631: R<2>;
	let mut v635: R<4>;
	let mut v636: R<4>;
	let mut v639: R<4>;
	let mut v641: R<4>;
	let mut v642: R<4>;
	let mut v644: R<2>;
	let mut v648: R<4>;
	let mut v649: R<4>;
	let mut v651: R<4>;
	let mut v654: R<4>;
	let mut v655: R<2>;
	let mut v659: R<2>;
	let mut v660: R<2>;
	let mut v661: R<2>;
	let mut v663: R<2>;
	let mut v664: R<2>;
	let mut v668: R<4>;
	let mut v676: R<4>;
	let mut v677: R<2>;
	let mut v678: bool;
	let mut v617: R<4>;
	let mut v618: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: bool;
	let mut v442: bool;
	let mut v681: R<2>;
	let mut v866: R<2>;
	let mut v870: R<4>;
	let mut v873: R<2>;
	let mut v874: R<2>;
	let mut v875: R<2>;
	let mut v877: R<2>;
	let mut v878: R<2>;
	let mut v879: R<2>;
	let mut v830: R<2>;
	let mut v832: R<4>;
	let mut v833: R<4>;
	let mut v835: R<2>;
	let mut v839: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v843: R<2>;
	let mut v844: R<2>;
	let mut v848: R<4>;
	let mut v856: R<4>;
	let mut v857: bool;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: bool;
	let mut v882: R<2>;
	let mut v451: R<4>;
	let mut v453: R<4>;
	let mut v456: R<4>;
	let mut v457: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v465: R<2>;
	let mut v466: R<2>;
	let mut v470: R<4>;
	let mut v478: R<4>;
	let mut v479: R<2>;
	let mut v480: bool;
	let mut v483: R<2>;
	'b5: {
		v7 = k;
		v885 = fla((fp as u64).wrapping_add(0), 4);
		v886 = (fp as u64).wrapping_add(0);
		v887 = a3.wrapping_sub(v886);
		v888 = add64(v885, splat64(v887 as u64));
		v24 = R([vdupq_n_u32(0); 2]);
		v26 = 0u64;
		v28 = 0u32;
		v41 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v45 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v49 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v53 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v57 = lda_u32_o(add64(a1, cat_w(add_r(a2, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v61 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v65 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(32u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v69 = lda_u64_o(add64(a1, cat_w(add_r(a2, splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v7);
		v70 = ceq_r(v41, splat(1u32 as u32));
		v71 = ceq_r(v41, splat(3u32 as u32));
		v73 = orr_r(v70, v71);
		v74 = and_r(v7, v73);
		v75 = any(&v74);
		if v75 {
			v78 = ceq_r(v45, splat(0u32 as u32));
			v79 = and_r(v74, v78);
			v80 = bic_r(v74, v79);
			v81 = any(&v80);
			if v81 {
				v91 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
				v92 = cat_w(v45, R([vdupq_n_u32(0); 2]));
				v94 = lo::<2, 4>(bsl_w(v80, { let w0 = l64(v91); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
				v95 = add64(v91, splat64(63u64 as u64));
				v97 = add64(bsl_w(v80, { let w0 = l64(v95); let w1 = l64(v92); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
				v100 = lt64(v97, cat_w(v49, R([vdupq_n_u32(0); 2])));
				v101 = bic_r(v80, v100);
				v103 = bsl_r(v101, v49, (lo::<2, 4>(v97)));
				(v106, v107, v108) = (v80, v94, splat64(0u64 as u64));
				'l6: loop {
					'b16: {
						v109 = any(&v106);
						if v109 {
							v116 = clt_r(v107, v103);
							v117 = and_r(v106, v116);
							v118 = any(&v117);
							if v118 {
								'b25: {
									v121 = i93c1c35ce64ac333(cx, fp.wrapping_add(20480), v117, a0, a3, v107);
									v122 = v121;
									v124 = sub64(v122, v61);
									v125 = v71;
									v126 = and_r(v117, v125);
									v127 = any(&v126);
									if v127 {
										v130 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v133 = mul64(v130, cat_w((lo::<2, 4>(v65)), R([vdupq_n_u32(0); 2])));
										v134 = cat_w(v107, R([vdupq_n_u32(0); 2]));
										v140 = shl64(mul64(v134, sar64(v65, ((32i64 as i64) as u32) % 64)), (16u64 as u32) % 64);
										v145 = sub64(v124, add64(v140, shr64(v133, (16u64 as u32) % 64)));
										v148 = bsl_w(v126, sub64(v145, v69), v124);
										v151 = v148;
										break 'b25;
									} else {
										v151 = v124;
										break 'b25;
									}
								}
								v153 = mul64(cat_w(v107, R([vdupq_n_u32(0); 2])), v92);
								v155 = ge64(v153, add64(v91, splat64(64u64 as u64)));
								v159 = orr_r(v155, ge64(v91, add64(v153, v92)));
								v160 = and_r(v117, v159);
								v161 = bic_r(v117, v160);
								v163 = ge64(v153, v91);
								v164 = bic_r(v161, v163);
								v168 = shlv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v153, v91))), R([vdupq_n_u32(0); 2]))), splat(63)));
								v176 = bsl_w(v117, orr_r(v108, bsl_w(v161, bsl_w(v164, shrv64(v151, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v91, v153))), R([vdupq_n_u32(0); 2]))), splat(63))), v168), splat64(0u64 as u64))), v108);
								v177 = bic_r(v117, v79);
								v178 = any(&v177);
								if v178 {
									v180 = add_r(v107, splat(1u32 as u32));
									(v106, v107, v108) = (v177, v180, v176);
									continue 'l6;
								} else {
									v111 = v176;
									break 'b16;
								}
							} else {
								v111 = v108;
								break 'b16;
							}
						} else {
							v111 = v108;
							break 'b16;
						}
					}
					v112 = bsl_w(v80, v111, splat64(0u64 as u64));
					v113 = orr_r(v79, v80);
					(v84, v85, v86) = (v113, v111, v112);
					break 'b5;
				}
			} else {
				(v84, v85, v86) = (v79, splat64(0u64 as u64), splat64(0u64 as u64));
				break 'b5;
			}
		} else {
			(v84, v85, v86) = (v24, splat64(0u64 as u64), splat64(v26 as u64));
			break 'b5;
		}
	}
	'b13: {
		v87 = bic_r(v7, v84);
		v88 = any(&v87);
		if v88 {
			'b18: {
				v184 = ceq_r(v41, splat(2u32 as u32));
				v185 = and_r(v87, v184);
				v186 = any(&v185);
				if v186 {
					v192 = ceq_r(a4, splat(0u32 as u32));
					v193 = bic_r(v185, v192);
					v194 = bsl_r(v193, v53, v45);
					v196 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
					v197 = cat_w(v194, R([vdupq_n_u32(0); 2]));
					v199 = lo::<2, 4>(bsl_w(v185, { let w0 = l64(v196); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
					v200 = add64(v196, splat64(63u64 as u64));
					v202 = add64(bsl_w(v185, { let w0 = l64(v200); let w1 = l64(v197); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
					v205 = lt64(v202, cat_w(v57, R([vdupq_n_u32(0); 2])));
					v206 = bic_r(v185, v205);
					v208 = bsl_r(v206, v57, (lo::<2, 4>(v202)));
					(v217, v218, v219) = (v185, v199, v85);
					'l17: loop {
						'b28: {
							v220 = any(&v217);
							if v220 {
								v228 = clt_r(v218, v208);
								v229 = and_r(v217, v228);
								v230 = any(&v229);
								if v230 {
									'b38: {
										v233 = ie75b0285747d9c5e(cx, fp.wrapping_add(20480), v229, a0, a3, v218);
										v234 = and_r(v229, v192);
										v235 = bic_r(v229, v192);
										v236 = any(&v234);
										if v236 {
											v239 = i93c1c35ce64ac333(cx, fp.wrapping_add(20480), v234, a0, a3, v233);
											v240 = v239;
											v242 = sub64(v240, v61);
											v245 = v242;
											break 'b38;
										} else {
											v245 = splat64(v26 as u64);
											break 'b38;
										}
									}
									v247 = bsl_w(v235, cat_w(v233, R([vdupq_n_u32(0); 2])), v245);
									v249 = mul64(cat_w(v218, R([vdupq_n_u32(0); 2])), v197);
									v251 = ge64(v249, add64(v196, splat64(64u64 as u64)));
									v255 = orr_r(v251, ge64(v196, add64(v249, v197)));
									v256 = and_r(v229, v255);
									v257 = bic_r(v229, v256);
									v259 = ge64(v249, v196);
									v260 = bic_r(v257, v259);
									v264 = shlv64(v247, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v249, v196))), R([vdupq_n_u32(0); 2]))), splat(63)));
									v272 = bsl_w(v229, orr_r(v219, bsl_w(v257, bsl_w(v260, shrv64(v247, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v196, v249))), R([vdupq_n_u32(0); 2]))), splat(63))), v264), splat64(0u64 as u64))), v219);
									v273 = bic_r(v229, v84);
									v274 = any(&v273);
									if v274 {
										v276 = add_r(v218, splat(1u32 as u32));
										(v217, v218, v219) = (v273, v276, v272);
										continue 'l17;
									} else {
										v222 = v272;
										break 'b28;
									}
								} else {
									v222 = v219;
									break 'b28;
								}
							} else {
								v222 = v219;
								break 'b28;
							}
						}
						v223 = bic_r(v185, v84);
						v224 = bsl_w(v223, v222, v86);
						v225 = orr_r(v84, v223);
						(v211, v212, v213) = (v225, v222, v224);
						break 'b18;
					}
				} else {
					(v211, v212, v213) = (v84, v85, v86);
					break 'b18;
				}
			}
			v214 = bic_r(v87, v211);
			v215 = any(&v214);
			if v215 {
				'b37: {
					v280 = ceq_r(v41, splat(4u32 as u32));
					v281 = and_r(v214, v280);
					v282 = any(&v281);
					if v282 {
						'b40: {
							v286 = lda_u64(add64(a0, splat64(248u64 as u64)), v281);
							v288 = ceq_r(a4, splat(0u32 as u32));
							v289 = and_r(v281, v288);
							v290 = any(&v289);
							if v290 {
								v300 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								(v309, v310, v311) = (v289, v57, splat(0u32 as u32));
								'l39: loop {
									'b53: {
										v312 = any(&v309);
										if v312 {
											v318 = cgt_r(sub_r(v310, v311), splat(1u32 as u32));
											v319 = and_r(v309, v318);
											v320 = any(&v319);
											if v320 {
												v324 = R(core::array::from_fn(|r| vshlq_u32(add_r(v311, v310).0[r], vdupq_n_s32(-1))));
												v326 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v328 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v334 = lda_u64(add64(v286, cat_w(add_r(add_r(v326, mul_r(v324, v328)), splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v319);
												v336 = ge64(v300, v334);
												v337 = and_r(v319, v336);
												v338 = bic_r(v319, v336);
												v339 = bsl_r(v337, v324, v311);
												v340 = bsl_r(v338, v324, v310);
												v341 = bic_r(v319, v211);
												(v309, v310, v311) = (v341, v340, v339);
												continue 'l39;
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									v314 = bic_r(v289, v211);
									(v344, v345, v346, v347) = (v314, v311, v24, v212);
									'l59: loop {
										'b76: {
											v348 = any(&v344);
											if v348 {
												v355 = clt_r(v345, v57);
												v356 = and_r(v344, v355);
												v357 = any(&v356);
												if v357 {
													'b96: {
														v361 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
														v363 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
														v365 = add_r(v361, mul_r(v345, v363));
														v369 = lda_u64(add64(v286, cat_w(add_r(v365, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v356);
														v370 = add64(v300, splat64(64u64 as u64));
														v372 = ge64(v369, v370);
														v373 = and_r(v356, v372);
														v374 = orr_r(v346, v373);
														v375 = bic_r(v356, v374);
														v376 = bic_r(v375, v211);
														v377 = any(&v376);
														if v377 {
															v382 = lda_u64(add64(v286, cat_w(v365, R([vdupq_n_u32(0); 2]))), v376);
															v386 = lda_u64(add64(v286, cat_w(add_r(v365, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v376);
															v387 = v386;
															v388 = v382;
															v389 = sub64(v387, v388);
															v390 = { let w0 = l64(v389); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
															v392 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v390)));
															v393 = mul_r(v345, splat(128u32 as u32));
															v394 = sub_r(v49, v393);
															v396 = clt_r(splat(128u32 as u32), v394);
															v397 = bic_r(v376, v396);
															v398 = bsl_r(v397, v394, splat(128u32 as u32));
															v400 = ceq_r(v392, splat(0u32 as u32));
															v401 = and_r(v376, v400);
															v402 = bic_r(v376, v374);
															v403 = bic_r(v402, v401);
															v404 = bic_r(v403, v211);
															v405 = any(&v404);
															if v405 {
																'b108: {
																	v411 = ge64(v369, v300);
																	v412 = bic_r(v404, v411);
																	v413 = any(&v412);
																	if v413 {
																		v416 = sub64(v300, v369);
																		v417 = cat_w(v392, R([vdupq_n_u32(0); 2]));
																		v420 = bsl_r(v412, (lo::<2, 4>(bsl_w(v412, { let w0 = l64(v416); let w1 = l64(v417); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(0u32 as u32));
																		v423 = v420;
																		break 'b108;
																	} else {
																		v423 = splat(0u32 as u32);
																		break 'b108;
																	}
																}
																v424 = add64(v300, splat64(63u64 as u64));
																v425 = sub64(v424, v369);
																v426 = cat_w(v392, R([vdupq_n_u32(0); 2]));
																v429 = add_r((lo::<2, 4>(bsl_w(v404, { let w0 = l64(v425); let w1 = l64(v426); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
																v431 = clt_r(v398, v429);
																v432 = bic_r(v404, v431);
																v433 = bsl_r(v432, v429, v398);
																v435 = lt64(v424, v369);
																v436 = and_r(v404, v435);
																v437 = bsl_r(v436, splat(0u32 as u32), v433);
																(v439, v440, v441) = (v404, v423, v347);
																'l114: loop {
																	v442 = any(&v439);
																	if v442 {
																		v445 = clt_r(v440, v437);
																		v446 = and_r(v439, v445);
																		v447 = any(&v446);
																		if v447 {
																			v451 = i93c1c35ce64ac333(cx, fp.wrapping_add(20480), v446, a0, a3, add_r(v393, v440));
																			v453 = sub64(v451, v388);
																			v456 = add64(v369, mul64(cat_w(v440, R([vdupq_n_u32(0); 2])), v426));
																			v457 = ge64(v456, v370);
																			v461 = orr_r(v457, ge64(v300, add64(v456, v426)));
																			v462 = and_r(v446, v461);
																			v463 = bic_r(v446, v462);
																			v465 = ge64(v456, v300);
																			v466 = bic_r(v463, v465);
																			v470 = shlv64(v453, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v456, v300))), R([vdupq_n_u32(0); 2]))), splat(63)));
																			v478 = bsl_w(v446, orr_r(v441, bsl_w(v463, bsl_w(v466, shrv64(v453, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v300, v456))), R([vdupq_n_u32(0); 2]))), splat(63))), v470), splat64(0u64 as u64))), v441);
																			v479 = bic_r(v446, v211);
																			v480 = any(&v479);
																			if v480 {
																				v483 = add_r(v440, splat(1u32 as u32));
																				(v439, v440, v441) = (v479, v483, v478);
																				continue 'l114;
																			} else {
																				v408 = v478;
																				break 'b96;
																			}
																		} else {
																			v408 = v441;
																			break 'b96;
																		}
																	} else {
																		v408 = v441;
																		break 'b96;
																	}
																}
															} else {
																v408 = v347;
																break 'b96;
															}
														} else {
															v408 = v347;
															break 'b96;
														}
													}
													if v377 {
														v486 = add_r(v345, splat(1u32 as u32));
														(v344, v345, v346, v347) = (v376, v486, v374, v408);
														continue 'l59;
													} else {
														v350 = v408;
														break 'b76;
													}
												} else {
													v350 = v347;
													break 'b76;
												}
											} else {
												v350 = v347;
												break 'b76;
											}
										}
										v351 = bsl_w(v314, v350, v213);
										v352 = orr_r(v211, v314);
										(v303, v304, v305) = (v352, v350, v351);
										break 'b40;
									}
								}
							} else {
								(v303, v304, v305) = (v211, v212, v213);
								break 'b40;
							}
						}
						v306 = bic_r(v281, v303);
						v307 = any(&v306);
						if v307 {
							'b61: {
								v490 = cgt_r(v45, splat(0u32 as u32));
								v491 = and_r(v306, v490);
								v492 = any(&v491);
								if v492 {
									v496 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v497 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v499 = lo::<2, 4>(bsl_w(v491, { let w0 = l64(v496); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v500 = add64(v496, splat64(63u64 as u64));
									v502 = add64(bsl_w(v491, { let w0 = l64(v500); let w1 = l64(v497); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v505 = lt64(v502, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v506 = bic_r(v491, v505);
									v508 = bsl_r(v506, v57, (lo::<2, 4>(v502)));
									(v530, v531, v532) = (v491, v499, v304);
									'l60: loop {
										v533 = any(&v530);
										if v533 {
											v536 = clt_r(v531, v508);
											v537 = and_r(v530, v536);
											v538 = any(&v537);
											if v538 {
												v542 = mul64(cat_w(v531, R([vdupq_n_u32(0); 2])), v497);
												v544 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v546 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v551 = lda_u64(add64(v286, cat_w(add_r(v544, mul_r(v531, v546)), R([vdupq_n_u32(0); 2]))), v537);
												v552 = v551;
												v554 = sub64(v552, v61);
												v556 = ge64(v542, add64(v496, splat64(64u64 as u64)));
												v560 = orr_r(v556, ge64(v496, add64(v542, v497)));
												v561 = and_r(v537, v560);
												v562 = bic_r(v537, v561);
												v564 = ge64(v542, v496);
												v565 = bic_r(v562, v564);
												v569 = shlv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v542, v496))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v577 = bsl_w(v537, orr_r(v532, bsl_w(v562, bsl_w(v565, shrv64(v554, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v496, v542))), R([vdupq_n_u32(0); 2]))), splat(63))), v569), splat64(0u64 as u64))), v532);
												v578 = bic_r(v537, v303);
												v579 = any(&v578);
												if v579 {
													v582 = add_r(v531, splat(1u32 as u32));
													(v530, v531, v532) = (v578, v582, v577);
													continue 'l60;
												} else {
													v511 = v577;
													break 'b61;
												}
											} else {
												v511 = v532;
												break 'b61;
											}
										} else {
											v511 = v532;
											break 'b61;
										}
									}
								} else {
									v511 = v304;
									break 'b61;
								}
							}
							v512 = cat_w(v57, R([vdupq_n_u32(0); 2]));
							v518 = mul64(add64(shr64(add64(mul64(v512, cat_w(v45, R([vdupq_n_u32(0); 2]))), splat64(63u64 as u64)), 6), splat64(1u64 as u64)), splat64(64u64 as u64));
							v520 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
							v521 = add64(v520, splat64(64u64 as u64));
							v523 = ge64(v518, v521);
							v524 = and_r(v306, v523);
							v525 = bsl_w(v524, v511, v305);
							v526 = orr_r(v303, v524);
							v527 = bic_r(v306, v526);
							v528 = any(&v527);
							if v528 {
								'b89: {
									v586 = lt64(v518, v520);
									v587 = and_r(v527, v586);
									v588 = bic_r(v527, v586);
									v589 = any(&v587);
									if v589 {
										v592 = sub64(v520, v518);
										v593 = cat_w(v53, R([vdupq_n_u32(0); 2]));
										v595 = lo::<2, 4>(bsl_w(v587, { let w0 = l64(v592); let w1 = l64(v593); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
										v598 = v595;
										break 'b89;
									} else {
										v598 = splat(v28 as u32);
										break 'b89;
									}
								}
								v599 = bsl_r(v588, splat(0u32 as u32), v598);
								v601 = sub64(add64(v520, splat64(63u64 as u64)), v518);
								v602 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v605 = add_r((lo::<2, 4>(bsl_w(v527, { let w0 = l64(v601); let w1 = l64(v602); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])))), splat(1u32 as u32));
								v607 = clt_r(v57, v605);
								v608 = bic_r(v527, v607);
								v609 = bsl_r(v608, v605, v57);
								(v611, v612, v613) = (v527, v599, v511);
								'l97: loop {
									'b111: {
										v614 = any(&v611);
										if v614 {
											v621 = clt_r(v612, v609);
											v622 = and_r(v611, v621);
											v623 = any(&v622);
											if v623 {
												v627 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(768u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v629 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v887 as u64)).wrapping_add(896u64)).wrapping_add(0) as *const u32).add(4 * r))));
												v631 = add_r(v627, mul_r(v612, v629));
												v635 = lda_u64(add64(v286, cat_w(add_r(v631, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v622);
												v636 = v635;
												v639 = lda_u64(add64(v286, cat_w(v631, R([vdupq_n_u32(0); 2]))), v622);
												v641 = sub64(v636, v639);
												v642 = { let w0 = l64(v641); r64(core::array::from_fn(|j| ((((w0[j] as u64)).leading_zeros() as u64) as u64))) };
												v644 = sub_r(splat(64u32 as u32), (lo::<2, 4>(v642)));
												v648 = lda_u64(add64(v286, cat_w(add_r(v631, splat(48u32 as u32)), R([vdupq_n_u32(0); 2]))), v622);
												v649 = shl64(v648, (7u64 as u32) % 64);
												v651 = orr_r(v649, cat_w(v644, R([vdupq_n_u32(0); 2])));
												v654 = add64(v518, mul64(cat_w(v612, R([vdupq_n_u32(0); 2])), v602));
												v655 = ge64(v654, v521);
												v659 = orr_r(v655, ge64(v520, add64(v654, v602)));
												v660 = and_r(v622, v659);
												v661 = bic_r(v622, v660);
												v663 = ge64(v654, v520);
												v664 = bic_r(v661, v663);
												v668 = shlv64(v651, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v654, v520))), R([vdupq_n_u32(0); 2]))), splat(63)));
												v676 = bsl_w(v622, orr_r(v613, bsl_w(v661, bsl_w(v664, shrv64(v651, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v520, v654))), R([vdupq_n_u32(0); 2]))), splat(63))), v668), splat64(0u64 as u64))), v613);
												v677 = bic_r(v622, v526);
												v678 = any(&v677);
												if v678 {
													v681 = add_r(v612, splat(1u32 as u32));
													(v611, v612, v613) = (v677, v681, v676);
													continue 'l97;
												} else {
													v616 = v676;
													break 'b111;
												}
											} else {
												v616 = v613;
												break 'b111;
											}
										} else {
											v616 = v613;
											break 'b111;
										}
									}
									v617 = bsl_w(v527, v616, v525);
									v618 = orr_r(v526, v527);
									(v293, v294, v295) = (v618, v616, v617);
									break 'b37;
								}
							} else {
								(v293, v294, v295) = (v526, v511, v525);
								break 'b37;
							}
						} else {
							(v293, v294, v295) = (v303, v304, v305);
							break 'b37;
						}
					} else {
						(v293, v294, v295) = (v211, v212, v213);
						break 'b37;
					}
				}
				v296 = bic_r(v214, v293);
				v297 = any(&v296);
				if v297 {
					'b58: {
						v685 = ceq_r(v41, splat(5u32 as u32));
						v686 = and_r(v296, v685);
						v687 = any(&v686);
						if v687 {
							'b63: {
								v691 = lda_u64(add64(a0, splat64(248u64 as u64)), v686);
								v693 = lda_u32(add64(a0, splat64(304u64 as u64)), v686);
								v695 = add64(v691, cat_w(v693, R([vdupq_n_u32(0); 2])));
								v696 = mul_r(splat(8u32 as u32), a5);
								v698 = lda_u32(add64(a0, splat64(312u64 as u64)), v686);
								v701 = add64(v695, cat_w(mul_r(v696, v698), R([vdupq_n_u32(0); 2])));
								v703 = ceq_r(a4, splat(1u32 as u32));
								v704 = and_r(v686, v703);
								v705 = any(&v704);
								if v705 {
									v714 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
									v715 = cat_w(v45, R([vdupq_n_u32(0); 2]));
									v717 = lo::<2, 4>(bsl_w(v704, { let w0 = l64(v714); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
									v718 = add64(v714, splat64(63u64 as u64));
									v720 = add64(bsl_w(v704, { let w0 = l64(v718); let w1 = l64(v715); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
									v723 = lt64(v720, cat_w(v57, R([vdupq_n_u32(0); 2])));
									v724 = bic_r(v704, v723);
									v726 = bsl_r(v724, v57, (lo::<2, 4>(v720)));
									(v735, v736, v737) = (v704, v717, v294);
									'l62: loop {
										'b83: {
											v738 = any(&v735);
											if v738 {
												v746 = clt_r(v736, v726);
												v747 = and_r(v735, v746);
												v748 = any(&v747);
												if v748 {
													v752 = mul64(cat_w(v736, R([vdupq_n_u32(0); 2])), v715);
													v756 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v736), R([vdupq_n_u32(0); 2]))), v747);
													v757 = v756;
													v759 = sub64(v757, v61);
													v761 = ge64(v752, add64(v714, splat64(64u64 as u64)));
													v765 = orr_r(v761, ge64(v714, add64(v752, v715)));
													v766 = and_r(v747, v765);
													v767 = bic_r(v747, v766);
													v769 = ge64(v752, v714);
													v770 = bic_r(v767, v769);
													v774 = shlv64(v759, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v752, v714))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v782 = bsl_w(v747, orr_r(v737, bsl_w(v767, bsl_w(v770, shrv64(v759, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v714, v752))), R([vdupq_n_u32(0); 2]))), splat(63))), v774), splat64(0u64 as u64))), v737);
													v783 = bic_r(v747, v293);
													v784 = any(&v783);
													if v784 {
														v787 = add_r(v736, splat(1u32 as u32));
														(v735, v736, v737) = (v783, v787, v782);
														continue 'l62;
													} else {
														v740 = v782;
														break 'b83;
													}
												} else {
													v740 = v737;
													break 'b83;
												}
											} else {
												v740 = v737;
												break 'b83;
											}
										}
										v741 = bic_r(v704, v293);
										v742 = bsl_w(v741, v740, v295);
										v743 = orr_r(v293, v741);
										(v729, v730, v731) = (v743, v740, v742);
										break 'b63;
									}
								} else {
									(v729, v730, v731) = (v293, v294, v295);
									break 'b63;
								}
							}
							v732 = bic_r(v686, v729);
							v733 = any(&v732);
							if v733 {
								v791 = mul64(cat_w(a6, R([vdupq_n_u32(0); 2])), splat64(64u64 as u64));
								v792 = cat_w(v53, R([vdupq_n_u32(0); 2]));
								v794 = lo::<2, 4>(bsl_w(v732, { let w0 = l64(v791); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])));
								v795 = add64(v791, splat64(63u64 as u64));
								v797 = add64(bsl_w(v732, { let w0 = l64(v795); let w1 = l64(v792); r64(core::array::from_fn(|j| ((((w0[j] as u64)).checked_div(((w1[j] as u64))).unwrap_or(0)) as u64))) }, R([vdupq_n_u32(0); 4])), splat64(1u64 as u64));
								v800 = lt64(v797, cat_w(v49, R([vdupq_n_u32(0); 2])));
								v801 = bic_r(v732, v800);
								v803 = bsl_r(v801, v49, (lo::<2, 4>(v797)));
								(v806, v807, v808) = (v732, v794, v730);
								'l84: loop {
									'b100: {
										v809 = any(&v806);
										if v809 {
											v816 = clt_r(v807, v803);
											v817 = and_r(v806, v816);
											v818 = any(&v817);
											if v818 {
												v821 = i93c1c35ce64ac333(cx, fp.wrapping_add(20480), v817, a0, a3, v807);
												v822 = v821;
												(v825, v826, v827) = (v817, splat(0u32 as u32), v57);
												'l107: loop {
													'b119: {
														v828 = any(&v825);
														if v828 {
															v860 = clt_r(v826, v827);
															v861 = and_r(v825, v860);
															v862 = any(&v861);
															if v862 {
																v866 = R(core::array::from_fn(|r| vshlq_u32(add_r(v826, v827).0[r], vdupq_n_s32(-1))));
																v870 = lda_u64(add64(v701, cat_w(mul_r(splat(8u32 as u32), v866), R([vdupq_n_u32(0); 2]))), v861);
																v873 = lt64s(v870, v822);
																v874 = and_r(v861, v873);
																v875 = bic_r(v861, v873);
																v877 = bsl_r(v874, add_r(v866, splat(1u32 as u32)), v826);
																v878 = bsl_r(v875, v866, v827);
																v879 = bic_r(v861, v729);
																(v825, v826, v827) = (v879, v877, v878);
																continue 'l107;
															} else {
																break 'b119;
															}
														} else {
															break 'b119;
														}
													}
													v830 = bic_r(v817, v729);
													v832 = mul64(cat_w(v807, R([vdupq_n_u32(0); 2])), v792);
													v833 = cat_w(v826, R([vdupq_n_u32(0); 2]));
													v835 = ge64(v832, add64(v791, splat64(64u64 as u64)));
													v839 = orr_r(v835, ge64(v791, add64(v832, v792)));
													v840 = and_r(v830, v839);
													v841 = bic_r(v830, v840);
													v843 = ge64(v832, v791);
													v844 = bic_r(v841, v843);
													v848 = shlv64(v833, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v832, v791))), R([vdupq_n_u32(0); 2]))), splat(63)));
													v856 = bsl_w(v830, orr_r(v808, bsl_w(v841, bsl_w(v844, shrv64(v833, and_r(lo::<2, 4>(cat_w((lo::<2, 4>(sub64(v791, v832))), R([vdupq_n_u32(0); 2]))), splat(63))), v848), splat64(0u64 as u64))), v808);
													v857 = any(&v830);
													if v857 {
														v882 = add_r(v807, splat(1u32 as u32));
														(v806, v807, v808) = (v830, v882, v856);
														continue 'l84;
													} else {
														v811 = v856;
														break 'b100;
													}
												}
											} else {
												v811 = v808;
												break 'b100;
											}
										} else {
											v811 = v808;
											break 'b100;
										}
									}
									v812 = bsl_w(v732, v811, v731);
									v813 = orr_r(v729, v732);
									(v708, v709) = (v813, v812);
									break 'b58;
								}
							} else {
								(v708, v709) = (v729, v731);
								break 'b58;
							}
						} else {
							(v708, v709) = (v293, v295);
							break 'b58;
						}
					}
					v710 = bic_r(v296, v708);
					v711 = bsl_w(v710, splat64(0u64 as u64), v709);
					v189 = v711;
					break 'b13;
				} else {
					v189 = v295;
					break 'b13;
				}
			} else {
				v189 = v213;
				break 'b13;
			}
		} else {
			v189 = v86;
			break 'b13;
		}
	}
	return v189;
}

/// `ch_record_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifee50b4466a2dfce(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v12: R<2>;
	let mut v13: u32;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v20: R<2>;
	let mut v46: u32;
	v0 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v9 = 0u32;
	(v12, v13, v14, v15) = (v0, 0u32, splat(v9 as u32), v6);
	'l1: loop {
		'b6: {
			v16 = any(&v12);
			if v16 {
				v24 = clt_r(splat(v13 as u32), a2);
				v25 = and_r(v12, v24);
				v26 = any(&v25);
				if v26 {
					v29 = 168u32.wrapping_mul(v13);
					v30 = add_r(a1, splat(v29 as u32));
					v31 = add_r(v30, splat(0u32 as u32));
					v34 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v25, v31), 1);
					v38 = eq64(sx64(v34), a3);
					v39 = and_r(v25, v38);
					v40 = bsl_r(v39, v30, v14);
					v41 = orr_r(v15, v39);
					v42 = bic_r(v25, v41);
					v43 = any(&v42);
					if v43 {
						v46 = v13.wrapping_add(1u32);
						(v12, v13, v14, v15) = (v42, v46, v40, v41);
						continue 'l1;
					} else {
						(v18, v19) = (v41, v40);
						break 'b6;
					}
				} else {
					(v18, v19) = (v15, v14);
					break 'b6;
				}
			} else {
				(v18, v19) = (v15, v14);
				break 'b6;
			}
		}
		v20 = bic_r(v0, v18);
		return bsl_r(v20, splat(4294967295u32 as u32), v19);
	}
}

/// `ukl_ld_window`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifee6ec13d6a63018(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u64 {
	let mut v1: R<2>;
	let mut v16: u64;
	let mut v20: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v31: u16;
	let mut v32: u64;
	let mut v38: u8;
	let mut v39: u64;
	let mut v42: u64;
	let mut v46: u32;
	let mut v48: u64;
	let mut v49: u32;
	let mut v50: u64;
	let mut v52: u64;
	let mut v53: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v63: u64;
	let mut v67: u64;
	'b3: {
		v1 = k;
		if ((a2 == 8u32)) {
			v16 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u64).read_unaligned();
			v20 = v16;
			break 'b3;
		} else {
			if ((a2 == 4u32)) {
				v24 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
				v25 = (v24 as u64);
				v20 = v25;
				break 'b3;
			} else {
				if ((a2 == 2u32)) {
					v31 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u16).read_unaligned();
					v32 = (v31 as u64);
					v20 = v32;
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v38 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
						v39 = (v38 as u64);
						v20 = v39;
						break 'b3;
					} else {
						'b12: {
							v42 = a0.wrapping_add(((a1 as u64)));
							v46 = ((((((a0 as u64)).wrapping_add(a1)) & 7u64)) as u32);
							v48 = v42.wrapping_sub(((v46 as u64)));
							v49 = v46.wrapping_mul(8u32);
							v50 = (((v48 as u64)) as *const u64).read_unaligned();
							v52 = v50.wrapping_shr(((v49 as u64)) as u32);
							v53 = (v49 != 0u32);
							if v53 {
								v57 = (v49.wrapping_add(a2.wrapping_mul(8u32)) > 64u32);
								v60 = v57;
								break 'b12;
							} else {
								v60 = v53;
								break 'b12;
							}
						}
						if v60 {
							v63 = (((v48.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
							v67 = (v52 | v63.wrapping_shl(((64u32.wrapping_sub(v49) as u64)) as u32));
							v20 = v67;
							break 'b3;
						} else {
							v20 = v52;
							break 'b3;
						}
					}
				}
			}
		}
	}
	return v20;
}

/// `ch_fn_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn ifee890db530ee15d(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v10: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v21: u32;
	let mut v25: u32;
	let mut v26: bool;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v44: u32;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v59: u32;
	let mut v28: R<2>;
	v0 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	(v16, v17, v18, v19) = (v0, 0u32, splat(v10 as u32), v5);
	'l1: loop {
		'b4: {
			v21 = 1232u32.wrapping_add(16u32.wrapping_mul(v17));
			v25 = (((base_on(&v16, (a0.wrapping_add(((v21.wrapping_add(0u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
			v26 = (v25 != 0u32);
			if v26 {
				v33 = bsl_r(v16, eq64(splat64(((v25 as i64)) as u64), a1), splat(if v26 { u32::MAX } else { 0 }));
				v36 = v33;
				break 'b4;
			} else {
				v36 = splat(if v26 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b7: {
			v37 = v36;
			v38 = and_r(v16, v37);
			v39 = any(&v38);
			if v39 {
				v44 = (((a0.wrapping_add(((v21.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v48 = bsl_r(v38, ceq_r(splat(((v44.wrapping_shr(8u32 as u32) & 255u32)) as u32), a2), v36);
				v51 = v48;
				break 'b7;
			} else {
				v51 = v36;
				break 'b7;
			}
		}
		'b12: {
			v52 = v51;
			v53 = and_r(v16, v52);
			v54 = bsl_r(v53, splat(v17 as u32), v18);
			v55 = orr_r(v19, v53);
			v56 = bic_r(v16, v55);
			v57 = any(&v56);
			if v57 {
				v59 = v17.wrapping_add(1u32);
				if v57 {
					if ((v59 < 83u32)) {
						(v16, v17, v18, v19) = (v56, v59, v54, v55);
						continue 'l1;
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
		v28 = bic_r(v0, v55);
		return bsl_r(v28, splat(4294967295u32 as u32), v54);
	}
}

/// `order_passes_again`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff1797f999568756(cx: Cx) {
	let (fp, cx) = (cx.fp, &cx);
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
	i0bb577607f6b2038(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `ranged_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff1e0f45070ce402(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v13: R<2>;
	let mut v19: i64;
	let mut v23: i64;
	let mut v25: i32;
	let mut v31: u64;
	let mut v32: R<2>;
	let mut v34: R<4>;
	let mut v37: i64;
	let mut v39: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v61: R<2>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v66: R<2>;
	let mut v70: R<4>;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v87: R<4>;
	'b3: {
		v8 = k;
		v13 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v23 = (((8u32 & ((!3u32)))) as i64);
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const i32).read_unaligned();
		v31 = a0.wrapping_add(((((v23.wrapping_add((((v25 as i64)).wrapping_mul((4i64 as i64)))) as u32)) as u64)));
		v32 = mul_r(a2, splat(24u32 as u32));
		v34 = add64(splat64(v31 as u64), cat_w(v32, R([vdupq_n_u32(0); 2])));
		v37 = (((16u32 & ((!7u32)))) as i64);
		v39 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(16u64)) as *const u8, ix_on(v8, v32), 1);
		v45 = add64(v34, cat_w((lo::<2, 4>(add64(splat64(v37 as u64), mul64(sx64(v39), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
		v46 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
		v47 = and_r(a1, splat(4095u32 as u32));
		v49 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(8u64)) as *const u8, ix_on(v8, v32), 1);
		v51 = ceq_r(v49, splat(1u32 as u32));
		v52 = and_r(v8, v51);
		v53 = any(&v52);
		if v53 {
			v58 = i454ed5a14be26f1d(cx, fp.wrapping_add(3072), v52, add64(v45, cat_w(mul_r(v46, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			(v61, v62) = (v52, v58);
			break 'b3;
		} else {
			(v61, v62) = (v13, splat64(v19 as u64));
			break 'b3;
		}
	}
	'b6: {
		v63 = bic_r(v8, v61);
		v64 = any(&v63);
		if v64 {
			v66 = mul_r(splat(2u32 as u32), v46);
			v70 = i454ed5a14be26f1d(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(v66, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v75 = i454ed5a14be26f1d(cx, fp.wrapping_add(3072), v63, add64(v45, cat_w(mul_r(add_r(v66, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v47);
			v76 = v70;
			v78 = ld_u32((0u64.wrapping_add((v31 as u64)).wrapping_add(4u64)) as *const u8, ix_on(v63, v32), 1);
			v80 = shlv64(v76, and_r(lo::<2, 4>(cat_w(v78, R([vdupq_n_u32(0); 2]))), splat(63)));
			v84 = bsl_w(v63, orr_r(v80, v75), v62);
			v87 = v84;
			break 'b6;
		} else {
			v87 = v62;
			break 'b6;
		}
	}
	return v87;
}

/// `k0_pass_stmts_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff3a4c898b021fcb(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v12: u32;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v25: u32;
	let mut v26: u32;
	let mut v35: u32;
	let mut v31: u32;
	let mut v32: u32;
	let mut v33: bool;
	let mut v44: u32;
	'b4: {
		v4 = k;
		v12 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v13 = if4d177b29973b08b(cx, fp.wrapping_add(9728), v4, a0, v12);
		v14 = (((a2 as u64)) as *const u64).read_unaligned();
		v16 = if4d177b29973b08b(cx, fp.wrapping_add(16384), v4, a0, ((v14 as u32)));
		v18 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v19 = if4d177b29973b08b(cx, fp.wrapping_add(9728), v4, a0, v18);
		v21 = (((v16.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v22 = (v21 as u32);
		if ((0u32 < v22)) {
			(v25, v26) = (0u32, 0u32);
			'l3: loop {
				v31 = (((v13.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v25)) as u64))) as u64)) as *const u32).read_unaligned();
				v32 = v26.wrapping_add(v31);
				v33 = any(&v4);
				if v33 {
					v44 = v25.wrapping_add(1u32);
					if v33 {
						if ((v44 < v22)) {
							(v25, v26) = (v44, v32);
							continue 'l3;
						} else {
							v35 = v32;
							break 'b4;
						}
					} else {
						v35 = v32;
						break 'b4;
					}
				} else {
					v35 = v32;
					break 'b4;
				}
			}
		} else {
			v35 = 0u32;
			break 'b4;
		}
	}
	(((v13.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v22)) as u64))) as u64)) as *mut u32).write_unaligned(v35);
	return v22;
}

/// `clif_f16_checkpoint`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff7c2197d2f1a22c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<4> {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v20: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: u64;
	v3 = k;
	v13 = ia904dda778bbcb52(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 3u32);
	v15 = if8530aaee686e8be(cx, fp.wrapping_add(2048), v3, a0, a1, a2, 4u32, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((7u32 as u32) % 32) as i32))))));
	v20 = icb81523e1dbb6364(cx, fp.wrapping_add(4096), v3, a0, v15, mul_r(and_r(a3, splat(1024u32.checked_div(8u32).unwrap_or(0).wrapping_sub(1u32) as u32)), v13), 8u32);
	v22 = cge_r(v13, splat(8u32 as u32));
	v23 = bic_r(v3, v22);
	v24 = (!0u64);
	return and_r(v20, bsl_w(v23, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v13, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v24 as u64)));
}

/// `ukl_tg_sum`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iff7f0a316d72f3c0(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<2>, a1: R<2>, a2: u32, a3: u64) -> u32 {
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v14: u32;
	let mut v22: u32;
	let mut v16: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v37: R<2>;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v38: u32;
	let mut v55: R<2>;
	'b3: {
		v0 = k;
		v9 = and_r(a1, splat(7));
		v10 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
		v11 = a2.checked_div(8u32).unwrap_or(0);
		if ((v11 <= 1u32)) {
			v14 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
			v22 = v14;
			break 'b3;
		} else {
			'b6: {
				v16 = { let v = words2(a0); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v18 = ceq_r(v9, splat(0u32 as u32));
				v19 = and_r(v0, v18);
				v20 = any(&v19);
				if v20 {
					{ let (v, ix, km): (R<2>, R<2>, R<2>) = (splat(v16 as u32), v10, v19); for r in 0..2 { scatter_u32((0u64.wrapping_add((a3 as u64))) as *mut u32, ix.0[r], v.0[r], km.0[r]); } }
					break 'b6;
				} else {
					break 'b6;
				}
			}
			(v32, v33, v34) = (v0, v9, splat(0u32 as u32));
			'l7: loop {
				'b12: {
					v35 = any(&v32);
					if v35 {
						v42 = clt_r(v33, splat(v11 as u32));
						v43 = and_r(v32, v42);
						v44 = any(&v43);
						if v44 {
							v50 = R(core::array::from_fn::<_, 2, _>(|r| gather_u32((0u64.wrapping_add((a3 as u64))) as *const u32, v33.0[r], v43.0[r])));
							v52 = bsl_r(v43, add_r(v34, v50), v34);
							if v44 {
								v55 = add_r(v33, splat(8u32 as u32));
								(v32, v33, v34) = (v43, v55, v52);
								continue 'l7;
							} else {
								v37 = v52;
								break 'b12;
							}
						} else {
							v37 = v34;
							break 'b12;
						}
					} else {
						v37 = v34;
						break 'b12;
					}
				}
				v38 = { let v = words2(v37); let b = bits(&v0); let mut r: Option<u32> = None; for j in 0..8 { if b >> j & 1 != 0 { let x = (v[j] as u32); r = Some(match r { Some(a) => a.wrapping_add(x), None => x }); } } r.unwrap_or(0u32) };
				v22 = v38;
				break 'b3;
			}
		}
	}
	return v22;
}

/// `clif_rows_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffad2e5754f1608d(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v40: bool;
	let mut v42: R<2>;
	let mut v43: u32;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: R<4>;
	let mut v53: R<2>;
	'b4: {
		v1 = k;
		v9 = 0u64;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v19 = lda_u32_o(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v20 = add_r(a1, splat(24u32 as u32));
			v23 = lda_u32_o(add64(a0, cat_w(v20, R([vdupq_n_u32(0); 2]))), v1);
			v25 = v23;
			v27 = and_r(v20, splat(((18446744073709551608u64 as u32)) as u32));
			v29 = add_r(v27, mul_r(v25, splat(8u32 as u32)));
			v31 = add_r(v29, mul_r(a3, splat(776u32 as u32)));
			(v37, v38, v39) = (v1, v1, splat64(v9 as u64));
			'l3: loop {
				v40 = any(&v37);
				if v40 {
					v42 = iota(cx.lid0 % 32);
					v43 = (words2(v42)[first(&v37) & 7] as u32);
					v45 = ceq_r(v42, splat(v43 as u32));
					v46 = and_r(v37, v45);
					v47 = (l64(a0)[first(&v46) & 7] as u64);
					v48 = (words2(v31)[first(&v46) & 7] as u32);
					v49 = (words2(v19)[first(&v46) & 7] as u32);
					v50 = (words2(a2)[first(&v46) & 7] as u32);
					v51 = i027c0fe64d458d59(cx, fp.wrapping_add(3072), v46, v47, v48, v49, v50);
					v52 = bsl_w(v46, splat64(v51 as u64), v39);
					v53 = bic_r(v37, v46);
					(v37, v38, v39) = (v53, v46, v52);
					continue 'l3;
				} else {
					v35 = v39;
					break 'b4;
				}
			}
		} else {
			v33 = i46a82e6bbac143e5(cx, fp.wrapping_add(0), v1, v10, a1, a2, a3);
			v35 = v33;
			break 'b4;
		}
	}
	return v35;
}

/// `po_added`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn iffe66e4935a8e304(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>) -> R<4> {
	let mut v2: R<2>;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v57: R<4>;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v39: R<4>;
	let mut v40: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	'b3: {
		v2 = k;
		v54 = fla((fp as u64).wrapping_add(0), 4);
		v55 = (fp as u64).wrapping_add(0);
		v56 = a0.wrapping_sub(v55);
		v57 = add64(v54, splat64(v56 as u64));
		v10 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64))).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v11 = ic5d104877e342f2e(cx, fp.wrapping_add(2560), v2, v10, 65536u64);
		v13 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(512u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
		v14 = add64(v11, v13);
		v16 = lt64(v14, v11);
		v17 = bic_r(v2, v16);
		v18 = bsl_w(v17, v14, splat64(18446744073709551615u64 as u64));
		v19 = ge64(splat64(4294967295u64 as u64), a2);
		v22 = and_r(v19, ge64(splat64(4294967295u64 as u64), v18));
		v23 = and_r(v2, v22);
		v25 = shr64(mul64(a2, v18), (16u64 as u32) % 64);
		v26 = bic_r(v2, v23);
		v27 = any(&v26);
		if v27 {
			v30 = ge64(a2, v18);
			v31 = bic_r(v26, v30);
			v32 = bsl_w(v31, v18, a2);
			v33 = bsl_w(v31, a2, v18);
			v35 = ida1944dd57e9d62b(cx, fp.wrapping_add(4096), v26, shr64(v32, (16u64 as u32) % 64), v33);
			v36 = bsl_w(v26, v35, v25);
			v39 = v36;
			break 'b3;
		} else {
			v39 = v25;
			break 'b3;
		}
	}
	v40 = add64(a1, v39);
	v42 = lt64(v40, a1);
	v43 = bic_r(v2, v42);
	v44 = bsl_w(v43, v40, splat64(18446744073709551615u64 as u64));
	v46 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v56 as u64)).wrapping_add(1024u64)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
	v47 = ic5d104877e342f2e(cx, fp.wrapping_add(2560), v2, v46, 65536u64);
	v48 = add64(v44, v47);
	v50 = lt64(v48, v44);
	v51 = bic_r(v2, v50);
	return bsl_w(v51, v48, splat64(18446744073709551615u64 as u64));
}

