//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `blooms_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7c85f44953c445eb(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u32;
	let mut v11: u32;
	let mut v12: u32;
	let mut v20: u32;
	let mut v17: u32;
	let mut v26: u32;
	let mut v27: u32;
	let mut v28: bool;
	let mut v30: u32;
	let mut v33: u32;
	'b4: {
		v1 = k;
		v7 = a0.wrapping_add(24u64);
		v8 = (((v7 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v8)) {
			(v11, v12) = (0u32, 0u32);
			'l3: loop {
				'b7: {
					v17 = (((a0.wrapping_add(((64u32.wrapping_add(v11.wrapping_mul(16u32)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v17 == 16u32)) {
						v26 = 1u32;
						break 'b7;
					} else {
						v26 = 0u32;
						break 'b7;
					}
				}
				v27 = v12.wrapping_add(v26);
				v28 = any(&v1);
				if v28 {
					v30 = v11.wrapping_add(1u32);
					if v28 {
						v33 = (((v7 as u64)) as *const u32).read_unaligned();
						if ((v30 < v33)) {
							(v11, v12) = (v30, v27);
							continue 'l3;
						} else {
							v20 = v27;
							break 'b4;
						}
					} else {
						v20 = v27;
						break 'b4;
					}
				} else {
					v20 = v27;
					break 'b4;
				}
			}
		} else {
			v20 = 0u32;
			break 'b4;
		}
	}
	return v20;
}

/// `wave_retract_header`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cad7d424cff2689(cx: Cx) {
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
	i29cd7e946ba552f4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `consolidate_count_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cc9a2dada9507a4(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i37b79f145d1ffef6(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `rel_end`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd30643281a2aba(cx: Cx, k: R<1>, a0: u64) -> u32 {
	let mut v2: R<1>;
	let mut v5: u32;
	let mut v7: u32;
	v2 = k;
	v5 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v7 = (((a0.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
	return v5.wrapping_add(v7);
}

/// `order_fences_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7cd4fd95d722715f(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i1d0f2665d67881a4(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_filter_count_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d388e9defd1560d(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v10: R<1>;
	let mut v53: u32;
	let mut v55: u32;
	let mut v56: u32;
	let mut v57: u64;
	let mut v58: u64;
	let mut v60: u64;
	let mut v63: u32;
	let mut v67: u32;
	let mut v71: u64;
	let mut v74: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v85: R<1>;
	let mut v90: u32;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v94: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v102: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v117: u32;
	let mut v118: u64;
	let mut v120: u32;
	let mut v121: u64;
	let mut v122: u64;
	let mut v123: u32;
	let mut v124: u64;
	let mut v125: u32;
	let mut v126: R<1>;
	let mut v128: R<1>;
	let mut v129: R<1>;
	let mut v130: R<1>;
	let mut v131: R<1>;
	let mut v132: bool;
	let mut v135: u64;
	let mut v136: u64;
	let mut v137: u32;
	let mut v138: u64;
	let mut v140: u32;
	let mut v141: u64;
	let mut v143: u32;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u64;
	let mut v152: u32;
	let mut v153: u64;
	let mut v155: u32;
	let mut v156: u64;
	let mut v157: u32;
	let mut v158: u64;
	let mut v159: u32;
	let mut v160: u64;
	let mut v161: R<1>;
	let mut v163: u32;
	let mut v167: R<1>;
	let mut v169: R<2>;
	v10 = k;
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (cx.fp as u64).wrapping_add(7936);
	v58 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v60 = (cx.fp as u64).wrapping_add(41472);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v67 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v10, a5, a3, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
			v80 = ((v63.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v81 = a4.wrapping_add(v80);
			v82 = a5.wrapping_add(v80);
			v85 = add_r(splat(a27.wrapping_sub(v67).wrapping_mul(8u32) as u32), a28);
			v90 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v91 = cge_r(v85, splat(v90 as u32));
			v92 = v91;
			v93 = bic_r(v10, v92);
			v94 = any(&v93);
			if v94 {
				'b8: {
					v97 = (((v82.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v98 = (v97 != 0u32);
					if v98 {
						v113 = splat(if v98 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v109 = (((v82.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v111 = bsl_r(v93, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
						v113 = v111;
						break 'b8;
					}
				}
				v114 = bsl_r(v93, v113, v91);
				v101 = v114;
				break 'b7;
			} else {
				v101 = v91;
				break 'b7;
			}
		}
		v102 = v101;
		v103 = and_r(v10, v102);
		v104 = bic_r(v10, v103);
		v105 = any(&v104);
		if v105 {
			v117 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v118 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v117);
			v120 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v121 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v120);
			v122 = v71.wrapping_add(20u64);
			v123 = (((v122 as u64)) as *const u32).read_unaligned();
			v124 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v57, v123);
			v125 = (((v74 as u64)) as *const u32).read_unaligned();
			v126 = ieefdbdf2e071fce6(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v104, v118, v124, v121, v85, v125, 5u32);
			v128 = ceq_r(v126, splat(4294967295u32 as u32));
			v129 = and_r(v104, v128);
			v130 = orr_r(v103, v129);
			v131 = bic_r(v104, v130);
			v132 = any(&v131);
			if v132 {
				v135 = (cx.fp as u64).wrapping_add(20736);
				v136 = v71.wrapping_add(24u64);
				v137 = (((v136 as u64)) as *const u32).read_unaligned();
				v138 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v137);
				v140 = (((v71.wrapping_add(64u64) as u64)) as *const u32).read_unaligned();
				v141 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v140);
				v143 = (((v74.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v145 = (((v74.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v146 = (cx.fp as u64).wrapping_add(22272);
				ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v71, v138, v141, 8u32, v143, v145);
				v148 = (cx.fp as u64).wrapping_add(27648);
				core::ptr::copy((v148 as u64) as *const u8, (v146 as u64) as *mut u8, 48);
				core::ptr::copy((v146 as u64) as *const u8, (v135 as u64) as *mut u8, 48);
				v152 = (((v71.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v153 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v152);
				v155 = (((v71.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v156 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v155);
				v157 = (((v122 as u64)) as *const u32).read_unaligned();
				v158 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v157);
				v159 = (((v136 as u64)) as *const u32).read_unaligned();
				v160 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v159);
				v161 = i7db958138013f979(Cx { fp: cx.fp.wrapping_add(24576), ..cx }, v131, v57, v118, v153, v156, v158, v160, v135, v121, v85, v126, 5u32, 0u64, 0u32);
				v163 = (((v121.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
				v167 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v163 as u32), v85), splat(3u32 as u32))));
				v169 = add64(splat64(v121 as u64), cat_w(v167, R([vdupq_n_u32(0); 1])));
				{ let i = words1(v167); stj_u32(v131, orr_r(splat(1342177280u32 as u32), v161), |j| ((0u64.wrapping_add((v121 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
				return ;
			} else {
				return ;
			}
		} else {
			return ;
		}
	}
}

/// `consolidate_digests_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7d7b077073f1b3ed(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v3: R<1>;
	let mut v11: u64;
	let mut v12: u64;
	let mut v14: u64;
	let mut v17: u64;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u32;
	let mut v23: u64;
	let mut v25: u64;
	let mut v28: u32;
	let mut v29: u64;
	let mut v30: u64;
	let mut v32: u64;
	let mut v34: u32;
	let mut v46: u32;
	let mut v39: u64;
	let mut v41: u32;
	let mut v44: u32;
	'b3: {
		v3 = k;
		v11 = (cx.fp as u64).wrapping_add(7424);
		v12 = (cx.fp as u64).wrapping_add(14080);
		iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, a1, a2, true);
		v14 = (cx.fp as u64).wrapping_add(45056);
		core::ptr::copy((v14 as u64) as *const u8, (v12 as u64) as *mut u8, 208);
		core::ptr::copy((v12 as u64) as *const u8, (v11 as u64) as *mut u8, 208);
		v17 = (cx.fp as u64).wrapping_add(20736);
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v19);
		v21 = (cx.fp as u64).wrapping_add(7628);
		v22 = (((v21 as u64)) as *const u32).read_unaligned();
		v23 = (cx.fp as u64).wrapping_add(22784);
		iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, v20, v22);
		v25 = (cx.fp as u64).wrapping_add(28672);
		core::ptr::copy((v25 as u64) as *const u8, (v23 as u64) as *mut u8, 64);
		core::ptr::copy((v23 as u64) as *const u8, (v17 as u64) as *mut u8, 64);
		v28 = (((v18 as u64)) as *const u32).read_unaligned();
		v29 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v3, a0, v28);
		v30 = (cx.fp as u64).wrapping_add(25600);
		core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
		v32 = (((v30 as u64)) as *const u64).read_unaligned();
		v34 = (((v32.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v34 != 0u32)) {
			v46 = 0u32;
			break 'b3;
		} else {
			core::ptr::copy((v17 as u64) as *const u8, (v30 as u64) as *mut u8, 64);
			v39 = (((v30 as u64)) as *const u64).read_unaligned();
			v41 = (((v39.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v44 = v41.wrapping_add(64u32).wrapping_sub(1u32).checked_div(64u32).unwrap_or(0);
			v46 = v44;
			break 'b3;
		}
	}
	return v46;
}

/// `consolidate_sort_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7da255a8f8116bae(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64) -> u32 {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v10: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u64;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u32;
	v1 = k;
	v7 = (cx.fp as u64).wrapping_add(7424);
	v8 = (cx.fp as u64).wrapping_add(14080);
	iade125bfb60cbee1(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, a1, a2, true);
	v10 = (cx.fp as u64).wrapping_add(45056);
	core::ptr::copy((v10 as u64) as *const u8, (v8 as u64) as *mut u8, 208);
	core::ptr::copy((v8 as u64) as *const u8, (v7 as u64) as *mut u8, 208);
	v13 = (cx.fp as u64).wrapping_add(20736);
	v14 = a1.wrapping_add(4u64);
	v15 = (((v14 as u64)) as *const u32).read_unaligned();
	v16 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v15);
	v17 = (cx.fp as u64).wrapping_add(7628);
	v18 = (((v17 as u64)) as *const u32).read_unaligned();
	v19 = (cx.fp as u64).wrapping_add(22784);
	iacf2a98d995d8097(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v16, v18);
	v21 = (cx.fp as u64).wrapping_add(28672);
	core::ptr::copy((v21 as u64) as *const u8, (v19 as u64) as *mut u8, 64);
	core::ptr::copy((v19 as u64) as *const u8, (v13 as u64) as *mut u8, 64);
	v24 = (((v14 as u64)) as *const u32).read_unaligned();
	v25 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, a0, v24);
	v26 = i952ec26eb6b3f2c2(Cx { fp: cx.fp.wrapping_add(25600), ..cx }, v1, v7, v13, a5);
	return v26;
}

/// `wv_outputs`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7db958138013f979(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: R<1>, a9: R<1>, a10: u32, a11: u64, a12: u32) -> R<1> {
	let mut v5: R<1>;
	let mut v19: R<1>;
	let mut v20: u32;
	let mut v38: R<1>;
	let mut v39: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v49: R<1>;
	let mut v50: u32;
	let mut v51: R<1>;
	let mut v52: bool;
	let mut v57: u64;
	let mut v58: u32;
	let mut v62: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v68: R<1>;
	let mut v69: R<1>;
	let mut v70: bool;
	let mut v73: R<1>;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v83: R<2>;
	let mut v87: R<2>;
	let mut v89: R<2>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v101: u32;
	let mut v105: R<1>;
	let mut v108: R<1>;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v112: R<2>;
	let mut v118: R<1>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v126: R<1>;
	let mut v129: R<1>;
	let mut v130: R<2>;
	let mut v131: R<1>;
	let mut v133: R<1>;
	let mut v134: R<1>;
	let mut v141: R<1>;
	let mut v142: R<1>;
	let mut v143: R<1>;
	let mut v144: bool;
	let mut v150: R<1>;
	let mut v151: R<1>;
	let mut v152: bool;
	let mut v146: R<1>;
	let mut v181: R<2>;
	let mut v182: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v197: R<1>;
	let mut v187: R<1>;
	let mut v188: R<1>;
	let mut v189: R<1>;
	let mut v190: R<1>;
	let mut v192: R<1>;
	let mut v155: R<1>;
	let mut v156: R<1>;
	let mut v157: R<1>;
	let mut v158: bool;
	let mut v147: R<1>;
	let mut v198: bool;
	let mut v164: R<1>;
	let mut v203: R<1>;
	let mut v204: R<1>;
	let mut v205: bool;
	let mut v200: R<1>;
	let mut v236: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v208: R<1>;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: R<1>;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: R<1>;
	let mut v215: bool;
	let mut v173: R<1>;
	let mut v175: R<1>;
	let mut v218: R<1>;
	let mut v221: R<1>;
	let mut v222: R<1>;
	let mut v225: R<1>;
	let mut v231: R<1>;
	let mut v232: R<1>;
	let mut v233: R<1>;
	let mut v247: R<1>;
	'b5: {
		v5 = k;
		v19 = R([vdupq_n_u32(0); 1]);
		v20 = 0u32;
		v38 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v5, a9), 1);
		v39 = ceq_r(v38, splat(6u32 as u32));
		v42 = orr_r(v39, ceq_r(v38, splat(8u32 as u32)));
		v43 = and_r(v5, v42);
		v44 = any(&v43);
		if v44 {
			if ((a11 != 0u64)) {
				i26fde7639e103423(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v43, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
				(v49, v50) = (v43, 1u32);
				break 'b5;
			} else {
				(v49, v50) = (v43, 1u32);
				break 'b5;
			}
		} else {
			(v49, v50) = (v19, v20);
			break 'b5;
		}
	}
	'b10: {
		v51 = bic_r(v5, v49);
		v52 = any(&v51);
		if v52 {
			'b11: {
				v57 = a7.wrapping_add(324u64);
				v58 = (((v57 as u64)) as *const u32).read_unaligned();
				v62 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v58 as u32), a8), splat(0u32 as u32))));
				v65 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v51, v62), 1);
				v66 = i4ce748229fe43cc9(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v51, a1, v65);
				v68 = cne_r(v66, splat(0u32 as u32));
				v69 = and_r(v51, v68);
				v70 = any(&v69);
				if v70 {
					v75 = fla((cx.fp as u64).wrapping_add(39936), 256);
					cpy(at((cx.fp as u64).wrapping_add(39936), iota(0), 256), [(a0 as u64); 8], &v69, 176);
					v77 = fla((cx.fp as u64).wrapping_add(40112), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a1 as u64), |j| (((cx.fp as u64).wrapping_add(40112)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v79 = fla((cx.fp as u64).wrapping_add(40120), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a4 as u64), |j| (((cx.fp as u64).wrapping_add(40120)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v81 = fla((cx.fp as u64).wrapping_add(40128), 256);
					{ let i = words1(iota(0)); stj_u64(v69, splat64(a7 as u64), |j| (((cx.fp as u64).wrapping_add(40128)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					v83 = fla((cx.fp as u64).wrapping_add(40136), 256);
					{ let i = words1(iota(0)); stj_u32(v69, a8, |j| (((cx.fp as u64).wrapping_add(40136)).wrapping_add(i[j] as u64 * 256)) as *mut u8); }
					cpy(at((cx.fp as u64).wrapping_add(39936).wrapping_add(208u64), iota(0), 256), [(a6 as u64); 8], &v69, 48);
					v87 = fla((cx.fp as u64).wrapping_add(48128), 256);
					cpyb((cx.fp as u64).wrapping_add(48128), (cx.fp as u64).wrapping_add(39936), &v69, 256);
					v89 = fla((cx.fp as u64).wrapping_add(9984), 256);
					cpyb((cx.fp as u64).wrapping_add(9984), (cx.fp as u64).wrapping_add(48128), &v69, 256);
					v91 = idb4cf1cf8d5471c8(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v69, v89, splat64(a5 as u64), a9, splat64(a11 as u64), splat(a12 as u32));
					v92 = bsl_r(v69, v91, splat(v50 as u32));
					v93 = orr_r(v49, v69);
					(v96, v97) = (v93, v92);
					break 'b11;
				} else {
					(v96, v97) = (v49, splat(v50 as u32));
					break 'b11;
				}
			}
			v98 = bic_r(v51, v96);
			v99 = any(&v98);
			if v99 {
				'b16: {
					v101 = (((v57 as u64)) as *const u32).read_unaligned();
					v105 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v101 as u32), a8), splat(1u32 as u32))));
					v108 = ld_u32((0u64.wrapping_add((a7 as u64))) as *const u8, ix_on(v98, v105), 1);
					v109 = fla((cx.fp as u64).wrapping_add(18432), 168);
					v110 = fla((cx.fp as u64).wrapping_add(23808), 168);
					i08bca339298b47d1(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a0, a2, v108, a3);
					v112 = fla((cx.fp as u64).wrapping_add(43520), 168);
					cpyb((cx.fp as u64).wrapping_add(23808), (cx.fp as u64).wrapping_add(43520), &v98, 168);
					cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(23808), &v98, 168);
					v118 = add_r(splat(352u32 as u32), mul_r(splat(8u32 as u32), add_r(mul_r(splat(8u32 as u32), v108), splat(0u32 as u32))));
					v121 = ld_u64((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v98, v118), 1);
					v122 = v121;
					if ((a10 == 1u32)) {
						break 'b16;
					} else {
						if ((a10 == 2u32)) {
							break 'b16;
						} else {
							if v99 {
								'b30: {
									if ((a10 == 3u32)) {
										v181 = ia67ad85b1b3122e2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v182 = lo::<1, 2>(v181);
										v184 = lo::<1, 2>(shr64(v181, (32u64 as u32) % 64));
										v185 = ib311d69d7c3dc627(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v184, v182);
										(v194, v195, v196, v197) = (v98, v185, splat(if false { u32::MAX } else { 0 }), v19);
										'l29: loop {
											'b42: {
												v198 = any(&v194);
												if v198 {
													v203 = cne_r(v195, splat(4294967295u32 as u32));
													v204 = and_r(v194, v203);
													v205 = any(&v204);
													if v205 {
														v208 = iea34e9c34d6b3732(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v204, a1, v109, v122, a7, a8, a9, v195);
														v209 = v208;
														v210 = and_r(v204, v209);
														v211 = bsl_r(v210, splat(if true { u32::MAX } else { 0 }), v196);
														v212 = orr_r(v197, v210);
														v213 = bic_r(v204, v212);
														v214 = bic_r(v213, v96);
														v215 = any(&v214);
														if v215 {
															v218 = ibf5c70b17979080e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v214, v109, v184, v182, v195);
															(v194, v195, v196, v197) = (v214, v218, v211, v212);
															continue 'l29;
														} else {
															v200 = v211;
															break 'b42;
														}
													} else {
														v200 = v196;
														break 'b42;
													}
												} else {
													v200 = v196;
													break 'b42;
												}
											}
											if v99 {
												v221 = and_r(v200, splat(1));
												v222 = add_r(a9, splat(12u32 as u32));
												v225 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v222), 1);
												v231 = cne_r(v221, and_r(cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v225.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32)), splat(1)));
												v232 = bic_r(v98, v231);
												v233 = bsl_r(v232, splat(0u32 as u32), splat(1u32 as u32));
												v192 = v233;
												break 'b30;
											} else {
												v192 = splat(0u32 as u32);
												break 'b30;
											}
										}
									} else {
										v187 = i9c33ab81c3c0e5ab(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
										v188 = v187;
										v189 = bic_r(v98, v188);
										v190 = bsl_r(v189, splat(0u32 as u32), splat(1u32 as u32));
										v192 = v190;
										break 'b30;
									}
								}
								if v99 {
									'b52: {
										v236 = ceq_r(v192, splat(1u32 as u32));
										v239 = and_r(v236, splat(if ((a11 != 0u64)) { u32::MAX } else { 0 }));
										v240 = and_r(v98, v239);
										v241 = any(&v240);
										if v241 {
											i26fde7639e103423(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v240, a7, a8, a11, a12, splat((1i64 as i32) as u32), 4294967295u32, splat(0u32 as u32));
											break 'b52;
										} else {
											break 'b52;
										}
									}
									v247 = bsl_r(v98, v192, v97);
									v73 = v247;
									break 'b10;
								} else {
									v73 = v97;
									break 'b10;
								}
							} else {
								v73 = v97;
								break 'b10;
							}
						}
					}
				}
				v126 = add_r(a9, splat(24u32 as u32));
				v129 = ld_u32((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v98, v126), 1);
				v130 = ia67ad85b1b3122e2(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, a1, v109, v122, a7, a8, a9);
				v131 = lo::<1, 2>(v130);
				v133 = lo::<1, 2>(shr64(v130, (32u64 as u32) % 64));
				v134 = ib311d69d7c3dc627(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v98, v109, v133, v131);
				(v141, v142, v143) = (v98, v134, splat(0u32 as u32));
				'l19: loop {
					'b28: {
						v144 = any(&v141);
						if v144 {
							v150 = cne_r(v142, splat(4294967295u32 as u32));
							v151 = and_r(v141, v150);
							v152 = any(&v151);
							if v152 {
								'b39: {
									v155 = iea34e9c34d6b3732(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v151, a1, v109, v122, a7, a8, a9, v142);
									v156 = v155;
									v157 = and_r(v151, v156);
									v158 = any(&v157);
									if v158 {
										'b45: {
											if ((a11 != 0u64)) {
												ief4f0b6d3379ca5e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v157, a7, a8, a11, add_r(splat(a12 as u32), v143), splat((1i64 as i32) as u32), v129, v142);
												break 'b45;
											} else {
												break 'b45;
											}
										}
										v173 = bsl_r(v157, add_r(v143, splat(1u32 as u32)), v143);
										v164 = v173;
										break 'b39;
									} else {
										v164 = v143;
										break 'b39;
									}
								}
								v165 = bic_r(v151, v96);
								v166 = any(&v165);
								if v166 {
									v175 = ibf5c70b17979080e(Cx { fp: cx.fp.wrapping_add(31744), ..cx }, v165, v109, v133, v131, v142);
									(v141, v142, v143) = (v165, v175, v164);
									continue 'l19;
								} else {
									v146 = v164;
									break 'b28;
								}
							} else {
								v146 = v143;
								break 'b28;
							}
						} else {
							v146 = v143;
							break 'b28;
						}
					}
					v147 = bsl_r(v98, v146, v97);
					v73 = v147;
					break 'b10;
				}
			} else {
				v73 = v97;
				break 'b10;
			}
		} else {
			v73 = splat(v50 as u32);
			break 'b10;
		}
	}
	return v73;
}

/// `merge_encruns_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e0a6b6dbab9dcd0(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v6: R<1>;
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
	let mut v76: R<1>;
	let mut v81: u32;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v88: u32;
	let mut v89: bool;
	let mut v92: R<1>;
	let mut v104: R<1>;
	let mut v100: u32;
	let mut v102: R<1>;
	let mut v93: R<1>;
	let mut v94: R<1>;
	let mut v95: R<1>;
	let mut v96: bool;
	let mut v105: R<1>;
	let mut v107: R<2>;
	let mut v108: R<2>;
	let mut v110: R<2>;
	let mut v113: R<2>;
	let mut v114: u64;
	let mut v115: u32;
	let mut v116: u64;
	let mut v117: R<2>;
	let mut v118: R<1>;
	let mut v119: R<2>;
	let mut v121: R<2>;
	let mut v124: u32;
	let mut v125: u64;
	let mut v126: R<2>;
	let mut v128: u32;
	let mut v129: u64;
	let mut v130: R<2>;
	let mut v132: R<2>;
	let mut v134: R<1>;
	let mut v135: R<2>;
	let mut v137: R<2>;
	let mut v140: R<2>;
	let mut v142: R<2>;
	v6 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (cx.fp as u64).wrapping_add(7936);
	v49 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v51 = (cx.fp as u64).wrapping_add(73216);
	core::ptr::copy((v51 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	core::ptr::copy((v49 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v54 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, a27);
	if ((v54 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v58 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v6, a5, a3, v54);
			v62 = a1.wrapping_add((((v54.wrapping_mul(v44) as u64)).wrapping_mul(4u64)));
			v65 = a2.wrapping_add(((v54.wrapping_mul(v46) as u64)));
			v71 = ((v54.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v72 = a4.wrapping_add(v71);
			v73 = a5.wrapping_add(v71);
			v76 = add_r(splat(a27.wrapping_sub(v58).wrapping_mul(8u32) as u32), a28);
			v81 = (((v72.wrapping_add((((0u32.wrapping_add(v47) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v82 = cge_r(v76, splat(v81 as u32));
			v83 = v82;
			v84 = bic_r(v6, v83);
			v85 = any(&v84);
			if v85 {
				'b8: {
					v88 = (((v73.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v89 = (v88 != 0u32);
					if v89 {
						v104 = splat(if v89 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v100 = (((v73.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v102 = bsl_r(v84, splat(if ((v100 != 0u32)) { u32::MAX } else { 0 }), splat(if v89 { u32::MAX } else { 0 }));
						v104 = v102;
						break 'b8;
					}
				}
				v105 = bsl_r(v84, v104, v82);
				v92 = v105;
				break 'b7;
			} else {
				v92 = v82;
				break 'b7;
			}
		}
		v93 = v92;
		v94 = and_r(v6, v93);
		v95 = bic_r(v6, v94);
		v96 = any(&v95);
		if v96 {
			v107 = fla((cx.fp as u64).wrapping_add(19968), 208);
			v108 = fla((cx.fp as u64).wrapping_add(26624), 208);
			i1167b9d22677fc2c(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v62, v65, false);
			v110 = fla((cx.fp as u64).wrapping_add(75776), 208);
			cpyb((cx.fp as u64).wrapping_add(26624), (cx.fp as u64).wrapping_add(75776), &v95, 208);
			cpyb((cx.fp as u64).wrapping_add(19968), (cx.fp as u64).wrapping_add(26624), &v95, 208);
			v113 = fla((cx.fp as u64).wrapping_add(33280), 64);
			v114 = v62.wrapping_add(4u64);
			v115 = (((v114 as u64)) as *const u32).read_unaligned();
			v116 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v115);
			v117 = fla((cx.fp as u64).wrapping_add(20172), 208);
			v118 = ld_u32(((cx.fp as u64).wrapping_add(20172)) as *const u8, iota(0), 208);
			v119 = fla((cx.fp as u64).wrapping_add(35328), 64);
			i509a421c3f9c10dd(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v116, v118);
			v121 = fla((cx.fp as u64).wrapping_add(59392), 64);
			cpyb((cx.fp as u64).wrapping_add(35328), (cx.fp as u64).wrapping_add(59392), &v95, 64);
			cpyb((cx.fp as u64).wrapping_add(33280), (cx.fp as u64).wrapping_add(35328), &v95, 64);
			v124 = (((v114 as u64)) as *const u32).read_unaligned();
			v125 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v124);
			v126 = fla((cx.fp as u64).wrapping_add(37632), 104);
			v128 = (((v62.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v129 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v48, v128);
			v130 = fla((cx.fp as u64).wrapping_add(56320), 64);
			cpyb((cx.fp as u64).wrapping_add(56320), (cx.fp as u64).wrapping_add(33280), &v95, 64);
			v132 = ld_u64(((cx.fp as u64).wrapping_add(56320)) as *const u8, iota(0), 64);
			v134 = lda_u32(add64(v132, splat64(4u64 as u64)), v95);
			v135 = fla((cx.fp as u64).wrapping_add(40960), 104);
			i639fa621e4e14464(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v129, v107, v134);
			v137 = fla((cx.fp as u64).wrapping_add(81920), 104);
			cpyb((cx.fp as u64).wrapping_add(40960), (cx.fp as u64).wrapping_add(81920), &v95, 104);
			cpyb((cx.fp as u64).wrapping_add(37632), (cx.fp as u64).wrapping_add(40960), &v95, 104);
			v140 = fla((cx.fp as u64).wrapping_add(44288), 352);
			i7975076e8e42e322(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v107, v113, v125, v126);
			v142 = fla((cx.fp as u64).wrapping_add(87552), 352);
			cpyb((cx.fp as u64).wrapping_add(44288), (cx.fp as u64).wrapping_add(87552), &v95, 352);
			ieb49730f994483c3(Cx { fp: cx.fp.wrapping_add(56320), ..cx }, v95, v140, v76);
			return ;
		} else {
			return ;
		}
	}
}

/// `atoms_place`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e7b7de815b010fd(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u64) {
	let mut v3: R<1>;
	let mut v15: u32;
	let mut v16: u64;
	let mut v17: u32;
	let mut v20: i32;
	let mut v23: i32;
	let mut v26: u32;
	let mut v30: u32;
	let mut v32: u32;
	let mut v37: u32;
	let mut v40: u32;
	let mut v45: u32;
	let mut v42: u32;
	let mut v43: bool;
	let mut v47: u32;
	let mut v50: u64;
	let mut v55: u64;
	let mut v65: u32;
	'b4: {
		v3 = k;
		v15 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v16 = (((a0 as u64)) as *const u64).read_unaligned();
		v17 = v15.wrapping_add(80u32);
		v20 = (((v17 & ((!7u32)))) as i32);
		v23 = (((v16.wrapping_add(((v17 as u64))) as u64)) as *const i32).read_unaligned();
		v26 = (v20.wrapping_add(v23.wrapping_mul((8i64 as i32))) as u32);
		v30 = (((v16.wrapping_add(((v15.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
		v32 = (((a2 as u32)) & v30);
		v37 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v32)) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v37 != 0u32)) {
			v40 = v32;
			'l3: loop {
				v42 = (v40.wrapping_add(1u32) & v30);
				v43 = any(&v3);
				if v43 {
					v65 = (((v16.wrapping_add(((v26.wrapping_add(8u32.wrapping_mul(v42)) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v65 != 0u32)) {
						v40 = v42;
						continue 'l3;
					} else {
						v45 = v42;
						break 'b4;
					}
				} else {
					v45 = v42;
					break 'b4;
				}
			}
		} else {
			v45 = v32;
			break 'b4;
		}
	}
	v47 = v26.wrapping_add(8u32.wrapping_mul(v45));
	v50 = v16.wrapping_add(((v47.wrapping_add(4u32) as u64)));
	(((v50 as u64)) as *mut u32).write_unaligned(((a2.wrapping_shr(32u64 as u32) as u32)));
	v55 = v16.wrapping_add(((v47 as u64)));
	(((v55 as u64)) as *mut u32).write_unaligned(a1.wrapping_add(1u32));
	return ;
}

/// `merge_places_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7e80f1e17511d6f2(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	i27b469182a3497a0(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `wave_head_size_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ea37f9321397c54(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v7: R<1>;
	let mut v36: u32;
	let mut v52: u32;
	let mut v53: u32;
	let mut v54: u64;
	let mut v55: u64;
	let mut v57: u64;
	let mut v60: u32;
	let mut v64: u32;
	let mut v68: u64;
	let mut v74: u64;
	let mut v75: u64;
	let mut v76: u64;
	let mut v79: R<1>;
	let mut v84: u32;
	let mut v85: R<1>;
	let mut v86: R<1>;
	let mut v87: R<1>;
	let mut v88: bool;
	let mut v91: u32;
	let mut v92: bool;
	let mut v95: R<1>;
	let mut v107: R<1>;
	let mut v103: u32;
	let mut v105: R<1>;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v108: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v119: u32;
	let mut v120: u64;
	let mut v123: R<1>;
	let mut v124: u32;
	let mut v125: R<1>;
	let mut v126: R<1>;
	let mut v127: R<1>;
	let mut v128: R<1>;
	let mut v129: bool;
	let mut v134: u32;
	let mut v135: R<1>;
	let mut v136: u32;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: bool;
	let mut v131: R<1>;
	let mut v144: u32;
	let mut v145: R<1>;
	let mut v146: u32;
	let mut v150: u32;
	let mut v151: R<1>;
	let mut v152: u32;
	let mut v155: u32;
	let mut v171: R<1>;
	let mut v172: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v173: bool;
	let mut v165: R<1>;
	let mut v166: bool;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: bool;
	let mut v168: u32;
	let mut v190: R<1>;
	let mut v191: R<1>;
	let mut v178: u64;
	let mut v179: bool;
	let mut v197: u32;
	let mut v198: u64;
	let mut v203: R<1>;
	let mut v204: u32;
	let mut v205: bool;
	let mut v209: R<1>;
	let mut v210: R<1>;
	let mut v211: bool;
	let mut v219: R<1>;
	let mut v220: bool;
	let mut v223: u32;
	v7 = k;
	v36 = 0u32;
	v52 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v53 = (((a3 as u64)) as *const u32).read_unaligned();
	v54 = (cx.fp as u64).wrapping_add(7936);
	v55 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v57 = (cx.fp as u64).wrapping_add(38912);
	core::ptr::copy((v57 as u64) as *const u8, (v55 as u64) as *mut u8, 176);
	core::ptr::copy((v55 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	v60 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, a27);
	if ((v60 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v64 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v7, a5, a3, v60);
			v68 = a1.wrapping_add((((v60.wrapping_mul(v52) as u64)).wrapping_mul(4u64)));
			v74 = ((v60.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v75 = a4.wrapping_add(v74);
			v76 = a5.wrapping_add(v74);
			v79 = add_r(splat(a27.wrapping_sub(v64).wrapping_mul(8u32) as u32), a28);
			v84 = (((v75.wrapping_add((((0u32.wrapping_add(v53) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v85 = cge_r(v79, splat(v84 as u32));
			v86 = v85;
			v87 = bic_r(v7, v86);
			v88 = any(&v87);
			if v88 {
				'b8: {
					v91 = (((v76.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v92 = (v91 != 0u32);
					if v92 {
						v107 = splat(if v92 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v103 = (((v76.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v105 = bsl_r(v87, splat(if ((v103 != 0u32)) { u32::MAX } else { 0 }), splat(if v92 { u32::MAX } else { 0 }));
						v107 = v105;
						break 'b8;
					}
				}
				v108 = bsl_r(v87, v107, v85);
				v95 = v108;
				break 'b7;
			} else {
				v95 = v85;
				break 'b7;
			}
		}
		v96 = v95;
		v97 = and_r(v7, v96);
		v98 = bic_r(v7, v97);
		v99 = any(&v98);
		if v99 {
			v111 = cne_r(v79, splat(0u32 as u32));
			v112 = and_r(v98, v111);
			v113 = orr_r(v97, v112);
			v114 = bic_r(v98, v113);
			v115 = any(&v114);
			if v115 {
				v119 = (((v68.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v120 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v114, v54, v119);
				(v123, v124, v125, v126, v127, v128) = (v114, 0u32, splat(v36 as u32), splat(v36 as u32), splat(v36 as u32), splat(0u32 as u32));
				'l13: loop {
					'b18: {
						v129 = any(&v123);
						if v129 {
							v134 = (((v120.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v135 = bsl_r(v123, splat(v134 as u32), v125);
							v136 = v134;
							v138 = splat(if ((v124 < v136)) { u32::MAX } else { 0 });
							v139 = and_r(v123, v138);
							v140 = any(&v139);
							if v140 {
								'b22: {
									v144 = (((v120.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
									v145 = bsl_r(v139, splat(v144 as u32), v126);
									v146 = v144;
									v150 = 384u32.wrapping_add(4u32.wrapping_mul(v146.wrapping_mul(v124).wrapping_add(3u32)));
									v151 = bsl_r(v139, splat(v150 as u32), v127);
									v152 = v150;
									v155 = (((v120.wrapping_add(((v152 as u64))) as u64)) as *const u32).read_unaligned();
									if ((v155.wrapping_shr(28u32 as u32) == 6u32)) {
										v161 = bsl_r(v139, add_r(v128, splat(1u32 as u32)), v128);
										v164 = v161;
										break 'b22;
									} else {
										v164 = v128;
										break 'b22;
									}
								}
								v165 = bic_r(v139, v113);
								v166 = any(&v165);
								if v166 {
									v168 = v124.wrapping_add(1u32);
									(v123, v124, v125, v126, v127, v128) = (v165, v168, v135, v145, v151, v164);
									continue 'l13;
								} else {
									v131 = v164;
									break 'b18;
								}
							} else {
								v131 = v128;
								break 'b18;
							}
						} else {
							v131 = v128;
							break 'b18;
						}
					}
					(v171, v172) = (v114, splat(16u32 as u32));
					'l21: loop {
						'b29: {
							v173 = any(&v171);
							if v173 {
								v184 = clt_r(v172, mul_r(splat(2u32 as u32), v131));
								v185 = and_r(v171, v184);
								v186 = any(&v185);
								if v186 {
									v190 = bsl_r(v185, mul_r(v172, splat(2u32 as u32)), v172);
									v191 = bic_r(v185, v113);
									(v171, v172) = (v191, v190);
									continue 'l21;
								} else {
									break 'b29;
								}
							} else {
								break 'b29;
							}
						}
						v178 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v172)), R([vdupq_n_u32(0); 1])))[first(&v114) & 7] as u64);
						v179 = i9403676859ec8fe0(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v114, v76, 4u32, v178);
						if ((!v179)) {
							return ;
						} else {
							if v115 {
								v197 = (((v68.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
								v198 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(22016), ..cx }, v114, v54, v197);
								(((v198.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v172)[last(&v114)] as u32));
								(v203, v204) = (v114, 0u32);
								'l34: loop {
									v205 = any(&v203);
									if v205 {
										v209 = clt_r(splat(v204 as u32), mul_r(splat(4u32 as u32), v172));
										v210 = and_r(v203, v209);
										v211 = any(&v210);
										if v211 {
											(((v198.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v204)) as u64))) as u64)) as *mut u32).write_unaligned(0u32);
											v219 = bic_r(v210, v113);
											v220 = any(&v219);
											if v220 {
												v223 = v204.wrapping_add(1u32);
												(v203, v204) = (v219, v223);
												continue 'l34;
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

/// `px_hash_row`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7eb3e04f5e9024aa(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v16: R<1>;
	let mut v18: u32;
	let mut v19: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: bool;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v35: R<1>;
	let mut v40: R<1>;
	let mut v43: R<1>;
	let mut v44: bool;
	let mut v46: u32;
	v1 = k;
	v16 = eor_r(splat(2654435769u32 as u32), orr_r(a2, R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32((((8u32 as u32) % 32) as i32)))))));
	(v18, v19) = (0u32, v16);
	'l1: loop {
		'b4: {
			v23 = cne_r(and_r(R(core::array::from_fn(|r| vshlq_u32(a3.0[r], vdupq_n_s32(-(((v18 as u32) % 32) as i32))))), splat(1u32 as u32)), splat(0u32 as u32));
			v24 = and_r(v1, v23);
			v25 = any(&v24);
			if v25 {
				v30 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v24, a0, a1, v18);
				v31 = v30;
				v35 = bsl_r(v24, mul_r(eor_r(v19, (lo::<1, 2>(v31))), splat(2246822519u32 as u32)), v19);
				v40 = bsl_r(v24, mul_r(eor_r(v35, (lo::<1, 2>(shr64(v31, (32u64 as u32) % 64)))), splat(3266489917u32 as u32)), v19);
				v43 = v40;
				break 'b4;
			} else {
				v43 = v19;
				break 'b4;
			}
		}
		'b9: {
			v44 = any(&v1);
			if v44 {
				v46 = v18.wrapping_add(1u32);
				if v44 {
					if ((v46 < 16u32)) {
						(v18, v19) = (v46, v43);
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
		return eor_r(v43, R(core::array::from_fn(|r| vshlq_u32(v43.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
	}
}

/// `probe_of_key`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7ed92b9de3629936(cx: Cx, k: R<1>, a0: u64, a1: R<1>, a2: u64, a3: R<1>, a4: R<1>) {
	let mut v1: R<1>;
	let mut v11: R<1>;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v16: R<2>;
	let mut v30: u64;
	let mut v35: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v38: u32;
	v1 = k;
	(v11, v12, v13) = (v1, 0u32, splat64(0u64 as u64));
	'l1: loop {
		'b6: {
			v14 = any(&v11);
			if v14 {
				v25 = clt_r(splat(v12 as u32), a4);
				v26 = and_r(v11, v25);
				v27 = any(&v26);
				if v27 {
					v30 = (v12 as u64);
					v35 = bsl_w(v26, orr_r(v13, splat64(v30.wrapping_shl(((4u32.wrapping_mul(v12) as u64)) as u32) as u64)), v13);
					if v27 {
						v38 = v12.wrapping_add(1u32);
						(v11, v12, v13) = (v26, v38, v35);
						continue 'l1;
					} else {
						v16 = v35;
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
		v17 = fla((cx.fp as u64).wrapping_add(6912), 352);
		i8b69ee7fb546ed2b(Cx { fp: cx.fp.wrapping_add(29696), ..cx }, v1, a0, a1, a2, a3, v16, a4);
		v19 = fla((cx.fp as u64).wrapping_add(59392), 352);
		cpyb((cx.fp as u64).wrapping_add(6912), (cx.fp as u64).wrapping_add(59392), &v1, 352);
		v21 = fla((cx.fp as u64).wrapping_add(18432), 352);
		cpyb((cx.fp as u64).wrapping_add(18432), (cx.fp as u64).wrapping_add(6912), &v1, 352);
		return ;
	}
}

/// `wave_retract_header_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f1ddcea656f1552(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: R<1>) {
	let mut v6: R<1>;
	let mut v34: u32;
	let mut v40: bool;
	let mut v41: u32;
	let mut v43: u32;
	let mut v44: u64;
	let mut v45: u64;
	let mut v47: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: R<2>;
	let mut v61: u64;
	let mut v62: u64;
	let mut v70: u32;
	let mut v71: R<1>;
	let mut v72: R<1>;
	let mut v73: R<1>;
	let mut v79: u64;
	let mut v80: u64;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v97: u32;
	let mut v98: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v114: R<1>;
	let mut v115: bool;
	let mut v117: R<1>;
	let mut v122: u64;
	let mut v123: u32;
	let mut v128: R<1>;
	let mut v130: R<2>;
	let mut v132: R<1>;
	let mut v133: u32;
	let mut v134: R<1>;
	let mut v137: R<1>;
	let mut v138: R<1>;
	let mut v139: R<1>;
	let mut v140: u32;
	let mut v143: u32;
	v6 = k;
	v34 = 0u32;
	v40 = false;
	v41 = (((a3 as u64)) as *const u32).read_unaligned();
	v43 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v44 = (cx.fp as u64).wrapping_add(7680);
	v45 = (cx.fp as u64).wrapping_add(13312);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v6, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v47 = (cx.fp as u64).wrapping_add(37376);
	core::ptr::copy((v47 as u64) as *const u8, (v45 as u64) as *mut u8, 176);
	core::ptr::copy((v45 as u64) as *const u8, (v44 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v41 == 0u32)) {
				v59 = fla((cx.fp as u64).wrapping_add(20480), 176);
				cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v53, 176);
				v61 = (l64(v59)[first(&v53) & 7] as u64);
				v62 = i7bab11eab762fdb7(Cx { fp: cx.fp.wrapping_add(27136), ..cx }, v53, v61);
				if ((v62 != 0u64)) {
					(((v62 as u64)) as *mut u32).write_unaligned(0u32);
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
				if ((0u32 < v43)) {
					(v70, v71, v72, v73) = (0u32, splat(if v40 { u32::MAX } else { 0 }), splat(v34 as u32), splat(v34 as u32));
					'l13: loop {
						'b18: {
							v79 = ((v70.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v80 = a4.wrapping_add(v79);
							v81 = a5.wrapping_add(v79);
							v86 = (((v80.wrapping_add((((32u32.wrapping_add(v41) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
							v87 = (v86 != 0u32);
							if v87 {
								'b19: {
									v97 = (((v81.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
									v98 = (v97 != 0u32);
									if v98 {
										v113 = splat(if v98 { u32::MAX } else { 0 });
										break 'b19;
									} else {
										v109 = (((v81.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v98 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v114 = bsl_r(v53, v113, v71);
								v115 = (words1(v114)[first(&v53) & 7] != 0);
								v117 = bsl_r(v53, splat(if ((!v115)) { u32::MAX } else { 0 }), splat(if v87 { u32::MAX } else { 0 }));
								(v101, v102) = (v117, v114);
								break 'b18;
							} else {
								(v101, v102) = (splat(if v87 { u32::MAX } else { 0 }), v71);
								break 'b18;
							}
						}
						'b22: {
							v103 = v101;
							v104 = and_r(v53, v103);
							v105 = any(&v104);
							if v105 {
								v122 = v80.wrapping_add((((160u32.wrapping_add(v41) as u64)).wrapping_mul(4u64)));
								v123 = (((v122 as u64)) as *const u32).read_unaligned();
								(((v122 as u64)) as *mut u32).write_unaligned(v123.wrapping_add(1u32));
								break 'b22;
							} else {
								break 'b22;
							}
						}
						'b25: {
							v128 = bic_r(v53, v103);
							if v105 {
								v130 = fla((cx.fp as u64).wrapping_add(20480), 176);
								cpy(at((cx.fp as u64).wrapping_add(20480), iota(0), 176), [(v44 as u64); 8], &v104, 176);
								v132 = bsl_r(v104, splat(1u32 as u32), v72);
								v133 = 1u32;
								v134 = bsl_r(v104, splat(v133 as u32), v73);
								(v137, v138) = (v134, v132);
								break 'b25;
							} else {
								(v137, v138) = (v73, v72);
								break 'b25;
							}
						}
						v139 = bsl_r(v128, splat(0u32 as u32), v137);
						v140 = (words1(v139)[first(&v53) & 7] as u32);
						iff045e865c06f23c(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, v80, a3, v140);
						if v54 {
							v143 = v70.wrapping_add(1u32);
							if v54 {
								if ((v143 < v43)) {
									(v70, v71, v72, v73) = (v143, v102, v138, v139);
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
		i50b85ae37046307f(Cx { fp: cx.fp.wrapping_add(20480), ..cx }, v53, a5, a3);
		return ;
	} else {
		return ;
	}
}

/// `wave_gate_lowest`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f558023bfd39295(cx: Cx) {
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
	i74492d389a2ebf83(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_rel_key_mix`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i7f9d3c2471731659(cx: Cx, k: R<1>, a0: R<2>, a1: u32, a2: R<2>, a3: R<2>) -> R<2> {
	let mut v4: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: bool;
	let mut v17: R<2>;
	let mut v18: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v41: R<2>;
	let mut v44: R<2>;
	let mut v48: R<2>;
	let mut v46: R<2>;
	'b3: {
		v4 = k;
		v11 = (l64(a0)[first(&v4) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v4, v13);
		v15 = any(&v14);
		if v15 {
			v17 = eor_r(a2, a3);
			v18 = lo::<1, 2>(v17);
			v20 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
			v21 = R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v23 = orr_r(v21, R(core::array::from_fn(|r| vshlq_u32(v20.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v24 = R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32((((16u32 as u32) % 32) as i32)))));
			v26 = orr_r(v24, R(core::array::from_fn(|r| vshlq_u32(v18.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v27 = eor_r(v18, v23);
			v29 = mul_r(v27, splat(((18446744072069020081u64 as u32)) as u32));
			v30 = eor_r(v20, v26);
			v32 = mul_r(v30, splat(((18446744071661406839u64 as u32)) as u32));
			v34 = eor_r(v29, R(core::array::from_fn(|r| vshlq_u32(v29.0[r], vdupq_n_s32(-(((15u32 as u32) % 32) as i32))))));
			v36 = eor_r(v32, R(core::array::from_fn(|r| vshlq_u32(v32.0[r], vdupq_n_s32(-(((13u32 as u32) % 32) as i32))))));
			v38 = eor_r(v34, R(core::array::from_fn(|r| vshlq_u32(v36.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v40 = eor_r(v36, R(core::array::from_fn(|r| vshlq_u32(v34.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))))));
			v41 = cat_w(v38, R([vdupq_n_u32(0); 1]));
			v44 = orr_r(shl64(cat_w(v40, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64), v41);
			v48 = v44;
			break 'b3;
		} else {
			v46 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(0), ..cx }, v4, v11, a1, a2, a3);
			v48 = v46;
			break 'b3;
		}
	}
	return v48;
}

/// `runs_row_digest`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i802b13e23115af99(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v3: R<1>;
	let mut v10: u32;
	let mut v13: R<2>;
	let mut v14: u32;
	let mut v20: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: bool;
	let mut v21: R<2>;
	let mut v25: u32;
	'b4: {
		v3 = k;
		v10 = (((a0.wrapping_add(344u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v10)) {
			(v13, v14) = (splat64(2611923443488327891u64 as u64), 0u32);
			'l3: loop {
				v15 = idf0392501011c1ba(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, a0, a1, v14);
				v17 = i48104c4e96b69729(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v13, v15);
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
			v20 = splat64(2611923443488327891u64 as u64);
			break 'b4;
		}
	}
	v21 = ibfbca435a49c6f0c(Cx { fp: cx.fp.wrapping_add(2048), ..cx }, v3, 0u64, 0u32, v20, 24301u64);
	return v21;
}

/// `wave_head_claim_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80375b514157c7a4(cx: Cx) {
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
	let mut v64: R<1>;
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
	v64 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie4635e99d8eda4ce(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64);
	return;
}

/// `packed_perm`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i8042c01ac90228ad(cx: Cx, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v5: R<1>;
	let mut v9: R<1>;
	let mut v11: u64;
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
		v11 = 0u64;
		v16 = (((40u32 & ((!7u32)))) as i64);
		v18 = (((a0.wrapping_add(40u64) as u64)) as *const i32).read_unaligned();
		v24 = a0.wrapping_add(((((v16.wrapping_add((((v18 as i64)).wrapping_mul((8i64 as i64)))) as u32)) as u64)));
		v26 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
		if ((0u32 < v26)) {
			(v29, v30, v31, v32) = (v5, 0u32, splat64(v11 as u64), v9);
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
			(v46, v47) = (v9, splat64(v11 as u64));
			break 'b4;
		}
	}
	v48 = bic_r(v5, v46);
	return bsl_w(v48, splat64(0u64 as u64), v47);
}

/// `consolidate_sort`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i807991cc7734095b(cx: Cx) {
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
	i9235d586cc2ee768(Cx { fp: cx.fp.wrapping_add(8192), ..cx }, v1, v2, v3, v4, v5, v6, v7, v8, v9, v10, v11, v12, v13, v14, v15, v16, v17, v18, v19, v20, v21, v22, v23, v24, v25, v26, v27, v28, v64, v65);
	return;
}

/// `clif_f16_start`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i80c2dc0c873c25a3(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v8: R<1>;
	let mut v13: u32;
	let mut v15: R<1>;
	let mut v16: R<1>;
	v0 = k;
	v8 = ibdc0c3fea26ad2ef(Cx { fp: cx.fp.wrapping_add(1536), ..cx }, v0, a0, a1, a2, a3);
	v13 = (((a1.wrapping_add((((92u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
	v15 = clt_r(v8, splat(v13 as u32));
	v16 = bic_r(v0, v15);
	return bsl_r(v16, splat(v13 as u32), v8);
}

/// `text_hex`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i810047f1ee295a69(cx: Cx, k: R<1>, a0: u64, a1: u32, a2: u32) -> u32 {
	let mut v4: R<1>;
	let mut v11: u32;
	let mut v12: R<1>;
	let mut v22: u8;
	let mut v30: u32;
	let mut v27: u32;
	let mut v36: u32;
	let mut v38: u32;
	let mut v39: u32;
	let mut v40: R<1>;
	let mut v41: u64;
	let mut v49: R<1>;
	let mut v50: u64;
	let mut v51: u32;
	let mut v44: u8;
	let mut v45: u32;
	let mut v46: u32;
	let mut v52: R<1>;
	let mut v54: u32;
	let mut v63: u32;
	let mut v60: u32;
	let mut v66: u32;
	let mut v69: R<1>;
	let mut v76: R<1>;
	let mut v77: u32;
	let mut v78: u64;
	let mut v71: u64;
	let mut v73: u64;
	let mut v79: R<1>;
	let mut v80: bool;
	let mut v82: R<1>;
	let mut v86: u32;
	'b5: {
		v4 = k;
		v11 = 0u32;
		v12 = R([vdupq_n_u32(0); 1]);
		if ((a1 < a2)) {
			v22 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u8).read_unaligned();
			if ((((v22 as i32)) == (43i64 as i32))) {
				v27 = a1.wrapping_add(1u32);
				v30 = v27;
				break 'b5;
			} else {
				v30 = a1;
				break 'b5;
			}
		} else {
			v30 = a1;
			break 'b5;
		}
	}
	'b8: {
		if ((v30 == a2)) {
			v36 = 4294967295u32;
			break 'b8;
		} else {
			'b12: {
				if ((v30 < a2)) {
					(v38, v39, v40, v41) = (v30, v11, v12, 0u64);
					'l11: loop {
						'b15: {
							v44 = (((a0.wrapping_add(((v38 as u64))) as u64)) as *const u8).read_unaligned();
							v45 = (v44 as u32);
							v46 = v45.wrapping_sub(48u32);
							if ((v46 < 10u32)) {
								v63 = v46;
								break 'b15;
							} else {
								v60 = ((v45 | 32u32)).wrapping_sub(97u32);
								if ((v60 < 6u32)) {
									v66 = v60.wrapping_add(10u32);
									v63 = v66;
									break 'b15;
								} else {
									v63 = 16u32;
									break 'b15;
								}
							}
						}
						'b20: {
							if ((v63 == 16u32)) {
								v69 = orr_r(v40, v4);
								(v76, v77, v78) = (v69, 4294967295u32, v41);
								break 'b20;
							} else {
								v71 = v41.wrapping_mul(16u64);
								v73 = v71.wrapping_add(((v63 as u64)));
								if ((v73 > 4294967295u64)) {
									v82 = orr_r(v40, v4);
									(v76, v77, v78) = (v82, 4294967295u32, v73);
									break 'b20;
								} else {
									(v76, v77, v78) = (v40, v39, v73);
									break 'b20;
								}
							}
						}
						v79 = bic_r(v4, v76);
						v80 = any(&v79);
						if v80 {
							v86 = if any(&v79) { v38.wrapping_add(1u32) } else { v38 };
							if v80 {
								if ((v86 < a2)) {
									(v38, v39, v40, v41) = (v86, v77, v76, v78);
									continue 'l11;
								} else {
									(v49, v50, v51) = (v76, v78, v77);
									break 'b12;
								}
							} else {
								(v49, v50, v51) = (v76, v78, v77);
								break 'b12;
							}
						} else {
							(v49, v50, v51) = (v76, v78, v77);
							break 'b12;
						}
					}
				} else {
					(v49, v50, v51) = (v12, 0u64, v11);
					break 'b12;
				}
			}
			v52 = bic_r(v4, v49);
			v54 = if any(&v52) { ((v50 as u32)) } else { v51 };
			v36 = v54;
			break 'b8;
		}
	}
	return v36;
}

/// `wave_head_write_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i81646fc72c4d099a(cx: Cx, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64, a4: u64, a5: u64, a6: u64, a7: u64, a8: u64, a9: u64, a10: u64, a11: u64, a12: u64, a13: u64, a14: u64, a15: u64, a16: u64, a17: u64, a18: u64, a19: u64, a20: u64, a21: u64, a22: u64, a23: u64, a24: u64, a25: u64, a26: u64, a27: u32, a28: R<1>) {
	let mut v13: R<1>;
	let mut v43: u32;
	let mut v72: u32;
	let mut v74: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v79: u64;
	let mut v82: u32;
	let mut v86: u32;
	let mut v90: u64;
	let mut v93: u64;
	let mut v99: u64;
	let mut v100: u64;
	let mut v101: u64;
	let mut v104: R<1>;
	let mut v109: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: u32;
	let mut v117: bool;
	let mut v120: R<1>;
	let mut v132: R<1>;
	let mut v128: u32;
	let mut v130: R<1>;
	let mut v121: R<1>;
	let mut v122: R<1>;
	let mut v123: R<1>;
	let mut v124: bool;
	let mut v133: R<1>;
	let mut v136: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v140: u64;
	let mut v142: u32;
	let mut v143: u64;
	let mut v145: u32;
	let mut v146: u64;
	let mut v148: u32;
	let mut v149: u64;
	let mut v151: u32;
	let mut v152: u64;
	let mut v153: u64;
	let mut v154: u32;
	let mut v158: R<1>;
	let mut v161: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: R<1>;
	let mut v168: bool;
	let mut v171: u32;
	let mut v173: u32;
	let mut v174: R<1>;
	let mut v175: R<1>;
	let mut v176: R<1>;
	let mut v178: R<1>;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v185: R<1>;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v191: u32;
	let mut v195: R<1>;
	let mut v198: R<1>;
	let mut v199: R<1>;
	let mut v200: R<1>;
	let mut v201: R<1>;
	let mut v204: R<1>;
	let mut v205: u64;
	let mut v206: u64;
	let mut v207: u32;
	let mut v208: u64;
	let mut v209: u64;
	let mut v210: u32;
	let mut v211: u64;
	let mut v212: u64;
	let mut v214: u64;
	let mut v218: R<1>;
	let mut v220: u32;
	let mut v223: R<1>;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: R<1>;
	let mut v230: R<1>;
	let mut v231: R<1>;
	let mut v232: bool;
	let mut v235: R<1>;
	let mut v237: R<1>;
	let mut v238: R<1>;
	let mut v239: R<1>;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v244: R<1>;
	let mut v248: R<1>;
	let mut v251: R<1>;
	let mut v254: R<1>;
	let mut v255: R<2>;
	let mut v258: R<1>;
	let mut v261: R<1>;
	let mut v264: R<2>;
	let mut v265: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: bool;
	let mut v245: R<1>;
	let mut v246: bool;
	let mut v273: R<1>;
	let mut v277: R<1>;
	let mut v278: R<2>;
	let mut v296: R<1>;
	let mut v297: u32;
	let mut v432: R<1>;
	let mut v433: R<1>;
	let mut v434: R<1>;
	let mut v435: R<1>;
	let mut v436: bool;
	let mut v298: bool;
	let mut v283: R<1>;
	let mut v286: R<1>;
	let mut v287: R<1>;
	let mut v290: R<1>;
	let mut v291: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: bool;
	let mut v439: u32;
	let mut v443: R<1>;
	let mut v446: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: u64;
	let mut v452: u32;
	let mut v454: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v306: R<1>;
	let mut v307: R<1>;
	let mut v308: bool;
	let mut v340: R<1>;
	let mut v341: R<1>;
	let mut v345: R<1>;
	let mut v346: R<2>;
	let mut v348: R<1>;
	let mut v349: R<1>;
	let mut v350: bool;
	let mut v460: R<2>;
	let mut v461: R<1>;
	let mut v311: R<2>;
	let mut v313: R<1>;
	let mut v314: bool;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: bool;
	let mut v361: R<1>;
	let mut v362: u32;
	let mut v355: R<1>;
	let mut v464: R<1>;
	let mut v466: R<1>;
	let mut v467: R<1>;
	let mut v468: bool;
	let mut v317: u32;
	let mut v320: R<2>;
	let mut v363: bool;
	let mut v357: R<1>;
	let mut v358: R<1>;
	let mut v359: bool;
	let mut v470: u32;
	let mut v471: u64;
	let mut v472: R<1>;
	let mut v473: R<1>;
	let mut v476: R<1>;
	let mut v482: R<1>;
	let mut v488: R<1>;
	let mut v494: R<1>;
	let mut v500: R<1>;
	let mut v502: R<2>;
	let mut v503: R<1>;
	let mut v504: R<1>;
	let mut v505: bool;
	let mut v508: R<1>;
	let mut v325: R<1>;
	let mut v326: R<1>;
	let mut v328: R<1>;
	let mut v330: R<2>;
	let mut v335: R<2>;
	let mut v336: R<1>;
	let mut v382: R<1>;
	let mut v383: R<1>;
	let mut v384: bool;
	let mut v400: R<1>;
	let mut v401: u32;
	let mut v512: R<1>;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v521: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<2>;
	let mut v528: R<1>;
	let mut v529: R<2>;
	let mut v531: R<2>;
	let mut v533: R<2>;
	let mut v534: R<1>;
	let mut v537: R<1>;
	let mut v509: R<1>;
	let mut v510: bool;
	let mut v387: R<2>;
	let mut v389: R<1>;
	let mut v390: bool;
	let mut v365: R<1>;
	let mut v367: u32;
	let mut v369: R<2>;
	let mut v374: R<2>;
	let mut v375: i32;
	let mut v379: R<1>;
	let mut v402: bool;
	let mut v398: R<1>;
	let mut v542: R<1>;
	let mut v544: R<2>;
	let mut v549: R<1>;
	let mut v555: R<1>;
	let mut v572: R<1>;
	let mut v576: R<1>;
	let mut v577: R<2>;
	let mut v580: R<1>;
	let mut v581: u32;
	let mut v393: u32;
	let mut v417: R<1>;
	let mut v418: R<1>;
	let mut v419: bool;
	let mut v560: u32;
	let mut v561: u64;
	let mut v562: R<2>;
	let mut v564: R<1>;
	let mut v582: bool;
	let mut v422: R<2>;
	let mut v424: R<1>;
	let mut v425: bool;
	let mut v404: R<1>;
	let mut v407: R<2>;
	let mut v570: R<1>;
	let mut v589: R<1>;
	let mut v590: R<1>;
	let mut v591: bool;
	let mut v428: u32;
	let mut v594: R<2>;
	let mut v596: R<1>;
	let mut v597: bool;
	let mut v584: R<1>;
	let mut v585: R<1>;
	let mut v586: bool;
	let mut v600: u32;
	let mut v603: R<1>;
	let mut v604: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v613: R<1>;
	let mut v616: R<1>;
	let mut v622: R<1>;
	let mut v624: R<2>;
	let mut v629: R<2>;
	let mut v630: R<1>;
	let mut v633: R<1>;
	let mut v634: bool;
	let mut v636: u32;
	let mut v637: u64;
	let mut v638: R<2>;
	let mut v639: R<1>;
	let mut v640: R<1>;
	let mut v641: R<1>;
	let mut v649: R<1>;
	let mut v650: R<1>;
	let mut v651: bool;
	let mut v653: u32;
	let mut v654: u64;
	let mut v655: u32;
	let mut v656: u64;
	let mut v658: u32;
	v13 = k;
	v43 = 0u32;
	v72 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v74 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v75 = (((a3 as u64)) as *const u32).read_unaligned();
	v76 = (cx.fp as u64).wrapping_add(7936);
	v77 = (cx.fp as u64).wrapping_add(13568);
	i34ae136cbd948596(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a0, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17, a18, a19, a20, a21, a22, a23, a24, a25, a26);
	v79 = (cx.fp as u64).wrapping_add(49664);
	core::ptr::copy((v79 as u64) as *const u8, (v77 as u64) as *mut u8, 176);
	core::ptr::copy((v77 as u64) as *const u8, (v76 as u64) as *mut u8, 176);
	v82 = ie354262465c08638(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, a27);
	if ((v82 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v86 = i8d3b75f757adcf0e(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v13, a5, a3, v82);
			v90 = a1.wrapping_add((((v82.wrapping_mul(v72) as u64)).wrapping_mul(4u64)));
			v93 = a2.wrapping_add(((v82.wrapping_mul(v74) as u64)));
			v99 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v100 = a4.wrapping_add(v99);
			v101 = a5.wrapping_add(v99);
			v104 = add_r(splat(a27.wrapping_sub(v86).wrapping_mul(8u32) as u32), a28);
			v109 = (((v100.wrapping_add((((0u32.wrapping_add(v75) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v104, splat(v109 as u32));
			v111 = v110;
			v112 = bic_r(v13, v111);
			v113 = any(&v112);
			if v113 {
				'b8: {
					v116 = (((v101.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
					v117 = (v116 != 0u32);
					if v117 {
						v132 = splat(if v117 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						v128 = (((v101.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
						v130 = bsl_r(v112, splat(if ((v128 != 0u32)) { u32::MAX } else { 0 }), splat(if v117 { u32::MAX } else { 0 }));
						v132 = v130;
						break 'b8;
					}
				}
				v133 = bsl_r(v112, v132, v110);
				v120 = v133;
				break 'b7;
			} else {
				v120 = v110;
				break 'b7;
			}
		}
		v121 = v120;
		v122 = and_r(v13, v121);
		v123 = bic_r(v13, v122);
		v124 = any(&v123);
		if v124 {
			v136 = (((v90.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v137 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v136);
			v139 = (((v90.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v140 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v139);
			v142 = (((v90.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v143 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v142);
			v145 = (((v90.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
			v146 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v145);
			v148 = (((v90.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v149 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v148);
			v151 = (((v90.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
			v152 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v123, v76, v151);
			v153 = v149.wrapping_add(324u64);
			v154 = (((v153 as u64)) as *const u32).read_unaligned();
			v158 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v154 as u32), v104), splat(3u32 as u32))));
			v161 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v123, v158), 1);
			v164 = cne_r(R(core::array::from_fn(|r| vshlq_u32(v161.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(6u32 as u32));
			v165 = and_r(v123, v164);
			v166 = orr_r(v122, v165);
			v167 = bic_r(v123, v166);
			v168 = any(&v167);
			if v168 {
				v171 = (((v93 as u64)) as *const u32).read_unaligned();
				v173 = (((v93.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
				v174 = icd6ecb6b4d7be6d4(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171);
				v175 = i49762a983e4dd470(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v167, v137, v146, v149, v104, v171, v173);
				v176 = cne_r(v175, splat(4294967295u32 as u32));
				v178 = and_r(v176, cne_r(v175, splat(4294967294u32 as u32)));
				v180 = and_r(v178, cne_r(v175, splat(4294967293u32 as u32)));
				v184 = ceq_r(and_r(v180, cne_r(v175, splat(4294967292u32 as u32))), R([vdupq_n_u32(0); 1]));
				v185 = and_r(v167, v184);
				v186 = orr_r(v166, v185);
				v187 = bic_r(v167, v186);
				v188 = any(&v187);
				if v188 {
					'b19: {
						v191 = (((v153 as u64)) as *const u32).read_unaligned();
						v195 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v191 as u32), v104), splat(0u32 as u32))));
						v198 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v187, v195), 1);
						v199 = i6266100bcb3cfb0c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v198, v171);
						v200 = and_r(v161, splat(268435455u32 as u32));
						v201 = add_r(v199, splat(8u32 as u32));
						v204 = ld_u32((0u64.wrapping_add((v137 as u64))) as *const u8, ix_on(v187, v201), 1);
						v205 = (cx.fp as u64).wrapping_add(23552);
						v206 = v90.wrapping_add(56u64);
						v207 = (((v206 as u64)) as *const u32).read_unaligned();
						v208 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v207);
						v209 = v90.wrapping_add(60u64);
						v210 = (((v209 as u64)) as *const u32).read_unaligned();
						v211 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v76, v210);
						v212 = (cx.fp as u64).wrapping_add(25088);
						ic2d1a160672a4bbe(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v90, v208, v211, 5u32, v173, 2u32);
						v214 = (cx.fp as u64).wrapping_add(35840);
						core::ptr::copy((v214 as u64) as *const u8, (v212 as u64) as *mut u8, 48);
						core::ptr::copy((v212 as u64) as *const u8, (v205 as u64) as *mut u8, 48);
						v218 = add_r(splat(v173.wrapping_mul(8u32) as u32), v175);
						v220 = (((v146.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
						v223 = add_r(add_r(splat(v220 as u32), mul_r(splat(128u32 as u32), v218)), splat(8u32 as u32));
						v226 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v187, v223), 1);
						v227 = cne_r(v226, splat(0u32 as u32));
						v228 = ifd57abcf92016461(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v187, v137, v146, v149, v104, v171);
						v230 = cne_r(v228, splat(4294967295u32 as u32));
						v231 = and_r(v187, v230);
						v232 = any(&v231);
						if v232 {
							v235 = ibb301b8679dbdc85(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v231, v76, v137, v140, v143, v146, v205, v149, v152, v104, v171, v173);
							v237 = ceq_r(v235, splat(4294967295u32 as u32));
							v238 = and_r(v231, v237);
							v239 = orr_r(v186, v238);
							v240 = bic_r(v231, v239);
							v241 = any(&v240);
							if v241 {
								'b25: {
									v248 = mul_r(splat(4u32 as u32), v235);
									v251 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(2u32 as u32))));
									v254 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v251), 1);
									v255 = cat_w(v254, R([vdupq_n_u32(0); 1]));
									v258 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(1u32 as u32))));
									v261 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v258), 1);
									v264 = add64(v255, sx64(v261));
									v265 = cne_r(v200, splat(268435455u32 as u32));
									v268 = and_r(v265, cne_r(v200, splat(268435454u32 as u32)));
									v269 = and_r(v240, v268);
									v270 = any(&v269);
									if v270 {
										v273 = add_r(splat(5u32 as u32), v175);
										v277 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v269, v273), 4);
										v278 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v269, v76, v277);
										(v296, v297) = (v269, 0u32);
										'l24: loop {
											'b36: {
												v298 = any(&v296);
												if v298 {
													v306 = clt_r(splat(v297 as u32), v204);
													v307 = and_r(v296, v306);
													v308 = any(&v307);
													if v308 {
														v311 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v76, v137, v140, v143, v146, v205, v149, v104, v199, v297);
														id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v307, v278, v200, splat(v297 as u32), v311);
														v313 = bic_r(v307, v239);
														v314 = any(&v313);
														if v314 {
															v317 = v297.wrapping_add(1u32);
															(v296, v297) = (v313, v317);
															continue 'l24;
														} else {
															break 'b36;
														}
													} else {
														break 'b36;
													}
												} else {
													break 'b36;
												}
											}
											'b48: {
												v300 = bic_r(v269, v239);
												v301 = v227;
												v302 = and_r(v300, v301);
												v303 = any(&v302);
												if v303 {
													v320 = i6ed1af29f9f60e9f(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v76, v137, v146, v205, v149, v104);
													id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v302, v278, v200, v204, v320);
													break 'b48;
												} else {
													break 'b48;
												}
											}
											v325 = eq64(v255, splat64((0i64 as i64) as u64));
											v326 = bic_r(v300, v325);
											v328 = bsl_r(v326, splat((-1i64 as i32) as u32), splat((1i64 as i32) as u32));
											v330 = lda_u64(add64(v278, splat64(600u64 as u64)), v300);
											v335 = add64(v278, add64(v330, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
											v336 = v328;
											sta_u32(v335, v300, v336);
											ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v300, v278, v200, v336);
											break 'b25;
										}
									} else {
										break 'b25;
									}
								}
								v283 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v248, splat(3u32 as u32))));
								v286 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v240, v283), 1);
								v287 = eq64(v255, v264);
								v290 = orr_r(v287, ceq_r(v286, splat(268435455u32 as u32)));
								v291 = and_r(v240, v290);
								v292 = orr_r(v239, v291);
								v293 = bic_r(v240, v292);
								v294 = any(&v293);
								if v294 {
									'b45: {
										v340 = ided961c3499c679c(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v137, v146, v149, v104, v171);
										v341 = add_r(splat(5u32 as u32), v340);
										v345 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v293, v341), 4);
										v346 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v293, v76, v345);
										v348 = lt64s(splat64((0i64 as i64) as u64), v255);
										v349 = and_r(v293, v348);
										v350 = any(&v349);
										if v350 {
											(v361, v362) = (v349, 0u32);
											'l44: loop {
												'b58: {
													v363 = any(&v361);
													if v363 {
														v382 = clt_r(splat(v362 as u32), v204);
														v383 = and_r(v361, v382);
														v384 = any(&v383);
														if v384 {
															v387 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v76, v137, v140, v143, v146, v205, v149, v104, v199, v362);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v383, v346, v286, splat(v362 as u32), v387);
															v389 = bic_r(v383, v292);
															v390 = any(&v389);
															if v390 {
																v393 = v362.wrapping_add(1u32);
																(v361, v362) = (v389, v393);
																continue 'l44;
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
												v365 = bic_r(v349, v292);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v365, v346, v286, v204, v255);
												v367 = ((-1i64 as i32) as u32);
												v369 = lda_u64(add64(v346, splat64(600u64 as u64)), v365);
												v374 = add64(v346, add64(v369, cat_w(mul_r(splat(4u32 as u32), v286), R([vdupq_n_u32(0); 1]))));
												v375 = (v367 as i32);
												sta_u32(v374, v365, splat(v375 as u32));
												ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v365, v346, v286, splat(v375 as u32));
												v379 = bsl_r(v365, add_r(v286, splat(1u32 as u32)), v286);
												v355 = v379;
												break 'b45;
											}
										} else {
											v355 = v286;
											break 'b45;
										}
									}
									'b60: {
										v357 = lt64s(splat64((0i64 as i64) as u64), v264);
										v358 = and_r(v293, v357);
										v359 = any(&v358);
										if v359 {
											(v400, v401) = (v358, 0u32);
											'l59: loop {
												'b73: {
													v402 = any(&v400);
													if v402 {
														v417 = clt_r(splat(v401 as u32), v204);
														v418 = and_r(v400, v417);
														v419 = any(&v418);
														if v419 {
															v422 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v418, v76, v137, v140, v143, v146, v205, v149, v104, v199, v401);
															id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v418, v346, v355, splat(v401 as u32), v422);
															v424 = bic_r(v418, v292);
															v425 = any(&v424);
															if v425 {
																v428 = v401.wrapping_add(1u32);
																(v400, v401) = (v424, v428);
																continue 'l59;
															} else {
																break 'b73;
															}
														} else {
															break 'b73;
														}
													} else {
														break 'b73;
													}
												}
												v404 = bic_r(v358, v292);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v404, v346, v355, v204, v264);
												v407 = lda_u64(add64(v346, splat64(600u64 as u64)), v404);
												sta_u32(add64(v346, add64(v407, cat_w(mul_r(splat(4u32 as u32), v355), R([vdupq_n_u32(0); 1])))), v404, splat((1i64 as i32) as u32));
												ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v404, v346, v355, splat((1i64 as i32) as u32));
												break 'b60;
											}
										} else {
											break 'b60;
										}
									}
									v398 = orr_r(v292, v293);
									v244 = v398;
									break 'b19;
								} else {
									v244 = v292;
									break 'b19;
								}
							} else {
								v244 = v239;
								break 'b19;
							}
						} else {
							v244 = v186;
							break 'b19;
						}
					}
					v245 = bic_r(v187, v244);
					v246 = any(&v245);
					if v246 {
						v432 = ceq_r(v200, splat(268435455u32 as u32));
						v433 = and_r(v245, v432);
						v434 = orr_r(v244, v433);
						v435 = bic_r(v245, v434);
						v436 = any(&v435);
						if v436 {
							'b39: {
								v439 = (((v153 as u64)) as *const u32).read_unaligned();
								v443 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v439 as u32), v104), splat(2u32 as u32))));
								v446 = ld_u32((0u64.wrapping_add((v149 as u64))) as *const u8, ix_on(v435, v443), 1);
								v448 = v446;
								v449 = v227;
								v450 = and_r(v435, v449);
								v451 = (cx.fp as u64).wrapping_add(23584);
								v452 = (((base_on(&v450, (v451 as u64)) as u64)) as *const u32).read_unaligned();
								v454 = and_r(v227, splat(if ((v452 != 0u32)) { u32::MAX } else { 0 }));
								v455 = v454;
								v456 = and_r(v435, v455);
								v457 = any(&v456);
								if v457 {
									v460 = fla((cx.fp as u64).wrapping_add(27392), 128);
									v461 = i308dfea2d8e5a69d(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v456, v76, v137, v140, v143, v146, v205, v149, v104, v199, v460);
									break 'b39;
								} else {
									break 'b39;
								}
							}
							'b55: {
								v464 = v448;
								v466 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
								v467 = and_r(v435, v466);
								v468 = any(&v467);
								if v468 {
									'b61: {
										v470 = (((v206 as u64)) as *const u32).read_unaligned();
										v471 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v76, v470);
										v472 = i9c70e813db32d1a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v467, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
										v473 = mul_r(splat(8u32 as u32), v200);
										v476 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(0u32 as u32))));
										{ let i = words1(v476); stj_u32(v467, v174, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v482 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(1u32 as u32))));
										{ let i = words1(v482); stj_u32(v467, v472, |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v488 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(2u32 as u32))));
										{ let i = words1(v488); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v494 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(3u32 as u32))));
										{ let i = words1(v494); stj_u32(v467, splat(268435455u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v500 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(4u32 as u32))));
										v502 = add64(splat64(v471 as u64), cat_w(v500, R([vdupq_n_u32(0); 1])));
										v503 = and_r(v467, v455);
										v504 = bic_r(v467, v455);
										v505 = any(&v503);
										if v505 {
											v512 = mul_r(splat(8u32 as u32), v174);
											v515 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(2u32 as u32))));
											v518 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v503, v515), 1);
											v521 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(v512, splat(1u32 as u32))));
											v524 = ld_u32((0u64.wrapping_add((v146 as u64))) as *const u8, ix_on(v503, v521), 1);
											v525 = sub_r(v524, splat(1u32 as u32));
											v526 = fla((cx.fp as u64).wrapping_add(32768), 176);
											cpy(at((cx.fp as u64).wrapping_add(32768), iota(0), 176), [(v76 as u64); 8], &v503, 176);
											v528 = i5f589392b9508c00(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v518, v472);
											v529 = fla((cx.fp as u64).wrapping_add(39168), 80);
											id6a7e2676bb31673(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v526, v528);
											v531 = fla((cx.fp as u64).wrapping_add(51200), 80);
											cpyb((cx.fp as u64).wrapping_add(39168), (cx.fp as u64).wrapping_add(51200), &v503, 80);
											v533 = i6972dc38e5a1a42b(Cx { fp: cx.fp.wrapping_add(42496), ..cx }, v503, v529, v472, v525);
											v534 = lo::<1, 2>(v533);
											v537 = v534;
											break 'b61;
										} else {
											v537 = splat(v43 as u32);
											break 'b61;
										}
									}
									'b74: {
										{ let i = words1(v500); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), v537), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v542 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(5u32 as u32))));
										v544 = add64(splat64(v471 as u64), cat_w(v542, R([vdupq_n_u32(0); 1])));
										{ let i = words1(v542); stj_u32(v467, bsl_r(v504, splat(0u32 as u32), splat(1u32 as u32)), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v549 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(6u32 as u32))));
										{ let i = words1(v549); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v555 = add_r(splat(448u32 as u32), mul_r(splat(4u32 as u32), add_r(v473, splat(7u32 as u32))));
										{ let i = words1(v555); stj_u32(v467, splat(0u32 as u32), |j| ((0u64.wrapping_add((v471 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										if v505 {
											v560 = (((v209 as u64)) as *const u32).read_unaligned();
											v561 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v76, v560);
											v562 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v564 = orr_r(splat(2147483648u32 as u32), R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32))))));
											ib207fd4680a38827(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v503, v76, v146, v205, v561, v175, v562, v204, false, orr_r(v564, add_r(v200, splat(1u32 as u32))));
											break 'b74;
										} else {
											break 'b74;
										}
									}
									v570 = orr_r(v434, v467);
									v508 = v570;
									break 'b55;
								} else {
									v508 = v434;
									break 'b55;
								}
							}
							v509 = bic_r(v435, v508);
							v510 = any(&v509);
							if v510 {
								v572 = add_r(splat(5u32 as u32), v175);
								v576 = ld_u32((0u64.wrapping_add((v90 as u64))) as *const u8, ix_on(v509, v572), 4);
								v577 = i834c34a4ef6d9443(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v509, v76, v576);
								(v580, v581) = (v509, 0u32);
								'l70: loop {
									'b81: {
										v582 = any(&v580);
										if v582 {
											v589 = clt_r(splat(v581 as u32), v204);
											v590 = and_r(v580, v589);
											v591 = any(&v590);
											if v591 {
												v594 = ic1b11067c013d748(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v76, v137, v140, v143, v146, v205, v149, v104, v199, v581);
												id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v590, v577, v200, splat(v581 as u32), v594);
												v596 = bic_r(v590, v508);
												v597 = any(&v596);
												if v597 {
													v600 = v581.wrapping_add(1u32);
													(v580, v581) = (v596, v600);
													continue 'l70;
												} else {
													break 'b81;
												}
											} else {
												break 'b81;
											}
										} else {
											break 'b81;
										}
									}
									'b86: {
										v584 = and_r(v509, v449);
										v585 = bic_r(v509, v449);
										v586 = any(&v584);
										if v586 {
											v603 = i0ae5c43ea8fa3299(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v137, v146, v149, v104, v171, v173);
											v604 = ifeab028752f2fa4a(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v76, v137, v140, v143, v146, v205, v149, v152, v104, v199, v603, v171, v173);
											v607 = v604;
											break 'b86;
										} else {
											v607 = splat(v43 as u32);
											break 'b86;
										}
									}
									'b89: {
										v608 = bsl_r(v585, splat(4294967295u32 as u32), v607);
										if v586 {
											v613 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(4u32 as u32), v608), splat(2u32 as u32))));
											v616 = ld_u32((0u64.wrapping_add((v152 as u64))) as *const u8, ix_on(v584, v613), 1);
											id9e56809911db72b(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v584, v577, v200, v204, cat_w(sub_r(splat(4294967295u32 as u32), v616), R([vdupq_n_u32(0); 1])));
											break 'b89;
										} else {
											break 'b89;
										}
									}
									'b92: {
										v622 = v464;
										v624 = lda_u64(add64(v577, splat64(600u64 as u64)), v509);
										v629 = add64(v577, add64(v624, cat_w(mul_r(splat(4u32 as u32), v200), R([vdupq_n_u32(0); 1]))));
										v630 = v622;
										sta_u32(v629, v509, v630);
										ie024c8655411b919(Cx { fp: cx.fp.wrapping_add(34304), ..cx }, v509, v577, v200, v630);
										v633 = and_r(v509, v455);
										v634 = any(&v633);
										if v634 {
											v636 = (((v209 as u64)) as *const u32).read_unaligned();
											v637 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v636);
											v638 = fla((cx.fp as u64).wrapping_add(27392), 128);
											v639 = i9c70e813db32d1a7(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v137, v140, v143, v146, v205, v149, v104, v199, v174);
											v640 = cne_r(v639, splat(4294967295u32 as u32));
											v641 = R(core::array::from_fn(|r| vshlq_u32(v175.0[r], vdupq_n_s32((((28u32 as u32) % 32) as i32)))));
											i036cecc33f34fdac(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v633, v76, v146, v205, v637, v175, v638, v204, v640, orr_r(v641, add_r(v200, splat(1u32 as u32))));
											break 'b92;
										} else {
											break 'b92;
										}
									}
									v649 = and_r(v454, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v464.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))));
									v650 = and_r(v509, v649);
									v651 = any(&v650);
									if v651 {
										v653 = (((v209 as u64)) as *const u32).read_unaligned();
										v654 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, v653);
										v655 = (((v206 as u64)) as *const u32).read_unaligned();
										v656 = ieba47f00976cca19(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, v76, v655);
										v658 = (((v656.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
										i05fc3578169048ec(Cx { fp: cx.fp.wrapping_add(32768), ..cx }, v650, splat64(v654 as u64), splat(v658 as u32), v175, v577, v200);
										return ;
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

