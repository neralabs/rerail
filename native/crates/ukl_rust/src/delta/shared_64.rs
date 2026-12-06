//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `merge_sketch_items_inner`, called.
pub(super) unsafe extern "C" fn ic8f6c1a285d39ab6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a27 = R([a27_0, a27_1]);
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
	let mut v6: R<2>;
	let mut v43: u32;
	let mut v44: u32;
	let mut v46: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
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
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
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
				v68 = i8de33ad058794304(cx, fp.wrapping_add(27136), v60[0], v60[1], v66);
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
								v122 = bsl_r(v60, ceq_r(v120, R([vdupq_n_u32(0); 2])), splat(if v95 { u32::MAX } else { 0 }));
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
								v142 = i018705709761057e(cx, fp.wrapping_add(20480), v111[0], v111[1], v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
								v145 = v142;
								break 'b25;
							} else {
								v145 = v43;
								break 'b25;
							}
						}
						v147 = (words2(bsl_r(v133, splat(0u32 as u32), splat(v145 as u32)))[first(&v60) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v60[0], v60[1], v88, v147);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v60[0], v60[1]);
		return ;
	} else {
		return ;
	}
}

/// `xctx`, called.
pub(super) unsafe extern "C" fn ic9121f2a90b078c8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let mut v2: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<4>;
	let mut v41: R<2>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v47: R<4>;
	let mut v50: R<4>;
	v2 = k;
	v22 = lda_u64(a0, v2);
	v24 = lda_u32(add64(a0, splat64(20u64 as u64)), v2);
	v26 = lda_u32(add64(a1, splat64(220u64 as u64)), v2);
	v28 = lda_u32(add64(a1, splat64(228u64 as u64)), v2);
	v29 = sub_r(v28, splat(1u32 as u32));
	v31 = lda_u32(add64(a1, splat64(4u64 as u64)), v2);
	v32 = lda_u32(a1, v2);
	v34 = lda_u32(add64(a1, splat64(216u64 as u64)), v2);
	v35 = add_r(v34, splat(112u32 as u32));
	v38 = cat_w(and_r(v35, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v41 = lda_u32_o(add64(a2, cat_w(v35, R([vdupq_n_u32(0); 2]))), v2);
	v45 = lo::<2, 4>(add64(v38, mul64(sx64(v41), splat64((8i64 as i64) as u64))));
	v46 = fla((fp as u64).wrapping_add(18944), 288);
	v47 = add64(v46, splat64(40u64 as u64));
	cpy(at((fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), l64(add64(a1, splat64(232u64 as u64))), &v2, 248);
	v50 = fla((fp as u64).wrapping_add(28160), 288);
	cpy(at((fp as u64).wrapping_add(28160).wrapping_add(40u64), iota(0), 288), at((fp as u64).wrapping_add(18944).wrapping_add(40u64), iota(0), 288), &v2, 248);
	stj_u64(v2, v22, |j| (((fp as u64).wrapping_add(28160).wrapping_add(0u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(28160).wrapping_add(8u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v24, |j| (((fp as u64).wrapping_add(28160).wrapping_add(16u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v26, |j| (((fp as u64).wrapping_add(28160).wrapping_add(20u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v29, |j| (((fp as u64).wrapping_add(28160).wrapping_add(24u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v31, |j| (((fp as u64).wrapping_add(28160).wrapping_add(28u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v32, |j| (((fp as u64).wrapping_add(28160).wrapping_add(32u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	stj_u32(v2, v45, |j| (((fp as u64).wrapping_add(28160).wrapping_add(36u64)).wrapping_add(j as u64 * 288)) as *mut u8);
	return ;
}

/// `clif_f17_group`, called.
pub(super) unsafe extern "C" fn ic93f82079bb25fb7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v2: R<2>;
	let mut v11: R<4>;
	let mut v16: u32;
	let mut v20: R<2>;
	let mut v25: u32;
	let mut v29: R<4>;
	let mut v34: u32;
	v2 = k;
	v11 = cat_w(a3, R([vdupq_n_u32(0); 2]));
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = lo::<2, 4>(shr64(mul64(v11, splat64(((v16 as u64)) as u64)), (35u64 as u32) % 64));
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = shl64(cat_w(add_r(splat(v25 as u32), mul_r(v20, splat(64u32 as u32))), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return orr_r(v29, cat_w(sub_r(a3, mul_r(v20, splat(v34 as u32))), R([vdupq_n_u32(0); 2])));
}

/// `wv_xvalue`, called.
pub(super) unsafe extern "C" fn ic96e89c02f324989(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
	let mut v24: u64;
	let mut v26: u64;
	let mut v28: u32;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v55: u64;
	let mut v56: i64;
	let mut v81: i64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v71: u32;
	let mut v72: u32;
	let mut v75: u64;
	let mut v76: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u64;
	let mut v94: u64;
	let mut v95: u32;
	let mut v100: u32;
	let mut v101: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v110: u32;
	let mut v111: i64;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: i32;
	let mut v122: u32;
	let mut v127: u32;
	let mut v136: i32;
	let mut v133: i32;
	let mut v137: u32;
	let mut v138: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v147: u32;
	let mut v154: i64;
	let mut v157: u32;
	let mut v160: u32;
	let mut v161: i64;
	'b3: {
		v1 = k;
		v24 = (((a0.wrapping_add(232u64) as u64)) as *const u64).read_unaligned();
		v26 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v28 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v32 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (a1 & 255u32);
		v35 = (a1.wrapping_shr(16u32 as u32) & 255u32);
		if ((((a1.wrapping_shr(8u32 as u32) & 255u32)) == 253u32)) {
			v40 = 4u32.wrapping_add(v33);
			v42 = (((v26.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v49 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v42.wrapping_mul(v28).wrapping_add(v40))) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = (((v24.wrapping_add(((384u32.wrapping_add(16u32.wrapping_mul(v49.wrapping_add(v35))) as u64))) as u64)) as *const u64).read_unaligned();
			v56 = (v55 as i64);
			v81 = v56;
			break 'b3;
		} else {
			'b6: {
				v58 = v26.wrapping_add(324u64);
				v59 = (((v58 as u64)) as *const u32).read_unaligned();
				v66 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v59.wrapping_mul(v28).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v67 = i5350cd3f57dd4612(cx, fp.wrapping_add(12288), v1[0], v1[1], v30, v66, v33);
				v71 = (((v30.wrapping_add(((v67.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v72 = i493c5b8bad199850(cx, fp.wrapping_add(12288), v1[0], v1[1], v32, v71);
				v75 = v30.wrapping_add(((v67.wrapping_add(12u32) as u64)));
				v76 = (((v75 as u64)) as *const u32).read_unaligned();
				if ((((v76.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
					v84 = i575644dad12e662b(cx, fp.wrapping_add(12288), v1[0], v1[1], v32, a0.wrapping_add(208u64), v72);
					v87 = v84;
					break 'b6;
				} else {
					v87 = 4294967295u32;
					break 'b6;
				}
			}
			if ((v87 != 4294967295u32)) {
				v90 = a0.wrapping_add(208u64);
				v91 = (fp as u64).wrapping_add(17920);
				core::ptr::copy((v90 as u64) as *const u8, (v91 as u64) as *mut u8, 56);
				v93 = (((v91 as u64)) as *const u64).read_unaligned();
				v94 = (fp as u64).wrapping_add(17952);
				v95 = (((v94 as u64)) as *const u32).read_unaligned();
				v100 = (((v93.wrapping_add((((v95.wrapping_add(v87) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v101 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v1[0], v1[1], a0, v100);
				v102 = 4u32.wrapping_add(v33);
				v103 = (((v58 as u64)) as *const u32).read_unaligned();
				v110 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v103.wrapping_mul(v28).wrapping_add(v102))) as u64))) as u64)) as *const u32).read_unaligned();
				v111 = i02046eb0ff24ad87(cx, fp.wrapping_add(12288), v1[0], v1[1], v101, v110, v35);
				v81 = v111;
				break 'b3;
			} else {
				'b13: {
					v113 = (((v58 as u64)) as *const u32).read_unaligned();
					v120 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v113.wrapping_mul(v28).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v121 = (v120 as i32);
					v122 = (((v75 as u64)) as *const u32).read_unaligned();
					if ((((v122.wrapping_shr(8u32 as u32) & 255u32)) == 2u32)) {
						v127 = (((v75 as u64)) as *const u32).read_unaligned();
						if ((((v127.wrapping_shr(16u32 as u32) & 1u32)) != 0u32)) {
							v133 = v121.wrapping_neg();
							v136 = v133;
							break 'b13;
						} else {
							v136 = v121;
							break 'b13;
						}
					} else {
						v136 = v121;
						break 'b13;
					}
				}
				'b18: {
					v137 = 4u32.wrapping_add(v33);
					v138 = (((v58 as u64)) as *const u32).read_unaligned();
					v145 = (((v26.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v138.wrapping_mul(v28).wrapping_add(v137))) as u64))) as u64)) as *const u32).read_unaligned();
					v146 = a0.wrapping_add(208u64);
					v147 = i8ee15ab31575988b(cx, fp.wrapping_add(12288), v1[0], v1[1], v32, v146, v72);
					if ((((v145 & 2147483648u32)) != 0u32)) {
						if ((v147 != 4294967295u32)) {
							v154 = i56282e14bb084f5b(cx, fp.wrapping_add(12288), v1[0], v1[1], a0, v146, v147, v145, v35);
							v81 = v154;
							break 'b3;
						} else {
							break 'b18;
						}
					} else {
						break 'b18;
					}
				}
				v157 = (((v75 as u64)) as *const u32).read_unaligned();
				v160 = i966aac6a15c937ce(cx, fp.wrapping_add(12288), v1[0], v1[1], a0, v72, ((v157.wrapping_shr(8u32 as u32) & 255u32)), v136);
				v161 = i54f5ca6b9c6755e7(cx, fp.wrapping_add(12288), v1[0], v1[1], a0, v32, v72, v160, v145, v35);
				v81 = v161;
				break 'b3;
			}
		}
	}
	return v81;
}

/// `drop_parts_header_inner`, called.
pub(super) unsafe extern "C" fn ic9729e38d0cf0195(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v69: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: bool;
	let mut v87: bool;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: R<2>;
	let mut v97: u32;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: u32;
	let mut v111: u64;
	let mut v112: u32;
	let mut v113: u64;
	let mut v115: u64;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v124: u64;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v5[0], v5[1]);
	v53 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = (((v51.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v58 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v5[0], v5[1], a27);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v62 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v5[0], v5[1], v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v69 = a2.wrapping_add(((v58.wrapping_mul(v48) as u64)));
			v75 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v76 = a4.wrapping_add(v75);
			v77 = a5.wrapping_add(v75);
			v79 = (((v77.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v80 = (v79 != 0u32);
			if v80 {
				v87 = v80;
				break 'b5;
			} else {
				v84 = (((v77.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v85 = (v84 != 0u32);
				v87 = v85;
				break 'b5;
			}
		}
		if v87 {
			return ;
		} else {
			v92 = add_r(splat(a27.wrapping_sub(v62).wrapping_mul(8u32) as u32), a28);
			v97 = (((v76.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v99 = cge_r(v92, splat(v97 as u32));
			v100 = and_r(v5, v99);
			v101 = bic_r(v5, v100);
			v102 = any(&v101);
			if v102 {
				v105 = (((v69.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
				if ((((v105.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v111 = v66.wrapping_add(8u64);
					v112 = (((v111 as u64)) as *const u32).read_unaligned();
					v113 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v101[0], v101[1], v50, v112);
					v115 = (((v69.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
					v117 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v101[0], v101[1], v50, ((v115 as u32)));
					id2392b3d14e17849(cx, fp.wrapping_add(20480), v101[0], v101[1], v113, v117);
					v119 = (((v111 as u64)) as *const u32).read_unaligned();
					v120 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v101[0], v101[1], v50, v119);
					v121 = (((v111 as u64)) as *const u32).read_unaligned();
					v122 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v101[0], v101[1], v57, v121);
					v124 = (((v122.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v101[0], v101[1], v120, v124);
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

/// `blob_find`, called.
pub(super) unsafe extern "C" fn ic9d869625cb3f292(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u64, a3: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v4: R<2>;
	let mut v132: R<4>;
	let mut v133: u64;
	let mut v134: u64;
	let mut v135: R<4>;
	let mut v136: R<4>;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: R<4>;
	let mut v10: R<2>;
	let mut v17: bool;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<4>;
	let mut v34: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v46: R<4>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: R<2>;
	let mut v59: R<2>;
	let mut v73: bool;
	let mut v84: bool;
	let mut v75: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<4>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	let mut v116: R<4>;
	let mut v117: R<4>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v95: R<4>;
	let mut v97: u64;
	let mut v142: u64;
	let mut v99: R<4>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v126: R<2>;
	let mut v127: bool;
	let mut v106: u32;
	let mut v129: R<2>;
	'b3: {
		v4 = k;
		v132 = fla((fp as u64).wrapping_add(0), 4);
		v133 = (fp as u64).wrapping_add(0);
		v134 = a2.wrapping_sub(v133);
		v135 = add64(v132, splat64(v134 as u64));
		v136 = fla((fp as u64).wrapping_add(0), 4);
		v137 = (fp as u64).wrapping_add(0);
		v138 = a3.wrapping_sub(v137);
		v139 = add64(v136, splat64(v138 as u64));
		v10 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = fla((fp as u64).wrapping_add(6400), 368);
		v20 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
		v21 = fla((fp as u64).wrapping_add(37632), 368);
		v22 = fla((fp as u64).wrapping_add(49408), 368);
		v23 = (l64(a0)[first(&v4) & 7] as u64);
		v25 = eq64(a0, splat64(v23 as u64));
		v26 = bic_r(v4, v25);
		v27 = any(&v26);
		if v27 {
			i9de714c5cdc11f9d(cx, fp.wrapping_add(73216), v4[0], v4[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1]);
			v30 = fla((fp as u64).wrapping_add(91136), 368);
			cpyb((fp as u64).wrapping_add(49408), (fp as u64).wrapping_add(91136), &v4, 368);
			break 'b3;
		} else {
			i96dfc4286e812e5a(cx, fp.wrapping_add(73216), v4[0], v4[1], v23, a1[0], a1[1]);
			v34 = fla((fp as u64).wrapping_add(91136), 368);
			cpyb((fp as u64).wrapping_add(49408), (fp as u64).wrapping_add(91136), &v4, 368);
			break 'b3;
		}
	}
	cpyb((fp as u64).wrapping_add(37632), (fp as u64).wrapping_add(49408), &v4, 368);
	v38 = fla((fp as u64).wrapping_add(37936), 368);
	stj_u32(v4, splat(1u32 as u32), |j| (((fp as u64).wrapping_add(37936)).wrapping_add(j as u64 * 368)) as *mut u8);
	v40 = fla((fp as u64).wrapping_add(37912), 368);
	stj_u64(v4, splat64(0u64 as u64), |j| (((fp as u64).wrapping_add(37912)).wrapping_add(j as u64 * 368)) as *mut u8);
	v42 = fla((fp as u64).wrapping_add(37896), 368);
	stj_u64(v4, v20, |j| (((fp as u64).wrapping_add(37896)).wrapping_add(j as u64 * 368)) as *mut u8);
	v44 = fla((fp as u64).wrapping_add(61440), 368);
	cpyb((fp as u64).wrapping_add(61440), (fp as u64).wrapping_add(37632), &v4, 368);
	v46 = fla((fp as u64).wrapping_add(18176), 368);
	cpyb((fp as u64).wrapping_add(18176), (fp as u64).wrapping_add(61440), &v4, 368);
	cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18176), &v4, 368);
	v49 = ic57dbe4108aa6490(cx, fp.wrapping_add(31232), v4[0], v4[1], v18[0], v18[1], v18[2], v18[3]);
	(v51, v52, v53, v54) = (v4, v49, v10, splat(if v17 { u32::MAX } else { 0 }));
	'l4: loop {
		'b9: {
			v55 = any(&v51);
			if v55 {
				v63 = cne_r(v52, splat(4294967295u32 as u32));
				v64 = and_r(v51, v63);
				v65 = any(&v64);
				if v65 {
					(v70, v71, v72) = (v64, 1u32, splat(if true { u32::MAX } else { 0 }));
					'l10: loop {
						'b15: {
							v73 = any(&v70);
							if v73 {
								'b16: {
									v84 = (v71 < 4u32);
									if v84 {
										v87 = bsl_r(v70, v72, splat(if v84 { u32::MAX } else { 0 }));
										v90 = v87;
										break 'b16;
									} else {
										v90 = splat(if v84 { u32::MAX } else { 0 });
										break 'b16;
									}
								}
								v91 = v90;
								v92 = and_r(v70, v91);
								v93 = any(&v92);
								if v93 {
									v95 = { let c0: R<2> = splat(v71 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31232), v92[0], v92[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
									v97 = ((v71 as u64)).wrapping_mul(8u64);
									v142 = v97.wrapping_shl(5u64 as u32);
									v99 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v134 as u64)).wrapping_add((v142 as u64))).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v101 = bsl_r(v92, eq64(v95, v99), v72);
									v102 = bic_r(v92, v53);
									v103 = any(&v102);
									if v103 {
										v106 = v71.wrapping_add(1u32);
										(v70, v71, v72) = (v102, v106, v101);
										continue 'l10;
									} else {
										v75 = v101;
										break 'b15;
									}
								} else {
									v75 = v72;
									break 'b15;
								}
							} else {
								v75 = v72;
								break 'b15;
							}
						}
						'b21: {
							v76 = bic_r(v64, v53);
							v78 = ceq_r(v75, R([vdupq_n_u32(0); 2]));
							v79 = and_r(v76, v78);
							v80 = bic_r(v76, v79);
							v81 = bic_r(v80, v53);
							v82 = any(&v81);
							if v82 {
								v109 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31232), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
								{ let v = (lo::<2, 4>(v109)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v112 = add64(v139, splat64(128u64 as u64));
								v113 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31232), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
								{ let v = (lo::<2, 4>(v113)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(128u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v116 = add64(v139, splat64(256u64 as u64));
								v117 = { let c0: R<2> = splat(6u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(31232), v81[0], v81[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], v52[0], v52[1], c0[0], c0[1]) };
								{ let v = (lo::<2, 4>(v117)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v81, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v138 as u64)).wrapping_add(256u64)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
								v120 = bsl_r(v81, splat(if true { u32::MAX } else { 0 }), v54);
								v121 = orr_r(v53, v81);
								(v124, v125) = (v121, v120);
								break 'b21;
							} else {
								(v124, v125) = (v53, v54);
								break 'b21;
							}
						}
						v126 = bic_r(v64, v124);
						v127 = any(&v126);
						if v127 {
							v129 = ic57dbe4108aa6490(cx, fp.wrapping_add(31232), v126[0], v126[1], v18[0], v18[1], v18[2], v18[3]);
							(v51, v52, v53, v54) = (v126, v129, v124, v125);
							continue 'l4;
						} else {
							(v57, v58) = (v124, v125);
							break 'b9;
						}
					}
				} else {
					(v57, v58) = (v53, v54);
					break 'b9;
				}
			} else {
				(v57, v58) = (v53, v54);
				break 'b9;
			}
		}
		v59 = bic_r(v4, v57);
		return bsl_r(v59, splat(if false { u32::MAX } else { 0 }), v58);
	}
}

/// `ch_is_test`, called.
pub(super) unsafe extern "C" fn ic9f934f23f45b23c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a9_2: uint32x4_t, a9_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let a7 = R([a7_0, a7_1]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1, a9_2, a9_3]);
	let mut v5: R<2>;
	let mut v16: R<2>;
	let mut v22: bool;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<4>;
	let mut v41: R<2>;
	let mut v42: R<4>;
	let mut v43: R<2>;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v264: u64;
	let mut v61: R<4>;
	let mut v265: u64;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<4>;
	let mut v266: u64;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v129: R<2>;
	let mut v130: bool;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v267: u64;
	let mut v154: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: bool;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: R<2>;
	let mut v215: bool;
	let mut v177: R<4>;
	let mut v178: R<2>;
	let mut v180: R<2>;
	let mut v183: R<2>;
	let mut v192: R<2>;
	let mut v219: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: bool;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v227: R<2>;
	let mut v228: R<2>;
	let mut v230: R<2>;
	let mut v231: R<2>;
	let mut v232: R<2>;
	let mut v233: bool;
	let mut v236: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v244: R<2>;
	let mut v237: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v254: R<2>;
	let mut v246: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v255: R<2>;
	let mut v262: R<2>;
	'b5: {
		v5 = k;
		v16 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v27 = (l64(a0)[first(&v5) & 7] as u64);
		v29 = eq64(a0, splat64(v27 as u64));
		v30 = bic_r(v5, v29);
		v31 = (l64(a1)[first(&v5) & 7] as u64);
		v33 = eq64(a1, splat64(v31 as u64));
		v34 = bic_r(v5, v33);
		v35 = orr_r(v30, v34);
		v36 = any(&v35);
		if v36 {
			'b8: {
				v38 = add64(a0, splat64(180u64 as u64));
				v39 = lda_u32(v38, v5);
				v40 = { let c0: R<2> = splat(2u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v39[0], v39[1], a6[0], a6[1], c0[0], c0[1]) };
				v41 = lda_u32(v38, v5);
				v42 = { let c0: R<2> = splat(3u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(20480), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v41[0], v41[1], a6[0], a6[1], c0[0], c0[1]) };
				v43 = lda_u32(v38, v5);
				v44 = { let c0: R<2> = splat(4u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(12800), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v43[0], v43[1], a6[0], a6[1], c0[0], c0[1]) };
				v45 = lda_u32(v38, v5);
				v46 = { let c0: R<2> = splat(5u32 as u32); i6fda181baa576b4a(cx, fp.wrapping_add(12800), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1], a6[0], a6[1], c0[0], c0[1]) };
				v48 = lda_u32(add64(a1, splat64(440u64 as u64)), v5);
				v51 = eq64(v44, cat_w(v48, R([vdupq_n_u32(0); 2])));
				v52 = and_r(v5, v51);
				v53 = any(&v52);
				if v53 {
					v59 = ibb0233e1720c5d00(cx, fp.wrapping_add(12800), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v40[0], v40[1], v40[2], v40[3], v42[0], v42[1], v42[2], v42[3]);
					v60 = fla((fp as u64).wrapping_add(10496), 4);
					v264 = (fp as u64).wrapping_add(10496);
					v61 = fla((fp as u64).wrapping_add(10752), 4);
					v265 = (fp as u64).wrapping_add(10752);
					v62 = iad6f385bd6a1bdca(cx, fp.wrapping_add(12800), v52[0], v52[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], v59[0], v59[1], v264, v265);
					v64 = ceq_r(v62, R([vdupq_n_u32(0); 2]));
					v65 = and_r(v52, v64);
					v66 = bic_r(v52, v65);
					v67 = any(&v66);
					if v67 {
						v75 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10496)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v76 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v77 = fla((fp as u64).wrapping_add(11008), 4);
						v266 = (fp as u64).wrapping_add(11008);
						v78 = i0f377fce481fa2cc(cx, fp.wrapping_add(12800), v66[0], v66[1], a1[0], a1[1], a1[2], a1[3], v46[0], v46[1], v46[2], v46[3], v59[0], v59[1], v75[0], v75[1], v76[0], v76[1], v266);
						v80 = bsl_r(v66, cne_r(v78, splat(4294967295u32 as u32)), splat(if false { u32::MAX } else { 0 }));
						v81 = orr_r(v65, v66);
						(v70, v71) = (v81, v80);
						break 'b8;
					} else {
						(v70, v71) = (v65, splat(if false { u32::MAX } else { 0 }));
						break 'b8;
					}
				} else {
					(v70, v71) = (v16, splat(if v22 { u32::MAX } else { 0 }));
					break 'b8;
				}
			}
			v72 = bic_r(v5, v70);
			v73 = any(&v72);
			if v73 {
				'b15: {
					v84 = i100af9510197eee0(cx, fp.wrapping_add(12800), v72[0], v72[1], a1[0], a1[1], a1[2], a1[3], v44[0], v44[1], v44[2], v44[3], v46[0], v46[1], v46[2], v46[3]);
					v86 = cne_r(v84, splat(0u32 as u32));
					v87 = and_r(v72, v86);
					v88 = any(&v87);
					if v88 {
						'b16: {
							v91 = i1027fd3ce1ab2e5e(cx, fp.wrapping_add(12800), v87[0], v87[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
							v92 = v91;
							v93 = and_r(v87, v92);
							v94 = any(&v93);
							if v94 {
								v102 = i1935f2b62a36b8d8(cx, fp.wrapping_add(12800), v93[0], v93[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1]);
								v104 = bsl_r(v93, ceq_r(v102, R([vdupq_n_u32(0); 2])), v91);
								v107 = v104;
								break 'b16;
							} else {
								v107 = v91;
								break 'b16;
							}
						}
						v108 = bsl_r(v87, v107, v71);
						v109 = orr_r(v70, v87);
						(v97, v98) = (v109, v108);
						break 'b15;
					} else {
						(v97, v98) = (v70, v71);
						break 'b15;
					}
				}
				v99 = bic_r(v72, v97);
				v100 = any(&v99);
				if v100 {
					v111 = fla((fp as u64).wrapping_add(10752), 4);
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v99, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v113 = fla((fp as u64).wrapping_add(11008), 4);
					v114 = ibb0233e1720c5d00(cx, fp.wrapping_add(12800), v99[0], v99[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v40[0], v40[1], v40[2], v40[3], v42[0], v42[1], v42[2], v42[3]);
					{ let v = v114; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v99, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					(v118, v119, v120, v121, v122) = (v99, v98, v97, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
					'l19: loop {
						'b24: {
							v123 = any(&v118);
							if v123 {
								v132 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v133 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11008)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v135 = clt_r(v132, v133);
								v136 = and_r(v118, v135);
								v137 = any(&v136);
								if v137 {
									'b31: {
										v140 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										v142 = { let c0: R<4> = cat_w(v140, R([vdupq_n_u32(0); 2])); i35b0eb59b3b993a1(cx, fp.wrapping_add(12800), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], v40[0], v40[1], v40[2], v40[3], v42[0], v42[1], v42[2], v42[3], c0[0], c0[1], c0[2], c0[3]) };
										v144 = ceq_r(v142, splat(4294967295u32 as u32));
										v145 = and_r(v136, v144);
										v146 = bsl_r(v145, splat(if false { u32::MAX } else { 0 }), v119);
										v147 = orr_r(v120, v145);
										v148 = bic_r(v136, v147);
										v149 = any(&v148);
										if v149 {
											v152 = cat_w(v142, R([vdupq_n_u32(0); 2]));
											v153 = fla((fp as u64).wrapping_add(11520), 4);
											v267 = (fp as u64).wrapping_add(11520);
											v154 = i56c506cb95f96253(cx, fp.wrapping_add(12800), v148[0], v148[1], a0[0], a0[1], a0[2], a0[3], a4[0], a4[1], a4[2], a4[3], v152[0], v152[1], v152[2], v152[3], v267);
											v156 = ceq_r(v154, splat(0u32 as u32));
											v157 = and_r(v148, v156);
											v158 = bsl_r(v157, splat(if false { u32::MAX } else { 0 }), v146);
											v159 = orr_r(v147, v157);
											v160 = bic_r(v148, v159);
											v161 = any(&v160);
											if v161 {
												'b40: {
													v171 = ceq_r(v154, splat(1u32 as u32));
													v172 = v171;
													v173 = and_r(v160, v172);
													v174 = any(&v173);
													if v174 {
														v177 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(11520)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
														v178 = ibbca0afe255ad777(cx, fp.wrapping_add(12800), v173[0], v173[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], v177[0], v177[1], v177[2], v177[3]);
														v180 = bsl_r(v173, ceq_r(v178, splat(4294967295u32 as u32)), v171);
														v183 = v180;
														break 'b40;
													} else {
														v183 = v171;
														break 'b40;
													}
												}
												v184 = v183;
												v185 = and_r(v160, v184);
												v186 = bsl_r(v185, splat(if true { u32::MAX } else { 0 }), v121);
												v188 = ceq_r(v154, splat(6u32 as u32));
												v189 = and_r(v160, v188);
												v190 = bsl_r(v189, splat(if true { u32::MAX } else { 0 }), v122);
												(v164, v165, v166, v167) = (v159, v158, v186, v190);
												break 'b31;
											} else {
												(v164, v165, v166, v167) = (v159, v158, v121, v122);
												break 'b31;
											}
										} else {
											(v164, v165, v166, v167) = (v147, v146, v121, v122);
											break 'b31;
										}
									}
									v168 = bic_r(v136, v164);
									v169 = any(&v168);
									if v169 {
										v192 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
										{ let v = add_r(v192, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v168, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(10752)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
										(v118, v119, v120, v121, v122) = (v168, v165, v164, v166, v167);
										continue 'l19;
									} else {
										(v125, v126, v127, v128) = (v164, v166, v165, v167);
										break 'b24;
									}
								} else {
									(v125, v126, v127, v128) = (v120, v121, v119, v122);
									break 'b24;
								}
							} else {
								(v125, v126, v127, v128) = (v120, v121, v119, v122);
								break 'b24;
							}
						}
						v129 = bic_r(v99, v125);
						v130 = any(&v129);
						if v130 {
							v197 = v126;
							v198 = and_r(v129, v197);
							v199 = bsl_r(v198, splat(if false { u32::MAX } else { 0 }), v127);
							v200 = orr_r(v125, v198);
							v201 = bic_r(v129, v200);
							v202 = any(&v201);
							if v202 {
								v206 = lda_u32(add64(a1, splat64(436u64 as u64)), v201);
								v209 = eq64(v44, cat_w(v206, R([vdupq_n_u32(0); 2])));
								v210 = and_r(v201, v209);
								v212 = bsl_r(v210, ceq_r(v128, R([vdupq_n_u32(0); 2])), v199);
								v213 = orr_r(v200, v210);
								v214 = bic_r(v201, v213);
								v215 = any(&v214);
								if v215 {
									'b45: {
										v219 = lda_u32(add64(a1, splat64(432u64 as u64)), v214);
										v221 = eq64(v44, cat_w(v219, R([vdupq_n_u32(0); 2])));
										v222 = v221;
										v223 = bic_r(v214, v222);
										v224 = any(&v223);
										if v224 {
											'b48: {
												v227 = ceq_r(a7, R([vdupq_n_u32(0); 2]));
												v228 = and_r(v128, v227);
												v230 = and_r(v228, ceq_r(a8, R([vdupq_n_u32(0); 2])));
												v231 = v230;
												v232 = bic_r(v223, v231);
												v233 = any(&v232);
												if v233 {
													'b51: {
														v239 = v227;
														v240 = and_r(v232, v239);
														v241 = any(&v240);
														if v241 {
															'b52: {
																v248 = eq64(v46, a9);
																v249 = v248;
																v250 = bic_r(v240, v249);
																v251 = any(&v250);
																if v251 {
																	v257 = i24366c197c8ec665(cx, fp.wrapping_add(12800), v250[0], v250[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1], v46[2], v46[3]);
																	v258 = bsl_r(v250, v257, v248);
																	v261 = v258;
																	break 'b52;
																} else {
																	v261 = v248;
																	break 'b52;
																}
															}
															v262 = bsl_r(v240, v261, v227);
															v254 = v262;
															break 'b51;
														} else {
															v254 = v227;
															break 'b51;
														}
													}
													v255 = bsl_r(v232, v254, v230);
													v244 = v255;
													break 'b48;
												} else {
													v244 = v230;
													break 'b48;
												}
											}
											v246 = bsl_r(v223, ceq_r(v244, R([vdupq_n_u32(0); 2])), v221);
											v236 = v246;
											break 'b45;
										} else {
											v236 = v221;
											break 'b45;
										}
									}
									v237 = bsl_r(v214, v236, v212);
									v57 = v237;
									break 'b5;
								} else {
									v57 = v212;
									break 'b5;
								}
							} else {
								v57 = v199;
								break 'b5;
							}
						} else {
							v57 = v127;
							break 'b5;
						}
					}
				} else {
					v57 = v98;
					break 'b5;
				}
			} else {
				v57 = v71;
				break 'b5;
			}
		} else {
			v55 = i82d48bdab8a32833(cx, fp.wrapping_add(0), v5[0], v5[1], v27, v31, a2[0], a2[1], a3[0], a3[1], a4[0], a4[1], a4[2], a4[3], a5[0], a5[1], a5[2], a5[3], a6[0], a6[1], a7[0], a7[1], a8[0], a8[1], a9[0], a9[1], a9[2], a9[3]);
			v57 = v55;
			break 'b5;
		}
	}
	return v57;
}

/// `clif_rel_key_mix`, called.
pub(super) unsafe extern "C" fn ica033577463d1101(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u64) -> u64 {
	let k = R([k_0, k_1]);
	let mut v8: u64;
	let mut v9: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v14: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v32: u64;
	v8 = (a2 ^ a3);
	v9 = (v8 as u32);
	v11 = (v8.wrapping_shr(32u64 as u32) as u32);
	v12 = v11.wrapping_shl(16u32 as u32);
	v14 = (v12 | v11.wrapping_shr(16u32 as u32));
	v15 = v9.wrapping_shl(16u32 as u32);
	v17 = (v15 | v9.wrapping_shr(16u32 as u32));
	v18 = (v9 ^ v14);
	v20 = v18.wrapping_mul(((18446744072069020081u64 as u32)));
	v21 = (v11 ^ v17);
	v23 = v21.wrapping_mul(((18446744071661406839u64 as u32)));
	v25 = (v20 ^ v20.wrapping_shr(15u32 as u32));
	v27 = (v23 ^ v23.wrapping_shr(13u32 as u32));
	v29 = (v25 ^ v27.wrapping_shr(16u32 as u32));
	v31 = (v27 ^ v25.wrapping_shr(16u32 as u32));
	v32 = (v29 as u64);
	return (((((v31 as u64)).wrapping_shl(32u64 as u32)) | v32));
}

/// `cache_index_one`, called.
pub(super) unsafe extern "C" fn ica34cdf70b8f8217(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: u32;
	let mut v25: u32;
	let mut v23: u32;
	let mut v26: u64;
	let mut v28: u32;
	let mut v32: u32;
	let mut v34: u32;
	let mut v35: u64;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u64;
	let mut v45: u16;
	let mut v48: bool;
	let mut v61: u32;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v58: u32;
	let mut v69: u32;
	let mut v73: u32;
	let mut v71: u32;
	let mut v79: u64;
	let mut v80: u64;
	let mut v90: u32;
	'b3: {
		v4 = k;
		v14 = a0.wrapping_add(360u64);
		v15 = (((v14 as u64)) as *const u64).read_unaligned();
		v16 = (v15 as u32);
		if ((v16 == 0u32)) {
			v25 = 0u32;
			break 'b3;
		} else {
			v23 = (((a0.wrapping_add(((v16.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v25 = v23;
			break 'b3;
		}
	}
	v26 = (((v14 as u64)) as *const u64).read_unaligned();
	v28 = ((v26 as u32)).wrapping_add(32u32);
	v32 = (((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
	v34 = 0u32;
	'l4: loop {
		'b9: {
			v35 = (fp as u64).wrapping_add(1280);
			v38 = v35.wrapping_add((((v34 as u64)).wrapping_mul(4u64)));
			v40 = a0.wrapping_add(((a1 as u64)));
			v41 = v40.wrapping_add(8u64);
			v45 = (((v41.wrapping_add(((2u32.wrapping_mul(v34) as u64))) as u64)) as *const u16).read_unaligned();
			(((v38 as u64)) as *mut u32).write_unaligned(((v45 as u32)));
			v48 = any(&v4);
			if v48 {
				v61 = v34.wrapping_add(1u32);
				if v48 {
					if ((v61 < 4u32)) {
						v34 = v61;
						continue 'l4;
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
		'b15: {
			v50 = (((v40 as u64)) as *const u32).read_unaligned();
			v51 = i3c841a5c99f964e7(cx, fp.wrapping_add(2560), v4[0], v4[1], v50, v32, v35);
			v52 = v25.wrapping_sub(1u32);
			v53 = (v51 & v52);
			v58 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v53)) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v58 != 0u32)) {
				v69 = v53;
				'l14: loop {
					v71 = (v69.wrapping_add(1u32) & v52);
					if v48 {
						v90 = (((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v71)) as u64))) as u64)) as *const u32).read_unaligned();
						if ((v90 != 0u32)) {
							v69 = v71;
							continue 'l14;
						} else {
							v73 = v71;
							break 'b15;
						}
					} else {
						v73 = v71;
						break 'b15;
					}
				}
			} else {
				v73 = v53;
				break 'b15;
			}
		}
		(((a0.wrapping_add(((v28.wrapping_add(4u32.wrapping_mul(v73)) as u64))) as u64)) as *mut u32).write_unaligned(a1);
		v79 = a0.wrapping_add(368u64);
		v80 = (((v79 as u64)) as *const u64).read_unaligned();
		(((v79 as u64)) as *mut u64).write_unaligned(v80.wrapping_add(1u64));
		return ;
	}
}

/// `wv_counts`, called.
pub(super) unsafe extern "C" fn icab26b8cceb221d7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v57: R<2>;
	'b3: {
		v1 = k;
		v15 = i366067f2b175f516(cx, fp.wrapping_add(2048), v1[0], v1[1], a0, a1, a2, a3[0], a3[1], a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = ibabb753c96cf243a(cx, fp.wrapping_add(2048), v18[0], v18[1], a0, v29[0], v29[1], a4);
			v31 = add_r(v30, splat(12u32 as u32));
			v34 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v18, v31), 1);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 2])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn icac63605c6688a09(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: bool, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a4 = R([a4_0, a4_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v54: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v63: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: u64;
	let mut v69: u32;
	let mut v76: u32;
	let mut v78: R<2>;
	let mut v79: u64;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v293: u64;
	let mut v294: R<2>;
	let mut v296: R<2>;
	let mut v297: R<2>;
	let mut v298: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v120: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v301: u64;
	let mut v303: u64;
	let mut v304: u64;
	let mut v306: R<2>;
	let mut v309: R<2>;
	let mut v310: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v326: u64;
	let mut v328: u64;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: R<2>;
	let mut v335: R<2>;
	let mut v336: R<4>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v323: R<2>;
	let mut v324: bool;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: bool;
	let mut v145: R<2>;
	let mut v344: bool;
	let mut v400: u64;
	let mut v402: u64;
	let mut v403: u32;
	let mut v404: bool;
	let mut v156: R<4>;
	let mut v158: R<4>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: R<2>;
	let mut v154: bool;
	let mut v354: R<2>;
	let mut v355: R<2>;
	let mut v356: bool;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v348: R<2>;
	let mut v412: bool;
	let mut v408: u64;
	let mut v409: u32;
	let mut v410: bool;
	let mut v165: u32;
	let mut v172: u32;
	let mut v175: R<2>;
	let mut v178: R<2>;
	let mut v359: u64;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v351: R<2>;
	let mut v179: R<4>;
	let mut v180: R<4>;
	let mut v182: R<4>;
	let mut v186: R<2>;
	let mut v188: R<2>;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v364: R<2>;
	let mut v415: R<2>;
	let mut v193: bool;
	let mut v367: R<2>;
	let mut v369: R<2>;
	let mut v370: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v418: R<2>;
	let mut v421: R<2>;
	let mut v424: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: bool;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: bool;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v376: R<4>;
	let mut v382: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v387: R<2>;
	let mut v388: R<2>;
	let mut v389: R<2>;
	let mut v437: R<4>;
	let mut v439: R<4>;
	let mut v442: R<2>;
	let mut v443: R<2>;
	let mut v446: R<2>;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v393: R<2>;
	let mut v394: R<2>;
	let mut v390: R<2>;
	let mut v391: bool;
	let mut v447: R<2>;
	let mut v451: R<2>;
	let mut v452: R<2>;
	let mut v454: R<2>;
	let mut v455: bool;
	let mut v456: R<2>;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v461: R<2>;
	let mut v462: R<2>;
	let mut v463: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v217: R<2>;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v282: bool;
	let mut v397: R<2>;
	let mut v467: R<2>;
	let mut v468: R<2>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<2>;
	let mut v472: bool;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v224: R<2>;
	let mut v226: R<2>;
	let mut v229: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v285: R<2>;
	let mut v288: R<2>;
	let mut v481: R<4>;
	let mut v482: R<4>;
	let mut v484: R<4>;
	let mut v487: R<2>;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: R<2>;
	let mut v493: R<2>;
	let mut v494: R<2>;
	let mut v478: R<2>;
	let mut v479: bool;
	let mut v230: R<2>;
	let mut v232: R<2>;
	let mut v234: R<2>;
	let mut v235: R<2>;
	let mut v236: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v495: bool;
	let mut v546: u64;
	let mut v547: R<2>;
	let mut v548: R<2>;
	let mut v549: R<2>;
	let mut v550: bool;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v505: R<2>;
	let mut v506: R<2>;
	let mut v507: bool;
	let mut v497: R<2>;
	let mut v498: R<2>;
	let mut v499: R<2>;
	let mut v553: R<2>;
	let mut v554: bool;
	let mut v557: R<2>;
	let mut v254: R<2>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v275: R<2>;
	let mut v510: R<2>;
	let mut v511: R<2>;
	let mut v512: R<2>;
	let mut v513: R<2>;
	let mut v514: bool;
	let mut v500: R<2>;
	let mut v501: R<2>;
	let mut v502: R<2>;
	let mut v560: R<4>;
	let mut v562: R<4>;
	let mut v565: R<2>;
	let mut v566: R<2>;
	let mut v558: R<2>;
	let mut v569: R<2>;
	let mut v570: R<2>;
	let mut v571: R<2>;
	let mut v572: R<2>;
	let mut v573: R<2>;
	let mut v260: R<2>;
	let mut v261: R<2>;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v264: R<2>;
	let mut v265: bool;
	let mut v517: R<2>;
	let mut v519: R<2>;
	let mut v522: R<2>;
	let mut v574: bool;
	let mut v267: R<2>;
	let mut v268: R<2>;
	let mut v523: R<2>;
	let mut v524: R<2>;
	let mut v525: R<2>;
	let mut v526: R<2>;
	let mut v527: bool;
	let mut v583: R<2>;
	let mut v584: R<2>;
	let mut v585: bool;
	let mut v576: R<2>;
	let mut v577: R<2>;
	let mut v578: R<2>;
	let mut v271: R<2>;
	let mut v272: R<2>;
	let mut v529: R<2>;
	let mut v530: R<2>;
	let mut v533: R<2>;
	let mut v534: R<2>;
	let mut v535: R<2>;
	let mut v579: R<2>;
	let mut v580: bool;
	let mut v539: R<2>;
	let mut v540: R<2>;
	let mut v536: R<2>;
	let mut v537: bool;
	let mut v592: R<2>;
	let mut v642: R<2>;
	let mut v643: R<2>;
	let mut v644: R<2>;
	let mut v645: R<2>;
	let mut v646: R<2>;
	let mut v647: bool;
	let mut v543: R<2>;
	let mut v595: R<2>;
	let mut v596: R<2>;
	let mut v597: R<2>;
	let mut v598: R<2>;
	let mut v599: bool;
	let mut v652: R<2>;
	let mut v653: R<2>;
	let mut v601: R<2>;
	let mut v603: R<2>;
	let mut v606: R<2>;
	let mut v654: bool;
	let mut v607: R<2>;
	let mut v608: R<2>;
	let mut v609: bool;
	let mut v661: R<2>;
	let mut v664: R<2>;
	let mut v665: R<2>;
	let mut v666: bool;
	let mut v611: R<2>;
	let mut v613: R<2>;
	let mut v616: R<2>;
	let mut v669: R<4>;
	let mut v671: R<4>;
	let mut v674: R<2>;
	let mut v675: R<2>;
	let mut v676: R<2>;
	let mut v657: R<2>;
	let mut v658: R<2>;
	let mut v659: bool;
	let mut v617: R<2>;
	let mut v618: R<2>;
	let mut v619: R<2>;
	let mut v620: R<2>;
	let mut v621: bool;
	let mut v679: R<2>;
	let mut v688: R<2>;
	let mut v689: R<2>;
	let mut v690: R<2>;
	let mut v691: R<2>;
	let mut v692: R<2>;
	let mut v693: R<2>;
	let mut v682: R<2>;
	let mut v683: R<2>;
	let mut v684: R<2>;
	let mut v623: R<2>;
	let mut v624: R<2>;
	let mut v627: R<2>;
	let mut v628: R<2>;
	let mut v629: R<2>;
	let mut v694: bool;
	let mut v685: R<2>;
	let mut v686: bool;
	let mut v633: R<2>;
	let mut v634: R<2>;
	let mut v630: R<2>;
	let mut v631: bool;
	let mut v701: R<2>;
	let mut v702: R<2>;
	let mut v703: bool;
	let mut v803: R<2>;
	let mut v804: u32;
	let mut v805: R<2>;
	let mut v806: R<2>;
	let mut v807: R<2>;
	let mut v637: R<2>;
	let mut v706: R<4>;
	let mut v707: R<4>;
	let mut v709: R<4>;
	let mut v713: R<2>;
	let mut v714: R<2>;
	let mut v715: R<2>;
	let mut v718: R<2>;
	let mut v719: u32;
	let mut v720: R<2>;
	let mut v721: R<2>;
	let mut v722: R<2>;
	let mut v696: R<2>;
	let mut v697: R<2>;
	let mut v698: R<2>;
	let mut v808: bool;
	let mut v723: bool;
	let mut v817: R<2>;
	let mut v818: R<2>;
	let mut v819: bool;
	let mut v810: R<2>;
	let mut v811: R<2>;
	let mut v812: R<2>;
	let mut v732: R<2>;
	let mut v733: R<2>;
	let mut v734: bool;
	let mut v725: R<2>;
	let mut v726: R<2>;
	let mut v727: R<2>;
	let mut v813: R<2>;
	let mut v814: R<2>;
	let mut v728: R<2>;
	let mut v729: R<2>;
	let mut v826: R<2>;
	let mut v741: R<2>;
	let mut v829: R<2>;
	let mut v830: R<2>;
	let mut v831: R<2>;
	let mut v832: R<2>;
	let mut v833: bool;
	let mut v744: R<2>;
	let mut v745: R<2>;
	let mut v747: R<2>;
	let mut v748: R<2>;
	let mut v749: R<2>;
	let mut v750: bool;
	let mut v835: R<2>;
	let mut v836: R<2>;
	let mut v839: R<2>;
	let mut v752: R<2>;
	let mut v754: R<2>;
	let mut v757: R<2>;
	let mut v840: R<2>;
	let mut v841: R<2>;
	let mut v842: bool;
	let mut v758: R<2>;
	let mut v759: R<2>;
	let mut v760: bool;
	let mut v844: R<2>;
	let mut v846: R<2>;
	let mut v849: R<2>;
	let mut v762: R<2>;
	let mut v764: R<2>;
	let mut v767: R<2>;
	let mut v850: R<2>;
	let mut v851: R<2>;
	let mut v852: bool;
	let mut v768: R<2>;
	let mut v769: R<2>;
	let mut v770: bool;
	let mut v854: R<2>;
	let mut v856: R<2>;
	let mut v859: R<2>;
	let mut v772: R<2>;
	let mut v774: R<2>;
	let mut v777: R<2>;
	let mut v860: R<2>;
	let mut v861: R<2>;
	let mut v862: R<2>;
	let mut v863: R<2>;
	let mut v864: bool;
	let mut v778: R<2>;
	let mut v779: R<2>;
	let mut v780: R<2>;
	let mut v781: R<2>;
	let mut v782: bool;
	let mut v866: R<2>;
	let mut v867: R<2>;
	let mut v870: R<2>;
	let mut v871: R<2>;
	let mut v872: R<2>;
	let mut v784: R<2>;
	let mut v785: R<2>;
	let mut v788: R<2>;
	let mut v789: R<2>;
	let mut v790: R<2>;
	let mut v876: R<2>;
	let mut v877: R<2>;
	let mut v873: R<2>;
	let mut v874: bool;
	let mut v794: R<2>;
	let mut v795: R<2>;
	let mut v791: R<2>;
	let mut v792: bool;
	let mut v880: u32;
	let mut v798: u32;
	'b5: {
		v3 = k;
		v14 = 0u32;
		v33 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v35 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v37 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v39 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v40 = add_r(a1, splat(4u32 as u32));
		v43 = ldg_u32_o((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v3, v40), 1);
		v44 = i05ad92b8f2721b41(cx, fp.wrapping_add(37376), v3[0], v3[1], v33, v43[0], v43[1]);
		v46 = ceq_r(v44, splat(4294967295u32 as u32));
		v47 = and_r(v3, v46);
		v48 = bic_r(v3, v47);
		v49 = any(&v48);
		if v49 {
			'b8: {
				v51 = add_r(a1, splat(12u32 as u32));
				v53 = add64(splat64(v35 as u64), cat_w(v51, R([vdupq_n_u32(0); 2])));
				v54 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v48, v51), 1);
				v58 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32));
				v59 = and_r(v48, v58);
				v60 = any(&v59);
				if v60 {
					'b11: {
						v65 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v59, v51), 1);
						v67 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v65.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
						v68 = v37.wrapping_add(324u64);
						v69 = (((v68 as u64)) as *const u32).read_unaligned();
						v76 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v69.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
						v78 = i9118924706814222(cx, fp.wrapping_add(37376), v59[0], v59[1], a0, v44[0], v44[1], v67[0], v67[1], ((v76 as i32)));
						v79 = a0.wrapping_add(208u64);
						v80 = i86241acc8073d2db(cx, fp.wrapping_add(37376), v59[0], v59[1], v33, v79, v44[0], v44[1]);
						v82 = ceq_r(v78, splat(4294967295u32 as u32));
						v83 = and_r(v59, v82);
						v84 = any(&v83);
						if v84 {
							'b14: {
								v94 = cne_r(v80, splat(4294967295u32 as u32));
								v95 = and_r(v83, v94);
								v96 = bic_r(v83, v94);
								v97 = any(&v95);
								if v97 {
									v105 = i9e3881ca07606527(cx, fp.wrapping_add(37376), v95[0], v95[1], a0, a1[0], a1[1], v80[0], v80[1], a2, a3, a4[0], a4[1], 0u32);
									v108 = v105;
									break 'b14;
								} else {
									v108 = splat(v14 as u32);
									break 'b14;
								}
							}
							v110 = bsl_r(v83, bsl_r(v96, splat(0u32 as u32), v108), splat(0u32 as u32));
							v111 = orr_r(v47, v83);
							(v100, v101) = (v111, v110);
							break 'b11;
						} else {
							(v100, v101) = (v47, splat(0u32 as u32));
							break 'b11;
						}
					}
					v102 = bic_r(v59, v100);
					v103 = any(&v102);
					if v103 {
						v113 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v102, v51), 1);
						v116 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v113.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(4u32 as u32));
						v120 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v44), splat(2u32 as u32))));
						v123 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v102, v120), 1);
						v124 = ceq_r(v123, splat(4294967295u32 as u32));
						v126 = and_r(v116, v124);
						v127 = and_r(v102, v126);
						v128 = bsl_r(v127, splat(0u32 as u32), v101);
						v129 = orr_r(v100, v127);
						v130 = bic_r(v102, v129);
						v131 = any(&v130);
						if v131 {
							'b31: {
								v134 = v116;
								v135 = and_r(v130, v134);
								v136 = bic_r(v130, v134);
								v137 = any(&v135);
								if v137 {
									v140 = v124;
									v141 = bic_r(v135, v140);
									v142 = any(&v141);
									if v142 {
										v156 = fla((fp as u64).wrapping_add(43264), 80);
										icca6e903cb52d6e0(cx, fp.wrapping_add(46592), v141[0], v141[1], a0, v123[0], v123[1]);
										v158 = fla((fp as u64).wrapping_add(55296), 80);
										cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v141, 80);
										v161 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
										v162 = bsl_r(v141, v161, splat(0u32 as u32));
										v145 = v162;
										break 'b31;
									} else {
										v145 = splat(0u32 as u32);
										break 'b31;
									}
								} else {
									v145 = splat(v14 as u32);
									break 'b31;
								}
							}
							'b42: {
								v146 = bsl_r(v136, splat(0u32 as u32), v145);
								v147 = i86241acc8073d2db(cx, fp.wrapping_add(37376), v130[0], v130[1], v33, v79, v44[0], v44[1]);
								v148 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v130, v51), 1);
								v151 = ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v148.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(3u32 as u32));
								v152 = v151;
								v153 = and_r(v130, v152);
								v154 = any(&v153);
								if v154 {
									v165 = (((v68 as u64)) as *const u32).read_unaligned();
									v172 = (((v37.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v165.wrapping_mul(v39).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
									v175 = bsl_r(v153, splat(if ((((v172 as i32)) < (0i64 as i32))) { u32::MAX } else { 0 }), v151);
									v178 = v175;
									break 'b42;
								} else {
									v178 = v151;
									break 'b42;
								}
							}
							v179 = fla((fp as u64).wrapping_add(12544), 368);
							v180 = fla((fp as u64).wrapping_add(24320), 368);
							i811477af501658fb(cx, fp.wrapping_add(37376), v130[0], v130[1], a0, a1[0], a1[1], v44[0], v44[1], v78[0], v78[1]);
							v182 = fla((fp as u64).wrapping_add(72192), 368);
							cpyb((fp as u64).wrapping_add(24320), (fp as u64).wrapping_add(72192), &v130, 368);
							cpyb((fp as u64).wrapping_add(12544), (fp as u64).wrapping_add(24320), &v130, 368);
							{ let c0: R<4> = splat64(a0 as u64); i6ddc4acf246c580d(cx, fp.wrapping_add(37376), v130[0], v130[1], c0[0], c0[1], c0[2], c0[3], v179[0], v179[1], v179[2], v179[3], v44[0], v44[1], v147[0], v147[1]) };
							v186 = ic57dbe4108aa6490(cx, fp.wrapping_add(37376), v130[0], v130[1], v179[0], v179[1], v179[2], v179[3]);
							(v188, v189, v190, v191, v192) = (v130, v186, v129, splat(0u32 as u32), v128);
							'l47: loop {
								'b59: {
									v193 = any(&v188);
									if v193 {
										v202 = cne_r(v189, splat(4294967295u32 as u32));
										v203 = and_r(v188, v202);
										v204 = any(&v203);
										if v204 {
											'b74: {
												v207 = and_r(v203, v134);
												v208 = any(&v207);
												if v208 {
													'b80: {
														v211 = cge_r(v189, v146);
														v212 = v211;
														v213 = bic_r(v207, v212);
														v214 = any(&v213);
														if v214 {
															v224 = ia98e7abb1495838f(cx, fp.wrapping_add(37376), v213[0], v213[1], a0, v123[0], v123[1], v189[0], v189[1]);
															v226 = bsl_r(v213, ceq_r(v224, R([vdupq_n_u32(0); 2])), v211);
															v229 = v226;
															break 'b80;
														} else {
															v229 = v211;
															break 'b80;
														}
													}
													v230 = bsl_r(v207, v229, v116);
													v217 = v230;
													break 'b74;
												} else {
													v217 = v116;
													break 'b74;
												}
											}
											'b89: {
												v218 = v217;
												v219 = and_r(v203, v218);
												v220 = bic_r(v203, v219);
												v221 = bic_r(v220, v190);
												v222 = any(&v221);
												if v222 {
													v232 = i43c48405bfae87c0(cx, fp.wrapping_add(37376), v221[0], v221[1], a0, a1[0], a1[1], v44[0], v44[1], v78[0], v78[1], v189[0], v189[1]);
													v234 = ceq_r(v232, R([vdupq_n_u32(0); 2]));
													v235 = and_r(v221, v234);
													v236 = orr_r(v219, v235);
													v237 = bic_r(v221, v236);
													v238 = bic_r(v237, v190);
													v239 = any(&v238);
													if v239 {
														'b104: {
															v248 = cne_r(v147, splat(4294967295u32 as u32));
															v249 = v248;
															v250 = and_r(v238, v249);
															v251 = any(&v250);
															if v251 {
																v254 = i6723b2064d7f79a6(cx, fp.wrapping_add(37376), v250[0], v250[1], a0, v33, v79, v44[0], v44[1], v147[0], v147[1], v78[0], v78[1], v189[0], v189[1], v178[0], v178[1]);
																v256 = bsl_r(v250, ceq_r(v254, R([vdupq_n_u32(0); 2])), v248);
																v259 = v256;
																break 'b104;
															} else {
																v259 = v248;
																break 'b104;
															}
														}
														v260 = v259;
														v261 = and_r(v238, v260);
														v262 = orr_r(v236, v261);
														v263 = bic_r(v238, v262);
														v264 = bic_r(v263, v190);
														v265 = any(&v264);
														if v265 {
															v267 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat((1i64 as i32) as u32); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v264[0], v264[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v189[0], v189[1], c1[0], c1[1], a3, a4[0], a4[1], v191[0], v191[1]) };
															v268 = bsl_r(v264, v267, v191);
															if a2 {
																v271 = bsl_r(v264, v267, v192);
																v272 = orr_r(v190, v264);
																(v242, v243, v244) = (v272, v268, v271);
																break 'b89;
															} else {
																(v242, v243, v244) = (v190, v268, v192);
																break 'b89;
															}
														} else {
															(v242, v243, v244) = (v190, v191, v192);
															break 'b89;
														}
													} else {
														(v242, v243, v244) = (v190, v191, v192);
														break 'b89;
													}
												} else {
													(v242, v243, v244) = (v190, v191, v192);
													break 'b89;
												}
											}
											v245 = bic_r(v203, v242);
											v246 = any(&v245);
											if v246 {
												v275 = ic57dbe4108aa6490(cx, fp.wrapping_add(37376), v245[0], v245[1], v179[0], v179[1], v179[2], v179[3]);
												(v188, v189, v190, v191, v192) = (v245, v275, v242, v243, v244);
												continue 'l47;
											} else {
												(v195, v196, v197) = (v242, v243, v244);
												break 'b59;
											}
										} else {
											(v195, v196, v197) = (v190, v191, v192);
											break 'b59;
										}
									} else {
										(v195, v196, v197) = (v190, v191, v192);
										break 'b59;
									}
								}
								v198 = bic_r(v130, v195);
								v199 = any(&v198);
								if v199 {
									'b83: {
										v279 = cne_r(v147, splat(4294967295u32 as u32));
										v280 = and_r(v198, v279);
										v281 = bic_r(v198, v279);
										v282 = any(&v280);
										if v282 {
											v285 = ie79dc00ea709ba70(cx, fp.wrapping_add(37376), v280[0], v280[1], a0, a1[0], a1[1], v147[0], v147[1], a2, a3, a4[0], a4[1], v196[0], v196[1]);
											v288 = v285;
											break 'b83;
										} else {
											v288 = splat(v14 as u32);
											break 'b83;
										}
									}
									v290 = bsl_r(v198, bsl_r(v281, v196, v288), v197);
									v291 = orr_r(v195, v198);
									(v87, v88, v89) = (v291, v290, v196);
									break 'b8;
								} else {
									(v87, v88, v89) = (v195, v197, v196);
									break 'b8;
								}
							}
						} else {
							(v87, v88, v89) = (v129, v128, splat(0u32 as u32));
							break 'b8;
						}
					} else {
						(v87, v88, v89) = (v100, v101, splat(0u32 as u32));
						break 'b8;
					}
				} else {
					(v87, v88, v89) = (v47, splat(0u32 as u32), splat(0u32 as u32));
					break 'b8;
				}
			}
			v90 = bic_r(v48, v87);
			v91 = any(&v90);
			if v91 {
				'b23: {
					v293 = a0.wrapping_add(208u64);
					v294 = i2dd86d2bc222c0dc(cx, fp.wrapping_add(37376), v90[0], v90[1], v33, v293, v44[0], v44[1]);
					v296 = cne_r(v294, splat(4294967295u32 as u32));
					v297 = and_r(v90, v296);
					v298 = any(&v297);
					if v298 {
						v301 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v301 as u64) as *mut u8, 56);
						v303 = (fp as u64).wrapping_add(37384);
						v304 = (((v303 as u64)) as *const u64).read_unaligned();
						v306 = add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), v294));
						v309 = ldg_u32_o((0u64.wrapping_add((v304 as u64))) as *const u8, ix_on(v297, v306), 1);
						v310 = i737ba284632ba81a(cx, fp.wrapping_add(37376), v297[0], v297[1], v293, v294[0], v294[1]);
						v312 = cge_r(v309, v310);
						v313 = and_r(v297, v312);
						v314 = bsl_r(v313, splat(0u32 as u32), v88);
						v315 = orr_r(v87, v313);
						v316 = bic_r(v297, v315);
						v317 = any(&v316);
						if v317 {
							v326 = (fp as u64).wrapping_add(43008);
							core::ptr::copy((v293 as u64) as *const u8, (v326 as u64) as *mut u8, 56);
							v328 = (((v326 as u64)) as *const u64).read_unaligned();
							v329 = (fp as u64).wrapping_add(43040);
							v330 = (((v329 as u64)) as *const u32).read_unaligned();
							v331 = add_r(splat(v330 as u32), v294);
							v335 = ldg_u32_o((0u64.wrapping_add((v328 as u64))) as *const u8, ix_on(v316, v331), 4);
							v336 = if29bf7ac1a461212(cx, fp.wrapping_add(45568), v316[0], v316[1], a0, v335[0], v335[1]);
							(v339, v340, v341, v342, v343) = (v316, v309, v315, v89, v314);
							'l26: loop {
								'b40: {
									v344 = any(&v339);
									if v344 {
										v354 = clt_r(v340, v310);
										v355 = and_r(v339, v354);
										v356 = any(&v355);
										if v356 {
											'b48: {
												v359 = i8de33ad058794304(cx, fp.wrapping_add(37376), v355[0], v355[1], a0);
												if ((v359 != 0u64)) {
													{ let b = bits(&v355); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v359.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
													break 'b48;
												} else {
													break 'b48;
												}
											}
											'b62: {
												v367 = { let c0: R<4> = splat64(a0 as u64); i198366c4feb1c6d6(cx, fp.wrapping_add(37376), v355[0], v355[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v336[0], v336[1], v336[2], v336[3], v340[0], v340[1]) };
												v369 = ceq_r(v367, R([vdupq_n_u32(0); 2]));
												v370 = and_r(v355, v369);
												v371 = bic_r(v355, v370);
												v372 = bic_r(v371, v341);
												v373 = any(&v372);
												if v373 {
													v376 = lda_u64(add64(v336, splat64(600u64 as u64)), v372);
													v382 = lda_u32(add64(v336, add64(v376, cat_w(mul_r(splat(4u32 as u32), v340), R([vdupq_n_u32(0); 2])))), v372);
													v383 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v372[0], v372[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v340[0], v340[1], v382[0], v382[1], a3, a4[0], a4[1], v342[0], v342[1]) };
													v384 = bsl_r(v372, v383, v342);
													if a2 {
														v393 = bsl_r(v372, v383, v343);
														v394 = orr_r(v341, v372);
														(v387, v388, v389) = (v394, v384, v393);
														break 'b62;
													} else {
														(v387, v388, v389) = (v341, v384, v343);
														break 'b62;
													}
												} else {
													(v387, v388, v389) = (v341, v342, v343);
													break 'b62;
												}
											}
											v390 = bic_r(v355, v387);
											v391 = any(&v390);
											if v391 {
												v397 = add_r(v340, splat(1u32 as u32));
												(v339, v340, v341, v342, v343) = (v390, v397, v387, v388, v389);
												continue 'l26;
											} else {
												(v346, v347, v348) = (v387, v388, v389);
												break 'b40;
											}
										} else {
											(v346, v347, v348) = (v341, v342, v343);
											break 'b40;
										}
									} else {
										(v346, v347, v348) = (v341, v342, v343);
										break 'b40;
									}
								}
								v349 = bic_r(v316, v346);
								v350 = bsl_r(v349, v347, v348);
								v351 = orr_r(v346, v349);
								(v320, v321, v322) = (v351, v350, v347);
								break 'b23;
							}
						} else {
							(v320, v321, v322) = (v315, v314, v89);
							break 'b23;
						}
					} else {
						(v320, v321, v322) = (v87, v88, v89);
						break 'b23;
					}
				}
				v323 = bic_r(v90, v320);
				v324 = any(&v323);
				if v324 {
					'b41: {
						v400 = (fp as u64).wrapping_add(37376);
						core::ptr::copy((v293 as u64) as *const u8, (v400 as u64) as *mut u8, 56);
						v402 = (fp as u64).wrapping_add(37416);
						v403 = (((v402 as u64)) as *const u32).read_unaligned();
						v404 = (v403 <= 1u32);
						if v404 {
							v412 = v404;
							break 'b41;
						} else {
							v408 = (fp as u64).wrapping_add(37420);
							v409 = (((v408 as u64)) as *const u32).read_unaligned();
							v410 = (v409 == 2u32);
							v412 = v410;
							break 'b41;
						}
					}
					if ((!v412)) {
						v415 = bsl_r(v323, splat(0u32 as u32), v321);
						v63 = v415;
						break 'b5;
					} else {
						if v324 {
							'b63: {
								v418 = mul_r(splat(8u32 as u32), v44);
								v421 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(2u32 as u32))));
								v424 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v421), 1);
								v427 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v418, splat(3u32 as u32))));
								v430 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v323, v427), 1);
								v431 = ceq_r(v424, splat(4294967295u32 as u32));
								v432 = v431;
								v433 = bic_r(v323, v432);
								v434 = any(&v433);
								if v434 {
									v437 = fla((fp as u64).wrapping_add(43264), 80);
									icca6e903cb52d6e0(cx, fp.wrapping_add(46592), v433[0], v433[1], a0, v424[0], v424[1]);
									v439 = fla((fp as u64).wrapping_add(55296), 80);
									cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v433, 80);
									v442 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
									v443 = bsl_r(v433, v442, splat(0u32 as u32));
									v446 = v443;
									break 'b63;
								} else {
									v446 = splat(0u32 as u32);
									break 'b63;
								}
							}
							'b79: {
								v447 = ld_u32((0u64.wrapping_add((v35 as u64))) as *const u8, ix_on(v323, v51), 1);
								v451 = cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v447.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32));
								v452 = bic_r(v323, v451);
								v454 = bsl_r(v452, splat((1i64 as i32) as u32), splat((-1i64 as i32) as u32));
								v455 = id6568554ac4a2a3f(cx, fp.wrapping_add(37376), v323[0], v323[1], a0);
								v456 = v454;
								v457 = i054c7c4396d495e1(cx, fp.wrapping_add(37376), v323[0], v323[1], v293, v456[0], v456[1], v455);
								v458 = sub_r(R([vdupq_n_u32(0); 2]), v456);
								v459 = i054c7c4396d495e1(cx, fp.wrapping_add(37376), v323[0], v323[1], v293, v458[0], v458[1], v455);
								v461 = ceq_r(v430, splat(4294967295u32 as u32));
								v462 = and_r(v323, v461);
								v463 = any(&v462);
								if v463 {
									v467 = orr_r(v431, ceq_r(v459, R([vdupq_n_u32(0); 2])));
									v468 = and_r(v462, v467);
									v469 = bsl_r(v468, splat(0u32 as u32), v321);
									v470 = orr_r(v320, v468);
									v471 = bic_r(v462, v470);
									v472 = any(&v471);
									if v472 {
										v481 = fla((fp as u64).wrapping_add(12800), 368);
										v482 = fla((fp as u64).wrapping_add(24576), 368);
										i96dfc4286e812e5a(cx, fp.wrapping_add(37376), v471[0], v471[1], a0, v424[0], v424[1]);
										v484 = fla((fp as u64).wrapping_add(55296), 368);
										cpyb((fp as u64).wrapping_add(24576), (fp as u64).wrapping_add(55296), &v471, 368);
										cpyb((fp as u64).wrapping_add(12800), (fp as u64).wrapping_add(24576), &v471, 368);
										v487 = ic57dbe4108aa6490(cx, fp.wrapping_add(37376), v471[0], v471[1], v481[0], v481[1], v481[2], v481[3]);
										(v490, v491, v492, v493, v494) = (v471, v487, v470, v322, v469);
										'l84: loop {
											'b100: {
												v495 = any(&v490);
												if v495 {
													v505 = cne_r(v491, splat(4294967295u32 as u32));
													v506 = and_r(v490, v505);
													v507 = any(&v506);
													if v507 {
														'b110: {
															v510 = i43c48405bfae87c0(cx, fp.wrapping_add(37376), v506[0], v506[1], a0, a1[0], a1[1], v44[0], v44[1], v424[0], v424[1], v491[0], v491[1]);
															v511 = ceq_r(v510, R([vdupq_n_u32(0); 2]));
															v512 = v511;
															v513 = bic_r(v506, v512);
															v514 = any(&v513);
															if v514 {
																v517 = id0f3dd1f4936ec2a(cx, fp.wrapping_add(37376), v513[0], v513[1], a0, a1[0], a1[1], v44[0], v44[1], v491[0], v491[1], (-1i64 as i32));
																v519 = bsl_r(v513, ceq_r(v517, R([vdupq_n_u32(0); 2])), v511);
																v522 = v519;
																break 'b110;
															} else {
																v522 = v511;
																break 'b110;
															}
														}
														'b122: {
															v523 = v522;
															v524 = and_r(v506, v523);
															v525 = bic_r(v506, v524);
															v526 = bic_r(v525, v492);
															v527 = any(&v526);
															if v527 {
																v529 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v526[0], v526[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v491[0], v491[1], v458[0], v458[1], a3, a4[0], a4[1], v493[0], v493[1]) };
																v530 = bsl_r(v526, v529, v493);
																if a2 {
																	v539 = bsl_r(v526, v529, v494);
																	v540 = orr_r(v492, v526);
																	(v533, v534, v535) = (v540, v530, v539);
																	break 'b122;
																} else {
																	(v533, v534, v535) = (v492, v530, v494);
																	break 'b122;
																}
															} else {
																(v533, v534, v535) = (v492, v493, v494);
																break 'b122;
															}
														}
														v536 = bic_r(v506, v533);
														v537 = any(&v536);
														if v537 {
															v543 = ic57dbe4108aa6490(cx, fp.wrapping_add(37376), v536[0], v536[1], v481[0], v481[1], v481[2], v481[3]);
															(v490, v491, v492, v493, v494) = (v536, v543, v533, v534, v535);
															continue 'l84;
														} else {
															(v497, v498, v499) = (v533, v534, v535);
															break 'b100;
														}
													} else {
														(v497, v498, v499) = (v492, v493, v494);
														break 'b100;
													}
												} else {
													(v497, v498, v499) = (v492, v493, v494);
													break 'b100;
												}
											}
											v500 = bic_r(v471, v497);
											v501 = bsl_r(v500, v498, v499);
											v502 = orr_r(v497, v500);
											(v475, v476, v477) = (v502, v498, v501);
											break 'b79;
										}
									} else {
										(v475, v476, v477) = (v470, v322, v469);
										break 'b79;
									}
								} else {
									(v475, v476, v477) = (v320, v322, v321);
									break 'b79;
								}
							}
							v478 = bic_r(v323, v475);
							v479 = any(&v478);
							if v479 {
								'b103: {
									v546 = i8de33ad058794304(cx, fp.wrapping_add(37376), v478[0], v478[1], a0);
									v547 = v457;
									v548 = and_r(v478, v547);
									v549 = bic_r(v478, v547);
									v550 = any(&v548);
									if v550 {
										v553 = bic_r(v548, v461);
										v554 = any(&v553);
										if v554 {
											v560 = fla((fp as u64).wrapping_add(43264), 80);
											icca6e903cb52d6e0(cx, fp.wrapping_add(46592), v553[0], v553[1], a0, v430[0], v430[1]);
											v562 = fla((fp as u64).wrapping_add(55296), 80);
											cpyb((fp as u64).wrapping_add(43264), (fp as u64).wrapping_add(55296), &v553, 80);
											v565 = ld_u32(((fp as u64).wrapping_add(43264).wrapping_add(48u64)) as *const u8, iota(0), 80);
											v566 = bsl_r(v553, v565, splat(0u32 as u32));
											v557 = v566;
											break 'b103;
										} else {
											v557 = splat(0u32 as u32);
											break 'b103;
										}
									} else {
										v557 = splat(v14 as u32);
										break 'b103;
									}
								}
								v558 = bsl_r(v549, v446, v557);
								(v569, v570, v571, v572, v573) = (v478, v446, v475, v476, v477);
								'l107: loop {
									'b119: {
										v574 = any(&v569);
										if v574 {
											v583 = clt_r(v570, v558);
											v584 = and_r(v569, v583);
											v585 = any(&v584);
											if v585 {
												'b129: {
													if ((v546 != 0u64)) {
														{ let b = bits(&v584); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
														break 'b129;
													} else {
														break 'b129;
													}
												}
												'b135: {
													v595 = ia98e7abb1495838f(cx, fp.wrapping_add(37376), v584[0], v584[1], a0, v430[0], v430[1], v570[0], v570[1]);
													v596 = ceq_r(v595, R([vdupq_n_u32(0); 2]));
													v597 = v596;
													v598 = bic_r(v584, v597);
													v599 = any(&v598);
													if v599 {
														v601 = i43c48405bfae87c0(cx, fp.wrapping_add(37376), v598[0], v598[1], a0, a1[0], a1[1], v44[0], v44[1], v430[0], v430[1], v570[0], v570[1]);
														v603 = bsl_r(v598, ceq_r(v601, R([vdupq_n_u32(0); 2])), v596);
														v606 = v603;
														break 'b135;
													} else {
														v606 = v596;
														break 'b135;
													}
												}
												'b143: {
													v607 = v606;
													v608 = bic_r(v584, v607);
													v609 = any(&v608);
													if v609 {
														v611 = id0f3dd1f4936ec2a(cx, fp.wrapping_add(37376), v608[0], v608[1], a0, a1[0], a1[1], v44[0], v44[1], v570[0], v570[1], (1i64 as i32));
														v613 = bsl_r(v608, ceq_r(v611, R([vdupq_n_u32(0); 2])), v606);
														v616 = v613;
														break 'b143;
													} else {
														v616 = v606;
														break 'b143;
													}
												}
												'b152: {
													v617 = v616;
													v618 = and_r(v584, v617);
													v619 = bic_r(v584, v618);
													v620 = bic_r(v619, v571);
													v621 = any(&v620);
													if v621 {
														v623 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v620[0], v620[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v570[0], v570[1], v456[0], v456[1], a3, a4[0], a4[1], v572[0], v572[1]) };
														v624 = bsl_r(v620, v623, v572);
														if a2 {
															v633 = bsl_r(v620, v623, v573);
															v634 = orr_r(v571, v620);
															(v627, v628, v629) = (v634, v624, v633);
															break 'b152;
														} else {
															(v627, v628, v629) = (v571, v624, v573);
															break 'b152;
														}
													} else {
														(v627, v628, v629) = (v571, v572, v573);
														break 'b152;
													}
												}
												v630 = bic_r(v584, v627);
												v631 = any(&v630);
												if v631 {
													v637 = add_r(v570, splat(1u32 as u32));
													(v569, v570, v571, v572, v573) = (v630, v637, v627, v628, v629);
													continue 'l107;
												} else {
													(v576, v577, v578) = (v627, v628, v629);
													break 'b119;
												}
											} else {
												(v576, v577, v578) = (v571, v572, v573);
												break 'b119;
											}
										} else {
											(v576, v577, v578) = (v571, v572, v573);
											break 'b119;
										}
									}
									v579 = bic_r(v478, v576);
									v580 = any(&v579);
									if v580 {
										v642 = orr_r(v431, ceq_r(v459, R([vdupq_n_u32(0); 2])));
										v643 = and_r(v579, v642);
										v644 = bsl_r(v643, v577, v578);
										v645 = orr_r(v576, v643);
										v646 = bic_r(v579, v645);
										v647 = any(&v646);
										if v647 {
											(v652, v653) = (v646, v430);
											'l134: loop {
												'b142: {
													v654 = any(&v652);
													if v654 {
														v661 = cne_r(v653, splat(4294967295u32 as u32));
														v664 = and_r(v661, cne_r(v653, v424));
														v665 = and_r(v652, v664);
														v666 = any(&v665);
														if v666 {
															v669 = fla((fp as u64).wrapping_add(13312), 80);
															icca6e903cb52d6e0(cx, fp.wrapping_add(37376), v665[0], v665[1], a0, v653[0], v653[1]);
															v671 = fla((fp as u64).wrapping_add(46080), 80);
															cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(46080), &v665, 80);
															v674 = ld_u32(((fp as u64).wrapping_add(13312).wrapping_add(52u64)) as *const u8, iota(0), 80);
															v675 = bsl_r(v665, v674, v653);
															v676 = bic_r(v665, v645);
															(v652, v653) = (v676, v675);
															continue 'l134;
														} else {
															break 'b142;
														}
													} else {
														break 'b142;
													}
												}
												'b149: {
													v657 = ceq_r(v653, v424);
													v658 = and_r(v646, v657);
													v659 = any(&v658);
													if v659 {
														v679 = bsl_r(v658, v430, v653);
														(v688, v689, v690, v691, v692, v693) = (v658, v679, splat(v14 as u32), v645, v577, v644);
														'l148: loop {
															'b161: {
																v694 = any(&v688);
																if v694 {
																	v701 = cne_r(v689, v424);
																	v702 = and_r(v688, v701);
																	v703 = any(&v702);
																	if v703 {
																		v706 = fla((fp as u64).wrapping_add(13312), 80);
																		v707 = fla((fp as u64).wrapping_add(15872), 80);
																		icca6e903cb52d6e0(cx, fp.wrapping_add(37376), v702[0], v702[1], a0, v689[0], v689[1]);
																		v709 = fla((fp as u64).wrapping_add(46080), 80);
																		cpyb((fp as u64).wrapping_add(15872), (fp as u64).wrapping_add(46080), &v702, 80);
																		cpyb((fp as u64).wrapping_add(13312), (fp as u64).wrapping_add(15872), &v702, 80);
																		v713 = ld_u32(((fp as u64).wrapping_add(15872).wrapping_add(52u64)) as *const u8, iota(0), 80);
																		v714 = bsl_r(v702, v713, v690);
																		v715 = ibd74880c34c9257c(cx, fp.wrapping_add(37376), v702[0], v702[1], v706[0], v706[1], v706[2], v706[3]);
																		(v718, v719, v720, v721, v722) = (v702, 0u32, v691, v692, v693);
																		'l163: loop {
																			'b173: {
																				v723 = any(&v718);
																				if v723 {
																					v732 = clt_r(splat(v719 as u32), v715);
																					v733 = and_r(v718, v732);
																					v734 = any(&v733);
																					if v734 {
																						'b179: {
																							if ((v546 != 0u64)) {
																								{ let b = bits(&v733); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																								break 'b179;
																							} else {
																								break 'b179;
																							}
																						}
																						'b185: {
																							v744 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v719 as u32); i885b00cc47e5db69(cx, fp.wrapping_add(37376), v733[0], v733[1], c0[0], c0[1], c0[2], c0[3], v706[0], v706[1], v706[2], v706[3], c1[0], c1[1]) };
																							v745 = ceq_r(v744, splat(4294967295u32 as u32));
																							v747 = orr_r(v745, cge_r(v744, v446));
																							v748 = v747;
																							v749 = bic_r(v733, v748);
																							v750 = any(&v749);
																							if v750 {
																								v752 = ia98e7abb1495838f(cx, fp.wrapping_add(37376), v749[0], v749[1], a0, v714[0], v714[1], v744[0], v744[1]);
																								v754 = bsl_r(v749, ceq_r(v752, R([vdupq_n_u32(0); 2])), v747);
																								v757 = v754;
																								break 'b185;
																							} else {
																								v757 = v747;
																								break 'b185;
																							}
																						}
																						'b191: {
																							v758 = v757;
																							v759 = bic_r(v733, v758);
																							v760 = any(&v759);
																							if v760 {
																								v762 = i43c48405bfae87c0(cx, fp.wrapping_add(37376), v759[0], v759[1], a0, a1[0], a1[1], v44[0], v44[1], v424[0], v424[1], v744[0], v744[1]);
																								v764 = bsl_r(v759, ceq_r(v762, R([vdupq_n_u32(0); 2])), v757);
																								v767 = v764;
																								break 'b191;
																							} else {
																								v767 = v757;
																								break 'b191;
																							}
																						}
																						'b197: {
																							v768 = v767;
																							v769 = bic_r(v733, v768);
																							v770 = any(&v769);
																							if v770 {
																								v772 = id0f3dd1f4936ec2a(cx, fp.wrapping_add(37376), v769[0], v769[1], a0, a1[0], a1[1], v44[0], v44[1], v744[0], v744[1], (-1i64 as i32));
																								v774 = bsl_r(v769, ceq_r(v772, R([vdupq_n_u32(0); 2])), v767);
																								v777 = v774;
																								break 'b197;
																							} else {
																								v777 = v767;
																								break 'b197;
																							}
																						}
																						'b207: {
																							v778 = v777;
																							v779 = and_r(v733, v778);
																							v780 = bic_r(v733, v779);
																							v781 = bic_r(v780, v720);
																							v782 = any(&v781);
																							if v782 {
																								v784 = { let c0: R<4> = splat64(a0 as u64); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v781[0], v781[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], v744[0], v744[1], v458[0], v458[1], a3, a4[0], a4[1], v721[0], v721[1]) };
																								v785 = bsl_r(v781, v784, v721);
																								if a2 {
																									v794 = bsl_r(v781, v784, v722);
																									v795 = orr_r(v720, v781);
																									(v788, v789, v790) = (v795, v785, v794);
																									break 'b207;
																								} else {
																									(v788, v789, v790) = (v720, v785, v722);
																									break 'b207;
																								}
																							} else {
																								(v788, v789, v790) = (v720, v721, v722);
																								break 'b207;
																							}
																						}
																						v791 = bic_r(v733, v788);
																						v792 = any(&v791);
																						if v792 {
																							v798 = v719.wrapping_add(1u32);
																							(v718, v719, v720, v721, v722) = (v791, v798, v788, v789, v790);
																							continue 'l163;
																						} else {
																							(v725, v726, v727) = (v788, v789, v790);
																							break 'b173;
																						}
																					} else {
																						(v725, v726, v727) = (v720, v721, v722);
																						break 'b173;
																					}
																				} else {
																					(v725, v726, v727) = (v720, v721, v722);
																					break 'b173;
																				}
																			}
																			v728 = bic_r(v702, v725);
																			v729 = bsl_r(v728, v714, v689);
																			(v688, v689, v690, v691, v692, v693) = (v728, v729, v714, v725, v726, v727);
																			continue 'l148;
																		}
																	} else {
																		break 'b161;
																	}
																} else {
																	break 'b161;
																}
															}
															v696 = bic_r(v658, v691);
															v697 = bsl_r(v696, v692, v693);
															v698 = orr_r(v691, v696);
															(v682, v683, v684) = (v698, v692, v697);
															break 'b149;
														}
													} else {
														(v682, v683, v684) = (v645, v577, v644);
														break 'b149;
													}
												}
												v685 = bic_r(v646, v682);
												v686 = any(&v685);
												if v686 {
													(v803, v804, v805, v806, v807) = (v685, 0u32, v682, v683, v684);
													'l162: loop {
														'b170: {
															v808 = any(&v803);
															if v808 {
																v817 = clt_r(splat(v804 as u32), v446);
																v818 = and_r(v803, v817);
																v819 = any(&v818);
																if v819 {
																	'b178: {
																		if ((v546 != 0u64)) {
																			{ let b = bits(&v818); if b != 0 { let x = (1u32 as u32); let _ = AtomicU32::from_ptr((v546.wrapping_add(4u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed); } }
																			break 'b178;
																		} else {
																			break 'b178;
																		}
																	}
																	'b184: {
																		v829 = i17c1c28a9dc2fd82(cx, fp.wrapping_add(37376), v818[0], v818[1], a0, v424[0], v424[1], v804);
																		v830 = ceq_r(v829, R([vdupq_n_u32(0); 2]));
																		v831 = v830;
																		v832 = bic_r(v818, v831);
																		v833 = any(&v832);
																		if v833 {
																			v835 = i17c1c28a9dc2fd82(cx, fp.wrapping_add(37376), v832[0], v832[1], a0, v430[0], v430[1], v804);
																			v836 = bsl_r(v832, v835, v830);
																			v839 = v836;
																			break 'b184;
																		} else {
																			v839 = v830;
																			break 'b184;
																		}
																	}
																	'b190: {
																		v840 = v839;
																		v841 = bic_r(v818, v840);
																		v842 = any(&v841);
																		if v842 {
																			v844 = i30bd659adf7917ea(cx, fp.wrapping_add(37376), v841[0], v841[1], a0, a1[0], a1[1], v44[0], v44[1], v424[0], v424[1], v804);
																			v846 = bsl_r(v841, ceq_r(v844, R([vdupq_n_u32(0); 2])), v839);
																			v849 = v846;
																			break 'b190;
																		} else {
																			v849 = v839;
																			break 'b190;
																		}
																	}
																	'b196: {
																		v850 = v849;
																		v851 = bic_r(v818, v850);
																		v852 = any(&v851);
																		if v852 {
																			v854 = ia3176edddb8115c8(cx, fp.wrapping_add(37376), v851[0], v851[1], a0, a1[0], a1[1], v44[0], v44[1], v804, (-1i64 as i32));
																			v856 = bsl_r(v851, ceq_r(v854, R([vdupq_n_u32(0); 2])), v849);
																			v859 = v856;
																			break 'b196;
																		} else {
																			v859 = v849;
																			break 'b196;
																		}
																	}
																	'b204: {
																		v860 = v859;
																		v861 = and_r(v818, v860);
																		v862 = bic_r(v818, v861);
																		v863 = bic_r(v862, v805);
																		v864 = any(&v863);
																		if v864 {
																			v866 = { let c0: R<4> = splat64(a0 as u64); let c1: R<2> = splat(v804 as u32); ie1793307ce53ee43(cx, fp.wrapping_add(37376), v863[0], v863[1], c0[0], c0[1], c0[2], c0[3], a1[0], a1[1], c1[0], c1[1], v458[0], v458[1], a3, a4[0], a4[1], v806[0], v806[1]) };
																			v867 = bsl_r(v863, v866, v806);
																			if a2 {
																				v876 = bsl_r(v863, v866, v807);
																				v877 = orr_r(v805, v863);
																				(v870, v871, v872) = (v877, v867, v876);
																				break 'b204;
																			} else {
																				(v870, v871, v872) = (v805, v867, v807);
																				break 'b204;
																			}
																		} else {
																			(v870, v871, v872) = (v805, v806, v807);
																			break 'b204;
																		}
																	}
																	v873 = bic_r(v818, v870);
																	v874 = any(&v873);
																	if v874 {
																		v880 = v804.wrapping_add(1u32);
																		(v803, v804, v805, v806, v807) = (v873, v880, v870, v871, v872);
																		continue 'l162;
																	} else {
																		(v810, v811, v812) = (v870, v871, v872);
																		break 'b170;
																	}
																} else {
																	(v810, v811, v812) = (v805, v806, v807);
																	break 'b170;
																}
															} else {
																(v810, v811, v812) = (v805, v806, v807);
																break 'b170;
															}
														}
														v813 = bic_r(v685, v810);
														v814 = bsl_r(v813, v811, v812);
														v63 = v814;
														break 'b5;
													}
												} else {
													v63 = v684;
													break 'b5;
												}
											}
										} else {
											v63 = v644;
											break 'b5;
										}
									} else {
										v63 = v578;
										break 'b5;
									}
								}
							} else {
								v63 = v477;
								break 'b5;
							}
						} else {
							v63 = v321;
							break 'b5;
						}
					}
				} else {
					v63 = v321;
					break 'b5;
				}
			} else {
				v63 = v88;
				break 'b5;
			}
		} else {
			v63 = splat(0u32 as u32);
			break 'b5;
		}
	}
	return v63;
}

/// `wv_map_holds`, called.
pub(super) unsafe extern "C" fn icad8bc60728fa168(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1]);
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v21: bool;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v33: R<4>;
	let mut v34: R<2>;
	let mut v40: R<2>;
	let mut v47: R<2>;
	let mut v48: R<4>;
	let mut v54: R<2>;
	let mut v62: R<2>;
	let mut v63: u32;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v66: bool;
	let mut v59: R<2>;
	let mut v60: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v104: R<2>;
	let mut v105: R<4>;
	let mut v110: R<2>;
	let mut v111: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v108: R<2>;
	let mut v80: R<4>;
	let mut v84: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v114: bool;
	let mut v94: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v127: R<4>;
	let mut v131: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v141: u32;
	'b4: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v21 = false;
		v25 = sub_r(and_r(a4, splat(268435455u32 as u32)), splat(1u32 as u32));
		v28 = cne_r(and_r(a4, splat(2147483648u32 as u32)), splat(0u32 as u32));
		v29 = and_r(v2, v28);
		v30 = any(&v29);
		if v30 {
			v32 = add64(a2, splat64(8u64 as u64));
			v33 = lda_u64(v32, v29);
			v34 = mul_r(splat(8u32 as u32), v25);
			v40 = lda_u32_o(add64(v33, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v47 = lda_u32_o(add64(a1, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v40), splat(2u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			v48 = lda_u64(v32, v29);
			v54 = lda_u32_o(add64(v48, cat_w(add_r(splat(480u32 as u32), mul_r(splat(4u32 as u32), add_r(v34, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v29);
			(v62, v63, v64, v65) = (v29, 0u32, splat(if v21 { u32::MAX } else { 0 }), v14);
			'l3: loop {
				'b11: {
					v66 = any(&v62);
					if v66 {
						v75 = clt_r(splat(v63 as u32), a6);
						v76 = and_r(v62, v75);
						v77 = any(&v76);
						if v77 {
							v80 = { let c0: R<2> = splat(v63 as u32); id5dfb3e41d002c19(cx, fp.wrapping_add(10752), v76[0], v76[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v40[0], v40[1], v47[0], v47[1], v54[0], v54[1], c0[0], c0[1]) };
							v84 = lda_u64(add64(a5, splat64((((v63 as u64)).wrapping_mul(8u64)) as u64)), v76);
							v86 = ne64(v80, v84);
							v87 = and_r(v76, v86);
							v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v64);
							v89 = orr_r(v65, v87);
							v90 = bic_r(v76, v89);
							v91 = any(&v90);
							if v91 {
								v94 = v63.wrapping_add(1u32);
								(v62, v63, v64, v65) = (v90, v94, v88, v89);
								continue 'l3;
							} else {
								(v68, v69) = (v89, v88);
								break 'b11;
							}
						} else {
							(v68, v69) = (v65, v64);
							break 'b11;
						}
					} else {
						(v68, v69) = (v65, v64);
						break 'b11;
					}
				}
				v70 = bic_r(v29, v68);
				v71 = bsl_r(v70, splat(if true { u32::MAX } else { 0 }), v69);
				v72 = orr_r(v68, v70);
				(v57, v58) = (v72, v71);
				break 'b4;
			}
		} else {
			(v57, v58) = (v14, splat(if v21 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	'b13: {
		v59 = bic_r(v2, v57);
		v60 = any(&v59);
		if v60 {
			v97 = lda_u64(a2, v59);
			v99 = lda_u32(add64(a2, splat64(32u64 as u64)), v59);
			v104 = lda_u32_o(add64(v97, mul64(cat_w(add_r(v99, a3), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64))), v59);
			v105 = iac68457e1027d9d1(cx, fp.wrapping_add(18944), v59[0], v59[1], a0[0], a0[1], a0[2], a0[3], v104[0], v104[1]);
			(v110, v111, v112, v113) = (v59, 0u32, v58, v57);
			'l12: loop {
				'b20: {
					v114 = any(&v110);
					if v114 {
						v122 = clt_r(splat(v111 as u32), a6);
						v123 = and_r(v110, v122);
						v124 = any(&v123);
						if v124 {
							v127 = { let c0: R<2> = splat(v111 as u32); i6df3337434839141(cx, fp.wrapping_add(10752), v123[0], v123[1], v105[0], v105[1], v105[2], v105[3], v25[0], v25[1], c0[0], c0[1]) };
							v131 = lda_u64(add64(a5, splat64((((v111 as u64)).wrapping_mul(8u64)) as u64)), v123);
							v133 = ne64(v127, v131);
							v134 = and_r(v123, v133);
							v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v112);
							v136 = orr_r(v113, v134);
							v137 = bic_r(v123, v136);
							v138 = any(&v137);
							if v138 {
								v141 = v111.wrapping_add(1u32);
								(v110, v111, v112, v113) = (v137, v141, v135, v136);
								continue 'l12;
							} else {
								(v116, v117) = (v136, v135);
								break 'b20;
							}
						} else {
							(v116, v117) = (v113, v112);
							break 'b20;
						}
					} else {
						(v116, v117) = (v113, v112);
						break 'b20;
					}
				}
				v118 = bic_r(v59, v116);
				v119 = bsl_r(v118, splat(if true { u32::MAX } else { 0 }), v117);
				v108 = v119;
				break 'b13;
			}
		} else {
			v108 = v58;
			break 'b13;
		}
	}
	return v108;
}

