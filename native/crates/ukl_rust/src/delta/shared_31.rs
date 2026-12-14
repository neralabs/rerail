//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `k0_pass_docs_items`'s chunk of every lane.
pub(super) unsafe fn i55bd16876f8cacd9(cx: Cx) {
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
	ife6dbd37fb177a72(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `order_passes_again_inner`, called.
pub(super) unsafe extern "C" fn i55cd8021d2570b00(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27_0: uint32x4_t, a27_1: uint32x4_t) {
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
	let mut v5: R<2>;
	let mut v35: R<2>;
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v68: u32;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v82: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v97: R<2>;
	let mut v94: u32;
	let mut v95: bool;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v108: R<2>;
	let mut v104: u32;
	let mut v106: R<2>;
	let mut v114: R<2>;
	let mut v109: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: bool;
	let mut v122: u64;
	let mut v125: u64;
	let mut v126: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u32;
	let mut v135: u32;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v139: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v142: u32;
	let mut v143: bool;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v151: u32;
	let mut v170: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v164: u32;
	let mut v167: u32;
	v5 = k;
	v35 = R([vdupq_n_u32(0); 2]);
	v45 = 0u32;
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7680);
	v54 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v5[0], v5[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7680), 176);
	v58 = (l64(v57)[first(&v5) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v61 = cne_r(a27, splat(0u32 as u32));
	v62 = and_r(v5, v61);
	v63 = bic_r(v5, v62);
	v64 = any(&v63);
	if v64 {
		'b7: {
			if v64 {
				if ((0u32 < v47)) {
					(v68, v69, v70) = (0u32, splat(v45 as u32), splat(v45 as u32));
					'l8: loop {
						'b13: {
							v76 = ((v68.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v77 = a4.wrapping_add(v76);
							v78 = a5.wrapping_add(v76);
							v82 = v77.wrapping_add((((32u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
							v83 = (((v82 as u64)) as *const u32).read_unaligned();
							v84 = (v83 == 0u32);
							if v84 {
								v97 = splat(if v84 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								'b18: {
									v94 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v95 = (v94 != 0u32);
									if v95 {
										v108 = splat(if v95 { u32::MAX } else { 0 });
										break 'b18;
									} else {
										v104 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v106 = bsl_r(v63, splat(if ((v104 != 0u32)) { u32::MAX } else { 0 }), splat(if v95 { u32::MAX } else { 0 }));
										v108 = v106;
										break 'b18;
									}
								}
								v109 = bsl_r(v63, v108, splat(if v84 { u32::MAX } else { 0 }));
								v97 = v109;
								break 'b13;
							}
						}
						'b19: {
							v98 = v97;
							v99 = and_r(v63, v98);
							v100 = any(&v99);
							if v100 {
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v99[0], v99[1], v77, 0u32);
								v114 = v99;
								break 'b19;
							} else {
								v114 = v35;
								break 'b19;
							}
						}
						'b24: {
							v115 = bic_r(v63, v114);
							v116 = bic_r(v115, v62);
							v117 = any(&v116);
							if v117 {
								'b25: {
									v122 = a1.wrapping_add((((v68.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
									v125 = a2.wrapping_add(((v68.wrapping_mul(v52) as u64)));
									v126 = (fp as u64).wrapping_add(20480);
									core::ptr::copy((v53 as u64) as *const u8, (v126 as u64) as *mut u8, 176);
									v128 = (fp as u64).wrapping_add(32512);
									v129 = (fp as u64).wrapping_add(52224);
									ifebb35423bcc784c(cx, fp.wrapping_add(37888), v116[0], v116[1], v126, v122, v125, v128.wrapping_sub(v129));
									v133 = (((v128.wrapping_add(108u64) as u64)) as *const u32).read_unaligned();
									v135 = (((v128.wrapping_add(128u64) as u64)) as *const u32).read_unaligned();
									v136 = bsl_r(v116, splat(v133 as u32), v69);
									v137 = bsl_r(v116, splat(v135 as u32), v70);
									v139 = (((v122.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
									v140 = ifb64803d849ff25c(cx, fp.wrapping_add(37888), v116[0], v116[1], v126, v139);
									v141 = v135;
									v142 = v133;
									v143 = i90ff884150ceea2a(cx, fp.wrapping_add(37888), v116[0], v116[1], v140, v141, v142);
									if v143 {
										v151 = 1u32;
										break 'b25;
									} else {
										v151 = 0u32;
										break 'b25;
									}
								}
								'b32: {
									(((v82 as u64)) as *mut u32).write_unaligned(v151);
									if v143 {
										v157 = v77.wrapping_add((((160u32.wrapping_add(v48) as u64)).wrapping_mul(4u64)));
										v158 = (((v157 as u64)) as *const u32).read_unaligned();
										(((v157 as u64)) as *mut u32).write_unaligned(v158.wrapping_add(1u32));
										break 'b32;
									} else {
										break 'b32;
									}
								}
								'b37: {
									if v143 {
										v164 = i945d195de981c59e(cx, fp.wrapping_add(20480), v116[0], v116[1], v53, v122, v125, v77, v78);
										v167 = v164;
										break 'b37;
									} else {
										v167 = 0u32;
										break 'b37;
									}
								}
								ib3e0811abc375680(cx, fp.wrapping_add(20480), v116[0], v116[1], v77, v167);
								(v146, v147) = (v136, v137);
								break 'b24;
							} else {
								(v146, v147) = (v69, v70);
								break 'b24;
							}
						}
						if v64 {
							v170 = v68.wrapping_add(1u32);
							if v64 {
								if ((v170 < v47)) {
									(v68, v69, v70) = (v170, v146, v147);
									continue 'l8;
								} else {
									break 'b7;
								}
							} else {
								break 'b7;
							}
						} else {
							break 'b7;
						}
					}
				} else {
					break 'b7;
				}
			} else {
				break 'b7;
			}
		}
		if v64 {
			i8c11cfb370a22b5b(cx, fp.wrapping_add(20480), v63[0], v63[1]);
			return ;
		} else {
			return ;
		}
	} else {
		return ;
	}
}

/// `ch_pv_step`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i55e6a0d52f961155(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v12: R<2>;
	let mut v18: u32;
	let mut v26: u32;
	let mut v28: u32;
	let mut v30: u32;
	let mut v31: i64;
	let mut v33: i64;
	let mut v35: u32;
	let mut v41: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v53: R<2>;
	let mut v54: u32;
	let mut v55: bool;
	let mut v63: R<2>;
	let mut v58: u32;
	let mut v65: u32;
	let mut v71: u32;
	let mut v74: i64;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: bool;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v103: bool;
	let mut v106: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v129: R<2>;
	let mut v131: R<4>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	'b5: {
		v3 = k;
		v12 = R([vdupq_n_u32(0); 2]);
		v18 = 0u32;
		v26 = (((a2.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a2.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
		v30 = (((a2.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
		v31 = (((a2 as u64)) as *const i64).read_unaligned();
		v33 = (((a2.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
		v35 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v26 == 2u32)) {
			v41 = (((a1.wrapping_add(((v28.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
			if ((v41 != 0u32)) {
				if ((v30 != 1u32)) {
					if ((a3 == 0u32)) {
						(v51, v52, v53, v54) = (v12, 4294967294u32, v3, a3);
						break 'b5;
					} else {
						v58 = a3.wrapping_sub(1u32);
						(v51, v52, v53, v54) = (v3, v18, v12, v58);
						break 'b5;
					}
				} else {
					(v51, v52, v53, v54) = (v3, v18, v12, a3);
					break 'b5;
				}
			} else {
				(v51, v52, v53, v54) = (v3, v18, v12, a3);
				break 'b5;
			}
		} else {
			(v51, v52, v53, v54) = (v3, v18, v12, a3);
			break 'b5;
		}
	}
	'b14: {
		v55 = any(&v51);
		if v55 {
			if ((v30 == 2u32)) {
				v65 = if any(&v51) { 4294967295u32 } else { v52 };
				v63 = splat(v65 as u32);
				break 'b14;
			} else {
				if v55 {
					v71 = (((a1.wrapping_add(((v28.wrapping_add(44u32) as u64))) as u64)) as *const u32).read_unaligned();
					v74 = ((((v71 & 1008u32)).wrapping_shr(4u32 as u32)) as i64);
					v75 = i99bc863c6ee7d5d2(cx, fp.wrapping_add(10752), v51[0], v51[1], a0, v31, v33, true, (0i64 as i64), (0i64 as i64));
					(v78, v79, v80, v81, v82) = (v51, v75, v53, splat(v54 as u32), splat(v52 as u32));
					'l17: loop {
						'b22: {
							v83 = any(&v78);
							if v83 {
								v91 = cne_r(v79, splat(4294967295u32 as u32));
								v92 = and_r(v78, v91);
								v93 = any(&v92);
								if v93 {
									'b27: {
										v96 = i3be3006262a45565(cx, fp.wrapping_add(10752), v92[0], v92[1], a0, a1, v26, v28, v79[0], v79[1]);
										v97 = ceq_r(v96, R([vdupq_n_u32(0); 2]));
										v98 = v97;
										v99 = bic_r(v92, v98);
										v100 = any(&v99);
										if v100 {
											'b28: {
												v103 = (v30 == 1u32);
												if v103 {
													v123 = i267563597462cdb0(cx, fp.wrapping_add(18432), v99[0], v99[1], a0, v35, v79[0], v79[1], 3u32);
													v125 = bsl_r(v99, eq64(v123, splat64(v74 as u64)), splat(if v103 { u32::MAX } else { 0 }));
													v128 = v125;
													break 'b28;
												} else {
													v128 = splat(if v103 { u32::MAX } else { 0 });
													break 'b28;
												}
											}
											v129 = bsl_r(v99, v128, v97);
											v106 = v129;
											break 'b27;
										} else {
											v106 = v97;
											break 'b27;
										}
									}
									v107 = v106;
									v108 = and_r(v92, v107);
									v109 = bic_r(v92, v108);
									v110 = bic_r(v109, v80);
									v112 = ceq_r(v81, splat(0u32 as u32));
									v113 = and_r(v110, v112);
									v114 = bsl_r(v113, v79, v82);
									v115 = orr_r(v80, v113);
									v116 = bic_r(v110, v108);
									v117 = bic_r(v116, v115);
									v119 = bsl_r(v117, sub_r(v81, splat(1u32 as u32)), v81);
									v120 = bic_r(v92, v115);
									v121 = any(&v120);
									if v121 {
										v131 = i267563597462cdb0(cx, fp.wrapping_add(18432), v120[0], v120[1], a0, v35, v79[0], v79[1], 2u32);
										v132 = i267563597462cdb0(cx, fp.wrapping_add(18432), v120[0], v120[1], a0, v35, v79[0], v79[1], 3u32);
										v133 = i0e15777938cd95f2(cx, fp.wrapping_add(10752), v120[0], v120[1], a0, v31, v33, false, v131[0], v131[1], v131[2], v131[3], v132[0], v132[1], v132[2], v132[3]);
										(v78, v79, v80, v81, v82) = (v120, v133, v115, v119, v114);
										continue 'l17;
									} else {
										(v85, v86) = (v115, v114);
										break 'b22;
									}
								} else {
									(v85, v86) = (v80, v82);
									break 'b22;
								}
							} else {
								(v85, v86) = (v80, v82);
								break 'b22;
							}
						}
						v87 = bic_r(v51, v85);
						v88 = bsl_r(v87, splat(4294967295u32 as u32), v86);
						v63 = v88;
						break 'b14;
					}
				} else {
					v63 = splat(v52 as u32);
					break 'b14;
				}
			}
		} else {
			v63 = splat(v52 as u32);
			break 'b14;
		}
	}
	return v63;
}

/// `layer_entry`, called.
#[inline]
pub(super) unsafe extern "C" fn i55f2b49d0a64fd3f(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v11: i64;
	let mut v13: i32;
	let mut v19: u64;
	v3 = k;
	v8 = (((a0 as u64)) as *const u64).read_unaligned();
	v11 = (((112u32 & ((!7u32)))) as i64);
	v13 = (((v8.wrapping_add(112u64) as u64)) as *const i32).read_unaligned();
	v19 = v8.wrapping_add(((((v11.wrapping_add((((v13 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
	return v19.wrapping_add(((a1.wrapping_mul(120u32) as u64)));
}

/// `merge_stats_inner`, called.
pub(super) unsafe extern "C" fn i55f4d3e83f1d9e8b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u64, a28: u64, a29: u32, a30_0: uint32x4_t, a30_1: uint32x4_t, a31: u32) {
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
	let mut v7: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v71: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: bool;
	let mut v86: u64;
	let mut v91: u32;
	let mut v92: bool;
	let mut v106: R<2>;
	let mut v103: u32;
	let mut v104: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: u32;
	let mut v119: R<2>;
	let mut v115: u32;
	let mut v117: R<2>;
	let mut v123: R<4>;
	let mut v124: u64;
	let mut v125: u64;
	let mut v129: R<2>;
	let mut v130: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v133: u64;
	let mut v134: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v149: u64;
	let mut v152: R<4>;
	let mut v153: R<4>;
	let mut v154: u64;
	let mut v155: u64;
	let mut v120: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(8704);
	v54 = (fp as u64).wrapping_add(72704);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(55808), v7[0], v7[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(8704), 176);
	v58 = (l64(v57)[first(&v7) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(55808), v7[0], v7[1], a29);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(55808), v7[0], v7[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
			v77 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v78 = a4.wrapping_add(v77);
			v79 = a5.wrapping_add(v77);
			v80 = a29.wrapping_sub(v64);
			v82 = ceq_r(a30, splat(0u32 as u32));
			v83 = and_r(v7, v82);
			v84 = any(&v83);
			if v84 {
				'b8: {
					v86 = a27.wrapping_add(0u64);
					v91 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v92 = (v80 >= v91);
					if v92 {
						v106 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v103 = (((v79.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v104 = (v103 != 0u32);
							if v104 {
								v119 = splat(if v104 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v115 = (((v79.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v117 = bsl_r(v83, splat(if ((v115 != 0u32)) { u32::MAX } else { 0 }), splat(if v104 { u32::MAX } else { 0 }));
								v119 = v117;
								break 'b13;
							}
						}
						v120 = bsl_r(v83, v119, splat(if v92 { u32::MAX } else { 0 }));
						v106 = v120;
						break 'b8;
					}
				}
				v107 = v106;
				v108 = bic_r(v83, v107);
				v110 = (words2(bsl_r(v108, splat(0u32 as u32), splat(1u32 as u32)))[first(&v83) & 7] as u32);
				(((v86 as u64)) as *mut u32).write_unaligned(v110);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v97 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v98 = (v97 != 0u32);
		if v98 {
			return ;
		} else {
			v123 = fla((fp as u64).wrapping_add(20992), 216);
			v124 = (fp as u64).wrapping_add(20992);
			v125 = (fp as u64).wrapping_add(75776);
			i767a4e028e321af8(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v68, v71, false, v124.wrapping_sub(v125));
			v129 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v130 = v68.wrapping_add(4u64);
			v131 = (((v130 as u64)) as *const u32).read_unaligned();
			v132 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v131);
			v133 = (fp as u64).wrapping_add(34816);
			v134 = (fp as u64).wrapping_add(58880);
			i7489e3539928ab5c(cx, fp.wrapping_add(55808), v7[0], v7[1], v132, v129[0], v129[1], v133.wrapping_sub(v134));
			v137 = (((v130 as u64)) as *const u32).read_unaligned();
			v138 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v137);
			v140 = (((v68.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v141 = ifb64803d849ff25c(cx, fp.wrapping_add(55808), v7[0], v7[1], v53, v140);
			v142 = fla((fp as u64).wrapping_add(34816), 64);
			v143 = fla((fp as u64).wrapping_add(55808), 64);
			cpyb((fp as u64).wrapping_add(55808), (fp as u64).wrapping_add(34816), &v7, 64);
			v145 = ld_u64(((fp as u64).wrapping_add(55808)) as *const u8, iota(0), 64);
			v147 = lda_u32_o(add64(v145, splat64(4u64 as u64)), v7);
			v148 = (fp as u64).wrapping_add(39168);
			v149 = (fp as u64).wrapping_add(69632);
			{ let c0: R<4> = splat64(v141 as u64); if90de104be2fec94(cx, fp.wrapping_add(55808), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v123[0], v123[1], v123[2], v123[3], v147[0], v147[1], v148.wrapping_sub(v149)) };
			v152 = fla((fp as u64).wrapping_add(39168), 104);
			v153 = fla((fp as u64).wrapping_add(45824), 288);
			v154 = (fp as u64).wrapping_add(45824);
			v155 = (fp as u64).wrapping_add(80896);
			{ let c0: R<4> = splat64(v138 as u64); i40aec12d050855a5(cx, fp.wrapping_add(55808), v7[0], v7[1], v123[0], v123[1], v123[2], v123[3], c0[0], c0[1], c0[2], c0[3], v154.wrapping_sub(v155)) };
			{ let c0: R<4> = splat64(v138 as u64); if3d44810fd886e4c(cx, fp.wrapping_add(55808), v7[0], v7[1], c0[0], c0[1], c0[2], c0[3], v152[0], v152[1], v152[2], v152[3], v153[0], v153[1], v153[2], v153[3], v80, a30[0], a30[1], a31, a28) };
			return ;
		}
	}
}

/// `rel_claim_rows`, called.
pub(super) unsafe extern "C" fn i55f59ecd8f6fafe3(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v4: R<2>;
	let mut v14: R<2>;
	let mut v27: bool;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v40: R<4>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v64: R<2>;
	let mut v67: R<4>;
	let mut v68: R<4>;
	let mut v69: R<4>;
	let mut v71: R<4>;
	let mut v77: R<4>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v61: R<2>;
	let mut v62: bool;
	let mut v98: R<4>;
	let mut v106: R<2>;
	let mut v107: u32;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v200: R<2>;
	let mut v202: R<4>;
	let mut v203: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v110: bool;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v197: R<2>;
	let mut v123: u32;
	let mut v124: R<2>;
	let mut v125: R<2>;
	let mut v128: R<2>;
	let mut v130: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v148: R<2>;
	let mut v149: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<4>;
	let mut v180: R<2>;
	let mut v184: R<4>;
	let mut v186: R<4>;
	let mut v161: R<2>;
	let mut v163: R<2>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v172: u32;
	v4 = k;
	v14 = R([vdupq_n_u32(0); 2]);
	v27 = false;
	v28 = add_r(a3, splat(40u32 as u32));
	v29 = add_r(v28, splat(8u32 as u32));
	v32 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v29), 1);
	v33 = add_r(v28, splat(20u32 as u32));
	v36 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v33), 1);
	v37 = add_r(v28, splat(24u32 as u32));
	v40 = cat_w(and_r(v37, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 2]));
	v43 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v37), 1);
	v47 = lo::<2, 4>(add64(v40, mul64(sx64(v43), splat64((8i64 as i64) as u64))));
	v48 = add_r(v28, splat(12u32 as u32));
	v50 = add64(splat64(a0 as u64), cat_w(v48, R([vdupq_n_u32(0); 2])));
	v51 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v4, v48), 1);
	(v53, v54, v55, v56) = (v4, v51, splat(if v27 { u32::MAX } else { 0 }), v14);
	'l1: loop {
		'b6: {
			v57 = any(&v53);
			if v57 {
				v64 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
				v67 = sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v64, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64));
				v68 = cat_w(v32, R([vdupq_n_u32(0); 2]));
				v69 = shlv64(v67, and_r(lo::<2, 4>(v68), splat(63)));
				v71 = cat_w(and_r(v54, splat(3)), R([vdupq_n_u32(0); 2]));
				v77 = add64(v69, mul64(v71, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v64), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)))));
				v80 = lt64(v77, splat64(((a4 as u64)) as u64));
				v81 = and_r(v53, v80);
				v82 = any(&v81);
				if v82 {
					'b12: {
						v86 = cge_r(v54, splat(96u32 as u32));
						v87 = and_r(v81, v86);
						v88 = bsl_r(v87, splat(if false { u32::MAX } else { 0 }), v55);
						v89 = orr_r(v56, v87);
						v90 = bic_r(v81, v89);
						v91 = any(&v90);
						if v91 {
							v98 = shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v54.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) })), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63)));
							(v106, v107, v108, v109) = (v90, 0u32, v88, v89);
							'l11: loop {
								'b20: {
									v110 = any(&v106);
									if v110 {
										v118 = clt_r(splat(v107 as u32), v36);
										v119 = and_r(v106, v118);
										v120 = any(&v119);
										if v120 {
											'b27: {
												v123 = v107.wrapping_mul(776u32);
												v124 = add_r(v47, splat(v123 as u32));
												v125 = add_r(v124, splat(0u32 as u32));
												v128 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v119, v125), 1);
												v130 = mul64(v98, cat_w(v128, R([vdupq_n_u32(0); 2])));
												v133 = lt64(splat64(((4292870144u32 as u64)) as u64), v130);
												v134 = and_r(v119, v133);
												v135 = bsl_r(v134, splat(if false { u32::MAX } else { 0 }), v108);
												v136 = orr_r(v109, v134);
												v137 = bic_r(v119, v136);
												v138 = any(&v137);
												if v138 {
													v141 = lo::<2, 4>(v130);
													v143 = cge_r(v141, splat(16384u32 as u32));
													v144 = bic_r(v137, v143);
													v146 = { let c0: R<2> = bsl_r(v144, splat(64u32 as u32), splat(16384u32 as u32)); i6b9ce5503a57f0ee(cx, fp.wrapping_add(4608), v137[0], v137[1], a1, a2, v141[0], v141[1], c0[0], c0[1]) };
													v148 = ceq_r(v146, splat(4294967295u32 as u32));
													v149 = and_r(v137, v148);
													v150 = bsl_r(v149, splat(if false { u32::MAX } else { 0 }), v135);
													v151 = orr_r(v136, v149);
													v152 = bic_r(v137, v151);
													v153 = any(&v152);
													if v153 {
														v161 = add_r(v124, splat(8u32 as u32));
														v163 = add_r(v161, mul_r(splat(8u32 as u32), v54));
														v165 = add64(splat64(a0 as u64), cat_w(v163, R([vdupq_n_u32(0); 2])));
														v166 = cat_w(v146, R([vdupq_n_u32(0); 2]));
														{ let i = words2(v163); stj_u64(v152, sub64(v166, cat_w(v124, R([vdupq_n_u32(0); 2]))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
														(v156, v157) = (v151, v150);
														break 'b27;
													} else {
														(v156, v157) = (v151, v150);
														break 'b27;
													}
												} else {
													(v156, v157) = (v136, v135);
													break 'b27;
												}
											}
											v158 = bic_r(v119, v156);
											v159 = any(&v158);
											if v159 {
												v172 = v107.wrapping_add(1u32);
												(v106, v107, v108, v109) = (v158, v172, v157, v156);
												continue 'l11;
											} else {
												(v112, v113) = (v156, v157);
												break 'b20;
											}
										} else {
											(v112, v113) = (v109, v108);
											break 'b20;
										}
									} else {
										(v112, v113) = (v109, v108);
										break 'b20;
									}
								}
								v114 = bic_r(v90, v112);
								v115 = any(&v114);
								if v115 {
									v175 = add_r(v54, splat(1u32 as u32));
									{ let i = words2(v48); stj_u32(v114, v175, |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									v177 = add_r(v28, splat(4u32 as u32));
									v179 = add64(splat64(a0 as u64), cat_w(v177, R([vdupq_n_u32(0); 2])));
									v180 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v175.0[r], vdupq_n_s32(-2)); r += 1; } R(_o) };
									v184 = shlv64(sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(v180, R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), and_r(lo::<2, 4>(v68), splat(63)));
									v186 = cat_w(and_r(v175, splat(3)), R([vdupq_n_u32(0); 2]));
									{ let i = words2(v177); stj_u32(v114, (lo::<2, 4>(add64(v184, mul64(v186, shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(sub_r(add_r(v32, v180), splat(2u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))))))), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
									(v101, v102) = (v112, v113);
									break 'b12;
								} else {
									(v101, v102) = (v112, v113);
									break 'b12;
								}
							}
						} else {
							(v101, v102) = (v89, v88);
							break 'b12;
						}
					}
					v103 = bic_r(v81, v101);
					v104 = any(&v103);
					if v104 {
						v197 = add_r(v54, splat(1u32 as u32));
						(v53, v54, v55, v56) = (v103, v197, v102, v101);
						continue 'l1;
					} else {
						(v59, v60) = (v101, v102);
						break 'b6;
					}
				} else {
					(v59, v60) = (v56, v55);
					break 'b6;
				}
			} else {
				(v59, v60) = (v56, v55);
				break 'b6;
			}
		}
		'b13: {
			v61 = bic_r(v4, v59);
			v62 = any(&v61);
			if v62 {
				v200 = add_r(v28, splat(0u32 as u32));
				v202 = add64(splat64(a0 as u64), cat_w(v200, R([vdupq_n_u32(0); 2])));
				v203 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v61, v200), 1);
				{ let i = words2(v200); stj_u32(v61, add_r(v203, splat(a4 as u32)), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v206 = bsl_r(v61, splat(if true { u32::MAX } else { 0 }), v60);
				v209 = v206;
				break 'b13;
			} else {
				v209 = v60;
				break 'b13;
			}
		}
		return v209;
	}
}

/// `k0_pass_clear_inner`, called.
pub(super) unsafe extern "C" fn i55fdf0fe4dfd2fbc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v14: R<2>;
	let mut v60: u32;
	let mut v62: u32;
	let mut v63: u32;
	let mut v64: u64;
	let mut v65: u64;
	let mut v68: R<4>;
	let mut v69: u64;
	let mut v71: u32;
	let mut v75: u32;
	let mut v79: u64;
	let mut v82: u64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v92: u32;
	let mut v93: bool;
	let mut v100: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v105: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v117: u64;
	let mut v118: u32;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u32;
	let mut v131: u32;
	let mut v133: u32;
	let mut v136: u32;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v142: u64;
	let mut v143: u32;
	let mut v144: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v150: R<2>;
	let mut v156: u32;
	let mut v162: u32;
	let mut v163: u64;
	let mut v165: u32;
	let mut v166: u32;
	let mut v168: u32;
	let mut v170: u32;
	let mut v173: u32;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: bool;
	let mut v179: u64;
	let mut v180: u32;
	let mut v181: u64;
	let mut v182: u32;
	let mut v183: u64;
	let mut v185: u32;
	let mut v187: R<2>;
	let mut v193: u32;
	let mut v199: u32;
	let mut v200: u64;
	let mut v202: u32;
	let mut v203: u32;
	let mut v205: u32;
	let mut v207: u32;
	let mut v210: u32;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v216: u64;
	let mut v217: u32;
	let mut v218: u64;
	let mut v219: u32;
	let mut v220: u64;
	let mut v222: u32;
	let mut v224: R<2>;
	let mut v230: u32;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u32;
	let mut v242: u32;
	let mut v244: u32;
	let mut v247: u32;
	let mut v249: R<2>;
	let mut v250: R<2>;
	let mut v251: bool;
	let mut v253: u64;
	let mut v254: u32;
	let mut v255: u64;
	let mut v256: u32;
	let mut v257: u64;
	let mut v259: u32;
	let mut v261: R<2>;
	let mut v267: u32;
	let mut v273: u32;
	let mut v274: u64;
	let mut v276: u32;
	let mut v277: u32;
	let mut v279: u32;
	let mut v281: u32;
	let mut v284: u32;
	let mut v286: R<2>;
	let mut v287: R<2>;
	let mut v288: bool;
	let mut v290: u64;
	let mut v291: u32;
	let mut v292: u64;
	let mut v293: u32;
	let mut v294: u64;
	let mut v296: u32;
	let mut v298: R<2>;
	let mut v304: u32;
	let mut v310: u32;
	let mut v311: u64;
	let mut v313: u32;
	let mut v314: u32;
	let mut v316: u32;
	let mut v318: u32;
	let mut v321: u32;
	let mut v323: R<2>;
	let mut v324: R<2>;
	let mut v325: bool;
	let mut v327: u64;
	let mut v328: u32;
	let mut v329: u64;
	let mut v330: u32;
	let mut v331: u64;
	let mut v333: u32;
	let mut v335: R<2>;
	let mut v341: u32;
	let mut v347: u32;
	let mut v348: u64;
	let mut v350: u32;
	let mut v351: u32;
	let mut v353: u32;
	let mut v355: u32;
	let mut v358: u32;
	let mut v360: R<2>;
	let mut v361: R<2>;
	let mut v362: bool;
	let mut v364: u64;
	let mut v365: u32;
	let mut v366: u64;
	let mut v367: u32;
	let mut v368: u64;
	let mut v370: u32;
	let mut v372: R<2>;
	let mut v378: u32;
	let mut v384: u32;
	let mut v385: u64;
	let mut v387: u32;
	let mut v388: u32;
	let mut v390: u32;
	let mut v392: u32;
	let mut v395: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v399: bool;
	let mut v401: u64;
	let mut v402: u32;
	let mut v403: u64;
	let mut v404: u32;
	let mut v405: u64;
	let mut v407: u32;
	let mut v409: R<2>;
	let mut v415: u32;
	let mut v421: u32;
	let mut v422: u64;
	let mut v424: u32;
	let mut v425: u32;
	let mut v427: u32;
	let mut v429: u32;
	let mut v432: u32;
	let mut v434: R<2>;
	let mut v435: R<2>;
	let mut v436: bool;
	let mut v438: u64;
	let mut v439: u32;
	let mut v440: u64;
	let mut v441: u32;
	let mut v442: u64;
	let mut v444: u32;
	let mut v446: R<2>;
	v14 = k;
	v60 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v62 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v63 = (((a3 as u64)) as *const u32).read_unaligned();
	v64 = (fp as u64).wrapping_add(7936);
	v65 = (fp as u64).wrapping_add(37376);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(20480), v14[0], v14[1], v64.wrapping_sub(v65));
	v68 = fla((fp as u64).wrapping_add(7936), 176);
	v69 = (l64(v68)[first(&v14) & 7] as u64);
	core::ptr::copy((v69 as u64) as *const u8, (v64 as u64) as *mut u8, 176);
	v71 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v14[0], v14[1], a27);
	if ((v71 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v75 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v14[0], v14[1], v71);
			v79 = a1.wrapping_add((((v71.wrapping_mul(v60) as u64)).wrapping_mul(4u64)));
			v82 = a2.wrapping_add(((v71.wrapping_mul(v62) as u64)));
			v88 = ((v71.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v89 = a4.wrapping_add(v88);
			v90 = a5.wrapping_add(v88);
			v92 = (((v90.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v93 = (v92 != 0u32);
			if v93 {
				v100 = v93;
				break 'b5;
			} else {
				v97 = (((v90.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v98 = (v97 != 0u32);
				v100 = v98;
				break 'b5;
			}
		}
		if v100 {
			return ;
		} else {
			v105 = add_r(splat(a27.wrapping_sub(v75).wrapping_mul(8u32) as u32), a28);
			v110 = (((v89.wrapping_add((((0u32.wrapping_add(v63) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v112 = cge_r(v105, splat(v110 as u32));
			v113 = and_r(v14, v112);
			v114 = bic_r(v14, v113);
			v115 = any(&v114);
			if v115 {
				'b12: {
					v117 = v82.wrapping_add(20u64);
					v118 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v118.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
						v125 = (((v79.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
						v126 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v125);
						v128 = (((v126.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v129 = 320u32.wrapping_add(v128);
						v131 = (((v126.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v133 = v129.wrapping_sub(v131).checked_div(4u32).unwrap_or(0);
						v136 = v133;
						break 'b12;
					} else {
						v136 = 0u32;
						break 'b12;
					}
				}
				'b15: {
					v138 = clt_r(v105, splat(v136 as u32));
					v139 = and_r(v114, v138);
					v140 = any(&v139);
					if v140 {
						v142 = v79.wrapping_add(16u64);
						v143 = (((v142 as u64)) as *const u32).read_unaligned();
						v144 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v64, v143);
						v145 = (((v142 as u64)) as *const u32).read_unaligned();
						v146 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v139[0], v139[1], v64, v145);
						v148 = (((v146.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v150 = add_r(splat(v148 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v144 as u64))) as *mut u8, v150, 1, v139, splat(0u32 as u32));
						break 'b15;
					} else {
						break 'b15;
					}
				}
				'b18: {
					v156 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v156.wrapping_shr(1u32 as u32) & 1u32)) != 0u32)) {
						v162 = (((v79.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
						v163 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v162);
						v165 = (((v163.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v166 = 320u32.wrapping_add(v165);
						v168 = (((v163.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v170 = v166.wrapping_sub(v168).checked_div(4u32).unwrap_or(0);
						v173 = v170;
						break 'b18;
					} else {
						v173 = 0u32;
						break 'b18;
					}
				}
				'b21: {
					v175 = clt_r(v105, splat(v173 as u32));
					v176 = and_r(v114, v175);
					v177 = any(&v176);
					if v177 {
						v179 = v79.wrapping_add(20u64);
						v180 = (((v179 as u64)) as *const u32).read_unaligned();
						v181 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v176[0], v176[1], v64, v180);
						v182 = (((v179 as u64)) as *const u32).read_unaligned();
						v183 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v176[0], v176[1], v64, v182);
						v185 = (((v183.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v187 = add_r(splat(v185 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v181 as u64))) as *mut u8, v187, 1, v176, splat(0u32 as u32));
						break 'b21;
					} else {
						break 'b21;
					}
				}
				'b24: {
					v193 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v193.wrapping_shr(2u32 as u32) & 1u32)) != 0u32)) {
						v199 = (((v79.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
						v200 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v199);
						v202 = (((v200.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v203 = 320u32.wrapping_add(v202);
						v205 = (((v200.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v207 = v203.wrapping_sub(v205).checked_div(4u32).unwrap_or(0);
						v210 = v207;
						break 'b24;
					} else {
						v210 = 0u32;
						break 'b24;
					}
				}
				'b27: {
					v212 = clt_r(v105, splat(v210 as u32));
					v213 = and_r(v114, v212);
					v214 = any(&v213);
					if v214 {
						v216 = v79.wrapping_add(24u64);
						v217 = (((v216 as u64)) as *const u32).read_unaligned();
						v218 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v213[0], v213[1], v64, v217);
						v219 = (((v216 as u64)) as *const u32).read_unaligned();
						v220 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v213[0], v213[1], v64, v219);
						v222 = (((v220.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v224 = add_r(splat(v222 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v218 as u64))) as *mut u8, v224, 1, v213, splat(0u32 as u32));
						break 'b27;
					} else {
						break 'b27;
					}
				}
				'b30: {
					v230 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v230.wrapping_shr(3u32 as u32) & 1u32)) != 0u32)) {
						v236 = (((v79.wrapping_add(28u64) as u64)) as *const u32).read_unaligned();
						v237 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v236);
						v239 = (((v237.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v240 = 320u32.wrapping_add(v239);
						v242 = (((v237.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v244 = v240.wrapping_sub(v242).checked_div(4u32).unwrap_or(0);
						v247 = v244;
						break 'b30;
					} else {
						v247 = 0u32;
						break 'b30;
					}
				}
				'b33: {
					v249 = clt_r(v105, splat(v247 as u32));
					v250 = and_r(v114, v249);
					v251 = any(&v250);
					if v251 {
						v253 = v79.wrapping_add(28u64);
						v254 = (((v253 as u64)) as *const u32).read_unaligned();
						v255 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v250[0], v250[1], v64, v254);
						v256 = (((v253 as u64)) as *const u32).read_unaligned();
						v257 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v250[0], v250[1], v64, v256);
						v259 = (((v257.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v261 = add_r(splat(v259 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v255 as u64))) as *mut u8, v261, 1, v250, splat(0u32 as u32));
						break 'b33;
					} else {
						break 'b33;
					}
				}
				'b36: {
					v267 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v267.wrapping_shr(4u32 as u32) & 1u32)) != 0u32)) {
						v273 = (((v79.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
						v274 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v273);
						v276 = (((v274.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v277 = 320u32.wrapping_add(v276);
						v279 = (((v274.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v281 = v277.wrapping_sub(v279).checked_div(4u32).unwrap_or(0);
						v284 = v281;
						break 'b36;
					} else {
						v284 = 0u32;
						break 'b36;
					}
				}
				'b39: {
					v286 = clt_r(v105, splat(v284 as u32));
					v287 = and_r(v114, v286);
					v288 = any(&v287);
					if v288 {
						v290 = v79.wrapping_add(32u64);
						v291 = (((v290 as u64)) as *const u32).read_unaligned();
						v292 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v287[0], v287[1], v64, v291);
						v293 = (((v290 as u64)) as *const u32).read_unaligned();
						v294 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v287[0], v287[1], v64, v293);
						v296 = (((v294.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v298 = add_r(splat(v296 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v292 as u64))) as *mut u8, v298, 1, v287, splat(0u32 as u32));
						break 'b39;
					} else {
						break 'b39;
					}
				}
				'b42: {
					v304 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v304.wrapping_shr(5u32 as u32) & 1u32)) != 0u32)) {
						v310 = (((v79.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
						v311 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v310);
						v313 = (((v311.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v314 = 320u32.wrapping_add(v313);
						v316 = (((v311.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v318 = v314.wrapping_sub(v316).checked_div(4u32).unwrap_or(0);
						v321 = v318;
						break 'b42;
					} else {
						v321 = 0u32;
						break 'b42;
					}
				}
				'b45: {
					v323 = clt_r(v105, splat(v321 as u32));
					v324 = and_r(v114, v323);
					v325 = any(&v324);
					if v325 {
						v327 = v79.wrapping_add(36u64);
						v328 = (((v327 as u64)) as *const u32).read_unaligned();
						v329 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v324[0], v324[1], v64, v328);
						v330 = (((v327 as u64)) as *const u32).read_unaligned();
						v331 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v324[0], v324[1], v64, v330);
						v333 = (((v331.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v335 = add_r(splat(v333 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v329 as u64))) as *mut u8, v335, 1, v324, splat(0u32 as u32));
						break 'b45;
					} else {
						break 'b45;
					}
				}
				'b48: {
					v341 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v341.wrapping_shr(6u32 as u32) & 1u32)) != 0u32)) {
						v347 = (((v79.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
						v348 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v347);
						v350 = (((v348.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v351 = 320u32.wrapping_add(v350);
						v353 = (((v348.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v355 = v351.wrapping_sub(v353).checked_div(4u32).unwrap_or(0);
						v358 = v355;
						break 'b48;
					} else {
						v358 = 0u32;
						break 'b48;
					}
				}
				'b51: {
					v360 = clt_r(v105, splat(v358 as u32));
					v361 = and_r(v114, v360);
					v362 = any(&v361);
					if v362 {
						v364 = v79.wrapping_add(40u64);
						v365 = (((v364 as u64)) as *const u32).read_unaligned();
						v366 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v361[0], v361[1], v64, v365);
						v367 = (((v364 as u64)) as *const u32).read_unaligned();
						v368 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v361[0], v361[1], v64, v367);
						v370 = (((v368.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v372 = add_r(splat(v370 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v366 as u64))) as *mut u8, v372, 1, v361, splat(0u32 as u32));
						break 'b51;
					} else {
						break 'b51;
					}
				}
				'b54: {
					v378 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v378.wrapping_shr(7u32 as u32) & 1u32)) != 0u32)) {
						v384 = (((v79.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
						v385 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v384);
						v387 = (((v385.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v388 = 320u32.wrapping_add(v387);
						v390 = (((v385.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v392 = v388.wrapping_sub(v390).checked_div(4u32).unwrap_or(0);
						v395 = v392;
						break 'b54;
					} else {
						v395 = 0u32;
						break 'b54;
					}
				}
				'b57: {
					v397 = clt_r(v105, splat(v395 as u32));
					v398 = and_r(v114, v397);
					v399 = any(&v398);
					if v399 {
						v401 = v79.wrapping_add(44u64);
						v402 = (((v401 as u64)) as *const u32).read_unaligned();
						v403 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v398[0], v398[1], v64, v402);
						v404 = (((v401 as u64)) as *const u32).read_unaligned();
						v405 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v398[0], v398[1], v64, v404);
						v407 = (((v405.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v409 = add_r(splat(v407 as u32), mul_r(splat(4u32 as u32), v105));
						stg_u32_o((0u64.wrapping_add((v403 as u64))) as *mut u8, v409, 1, v398, splat(0u32 as u32));
						break 'b57;
					} else {
						break 'b57;
					}
				}
				'b60: {
					v415 = (((v117 as u64)) as *const u32).read_unaligned();
					if ((((v415.wrapping_shr(8u32 as u32) & 1u32)) != 0u32)) {
						v421 = (((v79.wrapping_add(48u64) as u64)) as *const u32).read_unaligned();
						v422 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v114[0], v114[1], v64, v421);
						v424 = (((v422.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v425 = 320u32.wrapping_add(v424);
						v427 = (((v422.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
						v429 = v425.wrapping_sub(v427).checked_div(4u32).unwrap_or(0);
						v432 = v429;
						break 'b60;
					} else {
						v432 = 0u32;
						break 'b60;
					}
				}
				v434 = clt_r(v105, splat(v432 as u32));
				v435 = and_r(v114, v434);
				v436 = any(&v435);
				if v436 {
					v438 = v79.wrapping_add(48u64);
					v439 = (((v438 as u64)) as *const u32).read_unaligned();
					v440 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v435[0], v435[1], v64, v439);
					v441 = (((v438 as u64)) as *const u32).read_unaligned();
					v442 = ifb64803d849ff25c(cx, fp.wrapping_add(20480), v435[0], v435[1], v64, v441);
					v444 = (((v442.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
					v446 = add_r(splat(v444 as u32), mul_r(splat(4u32 as u32), v105));
					stg_u32_o((0u64.wrapping_add((v440 as u64))) as *mut u8, v446, 1, v435, splat(0u32 as u32));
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

/// `clif_tape_start`, called.
pub(super) unsafe extern "C" fn i5634d8f946594d0e(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v17: u32;
	let mut v22: u32;
	let mut v25: R<2>;
	let mut v26: u32;
	let mut v31: u32;
	let mut v36: u32;
	'b7: {
		v0 = k;
		v14 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v14 == 17u32)) {
			v17 = i17325c1e72b3dfec(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1, a2, a3);
			v22 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v17 < v22)) {
				v36 = v17;
				break 'b7;
			} else {
				v36 = v22;
				break 'b7;
			}
		} else {
			v25 = i53f3dc65bdd05768(cx, fp.wrapping_add(3072), v0[0], v0[1], a0, a1, a2, a3);
			v26 = (words2(v25)[first(&v0) & 7] as u32);
			v31 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v26 < v31)) {
				v36 = v26;
				break 'b7;
			} else {
				v36 = v31;
				break 'b7;
			}
		}
	}
	return v36;
}

/// `replace_rows_replace`'s chunk of every lane.
pub(super) unsafe fn i5668486b87310e56(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<2>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	iceba822652b5e355(cx, fp.wrapping_add(8192), v1[0], v1[1], v34, v35, v66, v67[0], v67[1], v68);
	return;
}

/// `drop_parts_clear_items_n`, called.
pub(super) unsafe extern "C" fn i566b6b4d3aff3907(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let k = R([k_0, k_1]);
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v4: R<2>;
	let mut v13: u32;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u32;
	let mut v23: u32;
	let mut v25: u32;
	let mut v27: u32;
	let mut v30: u32;
	let mut v35: u32;
	'b3: {
		v4 = k;
		v13 = (((a2.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
		if ((((v13.wrapping_shr(0u32 as u32) & 1u32)) != 0u32)) {
			v19 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v20 = ifb64803d849ff25c(cx, fp.wrapping_add(8704), v4[0], v4[1], a0, v19);
			v22 = (((v20.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
			v23 = 320u32.wrapping_add(v22);
			v25 = (((v20.wrapping_add(616u64) as u64)) as *const u32).read_unaligned();
			v27 = v23.wrapping_sub(v25).checked_div(4u32).unwrap_or(0);
			v30 = v27;
			break 'b3;
		} else {
			v30 = 0u32;
			break 'b3;
		}
	}
	'b6: {
		if ((v30 > 0u32)) {
			v35 = v30;
			break 'b6;
		} else {
			v35 = 0u32;
			break 'b6;
		}
	}
	return v35;
}

/// `wv_holds_key`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i568c6d6961ced9e8(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v4: R<2>;
	let mut v15: u32;
	let mut v20: i64;
	let mut v22: u64;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: u64;
	let mut v39: u64;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<4>;
	let mut v50: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v70: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v80: R<4>;
	let mut v85: R<4>;
	let mut v87: R<4>;
	let mut v83: R<4>;
	let mut v92: R<4>;
	let mut v97: R<4>;
	let mut v99: R<4>;
	let mut v95: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: bool;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: bool;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v120: R<2>;
	let mut v121: u32;
	let mut v122: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v123: bool;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: bool;
	let mut v125: R<2>;
	let mut v141: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v145: R<4>;
	let mut v149: R<4>;
	let mut v147: R<4>;
	let mut v158: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v155: u32;
	'b5: {
		v4 = k;
		v15 = 0u32;
		v20 = 0i64;
		v22 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v24 = (((a0.wrapping_add(184u64) as u64)) as *const u64).read_unaligned();
		v26 = ceq_r(a4, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			'b6: {
				v31 = add_r(a2, splat(8u32 as u32));
				v34 = ldg_u32_o((0u64.wrapping_add((v22 as u64))) as *const u8, ix_on(v28, v31), 1);
				v35 = sub_r(v34, splat(1u32 as u32));
				v36 = fla((fp as u64).wrapping_add(11264), 384);
				v37 = fla((fp as u64).wrapping_add(23552), 384);
				v38 = (fp as u64).wrapping_add(23552);
				v39 = (fp as u64).wrapping_add(55808);
				iff83f045f382973f(cx, fp.wrapping_add(37376), v28[0], v28[1], a0, a4[0], a4[1], v38.wrapping_sub(v39));
				cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23552), &v28, 384);
				v43 = fla((fp as u64).wrapping_add(11568), 384);
				v45 = clt_r(v35, splat(2u32 as u32));
				v46 = bic_r(v28, v45);
				stj_u32(v28, bsl_r(v46, splat(2u32 as u32), v35), |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 384)) as *mut u8);
				v49 = fla((fp as u64).wrapping_add(11544), 384);
				v50 = i72956fcfd1d38e18(cx, fp.wrapping_add(37376), v28[0], v28[1], v24, a3[0], a3[1], 0u32);
				v51 = cat_w(v50, R([vdupq_n_u32(0); 2]));
				v53 = cgt_r(v35, splat(1u32 as u32));
				v54 = and_r(v28, v53);
				v55 = bic_r(v28, v53);
				v56 = any(&v54);
				if v56 {
					v61 = i72956fcfd1d38e18(cx, fp.wrapping_add(37376), v54[0], v54[1], v24, a3[0], a3[1], 1u32);
					v64 = v61;
					break 'b6;
				} else {
					v64 = splat(v15 as u32);
					break 'b6;
				}
			}
			'b11: {
				stj_u64(v28, orr_r(v51, shl64(cat_w(bsl_r(v55, splat(0u32 as u32), v64), R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 384)) as *mut u8);
				v70 = fla((fp as u64).wrapping_add(11528), 384);
				v72 = cgt_r(v35, splat(0u32 as u32));
				v73 = and_r(v28, v72);
				v74 = bic_r(v28, v72);
				v75 = any(&v73);
				if v75 {
					if ((a6 == 4294967295u32)) {
						v85 = ib4a447af42516879(cx, fp.wrapping_add(49152), v73[0], v73[1], a0, a1[0], a1[1], a2[0], a2[1], 0u32);
						v80 = v85;
						break 'b11;
					} else {
						v87 = i7f04a39d10ff478d(cx, fp.wrapping_add(49152), v73[0], v73[1], a0, v24, a3[0], a3[1], a5[0], a5[1], a6, 0u32);
						v80 = v87;
						break 'b11;
					}
				} else {
					v80 = splat64(v20 as u64);
					break 'b11;
				}
			}
			'b16: {
				stj_u64(v28, bsl_w(v74, splat64((0i64 as i64) as u64), v80), |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 384)) as *mut u8);
				v83 = fla((fp as u64).wrapping_add(11536), 384);
				if v56 {
					if ((a6 == 4294967295u32)) {
						v97 = ib4a447af42516879(cx, fp.wrapping_add(49152), v54[0], v54[1], a0, a1[0], a1[1], a2[0], a2[1], 1u32);
						v92 = v97;
						break 'b16;
					} else {
						v99 = i7f04a39d10ff478d(cx, fp.wrapping_add(49152), v54[0], v54[1], a0, v24, a3[0], a3[1], a5[0], a5[1], a6, 1u32);
						v92 = v99;
						break 'b16;
					}
				} else {
					v92 = splat64(v20 as u64);
					break 'b16;
				}
			}
			stj_u64(v28, bsl_w(v55, splat64((0i64 as i64) as u64), v92), |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 384)) as *mut u8);
			v95 = i287fc33d2de4e71c(cx, fp.wrapping_add(37376), v28[0], v28[1], v36[0], v36[1], v36[2], v36[3]);
			(v101, v102, v103, v104) = (v28, v95, v27, splat(if false { u32::MAX } else { 0 }));
			'l17: loop {
				'b22: {
					v105 = any(&v101);
					if v105 {
						v113 = cne_r(v102, splat(4294967295u32 as u32));
						v114 = and_r(v101, v113);
						v115 = any(&v114);
						if v115 {
							(v120, v121, v122) = (v114, 2u32, splat(if true { u32::MAX } else { 0 }));
							'l23: loop {
								'b28: {
									v123 = any(&v120);
									if v123 {
										v136 = and_r(clt_r(splat(v121 as u32), v35), v122);
										v137 = and_r(v120, v136);
										v138 = any(&v137);
										if v138 {
											'b33: {
												v141 = { let c0: R<2> = splat(v121 as u32); i9176daa2b2179cbc(cx, fp.wrapping_add(37376), v137[0], v137[1], a0, v24, a3[0], a3[1], a4[0], a4[1], v102[0], v102[1], c0[0], c0[1]) };
												if ((a6 == 4294967295u32)) {
													v145 = ib4a447af42516879(cx, fp.wrapping_add(49152), v137[0], v137[1], a0, a1[0], a1[1], a2[0], a2[1], v121);
													v149 = v145;
													break 'b33;
												} else {
													v147 = i7f04a39d10ff478d(cx, fp.wrapping_add(49152), v137[0], v137[1], a0, v24, a3[0], a3[1], a5[0], a5[1], a6, v121);
													v149 = v147;
													break 'b33;
												}
											}
											v151 = bsl_r(v137, eq64(v141, v149), v122);
											v152 = bic_r(v137, v103);
											v153 = any(&v152);
											if v153 {
												v155 = v121.wrapping_add(1u32);
												(v120, v121, v122) = (v152, v155, v151);
												continue 'l23;
											} else {
												v125 = v151;
												break 'b28;
											}
										} else {
											v125 = v122;
											break 'b28;
										}
									} else {
										v125 = v122;
										break 'b28;
									}
								}
								v126 = bic_r(v114, v103);
								v127 = v125;
								v128 = and_r(v126, v127);
								v129 = bsl_r(v128, splat(if true { u32::MAX } else { 0 }), v104);
								v130 = orr_r(v103, v128);
								v131 = bic_r(v114, v130);
								v132 = any(&v131);
								if v132 {
									v158 = i287fc33d2de4e71c(cx, fp.wrapping_add(37376), v131[0], v131[1], v36[0], v36[1], v36[2], v36[3]);
									(v101, v102, v103, v104) = (v131, v158, v130, v129);
									continue 'l17;
								} else {
									(v107, v108) = (v130, v129);
									break 'b22;
								}
							}
						} else {
							(v107, v108) = (v103, v104);
							break 'b22;
						}
					} else {
						(v107, v108) = (v103, v104);
						break 'b22;
					}
				}
				v109 = bic_r(v28, v107);
				v110 = bsl_r(v109, splat(if false { u32::MAX } else { 0 }), v108);
				v59 = v110;
				break 'b5;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b5;
		}
	}
	return v59;
}

/// `consolidate_ixplaces_inner`, called.
pub(super) unsafe extern "C" fn i56fc478509dd9daf(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v6: R<2>;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: u64;
	let mut v54: u64;
	let mut v57: R<4>;
	let mut v58: u64;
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
	let mut v94: R<2>;
	let mut v99: u32;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v106: R<4>;
	let mut v107: u64;
	let mut v108: u64;
	let mut v112: R<2>;
	let mut v113: u64;
	let mut v114: u32;
	let mut v115: u64;
	let mut v116: R<4>;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: R<4>;
	let mut v123: u32;
	let mut v124: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: R<4>;
	let mut v130: R<4>;
	let mut v132: R<2>;
	let mut v133: R<4>;
	let mut v134: u64;
	let mut v135: u64;
	let mut v139: R<2>;
	let mut v141: R<2>;
	let mut v142: R<4>;
	let mut v143: u64;
	let mut v144: u64;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: u64;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<4>;
	let mut v167: u64;
	let mut v168: u64;
	let mut v172: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	v6 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(73216);
	ibfefc74f5ae8ffd5(cx, fp.wrapping_add(56320), v6[0], v6[1], v53.wrapping_sub(v54));
	v57 = fla((fp as u64).wrapping_add(7936), 176);
	v58 = (l64(v57)[first(&v6) & 7] as u64);
	core::ptr::copy((v58 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v60 = i21caf6f2fed31640(cx, fp.wrapping_add(56320), v6[0], v6[1], a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v64 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56320), v6[0], v6[1], v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v71 = a2.wrapping_add(((v60.wrapping_mul(v51) as u64)));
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
			v99 = (((v78.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v101 = cge_r(v94, splat(v99 as u32));
			v102 = and_r(v6, v101);
			v103 = bic_r(v6, v102);
			v104 = any(&v103);
			if v104 {
				v106 = fla((fp as u64).wrapping_add(19968), 216);
				v107 = (fp as u64).wrapping_add(19968);
				v108 = (fp as u64).wrapping_add(76288);
				i767a4e028e321af8(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v68, v71, true, v107.wrapping_sub(v108));
				v112 = ld_u32(((fp as u64).wrapping_add(19968).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v113 = v68.wrapping_add(4u64);
				v114 = (((v113 as u64)) as *const u32).read_unaligned();
				v115 = ifb64803d849ff25c(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v114);
				v116 = fla((fp as u64).wrapping_add(33792), 64);
				v117 = (fp as u64).wrapping_add(33792);
				v118 = (fp as u64).wrapping_add(59392);
				i7489e3539928ab5c(cx, fp.wrapping_add(56320), v103[0], v103[1], v115, v112[0], v112[1], v117.wrapping_sub(v118));
				v122 = ld_u64(((fp as u64).wrapping_add(33792).wrapping_add(0u64)) as *const u8, iota(0), 64);
				v123 = (((v113 as u64)) as *const u32).read_unaligned();
				v124 = ifb64803d849ff25c(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v123);
				v126 = (((v68.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v127 = ifb64803d849ff25c(cx, fp.wrapping_add(56320), v103[0], v103[1], v53, v126);
				v128 = fla((fp as u64).wrapping_add(56320), 64);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v130 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v132 = lda_u32_o(add64(v130, splat64(4u64 as u64)), v103);
				v133 = fla((fp as u64).wrapping_add(38144), 104);
				v134 = (fp as u64).wrapping_add(38144);
				v135 = (fp as u64).wrapping_add(70144);
				{ let c0: R<4> = splat64(v127 as u64); if90de104be2fec94(cx, fp.wrapping_add(56320), v103[0], v103[1], c0[0], c0[1], c0[2], c0[3], v106[0], v106[1], v106[2], v106[3], v132[0], v132[1], v134.wrapping_sub(v135)) };
				v139 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(24u64)) as *const u8, iota(0), 104);
				v141 = ld_u32(((fp as u64).wrapping_add(38144).wrapping_add(28u64)) as *const u8, iota(0), 104);
				v142 = fla((fp as u64).wrapping_add(44800), 20);
				v143 = (fp as u64).wrapping_add(44800);
				v144 = (fp as u64).wrapping_add(66048);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(56320), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v143.wrapping_sub(v144));
				v147 = ld_u32(((fp as u64).wrapping_add(44800)) as *const u8, iota(0), 20);
				v148 = fla((fp as u64).wrapping_add(45568), 20);
				v149 = (fp as u64).wrapping_add(45568);
				i7d9e44ef9245ee9c(cx, fp.wrapping_add(56320), v103[0], v103[1], v106[0], v106[1], v106[2], v106[3], v149.wrapping_sub(v144));
				v153 = ld_u32(((fp as u64).wrapping_add(45568).wrapping_add(8u64)) as *const u8, iota(0), 20);
				v154 = add_r(v147, v153);
				cpyb((fp as u64).wrapping_add(56320), (fp as u64).wrapping_add(33792), &v103, 64);
				v156 = ld_u64(((fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
				v158 = lda_u32_o(add64(v156, splat64(4u64 as u64)), v103);
				v161 = clt_r(v94, mul_r(v154, v158));
				v162 = and_r(v103, v161);
				v163 = any(&v162);
				if v163 {
					v166 = fla((fp as u64).wrapping_add(46336), 288);
					v167 = (fp as u64).wrapping_add(46336);
					v168 = (fp as u64).wrapping_add(81408);
					{ let c0: R<4> = splat64(v124 as u64); ib624155ff5af1793(cx, fp.wrapping_add(56320), v162[0], v162[1], v106[0], v106[1], v106[2], v106[3], c0[0], c0[1], c0[2], c0[3], v167.wrapping_sub(v168)) };
					v172 = lda_u32_o(add64(v122, splat64(36u64 as u64)), v162);
					v174 = cne_r(v172, splat(0u32 as u32));
					v175 = bic_r(v162, v174);
					{ let c0: R<4> = splat64(v124 as u64); let c1: R<2> = bsl_r(v175, v139, v141); ic45f47cd48a5b696(cx, fp.wrapping_add(56320), v162[0], v162[1], c0[0], c0[1], c0[2], c0[3], v133[0], v133[1], v133[2], v133[3], v166[0], v166[1], v166[2], v166[3], c1[0], c1[1], v94[0], v94[1]) };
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

/// `probe_outside`, called.
pub(super) unsafe extern "C" fn i57049c821f5d1a01(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v1: R<2>;
	let mut v9: R<4>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<4>;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v25: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v1 = k;
		v9 = add64(a0, splat64(360u64 as u64));
		v10 = lda_u32(v9, v1);
		v12 = ceq_r(v10, splat(4294967295u32 as u32));
		v13 = and_r(v1, v12);
		v14 = bic_r(v1, v13);
		v15 = any(&v14);
		if v15 {
			v17 = lda_u32(v9, v14);
			v18 = ief75dd37d7f8eca2(cx, fp.wrapping_add(4096), v14[0], v14[1], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v17[0], v17[1]);
			v20 = lda_u64(add64(a0, splat64(368u64 as u64)), v14);
			v21 = lt64s(v18, v20);
			v22 = v21;
			v23 = bic_r(v14, v22);
			v25 = lda_u64(add64(a0, splat64(376u64 as u64)), v23);
			v28 = bsl_r(v14, orr_r(v21, lt64s(v25, v18)), splat(if false { u32::MAX } else { 0 }));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat(if false { u32::MAX } else { 0 });
			break 'b3;
		}
	}
	return v31;
}

/// `sk_rank_put`, called.
pub(super) unsafe extern "C" fn i570c02e3a35ada10(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2: u64) {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v6: R<2>;
	let mut v17: R<4>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v22: R<4>;
	let mut v24: R<2>;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v39: R<4>;
	let mut v40: u32;
	let mut v41: R<2>;
	v6 = k;
	v17 = ia0078430b1838a38(cx, fp.wrapping_add(2560), v6[0], v6[1], 0u64, 0u32, a1[0], a1[1], a1[2], a1[3]);
	v18 = a0.wrapping_add(51536u64);
	v20 = lo::<2, 4>(shr64(v17, (56u64 as u32) % 64));
	v22 = orr_r(shl64(v17, (8u64 as u32) % 64), splat64(128u64 as u64));
	(v24, v25, v26) = (v6, v22, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v27 = any(&v24);
			if v27 {
				v47 = eq64(and_r(v25, splat64(9223372036854775808u64 as u64)), splat64(0u64 as u64));
				v48 = and_r(v24, v47);
				v49 = any(&v48);
				if v49 {
					v53 = bsl_w(v48, shl64(v25, (1u64 as u32) % 64), v25);
					v55 = bsl_r(v48, add_r(v26, splat(1u32 as u32)), v26);
					(v24, v25, v26) = (v48, v53, v55);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v29 = add_r(v26, splat(1u32 as u32));
		v30 = mul_r(v20, splat(32u32 as u32));
		v32 = clt_r(v29, splat(32u32 as u32));
		v33 = bic_r(v6, v32);
		v36 = sub_r(add_r(v30, bsl_r(v33, splat(32u32 as u32), v29)), splat(1u32 as u32));
		v39 = add64(splat64(v18 as u64), mul64(cat_w(v36, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
		v40 = (a2 as u32);
		v41 = ld_u32((0u64.wrapping_add((v18 as u64))) as *const u8, ix_on(v6, v36), 4);
		{ let i = words2(v36); stj_u32(v6, add_r(v41, splat(v40 as u32)), |j| ((0u64.wrapping_add((v18 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
		return ;
	}
}

/// `clif_f17_size`, called.
pub(super) unsafe extern "C" fn i5721d218e0728e7c(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: bool;
	let mut v25: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	'b5: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = (l64(a1)[first(&v1) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = orr_r(v12, v16);
		v18 = (l64(a2)[first(&v1) & 7] as u64);
		v20 = eq64(a2, splat64(v18 as u64));
		v21 = bic_r(v1, v20);
		v22 = orr_r(v17, v21);
		v23 = any(&v22);
		if v23 {
			v25 = i9e1261082a23be12(cx, fp.wrapping_add(2048), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], a3[0], a3[1]);
			v26 = lo::<2, 4>(v25);
			v28 = ceq_r(v26, splat(4294967295u32 as u32));
			v29 = and_r(v1, v28);
			v30 = bic_r(v1, v29);
			v31 = any(&v30);
			if v31 {
				v39 = { let c0: R<2> = (lo::<2, 4>(shr64(v25, (32u64 as u32) % 64))); ic54f6eaeca84c470(cx, fp.wrapping_add(2048), v30[0], v30[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a2[2], a2[3], c0[0], c0[1], v26[0], v26[1], 0u32, 1u32, a3[0], a3[1]) };
				v41 = clt_r(v39, splat(1u32 as u32));
				v42 = bic_r(v30, v41);
				v44 = bsl_r(v30, bsl_r(v42, v39, splat(1u32 as u32)), splat(1u32 as u32));
				v35 = v44;
				break 'b5;
			} else {
				v35 = splat(1u32 as u32);
				break 'b5;
			}
		} else {
			v33 = iea8653762786fb57(cx, fp.wrapping_add(0), v1[0], v1[1], v9, v13, v18, a3[0], a3[1]);
			v35 = v33;
			break 'b5;
		}
	}
	return v35;
}

/// `po_cols`, called.
#[inline(never)]
pub(super) unsafe extern "C" fn i5750f2fda983e0a6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: R<4>;
	let mut v159: u64;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v51: R<2>;
	let mut v52: R<4>;
	let mut v53: u32;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: bool;
	let mut v78: R<4>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v83: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v146: R<2>;
	let mut v149: R<2>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: bool;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v123: R<2>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v155: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	v1 = k;
	v15 = i53e3d274b8282a1a(cx, fp.wrapping_add(14336), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
	sta_u32(a4, v1, splat(1u32 as u32));
	v17 = fla((fp as u64).wrapping_add(12800), 4);
	v159 = (fp as u64).wrapping_add(12800);
	{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
	(v20, v21, v22, v23) = (v1, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v24 = any(&v20);
			if v24 {
				v39 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v40 = clt_r(v39, v15);
				v41 = v40;
				v42 = and_r(v20, v41);
				v43 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v46 = and_r(v40, clt_r(v43, splat(16u32 as u32)));
				v47 = and_r(v20, v46);
				v48 = any(&v47);
				if v48 {
					'b13: {
						v51 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v52 = fla((fp as u64).wrapping_add(13056), 8);
						v53 = (((fp as u64).wrapping_add(12800).wrapping_add(first(&v47) as u64 * 4)) as *const u32).read_unaligned();
						v54 = i475f8bf791389513(cx, fp.wrapping_add(14336), v47[0], v47[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], v53, v52[0], v52[1], v52[2], v52[3]);
						v55 = ceq_r(v54, splat(4u32 as u32));
						v58 = orr_r(v55, ceq_r(v54, splat(5u32 as u32)));
						v59 = and_r(v47, v58);
						v60 = bic_r(v47, v58);
						v61 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						v64 = bsl_r(v59, orr_r(v21, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v61.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v21);
						v65 = any(&v60);
						if v65 {
							'b17: {
								v68 = ceq_r(v54, splat(1u32 as u32));
								v69 = v68;
								v70 = and_r(v60, v69);
								v71 = any(&v70);
								if v71 {
									v78 = ld64n((fp as u64).wrapping_add(13056) as u64);
									v79 = i91311bd17dc0a7e1(cx, fp.wrapping_add(14336), v70[0], v70[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], v78[0], v78[1], v78[2], v78[3], a3[0], a3[1], a3[2], a3[3]);
									v80 = bsl_r(v70, v79, v68);
									v83 = v80;
									break 'b17;
								} else {
									v83 = v68;
									break 'b17;
								}
							}
							v84 = v83;
							v85 = and_r(v60, v84);
							v86 = bic_r(v60, v84);
							v87 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v90 = bsl_r(v85, orr_r(v64, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v87.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v64);
							v91 = any(&v86);
							if v91 {
								'b27: {
									v93 = and_r(v86, v69);
									v94 = bic_r(v86, v69);
									v95 = any(&v93);
									if v95 {
										sta_u32(a4, v93, splat(0u32 as u32));
										break 'b27;
									} else {
										break 'b27;
									}
								}
								v101 = any(&v94);
								if v101 {
									v104 = ceq_r(v54, splat(6u32 as u32));
									v105 = and_r(v94, v104);
									v106 = bic_r(v94, v104);
									v107 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v110 = bsl_r(v105, orr_r(v22, ({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(splat(1u32 as u32).0[r], vreinterpretq_s32_u32(vandq_u32(v107.0[r], vdupq_n_u32(31)))); r += 1; } R(_o) })), v22);
									v111 = ceq_r(v54, splat(0u32 as u32));
									v112 = v111;
									v113 = and_r(v106, v112);
									v114 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
									v118 = and_r(v111, clt_r(add_r(v114, splat(1u32 as u32)), v15));
									v119 = and_r(v106, v118);
									v120 = bsl_r(v119, splat(1u32 as u32), v23);
									(v74, v75, v76) = (v90, v110, v120);
									break 'b13;
								} else {
									(v74, v75, v76) = (v90, v22, v23);
									break 'b13;
								}
							} else {
								(v74, v75, v76) = (v90, v22, v23);
								break 'b13;
							}
						} else {
							(v74, v75, v76) = (v64, v22, v23);
							break 'b13;
						}
					}
					if v48 {
						v123 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
						{ let v = add_r(v123, splat(1u32 as u32)); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v47, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
						(v20, v21, v22, v23) = (v47, v74, v75, v76);
						continue 'l1;
					} else {
						(v26, v27, v28) = (v76, v74, v75);
						break 'b6;
					}
				} else {
					(v26, v27, v28) = (v23, v21, v22);
					break 'b6;
				}
			} else {
				(v26, v27, v28) = (v23, v21, v22);
				break 'b6;
			}
		}
		'b16: {
			v29 = i4cb710da49b198b7(cx, fp.wrapping_add(14336), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
			v30 = lda_u64(a1, v1);
			v32 = lda_u32_o(add64(v30, splat64(428u64 as u64)), v1);
			v35 = eq64(v29, cat_w(v32, R([vdupq_n_u32(0); 2])));
			v36 = and_r(v1, v35);
			v37 = any(&v36);
			if v37 {
				'b20: {
					v128 = ceq_r(v26, splat(0u32 as u32));
					v129 = v128;
					v130 = and_r(v36, v129);
					v131 = any(&v130);
					if v131 {
						v142 = lda_u64(a1, v130);
						v143 = ia2557692da787d1f(cx, fp.wrapping_add(14336), v130[0], v130[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1]);
						v144 = i472de7c1742b33ae(cx, fp.wrapping_add(14336), v130[0], v130[1], v142[0], v142[1], v142[2], v142[3], v143[0], v143[1], v143[2], v143[3], v15[0], v15[1], v27[0], v27[1], v28[0], v28[1], v159);
						v146 = bsl_r(v130, cne_r(v144, splat(4294967295u32 as u32)), v128);
						v149 = v146;
						break 'b20;
					} else {
						v149 = v128;
						break 'b20;
					}
				}
				v150 = v149;
				v151 = bic_r(v36, v150);
				sta_u32(a4, v36, bsl_r(v151, splat(0u32 as u32), splat(1u32 as u32)));
				break 'b16;
			} else {
				break 'b16;
			}
		}
		v134 = if56050384269fc2e(cx, fp.wrapping_add(14336), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a2[0], a2[1], a3[0], a3[1], a3[2], a3[3]);
		{ let v = v134; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v136 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v138 = cne_r(v136, splat(2u32 as u32));
		v139 = and_r(v1, v138);
		v140 = any(&v139);
		if v140 {
			v155 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(12800)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
			sta_u32(a4, v139, v155);
			return v27;
		} else {
			return v27;
		}
	}
}

/// `fx_own`, called.
pub(super) unsafe extern "C" fn i575644dad12e662b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u32) -> u32 {
	let k = R([k_0, k_1]);
	let mut v0: R<2>;
	let mut v10: u32;
	let mut v17: u32;
	let mut v18: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v26: u32;
	let mut v29: u32;
	'b3: {
		v0 = k;
		v10 = (((a1.wrapping_add(36u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(4u32))) as u64))) as u64)) as *const u32).read_unaligned();
		v18 = (v17 != 4294967295u32);
		if v18 {
			v21 = (v17.checked_div(8u32).unwrap_or(0) == v10);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v18;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v26 = v17.checked_rem(8u32).unwrap_or(0);
			v29 = v26;
			break 'b6;
		} else {
			v29 = 4294967295u32;
			break 'b6;
		}
	}
	return v29;
}

/// `ch_arity`, called.
pub(super) unsafe extern "C" fn i575ab57b8a03babc(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v26: R<2>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v24: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v46: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v13 == 4294967295u32)) {
			v26 = splat(0u32 as u32);
			break 'b3;
		} else {
			v17 = fla((fp as u64).wrapping_add(8192), 384);
			v18 = fla((fp as u64).wrapping_add(20480), 384);
			v19 = (fp as u64).wrapping_add(20480);
			v20 = (fp as u64).wrapping_add(65536);
			i2b9ec4c6a092bf0a(cx, fp.wrapping_add(33792), v0[0], v0[1], a0, v13, 0u32, a1[0], a1[1], a1[2], a1[3], 1u32, a2[0], a2[1], a2[2], a2[3], v19.wrapping_sub(v20));
			cpyb((fp as u64).wrapping_add(8192), (fp as u64).wrapping_add(20480), &v0, 384);
			v24 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v0[0], v0[1], v17[0], v17[1], v17[2], v17[3]);
			(v28, v29, v30) = (v0, v24, splat(0u32 as u32));
			'l4: loop {
				v31 = any(&v28);
				if v31 {
					v34 = cne_r(v29, splat(4294967295u32 as u32));
					v35 = and_r(v28, v34);
					v36 = any(&v35);
					if v36 {
						'b11: {
							v39 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v35[0], v35[1], a0, c0[0], c0[1], v29[0], v29[1], c1[0], c1[1]) };
							v40 = eq64(v39, a3);
							v41 = v40;
							v42 = and_r(v35, v41);
							v43 = any(&v42);
							if v43 {
								v46 = { let c0: R<2> = splat(v13 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v42[0], v42[1], a0, c0[0], c0[1], v29[0], v29[1], c1[0], c1[1]) };
								v48 = bsl_r(v42, eq64(v46, a4), v40);
								v51 = v48;
								break 'b11;
							} else {
								v51 = v40;
								break 'b11;
							}
						}
						v52 = v51;
						v53 = and_r(v35, v52);
						v55 = bsl_r(v53, add_r(v30, splat(1u32 as u32)), v30);
						if v36 {
							v57 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v35[0], v35[1], v17[0], v17[1], v17[2], v17[3]);
							(v28, v29, v30) = (v35, v57, v55);
							continue 'l4;
						} else {
							v26 = v55;
							break 'b3;
						}
					} else {
						v26 = v30;
						break 'b3;
					}
				} else {
					v26 = v30;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `ch_arg`, called.
pub(super) unsafe extern "C" fn i57a14d86e05300d5(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: i64, a2: i64, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: i64) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v0: R<2>;
	let mut v9: R<2>;
	let mut v16: u32;
	let mut v18: u32;
	let mut v33: R<2>;
	let mut v22: R<4>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v27: R<4>;
	let mut v28: u64;
	let mut v31: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v59: R<4>;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v69: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v90: R<2>;
	'b3: {
		v0 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v16 = 0u32;
		v18 = (((a0.wrapping_add(184u64) as u64)) as *const u32).read_unaligned();
		if ((v18 == 4294967295u32)) {
			v33 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v22 = fla((fp as u64).wrapping_add(8192), 384);
			v23 = (fp as u64).wrapping_add(20480);
			v24 = (fp as u64).wrapping_add(65536);
			i648eb89deb4a7e5d(cx, fp.wrapping_add(33792), v0[0], v0[1], a0, v18, 0u32, a1, 1u32, a2, v23.wrapping_sub(v24));
			v27 = fla((fp as u64).wrapping_add(20480), 384);
			v28 = (l64(v27)[first(&v0) & 7] as u64);
			core::ptr::copy((v28 as u64) as *const u8, (v23 as u64) as *mut u8, 384);
			cpy(at((fp as u64).wrapping_add(8192), iota(0), 384), [(v23 as u64); 8], &v0, 384);
			v31 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v0[0], v0[1], v22[0], v22[1], v22[2], v22[3]);
			(v35, v36, v37, v38) = (v0, v31, splat(v16 as u32), v9);
			'l4: loop {
				'b9: {
					v39 = any(&v35);
					if v39 {
						v47 = cne_r(v36, splat(4294967295u32 as u32));
						v48 = and_r(v35, v47);
						v49 = any(&v48);
						if v49 {
							'b12: {
								v52 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(2u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v48[0], v48[1], a0, c0[0], c0[1], v36[0], v36[1], c1[0], c1[1]) };
								v53 = eq64(v52, a3);
								v54 = v53;
								v55 = and_r(v48, v54);
								v56 = any(&v55);
								if v56 {
									v59 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(3u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v55[0], v55[1], a0, c0[0], c0[1], v36[0], v36[1], c1[0], c1[1]) };
									v61 = bsl_r(v55, eq64(v59, a4), v53);
									v64 = v61;
									break 'b12;
								} else {
									v64 = v53;
									break 'b12;
								}
							}
							'b15: {
								v65 = v64;
								v66 = and_r(v48, v65);
								v67 = any(&v66);
								if v67 {
									v69 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(4u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v66[0], v66[1], a0, c0[0], c0[1], v36[0], v36[1], c1[0], c1[1]) };
									v71 = bsl_r(v66, eq64(v69, splat64(a5 as u64)), v64);
									v74 = v71;
									break 'b15;
								} else {
									v74 = v64;
									break 'b15;
								}
							}
							'b18: {
								v75 = v74;
								v76 = and_r(v48, v75);
								v77 = any(&v76);
								if v77 {
									v79 = { let c0: R<2> = splat(v18 as u32); let c1: R<2> = splat(5u32 as u32); ibe9dff4241179e57(cx, fp.wrapping_add(33792), v76[0], v76[1], a0, c0[0], c0[1], v36[0], v36[1], c1[0], c1[1]) };
									v81 = bsl_r(v76, (lo::<2, 4>(v79)), v37);
									v82 = orr_r(v38, v76);
									(v85, v86) = (v82, v81);
									break 'b18;
								} else {
									(v85, v86) = (v38, v37);
									break 'b18;
								}
							}
							v87 = bic_r(v48, v85);
							v88 = any(&v87);
							if v88 {
								v90 = i287fc33d2de4e71c(cx, fp.wrapping_add(33792), v87[0], v87[1], v22[0], v22[1], v22[2], v22[3]);
								(v35, v36, v37, v38) = (v87, v90, v86, v85);
								continue 'l4;
							} else {
								(v41, v42) = (v85, v86);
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
				v43 = bic_r(v0, v41);
				v44 = bsl_r(v43, splat(4294967295u32 as u32), v42);
				v33 = v44;
				break 'b3;
			}
		}
	}
	return v33;
}

/// `packed_col`, called.
pub(super) unsafe extern "C" fn i57b0c8c4a34f60d0(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v3: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v24: R<4>;
	let mut v27: R<4>;
	let mut v31: R<4>;
	let mut v29: R<4>;
	'b3: {
		v3 = k;
		v8 = (l64(a0)[first(&v3) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v3, v10);
		v12 = any(&v11);
		if v12 {
			v16 = (((32u32 & ((!7u32)))) as i64);
			v18 = lda_u32_o(add64(a0, splat64(32u64 as u64)), v3);
			v24 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v16 as u64), mul64(sx64(v18), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v27 = add64(v24, cat_w(mul_r(a1, splat(136u32 as u32)), R([vdupq_n_u32(0); 2])));
			v31 = v27;
			break 'b3;
		} else {
			v29 = i71b77df53d5e168a(cx, fp.wrapping_add(0), v3[0], v3[1], v8, a1[0], a1[1]);
			v31 = v29;
			break 'b3;
		}
	}
	return v31;
}

/// `cand_id`, called.
pub(super) unsafe extern "C" fn i57c27a9fdbff6e3d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u32;
	let mut v12: bool;
	let mut v14: u32;
	let mut v16: u32;
	let mut v18: u32;
	let mut v19: u32;
	let mut v30: R<2>;
	let mut v22: u32;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<4>;
	let mut v55: u64;
	let mut v56: u64;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: bool;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	'b3: {
		v0 = k;
		v7 = 0u32;
		v12 = ((((a1.wrapping_add(20u64) as u64)) as *const u8).read_unaligned() != 0);
		v14 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v18 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a1 as u64)) as *const u32).read_unaligned();
		if v12 {
			v30 = a2;
			break 'b3;
		} else {
			v22 = v14.wrapping_sub(v16);
			v24 = clt_r(a2, splat(v22 as u32));
			v25 = and_r(v0, v24);
			v26 = add_r(splat(v16 as u32), a2);
			v27 = bic_r(v0, v25);
			v28 = any(&v27);
			if v28 {
				v32 = sub_r(a2, splat(v22 as u32));
				(v35, v36, v37, v38, v39, v40) = (v27, splat(v18 as u32), splat(v7 as u32), v32, v26, v25);
				'l6: loop {
					'b11: {
						v41 = any(&v35);
						if v41 {
							v46 = cne_r(v36, splat(v19 as u32));
							v49 = and_r(v46, cne_r(v36, splat(4294967295u32 as u32)));
							v50 = and_r(v35, v49);
							v51 = any(&v50);
							if v51 {
								'b14: {
									v54 = fla((fp as u64).wrapping_add(6912), 80);
									v55 = (fp as u64).wrapping_add(6912);
									v56 = (fp as u64).wrapping_add(22016);
									ifb83bfaadca1cf06(cx, fp.wrapping_add(13312), v50[0], v50[1], a0, v36[0], v36[1], v55.wrapping_sub(v56));
									v60 = ld_u32(((fp as u64).wrapping_add(6912).wrapping_add(52u64)) as *const u8, iota(0), 80);
									v61 = bsl_r(v50, v60, v37);
									v62 = ibdef143e38c1715e(cx, fp.wrapping_add(13312), v50[0], v50[1], v54[0], v54[1], v54[2], v54[3]);
									v64 = clt_r(v38, v62);
									v65 = and_r(v50, v64);
									v66 = any(&v65);
									if v66 {
										v69 = { let c0: R<4> = splat64(a0 as u64); i9b8564ce482d98fa(cx, fp.wrapping_add(13312), v65[0], v65[1], c0[0], c0[1], c0[2], c0[3], v54[0], v54[1], v54[2], v54[3], v38[0], v38[1]) };
										v71 = clt_r(v69, splat(v16 as u32));
										v72 = bic_r(v65, v71);
										v74 = bsl_r(v65, bsl_r(v72, splat(4294967295u32 as u32), v69), v39);
										v75 = orr_r(v40, v65);
										(v78, v79) = (v75, v74);
										break 'b14;
									} else {
										(v78, v79) = (v40, v39);
										break 'b14;
									}
								}
								v80 = bic_r(v50, v78);
								v82 = bsl_r(v80, sub_r(v38, v62), v38);
								v83 = bsl_r(v80, v61, v36);
								(v35, v36, v37, v38, v39, v40) = (v80, v83, v61, v82, v79, v78);
								continue 'l6;
							} else {
								break 'b11;
							}
						} else {
							break 'b11;
						}
					}
					v43 = bic_r(v27, v40);
					v44 = bsl_r(v43, splat(4294967295u32 as u32), v39);
					v30 = v44;
					break 'b3;
				}
			} else {
				v30 = v26;
				break 'b3;
			}
		}
	}
	return v30;
}

