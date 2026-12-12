//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `consolidate_sort_items_inner`, called.
pub(super) unsafe extern "C" fn ibb83bf05aeeba8d5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i27b9f5f7815e2cad(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `wv_win`, called.
pub(super) unsafe extern "C" fn ibba151815624a266(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let mut v5: R<2>;
	let mut v38: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v88: R<2>;
	let mut v92: R<2>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v112: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<2>;
	let mut v132: R<4>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	'b3: {
		v5 = k;
		v38 = lda_u32_o(add64(a2, splat64(324u64 as u64)), v5);
		v45 = lda_u32_o(add64(a2, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v38, a3), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v5);
		v46 = { let c0: R<2> = splat(a4 as u32); i9d3c8b40de9f304e(cx, fp.wrapping_add(4096), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1], c0[0], c0[1]) };
		v47 = i40554298c78cedf5(cx, fp.wrapping_add(4096), v5[0], v5[1], a0[0], a0[1], a0[2], a0[3], v46[0], v46[1]);
		v48 = ceq_r(v47, R([vdupq_n_u32(0); 2]));
		v49 = v48;
		v50 = bic_r(v5, v49);
		v51 = any(&v50);
		if v51 {
			v53 = iea4651951698403d(cx, fp.wrapping_add(4096), v50[0], v50[1], a0[0], a0[1], a0[2], a0[3], v45[0], v45[1]);
			v55 = bsl_r(v50, ceq_r(v53, splat(0u32 as u32)), v48);
			v58 = v55;
			break 'b3;
		} else {
			v58 = v48;
			break 'b3;
		}
	}
	'b8: {
		v59 = v58;
		v60 = and_r(v5, v59);
		v61 = bic_r(v5, v60);
		v62 = any(&v61);
		if v62 {
			v64 = i6ee49689b8d65f93(cx, fp.wrapping_add(4096), v61[0], v61[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1], a4, a5);
			v65 = cne_r(v64, splat(4294967295u32 as u32));
			v67 = and_r(v65, cne_r(v64, splat(4294967294u32 as u32)));
			v69 = and_r(v67, cne_r(v64, splat(4294967293u32 as u32)));
			v73 = ceq_r(and_r(v69, cne_r(v64, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 2]));
			v74 = and_r(v61, v73);
			v75 = orr_r(v60, v74);
			v76 = bic_r(v61, v75);
			v77 = any(&v76);
			if v77 {
				v83 = lda_u32(add64(a0, splat64(520u64 as u64)), v76);
				v88 = lda_u32_o(add64(a0, cat_w(add_r(v83, mul_r(splat(4u32 as u32), v45)), R([vdupq_n_u32(0); 2]))), v76);
				v92 = lda_u32_o(add64(a0, cat_w(add_r(v88, splat(36u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				v96 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				v98 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v96, splat(255u32 as u32)).0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
				v100 = lda_u32(add64(a0, splat64(584u64 as u64)), v76);
				v106 = lda_u32_o(add64(a0, cat_w(add_r(add_r(splat(2560u32 as u32), mul_r(splat(24u32 as u32), v92)), splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				v108 = add_r(v100, mul_r(splat(184u32 as u32), v106));
				v112 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				sta_u32(a6, v76, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v112, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) }));
				v116 = add64(a6, splat64(4u64 as u64));
				v120 = lda_u32_o(add64(a0, cat_w(add_r(v46, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				sta_u32(v116, v76, sub_r(v120, splat(1u32 as u32)));
				sta_u32(add64(a6, splat64(8u64 as u64)), v76, v96);
				v125 = add64(a6, splat64(12u64 as u64));
				v128 = { let c0: R<2> = add_r(sub_r(v96, splat(1u32 as u32)), splat(0u32 as u32)); id283bf94ed8b0df3(cx, fp.wrapping_add(4096), v76[0], v76[1], a1[0], a1[1], a1[2], a1[3], c0[0], c0[1]) };
				sta_u32(v125, v76, v128);
				sta_u32(add64(a6, splat64(16u64 as u64)), v76, v64);
				v132 = add64(a6, splat64(20u64 as u64));
				v138 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v108, mul_r(splat(184u32 as u32), v98)), splat(40u32 as u32)), R([vdupq_n_u32(0); 2]))), v76);
				sta_u32(v132, v76, v138);
				v140 = bsl_r(v76, splat(if true { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
				v80 = v140;
				break 'b8;
			} else {
				v80 = splat(if false { u32::MAX } else { 0 });
				break 'b8;
			}
		} else {
			v80 = splat(if false { u32::MAX } else { 0 });
			break 'b8;
		}
	}
	return v80;
}

/// `wv_xwalk`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibbe048e2ee97f836(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: bool, a4: u64, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v3: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v24: i32;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u64;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: bool;
	let mut v98: R<2>;
	let mut v100: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v126: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v127: bool;
	let mut v136: R<2>;
	let mut v139: u32;
	let mut v143: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: bool;
	let mut v162: R<2>;
	let mut v165: R<2>;
	let mut v167: R<2>;
	'b3: {
		v3 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v24 = 0i32;
		v29 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v31 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v33 = (((a0.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
		v34 = add_r(a2, splat(12u32 as u32));
		v36 = add64(splat64(v29 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
		v37 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v3, v34), 1);
		v40 = ceq_r(and_r(v37, splat(536870912u32 as u32)), splat(0u32 as u32));
		v41 = and_r(v3, v40);
		v42 = any(&v41);
		if v42 {
			v44 = i5ee0aa447616a966(cx, fp.wrapping_add(12288), v41[0], v41[1], a0, a1[0], a1[1], a2[0], a2[1], a3, a4, a5, false);
			(v47, v48) = (v41, v44);
			break 'b3;
		} else {
			(v47, v48) = (v14, splat(v15 as u32));
			break 'b3;
		}
	}
	'b8: {
		v49 = bic_r(v3, v47);
		v50 = any(&v49);
		if v50 {
			v52 = ld_u32((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v34), 1);
			v54 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v52.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
			v55 = add_r(a2, splat(4u32 as u32));
			v58 = ldg_u32_o((0u64.wrapping_add((v29 as u64))) as *const u8, ix_on(v49, v55), 1);
			v59 = i05ad92b8f2721b41(cx, fp.wrapping_add(12288), v49[0], v49[1], v31, v58[0], v58[1]);
			v61 = ceq_r(v59, splat(4294967295u32 as u32));
			v62 = and_r(v49, v61);
			v63 = bsl_r(v62, splat(0u32 as u32), v48);
			v64 = orr_r(v47, v62);
			v65 = bic_r(v49, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v72 = ceq_r(v54, splat(2u32 as u32));
					v73 = and_r(v65, v72);
					v74 = any(&v73);
					if v74 {
						v77 = i5ee0aa447616a966(cx, fp.wrapping_add(12288), v73[0], v73[1], a0, a1[0], a1[1], a2[0], a2[1], a3, a4, a5, true);
						v78 = bsl_r(v73, v77, v63);
						v79 = orr_r(v64, v73);
						(v82, v83) = (v79, v78);
						break 'b11;
					} else {
						(v82, v83) = (v64, v63);
						break 'b11;
					}
				}
				v84 = bic_r(v65, v82);
				v85 = any(&v84);
				if v85 {
					'b16: {
						v87 = i5ee0aa447616a966(cx, fp.wrapping_add(12288), v84[0], v84[1], a0, a1[0], a1[1], a2[0], a2[1], a3, a4, a5, false);
						if a3 {
							v90 = cgt_r(v87, splat(0u32 as u32));
							v93 = v90;
							break 'b16;
						} else {
							v93 = splat(if a3 { u32::MAX } else { 0 });
							break 'b16;
						}
					}
					'b19: {
						v94 = v93;
						v95 = bic_r(v84, v94);
						v96 = any(&v95);
						if v96 {
							v98 = if0605551193a0fdf(cx, fp.wrapping_add(12288), v95[0], v95[1], a0, a1[0], a1[1], a2[0], a2[1]);
							v100 = bsl_r(v95, ceq_r(v98, R([vdupq_n_u32(0); 2])), v93);
							v103 = v100;
							break 'b19;
						} else {
							v103 = v93;
							break 'b19;
						}
					}
					v104 = v103;
					v105 = and_r(v84, v104);
					v106 = bsl_r(v105, v87, v83);
					v107 = orr_r(v82, v105);
					v108 = bic_r(v84, v107);
					v109 = any(&v108);
					if v109 {
						'b26: {
							v112 = ceq_r(v54, splat(4u32 as u32));
							v113 = and_r(v108, v112);
							v114 = bic_r(v108, v112);
							v115 = any(&v113);
							if v115 {
								'b27: {
									v118 = i71b79dd9fd6794d3(cx, fp.wrapping_add(12288), v113[0], v113[1], a0, a1[0], a1[1], v59[0], v59[1], 1u32, (1i64 as i32));
									v119 = id4b20c2a224653be(cx, fp.wrapping_add(12288), v113[0], v113[1], a0, a1[0], a1[1], a2[0], a2[1], v59[0], v59[1], v118[0], v118[1], 4294967295u32, 4294967295u32);
									v120 = ceq_r(v119, R([vdupq_n_u32(0); 2]));
									v121 = v120;
									v122 = and_r(v113, v121);
									v123 = any(&v122);
									if v123 {
										v129 = i71b79dd9fd6794d3(cx, fp.wrapping_add(12288), v122[0], v122[1], a0, a1[0], a1[1], v59[0], v59[1], 0u32, (1i64 as i32));
										v130 = id4b20c2a224653be(cx, fp.wrapping_add(12288), v122[0], v122[1], a0, a1[0], a1[1], a2[0], a2[1], v59[0], v59[1], v129[0], v129[1], 4294967295u32, 4294967295u32);
										v132 = bsl_r(v122, ceq_r(v130, R([vdupq_n_u32(0); 2])), v120);
										v135 = v132;
										break 'b27;
									} else {
										v135 = v120;
										break 'b27;
									}
								}
								v136 = and_r(v135, splat(1));
								v126 = v136;
								break 'b26;
							} else {
								v126 = splat(v24 as u32);
								break 'b26;
							}
						}
						'b30: {
							v127 = any(&v114);
							if v127 {
								v139 = (((v33.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v143 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v139 as u32), a1), splat(2u32 as u32))));
								v146 = ldg_u32_o((0u64.wrapping_add((v33 as u64))) as *const u8, ix_on(v114, v143), 1);
								v148 = i9eb6c95c85e1876d(cx, fp.wrapping_add(12288), v114[0], v114[1], a0, a1[0], a1[1], v59[0], v59[1], v54[0], v54[1], v146[0], v146[1]);
								v149 = id4b20c2a224653be(cx, fp.wrapping_add(12288), v114[0], v114[1], a0, a1[0], a1[1], a2[0], a2[1], v59[0], v59[1], v148[0], v148[1], 4294967295u32, 4294967295u32);
								v152 = bsl_r(v114, and_r(ceq_r(v149, R([vdupq_n_u32(0); 2])), splat(1)), v126);
								v155 = v152;
								break 'b30;
							} else {
								v155 = v126;
								break 'b30;
							}
						}
						'b33: {
							v157 = cne_r(v155, R([vdupq_n_u32(0); 2]));
							v158 = and_r(v108, v157);
							v159 = bic_r(v108, v157);
							v160 = any(&v158);
							if v160 {
								v162 = { let c0: R<2> = splat(2147483647u32 as u32); let c1: R<2> = splat((1i64 as i32) as u32); i518f5a2b8599bc23(cx, fp.wrapping_add(12288), v158[0], v158[1], a0, a1[0], a1[1], a2[0], a2[1], c0[0], c0[1], c1[0], c1[1], a4, a5, v87[0], v87[1]) };
								v165 = v162;
								break 'b33;
							} else {
								v165 = splat(v15 as u32);
								break 'b33;
							}
						}
						v167 = bsl_r(v108, bsl_r(v159, v87, v165), v106);
						v69 = v167;
						break 'b8;
					} else {
						v69 = v106;
						break 'b8;
					}
				} else {
					v69 = v83;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = v48;
			break 'b8;
		}
	}
	return v69;
}

/// `wave_seed_open_inner`, called.
pub(super) unsafe extern "C" fn ibbeec7ca48e6ceab(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v23: R<2>;
	let mut v70: u32;
	let mut v72: u32;
	let mut v73: u32;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v81: u32;
	let mut v85: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v98: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: bool;
	let mut v110: bool;
	let mut v107: u32;
	let mut v108: bool;
	let mut v115: R<2>;
	let mut v120: u32;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: u32;
	let mut v137: u64;
	let mut v138: u64;
	let mut v139: u32;
	let mut v147: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v168: u32;
	let mut v173: bool;
	let mut v186: u64;
	let mut v188: u32;
	let mut v193: u32;
	let mut v250: bool;
	let mut v199: u64;
	let mut v201: u32;
	let mut v206: u32;
	let mut v256: bool;
	let mut v213: u32;
	let mut v262: bool;
	let mut v223: u32;
	let mut v231: u32;
	let mut v269: u32;
	let mut v270: u64;
	let mut v272: u32;
	let mut v273: u64;
	let mut v275: u32;
	let mut v276: u64;
	let mut v278: u32;
	let mut v279: u64;
	let mut v240: u32;
	v23 = k;
	v70 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v72 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3 as u64)) as *const u32).read_unaligned();
	v74 = (fp as u64).wrapping_add(7936);
	v75 = (fp as u64).wrapping_add(39936);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(23040), v23[0], v23[1], v74.wrapping_sub(v75));
	v78 = fla((fp as u64).wrapping_add(7936), 176);
	v79 = (l64(v78)[first(&v23) & 7] as u64);
	core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 176);
	v81 = i21caf6f2fed31640(cx, fp.wrapping_add(23040), v23[0], v23[1], a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v85 = i7ae4700ab417ae6a(cx, fp.wrapping_add(23040), v23[0], v23[1], v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v70) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v72) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v102 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v103 = (v102 != 0u32);
			if v103 {
				v110 = v103;
				break 'b5;
			} else {
				v107 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v108 = (v107 != 0u32);
				v110 = v108;
				break 'b5;
			}
		}
		if v110 {
			return ;
		} else {
			v115 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v120 = (((v99.wrapping_add((((0u32.wrapping_add(v73) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v122 = cge_r(v115, splat(v120 as u32));
			v123 = and_r(v23, v122);
			v124 = bic_r(v23, v123);
			v125 = any(&v124);
			if v125 {
				v128 = cne_r(v115, splat(0u32 as u32));
				v129 = and_r(v124, v128);
				v130 = orr_r(v123, v129);
				v131 = bic_r(v124, v130);
				v132 = any(&v131);
				if v132 {
					'b16: {
						v136 = (((v89.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v137 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v136);
						v138 = v92.wrapping_add(4u64);
						v139 = (((v138 as u64)) as *const u32).read_unaligned();
						if ((v139 != 0u32)) {
							'b17: {
								(((v137.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v137.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
								v147 = (((v138 as u64)) as *const u32).read_unaligned();
								if ((v147 == 1u32)) {
									(((v137.wrapping_add(328u64) as u64)) as *mut u64).write_unaligned(0u64);
									(((v137.wrapping_add(336u64) as u64)) as *mut u64).write_unaligned(0u64);
									(((v137.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
									(((v137.wrapping_add(376u64) as u64)) as *mut u64).write_unaligned(0u64);
									break 'b17;
								} else {
									break 'b17;
								}
							}
							'b24: {
								v186 = v137.wrapping_add(352u64);
								v188 = (((v92.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
								if ((v188 != 0u32)) {
									v193 = 1u32;
									break 'b24;
								} else {
									v193 = 0u32;
									break 'b24;
								}
							}
							'b31: {
								(((v186 as u64)) as *mut u32).write_unaligned(v193);
								(((v137.wrapping_add(356u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v137.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned(0u32);
								v199 = v137.wrapping_add(364u64);
								v201 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
								if ((v201 == 1u32)) {
									v206 = 0u32;
									break 'b31;
								} else {
									v206 = 1u32;
									break 'b31;
								}
							}
							'b39: {
								(((v199 as u64)) as *mut u32).write_unaligned(v206);
								(((v137.wrapping_add(368u64) as u64)) as *mut u32).write_unaligned(0u32);
								(((v137.wrapping_add(372u64) as u64)) as *mut u32).write_unaligned(0u32);
								if v132 {
									v213 = 0u32;
									'l38: loop {
										(((v137.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v213)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
										if v132 {
											v223 = v213.wrapping_add(1u32);
											if v132 {
												if ((v223 < 16u32)) {
													v213 = v223;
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
							if v132 {
								v231 = 0u32;
								'l50: loop {
									(((v137.wrapping_add(((448u32.wrapping_add(4u32.wrapping_mul(v231)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
									if v132 {
										v240 = v231.wrapping_add(1u32);
										if v132 {
											if ((v240 < 8u32)) {
												v231 = v240;
												continue 'l50;
											} else {
												break 'b16;
											}
										} else {
											break 'b16;
										}
									} else {
										break 'b16;
									}
								}
							} else {
								break 'b16;
							}
						} else {
							break 'b16;
						}
					}
					v152 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v153 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v152);
					v155 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v157 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v158 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v157);
					v160 = (((v89.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
					v161 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v160);
					v163 = (((v89.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
					v164 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v163);
					v165 = ic9ad3f9d3627c299(cx, fp.wrapping_add(23040), v131[0], v131[1], v153, v158, v137, v161, v164, v155);
					v167 = (((v153.wrapping_add(528u64) as u64)) as *const u32).read_unaligned();
					v168 = 4u32.wrapping_add(v167);
					v173 = i03eb0679bee478b4(cx, fp.wrapping_add(23040), v131[0], v131[1], v100, 2u32, ((384u32.wrapping_add(4u32.wrapping_mul(v168).wrapping_mul(v165)) as u64)));
					if ((!v173)) {
						return ;
					} else {
						if v132 {
							v250 = i03eb0679bee478b4(cx, fp.wrapping_add(23040), v131[0], v131[1], v100, 4u32, 384u64);
							if ((!v250)) {
								return ;
							} else {
								if v132 {
									v256 = i03eb0679bee478b4(cx, fp.wrapping_add(23040), v131[0], v131[1], v100, 6u32, 384u64);
									if ((!v256)) {
										return ;
									} else {
										if v132 {
											v262 = i03eb0679bee478b4(cx, fp.wrapping_add(23040), v131[0], v131[1], v100, 7u32, 328u64);
											if ((!v262)) {
												return ;
											} else {
												if v132 {
													v269 = (((v89.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
													v270 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v269);
													v272 = (((v89.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
													v273 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v272);
													v275 = (((v89.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
													v276 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v275);
													v278 = (((v89.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
													v279 = ifb64803d849ff25c(cx, fp.wrapping_add(23040), v131[0], v131[1], v74, v278);
													(((v270.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v165);
													(((v270.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v168);
													(((v273.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v273.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v168);
													(((v276.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v276.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
													(((v279.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
													return ;
												} else {
													return ;
												}
											}
										} else {
											return ;
										}
									}
								} else {
									return ;
								}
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
}

/// `wv_dvalue`, called.
pub(super) unsafe extern "C" fn ibc1a91340d9f7bac(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3: u64, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v1: R<2>;
	let mut v18: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<4>;
	let mut v38: u64;
	let mut v39: R<2>;
	let mut v41: u32;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v50: R<2>;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<4>;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v72: u32;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<4>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<4>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v100: u32;
	let mut v104: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: R<4>;
	'b5: {
		v1 = k;
		v18 = and_r(a5, splat(255u32 as u32));
		v20 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v22 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32));
		v24 = ceq_r(v20, splat(255u32 as u32));
		v25 = and_r(v1, v24);
		v26 = bic_r(v1, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = ceq_r(v20, splat(253u32 as u32));
				v31 = and_r(v26, v30);
				v32 = any(&v31);
				if v32 {
					v38 = (((a1.wrapping_add(32u64) as u64)) as *const u64).read_unaligned();
					v39 = add_r(splat(4u32 as u32), v18);
					v41 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v45 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v41 as u32), a4), v39)));
					v48 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v31, v45), 1);
					v50 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v48));
					v53 = ldg_u64_o((0u64.wrapping_add((v38 as u64))) as *const u8, ix_on(v31, v50), 1);
					v55 = bsl_w(v31, v53, a2);
					v56 = orr_r(v25, v31);
					(v59, v60) = (v56, v55);
					break 'b6;
				} else {
					(v59, v60) = (v25, a2);
					break 'b6;
				}
			}
			v61 = bic_r(v26, v59);
			v62 = any(&v61);
			if v62 {
				'b11: {
					v65 = ceq_r(v20, splat(252u32 as u32));
					v66 = and_r(v61, v65);
					v67 = any(&v66);
					if v67 {
						v70 = add_r(splat(4u32 as u32), v18);
						v72 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v76 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v72 as u32), a4), v70)));
						v79 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v66, v76), 1);
						v81 = bsl_w(v66, cat_w(v79, R([vdupq_n_u32(0); 2])), v60);
						v82 = orr_r(v59, v66);
						(v85, v86) = (v82, v81);
						break 'b11;
					} else {
						(v85, v86) = (v59, v60);
						break 'b11;
					}
				}
				v87 = bic_r(v61, v85);
				v88 = any(&v87);
				if v88 {
					'b16: {
						v90 = ceq_r(v20, splat(6u32 as u32));
						v93 = orr_r(v90, ceq_r(v18, splat(255u32 as u32)));
						v94 = bic_r(v87, v93);
						v95 = any(&v94);
						if v95 {
							v98 = add_r(splat(4u32 as u32), v18);
							v100 = (((a3.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
							v104 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v100 as u32), a4), v98)));
							v107 = ldg_u32_o((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v94, v104), 1);
							v108 = bsl_r(v94, v107, splat(0u32 as u32));
							v111 = v108;
							break 'b16;
						} else {
							v111 = splat(0u32 as u32);
							break 'b16;
						}
					}
					v112 = i333f2c3659c498e8(cx, fp.wrapping_add(3072), v87[0], v87[1], a0, a1, a2[0], a2[1], a2[2], a2[3], v20[0], v20[1], v111[0], v111[1], v22[0], v22[1]);
					v113 = bsl_w(v87, v112, v86);
					v35 = v113;
					break 'b5;
				} else {
					v35 = v86;
					break 'b5;
				}
			} else {
				v35 = v60;
				break 'b5;
			}
		} else {
			v35 = a2;
			break 'b5;
		}
	}
	return v35;
}

/// `clif_f16_start_stated`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibc6358218f7b3ee4(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v8: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v46: R<4>;
	let mut v47: u64;
	let mut v51: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v73: R<4>;
	let mut v77: R<4>;
	let mut v78: R<4>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v93: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v101: R<4>;
	let mut v111: R<4>;
	let mut v113: R<4>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v103: R<2>;
	let mut v118: R<2>;
	'b5: {
		v8 = k;
		v23 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a3.0[r], vdupq_n_s32(-(((3u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v24 = iac3b5f1e787af695(cx, fp.wrapping_add(3584), v8[0], v8[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], v23[0], v23[1]);
		v25 = mul_r(v23, splat(8u32 as u32));
		v26 = sub_r(a3, v25);
		v28 = ceq_r(v26, splat(0u32 as u32));
		v29 = and_r(v8, v28);
		v30 = lo::<2, 4>(v24);
		v31 = bic_r(v8, v29);
		v32 = any(&v31);
		if v32 {
			'b8: {
				v34 = i05f56ea94553912a(cx, fp.wrapping_add(3584), v31[0], v31[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 1u32);
				v36 = ceq_r(v34, splat(1u32 as u32));
				v37 = and_r(v31, v36);
				v38 = any(&v37);
				if v38 {
					v44 = { let c0: R<2> = ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v25.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }); i670813c80ae001a7(cx, fp.wrapping_add(3584), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 2u32, c0[0], c0[1]) };
					v46 = { let c0: R<2> = and_r(v25, splat(1023u32 as u32)); idb86b833c9d4c261(cx, fp.wrapping_add(5632), v37[0], v37[1], a0[0], a0[1], a0[2], a0[3], v44[0], v44[1], c0[0], c0[1], 8u32) };
					v47 = (!0u64);
					v51 = shrv64(splat64(v47 as u64), and_r(lo::<2, 4>(cat_w(mul_r(sub_r(splat(7u32 as u32), v26), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
					v53 = and_r(v51, splat64(((!255u64)) as u64));
					v54 = and_r(v46, v53);
					v55 = mvn_r(v54);
					v63 = eq64(and_r(and_r(mvn_r(orr_r(add64(and_r(v55, splat64(9187201950435737471u64 as u64)), splat64(9187201950435737471u64 as u64)), v55)), splat64(9259542123273814144u64 as u64)), v53), splat64(0u64 as u64));
					v64 = and_r(v37, v63);
					v65 = any(&v64);
					if v65 {
						v73 = and_r(v54, splat64(71777214294589695u64 as u64));
						v77 = bsl_w(v64, add64(v73, and_r(shr64(v54, (8u64 as u32) % 64), splat64(71777214294589695u64 as u64))), v54);
						v78 = and_r(v77, splat64(281470681808895u64 as u64));
						v82 = bsl_w(v64, add64(v78, and_r(shr64(v77, (16u64 as u32) % 64), splat64(281470681808895u64 as u64))), v54);
						v83 = and_r(v82, splat64(4294967295u64 as u64));
						v89 = bsl_r(v64, (lo::<2, 4>(add64(v24, bsl_w(v64, add64(v83, shr64(v82, (32u64 as u32) % 64)), v54)))), v30);
						v90 = orr_r(v29, v64);
						(v68, v69) = (v90, v89);
						break 'b8;
					} else {
						(v68, v69) = (v29, v30);
						break 'b8;
					}
				} else {
					(v68, v69) = (v29, v30);
					break 'b8;
				}
			}
			v70 = bic_r(v31, v68);
			v71 = any(&v70);
			if v71 {
				v93 = add_r(v25, splat(1u32 as u32));
				(v96, v97, v98) = (v70, v93, v24);
				'l11: loop {
					'b16: {
						v99 = any(&v96);
						if v99 {
							v106 = cle_r(v97, a3);
							v107 = and_r(v96, v106);
							v108 = any(&v107);
							if v108 {
								v111 = i8e485749cf658853(cx, fp.wrapping_add(3584), v107[0], v107[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], 1u32, v97[0], v97[1]);
								v113 = bsl_w(v107, add64(v98, v111), v98);
								v114 = bic_r(v107, v68);
								v115 = any(&v114);
								if v115 {
									v118 = add_r(v97, splat(1u32 as u32));
									(v96, v97, v98) = (v114, v118, v113);
									continue 'l11;
								} else {
									v101 = v113;
									break 'b16;
								}
							} else {
								v101 = v98;
								break 'b16;
							}
						} else {
							v101 = v98;
							break 'b16;
						}
					}
					v103 = bsl_r(v70, (lo::<2, 4>(v101)), v69);
					v41 = v103;
					break 'b5;
				}
			} else {
				v41 = v69;
				break 'b5;
			}
		} else {
			v41 = v30;
			break 'b5;
		}
	}
	return v41;
}

/// `merge_pscan_items_inner`, called.
pub(super) unsafe extern "C" fn ibcb8facd7bfa4b3e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v55: R<4>;
	let mut v56: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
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
	let mut v110: R<2>;
	let mut v121: R<2>;
	let mut v117: u32;
	let mut v119: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v123: R<2>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v51.wrapping_sub(v52));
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
				v69 = i8de33ad058794304(cx, fp.wrapping_add(27136), v61[0], v61[1], v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 2])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i79aa208a12f96133(cx, fp.wrapping_add(20480), v112[0], v112[1], v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v61[0], v61[1], v89, v148);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v61[0], v61[1]);
		return ;
	} else {
		return ;
	}
}

/// `hp_push`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn ibcc0cd8c9f1ff649(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let mut v0: R<2>;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v32: R<4>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v50: R<2>;
	let mut v54: R<4>;
	let mut v55: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v63: R<4>;
	let mut v65: R<2>;
	let mut v48: bool;
	let mut v73: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v97: R<4>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: bool;
	let mut v116: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	'b5: {
		v0 = k;
		v11 = lda_u32(a1, v0);
		v12 = mul_r(splat(8u32 as u32), a2);
		sta_u64_o(add64(a0, cat_w(add_r(v11, v12), R([vdupq_n_u32(0); 2]))), v0, a3);
		v19 = ceq_r(and_r(a2, splat(1)), splat(1u32 as u32));
		v20 = and_r(v0, v19);
		v21 = bic_r(v0, v19);
		v22 = any(&v20);
		if v22 {
			'b6: {
				v25 = lda_u32(add64(a1, splat64(4u64 as u64)), v20);
				v26 = lda_u32(a1, v20);
				v27 = sub_r(a2, splat(1u32 as u32));
				v28 = mul_r(splat(8u32 as u32), v27);
				v32 = lda_u64_o(add64(a0, cat_w(add_r(v26, v28), R([vdupq_n_u32(0); 2]))), v20);
				v34 = ceq_r(v25, splat(3u32 as u32));
				v35 = bic_r(v20, v34);
				v37 = and_r(lt64s(a3, v32), splat(1));
				v42 = cne_r(bsl_r(v35, and_r(lt64s(v32, a3), splat(1)), v37), R([vdupq_n_u32(0); 2]));
				v43 = and_r(v20, v42);
				v44 = bic_r(v20, v42);
				v45 = any(&v43);
				if v45 {
					v50 = lda_u32(a1, v43);
					v54 = lda_u64_o(add64(a0, cat_w(add_r(v50, v12), R([vdupq_n_u32(0); 2]))), v43);
					v55 = lda_u32(a1, v43);
					v58 = add64(a0, cat_w(add_r(v55, v12), R([vdupq_n_u32(0); 2])));
					v59 = lda_u32(a1, v43);
					v63 = lda_u64_o(add64(a0, cat_w(add_r(v59, v28), R([vdupq_n_u32(0); 2]))), v43);
					sta_u64_o(v58, v43, v63);
					v65 = lda_u32(a1, v43);
					sta_u64_o(add64(a0, cat_w(add_r(v65, v28), R([vdupq_n_u32(0); 2]))), v43, v54);
					ie3ef48b52cb266ec(cx, fp.wrapping_add(2048), v43[0], v43[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v27[0], v27[1]);
					break 'b6;
				} else {
					break 'b6;
				}
			}
			v73 = any(&v44);
			if v73 {
				i27ba11fabe862159(cx, fp.wrapping_add(2048), v44[0], v44[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	'b13: {
		v48 = any(&v21);
		if v48 {
			v79 = cgt_r(a2, splat(0u32 as u32));
			v80 = and_r(v21, v79);
			v81 = any(&v80);
			if v81 {
				'b16: {
					v89 = mul_r(splat(2u32 as u32), ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a2.0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }), splat(1u32 as u32)).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) }));
					v90 = add64(a1, splat64(4u64 as u64));
					v91 = lda_u32(v90, v80);
					v92 = lda_u32(a1, v80);
					v97 = lda_u64_o(add64(a0, cat_w(add_r(v92, mul_r(splat(8u32 as u32), v89)), R([vdupq_n_u32(0); 2]))), v80);
					v99 = ceq_r(v91, splat(3u32 as u32));
					v100 = bic_r(v80, v99);
					v102 = and_r(lt64s(a3, v97), splat(1));
					v107 = cne_r(bsl_r(v100, and_r(lt64s(v97, a3), splat(1)), v102), R([vdupq_n_u32(0); 2]));
					v108 = and_r(v80, v107);
					v109 = bic_r(v80, v107);
					v110 = any(&v108);
					if v110 {
						ie3ef48b52cb266ec(cx, fp.wrapping_add(2048), v108[0], v108[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
						break 'b16;
					} else {
						break 'b16;
					}
				}
				v116 = any(&v109);
				if v116 {
					v118 = lda_u32(v90, v109);
					v119 = lda_u32(a1, v109);
					v125 = lda_u64_o(add64(a0, cat_w(add_r(v119, mul_r(splat(8u32 as u32), add_r(v89, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v109);
					v127 = ceq_r(v118, splat(3u32 as u32));
					v128 = bic_r(v109, v127);
					v130 = and_r(lt64s(v125, a3), splat(1));
					v135 = cne_r(bsl_r(v128, and_r(lt64s(a3, v125), splat(1)), v130), R([vdupq_n_u32(0); 2]));
					v136 = and_r(v109, v135);
					v137 = any(&v136);
					if v137 {
						i27ba11fabe862159(cx, fp.wrapping_add(2048), v136[0], v136[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
						break 'b13;
					} else {
						break 'b13;
					}
				} else {
					break 'b13;
				}
			} else {
				break 'b13;
			}
		} else {
			break 'b13;
		}
	}
	return add_r(a2, splat(1u32 as u32));
}

/// `k0_pass_docs_inner`, called.
pub(super) unsafe extern "C" fn ibcf853ede7d12c25(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
	let k = R([k_0, k_1]);
	let a30 = R([a30_0, a30_1]);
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
	let mut v14: R<2>;
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v70: R<4>;
	let mut v71: u64;
	let mut v73: u32;
	let mut v77: u32;
	let mut v81: u64;
	let mut v84: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: u64;
	let mut v104: u32;
	let mut v105: bool;
	let mut v119: R<2>;
	let mut v116: u32;
	let mut v117: bool;
	let mut v110: u32;
	let mut v111: bool;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v123: u32;
	let mut v132: R<2>;
	let mut v128: u32;
	let mut v130: R<2>;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v154: bool;
	let mut v133: R<2>;
	let mut v158: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v165: bool;
	let mut v167: R<4>;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: R<4>;
	let mut v174: R<4>;
	let mut v176: u32;
	let mut v178: R<4>;
	let mut v180: R<4>;
	let mut v194: u32;
	let mut v185: R<4>;
	let mut v186: R<4>;
	let mut v187: u64;
	let mut v188: u64;
	let mut v192: u32;
	let mut v279: R<2>;
	let mut v280: R<2>;
	let mut v281: R<2>;
	let mut v195: R<4>;
	let mut v197: u32;
	let mut v200: u32;
	let mut v201: u64;
	let mut v202: u64;
	let mut v205: R<4>;
	let mut v206: u64;
	let mut v209: R<4>;
	let mut v210: R<2>;
	let mut v213: u64;
	let mut v214: u64;
	let mut v215: u64;
	let mut v218: R<4>;
	let mut v219: u64;
	let mut v222: R<4>;
	let mut v223: R<2>;
	let mut v224: u64;
	let mut v226: R<2>;
	let mut v227: R<2>;
	let mut v230: u64;
	let mut v232: u32;
	let mut v234: u32;
	let mut v235: u64;
	let mut v238: R<4>;
	let mut v239: u64;
	let mut v242: R<4>;
	let mut v243: R<2>;
	let mut v244: u64;
	let mut v246: R<2>;
	let mut v247: R<2>;
	let mut v282: bool;
	let mut v256: u32;
	let mut v288: R<2>;
	let mut v289: R<2>;
	let mut v290: bool;
	let mut v284: R<2>;
	let mut v260: u64;
	let mut v262: R<2>;
	let mut v263: R<2>;
	let mut v269: u32;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v298: R<2>;
	let mut v285: u32;
	let mut v271: u32;
	let mut v301: R<2>;
	v14 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(8704);
	v67 = (fp as u64).wrapping_add(52224);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(35328), v14[0], v14[1], v66.wrapping_sub(v67));
	v70 = fla((fp as u64).wrapping_add(8704), 176);
	v71 = (l64(v70)[first(&v14) & 7] as u64);
	core::ptr::copy((v71 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v73 = i21caf6f2fed31640(cx, fp.wrapping_add(35328), v14[0], v14[1], a29);
	if ((v73 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v77 = i7ae4700ab417ae6a(cx, fp.wrapping_add(35328), v14[0], v14[1], v73);
			v81 = a1.wrapping_add((((v73.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v84 = a2.wrapping_add(((v73.wrapping_mul(v64) as u64)));
			v90 = ((v73.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v91 = a4.wrapping_add(v90);
			v92 = a5.wrapping_add(v90);
			v93 = a29.wrapping_sub(v77);
			v94 = ceq_r(a30, splat(0u32 as u32));
			v95 = v94;
			v96 = and_r(v14, v95);
			v97 = any(&v96);
			if v97 {
				'b8: {
					v99 = a27.wrapping_add(0u64);
					v104 = (((v91.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v105 = (v93 >= v104);
					if v105 {
						v119 = splat(if v105 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v116 = (((v92.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v117 = (v116 != 0u32);
							if v117 {
								v132 = splat(if v117 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v128 = (((v92.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v130 = bsl_r(v96, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
								v132 = v130;
								break 'b13;
							}
						}
						v133 = bsl_r(v96, v132, splat(if v105 { u32::MAX } else { 0 }));
						v119 = v133;
						break 'b8;
					}
				}
				v120 = v119;
				v121 = bic_r(v96, v120);
				v123 = (words2(bsl_r(v121, splat(0u32 as u32), splat(1u32 as u32)))[first(&v96) & 7] as u32);
				(((v99 as u64)) as *mut u32).write_unaligned(v123);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v110 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v111 = (v110 != 0u32);
		if v111 {
			return ;
		} else {
			v137 = (((v81.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v138 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v14[0], v14[1], v66, v137);
			v139 = (fp as u64).wrapping_add(35328);
			core::ptr::copy((v66 as u64) as *const u8, (v139 as u64) as *mut u8, 176);
			v141 = (((v84 as u64)) as *const u64).read_unaligned();
			v143 = ifb64803d849ff25c(cx, fp.wrapping_add(41984), v14[0], v14[1], v139, ((v141 as u32)));
			v145 = (((v81.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
			v146 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v14[0], v14[1], v66, v145);
			v148 = (((v143.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
			v154 = i03eb0679bee478b4(cx, fp.wrapping_add(35328), v14[0], v14[1], v92, 2u32, ((428u32.wrapping_add(4u32.wrapping_mul((((v148 as u32)).wrapping_add(1u32)))) as u64)));
			if ((!v154)) {
				return ;
			} else {
				'b18: {
					v158 = (v93 == 0u32);
					if v158 {
						v162 = v94;
						break 'b18;
					} else {
						v162 = splat(if v158 { u32::MAX } else { 0 });
						break 'b18;
					}
				}
				'b23: {
					v163 = v162;
					v164 = and_r(v14, v163);
					v165 = any(&v164);
					if v165 {
						'b25: {
							v167 = fla((fp as u64).wrapping_add(22016), 16);
							v169 = (((v81.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v170 = ifb64803d849ff25c(cx, fp.wrapping_add(35328), v164[0], v164[1], v66, v169);
							v171 = fla((fp as u64).wrapping_add(35584), 16);
							zrob((fp as u64).wrapping_add(35584), &v164, 16);
							stj_u64(v164, splat64(v170 as u64), |j| (((fp as u64).wrapping_add(35584)).wrapping_add(j as u64 * 16)) as *mut u8);
							v174 = fla((fp as u64).wrapping_add(35592), 16);
							v176 = (((v170.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
							stj_u32(v164, splat(v176 as u32), |j| (((fp as u64).wrapping_add(35592)).wrapping_add(j as u64 * 16)) as *mut u8);
							v178 = fla((fp as u64).wrapping_add(36352), 16);
							cpyb((fp as u64).wrapping_add(36352), (fp as u64).wrapping_add(35584), &v164, 16);
							v180 = fla((fp as u64).wrapping_add(22528), 16);
							cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(35584), &v164, 16);
							cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(35584), &v164, 16);
							if v165 {
								v194 = 0u32;
								'l24: loop {
									'b31: {
										v195 = fla((fp as u64).wrapping_add(23296), 24);
										v197 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
										v200 = v197.wrapping_sub(4u32).wrapping_sub(8u32).wrapping_add(v194);
										v201 = (fp as u64).wrapping_add(24064);
										v202 = (fp as u64).wrapping_add(37888);
										ic6846b79c9c7c0ed(cx, fp.wrapping_add(35328), v164[0], v164[1], v146, v200, v201.wrapping_sub(v202));
										v205 = fla((fp as u64).wrapping_add(24064), 24);
										v206 = (l64(v205)[first(&v164) & 7] as u64);
										core::ptr::copy((v206 as u64) as *const u8, (v201 as u64) as *mut u8, 24);
										cpy(at((fp as u64).wrapping_add(23296), iota(0), 24), [(v201 as u64); 8], &v164, 24);
										v209 = if25ced9e22381f2a(cx, fp.wrapping_add(35328), v164[0], v164[1], v195[0], v195[1], v195[2], v195[3]);
										v210 = iab63aa5106118ed5(cx, fp.wrapping_add(35328), v164[0], v164[1], v167[0], v167[1], v167[2], v167[3], v195[0], v195[1], v195[2], v195[3], v209[0], v209[1], v209[2], v209[3]);
										if ((v194 == 7u32)) {
											v256 = 8u32;
											break 'b31;
										} else {
											if ((v194 == 6u32)) {
												v256 = 6u32;
												break 'b31;
											} else {
												v269 = v194.wrapping_add(3u32).checked_rem(6u32).unwrap_or(0);
												v256 = v269;
												break 'b31;
											}
										}
									}
									v260 = v138.wrapping_add(((388u32.wrapping_add(4u32.wrapping_mul(v256)) as u64)));
									v262 = ceq_r(v210, splat(4294967295u32 as u32));
									v263 = bic_r(v164, v262);
									(((v260 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v263, v210, splat(0u32 as u32)))[last(&v164)] as u32));
									if v165 {
										v271 = v194.wrapping_add(1u32);
										if v165 {
											if ((v271 < 8u32)) {
												v194 = v271;
												continue 'l24;
											} else {
												break 'b25;
											}
										} else {
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
							} else {
								break 'b25;
							}
						}
						v213 = (fp as u64).wrapping_add(23040);
						v214 = (fp as u64).wrapping_add(23808);
						v215 = (fp as u64).wrapping_add(37888);
						ic6846b79c9c7c0ed(cx, fp.wrapping_add(35328), v164[0], v164[1], v146, 104u32, v214.wrapping_sub(v215));
						v218 = fla((fp as u64).wrapping_add(23808), 24);
						v219 = (l64(v218)[first(&v164) & 7] as u64);
						core::ptr::copy((v219 as u64) as *const u8, (v214 as u64) as *mut u8, 24);
						core::ptr::copy((v214 as u64) as *const u8, (v213 as u64) as *mut u8, 24);
						v222 = ic4ba1a74be30e8f9(cx, fp.wrapping_add(35328), v164[0], v164[1], v213);
						v223 = { let c0: R<4> = splat64(v213 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(35328), v164[0], v164[1], v167[0], v167[1], v167[2], v167[3], c0[0], c0[1], c0[2], c0[3], v222[0], v222[1], v222[2], v222[3]) };
						v224 = v138.wrapping_add(424u64);
						v226 = ceq_r(v223, splat(4294967295u32 as u32));
						v227 = bic_r(v164, v226);
						(((v224 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v227, v223, splat(0u32 as u32)))[last(&v164)] as u32));
						v230 = (fp as u64).wrapping_add(24832);
						v232 = (((v146.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
						v234 = v232.wrapping_sub(33u32).wrapping_add(7u32);
						v235 = (fp as u64).wrapping_add(25600);
						ic6846b79c9c7c0ed(cx, fp.wrapping_add(35328), v164[0], v164[1], v146, v234, v235.wrapping_sub(v215));
						v238 = fla((fp as u64).wrapping_add(25600), 24);
						v239 = (l64(v238)[first(&v164) & 7] as u64);
						core::ptr::copy((v239 as u64) as *const u8, (v235 as u64) as *mut u8, 24);
						core::ptr::copy((v235 as u64) as *const u8, (v230 as u64) as *mut u8, 24);
						v242 = ic4ba1a74be30e8f9(cx, fp.wrapping_add(35328), v164[0], v164[1], v230);
						v243 = { let c0: R<4> = splat64(v230 as u64); iab63aa5106118ed5(cx, fp.wrapping_add(35328), v164[0], v164[1], v167[0], v167[1], v167[2], v167[3], c0[0], c0[1], c0[2], c0[3], v242[0], v242[1], v242[2], v242[3]) };
						v244 = v138.wrapping_add(416u64);
						v246 = ceq_r(v243, splat(4294967295u32 as u32));
						v247 = bic_r(v164, v246);
						(((v244 as u64)) as *mut u32).write_unaligned((words2(bsl_r(v247, v243, splat(0u32 as u32)))[last(&v164)] as u32));
						break 'b23;
					} else {
						break 'b23;
					}
				}
				v185 = fla((fp as u64).wrapping_add(22016), 184);
				v186 = fla((fp as u64).wrapping_add(27904), 184);
				v187 = (fp as u64).wrapping_add(27904);
				v188 = (fp as u64).wrapping_add(47616);
				if92a652a624ae6d0(cx, fp.wrapping_add(35328), v14[0], v14[1], v66, v143, v146, v93, v187.wrapping_sub(v188));
				cpyb((fp as u64).wrapping_add(22016), (fp as u64).wrapping_add(27904), &v14, 184);
				v192 = i4628fac9ad5dbe3a(cx, fp.wrapping_add(35328), v14[0], v14[1], v66, v143, v93);
				(v279, v280, v281) = (v14, a30, splat(0u32 as u32));
				'l26: loop {
					'b36: {
						v282 = any(&v279);
						if v282 {
							v288 = clt_r(v280, splat(v192 as u32));
							v289 = and_r(v279, v288);
							v290 = any(&v289);
							if v290 {
								v293 = i22f69e04299731aa(cx, fp.wrapping_add(35328), v289[0], v289[1], v185[0], v185[1], v185[2], v185[3], v280[0], v280[1]);
								v294 = v293;
								v295 = bic_r(v289, v294);
								v298 = bsl_r(v289, add_r(v281, bsl_r(v295, splat(0u32 as u32), splat(1u32 as u32))), v281);
								if v290 {
									v301 = add_r(v280, splat(a31 as u32));
									(v279, v280, v281) = (v289, v301, v298);
									continue 'l26;
								} else {
									v284 = v298;
									break 'b36;
								}
							} else {
								v284 = v281;
								break 'b36;
							}
						} else {
							v284 = v281;
							break 'b36;
						}
					}
					v285 = ie37235c5b47f07a6(cx, fp.wrapping_add(35328), v14[0], v14[1], v284[0], v284[1], a30[0], a30[1], a31, a27);
					if v97 {
						(((v138.wrapping_add(((428u32.wrapping_add(4u32.wrapping_mul(v93)) as u64))) as u64)) as *mut u32).write_unaligned(v285);
						return ;
					} else {
						return ;
					}
				}
			}
		}
	}
}

/// `wave_gate_gate_items_inner`, called.
pub(super) unsafe extern "C" fn ibd06d49a9a37d4d3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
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
	let mut v102: R<2>;
	let mut v113: R<2>;
	let mut v109: u32;
	let mut v111: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v115: R<2>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<2>;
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
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v6[0], v6[1], v43.wrapping_sub(v44));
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
				v61 = i8de33ad058794304(cx, fp.wrapping_add(27136), v53[0], v53[1], v59);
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
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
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
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						ib3e0811abc375680(cx, fp.wrapping_add(20480), v53[0], v53[1], v81, v134);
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
		i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v53[0], v53[1]);
		return ;
	} else {
		return ;
	}
}

/// `semi_group`, called.
pub(super) unsafe extern "C" fn ibdb52b731af82a15(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: bool, a3: u64, a4: u64, a5: u64, a6_0: uint32x4_t, a6_1: uint32x4_t, a7: u32, a8: u64, a9: u64) {
	let k = R([k_0, k_1]);
	let a6 = R([a6_0, a6_1]);
	let mut v3: R<2>;
	let mut v23: u32;
	let mut v29: i32;
	let mut v35: u64;
	let mut v37: u64;
	let mut v40: u64;
	let mut v42: u64;
	let mut v45: u64;
	let mut v48: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v57: bool;
	let mut v59: bool;
	let mut v62: bool;
	let mut v66: u32;
	let mut v67: bool;
	let mut v63: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v74: u64;
	let mut v75: u64;
	let mut v78: R<4>;
	let mut v79: u64;
	let mut v82: u32;
	let mut v84: bool;
	let mut v85: u64;
	let mut v88: R<4>;
	let mut v89: u64;
	let mut v92: u32;
	let mut v96: u32;
	let mut v100: bool;
	let mut v104: bool;
	let mut v109: u32;
	let mut v113: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v120: i32;
	let mut v121: u32;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v126: bool;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v161: bool;
	let mut v141: R<4>;
	let mut v533: u64;
	let mut v142: R<2>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: bool;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v152: R<2>;
	let mut v179: u32;
	let mut v180: R<4>;
	let mut v534: u64;
	let mut v181: R<2>;
	let mut v185: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v154: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v215: u64;
	let mut v198: u32;
	let mut v227: u32;
	let mut v230: u32;
	let mut v220: u32;
	let mut v221: R<4>;
	let mut v223: u32;
	let mut v200: R<2>;
	let mut v212: R<2>;
	let mut v232: u64;
	let mut v240: u32;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v252: R<2>;
	let mut v253: R<2>;
	let mut v203: u32;
	let mut v205: u32;
	let mut v206: R<4>;
	let mut v207: R<2>;
	let mut v209: R<2>;
	let mut v234: u32;
	let mut v237: u32;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v535: u64;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v250: bool;
	let mut v258: R<2>;
	let mut v261: R<2>;
	let mut v371: u32;
	let mut v372: R<2>;
	let mut v373: R<2>;
	let mut v374: R<2>;
	let mut v396: R<2>;
	let mut v262: R<2>;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: bool;
	let mut v375: R<4>;
	let mut v536: u64;
	let mut v377: R<4>;
	let mut v379: u32;
	let mut v381: R<2>;
	let mut v383: R<2>;
	let mut v384: R<2>;
	let mut v386: u32;
	let mut v387: bool;
	let mut v388: R<2>;
	let mut v391: R<2>;
	let mut v392: R<2>;
	let mut v394: R<2>;
	let mut v398: u32;
	let mut v399: R<2>;
	let mut v269: R<2>;
	let mut v272: R<2>;
	let mut v403: R<2>;
	let mut v404: R<2>;
	let mut v407: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<2>;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: u64;
	let mut v279: u64;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: u64;
	let mut v293: R<2>;
	let mut v294: R<2>;
	let mut v295: bool;
	let mut v408: R<2>;
	let mut v409: R<2>;
	let mut v410: R<2>;
	let mut v411: bool;
	let mut v414: u32;
	let mut v416: u32;
	let mut v417: R<4>;
	let mut v419: R<2>;
	let mut v422: R<2>;
	let mut v325: u64;
	let mut v326: u32;
	let mut v299: R<2>;
	let mut v300: bool;
	let mut v424: R<2>;
	let mut v302: u32;
	let mut v311: R<2>;
	let mut v312: R<4>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v316: u64;
	let mut v341: R<4>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v346: u32;
	let mut v347: R<4>;
	let mut v349: R<2>;
	let mut v426: R<2>;
	let mut v427: R<2>;
	let mut v430: R<2>;
	let mut v303: R<2>;
	let mut v304: R<4>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: R<4>;
	let mut v355: R<4>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: R<4>;
	let mut v359: R<2>;
	let mut v360: R<2>;
	let mut v361: bool;
	let mut v431: R<2>;
	let mut v432: R<2>;
	let mut v433: R<2>;
	let mut v434: u64;
	let mut v435: u64;
	let mut v438: R<2>;
	let mut v439: u64;
	let mut v442: R<2>;
	let mut v445: R<2>;
	let mut v446: R<2>;
	let mut v447: R<2>;
	let mut v448: u64;
	let mut v332: u32;
	let mut v363: u32;
	let mut v452: R<2>;
	let mut v453: R<2>;
	let mut v456: R<2>;
	let mut v335: u32;
	let mut v457: R<2>;
	let mut v458: R<2>;
	let mut v459: R<2>;
	let mut v462: R<2>;
	let mut v463: R<2>;
	let mut v464: bool;
	let mut v466: R<2>;
	let mut v467: R<2>;
	let mut v468: R<4>;
	let mut v469: R<2>;
	let mut v470: R<2>;
	let mut v471: R<4>;
	let mut v473: R<2>;
	let mut v474: R<2>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<2>;
	let mut v479: u64;
	let mut v490: R<2>;
	let mut v491: R<2>;
	let mut v492: bool;
	let mut v495: u32;
	let mut v497: u32;
	let mut v498: R<4>;
	let mut v515: u64;
	let mut v502: R<4>;
	let mut v503: R<2>;
	let mut v504: R<2>;
	let mut v505: R<4>;
	let mut v506: R<2>;
	let mut v507: R<2>;
	let mut v508: R<4>;
	let mut v509: R<2>;
	let mut v510: R<2>;
	let mut v511: bool;
	let mut v516: R<2>;
	let mut v517: R<4>;
	let mut v518: R<2>;
	let mut v519: R<2>;
	let mut v520: R<4>;
	let mut v521: R<2>;
	let mut v523: R<2>;
	let mut v525: u32;
	'b5: {
		v3 = k;
		v23 = 0u32;
		v29 = 0i32;
		v35 = (fp as u64).wrapping_add(7936);
		core::ptr::write_bytes((v35 as u64) as *mut u8, 0, 8);
		v37 = (((a1 as u64)) as *const u64).read_unaligned();
		(((v35 as u64)) as *mut u32).write_unaligned(((v37 as u32)));
		v40 = (fp as u64).wrapping_add(7940);
		v42 = (((a1.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
		(((v40 as u64)) as *mut u32).write_unaligned(((v42 as u32)));
		v45 = (fp as u64).wrapping_add(8448);
		core::ptr::write_bytes((v45 as u64) as *mut u8, 0, 8);
		v48 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		(((v45 as u64)) as *mut u32).write_unaligned(((v48 as u32)));
		v51 = (fp as u64).wrapping_add(8452);
		v53 = (((a1.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
		(((v51 as u64)) as *mut u32).write_unaligned(((v53 as u32)));
		v56 = (((v40 as u64)) as *const u32).read_unaligned();
		v57 = (v56 != 4294967295u32);
		if v57 {
			v59 = (!a2);
			if v59 {
				v62 = v59;
				break 'b5;
			} else {
				v66 = (((v51 as u64)) as *const u32).read_unaligned();
				v67 = (v66 != 4294967295u32);
				v62 = v67;
				break 'b5;
			}
		} else {
			v62 = v57;
			break 'b5;
		}
	}
	'b8: {
		v63 = (a5 != 0u64);
		if v63 {
			v69 = (((v51 as u64)) as *const u32).read_unaligned();
			v70 = (v69 != 4294967295u32);
			v73 = v70;
			break 'b8;
		} else {
			v73 = v63;
			break 'b8;
		}
	}
	'b11: {
		v74 = (fp as u64).wrapping_add(9472);
		v75 = (fp as u64).wrapping_add(31232);
		ia67cadb59e265ffe(cx, fp.wrapping_add(18944), v3[0], v3[1], a0, v35, v74.wrapping_sub(v75));
		v78 = fla((fp as u64).wrapping_add(9472), 24);
		v79 = (l64(v78)[first(&v3) & 7] as u64);
		core::ptr::copy((v79 as u64) as *const u8, (v74 as u64) as *mut u8, 24);
		v82 = (((v74.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		v84 = ((((v74.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v85 = (fp as u64).wrapping_add(11008);
		ia67cadb59e265ffe(cx, fp.wrapping_add(18944), v3[0], v3[1], a0, v45, v85.wrapping_sub(v75));
		v88 = fla((fp as u64).wrapping_add(11008), 24);
		v89 = (l64(v88)[first(&v3) & 7] as u64);
		core::ptr::copy((v89 as u64) as *const u8, (v85 as u64) as *mut u8, 24);
		v92 = (((v85.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
		if v62 {
			v96 = v82;
			break 'b11;
		} else {
			v96 = 0u32;
			break 'b11;
		}
	}
	'b16: {
		if a2 {
			if v73 {
				v100 = v73;
				break 'b16;
			} else {
				if v62 {
					v104 = (!v84);
					v100 = v104;
					break 'b16;
				} else {
					v100 = v62;
					break 'b16;
				}
			}
		} else {
			v100 = a2;
			break 'b16;
		}
	}
	'b21: {
		if v100 {
			v109 = v92;
			break 'b21;
		} else {
			v109 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if v62 {
			v113 = a2;
			break 'b24;
		} else {
			v113 = v62;
			break 'b24;
		}
	}
	'b27: {
		if v113 {
			v115 = (!v84);
			v118 = v115;
			break 'b27;
		} else {
			v118 = v113;
			break 'b27;
		}
	}
	v120 = (((a1.wrapping_add(52u64) as u64)) as *const i32).read_unaligned();
	v121 = (v120 as u32);
	(v123, v124, v125) = (v3, a6, splat(0u32 as u32));
	'l28: loop {
		'b33: {
			v126 = any(&v123);
			if v126 {
				v129 = clt_r(v124, splat(v96 as u32));
				v130 = and_r(v123, v129);
				v131 = any(&v130);
				if v131 {
					'b38: {
						v134 = i57c27a9fdbff6e3d(cx, fp.wrapping_add(18944), v130[0], v130[1], a0, v74, v124[0], v124[1]);
						v135 = cne_r(v134, splat(4294967295u32 as u32));
						v136 = v135;
						v137 = and_r(v130, v136);
						v138 = any(&v137);
						if v138 {
							v141 = fla((fp as u64).wrapping_add(14336), 4);
							v533 = (fp as u64).wrapping_add(14336);
							v142 = { let c0: R<4> = splat64(a0 as u64); i4fae457a4bf0b81e(cx, fp.wrapping_add(18944), v137[0], v137[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v134[0], v134[1], v533) };
							v144 = bsl_r(v137, cne_r(v142, splat((0i64 as i32) as u32)), v135);
							v147 = v144;
							break 'b38;
						} else {
							v147 = v135;
							break 'b38;
						}
					}
					v148 = v147;
					v149 = bic_r(v130, v148);
					v152 = bsl_r(v130, add_r(v125, bsl_r(v149, splat(0u32 as u32), splat(1u32 as u32))), v125);
					if v131 {
						v154 = add_r(v124, splat(a7 as u32));
						(v123, v124, v125) = (v130, v154, v152);
						continue 'l28;
					} else {
						(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v152);
						break 'b33;
					}
				} else {
					(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v125);
					break 'b33;
				}
			} else {
				(v157, v158, v159, v160) = (v3, a6, splat(0u32 as u32), v125);
				break 'b33;
			}
		}
		'l33: loop {
			'b41: {
				v161 = any(&v157);
				if v161 {
					v173 = clt_r(v158, splat(v109 as u32));
					v174 = and_r(v157, v173);
					v175 = any(&v174);
					if v175 {
						'b50: {
							v179 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v180 = fla((fp as u64).wrapping_add(14336), 4);
							v534 = (fp as u64).wrapping_add(14336);
							v181 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v85 as u64); let c2: R<4> = splat64(v45 as u64); i6336c7f7625f0db3(cx, fp.wrapping_add(18944), v174[0], v174[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v179, v158[0], v158[1], v534) };
							v185 = ceq_r(v181, splat((0i64 as i32) as u32));
							v186 = and_r(v174, v185);
							v187 = bic_r(v174, v186);
							v188 = any(&v187);
							if v188 {
								'b54: {
									if v73 {
										v198 = 1u32;
										break 'b54;
									} else {
										v198 = 0u32;
										break 'b54;
									}
								}
								v200 = bsl_r(v187, add_r(v159, splat(v198 as u32)), v159);
								if v118 {
									v203 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v205 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v206 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									v207 = { let c0: R<2> = splat((0i64 as i32) as u32); let c1: R<2> = splat(0u32 as u32); let c2: R<2> = splat(0u32 as u32); i43e50009d588a430(cx, fp.wrapping_add(18944), v187[0], v187[1], a0, v35, v203, v205, v206[0], v206[1], v206[2], v206[3], c0[0], c0[1], 0u64, c1[0], c1[1], 0u64, c2[0], c2[1], v121) };
									v209 = bsl_r(v187, add_r(v160, v207), v160);
									(v193, v194) = (v200, v209);
									break 'b50;
								} else {
									(v193, v194) = (v200, v160);
									break 'b50;
								}
							} else {
								(v193, v194) = (v159, v160);
								break 'b50;
							}
						}
						if v175 {
							v212 = add_r(v158, splat(a7 as u32));
							(v157, v158, v159, v160) = (v174, v212, v193, v194);
							continue 'l33;
						} else {
							(v163, v164) = (v194, v193);
							break 'b41;
						}
					} else {
						(v163, v164) = (v160, v159);
						break 'b41;
					}
				} else {
					(v163, v164) = (v160, v159);
					break 'b41;
				}
			}
			'b53: {
				v165 = ie37235c5b47f07a6(cx, fp.wrapping_add(18944), v3[0], v3[1], v163[0], v163[1], a6[0], a6[1], a7, a8);
				v166 = ie37235c5b47f07a6(cx, fp.wrapping_add(18944), v3[0], v3[1], v164[0], v164[1], a6[0], a6[1], a7, a8);
				v168 = ceq_r(a6, splat(0u32 as u32));
				v169 = and_r(v3, v168);
				v170 = any(&v169);
				if v170 {
					'b57: {
						v215 = a9.wrapping_add(0u64);
						if v62 {
							v227 = ie64666297b7a7632(cx, fp.wrapping_add(18944), v169[0], v169[1], a3, v165);
							v230 = v227;
							break 'b57;
						} else {
							v230 = 4294967295u32;
							break 'b57;
						}
					}
					'b66: {
						(((v215 as u64)) as *mut u32).write_unaligned(v230);
						v232 = a9.wrapping_add(4u64);
						if v73 {
							v234 = ie64666297b7a7632(cx, fp.wrapping_add(18944), v169[0], v169[1], a5, v166);
							v237 = v234;
							break 'b66;
						} else {
							v237 = 4294967295u32;
							break 'b66;
						}
					}
					(((v232 as u64)) as *mut u32).write_unaligned(v237);
					break 'b53;
				} else {
					break 'b53;
				}
			}
			'b65: {
				v220 = (((a9.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v221 = fla((fp as u64).wrapping_add(14336), 4);
				v223 = (((a9.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				{ let v = splat(v223 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
				if ((0u32 < v96)) {
					(v240, v241, v242) = (0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l64: loop {
						'b71: {
							v243 = add_r(splat(v240 as u32), a6);
							v244 = fla((fp as u64).wrapping_add(15872), 4);
							v535 = (fp as u64).wrapping_add(15872);
							{ let v = splat(4294967295u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v247 = clt_r(v243, splat(v96 as u32));
							v248 = and_r(v3, v247);
							v249 = bic_r(v3, v247);
							v250 = any(&v248);
							if v250 {
								v258 = i57c27a9fdbff6e3d(cx, fp.wrapping_add(18944), v248[0], v248[1], a0, v74, v243[0], v243[1]);
								v261 = v258;
								break 'b71;
							} else {
								v261 = splat(v23 as u32);
								break 'b71;
							}
						}
						'b78: {
							v262 = bsl_r(v249, splat(4294967295u32 as u32), v261);
							v264 = cne_r(v262, splat(4294967295u32 as u32));
							v265 = and_r(v3, v264);
							v266 = bic_r(v3, v264);
							v267 = any(&v265);
							if v267 {
								v269 = { let c0: R<4> = splat64(a0 as u64); i4fae457a4bf0b81e(cx, fp.wrapping_add(18944), v265[0], v265[1], c0[0], c0[1], c0[2], c0[3], a1, a2, v262[0], v262[1], v535) };
								v272 = v269;
								break 'b78;
							} else {
								v272 = splat(v29 as u32);
								break 'b78;
							}
						}
						'b86: {
							v273 = bsl_r(v266, splat((0i64 as i32) as u32), v272);
							v274 = cne_r(v273, splat((0i64 as i32) as u32));
							v275 = v274;
							v276 = bic_r(v3, v275);
							v277 = bsl_r(v276, splat(0u32 as u32), splat(1u32 as u32));
							v278 = (fp as u64).wrapping_add(16640);
							v279 = (fp as u64).wrapping_add(22016);
							i7f14204c8602f79f(cx, fp.wrapping_add(18944), v3[0], v3[1], v277[0], v277[1], a6[0], a6[1], a7, a8, v278.wrapping_sub(v279));
							v285 = and_r(v274, ceq_r(v273, splat(v121 as u32)));
							v286 = bic_r(v3, v285);
							v287 = bsl_r(v286, splat(0u32 as u32), splat(1u32 as u32));
							v288 = (fp as u64).wrapping_add(17152);
							i7f14204c8602f79f(cx, fp.wrapping_add(18944), v3[0], v3[1], v287[0], v287[1], a6[0], a6[1], a7, a8, v288.wrapping_sub(v279));
							v293 = and_r(v274, splat(if ((v220 != 4294967295u32)) { u32::MAX } else { 0 }));
							v294 = and_r(v3, v293);
							v295 = any(&v294);
							if v295 {
								'b90: {
									if v295 {
										v325 = a1.wrapping_add(32u64);
										v326 = (((v325 as u64)) as *const u32).read_unaligned();
										if ((0u32 < v326)) {
											v302 = 0u32;
											'l95: loop {
												v303 = add_r(splat(v220 as u32), v241);
												v304 = fla((fp as u64).wrapping_add(16640), 8);
												v305 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
												v306 = add_r(v303, v305);
												v307 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
												v308 = { let c0: R<2> = splat(v302 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(18944), v294[0], v294[1], a0, v307[0], v307[1], v262[0], v262[1], c0[0], c0[1]) };
												{ let c0: R<2> = splat(v302 as u32); ifad9378d78969afc(cx, fp.wrapping_add(18944), v294[0], v294[1], a3, v306[0], v306[1], c0[0], c0[1], v308[0], v308[1], v308[2], v308[3]) };
												if v295 {
													v332 = v302.wrapping_add(1u32);
													if v295 {
														v335 = (((v325 as u64)) as *const u32).read_unaligned();
														if ((v332 < v335)) {
															v302 = v332;
															continue 'l95;
														} else {
															break 'b90;
														}
													} else {
														break 'b90;
													}
												} else {
													break 'b90;
												}
											}
										} else {
											break 'b90;
										}
									} else {
										break 'b90;
									}
								}
								v311 = add_r(splat(v220 as u32), v241);
								v312 = fla((fp as u64).wrapping_add(16640), 8);
								v313 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v314 = add_r(v311, v313);
								v316 = (((a3.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a3 as u64), add64(splat64(v316 as u64), mul64(splat64(4u64 as u64), cat_w(v314, R([vdupq_n_u32(0); 2]))))), v294, v273);
								i63df5cde2b985d64(cx, fp.wrapping_add(20480), v294[0], v294[1], a3, v314[0], v314[1], v273[0], v273[1]);
								break 'b86;
							} else {
								break 'b86;
							}
						}
						'b96: {
							v299 = and_r(v3, v285);
							v300 = any(&v299);
							if v300 {
								v341 = fla((fp as u64).wrapping_add(17152), 8);
								v342 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v343 = add_r(v242, v342);
								v344 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v346 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v347 = { let c0: R<2> = splat(v346 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(18944), v299[0], v299[1], a0, v344[0], v344[1], v262[0], v262[1], c0[0], c0[1]) };
								v349 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v343));
								{ let i = words2(v349); stj_u64(v299, v347, |j| ((0u64.wrapping_add((a4 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
								break 'b96;
							} else {
								break 'b96;
							}
						}
						v355 = fla((fp as u64).wrapping_add(16644), 8);
						v356 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v357 = add_r(v241, v356);
						v358 = fla((fp as u64).wrapping_add(17156), 8);
						v359 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v360 = add_r(v242, v359);
						v361 = any(&v3);
						if v361 {
							v363 = v240.wrapping_add(a7);
							if v361 {
								if ((v363 < v96)) {
									(v240, v241, v242) = (v363, v357, v360);
									continue 'l64;
								} else {
									(v252, v253) = (v357, v360);
									break 'b65;
								}
							} else {
								(v252, v253) = (v357, v360);
								break 'b65;
							}
						} else {
							(v252, v253) = (v357, v360);
							break 'b65;
						}
					}
				} else {
					(v252, v253) = (splat(0u32 as u32), splat(0u32 as u32));
					break 'b65;
				}
			}
			'b73: {
				if ((0u32 < v109)) {
					(v371, v372, v373, v374) = (0u32, splat(0u32 as u32), v252, v253);
					'l72: loop {
						'b79: {
							v375 = fla((fp as u64).wrapping_add(15616), 4);
							v536 = (fp as u64).wrapping_add(15616);
							{ let v: R<4> = splat64((0i64 as i64) as u64); let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r]; r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = v.0[r + 2]; r += 1; } R(_o) }; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, lo, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, hi, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *mut u32).add(4 * r), w.0[r]); } } }
							v377 = fla((fp as u64).wrapping_add(15872), 4);
							v379 = (((a1.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v381 = { let c0: R<4> = splat64(a0 as u64); let c1: R<4> = splat64(v85 as u64); let c2: R<4> = splat64(v45 as u64); let c3: R<2> = add_r(splat(v371 as u32), a6); i6336c7f7625f0db3(cx, fp.wrapping_add(18944), v3[0], v3[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], c2[0], c2[1], c2[2], c2[3], v379, c3[0], c3[1], v536) };
							{ let v = v381; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v3, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
							v383 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v384 = ceq_r(v383, splat((1i64 as i32) as u32));
							v386 = (((a1.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
							v387 = (v386 != 0u32);
							v388 = and_r(v384, splat(1));
							v391 = cne_r(v388, splat(((v387 as i32)) as u32));
							v392 = bic_r(v3, v391);
							v394 = bsl_r(v392, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
							if v118 {
								v403 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v404 = cne_r(v403, splat((0i64 as i32) as u32));
								v407 = v404;
								break 'b79;
							} else {
								v407 = splat(if v118 { u32::MAX } else { 0 });
								break 'b79;
							}
						}
						'b87: {
							v408 = v407;
							v409 = and_r(v3, v408);
							v410 = bic_r(v3, v408);
							v411 = any(&v409);
							if v411 {
								v414 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v416 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
								v417 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								v419 = { let c0: R<2> = splat(0u32 as u32); let c1: R<2> = splat(0u32 as u32); i43e50009d588a430(cx, fp.wrapping_add(18944), v409[0], v409[1], a0, v35, v414, v416, v417[0], v417[1], v417[2], v417[3], v394[0], v394[1], 0u64, c0[0], c0[1], 0u64, c1[0], c1[1], v121) };
								v422 = v419;
								break 'b87;
							} else {
								v422 = splat(v23 as u32);
								break 'b87;
							}
						}
						'b97: {
							v424 = bsl_r(v410, splat(0u32 as u32), v422);
							if v73 {
								v426 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v427 = cne_r(v426, splat((0i64 as i32) as u32));
								v430 = v427;
								break 'b97;
							} else {
								v430 = splat(if v73 { u32::MAX } else { 0 });
								break 'b97;
							}
						}
						'b108: {
							v431 = v430;
							v432 = bic_r(v3, v431);
							v433 = bsl_r(v432, splat(0u32 as u32), splat(1u32 as u32));
							v434 = (fp as u64).wrapping_add(16640);
							v435 = (fp as u64).wrapping_add(22016);
							i7f14204c8602f79f(cx, fp.wrapping_add(18944), v3[0], v3[1], v433[0], v433[1], a6[0], a6[1], a7, a8, v434.wrapping_sub(v435));
							v438 = v424;
							v439 = (fp as u64).wrapping_add(17152);
							i7f14204c8602f79f(cx, fp.wrapping_add(18944), v3[0], v3[1], v438[0], v438[1], a6[0], a6[1], a7, a8, v439.wrapping_sub(v435));
							v442 = v394;
							v445 = ceq_r(v442, splat(v121 as u32));
							v446 = bic_r(v3, v445);
							v447 = bsl_r(v446, splat(0u32 as u32), v438);
							v448 = (fp as u64).wrapping_add(17920);
							i7f14204c8602f79f(cx, fp.wrapping_add(18944), v3[0], v3[1], v447[0], v447[1], a6[0], a6[1], a7, a8, v448.wrapping_sub(v435));
							if v73 {
								v452 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v453 = cne_r(v452, splat((0i64 as i32) as u32));
								v456 = v453;
								break 'b108;
							} else {
								v456 = splat(if v73 { u32::MAX } else { 0 });
								break 'b108;
							}
						}
						'b115: {
							v457 = v456;
							v458 = and_r(v3, v457);
							v459 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v462 = and_r(v456, cne_r(v459, splat(4294967295u32 as u32)));
							v463 = and_r(v3, v462);
							v464 = any(&v463);
							if v464 {
								v466 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v467 = add_r(v466, v372);
								v468 = fla((fp as u64).wrapping_add(16640), 8);
								v469 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v470 = add_r(v467, v469);
								v471 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
								{ let c0: R<2> = splat(0u32 as u32); ifad9378d78969afc(cx, fp.wrapping_add(18944), v463[0], v463[1], a5, v470[0], v470[1], c0[0], c0[1], v471[0], v471[1], v471[2], v471[3]) };
								v473 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(14336)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v474 = add_r(v473, v372);
								v475 = ld_u32(((fp as u64).wrapping_add(16640)) as *const u8, iota(0), 8);
								v476 = add_r(v474, v475);
								v477 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15872)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
								v479 = (((a5.wrapping_add(600u64) as u64)) as *const u64).read_unaligned();
								sta_u32(add64(splat64(a5 as u64), add64(splat64(v479 as u64), mul64(splat64(4u64 as u64), cat_w(v476, R([vdupq_n_u32(0); 2]))))), v463, v477);
								i63df5cde2b985d64(cx, fp.wrapping_add(20480), v463[0], v463[1], a5, v476[0], v476[1], v477[0], v477[1]);
								break 'b115;
							} else {
								break 'b115;
							}
						}
						'b120: {
							v490 = cne_r(v438, splat(0u32 as u32));
							v491 = and_r(v3, v490);
							v492 = any(&v491);
							if v492 {
								'b121: {
									v495 = (((a1.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
									v497 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
									v498 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(15616)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
									if ((v220 != 4294967295u32)) {
										v515 = a3;
										break 'b121;
									} else {
										v515 = 0u64;
										break 'b121;
									}
								}
								v516 = add_r(splat(v220 as u32), v373);
								v517 = fla((fp as u64).wrapping_add(17152), 8);
								v518 = ld_u32(((fp as u64).wrapping_add(17152)) as *const u8, iota(0), 8);
								v519 = add_r(v516, v518);
								v520 = fla((fp as u64).wrapping_add(17920), 8);
								v521 = ld_u32(((fp as u64).wrapping_add(17920)) as *const u8, iota(0), 8);
								v523 = { let c0: R<2> = add_r(v374, v521); i43e50009d588a430(cx, fp.wrapping_add(18944), v491[0], v491[1], a0, v35, v495, v497, v498[0], v498[1], v498[2], v498[3], v442[0], v442[1], v515, v519[0], v519[1], a4, c0[0], c0[1], v121) };
								break 'b120;
							} else {
								break 'b120;
							}
						}
						v502 = fla((fp as u64).wrapping_add(16644), 8);
						v503 = ld_u32(((fp as u64).wrapping_add(16644)) as *const u8, iota(0), 8);
						v504 = add_r(v372, v503);
						v505 = fla((fp as u64).wrapping_add(17156), 8);
						v506 = ld_u32(((fp as u64).wrapping_add(17156)) as *const u8, iota(0), 8);
						v507 = add_r(v373, v506);
						v508 = fla((fp as u64).wrapping_add(17924), 8);
						v509 = ld_u32(((fp as u64).wrapping_add(17924)) as *const u8, iota(0), 8);
						v510 = add_r(v374, v509);
						v511 = any(&v3);
						if v511 {
							v525 = v371.wrapping_add(a7);
							if v511 {
								if ((v525 < v109)) {
									(v371, v372, v373, v374) = (v525, v504, v507, v510);
									continue 'l72;
								} else {
									v396 = v510;
									break 'b73;
								}
							} else {
								v396 = v510;
								break 'b73;
							}
						} else {
							v396 = v510;
							break 'b73;
						}
					}
				} else {
					v396 = v253;
					break 'b73;
				}
			}
			v398 = (words2(v396)[first(&v3) & 7] as u32);
			v399 = i63eab184ec5ff4c7(cx, fp.wrapping_add(18944), v3[0], v3[1], a4, v398, a6[0], a6[1], a7, a8);
			return ;
		}
	}
}

/// `consolidate_sort_inner`, called.
pub(super) unsafe extern "C" fn ibdb63c21214fac82(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: u64;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: bool;
	let mut v86: bool;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: R<2>;
	let mut v96: u32;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v103: R<4>;
	let mut v104: u64;
	let mut v105: u64;
	let mut v109: R<2>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v114: u64;
	let mut v115: u64;
	let mut v119: R<4>;
	let mut v121: R<2>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (fp as u64).wrapping_add(7936);
	v51 = (fp as u64).wrapping_add(55808);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(38912), v5[0], v5[1], v50.wrapping_sub(v51));
	v54 = fla((fp as u64).wrapping_add(7936), 176);
	v55 = (l64(v54)[first(&v5) & 7] as u64);
	core::ptr::copy((v55 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v57 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v57 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v61 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v57);
			v65 = a1.wrapping_add((((v57.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v68 = a2.wrapping_add(((v57.wrapping_mul(v48) as u64)));
			v74 = ((v57.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v78 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v79 = (v78 != 0u32);
			if v79 {
				v86 = v79;
				break 'b5;
			} else {
				v83 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v84 = (v83 != 0u32);
				v86 = v84;
				break 'b5;
			}
		}
		if v86 {
			return ;
		} else {
			v91 = add_r(splat(a27.wrapping_sub(v61).wrapping_mul(8u32) as u32), a28);
			v96 = (((v75.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v98 = cge_r(v91, splat(v96 as u32));
			v99 = and_r(v5, v98);
			v100 = bic_r(v5, v99);
			v101 = any(&v100);
			if v101 {
				v103 = fla((fp as u64).wrapping_add(19968), 216);
				v104 = (fp as u64).wrapping_add(19968);
				v105 = (fp as u64).wrapping_add(58880);
				i767a4e028e321af8(cx, fp.wrapping_add(38912), v100[0], v100[1], v50, v65, v68, true, v104.wrapping_sub(v105));
				v109 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v110 = v65.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v100[0], v100[1], v50, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				v114 = (fp as u64).wrapping_add(35840);
				v115 = (fp as u64).wrapping_add(41984);
				i7489e3539928ab5c(cx, fp.wrapping_add(38912), v100[0], v100[1], v112, v109[0], v109[1], v114.wrapping_sub(v115));
				v119 = ld_u64(((fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v121 = ld_u32(((fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
				v122 = (((v110 as u64)) as *const u32).read_unaligned();
				v123 = ifb64803d849ff25c(cx, fp.wrapping_add(38912), v100[0], v100[1], v50, v122);
				v124 = id012745d8a600ca7(cx, fp.wrapping_add(38912), v100[0], v100[1], v103[0], v103[1], v103[2], v103[3], v109[0], v109[1], v91[0], v91[1]);
				sta_u32_o(add64(v119, cat_w(add_r(v121, mul_r(splat(4u32 as u32), v124)), R([vdupq_n_u32(0); 2]))), v100, v91);
				return ;
			} else {
				return ;
			}
		}
	}
}

