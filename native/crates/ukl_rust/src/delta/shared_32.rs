//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `house_clear_inner`, called.
pub(super) unsafe fn i6d9c8e7923eec4a8(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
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
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v8, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v113 = (((v70.wrapping_add(148u64) as u64)) as *const u32).read_unaligned();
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

/// `po_free`, called.
pub(super) unsafe fn i6dccf071d6880e34(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v15: R<2>;
	let mut v24: R<4>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v33: u32;
	v1 = k;
	v8 = i93dfcbb6e7e20a31(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v1, a0, a1, a2);
	(v10, v11, v12) = (v1, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v19 = clt_r(splat(v11 as u32), v8);
				v20 = and_r(v10, v19);
				v21 = any(&v20);
				if v21 {
					v24 = fla((cx.fp as u64).wrapping_add(9984), 8);
					{ let i = words2(iota(0)); stj_u64(v20, splat64((0i64 as i64) as u64), |j| (((cx.fp as u64).wrapping_add(9984)).wrapping_add(i[j] as u64 * 8)) as *mut u8); }
					v26 = i4e8d0dbaa209b167(Cx { fp: cx.fp.wrapping_add(10752), ..cx }, v20, a0, a1, a2, v11, v24);
					v28 = ceq_r(v26, splat(6u32 as u32));
					v29 = and_r(v20, v28);
					v30 = bsl_r(v29, splat(1u32 as u32), v12);
					if v21 {
						v33 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v20, v33, v30);
						continue 'l1;
					} else {
						v15 = v30;
						break 'b6;
					}
				} else {
					v15 = v12;
					break 'b6;
				}
			} else {
				v15 = v12;
				break 'b6;
			}
		}
		return cne_r(v15, splat(0u32 as u32));
	}
}

/// `wv_put`, called.
pub(super) unsafe fn i6e527249f8034f58(cx: Cx, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v20: u32;
	let mut v24: R<2>;
	let mut v27: u32;
	let mut v28: u32;
	let mut v29: R<2>;
	let mut v31: R<4>;
	let mut v34: R<2>;
	let mut v36: R<4>;
	let mut v37: u32;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v66: R<2>;
	let mut v57: u32;
	let mut v61: R<2>;
	let mut v64: R<2>;
	let mut v80: R<2>;
	let mut v68: bool;
	let mut v70: u32;
	'b4: {
		v2 = k;
		v17 = a0.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v20 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v24 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v20 as u32), a3), splat(0u32 as u32))));
		if ((0u32 < v18)) {
			v27 = 0u32;
			'l3: loop {
				'b9: {
					v28 = 4u32.wrapping_mul(v27);
					v29 = add_r(v24, splat(v28 as u32));
					v31 = add64(splat64(a2 as u64), cat_w(v29, R([vdupq_n_u32(0); 2])));
					if ((v27 == 3u32)) {
						v66 = splat(0u32 as u32);
						break 'b9;
					} else {
						v57 = (((v17 as u64)) as *const u32).read_unaligned();
						v61 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v57 as u32), a1), splat(v27 as u32))));
						v64 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v61), 1);
						v66 = v64;
						break 'b9;
					}
				}
				{ let i = words2(v29); stj_u32(v2, v66, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				v68 = any(&v2);
				if v68 {
					v70 = v27.wrapping_add(1u32);
					if v68 {
						if ((v70 < v18)) {
							v27 = v70;
							continue 'l3;
						} else {
							break 'b4;
						}
					} else {
						break 'b4;
					}
				} else {
					break 'b4;
				}
			}
		} else {
			break 'b4;
		}
	}
	v34 = add_r(v24, splat(8u32 as u32));
	v36 = add64(splat64(a2 as u64), cat_w(v34, R([vdupq_n_u32(0); 2])));
	v37 = (((v17 as u64)) as *const u32).read_unaligned();
	v41 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v37 as u32), a1), splat(2u32 as u32))));
	v44 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	{ let i = words2(v34); stj_u32(v2, mul_r(v44, a4), |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		{ let i = words2(v80); stj_u32(v51, a6, |j| ((0u64.wrapping_add((a2 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
		return ;
	} else {
		return ;
	}
}

/// `consolidate_ranks`'s chunk of every lane.
pub(super) unsafe fn i6e56a07be986913e(cx: Cx) {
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
	ie089eb6cc79fa86c(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `po_price`, called.
pub(super) unsafe fn i6ed061a1977fe1ab(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: R<2>, a3: R<4>) {
	let mut v2: R<2>;
	let mut v14: R<2>;
	let mut v25: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v30: u32;
	let mut v32: i64;
	let mut v34: i64;
	let mut v35: R<4>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v41: R<4>;
	let mut v43: R<4>;
	let mut v45: R<4>;
	let mut v47: R<4>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v54: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: u32;
	let mut v61: R<2>;
	let mut v64: R<4>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: R<4>;
	let mut v75: R<4>;
	let mut v77: R<4>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: bool;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v100: R<4>;
	let mut v102: R<4>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: bool;
	let mut v110: R<4>;
	let mut v111: R<4>;
	let mut v112: R<2>;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v141: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: R<2>;
	let mut v149: R<4>;
	let mut v150: R<4>;
	let mut v152: R<4>;
	let mut v154: R<2>;
	let mut v156: R<4>;
	let mut v158: R<2>;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v172: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v173: R<2>;
	let mut v174: bool;
	let mut v184: R<2>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v192: R<4>;
	let mut v193: R<4>;
	let mut v194: R<4>;
	let mut v195: R<2>;
	let mut v196: R<2>;
	let mut v199: R<2>;
	let mut v202: R<2>;
	let mut v204: R<2>;
	let mut v205: R<2>;
	let mut v206: bool;
	let mut v209: R<4>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: bool;
	let mut v216: R<4>;
	let mut v218: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v227: R<2>;
	let mut v231: R<4>;
	let mut v232: R<4>;
	let mut v235: R<4>;
	let mut v237: R<2>;
	let mut v238: R<2>;
	let mut v239: bool;
	'b3: {
		v2 = k;
		v14 = R([vdupq_n_u32(0); 2]);
		v25 = (((a1.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
		v27 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v28 = (((a1 as u64)) as *const u64).read_unaligned();
		v30 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v32 = (((a1.wrapping_add(24u64) as u64)) as *const i64).read_unaligned();
		v34 = (((a1.wrapping_add(32u64) as u64)) as *const i64).read_unaligned();
		v35 = fla((cx.fp as u64).wrapping_add(9472), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v37 = fla((cx.fp as u64).wrapping_add(9480), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v39 = fla((cx.fp as u64).wrapping_add(9488), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v41 = fla((cx.fp as u64).wrapping_add(9496), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v43 = fla((cx.fp as u64).wrapping_add(9504), 48);
		{ let i = words2(iota(0)); stj_u64(v2, splat64(0u64 as u64), |j| (((cx.fp as u64).wrapping_add(9504)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v45 = fla((cx.fp as u64).wrapping_add(9512), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v47 = fla((cx.fp as u64).wrapping_add(9516), 48);
		{ let i = words2(iota(0)); stj_u32(v2, splat(0u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
		v49 = id25d5a13b22a9829(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v50 = fla((cx.fp as u64).wrapping_add(11264), 4);
		v51 = i4316b5051c3ffab3(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, splat64(a0 as u64), splat64(a1 as u64), a2, a3, v50);
		v52 = v27.wrapping_add(1448u32);
		v54 = add_r(splat(v52 as u32), mul_r(splat(4u32 as u32), a2));
		v57 = ld_u32((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v54), 1);
		v58 = ceq_r(v57, v51);
		v59 = v27.wrapping_add(936u32);
		v61 = add_r(splat(v59 as u32), mul_r(splat(8u32 as u32), a2));
		v64 = ld_u64((0u64.wrapping_add((v25 as u64))) as *const u8, ix_on(v2, v61), 1);
		v65 = i2c3952cdefd9898c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v2, a0, a1, a2);
		v66 = ceq_r(v65, R([vdupq_n_u32(0); 2]));
		v67 = v66;
		v68 = and_r(v2, v67);
		v69 = any(&v68);
		if v69 {
			v71 = i48776471cffe891a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v68, a0, splat64(v32 as u64), splat64(v34 as u64), a2);
			v72 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v68, a0, v30, v71);
			v73 = fla((cx.fp as u64).wrapping_add(32000), 80);
			i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v68, a0, v72);
			v75 = fla((cx.fp as u64).wrapping_add(44032), 80);
			cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v68, 80);
			v77 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v68, v73, v71, splat(4u32 as u32));
			v78 = i6cb1b1828b1e6a1d(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v68, v28, v77);
			v79 = bsl_r(v68, v78, v66);
			v82 = v79;
			break 'b3;
		} else {
			v82 = v66;
			break 'b3;
		}
	}
	'b6: {
		v83 = v82;
		v84 = and_r(v2, v83);
		v85 = any(&v84);
		if v85 {
			{ let i = words2(iota(0)); stj_u32(v84, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v88 = v58;
			v89 = and_r(v84, v88);
			v90 = bic_r(v84, v88);
			v92 = lt64(v64, splat64(65536u64 as u64));
			v93 = bic_r(v89, v92);
			{ let i = words2(iota(0)); stj_u64(v84, bsl_w(v90, splat64(65536u64 as u64), bsl_w(v93, splat64(65536u64 as u64), v64)), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			{ let i = words2(iota(0)); stj_u32(v84, orr_r(bsl_r(v90, splat(5u32 as u32), splat(7u32 as u32)), splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v100 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
			{ let i = words2(iota(0)); stj_u64(v84, v100, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
			v102 = fla((cx.fp as u64).wrapping_add(14336), 48);
			cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v84, 48);
			v106 = v84;
			break 'b6;
		} else {
			v106 = v14;
			break 'b6;
		}
	}
	v107 = bic_r(v2, v106);
	v108 = any(&v107);
	if v108 {
		'b11: {
			v110 = fla((cx.fp as u64).wrapping_add(12544), 4);
			v111 = fla((cx.fp as u64).wrapping_add(12800), 4);
			v112 = iccec8408042d3633(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v107, splat64(a0 as u64), splat64(a1 as u64), a2, v110, v111);
			v113 = ceq_r(v112, splat(4294967295u32 as u32));
			v114 = v113;
			v115 = and_r(v107, v114);
			v116 = any(&v115);
			if v116 {
				v119 = i48776471cffe891a(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v115, a0, splat64(v32 as u64), splat64(v34 as u64), a2);
				v120 = i43031069ae5f5d92(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v115, a0, v30, v119);
				v121 = fla((cx.fp as u64).wrapping_add(32000), 80);
				i100902b3b6838ee9(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v115, a0, v120);
				v123 = fla((cx.fp as u64).wrapping_add(44032), 80);
				cpyb((cx.fp as u64).wrapping_add(32000), (cx.fp as u64).wrapping_add(44032), &v115, 80);
				v125 = if44789cc00c93f01(Cx { fp: cx.fp.wrapping_add(35328), ..cx }, v115, v121, v119, splat(5u32 as u32));
				v126 = id25d5a13b22a9829(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v115, a0, a1, a2);
				v127 = if7db5af535b9c39b(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v115, v28, v125, v126);
				v129 = bsl_r(v115, cne_r(v127, splat(4294967295u32 as u32)), v113);
				v132 = v129;
				break 'b11;
			} else {
				v132 = v113;
				break 'b11;
			}
		}
		v133 = v132;
		v134 = and_r(v107, v133);
		v135 = fla((cx.fp as u64).wrapping_add(14336), 48);
		cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v134, 48);
		v137 = orr_r(v106, v134);
		v138 = bic_r(v107, v137);
		v139 = any(&v138);
		if v139 {
			'b18: {
				v141 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v143 = cne_r(v141, splat(4294967295u32 as u32));
				v144 = and_r(v138, v143);
				v145 = bic_r(v138, v143);
				v146 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12800)) as *const u32).add(4 * r))));
				v147 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(12544)) as *const u32).add(4 * r))));
				v148 = bsl_r(v145, v147, v146);
				v149 = fla((cx.fp as u64).wrapping_add(11520), 4);
				v150 = i24fbebba1c03e912(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, v49, v51, v149);
				{ let i = words2(iota(0)); stj_u32(v138, splat(1u32 as u32), |j| (((cx.fp as u64).wrapping_add(9516)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v152 = i4a3601b5696122ec(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, a0, v148, 0u64, 0u32);
				{ let i = words2(iota(0)); stj_u64(v138, v152, |j| (((cx.fp as u64).wrapping_add(9496)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v154 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11520)) as *const u32).add(4 * r))));
				v156 = iafc535524f483bd5(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, splat64(a0 as u64), v148, v150, v154, add64(v35, splat64(32u64 as u64)));
				{ let i = words2(iota(0)); stj_u64(v138, v156, |j| (((cx.fp as u64).wrapping_add(9472)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
				v158 = i2c3952cdefd9898c(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v138, a0, a1, a2);
				v160 = ceq_r(v158, R([vdupq_n_u32(0); 2]));
				v161 = and_r(v138, v160);
				v162 = any(&v161);
				if v162 {
					'b19: {
						{ let i = words2(iota(0)); stj_u64(v161, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						{ let i = words2(iota(0)); stj_u32(v161, splat(5u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						v167 = v58;
						v168 = and_r(v161, v167);
						v169 = any(&v168);
						if v169 {
							v177 = lt64(v64, splat64(65536u64 as u64));
							v178 = bic_r(v168, v177);
							{ let i = words2(iota(0)); stj_u64(v168, bsl_w(v178, splat64(65536u64 as u64), v64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							{ let i = words2(iota(0)); stj_u32(v168, splat(7u32 as u32), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
							break 'b19;
						} else {
							break 'b19;
						}
					}
					v184 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u32(v161, orr_r(v184, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v187 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v161, v187, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v161, 48);
					v190 = orr_r(v137, v161);
					v172 = v190;
					break 'b18;
				} else {
					v172 = v137;
					break 'b18;
				}
			}
			v173 = bic_r(v138, v172);
			v174 = any(&v173);
			if v174 {
				'b26: {
					v192 = ld_u64(((cx.fp as u64).wrapping_add(9496)) as *const u8, iota(0), 48);
					v193 = fla((cx.fp as u64).wrapping_add(13568), 4);
					v194 = i5aea4fc299f4a7b7(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v173, splat64(a0 as u64), splat64(a1 as u64), a2, v148, v51, v192, v193);
					v195 = v58;
					v196 = bic_r(v173, v195);
					{ let i = words2(iota(0)); stj_u64(v173, bsl_w(v196, v194, v64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v199 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(13568)) as *const u32).add(4 * r))));
					{ let i = words2(iota(0)); stj_u32(v173, bsl_r(v196, v199, splat(7u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v202 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v204 = cne_r(v202, splat(0u32 as u32));
					v205 = and_r(v173, v204);
					v206 = any(&v205);
					if v206 {
						'b27: {
							v209 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
							v211 = lt64(splat64(65536u64 as u64), v209);
							v212 = and_r(v205, v211);
							v213 = any(&v212);
							if v213 {
								{ let i = words2(iota(0)); stj_u64(v212, splat64(65536u64 as u64), |j| (((cx.fp as u64).wrapping_add(9480)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
								break 'b27;
							} else {
								break 'b27;
							}
						}
						v227 = ld_u32(((cx.fp as u64).wrapping_add(9512)) as *const u8, iota(0), 48);
						{ let i = words2(iota(0)); stj_u32(v205, orr_r(v227, splat(128u32 as u32)), |j| (((cx.fp as u64).wrapping_add(9512)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b26;
					} else {
						break 'b26;
					}
				}
				'b30: {
					v216 = ld_u64(((cx.fp as u64).wrapping_add(9480)) as *const u8, iota(0), 48);
					{ let i = words2(iota(0)); stj_u64(v173, v216, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
					v218 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(11264)) as *const u32).add(4 * r))));
					v220 = cne_r(v218, splat(0u32 as u32));
					v221 = bic_r(v173, v220);
					v222 = any(&v221);
					if v222 {
						v231 = id634ff69a65bd596(Cx { fp: cx.fp.wrapping_add(15872), ..cx }, v221, a0, a1, a2, a3, v194);
						v232 = bsl_w(v221, v231, splat64(18446744073709551615u64 as u64));
						v235 = v232;
						break 'b30;
					} else {
						v235 = splat64(18446744073709551615u64 as u64);
						break 'b30;
					}
				}
				'b33: {
					v237 = ne64(v235, splat64(18446744073709551615u64 as u64));
					v238 = and_r(v173, v237);
					v239 = any(&v238);
					if v239 {
						{ let i = words2(iota(0)); stj_u64(v238, v235, |j| (((cx.fp as u64).wrapping_add(9488)).wrapping_add(i[j] as u64 * 48)) as *mut u8); }
						break 'b33;
					} else {
						break 'b33;
					}
				}
				cpyb((cx.fp as u64).wrapping_add(14336), (cx.fp as u64).wrapping_add(9472), &v173, 48);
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

/// `wave_gate_gate_inner`, called.
pub(super) unsafe fn i6eea88b83c081980(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v19: R<2>;
	let mut v50: R<2>;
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
	let mut v103: R<2>;
	let mut v108: u32;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: bool;
	let mut v115: u32;
	let mut v116: bool;
	let mut v119: R<2>;
	let mut v131: R<2>;
	let mut v127: u32;
	let mut v129: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v132: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: bool;
	let mut v143: u32;
	let mut v144: u32;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v159: bool;
	let mut v148: R<2>;
	let mut v149: bool;
	let mut v171: u32;
	let mut v172: u64;
	let mut v181: u32;
	let mut v182: u64;
	let mut v184: u32;
	let mut v185: u64;
	let mut v186: u64;
	let mut v187: u32;
	let mut v369: u32;
	let mut v370: u64;
	let mut v372: u32;
	let mut v374: u32;
	let mut v375: u32;
	let mut v377: u32;
	let mut v192: u64;
	let mut v193: u32;
	let mut v382: u32;
	let mut v383: u64;
	let mut v385: u64;
	let mut v387: u32;
	let mut v388: bool;
	let mut v392: u32;
	let mut v393: bool;
	let mut v396: bool;
	let mut v198: u64;
	let mut v199: u32;
	let mut v397: R<2>;
	let mut v398: R<2>;
	let mut v400: u32;
	let mut v208: R<2>;
	let mut v209: u32;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v225: R<2>;
	let mut v226: R<2>;
	let mut v213: u32;
	let mut v215: u32;
	let mut v221: u32;
	let mut v227: R<2>;
	let mut v228: bool;
	let mut v232: R<2>;
	let mut v233: R<2>;
	let mut v238: bool;
	let mut v234: R<2>;
	let mut v235: bool;
	let mut v244: u32;
	let mut v245: u64;
	let mut v247: u32;
	let mut v248: bool;
	let mut v293: u32;
	let mut v252: u32;
	let mut v254: u32;
	let mut v258: u32;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v308: bool;
	let mut v314: R<2>;
	let mut v263: u32;
	let mut v266: u32;
	let mut v315: R<2>;
	let mut v316: R<2>;
	let mut v317: bool;
	let mut v268: u32;
	let mut v271: u64;
	let mut v272: u32;
	let mut v319: u64;
	let mut v320: u32;
	let mut v275: R<2>;
	let mut v278: R<2>;
	let mut v324: u64;
	let mut v325: u32;
	let mut v331: R<2>;
	let mut v332: R<2>;
	let mut v333: bool;
	let mut v338: u64;
	let mut v335: R<2>;
	let mut v345: R<2>;
	let mut v348: R<2>;
	let mut v281: R<2>;
	let mut v284: R<2>;
	let mut v336: bool;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v352: u32;
	let mut v357: R<2>;
	let mut v358: u64;
	let mut v363: u32;
	v19 = k;
	v50 = R([vdupq_n_u32(0); 2]);
	v71 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v73 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3 as u64)) as *const u32).read_unaligned();
	v75 = (cx.fp as u64).wrapping_add(7936);
	v76 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v78 = (cx.fp as u64).wrapping_add(40960);
	core::ptr::copy((v78 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	core::ptr::copy((v76 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v81 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, a27);
	if ((v81 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v85 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v19, a5, a3, v81);
			v89 = a1.wrapping_add((((v81.wrapping_mul(v71) as u64)).wrapping_mul(4u64)));
			v92 = a2.wrapping_add(((v81.wrapping_mul(v73) as u64)));
			v98 = ((v81.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v99 = a4.wrapping_add(v98);
			v100 = a5.wrapping_add(v98);
			v103 = add_r(splat(a27.wrapping_sub(v85).wrapping_mul(8u32) as u32), a28);
			v108 = (((v99.wrapping_add((((0u32.wrapping_add(v74) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v109 = cge_r(v103, splat(v108 as u32));
			v110 = v109;
			v111 = bic_r(v19, v110);
			v112 = any(&v111);
			if v112 {
				'b8: {
					v115 = (((v100.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v116 = (v115 != 0u32);
					if v116 {
						v131 = splat(if v116 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v127 = (((v100.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v129 = bsl_r(v111, splat(if ((v127 != 0u32)) { u32::MAX } else { 0 }), splat(if v116 { u32::MAX } else { 0 }));
						v131 = v129;
						break 'b8;
					}
				}
				v132 = bsl_r(v111, v131, v109);
				v119 = v132;
				break 'b7;
			} else {
				v119 = v109;
				break 'b7;
			}
		}
		v120 = v119;
		v121 = and_r(v19, v120);
		v122 = bic_r(v19, v121);
		v123 = any(&v122);
		if v123 {
			v135 = cne_r(v103, splat(0u32 as u32));
			v136 = and_r(v122, v135);
			v137 = orr_r(v121, v136);
			v138 = bic_r(v122, v137);
			v139 = any(&v138);
			if v139 {
				'b21: {
					'b20: {
						'b15: {
							v143 = (((v92.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v144 = (((v92 as u64)) as *const u32).read_unaligned();
							if ((v144 == 4u32)) {
								break 'b15;
							} else {
								if ((v144 == 3u32)) {
									break 'b15;
								} else {
									break 'b20;
								}
							}
						}
						v152 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v153 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v152);
						v155 = (((v153.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
						v159 = i083530d138557cc3(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v100, 10u32, ((384u32.wrapping_add(4u32.wrapping_mul(v155)) as u64)));
						if ((!v159)) {
							break 'b21;
						} else {
							if v139 {
								v171 = (((v89.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
								v172 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v171);
								(((v172.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(0u32);
								if ((v144 == 3u32)) {
									break 'b21;
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
					}
					if v139 {
						v181 = (((v89.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						v182 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v181);
						v184 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v185 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v138, v75, v184);
						v186 = v185.wrapping_add(352u64);
						v187 = (((v186 as u64)) as *const u32).read_unaligned();
						if ((v187 == 0u32)) {
							break 'b21;
						} else {
							v192 = v185.wrapping_add(356u64);
							v193 = (((v192 as u64)) as *const u32).read_unaligned();
							if ((v193 != 0u32)) {
								break 'b21;
							} else {
								if v139 {
									v198 = v185.wrapping_add(324u64);
									v199 = (((v198 as u64)) as *const u32).read_unaligned();
									if ((v199 != 0u32)) {
										(((v192 as u64)) as *mut u32).write_unaligned(1u32);
										break 'b21;
									} else {
										if v139 {
											'b48: {
												if v139 {
													(v208, v209, v210, v211) = (v138, 0u32, splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													'l47: loop {
														'b53: {
															v213 = v143.wrapping_mul(8u32).wrapping_add(v209);
															v215 = (((base_on(&v208, (v182.wrapping_add(324u64) as u64)) as u64)) as *const u32).read_unaligned();
															v221 = (((base_on(&v208, (v182.wrapping_add(((v215.wrapping_add(128u32.wrapping_mul(v213)).wrapping_add(8u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
															if ((!((v221 != 0u32)))) {
																(v232, v233) = (v210, v211);
																break 'b53;
															} else {
																v238 = any(&v208);
																if v238 {
																	'b68: {
																		v244 = (((v89.wrapping_add((((2u32.wrapping_add(v209) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
																		v245 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v208, v75, v244);
																		v247 = (((v245.wrapping_add(328u64) as u64)) as *const u32).read_unaligned();
																		v248 = (v247 == 810440018u32);
																		if v248 {
																			v252 = (((v245.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
																			v254 = (((v245.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
																			if ((v252 < v254)) {
																				v258 = v252;
																				break 'b68;
																			} else {
																				v258 = v254;
																				break 'b68;
																			}
																		} else {
																			v258 = 0u32;
																			break 'b68;
																		}
																	}
																	'b76: {
																		if v248 {
																			v263 = (((v245.wrapping_add(340u64) as u64)) as *const u32).read_unaligned();
																			v266 = v263;
																			break 'b76;
																		} else {
																			v266 = 0u32;
																			break 'b76;
																		}
																	}
																	'b83: {
																		v268 = 384u32.wrapping_add(8u32.wrapping_mul(v209));
																		v271 = v185.wrapping_add(((v268.wrapping_add(4u32) as u64)));
																		v272 = (((v271 as u64)) as *const u32).read_unaligned();
																		if ((v266 > 0u32)) {
																			v275 = bsl_r(v208, splat(if true { u32::MAX } else { 0 }), v210);
																			v278 = v275;
																			break 'b83;
																		} else {
																			v278 = v210;
																			break 'b83;
																		}
																	}
																	'b92: {
																		if ((v258 > v272)) {
																			v281 = bsl_r(v208, splat(if true { u32::MAX } else { 0 }), v211);
																			v284 = v281;
																			break 'b92;
																		} else {
																			v284 = v211;
																			break 'b92;
																		}
																	}
																	if ((v144 == 2u32)) {
																		(((v185.wrapping_add(((v268 as u64))) as u64)) as *mut u32).write_unaligned(v272);
																		(((v271 as u64)) as *mut u32).write_unaligned(v258);
																		(v232, v233) = (v278, v284);
																		break 'b53;
																	} else {
																		(v232, v233) = (v278, v284);
																		break 'b53;
																	}
																} else {
																	(v232, v233) = (v210, v211);
																	break 'b53;
																}
															}
														}
														v234 = bic_r(v208, v137);
														v235 = any(&v234);
														if v235 {
															v293 = v209.wrapping_add(1u32);
															if v235 {
																if ((v293 < 8u32)) {
																	(v208, v209, v210, v211) = (v234, v293, v232, v233);
																	continue 'l47;
																} else {
																	(v225, v226) = (v232, v233);
																	break 'b48;
																}
															} else {
																(v225, v226) = (v232, v233);
																break 'b48;
															}
														} else {
															(v225, v226) = (v232, v233);
															break 'b48;
														}
													}
												} else {
													(v225, v226) = (splat(if false { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }));
													break 'b48;
												}
											}
											v227 = bic_r(v138, v137);
											v228 = any(&v227);
											if v228 {
												if ((v144 == 2u32)) {
													break 'b21;
												} else {
													if v228 {
														'b75: {
															v306 = v225;
															v307 = and_r(v227, v306);
															v308 = any(&v307);
															if v308 {
																(((v192 as u64)) as *mut u32).write_unaligned(2u32);
																v314 = v307;
																break 'b75;
															} else {
																v314 = v50;
																break 'b75;
															}
														}
														v315 = bic_r(v227, v314);
														v316 = bic_r(v315, v137);
														v317 = any(&v316);
														if v317 {
															'b90: {
																v319 = v185.wrapping_add(364u64);
																v320 = (((v319 as u64)) as *const u32).read_unaligned();
																if ((v320 == 1u32)) {
																	v324 = v185.wrapping_add(372u64);
																	v325 = (((v324 as u64)) as *const u32).read_unaligned();
																	(((v324 as u64)) as *mut u32).write_unaligned(0u32);
																	if ((v325 != 0u32)) {
																		v338 = v185.wrapping_add(368u64);
																		(((v338 as u64)) as *mut u32).write_unaligned(4294967295u32.wrapping_sub(v325));
																		v335 = v316;
																		break 'b90;
																	} else {
																		(((v319 as u64)) as *mut u32).write_unaligned(2u32);
																		v335 = v316;
																		break 'b90;
																	}
																} else {
																	'b91: {
																		(((v319 as u64)) as *mut u32).write_unaligned(0u32);
																		v331 = ceq_r(v226, R([vdupq_n_u32(0); 2]));
																		v332 = and_r(v316, v331);
																		v333 = any(&v332);
																		if v333 {
																			(((v192 as u64)) as *mut u32).write_unaligned(1u32);
																			v345 = orr_r(v314, v332);
																			v348 = v345;
																			break 'b91;
																		} else {
																			v348 = v314;
																			break 'b91;
																		}
																	}
																	v349 = bic_r(v316, v348);
																	v350 = bic_r(v349, v137);
																	v335 = v350;
																	break 'b90;
																}
															}
															v336 = any(&v335);
															if v336 {
																v352 = (((v186 as u64)) as *const u32).read_unaligned();
																if ((v352 >= 1024u32)) {
																	(((v192 as u64)) as *mut u32).write_unaligned(1u32);
																	{ let a = [(v198 as u64); 8]; let xs = words2(splat(0u32 as u32)); let ys = words2(splat(6u32 as u32)); let b = bits(&v335); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
																	v358 = v100.wrapping_add(360u64);
																	(((v358 as u64)) as *mut u32).write_unaligned(((2147483648u32 | 6u32)));
																	break 'b21;
																} else {
																	if v336 {
																		v363 = (((v186 as u64)) as *const u32).read_unaligned();
																		(((v186 as u64)) as *mut u32).write_unaligned(v363.wrapping_add(1u32));
																		break 'b21;
																	} else {
																		break 'b21;
																	}
																}
															} else {
																break 'b21;
															}
														} else {
															break 'b21;
														}
													} else {
														break 'b21;
													}
												}
											} else {
												break 'b21;
											}
										} else {
											break 'b21;
										}
									}
								} else {
									break 'b21;
								}
							}
						}
					} else {
						break 'b21;
					}
				}
				v148 = bic_r(v138, v137);
				v149 = any(&v148);
				if v149 {
					v369 = (((v89.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v370 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v148, v75, v369);
					v372 = (((v92.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
					v374 = 320u32.wrapping_add(4u32.wrapping_mul(v372));
					v375 = v374.wrapping_add(4u32);
					v377 = (((v100.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					if ((v375 <= v377)) {
						'b40: {
							v382 = (((v89.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
							v383 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(24064), ..cx }, v148, v75, v382);
							v385 = v383.wrapping_add(((v374 as u64)));
							v387 = (((v370.wrapping_add(352u64) as u64)) as *const u32).read_unaligned();
							v388 = (v387 != 0u32);
							if v388 {
								v392 = (((v370.wrapping_add(356u64) as u64)) as *const u32).read_unaligned();
								v393 = (v392 == 0u32);
								v396 = v393;
								break 'b40;
							} else {
								v396 = v388;
								break 'b40;
							}
						}
						v397 = splat(if v396 { u32::MAX } else { 0 });
						v398 = bic_r(v148, v397);
						v400 = (words2(bsl_r(v398, splat(0u32 as u32), splat(1u32 as u32)))[first(&v148) & 7] as u32);
						(((v385 as u64)) as *mut u32).write_unaligned(v400);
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
		} else {
			return ;
		}
	}
}

/// `semi_change_semi_items_inner`, called.
pub(super) unsafe fn i6f0a0a98012f7235(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<2>) {
	let mut v6: R<2>;
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v46: u64;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: R<2>;
	let mut v53: bool;
	let mut v58: R<4>;
	let mut v60: u64;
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
	let mut v128: R<4>;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (cx.fp as u64).wrapping_add(7680);
	v44 = (cx.fp as u64).wrapping_add(13312);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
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
				v60 = (l64(v58)[first(&v52) & 7] as u64);
				v61 = ie6d46a4b828bedfc(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v52, v60);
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
			if v53 {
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
										v111 = bsl_r(v52, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v52, ceq_r(v113, R([vdupq_n_u32(0); 2])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v52, v103);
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
							v126 = bic_r(v52, v103);
							if v105 {
								v128 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v43 as u64); 8], &v104, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words2(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v52) & 7] as u32);
						i0dbac3a01379c123(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, v81, a3, v134);
						if v53 {
							v137 = v74.wrapping_add(1u32);
							if v53 {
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
		i19f46376ece71108(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v52, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_pscan_items_n`, called.
pub(super) unsafe fn i6f30b7c09be153a1(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v2: R<2>;
	let mut v10: u64;
	let mut v12: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: u32;
	let mut v26: u64;
	let mut v27: u64;
	let mut v29: u64;
	let mut v31: u32;
	let mut v36: u32;
	'b3: {
		v2 = k;
		v10 = (cx.fp as u64).wrapping_add(14336);
		iaa1062a0ffeed513(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, a1, a2, true);
		v12 = (cx.fp as u64).wrapping_add(46080);
		core::ptr::copy((v12 as u64) as *const u8, (v10 as u64) as *mut u8, 216);
		v15 = (((v10.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v16 = (cx.fp as u64).wrapping_add(21248);
		v17 = a1.wrapping_add(4u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v19 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v18);
		v20 = (cx.fp as u64).wrapping_add(23296);
		i68215ad20cd77c31(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, v19, v15);
		v22 = (cx.fp as u64).wrapping_add(29184);
		core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 64);
		core::ptr::copy((v20 as u64) as *const u8, (v16 as u64) as *mut u8, 64);
		v25 = (((v17 as u64)) as *const u32).read_unaligned();
		v26 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(26112), ..cx }, v2, a0, v25);
		v27 = (cx.fp as u64).wrapping_add(26112);
		core::ptr::copy((v16 as u64) as *const u8, (v27 as u64) as *mut u8, 64);
		v29 = (((v27 as u64)) as *const u64).read_unaligned();
		v31 = (((v29.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v31 != 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v36 = 1u32;
			break 'b3;
		}
	}
	return v36;
}

/// `consolidate_places`'s chunk of every lane.
pub(super) unsafe fn i6f5af98b762ac43f(cx: Cx) {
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
	i259afe47b8414acc(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `claim`, called.
pub(super) unsafe fn i6f6e77cf99b2c312(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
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
			v29 = if3c3f1fec38a7e9d(Cx { fp: cx.fp.wrapping_add(2560), ..cx }, v17, a0, a1, add64(v26, cat_w(a2, R([vdupq_n_u32(0); 2]))));
			v31 = ceq_r(v29, R([vdupq_n_u32(0); 2]));
			v32 = and_r(v17, v31);
			v33 = bsl_r(v32, splat(4294967295u32 as u32), v19);
			v34 = orr_r(v20, v32);
			v35 = bic_r(v17, v34);
			v36 = any(&v35);
			if v36 {
				v39 = { let a = [(v14 as u64); 8]; let xs = words2(v18); let ys = words2(add_r(v25, a2)); let b = bits(&v35); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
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

/// `k0_reindex`, called.
pub(super) unsafe fn i6f6ef0edf3e7f50a(cx: Cx, k: R<2>, a0: u64, a1: u32, a2: R<2>, a3: u32) {
	let mut v6: R<2>;
	let mut v23: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: bool;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: u32;
	let mut v46: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v36: bool;
	let mut v52: R<2>;
	let mut v56: u64;
	let mut v66: u32;
	let mut v67: u64;
	let mut v81: u32;
	let mut v87: u64;
	let mut v95: u32;
	let mut v103: u32;
	let mut v107: u32;
	let mut v118: u32;
	let mut v128: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v135: u32;
	let mut v138: u32;
	let mut v140: u32;
	v6 = k;
	v23 = a0.wrapping_add(352u64);
	v24 = (((v23 as u64)) as *const u64).read_unaligned();
	v26 = 384u32.wrapping_add(((v24 as u32)));
	(v28, v29) = (v6, a2);
	'l1: loop {
		'b6: {
			v30 = any(&v28);
			if v30 {
				v39 = clt_r(v29, splat(a1 as u32));
				v40 = and_r(v28, v39);
				v41 = any(&v40);
				if v41 {
					v44 = v26.wrapping_add(32u32);
					v46 = add_r(splat(v44 as u32), mul_r(splat(4u32 as u32), v29));
					{ let i = words2(v46); stj_u32(v40, splat(0u32 as u32), |j| ((0u64.wrapping_add((a0 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
					if v41 {
						v52 = add_r(v29, splat(a3 as u32));
						(v28, v29) = (v40, v52);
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
		'b13: {
			v34 = ceq_r(a2, splat(0u32 as u32));
			v35 = and_r(v6, v34);
			v36 = any(&v35);
			if v36 {
				'b15: {
					v56 = a0.wrapping_add(((v26 as u64)));
					(((v56 as u64)) as *mut u32).write_unaligned(0u32);
					(((a0.wrapping_add(((v26.wrapping_add(4u32) as u64))) as u64)) as *mut u32).write_unaligned(5u32);
					if v36 {
						v66 = 0u32;
						'l14: loop {
							v67 = v56.wrapping_add(8u64);
							(((v67.wrapping_add(((2u32.wrapping_mul(v66) as u64))) as u64)) as *mut u16).write_unaligned(0u16);
							if v36 {
								v95 = v66.wrapping_add(1u32);
								if v36 {
									if ((v95 < 4u32)) {
										v66 = v95;
										continue 'l14;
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
					} else {
						break 'b15;
					}
				}
				(((a0.wrapping_add(((v26.wrapping_add(24u32) as u64))) as u64)) as *mut u32).write_unaligned(a1);
				(((a0.wrapping_add(((v26.wrapping_add(28u32) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
				v81 = v26.wrapping_add(32u32);
				(((v23 as u64)) as *mut u64).write_unaligned(((v81.wrapping_add(4u32.wrapping_mul(a1)).wrapping_sub(384u32) as u64)));
				v87 = a0.wrapping_add(360u64);
				(((v87 as u64)) as *mut u64).write_unaligned(((v26 as u64)));
				(((a0.wrapping_add(368u64) as u64)) as *mut u64).write_unaligned(0u64);
				if v36 {
					if ((384u32 < v26)) {
						v103 = 384u32;
						'l26: loop {
							'b31: {
								v107 = (((a0.wrapping_add(((v103.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								if ((v107 <= 4u32)) {
									v118 = (((a0.wrapping_add(((v103 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v118 != 4294967295u32)) {
										i584233b67fc90e6a(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v35, a0, v103);
										break 'b31;
									} else {
										break 'b31;
									}
								} else {
									break 'b31;
								}
							}
							if v36 {
								v128 = (((a0.wrapping_add(((v103.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v132 = (((a0.wrapping_add(((v103.wrapping_add(28u32) as u64))) as u64)) as *const u32).read_unaligned();
								v133 = v103.wrapping_add(32u32);
								v135 = 4u32.wrapping_mul(v128).wrapping_add(7u32);
								v138 = v133.wrapping_add(((v135 & ((!7u32)))));
								v140 = v138.wrapping_add(8u32.wrapping_mul(v132));
								if v36 {
									if ((v140 < v26)) {
										v103 = v140;
										continue 'l26;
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
		return ;
	}
}

/// `consolidate_sort_inner`, called.
pub(super) unsafe fn i6f7c2f328f929736(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<2>) {
	let mut v5: R<2>;
	let mut v46: u32;
	let mut v48: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v53: u64;
	let mut v56: u32;
	let mut v60: u32;
	let mut v64: u64;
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
	let mut v109: R<4>;
	let mut v110: R<4>;
	let mut v112: R<4>;
	let mut v116: R<2>;
	let mut v117: u64;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: R<4>;
	let mut v125: R<4>;
	let mut v127: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	v5 = k;
	v46 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3 as u64)) as *const u32).read_unaligned();
	v50 = (cx.fp as u64).wrapping_add(7936);
	v51 = (cx.fp as u64).wrapping_add(13568);
	i3d46fec9996062f8(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v53 = (cx.fp as u64).wrapping_add(55808);
	core::ptr::copy((v53 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	core::ptr::copy((v51 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	v56 = icbc085ff8cb333e7(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, a27);
	if ((v56 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v60 = i39ce0dab43b7ecfd(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v5, a5, a3, v56);
			v64 = a1.wrapping_add((((v56.wrapping_mul(v46) as u64)).wrapping_mul(4u64)));
			v67 = a2.wrapping_add(((v56.wrapping_mul(v48) as u64)));
			v73 = ((v56.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v78 = add_r(splat(a27.wrapping_sub(v60).wrapping_mul(8u32) as u32), a28);
			v83 = (((v74.wrapping_add((((0u32.wrapping_add(v49) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v84 = cge_r(v78, splat(v83 as u32));
			v85 = v84;
			v86 = bic_r(v5, v85);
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
		v96 = and_r(v5, v95);
		v97 = bic_r(v5, v96);
		v98 = any(&v97);
		if v98 {
			v109 = fla((cx.fp as u64).wrapping_add(19968), 216);
			v110 = fla((cx.fp as u64).wrapping_add(26880), 216);
			ia3971b5ce5c0acda(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v64, v67, true);
			v112 = fla((cx.fp as u64).wrapping_add(58880), 216);
			cpyb((cx.fp as u64).wrapping_add(26880), (cx.fp as u64).wrapping_add(58880), &v97, 216);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26880), &v97, 216);
			v116 = ld_u32(((cx.fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
			v117 = v64.wrapping_add(4u64);
			v118 = (((v117 as u64)) as *const u32).read_unaligned();
			v119 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v118);
			v120 = fla((cx.fp as u64).wrapping_add(35840), 64);
			i48db5d7714964cb4(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v119, v116);
			v122 = fla((cx.fp as u64).wrapping_add(41984), 64);
			cpyb((cx.fp as u64).wrapping_add(35840), (cx.fp as u64).wrapping_add(41984), &v97, 64);
			v125 = ld_u64(((cx.fp as u64).wrapping_add(35840).wrapping_add(0u64)) as *const u8, iota(0), 64);
			v127 = ld_u32(((cx.fp as u64).wrapping_add(35840).wrapping_add(16u64)) as *const u8, iota(0), 64);
			v128 = (((v117 as u64)) as *const u32).read_unaligned();
			v129 = i5c1fe0f335e0e672(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v50, v128);
			v130 = i144b127a42495144(Cx { fp: cx.fp.wrapping_add(38912), ..cx }, v97, v109, v116, v78);
			sta_u32(add64(v125, cat_w(add_r(v127, mul_r(splat(4u32 as u32), v130)), R([vdupq_n_u32(0); 2]))), v97, v78);
			return ;
		} else {
			return ;
		}
	}
}

/// `probe_val`, called.
pub(super) unsafe fn i6fa7e84a90514410(cx: Cx, k: R<2>, a0: u64, a1: u32) -> i64 {
	let mut v2: R<2>;
	let mut v15: u64;
	let mut v16: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v26: i64;
	let mut v31: i64;
	let mut v29: i64;
	let mut v33: u64;
	let mut v34: u32;
	let mut v39: i64;
	let mut v41: u64;
	let mut v43: u32;
	let mut v45: u64;
	let mut v51: i64;
	'b7: {
		v2 = k;
		v15 = a0.wrapping_add(176u64);
		v16 = (((v15 as u64)) as *const u64).read_unaligned();
		if ((v16 == 0u64)) {
			if ((a1 == 0u32)) {
				v26 = (((a0.wrapping_add(264u64) as u64)) as *const i64).read_unaligned();
				v31 = v26;
				break 'b7;
			} else {
				v29 = (((a0.wrapping_add(272u64) as u64)) as *const i64).read_unaligned();
				v31 = v29;
				break 'b7;
			}
		} else {
			v21 = a0.wrapping_add(300u64);
			v22 = (((v21 as u64)) as *const u32).read_unaligned();
			if ((v22 != 4294967295u32)) {
				v33 = (((v15 as u64)) as *const u64).read_unaligned();
				v34 = (((v21 as u64)) as *const u32).read_unaligned();
				v39 = (((v33.wrapping_add(((v34.wrapping_add(8u32.wrapping_mul(a1)) as u64))) as u64)) as *const i64).read_unaligned();
				v31 = v39;
				break 'b7;
			} else {
				v41 = (((v15 as u64)) as *const u64).read_unaligned();
				v43 = (((a0.wrapping_add(296u64) as u64)) as *const u32).read_unaligned();
				v45 = (((a0.wrapping_add(288u64) as u64)) as *const u64).read_unaligned();
				v51 = i43a07b67cb6eb116(Cx { fp: cx.fp.wrapping_add(1024), ..cx }, v2, v41, v43, ((((v45.wrapping_shr(((4u32.wrapping_mul(a1) as u64)) as u32) as u32)) & 15u32)));
				v31 = v51;
				break 'b7;
			}
		}
	}
	return v31;
}

/// `src_diff`, called.
pub(super) unsafe fn i6fbe8e30083719ae(cx: Cx, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v7: i32;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v20: R<4>;
	let mut v22: R<4>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: R<4>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v45: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v68: R<4>;
	let mut v74: R<2>;
	let mut v77: R<2>;
	let mut v63: R<2>;
	let mut v79: R<2>;
	'b3: {
		v1 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v7 = 0i32;
		v13 = add64(a0, splat64(176u64 as u64));
		v14 = lda_u64(v13, v1);
		v16 = ne64(v14, splat64(0u64 as u64));
		v17 = and_r(v1, v16);
		v18 = any(&v17);
		if v18 {
			v20 = lda_u64(v13, v17);
			v22 = lda_u64(add64(v20, splat64(600u64 as u64)), v17);
			v28 = lda_u32(add64(v20, add64(v22, cat_w(mul_r(splat(4u32 as u32), a1), R([vdupq_n_u32(0); 2])))), v17);
			(v31, v32) = (v17, v28);
			break 'b3;
		} else {
			(v31, v32) = (v5, splat(v7 as u32));
			break 'b3;
		}
	}
	'b8: {
		v33 = bic_r(v1, v31);
		v34 = any(&v33);
		if v34 {
			'b11: {
				v36 = fla((cx.fp as u64).wrapping_add(7168), 4);
				v37 = fla((cx.fp as u64).wrapping_add(7424), 1);
				v38 = fla((cx.fp as u64).wrapping_add(10240), 80);
				ie490cef929c7cf34(Cx { fp: cx.fp.wrapping_add(13312), ..cx }, v33, a0, a1, v36, v37);
				v40 = fla((cx.fp as u64).wrapping_add(29696), 80);
				cpyb((cx.fp as u64).wrapping_add(10240), (cx.fp as u64).wrapping_add(29696), &v33, 80);
				v43 = ld_u64(((cx.fp as u64).wrapping_add(10240).wrapping_add(0u64)) as *const u8, iota(0), 80);
				v45 = ld_u32(((cx.fp as u64).wrapping_add(10240).wrapping_add(44u64)) as *const u8, iota(0), 80);
				v47 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(10240).wrapping_add(64u64)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
				v48 = cne_r(ld_u8(((cx.fp as u64).wrapping_add(7424)) as *const u8, iota(0), 1), R([vdupq_n_u32(0); 2]));
				v49 = v48;
				v50 = bic_r(v33, v49);
				v51 = any(&v50);
				if v51 {
					'b12: {
						v56 = v47;
						v57 = and_r(v50, v56);
						v58 = bic_r(v50, v56);
						v59 = any(&v57);
						if v59 {
							v65 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((cx.fp as u64).wrapping_add(7168)) as *const u32).add(4 * r))));
							v66 = sub_r(v65, v45);
							v68 = lda_u64(add64(v43, splat64(600u64 as u64)), v57);
							v74 = lda_u32(add64(v43, add64(v68, cat_w(mul_r(splat(4u32 as u32), v66), R([vdupq_n_u32(0); 2])))), v57);
							v77 = v74;
							break 'b12;
						} else {
							v77 = splat(v7 as u32);
							break 'b12;
						}
					}
					v79 = bsl_r(v50, bsl_r(v58, splat((1i64 as i32) as u32), v77), splat((-1i64 as i32) as u32));
					v62 = v79;
					break 'b11;
				} else {
					v62 = splat((-1i64 as i32) as u32);
					break 'b11;
				}
			}
			v63 = bsl_r(v33, v62, v32);
			v54 = v63;
			break 'b8;
		} else {
			v54 = v32;
			break 'b8;
		}
	}
	return v54;
}

/// `clif_f16_side`, called.
pub(super) unsafe fn i709cc0726c222ecd(cx: Cx, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v23: u32;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v37: R<2>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v47: R<2>;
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
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v94: R<2>;
	let mut v138: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v147: R<4>;
	let mut v149: R<4>;
	let mut v151: R<4>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v158: R<2>;
	let mut v159: R<2>;
	let mut v167: R<4>;
	let mut v168: R<4>;
	let mut v171: R<2>;
	let mut v99: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v106: R<2>;
	let mut v108: R<2>;
	let mut v109: R<2>;
	let mut v111: R<4>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v120: R<4>;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: u64;
	let mut v174: R<2>;
	'b3: {
		v5 = k;
		v23 = 4u32.wrapping_mul(a3);
		v29 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
		v35 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v23).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
		v37 = mul_r(R(core::array::from_fn(|r| vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))))), splat(4u32 as u32));
		v38 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, v37, 4u32);
		v39 = lo::<2, 4>(v38);
		v41 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v35, add_r(v37, splat(4u32 as u32)), 4u32);
		v42 = lo::<2, 4>(v41);
		v47 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
		v50 = sub_r(R(core::array::from_fn(|r| vshlq_u32(add_r(v47, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))))), v37);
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
			v69 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v59, a0, v29, bsl_r(v67, v42, v64), 2u32);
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
	v81 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v79, v42, v76), 2u32);
	v82 = lo::<2, 4>(v81);
	v84 = add_r(v39, mul_r(splat(2u32 as u32), v54));
	v87 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
	(v89, v90, v91) = (v5, v74, v74);
	'l4: loop {
		'b9: {
			v92 = any(&v89);
			if v92 {
				v133 = clt_r(v90, v82);
				v134 = and_r(v89, v133);
				v135 = any(&v134);
				if v135 {
					v138 = add_r(v84, v90);
					v140 = clt_r(v138, v42);
					v141 = bic_r(v134, v140);
					v143 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v134, a0, v29, bsl_r(v141, v42, v138), 8u32);
					v144 = orr_r(v143, splat64(9259542123273814144u64 as u64));
					v147 = sub64(v144, and_r(v87, splat64(((!9259542123273814144u64)) as u64)));
					v149 = and_r(mvn_r(v143), v87);
					v151 = mvn_r(eor_r(v143, v87));
					v155 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v149, and_r(v151, mvn_r(v147))));
					v156 = sub_r(v82, v90);
					v158 = cge_r(v156, splat(8u32 as u32));
					v159 = bic_r(v134, v158);
					v167 = bsl_w(v159, and_r(v155, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v156), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v155);
					v168 = { let w0 = l64(v167); r64(core::array::from_fn(|j| ((((w0[j] as u64)).count_ones() as u64) as u64))) };
					v171 = bsl_r(v134, add_r(v91, (lo::<2, 4>(v168))), v91);
					if v135 {
						v174 = add_r(v90, splat(8u32 as u32));
						(v89, v90, v91) = (v134, v174, v171);
						continue 'l4;
					} else {
						v94 = v171;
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
		v99 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
		v101 = (v23.wrapping_add(16u32) & 31u32);
		v103 = and_r(R(core::array::from_fn(|r| vshlq_u32(v99.0[r], vdupq_n_s32(-(((v101 as u32) % 32) as i32))))), splat(15u32 as u32));
		v106 = add_r(v39, mul_r(splat(2u32 as u32), sub_r(v54, splat(1u32 as u32))));
		v108 = clt_r(v106, v42);
		v109 = bic_r(v5, v108);
		v111 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v109, v42, v106), 2u32);
		v113 = add_r(v84, (lo::<2, 4>(v111)));
		v115 = add_r(v113, mul_r(v94, v103));
		v117 = clt_r(v115, v42);
		v118 = bic_r(v5, v117);
		v120 = id09e2513825d4dab(Cx { fp: cx.fp.wrapping_add(9216), ..cx }, v5, a0, v29, bsl_r(v118, v42, v115), 8u32);
		v122 = cge_r(v103, splat(8u32 as u32));
		v123 = bic_r(v5, v122);
		v124 = (!0u64);
		return and_r(v120, bsl_w(v123, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v103, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v124 as u64)));
	}
}

/// `clif_tape_number`, called.
pub(super) unsafe fn i70b6b4c1f8396125(cx: Cx, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ie0d8263241f0017f(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7abfe94acb253b84(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
			v20 = splat(v18 as u32);
			break 'b3;
		}
	}
	return v20;
}

