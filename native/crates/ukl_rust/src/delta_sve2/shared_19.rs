//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `intern_made_hash_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i40f07c2819acc138(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v9: R<2>;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
	let mut v53: u64;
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
	let mut v104: u64;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u32;
	let mut v113: R<2>;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: bool;
	let mut v127: R<4>;
	let mut v128: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: bool;
	let mut v136: R<2>;
	let mut v138: R<4>;
	v9 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(39936);
	i9c8e94a77e689ade(cx, fp.wrapping_add(23040), v9, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v9) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(23040), v9, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(23040), v9, v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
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
			v86 = add_r(splat(a27.wrapping_sub(v59).wrapping_mul(8u32) as u32), a28);
			v91 = (((v70.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v93 = cge_r(v86, splat(v91 as u32));
			v94 = and_r(v9, v93);
			v95 = bic_r(v9, v94);
			v96 = any(&v95);
			if v96 {
				v99 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v100 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v95, v48, v99);
				v102 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v103 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v95, v48, v102);
				v104 = (fp as u64).wrapping_add(20224);
				core::ptr::write_bytes((v104 as u64) as *mut u8, 0, 16);
				(((v104 as u64)) as *mut u64).write_unaligned(v103);
				v107 = (fp as u64).wrapping_add(20232);
				v109 = (((v103.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
				(((v107 as u64)) as *mut u32).write_unaligned(v109);
				v112 = (((v100.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v113 = add_r(splat(v112 as u32), v86);
				v115 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v116 = if4d177b29973b08b(cx, fp.wrapping_add(23040), v95, v48, v115);
				v117 = fla((fp as u64).wrapping_add(21504), 24);
				v118 = i338791f975873bfe(cx, fp.wrapping_add(23040), v95, v100, v116, v113, v117);
				v120 = ceq_r(v118, R([vdupq_n_u32(0); 2]));
				v121 = and_r(v95, v120);
				v122 = orr_r(v94, v121);
				v123 = bic_r(v95, v122);
				v124 = any(&v123);
				if v124 {
					v127 = i74bac20112ff21ed(cx, fp.wrapping_add(23040), v123, v117);
					v128 = ic8308afd5549c375(cx, fp.wrapping_add(23040), v123, splat64(v104 as u64), v117, v127);
					v130 = cne_r(v128, splat(4294967295u32 as u32));
					v131 = and_r(v123, v130);
					v132 = any(&v131);
					if v132 {
						v136 = add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v113));
						v138 = add64(splat64(v100 as u64), cat_w(v136, R([vdupq_n_u32(0); 2])));
						stg_u64_o((0u64.wrapping_add((v100 as u64))) as *mut u8, v136, 1, v131, cat_w(v128, R([vdupq_n_u32(0); 2])));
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
		}
	}
}

/// `merge_header_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4101ca33d222d551(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v44: u32;
	let mut v46: u32;
	let mut v47: u32;
	let mut v48: u64;
	let mut v49: u64;
	let mut v52: R<4>;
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
	let mut v89: R<2>;
	let mut v94: u32;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i9c8e94a77e689ade(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(20480), v5, v55);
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
			v97 = and_r(v5, v96);
			v98 = bic_r(v5, v97);
			v99 = any(&v98);
			if v99 {
				v102 = (((v63.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v103 = if4d177b29973b08b(cx, fp.wrapping_add(20480), v98, v48, v102);
				i8dd811d9ea268d05(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(8u64), 1u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `rl_cell`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4105799c983bfb1e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: u32, a5: u32) -> i64 {
	let mut v1: R<2>;
	let mut v18: u32;
	let mut v21: i64;
	let mut v24: i64;
	let mut v26: u32;
	let mut v27: u64;
	let mut v30: u64;
	let mut v32: i64;
	let mut v34: bool;
	let mut v47: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: bool;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v64: i64;
	'b3: {
		v1 = k;
		v18 = i0dfdd882982bdd56(cx, fp.wrapping_add(9216), v1, a1, a2, a5);
		if ((v18 != 4294967295u32)) {
			v21 = if643ccb44992e1fb(cx, fp.wrapping_add(9216), v1, a0, a3, a4, v18);
			v24 = v21;
			break 'b3;
		} else {
			v26 = 0u32;
			'l4: loop {
				'b9: {
					v27 = (fp as u64).wrapping_add(7168);
					v30 = v27.wrapping_add((((v26 as u64)).wrapping_mul(8u64)));
					v32 = if643ccb44992e1fb(cx, fp.wrapping_add(9216), v1, a0, a3, a4, 11u32.wrapping_add(v26));
					(((v30 as u64)) as *mut i64).write_unaligned(v32);
					v34 = any(&v1);
					if v34 {
						v47 = v26.wrapping_add(1u32);
						if v34 {
							if ((v47 < 4u32)) {
								v26 = v47;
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
				v42 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(8u32.wrapping_mul(a2).wrapping_add(6u32))) as u64))) as u64)) as *const u32).read_unaligned();
				v43 = (fp as u64).wrapping_add(8192);
				v44 = i96868aa65e53ab30(cx, fp.wrapping_add(9216), v1, a0, v42, v27, v43);
				if ((!v44)) {
					v24 = (0i64 as i64);
					break 'b3;
				} else {
					v56 = (((v43 as u64)) as *const u32).read_unaligned();
					v57 = if4d177b29973b08b(cx, fp.wrapping_add(9216), v1, a0, v56);
					v58 = (fp as u64).wrapping_add(8196);
					v59 = (((v58 as u64)) as *const u32).read_unaligned();
					v63 = (((v57.wrapping_add(((v59.wrapping_add(324u32) as u64))) as u64)) as *const u32).read_unaligned();
					v64 = (v63 as i64);
					v24 = v64;
					break 'b3;
				}
			}
		}
	}
	return v24;
}

/// `clif_tape_parent`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i412384409a0fc0cd(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v16: u32;
	let mut v19: u32;
	let mut v26: u32;
	let mut v21: u64;
	let mut v22: u64;
	let mut v28: u64;
	let mut v33: u64;
	let mut v30: u64;
	let mut v31: bool;
	let mut v34: u32;
	'b3: {
		v3 = k;
		v16 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v16 == 17u32)) {
			v19 = id0025d6789dd9215(cx, fp.wrapping_add(1536), v3, a0, a1, a2, a3);
			v26 = v19;
			break 'b3;
		} else {
			'b7: {
				v21 = id22068d65ef2a074(cx, fp.wrapping_add(3584), v3, a0, a1, a2, a3);
				v22 = 1u64.wrapping_shl(32u64 as u32);
				if ((((v21 & v22)) != 0u64)) {
					v28 = v21;
					'l6: loop {
						v30 = id22068d65ef2a074(cx, fp.wrapping_add(3584), v3, a0, a1, a2, ((v28 as u32)));
						v31 = any(&v3);
						if v31 {
							if ((((v30 & v22)) != 0u64)) {
								v28 = v30;
								continue 'l6;
							} else {
								v33 = v30;
								break 'b7;
							}
						} else {
							v33 = v30;
							break 'b7;
						}
					}
				} else {
					v33 = v21;
					break 'b7;
				}
			}
			v34 = (v33 as u32);
			v26 = v34;
			break 'b3;
		}
	}
	return v26;
}

/// `k0_shape`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i415f7616198621a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v10: R<2>;
	let mut v16: u32;
	let mut v36: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v44: R<2>;
	let mut v56: R<4>;
	let mut v57: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v69: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v90: R<4>;
	let mut v91: R<2>;
	let mut v94: R<2>;
	let mut v95: R<4>;
	let mut v96: R<2>;
	let mut v101: R<2>;
	let mut v103: R<2>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v137: R<2>;
	let mut v122: R<2>;
	let mut v125: R<2>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v146: R<2>;
	let mut v147: u32;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v151: R<4>;
	let mut v371: u64;
	let mut v152: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: R<2>;
	let mut v159: bool;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v167: R<4>;
	let mut v168: R<2>;
	let mut v171: R<2>;
	let mut v172: R<2>;
	let mut v173: R<2>;
	let mut v174: R<2>;
	let mut v175: R<2>;
	let mut v176: R<4>;
	let mut v177: R<4>;
	let mut v178: bool;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: bool;
	let mut v180: R<2>;
	let mut v181: R<4>;
	let mut v182: R<2>;
	let mut v183: R<2>;
	let mut v184: R<4>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v197: R<2>;
	let mut v198: bool;
	let mut v185: R<2>;
	let mut v186: bool;
	let mut v201: R<2>;
	let mut v206: R<2>;
	let mut v209: R<2>;
	let mut v270: R<4>;
	let mut v271: R<4>;
	let mut v272: R<2>;
	let mut v273: R<2>;
	let mut v274: R<2>;
	let mut v275: R<4>;
	let mut v277: R<2>;
	let mut v279: R<2>;
	let mut v280: R<4>;
	let mut v281: R<4>;
	let mut v282: R<2>;
	let mut v283: R<2>;
	let mut v284: R<2>;
	let mut v285: R<4>;
	let mut v287: R<2>;
	let mut v288: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v294: bool;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v214: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v216: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: bool;
	let mut v224: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v227: R<4>;
	let mut v228: R<4>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v233: R<2>;
	let mut v234: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v229: R<2>;
	let mut v230: bool;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: bool;
	let mut v267: R<2>;
	let mut v315: bool;
	let mut v244: R<2>;
	let mut v245: R<2>;
	let mut v246: bool;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v249: R<4>;
	let mut v250: R<4>;
	let mut v253: R<4>;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: bool;
	let mut v317: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: bool;
	let mut v332: R<2>;
	let mut v337: R<2>;
	let mut v340: R<2>;
	let mut v259: R<4>;
	let mut v260: R<4>;
	let mut v263: R<4>;
	let mut v341: R<2>;
	let mut v342: R<2>;
	let mut v343: R<2>;
	let mut v344: R<2>;
	let mut v345: bool;
	let mut v265: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: bool;
	let mut v353: R<2>;
	let mut v358: R<4>;
	let mut v359: R<4>;
	let mut v360: R<4>;
	let mut v354: R<2>;
	let mut v355: bool;
	let mut v366: R<2>;
	let mut v368: R<2>;
	v3 = k;
	v10 = R([vdupq_n_u32(0); 2]);
	v16 = 0u32;
	v36 = lda_u32(add64(a0, splat64(284u64 as u64)), v3);
	(v38, v39, v40, v41) = (v3, v36, v10, splat(4294967295u32 as u32));
	'l1: loop {
		'b6: {
			v42 = any(&v38);
			if v42 {
				v51 = cgt_r(v39, splat(0u32 as u32));
				v52 = and_r(v38, v51);
				v53 = any(&v52);
				if v53 {
					'b13: {
						v56 = add64(a0, splat64(272u64 as u64));
						v57 = lda_u64(v56, v52);
						v58 = add64(a0, splat64(280u64 as u64));
						v59 = lda_u32(v58, v52);
						v62 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v59, splat(1u32 as u32))));
						v63 = lda_u64(v56, v52);
						v64 = lda_u32(v58, v52);
						v69 = lda_u32(add64(v63, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v64)), R([vdupq_n_u32(0); 2]))), v52);
						v71 = add_r(v62, mul_r(splat(36u32 as u32), v69));
						v72 = sub_r(v39, splat(1u32 as u32));
						v73 = mul_r(splat(2u32 as u32), v72);
						v79 = lda_u32(add64(v57, cat_w(add_r(v71, mul_r(splat(4u32 as u32), add_r(v73, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v52);
						v81 = lda_u32(add64(a0, splat64(288u64 as u64)), v52);
						v83 = cne_r(v79, v81);
						v84 = and_r(v52, v83);
						v85 = orr_r(v40, v84);
						v86 = bic_r(v52, v85);
						v87 = any(&v86);
						if v87 {
							v90 = lda_u64(v56, v86);
							v91 = lda_u32(v58, v86);
							v94 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v91, splat(1u32 as u32))));
							v95 = lda_u64(v56, v86);
							v96 = lda_u32(v58, v86);
							v101 = lda_u32(add64(v95, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v96)), R([vdupq_n_u32(0); 2]))), v86);
							v103 = add_r(v94, mul_r(splat(36u32 as u32), v101));
							v109 = lda_u32(add64(v90, cat_w(add_r(v103, mul_r(splat(4u32 as u32), add_r(v73, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v86);
							v110 = i689afda6bb1f5886(cx, fp.wrapping_add(4096), v86, a0, v109);
							v111 = v110;
							v112 = and_r(v86, v111);
							v113 = bic_r(v86, v112);
							v114 = any(&v113);
							if v114 {
								v122 = i426f93f960738a2a(cx, fp.wrapping_add(5120), v113, a0, v109);
								v125 = ceq_r(and_r(v122, splat(65535u32 as u32)), splat(21u32 as u32));
								v126 = and_r(v113, v125);
								v127 = bsl_r(v126, v109, v41);
								v128 = orr_r(v85, v113);
								(v117, v118) = (v128, v127);
								break 'b13;
							} else {
								(v117, v118) = (v85, v41);
								break 'b13;
							}
						} else {
							(v117, v118) = (v85, v41);
							break 'b13;
						}
					}
					v119 = bic_r(v52, v117);
					v120 = any(&v119);
					if v120 {
						(v38, v39, v40, v41) = (v119, v72, v117, v118);
						continue 'l1;
					} else {
						v44 = v118;
						break 'b6;
					}
				} else {
					v44 = v41;
					break 'b6;
				}
			} else {
				v44 = v41;
				break 'b6;
			}
		}
		'b14: {
			v46 = ceq_r(v44, splat(4294967295u32 as u32));
			v47 = bic_r(v3, v46);
			v48 = any(&v47);
			if v48 {
				v133 = ied4b7266fa8e6485(cx, fp.wrapping_add(4096), v47, a0, v44, 26u32);
				v134 = bsl_r(v47, v133, splat(4294967295u32 as u32));
				v137 = v134;
				break 'b14;
			} else {
				v137 = splat(4294967295u32 as u32);
				break 'b14;
			}
		}
		'b19: {
			v139 = ceq_r(v137, splat(4294967295u32 as u32));
			v140 = and_r(v3, v139);
			v141 = any(&v140);
			if v141 {
				sta_u32(a3, v140, a2);
				(v146, v147) = (v140, 14u32);
				break 'b19;
			} else {
				(v146, v147) = (v10, v16);
				break 'b19;
			}
		}
		'b24: {
			v148 = bic_r(v3, v146);
			v149 = any(&v148);
			if v149 {
				v151 = fla((fp as u64).wrapping_add(1536), 4);
				v371 = (fp as u64).wrapping_add(1536);
				v152 = i2e5c23ab6b6678bf(cx, fp.wrapping_add(4096), v148, a0, v137, v371, a3);
				v154 = cne_r(v152, splat(4294967295u32 as u32));
				v155 = and_r(v148, v154);
				v156 = bsl_r(v155, v152, splat(v147 as u32));
				v157 = orr_r(v146, v155);
				v158 = bic_r(v148, v157);
				v159 = any(&v158);
				if v159 {
					v164 = add64(a0, splat64(8u64 as u64));
					v165 = lda_u64(v164, v158);
					v166 = add64(a0, splat64(40u64 as u64));
					v167 = lda_u64(v164, v158);
					v168 = i01c932f42b49f5f8(cx, fp.wrapping_add(5120), v158, v165, v166, v167, a2);
					(v171, v172, v173, v174, v175, v176, v177) = (v158, v168, v157, v156, splat(0u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
					'l25: loop {
						'b30: {
							v178 = any(&v171);
							if v178 {
								v189 = cne_r(v172, splat(4294967295u32 as u32));
								v190 = and_r(v171, v189);
								v191 = any(&v190);
								if v191 {
									'b35: {
										v194 = i6cc778e81e460250(cx, fp.wrapping_add(4096), v190, a0, v172);
										v195 = ceq_r(v194, R([vdupq_n_u32(0); 2]));
										v196 = v195;
										v197 = bic_r(v190, v196);
										v198 = any(&v197);
										if v198 {
											v201 = i426f93f960738a2a(cx, fp.wrapping_add(5120), v197, a0, v172);
											v206 = bsl_r(v197, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v201, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v195);
											v209 = v206;
											break 'b35;
										} else {
											v209 = v195;
											break 'b35;
										}
									}
									'b43: {
										v210 = v209;
										v211 = and_r(v190, v210);
										v212 = bic_r(v190, v211);
										v213 = bic_r(v212, v173);
										v214 = any(&v213);
										if v214 {
											'b46: {
												v216 = i426f93f960738a2a(cx, fp.wrapping_add(5120), v213, a0, v172);
												v219 = cne_r(and_r(v216, splat(65535u32 as u32)), splat(41u32 as u32));
												v220 = and_r(v213, v219);
												v221 = any(&v220);
												if v221 {
													sta_u32(a3, v220, a2);
													v233 = bsl_r(v220, splat(15u32 as u32), v174);
													v234 = orr_r(v173, v220);
													(v237, v238) = (v234, v233);
													break 'b46;
												} else {
													(v237, v238) = (v173, v174);
													break 'b46;
												}
											}
											v239 = bic_r(v213, v211);
											v240 = bic_r(v239, v237);
											v241 = any(&v240);
											if v241 {
												'b59: {
													v244 = ceq_r(v175, splat(0u32 as u32));
													v245 = and_r(v240, v244);
													v246 = any(&v245);
													if v246 {
														v249 = idec09aa70d097b86(cx, fp.wrapping_add(4096), v245, a0, v172);
														v250 = bsl_w(v245, v249, v176);
														v253 = v250;
														break 'b59;
													} else {
														v253 = v176;
														break 'b59;
													}
												}
												'b65: {
													v255 = ceq_r(v175, splat(1u32 as u32));
													v256 = and_r(v240, v255);
													v257 = any(&v256);
													if v257 {
														v259 = idec09aa70d097b86(cx, fp.wrapping_add(4096), v256, a0, v172);
														v260 = bsl_w(v256, v259, v177);
														v263 = v260;
														break 'b65;
													} else {
														v263 = v177;
														break 'b65;
													}
												}
												v265 = bsl_r(v240, add_r(v175, splat(1u32 as u32)), v175);
												(v224, v225, v226, v227, v228) = (v237, v238, v265, v253, v263);
												break 'b43;
											} else {
												(v224, v225, v226, v227, v228) = (v237, v238, v175, v176, v177);
												break 'b43;
											}
										} else {
											(v224, v225, v226, v227, v228) = (v173, v174, v175, v176, v177);
											break 'b43;
										}
									}
									v229 = bic_r(v190, v224);
									v230 = any(&v229);
									if v230 {
										v267 = i9ce2b68443406aae(cx, fp.wrapping_add(4096), v229, a0, a2, v172);
										(v171, v172, v173, v174, v175, v176, v177) = (v229, v267, v224, v225, v226, v227, v228);
										continue 'l25;
									} else {
										(v180, v181, v182, v183, v184) = (v224, v228, v226, v225, v227);
										break 'b30;
									}
								} else {
									(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
									break 'b30;
								}
							} else {
								(v180, v181, v182, v183, v184) = (v173, v177, v175, v174, v176);
								break 'b30;
							}
						}
						v185 = bic_r(v158, v180);
						v186 = any(&v185);
						if v186 {
							'b40: {
								v270 = add64(a0, splat64(232u64 as u64));
								v271 = lda_u64(v270, v185);
								v272 = eq64(v181, v271);
								v273 = v272;
								v274 = and_r(v185, v273);
								v275 = lda_u64(v270, v274);
								v277 = and_r(v272, ne64(v275, splat64((0i64 as i64) as u64)));
								v279 = and_r(v277, ceq_r(v182, splat(3u32 as u32)));
								v280 = add64(a0, splat64(240u64 as u64));
								v281 = lda_u64(v280, v185);
								v282 = eq64(v181, v281);
								v283 = v282;
								v284 = and_r(v185, v283);
								v285 = lda_u64(v280, v284);
								v287 = and_r(v282, ne64(v285, splat64((0i64 as i64) as u64)));
								v288 = clt_r(v182, splat(3u32 as u32));
								v292 = orr_r(v288, ceq_r(orr_r(v279, v287), R([vdupq_n_u32(0); 2])));
								v293 = and_r(v185, v292);
								v294 = any(&v293);
								if v294 {
									sta_u32(a3, v293, a2);
									v298 = bsl_r(v293, splat(15u32 as u32), v183);
									v299 = orr_r(v180, v293);
									(v302, v303) = (v299, v298);
									break 'b40;
								} else {
									(v302, v303) = (v180, v183);
									break 'b40;
								}
							}
							v304 = bic_r(v185, v302);
							v305 = any(&v304);
							if v305 {
								v307 = lda_u64(v164, v304);
								v308 = lda_u64(v164, v304);
								v309 = i01c932f42b49f5f8(cx, fp.wrapping_add(5120), v304, v307, v166, v308, a2);
								(v312, v313, v314) = (v304, v309, splat(0u32 as u32));
								'l49: loop {
									'b58: {
										v315 = any(&v312);
										if v315 {
											v320 = cne_r(v313, splat(4294967295u32 as u32));
											v321 = and_r(v312, v320);
											v322 = any(&v321);
											if v322 {
												'b64: {
													v325 = i6cc778e81e460250(cx, fp.wrapping_add(4096), v321, a0, v313);
													v326 = ceq_r(v325, R([vdupq_n_u32(0); 2]));
													v327 = v326;
													v328 = bic_r(v321, v327);
													v329 = any(&v328);
													if v329 {
														v332 = i426f93f960738a2a(cx, fp.wrapping_add(5120), v328, a0, v313);
														v337 = bsl_r(v328, cne_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v332, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(12u32 as u32)), v326);
														v340 = v337;
														break 'b64;
													} else {
														v340 = v326;
														break 'b64;
													}
												}
												'b70: {
													v341 = v340;
													v342 = and_r(v321, v341);
													v343 = bic_r(v321, v342);
													v344 = bic_r(v343, v302);
													v345 = any(&v344);
													if v345 {
														'b71: {
															v348 = cge_r(v314, splat(2u32 as u32));
															v349 = and_r(v344, v348);
															v350 = any(&v349);
															if v350 {
																v358 = lda_u64(add64(a0, splat64(176u64 as u64)), v349);
																v359 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(1536)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
																v360 = idec09aa70d097b86(cx, fp.wrapping_add(4096), v349, a0, v313);
																i46a6b5ba30b63c9a(cx, fp.wrapping_add(4096), v349, a1, 8u32, v358, v359, v184, v181, v360, cat_w(a2, R([vdupq_n_u32(0); 2])));
																break 'b71;
															} else {
																break 'b71;
															}
														}
														v366 = bsl_r(v344, add_r(v314, splat(1u32 as u32)), v314);
														v353 = v366;
														break 'b70;
													} else {
														v353 = v314;
														break 'b70;
													}
												}
												v354 = bic_r(v321, v302);
												v355 = any(&v354);
												if v355 {
													v368 = i9ce2b68443406aae(cx, fp.wrapping_add(4096), v354, a0, a2, v313);
													(v312, v313, v314) = (v354, v368, v353);
													continue 'l49;
												} else {
													break 'b58;
												}
											} else {
												break 'b58;
											}
										} else {
											break 'b58;
										}
									}
									v317 = bsl_r(v304, splat(4294967295u32 as u32), v303);
									v162 = v317;
									break 'b24;
								}
							} else {
								v162 = v303;
								break 'b24;
							}
						} else {
							v162 = v183;
							break 'b24;
						}
					}
				} else {
					v162 = v156;
					break 'b24;
				}
			} else {
				v162 = splat(v147 as u32);
				break 'b24;
			}
		}
		return v162;
	}
}

/// `wv_val`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4196296b33eea831(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<4> {
	let mut v1: R<2>;
	let mut v10: i64;
	let mut v13: u64;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: u64;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v45: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: R<4>;
	let mut v60: R<2>;
	let mut v65: R<4>;
	'b5: {
		v1 = k;
		v10 = 0i64;
		v13 = (l64(a0)[first(&v1) & 7] as u64);
		v15 = eq64(a0, splat64(v13 as u64));
		v16 = bic_r(v1, v15);
		v17 = (l64(a1)[first(&v1) & 7] as u64);
		v19 = eq64(a1, splat64(v17 as u64));
		v20 = bic_r(v1, v19);
		v21 = orr_r(v16, v20);
		v22 = (l64(a3)[first(&v1) & 7] as u64);
		v24 = eq64(a3, splat64(v22 as u64));
		v25 = bic_r(v1, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			'b6: {
				v31 = lda_u32_o(add64(a0, cat_w(a5, R([vdupq_n_u32(0); 2]))), v1);
				v33 = ceq_r(v31, splat(2u32 as u32));
				v34 = and_r(v1, v33);
				v35 = bic_r(v1, v33);
				v36 = any(&v34);
				if v36 {
					v45 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v34);
					v46 = i8f4e0142c9d84d70(cx, fp.wrapping_add(2048), v34, a0, a1, a2, a3, a4, v45);
					v49 = v46;
					break 'b6;
				} else {
					v49 = splat64(v10 as u64);
					break 'b6;
				}
			}
			v50 = any(&v35);
			if v50 {
				v55 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
				v56 = cat_w(v55, R([vdupq_n_u32(0); 2]));
				v60 = lda_u32_o(add64(a0, cat_w(add_r(a5, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
				v65 = bsl_w(v35, orr_r(v56, shl64(cat_w(v60, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v49);
				v40 = v65;
				break 'b5;
			} else {
				v40 = v49;
				break 'b5;
			}
		} else {
			v38 = i53a6f420e9343fa0(cx, fp.wrapping_add(0), v1, v13, v17, a2, v22, a4, a5);
			v40 = v38;
			break 'b5;
		}
	}
	return v40;
}

/// `fx_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i41bf0eb8fe6d0836(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: u32, a4: u32, a5: u32, a6: R<4>, a7: u64) {
	let mut v3: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v28: R<4>;
	let mut v29: R<4>;
	v3 = k;
	v23 = lda_u32(add64(a1, splat64(352u64 as u64)), v3);
	v25 = lda_u32(add64(a1, splat64(364u64 as u64)), v3);
	v27 = lda_u32(add64(a1, splat64(368u64 as u64)), v3);
	v28 = fla((fp as u64).wrapping_add(3584), 56);
	v29 = add64(splat64(a7 as u64), v28);
	stj_u64(v3, splat64(a0 as u64), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(0u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a1, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(8u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a2, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(16u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u64(v3, a6, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(24u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a3 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(32u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a4 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(36u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v23, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(40u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v25, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(44u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, v27, |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(48u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	stj_u32(v3, splat(a5 as u32), |j| (((fp as u64).wrapping_add(3584).wrapping_add((a7 as u64)).wrapping_add(52u64)).wrapping_add(j as u64 * 56)) as *mut u8);
	return ;
}

/// `order_passes`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i41f090093e21648b(cx: Cx) {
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
	i8484bcc774266c8d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `reach`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4226138c877007b4(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<4>) -> R<2> {
	let mut v3: R<2>;
	let mut v15: u32;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v26: u64;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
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
			{ let b = bits(&v20); let xs = words2(bsl_r(v29, (lo::<2, 4>(a2)), splat(4294967295u32 as u32))); let mut t = 0u32; let mut _m = b; while _m != 0 { let j = _m.trailing_zeros() as usize; _m &= _m - 1; let (r, x) = (t, xs[j]); t = r.max(x); } let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v26 as u64) as *mut u32).fetch_max(t, Relaxed) }; }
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

/// `clif_f17_start`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i423cead1acb3d1a7(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: u64;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: bool;
	let mut v24: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v37: R<2>;
	let mut v35: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = (l64(a1)[first(&v0) & 7] as u64);
		v14 = eq64(a1, splat64(v12 as u64));
		v15 = bic_r(v0, v14);
		v16 = orr_r(v11, v15);
		v17 = (l64(a2)[first(&v0) & 7] as u64);
		v19 = eq64(a2, splat64(v17 as u64));
		v20 = bic_r(v0, v19);
		v21 = orr_r(v16, v20);
		v22 = any(&v21);
		if v22 {
			v24 = i962e2e52bb33fbc9(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v29 = lda_u32_o(add64(a1, splat64((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v0);
			v31 = clt_r(v24, v29);
			v32 = bic_r(v0, v31);
			v33 = bsl_r(v32, v29, v24);
			v37 = v33;
			break 'b3;
		} else {
			v35 = ibb713840efbdcce7(cx, fp.wrapping_add(0), v0, v8, v12, v17, a3);
			v37 = v35;
			break 'b3;
		}
	}
	return v37;
}

/// `wave_source_count_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i42442e94a126fa55(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v11: R<2>;
	let mut v54: u32;
	let mut v56: u32;
	let mut v57: u32;
	let mut v58: u64;
	let mut v59: u64;
	let mut v62: R<4>;
	let mut v63: u64;
	let mut v65: u32;
	let mut v69: u32;
	let mut v73: u64;
	let mut v76: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v94: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v97: u64;
	let mut v98: u32;
	let mut v99: u64;
	let mut v101: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v106: u32;
	let mut v108: u32;
	let mut v109: u64;
	let mut v110: u64;
	let mut v111: u64;
	let mut v114: R<4>;
	let mut v115: u64;
	let mut v119: R<2>;
	let mut v124: u32;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v128: R<2>;
	let mut v129: bool;
	let mut v132: u32;
	let mut v133: u64;
	let mut v135: u32;
	let mut v136: u64;
	let mut v137: u64;
	let mut v138: u32;
	let mut v139: u64;
	let mut v140: u32;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: bool;
	let mut v151: u32;
	let mut v152: u64;
	let mut v154: u32;
	let mut v155: u64;
	let mut v156: u32;
	let mut v157: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: R<2>;
	let mut v162: u32;
	let mut v166: R<2>;
	let mut v168: R<4>;
	v11 = k;
	v54 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v57 = (((a3 as u64)) as *const u32).read_unaligned();
	v58 = (fp as u64).wrapping_add(7936);
	v59 = (fp as u64).wrapping_add(41984);
	i9c8e94a77e689ade(cx, fp.wrapping_add(25088), v11, v58.wrapping_sub(v59));
	v62 = fla((fp as u64).wrapping_add(7936), 176);
	v63 = (l64(v62)[first(&v11) & 7] as u64);
	core::ptr::copy((v63 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	v65 = ia215259217eebe44(cx, fp.wrapping_add(25088), v11, a27);
	if ((v65 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v69 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v11, v65);
			v73 = a1.wrapping_add((((v65.wrapping_mul(v54) as u64)).wrapping_mul(4u64)));
			v76 = a2.wrapping_add(((v65.wrapping_mul(v56) as u64)));
			v82 = ((v65.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v83 = a4.wrapping_add(v82);
			v84 = a5.wrapping_add(v82);
			v86 = (((v84.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v87 = (v86 != 0u32);
			if v87 {
				v94 = v87;
				break 'b5;
			} else {
				v91 = (((v84.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v92 = (v91 != 0u32);
				v94 = v92;
				break 'b5;
			}
		}
		if v94 {
			return ;
		} else {
			v97 = v73.wrapping_add(24u64);
			v98 = (((v97 as u64)) as *const u32).read_unaligned();
			v99 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v11, v58, v98);
			v101 = (((v73.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
			v102 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v11, v58, v101);
			v104 = (((v76.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v106 = (((v76.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v108 = (((v73.wrapping_add(72u64) as u64)) as *const u32).read_unaligned();
			v109 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v11, v58, v108);
			v110 = (fp as u64).wrapping_add(19712);
			v111 = (fp as u64).wrapping_add(28672);
			i1c573199502ecbeb(cx, fp.wrapping_add(25088), v11, v73, v99, v102, 8u32, v104, v106, v109, v110.wrapping_sub(v111));
			v114 = fla((fp as u64).wrapping_add(19712), 56);
			v115 = (l64(v114)[first(&v11) & 7] as u64);
			core::ptr::copy((v115 as u64) as *const u8, (v110 as u64) as *mut u8, 56);
			v119 = add_r(splat(a27.wrapping_sub(v69).wrapping_mul(8u32) as u32), a28);
			v124 = (((v83.wrapping_add((((0u32.wrapping_add(v57) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v126 = cge_r(v119, splat(v124 as u32));
			v127 = and_r(v11, v126);
			v128 = bic_r(v11, v127);
			v129 = any(&v128);
			if v129 {
				v132 = (((v73.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v133 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v128, v58, v132);
				v135 = (((v73.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v136 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v128, v58, v135);
				v137 = v73.wrapping_add(20u64);
				v138 = (((v137 as u64)) as *const u32).read_unaligned();
				v139 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v128, v58, v138);
				v140 = (((v76 as u64)) as *const u32).read_unaligned();
				v141 = ieed20e321d6075c9(cx, fp.wrapping_add(25088), v128, splat64(v133 as u64), v139, v136, v119, v140, 1u32);
				v143 = ceq_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v128, v143);
				v145 = orr_r(v127, v144);
				v146 = bic_r(v128, v145);
				v147 = any(&v146);
				if v147 {
					v151 = (((v73.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v152 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v146, v58, v151);
					v154 = (((v73.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
					v155 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v146, v58, v154);
					v156 = (((v137 as u64)) as *const u32).read_unaligned();
					v157 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v146, v58, v156);
					v158 = (((v97 as u64)) as *const u32).read_unaligned();
					v159 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v146, v58, v158);
					v160 = i4ea92221ed85abc6(cx, fp.wrapping_add(25088), v146, splat64(v58 as u64), v133, splat64(v152 as u64), v155, v157, v159, v110, v136, v119, v141, 1u32);
					v162 = (((v136.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
					v166 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v162 as u32), v119), splat(3u32 as u32))));
					v168 = add64(splat64(v136 as u64), cat_w(v166, R([vdupq_n_u32(0); 2])));
					stg_u32_o((0u64.wrapping_add((v136 as u64))) as *mut u8, v166, 1, v146, orr_r(splat(268435456u32 as u32), v160));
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

/// `rr_entry`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i426f93f960738a2a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v17: R<4>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v27: R<2>;
	'b3: {
		v0 = k;
		v8 = (l64(a0)[first(&v0) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v0, v10);
		v12 = any(&v11);
		if v12 {
			v15 = lda_u64(add64(a0, splat64(24u64 as u64)), v0);
			v16 = add64(a0, splat64(8u64 as u64));
			v17 = lda_u64(v16, v0);
			v18 = add64(a0, splat64(40u64 as u64));
			v19 = lda_u64(v16, v0);
			v20 = i703ee6bae5c9edb1(cx, fp.wrapping_add(1024), v0, v17, v18, v19, a1);
			v25 = lda_u32_o(add64(v15, cat_w(add_r(splat(336u32 as u32), mul_r(splat(4u32 as u32), v20)), R([vdupq_n_u32(0); 2]))), v0);
			v29 = v25;
			break 'b3;
		} else {
			v27 = i89e65c43e9412e1c(cx, fp.wrapping_add(0), v0, v8, a1);
			v29 = v27;
			break 'b3;
		}
	}
	return v29;
}

/// `claim`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i428409066d1e4230(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v7: R<2>;
	let mut v10: u32;
	let mut v14: u64;
	let mut v15: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 2]);
	v10 = 0u32;
	v14 = a0.wrapping_add((((60u32.wrapping_add(a1) as u64)).wrapping_mul(4u64)));
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	(v17, v18, v19, v20) = (v1, splat(v15 as u32), splat(v10 as u32), v7);
	'l1: loop {
		'b4: {
			v22 = sub_r(add_r(v18, a3), splat(1u32 as u32));
			v25 = and_r(v22, mvn_r(sub_r(a3, splat(1u32 as u32))));
			v26 = cat_w(v25, R([vdupq_n_u32(0); 2]));
			v29 = i4226138c877007b4(cx, fp.wrapping_add(2560), v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let mut b = bits(&v35); let mut o = [0; 8]; if b != 0 { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
				v41 = ceq_r(v39, v18);
				v42 = and_r(v35, v41);
				v43 = bsl_r(v42, v25, v33);
				v44 = orr_r(v34, v42);
				v45 = bic_r(v35, v44);
				v46 = bsl_r(v45, v39, v18);
				(v49, v50, v51) = (v44, v46, v43);
				break 'b4;
			} else {
				(v49, v50, v51) = (v34, v18, v33);
				break 'b4;
			}
		}
		v52 = bic_r(v17, v49);
		v53 = any(&v52);
		if v53 {
			(v17, v18, v19, v20) = (v52, v50, v51, v49);
			continue 'l1;
		} else {
			return v51;
		}
	}
}

/// `ord_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43014f04b738eec5(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64) {
	let mut v2: R<2>;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v33: u64;
	let mut v34: u64;
	let mut v35: u32;
	let mut v38: u32;
	let mut v39: u64;
	let mut v42: u64;
	let mut v43: u32;
	let mut v106: u64;
	let mut v111: u32;
	let mut v114: u32;
	let mut v116: bool;
	let mut v118: u32;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: u32;
	let mut v50: u64;
	let mut v51: u32;
	let mut v52: u64;
	let mut v54: u64;
	let mut v55: u32;
	let mut v57: u32;
	let mut v60: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v67: u64;
	let mut v68: u32;
	let mut v73: u64;
	let mut v75: u64;
	let mut v79: u64;
	let mut v80: u32;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: u32;
	let mut v87: u32;
	let mut v92: u64;
	let mut v93: u32;
	let mut v94: u32;
	let mut v98: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u64;
	v2 = k;
	v20 = (fp as u64).wrapping_add(6144);
	core::ptr::copy((a2 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
	v23 = (((a1.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
	v24 = if4d177b29973b08b(cx, fp.wrapping_add(18944), v2, a0, v23);
	v25 = (fp as u64).wrapping_add(6912);
	v27 = (((a1.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
	v28 = (fp as u64).wrapping_add(11520);
	v29 = (fp as u64).wrapping_add(27648);
	ic3c611bb678d94ac(cx, fp.wrapping_add(18944), v2, a0, v27, v28.wrapping_sub(v29));
	core::ptr::copy((v28 as u64) as *const u8, (v25 as u64) as *mut u8, 80);
	v33 = (fp as u64).wrapping_add(7008);
	v34 = (fp as u64).wrapping_add(6152);
	v35 = (((v34 as u64)) as *const u32).read_unaligned();
	(((v33 as u64)) as *mut u32).write_unaligned(v35);
	v38 = 0u32;
	'l1: loop {
		'b4: {
			v39 = v25.wrapping_add(80u64);
			v42 = v39.wrapping_add((((v38 as u64)).wrapping_mul(4u64)));
			v43 = (((v34 as u64)) as *const u32).read_unaligned();
			if ((v38 < v43)) {
				v106 = (((v20 as u64)) as *const u64).read_unaligned();
				v111 = (((v106.wrapping_shr(((16u32.wrapping_mul(v38) as u64)) as u32) as u32)) & 65535u32);
				v114 = v111;
				break 'b4;
			} else {
				v114 = 0u32;
				break 'b4;
			}
		}
		'b9: {
			(((v42 as u64)) as *mut u32).write_unaligned(v114);
			v116 = any(&v2);
			if v116 {
				v118 = v38.wrapping_add(1u32);
				if v116 {
					if ((v118 < 4u32)) {
						v38 = v118;
						continue 'l1;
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
		v46 = (fp as u64).wrapping_add(7016);
		v47 = (fp as u64).wrapping_add(6156);
		v48 = (((v47 as u64)) as *const u32).read_unaligned();
		(((v46 as u64)) as *mut u32).write_unaligned(v48);
		v50 = (fp as u64).wrapping_add(7048);
		v51 = (((v47 as u64)) as *const u32).read_unaligned();
		v52 = (fp as u64).wrapping_add(19456);
		core::ptr::copy((v25 as u64) as *const u8, (v52 as u64) as *mut u8, 104);
		v54 = (fp as u64).wrapping_add(19552);
		v55 = (((v54 as u64)) as *const u32).read_unaligned();
		v57 = id7dbd3e5ede6526d(cx, fp.wrapping_add(23552), v2, v24, v51, v55, v52.wrapping_add(80u64));
		(((v50 as u64)) as *mut u8).write_unaligned((((v57 != 4294967295u32)) as u8));
		v60 = (fp as u64).wrapping_add(7020);
		v61 = (fp as u64).wrapping_add(6960);
		v62 = (((v61 as u64)) as *const u32).read_unaligned();
		v63 = (fp as u64).wrapping_add(6956);
		v64 = (((v63 as u64)) as *const u32).read_unaligned();
		(((v60 as u64)) as *mut u32).write_unaligned(v62.wrapping_sub(v64));
		v67 = (fp as u64).wrapping_add(7024);
		v68 = (((v60 as u64)) as *const u32).read_unaligned();
		(((v67 as u64)) as *mut u32).write_unaligned(v68.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0));
		v73 = (fp as u64).wrapping_add(7028);
		v75 = (((v24.wrapping_add(352u64) as u64)) as *const u64).read_unaligned();
		(((v73 as u64)) as *mut u32).write_unaligned(384u32.wrapping_add(((v75 as u32))));
		v79 = (fp as u64).wrapping_add(7032);
		v80 = (((v73 as u64)) as *const u32).read_unaligned();
		(((v79 as u64)) as *mut u32).write_unaligned(v80.wrapping_add(32u32));
		v83 = (fp as u64).wrapping_add(7036);
		v84 = (((v79 as u64)) as *const u32).read_unaligned();
		v85 = (((v60 as u64)) as *const u32).read_unaligned();
		v87 = 4u32.wrapping_mul(v85).wrapping_add(7u32);
		(((v83 as u64)) as *mut u32).write_unaligned(v84.wrapping_add(((v87 & ((!7u32))))));
		v92 = (fp as u64).wrapping_add(7040);
		v93 = (((v83 as u64)) as *const u32).read_unaligned();
		v94 = (((v67 as u64)) as *const u32).read_unaligned();
		(((v92 as u64)) as *mut u32).write_unaligned(v93.wrapping_add(8u32.wrapping_mul(v94)));
		v98 = (fp as u64).wrapping_add(7044);
		v99 = (((v92 as u64)) as *const u32).read_unaligned();
		(((v98 as u64)) as *mut u32).write_unaligned(v99.wrapping_add(16u32));
		v102 = (fp as u64).wrapping_add(14336);
		v103 = a3.wrapping_add(v102);
		core::ptr::copy((v25 as u64) as *const u8, (v103 as u64) as *mut u8, 144);
		return ;
	}
}

/// `ukl_sg_shuffle_up_u64`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43119375fb1b7f9b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32) -> R<4> {
	let mut v1: R<2>;
	let mut v4: R<2>;
	let mut v5: R<2>;
	let mut v6: R<2>;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: R<2>;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v16: R<4>;
	v1 = k;
	v4 = lo::<2, 4>(a0);
	v5 = { let (_d, _v, _k) = ((a1) as u32, v4, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v6 = iota(cx.lid0 % 32);
	v8 = cge_r(v6, splat(a1 as u32));
	v9 = bic_r(v1, v8);
	v10 = bsl_r(v9, v4, v5);
	v12 = lo::<2, 4>(shr64(a0, (32u64 as u32) % 64));
	v13 = { let (_d, _v, _k) = ((a1) as u32, v12, v1); match _d { 1 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_k.0[0]) } else { vshuf_up1_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up1_first_u32(_v.0[0]) } else { vshuf_up1_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 2 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_k.0[0]) } else { vshuf_up2_u32(_k.0[r - 1], _k.0[r]) }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r == 0 { vshuf_up2_first_u32(_v.0[0]) } else { vshuf_up2_u32(_v.0[r - 1], _v.0[r]) }; r += 1; } R(_o) }, _v), 4 => bsl_r({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _k.0[r - 1] } else { _k.0[r] }; r += 1; } R(_o) }, { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = if r >= 1 { _v.0[r - 1] } else { _v.0[r] }; r += 1; } R(_o) }, _v), _ => { let v = words2(_v); let b = bits(&_k); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = ((j as u32).wrapping_sub(_d) as usize) % 32; if _d <= j as u32 && s < 8 && b >> s & 1 != 0 { v[s] } else { v[j] } }; j += 1; } _o }) } } };
	v16 = shl64(cat_w(bsl_r(v9, v12, v13), R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64);
	return orr_r(v16, cat_w(v10, R([vdupq_n_u32(0); 2])));
}

/// `cache_open_open_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i432a39065c9b7c6c(cx: Cx) {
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
	i0f7f9e761d05541a(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `enc_stats`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4333d147726eb059(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) {
	let mut v0: R<2>;
	let mut v29: i64;
	let mut v33: i64;
	let mut v37: u64;
	let mut v41: i64;
	let mut v45: u64;
	let mut v49: i64;
	let mut v53: u64;
	let mut v57: u32;
	let mut v61: u32;
	let mut v65: i64;
	let mut v69: i64;
	let mut v73: i64;
	let mut v74: u64;
	let mut v75: u64;
	v0 = k;
	v29 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const i64).read_unaligned();
	v33 = (((a0.wrapping_add(((a1.wrapping_add(8u32) as u64))) as u64)) as *const i64).read_unaligned();
	v37 = (((a0.wrapping_add(((a1.wrapping_add(16u32) as u64))) as u64)) as *const u64).read_unaligned();
	v41 = (((a0.wrapping_add(((a1.wrapping_add(24u32) as u64))) as u64)) as *const i64).read_unaligned();
	v45 = (((a0.wrapping_add(((a1.wrapping_add(32u32) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a0.wrapping_add(((a1.wrapping_add(40u32) as u64))) as u64)) as *const i64).read_unaligned();
	v53 = (((a0.wrapping_add(((a1.wrapping_add(48u32) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = (((a0.wrapping_add(((a1.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
	v61 = (((a0.wrapping_add(((a1.wrapping_add(60u32) as u64))) as u64)) as *const u32).read_unaligned();
	v65 = (((a0.wrapping_add(((a1.wrapping_add(64u32) as u64))) as u64)) as *const i64).read_unaligned();
	v69 = (((a0.wrapping_add(((a1.wrapping_add(72u32) as u64))) as u64)) as *const i64).read_unaligned();
	v73 = (((a0.wrapping_add(((a1.wrapping_add(80u32) as u64))) as u64)) as *const i64).read_unaligned();
	v74 = (fp as u64).wrapping_add(3584);
	v75 = a2.wrapping_add(v74);
	(((v75.wrapping_add(0u64) as u64)) as *mut i64).write_unaligned(v29);
	(((v75.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v33);
	(((v75.wrapping_add(16u64) as u64)) as *mut i64).write_unaligned(v65);
	(((v75.wrapping_add(24u64) as u64)) as *mut i64).write_unaligned(v69);
	(((v75.wrapping_add(32u64) as u64)) as *mut i64).write_unaligned(v73);
	(((v75.wrapping_add(40u64) as u64)) as *mut u64).write_unaligned(v37);
	(((v75.wrapping_add(48u64) as u64)) as *mut i64).write_unaligned(v41);
	(((v75.wrapping_add(56u64) as u64)) as *mut u64).write_unaligned(v45);
	(((v75.wrapping_add(64u64) as u64)) as *mut i64).write_unaligned(v49);
	(((v75.wrapping_add(72u64) as u64)) as *mut u64).write_unaligned(v53);
	(((v75.wrapping_add(80u64) as u64)) as *mut u32).write_unaligned(v57);
	(((v75.wrapping_add(84u64) as u64)) as *mut u32).write_unaligned(v61);
	return ;
}

/// `span_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i43b3b04c38d4f2cf(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32, a4: u32) {
	let mut v0: R<2>;
	let mut v13: i64;
	let mut v15: u64;
	let mut v25: R<2>;
	let mut v20: R<4>;
	let mut v21: i64;
	let mut v23: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1 & ((!a4.wrapping_sub(1u32))))) as i64);
		v15 = a0.wrapping_add(((a1 as u64)));
		if ((a3 == 0u32)) {
			v25 = splat((0i64 as i32) as u32);
			break 'b3;
		} else {
			v20 = sub64(cat_w(a2, R([vdupq_n_u32(0); 2])), splat64(v13 as u64));
			v21 = (a4 as i64);
			v23 = lo::<2, 4>(bsl_w(v0, { let w0 = l64(v20); let w1 = l64(splat64(v21 as u64)); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as i64)).checked_div(((w1[j] as i64))).unwrap_or(0)) as u64); j += 1; } _o }) }, R([vdupq_n_u32(0); 4])));
			v25 = v23;
			break 'b3;
		}
	}
	(((v15 as u64)) as *mut i32).write_unaligned((words2(v25)[last(&v0)] as i32));
	(((a0.wrapping_add(((a1.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(a3);
	return ;
}

/// `enc_raw`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i44098b91f81f86c2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<4> {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v8: i64;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<2>;
	let mut v39: bool;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: bool;
	let mut v48: R<4>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v53: R<4>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v71: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<4>;
	let mut v75: R<4>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v84: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: bool;
	let mut v92: R<2>;
	let mut v94: R<4>;
	let mut v96: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v101: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v116: R<2>;
	let mut v117: R<4>;
	let mut v118: R<2>;
	let mut v119: bool;
	let mut v121: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v125: bool;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v135: R<2>;
	let mut v142: R<4>;
	let mut v143: R<4>;
	let mut v144: R<2>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: bool;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v167: R<2>;
	let mut v169: R<4>;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v8 = 0i64;
		v22 = lda_u32(a1, v0);
		v24 = ceq_r(v22, splat(0u32 as u32));
		v25 = and_r(v0, v24);
		v26 = any(&v25);
		if v26 {
			v29 = lda_u32(add64(a1, splat64(16u64 as u64)), v25);
			v30 = add_r(v29, a2);
			v32 = lda_u32(add64(a1, splat64(4u64 as u64)), v25);
			v33 = i0e0cb45d90946aa4(cx, fp.wrapping_add(13312), v25, a0, v30, v32);
			(v36, v37) = (v25, v33);
			break 'b3;
		} else {
			(v36, v37) = (v5, splat64(v8 as u64));
			break 'b3;
		}
	}
	'b8: {
		v38 = bic_r(v0, v36);
		v39 = any(&v38);
		if v39 {
			'b9: {
				v41 = lda_u32(a1, v38);
				v43 = ceq_r(v41, splat(1u32 as u32));
				v44 = and_r(v38, v43);
				v45 = any(&v44);
				if v45 {
					v50 = add64(a1, splat64(12u64 as u64));
					v51 = lda_u32(v50, v44);
					v53 = lda_u64(add64(a0, splat64(248u64 as u64)), v44);
					v55 = lda_u32(add64(a0, splat64(352u64 as u64)), v44);
					v57 = lda_u32(add64(a0, splat64(332u64 as u64)), v44);
					v58 = add_r(v57, v51);
					v59 = add64(a0, splat64(312u64 as u64));
					v60 = lda_u32(v59, v44);
					v67 = lda_u32_o(add64(v53, cat_w(add_r(v55, mul_r(splat(4u32 as u32), add_r(mul_r(v58, v60), a2))), R([vdupq_n_u32(0); 2]))), v44);
					v68 = lda_u32(v59, v44);
					v69 = bsl_r(v44, { let w0 = words2(v67); let w1 = words2(v68); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2]));
					v71 = lda_u64(add64(a0, splat64(216u64 as u64)), v44);
					v72 = lda_u32(v50, v44);
					v73 = i9ad522aaee75f25e(cx, fp.wrapping_add(13312), v44, v71, v72);
					v74 = i0e0cb45d90946aa4(cx, fp.wrapping_add(13312), v44, a0, v69, v73);
					v75 = bsl_w(v44, v74, v37);
					v76 = orr_r(v36, v44);
					(v79, v80) = (v76, v75);
					break 'b9;
				} else {
					(v79, v80) = (v36, v37);
					break 'b9;
				}
			}
			v81 = bic_r(v38, v79);
			v82 = any(&v81);
			if v82 {
				'b14: {
					v84 = lda_u32(a1, v81);
					v86 = ceq_r(v84, splat(2u32 as u32));
					v87 = and_r(v81, v86);
					v88 = any(&v87);
					if v88 {
						v92 = lda_u32(add64(a1, splat64(12u64 as u64)), v87);
						v94 = lda_u64(add64(a0, splat64(248u64 as u64)), v87);
						v96 = lda_u32(add64(a0, splat64(352u64 as u64)), v87);
						v98 = lda_u32(add64(a0, splat64(332u64 as u64)), v87);
						v99 = add_r(v98, v92);
						v100 = add64(a0, splat64(312u64 as u64));
						v101 = lda_u32(v100, v87);
						v108 = lda_u32_o(add64(v94, cat_w(add_r(v96, mul_r(splat(4u32 as u32), add_r(mul_r(v99, v101), a2))), R([vdupq_n_u32(0); 2]))), v87);
						v109 = lda_u32(v100, v87);
						v112 = bsl_w(v87, cat_w(bsl_r(v87, { let w0 = words2(v108); let w1 = words2(v109); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), R([vdupq_n_u32(0); 2])), v80);
						v113 = orr_r(v79, v87);
						(v116, v117) = (v113, v112);
						break 'b14;
					} else {
						(v116, v117) = (v79, v80);
						break 'b14;
					}
				}
				v118 = bic_r(v81, v116);
				v119 = any(&v118);
				if v119 {
					'b19: {
						v121 = lda_u32(a1, v118);
						v123 = ceq_r(v121, splat(3u32 as u32));
						v124 = and_r(v118, v123);
						v125 = any(&v124);
						if v125 {
							v129 = lda_u64(add64(a0, splat64(248u64 as u64)), v124);
							v131 = lda_u32(add64(a0, splat64(304u64 as u64)), v124);
							v133 = lda_u32(add64(a1, splat64(12u64 as u64)), v124);
							v135 = lda_u32(add64(a0, splat64(312u64 as u64)), v124);
							v142 = lda_u64_o(add64(v129, cat_w(add_r(v131, mul_r(splat(8u32 as u32), add_r(mul_r(v133, v135), a2))), R([vdupq_n_u32(0); 2]))), v124);
							v143 = bsl_w(v124, v142, v117);
							v144 = orr_r(v116, v124);
							(v147, v148) = (v144, v143);
							break 'b19;
						} else {
							(v147, v148) = (v116, v117);
							break 'b19;
						}
					}
					v149 = bic_r(v118, v147);
					v150 = any(&v149);
					if v150 {
						v153 = lda_u64(add64(a0, splat64(248u64 as u64)), v149);
						v155 = lda_u32(add64(a0, splat64(300u64 as u64)), v149);
						v157 = lda_u32(add64(a1, splat64(12u64 as u64)), v149);
						v159 = lda_u32(add64(a0, splat64(312u64 as u64)), v149);
						v167 = lda_u32_o(add64(v153, cat_w(add_r(v155, mul_r(splat(4u32 as u32), add_r(mul_r(v157, add_r(v159, splat(1u32 as u32))), a2))), R([vdupq_n_u32(0); 2]))), v149);
						v169 = bsl_w(v149, cat_w(v167, R([vdupq_n_u32(0); 2])), v148);
						v48 = v169;
						break 'b8;
					} else {
						v48 = v148;
						break 'b8;
					}
				} else {
					v48 = v117;
					break 'b8;
				}
			} else {
				v48 = v80;
				break 'b8;
			}
		} else {
			v48 = v37;
			break 'b8;
		}
	}
	return v48;
}

/// `wv_key_lowest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i44279f19cb18acb2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v20: i64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v35: R<2>;
	let mut v36: u32;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v41: R<4>;
	let mut v33: R<2>;
	let mut v42: bool;
	let mut v50: R<4>;
	let mut v51: R<4>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<4>;
	let mut v48: R<4>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<4>;
	let mut v71: R<2>;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v78: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<4>;
	let mut v99: R<2>;
	let mut v100: R<4>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: u64;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v104: R<4>;
	let mut v105: R<4>;
	let mut v108: R<4>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v152: u64;
	let mut v153: u64;
	let mut v157: u64;
	let mut v158: u64;
	let mut v109: bool;
	let mut v140: u32;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v166: R<4>;
	let mut v171: R<4>;
	let mut v173: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v111: R<4>;
	let mut v115: R<2>;
	let mut v116: R<4>;
	let mut v120: R<2>;
	let mut v125: R<4>;
	let mut v128: R<4>;
	let mut v180: bool;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<4>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v138: R<2>;
	let mut v186: R<2>;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v182: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: R<2>;
	let mut v196: bool;
	let mut v183: R<2>;
	let mut v205: R<2>;
	let mut v206: u32;
	let mut v207: R<2>;
	let mut v201: R<2>;
	let mut v208: bool;
	let mut v202: R<2>;
	let mut v203: bool;
	let mut v215: R<4>;
	let mut v216: R<4>;
	let mut v220: R<2>;
	let mut v223: R<2>;
	let mut v224: R<2>;
	let mut v225: bool;
	let mut v210: R<2>;
	let mut v317: R<2>;
	let mut v231: R<2>;
	let mut v232: R<4>;
	let mut v235: R<2>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: bool;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: R<2>;
	let mut v243: R<4>;
	let mut v244: R<4>;
	let mut v245: R<4>;
	let mut v246: R<4>;
	let mut v247: R<4>;
	let mut v251: R<2>;
	let mut v254: R<4>;
	let mut v256: R<2>;
	let mut v259: R<2>;
	let mut v260: bool;
	let mut v262: R<2>;
	let mut v265: R<2>;
	let mut v266: R<2>;
	let mut v267: R<2>;
	let mut v268: bool;
	let mut v271: R<2>;
	let mut v276: R<4>;
	let mut v277: R<4>;
	let mut v278: R<4>;
	let mut v282: R<2>;
	let mut v283: R<4>;
	let mut v287: R<2>;
	let mut v293: R<2>;
	let mut v296: R<2>;
	let mut v272: R<2>;
	let mut v273: bool;
	let mut v297: bool;
	let mut v314: u32;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: bool;
	let mut v305: R<4>;
	let mut v306: R<4>;
	let mut v307: R<4>;
	let mut v308: R<4>;
	let mut v309: R<4>;
	let mut v311: R<2>;
	'b4: {
		v4 = k;
		v20 = 0i64;
		v26 = ceq_r(a6, splat(4294967295u32 as u32));
		v27 = and_r(v4, v26);
		v28 = bic_r(v4, v27);
		v29 = any(&v28);
		if v29 {
			(v35, v36, v37, v38, v39, v40, v41) = (v28, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
			'l3: loop {
				'b9: {
					v42 = any(&v35);
					if v42 {
						v50 = add64(a0, splat64(176u64 as u64));
						v51 = lda_u64(v50, v35);
						v55 = lda_u32(add64(v51, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v35);
						v56 = clt_r(splat(v36 as u32), v55);
						v59 = and_r(v56, clt_r(v37, splat(2u32 as u32)));
						v60 = and_r(v35, v59);
						v61 = any(&v60);
						if v61 {
							'b16: {
								v64 = add64(a0, splat64(184u64 as u64));
								v65 = lda_u64(v64, v60);
								v66 = i4affa985f4d68392(cx, fp.wrapping_add(37376), v60, v65, a3, splat(v36 as u32));
								v67 = lda_u64(v50, v60);
								v71 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v36))) as u32));
								v74 = lda_u32(add64(v67, cat_w(v71, R([vdupq_n_u32(0); 2]))), v60);
								v75 = ceq_r(v66, splat(4294967295u32 as u32));
								v76 = cne_r(v74, splat(1u32 as u32));
								v78 = and_r(v76, cne_r(v74, splat(4u32 as u32)));
								v82 = orr_r(v75, and_r(v78, cne_r(v74, splat(5u32 as u32))));
								v83 = and_r(v60, v82);
								v84 = bic_r(v60, v83);
								v85 = bic_r(v84, v27);
								v86 = any(&v85);
								if v86 {
									'b19: {
										v90 = ceq_r(v74, splat(1u32 as u32));
										v91 = and_r(v85, v90);
										v92 = bic_r(v85, v90);
										v93 = any(&v91);
										if v93 {
											v104 = lda_u64(v64, v91);
											v105 = ib59000e67bc7a1be(cx, fp.wrapping_add(37376), v91, a0, v104, a3, a4, a5, splat(v36 as u32));
											v108 = v105;
											break 'b19;
										} else {
											v108 = splat64(v20 as u64);
											break 'b19;
										}
									}
									'b26: {
										v109 = any(&v92);
										if v109 {
											v111 = lda_u64(v50, v92);
											v115 = lda_u32(add64(v111, cat_w(add_r(v71, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v116 = cat_w(v115, R([vdupq_n_u32(0); 2]));
											v120 = lda_u32(add64(v111, cat_w(add_r(v71, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v92);
											v125 = bsl_w(v92, orr_r(v116, shl64(cat_w(v120, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v108);
											v128 = v125;
											break 'b26;
										} else {
											v128 = v108;
											break 'b26;
										}
									}
									v130 = ceq_r(v37, splat(0u32 as u32));
									v131 = and_r(v85, v130);
									v132 = bic_r(v85, v130);
									v133 = bsl_r(v131, v66, v38);
									v134 = bsl_w(v131, v128, v39);
									v135 = bsl_r(v132, v66, v40);
									v136 = bsl_w(v132, v128, v41);
									v138 = bsl_r(v85, add_r(v37, splat(1u32 as u32)), v37);
									(v96, v97, v98, v99, v100) = (v138, v133, v134, v135, v136);
									break 'b16;
								} else {
									(v96, v97, v98, v99, v100) = (v37, v38, v39, v40, v41);
									break 'b16;
								}
							}
							v101 = bic_r(v60, v27);
							v102 = any(&v101);
							if v102 {
								v140 = v36.wrapping_add(1u32);
								(v35, v36, v37, v38, v39, v40, v41) = (v101, v140, v96, v97, v98, v99, v100);
								continue 'l3;
							} else {
								(v44, v45, v46, v47, v48) = (v96, v97, v99, v98, v100);
								break 'b9;
							}
						} else {
							(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
							break 'b9;
						}
					} else {
						(v44, v45, v46, v47, v48) = (v37, v38, v40, v39, v41);
						break 'b9;
					}
				}
				if v29 {
					'b22: {
						v143 = fla((fp as u64).wrapping_add(11776), 368);
						v144 = fla((fp as u64).wrapping_add(23552), 368);
						v145 = (l64(a0)[first(&v28) & 7] as u64);
						v147 = eq64(a0, splat64(v145 as u64));
						v148 = bic_r(v28, v147);
						v149 = any(&v148);
						if v149 {
							v152 = (fp as u64).wrapping_add(23552);
							v153 = (fp as u64).wrapping_add(55296);
							id33025d4b61b02df(cx, fp.wrapping_add(37376), v28, a0, a6, v152.wrapping_sub(v153));
							break 'b22;
						} else {
							v157 = (fp as u64).wrapping_add(23552);
							v158 = (fp as u64).wrapping_add(55296);
							i37e4de58496ae7b5(cx, fp.wrapping_add(37376), v28, v145, a6, v157.wrapping_sub(v158));
							break 'b22;
						}
					}
					cpyb((fp as u64).wrapping_add(11776), (fp as u64).wrapping_add(23552), &v28, 368);
					v163 = fla((fp as u64).wrapping_add(12080), 368);
					stj_u32(v28, v44, |j| (((fp as u64).wrapping_add(12080)).wrapping_add(j as u64 * 368)) as *mut u8);
					v165 = fla((fp as u64).wrapping_add(12056), 368);
					v166 = cat_w(v45, R([vdupq_n_u32(0); 2]));
					stj_u64(v28, orr_r(v166, shl64(cat_w(v46, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(12056)).wrapping_add(j as u64 * 368)) as *mut u8);
					v171 = fla((fp as u64).wrapping_add(12040), 368);
					stj_u64(v28, v47, |j| (((fp as u64).wrapping_add(12040)).wrapping_add(j as u64 * 368)) as *mut u8);
					v173 = fla((fp as u64).wrapping_add(12048), 368);
					stj_u64(v28, v48, |j| (((fp as u64).wrapping_add(12048)).wrapping_add(j as u64 * 368)) as *mut u8);
					v175 = i00c399487507e71c(cx, fp.wrapping_add(37376), v28, v143);
					(v177, v178, v179) = (v28, v175, splat(4294967295u32 as u32));
					'l25: loop {
						'b31: {
							v180 = any(&v177);
							if v180 {
								v186 = cne_r(v178, splat(4294967295u32 as u32));
								v187 = and_r(v177, v186);
								v188 = any(&v187);
								if v188 {
									'b35: {
										v192 = cge_r(v178, v179);
										v193 = and_r(v187, v192);
										v194 = bic_r(v187, v193);
										v195 = bic_r(v194, v27);
										v196 = any(&v195);
										if v196 {
											(v205, v206, v207) = (v195, 0u32, splat(if true { u32::MAX } else { 0 }));
											'l34: loop {
												'b42: {
													v208 = any(&v205);
													if v208 {
														v215 = add64(a0, splat64(176u64 as u64));
														v216 = lda_u64(v215, v205);
														v220 = lda_u32(add64(v216, cat_w(add_r(a2, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v205);
														v223 = and_r(clt_r(splat(v206 as u32), v220), v207);
														v224 = and_r(v205, v223);
														v225 = any(&v224);
														if v225 {
															'b45: {
																v231 = add_r(a2, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v206))) as u32));
																v232 = lda_u64(v215, v224);
																v235 = lda_u32(add64(v232, cat_w(v231, R([vdupq_n_u32(0); 2]))), v224);
																v237 = ceq_r(v235, splat(3u32 as u32));
																v238 = and_r(v224, v237);
																v239 = bic_r(v224, v237);
																v240 = any(&v238);
																if v240 {
																	v243 = add64(a0, splat64(184u64 as u64));
																	v244 = lda_u64(v243, v238);
																	v245 = ib59000e67bc7a1be(cx, fp.wrapping_add(37376), v238, a0, v244, a3, a6, v178, splat(v206 as u32));
																	v246 = lda_u64(v243, v238);
																	v247 = lda_u64(v215, v238);
																	v251 = lda_u32(add64(v247, cat_w(add_r(v231, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v238);
																	v254 = ib59000e67bc7a1be(cx, fp.wrapping_add(37376), v238, a0, v246, a3, a6, v178, and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v251.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)));
																	v256 = bsl_r(v238, eq64(v245, v254), v207);
																	v259 = v256;
																	break 'b45;
																} else {
																	v259 = v207;
																	break 'b45;
																}
															}
															'b50: {
																v260 = any(&v239);
																if v260 {
																	'b51: {
																		v262 = ceq_r(v235, splat(4u32 as u32));
																		v265 = orr_r(v262, ceq_r(v235, splat(5u32 as u32)));
																		v266 = and_r(v239, v265);
																		v267 = bic_r(v239, v265);
																		v268 = any(&v266);
																		if v268 {
																			v276 = lda_u64(add64(a0, splat64(184u64 as u64)), v266);
																			v277 = ib59000e67bc7a1be(cx, fp.wrapping_add(37376), v266, a0, v276, a3, a6, v178, splat(v206 as u32));
																			v278 = lda_u64(v215, v266);
																			v282 = lda_u32(add64(v278, cat_w(add_r(v231, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
																			v283 = cat_w(v282, R([vdupq_n_u32(0); 2]));
																			v287 = lda_u32(add64(v278, cat_w(add_r(v231, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v266);
																			v293 = bsl_r(v266, eq64(v277, orr_r(v283, shl64(cat_w(v287, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64))), v259);
																			v296 = v293;
																			break 'b51;
																		} else {
																			v296 = v259;
																			break 'b51;
																		}
																	}
																	v297 = any(&v267);
																	if v297 {
																		v300 = ceq_r(v235, splat(1u32 as u32));
																		v301 = and_r(v267, v300);
																		v302 = any(&v301);
																		if v302 {
																			v305 = add64(a0, splat64(184u64 as u64));
																			v306 = lda_u64(v305, v301);
																			v307 = ib59000e67bc7a1be(cx, fp.wrapping_add(37376), v301, a0, v306, a3, a6, v178, splat(v206 as u32));
																			v308 = lda_u64(v305, v301);
																			v309 = ib59000e67bc7a1be(cx, fp.wrapping_add(37376), v301, a0, v308, a3, a4, a5, splat(v206 as u32));
																			v311 = bsl_r(v301, eq64(v307, v309), v296);
																			v271 = v311;
																			break 'b50;
																		} else {
																			v271 = v296;
																			break 'b50;
																		}
																	} else {
																		v271 = v296;
																		break 'b50;
																	}
																} else {
																	v271 = v259;
																	break 'b50;
																}
															}
															v272 = bic_r(v224, v27);
															v273 = any(&v272);
															if v273 {
																v314 = v206.wrapping_add(1u32);
																(v205, v206, v207) = (v272, v314, v271);
																continue 'l34;
															} else {
																v210 = v271;
																break 'b42;
															}
														} else {
															v210 = v207;
															break 'b42;
														}
													} else {
														v210 = v207;
														break 'b42;
													}
												}
												v211 = v210;
												v212 = and_r(v195, v211);
												v213 = bsl_r(v212, v178, v179);
												v201 = v213;
												break 'b35;
											}
										} else {
											v201 = v179;
											break 'b35;
										}
									}
									v202 = bic_r(v187, v27);
									v203 = any(&v202);
									if v203 {
										v317 = i00c399487507e71c(cx, fp.wrapping_add(37376), v202, v143);
										(v177, v178, v179) = (v202, v317, v201);
										continue 'l25;
									} else {
										v182 = v201;
										break 'b31;
									}
								} else {
									v182 = v179;
									break 'b31;
								}
							} else {
								v182 = v179;
								break 'b31;
							}
						}
						v183 = bsl_r(v28, v182, splat(4294967295u32 as u32));
						v33 = v183;
						break 'b4;
					}
				} else {
					v33 = splat(4294967295u32 as u32);
					break 'b4;
				}
			}
		} else {
			v33 = splat(4294967295u32 as u32);
			break 'b4;
		}
	}
	return v33;
}

/// `packed_get`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i446b86b0c6cf7d3f(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v9: R<2>;
	let mut v11: i64;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v18: R<4>;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v26: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v33: R<2>;
	let mut v34: R<4>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v38: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v60: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v69: R<4>;
	'b5: {
		v5 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v11 = 0i64;
		v12 = (l64(a0)[first(&v5) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v5, v14);
		v16 = any(&v15);
		if v16 {
			'b6: {
				v18 = i9948347530c41256(cx, fp.wrapping_add(2560), v5, a0, a2);
				v20 = lda_u32(add64(v18, splat64(4u64 as u64)), v5);
				v22 = ceq_r(v20, splat(0u32 as u32));
				v23 = and_r(v5, v22);
				v24 = any(&v23);
				if v24 {
					v30 = iffd5e19e62549a1e(cx, fp.wrapping_add(2560), v23, v18, a1);
					(v33, v34) = (v23, v30);
					break 'b6;
				} else {
					(v33, v34) = (v9, splat64(v11 as u64));
					break 'b6;
				}
			}
			v35 = bic_r(v5, v33);
			v36 = any(&v35);
			if v36 {
				v38 = i9948347530c41256(cx, fp.wrapping_add(2560), v35, a0, splat(0u32 as u32));
				v39 = iffd5e19e62549a1e(cx, fp.wrapping_add(2560), v35, v38, a1);
				v41 = iaa5081ff43ef57fb(cx, fp.wrapping_add(2560), v35, add64(v18, splat64(8u64 as u64)), a1);
				v43 = lda_u32(add64(v18, splat64(0u64 as u64)), v35);
				v45 = ceq_r(v43, splat(0u32 as u32));
				v46 = and_r(v35, v45);
				v48 = bsl_w(v46, add64(v41, v39), v34);
				v49 = orr_r(v33, v46);
				v50 = bic_r(v35, v49);
				v51 = any(&v50);
				if v51 {
					v55 = iaa5081ff43ef57fb(cx, fp.wrapping_add(2560), v50, add64(v18, splat64(72u64 as u64)), a1);
					v56 = cat_w(v43, R([vdupq_n_u32(0); 2]));
					v60 = add64(v55, and_r(v39, sub64(shlv64(splat64((1i64 as i64) as u64), and_r(lo::<2, 4>(v56), splat(63))), splat64((1i64 as i64) as u64))));
					v63 = add64(v41, sarv64(v39, and_r(lo::<2, 4>(v56), splat(63))));
					v65 = shlv64(v63, and_r(lo::<2, 4>(cat_w(v43, R([vdupq_n_u32(0); 2]))), splat(63)));
					v69 = bsl_w(v50, orr_r(v65, v60), v48);
					v28 = v69;
					break 'b5;
				} else {
					v28 = v48;
					break 'b5;
				}
			} else {
				v28 = v34;
				break 'b5;
			}
		} else {
			v26 = i26f25e37431c4cfd(cx, fp.wrapping_add(0), v5, v12, a1, a2);
			v28 = v26;
			break 'b5;
		}
	}
	return v28;
}

/// `src_place`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i4493d03ecc5ede8a(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>, a3: R<2>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v36: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v59: R<2>;
	let mut v64: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v97: R<2>;
	let mut v77: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v68: R<2>;
	v0 = k;
	v12 = mul_r(a4, splat(16u32 as u32));
	v14 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(v12); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), v12);
	v16 = mul_r(bsl_r(v0, { let w0 = words2(a5); let w1 = words2(a4); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32); j += 1; } _o }) }, R([vdupq_n_u32(0); 2])), a4);
	v21 = lda_u32_o(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), a5)), R([vdupq_n_u32(0); 2]))), v0);
	v23 = add_r(v14, sub_r(a5, v16));
	v26 = clt_r(sub_r(a3, v14), v12);
	v27 = bic_r(v0, v26);
	v29 = bsl_r(v27, add_r(v14, v12), a3);
	(v31, v32, v33) = (v0, v14, v23);
	'l1: loop {
		'b6: {
			v34 = any(&v31);
			if v34 {
				v39 = clt_r(v32, v29);
				v40 = and_r(v31, v39);
				v41 = any(&v40);
				if v41 {
					'b10: {
						v45 = ceq_r(v32, v16);
						v46 = and_r(v40, v45);
						v47 = bic_r(v40, v46);
						v48 = any(&v47);
						if v48 {
							v53 = clt_r(sub_r(v29, v32), a4);
							v54 = bic_r(v47, v53);
							v56 = bsl_r(v54, add_r(v32, a4), v29);
							(v61, v62, v63) = (v47, v32, v56);
							'l9: loop {
								'b17: {
									v64 = any(&v61);
									if v64 {
										v71 = clt_r(v62, v63);
										v72 = and_r(v61, v71);
										v73 = any(&v72);
										if v73 {
											v77 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v62, v63).0[r], vdupq_n_s32(-1)); r += 1; } R(_o) };
											v82 = lda_u32(add64(a1, cat_w(add_r(a2, mul_r(splat(4u32 as u32), v77)), R([vdupq_n_u32(0); 2]))), v72);
											v83 = ife2cf98a684c1e21(cx, fp.wrapping_add(19456), v72, a0, v82, v21);
											v84 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v83.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
											v85 = ceq_r(v83, splat((0i64 as i32) as u32));
											v89 = orr_r(v84, and_r(v85, clt_r(v82, v21)));
											v90 = and_r(v72, v89);
											v91 = bic_r(v72, v89);
											v93 = bsl_r(v90, add_r(v77, splat(1u32 as u32)), v62);
											v94 = bsl_r(v91, v77, v63);
											(v61, v62, v63) = (v72, v93, v94);
											continue 'l9;
										} else {
											break 'b17;
										}
									} else {
										break 'b17;
									}
								}
								v68 = bsl_r(v47, add_r(v33, sub_r(v62, v32)), v33);
								v59 = v68;
								break 'b10;
							}
						} else {
							v59 = v33;
							break 'b10;
						}
					}
					if v41 {
						v97 = add_r(v32, a4);
						(v31, v32, v33) = (v40, v97, v59);
						continue 'l1;
					} else {
						v36 = v59;
						break 'b6;
					}
				} else {
					v36 = v33;
					break 'b6;
				}
			} else {
				v36 = v33;
				break 'b6;
			}
		}
		return v36;
	}
}

/// `consolidate_seal_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i44d16826716f33ad(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v9: R<2>;
	let mut v52: u32;
	let mut v54: u32;
	let mut v55: u32;
	let mut v56: u64;
	let mut v57: u64;
	let mut v60: R<4>;
	let mut v61: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: u32;
	let mut v85: bool;
	let mut v92: bool;
	let mut v89: u32;
	let mut v90: bool;
	let mut v97: R<2>;
	let mut v102: u32;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: bool;
	let mut v117: u64;
	let mut v118: u64;
	let mut v122: u64;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: u32;
	let mut v127: u64;
	let mut v128: u64;
	let mut v129: u64;
	let mut v133: u64;
	let mut v134: u32;
	let mut v135: u64;
	let mut v137: u32;
	let mut v141: u64;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v148: u64;
	let mut v150: u64;
	let mut v152: u32;
	let mut v160: u32;
	let mut v161: u64;
	let mut v164: u64;
	let mut v166: u32;
	let mut v170: u64;
	let mut v172: u64;
	let mut v178: u64;
	let mut v180: u32;
	let mut v184: u32;
	v9 = k;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v54 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3 as u64)) as *const u32).read_unaligned();
	v56 = (fp as u64).wrapping_add(7936);
	v57 = (fp as u64).wrapping_add(55808);
	i9c8e94a77e689ade(cx, fp.wrapping_add(38912), v9, v56.wrapping_sub(v57));
	v60 = fla((fp as u64).wrapping_add(7936), 176);
	v61 = (l64(v60)[first(&v9) & 7] as u64);
	core::ptr::copy((v61 as u64) as *const u8, (v56 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(38912), v9, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(38912), v9, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v54) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v83 = v82.wrapping_add(360u64);
			v84 = (((v83 as u64)) as *const u32).read_unaligned();
			v85 = (v84 != 0u32);
			if v85 {
				v92 = v85;
				break 'b5;
			} else {
				v89 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v90 = (v89 != 0u32);
				v92 = v90;
				break 'b5;
			}
		}
		if v92 {
			return ;
		} else {
			v97 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v55) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v9, v104);
			v106 = bic_r(v9, v105);
			v107 = any(&v106);
			if v107 {
				v110 = cne_r(v97, splat(0u32 as u32));
				v111 = and_r(v106, v110);
				v112 = orr_r(v105, v111);
				v113 = bic_r(v106, v112);
				v114 = any(&v113);
				if v114 {
					'b14: {
						v117 = (fp as u64).wrapping_add(19968);
						v118 = (fp as u64).wrapping_add(58880);
						i8700638f15d95730(cx, fp.wrapping_add(38912), v113, v56, v71, v74, true, v117.wrapping_sub(v118));
						v122 = (((v117.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
						v124 = (((v117.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
						v125 = v71.wrapping_add(4u64);
						v126 = (((v125 as u64)) as *const u32).read_unaligned();
						v127 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v113, v56, v126);
						v128 = (fp as u64).wrapping_add(33792);
						v129 = (fp as u64).wrapping_add(41984);
						i8b1c1eabb9d53f55(cx, fp.wrapping_add(38912), v113, v127, v124, v128.wrapping_sub(v129));
						v133 = (((v128.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
						v134 = (((v125 as u64)) as *const u32).read_unaligned();
						v135 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v113, v56, v134);
						v137 = (((v122.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
						if ((v137 != 0u32)) {
							v141 = (fp as u64).wrapping_add(38912);
							core::ptr::copy((v128 as u64) as *const u8, (v141 as u64) as *mut u8, 64);
							v143 = (((v141 as u64)) as *const u64).read_unaligned();
							{ let mut b = bits(&v113); if b != 0 { let a = [(v143.wrapping_add(8u64) as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(5u32 as u32)); while b != 0 { let j = b.trailing_zeros() as usize; b &= b - 1; let _ = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o }; } } }
							break 'b14;
						} else {
							break 'b14;
						}
					}
					'b17: {
						v148 = (fp as u64).wrapping_add(38912);
						core::ptr::copy((v128 as u64) as *const u8, (v148 as u64) as *mut u8, 64);
						v150 = (((v148 as u64)) as *const u64).read_unaligned();
						v152 = (((v150.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v152 != 0u32)))) {
							i3239a3272e8594c6(cx, fp.wrapping_add(38912), v113, v117, v135);
							break 'b17;
						} else {
							break 'b17;
						}
					}
					'b20: {
						v160 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						v161 = if4d177b29973b08b(cx, fp.wrapping_add(38912), v113, v56, v160);
						ifa29346325a8c175(cx, fp.wrapping_add(38912), v113, v117, v128, v135, v161);
						core::ptr::copy((v128 as u64) as *const u8, (v148 as u64) as *mut u8, 64);
						v164 = (((v148 as u64)) as *const u64).read_unaligned();
						v166 = (((v164.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						if ((!((v166 != 0u32)))) {
							v170 = v82.wrapping_add(372u64);
							v172 = (((v135.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
							(((v170 as u64)) as *mut u32).write_unaligned(((v172 as u32)));
							break 'b20;
						} else {
							break 'b20;
						}
					}
					core::ptr::copy((v128 as u64) as *const u8, (v148 as u64) as *mut u8, 64);
					v178 = (((v148 as u64)) as *const u64).read_unaligned();
					v180 = (((v178.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					if ((v180 != 0u32)) {
						v184 = (((v133.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
						(((v83 as u64)) as *mut u32).write_unaligned(((2147483648u32 | v184)));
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
		}
	}
}

/// `ch_counted`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i452a6225912f6590(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> bool {
	let mut v2: R<2>;
	let mut v7: R<2>;
	let mut v16: bool;
	let mut v18: u32;
	let mut v22: u32;
	let mut v23: bool;
	let mut v28: u32;
	let mut v29: bool;
	let mut v32: bool;
	let mut v38: bool;
	let mut v40: u32;
	let mut v41: R<2>;
	let mut v42: bool;
	let mut v43: bool;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v54: bool;
	let mut v45: u32;
	let mut v49: u32;
	let mut v50: bool;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v69: u32;
	let mut v70: bool;
	let mut v73: bool;
	let mut v60: R<2>;
	let mut v61: bool;
	let mut v62: bool;
	let mut v79: u32;
	let mut v84: u32;
	let mut v88: u32;
	let mut v91: u32;
	let mut v96: u32;
	let mut v100: u32;
	let mut v63: R<2>;
	let mut v64: bool;
	let mut v106: u64;
	let mut v107: u32;
	let mut v119: u32;
	let mut v111: R<2>;
	let mut v113: u32;
	'b3: {
		v2 = k;
		v7 = R([vdupq_n_u32(0); 2]);
		v16 = false;
		v18 = 2784u32.wrapping_add(16u32.wrapping_mul(a3));
		v22 = (((a0.wrapping_add(((v18.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
		v23 = (v22 == 0u32);
		if v23 {
			v28 = (((a0.wrapping_add(((v18.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
			v29 = (v28 > 0u32);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v23;
			break 'b3;
		}
	}
	'b6: {
		if ((!v32)) {
			v38 = false;
			break 'b6;
		} else {
			'b10: {
				if ((0u32 < a1)) {
					(v40, v41, v42, v43) = (0u32, v7, false, v16);
					'l9: loop {
						'b13: {
							v45 = 2784u32.wrapping_add(16u32.wrapping_mul(v40));
							v49 = (((a0.wrapping_add(((v45.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v50 = (v49 == 0u32);
							if v50 {
								v69 = (((a0.wrapping_add(((v45.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v70 = (v69 > 0u32);
								v73 = v70;
								break 'b13;
							} else {
								v73 = v50;
								break 'b13;
							}
						}
						'b16: {
							if ((!v73)) {
								(v60, v61, v62) = (v41, v42, v43);
								break 'b16;
							} else {
								v79 = (((a0.wrapping_add(((v45 as u64))) as u64)) as *const u32).read_unaligned();
								v84 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v79)) as u64))) as u64)) as *const u32).read_unaligned();
								v88 = (((a0.wrapping_add(((v84.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								v91 = (((a0.wrapping_add(((v18 as u64))) as u64)) as *const u32).read_unaligned();
								v96 = (((a0.wrapping_add(((a2.wrapping_add(4u32.wrapping_mul(v91)) as u64))) as u64)) as *const u32).read_unaligned();
								v100 = (((a0.wrapping_add(((v96.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v88 != v100)) {
									(v60, v61, v62) = (v41, v42, v43);
									break 'b16;
								} else {
									v106 = a0.wrapping_add(((v45.wrapping_add(8u32) as u64)));
									v107 = (((v106 as u64)) as *const u32).read_unaligned();
									if ((((v107 & 2u32)) != 0u32)) {
										v111 = orr_r(v41, v2);
										(v60, v61, v62) = (v111, v42, false);
										break 'b16;
									} else {
										v113 = (((v106 as u64)) as *const u32).read_unaligned();
										if ((((v113 & 1u32)) != 0u32)) {
											(v60, v61, v62) = (v41, true, v43);
											break 'b16;
										} else {
											(v60, v61, v62) = (v41, v42, v43);
											break 'b16;
										}
									}
								}
							}
						}
						v63 = bic_r(v2, v60);
						v64 = any(&v63);
						if v64 {
							v119 = v40.wrapping_add(1u32);
							if v64 {
								if ((v119 < a1)) {
									(v40, v41, v42, v43) = (v119, v60, v61, v62);
									continue 'l9;
								} else {
									(v52, v53, v54) = (v60, v61, v62);
									break 'b10;
								}
							} else {
								(v52, v53, v54) = (v60, v61, v62);
								break 'b10;
							}
						} else {
							(v52, v53, v54) = (v60, v61, v62);
							break 'b10;
						}
					}
				} else {
					(v52, v53, v54) = (v7, false, v16);
					break 'b10;
				}
			}
			v55 = bic_r(v2, v52);
			v56 = if any(&v55) { v53 } else { v54 };
			v38 = v56;
			break 'b6;
		}
	}
	return v38;
}

/// `merge_sketch_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i452b219811fd532a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v10: u64;
	let mut v11: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u32;
	let mut v24: u64;
	let mut v25: u64;
	let mut v27: u64;
	let mut v29: u32;
	let mut v40: u32;
	let mut v33: u64;
	let mut v35: u64;
	let mut v36: u64;
	let mut v38: u32;
	'b3: {
		v3 = k;
		v10 = (fp as u64).wrapping_add(7424);
		v11 = (fp as u64).wrapping_add(46080);
		i8700638f15d95730(cx, fp.wrapping_add(26112), v3, a0, a1, a2, false, v10.wrapping_sub(v11));
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = a1.wrapping_add(4u64);
		v17 = (((v16 as u64)) as *const u32).read_unaligned();
		v18 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v3, a0, v17);
		v19 = (fp as u64).wrapping_add(21248);
		v20 = (fp as u64).wrapping_add(29184);
		i8b1c1eabb9d53f55(cx, fp.wrapping_add(26112), v3, v18, v15, v19.wrapping_sub(v20));
		v23 = (((v16 as u64)) as *const u32).read_unaligned();
		v24 = if4d177b29973b08b(cx, fp.wrapping_add(26112), v3, a0, v23);
		v25 = (fp as u64).wrapping_add(26112);
		core::ptr::copy((v19 as u64) as *const u8, (v25 as u64) as *mut u8, 64);
		v27 = (((v25 as u64)) as *const u64).read_unaligned();
		v29 = (((v27.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v29 != 0u32)) {
			v40 = 0u32;
			break 'b3;
		} else {
			v33 = (fp as u64).wrapping_add(26112);
			core::ptr::copy((v10 as u64) as *const u8, (v33 as u64) as *mut u8, 216);
			v35 = (fp as u64).wrapping_add(26296);
			v36 = (((v35 as u64)) as *const u64).read_unaligned();
			v38 = (((v36.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v40 = v38;
			break 'b3;
		}
	}
	return v40;
}

