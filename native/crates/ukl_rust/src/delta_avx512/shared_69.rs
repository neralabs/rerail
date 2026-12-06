//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx512::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx512_w16::*;
use super::shared::*;

/// `k0_term`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie171a95fc53c483d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: R<1>, a3: u64) -> R<1> {
	let mut v2: R<1>;
	let mut v7: R<1>;
	let mut v17: u32;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: i64;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v41: bool;
	let mut v44: R<1>;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v47: bool;
	let mut v50: R<1>;
	let mut v51: R<1>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v58: R<1>;
	let mut v61: R<2>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: bool;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v52: R<1>;
	let mut v77: R<1>;
	let mut v78: u32;
	let mut v72: bool;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v83: i64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v99: R<2>;
	let mut v148: u64;
	let mut v100: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v109: bool;
	let mut v118: R<1>;
	let mut v119: bool;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v122: i64;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v136: i64;
	let mut v141: bool;
	let mut v144: R<1>;
	let mut v145: R<1>;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v17 = 0u32;
		v26 = i584c08ec20ee5874(cx, fp.wrapping_add(3072), v2, a0, a2);
		v27 = and_r(v26, splat(65535u32 as u32));
		v29 = ceq_r(v27, splat(42u32 as u32));
		v30 = and_r(v2, v29);
		v31 = bic_r(v2, v29);
		v32 = any(&v30);
		if v32 {
			v35 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
			v36 = cat_w(a2, R([vdupq_n_u32(0); 1]));
			v37 = ice61153c146f1bc8(cx, fp.wrapping_add(2048), v30, a0, a2);
			i207b958cb5676a88(cx, fp.wrapping_add(2048), v30, a1, 3u32, splat64(v35 as u64), v36, v37, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
						v55 = a0.wrapping_add(16u64);
						v56 = (((v55 as u64)) as *const u64).read_unaligned();
						v58 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a2));
						v61 = add64(cat_w(v58, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
						v63 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v56 as u64))) as *const u8, ix_on(v45, v58), 1);
						v65 = ceq_r(v63, splat(0u32 as u32));
						v66 = and_r(v45, v65);
						v67 = any(&v66);
						if v67 {
							(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v66)] as u32));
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
						v83 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
						v84 = cat_w(a2, R([vdupq_n_u32(0); 1]));
						v85 = (((v55 as u64)) as *const u64).read_unaligned();
						v87 = ld_u32((0u64.wrapping_add(4u64).wrapping_add((v85 as u64))) as *const u8, ix_on(v79, v58), 1);
						i207b958cb5676a88(cx, fp.wrapping_add(2048), v79, a1, 4u32, splat64(v83 as u64), v84, cat_w(v87, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
							v100 = i63d8bd829b3e6cbe(cx, fp.wrapping_add(2048), v94, splat64(a0 as u64), a2, v148);
							v102 = ceq_r(v100, R([vdupq_n_u32(0); 1]));
							v103 = and_r(v94, v102);
							v104 = any(&v103);
							if v104 {
								(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v103)] as u32));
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
							v122 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							v123 = cat_w(a2, R([vdupq_n_u32(0); 1]));
							v124 = { let lo: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(0) as *const u32).add(16 * r)) }]); let hi: R<1> = R([{ let r = 0usize; vld1q_u32((((fp as u64).wrapping_add(1280)).wrapping_add(128) as *const u32).add(16 * r)) }]); { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r < 1 { lo.0[r] } else { hi.0[r - 1] }; r += 1; } R(_o) } };
							i207b958cb5676a88(cx, fp.wrapping_add(2048), v118, a1, 5u32, splat64(v122 as u64), v123, v124, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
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
							v136 = (((a0.wrapping_add(176u64) as u64)) as *const i64).read_unaligned();
							i207b958cb5676a88(cx, fp.wrapping_add(2048), v130, a1, 6u32, splat64(v136 as u64), cat_w(a2, R([vdupq_n_u32(0); 1])), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
							break 'b29;
						} else {
							break 'b29;
						}
					}
					v141 = any(&v131);
					if v141 {
						(((a3 as u64)) as *mut u32).write_unaligned((words1(a2)[last(&v131)] as u32));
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

/// `wv_mode`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie18575e8e1dc0865(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v6: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v33: R<1>;
	let mut v34: R<1>;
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
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v55: u64;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v60: R<1>;
	let mut v61: R<1>;
	let mut v62: u64;
	let mut v63: R<2>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: bool;
	let mut v69: R<2>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v98: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<2>;
	let mut v105: R<1>;
	let mut v106: R<1>;
	let mut v109: R<2>;
	let mut v110: R<1>;
	let mut v113: R<1>;
	let mut v114: R<2>;
	let mut v115: R<1>;
	let mut v116: bool;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: bool;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v129: R<1>;
	let mut v132: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: bool;
	let mut v140: R<2>;
	let mut v141: R<1>;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<2>;
	let mut v148: R<1>;
	let mut v149: R<1>;
	let mut v150: u64;
	let mut v153: R<2>;
	let mut v154: R<1>;
	let mut v157: R<1>;
	let mut v158: R<2>;
	let mut v159: R<1>;
	let mut v161: R<1>;
	let mut v162: R<1>;
	let mut v166: R<2>;
	'b3: {
		v6 = k;
		v29 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v6);
		v30 = and_r(v29, splat(255u32 as u32));
		v33 = lda_u32_o(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v6);
		v34 = add_r(a5, splat(32u32 as u32));
		v37 = lda_u32_o(add64(a0, cat_w(v34, R([vdupq_n_u32(0); 1]))), v6);
		v38 = ceq_r(v37, splat(2u32 as u32));
		v40 = orr_r(v38, ceq_r(v37, splat(4u32 as u32)));
		v42 = orr_r(v40, ceq_r(v37, splat(5u32 as u32)));
		v43 = v42;
		v44 = and_r(v6, v43);
		v45 = any(&v44);
		if v45 {
			v47 = i244ef78c0981878b(cx, fp.wrapping_add(3584), v44, a0, a1, a2, a3, a4, v34);
			v49 = bsl_r(v44, ne64(v47, a2), v42);
			v52 = v49;
			break 'b3;
		} else {
			v52 = v42;
			break 'b3;
		}
	}
	'b8: {
		v53 = v52;
		v54 = and_r(v6, v53);
		v55 = 0u64.wrapping_shl(32u64 as u32);
		v56 = bic_r(v6, v54);
		v57 = any(&v56);
		if v57 {
			v60 = ceq_r(v30, splat(6u32 as u32));
			v61 = and_r(v56, v60);
			v62 = 1u64.wrapping_shl(32u64 as u32);
			v63 = bsl_w(v61, splat64(v62 as u64), splat64(v55 as u64));
			v64 = orr_r(v54, v61);
			v65 = bic_r(v56, v64);
			v66 = any(&v65);
			if v66 {
				'b11: {
					v71 = ceq_r(v30, splat(2u32 as u32));
					v72 = v71;
					v73 = bic_r(v65, v72);
					v74 = ceq_r(v30, splat(3u32 as u32));
					v75 = v74;
					v76 = bic_r(v73, v75);
					v82 = add_r(a5, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), bsl_r(v73, bsl_r(v76, splat(1u32 as u32), splat(2u32 as u32)), splat(3u32 as u32))))));
					v83 = add_r(a5, splat(48u32 as u32));
					v86 = lda_u32_o(add64(a0, cat_w(v82, R([vdupq_n_u32(0); 1]))), v65);
					v87 = ceq_r(v86, splat(2u32 as u32));
					v89 = orr_r(v87, ceq_r(v86, splat(4u32 as u32)));
					v92 = orr_r(v89, ceq_r(v86, splat(5u32 as u32)));
					v93 = and_r(v65, v92);
					v94 = any(&v93);
					if v94 {
						v97 = i244ef78c0981878b(cx, fp.wrapping_add(3584), v93, a0, a1, a2, a3, a4, v82);
						v98 = lt64s(v97, splat64((0i64 as i64) as u64));
						v102 = orr_r(v98, ge64s(v97, cat_w(v33, R([vdupq_n_u32(0); 1]))));
						v103 = and_r(v93, v102);
						v104 = bsl_w(v103, splat64(v55 as u64), v63);
						v105 = orr_r(v64, v103);
						v106 = bic_r(v93, v105);
						v109 = bsl_w(v106, orr_r(splat64(v62 as u64), v97), v104);
						v110 = orr_r(v105, v106);
						(v113, v114) = (v110, v109);
						break 'b11;
					} else {
						(v113, v114) = (v64, v63);
						break 'b11;
					}
				}
				v115 = bic_r(v65, v113);
				v116 = any(&v115);
				if v116 {
					'b16: {
						v118 = orr_r(v71, v74);
						v119 = v118;
						v120 = and_r(v115, v119);
						v121 = any(&v120);
						if v121 {
							v126 = lda_u32_o(add64(a0, cat_w(v83, R([vdupq_n_u32(0); 1]))), v120);
							v127 = ceq_r(v126, splat(2u32 as u32));
							v129 = orr_r(v127, ceq_r(v126, splat(4u32 as u32)));
							v132 = bsl_r(v120, orr_r(v129, ceq_r(v126, splat(5u32 as u32))), v118);
							v135 = v132;
							break 'b16;
						} else {
							v135 = v118;
							break 'b16;
						}
					}
					'b19: {
						v136 = v135;
						v137 = and_r(v115, v136);
						v138 = any(&v137);
						if v138 {
							v140 = i244ef78c0981878b(cx, fp.wrapping_add(3584), v137, a0, a1, a2, a3, a4, v83);
							v141 = lt64s(v140, splat64((0i64 as i64) as u64));
							v145 = orr_r(v141, ge64s(v140, cat_w(v33, R([vdupq_n_u32(0); 1]))));
							v146 = and_r(v137, v145);
							v147 = bsl_w(v146, splat64(v55 as u64), v114);
							v148 = orr_r(v113, v146);
							v149 = bic_r(v137, v148);
							v150 = 2u64.wrapping_shl(32u64 as u32);
							v153 = bsl_w(v149, orr_r(splat64(v150 as u64), v140), v147);
							v154 = orr_r(v148, v149);
							(v157, v158) = (v154, v153);
							break 'b19;
						} else {
							(v157, v158) = (v113, v114);
							break 'b19;
						}
					}
					v159 = bic_r(v115, v157);
					v161 = ceq_r(v33, splat(0u32 as u32));
					v162 = bic_r(v159, v161);
					v166 = bsl_w(v159, shl64(cat_w(bsl_r(v162, splat(3u32 as u32), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v158);
					v69 = v166;
					break 'b8;
				} else {
					v69 = v114;
					break 'b8;
				}
			} else {
				v69 = v63;
				break 'b8;
			}
		} else {
			v69 = splat64(v55 as u64);
			break 'b8;
		}
	}
	return v69;
}

/// `clif_f16_width`, called.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie18e8bd154b0b15b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v11: u32;
	v0 = k;
	v11 = (((a1.wrapping_add((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v11.wrapping_shr(4u32.wrapping_mul(a3) as u32) & 15u32));
}

/// `merge_place_items_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie1f7cd821360f990(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	if62cd387a848791b(cx, fp.wrapping_add(20480), v6);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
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
								v142 = ife4aa4a53b17c513(cx, fp.wrapping_add(20480), v111, v51, v138, a2.wrapping_add(((v81.wrapping_mul(v50) as u64))), v88, v89);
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

/// `member_kill`, called.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie206fd394c6ef305(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v3: R<1>;
	let mut v7: R<1>;
	let mut v10: u32;
	let mut v18: u64;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: u64;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v33: R<1>;
	let mut v34: bool;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<1>;
	let mut v46: R<2>;
	let mut v48: R<1>;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v56: R<2>;
	let mut v57: R<1>;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v64: R<2>;
	let mut v65: R<1>;
	let mut v67: R<1>;
	let mut v70: R<1>;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: bool;
	let mut v78: R<2>;
	let mut v80: R<1>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<1>;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: u64;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v98: R<2>;
	let mut v102: R<2>;
	let mut v106: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: bool;
	let mut v120: R<1>;
	let mut v121: R<1>;
	let mut v122: bool;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v127: R<1>;
	let mut v128: u32;
	let mut v129: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v130: bool;
	let mut v141: R<1>;
	let mut v144: R<1>;
	let mut v145: R<1>;
	let mut v146: bool;
	let mut v132: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v154: R<1>;
	let mut v155: R<1>;
	let mut v156: bool;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: bool;
	let mut v159: u32;
	let mut v162: R<1>;
	'b5: {
		v3 = k;
		v7 = R([vdupq_n_u32(0); 1]);
		v10 = 0u32;
		v18 = (l64(a0)[first(&v3) & 15] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v3, v20);
		v22 = (l64(a1)[first(&v3) & 15] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v3, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v30 = cne_r(lda_u8(add64(a1, splat64(64u64 as u64)), v3), R([vdupq_n_u32(0); 1]));
				v32 = ceq_r(v30, R([vdupq_n_u32(0); 1]));
				v33 = and_r(v3, v32);
				v34 = any(&v33);
				if v34 {
					v40 = add64(a1, splat64(16u64 as u64));
					v41 = lda_u64(v40, v33);
					v42 = lda_u64(v40, v33);
					v44 = lda_u32_o(add64(v42, splat64(8u64 as u64)), v33);
					v46 = i7dee85b540141b25(cx, fp.wrapping_add(34816), v33, v41, 0u32, add_r(v44, a2), splat(1u32 as u32), 0u64);
					v48 = lo::<1, 2>(v46);
					(v51, v52) = (v33, v48);
					break 'b6;
				} else {
					(v51, v52) = (v7, splat(v10 as u32));
					break 'b6;
				}
			}
			v53 = bic_r(v3, v51);
			v54 = any(&v53);
			if v54 {
				'b11: {
					v56 = lda_u64(a1, v53);
					v57 = i6d9f54f1c1904298(cx, fp.wrapping_add(33280), v53, v56, a2);
					v58 = ceq_r(v57, R([vdupq_n_u32(0); 1]));
					v59 = v58;
					v60 = bic_r(v53, v59);
					v61 = any(&v60);
					if v61 {
						v64 = lda_u64(a1, v60);
						v65 = i7aa8d58de9051095(cx, fp.wrapping_add(33280), v60, v64, a2);
						v67 = bsl_r(v60, R([{ let r = 0usize; vcgeq_s32(vreinterpretq_s32_u32(v65.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])) }]), v58);
						v70 = v67;
						break 'b11;
					} else {
						v70 = v58;
						break 'b11;
					}
				}
				v71 = v70;
				v72 = and_r(v53, v71);
				v73 = bsl_r(v72, splat(4294967295u32 as u32), v52);
				v74 = orr_r(v51, v72);
				v75 = bic_r(v53, v74);
				v76 = any(&v75);
				if v76 {
					'b16: {
						v78 = fla((fp as u64).wrapping_add(8448), 368);
						v80 = lda_u32(add64(a1, splat64(52u64 as u64)), v75);
						v81 = lda_u64(a1, v75);
						v82 = add64(a1, splat64(56u64 as u64));
						v83 = lda_u32(v82, v75);
						v84 = fla((fp as u64).wrapping_add(20224), 368);
						v85 = (l64(a0)[first(&v75) & 15] as u64);
						v87 = eq64(a0, splat64(v85 as u64));
						v88 = bic_r(v75, v87);
						v89 = (l64(v81)[first(&v75) & 15] as u64);
						v91 = eq64(v81, splat64(v89 as u64));
						v92 = bic_r(v75, v91);
						v93 = orr_r(v88, v92);
						v94 = any(&v93);
						if v94 {
							idecea8a11116c632(cx, fp.wrapping_add(33280), v75, a0, v80, v81, a2, v83);
							v98 = fla((fp as u64).wrapping_add(52224), 368);
							cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						} else {
							i1b1c41d225356a8c(cx, fp.wrapping_add(33280), v75, v85, v80, v89, a2, v83);
							v102 = fla((fp as u64).wrapping_add(52224), 368);
							cpyb((fp as u64).wrapping_add(20224), (fp as u64).wrapping_add(52224), &v75, 368);
							break 'b16;
						}
					}
					cpyb((fp as u64).wrapping_add(8448), (fp as u64).wrapping_add(20224), &v75, 368);
					v106 = iae82c4b4fca10182(cx, fp.wrapping_add(33280), v75, v78);
					(v108, v109, v110, v111) = (v75, v106, v74, v73);
					'l17: loop {
						'b22: {
							v112 = any(&v108);
							if v112 {
								v120 = cne_r(v109, splat(4294967295u32 as u32));
								v121 = and_r(v108, v120);
								v122 = any(&v121);
								if v122 {
									(v127, v128, v129) = (v121, 0u32, splat(if true { u32::MAX } else { 0 }));
									'l23: loop {
										'b28: {
											v130 = any(&v127);
											if v130 {
												v141 = lda_u32(v82, v127);
												v144 = and_r(clt_r(splat(v128 as u32), v141), v129);
												v145 = and_r(v127, v144);
												v146 = any(&v145);
												if v146 {
													v150 = i68e35512911ef231(cx, fp.wrapping_add(33280), v145, add64(v78, splat64(184u64 as u64)), v109, splat(v128 as u32));
													v151 = lda_u64(a1, v145);
													v152 = ibf86343aaae0c354(cx, fp.wrapping_add(33280), v145, v151, a2, splat(v128 as u32));
													v154 = bsl_r(v145, eq64(v150, v152), v129);
													v155 = bic_r(v145, v110);
													v156 = any(&v155);
													if v156 {
														v159 = v128.wrapping_add(1u32);
														(v127, v128, v129) = (v155, v159, v154);
														continue 'l23;
													} else {
														v132 = v154;
														break 'b28;
													}
												} else {
													v132 = v129;
													break 'b28;
												}
											} else {
												v132 = v129;
												break 'b28;
											}
										}
										v133 = bic_r(v121, v110);
										v134 = v132;
										v135 = and_r(v133, v134);
										v136 = bsl_r(v135, v109, v111);
										v137 = orr_r(v110, v135);
										v138 = bic_r(v121, v137);
										v139 = any(&v138);
										if v139 {
											v162 = iae82c4b4fca10182(cx, fp.wrapping_add(33280), v138, v78);
											(v108, v109, v110, v111) = (v138, v162, v137, v136);
											continue 'l17;
										} else {
											(v114, v115) = (v137, v136);
											break 'b22;
										}
									}
								} else {
									(v114, v115) = (v110, v111);
									break 'b22;
								}
							} else {
								(v114, v115) = (v110, v111);
								break 'b22;
							}
						}
						v116 = bic_r(v75, v114);
						v117 = bsl_r(v116, splat(4294967295u32 as u32), v115);
						v38 = v117;
						break 'b5;
					}
				} else {
					v38 = v73;
					break 'b5;
				}
			} else {
				v38 = v52;
				break 'b5;
			}
		} else {
			v36 = i04493eeb0b548683(cx, fp.wrapping_add(0), v3, v18, v22, a2);
			v38 = v36;
			break 'b5;
		}
	}
	return v38;
}

/// `runs_set`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie240f68871c3129d(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: R<2>) {
	let mut v0: R<1>;
	let mut v14: u64;
	let mut v18: u8;
	let mut v22: R<1>;
	let mut v29: R<1>;
	let mut v33: R<2>;
	v0 = k;
	v14 = (((a0.wrapping_add(((472u32.wrapping_add(8u32.wrapping_mul(a2)) as u64))) as u64)) as *const u64).read_unaligned();
	v18 = (((a0.wrapping_add(((376u32.wrapping_add(a2) as u64))) as u64)) as *const u8).read_unaligned();
	if ((((v18 as u32)) != 0u32)) {
		v22 = mul_r(splat(8u32 as u32), a1);
		stg_u64_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v22, 1, v0, a3);
		return ;
	} else {
		v29 = mul_r(splat(4u32 as u32), a1);
		v33 = add64(splat64(a0 as u64), add64(splat64(v14 as u64), cat_w(v29, R([vdupq_n_u32(0); 1]))));
		stg_u32_o((0u64.wrapping_add((v14 as u64)).wrapping_add((a0 as u64))) as *mut u8, v29, 1, v0, (lo::<1, 2>(a3)));
		return ;
	}
}

/// `clif_f16_parent_step`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie269c7432bc7f4b5(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<2> {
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
			v20 = ibc9e981a4a84681c(cx, fp.wrapping_add(4096), v16, a0, a1, a2, 0u32, v19);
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

/// `merge_encwords_items_n`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie287167879dfe897(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v2: R<1>;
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
	let mut v45: u64;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u64;
	let mut v53: u32;
	let mut v59: u32;
	let mut v64: u32;
	'b3: {
		v2 = k;
		v13 = (fp as u64).wrapping_add(7424);
		v14 = (fp as u64).wrapping_add(14336);
		i26cf2f84b2f47a66(cx, fp.wrapping_add(32768), v2, a0, a1, a2, false);
		v16 = (fp as u64).wrapping_add(52736);
		core::ptr::copy((v16 as u64) as *const u8, (v14 as u64) as *mut u8, 216);
		core::ptr::copy((v16 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
		v20 = (((v14.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v21 = (fp as u64).wrapping_add(21248);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v23);
		v25 = (fp as u64).wrapping_add(23296);
		ib6f89b729b1e0310(cx, fp.wrapping_add(32768), v2, v24, v20);
		v27 = (fp as u64).wrapping_add(35840);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v30 = (((v22 as u64)) as *const u32).read_unaligned();
		v31 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v30);
		v33 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v34 = icf4e1a1928d3c175(cx, fp.wrapping_add(32768), v2, a0, v33);
		v35 = (fp as u64).wrapping_add(32768);
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v37 = (((v35 as u64)) as *const u64).read_unaligned();
		v39 = (((v37.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v40 = (fp as u64).wrapping_add(28928);
		ibc47fd26fe4b20c9(cx, fp.wrapping_add(32768), v2, v34, v13, v39);
		v42 = (fp as u64).wrapping_add(58880);
		core::ptr::copy((v42 as u64) as *const u8, (v40 as u64) as *mut u8, 104);
		v45 = (((v40.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v47 = (((v40.wrapping_add(60u64) as u64)) as *const u32).read_unaligned();
		v49 = (((v40.wrapping_add(100u64) as u64)) as *const u32).read_unaligned();
		core::ptr::copy((v21 as u64) as *const u8, (v35 as u64) as *mut u8, 64);
		v51 = (((v35 as u64)) as *const u64).read_unaligned();
		v53 = (((v51.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v53 != 0u32)) {
			v59 = 0u32;
			break 'b3;
		} else {
			if ((v49 != 0u32)) {
				v64 = (((v45.wrapping_add(((v47.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
				v59 = v64;
				break 'b3;
			} else {
				v59 = 0u32;
				break 'b3;
			}
		}
	}
	return v59;
}

/// `consolidate_encruns`'s chunk of every lane.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie2938821919a2c80(cx: Cx) {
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
	ie4b96073cf45de1f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `reach`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie319f9fccfae339a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u32, a2: R<2>) -> R<1> {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<1>;
	let mut v29: R<1>;
	let mut v32: R<1>;
	let mut v35: R<1>;
	let mut v38: R<1>;
	'b3: {
		v3 = k;
		v15 = (((a0.wrapping_add((((a1 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		v18 = ge64(splat64(((v15 as u64)) as u64), a2);
		v19 = and_r(v3, v18);
		v20 = bic_r(v3, v19);
		v21 = any(&v20);
		if v21 {
			v26 = a0.wrapping_add((((30u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
			v28 = lt64(splat64(4294967295u64 as u64), a2);
			v29 = bic_r(v20, v28);
			{ let b = bits(&v20); let xs = words1(bsl_r(v29, (lo::<1, 2>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
			(((a0.wrapping_add(364u64) as u64)) as *mut u32).write_unaligned(1u32);
			v35 = bsl_r(v20, splat(if false { u32::MAX } else { 0 }), splat(if true { u32::MAX } else { 0 }));
			v38 = v35;
			break 'b3;
		} else {
			v38 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v38;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie376d6404b5ebb6a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v13: u64;
	let mut v16: i64;
	let mut v18: i32;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: R<1>;
	let mut v30: u32;
	let mut v31: R<2>;
	let mut v32: R<1>;
	let mut v46: R<1>;
	let mut v47: R<2>;
	let mut v35: u64;
	let mut v37: u32;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v48: R<1>;
	let mut v53: u32;
	'b4: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 1]);
		v13 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v13 as u64), v9);
			'l3: loop {
				v35 = v24.wrapping_add(((v30.wrapping_mul(200u32) as u64)));
				v37 = (((base_on(&v29, (v35.wrapping_add(0u64) as u64)) as u64)) as *const u32).read_unaligned();
				v39 = ceq_r(splat(v37 as u32), a1);
				v40 = and_r(v29, v39);
				v41 = bsl_w(v40, splat64(v35 as u64), v31);
				v42 = orr_r(v32, v40);
				v43 = bic_r(v29, v42);
				v44 = any(&v43);
				if v44 {
					v53 = v30.wrapping_add(1u32);
					if v44 {
						if ((v53 < v26)) {
							(v29, v30, v31, v32) = (v43, v53, v41, v42);
							continue 'l3;
						} else {
							(v46, v47) = (v42, v41);
							break 'b4;
						}
					} else {
						(v46, v47) = (v42, v41);
						break 'b4;
					}
				} else {
					(v46, v47) = (v42, v41);
					break 'b4;
				}
			}
		} else {
			(v46, v47) = (v9, splat64(v13 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `rr_child`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3ccdbd1f9bbf9f1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
	let mut v0: R<1>;
	let mut v4: R<1>;
	let mut v10: u32;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v34: R<1>;
	let mut v39: R<1>;
	let mut v40: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v25: R<1>;
	let mut v47: R<1>;
	v0 = k;
	v4 = R([vdupq_n_u32(0); 1]);
	v10 = 0u32;
	v11 = add64(a0, splat64(8u64 as u64));
	v12 = lda_u64(v11, v0);
	v13 = add64(a0, splat64(40u64 as u64));
	v14 = lda_u64(v11, v0);
	v15 = id37e96ebc7eb350d(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = i266485eecdc76870(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i4217bfbdacd4a50c(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
						(v17, v18, v19, v20) = (v43, v47, v41, v42);
						continue 'l1;
					} else {
						(v23, v24) = (v42, v41);
						break 'b6;
					}
				} else {
					(v23, v24) = (v20, v19);
					break 'b6;
				}
			} else {
				(v23, v24) = (v20, v19);
				break 'b6;
			}
		}
		v25 = bic_r(v0, v23);
		return bsl_r(v25, splat(4294967295u32 as u32), v24);
	}
}

/// `wv_port`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie3f7eb9171c9ce1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v1: R<1>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v24: u32;
	let mut v26: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v36: u32;
	'b3: {
		v1 = k;
		v15 = ie4f9ad5a21f2e101(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v17.wrapping_mul(a3).wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v26 = (((v24 as i32)) < (0i64 as i32));
		if v26 {
			v28 = ia461d7c55ebe86a3(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4);
			v29 = (v28 == 4294967295u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v26;
			break 'b3;
		}
	}
	'b6: {
		if v32 {
			v36 = 2147483648u32;
			break 'b6;
		} else {
			v36 = 0u32;
			break 'b6;
		}
	}
	return ((v15 | v36));
}

/// `k0_text`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie40f73ccac6ab2b2(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v6: u64;
	let mut v8: R<1>;
	let mut v9: R<1>;
	let mut v10: bool;
	let mut v13: R<2>;
	let mut v18: R<1>;
	let mut v19: R<2>;
	let mut v23: R<2>;
	let mut v21: R<2>;
	'b3: {
		v0 = k;
		v6 = (l64(a0)[first(&v0) & 15] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v0, v8);
		v10 = any(&v9);
		if v10 {
			v13 = lda_u64_o(add64(a0, splat64(16u64 as u64)), v0);
			v18 = lda_u32_o(add64(v13, cat_w(add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 1]))), v0);
			v19 = cat_w(v18, R([vdupq_n_u32(0); 1]));
			v23 = v19;
			break 'b3;
		} else {
			v21 = ice61153c146f1bc8(cx, fp.wrapping_add(0), v0, v6, a1);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wave_head_scan_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4214aa420811efd(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v25: R<1>;
	let mut v83: u32;
	let mut v85: u32;
	let mut v86: u32;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u64;
	let mut v93: u32;
	let mut v97: u32;
	let mut v101: u64;
	let mut v104: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v112: u64;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: bool;
	let mut v122: bool;
	let mut v119: u32;
	let mut v120: bool;
	let mut v127: R<1>;
	let mut v132: u32;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v136: R<1>;
	let mut v137: bool;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v160: u32;
	let mut v161: u64;
	let mut v163: u32;
	let mut v164: u64;
	let mut v165: u32;
	let mut v167: u32;
	let mut v169: u32;
	let mut v170: u64;
	let mut v171: u64;
	let mut v172: u32;
	let mut v173: u64;
	let mut v174: u64;
	let mut v175: u32;
	let mut v176: u64;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v182: u64;
	let mut v187: R<1>;
	let mut v188: u32;
	let mut v189: R<1>;
	let mut v190: bool;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v192: R<1>;
	let mut v208: u32;
	let mut v209: bool;
	let mut v193: u32;
	let mut v194: u64;
	let mut v196: u32;
	let mut v197: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: bool;
	let mut v212: bool;
	let mut v213: R<1>;
	let mut v216: R<1>;
	let mut v231: u64;
	let mut v232: bool;
	let mut v234: R<1>;
	let mut v237: R<1>;
	let mut v217: R<1>;
	let mut v218: R<1>;
	let mut v220: R<1>;
	let mut v221: R<1>;
	let mut v222: bool;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: R<1>;
	let mut v242: bool;
	let mut v224: u32;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: bool;
	let mut v252: u32;
	let mut v253: bool;
	let mut v256: bool;
	let mut v257: R<1>;
	let mut v258: R<1>;
	let mut v259: bool;
	let mut v263: R<1>;
	let mut v267: R<1>;
	let mut v268: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v289: R<1>;
	let mut v290: R<1>;
	let mut v264: R<1>;
	let mut v265: bool;
	let mut v272: u32;
	let mut v274: u32;
	let mut v280: u32;
	let mut v283: R<1>;
	let mut v284: R<1>;
	let mut v285: R<1>;
	let mut v286: R<1>;
	let mut v287: bool;
	let mut v291: R<1>;
	let mut v292: bool;
	let mut v296: R<1>;
	let mut v301: u32;
	let mut v302: u64;
	let mut v304: u32;
	let mut v308: R<1>;
	let mut v309: R<1>;
	let mut v329: R<1>;
	let mut v330: u32;
	let mut v331: R<1>;
	let mut v778: u32;
	let mut v779: R<2>;
	let mut v781: R<2>;
	let mut v314: u32;
	let mut v316: R<1>;
	let mut v310: R<1>;
	let mut v311: bool;
	let mut v332: bool;
	let mut v785: R<1>;
	let mut v786: u32;
	let mut v787: R<1>;
	let mut v319: u32;
	let mut v340: u32;
	let mut v342: R<1>;
	let mut v343: R<1>;
	let mut v344: bool;
	let mut v334: R<1>;
	let mut v788: bool;
	let mut v939: R<1>;
	let mut v940: u32;
	let mut v941: R<1>;
	let mut v347: u32;
	let mut v353: u32;
	let mut v354: bool;
	let mut v335: R<1>;
	let mut v336: R<1>;
	let mut v337: bool;
	let mut v799: R<1>;
	let mut v800: R<1>;
	let mut v801: bool;
	let mut v790: R<1>;
	let mut v942: bool;
	let mut v359: R<1>;
	let mut v362: R<1>;
	let mut v420: R<1>;
	let mut v421: R<1>;
	let mut v804: u32;
	let mut v805: bool;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v794: R<1>;
	let mut v795: R<1>;
	let mut v796: bool;
	let mut v947: R<1>;
	let mut v948: R<1>;
	let mut v949: bool;
	let mut v944: R<1>;
	let mut v363: R<1>;
	let mut v364: R<1>;
	let mut v365: bool;
	let mut v422: bool;
	let mut v808: u32;
	let mut v815: u32;
	let mut v818: R<1>;
	let mut v821: R<1>;
	let mut v842: u32;
	let mut v843: u64;
	let mut v844: u32;
	let mut v845: u32;
	let mut v849: R<2>;
	let mut v952: u32;
	let mut v953: bool;
	let mut v368: u32;
	let mut v374: u32;
	let mut v376: R<1>;
	let mut v379: R<1>;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: bool;
	let mut v822: R<1>;
	let mut v823: R<1>;
	let mut v824: bool;
	let mut v853: R<1>;
	let mut v854: u32;
	let mut v855: R<1>;
	let mut v856: R<2>;
	let mut v961: R<1>;
	let mut v957: bool;
	let mut v959: R<1>;
	let mut v380: R<1>;
	let mut v381: R<1>;
	let mut v382: bool;
	let mut v443: R<1>;
	let mut v444: R<1>;
	let mut v424: R<1>;
	let mut v426: R<1>;
	let mut v427: R<1>;
	let mut v428: R<1>;
	let mut v430: u32;
	let mut v432: u32;
	let mut v433: u32;
	let mut v447: R<1>;
	let mut v448: u32;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v826: u32;
	let mut v828: R<1>;
	let mut v831: R<1>;
	let mut v857: bool;
	let mut v929: u32;
	let mut v962: R<1>;
	let mut v963: R<1>;
	let mut v964: R<1>;
	let mut v965: R<1>;
	let mut v966: bool;
	let mut v993: u32;
	let mut v994: R<2>;
	let mut v996: R<2>;
	let mut v389: u32;
	let mut v390: u64;
	let mut v393: R<1>;
	let mut v394: R<1>;
	let mut v395: bool;
	let mut v398: R<1>;
	let mut v451: bool;
	let mut v832: R<1>;
	let mut v833: bool;
	let mut v860: R<1>;
	let mut v861: R<1>;
	let mut v862: bool;
	let mut v969: u32;
	let mut v975: u64;
	let mut v979: R<1>;
	let mut v982: R<1>;
	let mut v1000: R<1>;
	let mut v1001: u32;
	let mut v1002: R<1>;
	let mut v402: u64;
	let mut v404: u64;
	let mut v407: u32;
	let mut v408: R<1>;
	let mut v411: R<1>;
	let mut v399: R<1>;
	let mut v400: bool;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: bool;
	let mut v453: R<1>;
	let mut v454: R<1>;
	let mut v835: u32;
	let mut v865: u32;
	let mut v866: bool;
	let mut v983: R<1>;
	let mut v984: bool;
	let mut v1003: bool;
	let mut v1116: u64;
	let mut v1117: u64;
	let mut v413: R<1>;
	let mut v415: u32;
	let mut v463: u32;
	let mut v465: u32;
	let mut v470: u32;
	let mut v474: u32;
	let mut v477: R<1>;
	let mut v478: u32;
	let mut v479: R<1>;
	let mut v480: R<1>;
	let mut v455: bool;
	let mut v882: R<1>;
	let mut v870: u32;
	let mut v877: u32;
	let mut v880: R<1>;
	let mut v986: u32;
	let mut v1014: R<1>;
	let mut v1015: R<1>;
	let mut v1016: bool;
	let mut v1005: R<1>;
	let mut v481: bool;
	let mut v559: R<1>;
	let mut v560: R<1>;
	let mut v561: bool;
	let mut v883: R<1>;
	let mut v884: R<1>;
	let mut v885: bool;
	let mut v1019: u32;
	let mut v1020: bool;
	let mut v1007: R<1>;
	let mut v1008: R<1>;
	let mut v1009: R<1>;
	let mut v1010: R<1>;
	let mut v1011: bool;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: bool;
	let mut v483: R<1>;
	let mut v484: R<1>;
	let mut v565: R<1>;
	let mut v568: R<1>;
	let mut v571: R<1>;
	let mut v887: u32;
	let mut v889: R<1>;
	let mut v892: R<1>;
	let mut v1023: bool;
	let mut v1025: R<1>;
	let mut v1028: R<1>;
	let mut v1043: u32;
	let mut v1044: u64;
	let mut v1045: u32;
	let mut v1046: u32;
	let mut v1050: R<2>;
	let mut v494: u32;
	let mut v485: R<1>;
	let mut v486: bool;
	let mut v572: R<1>;
	let mut v573: bool;
	let mut v893: R<1>;
	let mut v894: R<1>;
	let mut v895: R<1>;
	let mut v896: R<1>;
	let mut v897: bool;
	let mut v1029: R<1>;
	let mut v1030: R<1>;
	let mut v1032: R<1>;
	let mut v1033: R<1>;
	let mut v1034: bool;
	let mut v1054: R<1>;
	let mut v1055: u32;
	let mut v1056: R<1>;
	let mut v1057: R<2>;
	let mut v504: R<1>;
	let mut v505: R<1>;
	let mut v499: bool;
	let mut v555: u32;
	let mut v576: u64;
	let mut v577: bool;
	let mut v907: R<1>;
	let mut v908: R<1>;
	let mut v909: bool;
	let mut v912: R<1>;
	let mut v913: R<2>;
	let mut v1036: u32;
	let mut v1058: bool;
	let mut v1108: u32;
	let mut v506: R<1>;
	let mut v507: bool;
	let mut v581: R<1>;
	let mut v917: u32;
	let mut v919: R<1>;
	let mut v920: u32;
	let mut v923: R<2>;
	let mut v914: R<1>;
	let mut v915: bool;
	let mut v1061: R<1>;
	let mut v1062: R<1>;
	let mut v1063: bool;
	let mut v552: u32;
	let mut v515: u32;
	let mut v516: u64;
	let mut v518: u32;
	let mut v584: u32;
	let mut v585: u64;
	let mut v588: R<1>;
	let mut v589: u32;
	let mut v926: u32;
	let mut v1066: u32;
	let mut v1067: bool;
	let mut v523: u32;
	let mut v526: u32;
	let mut v590: bool;
	let mut v1074: R<1>;
	let mut v1071: bool;
	let mut v1072: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v599: R<1>;
	let mut v600: R<1>;
	let mut v601: bool;
	let mut v1075: R<1>;
	let mut v1076: R<1>;
	let mut v1077: R<1>;
	let mut v1078: R<1>;
	let mut v1079: bool;
	let mut v530: bool;
	let mut v609: R<1>;
	let mut v610: bool;
	let mut v616: R<1>;
	let mut v617: u32;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v1082: u32;
	let mut v1088: u64;
	let mut v1092: R<1>;
	let mut v1093: R<1>;
	let mut v1095: R<1>;
	let mut v1097: R<2>;
	let mut v1100: R<1>;
	let mut v1101: R<2>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: bool;
	let mut v613: u32;
	let mut v620: bool;
	let mut v1102: R<1>;
	let mut v1103: bool;
	let mut v548: R<1>;
	let mut v549: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v538: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v626: bool;
	let mut v1105: u32;
	let mut v629: u32;
	let mut v631: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v643: R<1>;
	let mut v644: u32;
	let mut v645: R<1>;
	let mut v646: R<1>;
	let mut v647: bool;
	let mut v655: R<1>;
	let mut v656: R<1>;
	let mut v657: bool;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v660: u32;
	let mut v651: R<1>;
	let mut v652: bool;
	let mut v670: R<1>;
	let mut v671: R<1>;
	let mut v665: bool;
	let mut v769: u32;
	let mut v672: R<1>;
	let mut v673: bool;
	let mut v766: u32;
	let mut v675: u32;
	let mut v676: u32;
	let mut v678: R<1>;
	let mut v683: u32;
	let mut v684: u64;
	let mut v686: u32;
	let mut v691: u32;
	let mut v694: u32;
	let mut v696: R<1>;
	let mut v697: R<1>;
	let mut v698: bool;
	let mut v727: R<1>;
	let mut v728: R<1>;
	let mut v729: bool;
	let mut v733: R<1>;
	let mut v734: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v705: R<1>;
	let mut v707: R<2>;
	let mut v710: R<1>;
	let mut v714: R<1>;
	let mut v718: R<1>;
	let mut v720: R<2>;
	let mut v737: R<1>;
	let mut v738: u32;
	let mut v739: bool;
	let mut v749: R<1>;
	let mut v750: R<1>;
	let mut v751: bool;
	let mut v754: u32;
	let mut v755: R<1>;
	let mut v759: R<1>;
	let mut v760: bool;
	let mut v744: R<1>;
	let mut v746: R<1>;
	let mut v763: u32;
	v25 = k;
	v83 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v85 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v86 = (((a3 as u64)) as *const u32).read_unaligned();
	v87 = (fp as u64).wrapping_add(7936);
	v88 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(32256), v25);
	v90 = (fp as u64).wrapping_add(49152);
	core::ptr::copy((v90 as u64) as *const u8, (v87 as u64) as *mut u8, 176);
	v93 = if762121b01fc084b(cx, fp.wrapping_add(32256), v25, a27);
	if ((v93 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v97 = id2ad57e00e046617(cx, fp.wrapping_add(32256), v25, v93);
			v101 = a1.wrapping_add((((v93.wrapping_mul(v83) as u64)).wrapping_mul(4u64)));
			v104 = a2.wrapping_add(((v93.wrapping_mul(v85) as u64)));
			v110 = ((v93.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v111 = a4.wrapping_add(v110);
			v112 = a5.wrapping_add(v110);
			v113 = v112.wrapping_add(360u64);
			v114 = (((v113 as u64)) as *const u32).read_unaligned();
			v115 = (v114 != 0u32);
			if v115 {
				v122 = v115;
				break 'b5;
			} else {
				v119 = (((v112.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v120 = (v119 != 0u32);
				v122 = v120;
				break 'b5;
			}
		}
		if v122 {
			return ;
		} else {
			v127 = add_r(splat(a27.wrapping_sub(v97).wrapping_mul(16u32) as u32), a28);
			v132 = (((v111.wrapping_add((((0u32.wrapping_add(v86) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v134 = cge_r(v127, splat(v132 as u32));
			v135 = and_r(v25, v134);
			v136 = bic_r(v25, v135);
			v137 = any(&v136);
			if v137 {
				v140 = cne_r(v127, splat(0u32 as u32));
				v141 = and_r(v136, v140);
				v142 = orr_r(v135, v141);
				v143 = bic_r(v136, v142);
				v144 = any(&v143);
				if v144 {
					v148 = (((v101.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v149 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v148);
					v151 = (((v101.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v151);
					v154 = (((v101.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v154);
					v157 = (((v101.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v158 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v157);
					v160 = (((v101.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v161 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v160);
					v163 = (((v101.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
					v164 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v163);
					v165 = (((v104 as u64)) as *const u32).read_unaligned();
					v167 = (((v104.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v169 = (((v161.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v170 = (fp as u64).wrapping_add(22528);
					v171 = v101.wrapping_add(56u64);
					v172 = (((v171 as u64)) as *const u32).read_unaligned();
					v173 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v172);
					v174 = v101.wrapping_add(60u64);
					v175 = (((v174 as u64)) as *const u32).read_unaligned();
					v176 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v175);
					v178 = (((v101.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
					v179 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v178);
					v180 = (fp as u64).wrapping_add(24320);
					i22c34b18c1947f56(cx, fp.wrapping_add(32256), v143, v101, v173, v176, 5u32, v167, 2u32, v179);
					v182 = (fp as u64).wrapping_add(35840);
					core::ptr::copy((v182 as u64) as *const u8, (v170 as u64) as *mut u8, 56);
					(v187, v188, v189) = (v143, 0u32, splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v190 = any(&v187);
							if v190 {
								v203 = splat(if ((v188 < v169)) { u32::MAX } else { 0 });
								v204 = and_r(v187, v203);
								v205 = any(&v204);
								if v205 {
									'b22: {
										v208 = i4004ec48b7714935(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165, v167);
										v209 = (v208 != 4294967295u32);
										if v209 {
											v212 = i1383421e7af1d1f0(cx, fp.wrapping_add(32256), v204, v149, v158, v161, v188, v165);
											v213 = bsl_r(v204, splat(if v212 { u32::MAX } else { 0 }), splat(if v209 { u32::MAX } else { 0 }));
											v216 = v213;
											break 'b22;
										} else {
											v216 = splat(if v209 { u32::MAX } else { 0 });
											break 'b22;
										}
									}
									v217 = v216;
									v218 = and_r(v204, v217);
									v220 = bsl_r(v218, add_r(v189, splat(1u32 as u32)), v189);
									v221 = bic_r(v204, v142);
									v222 = any(&v221);
									if v222 {
										v224 = v188.wrapping_add(1u32);
										(v187, v188, v189) = (v221, v224, v220);
										continue 'l12;
									} else {
										v192 = v220;
										break 'b17;
									}
								} else {
									v192 = v189;
									break 'b17;
								}
							} else {
								v192 = v189;
								break 'b17;
							}
						}
						'b23: {
							v193 = (((v171 as u64)) as *const u32).read_unaligned();
							v194 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v143, v87, v193);
							v196 = (((v194.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v197 = cgt_r(v192, splat(0u32 as u32));
							v198 = v197;
							v199 = and_r(v143, v198);
							v200 = any(&v199);
							if v200 {
								v231 = (l64(cat_w(add_r(splat(480u32 as u32), mul_r(splat(32u32 as u32), add_r(splat(v196 as u32), v192))), R([vdupq_n_u32(0); 1])))[first(&v199) & 15] as u64);
								v232 = i413b360c1f28e939(cx, fp.wrapping_add(32256), v199, v112, 14u32, v231);
								v234 = bsl_r(v199, splat(if ((!v232)) { u32::MAX } else { 0 }), v197);
								v237 = v234;
								break 'b23;
							} else {
								v237 = v197;
								break 'b23;
							}
						}
						v238 = v237;
						v239 = and_r(v143, v238);
						v240 = orr_r(v142, v239);
						v241 = bic_r(v143, v240);
						v242 = any(&v241);
						if v242 {
							'b30: {
								v244 = (((v171 as u64)) as *const u32).read_unaligned();
								v245 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v241, v87, v244);
								v247 = (((v245.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
								v248 = (v247 != 0u32);
								if v248 {
									v252 = (((v245.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v253 = (v252 == 0u32);
									v256 = v253;
									break 'b30;
								} else {
									v256 = v248;
									break 'b30;
								}
							}
							'b35: {
								v257 = splat(if v256 { u32::MAX } else { 0 });
								v258 = and_r(v241, v257);
								v259 = any(&v258);
								if v259 {
									'b37: {
										if v259 {
											(v267, v268, v269, v270) = (v258, 0u32, splat(if false { u32::MAX } else { 0 }), splat(0u32 as u32));
											'l36: loop {
												'b48: {
													v272 = v167.wrapping_mul(8u32).wrapping_add(v268);
													v274 = (((base_on(&v267, (v158.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
													v280 = (((base_on(&v267, (v158.wrapping_add(((v274.wrapping_add(128u32.wrapping_mul(v272)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
													v283 = splat(if ((!((v280 != 0u32)))) { u32::MAX } else { 0 });
													v284 = and_r(v267, v283);
													v285 = bic_r(v267, v284);
													v286 = bic_r(v285, v240);
													v287 = any(&v286);
													if v287 {
														v296 = bsl_r(v286, splat(if true { u32::MAX } else { 0 }), v269);
														v301 = (((v101.wrapping_add((((5u32.wrapping_add(v268) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
														v302 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v286, v87, v301);
														v304 = (((v302.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
														if ((v304 == 810440018u32)) {
															v314 = (((v302.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
															v316 = bsl_r(v286, add_r(v270, splat(v314 as u32)), v270);
															(v308, v309) = (v296, v316);
															break 'b48;
														} else {
															(v308, v309) = (v296, v270);
															break 'b48;
														}
													} else {
														(v308, v309) = (v269, v270);
														break 'b48;
													}
												}
												v310 = bic_r(v267, v240);
												v311 = any(&v310);
												if v311 {
													v319 = v268.wrapping_add(1u32);
													if v311 {
														if ((v319 < 8u32)) {
															(v267, v268, v269, v270) = (v310, v319, v308, v309);
															continue 'l36;
														} else {
															(v289, v290) = (v309, v308);
															break 'b37;
														}
													} else {
														(v289, v290) = (v309, v308);
														break 'b37;
													}
												} else {
													(v289, v290) = (v309, v308);
													break 'b37;
												}
											}
										} else {
											(v289, v290) = (splat(0u32 as u32), splat(if false { u32::MAX } else { 0 }));
											break 'b37;
										}
									}
									v291 = bic_r(v258, v240);
									v292 = any(&v291);
									if v292 {
										(v329, v330, v331) = (v291, 0u32, v289);
										'l49: loop {
											'b63: {
												v332 = any(&v329);
												if v332 {
													v340 = (((v158.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
													v342 = splat(if ((v330 < v340)) { u32::MAX } else { 0 });
													v343 = and_r(v329, v342);
													v344 = any(&v343);
													if v344 {
														'b78: {
															v347 = 8u32.wrapping_mul(v330);
															v353 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v347.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
															v354 = (v353 != 4294967295u32);
															if v354 {
																v359 = bsl_r(v343, splat(if ((v353.checked_div(8u32).unwrap_or(0) == v167)) { u32::MAX } else { 0 }), splat(if v354 { u32::MAX } else { 0 }));
																v362 = v359;
																break 'b78;
															} else {
																v362 = splat(if v354 { u32::MAX } else { 0 });
																break 'b78;
															}
														}
														'b99: {
															v363 = v362;
															v364 = and_r(v343, v363);
															v365 = any(&v364);
															if v365 {
																v368 = (((v158.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																v374 = (((v158.wrapping_add(((v368.wrapping_add(128u32.wrapping_mul(v353)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																v376 = bsl_r(v364, splat(if ((v374 != 0u32)) { u32::MAX } else { 0 }), v362);
																v379 = v376;
																break 'b99;
															} else {
																v379 = v362;
																break 'b99;
															}
														}
														'b125: {
															v380 = v379;
															v381 = and_r(v343, v380);
															v382 = any(&v381);
															if v382 {
																'b138: {
																	v389 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v347.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v390 = (fp as u64).wrapping_add(32256);
																	core::ptr::copy((v87 as u64) as *const u8, (v390 as u64) as *mut u8, 176);
																	v393 = splat(if ((v389 == 4294967295u32)) { u32::MAX } else { 0 });
																	v394 = bic_r(v381, v393);
																	v395 = any(&v394);
																	if v395 {
																		v402 = (fp as u64).wrapping_add(38144);
																		iee9670ae01b24017(cx, fp.wrapping_add(41472), v394, v390, v389);
																		v404 = (fp as u64).wrapping_add(50176);
																		core::ptr::copy((v404 as u64) as *const u8, (v402 as u64) as *mut u8, 80);
																		v407 = (((v402.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
																		v408 = bsl_r(v394, splat(v407 as u32), splat(0u32 as u32));
																		v411 = v408;
																		break 'b138;
																	} else {
																		v411 = splat(0u32 as u32);
																		break 'b138;
																	}
																}
																v413 = bsl_r(v381, add_r(v331, v411), v331);
																v398 = v413;
																break 'b125;
															} else {
																v398 = v331;
																break 'b125;
															}
														}
														v399 = bic_r(v343, v240);
														v400 = any(&v399);
														if v400 {
															v415 = v330.wrapping_add(1u32);
															(v329, v330, v331) = (v399, v415, v398);
															continue 'l49;
														} else {
															v334 = v398;
															break 'b63;
														}
													} else {
														v334 = v331;
														break 'b63;
													}
												} else {
													v334 = v331;
													break 'b63;
												}
											}
											v335 = v290;
											v336 = and_r(v291, v335);
											v337 = any(&v336);
											if v337 {
												(v420, v421) = (v336, splat(16u32 as u32));
												'l79: loop {
													'b102: {
														v422 = any(&v420);
														if v422 {
															v437 = clt_r(v421, mul_r(splat(2u32 as u32), v334));
															v438 = and_r(v420, v437);
															v439 = any(&v438);
															if v439 {
																v443 = bsl_r(v438, mul_r(v421, splat(2u32 as u32)), v421);
																v444 = bic_r(v438, v240);
																(v420, v421) = (v444, v443);
																continue 'l79;
															} else {
																break 'b102;
															}
														} else {
															break 'b102;
														}
													}
													v424 = bic_r(v336, v240);
													v426 = add_r(splat(328u32 as u32), mul_r(splat(4u32 as u32), v421));
													v427 = add_r(v426, splat(4u32 as u32));
													v428 = add_r(v427, splat(160u32 as u32));
													v430 = (((base_on(&v424, (v149.wrapping_add(520u64) as u64)) as u64)) as *const u32).read_unaligned();
													v432 = (((base_on(&v424, (v149.wrapping_add(528u64) as u64)) as u64)) as *const u32).read_unaligned();
													v433 = v430.wrapping_add(v432);
													(v447, v448, v449, v450) = (v424, 0u32, splat(0u32 as u32), v428);
													'l113: loop {
														'b143: {
															v451 = any(&v447);
															if v451 {
																v458 = splat(if ((v448 < v433)) { u32::MAX } else { 0 });
																v459 = and_r(v447, v458);
																v460 = any(&v459);
																if v460 {
																	v463 = i267213f868883183(cx, fp.wrapping_add(32256), v459, v149, v448);
																	v465 = (((v149.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																	v470 = (((v149.wrapping_add(((v465.wrapping_add(4u32.wrapping_mul(v463)) as u64))) as u64)) as *const u32).read_unaligned();
																	v474 = (((v149.wrapping_add(((v470.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																	(v477, v478, v479, v480) = (v459, 1u32, v449, v450);
																	'l150: loop {
																		'b169: {
																			v481 = any(&v477);
																			if v481 {
																				v489 = splat(if ((v478 < v474)) { u32::MAX } else { 0 });
																				v490 = and_r(v477, v489);
																				v491 = any(&v490);
																				if v491 {
																					'b189: {
																						v494 = i459faa0540fee60d(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478);
																						if ((v494 == 0u32)) {
																							(v504, v505) = (v479, v480);
																							break 'b189;
																						} else {
																							v499 = iea5ffe4e6fc38052(cx, fp.wrapping_add(32256), v490, v149, v158, v167, v448, v478, v494);
																							if ((!v499)) {
																								(v504, v505) = (v479, v480);
																								break 'b189;
																							} else {
																								if v491 {
																									'b218: {
																										v515 = (((v101.wrapping_add((((5u32.wrapping_add(((v494.wrapping_sub(1u32) & 255u32))) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																										v516 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v490, v87, v515);
																										v518 = (((v516.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																										if ((v518 == 810440018u32)) {
																											v523 = (((v516.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																											v526 = v523;
																											break 'b218;
																										} else {
																											v526 = 0u32;
																											break 'b218;
																										}
																									}
																									(v528, v529) = (v490, splat(16u32 as u32));
																									'l222: loop {
																										'b236: {
																											v530 = any(&v528);
																											if v530 {
																												v542 = clt_r(v529, splat(2u32.wrapping_mul(v526) as u32));
																												v543 = and_r(v528, v542);
																												v544 = any(&v543);
																												if v544 {
																													v548 = bsl_r(v543, mul_r(v529, splat(2u32 as u32)), v529);
																													v549 = bic_r(v543, v240);
																													(v528, v529) = (v549, v548);
																													continue 'l222;
																												} else {
																													break 'b236;
																												}
																											} else {
																												break 'b236;
																											}
																										}
																										v532 = bic_r(v490, v240);
																										v534 = bsl_r(v532, add_r(v479, splat(1u32 as u32)), v479);
																										v538 = bsl_r(v532, add_r(v480, mul_r(splat(4u32 as u32), add_r(v529, splat(v526 as u32)))), v480);
																										(v504, v505) = (v534, v538);
																										break 'b189;
																									}
																								} else {
																									(v504, v505) = (v479, v480);
																									break 'b189;
																								}
																							}
																						}
																					}
																					v506 = bic_r(v490, v240);
																					v507 = any(&v506);
																					if v507 {
																						v552 = v478.wrapping_add(1u32);
																						(v477, v478, v479, v480) = (v506, v552, v504, v505);
																						continue 'l150;
																					} else {
																						(v483, v484) = (v504, v505);
																						break 'b169;
																					}
																				} else {
																					(v483, v484) = (v479, v480);
																					break 'b169;
																				}
																			} else {
																				(v483, v484) = (v479, v480);
																				break 'b169;
																			}
																		}
																		v485 = bic_r(v459, v240);
																		v486 = any(&v485);
																		if v486 {
																			v555 = v448.wrapping_add(1u32);
																			(v447, v448, v449, v450) = (v485, v555, v483, v484);
																			continue 'l113;
																		} else {
																			(v453, v454) = (v483, v484);
																			break 'b143;
																		}
																	}
																} else {
																	(v453, v454) = (v449, v450);
																	break 'b143;
																}
															} else {
																(v453, v454) = (v449, v450);
																break 'b143;
															}
														}
														v455 = any(&v424);
														if v455 {
															'b170: {
																v559 = cgt_r(v453, splat(8u32 as u32));
																v560 = and_r(v424, v559);
																v561 = any(&v560);
																if v561 {
																	{ let mut b = bits(&v560); if b != 0 { let a = [(v245.wrapping_add(324u64) as u64); 16]; let xs = words1(splat(0u32 as u32)); let ys = words1(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
																	(((v113 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 5u32)));
																	v568 = orr_r(v240, v560);
																	v571 = v568;
																	break 'b170;
																} else {
																	v571 = v240;
																	break 'b170;
																}
															}
															v572 = bic_r(v424, v571);
															v573 = any(&v572);
															if v573 {
																v576 = (l64(cat_w(v454, R([vdupq_n_u32(0); 1])))[first(&v572) & 15] as u64);
																v577 = i413b360c1f28e939(cx, fp.wrapping_add(32256), v572, v112, 15u32, v576);
																if ((!v577)) {
																	v581 = orr_r(v571, v572);
																	v263 = v581;
																	break 'b35;
																} else {
																	if v573 {
																		v584 = (((v174 as u64)) as *const u32).read_unaligned();
																		v585 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v572, v87, v584);
																		(v588, v589) = (v572, 0u32);
																		'l215: loop {
																			'b225: {
																				v590 = any(&v588);
																				if v590 {
																					v599 = clt_r(splat(v589 as u32), v421);
																					v600 = and_r(v588, v599);
																					v601 = any(&v600);
																					if v601 {
																						(((v585.wrapping_add(((328u32.wrapping_add(4u32.wrapping_mul(v589)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
																						v609 = bic_r(v600, v571);
																						v610 = any(&v609);
																						if v610 {
																							v613 = v589.wrapping_add(1u32);
																							(v588, v589) = (v609, v613);
																							continue 'l215;
																						} else {
																							break 'b225;
																						}
																					} else {
																						break 'b225;
																					}
																				} else {
																					break 'b225;
																				}
																			}
																			(((v585.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v572)] as u32));
																			stg_u32_o((0u64.wrapping_add((v585 as u64))) as *mut u8, v426, 1, v572, v453);
																			(v616, v617, v618, v619) = (v572, 0u32, splat(0u32 as u32), v428);
																			'l232: loop {
																				'b243: {
																					v620 = any(&v616);
																					if v620 {
																						v624 = splat(if ((v617 < v433)) { u32::MAX } else { 0 });
																						v625 = and_r(v616, v624);
																						v626 = any(&v625);
																						if v626 {
																							v629 = i267213f868883183(cx, fp.wrapping_add(32256), v625, v149, v617);
																							v631 = (((v149.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
																							v636 = (((v149.wrapping_add(((v631.wrapping_add(4u32.wrapping_mul(v629)) as u64))) as u64)) as *const u32).read_unaligned();
																							v640 = (((v149.wrapping_add(((v636.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																							(v643, v644, v645, v646) = (v625, 1u32, v618, v619);
																							'l244: loop {
																								'b251: {
																									v647 = any(&v643);
																									if v647 {
																										v655 = splat(if ((v644 < v640)) { u32::MAX } else { 0 });
																										v656 = and_r(v643, v655);
																										v657 = any(&v656);
																										if v657 {
																											'b256: {
																												v660 = i459faa0540fee60d(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644);
																												if ((v660 == 0u32)) {
																													(v670, v671) = (v645, v646);
																													break 'b256;
																												} else {
																													v665 = iea5ffe4e6fc38052(cx, fp.wrapping_add(32256), v656, v149, v158, v167, v617, v644, v660);
																													if ((!v665)) {
																														(v670, v671) = (v645, v646);
																														break 'b256;
																													} else {
																														if v657 {
																															'b265: {
																																v675 = v660.wrapping_sub(1u32);
																																v676 = (v675 & 255u32);
																																v678 = add_r(v427, mul_r(splat(20u32 as u32), v645));
																																v683 = (((v101.wrapping_add((((5u32.wrapping_add(v676) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																																v684 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v656, v87, v683);
																																v686 = (((v684.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																																if ((v686 == 810440018u32)) {
																																	v691 = (((v684.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																																	v694 = v691;
																																	break 'b265;
																																} else {
																																	v694 = 0u32;
																																	break 'b265;
																																}
																															}
																															(v696, v697) = (v656, splat(16u32 as u32));
																															'l266: loop {
																																'b271: {
																																	v698 = any(&v696);
																																	if v698 {
																																		v727 = clt_r(v697, splat(2u32.wrapping_mul(v694) as u32));
																																		v728 = and_r(v696, v727);
																																		v729 = any(&v728);
																																		if v729 {
																																			v733 = bsl_r(v728, mul_r(v697, splat(2u32 as u32)), v697);
																																			v734 = bic_r(v728, v571);
																																			(v696, v697) = (v734, v733);
																																			continue 'l266;
																																		} else {
																																			break 'b271;
																																		}
																																	} else {
																																		break 'b271;
																																	}
																																}
																																v700 = bic_r(v656, v571);
																																v701 = add_r(v678, splat(0u32 as u32));
																																{ let i = words1(v701); stj_u32(v700, splat(v676 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v705 = add_r(v678, splat(4u32 as u32));
																																v707 = add64(splat64(v585 as u64), cat_w(v705, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v705); stj_u32(v700, splat(v675.wrapping_shr(8u32 as u32) as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v710 = add_r(v678, splat(8u32 as u32));
																																{ let i = words1(v710); stj_u32(v700, v697, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v714 = add_r(v678, splat(12u32 as u32));
																																{ let i = words1(v714); stj_u32(v700, v646, |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																v718 = add_r(v678, splat(16u32 as u32));
																																v720 = add64(splat64(v585 as u64), cat_w(v718, R([vdupq_n_u32(0); 1])));
																																{ let i = words1(v718); stj_u32(v700, add_r(v646, mul_r(splat(4u32 as u32), v697)), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																(v737, v738) = (v700, 0u32);
																																'l272: loop {
																																	'b277: {
																																		v739 = any(&v737);
																																		if v739 {
																																			v749 = clt_r(splat(v738 as u32), v697);
																																			v750 = and_r(v737, v749);
																																			v751 = any(&v750);
																																			if v751 {
																																				v754 = 4u32.wrapping_mul(v738);
																																				v755 = add_r(v646, splat(v754 as u32));
																																				{ let i = words1(v755); stj_u32(v750, splat(0u32 as u32), |j| ((0u64.wrapping_add((v585 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																																				v759 = bic_r(v750, v571);
																																				v760 = any(&v759);
																																				if v760 {
																																					v763 = v738.wrapping_add(1u32);
																																					(v737, v738) = (v759, v763);
																																					continue 'l272;
																																				} else {
																																					break 'b277;
																																				}
																																			} else {
																																				break 'b277;
																																			}
																																		} else {
																																			break 'b277;
																																		}
																																	}
																																	v744 = bsl_r(v700, add_r(v646, mul_r(splat(4u32 as u32), add_r(v697, splat(v694 as u32)))), v646);
																																	v746 = bsl_r(v700, add_r(v645, splat(1u32 as u32)), v645);
																																	(v670, v671) = (v746, v744);
																																	break 'b256;
																																}
																															}
																														} else {
																															(v670, v671) = (v645, v646);
																															break 'b256;
																														}
																													}
																												}
																											}
																											v672 = bic_r(v656, v571);
																											v673 = any(&v672);
																											if v673 {
																												v766 = v644.wrapping_add(1u32);
																												(v643, v644, v645, v646) = (v672, v766, v670, v671);
																												continue 'l244;
																											} else {
																												(v649, v650) = (v670, v671);
																												break 'b251;
																											}
																										} else {
																											(v649, v650) = (v645, v646);
																											break 'b251;
																										}
																									} else {
																										(v649, v650) = (v645, v646);
																										break 'b251;
																									}
																								}
																								v651 = bic_r(v625, v571);
																								v652 = any(&v651);
																								if v652 {
																									v769 = v617.wrapping_add(1u32);
																									(v616, v617, v618, v619) = (v651, v769, v649, v650);
																									continue 'l232;
																								} else {
																									break 'b243;
																								}
																							}
																						} else {
																							break 'b243;
																						}
																					} else {
																						break 'b243;
																					}
																				}
																				if v573 {
																					(((v245.wrapping_add(360u64) as u64)) as *mut u32).write_unaligned((words1(v421)[last(&v572)] as u32));
																					v263 = v571;
																					break 'b35;
																				} else {
																					v263 = v571;
																					break 'b35;
																				}
																			}
																		}
																	} else {
																		v263 = v571;
																		break 'b35;
																	}
																}
															} else {
																v263 = v571;
																break 'b35;
															}
														} else {
															v263 = v240;
															break 'b35;
														}
													}
												}
											} else {
												v263 = v240;
												break 'b35;
											}
										}
									} else {
										v263 = v240;
										break 'b35;
									}
								} else {
									v263 = v240;
									break 'b35;
								}
							}
							v264 = bic_r(v241, v263);
							v265 = any(&v264);
							if v265 {
								'b51: {
									if v265 {
										(v778, v779) = (0u32, splat64(0u64 as u64));
										'l50: loop {
											(v785, v786, v787) = (v264, 0u32, splat(0u32 as u32));
											'l56: loop {
												'b75: {
													v788 = any(&v785);
													if v788 {
														v799 = splat(if ((v786 < v169)) { u32::MAX } else { 0 });
														v800 = and_r(v785, v799);
														v801 = any(&v800);
														if v801 {
															'b91: {
																v804 = if6e943d5364cd87a(cx, fp.wrapping_add(32256), v800, v87, v149, v152, v155, v158, v170, v161, v164, v786, v165, v167);
																v805 = (v804 != 4294967295u32);
																if v805 {
																	v808 = ia461d7c55ebe86a3(cx, fp.wrapping_add(34304), v800, v149, v158, v161, v786, v165);
																	v815 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v808).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																	v818 = bsl_r(v800, splat(if ((v815.checked_rem(8u32).unwrap_or(0) == v778)) { u32::MAX } else { 0 }), splat(if v805 { u32::MAX } else { 0 }));
																	v821 = v818;
																	break 'b91;
																} else {
																	v821 = splat(if v805 { u32::MAX } else { 0 });
																	break 'b91;
																}
															}
															'b114: {
																v822 = v821;
																v823 = and_r(v800, v822);
																v824 = any(&v823);
																if v824 {
																	v826 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v823, v164, v804);
																	v828 = bsl_r(v823, add_r(v787, splat(v826 as u32)), v787);
																	v831 = v828;
																	break 'b114;
																} else {
																	v831 = v787;
																	break 'b114;
																}
															}
															v832 = bic_r(v800, v263);
															v833 = any(&v832);
															if v833 {
																v835 = v786.wrapping_add(1u32);
																(v785, v786, v787) = (v832, v835, v831);
																continue 'l56;
															} else {
																v790 = v831;
																break 'b75;
															}
														} else {
															v790 = v787;
															break 'b75;
														}
													} else {
														v790 = v787;
														break 'b75;
													}
												}
												'b94: {
													v792 = ceq_r(v790, splat(0u32 as u32));
													v793 = and_r(v264, v792);
													v794 = bic_r(v264, v793);
													v795 = bic_r(v794, v263);
													v796 = any(&v795);
													if v796 {
														'b105: {
															v842 = (((v101.wrapping_add((((5u32.wrapping_add(v778) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
															v843 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v795, v87, v842);
															v844 = (words1(v790)[first(&v795) & 15] as u32);
															v845 = i4c90fc69e944046a(cx, fp.wrapping_add(32256), v795, v843, v844);
															if ((v845 == 4294967295u32)) {
																(v853, v854, v855, v856) = (v795, 0u32, splat(268435455u32 as u32), v779);
																break 'b105;
															} else {
																(v853, v854, v855, v856) = (v795, 0u32, splat(v845 as u32), v779);
																break 'b105;
															}
														}
														'l105: loop {
															v857 = any(&v853);
															if v857 {
																v860 = splat(if ((v854 < v169)) { u32::MAX } else { 0 });
																v861 = and_r(v853, v860);
																v862 = any(&v861);
																if v862 {
																	'b153: {
																		v865 = if6e943d5364cd87a(cx, fp.wrapping_add(32256), v861, v87, v149, v152, v155, v158, v170, v161, v164, v854, v165, v167);
																		v866 = (v865 == 4294967295u32);
																		if v866 {
																			v882 = splat(if v866 { u32::MAX } else { 0 });
																			break 'b153;
																		} else {
																			v870 = ia461d7c55ebe86a3(cx, fp.wrapping_add(34304), v861, v149, v158, v161, v854, v165);
																			v877 = (((v158.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(v870).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
																			v880 = bsl_r(v861, splat(if ((v877.checked_rem(8u32).unwrap_or(0) != v778)) { u32::MAX } else { 0 }), splat(if v866 { u32::MAX } else { 0 }));
																			v882 = v880;
																			break 'b153;
																		}
																	}
																	'b171: {
																		v883 = v882;
																		v884 = bic_r(v861, v883);
																		v885 = any(&v884);
																		if v885 {
																			v887 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v884, v164, v865);
																			v889 = bsl_r(v884, splat(if ((v887 == 0u32)) { u32::MAX } else { 0 }), v882);
																			v892 = v889;
																			break 'b171;
																		} else {
																			v892 = v882;
																			break 'b171;
																		}
																	}
																	'b196: {
																		v893 = v892;
																		v894 = and_r(v861, v893);
																		v895 = bic_r(v861, v894);
																		v896 = bic_r(v895, v263);
																		v897 = any(&v896);
																		if v897 {
																			(((v164.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(4u32.wrapping_mul(v865).wrapping_add(3u32))) as u64))) as u64)) as *mut u32).write_unaligned((words1(v855)[last(&v896)] as u32));
																			v907 = cne_r(v855, splat(268435455u32 as u32));
																			v908 = and_r(v896, v907);
																			v909 = any(&v908);
																			if v909 {
																				v917 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v919 = bsl_r(v908, add_r(v855, splat(v917 as u32)), v855);
																				v920 = i9b33fa11da3d564d(cx, fp.wrapping_add(32256), v908, v164, v865);
																				v923 = bsl_w(v908, add64(v856, splat64(((v920 as u64)) as u64)), v856);
																				(v912, v913) = (v919, v923);
																				break 'b196;
																			} else {
																				(v912, v913) = (v855, v856);
																				break 'b196;
																			}
																		} else {
																			(v912, v913) = (v855, v856);
																			break 'b196;
																		}
																	}
																	v914 = bic_r(v861, v263);
																	v915 = any(&v914);
																	if v915 {
																		v926 = v854.wrapping_add(1u32);
																		(v853, v854, v855, v856) = (v914, v926, v912, v913);
																		continue 'l105;
																	} else {
																		v849 = v913;
																		break 'b94;
																	}
																} else {
																	v849 = v856;
																	break 'b94;
																}
															} else {
																v849 = v856;
																break 'b94;
															}
														}
													} else {
														v849 = v779;
														break 'b94;
													}
												}
												if v265 {
													v929 = v778.wrapping_add(1u32);
													if v265 {
														if ((v929 < 8u32)) {
															(v778, v779) = (v929, v849);
															continue 'l50;
														} else {
															v781 = v849;
															break 'b51;
														}
													} else {
														v781 = v849;
														break 'b51;
													}
												} else {
													v781 = v849;
													break 'b51;
												}
											}
										}
									} else {
										v781 = splat64(0u64 as u64);
										break 'b51;
									}
								}
								if v265 {
									(v939, v940, v941) = (v264, 0u32, splat(v196 as u32));
									'l66: loop {
										'b86: {
											v942 = any(&v939);
											if v942 {
												v947 = splat(if ((v940 < v169)) { u32::MAX } else { 0 });
												v948 = and_r(v939, v947);
												v949 = any(&v948);
												if v949 {
													'b108: {
														v952 = i4004ec48b7714935(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165, v167);
														v953 = (v952 == 4294967295u32);
														if v953 {
															v961 = splat(if v953 { u32::MAX } else { 0 });
															break 'b108;
														} else {
															v957 = i1383421e7af1d1f0(cx, fp.wrapping_add(32256), v948, v149, v158, v161, v940, v165);
															v959 = bsl_r(v948, splat(if ((!v957)) { u32::MAX } else { 0 }), splat(if v953 { u32::MAX } else { 0 }));
															v961 = v959;
															break 'b108;
														}
													}
													'b134: {
														v962 = v961;
														v963 = and_r(v948, v962);
														v964 = bic_r(v948, v963);
														v965 = bic_r(v964, v263);
														v966 = any(&v965);
														if v966 {
															v969 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
															v975 = v161.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v969.wrapping_mul(v940).wrapping_add(3u32))) as u64)));
															(((v975 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v941))[last(&v965)] as u32));
															v979 = bsl_r(v965, add_r(v941, splat(1u32 as u32)), v941);
															v982 = v979;
															break 'b134;
														} else {
															v982 = v941;
															break 'b134;
														}
													}
													v983 = bic_r(v948, v263);
													v984 = any(&v983);
													if v984 {
														v986 = v940.wrapping_add(1u32);
														(v939, v940, v941) = (v983, v986, v982);
														continue 'l66;
													} else {
														v944 = v982;
														break 'b86;
													}
												} else {
													v944 = v941;
													break 'b86;
												}
											} else {
												v944 = v941;
												break 'b86;
											}
										}
										if v265 {
											'b122: {
												(((v245.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v944)[last(&v264)] as u32));
												if v265 {
													(v993, v994) = (0u32, v781);
													'l121: loop {
														(v1000, v1001, v1002) = (v264, 0u32, splat(0u32 as u32));
														'l135: loop {
															'b156: {
																v1003 = any(&v1000);
																if v1003 {
																	v1014 = splat(if ((v1001 < v169)) { u32::MAX } else { 0 });
																	v1015 = and_r(v1000, v1014);
																	v1016 = any(&v1015);
																	if v1016 {
																		'b172: {
																			v1019 = i4004ec48b7714935(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165, v167);
																			v1020 = (v1019 == v993);
																			if v1020 {
																				v1023 = i1383421e7af1d1f0(cx, fp.wrapping_add(32256), v1015, v149, v158, v161, v1001, v165);
																				v1025 = bsl_r(v1015, splat(if ((!v1023)) { u32::MAX } else { 0 }), splat(if v1020 { u32::MAX } else { 0 }));
																				v1028 = v1025;
																				break 'b172;
																			} else {
																				v1028 = splat(if v1020 { u32::MAX } else { 0 });
																				break 'b172;
																			}
																		}
																		v1029 = v1028;
																		v1030 = and_r(v1015, v1029);
																		v1032 = bsl_r(v1030, add_r(v1002, splat(1u32 as u32)), v1002);
																		v1033 = bic_r(v1015, v263);
																		v1034 = any(&v1033);
																		if v1034 {
																			v1036 = v1001.wrapping_add(1u32);
																			(v1000, v1001, v1002) = (v1033, v1036, v1032);
																			continue 'l135;
																		} else {
																			v1005 = v1032;
																			break 'b156;
																		}
																	} else {
																		v1005 = v1002;
																		break 'b156;
																	}
																} else {
																	v1005 = v1002;
																	break 'b156;
																}
															}
															'b175: {
																v1007 = ceq_r(v1005, splat(0u32 as u32));
																v1008 = and_r(v264, v1007);
																v1009 = bic_r(v264, v1008);
																v1010 = bic_r(v1009, v263);
																v1011 = any(&v1010);
																if v1011 {
																	'b186: {
																		v1043 = (((v101.wrapping_add((((5u32.wrapping_add(v993) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v1044 = icf4e1a1928d3c175(cx, fp.wrapping_add(32256), v1010, v87, v1043);
																		v1045 = (words1(v1005)[first(&v1010) & 15] as u32);
																		v1046 = i4c90fc69e944046a(cx, fp.wrapping_add(32256), v1010, v1044, v1045);
																		if ((v1046 == 4294967295u32)) {
																			(v1054, v1055, v1056, v1057) = (v1010, 0u32, splat(268435455u32 as u32), v994);
																			break 'b186;
																		} else {
																			(v1054, v1055, v1056, v1057) = (v1010, 0u32, splat(v1046 as u32), v994);
																			break 'b186;
																		}
																	}
																	'l186: loop {
																		v1058 = any(&v1054);
																		if v1058 {
																			v1061 = splat(if ((v1055 < v169)) { u32::MAX } else { 0 });
																			v1062 = and_r(v1054, v1061);
																			v1063 = any(&v1062);
																			if v1063 {
																				'b221: {
																					v1066 = i4004ec48b7714935(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165, v167);
																					v1067 = (v1066 != v993);
																					if v1067 {
																						v1074 = splat(if v1067 { u32::MAX } else { 0 });
																						break 'b221;
																					} else {
																						v1071 = i1383421e7af1d1f0(cx, fp.wrapping_add(32256), v1062, v149, v158, v161, v1055, v165);
																						v1072 = bsl_r(v1062, splat(if v1071 { u32::MAX } else { 0 }), splat(if v1067 { u32::MAX } else { 0 }));
																						v1074 = v1072;
																						break 'b221;
																					}
																				}
																				'b233: {
																					v1075 = v1074;
																					v1076 = and_r(v1062, v1075);
																					v1077 = bic_r(v1062, v1076);
																					v1078 = bic_r(v1077, v263);
																					v1079 = any(&v1078);
																					if v1079 {
																						v1082 = (((v161.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
																						v1088 = v161.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v1082.wrapping_mul(v1055).wrapping_add(3u32))) as u64)));
																						(((v1088 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1610612736u32 as u32), v1056))[last(&v1078)] as u32));
																						v1092 = cne_r(v1056, splat(268435455u32 as u32));
																						v1093 = and_r(v1078, v1092);
																						v1095 = bsl_r(v1093, add_r(v1056, splat(1u32 as u32)), v1056);
																						v1097 = bsl_w(v1093, add64(v1057, splat64(1u64 as u64)), v1057);
																						(v1100, v1101) = (v1095, v1097);
																						break 'b233;
																					} else {
																						(v1100, v1101) = (v1056, v1057);
																						break 'b233;
																					}
																				}
																				v1102 = bic_r(v1062, v263);
																				v1103 = any(&v1102);
																				if v1103 {
																					v1105 = v1055.wrapping_add(1u32);
																					(v1054, v1055, v1056, v1057) = (v1102, v1105, v1100, v1101);
																					continue 'l186;
																				} else {
																					v1050 = v1101;
																					break 'b175;
																				}
																			} else {
																				v1050 = v1057;
																				break 'b175;
																			}
																		} else {
																			v1050 = v1057;
																			break 'b175;
																		}
																	}
																} else {
																	v1050 = v994;
																	break 'b175;
																}
															}
															if v265 {
																v1108 = v993.wrapping_add(1u32);
																if v265 {
																	if ((v1108 < 8u32)) {
																		(v993, v994) = (v1108, v1050);
																		continue 'l121;
																	} else {
																		v996 = v1050;
																		break 'b122;
																	}
																} else {
																	v996 = v1050;
																	break 'b122;
																}
															} else {
																v996 = v1050;
																break 'b122;
															}
														}
													}
												} else {
													v996 = v781;
													break 'b122;
												}
											}
											if v265 {
												v1116 = v245.wrapping_add(344u64);
												v1117 = (((v1116 as u64)) as *const u64).read_unaligned();
												(((v1116 as u64)) as *mut u64).write_unaligned((l64(add64(splat64(v1117 as u64), v996))[last(&v264)] as u64));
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

/// `perm_span`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4730961f4c4ffd0(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: i64) {
	let mut v2: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u32;
	let mut v10: u64;
	let mut v13: u64;
	let mut v16: u32;
	let mut v19: i64;
	let mut v23: i64;
	let mut v27: i64;
	let mut v32: u64;
	'b5: {
		v2 = k;
		v7 = a0.wrapping_add(8u64);
		v8 = a0.wrapping_add(72u64);
		v9 = i307c44eac200f0fc(cx, fp.wrapping_add(2048), v2, v7, a1);
		v10 = (fp as u64).wrapping_add(1280);
		core::ptr::write_bytes((v10 as u64) as *mut u8, 0, 8);
		(((v10 as u64)) as *mut u32).write_unaligned(0u32);
		v13 = (fp as u64).wrapping_add(1284);
		(((v13 as u64)) as *mut u32).write_unaligned(0u32);
		v16 = (((v7.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v9 < v16)) {
			v19 = id261e77206488db7(cx, fp.wrapping_add(2048), v2, v7, v9);
			if ((v19 == a1)) {
				v23 = id261e77206488db7(cx, fp.wrapping_add(2048), v2, v8, v9);
				(((v10 as u64)) as *mut u32).write_unaligned(((v23 as u32)));
				v27 = id261e77206488db7(cx, fp.wrapping_add(2048), v2, v8, v9.wrapping_add(1u32));
				(((v13 as u64)) as *mut u32).write_unaligned(((v27 as u32)));
				break 'b5;
			} else {
				break 'b5;
			}
		} else {
			break 'b5;
		}
	}
	v32 = (fp as u64).wrapping_add(1536);
	core::ptr::copy((v10 as u64) as *const u8, (v32 as u64) as *mut u8, 8);
	return ;
}

/// `consolidate_encruns_inner`, called.
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx512f,avx512bw,avx512dq,avx512vl,avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ie4b96073cf45de1f(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v75: u32;
	let mut v76: bool;
	let mut v83: bool;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: R<1>;
	let mut v93: u32;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: bool;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v107: R<1>;
	let mut v108: R<2>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<2>;
	let mut v114: R<2>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v119: R<2>;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: R<2>;
	let mut v125: R<2>;
	let mut v127: R<1>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	if62cd387a848791b(cx, fp.wrapping_add(56832), v5);
	v51 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v51 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = if762121b01fc084b(cx, fp.wrapping_add(56832), v5, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = id2ad57e00e046617(cx, fp.wrapping_add(56832), v5, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v75 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v76 = (v75 != 0u32);
			if v76 {
				v83 = v76;
				break 'b5;
			} else {
				v80 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v81 = (v80 != 0u32);
				v83 = v81;
				break 'b5;
			}
		}
		if v83 {
			return ;
		} else {
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(16u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				i8ea22954b35a6ebf(cx, fp.wrapping_add(56832), v97, v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(76800), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 4);
				id097e43695e3481e(cx, fp.wrapping_add(56832), v97, v111, v107);
				v114 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(59904), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v117);
				v119 = fla((fp as u64).wrapping_add(38144), 104);
				v121 = (((v62.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v122 = icf4e1a1928d3c175(cx, fp.wrapping_add(56832), v97, v48, v121);
				v123 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v97, 64);
				v125 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v127 = lda_u32_o(add64(v125, splat64(4u64 as u64)), v97);
				v128 = fla((fp as u64).wrapping_add(41472), 4);
				i6f989ba3f065bd7d(cx, fp.wrapping_add(56832), v97, splat64(v122 as u64), v100, v127);
				v130 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(82944), &v97, 104);
				v133 = fla((fp as u64).wrapping_add(44800), 360);
				i6e3bed8680119f74(cx, fp.wrapping_add(56832), v97, v100, v108, splat64(v118 as u64), v119);
				v135 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v97, 360);
				i1489b99f4f2009dd(cx, fp.wrapping_add(56832), v97, v133, v88);
				return ;
			} else {
				return ;
			}
		}
	}
}

