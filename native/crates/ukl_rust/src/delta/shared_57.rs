//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `enc_sampled`, called.
pub(super) unsafe fn if627d1aab616d47f(cx: Cx, k: R<2>, a0: u32) -> u32 {
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v8: u32;
	let mut v12: u32;
	let mut v9: u32;
	let mut v18: u32;
	let mut v20: u32;
	let mut v21: bool;
	let mut v23: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a0)) {
			(v7, v8) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v9 = v7.wrapping_add(256u32);
					if ((v9 < a0)) {
						v18 = v9;
						break 'b7;
					} else {
						v18 = a0;
						break 'b7;
					}
				}
				v20 = v8.wrapping_add(v18.wrapping_sub(v7));
				v21 = any(&v0);
				if v21 {
					v23 = v7.wrapping_add(2048u32);
					if v21 {
						if ((v23 < a0)) {
							(v7, v8) = (v23, v20);
							continue 'l3;
						} else {
							v12 = v20;
							break 'b4;
						}
					} else {
						v12 = v20;
						break 'b4;
					}
				} else {
					v12 = v20;
					break 'b4;
				}
			}
		} else {
			v12 = 0u32;
			break 'b4;
		}
	}
	return v12;
}

/// `merge_xpasses_more`, called.
pub(super) unsafe fn if643acef0eb67040(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> bool {
	let mut v6: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v18: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v29: u64;
	let mut v32: u32;
	let mut v33: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v38: u32;
	let mut v51: bool;
	let mut v42: u64;
	let mut v44: u64;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u32;
	let mut v62: bool;
	let mut v54: u32;
	let mut v56: u64;
	let mut v57: u32;
	let mut v60: bool;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u32;
	let mut v69: u64;
	let mut v73: u32;
	let mut v74: u32;
	let mut v76: u64;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u32;
	let mut v93: bool;
	let mut v85: u32;
	let mut v87: u64;
	let mut v88: u32;
	let mut v91: bool;
	'b3: {
		v6 = k;
		v15 = (cx.fp as u64).wrapping_add(7424);
		v16 = (cx.fp as u64).wrapping_add(14080);
		ideedcaf93ef28f91(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, a1, a2, false);
		v18 = (cx.fp as u64).wrapping_add(59392);
		core::ptr::copy((v18 as u64) as *const u8, (v16 as u64) as *mut u8, 208);
		core::ptr::copy((v16 as u64) as *const u8, (v15 as u64) as *mut u8, 208);
		v21 = (cx.fp as u64).wrapping_add(20736);
		v22 = a1.wrapping_add(4u64);
		v23 = (((v22 as u64)) as *const u32).read_unaligned();
		v24 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, v23);
		v25 = (cx.fp as u64).wrapping_add(7628);
		v26 = (((v25 as u64)) as *const u32).read_unaligned();
		v27 = (cx.fp as u64).wrapping_add(22784);
		id00ed4bf6da597c6(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v24, v26);
		v29 = (cx.fp as u64).wrapping_add(43008);
		core::ptr::copy((v29 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		core::ptr::copy((v27 as u64) as *const u8, (v21 as u64) as *mut u8, 64);
		v32 = (((v22 as u64)) as *const u32).read_unaligned();
		v33 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, a0, v32);
		v34 = (cx.fp as u64).wrapping_add(39936);
		core::ptr::copy((v21 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
		v36 = (((v34 as u64)) as *const u64).read_unaligned();
		v38 = (((v36.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v38 != 0u32)) {
			v51 = false;
			break 'b3;
		} else {
			'b6: {
				v42 = (((v21 as u64)) as *const u64).read_unaligned();
				core::ptr::copy((v21 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v44 = (((v34 as u64)) as *const u64).read_unaligned();
				v46 = (((v44.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v47 = v42.wrapping_add(24u64);
				v48 = (((v47 as u64)) as *const u32).read_unaligned();
				if ((v48 >= v46)) {
					v62 = false;
					break 'b6;
				} else {
					v54 = 16u32.wrapping_mul(v48);
					(((v47 as u64)) as *mut u32).write_unaligned(v54);
					v56 = v42.wrapping_add(28u64);
					v57 = (((v56 as u64)) as *const u32).read_unaligned();
					(((v56 as u64)) as *mut u32).write_unaligned(((v57 ^ 1u32)));
					v60 = (v54 < v46);
					v62 = v60;
					break 'b6;
				}
			}
			'b9: {
				v63 = (((v21 as u64)) as *const u64).read_unaligned();
				v64 = (cx.fp as u64).wrapping_add(25600);
				idfbfbd1117623065(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v15);
				v66 = (cx.fp as u64).wrapping_add(55296);
				core::ptr::copy((v66 as u64) as *const u8, (v64 as u64) as *mut u8, 216);
				v68 = (((v64 as u64)) as *const u32).read_unaligned();
				v69 = (cx.fp as u64).wrapping_add(32512);
				idfbfbd1117623065(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v6, v15);
				core::ptr::copy((v66 as u64) as *const u8, (v69 as u64) as *mut u8, 216);
				v73 = (((v69.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v74 = v68.wrapping_add(v73);
				core::ptr::copy((v21 as u64) as *const u8, (v34 as u64) as *mut u8, 64);
				v76 = (((v34 as u64)) as *const u64).read_unaligned();
				v78 = (((v76.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v79 = v74.wrapping_mul(v78);
				v80 = v63.wrapping_add(32u64);
				v81 = (((v80 as u64)) as *const u32).read_unaligned();
				if ((v81 >= v79)) {
					v93 = false;
					break 'b9;
				} else {
					v85 = 16u32.wrapping_mul(v81);
					(((v80 as u64)) as *mut u32).write_unaligned(v85);
					v87 = v63.wrapping_add(36u64);
					v88 = (((v87 as u64)) as *const u32).read_unaligned();
					(((v87 as u64)) as *mut u32).write_unaligned(((v88 ^ 1u32)));
					v91 = (v85 < v79);
					v93 = v91;
					break 'b9;
				}
			}
			if v62 {
				v51 = v62;
				break 'b3;
			} else {
				v51 = v93;
				break 'b3;
			}
		}
	}
	return v51;
}

/// `ukl_tg_exclusive_sum_u64`, called.
pub(super) unsafe fn if6b0f0434468c804(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: u32, a3: u64) {
	let mut v3: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v17: R<4>;
	let mut v18: u32;
	let mut v19: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<4>;
	let mut v25: bool;
	let mut v32: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v40: R<2>;
	let mut v43: R<4>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v58: u32;
	let mut v59: R<4>;
	let mut v60: u64;
	let mut v82: R<4>;
	let mut v83: u64;
	let mut v61: u32;
	let mut v66: u32;
	let mut v68: u64;
	let mut v72: u32;
	let mut v74: u64;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v79: R<4>;
	let mut v80: u64;
	let mut v85: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v96: u32;
	v3 = k;
	v13 = and_r(a1, splat(7));
	v14 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-3))));
	v15 = a2.checked_div(8u32).unwrap_or(0);
	(v17, v18) = (a0, 1u32);
	'l1: loop {
		'b6: {
			v19 = i71e5eec69972b502(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v3, v17, v18);
			v21 = cge_r(v13, splat(v18 as u32));
			v22 = and_r(v3, v21);
			v24 = bsl_w(v22, add64(v17, v19), v17);
			v25 = any(&v3);
			if v25 {
				v32 = v18.wrapping_shl(1u32 as u32);
				if v25 {
					if ((v32 < 8u32)) {
						(v17, v18) = (v24, v32);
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
			v28 = ceq_r(v13, splat(7u32 as u32));
			v29 = and_r(v3, v28);
			v30 = any(&v29);
			if v30 {
				v40 = mul_r(splat(2u32 as u32), v14);
				v43 = add64(splat64(a3 as u64), mul64(cat_w(v40, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v40); stj_u32(v29, (lo::<2, 4>(v24)), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				v46 = add_r(v40, splat(1u32 as u32));
				v49 = add64(splat64(a3 as u64), mul64(cat_w(v46, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				{ let i = words2(v46); stj_u32(v29, (lo::<2, 4>(shr64(v24, (32u64 as u32) % 64))), |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b11;
			} else {
				break 'b11;
			}
		}
		'b15: {
			if ((0u32 < v15)) {
				(v58, v59, v60) = (0u32, splat64(0u64 as u64), 0u64);
				'l14: loop {
					v61 = 2u32.wrapping_mul(v58);
					v66 = (((a3.wrapping_add((((v61.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v68 = ((v66 as u64)).wrapping_shl(32u64 as u32);
					v72 = (((a3.wrapping_add((((v61 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v74 = (v68 | ((v72 as u64)));
					v76 = clt_r(splat(v58 as u32), v14);
					v77 = bic_r(v3, v76);
					v79 = add64(v59, bsl_w(v77, splat64(0u64 as u64), splat64(v74 as u64)));
					v80 = v60.wrapping_add(v74);
					if v25 {
						v96 = v58.wrapping_add(1u32);
						if v25 {
							if ((v96 < v15)) {
								(v58, v59, v60) = (v96, v79, v80);
								continue 'l14;
							} else {
								(v82, v83) = (v79, v80);
								break 'b15;
							}
						} else {
							(v82, v83) = (v79, v80);
							break 'b15;
						}
					} else {
						(v82, v83) = (v79, v80);
						break 'b15;
					}
				}
			} else {
				(v82, v83) = (splat64(0u64 as u64), 0u64);
				break 'b15;
			}
		}
		v85 = fla((cx.fp as u64).wrapping_add(2560), 16);
		{ let i = words2(iota(0)); stj_u64(v3, sub64(add64(v82, v24), a0), |j| (((cx.fp as u64).wrapping_add(2560)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v89 = fla((cx.fp as u64).wrapping_add(2568), 16);
		{ let i = words2(iota(0)); stj_u64(v3, splat64(v83 as u64), |j| (((cx.fp as u64).wrapping_add(2568)).wrapping_add(i[j] as u64 * 16)) as *mut u8); }
		v91 = fla((cx.fp as u64).wrapping_add(3072), 16);
		cpyb((cx.fp as u64).wrapping_add(3072), (cx.fp as u64).wrapping_add(2560), &v3, 16);
		return ;
	}
}

/// `drop_parts_clear_inner`, called.
pub(super) unsafe fn if736169dea8a88a5(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v8: R<2>;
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
	let mut v81: R<2>;
	let mut v86: u32;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: bool;
	let mut v93: u32;
	let mut v94: bool;
	let mut v97: R<2>;
	let mut v109: R<2>;
	let mut v105: u32;
	let mut v107: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v110: R<2>;
	let mut v113: u32;
	let mut v120: u32;
	let mut v121: u64;
	let mut v123: u32;
	let mut v124: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v131: u32;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: R<2>;
	v8 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v81 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v86 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v87 = cge_r(v81, splat(v86 as u32));
			v88 = v87;
			v89 = bic_r(v8, v88);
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
		v99 = and_r(v8, v98);
		v100 = bic_r(v8, v99);
		v101 = any(&v100);
		if v101 {
			'b13: {
				v113 = (((v70.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
				if ((((v113.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
					v120 = (((v67.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v121 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v100, v53, v120);
					v123 = (((v121.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v124 = 320u32.wrapping_add(v123);
					v126 = (((v121.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v128 = v124.wrapping_sub(v126).checked_div(4u32).unwrap_or(0);
					v131 = v128;
					break 'b13;
				} else {
					v131 = 0u32;
					break 'b13;
				}
			}
			v133 = clt_r(v81, splat(v131 as u32));
			v134 = and_r(v100, v133);
			v135 = any(&v134);
			if v135 {
				v137 = v67.wrapping_add(8u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v138);
				v140 = (((v137 as u64)) as *const u32).read_unaligned();
				v141 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v134, v53, v140);
				v143 = (((v141.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
				v145 = add_r(splat(v143 as u32), mul_r(splat(4u32 as u32), v81));
				{ let i = words2(v145); stj_u32(v134, splat(0u32 as u32), |j| ((0u64.wrapping_add((v139 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `phase_sketch`, called.
pub(super) unsafe fn if74acf034f512290(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: R<2>, a5: u32, a6: u64, a7: u64, a8: u64) {
	let mut v6: R<2>;
	let mut v26: u32;
	let mut v30: u64;
	let mut v33: u64;
	let mut v36: u64;
	let mut v38: u64;
	let mut v40: u32;
	let mut v41: u32;
	let mut v43: i64;
	let mut v46: i32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v59: u32;
	let mut v60: u64;
	let mut v61: u32;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v62: bool;
	let mut v73: i64;
	let mut v76: i32;
	let mut v80: u32;
	let mut v81: u32;
	let mut v82: u32;
	let mut v90: u64;
	let mut v91: u32;
	let mut v93: u64;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v112: bool;
	let mut v113: bool;
	let mut v104: R<4>;
	let mut v106: R<4>;
	let mut v110: R<2>;
	let mut v123: u64;
	let mut v124: R<2>;
	let mut v130: u32;
	let mut v134: R<2>;
	let mut v136: u32;
	let mut v139: i64;
	let mut v142: i32;
	let mut v146: u32;
	'b5: {
		v6 = k;
		v26 = (((a0.wrapping_add(200u64) as u64)) as *const u32).read_unaligned();
		v30 = a2.wrapping_add(((((383u32 & ((!63u32)))) as u64)));
		v33 = v30.wrapping_add(((a3.wrapping_mul(84352u32) as u64)));
		if ((v26 != 4294967295u32)) {
			v36 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, v26);
			v38 = (((v36.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
			v40 = ((v38 as u32)).wrapping_add(216u32);
			v41 = (!0u32);
			v43 = (((v40 & v41)) as i64);
			v46 = (((v36.wrapping_add(((v40 as u64))) as u64)) as *const i32).read_unaligned();
			v50 = (v43.wrapping_add((((v46 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			v54 = (((v36.wrapping_add(((v40.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v55 = 8u32.wrapping_mul(a3);
			if ((v54 > v55)) {
				v64 = v50.wrapping_add(v55);
				v67 = v36.wrapping_add(((v64.wrapping_add(4u32) as u64)));
				v68 = (((v67 as u64)) as *const u32).read_unaligned();
				if ((v68 > 0u32)) {
					v73 = (((v64 & v41)) as i64);
					v76 = (((v36.wrapping_add(((v64 as u64))) as u64)) as *const i32).read_unaligned();
					v80 = (v73.wrapping_add((((v76 as i64)).wrapping_mul((1i64 as i64)))) as u32);
					v81 = (((v67 as u64)) as *const u32).read_unaligned();
					v82 = v80.wrapping_add(v81);
					(v59, v60, v61) = (v80, v36, v82);
					break 'b5;
				} else {
					(v59, v60, v61) = (4294967295u32, v36, 0u32);
					break 'b5;
				}
			} else {
				(v59, v60, v61) = (4294967295u32, v36, 0u32);
				break 'b5;
			}
		} else {
			(v59, v60, v61) = (4294967295u32, 0u64, 0u32);
			break 'b5;
		}
	}
	'b10: {
		v62 = (v59 != 4294967295u32);
		if v62 {
			iee7ee4e8d2d253e8(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, v60, v59, v61, a4, a5);
			break 'b10;
		} else {
			break 'b10;
		}
	}
	'b15: {
		v90 = (((a1.wrapping_add(336u64) as u64)) as *const u64).read_unaligned();
		v91 = (v90 as u32);
		v93 = (((a1.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		v94 = (v93 as u32);
		v96 = ceq_r(a4, splat(0u32 as u32));
		v97 = and_r(v6, v96);
		v98 = any(&v97);
		if v98 {
			i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, v33);
			if v62 {
				'b20: {
					v112 = i96325a3a07ff1a11(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v33, v60, v59, v61, true);
					v113 = (!v112);
					if v113 {
						i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(20992), ..cx }, v97, v33);
						break 'b20;
					} else {
						break 'b20;
					}
				}
				if v113 {
					i90c0073134bfc289(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, v33);
					break 'b15;
				} else {
					break 'b15;
				}
			} else {
				break 'b15;
			}
		} else {
			break 'b15;
		}
	}
	'b21: {
		v104 = fla((cx.fp as u64).wrapping_add(10240), 240);
		iaa45513b1ffca9e2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, a0, a1);
		v106 = fla((cx.fp as u64).wrapping_add(35840), 240);
		cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(35840), &v6, 240);
		i2019a68896fa2428(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, v104, a3, a4, a5, a6);
		i3b0ab965c02f01e2(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, a0, v26, a1, v94, a3, a4, a5, a6);
		v110 = ibffad1b2c12ed92c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, 0u64, 0u32, a4, a5, a6);
		if v98 {
			v123 = a7.wrapping_add(0u64);
			v124 = id978111053e586c1(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, a8, 1u32, v110, 8u32);
			(((v123 as u64)) as *mut u32).write_unaligned((words2(v124)[last(&v97)] as u32));
			break 'b21;
		} else {
			break 'b21;
		}
	}
	v130 = (((a7.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	if ((v130 == 4294967295u32)) {
		return ;
	} else {
		v134 = ibffad1b2c12ed92c(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v6, v33, a1, v130, a4, a5, a6);
		if v98 {
			v136 = v91.wrapping_add(216u32);
			v139 = (((v136 & ((!0u32)))) as i64);
			v142 = (((a1.wrapping_add(((v136 as u64))) as u64)) as *const i32).read_unaligned();
			v146 = (v139.wrapping_add((((v142 as i64)).wrapping_mul((1i64 as i64)))) as u32);
			i72eb74a75d520862(Cx { fp: cx.fp.wrapping_add(18944), ..cx }, v97, a1, v146.wrapping_add(8u32.wrapping_mul(a3)), splat(v130 as u32), v110, 1u32);
			return ;
		} else {
			return ;
		}
	}
}

/// `ranged_get`, called.
pub(super) unsafe fn if7648ceb25531255(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v19: i64;
	let mut v21: u64;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v29: i64;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v40: R<4>;
	let mut v43: i64;
	let mut v45: R<2>;
	let mut v51: R<4>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v61: R<4>;
	let mut v63: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v94: R<4>;
	'b5: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v19 = 0i64;
		v21 = (l64(a0)[first(&v8) & 7] as u64);
		v23 = eq64(a0, splat64(v21 as u64));
		v24 = bic_r(v8, v23);
		v25 = any(&v24);
		if v25 {
			'b6: {
				v29 = (((8u32 & ((!3u32)))) as i64);
				v31 = lda_u32(add64(a0, splat64(8u64 as u64)), v8);
				v37 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v29 as u64), mul64(sx64(v31), splat64((4i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v40 = add64(v37, cat_w(mul_r(a2, splat(24u32 as u32)), R([vdupq_n_u32(0); 2])));
				v43 = (((16u32 & ((!7u32)))) as i64);
				v45 = lda_u32(add64(v40, splat64(16u64 as u64)), v8);
				v51 = add64(v40, cat_w((lo::<2, 4>(add64(splat64(v43 as u64), mul64(sx64(v45), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
				v52 = R(core::array::from_fn(|r| vshlq_u32(a1.0[r], vdupq_n_s32(-(((12u32 as u32) % 32) as i32)))));
				v53 = and_r(a1, splat(4095u32 as u32));
				v55 = lda_u32(add64(v40, splat64(8u64 as u64)), v8);
				v57 = ceq_r(v55, splat(1u32 as u32));
				v58 = and_r(v8, v57);
				v59 = any(&v58);
				if v59 {
					v68 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v58, add64(v51, cat_w(mul_r(v52, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
					(v71, v72) = (v58, v68);
					break 'b6;
				} else {
					(v71, v72) = (v12, splat64(v19 as u64));
					break 'b6;
				}
			}
			v73 = bic_r(v8, v71);
			v74 = any(&v73);
			if v74 {
				v76 = mul_r(splat(2u32 as u32), v52);
				v80 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(v76, splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v85 = i2977b21cf6cbd168(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v73, add64(v51, cat_w(mul_r(add_r(v76, splat(1u32 as u32)), splat(64u32 as u32)), R([vdupq_n_u32(0); 2]))), v53);
				v86 = v80;
				v88 = lda_u32(add64(v40, splat64(4u64 as u64)), v73);
				v90 = shlv64(v86, and_r(lo::<2, 4>(cat_w(v88, R([vdupq_n_u32(0); 2]))), splat(63)));
				v94 = bsl_w(v73, orr_r(v90, v85), v72);
				v63 = v94;
				break 'b5;
			} else {
				v63 = v72;
				break 'b5;
			}
		} else {
			v61 = ic95c4482e3d84ee1(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v8, v21, a1, a2);
			v63 = v61;
			break 'b5;
		}
	}
	return v63;
}

/// `clif_f17_group`, called.
pub(super) unsafe fn if780d15932b1a1ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u64 {
	let mut v2: R<2>;
	let mut v11: u64;
	let mut v16: u32;
	let mut v20: u32;
	let mut v25: u32;
	let mut v29: u64;
	let mut v34: u32;
	v2 = k;
	v11 = (a3 as u64);
	v16 = (((a1.wrapping_add((((44u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v20 = (v11.wrapping_mul(((v16 as u64))).wrapping_shr(35u64 as u32) as u32);
	v25 = (((a1.wrapping_add((((20u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v29 = ((v25.wrapping_add(v20.wrapping_mul(64u32)) as u64)).wrapping_shl(32u64 as u32);
	v34 = (((a1.wrapping_add((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	return ((v29 | ((a3.wrapping_sub(v20.wrapping_mul(v34)) as u64))));
}

/// `chains_scan`'s chunk of every lane.
pub(super) unsafe fn if794425e9ff892b1(cx: Cx) {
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
	i02c4fdd955c11028(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `ch_view_of`, called.
pub(super) unsafe fn if7db5af535b9c39b(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v6: R<2>;
	let mut v11: u32;
	let mut v17: R<2>;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v24: u64;
	let mut v25: u32;
	let mut v27: bool;
	let mut v32: u32;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v57: R<2>;
	let mut v55: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<2>;
	let mut v65: R<2>;
	let mut v63: R<2>;
	let mut v70: u32;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v29: R<2>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 2]);
	v11 = 0u32;
	(v17, v18, v19, v20) = (v1, 0u32, splat(v11 as u32), v6);
	'l1: loop {
		'b4: {
			v24 = a0.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(v18)) as u64)));
			v25 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
			v27 = (((v25 as i64)) != (0i64 as i64));
			if v27 {
				v32 = (((base_on(&v17, (v24 as u64)) as u64)) as *const u32).read_unaligned();
				v35 = bsl_r(v17, eq64(splat64(((v32 as i64)) as u64), a1), splat(if v27 { u32::MAX } else { 0 }));
				v38 = v35;
				break 'b4;
			} else {
				v38 = splat(if v27 { u32::MAX } else { 0 });
				break 'b4;
			}
		}
		'b9: {
			v39 = v38;
			v40 = and_r(v17, v39);
			v41 = any(&v40);
			if v41 {
				'b10: {
					if ((v18 == 0u32)) {
						v57 = splat(5u32 as u32);
						break 'b10;
					} else {
						'b15: {
							v55 = (v18 == 2u32);
							if v55 {
								v65 = splat(if v55 { u32::MAX } else { 0 });
								break 'b15;
							} else {
								v63 = bsl_r(v40, splat(if ((v18 == 3u32)) { u32::MAX } else { 0 }), splat(if v55 { u32::MAX } else { 0 }));
								v65 = v63;
								break 'b15;
							}
						}
						v66 = v65;
						v67 = bic_r(v40, v66);
						v68 = bsl_r(v67, splat(3u32 as u32), splat(4u32 as u32));
						v57 = v68;
						break 'b10;
					}
				}
				v59 = bsl_r(v40, ceq_r(v57, a2), v38);
				v46 = v59;
				break 'b9;
			} else {
				v46 = v38;
				break 'b9;
			}
		}
		'b18: {
			v47 = v46;
			v48 = and_r(v17, v47);
			v49 = bsl_r(v48, splat(v18 as u32), v19);
			v50 = orr_r(v20, v48);
			v51 = bic_r(v17, v50);
			v52 = any(&v51);
			if v52 {
				v70 = v18.wrapping_add(1u32);
				if v52 {
					if ((v70 < 7u32)) {
						(v17, v18, v19, v20) = (v51, v70, v49, v50);
						continue 'l1;
					} else {
						break 'b18;
					}
				} else {
					break 'b18;
				}
			} else {
				break 'b18;
			}
		}
		v29 = bic_r(v1, v50);
		return bsl_r(v29, splat(4294967295u32 as u32), v49);
	}
}

/// `wave_head_size_inner`, called.
pub(super) unsafe fn if7df394043cf69ba(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v7: R<2>;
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
	let mut v78: R<2>;
	let mut v83: u32;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v90: u32;
	let mut v91: bool;
	let mut v94: R<2>;
	let mut v106: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v118: u32;
	let mut v119: u64;
	let mut v122: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v130: u32;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: bool;
	let mut v127: R<2>;
	let mut v138: u32;
	let mut v145: u32;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v156: u32;
	let mut v161: bool;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v166: u64;
	let mut v167: bool;
	let mut v185: u32;
	let mut v186: u64;
	let mut v191: R<2>;
	let mut v192: u32;
	let mut v193: bool;
	let mut v197: R<2>;
	let mut v198: R<2>;
	let mut v199: bool;
	let mut v207: R<2>;
	let mut v208: bool;
	let mut v211: u32;
	v7 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(7936);
	v54 = (cx.fp as u64).wrapping_add(13568);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v7, v85);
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
		v96 = and_r(v7, v95);
		v97 = bic_r(v7, v96);
		v98 = any(&v97);
		if v98 {
			v110 = cne_r(v78, splat(0u32 as u32));
			v111 = and_r(v97, v110);
			v112 = orr_r(v96, v111);
			v113 = bic_r(v97, v112);
			v114 = any(&v113);
			if v114 {
				v118 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v113, v53, v118);
				(v122, v123, v124) = (v113, 0u32, splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v125 = any(&v122);
						if v125 {
							v130 = (((v119.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v132 = splat(if ((v123 < v130)) { u32::MAX } else { 0 });
							v133 = and_r(v122, v132);
							v134 = any(&v133);
							if v134 {
								v138 = (((v119.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
								v145 = (((v119.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v138.wrapping_mul(v123).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
								v148 = splat(if ((v145.wrapping_shr(28u32 as u32) == 6u32)) { u32::MAX } else { 0 });
								v149 = and_r(v133, v148);
								v151 = bsl_r(v149, add_r(v124, splat(1u32 as u32)), v124);
								v152 = bic_r(v133, v112);
								v153 = any(&v152);
								if v153 {
									v156 = v123.wrapping_add(1u32);
									(v122, v123, v124) = (v152, v156, v151);
									continue 'l13;
								} else {
									v127 = v151;
									break 'b18;
								}
							} else {
								v127 = v124;
								break 'b18;
							}
						} else {
							v127 = v124;
							break 'b18;
						}
					}
					(v159, v160) = (v113, splat(16u32 as u32));
					'l21: loop {
						'b26: {
							v161 = any(&v159);
							if v161 {
								v172 = clt_r(v160, mul_r(splat(2u32 as u32), v127));
								v173 = and_r(v159, v172);
								v174 = any(&v173);
								if v174 {
									v178 = bsl_r(v173, mul_r(v160, splat(2u32 as u32)), v160);
									v179 = bic_r(v173, v112);
									(v159, v160) = (v179, v178);
									continue 'l21;
								} else {
									break 'b26;
								}
							} else {
								break 'b26;
							}
						}
						v166 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v160)), R([vdupq_n_u32(0); 2])))[first(&v113) & 7] as u64);
						v167 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v113, v75, 4u32, v166);
						if ((!v167)) {
							return ;
						} else {
							if v114 {
								v185 = (((v67.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v186 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v113, v53, v185);
								(((v186.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words2(v160)[last(&v113)] as u32));
								(v191, v192) = (v113, 0u32);
								'l31: loop {
									v193 = any(&v191);
									if v193 {
										v197 = clt_r(splat(v192 as u32), mul_r(splat(4u32 as u32), v160));
										v198 = and_r(v191, v197);
										v199 = any(&v198);
										if v199 {
											(((v186.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v192)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											v207 = bic_r(v198, v112);
											v208 = any(&v207);
											if v208 {
												v211 = v192.wrapping_add(1u32);
												(v191, v192) = (v207, v211);
												continue 'l31;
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

/// `by_cols`, called.
pub(super) unsafe fn if7faa8e8562e0755(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v9: bool;
	let mut v10: u64;
	let mut v12: u64;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v17: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v20: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: u32;
	let mut v27: R<4>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<2>;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v9 = false;
		v10 = (cx.fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (cx.fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = i9ba623327101c7bb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v16, v10, a1, v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = i9ba623327101c7bb(Cx { fp: cx.fp.wrapping_add(5120), ..cx }, v16, v10, a2, v26);
				v29 = ne64(v25, v27);
				v30 = and_r(v16, v29);
				v32 = bsl_r(v30, lt64s(v25, v27), v18);
				v33 = orr_r(v19, v30);
				v34 = bic_r(v16, v33);
				v35 = any(&v34);
				if v35 {
					v45 = v17.wrapping_add(1u32);
					if v35 {
						v48 = (((v12 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v16, v17, v18, v19) = (v34, v45, v32, v33);
							continue 'l3;
						} else {
							(v37, v38) = (v33, v32);
							break 'b4;
						}
					} else {
						(v37, v38) = (v33, v32);
						break 'b4;
					}
				} else {
					(v37, v38) = (v33, v32);
					break 'b4;
				}
			}
		} else {
			(v37, v38) = (v5, splat(if v9 { u32::MAX } else { 0 }));
			break 'b4;
		}
	}
	v39 = bic_r(v0, v37);
	return bsl_r(v39, clt_r(a1, a2), v38);
}

/// `wave_retract_clear_items_n`, called.
pub(super) unsafe fn if8131b52555c6f5e(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v10: R<2>;
	let mut v23: u64;
	let mut v24: u32;
	let mut v30: u32;
	let mut v31: u64;
	let mut v33: u32;
	let mut v34: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v41: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v56: u32;
	let mut v57: u32;
	let mut v59: u32;
	let mut v61: u32;
	let mut v64: u32;
	let mut v69: u32;
	let mut v70: u32;
	let mut v76: u32;
	let mut v77: u64;
	let mut v79: u32;
	let mut v80: u32;
	let mut v82: u32;
	let mut v84: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v93: u32;
	let mut v99: u32;
	let mut v100: u64;
	let mut v102: u32;
	let mut v103: u32;
	let mut v105: u32;
	let mut v107: u32;
	let mut v110: u32;
	let mut v115: u32;
	let mut v116: u32;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u32;
	let mut v128: u32;
	let mut v130: u32;
	let mut v133: u32;
	let mut v138: u32;
	let mut v139: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u32;
	let mut v151: u32;
	let mut v153: u32;
	let mut v156: u32;
	let mut v161: u32;
	let mut v162: u32;
	let mut v168: u32;
	let mut v169: u64;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: u32;
	let mut v176: u32;
	let mut v179: u32;
	let mut v184: u32;
	let mut v185: u32;
	let mut v191: u32;
	let mut v192: u64;
	let mut v194: u32;
	let mut v195: u32;
	let mut v197: u32;
	let mut v199: u32;
	let mut v202: u32;
	let mut v207: u32;
	'b3: {
		v10 = k;
		v23 = a2.wrapping_add(20u64);
		v24 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v24.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v30 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v31 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v30);
			v33 = (((v31.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v34 = 320u32.wrapping_add(v33);
			v36 = (((v31.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v38 = v34.wrapping_sub(v36).checked_div(4u32).unwrap_or(0);
			v41 = v38;
			break 'b3;
		} else {
			v41 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v41 > 0u32)) {
			v46 = v41;
			break 'b6;
		} else {
			v46 = 0u32;
			break 'b6;
		}
	}
	'b9: {
		v47 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v47.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
			v53 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v54 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v53);
			v56 = (((v54.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v57 = 320u32.wrapping_add(v56);
			v59 = (((v54.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v61 = v57.wrapping_sub(v59).checked_div(4u32).unwrap_or(0);
			v64 = v61;
			break 'b9;
		} else {
			v64 = 0u32;
			break 'b9;
		}
	}
	'b12: {
		if ((v64 > v46)) {
			v69 = v64;
			break 'b12;
		} else {
			v69 = v46;
			break 'b12;
		}
	}
	'b15: {
		v70 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v70.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
			v76 = (((a1.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v77 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v76);
			v79 = (((v77.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v80 = 320u32.wrapping_add(v79);
			v82 = (((v77.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v84 = v80.wrapping_sub(v82).checked_div(4u32).unwrap_or(0);
			v87 = v84;
			break 'b15;
		} else {
			v87 = 0u32;
			break 'b15;
		}
	}
	'b18: {
		if ((v87 > v69)) {
			v92 = v87;
			break 'b18;
		} else {
			v92 = v69;
			break 'b18;
		}
	}
	'b21: {
		v93 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v93.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
			v99 = (((a1.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v100 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v99);
			v102 = (((v100.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v103 = 320u32.wrapping_add(v102);
			v105 = (((v100.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v107 = v103.wrapping_sub(v105).checked_div(4u32).unwrap_or(0);
			v110 = v107;
			break 'b21;
		} else {
			v110 = 0u32;
			break 'b21;
		}
	}
	'b24: {
		if ((v110 > v92)) {
			v115 = v110;
			break 'b24;
		} else {
			v115 = v92;
			break 'b24;
		}
	}
	'b27: {
		v116 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v116.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
			v122 = (((a1.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
			v123 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v122);
			v125 = (((v123.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v126 = 320u32.wrapping_add(v125);
			v128 = (((v123.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v130 = v126.wrapping_sub(v128).checked_div(4u32).unwrap_or(0);
			v133 = v130;
			break 'b27;
		} else {
			v133 = 0u32;
			break 'b27;
		}
	}
	'b30: {
		if ((v133 > v115)) {
			v138 = v133;
			break 'b30;
		} else {
			v138 = v115;
			break 'b30;
		}
	}
	'b33: {
		v139 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v139.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
			v145 = (((a1.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
			v146 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v145);
			v148 = (((v146.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v149 = 320u32.wrapping_add(v148);
			v151 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v153 = v149.wrapping_sub(v151).checked_div(4u32).unwrap_or(0);
			v156 = v153;
			break 'b33;
		} else {
			v156 = 0u32;
			break 'b33;
		}
	}
	'b36: {
		if ((v156 > v138)) {
			v161 = v156;
			break 'b36;
		} else {
			v161 = v138;
			break 'b36;
		}
	}
	'b39: {
		v162 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v162.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
			v168 = (((a1.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
			v169 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v168);
			v171 = (((v169.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v172 = 320u32.wrapping_add(v171);
			v174 = (((v169.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v176 = v172.wrapping_sub(v174).checked_div(4u32).unwrap_or(0);
			v179 = v176;
			break 'b39;
		} else {
			v179 = 0u32;
			break 'b39;
		}
	}
	'b42: {
		if ((v179 > v161)) {
			v184 = v179;
			break 'b42;
		} else {
			v184 = v161;
			break 'b42;
		}
	}
	'b45: {
		v185 = (((v23 as u64)) as *const u32).read_unaligned();
		if ((((v185.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
			v191 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
			v192 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v10, a0, v191);
			v194 = (((v192.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v195 = 320u32.wrapping_add(v194);
			v197 = (((v192.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v199 = v195.wrapping_sub(v197).checked_div(4u32).unwrap_or(0);
			v202 = v199;
			break 'b45;
		} else {
			v202 = 0u32;
			break 'b45;
		}
	}
	'b48: {
		if ((v202 > v184)) {
			v207 = v202;
			break 'b48;
		} else {
			v207 = v184;
			break 'b48;
		}
	}
	return v207;
}

/// `probe_may`, called.
pub(super) unsafe fn if841c5046fef37d7(cx: Cx, k: R<2>, a0: u64, a1: u32) -> bool {
	let mut v8: R<2>;
	let mut v12: R<2>;
	let mut v22: bool;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v49: R<2>;
	let mut v50: bool;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u64;
	let mut v45: u32;
	let mut v47: bool;
	let mut v51: R<2>;
	let mut v57: u32;
	let mut v58: bool;
	let mut v61: bool;
	let mut v63: bool;
	let mut v66: bool;
	let mut v67: bool;
	let mut v93: bool;
	let mut v69: u32;
	let mut v87: bool;
	let mut v74: u8;
	let mut v75: u32;
	let mut v77: u64;
	let mut v83: bool;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v97: u32;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v111: bool;
	let mut v100: bool;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: i64;
	let mut v119: u64;
	let mut v120: u32;
	let mut v103: bool;
	let mut v106: bool;
	let mut v162: u32;
	let mut v126: i64;
	let mut v143: u32;
	let mut v139: u64;
	let mut v127: u32;
	let mut v129: u64;
	let mut v130: u32;
	let mut v133: u64;
	let mut v134: u32;
	let mut v140: u64;
	let mut v141: i64;
	let mut v158: bool;
	let mut v159: R<2>;
	let mut v135: i64;
	let mut v137: u64;
	let mut v149: u32;
	let mut v152: u32;
	'b4: {
		v8 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v22 = false;
		v23 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v8, a0, a1);
		v24 = v23.wrapping_add(432u64);
		v26 = (((v24.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31) = (0u32, v12, v22);
			'l3: loop {
				'b7: {
					v33 = 64u32.wrapping_add(v29.wrapping_mul(16u32));
					v37 = (((v24.wrapping_add(((v33.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
					v42 = (((v23.wrapping_add(((400u32.wrapping_add(8u32.wrapping_mul(v29)) as u64))) as u64)) as *const u64).read_unaligned();
					v45 = (((v24.wrapping_add(((v33 as u64))) as u64)) as *const u32).read_unaligned();
					v47 = (((v45 & 16u32)) != 0u32);
					if v47 {
						v57 = (((a0.wrapping_add(300u64) as u64)) as *const u32).read_unaligned();
						v58 = (v37 == v57);
						v61 = v58;
						break 'b7;
					} else {
						v61 = v47;
						break 'b7;
					}
				}
				'b10: {
					if v61 {
						v63 = (v42 != 0u64);
						v66 = v63;
						break 'b10;
					} else {
						v66 = v61;
						break 'b10;
					}
				}
				'b13: {
					v67 = (0u32 < v37);
					if v67 {
						v93 = v66;
						break 'b13;
					} else {
						v93 = v67;
						break 'b13;
					}
				}
				'b17: {
					if v93 {
						v69 = 0u32;
						'l16: loop {
							v74 = (((v24.wrapping_add(((v33.wrapping_add(8u32).wrapping_add(v69) as u64))) as u64)) as *const u8).read_unaligned();
							v75 = (v74 as u32);
							v77 = (((a0.wrapping_add(280u64) as u64)) as *const u64).read_unaligned();
							v83 = (v75 == ((((v77.wrapping_shr(((4u32.wrapping_mul(v69) as u64)) as u32) as u32)) & 15u32)));
							v84 = bic_r(v8, v30);
							v85 = any(&v84);
							if v85 {
								v97 = v69.wrapping_add(1u32);
								if v85 {
									'b33: {
										v100 = (v97 < v37);
										if v100 {
											v103 = if any(&v84) { v83 } else { v100 };
											v106 = v103;
											break 'b33;
										} else {
											v106 = v100;
											break 'b33;
										}
									}
									if v106 {
										v69 = v97;
										continue 'l16;
									} else {
										v87 = v83;
										break 'b17;
									}
								} else {
									v87 = v83;
									break 'b17;
								}
							} else {
								v87 = v83;
								break 'b17;
							}
						}
					} else {
						v87 = v66;
						break 'b17;
					}
				}
				'b24: {
					v88 = bic_r(v8, v30);
					if ((!v87)) {
						(v113, v114) = (v30, v31);
						break 'b24;
					} else {
						v111 = any(&v88);
						if v111 {
							'b38: {
								v118 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, a0, 0u32);
								v119 = a0.wrapping_add(300u64);
								v120 = (((v119 as u64)) as *const u32).read_unaligned();
								if ((v120 > 1u32)) {
									'b45: {
										if v111 {
											v143 = (((v119 as u64)) as *const u32).read_unaligned();
											if ((0u32 < v143)) {
												(v133, v134) = (2611923443488327891u64, 0u32);
												'l48: loop {
													v135 = ib977e51696da9d32(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, a0, v134);
													v137 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, 0u64, 0u32, v133, ((v135 as u64)));
													if v111 {
														v149 = v134.wrapping_add(1u32);
														if v111 {
															v152 = (((v119 as u64)) as *const u32).read_unaligned();
															if ((v149 < v152)) {
																(v133, v134) = (v137, v149);
																continue 'l48;
															} else {
																v139 = v137;
																break 'b45;
															}
														} else {
															v139 = v137;
															break 'b45;
														}
													} else {
														v139 = v137;
														break 'b45;
													}
												}
											} else {
												v139 = 2611923443488327891u64;
												break 'b45;
											}
										} else {
											v139 = 2611923443488327891u64;
											break 'b45;
										}
									}
									v140 = i951695fbf460dc20(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, 0u64, 0u32, v139, 24301u64);
									v141 = (v140 as i64);
									v126 = v141;
									break 'b38;
								} else {
									v126 = v118;
									break 'b38;
								}
							}
							v127 = (v42 as u32);
							v129 = ia185c6e68c528fa5(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, 0u64, 0u32, ((v126 as u64)));
							v130 = ie167912c589a7585(Cx { fp: cx.fp.wrapping_add(4096), ..cx }, v88, v23, v127, v129);
							if ((v130 == 0u32)) {
								v158 = if any(&v88) { false } else { v31 };
								v159 = orr_r(v30, v88);
								(v113, v114) = (v159, v158);
								break 'b24;
							} else {
								(v113, v114) = (v30, v31);
								break 'b24;
							}
						} else {
							(v113, v114) = (v30, v31);
							break 'b24;
						}
					}
				}
				v115 = bic_r(v8, v113);
				v116 = any(&v115);
				if v116 {
					v162 = v29.wrapping_add(1u32);
					if v116 {
						if ((v162 < v26)) {
							(v29, v30, v31) = (v162, v113, v114);
							continue 'l3;
						} else {
							(v49, v50) = (v113, v114);
							break 'b4;
						}
					} else {
						(v49, v50) = (v113, v114);
						break 'b4;
					}
				} else {
					(v49, v50) = (v113, v114);
					break 'b4;
				}
			}
		} else {
			(v49, v50) = (v12, v22);
			break 'b4;
		}
	}
	v51 = bic_r(v8, v49);
	return (if any(&v51) { true } else { v50 });
}

/// `blob_find`, called.
pub(super) unsafe fn if8630d2b5429e070(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v4: R<2>;
	let mut v9: R<2>;
	let mut v17: bool;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: u64;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v46: R<4>;
	let mut v50: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v65: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v86: R<2>;
	let mut v87: u32;
	let mut v88: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v89: bool;
	let mut v100: bool;
	let mut v91: R<2>;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v92: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: bool;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v111: R<2>;
	let mut v112: R<4>;
	let mut v113: u64;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v156: R<4>;
	let mut v160: R<4>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v121: R<4>;
	let mut v125: R<4>;
	let mut v163: R<4>;
	let mut v166: R<4>;
	let mut v167: R<2>;
	let mut v197: R<2>;
	let mut v128: R<4>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: bool;
	let mut v170: R<4>;
	let mut v174: R<4>;
	let mut v138: u32;
	let mut v177: R<4>;
	let mut v180: R<4>;
	let mut v181: R<2>;
	let mut v184: R<4>;
	let mut v188: R<4>;
	let mut v191: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	'b5: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (l64(a0)[first(&v4) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a2)[first(&v4) & 7] as u64);
		v24 = eq64(a2, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = (l64(a3)[first(&v4) & 7] as u64);
		v29 = eq64(a3, splat64(v27 as u64));
		v30 = bic_r(v4, v29);
		v31 = orr_r(v26, v30);
		v32 = any(&v31);
		if v32 {
			'b6: {
				v34 = fla((cx.fp as u64).wrapping_add(6400), 352);
				v36 = lda_u64(add64(a2, splat64(0u64 as u64)), v4);
				v37 = fla((cx.fp as u64).wrapping_add(36608), 352);
				v38 = fla((cx.fp as u64).wrapping_add(47872), 352);
				v39 = any(&v21);
				if v39 {
					i25e0703306cc5d00(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v4, a0, a1);
					v46 = fla((cx.fp as u64).wrapping_add(88064), 352);
					cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v4, 352);
					break 'b6;
				} else {
					i7727a0e11780b2b7(Cx { fp: cx.fp.wrapping_add(70656), ..cx }, v4, v18, a1);
					v50 = fla((cx.fp as u64).wrapping_add(88064), 352);
					cpyb((cx.fp as u64).wrapping_add(47872), (cx.fp as u64).wrapping_add(88064), &v4, 352);
					break 'b6;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(47872), &v4, 352);
			v54 = fla((cx.fp as u64).wrapping_add(36908), 352);
			{ let i = words2(iota(0)); stj_u32(v4, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(36908)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(36888), 352);
			{ let i = words2(iota(0)); stj_u64(v4, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(36888)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v58 = fla((cx.fp as u64).wrapping_add(36872), 352);
			{ let i = words2(iota(0)); stj_u64(v4, v36, |j| (((cx.fp as u64).wrapping_add(36872)).wrapping_add(i[j] as u64 * 352)) as *mut u8); }
			v60 = fla((cx.fp as u64).wrapping_add(59392), 352);
			cpyb((cx.fp as u64).wrapping_add(59392), (cx.fp as u64).wrapping_add(36608), &v4, 352);
			v62 = fla((cx.fp as u64).wrapping_add(17664), 352);
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(59392), &v4, 352);
			cpyb((cx.fp as u64).wrapping_add(6400), (cx.fp as u64).wrapping_add(17664), &v4, 352);
			v65 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v4, v34);
			(v67, v68, v69, v70) = (v4, v65, v9, splat(if v17 { u32::MAX } else { 0 }));
			'l7: loop {
				'b12: {
					v71 = any(&v67);
					if v71 {
						v79 = cne_r(v68, splat(4294967295u32 as u32));
						v80 = and_r(v67, v79);
						v81 = any(&v80);
						if v81 {
							(v86, v87, v88) = (v80, 1u32, splat(if true { u32::MAX } else { 0 }));
							'l13: loop {
								'b18: {
									v89 = any(&v86);
									if v89 {
										'b19: {
											v100 = (v87 < 4u32);
											if v100 {
												v103 = bsl_r(v86, v88, splat(if v100 { u32::MAX } else { 0 }));
												v106 = v103;
												break 'b19;
											} else {
												v106 = splat(if v100 { u32::MAX } else { 0 });
												break 'b19;
											}
										}
										v107 = v106;
										v108 = and_r(v86, v107);
										v109 = any(&v108);
										if v109 {
											'b32: {
												v111 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v108, a0, a1, v68);
												v112 = fla((cx.fp as u64).wrapping_add(36608), 80);
												v113 = (l64(a0)[first(&v108) & 7] as u64);
												v115 = eq64(a0, splat64(v113 as u64));
												v116 = bic_r(v108, v115);
												v117 = any(&v116);
												if v117 {
													i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v108, a0, v111);
													v121 = fla((cx.fp as u64).wrapping_add(48640), 80);
													cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v108, 80);
													break 'b32;
												} else {
													ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v108, v113, v111);
													v125 = fla((cx.fp as u64).wrapping_add(48640), 80);
													cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v108, 80);
													break 'b32;
												}
											}
											v128 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v108, v112, v68, splat(v87 as u32));
											v132 = lda_u64(add64(a2, splat64((((v87 as u64)).wrapping_mul(8u64)) as u64)), v108);
											v134 = bsl_r(v108, eq64(v128, v132), v88);
											v135 = bic_r(v108, v69);
											v136 = any(&v135);
											if v136 {
												v138 = v87.wrapping_add(1u32);
												(v86, v87, v88) = (v135, v138, v134);
												continue 'l13;
											} else {
												v91 = v134;
												break 'b18;
											}
										} else {
											v91 = v88;
											break 'b18;
										}
									} else {
										v91 = v88;
										break 'b18;
									}
								}
								'b26: {
									v92 = bic_r(v80, v69);
									v94 = ceq_r(v91, R([vdupq_n_u32(0); 2]));
									v95 = and_r(v92, v94);
									v96 = bic_r(v92, v95);
									v97 = bic_r(v96, v69);
									v98 = any(&v97);
									if v98 {
										'b29: {
											v141 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, a0, a1, v68);
											v142 = fla((cx.fp as u64).wrapping_add(36608), 80);
											v143 = (l64(a0)[first(&v97) & 7] as u64);
											v145 = eq64(a0, splat64(v143 as u64));
											v146 = bic_r(v97, v145);
											v147 = any(&v146);
											if v147 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, a0, v141);
												v156 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v97, 80);
												break 'b29;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, v143, v141);
												v160 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v97, 80);
												break 'b29;
											}
										}
										'b37: {
											v163 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, v142, v68, splat(4u32 as u32));
											sta_u32(a3, v97, (lo::<2, 4>(v163)));
											v166 = add64(a3, splat64(4u64 as u64));
											v167 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, a0, a1, v68);
											if v147 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, a0, v167);
												v170 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v97, 80);
												break 'b37;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, v143, v167);
												v174 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v97, 80);
												break 'b37;
											}
										}
										'b40: {
											v177 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, v142, v68, splat(5u32 as u32));
											sta_u32(v166, v97, (lo::<2, 4>(v177)));
											v180 = add64(a3, splat64(8u64 as u64));
											v181 = i38532465f3514256(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, a0, a1, v68);
											if v147 {
												i0637b494440bbd62(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, a0, v181);
												v184 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v97, 80);
												break 'b40;
											} else {
												ieedc0d83da0fb700(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, v143, v181);
												v188 = fla((cx.fp as u64).wrapping_add(48640), 80);
												cpyb((cx.fp as u64).wrapping_add(36608), (cx.fp as u64).wrapping_add(48640), &v97, 80);
												break 'b40;
											}
										}
										v191 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(39936), ..cx }, v97, v142, v68, splat(6u32 as u32));
										sta_u32(v180, v97, (lo::<2, 4>(v191)));
										v194 = bsl_r(v97, splat(if true { u32::MAX } else { 0 }), v70);
										v195 = orr_r(v69, v97);
										(v150, v151) = (v195, v194);
										break 'b26;
									} else {
										(v150, v151) = (v69, v70);
										break 'b26;
									}
								}
								v152 = bic_r(v80, v150);
								v153 = any(&v152);
								if v153 {
									v197 = ia003683c8a9dd16c(Cx { fp: cx.fp.wrapping_add(30208), ..cx }, v152, v34);
									(v67, v68, v69, v70) = (v152, v197, v150, v151);
									continue 'l7;
								} else {
									(v73, v74) = (v150, v151);
									break 'b12;
								}
							}
						} else {
							(v73, v74) = (v69, v70);
							break 'b12;
						}
					} else {
						(v73, v74) = (v69, v70);
						break 'b12;
					}
				}
				v75 = bic_r(v4, v73);
				v76 = bsl_r(v75, splat(if false { u32::MAX } else { 0 }), v74);
				v43 = v76;
				break 'b5;
			}
		} else {
			v41 = i996e91694f2ea180(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v18, a1, v22, v27);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wv_head_col`, called.
pub(super) unsafe fn if87b9f5b064424c8(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<4>, a5: R<4>, a6: R<4>, a7: R<2>, a8: R<2>, a9: u32) -> R<4> {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v20: i64;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v52: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v62: R<4>;
	let mut v68: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v76: R<2>;
	let mut v83: R<2>;
	let mut v84: R<4>;
	let mut v85: R<4>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u64;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: u64;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: R<4>;
	let mut v106: R<4>;
	let mut v110: R<4>;
	let mut v120: R<4>;
	let mut v121: R<4>;
	let mut v126: R<4>;
	let mut v127: R<4>;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v20 = 0i64;
		v23 = add64(a6, splat64(324u64 as u64));
		v24 = lda_u32(v23, v2);
		v31 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v24, a7), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v2);
		v33 = lda_u32(add64(a1, splat64(488u64 as u64)), v2);
		v38 = lda_u32(add64(a1, cat_w(add_r(v33, mul_r(splat(4u32 as u32), v31)), R([vdupq_n_u32(0); 2]))), v2);
		v42 = lda_u32(add64(a1, cat_w(add_r(v38, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v2);
		v44 = cne_r(v42, splat(0u32 as u32));
		v45 = and_r(v2, v44);
		v46 = any(&v45);
		if v46 {
			v48 = fla((cx.fp as u64).wrapping_add(37376), 256);
			cpy(at((cx.fp as u64).wrapping_add(37376), iota(0), 256), l64(a0), &v45, 176);
			v50 = fla((cx.fp as u64).wrapping_add(37552), 256);
			{ let i = words2(iota(0)); stj_u64(v45, a1, |j| (((cx.fp as u64).wrapping_add(37552)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v52 = fla((cx.fp as u64).wrapping_add(37560), 256);
			{ let i = words2(iota(0)); stj_u64(v45, a4, |j| (((cx.fp as u64).wrapping_add(37560)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v54 = fla((cx.fp as u64).wrapping_add(37568), 256);
			{ let i = words2(iota(0)); stj_u64(v45, a6, |j| (((cx.fp as u64).wrapping_add(37568)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			v56 = fla((cx.fp as u64).wrapping_add(37576), 256);
			{ let i = words2(iota(0)); stj_u32(v45, a7, |j| (((cx.fp as u64).wrapping_add(37576)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
			cpy(at((cx.fp as u64).wrapping_add(37376).wrapping_add(208u64), iota(0), 256), l64(a5), &v45, 48);
			v60 = fla((cx.fp as u64).wrapping_add(45568), 256);
			cpyb((cx.fp as u64).wrapping_add(45568), (cx.fp as u64).wrapping_add(37376), &v45, 256);
			v62 = fla((cx.fp as u64).wrapping_add(9216), 256);
			cpyb((cx.fp as u64).wrapping_add(9216), (cx.fp as u64).wrapping_add(45568), &v45, 256);
			v68 = if2a06251aaa2cab3(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v45, v62, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			(v71, v72) = (v45, v68);
			break 'b3;
		} else {
			(v71, v72) = (v14, splat64(v20 as u64));
			break 'b3;
		}
	}
	'b8: {
		v73 = bic_r(v2, v71);
		v74 = any(&v73);
		if v74 {
			'b9: {
				v76 = lda_u32(v23, v73);
				v83 = lda_u32(add64(a6, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v76, a7), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v73);
				v84 = fla((cx.fp as u64).wrapping_add(17664), 168);
				v85 = fla((cx.fp as u64).wrapping_add(23040), 168);
				v86 = (l64(a0)[first(&v73) & 7] as u64);
				v88 = eq64(a0, splat64(v86 as u64));
				v89 = bic_r(v73, v88);
				v90 = (l64(a2)[first(&v73) & 7] as u64);
				v92 = eq64(a2, splat64(v90 as u64));
				v93 = bic_r(v73, v92);
				v94 = orr_r(v89, v93);
				v95 = (l64(a3)[first(&v73) & 7] as u64);
				v97 = eq64(a3, splat64(v95 as u64));
				v98 = bic_r(v73, v97);
				v99 = orr_r(v94, v98);
				v100 = any(&v99);
				if v100 {
					i92327abeb9b1f155(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v73, a0, a2, v83, a3);
					v106 = fla((cx.fp as u64).wrapping_add(40960), 168);
					cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v73, 168);
					break 'b9;
				} else {
					ibd7110fae0c3e100(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v73, v86, v90, v83, v95);
					v110 = fla((cx.fp as u64).wrapping_add(40960), 168);
					cpyb((cx.fp as u64).wrapping_add(23040), (cx.fp as u64).wrapping_add(40960), &v73, 168);
					break 'b9;
				}
			}
			cpyb((cx.fp as u64).wrapping_add(17664), (cx.fp as u64).wrapping_add(23040), &v73, 168);
			v120 = lda_u64(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v83), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v73);
			v121 = v120;
			v126 = ic673424785cb9c9d(Cx { fp: cx.fp.wrapping_add(29184), ..cx }, v73, a1, v84, v121, a6, a7, add_r(a8, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(a9))) as u32)));
			v127 = bsl_w(v73, v126, v72);
			v103 = v127;
			break 'b8;
		} else {
			v103 = v72;
			break 'b8;
		}
	}
	return v103;
}

/// `wv_outputs`, called.
pub(super) unsafe fn if8870af2e0bcaaac(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<2>, a9: R<2>, a10: u32, a11: u64, a12: u32) -> R<2> {
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: bool;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v60: u32;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: u32;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v85: R<2>;
	let mut v87: R<4>;
	let mut v89: R<4>;
	let mut v91: R<4>;
	let mut v93: R<4>;
	let mut v95: R<4>;
	let mut v99: R<4>;
	let mut v101: R<4>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v113: u32;
	let mut v117: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v122: R<4>;
	let mut v124: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v134: R<4>;
	let mut v138: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: bool;
	let mut v158: R<2>;
	let mut v193: R<4>;
	let mut v194: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: bool;
	let mut v159: R<2>;
	let mut v210: bool;
	let mut v176: R<2>;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: bool;
	let mut v212: R<2>;
	let mut v248: R<2>;
	let mut v251: R<2>;
	let mut v252: R<2>;
	let mut v253: bool;
	let mut v177: R<2>;
	let mut v178: bool;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: bool;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v230: R<2>;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v243: R<2>;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v259: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v40 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v6, a9), 1);
		v41 = ceq_r(v40, splat(6u32 as u32));
		v44 = orr_r(v41, ceq_r(v40, splat(8u32 as u32)));
		v45 = and_r(v6, v44);
		v46 = any(&v45);
		if v46 {
			if ((a11 != 0u64)) {
				id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v45, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v51, v52) = (v45, 1u32);
				break 'b5;
			} else {
				(v51, v52) = (v45, 1u32);
				break 'b5;
			}
		} else {
			(v51, v52) = (v20, v27);
			break 'b5;
		}
	}
	'b10: {
		v53 = bic_r(v6, v51);
		v54 = any(&v53);
		if v54 {
			'b11: {
				v59 = a7.wrapping_add(324u64);
				v60 = (((v59 as u64)) as *const u32).read_unaligned();
				v64 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v60 as u32), a8), splat(0u32 as u32))));
				v67 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v53, v64), 1);
				v69 = (((a1.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
				v71 = add_r(splat(v69 as u32), mul_r(splat(4u32 as u32), v67));
				v74 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v53, v71), 1);
				v75 = add_r(v74, splat(20u32 as u32));
				v78 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v53, v75), 1);
				v80 = cne_r(v78, splat(0u32 as u32));
				v81 = and_r(v53, v80);
				v82 = any(&v81);
				if v82 {
					v87 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 8], &v81, 176);
					v89 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words2(iota(0)); stj_u64(v81, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v91 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words2(iota(0)); stj_u64(v81, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v93 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words2(iota(0)); stj_u64(v81, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v95 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words2(iota(0)); stj_u32(v81, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 8], &v81, 48);
					v99 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v81, 256);
					v101 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v81, 256);
					v103 = i9eeb126890d02064(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v81, v101, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v104 = bsl_r(v81, v103, splat(v52 as u32));
					v105 = orr_r(v51, v81);
					(v108, v109) = (v105, v104);
					break 'b11;
				} else {
					(v108, v109) = (v51, splat(v52 as u32));
					break 'b11;
				}
			}
			v110 = bic_r(v53, v108);
			v111 = any(&v110);
			if v111 {
				'b16: {
					v113 = (((v59 as u64)) as *const u32).read_unaligned();
					v117 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v113 as u32), a8), splat(1u32 as u32))));
					v120 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v110, v117), 1);
					v121 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v122 = fla((cx.fp as u64).wrapping_add(23808), 168);
					ibd7110fae0c3e100(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v110, a0, a2, v120, a3);
					v124 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v110, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v110, 168);
					v130 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v120), splat(0u32 as u32))));
					v133 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v110, v130), 1);
					v134 = v133;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v111 {
								'b30: {
									if ((a10 == 3u32)) {
										v193 = i41f88828936c03c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v110, splat64(a1 as u64), v121, v134, splat64(a7 as u64), a8, a9);
										v194 = lo::<2, 4>(v193);
										v196 = lo::<2, 4>(shr64(v193, (32u64 as u32) % 64));
										v197 = ie534b0150bce84ea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v110, v121, v196, v194);
										(v206, v207, v208, v209) = (v110, v197, splat(if false { u32::MAX } else { 0 }), v20);
										'l29: loop {
											'b42: {
												v210 = any(&v206);
												if v210 {
													v215 = cne_r(v207, splat(4294967295u32 as u32));
													v216 = and_r(v206, v215);
													v217 = any(&v216);
													if v217 {
														v220 = ic370623c1d5e9d9b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v216, splat64(a1 as u64), v121, v134, splat64(a7 as u64), a8, a9, v207);
														v221 = v220;
														v222 = and_r(v216, v221);
														v223 = bsl_r(v222, splat(if true { u32::MAX } else { 0 }), v208);
														v224 = orr_r(v209, v222);
														v225 = bic_r(v216, v224);
														v226 = bic_r(v225, v108);
														v227 = any(&v226);
														if v227 {
															v230 = i809819079a687442(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v226, v121, v196, v194, v207);
															(v206, v207, v208, v209) = (v226, v230, v223, v224);
															continue 'l29;
														} else {
															v212 = v223;
															break 'b42;
														}
													} else {
														v212 = v208;
														break 'b42;
													}
												} else {
													v212 = v208;
													break 'b42;
												}
											}
											if v111 {
												v233 = and_r(v212, splat(1));
												v234 = add_r(a9, splat(12u32 as u32));
												v237 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v110, v234), 1);
												v243 = cne_r(v233, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v237.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v244 = bic_r(v110, v243);
												v245 = bsl_r(v244, splat(0u32 as u32), splat(1u32 as u32));
												v204 = v245;
												break 'b30;
											} else {
												v204 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v199 = i8830cafcf5c7d086(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v110, splat64(a1 as u64), v121, v134, splat64(a7 as u64), a8, a9);
										v200 = v199;
										v201 = bic_r(v110, v200);
										v202 = bsl_r(v201, splat(0u32 as u32), splat(1u32 as u32));
										v204 = v202;
										break 'b30;
									}
								}
								if v111 {
									'b52: {
										v248 = ceq_r(v204, splat(1u32 as u32));
										v251 = and_r(v248, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v252 = and_r(v110, v251);
										v253 = any(&v252);
										if v253 {
											id6d0d96eb126be49(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v252, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v259 = bsl_r(v110, v204, v109);
									v85 = v259;
									break 'b10;
								} else {
									v85 = v109;
									break 'b10;
								}
							} else {
								v85 = v109;
								break 'b10;
							}
						}
					}
				}
				v138 = add_r(a9, splat(24u32 as u32));
				v141 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v110, v138), 1);
				v142 = i41f88828936c03c6(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v110, splat64(a1 as u64), v121, v134, splat64(a7 as u64), a8, a9);
				v143 = lo::<2, 4>(v142);
				v145 = lo::<2, 4>(shr64(v142, (32u64 as u32) % 64));
				v146 = ie534b0150bce84ea(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v110, v121, v145, v143);
				(v153, v154, v155) = (v110, v146, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v156 = any(&v153);
						if v156 {
							v162 = cne_r(v154, splat(4294967295u32 as u32));
							v163 = and_r(v153, v162);
							v164 = any(&v163);
							if v164 {
								'b39: {
									v167 = ic370623c1d5e9d9b(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v163, splat64(a1 as u64), v121, v134, splat64(a7 as u64), a8, a9, v154);
									v168 = v167;
									v169 = and_r(v163, v168);
									v170 = any(&v169);
									if v170 {
										'b45: {
											if ((a11 != 0u64)) {
												i6e527249f8034f58(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v169, a7, a8, a11, add_r(splat(a12 as u32), v155), splat((1i64 as i32) as u32), v141, v154);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v185 = bsl_r(v169, add_r(v155, splat(1u32 as u32)), v155);
										v176 = v185;
										break 'b39;
									} else {
										v176 = v155;
										break 'b39;
									}
								}
								v177 = bic_r(v163, v108);
								v178 = any(&v177);
								if v178 {
									v187 = i809819079a687442(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v177, v121, v145, v143, v154);
									(v153, v154, v155) = (v177, v187, v176);
									continue 'l19;
								} else {
									v158 = v176;
									break 'b28;
								}
							} else {
								v158 = v155;
								break 'b28;
							}
						} else {
							v158 = v155;
							break 'b28;
						}
					}
					v159 = bsl_r(v110, v158, v109);
					v85 = v159;
					break 'b10;
				}
			} else {
				v85 = v109;
				break 'b10;
			}
		} else {
			v85 = splat(v52 as u32);
			break 'b10;
		}
	}
	return v85;
}

/// `phase_kill`, called.
pub(super) unsafe fn if8dc214d71a45e48(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) {
	let mut v2: R<2>;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v44: R<4>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v54: bool;
	let mut v56: R<4>;
	let mut v58: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v89: R<4>;
	let mut v91: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v99: R<4>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	'b3: {
		v2 = k;
		v18 = lda_u64(a1, v2);
		v20 = lda_u32(add64(a1, splat64(36u64 as u64)), v2);
		v21 = mul_r(splat(4u32 as u32), a2);
		v25 = lda_u32(add64(v18, cat_w(add_r(v20, v21), R([vdupq_n_u32(0); 2]))), v2);
		v27 = lda_u32(add64(a0, splat64(200u64 as u64)), v2);
		v28 = (words2(v27)[first(&v2) & 7] as u32);
		v29 = ic10035432cca4aef(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v2, a0, v28, v25);
		v30 = lda_u64(a1, v2);
		v32 = lda_u32(add64(a1, splat64(40u64 as u64)), v2);
		v36 = lda_u32(add64(v30, cat_w(add_r(v32, v21), R([vdupq_n_u32(0); 2]))), v2);
		v37 = cne_r(v36, splat(1u32 as u32));
		v40 = and_r(v37, ceq_r(v29, splat(4294967295u32 as u32)));
		v41 = and_r(v2, v40);
		v42 = any(&v41);
		if v42 {
			v44 = lda_u64(a1, v41);
			{ let a = l64(add64(v44, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(2u32 as u32)); let b = bits(&v41); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b3;
		} else {
			break 'b3;
		}
	}
	'b6: {
		v49 = ceq_r(v37, R([vdupq_n_u32(0); 2]));
		v52 = and_r(v49, cne_r(v29, splat(4294967295u32 as u32)));
		v53 = and_r(v2, v52);
		v54 = any(&v53);
		if v54 {
			v56 = lda_u64(a1, v53);
			{ let a = l64(add64(v56, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(3u32 as u32)); let b = bits(&v53); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b6;
		} else {
			break 'b6;
		}
	}
	'b9: {
		v61 = v49;
		v62 = and_r(v2, v61);
		v64 = lda_u64(add64(a0, splat64(176u64 as u64)), v62);
		v66 = and_r(v49, ne64(v64, splat64(0u64 as u64)));
		v67 = v66;
		v68 = and_r(v2, v67);
		v70 = lda_u64(add64(a0, splat64(184u64 as u64)), v68);
		v72 = lda_u32(add64(v70, splat64(8u64 as u64)), v68);
		v74 = and_r(v66, cne_r(v72, splat(0u32 as u32)));
		v75 = v74;
		v76 = and_r(v2, v75);
		v77 = any(&v76);
		if v77 {
			v79 = idc7091e3bba14628(Cx { fp: cx.fp.wrapping_add(10240), ..cx }, v76, a0, a1, a2);
			v81 = bsl_r(v76, ceq_r(v79, R([vdupq_n_u32(0); 2])), v74);
			v84 = v81;
			break 'b9;
		} else {
			v84 = v74;
			break 'b9;
		}
	}
	'b12: {
		v85 = v84;
		v86 = and_r(v2, v85);
		v87 = any(&v86);
		if v87 {
			v89 = lda_u64(a1, v86);
			{ let a = l64(add64(v89, splat64(8u64 as u64))); let xs = words2(splat(0u32 as u32)); let ys = words2(splat(4u32 as u32)); let b = bits(&v86); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
			break 'b12;
		} else {
			break 'b12;
		}
	}
	v94 = lda_u64(a1, v2);
	v96 = lda_u32(add64(a1, splat64(44u64 as u64)), v2);
	v99 = add64(v94, cat_w(add_r(v96, v21), R([vdupq_n_u32(0); 2])));
	v100 = v37;
	v101 = bic_r(v2, v100);
	sta_u32(v99, v2, bsl_r(v101, splat(4294967295u32 as u32), v29));
	return ;
}

/// `text_same`, called.
pub(super) unsafe fn if8dd6339a5d1a6b5(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v9: bool;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v13: R<4>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v19: R<4>;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v25: R<4>;
	let mut v28: R<4>;
	let mut v31: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	v1 = k;
	v4 = R([vdupq_n_u32(0); 2]);
	v9 = false;
	v10 = fla((cx.fp as u64).wrapping_add(1536), 40);
	v11 = fla((cx.fp as u64).wrapping_add(8448), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a0), &v1, 24);
	v13 = fla((cx.fp as u64).wrapping_add(8472), 40);
	v15 = lda_u32(add64(a0, splat64(8u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v15, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v17 = fla((cx.fp as u64).wrapping_add(8476), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v19 = fla((cx.fp as u64).wrapping_add(8480), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v21 = fla((cx.fp as u64).wrapping_add(8484), 40);
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	v23 = fla((cx.fp as u64).wrapping_add(9728), 40);
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v25 = fla((cx.fp as u64).wrapping_add(2816), 40);
	cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(1536), (cx.fp as u64).wrapping_add(2816), &v1, 40);
	v28 = fla((cx.fp as u64).wrapping_add(4096), 40);
	cpy(at((cx.fp as u64).wrapping_add(8448), iota(0), 40), l64(a1), &v1, 24);
	v31 = lda_u32(add64(a1, splat64(8u64 as u64)), v1);
	{ let i = words2(iota(0)); stj_u32(v1, v31, |j| (((cx.fp as u64).wrapping_add(8472)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8476)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8480)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	{ let i = words2(iota(0)); stj_u32(v1, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(8484)).wrapping_add(i[j] as u64 * 40)) as *mut u8); }
	cpyb((cx.fp as u64).wrapping_add(9728), (cx.fp as u64).wrapping_add(8448), &v1, 40);
	v37 = fla((cx.fp as u64).wrapping_add(5376), 40);
	cpyb((cx.fp as u64).wrapping_add(5376), (cx.fp as u64).wrapping_add(9728), &v1, 40);
	cpyb((cx.fp as u64).wrapping_add(4096), (cx.fp as u64).wrapping_add(5376), &v1, 40);
	(v41, v42, v43) = (v1, splat(if v9 { u32::MAX } else { 0 }), v4);
	'l1: loop {
		v44 = i88523af0542ea7d8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v10);
		v45 = i88523af0542ea7d8(Cx { fp: cx.fp.wrapping_add(7680), ..cx }, v41, v28);
		v47 = cne_r(v44, v45);
		v48 = and_r(v41, v47);
		v49 = bsl_r(v48, splat(if false { u32::MAX } else { 0 }), v42);
		v50 = orr_r(v43, v48);
		v51 = bic_r(v41, v50);
		v53 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v44.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v54 = and_r(v51, v53);
		v56 = bsl_r(v54, ceq_r(v44, splat((-1i64 as i32) as u32)), v49);
		v57 = orr_r(v50, v54);
		v58 = bic_r(v41, v57);
		v59 = any(&v58);
		if v59 {
			(v41, v42, v43) = (v58, v56, v57);
			continue 'l1;
		} else {
			return v56;
		}
	}
}

/// `fx_own`, called.
pub(super) unsafe fn if8fc57d5d928fb98(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v9: u32;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: u64;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	'b5: {
		v0 = k;
		v9 = 0u32;
		v10 = (l64(a0)[first(&v0) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v0, v12);
		v14 = (l64(a1)[first(&v0) & 7] as u64);
		v16 = eq64(a1, splat64(v14 as u64));
		v17 = bic_r(v0, v16);
		v18 = orr_r(v13, v17);
		v19 = any(&v18);
		if v19 {
			'b6: {
				v27 = lda_u32(add64(a0, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), a2), splat(4u32 as u32)))), R([vdupq_n_u32(0); 2]))), v0);
				v28 = cne_r(v27, splat(4294967295u32 as u32));
				v29 = v28;
				v30 = and_r(v0, v29);
				v31 = R(core::array::from_fn(|r| vshlq_u32(v27.0[r], vdupq_n_s32(-3))));
				v33 = lda_u32(add64(a1, splat64(28u64 as u64)), v30);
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
			v41 = i9b8910276b3dc34b(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v0, v10, v14, a2);
			v43 = v41;
			break 'b5;
		}
	}
	return v43;
}

/// `wv_rhead`, called.
pub(super) unsafe fn if9098d59953020ce(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: i32) -> u32 {
	let mut v0: R<2>;
	let mut v15: u64;
	let mut v16: u32;
	let mut v22: u32;
	let mut v30: u32;
	let mut v39: u32;
	let mut v32: u64;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u32;
	let mut v37: bool;
	let mut v46: bool;
	let mut v42: u64;
	let mut v43: u32;
	let mut v44: bool;
	let mut v54: u32;
	let mut v56: u32;
	'b3: {
		v0 = k;
		v15 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v16 = 8u32.wrapping_mul(a1);
		v22 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v22 != 4294967295u32)) {
			v30 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(2u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v39 = v30;
			break 'b3;
		} else {
			'b6: {
				v32 = a0.wrapping_add(208u64);
				v33 = (cx.fp as u64).wrapping_add(9728);
				core::ptr::copy((v32 as u64) as *const u8, (v33 as u64) as *mut u8, 48);
				v35 = (cx.fp as u64).wrapping_add(9760);
				v36 = (((v35 as u64)) as *const u32).read_unaligned();
				v37 = (v36 <= 1u32);
				if v37 {
					v46 = v37;
					break 'b6;
				} else {
					v42 = (cx.fp as u64).wrapping_add(9764);
					v43 = (((v42 as u64)) as *const u32).read_unaligned();
					v44 = (v43 == 2u32);
					v46 = v44;
					break 'b6;
				}
			}
			if ((!v46)) {
				v54 = (((v15.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v16.wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v39 = v54;
				break 'b3;
			} else {
				v56 = ia02a34facaadfa56(Cx { fp: cx.fp.wrapping_add(9728), ..cx }, v0, v15, a1, a2, a3);
				v39 = v56;
				break 'b3;
			}
		}
	}
	return v39;
}

/// `delta_group_scan`, called.
pub(super) unsafe fn if91e1384070b6891(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: u32, a3: R<2>, a4: u32, a5: u64) -> R<2> {
	let mut v0: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v32: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<4>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<4>;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v30: bool;
	let mut v36: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v46: u32;
	'b4: {
		v0 = k;
		if ((0u32 < a2)) {
			(v11, v12) = (0u32, splat(0u32 as u32));
			'l3: loop {
				'b7: {
					v13 = add_r(splat(v11 as u32), a3);
					v15 = clt_r(v13, splat(a2 as u32));
					v16 = and_r(v0, v15);
					v17 = bic_r(v0, v15);
					v19 = add_r(splat(a1 as u32), mul_r(splat(4u32 as u32), v13));
					v21 = add64(splat64(a0 as u64), cat_w(v19, R([vdupq_n_u32(0); 2])));
					v22 = ld_u32(base_on(&v16, 0u64.wrapping_add((a0 as u64))), ix_on(v16, v19), 1);
					v23 = bsl_r(v17, splat(0u32 as u32), v22);
					v24 = fla((cx.fp as u64).wrapping_add(2560), 8);
					v25 = fla((cx.fp as u64).wrapping_add(2816), 8);
					ib5e14868b376fb4b(Cx { fp: cx.fp.wrapping_add(3584), ..cx }, v0, v23, a3, a4, a5);
					v27 = fla((cx.fp as u64).wrapping_add(6656), 8);
					cpyb((cx.fp as u64).wrapping_add(2816), (cx.fp as u64).wrapping_add(6656), &v0, 8);
					cpyb((cx.fp as u64).wrapping_add(2560), (cx.fp as u64).wrapping_add(2816), &v0, 8);
					v30 = any(&v16);
					if v30 {
						v36 = ld_u32(((cx.fp as u64).wrapping_add(2560)) as *const u8, iota(0), 8);
						{ let i = words2(v19); stj_u32(v16, add_r(v12, v36), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
						break 'b7;
					} else {
						break 'b7;
					}
				}
				v41 = fla((cx.fp as u64).wrapping_add(2564), 8);
				v42 = ld_u32(((cx.fp as u64).wrapping_add(2564)) as *const u8, iota(0), 8);
				v43 = add_r(v12, v42);
				v44 = any(&v0);
				if v44 {
					v46 = v11.wrapping_add(a4);
					if v44 {
						if ((v46 < a2)) {
							(v11, v12) = (v46, v43);
							continue 'l3;
						} else {
							v32 = v43;
							break 'b4;
						}
					} else {
						v32 = v43;
						break 'b4;
					}
				} else {
					v32 = v43;
					break 'b4;
				}
			}
		} else {
			v32 = splat(0u32 as u32);
			break 'b4;
		}
	}
	return v32;
}

/// `rel_create`, called.
pub(super) unsafe fn if9d36e97d35f37e6(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u32, a3: R<4>, a4: u32, a5: u32, a6: u32) -> R<2> {
	let mut v2: R<2>;
	let mut v25: u32;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: u64;
	let mut v37: R<2>;
	let mut v58: u32;
	let mut v45: R<2>;
	let mut v49: R<2>;
	let mut v55: R<4>;
	let mut v56: bool;
	let mut v39: u32;
	let mut v40: R<2>;
	let mut v77: u32;
	let mut v64: u32;
	let mut v80: R<2>;
	let mut v82: R<4>;
	let mut v69: u32;
	let mut v86: u32;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: u32;
	let mut v94: R<2>;
	let mut v98: R<2>;
	'b5: {
		v2 = k;
		v25 = 256u32.wrapping_add(a4.wrapping_add(1u32).wrapping_mul(776u32));
		v26 = i1af5e04cfe98e00b(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v2, a1, a2, v25, 64u32);
		v28 = ceq_r(v26, splat(4294967295u32 as u32));
		v29 = and_r(v2, v28);
		v30 = bic_r(v2, v29);
		v31 = any(&v30);
		if v31 {
			'b8: {
				v33 = (cx.fp as u64).wrapping_add(2304);
				(((v33 as u64)) as *mut u32).write_unaligned(0u32);
				if v31 {
					v58 = (((v33 as u64)) as *const u32).read_unaligned();
					if ((v58 < v25)) {
						'l9: loop {
							v39 = (((v33 as u64)) as *const u32).read_unaligned();
							v40 = add_r(v26, splat(v39 as u32));
							{ let i = words2(v40); stj_u64(v30, splat64(0u64 as u64), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
							if v31 {
								v64 = (((v33 as u64)) as *const u32).read_unaligned();
								(((v33 as u64)) as *mut u32).write_unaligned(v64.wrapping_add(8u32));
								if v31 {
									v69 = (((v33 as u64)) as *const u32).read_unaligned();
									if ((v69 < v25)) {
										continue 'l9;
									} else {
										break 'b8;
									}
								} else {
									break 'b8;
								}
							} else {
								break 'b8;
							}
						}
					} else {
						break 'b8;
					}
				} else {
					break 'b8;
				}
			}
			'b14: {
				v45 = add_r(v26, splat(0u32 as u32));
				{ let i = words2(v45); stj_u32(v30, splat(a4 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v49 = add_r(v26, splat(208u32 as u32));
				{ let i = words2(v49); stj_u32(v30, splat(4294967295u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v55 = add64(add64(splat64(a0 as u64), cat_w(v26, R([vdupq_n_u32(0); 2]))), splat64(16u64 as u64));
				v56 = (a5 == 4294967295u32);
				if v56 {
					v77 = 0u32;
					break 'b14;
				} else {
					v77 = a5;
					break 'b14;
				}
			}
			'b21: {
				{ let i = words2(v26); stj_u16(v30, splat(((v77 as u16)) as u32), |j| ((0u64.wrapping_add((a0 as u64)).wrapping_add(16u64)).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v80 = add_r(v26, splat(32u32 as u32));
				v82 = add64(splat64(a0 as u64), cat_w(v80, R([vdupq_n_u32(0); 2])));
				if v56 {
					v86 = 0u32;
					break 'b21;
				} else {
					v86 = 1u32;
					break 'b21;
				}
			}
			{ let i = words2(v80); stj_u32(v30, splat(v86 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
			v88 = add_r(v26, splat(40u32 as u32));
			v89 = add_r(v26, splat(256u32 as u32));
			v90 = i0eef6a9b760dde19(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a6);
			i5ca2c321ebeda21d(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v88, v89, a3, a4, v90);
			core::ptr::write_bytes((v33 as u64) as *mut u8, 0, 4);
			(((v33 as u64)) as *mut u32).write_unaligned(4u32);
			v94 = add_r(v26, splat(72u32 as u32));
			i5433e02c68075488(Cx { fp: cx.fp.wrapping_add(3072), ..cx }, v30, a0, v94, add_r(v89, splat(a4.wrapping_mul(776u32) as u32)), v33, 1u32, 6u32);
			v98 = bsl_r(v30, v26, splat(4294967295u32 as u32));
			v37 = v98;
			break 'b5;
		} else {
			v37 = splat(4294967295u32 as u32);
			break 'b5;
		}
	}
	return v37;
}

/// `merge_count_inner`, called.
pub(super) unsafe fn ifa14d292bc341fb8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
	let mut v6: R<2>;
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
	let mut v79: u32;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v85: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v105: R<2>;
	let mut v102: u32;
	let mut v103: bool;
	let mut v96: u32;
	let mut v97: bool;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v109: u32;
	let mut v118: R<2>;
	let mut v114: u32;
	let mut v116: R<2>;
	let mut v122: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v128: R<4>;
	let mut v129: u64;
	let mut v130: u32;
	let mut v131: u64;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u32;
	let mut v144: u32;
	let mut v119: R<2>;
	let mut v147: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<4>;
	let mut v159: R<4>;
	let mut v160: R<2>;
	let mut v165: R<2>;
	let mut v166: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v171: u32;
	let mut v172: u32;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v177: u32;
	let mut v178: u32;
	let mut v179: bool;
	let mut v182: u32;
	let mut v190: R<4>;
	let mut v191: u64;
	let mut v192: R<4>;
	let mut v193: R<2>;
	let mut v194: u32;
	let mut v195: u32;
	let mut v200: R<4>;
	let mut v201: u64;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v204: u32;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (cx.fp as u64).wrapping_add(8704);
	v54 = (cx.fp as u64).wrapping_add(14336);
	ib020d43a798c8abd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v56 = (cx.fp as u64).wrapping_add(57344);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a5, a3, a29);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v63 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, a5, a3, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v79 = a29.wrapping_sub(v63);
			v81 = ceq_r(a30, splat(0u32 as u32));
			v82 = and_r(v6, v81);
			v83 = any(&v82);
			if v83 {
				'b8: {
					v85 = a27.wrapping_add(0u64);
					v90 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v91 = (v79 >= v90);
					if v91 {
						v105 = splat(if v91 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v102 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v103 = (v102 != 0u32);
							if v103 {
								v118 = splat(if v103 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v114 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v116 = bsl_r(v82, splat(if ((v114 != 0u32)) { u32::MAX } else { 0 }), splat(if v103 { u32::MAX } else { 0 }));
								v118 = v116;
								break 'b13;
							}
						}
						v119 = bsl_r(v82, v118, splat(if v91 { u32::MAX } else { 0 }));
						v105 = v119;
						break 'b8;
					}
				}
				v106 = v105;
				v107 = bic_r(v82, v106);
				v109 = (words2(bsl_r(v107, splat(0u32 as u32), splat(1u32 as u32)))[first(&v82) & 7] as u32);
				(((v85 as u64)) as *mut u32).write_unaligned(v109);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v96 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v97 = (v96 != 0u32);
		if v97 {
			return ;
		} else {
			v122 = fla((cx.fp as u64).wrapping_add(20992), 208);
			v123 = fla((cx.fp as u64).wrapping_add(27648), 208);
			i3c31f9e0ff724fbb(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v53, v67, v70, false);
			v125 = fla((cx.fp as u64).wrapping_add(59904), 208);
			cpyb((cx.fp as u64).wrapping_add(27648), (cx.fp as u64).wrapping_add(59904), &v6, 208);
			cpyb((cx.fp as u64).wrapping_add(20992), (cx.fp as u64).wrapping_add(27648), &v6, 208);
			v128 = fla((cx.fp as u64).wrapping_add(34304), 64);
			v129 = v67.wrapping_add(4u64);
			v130 = (((v129 as u64)) as *const u32).read_unaligned();
			v131 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v53, v130);
			v132 = fla((cx.fp as u64).wrapping_add(21196), 208);
			v133 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
			v134 = fla((cx.fp as u64).wrapping_add(36352), 64);
			if3cbcdcb9b45c477(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v131, v133);
			v136 = fla((cx.fp as u64).wrapping_add(43520), 64);
			cpyb((cx.fp as u64).wrapping_add(36352), (cx.fp as u64).wrapping_add(43520), &v6, 64);
			cpyb((cx.fp as u64).wrapping_add(34304), (cx.fp as u64).wrapping_add(36352), &v6, 64);
			v139 = (((v129 as u64)) as *const u32).read_unaligned();
			v140 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, v53, v139);
			(v142, v143, v144) = (0u32, 0u32, 0u32);
			'l14: loop {
				'b19: {
					v147 = add_r(splat(v79.wrapping_mul(64u32).wrapping_add(v142) as u32), a30);
					v149 = clt_r(add_r(splat(v142 as u32), a30), splat(64u32 as u32));
					v150 = v149;
					v151 = and_r(v6, v150);
					v152 = ld_u32(((cx.fp as u64).wrapping_add(21196)) as *const u8, iota(0), 208);
					v155 = and_r(v149, clt_r(v147, v152));
					v156 = and_r(v6, v155);
					v157 = bic_r(v6, v155);
					v158 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v159 = fla((cx.fp as u64).wrapping_add(34328), 64);
					v160 = ld_u32(((cx.fp as u64).wrapping_add(34328)) as *const u8, iota(0), 64);
					v165 = lda_u32(add64(v158, cat_w(add_r(v160, mul_r(splat(4u32 as u32), v147)), R([vdupq_n_u32(0); 2]))), v156);
					v166 = bsl_r(v157, splat((0i64 as i32) as u32), v165);
					v168 = cne_r(v166, splat((0i64 as i32) as u32));
					v169 = bic_r(v6, v168);
					v171 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, bsl_r(v169, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v172 = v143.wrapping_add(v171);
					v174 = R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v166.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
					v175 = bic_r(v6, v174);
					v177 = ie4b0f20b3f779698(Cx { fp: cx.fp.wrapping_add(40448), ..cx }, v6, bsl_r(v175, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
					v178 = v144.wrapping_add(v177);
					v179 = any(&v6);
					if v179 {
						v182 = v142.wrapping_add(a31);
						if v179 {
							if ((v182 < 64u32)) {
								(v142, v143, v144) = (v182, v172, v178);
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
				if v83 {
					v190 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v191 = (((cx.fp as u64).wrapping_add(34304).wrapping_add(first(&v82) as u64 * 64)) as *const u64).read_unaligned();
					v192 = fla((cx.fp as u64).wrapping_add(34332), 64);
					v193 = ld_u32(((cx.fp as u64).wrapping_add(34332)) as *const u8, iota(0), 64);
					v194 = (((cx.fp as u64).wrapping_add(34332).wrapping_add(first(&v82) as u64 * 64)) as *const u32).read_unaligned();
					v195 = 4u32.wrapping_mul(v79);
					(((v191.wrapping_add(((v194.wrapping_add(v195) as u64))) as u64)) as *mut u32).write_unaligned(v172);
					v200 = ld_u64(((cx.fp as u64).wrapping_add(34304)) as *const u8, iota(0), 64);
					v201 = (((cx.fp as u64).wrapping_add(34304).wrapping_add(first(&v82) as u64 * 64)) as *const u64).read_unaligned();
					v202 = fla((cx.fp as u64).wrapping_add(34336), 64);
					v203 = ld_u32(((cx.fp as u64).wrapping_add(34336)) as *const u8, iota(0), 64);
					v204 = (((cx.fp as u64).wrapping_add(34336).wrapping_add(first(&v82) as u64 * 64)) as *const u32).read_unaligned();
					(((v201.wrapping_add(((v204.wrapping_add(v195) as u64))) as u64)) as *mut u32).write_unaligned(v178);
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `sk_few_remove`, called.
pub(super) unsafe fn ifa15a38a766fdbe6(cx: Cx, k: R<2>, a0: u64, a1: R<4>, a2: i64) -> R<4> {
	let mut v3: R<2>;
	let mut v8: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v16: u64;
	let mut v19: R<2>;
	let mut v20: u32;
	let mut v21: R<2>;
	let mut v22: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: i64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v38: R<2>;
	let mut v44: u64;
	let mut v45: i64;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: i64;
	let mut v74: u32;
	let mut v64: i64;
	let mut v65: i64;
	let mut v68: i64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v70: i64;
	let mut v71: R<4>;
	let mut v72: R<2>;
	'b4: {
		v3 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v13 = 0i64;
		v15 = a0.wrapping_add(16u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((0u64 < v16)) {
			(v19, v20, v21, v22) = (v3, 0u32, v8, splat64(v13 as u64));
			'l3: loop {
				'b9: {
					v23 = a0.wrapping_add(1360u64);
					v26 = v23.wrapping_add((((v20 as u64)).wrapping_mul(16u64)));
					v28 = (((base_on(&v19, (v26.wrapping_add(0u64) as u64)) as u64)) as *const i64).read_unaligned();
					v30 = ne64(splat64(v28 as u64), a1);
					v31 = and_r(v19, v30);
					v32 = bic_r(v19, v31);
					v33 = bic_r(v32, v21);
					v34 = any(&v33);
					if v34 {
						v44 = v26.wrapping_add(8u64);
						v45 = (((v44 as u64)) as *const i64).read_unaligned();
						if ((v45 <= (0i64 as i64))) {
							v55 = bsl_w(v33, splat64((((-1i64 as i32) as i64)) as u64), v22);
							v56 = orr_r(v21, v33);
							(v49, v50) = (v56, v55);
							break 'b9;
						} else {
							if v34 {
								'b18: {
									v59 = (((v44 as u64)) as *const i64).read_unaligned();
									if ((v59.wrapping_sub(a2) > (0i64 as i64))) {
										v64 = (((v44 as u64)) as *const i64).read_unaligned();
										v65 = v64.wrapping_sub(a2);
										v68 = v65;
										break 'b18;
									} else {
										v68 = (0i64 as i64);
										break 'b18;
									}
								}
								(((v44 as u64)) as *mut i64).write_unaligned(v68);
								v70 = (((v44 as u64)) as *const i64).read_unaligned();
								v71 = bsl_w(v33, splat64(v70 as u64), v22);
								v72 = orr_r(v21, v33);
								(v49, v50) = (v72, v71);
								break 'b9;
							} else {
								(v49, v50) = (v21, v22);
								break 'b9;
							}
						}
					} else {
						(v49, v50) = (v21, v22);
						break 'b9;
					}
				}
				v51 = bic_r(v19, v49);
				v52 = any(&v51);
				if v52 {
					v74 = v20.wrapping_add(1u32);
					if v52 {
						v77 = (v74 as u64);
						v78 = (((v15 as u64)) as *const u64).read_unaligned();
						if ((v77 < v78)) {
							(v19, v20, v21, v22) = (v51, v74, v49, v50);
							continue 'l3;
						} else {
							(v36, v37) = (v49, v50);
							break 'b4;
						}
					} else {
						(v36, v37) = (v49, v50);
						break 'b4;
					}
				} else {
					(v36, v37) = (v49, v50);
					break 'b4;
				}
			}
		} else {
			(v36, v37) = (v8, splat64(v13 as u64));
			break 'b4;
		}
	}
	v38 = bic_r(v3, v36);
	return bsl_w(v38, splat64((((-1i64 as i32) as i64)) as u64), v37);
}

