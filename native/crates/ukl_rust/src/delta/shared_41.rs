//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `rg_read`, called.
pub(super) unsafe extern "C" fn i8bda8a8abd29f223(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u64, a4: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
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
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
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
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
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
		v21 = add_r(a1, splat(24u32 as u32));
		v24 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v3, v21), 1);
		v25 = ceq_r(v24, splat(4294967295u32 as u32));
		v26 = v25;
		v27 = bic_r(v3, v26);
		v30 = ldg_u32_o(base_on(&v27, 0u64.wrapping_add((a0 as u64))), ix_on(v27, a2), 1);
		v32 = orr_r(v25, cne_r(v30, splat(5u32 as u32)));
		v33 = v32;
		v34 = bic_r(v3, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a2, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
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
			v59 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v55), 1);
			v60 = ceq_r(v59, splat(2u32 as u32));
			v61 = v60;
			v62 = and_r(v52, v61);
			v63 = add_r(v55, splat(4u32 as u32));
			v66 = ldg_u32_o(base_on(&v62, 0u64.wrapping_add((a0 as u64))), ix_on(v62, v63), 1);
			v69 = and_r(v60, ceq_r(and_r(v66, splat(255u32 as u32)), v24));
			v70 = and_r(v69, splat(1));
			v73 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v52, v56), 1);
			v74 = ceq_r(v73, splat(2u32 as u32));
			v75 = v74;
			v76 = and_r(v52, v75);
			v77 = add_r(v56, splat(4u32 as u32));
			v80 = ldg_u32_o(base_on(&v76, 0u64.wrapping_add((a0 as u64))), ix_on(v76, v77), 1);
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
				v101 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v98), 1);
				v102 = ceq_r(v101, splat(4u32 as u32));
				v104 = orr_r(v102, ceq_r(v101, splat(5u32 as u32)));
				v105 = v104;
				v106 = bic_r(v89, v105);
				v107 = ceq_r(v101, splat(2u32 as u32));
				v108 = v107;
				v109 = and_r(v106, v108);
				v110 = add_r(v98, splat(4u32 as u32));
				v113 = ldg_u32_o(base_on(&v109, 0u64.wrapping_add((a0 as u64))), ix_on(v109, v110), 1);
				v117 = orr_r(v104, and_r(v107, cne_r(and_r(v113, splat(255u32 as u32)), v24)));
				v118 = add_r(v97, splat(4u32 as u32));
				v121 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v89, v118), 1);
				v123 = and_r(R(core::array::from_fn(|r| vshlq_u32(v121.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(255u32 as u32));
				v124 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v125 = v124;
				v126 = bic_r(v89, v125);
				v127 = add_r(a1, splat(8u32 as u32));
				v130 = ldg_u32_o(base_on(&v126, 0u64.wrapping_add((a0 as u64))), ix_on(v126, v127), 1);
				v133 = orr_r(v124, cge_r(v123, v130));
				v134 = and_r(v89, v133);
				v135 = orr_r(v88, v134);
				v136 = bic_r(v89, v135);
				v137 = any(&v136);
				if v137 {
					v143 = add_r(a1, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v123))));
					v146 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v136, v143), 1);
					v147 = cne_r(v146, splat(1u32 as u32));
					v148 = v147;
					v149 = bic_r(v136, v148);
					v150 = add_r(a1, splat(28u32 as u32));
					v153 = ldg_u32_o(base_on(&v149, 0u64.wrapping_add((a0 as u64))), ix_on(v149, v150), 1);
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

/// `merge_sort`'s chunk of every lane.
pub(super) unsafe fn i8bf51425561ec1eb(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	id2ba95d4bf020de8(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `rl_head`, called.
pub(super) unsafe extern "C" fn i8bf95a65c6be5f55(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v21: u32;
	let mut v29: u32;
	let mut v37: u32;
	let mut v47: u32;
	let mut v55: u32;
	'b6: {
		'b3: {
			v0 = k;
			if ((a2 == 0u32)) {
				break 'b3;
			} else {
				if ((a2 == 4u32)) {
					break 'b3;
				} else {
					if ((a2 == 1u32)) {
						v37 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v29 = v37;
						break 'b6;
					} else {
						if ((a3 > (0i64 as i32))) {
							v47 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v47;
							break 'b6;
						} else {
							v55 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
							v29 = v55;
							break 'b6;
						}
					}
				}
			}
		}
		v21 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a1).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v29 = v21;
		break 'b6;
	}
	return v29;
}

/// `delta_wide_grid`, called.
pub(super) unsafe extern "C" fn i8c11cfb370a22b5b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0: u64 = (*cx.argv.add(5) as *const u64).read_unaligned();
	let a1: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v23: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u32;
	let mut v49: u32;
	let mut v39: u32;
	let mut v45: u32;
	let mut v46: u32;
	let mut v47: bool;
	let mut v64: u32;
	'b4: {
		v5 = k;
		v15 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1 as u64)) as *const u32).read_unaligned();
		v18 = (137u32 & ((!15u32)));
		v19 = v18.wrapping_add(192u32);
		v23 = a0.wrapping_add((((v15.wrapping_mul(v19) as u64)).wrapping_mul(4u64)));
		v27 = v23.wrapping_add((((v16.wrapping_mul(36u32) as u64)).wrapping_mul(4u64)));
		if ((0u32 < v15)) {
			(v30, v31) = (0u32, 0u32);
			'l3: loop {
				(((v27.wrapping_add((((3u32.wrapping_add(v30) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v31);
				v39 = v30.wrapping_mul(v19).wrapping_add(v18).wrapping_add(64u32);
				v45 = (((a0.wrapping_add((((v39.wrapping_add(3u32.wrapping_mul(v16)) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v46 = v31.wrapping_add(v45);
				v47 = any(&v5);
				if v47 {
					v64 = v30.wrapping_add(1u32);
					if v47 {
						if ((v64 < v15)) {
							(v30, v31) = (v64, v46);
							continue 'l3;
						} else {
							v49 = v46;
							break 'b4;
						}
					} else {
						v49 = v46;
						break 'b4;
					}
				} else {
					v49 = v46;
					break 'b4;
				}
			}
		} else {
			v49 = 0u32;
			break 'b4;
		}
	}
	(((v27.wrapping_add((((3u32.wrapping_add(v15) as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(0u64) as u64)) as *mut u32).write_unaligned(v49);
	(((v27.wrapping_add(4u64) as u64)) as *mut u32).write_unaligned(1u32);
	(((v27.wrapping_add(8u64) as u64)) as *mut u32).write_unaligned(1u32);
	return ;
}

/// `clif_t_ld`, called.
pub(super) unsafe extern "C" fn i8c21009365bc61f4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v12: R<4>;
	let mut v19: R<4>;
	let mut v16: u32;
	let mut v21: u64;
	let mut v27: u64;
	let mut v25: u64;
	let mut v28: R<4>;
	'b3: {
		v2 = k;
		v9 = (a1 as u64);
		v12 = { let c0: R<4> = add64(splat64(v9 as u64), cat_w(a2, R([vdupq_n_u32(0); 2]))); ib168f9092264cb6a(cx, fp.wrapping_add(2048), v2[0], v2[1], a0, c0[0], c0[1], c0[2], c0[3], a3) };
		if ((a3 >= 8u32)) {
			v19 = v12;
			break 'b3;
		} else {
			'b6: {
				v16 = 8u32.wrapping_mul(a3);
				if ((v16 >= 64u32)) {
					v21 = (!0u64);
					v27 = v21;
					break 'b6;
				} else {
					v25 = 1u64.wrapping_shl(((v16 as u64)) as u32).wrapping_sub(1u64);
					v27 = v25;
					break 'b6;
				}
			}
			v28 = and_r(v12, splat64(v27 as u64));
			v19 = v28;
			break 'b3;
		}
	}
	return v19;
}

/// `square_map_inner`, called.
pub(super) unsafe extern "C" fn i8c282a1c4391061e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a28 = R([a28_0, a28_1]);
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
	let mut v10: R<2>;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
	let mut v55: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u64;
	let mut v73: u32;
	let mut v74: bool;
	let mut v81: bool;
	let mut v78: u32;
	let mut v79: bool;
	let mut v85: u32;
	let mut v86: R<2>;
	let mut v91: u32;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v112: u64;
	let mut v114: R<4>;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: R<4>;
	v10 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(21504), v10[0], v10[1]);
	v52 = (fp as u64).wrapping_add(38400);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(21504), v10[0], v10[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(21504), v10[0], v10[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v69 = ((v55.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v70 = a4.wrapping_add(v69);
			v71 = a5.wrapping_add(v69);
			v73 = (((v71.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v74 = (v73 != 0u32);
			if v74 {
				v81 = v74;
				break 'b5;
			} else {
				v78 = (((v71.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v79 = (v78 != 0u32);
				v81 = v79;
				break 'b5;
			}
		}
		if v81 {
			return ;
		} else {
			v85 = a27.wrapping_sub(v59).wrapping_mul(8u32);
			v86 = add_r(splat(v85 as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v10, v93);
			v95 = bic_r(v10, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v99);
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = ifb64803d849ff25c(cx, fp.wrapping_add(21504), v95[0], v95[1], v49, v102);
				v105 = (((v100.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v106 = v103.wrapping_add(320u64);
				(((v106 as u64)) as *mut u64).write_unaligned(16u64.wrapping_add(8u64.wrapping_mul(v105)));
				(((v103.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(v105);
				v112 = v100.wrapping_add(336u64);
				v114 = mul64(cat_w(v86, R([vdupq_n_u32(0); 2])), splat64(8u64 as u64));
				v116 = ld_u64((0u64.wrapping_add((v112 as u64))) as *const u8, ix_on(v95, v86), 8);
				v117 = v103.wrapping_add(336u64);
				v118 = add64(splat64(v117 as u64), v114);
				{ let i = words2(v86); stj_u64(v95, mul64(v116, v116), |j| ((0u64.wrapping_add((v117 as u64))).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `clif_f16_side`, called.
pub(super) unsafe extern "C" fn i8c38b7c18ccaee06(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: u32;
	let mut v35: u32;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: u32;
	let mut v50: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v84: R<2>;
	let mut v87: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v94: R<2>;
	let mut v129: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<4>;
	let mut v135: R<4>;
	let mut v138: R<4>;
	let mut v140: R<4>;
	let mut v142: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v162: R<2>;
	let mut v99: u32;
	let mut v103: u32;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v165: R<2>;
	let mut v168: u64;
	let mut v175: u64;
	let mut v173: u64;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = (((a1.wrapping_add((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v35 = (((a1.wrapping_add((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, v37[0], v37[1], 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = { let c0: R<2> = add_r(v37, splat(4u32 as u32)); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v35, c0[0], c0[1], 4u32) };
		v42 = lo::<2, 4>(v41);
		v47 = (((a1.wrapping_add((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v50 = sub_r(splat(v47.wrapping_add(255u32).wrapping_shr(8u32 as u32) as u32), v37);
		v52 = clt_r(splat(4u32 as u32), v50);
		v53 = bic_r(v5, v52);
		v54 = bsl_r(v53, v50, splat(4u32 as u32));
		v56 = and_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), splat(3u32 as u32));
		v58 = ceq_r(v56, splat(0u32 as u32));
		v59 = bic_r(v5, v58);
		v60 = any(&v59);
		if v60 {
			v64 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v56, splat(1u32 as u32))));
			v66 = clt_r(v64, v42);
			v67 = bic_r(v59, v66);
			v69 = { let c0: R<2> = bsl_r(v67, v42, v64); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v59[0], v59[1], a0, v29, c0[0], c0[1], 2u32) };
			v71 = bsl_r(v59, (lo::<2, 4>(v69)), splat(0u32 as u32));
			v74 = v71;
			break 'b3;
		} else {
			v74 = splat(0u32 as u32);
			break 'b3;
		}
	}
	v76 = add_r(v39, mul_r(splat(2u32 as u32), v56));
	v78 = clt_r(v76, v42);
	v79 = bic_r(v5, v78);
	v81 = { let c0: R<2> = bsl_r(v79, v42, v76); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 2u32) };
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v124 = clt_r(v90, v82);
				v125 = and_r(v89, v124);
				v126 = any(&v125);
				if v126 {
					v129 = add_r(v84, v90);
					v131 = clt_r(v129, v42);
					v132 = bic_r(v125, v131);
					v134 = { let c0: R<2> = bsl_r(v132, v42, v129); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v125[0], v125[1], a0, v29, c0[0], c0[1], 8u32) };
					v135 = orr_r(v134, splat64(9259542123273814144u64 as u64));
					v138 = sub64(v135, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v140 = and_r(mvn_r(v134), v87);
					v142 = mvn_r(eor_r(v134, v87));
					v146 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v140, and_r(v142, mvn_r(v138))));
					v147 = sub_r(v82, v90);
					v149 = cge_r(v147, splat(8u32 as u32));
					v150 = bic_r(v125, v149);
					v158 = bsl_w(v150, and_r(v146, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v147), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v146);
					v159 = { let w0 = l64(v158); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v162 = bsl_r(v125, add_r(v91, (lo::<2, 4>(v159))), v91);
					if v126 {
						v165 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v125, v165, v162);
						continue 'l4;
					} else {
						v94 = v162;
						break 'b9;
					}
				} else {
					v94 = v91;
					break 'b9;
				}
			} else {
				v94 = v91;
				break 'b9;
			}
		}
		'b14: {
			v99 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = (v99.wrapping_shr(((v23.wrapping_add(16u32) & 31u32)) as u32) & 15u32);
			v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
			v108 = clt_r(v106, v42);
			v109 = bic_r(v5, v108);
			v111 = { let c0: R<2> = bsl_r(v109, v42, v106); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 2u32) };
			v113 = add_r(v84, (lo::<2, 4>(v111)));
			v115 = add_r(v113, mul_r(v94, splat(v103 as u32)));
			v117 = clt_r(v115, v42);
			v118 = bic_r(v5, v117);
			v120 = { let c0: R<2> = bsl_r(v118, v42, v115); i8c21009365bc61f4(cx, fp.wrapping_add(9216), v5[0], v5[1], a0, v29, c0[0], c0[1], 8u32) };
			if ((v103 >= 8u32)) {
				v168 = (!0u64);
				v175 = v168;
				break 'b14;
			} else {
				v173 = 1u64.wrapping_shl(((v103.wrapping_mul(8u32) as u64)) as u32).wrapping_sub(1u64);
				v175 = v173;
				break 'b14;
			}
		}
		return and_r(v120, splat64(v175 as u64));
	}
}

/// `wave_semi_count`'s chunk of every lane.
pub(super) unsafe fn i8c4844b6aeff48ce(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i0ab44b64b322dad9(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `atoms_append`, called.
pub(super) unsafe extern "C" fn i8c48631870819730(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u64;
	let mut v31: u32;
	let mut v34: u64;
	let mut v35: u32;
	let mut v39: u32;
	let mut v40: u32;
	let mut v43: u64;
	let mut v44: u32;
	let mut v48: u32;
	let mut v88: u32;
	let mut v52: u32;
	let mut v56: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v74: i32;
	let mut v77: i32;
	let mut v81: u32;
	let mut v82: u64;
	let mut v84: u64;
	let mut v85: u32;
	let mut v86: bool;
	let mut v132: bool;
	let mut v135: bool;
	let mut v90: u32;
	let mut v91: u32;
	let mut v94: u32;
	let mut v95: u32;
	let mut v97: i32;
	let mut v100: i32;
	let mut v103: u32;
	let mut v104: u32;
	let mut v107: u64;
	let mut v108: u64;
	let mut v110: u32;
	let mut v112: i32;
	let mut v115: i32;
	let mut v139: u32;
	let mut v140: u32;
	let mut v151: u32;
	let mut v141: u32;
	let mut v143: u64;
	let mut v144: u32;
	let mut v149: bool;
	let mut v152: bool;
	let mut v156: u32;
	let mut v164: u32;
	let mut v165: bool;
	let mut v168: bool;
	let mut v171: bool;
	'b3: {
		v3 = k;
		v23 = (((a0 as u64)) as *const u64).read_unaligned();
		v25 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v27 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v30 = v23.wrapping_add(((v25.wrapping_add(32u32) as u64)));
		v31 = (((v30 as u64)) as *const u32).read_unaligned();
		v34 = v23.wrapping_add(((v25.wrapping_add(40u32) as u64)));
		v35 = (((v34 as u64)) as *const u32).read_unaligned();
		v39 = (((v23.wrapping_add(((v25.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v40 = i88e7db76dd980587(cx, fp.wrapping_add(5120), v3[0], v3[1], a1);
		v43 = v23.wrapping_add(((v25.wrapping_add(56u32) as u64)));
		v44 = (((v43 as u64)) as *const u32).read_unaligned();
		v48 = (((v23.wrapping_add(((v25.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v31 >= v48)) {
			v88 = 4294967295u32;
			break 'b3;
		} else {
			v52 = v35.wrapping_add(v40);
			v56 = (((v23.wrapping_add(((v25.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v52 > v56)) {
				v88 = 4294967295u32;
				break 'b3;
			} else {
				if ((v44 >= v39.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32))) {
					v88 = 4294967295u32;
					break 'b3;
				} else {
					'b10: {
						v69 = (((v23.wrapping_add(((v25.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
						v70 = v69.wrapping_add(v31);
						v71 = v25.wrapping_add(88u32);
						v74 = (((v71 & ((!0u32)))) as i32);
						v77 = (((v23.wrapping_add(((v71 as u64))) as u64)) as *const i32).read_unaligned();
						v81 = ((v74.wrapping_add(v77.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v35);
						v82 = (fp as u64).wrapping_add(3328);
						(((v82 as u64)) as *mut u32).write_unaligned(v27);
						v84 = (fp as u64).wrapping_add(3584);
						v85 = i455729f3d00e821b(cx, fp.wrapping_add(5120), v3[0], v3[1], a1, v82, v84);
						v86 = (v85 != 0u32);
						if v86 {
							v132 = (v85 != 4294967295u32);
							v135 = v132;
							break 'b10;
						} else {
							v135 = v86;
							break 'b10;
						}
					}
					'b14: {
						if v135 {
							(v90, v91) = (v85, v81);
							'l13: loop {
								'b18: {
									if ((0u32 < v90)) {
										(v139, v140) = (v91, 0u32);
										'l17: loop {
											v141 = v139.wrapping_add(1u32);
											v143 = v23.wrapping_add(((v139 as u64)));
											v144 = (((v84 as u64)) as *const u32).read_unaligned();
											(((v143 as u64)) as *mut u8).write_unaligned(((v144.wrapping_shr(8u32.wrapping_mul(v140) as u32) as u8)));
											v149 = any(&v3);
											if v149 {
												v156 = v140.wrapping_add(1u32);
												if v149 {
													if ((v156 < v90)) {
														(v139, v140) = (v141, v156);
														continue 'l17;
													} else {
														v151 = v141;
														break 'b18;
													}
												} else {
													v151 = v141;
													break 'b18;
												}
											} else {
												v151 = v141;
												break 'b18;
											}
										}
									} else {
										v151 = v91;
										break 'b18;
									}
								}
								v152 = any(&v3);
								if v152 {
									'b29: {
										v164 = i455729f3d00e821b(cx, fp.wrapping_add(5120), v3[0], v3[1], a1, v82, v84);
										v165 = (v164 != 0u32);
										if v165 {
											v168 = (v164 != 4294967295u32);
											v171 = v168;
											break 'b29;
										} else {
											v171 = v165;
											break 'b29;
										}
									}
									if v171 {
										(v90, v91) = (v164, v151);
										continue 'l13;
									} else {
										break 'b14;
									}
								} else {
									break 'b14;
								}
							}
						} else {
							break 'b14;
						}
					}
					v94 = v25.wrapping_add(64u32);
					v95 = (!7u32);
					v97 = (((v94 & v95)) as i32);
					v100 = (((v23.wrapping_add(((v94 as u64))) as u64)) as *const i32).read_unaligned();
					v103 = (v97.wrapping_add(v100.wrapping_mul((8i64 as i32))) as u32);
					v104 = 8u32.wrapping_mul(v31);
					v107 = v23.wrapping_add(((v103.wrapping_add(v104) as u64)));
					v108 = (v52 as u64);
					(((v107 as u64)) as *mut u64).write_unaligned(v108);
					v110 = v25.wrapping_add(72u32);
					v112 = (((v110 & v95)) as i32);
					v115 = (((v23.wrapping_add(((v110 as u64))) as u64)) as *const i32).read_unaligned();
					(((v23.wrapping_add((((((v112.wrapping_add(v115.wrapping_mul((8i64 as i32))) as u32)).wrapping_add(v104)) as u64))) as u64)) as *mut u64).write_unaligned(a2);
					(((v43 as u64)) as *mut u64).write_unaligned(((v44.wrapping_add(1u32) as u64)));
					ide66375f73fed603(cx, fp.wrapping_add(5120), v3[0], v3[1], a0, v70, a2);
					(((v34 as u64)) as *mut u64).write_unaligned(v108);
					(((v30 as u64)) as *mut u64).write_unaligned(((v31.wrapping_add(1u32) as u64)));
					v88 = v70;
					break 'b3;
				}
			}
		}
	}
	return v88;
}

/// `po_subset`, called.
pub(super) unsafe extern "C" fn i8c8d6de8c549bcd7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v21: R<2>;
	let mut v22: u32;
	let mut v23: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v36: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v45: R<2>;
	let mut v48: u32;
	'b4: {
		v2 = k;
		v10 = (l64(a0)[first(&v2) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v2, v12);
		v14 = any(&v13);
		if v14 {
			(v21, v22, v23) = (v2, 0u32, splat(0u32 as u32));
			'l3: loop {
				v24 = any(&v21);
				if v24 {
					v27 = clt_r(splat(v22 as u32), a2);
					v28 = and_r(v21, v27);
					v29 = any(&v28);
					if v29 {
						v36 = lda_u8(add64(a0, cat_w(add_r(add_r(a1, splat(114688u32 as u32)), splat(v22 as u32)), R([vdupq_n_u32(0); 2]))), v28);
						v41 = ne64(and_r(shrv64(a3, and_r(lo::<2, 4>(cat_w(v36, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64));
						v42 = and_r(v28, v41);
						v45 = bsl_r(v42, orr_r(v23, splat(1u32.wrapping_shl(v22 as u32) as u32)), v23);
						if v29 {
							v48 = v22.wrapping_add(1u32);
							(v21, v22, v23) = (v28, v48, v45);
							continue 'l3;
						} else {
							v19 = v45;
							break 'b4;
						}
					} else {
						v19 = v23;
						break 'b4;
					}
				} else {
					v19 = v23;
					break 'b4;
				}
			}
		} else {
			v17 = i1657290d854ea9ef(cx, fp.wrapping_add(0), v2[0], v2[1], v10, a1[0], a1[1], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
			v19 = v17;
			break 'b4;
		}
	}
	return v19;
}

/// `k0_term`, called.
pub(super) unsafe extern "C" fn i8cb08b4cca8d836c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v17: u32;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v41: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v61: R<4>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<2>;
	let mut v52: R<2>;
	let mut v77: R<2>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<2>;
	let mut v80: bool;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v83: R<4>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v87: R<2>;
	let mut v99: R<4>;
	let mut v148: u64;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v109: bool;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v124: R<4>;
	let mut v136: R<4>;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v17 = 0u32;
		v26 = iad1b04ef3790dc38(cx, fp.wrapping_add(3072), v2[0], v2[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = lda_u64(add64(a0, splat64(176u64 as u64)), v30);
			v36 = cat_w(a2, R([vdupq_n_u32(0); 2]));
			v37 = ib901be0e6c84ae90(cx, fp.wrapping_add(2048), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1]);
			{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v30[0], v30[1], a1[0], a1[1], a1[2], a1[3], 3u32, v35[0], v35[1], v35[2], v35[3], v36[0], v36[1], v36[2], v36[3], v37[0], v37[1], v37[2], v37[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b8: {
		v41 = any(&v31);
		if v41 {
			'b11: {
				v44 = ceq_r(v27, splat(46u32 as u32));
				v45 = and_r(v31, v44);
				v46 = bic_r(v31, v44);
				v47 = any(&v45);
				if v47 {
					'b12: {
						v55 = add64(a0, splat64(16u64 as u64));
						v56 = lda_u64(v55, v45);
						v61 = add64(cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
						v63 = lda_u32_o(add64(v56, v61), v45);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							sta_u32(a3, v66, a2);
							(v77, v78) = (v66, 0u32);
							break 'b12;
						} else {
							(v77, v78) = (v7, v17);
							break 'b12;
						}
					}
					v79 = bic_r(v45, v77);
					v80 = any(&v79);
					if v80 {
						v83 = lda_u64(add64(a0, splat64(176u64 as u64)), v79);
						v84 = cat_w(a2, R([vdupq_n_u32(0); 2]));
						v85 = lda_u64(v55, v79);
						v87 = lda_u32_o(add64(v85, v61), v79);
						{ let c0: R<4> = cat_w(v87, R([vdupq_n_u32(0); 2])); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); let c3: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v79[0], v79[1], a1[0], a1[1], a1[2], a1[3], 4u32, v83[0], v83[1], v83[2], v83[3], v84[0], v84[1], v84[2], v84[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3]) };
						(v70, v71) = (v78, v77);
						break 'b11;
					} else {
						(v70, v71) = (v78, v77);
						break 'b11;
					}
				} else {
					(v70, v71) = (v17, v7);
					break 'b11;
				}
			}
			v72 = any(&v46);
			if v72 {
				'b21: {
					v93 = ceq_r(v27, splat(44u32 as u32));
					v94 = and_r(v46, v93);
					v95 = bic_r(v46, v93);
					v96 = any(&v94);
					if v96 {
						'b22: {
							v99 = fla((fp as u64).wrapping_add(1280), 4);
							v148 = (fp as u64).wrapping_add(1280);
							v100 = i9cf17bbe0c6adeba(cx, fp.wrapping_add(2048), v94[0], v94[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 2]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								sta_u32(a3, v103, a2);
								v112 = bsl_r(v103, splat(1u32 as u32), splat(v70 as u32));
								v113 = orr_r(v71, v103);
								(v116, v117) = (v113, v112);
								break 'b22;
							} else {
								(v116, v117) = (v71, splat(v70 as u32));
								break 'b22;
							}
						}
						v118 = bic_r(v94, v116);
						v119 = any(&v118);
						if v119 {
							v122 = lda_u64(add64(a0, splat64(176u64 as u64)), v118);
							v123 = cat_w(a2, R([vdupq_n_u32(0); 2]));
							v124 = { let lo: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(4 * r)))); let hi: R<2> = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(4 * r)))); R::<4>(core::array::from_fn(|r| if r < 2 { lo.0[r] } else { hi.0[r - 2] })) };
							{ let c0: R<4> = splat64((0i64 as i64) as u64); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v118[0], v118[1], a1[0], a1[1], a1[2], a1[3], 5u32, v122[0], v122[1], v122[2], v122[3], v123[0], v123[1], v123[2], v123[3], v124[0], v124[1], v124[2], v124[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3]) };
							(v107, v108) = (v117, v116);
							break 'b21;
						} else {
							(v107, v108) = (v117, v116);
							break 'b21;
						}
					} else {
						(v107, v108) = (splat(v70 as u32), v71);
						break 'b21;
					}
				}
				v109 = any(&v95);
				if v109 {
					'b29: {
						v129 = ceq_r(v27, splat(43u32 as u32));
						v130 = and_r(v95, v129);
						v131 = bic_r(v95, v129);
						v132 = any(&v130);
						if v132 {
							v136 = lda_u64(add64(a0, splat64(176u64 as u64)), v130);
							{ let c0: R<4> = cat_w(a2, R([vdupq_n_u32(0); 2])); let c1: R<4> = splat64((0i64 as i64) as u64); let c2: R<4> = splat64((0i64 as i64) as u64); let c3: R<4> = splat64((0i64 as i64) as u64); let c4: R<4> = splat64((0i64 as i64) as u64); ie1ff5c02150dbd3e(cx, fp.wrapping_add(2048), v130[0], v130[1], a1[0], a1[1], a1[2], a1[3], 6u32, v136[0], v136[1], v136[2], v136[3], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], c3[0], c3[1], c3[2], c3[3], c4[0], c4[1], c4[2], c4[3]) };
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						sta_u32(a3, v131, a2);
						v144 = bsl_r(v131, splat(2u32 as u32), v107);
						v145 = orr_r(v108, v131);
						(v50, v51) = (v145, v144);
						break 'b8;
					} else {
						(v50, v51) = (v108, v107);
						break 'b8;
					}
				} else {
					(v50, v51) = (v108, v107);
					break 'b8;
				}
			} else {
				(v50, v51) = (v71, splat(v70 as u32));
				break 'b8;
			}
		} else {
			(v50, v51) = (v7, splat(v17 as u32));
			break 'b8;
		}
	}
	v52 = bic_r(v2, v50);
	return bsl_r(v52, splat(4294967295u32 as u32), v51);
}

/// `ch_insert_patterns`, called.
pub(super) unsafe extern "C" fn i8cd80ca84c2c03d5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v8: R<2>;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v50: R<2>;
	let mut v36: u32;
	let mut v38: u64;
	let mut v39: u32;
	let mut v43: u32;
	let mut v47: u32;
	let mut v54: R<2>;
	let mut v58: bool;
	let mut v55: bool;
	let mut v60: bool;
	let mut v61: u32;
	let mut v66: u32;
	let mut v70: u32;
	let mut v391: u32;
	let mut v73: u32;
	let mut v74: R<2>;
	let mut v80: u32;
	let mut v84: u32;
	let mut v85: u32;
	let mut v94: u32;
	let mut v92: R<2>;
	let mut v383: u32;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v110: u32;
	let mut v114: u32;
	let mut v117: u64;
	let mut v118: u32;
	let mut v122: u32;
	let mut v126: u32;
	let mut v134: u32;
	let mut v155: R<2>;
	let mut v138: R<4>;
	let mut v142: u32;
	let mut v144: R<4>;
	let mut v145: u32;
	let mut v151: R<4>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v251: R<4>;
	let mut v252: R<4>;
	let mut v253: R<4>;
	let mut v254: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v264: u32;
	let mut v265: R<2>;
	let mut v162: R<2>;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: bool;
	let mut v267: bool;
	let mut v270: bool;
	let mut v169: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: bool;
	let mut v375: u32;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: u32;
	let mut v187: u32;
	let mut v188: u32;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: bool;
	let mut v197: R<2>;
	let mut v272: bool;
	let mut v275: bool;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: R<2>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: u32;
	let mut v222: u32;
	let mut v223: bool;
	let mut v224: R<2>;
	let mut v227: R<2>;
	let mut v198: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: bool;
	let mut v228: R<2>;
	let mut v229: R<2>;
	let mut v231: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v278: bool;
	let mut v281: bool;
	let mut v246: R<2>;
	let mut v283: bool;
	let mut v286: R<2>;
	let mut v292: R<2>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v289: bool;
	let mut v295: R<2>;
	let mut v298: u32;
	let mut v299: bool;
	let mut v300: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v307: R<2>;
	let mut v320: u32;
	let mut v309: u32;
	let mut v310: u32;
	let mut v317: u32;
	let mut v369: R<2>;
	let mut v373: u32;
	let mut v329: u32;
	let mut v339: u32;
	let mut v363: bool;
	let mut v341: u32;
	let mut v366: R<2>;
	'b4: {
		v4 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v26 = (((a0.wrapping_add(516u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a0.wrapping_add(512u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(520u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < a1)) {
			(v33, v34) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v36 = 2560u32.wrapping_add(24u32.wrapping_mul(v33));
					v38 = a0.wrapping_add(((v36 as u64)));
					v39 = (((v38 as u64)) as *const u32).read_unaligned();
					v43 = (((a0.wrapping_add(((v36.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((a0.wrapping_add(((v36.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v47 != 0u32)) {
						v54 = v34;
						break 'b7;
					} else {
						v58 = any(&v4);
						if v58 {
							v60 = i03c2738628359660(cx, fp.wrapping_add(8192), v4[0], v4[1], a0, a1, v30, v33);
							v61 = (((v38 as u64)) as *const u32).read_unaligned();
							v66 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v61)) as u64))) as u64)) as *const u32).read_unaligned();
							v70 = (((a0.wrapping_add(((v66.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							if v58 {
								if ((0u32 < v43)) {
									(v73, v74) = (0u32, v34);
									'l20: loop {
										'b26: {
											'b25: {
												v80 = (((a0.wrapping_add(((v30.wrapping_add(4u32.wrapping_mul(v39.wrapping_add(v73))) as u64))) as u64)) as *const u32).read_unaligned();
												v84 = (((a0.wrapping_add(((v80.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
												v85 = v80.wrapping_add(48u32);
												if v60 {
													v94 = ib58ca4aea9fee2e8(cx, fp.wrapping_add(8192), v4[0], v4[1], a0, v80);
													if ((v94 == 3u32)) {
														v92 = v74;
														break 'b26;
													} else {
														break 'b25;
													}
												} else {
													break 'b25;
												}
											}
											if v58 {
												i4977615c51211fc7(cx, fp.wrapping_add(8192), v4[0], v4[1], a0, a1, v30, v70, v80);
												ie5ddcd91281e4523(cx, fp.wrapping_add(8192), v4[0], v4[1], a0, v80);
												if v58 {
													if ((0u32 < v84)) {
														(v105, v106, v107) = (v85, v74, 0u32);
														'l39: loop {
															'b44: {
																v110 = (((a0.wrapping_add(((v105 as u64))) as u64)) as *const u32).read_unaligned();
																v114 = (((a0.wrapping_add(((v105.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v117 = a0.wrapping_add(((v105.wrapping_add(8u32) as u64)));
																v118 = (((v117 as u64)) as *const u32).read_unaligned();
																v122 = (((a0.wrapping_add(((v105.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v126 = (((a0.wrapping_add(((v105.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
																if ((v110 == 2u32)) {
																	v134 = (v122 & 33423360u32);
																	if ((v134 != 0u32)) {
																		v138 = fla((fp as u64).wrapping_add(5632), 4);
																		v142 = (((a0.wrapping_add(((v105.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																		stj_u32(v4, splat(v142 as u32), |j| (((fp as u64).wrapping_add(5632)).wrapping_add(j as u64 * 4)) as *mut u8);
																		v144 = fla((fp as u64).wrapping_add(5888), 4);
																		v145 = (((v117 as u64)) as *const u32).read_unaligned();
																		stj_u32(v4, splat(v105.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v145)))) as u32), |j| (((fp as u64).wrapping_add(5888)).wrapping_add(j as u64 * 4)) as *mut u8);
																		v151 = fla((fp as u64).wrapping_add(6144), 4);
																		stj_u32(v4, splat(0u32 as u32), |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 4)) as *mut u8);
																		(v157, v158, v159) = (v4, v106, v8);
																		'l45: loop {
																			v160 = any(&v157);
																			if v160 {
																				v162 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6144)) as *const u32).add(4 * r))));
																				v164 = clt_r(v162, splat(8u32 as u32));
																				v165 = and_r(v157, v164);
																				v166 = any(&v165);
																				if v166 {
																					'b66: {
																						v169 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6144)) as *const u32).add(4 * r))));
																						v174 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(splat(v122 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(splat(17u32 as u32), v169).0[r], vdupq_n_u32(31))))))), splat(1u32 as u32)), splat(0u32 as u32));
																						v175 = and_r(v165, v174);
																						v176 = any(&v175);
																						if v176 {
																							'b70: {
																								v179 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(5888)) as *const u32).add(4 * r))));
																								v180 = add_r(v179, splat(28u32 as u32));
																								v183 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v175, v180), 1);
																								v184 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(5888)) as *const u32).add(4 * r))));
																								v185 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(5632)) as *const u32).add(4 * r))));
																								v186 = (((fp as u64).wrapping_add(5888).wrapping_add(first(&v175) as u64 * 4)) as *const u32).read_unaligned();
																								v187 = (((fp as u64).wrapping_add(5632).wrapping_add(first(&v175) as u64 * 4)) as *const u32).read_unaligned();
																								v188 = i0c6f143c30c4dfdc(cx, fp.wrapping_add(8192), v175[0], v175[1], a0, v186, v187, 1u32);
																								v190 = and_r(v183, splat(((!v188)) as u32));
																								v191 = cne_r(v190, splat(0u32 as u32));
																								v192 = v191;
																								v193 = and_r(v175, v192);
																								v194 = any(&v193);
																								if v194 {
																									v209 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(5888)) as *const u32).add(4 * r))));
																									v210 = add_r(v209, splat(4u32 as u32));
																									v213 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v193, v210), 1);
																									v214 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(5888)) as *const u32).add(4 * r))));
																									v215 = add_r(v214, splat(8u32 as u32));
																									v218 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v193, v215), 1);
																									v220 = orr_r(v218, R(core::array::from_fn(|r| vshlq_u32(v190.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32))))));
																									v221 = (words2(v213)[first(&v193) & 7] as u32);
																									v222 = (words2(v220)[first(&v193) & 7] as u32);
																									v223 = i30819898acc6f0ee(cx, fp.wrapping_add(8192), v193[0], v193[1], a0, v26, v28, v221, v222);
																									v224 = bsl_r(v193, splat(if v223 { u32::MAX } else { 0 }), v191);
																									v227 = v224;
																									break 'b70;
																								} else {
																									v227 = v191;
																									break 'b70;
																								}
																							}
																							v228 = v227;
																							v229 = and_r(v175, v228);
																							v231 = bsl_r(v229, add_r(v158, splat(1u32 as u32)), v158);
																							v197 = v231;
																							break 'b66;
																						} else {
																							v197 = v158;
																							break 'b66;
																						}
																					}
																					'b75: {
																						v198 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6144)) as *const u32).add(4 * r))));
																						v203 = ceq_r(R(core::array::from_fn(|r| vshlq_u32(splat(v134 as u32).0[r], vnegq_s32(vreinterpretq_s32_u32(vandq_u32(add_r(add_r(splat(17u32 as u32), v198), splat(1u32 as u32)).0[r], vdupq_n_u32(31))))))), splat(0u32 as u32));
																						v204 = and_r(v165, v203);
																						v205 = orr_r(v159, v204);
																						v206 = bic_r(v165, v205);
																						v207 = any(&v206);
																						if v207 {
																							v233 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(5888)) as *const u32).add(4 * r))));
																							v234 = add_r(v233, splat(8u32 as u32));
																							v237 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v206, v234), 1);
																							stj_u32(v206, add_r(v233, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v237)))), |j| (((fp as u64).wrapping_add(5888)).wrapping_add(j as u64 * 4)) as *mut u8);
																							break 'b75;
																						} else {
																							break 'b75;
																						}
																					}
																					if v207 {
																						v246 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6144)) as *const u32).add(4 * r))));
																						stj_u32(v206, add_r(v246, splat(1u32 as u32)), |j| (((fp as u64).wrapping_add(6144)).wrapping_add(j as u64 * 4)) as *mut u8);
																						(v157, v158, v159) = (v206, v197, v205);
																						continue 'l45;
																					} else {
																						v155 = v197;
																						break 'b44;
																					}
																				} else {
																					v155 = v158;
																					break 'b44;
																				}
																			} else {
																				v155 = v158;
																				break 'b44;
																			}
																		}
																	} else {
																		v155 = v106;
																		break 'b44;
																	}
																} else {
																	v155 = v106;
																	break 'b44;
																}
															}
															'b52: {
																if v58 {
																	'b55: {
																		v251 = fla((fp as u64).wrapping_add(5632), 4);
																		v252 = fla((fp as u64).wrapping_add(5888), 4);
																		v253 = fla((fp as u64).wrapping_add(6144), 4);
																		v254 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v105 as u32); i1df948e775212884(cx, fp.wrapping_add(8192), v4[0], v4[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], v251[0], v251[1], v251[2], v251[3], v252[0], v252[1], v252[2], v252[3], v253[0], v253[1], v253[2], v253[3]) };
																		v255 = v254;
																		v256 = and_r(v4, v255);
																		v257 = bic_r(v4, v255);
																		v258 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(6144)) as *const u32).add(4 * r))));
																		v260 = bsl_r(v257, splat(0u32 as u32), add_r(v258, splat(1u32 as u32)));
																		v261 = (v110 != 5u32);
																		if v261 {
																			v267 = (v110 != 7u32);
																			v270 = v267;
																			break 'b55;
																		} else {
																			v270 = v261;
																			break 'b55;
																		}
																	}
																	'b67: {
																		if v270 {
																			v272 = (v110 != 9u32);
																			v275 = v272;
																			break 'b67;
																		} else {
																			v275 = v270;
																			break 'b67;
																		}
																	}
																	'b76: {
																		if v275 {
																			v278 = (((v122 & 255u32)) == 255u32);
																			v281 = v278;
																			break 'b76;
																		} else {
																			v281 = v275;
																			break 'b76;
																		}
																	}
																	'b83: {
																		if v281 {
																			v283 = (v126 != 0u32);
																			if v283 {
																				v286 = splat(if v283 { u32::MAX } else { 0 });
																				break 'b83;
																			} else {
																				v292 = cne_r(v260, splat(0u32 as u32));
																				v286 = v292;
																				break 'b83;
																			}
																		} else {
																			v286 = splat(if v281 { u32::MAX } else { 0 });
																			break 'b83;
																		}
																	}
																	'b86: {
																		v287 = v286;
																		v288 = and_r(v4, v287);
																		v289 = any(&v288);
																		if v289 {
																			v295 = orr_r(splat(v118 as u32), R(core::array::from_fn(|r| vshlq_u32(v260.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32))))));
																			v298 = (words2(orr_r(v295, splat(v126.wrapping_shl(16u32 as u32) as u32)))[first(&v288) & 7] as u32);
																			v299 = i30819898acc6f0ee(cx, fp.wrapping_add(8192), v288[0], v288[1], a0, v26, v28, v114, v298);
																			v300 = bsl_r(v288, splat(if v299 { u32::MAX } else { 0 }), v286);
																			v303 = v300;
																			break 'b86;
																		} else {
																			v303 = v286;
																			break 'b86;
																		}
																	}
																	'b91: {
																		v304 = v303;
																		v305 = and_r(v4, v304);
																		v307 = bsl_r(v305, add_r(v155, splat(1u32 as u32)), v155);
																		if v58 {
																			if ((0u32 < v118)) {
																				(v309, v310) = (0u32, 0u32);
																				'l92: loop {
																					'b105: {
																						'b100: {
																							v317 = (((a0.wrapping_add(((v105.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v309)))) as u64))) as u64)) as *const u32).read_unaligned();
																							if ((v317 == 1u32)) {
																								break 'b100;
																							} else {
																								if ((v317 == 4u32)) {
																									break 'b100;
																								} else {
																									if ((v317 == 5u32)) {
																										break 'b100;
																									} else {
																										v339 = v310;
																										break 'b105;
																									}
																								}
																							}
																						}
																						v329 = (v310 | 1u32.wrapping_shl(v309 as u32));
																						v339 = v329;
																						break 'b105;
																					}
																					if v58 {
																						v341 = v309.wrapping_add(1u32);
																						if v58 {
																							if ((v341 < v118)) {
																								(v309, v310) = (v341, v339);
																								continue 'l92;
																							} else {
																								v320 = v339;
																								break 'b91;
																							}
																						} else {
																							v320 = v339;
																							break 'b91;
																						}
																					} else {
																						v320 = v339;
																						break 'b91;
																					}
																				}
																			} else {
																				v320 = 0u32;
																				break 'b91;
																			}
																		} else {
																			v320 = 0u32;
																			break 'b91;
																		}
																	}
																	'b99: {
																		if ((v110 == 1u32)) {
																			if ((((v122.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
																				if ((((v122 & 255u32)) == 255u32)) {
																					if ((v320 != 0u32)) {
																						v363 = i30819898acc6f0ee(cx, fp.wrapping_add(8192), v4[0], v4[1], a0, v26, v28, v114, ((v118 | v320.wrapping_shl(16u32 as u32))));
																						if v363 {
																							v366 = add_r(v307, splat(1u32 as u32));
																							v369 = v366;
																							break 'b99;
																						} else {
																							v369 = v307;
																							break 'b99;
																						}
																					} else {
																						v369 = v307;
																						break 'b99;
																					}
																				} else {
																					v369 = v307;
																					break 'b99;
																				}
																			} else {
																				v369 = v307;
																				break 'b99;
																			}
																		} else {
																			v369 = v307;
																			break 'b99;
																		}
																	}
																	v373 = v105.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v118))));
																	(v264, v265) = (v373, v369);
																	break 'b52;
																} else {
																	(v264, v265) = (v105, v155);
																	break 'b52;
																}
															}
															if v58 {
																v375 = v107.wrapping_add(1u32);
																if v58 {
																	if ((v375 < v84)) {
																		(v105, v106, v107) = (v264, v265, v375);
																		continue 'l39;
																	} else {
																		v92 = v265;
																		break 'b26;
																	}
																} else {
																	v92 = v265;
																	break 'b26;
																}
															} else {
																v92 = v265;
																break 'b26;
															}
														}
													} else {
														v92 = v74;
														break 'b26;
													}
												} else {
													v92 = v74;
													break 'b26;
												}
											} else {
												v92 = v74;
												break 'b26;
											}
										}
										if v58 {
											v383 = v73.wrapping_add(1u32);
											if v58 {
												if ((v383 < v43)) {
													(v73, v74) = (v383, v92);
													continue 'l20;
												} else {
													v54 = v92;
													break 'b7;
												}
											} else {
												v54 = v92;
												break 'b7;
											}
										} else {
											v54 = v92;
											break 'b7;
										}
									}
								} else {
									v54 = v34;
									break 'b7;
								}
							} else {
								v54 = v34;
								break 'b7;
							}
						} else {
							v54 = v34;
							break 'b7;
						}
					}
				}
				v55 = any(&v4);
				if v55 {
					v391 = v33.wrapping_add(1u32);
					if v55 {
						if ((v391 < a1)) {
							(v33, v34) = (v391, v54);
							continue 'l3;
						} else {
							v50 = v54;
							break 'b4;
						}
					} else {
						v50 = v54;
						break 'b4;
					}
				} else {
					v50 = v54;
					break 'b4;
				}
			}
		} else {
			v50 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v50;
}

/// `consolidate_enckeys_items_n`, called.
pub(super) unsafe extern "C" fn i8d0ab7cb82bb1779(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v13: u64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v20: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u64;
	let mut v51: u32;
	let mut v58: u32;
	let mut v56: u32;
	'b3: {
		v3 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		ia0a211cf326833a8(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, a1, a2, true);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v14 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		i9bfe04c43c9cc5c3(cx, fp.wrapping_add(32768), v3[0], v3[1], v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		core::ptr::copy((v25 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v30);
		v33 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v34 = ifb64803d849ff25c(cx, fp.wrapping_add(32768), v3[0], v3[1], a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ieb1dad3b55a1a739(cx, fp.wrapping_add(32768), v3[0], v3[1], v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
		v47 = (((v40.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v49 = (((v35 as u64)) as *const u64).read_unaligned();
		v51 = (((v49.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v51 != 0u32)) {
			v58 = 0u32;
			break 'b3;
		} else {
			v56 = 2u32.wrapping_mul(v45).wrapping_mul(v47);
			v58 = v56;
			break 'b3;
		}
	}
	return v58;
}

/// `ukl_tg_exclusive_max`, called.
pub(super) unsafe extern "C" fn i8d0c4def8fe0c05e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v44: u32;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v61: u32;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v76: R<2>;
	let mut v77: u32;
	let mut v67: u32;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v94: u32;
	let mut v96: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v12 = a2.checked_div(8u32).unwrap_or(0);
	(v14, v15) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v16 = { let v = words2(v14); let l = words2(splat(v15 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v17 = iota(cx.lid0 % 32);
			v19 = cge_r(v17, splat(v15 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, v14, v16);
			v22 = cge_r(v10, splat(v15 as u32));
			v25 = and_r(v22, cgt_r(v21, v14));
			v26 = and_r(v1, v25);
			v27 = bsl_r(v26, v21, v14);
			v28 = any(&v1);
			if v28 {
				v44 = v15.wrapping_shl(1u32 as u32);
				if v28 {
					if ((v44 < 8u32)) {
						(v14, v15) = (v27, v44);
						continue 'l1;
					} else {
						break 'b6;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b11: {
			v30 = { let v = words2(v27); let l = words2(splat(1u32 as u32)); let b = bits(&v1); let f = |j: usize| { let s = ((j as u32).wrapping_sub(l[j]) as usize) % 32; if l[j] <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; regs2(core::array::from_fn(f)) };
			v32 = cge_r(v17, splat(1u32 as u32));
			v33 = bic_r(v1, v32);
			v34 = bsl_r(v33, v27, v30);
			v36 = ceq_r(v10, splat(0u32 as u32));
			v37 = and_r(v1, v36);
			v38 = bsl_r(v37, splat(0u32 as u32), v34);
			v40 = ceq_r(v10, splat(7u32 as u32));
			v41 = and_r(v1, v40);
			v42 = any(&v41);
			if v42 {
				stg_u32_o((0u64.wrapping_add((a3 as u64))) as *mut u8, v11, 4, v41, v27);
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v12)) {
				(v61, v62, v63) = (0u32, splat(0u32 as u32), 0u32);
				'l14: loop {
					'b18: {
						v67 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
						v68 = clt_r(splat(v61 as u32), v11);
						v71 = and_r(v68, cgt_r(splat(v67 as u32), v62));
						v72 = and_r(v1, v71);
						v73 = bsl_r(v72, splat(v67 as u32), v62);
						if ((v67 > v63)) {
							v94 = v67;
							break 'b18;
						} else {
							v94 = v63;
							break 'b18;
						}
					}
					if v28 {
						v96 = v61.wrapping_add(1u32);
						if v28 {
							if ((v96 < v12)) {
								(v61, v62, v63) = (v96, v73, v94);
								continue 'l14;
							} else {
								(v76, v77) = (v73, v94);
								break 'b15;
							}
						} else {
							(v76, v77) = (v73, v94);
							break 'b15;
						}
					} else {
						(v76, v77) = (v73, v94);
						break 'b15;
					}
				}
			} else {
				(v76, v77) = (splat(0u32 as u32), 0u32);
				break 'b15;
			}
		}
		v79 = fla((fp as u64).wrapping_add(2816), 4);
		v81 = cgt_r(v76, v38);
		v82 = bic_r(v1, v81);
		{ let v = bsl_r(v82, v38, v76); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2816)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v85 = fla((fp as u64).wrapping_add(2944), 4);
		{ let v = splat(v77 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2944)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v87 = fla((fp as u64).wrapping_add(3584), 4);
		cpyw((fp as u64).wrapping_add(3584), (fp as u64).wrapping_add(2816), &v1, 8);
		return ;
	}
}

/// `merge_ranges`'s chunk of every lane.
pub(super) unsafe fn i8d0fad6173be8572(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i6a022643bc008451(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `phase_gone`, called.
pub(super) unsafe extern "C" fn i8d48c3fd8700e782(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v49: R<4>;
	let mut v53: R<4>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v70: R<4>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v88: R<2>;
	'b3: {
		v2 = k;
		v16 = lda_u64(a1, v2);
		v17 = lda_u64(a1, v2);
		v19 = lda_u32(add64(a1, splat64(16u64 as u64)), v2);
		v21 = lda_u32(add64(a1, splat64(20u64 as u64)), v2);
		v23 = lda_u32_o(add64(v17, splat64(28u64 as u64)), v2);
		v25 = cne_r(v23, splat(0u32 as u32));
		v26 = bic_r(v2, v25);
		v27 = bsl_r(v26, v19, v21);
		v32 = lda_u32_o(add64(v16, cat_w(add_r(v27, mul_r(splat(4u32 as u32), a3)), R([vdupq_n_u32(0); 2]))), v2);
		v33 = lda_u64(a1, v2);
		v35 = lda_u32(add64(a1, splat64(24u64 as u64)), v2);
		v36 = mul_r(splat(4u32 as u32), v32);
		v40 = lda_u32_o(add64(v33, cat_w(add_r(v35, v36), R([vdupq_n_u32(0); 2]))), v2);
		v41 = fla((fp as u64).wrapping_add(10496), 4);
		v42 = (l64(a1)[first(&v2) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			i1a181726af8c35b2(cx, fp.wrapping_add(12288), v2[0], v2[1], a1[0], a1[1], a1[2], a1[3], v40[0], v40[1]);
			v49 = fla((fp as u64).wrapping_add(15360), 4);
			cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		} else {
			i543bca6e5128b3d5(cx, fp.wrapping_add(12288), v2[0], v2[1], v42, v40[0], v40[1]);
			v53 = fla((fp as u64).wrapping_add(15360), 4);
			cpyw((fp as u64).wrapping_add(10496), (fp as u64).wrapping_add(15360), &v2, 24);
			break 'b3;
		}
	}
	v57 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v59 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(512u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v61 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(10496).wrapping_add(640u64)).wrapping_add(0) as *const u32).add(4 * r))));
	v62 = sub_r(a3, v57);
	v64 = cge_r(v62, v59);
	v65 = and_r(v2, v64);
	v66 = bic_r(v2, v65);
	v67 = any(&v66);
	if v67 {
		v69 = add64(a2, splat64(352u64 as u64));
		v70 = lda_u64(v69, v66);
		v71 = lo::<2, 4>(v70);
		v72 = add_r(v61, v62);
		v73 = i7644438c9f27125c(cx, fp.wrapping_add(12288), v66[0], v66[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v57[0], v57[1]);
		v74 = add_r(v71, splat(40u32 as u32));
		v76 = ia9544e579b878e15(cx, fp.wrapping_add(14336), v66[0], v66[1], a2[0], a2[1], a2[2], a2[3], v74[0], v74[1], v72[0], v72[1], 0u32, v73[0], v73[1], v73[2], v73[3]);
		v77 = lda_u64(v69, v66);
		v78 = lo::<2, 4>(v77);
		v79 = lda_u64(a1, v66);
		v81 = lda_u32(add64(a1, splat64(44u64 as u64)), v66);
		v85 = lda_u32_o(add64(v79, cat_w(add_r(v81, v36), R([vdupq_n_u32(0); 2]))), v66);
		v86 = add_r(v78, splat(40u32 as u32));
		v88 = { let c0: R<4> = cat_w(v85, R([vdupq_n_u32(0); 2])); ia9544e579b878e15(cx, fp.wrapping_add(14336), v66[0], v66[1], a2[0], a2[1], a2[2], a2[3], v86[0], v86[1], v72[0], v72[1], 1u32, c0[0], c0[1], c0[2], c0[3]) };
		return ;
	} else {
		return ;
	}
}

/// `wave_head_scan`'s chunk of every lane.
pub(super) unsafe fn i8dabe7cec9f49542(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i491d7260f7aa8ce2(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `delta_work`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i8de33ad058794304(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v24: R<2>;
	let mut v50: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v56: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v62: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v74: u64;
	let mut v76: u64;
	let mut v78: u64;
	let mut v80: u64;
	let mut v82: u64;
	let mut v84: u64;
	let mut v86: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v92: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v98: u64;
	let mut v114: u64;
	let mut v102: u32;
	let mut v106: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v109: u64;
	let mut v117: u32;
	let mut v119: u64;
	let mut v124: u64;
	let mut v121: u32;
	let mut v125: u64;
	let mut v129: u64;
	let mut v132: u64;
	let mut v133: u32;
	let mut v134: u64;
	let mut v140: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v148: u64;
	let mut v149: u32;
	let mut v150: u64;
	let mut v156: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v166: u64;
	let mut v172: u32;
	let mut v174: u64;
	let mut v176: u32;
	let mut v180: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v188: u32;
	let mut v190: u64;
	let mut v192: u32;
	let mut v196: u64;
	let mut v197: u32;
	let mut v198: u64;
	let mut v204: u32;
	let mut v206: u64;
	let mut v208: u32;
	let mut v212: u64;
	let mut v213: u32;
	let mut v214: u64;
	let mut v220: u32;
	let mut v222: u64;
	let mut v224: u32;
	let mut v228: u64;
	let mut v229: u32;
	let mut v230: u64;
	let mut v236: u32;
	let mut v238: u64;
	let mut v240: u32;
	let mut v244: u64;
	let mut v245: u32;
	let mut v246: u64;
	let mut v252: u32;
	let mut v254: u64;
	let mut v256: u32;
	let mut v260: u64;
	let mut v261: u32;
	let mut v262: u64;
	let mut v268: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v276: u64;
	let mut v277: u32;
	let mut v278: u64;
	let mut v284: u32;
	let mut v286: u64;
	let mut v288: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v300: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: u64;
	let mut v309: u32;
	let mut v310: u64;
	let mut v316: u32;
	let mut v318: u64;
	let mut v320: u32;
	let mut v324: u64;
	let mut v325: u32;
	let mut v326: u64;
	let mut v332: u32;
	let mut v334: u64;
	let mut v336: u32;
	let mut v340: u64;
	let mut v341: u32;
	let mut v342: u64;
	let mut v348: u32;
	let mut v350: u64;
	let mut v352: u32;
	let mut v356: u64;
	let mut v357: u32;
	let mut v358: u64;
	let mut v364: u32;
	let mut v366: u64;
	let mut v368: u32;
	let mut v372: u64;
	let mut v373: u32;
	let mut v374: u64;
	let mut v380: u32;
	let mut v382: u64;
	let mut v384: u32;
	let mut v388: u64;
	let mut v389: u32;
	let mut v390: u64;
	let mut v396: u32;
	let mut v398: u64;
	let mut v400: u32;
	let mut v404: u64;
	let mut v405: u32;
	let mut v406: u64;
	let mut v412: u32;
	let mut v414: u64;
	let mut v416: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v428: u32;
	let mut v430: u64;
	'b3: {
		v24 = k;
		v50 = (((a0 as u64)) as *const u64).read_unaligned();
		v52 = (((a0.wrapping_add(168u64) as u64)) as *const u64).read_unaligned();
		v54 = (((a0.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		v56 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v58 = (((a0.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		v60 = (((a0.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
		v62 = (((a0.wrapping_add(40u64) as u64)) as *const u64).read_unaligned();
		v64 = (((a0.wrapping_add(48u64) as u64)) as *const u64).read_unaligned();
		v66 = (((a0.wrapping_add(56u64) as u64)) as *const u64).read_unaligned();
		v68 = (((a0.wrapping_add(64u64) as u64)) as *const u64).read_unaligned();
		v70 = (((a0.wrapping_add(72u64) as u64)) as *const u64).read_unaligned();
		v72 = (((a0.wrapping_add(80u64) as u64)) as *const u64).read_unaligned();
		v74 = (((a0.wrapping_add(88u64) as u64)) as *const u64).read_unaligned();
		v76 = (((a0.wrapping_add(96u64) as u64)) as *const u64).read_unaligned();
		v78 = (((a0.wrapping_add(104u64) as u64)) as *const u64).read_unaligned();
		v80 = (((a0.wrapping_add(112u64) as u64)) as *const u64).read_unaligned();
		v82 = (((a0.wrapping_add(120u64) as u64)) as *const u64).read_unaligned();
		v84 = (((a0.wrapping_add(128u64) as u64)) as *const u64).read_unaligned();
		v86 = (((a0.wrapping_add(136u64) as u64)) as *const u64).read_unaligned();
		v88 = (((a0.wrapping_add(144u64) as u64)) as *const u64).read_unaligned();
		v90 = (((a0.wrapping_add(152u64) as u64)) as *const u64).read_unaligned();
		v92 = (((a0.wrapping_add(160u64) as u64)) as *const u64).read_unaligned();
		v93 = (((v50 as u64)) as *const u64).read_unaligned();
		v94 = v50.wrapping_add(8u64);
		v98 = v94.wrapping_add((((v93.wrapping_sub(1u64) as u64)).wrapping_mul(32u64)));
		if ((v93 == 0u64)) {
			v114 = 0u64;
			break 'b3;
		} else {
			v102 = (((v98 as u64)) as *const u32).read_unaligned();
			if ((v102 != 4294967295u32)) {
				v114 = 0u64;
				break 'b3;
			} else {
				'b8: {
					v106 = v52.wrapping_add(0u64);
					v107 = (((v106 as u64)) as *const u32).read_unaligned();
					v108 = v98.wrapping_add(16u64);
					v109 = (((v108 as u64)) as *const u64).read_unaligned();
					if ((v107 == ((v109.wrapping_shr(32u64 as u32) as u32)))) {
						v117 = (((v52.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v119 = v54.wrapping_sub(((v117 as u64)));
						v124 = v119;
						break 'b8;
					} else {
						v121 = (((v106 as u64)) as *const u32).read_unaligned();
						if ((v121 == 0u32)) {
							v124 = 0u64;
							break 'b8;
						} else {
							v132 = v52.wrapping_add(8u64);
							v133 = (((v132 as u64)) as *const u32).read_unaligned();
							v134 = (((v108 as u64)) as *const u64).read_unaligned();
							if ((v133 == ((v134.wrapping_shr(32u64 as u32) as u32)))) {
								v140 = (((v52.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								v142 = v56.wrapping_sub(((v140 as u64)));
								v124 = v142;
								break 'b8;
							} else {
								v144 = (((v132 as u64)) as *const u32).read_unaligned();
								if ((v144 == 0u32)) {
									v124 = 0u64;
									break 'b8;
								} else {
									v148 = v52.wrapping_add(16u64);
									v149 = (((v148 as u64)) as *const u32).read_unaligned();
									v150 = (((v108 as u64)) as *const u64).read_unaligned();
									if ((v149 == ((v150.wrapping_shr(32u64 as u32) as u32)))) {
										v156 = (((v52.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
										v158 = v58.wrapping_sub(((v156 as u64)));
										v124 = v158;
										break 'b8;
									} else {
										v160 = (((v148 as u64)) as *const u32).read_unaligned();
										if ((v160 == 0u32)) {
											v124 = 0u64;
											break 'b8;
										} else {
											v164 = v52.wrapping_add(24u64);
											v165 = (((v164 as u64)) as *const u32).read_unaligned();
											v166 = (((v108 as u64)) as *const u64).read_unaligned();
											if ((v165 == ((v166.wrapping_shr(32u64 as u32) as u32)))) {
												v172 = (((v52.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
												v174 = v60.wrapping_sub(((v172 as u64)));
												v124 = v174;
												break 'b8;
											} else {
												v176 = (((v164 as u64)) as *const u32).read_unaligned();
												if ((v176 == 0u32)) {
													v124 = 0u64;
													break 'b8;
												} else {
													v180 = v52.wrapping_add(32u64);
													v181 = (((v180 as u64)) as *const u32).read_unaligned();
													v182 = (((v108 as u64)) as *const u64).read_unaligned();
													if ((v181 == ((v182.wrapping_shr(32u64 as u32) as u32)))) {
														v188 = (((v52.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
														v190 = v62.wrapping_sub(((v188 as u64)));
														v124 = v190;
														break 'b8;
													} else {
														v192 = (((v180 as u64)) as *const u32).read_unaligned();
														if ((v192 == 0u32)) {
															v124 = 0u64;
															break 'b8;
														} else {
															v196 = v52.wrapping_add(40u64);
															v197 = (((v196 as u64)) as *const u32).read_unaligned();
															v198 = (((v108 as u64)) as *const u64).read_unaligned();
															if ((v197 == ((v198.wrapping_shr(32u64 as u32) as u32)))) {
																v204 = (((v52.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
																v206 = v64.wrapping_sub(((v204 as u64)));
																v124 = v206;
																break 'b8;
															} else {
																v208 = (((v196 as u64)) as *const u32).read_unaligned();
																if ((v208 == 0u32)) {
																	v124 = 0u64;
																	break 'b8;
																} else {
																	v212 = v52.wrapping_add(48u64);
																	v213 = (((v212 as u64)) as *const u32).read_unaligned();
																	v214 = (((v108 as u64)) as *const u64).read_unaligned();
																	if ((v213 == ((v214.wrapping_shr(32u64 as u32) as u32)))) {
																		v220 = (((v52.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
																		v222 = v66.wrapping_sub(((v220 as u64)));
																		v124 = v222;
																		break 'b8;
																	} else {
																		v224 = (((v212 as u64)) as *const u32).read_unaligned();
																		if ((v224 == 0u32)) {
																			v124 = 0u64;
																			break 'b8;
																		} else {
																			v228 = v52.wrapping_add(56u64);
																			v229 = (((v228 as u64)) as *const u32).read_unaligned();
																			v230 = (((v108 as u64)) as *const u64).read_unaligned();
																			if ((v229 == ((v230.wrapping_shr(32u64 as u32) as u32)))) {
																				v236 = (((v52.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
																				v238 = v68.wrapping_sub(((v236 as u64)));
																				v124 = v238;
																				break 'b8;
																			} else {
																				v240 = (((v228 as u64)) as *const u32).read_unaligned();
																				if ((v240 == 0u32)) {
																					v124 = 0u64;
																					break 'b8;
																				} else {
																					v244 = v52.wrapping_add(64u64);
																					v245 = (((v244 as u64)) as *const u32).read_unaligned();
																					v246 = (((v108 as u64)) as *const u64).read_unaligned();
																					if ((v245 == ((v246.wrapping_shr(32u64 as u32) as u32)))) {
																						v252 = (((v52.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
																						v254 = v70.wrapping_sub(((v252 as u64)));
																						v124 = v254;
																						break 'b8;
																					} else {
																						v256 = (((v244 as u64)) as *const u32).read_unaligned();
																						if ((v256 == 0u32)) {
																							v124 = 0u64;
																							break 'b8;
																						} else {
																							v260 = v52.wrapping_add(72u64);
																							v261 = (((v260 as u64)) as *const u32).read_unaligned();
																							v262 = (((v108 as u64)) as *const u64).read_unaligned();
																							if ((v261 == ((v262.wrapping_shr(32u64 as u32) as u32)))) {
																								v268 = (((v52.wrapping_add(76u64) as u64)) as *const u32).read_unaligned();
																								v270 = v72.wrapping_sub(((v268 as u64)));
																								v124 = v270;
																								break 'b8;
																							} else {
																								v272 = (((v260 as u64)) as *const u32).read_unaligned();
																								if ((v272 == 0u32)) {
																									v124 = 0u64;
																									break 'b8;
																								} else {
																									v276 = v52.wrapping_add(80u64);
																									v277 = (((v276 as u64)) as *const u32).read_unaligned();
																									v278 = (((v108 as u64)) as *const u64).read_unaligned();
																									if ((v277 == ((v278.wrapping_shr(32u64 as u32) as u32)))) {
																										v284 = (((v52.wrapping_add(84u64) as u64)) as *const u32).read_unaligned();
																										v286 = v74.wrapping_sub(((v284 as u64)));
																										v124 = v286;
																										break 'b8;
																									} else {
																										v288 = (((v276 as u64)) as *const u32).read_unaligned();
																										if ((v288 == 0u32)) {
																											v124 = 0u64;
																											break 'b8;
																										} else {
																											v292 = v52.wrapping_add(88u64);
																											v293 = (((v292 as u64)) as *const u32).read_unaligned();
																											v294 = (((v108 as u64)) as *const u64).read_unaligned();
																											if ((v293 == ((v294.wrapping_shr(32u64 as u32) as u32)))) {
																												v300 = (((v52.wrapping_add(92u64) as u64)) as *const u32).read_unaligned();
																												v302 = v76.wrapping_sub(((v300 as u64)));
																												v124 = v302;
																												break 'b8;
																											} else {
																												v304 = (((v292 as u64)) as *const u32).read_unaligned();
																												if ((v304 == 0u32)) {
																													v124 = 0u64;
																													break 'b8;
																												} else {
																													v308 = v52.wrapping_add(96u64);
																													v309 = (((v308 as u64)) as *const u32).read_unaligned();
																													v310 = (((v108 as u64)) as *const u64).read_unaligned();
																													if ((v309 == ((v310.wrapping_shr(32u64 as u32) as u32)))) {
																														v316 = (((v52.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
																														v318 = v78.wrapping_sub(((v316 as u64)));
																														v124 = v318;
																														break 'b8;
																													} else {
																														v320 = (((v308 as u64)) as *const u32).read_unaligned();
																														if ((v320 == 0u32)) {
																															v124 = 0u64;
																															break 'b8;
																														} else {
																															v324 = v52.wrapping_add(104u64);
																															v325 = (((v324 as u64)) as *const u32).read_unaligned();
																															v326 = (((v108 as u64)) as *const u64).read_unaligned();
																															if ((v325 == ((v326.wrapping_shr(32u64 as u32) as u32)))) {
																																v332 = (((v52.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
																																v334 = v80.wrapping_sub(((v332 as u64)));
																																v124 = v334;
																																break 'b8;
																															} else {
																																v336 = (((v324 as u64)) as *const u32).read_unaligned();
																																if ((v336 == 0u32)) {
																																	v124 = 0u64;
																																	break 'b8;
																																} else {
																																	v340 = v52.wrapping_add(112u64);
																																	v341 = (((v340 as u64)) as *const u32).read_unaligned();
																																	v342 = (((v108 as u64)) as *const u64).read_unaligned();
																																	if ((v341 == ((v342.wrapping_shr(32u64 as u32) as u32)))) {
																																		v348 = (((v52.wrapping_add(116u64) as u64)) as *const u32).read_unaligned();
																																		v350 = v82.wrapping_sub(((v348 as u64)));
																																		v124 = v350;
																																		break 'b8;
																																	} else {
																																		v352 = (((v340 as u64)) as *const u32).read_unaligned();
																																		if ((v352 == 0u32)) {
																																			v124 = 0u64;
																																			break 'b8;
																																		} else {
																																			v356 = v52.wrapping_add(120u64);
																																			v357 = (((v356 as u64)) as *const u32).read_unaligned();
																																			v358 = (((v108 as u64)) as *const u64).read_unaligned();
																																			if ((v357 == ((v358.wrapping_shr(32u64 as u32) as u32)))) {
																																				v364 = (((v52.wrapping_add(124u64) as u64)) as *const u32).read_unaligned();
																																				v366 = v84.wrapping_sub(((v364 as u64)));
																																				v124 = v366;
																																				break 'b8;
																																			} else {
																																				v368 = (((v356 as u64)) as *const u32).read_unaligned();
																																				if ((v368 == 0u32)) {
																																					v124 = 0u64;
																																					break 'b8;
																																				} else {
																																					v372 = v52.wrapping_add(128u64);
																																					v373 = (((v372 as u64)) as *const u32).read_unaligned();
																																					v374 = (((v108 as u64)) as *const u64).read_unaligned();
																																					if ((v373 == ((v374.wrapping_shr(32u64 as u32) as u32)))) {
																																						v380 = (((v52.wrapping_add(132u64) as u64)) as *const u32).read_unaligned();
																																						v382 = v86.wrapping_sub(((v380 as u64)));
																																						v124 = v382;
																																						break 'b8;
																																					} else {
																																						v384 = (((v372 as u64)) as *const u32).read_unaligned();
																																						if ((v384 == 0u32)) {
																																							v124 = 0u64;
																																							break 'b8;
																																						} else {
																																							v388 = v52.wrapping_add(136u64);
																																							v389 = (((v388 as u64)) as *const u32).read_unaligned();
																																							v390 = (((v108 as u64)) as *const u64).read_unaligned();
																																							if ((v389 == ((v390.wrapping_shr(32u64 as u32) as u32)))) {
																																								v396 = (((v52.wrapping_add(140u64) as u64)) as *const u32).read_unaligned();
																																								v398 = v88.wrapping_sub(((v396 as u64)));
																																								v124 = v398;
																																								break 'b8;
																																							} else {
																																								v400 = (((v388 as u64)) as *const u32).read_unaligned();
																																								if ((v400 == 0u32)) {
																																									v124 = 0u64;
																																									break 'b8;
																																								} else {
																																									v404 = v52.wrapping_add(144u64);
																																									v405 = (((v404 as u64)) as *const u32).read_unaligned();
																																									v406 = (((v108 as u64)) as *const u64).read_unaligned();
																																									if ((v405 == ((v406.wrapping_shr(32u64 as u32) as u32)))) {
																																										v412 = (((v52.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
																																										v414 = v90.wrapping_sub(((v412 as u64)));
																																										v124 = v414;
																																										break 'b8;
																																									} else {
																																										v416 = (((v404 as u64)) as *const u32).read_unaligned();
																																										if ((v416 == 0u32)) {
																																											v124 = 0u64;
																																											break 'b8;
																																										} else {
																																											v421 = (((v52.wrapping_add(152u64) as u64)) as *const u32).read_unaligned();
																																											v422 = (((v108 as u64)) as *const u64).read_unaligned();
																																											if ((v421 == ((v422.wrapping_shr(32u64 as u32) as u32)))) {
																																												v428 = (((v52.wrapping_add(156u64) as u64)) as *const u32).read_unaligned();
																																												v430 = v92.wrapping_sub(((v428 as u64)));
																																												v124 = v430;
																																												break 'b8;
																																											} else {
																																												v124 = 0u64;
																																												break 'b8;
																																											}
																																										}
																																									}
																																								}
																																							}
																																						}
																																					}
																																				}
																																			}
																																		}
																																	}
																																}
																															}
																														}
																													}
																												}
																											}
																										}
																									}
																								}
																							}
																						}
																					}
																				}
																			}
																		}
																	}
																}
															}
														}
													}
												}
											}
										}
									}
								}
							}
						}
					}
				}
				v125 = (((v108 as u64)) as *const u64).read_unaligned();
				v129 = v124.wrapping_add(((((v125 as u32)) as u64))).wrapping_add(320u64);
				v114 = v129;
				break 'b3;
			}
		}
	}
	return v114;
}

/// `clif_f16_number`, called.
pub(super) unsafe extern "C" fn i8e0cb05303f0fa22(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v36: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	'b3: {
		v2 = k;
		v14 = { let c0: R<2> = R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))); ia128614cd64b7335(cx, fp.wrapping_add(2560), v2[0], v2[1], a0, a1, a2, 0u32, c0[0], c0[1]) };
		v16 = { let c0: R<2> = and_r(a3, splat(1023u32 as u32)); id7b3e245c1b726b4(cx, fp.wrapping_add(4608), v2[0], v2[1], a0, v14[0], v14[1], c0[0], c0[1], 1u32) };
		v17 = lo::<2, 4>(v16);
		v22 = (((a1.wrapping_add((((76u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v24 = clt_r(v17, splat(v22 as u32));
		v25 = and_r(v2, v24);
		v26 = bic_r(v2, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i8c38b7c18ccaee06(cx, fp.wrapping_add(2560), v26[0], v26[1], a0, a1, a2, 0u32, a3[0], a3[1]);
			v30 = lo::<2, 4>(v29);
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

/// `wave_gate_gate`'s chunk of every lane.
pub(super) unsafe fn i8e0ef1de56b76b55(cx: Cx) {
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
	let mut v64: u32;
	let mut v65: R<2>;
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
	v64 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
	v65 = iota(cx.lid0);
	i778058d81b5ce9ae(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

