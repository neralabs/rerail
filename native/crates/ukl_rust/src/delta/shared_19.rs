//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use core::arch::aarch64::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::neon::w8::*;
use super::shared::*;

/// `replace_rows_header_inner`, called.
pub(super) unsafe extern "C" fn i39efe798a0653382(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v50: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v61: u64;
	let mut v62: u32;
	let mut v66: u32;
	let mut v70: u64;
	let mut v73: u64;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v83: u32;
	let mut v84: bool;
	let mut v91: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v96: R<2>;
	let mut v101: u32;
	let mut v103: R<2>;
	let mut v104: R<2>;
	let mut v105: R<2>;
	let mut v106: bool;
	let mut v109: u32;
	let mut v115: u64;
	let mut v116: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u64;
	let mut v125: u64;
	let mut v145: u32;
	let mut v128: u32;
	let mut v137: u32;
	let mut v138: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u64;
	let mut v131: u64;
	let mut v132: u64;
	let mut v134: u32;
	let mut v151: u32;
	v6 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (fp as u64).wrapping_add(7936);
	v55 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v57 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v61 = (((v55.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v62 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v6[0], v6[1], a27);
	if ((v62 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v66 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v6[0], v6[1], v62);
			v70 = a1.wrapping_add((((v62.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v73 = a2.wrapping_add(((v62.wrapping_mul(v52) as u64)));
			v79 = ((v62.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v80 = a4.wrapping_add(v79);
			v81 = a5.wrapping_add(v79);
			v83 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v84 = (v83 != 0u32);
			if v84 {
				v91 = v84;
				break 'b5;
			} else {
				v88 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v89 = (v88 != 0u32);
				v91 = v89;
				break 'b5;
			}
		}
		if v91 {
			return ;
		} else {
			v96 = add_r(splat(a27.wrapping_sub(v66).wrapping_mul(8u32) as u32), a28);
			v101 = (((v80.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v103 = cge_r(v96, splat(v101 as u32));
			v104 = and_r(v6, v103);
			v105 = bic_r(v6, v104);
			v106 = any(&v105);
			if v106 {
				v109 = (((v73.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((((v109.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					'b16: {
						v115 = v70.wrapping_add(8u64);
						v116 = (((v115 as u64)) as *const u32).read_unaligned();
						v117 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v105[0], v105[1], v54, v116);
						v119 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
						v120 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v105[0], v105[1], v54, v119);
						v122 = (((v73.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
						v125 = v120.wrapping_add(((((v122 as u32)) as u64)));
						if v106 {
							v145 = 128u32.checked_div(4u32).unwrap_or(0);
							if ((0u32 < v145)) {
								v128 = 0u32;
								'l17: loop {
									v131 = (344u32.wrapping_add(4u32.wrapping_mul(v128)) as u64);
									v132 = v117.wrapping_add(v131);
									v134 = (((v125.wrapping_add(v131) as u64)) as *const u32).read_unaligned();
									(((v132 as u64)) as *mut u32).write_unaligned(v134);
									if v106 {
										v151 = v128.wrapping_add(1u32);
										if v106 {
											if ((v151 < v145)) {
												v128 = v151;
												continue 'l17;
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
					v137 = (((v115 as u64)) as *const u32).read_unaligned();
					v138 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v105[0], v105[1], v54, v137);
					v139 = (((v115 as u64)) as *const u32).read_unaligned();
					v140 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v105[0], v105[1], v61, v139);
					v142 = (((v140.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v105[0], v105[1], v138, v142);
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

/// `rr_next`, called.
pub(super) unsafe extern "C" fn i3a0e522cecf660ef(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let a2 = R([a2_0, a2_1]);
	let mut v0: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v9: u64;
	let mut v10: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	v0 = k;
	v7 = a0.wrapping_add(8u64);
	v8 = (((v7 as u64)) as *const u64).read_unaligned();
	v9 = a0.wrapping_add(40u64);
	v10 = (((v7 as u64)) as *const u64).read_unaligned();
	v11 = i00809f5489442ba4(cx, fp.wrapping_add(1536), v0[0], v0[1], v8, v9, v10, a2[0], a2[1]);
	v12 = (((v7 as u64)) as *const u64).read_unaligned();
	v13 = (((v7 as u64)) as *const u64).read_unaligned();
	v14 = i00809f5489442ba4(cx, fp.wrapping_add(1536), v0[0], v0[1], v12, v9, v13, a1[0], a1[1]);
	v16 = clt_r(v11, v14);
	v17 = bic_r(v0, v16);
	return bsl_r(v17, splat(4294967295u32 as u32), v11);
}

/// `consolidate_enc_items`'s chunk of every lane.
pub(super) unsafe fn i3a1c5da46c69131f(cx: Cx) {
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
	i34562024f85ea981(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `drop_parts_drop_items`'s chunk of every lane.
pub(super) unsafe fn i3a51bc70db6a3341(cx: Cx) {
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
	ia7cc7b875775f731(cx, fp.wrapping_add(8192), v1[0], v1[1], v64[0], v64[1]);
	return;
}

/// `phase_dscan`, called.
pub(super) unsafe extern "C" fn i3a884ceed04371dd(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a3: u32, a4: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1]);
	let mut v2: R<2>;
	let mut v13: u64;
	let mut v16: R<4>;
	let mut v18: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: u32;
	let mut v25: R<4>;
	let mut v26: R<4>;
	let mut v27: R<4>;
	let mut v28: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v30: R<4>;
	let mut v43: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v58: R<4>;
	let mut v61: R<4>;
	let mut v91: R<4>;
	let mut v93: R<2>;
	let mut v99: R<4>;
	let mut v62: R<4>;
	let mut v63: R<4>;
	let mut v65: R<4>;
	let mut v68: R<4>;
	let mut v70: R<4>;
	let mut v71: R<4>;
	let mut v72: R<4>;
	let mut v74: R<4>;
	let mut v76: R<2>;
	let mut v80: R<4>;
	let mut v86: R<4>;
	let mut v88: u32;
	v2 = k;
	v13 = 0u64;
	v16 = lda_u64(a0, v2);
	v18 = lda_u32_o(add64(v16, splat64(0u64 as u64)), v2);
	v21 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(sub_r(add_r(v18, splat(64u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-6)); r += 1; } R(_o) };
	(v23, v24, v25, v26, v27) = (v2, 0u32, splat64(v13 as u64), splat64(v13 as u64), splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v28 = any(&v23);
			if v28 {
				v38 = clt_r(splat(v24 as u32), v21);
				v39 = and_r(v23, v38);
				v40 = any(&v39);
				if v40 {
					'b11: {
						v43 = add_r(splat(v24 as u32), a2);
						v45 = clt_r(v43, v21);
						v46 = and_r(v39, v45);
						v47 = bic_r(v39, v45);
						v48 = any(&v46);
						if v48 {
							v51 = lda_u64(a1, v46);
							v53 = lda_u32(add64(a1, splat64(12u64 as u64)), v46);
							v58 = lda_u64(add64(v51, cat_w(add_r(v53, mul_r(splat(8u32 as u32), v43)), R([vdupq_n_u32(0); 2]))), v46);
							v61 = v58;
							break 'b11;
						} else {
							v61 = splat64(v13 as u64);
							break 'b11;
						}
					}
					'b14: {
						v62 = bsl_w(v47, splat64(0u64 as u64), v61);
						v63 = fla((fp as u64).wrapping_add(7936), 4);
						i24f5d11ca8cbfe75(cx, fp.wrapping_add(9216), v39[0], v39[1], v62[0], v62[1], v62[2], v62[3], a2[0], a2[1], a3, a4);
						v65 = fla((fp as u64).wrapping_add(12288), 4);
						cpyw((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(12288), &v39, 16);
						v68 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(0u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v70 = { let lo: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let hi: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(7936).wrapping_add(256u64)).wrapping_add(128) as *const u32).add(4 * r)); r += 1; } R(_o) }; { let mut _o = [Z; 4]; let mut r = 0usize; while r < 4 { _o[r] = if r < 2 { lo.0[r] } else { hi.0[r - 2] }; r += 1; } R(_o) } };
						v71 = bsl_w(v39, v68, v25);
						v72 = bsl_w(v39, v70, v26);
						if v48 {
							v74 = lda_u64(a1, v46);
							v76 = lda_u32(add64(a1, splat64(12u64 as u64)), v46);
							v80 = add64(v74, cat_w(add_r(v76, mul_r(splat(8u32 as u32), v43)), R([vdupq_n_u32(0); 2])));
							sta_u64(v80, v46, add64(v27, v71));
							break 'b14;
						} else {
							break 'b14;
						}
					}
					v86 = bsl_w(v39, add64(v27, v72), v27);
					if v40 {
						v88 = v24.wrapping_add(a3);
						(v23, v24, v25, v26, v27) = (v39, v88, v71, v72, v86);
						continue 'l1;
					} else {
						v30 = v86;
						break 'b6;
					}
				} else {
					v30 = v27;
					break 'b6;
				}
			} else {
				v30 = v27;
				break 'b6;
			}
		}
		v32 = cne_r(a2, splat(0u32 as u32));
		v33 = and_r(v2, v32);
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v91 = lda_u64(a1, v34);
			v93 = lda_u32(add64(a1, splat64(12u64 as u64)), v34);
			sta_u64_o(add64(v91, cat_w(add_r(v93, mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 2]))), v34, v30);
			v99 = lda_u64(a0, v34);
			sta_u64_o(add64(v99, splat64(40u64 as u64)), v34, v30);
			return ;
		} else {
			return ;
		}
	}
}

/// `k0_doc`, called.
pub(super) unsafe extern "C" fn i3a9b6afd03d28fc9(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3: u32) {
	let k = R([k_0, k_1]);
	let mut v1: R<2>;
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
	let mut v58: u64;
	let mut v62: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v70: u64;
	let mut v72: u64;
	let mut v75: u64;
	let mut v77: u64;
	let mut v79: u64;
	v1 = k;
	v15 = 8u32.wrapping_mul(a3);
	v21 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(1u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v23 = ie1a04c412fb097b9(cx, fp.wrapping_add(17920), v1[0], v1[1], a0, ((v21 as u32)));
	v29 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(4u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v35 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v37 = ie1a04c412fb097b9(cx, fp.wrapping_add(17920), v1[0], v1[1], a0, ((v35 as u32)));
	v43 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v49 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(7u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v55 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v15.wrapping_add(3u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v57 = ie1a04c412fb097b9(cx, fp.wrapping_add(17920), v1[0], v1[1], a0, ((v55 as u32)));
	v58 = (fp as u64).wrapping_add(19712);
	(((v58 as u64)) as *mut u64).write_unaligned(v23.wrapping_add(((v29 as u64))));
	v62 = (fp as u64).wrapping_add(19720);
	(((v62 as u64)) as *mut u64).write_unaligned(v37.wrapping_add(((v43 as u64))));
	v66 = (fp as u64).wrapping_add(19728);
	(((v66 as u64)) as *mut u64).write_unaligned(v57);
	v68 = (fp as u64).wrapping_add(19736);
	(((v68 as u64)) as *mut u64).write_unaligned(a2);
	v70 = (fp as u64).wrapping_add(19744);
	(((v70 as u64)) as *mut u64).write_unaligned(0u64);
	v72 = (((v62 as u64)) as *const u64).read_unaligned();
	ife34cebf981b201c(cx, fp.wrapping_add(31232), v1[0], v1[1], v72, v49, v58.wrapping_add(40u64));
	v75 = (fp as u64).wrapping_add(25600);
	core::ptr::copy((v58 as u64) as *const u8, (v75 as u64) as *mut u8, 176);
	v77 = (fp as u64).wrapping_add(6400);
	core::ptr::copy((v75 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	v79 = (fp as u64).wrapping_add(12288);
	core::ptr::copy((v77 as u64) as *const u8, (v79 as u64) as *mut u8, 176);
	return ;
}

/// `k0_item`, called.
pub(super) unsafe extern "C" fn i3ad0464241f20591(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a3 = R([a3_0, a3_1]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let mut v15: R<2>;
	let mut v187: R<4>;
	let mut v188: u64;
	let mut v189: u64;
	let mut v190: R<4>;
	let mut v46: u32;
	let mut v47: R<4>;
	let mut v48: u64;
	let mut v50: R<4>;
	let mut v52: u32;
	let mut v53: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v59: R<2>;
	let mut v63: R<4>;
	let mut v64: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: u64;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: u64;
	let mut v88: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v91: bool;
	let mut v94: R<4>;
	let mut v98: R<4>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v110: R<4>;
	let mut v113: R<4>;
	let mut v115: R<2>;
	let mut v118: R<4>;
	let mut v120: R<2>;
	let mut v123: R<4>;
	let mut v125: R<2>;
	let mut v128: R<4>;
	let mut v130: R<2>;
	let mut v133: R<4>;
	let mut v135: R<2>;
	let mut v138: R<4>;
	let mut v140: R<2>;
	let mut v143: R<4>;
	let mut v145: R<2>;
	let mut v148: R<4>;
	let mut v150: R<2>;
	let mut v153: R<4>;
	let mut v155: R<2>;
	let mut v158: R<4>;
	let mut v160: R<2>;
	let mut v163: R<4>;
	let mut v165: R<2>;
	let mut v174: R<4>;
	let mut v175: R<2>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v185: R<2>;
	'b3: {
		v15 = k;
		v187 = fla((fp as u64).wrapping_add(0), 4);
		v188 = (fp as u64).wrapping_add(0);
		v189 = a5.wrapping_sub(v188);
		v190 = add64(v187, splat64(v189 as u64));
		v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v47 = { let c0: R<2> = splat(v46 as u32); if500a8bfd9163f74(cx, fp.wrapping_add(14336), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
		v48 = (((a2 as u64)) as *const u64).read_unaligned();
		v50 = { let c0: R<2> = splat(((v48 as u32)) as u32); if500a8bfd9163f74(cx, fp.wrapping_add(20992), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
		v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v53 = { let c0: R<2> = splat(v52 as u32); if500a8bfd9163f74(cx, fp.wrapping_add(14336), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], c0[0], c0[1]) };
		v55 = lda_u64_o(add64(v50, splat64(328u64 as u64)), v15);
		v56 = lo::<2, 4>(v55);
		v59 = add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), add_r(v56, splat(1u32 as u32))));
		v63 = add64(v47, cat_w(add_r(splat(436u32 as u32), mul_r(splat(4u32 as u32), v56)), R([vdupq_n_u32(0); 2])));
		v64 = lda_u32(v63, v15);
		v66 = add_r(v59, mul_r(splat(36u32 as u32), v64));
		v67 = mul_r(splat(2u32 as u32), a3);
		v73 = lda_u32_o(add64(v47, cat_w(add_r(v66, mul_r(splat(4u32 as u32), add_r(v67, splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v15);
		{ let v = v73; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v189 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v15, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v189 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v75 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v189 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		v76 = fla((fp as u64).wrapping_add(7936), 176);
		v77 = (l64(a0)[first(&v15) & 7] as u64);
		v79 = eq64(a0, splat64(v77 as u64));
		v80 = bic_r(v15, v79);
		v81 = (l64(v50)[first(&v15) & 7] as u64);
		v83 = eq64(v50, splat64(v81 as u64));
		v84 = bic_r(v15, v83);
		v85 = orr_r(v80, v84);
		v86 = (l64(v53)[first(&v15) & 7] as u64);
		v88 = eq64(v53, splat64(v86 as u64));
		v89 = bic_r(v15, v88);
		v90 = orr_r(v85, v89);
		v91 = any(&v90);
		if v91 {
			icb473749e777b506(cx, fp.wrapping_add(14336), v15[0], v15[1], a0[0], a0[1], a0[2], a0[3], v50[0], v50[1], v50[2], v50[3], v53[0], v53[1], v53[2], v53[3], v75[0], v75[1]);
			v94 = fla((fp as u64).wrapping_add(26624), 176);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		} else {
			if013838ade2fcf3e(cx, fp.wrapping_add(14336), v15[0], v15[1], v77, v81, v86, v75[0], v75[1]);
			v98 = fla((fp as u64).wrapping_add(26624), 176);
			cpyb((fp as u64).wrapping_add(7936), (fp as u64).wrapping_add(26624), &v15, 176);
			break 'b3;
		}
	}
	cpy(l64(a4), at((fp as u64).wrapping_add(7936), iota(0), 176), &v15, 176);
	v102 = add64(a4, splat64(176u64 as u64));
	v103 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v189 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	v110 = lda_u64_o(add64(v50, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v103), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v15);
	sta_u64(v102, v15, v110);
	v113 = add64(a4, splat64(184u64 as u64));
	v115 = lda_u32(add64(v47, splat64(388u64 as u64)), v15);
	sta_u64(v113, v15, cat_w(v115, R([vdupq_n_u32(0); 2])));
	v118 = add64(a4, splat64(192u64 as u64));
	v120 = lda_u32(add64(v47, splat64(392u64 as u64)), v15);
	sta_u64(v118, v15, cat_w(v120, R([vdupq_n_u32(0); 2])));
	v123 = add64(a4, splat64(200u64 as u64));
	v125 = lda_u32(add64(v47, splat64(396u64 as u64)), v15);
	sta_u64(v123, v15, cat_w(v125, R([vdupq_n_u32(0); 2])));
	v128 = add64(a4, splat64(208u64 as u64));
	v130 = lda_u32(add64(v47, splat64(412u64 as u64)), v15);
	sta_u64(v128, v15, cat_w(v130, R([vdupq_n_u32(0); 2])));
	v133 = add64(a4, splat64(216u64 as u64));
	v135 = lda_u32(add64(v47, splat64(416u64 as u64)), v15);
	sta_u64(v133, v15, cat_w(v135, R([vdupq_n_u32(0); 2])));
	v138 = add64(a4, splat64(224u64 as u64));
	v140 = lda_u32(add64(v47, splat64(400u64 as u64)), v15);
	sta_u64(v138, v15, cat_w(v140, R([vdupq_n_u32(0); 2])));
	v143 = add64(a4, splat64(232u64 as u64));
	v145 = lda_u32(add64(v47, splat64(404u64 as u64)), v15);
	sta_u64(v143, v15, cat_w(v145, R([vdupq_n_u32(0); 2])));
	v148 = add64(a4, splat64(240u64 as u64));
	v150 = lda_u32(add64(v47, splat64(408u64 as u64)), v15);
	sta_u64(v148, v15, cat_w(v150, R([vdupq_n_u32(0); 2])));
	v153 = add64(a4, splat64(248u64 as u64));
	v155 = lda_u32(add64(v47, splat64(420u64 as u64)), v15);
	sta_u64(v153, v15, cat_w(v155, R([vdupq_n_u32(0); 2])));
	v158 = add64(a4, splat64(256u64 as u64));
	v160 = lda_u32(add64(v47, splat64(424u64 as u64)), v15);
	sta_u64(v158, v15, cat_w(v160, R([vdupq_n_u32(0); 2])));
	v163 = add64(a4, splat64(264u64 as u64));
	v165 = lda_u32(add64(v47, splat64(428u64 as u64)), v15);
	sta_u64(v163, v15, cat_w(v165, R([vdupq_n_u32(0); 2])));
	sta_u64(add64(a4, splat64(272u64 as u64)), v15, v47);
	sta_u32(add64(a4, splat64(280u64 as u64)), v15, v56);
	sta_u32(add64(a4, splat64(284u64 as u64)), v15, a3);
	v174 = add64(a4, splat64(288u64 as u64));
	v175 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(0).wrapping_add((v189 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
	sta_u32(v174, v15, v175);
	v177 = lda_u32(v63, v15);
	v179 = add_r(v59, mul_r(splat(36u32 as u32), v177));
	v185 = lda_u32_o(add64(v47, cat_w(add_r(v179, mul_r(splat(4u32 as u32), add_r(v67, splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v15);
	return v185;
}

/// `runs_row_digest`, called.
pub(super) unsafe extern "C" fn i3af415ece6fee9e6(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> u64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v10: u32;
	let mut v13: u64;
	let mut v14: u32;
	let mut v20: u64;
	let mut v15: i64;
	let mut v17: u64;
	let mut v18: bool;
	let mut v21: u64;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (2611923443488327891u64, 0u32);
			'l3: loop {
				v15 = i02046eb0ff24ad87(cx, fp.wrapping_add(2048), v3[0], v3[1], a0, a1, v14);
				v17 = ica033577463d1101(cx, fp.wrapping_add(2048), v3[0], v3[1], 0u64, 0u32, v13, ((v15 as u64)));
				v18 = any(&v3);
				if v18 {
					v25 = v14.wrapping_add(1u32);
					if v18 {
						if ((v25 < v10)) {
							(v13, v14) = (v17, v25);
							continue 'l3;
						} else {
							v20 = v17;
							break 'b4;
						}
					} else {
						v20 = v17;
						break 'b4;
					}
				} else {
					v20 = v17;
					break 'b4;
				}
			}
		} else {
			v20 = 2611923443488327891u64;
			break 'b4;
		}
	}
	v21 = ica033577463d1101(cx, fp.wrapping_add(2048), v3[0], v3[1], 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wv_outputs`, called.
pub(super) unsafe extern "C" fn i3b429fefcf3681ba(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t, a2_0: uint32x4_t, a2_1: uint32x4_t, a2_2: uint32x4_t, a2_3: uint32x4_t, a3_0: uint32x4_t, a3_1: uint32x4_t, a3_2: uint32x4_t, a3_3: uint32x4_t, a4_0: uint32x4_t, a4_1: uint32x4_t, a4_2: uint32x4_t, a4_3: uint32x4_t, a5_0: uint32x4_t, a5_1: uint32x4_t, a5_2: uint32x4_t, a5_3: uint32x4_t, a6_0: uint32x4_t, a6_1: uint32x4_t, a6_2: uint32x4_t, a6_3: uint32x4_t, a7_0: uint32x4_t, a7_1: uint32x4_t, a7_2: uint32x4_t, a7_3: uint32x4_t, a8_0: uint32x4_t, a8_1: uint32x4_t, a9_0: uint32x4_t, a9_1: uint32x4_t, a10: u32, a11_0: uint32x4_t, a11_1: uint32x4_t, a11_2: uint32x4_t, a11_3: uint32x4_t, a12_0: uint32x4_t, a12_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let a2 = R([a2_0, a2_1, a2_2, a2_3]);
	let a3 = R([a3_0, a3_1, a3_2, a3_3]);
	let a4 = R([a4_0, a4_1, a4_2, a4_3]);
	let a5 = R([a5_0, a5_1, a5_2, a5_3]);
	let a6 = R([a6_0, a6_1, a6_2, a6_3]);
	let a7 = R([a7_0, a7_1, a7_2, a7_3]);
	let a8 = R([a8_0, a8_1]);
	let a9 = R([a9_0, a9_1]);
	let a11 = R([a11_0, a11_1, a11_2, a11_3]);
	let a12 = R([a12_0, a12_1]);
	let mut v6: R<2>;
	let mut v20: R<2>;
	let mut v27: u32;
	let mut v38: u64;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: u64;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: u64;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: u64;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: u64;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: u64;
	let mut v64: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: u64;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: u64;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: bool;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: bool;
	let mut v104: R<2>;
	let mut v105: u32;
	let mut v106: R<2>;
	let mut v107: bool;
	let mut v112: R<4>;
	let mut v113: R<2>;
	let mut v120: R<2>;
	let mut v122: R<2>;
	let mut v127: R<2>;
	let mut v131: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: bool;
	let mut v138: R<4>;
	let mut v139: u64;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: u64;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<2>;
	let mut v148: u64;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v158: u64;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v163: bool;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v168: R<2>;
	let mut v169: bool;
	let mut v179: R<4>;
	let mut v181: R<4>;
	let mut v183: R<2>;
	let mut v184: R<2>;
	let mut v185: R<2>;
	let mut v187: R<2>;
	let mut v194: R<2>;
	let mut v195: R<4>;
	let mut v197: R<4>;
	let mut v198: R<4>;
	let mut v199: u64;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: u64;
	let mut v205: R<2>;
	let mut v206: R<2>;
	let mut v207: R<2>;
	let mut v208: u64;
	let mut v210: R<2>;
	let mut v211: R<2>;
	let mut v212: R<2>;
	let mut v213: u64;
	let mut v215: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: bool;
	let mut v222: R<4>;
	let mut v226: R<4>;
	let mut v236: R<4>;
	let mut v237: R<4>;
	let mut v243: R<2>;
	let mut v244: R<4>;
	let mut v245: R<2>;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: bool;
	let mut v264: R<2>;
	let mut v265: R<2>;
	let mut v266: bool;
	let mut v260: R<2>;
	let mut v298: R<4>;
	let mut v299: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v311: R<2>;
	let mut v312: R<2>;
	let mut v313: R<2>;
	let mut v314: R<2>;
	let mut v304: R<2>;
	let mut v305: R<2>;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v309: R<2>;
	let mut v269: R<2>;
	let mut v270: R<2>;
	let mut v271: R<2>;
	let mut v272: bool;
	let mut v261: R<2>;
	let mut v315: bool;
	let mut v276: R<2>;
	let mut v277: R<2>;
	let mut v278: bool;
	let mut v281: R<2>;
	let mut v320: R<2>;
	let mut v321: R<2>;
	let mut v322: bool;
	let mut v317: R<2>;
	let mut v353: R<2>;
	let mut v356: R<2>;
	let mut v357: R<2>;
	let mut v358: bool;
	let mut v282: R<2>;
	let mut v283: bool;
	let mut v325: R<2>;
	let mut v326: R<2>;
	let mut v327: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: R<2>;
	let mut v332: bool;
	let mut v290: R<2>;
	let mut v292: R<2>;
	let mut v335: R<2>;
	let mut v338: R<2>;
	let mut v342: R<2>;
	let mut v348: R<2>;
	let mut v349: R<2>;
	let mut v350: R<2>;
	let mut v364: R<2>;
	'b5: {
		v6 = k;
		v20 = R([vdupq_n_u32(0); 2]);
		v27 = 0u32;
		v38 = (l64(a0)[first(&v6) & 7] as u64);
		v40 = eq64(a0, splat64(v38 as u64));
		v41 = bic_r(v6, v40);
		v42 = (l64(a1)[first(&v6) & 7] as u64);
		v44 = eq64(a1, splat64(v42 as u64));
		v45 = bic_r(v6, v44);
		v46 = orr_r(v41, v45);
		v47 = (l64(a2)[first(&v6) & 7] as u64);
		v49 = eq64(a2, splat64(v47 as u64));
		v50 = bic_r(v6, v49);
		v51 = orr_r(v46, v50);
		v52 = (l64(a3)[first(&v6) & 7] as u64);
		v54 = eq64(a3, splat64(v52 as u64));
		v55 = bic_r(v6, v54);
		v56 = orr_r(v51, v55);
		v57 = (l64(a4)[first(&v6) & 7] as u64);
		v59 = eq64(a4, splat64(v57 as u64));
		v60 = bic_r(v6, v59);
		v61 = orr_r(v56, v60);
		v62 = (l64(a5)[first(&v6) & 7] as u64);
		v64 = eq64(a5, splat64(v62 as u64));
		v65 = bic_r(v6, v64);
		v66 = orr_r(v61, v65);
		v67 = (l64(a6)[first(&v6) & 7] as u64);
		v69 = eq64(a6, splat64(v67 as u64));
		v70 = bic_r(v6, v69);
		v71 = orr_r(v66, v70);
		v72 = (l64(a7)[first(&v6) & 7] as u64);
		v74 = eq64(a7, splat64(v72 as u64));
		v75 = bic_r(v6, v74);
		v76 = orr_r(v71, v75);
		v77 = (l64(a11)[first(&v6) & 7] as u64);
		v79 = eq64(a11, splat64(v77 as u64));
		v80 = bic_r(v6, v79);
		v81 = orr_r(v76, v80);
		v82 = any(&v81);
		if v82 {
			'b8: {
				v86 = lda_u32_o(add64(a1, cat_w(a9, R([vdupq_n_u32(0); 2]))), v6);
				v87 = ceq_r(v86, splat(6u32 as u32));
				v90 = orr_r(v87, ceq_r(v86, splat(8u32 as u32)));
				v91 = and_r(v6, v90);
				v92 = any(&v91);
				if v92 {
					v99 = ne64(a11, splat64(0u64 as u64));
					v100 = and_r(v91, v99);
					v101 = any(&v100);
					if v101 {
						{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); i48eb38a36077d764(cx, fp.wrapping_add(33280), v100[0], v100[1], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a11[0], a11[1], a11[2], a11[3], a12[0], a12[1], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1]) };
						(v104, v105) = (v91, 1u32);
						break 'b8;
					} else {
						(v104, v105) = (v91, 1u32);
						break 'b8;
					}
				} else {
					(v104, v105) = (v20, v27);
					break 'b8;
				}
			}
			v106 = bic_r(v6, v104);
			v107 = any(&v106);
			if v107 {
				'b15: {
					v112 = add64(a7, splat64(324u64 as u64));
					v113 = lda_u32(v112, v106);
					v120 = lda_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v113, a8), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v106);
					v122 = lda_u32_o(add64(a1, splat64(488u64 as u64)), v106);
					v127 = lda_u32_o(add64(a1, cat_w(add_r(v122, mul_r(splat(4u32 as u32), v120)), R([vdupq_n_u32(0); 2]))), v106);
					v131 = lda_u32_o(add64(a1, cat_w(add_r(v127, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v106);
					v133 = cne_r(v131, splat(0u32 as u32));
					v134 = and_r(v106, v133);
					v135 = any(&v134);
					if v135 {
						'b16: {
							v138 = fla((fp as u64).wrapping_add(41728), 288);
							v139 = (l64(a0)[first(&v134) & 7] as u64);
							v141 = eq64(a0, splat64(v139 as u64));
							v142 = bic_r(v134, v141);
							v143 = (l64(a1)[first(&v134) & 7] as u64);
							v145 = eq64(a1, splat64(v143 as u64));
							v146 = bic_r(v134, v145);
							v147 = orr_r(v142, v146);
							v148 = (l64(a4)[first(&v134) & 7] as u64);
							v150 = eq64(a4, splat64(v148 as u64));
							v151 = bic_r(v134, v150);
							v152 = orr_r(v147, v151);
							v153 = (l64(a7)[first(&v134) & 7] as u64);
							v155 = eq64(a7, splat64(v153 as u64));
							v156 = bic_r(v134, v155);
							v157 = orr_r(v152, v156);
							v158 = (l64(a6)[first(&v134) & 7] as u64);
							v160 = eq64(a6, splat64(v158 as u64));
							v161 = bic_r(v134, v160);
							v162 = orr_r(v157, v161);
							v163 = any(&v162);
							if v163 {
								{ let c0: R<2> = splat(4294967295u32 as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); let c3: R<2> = splat(0u32 as u32); let c4: R<2> = splat(0u32 as u32); let c5: R<2> = splat(4294967295u32 as u32); iebd35e3020fbacf0(cx, fp.wrapping_add(60416), v134[0], v134[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3], a4[0], a4[1], a4[2], a4[3], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a6[0], a6[1], a6[2], a6[3], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1], c3[0], c3[1], c4[0], c4[1], c5[0], c5[1]) };
								v172 = fla((fp as u64).wrapping_add(79872), 288);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v134, 288);
								break 'b16;
							} else {
								i5f1712bafbdaa39b(cx, fp.wrapping_add(60416), v134[0], v134[1], v139, v143, v148, v153, a8[0], a8[1], v158, 4294967295u32, 4294967295u32, 0u32, 0u32, 0u32, 4294967295u32);
								v176 = fla((fp as u64).wrapping_add(79872), 288);
								cpyb((fp as u64).wrapping_add(41728), (fp as u64).wrapping_add(79872), &v134, 288);
								break 'b16;
							}
						}
						v179 = fla((fp as u64).wrapping_add(51200), 288);
						cpyb((fp as u64).wrapping_add(51200), (fp as u64).wrapping_add(41728), &v134, 288);
						v181 = fla((fp as u64).wrapping_add(10240), 288);
						cpyb((fp as u64).wrapping_add(10240), (fp as u64).wrapping_add(51200), &v134, 288);
						v183 = i7f61d2c010266e06(cx, fp.wrapping_add(33280), v134[0], v134[1], v181[0], v181[1], v181[2], v181[3], a5[0], a5[1], a5[2], a5[3], a9[0], a9[1], a11[0], a11[1], a11[2], a11[3], a12[0], a12[1]);
						v184 = bsl_r(v134, v183, splat(v105 as u32));
						v185 = orr_r(v104, v134);
						(v166, v167) = (v185, v184);
						break 'b15;
					} else {
						(v166, v167) = (v104, splat(v105 as u32));
						break 'b15;
					}
				}
				v168 = bic_r(v106, v166);
				v169 = any(&v168);
				if v169 {
					'b21: {
						v187 = lda_u32(v112, v168);
						v194 = lda_u32_o(add64(a7, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v187, a8), splat(1u32 as u32)))), R([vdupq_n_u32(0); 2]))), v168);
						v195 = fla((fp as u64).wrapping_add(19712), 176);
						v197 = lda_u64_o(add64(a6, splat64(24u64 as u64)), v168);
						v198 = fla((fp as u64).wrapping_add(25344), 176);
						v199 = (l64(a0)[first(&v168) & 7] as u64);
						v201 = eq64(a0, splat64(v199 as u64));
						v202 = bic_r(v168, v201);
						v203 = (l64(a2)[first(&v168) & 7] as u64);
						v205 = eq64(a2, splat64(v203 as u64));
						v206 = bic_r(v168, v205);
						v207 = orr_r(v202, v206);
						v208 = (l64(a3)[first(&v168) & 7] as u64);
						v210 = eq64(a3, splat64(v208 as u64));
						v211 = bic_r(v168, v210);
						v212 = orr_r(v207, v211);
						v213 = (l64(v197)[first(&v168) & 7] as u64);
						v215 = eq64(v197, splat64(v213 as u64));
						v216 = bic_r(v168, v215);
						v217 = orr_r(v212, v216);
						v218 = any(&v217);
						if v218 {
							iaf7b9138def19d08(cx, fp.wrapping_add(33280), v168[0], v168[1], a0[0], a0[1], a0[2], a0[3], a2[0], a2[1], a2[2], a2[3], v194[0], v194[1], a3[0], a3[1], a3[2], a3[3], v197[0], v197[1], v197[2], v197[3]);
							v222 = fla((fp as u64).wrapping_add(51200), 176);
							cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						} else {
							{ let c0: R<4> = splat64(v199 as u64); let c1: R<4> = splat64(v203 as u64); i0bb18e3a6cd5ad5c(cx, fp.wrapping_add(33280), v168[0], v168[1], c0[0], c0[1], c0[2], c0[3], c1[0], c1[1], c1[2], c1[3], v194[0], v194[1], v208, v213) };
							v226 = fla((fp as u64).wrapping_add(51200), 176);
							cpyb((fp as u64).wrapping_add(25344), (fp as u64).wrapping_add(51200), &v168, 176);
							break 'b21;
						}
					}
					'b24: {
						cpyb((fp as u64).wrapping_add(19712), (fp as u64).wrapping_add(25344), &v168, 176);
						v236 = lda_u64_o(add64(a2, cat_w(add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v194), splat(0u32 as u32)))), R([vdupq_n_u32(0); 2]))), v168);
						v237 = v236;
						if ((a10 == 1u32)) {
							break 'b24;
						} else {
							if ((a10 == 2u32)) {
								break 'b24;
							} else {
								if v169 {
									'b38: {
										if ((a10 == 3u32)) {
											v298 = i8c47cf3e60e2d2b2(cx, fp.wrapping_add(33280), v168[0], v168[1], a1[0], a1[1], a1[2], a1[3], v195[0], v195[1], v195[2], v195[3], v237[0], v237[1], v237[2], v237[3], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a9[0], a9[1]);
											v299 = lo::<2, 4>(v298);
											v301 = lo::<2, 4>(shr64(v298, (32u64 as u32) % 64));
											v302 = ic6e06e91e21d34d8(cx, fp.wrapping_add(33280), v168[0], v168[1], v195[0], v195[1], v195[2], v195[3], v301[0], v301[1], v299[0], v299[1]);
											(v311, v312, v313, v314) = (v168, v302, splat(if false { u32::MAX } else { 0 }), v20);
											'l37: loop {
												'b50: {
													v315 = any(&v311);
													if v315 {
														v320 = cne_r(v312, splat(4294967295u32 as u32));
														v321 = and_r(v311, v320);
														v322 = any(&v321);
														if v322 {
															v325 = i16bdd1dfd91f251e(cx, fp.wrapping_add(33280), v321[0], v321[1], a1[0], a1[1], a1[2], a1[3], v195[0], v195[1], v195[2], v195[3], v237[0], v237[1], v237[2], v237[3], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a9[0], a9[1], v312[0], v312[1]);
															v326 = v325;
															v327 = and_r(v321, v326);
															v328 = bsl_r(v327, splat(if true { u32::MAX } else { 0 }), v313);
															v329 = orr_r(v314, v327);
															v330 = bic_r(v321, v329);
															v331 = bic_r(v330, v166);
															v332 = any(&v331);
															if v332 {
																v335 = iba85e1f0b39b09b6(cx, fp.wrapping_add(33280), v331[0], v331[1], v195[0], v195[1], v195[2], v195[3], v301[0], v301[1], v299[0], v299[1], v312[0], v312[1]);
																(v311, v312, v313, v314) = (v331, v335, v328, v329);
																continue 'l37;
															} else {
																v317 = v328;
																break 'b50;
															}
														} else {
															v317 = v313;
															break 'b50;
														}
													} else {
														v317 = v313;
														break 'b50;
													}
												}
												if v169 {
													v338 = and_r(v317, splat(1));
													v342 = lda_u32_o(add64(a1, cat_w(add_r(a9, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v168);
													v348 = cne_r(v338, and_r(cne_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v342.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
													v349 = bic_r(v168, v348);
													v350 = bsl_r(v349, splat(0u32 as u32), splat(1u32 as u32));
													v309 = v350;
													break 'b38;
												} else {
													v309 = splat(0u32 as u32);
													break 'b38;
												}
											}
										} else {
											v304 = i7d946966e1a969bf(cx, fp.wrapping_add(33280), v168[0], v168[1], a1[0], a1[1], a1[2], a1[3], v195[0], v195[1], v195[2], v195[3], v237[0], v237[1], v237[2], v237[3], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a9[0], a9[1]);
											v305 = v304;
											v306 = bic_r(v168, v305);
											v307 = bsl_r(v306, splat(0u32 as u32), splat(1u32 as u32));
											v309 = v307;
											break 'b38;
										}
									}
									if v169 {
										'b60: {
											v353 = ceq_r(v309, splat(1u32 as u32));
											v356 = and_r(v353, ne64(a11, splat64(0u64 as u64)));
											v357 = and_r(v168, v356);
											v358 = any(&v357);
											if v358 {
												{ let c0: R<2> = splat((1i64 as i32) as u32); let c1: R<2> = splat(4294967295u32 as u32); let c2: R<2> = splat(0u32 as u32); i48eb38a36077d764(cx, fp.wrapping_add(33280), v357[0], v357[1], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a11[0], a11[1], a11[2], a11[3], a12[0], a12[1], c0[0], c0[1], c1[0], c1[1], c2[0], c2[1]) };
												break 'b60;
											} else {
												break 'b60;
											}
										}
										v364 = bsl_r(v168, v309, v167);
										v96 = v364;
										break 'b5;
									} else {
										v96 = v167;
										break 'b5;
									}
								} else {
									v96 = v167;
									break 'b5;
								}
							}
						}
					}
					v243 = lda_u32_o(add64(a1, cat_w(add_r(a9, splat(24u32 as u32)), R([vdupq_n_u32(0); 2]))), v168);
					v244 = i8c47cf3e60e2d2b2(cx, fp.wrapping_add(33280), v168[0], v168[1], a1[0], a1[1], a1[2], a1[3], v195[0], v195[1], v195[2], v195[3], v237[0], v237[1], v237[2], v237[3], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a9[0], a9[1]);
					v245 = lo::<2, 4>(v244);
					v247 = lo::<2, 4>(shr64(v244, (32u64 as u32) % 64));
					v248 = ic6e06e91e21d34d8(cx, fp.wrapping_add(33280), v168[0], v168[1], v195[0], v195[1], v195[2], v195[3], v247[0], v247[1], v245[0], v245[1]);
					(v255, v256, v257) = (v168, v248, splat(0u32 as u32));
					'l27: loop {
						'b36: {
							v258 = any(&v255);
							if v258 {
								v264 = cne_r(v256, splat(4294967295u32 as u32));
								v265 = and_r(v255, v264);
								v266 = any(&v265);
								if v266 {
									'b47: {
										v269 = i16bdd1dfd91f251e(cx, fp.wrapping_add(33280), v265[0], v265[1], a1[0], a1[1], a1[2], a1[3], v195[0], v195[1], v195[2], v195[3], v237[0], v237[1], v237[2], v237[3], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a9[0], a9[1], v256[0], v256[1]);
										v270 = v269;
										v271 = and_r(v265, v270);
										v272 = any(&v271);
										if v272 {
											'b53: {
												v276 = ne64(a11, splat64(0u64 as u64));
												v277 = and_r(v271, v276);
												v278 = any(&v277);
												if v278 {
													{ let c0: R<2> = add_r(a12, v257); let c1: R<2> = splat((1i64 as i32) as u32); i48eb38a36077d764(cx, fp.wrapping_add(33280), v277[0], v277[1], a7[0], a7[1], a7[2], a7[3], a8[0], a8[1], a11[0], a11[1], a11[2], a11[3], c0[0], c0[1], c1[0], c1[1], v243[0], v243[1], v256[0], v256[1]) };
													break 'b53;
												} else {
													break 'b53;
												}
											}
											v290 = bsl_r(v271, add_r(v257, splat(1u32 as u32)), v257);
											v281 = v290;
											break 'b47;
										} else {
											v281 = v257;
											break 'b47;
										}
									}
									v282 = bic_r(v265, v166);
									v283 = any(&v282);
									if v283 {
										v292 = iba85e1f0b39b09b6(cx, fp.wrapping_add(33280), v282[0], v282[1], v195[0], v195[1], v195[2], v195[3], v247[0], v247[1], v245[0], v245[1], v256[0], v256[1]);
										(v255, v256, v257) = (v282, v292, v281);
										continue 'l27;
									} else {
										v260 = v281;
										break 'b36;
									}
								} else {
									v260 = v257;
									break 'b36;
								}
							} else {
								v260 = v257;
								break 'b36;
							}
						}
						v261 = bsl_r(v168, v260, v167);
						v96 = v261;
						break 'b5;
					}
				} else {
					v96 = v167;
					break 'b5;
				}
			} else {
				v96 = splat(v105 as u32);
				break 'b5;
			}
		} else {
			v94 = i53d069744a92c2b9(cx, fp.wrapping_add(0), v6[0], v6[1], v38, v42, v47, v52, v57, v62, v67, v72, a8[0], a8[1], a9[0], a9[1], a10, v77, a12[0], a12[1]);
			v96 = v94;
			break 'b5;
		}
	}
	return v96;
}

/// `pcol_whole`, called.
pub(super) unsafe extern "C" fn i3b62cdaa13bb5c10(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> i64 {
	let k = R([k_0, k_1]);
	let mut v3: R<2>;
	let mut v8: u32;
	let mut v10: i64;
	let mut v23: i64;
	let mut v14: u64;
	let mut v16: u64;
	let mut v18: i64;
	let mut v21: i64;
	'b3: {
		v3 = k;
		v8 = (((a0.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v10 = ie33b54043a1f3105(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(8u64), a1);
		if ((v8 == 0u32)) {
			v23 = v10;
			break 'b3;
		} else {
			v14 = (v10 as u64);
			v16 = v14.wrapping_shl(((v8 as u64)) as u32);
			v18 = ie33b54043a1f3105(cx, fp.wrapping_add(1536), v3[0], v3[1], a0.wrapping_add(72u64), a1);
			v21 = (((v16 | ((v18 as u64)))) as i64);
			v23 = v21;
			break 'b3;
		}
	}
	return v23;
}

/// `wv_scans`, called.
pub(super) unsafe extern "C" fn i3bcf69e9108dc157(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: bool;
	let mut v23: R<2>;
	let mut v26: R<2>;
	let mut v29: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v44: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v51: bool;
	let mut v53: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: u32;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v80: u32;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v92: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v98: u32;
	'b3: {
		v2 = k;
		v15 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, a1), 1);
		v16 = cne_r(v15, splat(1u32 as u32));
		v18 = and_r(v16, cne_r(v15, splat(2u32 as u32)));
		v19 = v18;
		v20 = bic_r(v2, v19);
		v21 = any(&v20);
		if v21 {
			v23 = add_r(a1, splat(12u32 as u32));
			v26 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v20, v23), 1);
			v29 = bsl_r(v20, cne_r(and_r(v26, splat(255u32 as u32)), splat(255u32 as u32)), v18);
			v32 = v29;
			break 'b3;
		} else {
			v32 = v18;
			break 'b3;
		}
	}
	'b6: {
		v33 = v32;
		v34 = bic_r(v2, v33);
		v35 = any(&v34);
		if v35 {
			v37 = add_r(a1, splat(12u32 as u32));
			v40 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v34, v37), 1);
			v44 = bsl_r(v34, ceq_r(and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v40.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(255u32 as u32)), splat(2u32 as u32)), v32);
			v47 = v44;
			break 'b6;
		} else {
			v47 = v32;
			break 'b6;
		}
	}
	'b10: {
		v48 = v47;
		v49 = and_r(v2, v48);
		v50 = bic_r(v2, v49);
		v51 = any(&v50);
		if v51 {
			v53 = add_r(a1, splat(8u32 as u32));
			v56 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v50, v53), 1);
			(v61, v62, v63, v64) = (v50, 0u32, splat(if false { u32::MAX } else { 0 }), v49);
			'l9: loop {
				'b15: {
					v65 = any(&v61);
					if v65 {
						v73 = clt_r(splat(v62 as u32), v56);
						v74 = and_r(v61, v73);
						v75 = any(&v74);
						if v75 {
							v80 = 4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v62)));
							v81 = add_r(a1, splat(v80 as u32));
							v84 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v74, v81), 1);
							v85 = ceq_r(v84, splat(2u32 as u32));
							v87 = orr_r(v85, ceq_r(v84, splat(4u32 as u32)));
							v90 = orr_r(v87, ceq_r(v84, splat(5u32 as u32)));
							v91 = and_r(v74, v90);
							v92 = bsl_r(v91, splat(if false { u32::MAX } else { 0 }), v63);
							v93 = orr_r(v64, v91);
							v94 = bic_r(v74, v93);
							v95 = any(&v94);
							if v95 {
								v98 = v62.wrapping_add(1u32);
								(v61, v62, v63, v64) = (v94, v98, v92, v93);
								continue 'l9;
							} else {
								(v67, v68) = (v93, v92);
								break 'b15;
							}
						} else {
							(v67, v68) = (v64, v63);
							break 'b15;
						}
					} else {
						(v67, v68) = (v64, v63);
						break 'b15;
					}
				}
				v69 = bic_r(v50, v67);
				v70 = bsl_r(v69, splat(if true { u32::MAX } else { 0 }), v68);
				v59 = v70;
				break 'b10;
			}
		} else {
			v59 = splat(if false { u32::MAX } else { 0 });
			break 'b10;
		}
	}
	return v59;
}

/// `merge_enckeys_inner`, called.
pub(super) unsafe extern "C" fn i3c4504374ad49618(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v45: u32;
	let mut v47: u32;
	let mut v48: u32;
	let mut v49: u64;
	let mut v50: u64;
	let mut v52: u64;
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
	let mut v101: R<4>;
	let mut v102: R<4>;
	let mut v104: R<4>;
	let mut v108: R<2>;
	let mut v109: R<4>;
	let mut v110: u64;
	let mut v111: u32;
	let mut v112: u64;
	let mut v113: R<4>;
	let mut v115: R<4>;
	let mut v118: u32;
	let mut v119: u64;
	let mut v120: R<4>;
	let mut v122: u32;
	let mut v123: u64;
	let mut v124: R<4>;
	let mut v126: R<4>;
	let mut v128: R<2>;
	let mut v129: R<4>;
	let mut v131: R<4>;
	let mut v134: R<4>;
	let mut v136: R<4>;
	v6 = k;
	v45 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v48 = (((a3 as u64)) as *const u32).read_unaligned();
	v49 = (fp as u64).wrapping_add(7936);
	v50 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(56832), v6[0], v6[1]);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = i21caf6f2fed31640(cx, fp.wrapping_add(56832), v6[0], v6[1], a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i7ae4700ab417ae6a(cx, fp.wrapping_add(56832), v6[0], v6[1], v55);
			v63 = a1.wrapping_add((((v55.wrapping_mul(v45) as u64)).wrapping_mul(4u64)));
			v66 = a2.wrapping_add(((v55.wrapping_mul(v47) as u64)));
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
			v94 = (((v73.wrapping_add((((0u32.wrapping_add(v48) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v96 = cge_r(v89, splat(v94 as u32));
			v97 = and_r(v6, v96);
			v98 = bic_r(v6, v97);
			v99 = any(&v98);
			if v99 {
				v101 = fla((fp as u64).wrapping_add(19968), 216);
				v102 = fla((fp as u64).wrapping_add(26880), 216);
				id7704c0d3c522aa5(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = ie1a04c412fb097b9(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				i680594ae854a1e67(cx, fp.wrapping_add(56832), v98[0], v98[1], v112, v108[0], v108[1]);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v98, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = ie1a04c412fb097b9(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = ie1a04c412fb097b9(cx, fp.wrapping_add(56832), v98[0], v98[1], v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 104);
				{ let c0: R<4> = splat64(v123 as u64); i466eaecbd5dba0d0(cx, fp.wrapping_add(56832), v98[0], v98[1], c0[0], c0[1], c0[2], c0[3], v101[0], v101[1], v101[2], v101[3], v128[0], v128[1]) };
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v98, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				{ let c0: R<4> = splat64(v119 as u64); i513c76a836f93f2b(cx, fp.wrapping_add(56832), v98[0], v98[1], v101[0], v101[1], v101[2], v101[3], v109[0], v109[1], v109[2], v109[3], c0[0], c0[1], c0[2], c0[3], v120[0], v120[1], v120[2], v120[3]) };
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				ie209111ef29c7c76(cx, fp.wrapping_add(56832), v98[0], v98[1], v134[0], v134[1], v134[2], v134[3], v89[0], v89[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `change_rows_header_inner`, called.
pub(super) unsafe extern "C" fn i3c5af75dcb4de206(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v47: u32;
	let mut v49: u32;
	let mut v50: u32;
	let mut v51: u64;
	let mut v52: u64;
	let mut v54: u64;
	let mut v58: u64;
	let mut v59: u32;
	let mut v63: u32;
	let mut v67: u64;
	let mut v70: u64;
	let mut v76: u64;
	let mut v77: u64;
	let mut v78: u64;
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v106: u32;
	let mut v112: u64;
	let mut v113: u32;
	let mut v114: u64;
	let mut v116: u64;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u64;
	v6 = k;
	v47 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v50 = (((a3 as u64)) as *const u32).read_unaligned();
	v51 = (fp as u64).wrapping_add(7936);
	v52 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(20480), v6[0], v6[1]);
	v54 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v54 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	core::ptr::copy((v52 as u64) as *const u8, (v51 as u64) as *mut u8, 176);
	v58 = (((v52.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(20480), v6[0], v6[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(20480), v6[0], v6[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v47) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v49) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v50) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v6, v100);
			v102 = bic_r(v6, v101);
			v103 = any(&v102);
			if v103 {
				v106 = (((v70.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
				if ((((v106.wrapping_shr(0u32 as u32) & 1u32)) != 0)) {
					v112 = v67.wrapping_add(4u64);
					v113 = (((v112 as u64)) as *const u32).read_unaligned();
					v114 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v102[0], v102[1], v51, v113);
					v116 = (((v70.wrapping_add(8u64) as u64)) as *const u64).read_unaligned();
					v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v102[0], v102[1], v51, ((v116 as u32)));
					id2392b3d14e17849(cx, fp.wrapping_add(20480), v102[0], v102[1], v114, v118);
					v120 = (((v112 as u64)) as *const u32).read_unaligned();
					v121 = ie1a04c412fb097b9(cx, fp.wrapping_add(20480), v102[0], v102[1], v51, v120);
					v122 = (((v112 as u64)) as *const u32).read_unaligned();
					v123 = i4a68305c56d001ea(cx, fp.wrapping_add(20480), v102[0], v102[1], v58, v122);
					v125 = (((v123.wrapping_add(24u64) as u64)) as *const u64).read_unaligned();
					i07487b95872cd450(cx, fp.wrapping_add(20480), v102[0], v102[1], v121, v125);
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

/// `fx_hi`, called.
pub(super) unsafe extern "C" fn i3c64adfbc7b7519d(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v0: R<2>;
	let mut v14: u32;
	let mut v15: R<4>;
	let mut v16: R<4>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v43: R<4>;
	let mut v48: R<2>;
	let mut v51: R<2>;
	'b3: {
		v0 = k;
		v14 = 0u32;
		v15 = add64(a0, splat64(8u64 as u64));
		v16 = lda_u64(v15, v0);
		v22 = lda_u32_o(add64(v16, cat_w(add_r(add_r(splat(384u32 as u32), mul_r(splat(8u32 as u32), a1)), splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v0);
		v24 = lda_u32(add64(a0, splat64(52u64 as u64)), v0);
		v25 = ceq_r(v24, splat(2u32 as u32));
		v26 = v25;
		v27 = and_r(v0, v26);
		v29 = lda_u32(add64(a0, splat64(44u64 as u64)), v27);
		v31 = and_r(v25, ceq_r(v29, splat(1u32 as u32)));
		v32 = v31;
		v33 = and_r(v0, v32);
		v35 = lda_u32(add64(a0, splat64(40u64 as u64)), v33);
		v38 = and_r(v31, cne_r(v35, splat(0u32 as u32)));
		v39 = and_r(v0, v38);
		v40 = bic_r(v0, v38);
		v41 = any(&v39);
		if v41 {
			v43 = lda_u64(v15, v39);
			v48 = lda_u32_o(add64(v43, cat_w(add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v39);
			v51 = v48;
			break 'b3;
		} else {
			v51 = splat(v14 as u32);
			break 'b3;
		}
	}
	return sub_r(v22, bsl_r(v40, splat(0u32 as u32), v51));
}

/// `cache_hash`, called.
pub(super) unsafe extern "C" fn i3c841a5c99f964e7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u32, a1: u32, a2: u64) -> u32 {
	let k = R([k_0, k_1]);
	let mut v4: R<2>;
	let mut v16: u32;
	let mut v17: u64;
	let mut v29: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: bool;
	let mut v30: u64;
	let mut v34: u64;
	let mut v36: u64;
	let mut v44: u32;
	'b4: {
		v4 = k;
		if ((0u32 < a1)) {
			(v16, v17) = (0u32, 0u64);
			'l3: loop {
				v21 = (((a2.wrapping_add((((v16 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				v22 = (v21 as u64);
				v26 = (v17 | v22.wrapping_shl(((16u32.wrapping_mul(v16) as u64)) as u32));
				v27 = any(&v4);
				if v27 {
					v44 = v16.wrapping_add(1u32);
					if v27 {
						if ((v44 < a1)) {
							(v16, v17) = (v44, v26);
							continue 'l3;
						} else {
							v29 = v26;
							break 'b4;
						}
					} else {
						v29 = v26;
						break 'b4;
					}
				} else {
					v29 = v26;
					break 'b4;
				}
			}
		} else {
			v29 = 0u64;
			break 'b4;
		}
	}
	v30 = (a0 as u64);
	v34 = ((v30 ^ (((a1 as u64)).wrapping_shl(40u64 as u32)))).wrapping_mul(11400714819323198485u64);
	v36 = (v34 ^ v29.wrapping_mul(14029467366897019727u64));
	return (((((v36 ^ v36.wrapping_shr(29u64 as u32))).wrapping_shr(32u64 as u32)) as u32));
}

/// `wave_gate_pick_inner`, called.
pub(super) unsafe extern "C" fn i3ca96e2a3e02dc93(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v7: R<2>;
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
	let mut v80: u32;
	let mut v81: bool;
	let mut v88: bool;
	let mut v85: u32;
	let mut v86: bool;
	let mut v93: R<2>;
	let mut v98: u32;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v103: bool;
	let mut v105: u64;
	let mut v107: u32;
	let mut v108: u64;
	let mut v110: u32;
	let mut v111: u32;
	let mut v112: u64;
	let mut v114: u64;
	let mut v117: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: bool;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	v7 = k;
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(24576), v7[0], v7[1]);
	v56 = (fp as u64).wrapping_add(41472);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = i21caf6f2fed31640(cx, fp.wrapping_add(24576), v7[0], v7[1], a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i7ae4700ab417ae6a(cx, fp.wrapping_add(24576), v7[0], v7[1], v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
			v70 = a2.wrapping_add(((v59.wrapping_mul(v51) as u64)));
			v76 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v77 = a4.wrapping_add(v76);
			v78 = a5.wrapping_add(v76);
			v80 = (((v78.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v81 = (v80 != 0u32);
			if v81 {
				v88 = v81;
				break 'b5;
			} else {
				v85 = (((v78.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v86 = (v85 != 0u32);
				v88 = v86;
				break 'b5;
			}
		}
		if v88 {
			return ;
		} else {
			v93 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v98 = (((v77.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v100 = cge_r(v93, splat(v98 as u32));
			v101 = and_r(v7, v100);
			v102 = bic_r(v7, v101);
			v103 = any(&v102);
			if v103 {
				v105 = (fp as u64).wrapping_add(19968);
				v107 = (((v67.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v108 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v102[0], v102[1], v53, v107);
				v110 = (((v70.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v111 = (((v70 as u64)) as *const u32).read_unaligned();
				v112 = (fp as u64).wrapping_add(21760);
				i18dec6e21a19207b(cx, fp.wrapping_add(24576), v102[0], v102[1], v67, v108, 0u64, 2u32, v110, v111, 0u64);
				v114 = (fp as u64).wrapping_add(28160);
				core::ptr::copy((v114 as u64) as *const u8, (v112 as u64) as *mut u8, 56);
				core::ptr::copy((v112 as u64) as *const u8, (v105 as u64) as *mut u8, 56);
				v117 = i64a683c0bfef4bdd(cx, fp.wrapping_add(24576), v102[0], v102[1], v105, v93[0], v93[1]);
				v119 = ceq_r(v117, R([vdupq_n_u32(0); 2]));
				v120 = and_r(v102, v119);
				v121 = orr_r(v101, v120);
				v122 = bic_r(v102, v121);
				v123 = any(&v122);
				if v123 {
					v127 = (((v67.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
					v128 = ie1a04c412fb097b9(cx, fp.wrapping_add(24576), v122[0], v122[1], v53, v127);
					v130 = { let b = bits(&v122); let x = (1u32 as u32); let o = if b == 0 { 0 } else { AtomicU32::from_ptr((v128.wrapping_add(320u64) as u64) as *mut u32).fetch_add(x.wrapping_mul(b.count_ones()), Relaxed) }; regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = o.wrapping_add(x.wrapping_mul((b & ((1u32 << j) - 1)).count_ones())); j += 1; } _o }) };
					v132 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), v130));
					stg_u32_o((0u64.wrapping_add((v128 as u64))) as *mut u8, v132, 1, v122, v93);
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

/// `sk_byte`, called.
pub(super) unsafe extern "C" fn i3d263d77857296ee(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t) -> R<2> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v8: u8;
	let mut v10: R<4>;
	let mut v11: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v16: R<2>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: u8;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<4>;
	let mut v29: R<2>;
	let mut v34: R<2>;
	let mut v35: R<2>;
	let mut v38: R<2>;
	'b3: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v8 = 0u8;
		v10 = add64(a0, splat64(8u64 as u64));
		v11 = lda_u32(v10, v2);
		v13 = lda_u32(add64(a0, splat64(12u64 as u64)), v2);
		v15 = cge_r(v11, v13);
		v16 = and_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			sta_u8(add64(a0, splat64(16u64 as u64)), v16, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)));
			(v23, v24) = (v16, 0u8);
			break 'b3;
		} else {
			(v23, v24) = (v6, v8);
			break 'b3;
		}
	}
	'b6: {
		v25 = bic_r(v2, v23);
		v26 = any(&v25);
		if v26 {
			v28 = lda_u64(a0, v25);
			v29 = lda_u32(v10, v25);
			sta_u32(v10, v25, add_r(v29, splat(1u32 as u32)));
			v34 = lda_u8_o(add64(v28, cat_w(v29, R([vdupq_n_u32(0); 2]))), v25);
			v35 = bsl_r(v25, v34, splat(v24 as u32));
			v38 = v35;
			break 'b6;
		} else {
			v38 = splat(v24 as u32);
			break 'b6;
		}
	}
	return v38;
}

/// `wv_xval`, called.
pub(super) unsafe extern "C" fn i3d3cbf17021d8855(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t) -> R<4> {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v7: i64;
	let mut v10: R<4>;
	let mut v11: R<4>;
	let mut v14: R<2>;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v25: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: bool;
	let mut v32: R<4>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v41: R<2>;
	let mut v46: R<4>;
	let mut v49: R<4>;
	'b3: {
		v1 = k;
		v7 = 0i64;
		v10 = add64(a0, splat64(176u64 as u64));
		v11 = lda_u64(v10, v1);
		v14 = lda_u32_o(add64(v11, cat_w(a1, R([vdupq_n_u32(0); 2]))), v1);
		v16 = ceq_r(v14, splat(2u32 as u32));
		v17 = and_r(v1, v16);
		v18 = bic_r(v1, v16);
		v19 = any(&v17);
		if v19 {
			v21 = lda_u64(v10, v17);
			v25 = lda_u32_o(add64(v21, cat_w(add_r(a1, splat(4u32 as u32)), R([vdupq_n_u32(0); 2]))), v17);
			v26 = i0bac7ef7da7c6c04(cx, fp.wrapping_add(10240), v17[0], v17[1], a0[0], a0[1], a0[2], a0[3], v25[0], v25[1]);
			v29 = v26;
			break 'b3;
		} else {
			v29 = splat64(v7 as u64);
			break 'b3;
		}
	}
	'b6: {
		v30 = any(&v18);
		if v30 {
			v32 = lda_u64(v10, v18);
			v36 = lda_u32_o(add64(v32, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v37 = cat_w(v36, R([vdupq_n_u32(0); 2]));
			v41 = lda_u32_o(add64(v32, cat_w(add_r(a1, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v18);
			v46 = bsl_w(v18, orr_r(v37, shl64(cat_w(v41, R([vdupq_n_u32(0); 2])), (32u64 as u32) % 64)), v29);
			v49 = v46;
			break 'b6;
		} else {
			v49 = v29;
			break 'b6;
		}
	}
	return v49;
}

/// `ukl_tg_exclusive_sum`, called.
pub(super) unsafe extern "C" fn i3d4fd505a370fe8b(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a2: u32, a3: u64) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1]);
	let a1 = R([a1_0, a1_1]);
	let mut v1: R<2>;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: u32;
	let mut v15: R<4>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v20: R<4>;
	let mut v23: R<4>;
	let mut v24: R<2>;
	let mut v26: R<4>;
	let mut v29: R<4>;
	let mut v30: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v39: R<4>;
	let mut v40: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<4>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v75: R<4>;
	let mut v76: R<4>;
	let mut v107: u32;
	let mut v82: R<4>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v91: R<4>;
	let mut v95: u32;
	let mut v98: u32;
	let mut v99: u32;
	let mut v102: u64;
	let mut v103: u32;
	let mut v105: u32;
	let mut v118: u32;
	v1 = k;
	v10 = and_r(a1, splat(7));
	v11 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a1.0[r], vdupq_n_s32(-3)); r += 1; } R(_o) };
	v12 = a2.checked_div(8u32).unwrap_or(0);
	if ((v12 <= 1u32)) {
		v15 = fla((fp as u64).wrapping_add(2048), 4);
		{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v17 = ie65601395cdb24ad(cx, fp.wrapping_add(6144), v1[0], v1[1], a0[0], a0[1], v10[0], v10[1]);
		v18 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v17.0[1]); vst1q_u32(_ka.as_mut_ptr(), v1.0[1]); splat(if _ka[3] != 0 { _a[3] } else { 0 }) };
		{ let v = v18; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
		v20 = fla((fp as u64).wrapping_add(1792), 8);
		stj_u32(v1, sub_r(v17, a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
		v23 = fla((fp as u64).wrapping_add(1796), 8);
		v24 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
		stj_u32(v1, v24, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
		v26 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	} else {
		'b5: {
			v29 = fla((fp as u64).wrapping_add(2048), 4);
			v30 = ie65601395cdb24ad(cx, fp.wrapping_add(4608), v1[0], v1[1], a0[0], a0[1], v10[0], v10[1]);
			{ let v = v30; { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v1, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
			v33 = ceq_r(v10, splat(7u32 as u32));
			v34 = and_r(v1, v33);
			v35 = any(&v34);
			if v35 {
				v39 = add64(splat64(a3 as u64), mul64(cat_w(v11, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64)));
				v40 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				{ let i = words2(v11); stj_u32(v34, v40, |j| ((0u64.wrapping_add((a3 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
				break 'b5;
			} else {
				break 'b5;
			}
		}
		'b8: {
			if ((v12 <= 8u32)) {
				v48 = clt_r(v10, splat(v12 as u32));
				v49 = and_r(v1, v48);
				v50 = bic_r(v1, v48);
				v54 = ldg_u32_o(base_on(&v49, 0u64.wrapping_add((a3 as u64))), ix_on(v49, v10), 4);
				v55 = bsl_r(v50, splat(0u32 as u32), v54);
				v56 = ie65601395cdb24ad(cx, fp.wrapping_add(4608), v1[0], v1[1], v55[0], v55[1], v10[0], v10[1]);
				v57 = fla((fp as u64).wrapping_add(1792), 8);
				v58 = sub_r(v56, v55);
				v60 = { let v = words2(v58); let l = words2(and_r(v11, splat(7u32 as u32))); let b = bits(&v1); regs2({ let mut _o = [0u32; 8]; let mut j = 0usize; while j < 8 { _o[j] = { let s = (l[j] as usize) % 32; if true && s < 8 && b >> s & 1 != 0 { v[s] } else { 0 } }; j += 1; } _o }) };
				v61 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				stj_u32(v1, sub_r(add_r(v60, v61), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v65 = fla((fp as u64).wrapping_add(1796), 8);
				v66 = { let (mut _a, mut _ka) = ([0u32; 4], [0u32; 4]); vst1q_u32(_a.as_mut_ptr(), v56.0[1]); vst1q_u32(_ka.as_mut_ptr(), v1.0[1]); splat(if _ka[3] != 0 { _a[3] } else { 0 }) };
				stj_u32(v1, v66, |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			} else {
				'b13: {
					v70 = ceq_r(a1, splat(0u32 as u32));
					v71 = and_r(v1, v70);
					v72 = any(&v71);
					if v72 {
						'b16: {
							if v72 {
								if ((0u32 < v12)) {
									(v98, v99) = (0u32, 0u32);
									'l17: loop {
										v102 = a3.wrapping_add((((v98 as u64)).wrapping_mul(4u64)));
										v103 = (((v102 as u64)) as *const u32).read_unaligned();
										(((v102 as u64)) as *mut u32).write_unaligned(v99);
										v105 = v99.wrapping_add(v103);
										if v72 {
											v118 = v98.wrapping_add(1u32);
											if v72 {
												if ((v118 < v12)) {
													(v98, v99) = (v118, v105);
													continue 'l17;
												} else {
													v107 = v105;
													break 'b16;
												}
											} else {
												v107 = v105;
												break 'b16;
											}
										} else {
											v107 = v105;
											break 'b16;
										}
									}
								} else {
									v107 = 0u32;
									break 'b16;
								}
							} else {
								v107 = 0u32;
								break 'b16;
							}
						}
						(((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *mut u32).write_unaligned(v107);
						break 'b13;
					} else {
						break 'b13;
					}
				}
				v82 = fla((fp as u64).wrapping_add(1792), 8);
				v86 = ld_u32((0u64.wrapping_add((a3 as u64))) as *const u8, ix_on(v1, v11), 4);
				v87 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(2048)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				stj_u32(v1, sub_r(add_r(v86, v87), a0), |j| (((fp as u64).wrapping_add(1792)).wrapping_add(j as u64 * 8)) as *mut u8);
				v91 = fla((fp as u64).wrapping_add(1796), 8);
				v95 = (((a3.wrapping_add((((v12 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				stj_u32(v1, splat(v95 as u32), |j| (((fp as u64).wrapping_add(1796)).wrapping_add(j as u64 * 8)) as *mut u8);
				break 'b8;
			}
		}
		v75 = fla((fp as u64).wrapping_add(1792), 8);
		v76 = fla((fp as u64).wrapping_add(3072), 8);
		cpyb((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(1792), &v1, 8);
		return ;
	}
}

/// `ix_of`, called.
pub(super) unsafe extern "C" fn i3d64503c4d881625(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0_0: uint32x4_t, a0_1: uint32x4_t, a0_2: uint32x4_t, a0_3: uint32x4_t, a1_0: uint32x4_t, a1_1: uint32x4_t, a1_2: uint32x4_t, a1_3: uint32x4_t) {
	let k = R([k_0, k_1]);
	let a0 = R([a0_0, a0_1, a0_2, a0_3]);
	let a1 = R([a1_0, a1_1, a1_2, a1_3]);
	let mut v1: R<2>;
	let mut v13: R<4>;
	let mut v14: R<4>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v22: R<4>;
	let mut v26: u64;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<4>;
	let mut v34: R<4>;
	let mut v35: u64;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v43: R<4>;
	let mut v47: u64;
	let mut v51: R<2>;
	let mut v55: R<2>;
	let mut v57: R<2>;
	let mut v58: R<2>;
	let mut v59: bool;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v83: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	'b3: {
		v1 = k;
		v13 = fla((fp as u64).wrapping_add(7168), 480);
		v14 = fla((fp as u64).wrapping_add(22528), 216);
		v15 = (l64(a0)[first(&v1) & 7] as u64);
		v17 = eq64(a0, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			i335b8ffbb0f1ac2c(cx, fp.wrapping_add(52736), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3]);
			v22 = fla((fp as u64).wrapping_add(68608), 216);
			cpyb((fp as u64).wrapping_add(22528), (fp as u64).wrapping_add(68608), &v1, 216);
			break 'b3;
		} else {
			i5d5a4d28e9d42f8a(cx, fp.wrapping_add(52736), v1[0], v1[1], v15);
			v26 = (fp as u64).wrapping_add(68608);
			cpy(at((fp as u64).wrapping_add(22528), iota(0), 216), [(v26 as u64); 8], &v1, 216);
			break 'b3;
		}
	}
	'b6: {
		cpy(at((fp as u64).wrapping_add(7168), iota(0), 480), at((fp as u64).wrapping_add(22528), iota(0), 216), &v1, 216);
		v31 = lda_u64_o(add64(a1, splat64(336u64 as u64)), v1);
		v32 = lo::<2, 4>(v31);
		v33 = add64(v13, splat64(232u64 as u64));
		v34 = fla((fp as u64).wrapping_add(29440), 248);
		v35 = (l64(a1)[first(&v1) & 7] as u64);
		v37 = eq64(a1, splat64(v35 as u64));
		v38 = bic_r(v1, v37);
		v39 = orr_r(v18, v38);
		v40 = any(&v39);
		if v40 {
			i3165e9cc20002d7e(cx, fp.wrapping_add(52736), v1[0], v1[1], a0[0], a0[1], a0[2], a0[3], a1[0], a1[1], a1[2], a1[3]);
			v43 = fla((fp as u64).wrapping_add(70144), 248);
			cpyb((fp as u64).wrapping_add(29440), (fp as u64).wrapping_add(70144), &v1, 248);
			break 'b6;
		} else {
			i572628a8dfce3e9e(cx, fp.wrapping_add(52736), v1[0], v1[1], v15, v35);
			v47 = (fp as u64).wrapping_add(70144);
			cpy(at((fp as u64).wrapping_add(29440), iota(0), 248), [(v47 as u64); 8], &v1, 248);
			break 'b6;
		}
	}
	cpy(at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(29440), iota(0), 248), &v1, 248);
	v51 = i4816197d30279b4d(cx, fp.wrapping_add(52736), v1[0], v1[1], v33[0], v33[1], v33[2], v33[3]);
	v55 = lda_u32_o(add64(a1, cat_w(add_r(v32, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
	(v57, v58) = (v1, splat(1u32 as u32));
	'l7: loop {
		'b12: {
			v59 = any(&v57);
			if v59 {
				v77 = clt_r(v58, v51);
				v78 = and_r(v57, v77);
				v79 = any(&v78);
				if v79 {
					v83 = bsl_r(v78, mul_r(v58, splat(2u32 as u32)), v58);
					(v57, v58) = (v78, v83);
					continue 'l7;
				} else {
					break 'b12;
				}
			} else {
				break 'b12;
			}
		}
		v61 = fla((fp as u64).wrapping_add(37376), 480);
		v62 = add64(v61, splat64(0u64 as u64));
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(0u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(0u64), iota(0), 480), &v1, 216);
		cpy(at((fp as u64).wrapping_add(37376).wrapping_add(232u64), iota(0), 480), at((fp as u64).wrapping_add(7168).wrapping_add(232u64), iota(0), 480), &v1, 248);
		stj_u32(v1, v32, |j| (((fp as u64).wrapping_add(37376).wrapping_add(216u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v51, |j| (((fp as u64).wrapping_add(37376).wrapping_add(220u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v55, |j| (((fp as u64).wrapping_add(37376).wrapping_add(224u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		stj_u32(v1, v58, |j| (((fp as u64).wrapping_add(37376).wrapping_add(228u64)).wrapping_add(j as u64 * 480)) as *mut u8);
		return ;
	}
}

/// `wv_port`, called.
pub(super) unsafe extern "C" fn i3d85292e15652154(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u64, a2: u64, a3_0: uint32x4_t, a3_1: uint32x4_t, a4: u32, a5: u32) -> R<2> {
	let k = R([k_0, k_1]);
	let a3 = R([a3_0, a3_1]);
	let mut v1: R<2>;
	let mut v15: R<2>;
	let mut v17: u32;
	let mut v21: R<2>;
	let mut v24: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	'b3: {
		v1 = k;
		v15 = i800abc9b0fc0e96f(cx, fp.wrapping_add(2560), v1[0], v1[1], a0, a1, a2, a3[0], a3[1], a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) };
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = icab26b8cceb221d7(cx, fp.wrapping_add(2560), v28[0], v28[1], a0, a1, a2, a3[0], a3[1], a4);
			v33 = bsl_r(v28, ceq_r(v31, splat(4294967295u32 as u32)), v26);
			v36 = v33;
			break 'b3;
		} else {
			v36 = v26;
			break 'b3;
		}
	}
	v37 = v36;
	v38 = bic_r(v1, v37);
	return orr_r(v15, bsl_r(v38, splat(0u32 as u32), splat(2147483648u32 as u32)));
}

/// `sk_group_steps`, called.
pub(super) unsafe extern "C" fn i3d953569d4500c89(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32, a2: u64, a3: u32, a4: u32, a5_0: uint32x4_t, a5_1: uint32x4_t, a6: u32, a7: u64) -> R<2> {
	let k = R([k_0, k_1]);
	let a5 = R([a5_0, a5_1]);
	let mut v3: R<2>;
	let mut v14: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v54: R<2>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<4>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v39: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<4>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v59: R<4>;
	let mut v71: R<2>;
	let mut v72: R<4>;
	let mut v73: R<2>;
	let mut v62: R<2>;
	let mut v74: bool;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v66: R<4>;
	let mut v69: bool;
	let mut v80: R<2>;
	let mut v81: R<2>;
	let mut v82: bool;
	let mut v76: R<2>;
	let mut v117: R<2>;
	let mut v86: R<2>;
	let mut v77: R<4>;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: bool;
	let mut v90: R<4>;
	let mut v96: bool;
	let mut v122: R<2>;
	let mut v123: R<2>;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v104: bool;
	let mut v98: R<2>;
	let mut v132: R<4>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<4>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	let mut v143: bool;
	let mut v108: R<2>;
	let mut v99: R<2>;
	let mut v145: u32;
	let mut v112: R<4>;
	'b4: {
		v3 = k;
		v14 = 0u32;
		if ((0u32 < a1)) {
			(v18, v19, v20) = (0u32, splat(0u32 as u32), splat(a4 as u32));
			'l3: loop {
				'b8: {
					v21 = add_r(splat(v18 as u32), a5);
					v23 = clt_r(v21, splat(a1 as u32));
					v24 = and_r(v3, v23);
					v25 = bic_r(v3, v23);
					v29 = ld_u32(base_on(&v24, 0u64.wrapping_add((a0 as u64))), ix_on(v24, v21), 4);
					v30 = bsl_r(v25, splat(0u32 as u32), v29);
					v31 = fla((fp as u64).wrapping_add(3072), 4);
					v32 = cne_r(v30, splat(0u32 as u32));
					v33 = v32;
					v34 = bic_r(v3, v33);
					v36 = bsl_r(v34, splat(0u32 as u32), add_r(v21, splat(1u32 as u32)));
					v37 = fla((fp as u64).wrapping_add(3328), 4);
					i72838257eb064de8(cx, fp.wrapping_add(5120), v3[0], v3[1], v36[0], v36[1], a5[0], a5[1], a6, a7);
					v39 = fla((fp as u64).wrapping_add(8704), 4);
					cpyw((fp as u64).wrapping_add(3328), (fp as u64).wrapping_add(8704), &v3, 8);
					cpyw((fp as u64).wrapping_add(3072), (fp as u64).wrapping_add(3328), &v3, 8);
					v42 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v44 = cne_r(v42, splat(0u32 as u32));
					v45 = and_r(v3, v44);
					v46 = bic_r(v3, v44);
					v47 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3072)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
					v49 = bsl_r(v46, v19, sub_r(v47, splat(1u32 as u32)));
					v50 = fla((fp as u64).wrapping_add(3840), 8);
					v51 = and_r(v3, v33);
					v52 = any(&v51);
					if v52 {
						v59 = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2]));
						(v71, v72, v73) = (v51, v59, splat(1u32 as u32));
						'l7: loop {
							'b15: {
								v74 = any(&v71);
								if v74 {
									v80 = ge64(v72, splat64(128u64 as u64));
									v81 = and_r(v71, v80);
									v82 = any(&v81);
									if v82 {
										v86 = bsl_r(v81, add_r(v73, splat(1u32 as u32)), v73);
										if v82 {
											v90 = bsl_w(v81, shr64(v72, (7u64 as u32) % 64), v72);
											(v71, v72, v73) = (v81, v90, v86);
											continue 'l7;
										} else {
											v76 = v86;
											break 'b15;
										}
									} else {
										v76 = v73;
										break 'b15;
									}
								} else {
									v76 = v73;
									break 'b15;
								}
							}
							v77 = cat_w(v30, R([vdupq_n_u32(0); 2]));
							(v93, v94, v95) = (v51, v77, splat(1u32 as u32));
							'l19: loop {
								'b27: {
									v96 = any(&v93);
									if v96 {
										v102 = ge64(v94, splat64(128u64 as u64));
										v103 = and_r(v93, v102);
										v104 = any(&v103);
										if v104 {
											v108 = bsl_r(v103, add_r(v95, splat(1u32 as u32)), v95);
											if v104 {
												v112 = bsl_w(v103, shr64(v94, (7u64 as u32) % 64), v94);
												(v93, v94, v95) = (v103, v112, v108);
												continue 'l19;
											} else {
												v98 = v108;
												break 'b27;
											}
										} else {
											v98 = v95;
											break 'b27;
										}
									} else {
										v98 = v95;
										break 'b27;
									}
								}
								v99 = add_r(v76, v98);
								v62 = v99;
								break 'b8;
							}
						}
					} else {
						v62 = splat(v14 as u32);
						break 'b8;
					}
				}
				'b16: {
					v63 = bsl_r(v34, splat(0u32 as u32), v62);
					v64 = fla((fp as u64).wrapping_add(4096), 8);
					i3d4fd505a370fe8b(cx, fp.wrapping_add(5120), v3[0], v3[1], v63[0], v63[1], a5[0], a5[1], a6, a7);
					v66 = fla((fp as u64).wrapping_add(8192), 8);
					cpyb((fp as u64).wrapping_add(4096), (fp as u64).wrapping_add(8192), &v3, 8);
					cpyb((fp as u64).wrapping_add(3840), (fp as u64).wrapping_add(4096), &v3, 8);
					v69 = (a2 != 0u64);
					if v69 {
						v117 = v32;
						break 'b16;
					} else {
						v117 = splat(if v69 { u32::MAX } else { 0 });
						break 'b16;
					}
				}
				'b24: {
					v118 = v117;
					v119 = and_r(v3, v118);
					v120 = any(&v119);
					if v120 {
						v122 = add_r(splat(a3 as u32), v20);
						v123 = ld_u32(((fp as u64).wrapping_add(3840)) as *const u8, iota(0), 8);
						v124 = add_r(v122, v123);
						v127 = { let c0: R<4> = cat_w(sub_r(v21, v49), R([vdupq_n_u32(0); 2])); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v119[0], v119[1], a2, v124[0], v124[1], c0[0], c0[1], c0[2], c0[3]) };
						v129 = { let c0: R<4> = cat_w(v30, R([vdupq_n_u32(0); 2])); i97c8c2f78560987a(cx, fp.wrapping_add(5120), v119[0], v119[1], a2, v127[0], v127[1], c0[0], c0[1], c0[2], c0[3]) };
						break 'b24;
					} else {
						break 'b24;
					}
				}
				v132 = fla((fp as u64).wrapping_add(3844), 8);
				v133 = ld_u32(((fp as u64).wrapping_add(3844)) as *const u8, iota(0), 8);
				v134 = add_r(v20, v133);
				v135 = fla((fp as u64).wrapping_add(3200), 4);
				v136 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v138 = cne_r(v136, splat(0u32 as u32));
				v139 = and_r(v3, v138);
				v140 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(3200)).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
				v142 = bsl_r(v139, sub_r(v140, splat(1u32 as u32)), v19);
				v143 = any(&v3);
				if v143 {
					v145 = v18.wrapping_add(a6);
					if v143 {
						if ((v145 < a1)) {
							(v18, v19, v20) = (v145, v142, v134);
							continue 'l3;
						} else {
							v54 = v134;
							break 'b4;
						}
					} else {
						v54 = v134;
						break 'b4;
					}
				} else {
					v54 = v134;
					break 'b4;
				}
			}
		} else {
			v54 = splat(a4 as u32);
			break 'b4;
		}
	}
	return v54;
}

/// `wave_head_clear`'s chunk of every lane.
pub(super) unsafe fn i3da77ff9ecaae333(cx: Cx) {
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
	ibdc34fe731fc8640(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `consolidate_segments_inner`, called.
pub(super) unsafe extern "C" fn i3dbaafee0eb28564(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a27: u32, a28_0: uint32x4_t, a28_1: uint32x4_t) {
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
	let mut v88: R<2>;
	let mut v93: u32;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: bool;
	let mut v100: R<4>;
	let mut v101: R<4>;
	let mut v103: R<4>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: u64;
	let mut v110: u32;
	let mut v111: u64;
	let mut v112: R<4>;
	let mut v114: R<4>;
	let mut v117: u32;
	let mut v118: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(13568);
	id61a63ee2e419770(cx, fp.wrapping_add(38912), v5[0], v5[1]);
	v51 = (fp as u64).wrapping_add(55808);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = i21caf6f2fed31640(cx, fp.wrapping_add(38912), v5[0], v5[1], a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v58 = i7ae4700ab417ae6a(cx, fp.wrapping_add(38912), v5[0], v5[1], v54);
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
			v88 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v93 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v95 = cge_r(v88, splat(v93 as u32));
			v96 = and_r(v5, v95);
			v97 = bic_r(v5, v96);
			v98 = any(&v97);
			if v98 {
				v100 = fla((fp as u64).wrapping_add(19968), 216);
				v101 = fla((fp as u64).wrapping_add(26880), 216);
				id7704c0d3c522aa5(cx, fp.wrapping_add(38912), v97[0], v97[1], v48, v62, v65, true);
				v103 = fla((fp as u64).wrapping_add(58880), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(58880), &v97, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v97, 216);
				v107 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v108 = fla((fp as u64).wrapping_add(33792), 64);
				v109 = v62.wrapping_add(4u64);
				v110 = (((v109 as u64)) as *const u32).read_unaligned();
				v111 = ie1a04c412fb097b9(cx, fp.wrapping_add(38912), v97[0], v97[1], v48, v110);
				v112 = fla((fp as u64).wrapping_add(35840), 64);
				i680594ae854a1e67(cx, fp.wrapping_add(38912), v97[0], v97[1], v111, v107[0], v107[1]);
				v114 = fla((fp as u64).wrapping_add(41984), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(41984), &v97, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v97, 64);
				v117 = (((v109 as u64)) as *const u32).read_unaligned();
				v118 = ie1a04c412fb097b9(cx, fp.wrapping_add(38912), v97[0], v97[1], v48, v117);
				i4d535958e98f17e7(cx, fp.wrapping_add(38912), v97[0], v97[1], v100[0], v100[1], v100[2], v100[3], v108[0], v108[1], v108[2], v108[3], v88[0], v88[1]);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_enckeys`'s chunk of every lane.
pub(super) unsafe fn i3dbe5637a3f32554(cx: Cx) {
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
	ib3e59fa9cf701278(cx, fp.wrapping_add(8192), v1[0], v1[1], v64, v65[0], v65[1]);
	return;
}

/// `ch_free`, called.
pub(super) unsafe extern "C" fn i3dc2518ac90d20f7(cx: &Cx, fp: *mut u8, k_0: uint32x4_t, k_1: uint32x4_t, a0: u64, a1: u32) -> bool {
	let k = R([k_0, k_1]);
	let mut v2: R<2>;
	let mut v6: R<2>;
	let mut v11: bool;
	let mut v14: u64;
	let mut v15: u32;
	let mut v18: u32;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v27: u32;
	let mut v32: R<2>;
	let mut v37: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v45: u32;
	let mut v48: u32;
	'b4: {
		v2 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v11 = false;
		v14 = a0.wrapping_add(((a1.wrapping_add(8u32) as u64)));
		v15 = (((v14 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v15)) {
			(v18, v19, v20) = (0u32, v6, v11);
			'l3: loop {
				'b7: {
					v27 = (((a0.wrapping_add(((a1.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v18)))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v27 == 6u32)) {
						v37 = orr_r(v19, v2);
						(v40, v41) = (v37, true);
						break 'b7;
					} else {
						(v40, v41) = (v19, v20);
						break 'b7;
					}
				}
				v42 = bic_r(v2, v40);
				v43 = any(&v42);
				if v43 {
					v45 = v18.wrapping_add(1u32);
					if v43 {
						v48 = (((v14 as u64)) as *const u32).read_unaligned();
						if ((v45 < v48)) {
							(v18, v19, v20) = (v45, v40, v41);
							continue 'l3;
						} else {
							(v30, v31) = (v40, v41);
							break 'b4;
						}
					} else {
						(v30, v31) = (v40, v41);
						break 'b4;
					}
				} else {
					(v30, v31) = (v40, v41);
					break 'b4;
				}
			}
		} else {
			(v30, v31) = (v6, v11);
			break 'b4;
		}
	}
	v32 = bic_r(v2, v30);
	return (if any(&v32) { false } else { v31 });
}

