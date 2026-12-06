//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `merge_enc_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i532543f936437e7a(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	i10479d4debb85a5b(cx, fp.wrapping_add(56832), v6);
	v52 = (fp as u64).wrapping_add(73728);
	core::ptr::copy((v52 as u64) as *const u8, (v50 as u64) as *mut u8, 176);
	core::ptr::copy((v50 as u64) as *const u8, (v49 as u64) as *mut u8, 176);
	v55 = ia215259217eebe44(cx, fp.wrapping_add(56832), v6, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i6506bd37c82c5674(cx, fp.wrapping_add(56832), v6, v55);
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
				ie0f31f32b53b999f(cx, fp.wrapping_add(56832), v98, v49, v63, v66, false);
				v104 = fla((fp as u64).wrapping_add(76800), 216);
				cpyb((fp as u64).wrapping_add(26880), (fp as u64).wrapping_add(76800), &v98, 216);
				cpyb((fp as u64).wrapping_add(19968), (fp as u64).wrapping_add(26880), &v98, 216);
				v108 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(212u64)) as *const u8, iota(0), 216);
				v109 = fla((fp as u64).wrapping_add(33792), 64);
				v110 = v63.wrapping_add(4u64);
				v111 = (((v110 as u64)) as *const u32).read_unaligned();
				v112 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v98, v49, v111);
				v113 = fla((fp as u64).wrapping_add(35840), 64);
				i21153c6e1143428c(cx, fp.wrapping_add(56832), v98, v112, v108);
				v115 = fla((fp as u64).wrapping_add(59904), 64);
				cpyb((fp as u64).wrapping_add(35840), (fp as u64).wrapping_add(59904), &v98, 64);
				cpyb((fp as u64).wrapping_add(33792), (fp as u64).wrapping_add(35840), &v98, 64);
				v118 = (((v110 as u64)) as *const u32).read_unaligned();
				v119 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v98, v49, v118);
				v120 = fla((fp as u64).wrapping_add(38144), 104);
				v122 = (((v63.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v123 = if4d177b29973b08b(cx, fp.wrapping_add(56832), v98, v49, v122);
				v124 = fla((fp as u64).wrapping_add(56832), 64);
				cpyb((fp as u64).wrapping_add(56832), (fp as u64).wrapping_add(33792), &v98, 64);
				v126 = ld_u64(((fp as u64).wrapping_add(56832)) as *const u8, iota(0), 64);
				v128 = lda_u32_o(add64(v126, splat64(4u64 as u64)), v98);
				v129 = fla((fp as u64).wrapping_add(41472), 104);
				i77b13e3da9cd32c4(cx, fp.wrapping_add(56832), v98, splat64(v123 as u64), v101, v128);
				v131 = fla((fp as u64).wrapping_add(82944), 104);
				cpyb((fp as u64).wrapping_add(41472), (fp as u64).wrapping_add(82944), &v98, 104);
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(41472), &v98, 104);
				v134 = fla((fp as u64).wrapping_add(44800), 360);
				ideef718924289abd(cx, fp.wrapping_add(56832), v98, v101, v109, splat64(v119 as u64), v120);
				v136 = fla((fp as u64).wrapping_add(89088), 360);
				cpyb((fp as u64).wrapping_add(44800), (fp as u64).wrapping_add(89088), &v98, 360);
				i60fb9e4b5122542d(cx, fp.wrapping_add(56832), v98, v134, v89);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `item_digest`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i533c6ef33092e1ba(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<4> {
	let mut v2: R<2>;
	let mut v10: R<4>;
	let mut v12: R<2>;
	let mut v14: R<2>;
	let mut v15: u32;
	let mut v16: R<4>;
	let mut v17: bool;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: bool;
	let mut v19: R<4>;
	let mut v28: R<4>;
	let mut v30: R<4>;
	let mut v31: R<4>;
	let mut v20: R<4>;
	let mut v34: u32;
	v2 = k;
	v10 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
	v12 = lda_u32_o(add64(v10, splat64(0u64 as u64)), v2);
	(v14, v15, v16) = (v2, 0u32, splat64(2611923443488327891u64 as u64));
	'l1: loop {
		'b6: {
			v17 = any(&v14);
			if v17 {
				v23 = clt_r(splat(v15 as u32), v12);
				v24 = and_r(v14, v23);
				v25 = any(&v24);
				if v25 {
					v28 = id4cfceeeeddebf56(cx, fp.wrapping_add(8704), v24, a0, a1, splat(v15 as u32));
					v30 = if3a19ac111e31064(cx, fp.wrapping_add(8704), v24, 0u64, 0u32, v16, v28);
					v31 = bsl_w(v24, v30, v16);
					if v25 {
						v34 = v15.wrapping_add(1u32);
						(v14, v15, v16) = (v24, v34, v31);
						continue 'l1;
					} else {
						v19 = v31;
						break 'b6;
					}
				} else {
					v19 = v16;
					break 'b6;
				}
			} else {
				v19 = v16;
				break 'b6;
			}
		}
		v20 = icb712607ec6cc54d(cx, fp.wrapping_add(8704), v2, 0u64, 0u32, v19, 24301u64);
		return v20;
	}
}

/// `wave_head_count_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i536a71a8cc1e04ed(cx: Cx) {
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
	i244707299d3e0e6c(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `room_of_room_of_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i53853f2b8e3e1f7b(cx: Cx) {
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
	i449f48f7c933c378(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_stats_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i53d120542104c303(cx: Cx) {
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
	if5e076e247b877f4(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_put`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5414abffecf4b728(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: R<2>, a4: R<2>, a5: R<2>, a6: R<2>) {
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
	v44 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v2, v41), 1);
	stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v34, 1, v2, mul_r(v44, a4));
	v50 = cne_r(a5, splat(4294967295u32 as u32));
	v51 = and_r(v2, v50);
	v52 = any(&v51);
	if v52 {
		v80 = add_r(v24, mul_r(splat(4u32 as u32), add_r(splat(4u32 as u32), a5)));
		stg_u32_o((0u64.wrapping_add((a2 as u64))) as *mut u8, v80, 1, v51, a6);
		return ;
	} else {
		return ;
	}
}

/// `wv_pcol`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i544cfae13e0f7bd6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v0: R<2>;
	let mut v5: R<2>;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u64;
	let mut v21: u32;
	let mut v31: u32;
	let mut v27: u64;
	let mut v28: u32;
	let mut v33: u32;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v49: R<2>;
	let mut v50: u32;
	let mut v39: u32;
	let mut v43: u32;
	let mut v46: u32;
	let mut v51: R<2>;
	let mut v52: u32;
	let mut v68: R<2>;
	let mut v69: u32;
	let mut v70: R<2>;
	let mut v71: bool;
	let mut v65: R<2>;
	let mut v73: u32;
	let mut v76: u32;
	'b3: {
		v0 = k;
		v5 = R([vdupq_n_u32(0); 2]);
		v15 = 0u32;
		v17 = (((a0.wrapping_add(268u64) as u64)) as *const u32).read_unaligned();
		v19 = (((a0.wrapping_add(176u64) as u64)) as *const u64).read_unaligned();
		v21 = (((a0.wrapping_add(284u64) as u64)) as *const u32).read_unaligned();
		if ((v17 == 4294967295u32)) {
			v31 = 4294967295u32;
			break 'b3;
		} else {
			'b7: {
				v27 = v19.wrapping_add(((v17.wrapping_add(8u32) as u64)));
				v28 = (((v27 as u64)) as *const u32).read_unaligned();
				if ((0u32 < v28)) {
					(v33, v34, v35) = (0u32, v5, v15);
					'l6: loop {
						'b12: {
							v39 = v17.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v33))));
							v43 = (((v19.wrapping_add(((v39.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
							v46 = (((v19.wrapping_add(((v39 as u64))) as u64)) as *const u32).read_unaligned();
							if ((v46 == 2u32)) {
								if ((((v43 & 255u32)) == v21)) {
									if ((((v43.wrapping_shr(16u32 as u32) & 255u32)) == a1)) {
										v65 = orr_r(v34, v0);
										(v68, v69) = (v65, v33);
										break 'b12;
									} else {
										(v68, v69) = (v34, v35);
										break 'b12;
									}
								} else {
									(v68, v69) = (v34, v35);
									break 'b12;
								}
							} else {
								(v68, v69) = (v34, v35);
								break 'b12;
							}
						}
						v70 = bic_r(v0, v68);
						v71 = any(&v70);
						if v71 {
							v73 = v33.wrapping_add(1u32);
							if v71 {
								v76 = (((v27 as u64)) as *const u32).read_unaligned();
								if ((v73 < v76)) {
									(v33, v34, v35) = (v73, v68, v69);
									continue 'l6;
								} else {
									(v49, v50) = (v68, v69);
									break 'b7;
								}
							} else {
								(v49, v50) = (v68, v69);
								break 'b7;
							}
						} else {
							(v49, v50) = (v68, v69);
							break 'b7;
						}
					}
				} else {
					(v49, v50) = (v5, v15);
					break 'b7;
				}
			}
			v51 = bic_r(v0, v49);
			v52 = if any(&v51) { 4294967295u32 } else { v50 };
			v31 = v52;
			break 'b3;
		}
	}
	return v31;
}

/// `ord_rank`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i545a1ac5f262709e(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v16: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	let mut v30: bool;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: bool;
	let mut v44: R<4>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v58: R<2>;
	let mut v60: R<2>;
	'b4: {
		v1 = k;
		v9 = (l64(a0)[first(&v1) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v1, v11);
		v13 = any(&v12);
		if v13 {
			v16 = and_r(a2, splat(((!63u32)) as u32));
			v17 = add_r(v16, splat(64u32 as u32));
			v19 = clt_r(v17, splat(a1 as u32));
			v20 = bic_r(v1, v19);
			v21 = bsl_r(v20, splat(a1 as u32), v17);
			(v27, v28, v29) = (v1, v16, v16);
			'l3: loop {
				v30 = any(&v27);
				if v30 {
					v33 = clt_r(v28, v21);
					v34 = and_r(v27, v33);
					v35 = any(&v34);
					if v35 {
						'b11: {
							v38 = cne_r(v28, a2);
							v39 = v38;
							v40 = and_r(v34, v39);
							v41 = any(&v40);
							if v41 {
								v44 = add64(a0, splat64(44u64 as u64));
								v45 = lda_u32(v44, v40);
								v46 = add_r(v45, v28);
								v47 = lda_u32(v44, v40);
								v49 = ide9fd162943d9865(cx, fp.wrapping_add(10240), v40, a0, v46, add_r(v47, a2));
								v50 = bsl_r(v40, v49, v38);
								v53 = v50;
								break 'b11;
							} else {
								v53 = v38;
								break 'b11;
							}
						}
						v54 = v53;
						v55 = bic_r(v34, v54);
						v58 = bsl_r(v34, add_r(v29, bsl_r(v55, splat(0u32 as u32), splat(1u32 as u32))), v29);
						if v35 {
							v60 = add_r(v28, splat(1u32 as u32));
							(v27, v28, v29) = (v34, v60, v58);
							continue 'l3;
						} else {
							v25 = v58;
							break 'b4;
						}
					} else {
						v25 = v29;
						break 'b4;
					}
				} else {
					v25 = v29;
					break 'b4;
				}
			}
		} else {
			v23 = i2c1fd91398dfcd9f(cx, fp.wrapping_add(0), v1, v9, a1, a2);
			v25 = v23;
			break 'b4;
		}
	}
	return v25;
}

/// `wv_writer`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i545deb5c9eb2c121(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) -> u32 {
	let mut v2: R<2>;
	let mut v17: u64;
	let mut v18: u32;
	let mut v25: u32;
	let mut v40: u32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v38: bool;
	let mut v43: u32;
	let mut v44: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v51: bool;
	let mut v54: bool;
	let mut v56: bool;
	let mut v59: bool;
	'b3: {
		v2 = k;
		v17 = a2.wrapping_add(324u64);
		v18 = (((v17 as u64)) as *const u32).read_unaligned();
		v25 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v18.wrapping_mul(a3).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
		if ((v25 != 1610612737u32)) {
			v40 = 4294967295u32;
			break 'b3;
		} else {
			v29 = (((v17 as u64)) as *const u32).read_unaligned();
			v36 = (((a2.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(a3).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
			v37 = if309c8e2ef9f6961(cx, fp.wrapping_add(2560), v2, a0, v36, a4);
			v38 = i993d964ca2a82940(cx, fp.wrapping_add(2560), v2, a0, v37);
			if v38 {
				v40 = 4294967295u32;
				break 'b3;
			} else {
				'b8: {
					v43 = i825e0e677cdb3dfc(cx, fp.wrapping_add(2560), v2, a0, a1, a2, a3, a4, a5);
					v44 = (v43 != 4294967295u32);
					if v44 {
						v46 = (v43 != 4294967294u32);
						v49 = v46;
						break 'b8;
					} else {
						v49 = v44;
						break 'b8;
					}
				}
				'b11: {
					if v49 {
						v51 = (v43 != 4294967293u32);
						v54 = v51;
						break 'b11;
					} else {
						v54 = v49;
						break 'b11;
					}
				}
				'b14: {
					if v54 {
						v56 = (v43 != 4294967292u32);
						v59 = v56;
						break 'b14;
					} else {
						v59 = v54;
						break 'b14;
					}
				}
				if v59 {
					v40 = v43;
					break 'b3;
				} else {
					v40 = 4294967295u32;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `enc_slope`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5466e423fe3b04db(cx: &Cx, fp: *mut u8, k: R<2>, a0: i64, a1: i64, a2: u32) -> i64 {
	let mut v6: R<2>;
	let mut v55: i64;
	let mut v19: u64;
	let mut v20: u64;
	let mut v23: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v35: u64;
	let mut v37: u64;
	let mut v39: u64;
	let mut v41: u64;
	let mut v42: u64;
	let mut v43: u64;
	let mut v44: u64;
	let mut v45: i64;
	let mut v46: u64;
	let mut v47: u64;
	let mut v48: i64;
	let mut v50: u64;
	let mut v51: u64;
	let mut v52: u64;
	let mut v59: u32;
	let mut v62: i64;
	let mut v63: u64;
	let mut v64: u64;
	let mut v66: u64;
	let mut v68: u64;
	let mut v72: i64;
	let mut v73: bool;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v83: u64;
	let mut v84: i64;
	let mut v85: u64;
	let mut v86: i64;
	let mut v88: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v95: u32;
	let mut v98: i64;
	let mut v101: u64;
	let mut v104: u64;
	let mut v107: u64;
	let mut v111: u64;
	let mut v109: u64;
	let mut v112: i64;
	let mut v114: i64;
	let mut v119: i64;
	let mut v116: u64;
	let mut v117: i64;
	let mut v120: u64;
	let mut v121: u64;
	let mut v126: u64;
	let mut v130: u64;
	let mut v132: u64;
	let mut v133: u64;
	let mut v136: u64;
	let mut v138: u64;
	let mut v139: u64;
	let mut v141: u64;
	let mut v144: u64;
	let mut v145: u64;
	let mut v147: u64;
	let mut v150: i64;
	let mut v152: i64;
	'b3: {
		v6 = k;
		if ((a2 < 2u32)) {
			v55 = (0i64 as i64);
			break 'b3;
		} else {
			'b6: {
				v19 = (fp as u64).wrapping_add(768);
				v20 = (fp as u64).wrapping_add(7424);
				(((v20 as u64)) as *mut u64).write_unaligned(((a1 as u64)));
				v23 = (fp as u64).wrapping_add(7432);
				(((v23 as u64)) as *mut i64).write_unaligned(a1.wrapping_shr((63i64 as i64) as u32));
				v26 = (fp as u64).wrapping_add(8192);
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v28 = (fp as u64).wrapping_add(1792);
				core::ptr::copy((v26 as u64) as *const u8, (v28 as u64) as *mut u8, 16);
				(((v20 as u64)) as *mut u64).write_unaligned(((a0 as u64)));
				(((v23 as u64)) as *mut i64).write_unaligned(a0.wrapping_shr((63i64 as i64) as u32));
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v35 = (fp as u64).wrapping_add(2304);
				core::ptr::copy((v26 as u64) as *const u8, (v35 as u64) as *mut u8, 16);
				v37 = (fp as u64).wrapping_add(7168);
				core::ptr::copy((v28 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				v39 = (fp as u64).wrapping_add(7680);
				core::ptr::copy((v35 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
				v41 = (((v37 as u64)) as *const u64).read_unaligned();
				v42 = (((v39 as u64)) as *const u64).read_unaligned();
				v43 = v41.wrapping_sub(v42);
				v44 = (fp as u64).wrapping_add(7176);
				v45 = (((v44 as u64)) as *const i64).read_unaligned();
				v46 = (v45 as u64);
				v47 = (fp as u64).wrapping_add(7688);
				v48 = (((v47 as u64)) as *const i64).read_unaligned();
				v50 = v46.wrapping_sub(((v48 as u64)));
				v51 = (((v37 as u64)) as *const u64).read_unaligned();
				v52 = (((v39 as u64)) as *const u64).read_unaligned();
				if ((v51 < v52)) {
					v59 = 1u32;
					break 'b6;
				} else {
					v59 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v62 = (v50.wrapping_sub(((v59 as u64))) as i64);
				v63 = (fp as u64).wrapping_add(8704);
				v64 = v63.wrapping_add(0u64);
				(((v64 as u64)) as *mut u64).write_unaligned(v43);
				v66 = v63.wrapping_add(8u64);
				(((v66 as u64)) as *mut i64).write_unaligned(v62);
				v68 = (fp as u64).wrapping_add(1280);
				core::ptr::copy((v63 as u64) as *const u8, (v68 as u64) as *mut u8, 16);
				core::ptr::copy((v68 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
				v72 = (((v68.wrapping_add(8u64) as u64)) as *const i64).read_unaligned();
				v73 = (v72 < (0i64 as i64));
				(((v20 as u64)) as *mut u64).write_unaligned(0u64);
				(((v23 as u64)) as *mut i64).write_unaligned((0i64 as i64));
				core::ptr::copy((v20 as u64) as *const u8, (v26 as u64) as *mut u8, 16);
				v77 = (fp as u64).wrapping_add(4096);
				core::ptr::copy((v26 as u64) as *const u8, (v77 as u64) as *mut u8, 16);
				core::ptr::copy((v77 as u64) as *const u8, (v37 as u64) as *mut u8, 16);
				core::ptr::copy((v19 as u64) as *const u8, (v39 as u64) as *mut u8, 16);
				v81 = (((v37 as u64)) as *const u64).read_unaligned();
				v82 = (((v39 as u64)) as *const u64).read_unaligned();
				v83 = v81.wrapping_sub(v82);
				v84 = (((v44 as u64)) as *const i64).read_unaligned();
				v85 = (v84 as u64);
				v86 = (((v47 as u64)) as *const i64).read_unaligned();
				v88 = v85.wrapping_sub(((v86 as u64)));
				v89 = (((v37 as u64)) as *const u64).read_unaligned();
				v90 = (((v39 as u64)) as *const u64).read_unaligned();
				if ((v89 < v90)) {
					v95 = 1u32;
					break 'b9;
				} else {
					v95 = 0u32;
					break 'b9;
				}
			}
			'b12: {
				v98 = (v88.wrapping_sub(((v95 as u64))) as i64);
				(((v64 as u64)) as *mut u64).write_unaligned(v83);
				(((v66 as u64)) as *mut i64).write_unaligned(v98);
				v101 = (fp as u64).wrapping_add(3584);
				core::ptr::copy((v63 as u64) as *const u8, (v101 as u64) as *mut u8, 16);
				core::ptr::copy((v101 as u64) as *const u8, (v20 as u64) as *mut u8, 16);
				v104 = (fp as u64).wrapping_add(7936);
				core::ptr::copy((v19 as u64) as *const u8, (v104 as u64) as *mut u8, 16);
				if v73 {
					v107 = (((v20 as u64)) as *const u64).read_unaligned();
					v111 = v107;
					break 'b12;
				} else {
					v109 = (((v104 as u64)) as *const u64).read_unaligned();
					v111 = v109;
					break 'b12;
				}
			}
			'b15: {
				v112 = (v111 as i64);
				if v73 {
					v114 = (((v23 as u64)) as *const i64).read_unaligned();
					v119 = v114;
					break 'b15;
				} else {
					v116 = (fp as u64).wrapping_add(7944);
					v117 = (((v116 as u64)) as *const i64).read_unaligned();
					v119 = v117;
					break 'b15;
				}
			}
			v120 = (fp as u64).wrapping_add(9216);
			v121 = (v112 as u64);
			(((v120.wrapping_add(0u64) as u64)) as *mut u64).write_unaligned(v121);
			(((v120.wrapping_add(8u64) as u64)) as *mut i64).write_unaligned(v119);
			v126 = (fp as u64).wrapping_add(3072);
			core::ptr::copy((v120 as u64) as *const u8, (v126 as u64) as *mut u8, 16);
			core::ptr::copy((v126 as u64) as *const u8, (v19 as u64) as *mut u8, 16);
			v130 = (((v126.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v132 = (a2.wrapping_sub(1u32) as u64);
			v133 = v130.wrapping_shl(16u64 as u32);
			v136 = v130.wrapping_shr(48u64 as u32).checked_rem(v132).unwrap_or(0).wrapping_shl(32u64 as u32);
			v138 = (v136 | v133.wrapping_shr(32u64 as u32));
			v139 = v138.checked_div(v132).unwrap_or(0);
			v141 = v138.checked_rem(v132).unwrap_or(0).wrapping_shl(32u64 as u32);
			v144 = (v141 | ((v133 & ((4294967295u32 as u64)))));
			v145 = v139.wrapping_shl(32u64 as u32);
			v147 = (v145 | v144.checked_div(v132).unwrap_or(0));
			if v73 {
				v150 = (0u64.wrapping_sub(v147) as i64);
				v55 = v150;
				break 'b3;
			} else {
				v152 = (v147 as i64);
				v55 = v152;
				break 'b3;
			}
		}
	}
	return v55;
}

/// `wv_memo_counts`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i546b52887973dbae(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u32, a5: u32) {
	let mut v1: R<2>;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u32;
	let mut v36: u32;
	let mut v37: u32;
	let mut v44: u32;
	let mut v50: bool;
	let mut v57: u32;
	let mut v59: u32;
	let mut v62: u64;
	let mut v63: u32;
	let mut v91: u32;
	let mut v69: u32;
	let mut v67: u32;
	let mut v71: bool;
	let mut v76: u64;
	let mut v77: u32;
	let mut v78: u64;
	let mut v81: u64;
	let mut v88: u32;
	let mut v86: u32;
	v1 = k;
	if ((a4 >= 64u32)) {
		return ;
	} else {
		if ((0u32 < a3)) {
			v27 = 0u32;
			'l5: loop {
				'b8: {
					v28 = a1.wrapping_add(324u64);
					v29 = (((v28 as u64)) as *const u32).read_unaligned();
					v36 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v29.wrapping_mul(v27).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
					v37 = (((v28 as u64)) as *const u32).read_unaligned();
					v44 = (((a1.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v37.wrapping_mul(v27).wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
					if ((v36.wrapping_shr(28u32 as u32) != a5)) {
						break 'b8;
					} else {
						if ((v44 == 4294967295u32)) {
							break 'b8;
						} else {
							'b17: {
								v57 = 336u32.wrapping_add(1704u32.wrapping_mul(v44));
								v59 = v57.wrapping_add(4u32.wrapping_mul(a4));
								v62 = a2.wrapping_add(((v59.wrapping_add(424u32) as u64)));
								v63 = (((v62 as u64)) as *const u32).read_unaligned();
								if ((v63 == 4294967295u32)) {
									v69 = v63;
									break 'b17;
								} else {
									v67 = v63.wrapping_add(1u32);
									v69 = v67;
									break 'b17;
								}
							}
							(((v62 as u64)) as *mut u32).write_unaligned(v69);
							v71 = i9bf039b8ee28b1a1(cx, fp.wrapping_add(3584), v1, a0, a1, v27, a4);
							if ((!v71)) {
								'b24: {
									v76 = a2.wrapping_add(((v59.wrapping_add(680u32) as u64)));
									v77 = (((v76 as u64)) as *const u32).read_unaligned();
									v78 = (v77 as u64);
									v81 = v78.wrapping_add(((((v36 & 268435455u32)) as u64)));
									if ((v81 > 4294967295u64)) {
										v88 = 4294967295u32;
										break 'b24;
									} else {
										v86 = (v81 as u32);
										v88 = v86;
										break 'b24;
									}
								}
								(((v76 as u64)) as *mut u32).write_unaligned(v88);
								break 'b8;
							} else {
								break 'b8;
							}
						}
					}
				}
				v50 = any(&v1);
				if v50 {
					v91 = v27.wrapping_add(1u32);
					if v50 {
						if ((v91 < a3)) {
							v27 = v91;
							continue 'l5;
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

/// `atom_is`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5480055907d3a222(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u64) -> bool {
	let mut v2: R<2>;
	let mut v8: R<2>;
	let mut v14: bool;
	let mut v16: u32;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u32;
	let mut v23: i32;
	let mut v26: i32;
	let mut v29: u32;
	let mut v36: u32;
	let mut v34: u32;
	let mut v37: u32;
	let mut v38: u64;
	let mut v40: u64;
	let mut v41: u32;
	let mut v42: bool;
	let mut v57: bool;
	let mut v60: bool;
	let mut v44: u32;
	let mut v45: u32;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: u32;
	let mut v52: u32;
	let mut v53: bool;
	let mut v54: R<2>;
	let mut v55: bool;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: R<2>;
	let mut v67: bool;
	let mut v70: R<2>;
	let mut v71: u32;
	let mut v72: bool;
	let mut v122: bool;
	let mut v125: bool;
	let mut v73: R<2>;
	let mut v74: bool;
	let mut v84: u8;
	let mut v85: u32;
	let mut v86: u32;
	let mut v109: u32;
	let mut v110: u32;
	let mut v111: bool;
	let mut v78: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v115: bool;
	let mut v118: bool;
	let mut v96: R<2>;
	let mut v97: bool;
	let mut v99: u32;
	let mut v101: u32;
	'b3: {
		v2 = k;
		v8 = R([vdupq_n_u32(0); 2]);
		v14 = false;
		v16 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v17 = (((a0 as u64)) as *const u64).read_unaligned();
		v19 = (((a2.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v20 = v16.wrapping_add(88u32);
		v23 = (((v20 & ((!0u32)))) as i32);
		v26 = (((v17.wrapping_add(((v20 as u64))) as u64)) as *const i32).read_unaligned();
		v29 = (v23.wrapping_add(v26.wrapping_mul((1i64 as i32))) as u32);
		if ((a1 == 0u32)) {
			v36 = 0u32;
			break 'b3;
		} else {
			v34 = if850e9f16921dc56(cx, fp.wrapping_add(4096), v2, a0, a1.wrapping_sub(1u32));
			v36 = v34;
			break 'b3;
		}
	}
	'b6: {
		v37 = if850e9f16921dc56(cx, fp.wrapping_add(4096), v2, a0, a1);
		v38 = (fp as u64).wrapping_add(2304);
		(((v38 as u64)) as *mut u32).write_unaligned(v19);
		v40 = (fp as u64).wrapping_add(2560);
		v41 = i0f88ce094599383f(cx, fp.wrapping_add(4096), v2, a2, v38, v40);
		v42 = (v41 != 0u32);
		if v42 {
			v57 = (v41 != 4294967295u32);
			v60 = v57;
			break 'b6;
		} else {
			v60 = v42;
			break 'b6;
		}
	}
	'b10: {
		if v60 {
			(v44, v45, v46, v47) = (v41, v36, v8, v14);
			'l9: loop {
				'b16: {
					if ((0u32 < v44)) {
						(v64, v65, v66, v67) = (v45, 0u32, v46, v47);
						'l15: loop {
							'b27: {
								'b22: {
									if ((v64 >= v37)) {
										break 'b22;
									} else {
										v84 = (((v17.wrapping_add(((v29.wrapping_add(v64) as u64))) as u64)) as *const u8).read_unaligned();
										v85 = (v84 as u32);
										v86 = (((v40 as u64)) as *const u32).read_unaligned();
										if ((v85 != ((v86.wrapping_shr(8u32.wrapping_mul(v65) as u32) & 255u32)))) {
											break 'b22;
										} else {
											(v94, v95) = (v66, v67);
											break 'b27;
										}
									}
								}
								v78 = orr_r(v66, v2);
								(v94, v95) = (v78, false);
								break 'b27;
							}
							v96 = bic_r(v2, v94);
							v97 = any(&v96);
							if v97 {
								v99 = v65.wrapping_add(1u32);
								v101 = if any(&v96) { v64.wrapping_add(1u32) } else { v64 };
								if v97 {
									if ((v99 < v44)) {
										(v64, v65, v66, v67) = (v101, v99, v94, v95);
										continue 'l15;
									} else {
										(v70, v71, v72) = (v94, v101, v95);
										break 'b16;
									}
								} else {
									(v70, v71, v72) = (v94, v101, v95);
									break 'b16;
								}
							} else {
								(v70, v71, v72) = (v94, v64, v95);
								break 'b16;
							}
						}
					} else {
						(v70, v71, v72) = (v46, v45, v47);
						break 'b16;
					}
				}
				v73 = bic_r(v2, v70);
				v74 = any(&v73);
				if v74 {
					'b28: {
						v109 = i0f88ce094599383f(cx, fp.wrapping_add(4096), v73, a2, v38, v40);
						v110 = if any(&v73) { v109 } else { v44 };
						v111 = (v109 != 0u32);
						if v111 {
							v115 = if any(&v73) { ((v110 != 4294967295u32)) } else { v111 };
							v118 = v115;
							break 'b28;
						} else {
							v118 = v111;
							break 'b28;
						}
					}
					if v118 {
						(v44, v45, v46, v47) = (v110, v71, v70, v72);
						continue 'l9;
					} else {
						(v50, v51, v52, v53) = (v70, v110, v71, v72);
						break 'b10;
					}
				} else {
					(v50, v51, v52, v53) = (v70, v44, v71, v72);
					break 'b10;
				}
			}
		} else {
			(v50, v51, v52, v53) = (v8, v41, v36, v14);
			break 'b10;
		}
	}
	'b17: {
		v54 = bic_r(v2, v50);
		v55 = (v51 == 0u32);
		if v55 {
			v122 = (v52 == v37);
			v125 = v122;
			break 'b17;
		} else {
			v125 = v55;
			break 'b17;
		}
	}
	return (if any(&v54) { v125 } else { v53 });
}

/// `clif_f16_side`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i54b6954780745820(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: u32, a4: R<2>) -> R<4> {
	let mut v5: R<2>;
	let mut v24: u64;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: u64;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v33: u64;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v40: u32;
	let mut v46: R<2>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v64: R<2>;
	let mut v67: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: bool;
	let mut v79: R<4>;
	let mut v81: R<4>;
	let mut v85: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v90: R<4>;
	let mut v92: R<2>;
	let mut v95: R<2>;
	let mut v97: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v102: R<4>;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v108: R<4>;
	let mut v110: R<2>;
	let mut v111: R<2>;
	let mut v112: R<2>;
	let mut v113: bool;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: bool;
	let mut v115: R<2>;
	let mut v159: R<2>;
	let mut v161: R<2>;
	let mut v162: R<2>;
	let mut v164: R<4>;
	let mut v165: R<4>;
	let mut v168: R<4>;
	let mut v170: R<4>;
	let mut v172: R<4>;
	let mut v176: R<4>;
	let mut v177: R<2>;
	let mut v179: R<2>;
	let mut v180: R<2>;
	let mut v186: R<4>;
	let mut v187: R<4>;
	let mut v190: R<2>;
	let mut v120: R<2>;
	let mut v122: u32;
	let mut v124: R<2>;
	let mut v127: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v132: R<4>;
	let mut v134: R<2>;
	let mut v136: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v141: R<4>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: u64;
	let mut v151: R<4>;
	let mut v193: R<2>;
	'b5: {
		v5 = k;
		v24 = (l64(a0)[first(&v5) & 7] as u64);
		v26 = eq64(a0, splat64(v24 as u64));
		v27 = bic_r(v5, v26);
		v28 = (l64(a1)[first(&v5) & 7] as u64);
		v30 = eq64(a1, splat64(v28 as u64));
		v31 = bic_r(v5, v30);
		v32 = orr_r(v27, v31);
		v33 = (l64(a2)[first(&v5) & 7] as u64);
		v35 = eq64(a2, splat64(v33 as u64));
		v36 = bic_r(v5, v35);
		v37 = orr_r(v32, v36);
		v38 = any(&v37);
		if v38 {
			'b6: {
				v40 = 4u32.wrapping_mul(a3);
				v46 = lda_u32(add64(a1, splat64((((44u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v52 = lda_u32(add64(a1, splat64((((60u32.wrapping_add(v40).checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v54 = mul_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((10u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(4u32 as u32));
				v55 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v5, a0, v52, v54, 4u32);
				v56 = lo::<2, 4>(v55);
				v58 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v5, a0, v52, add_r(v54, splat(4u32 as u32)), 4u32);
				v59 = lo::<2, 4>(v58);
				v64 = lda_u32(add64(a1, splat64((((4u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v67 = sub_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(add_r(v64, splat(255u32 as u32)).0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), v54);
				v69 = clt_r(splat(4u32 as u32), v67);
				v70 = bic_r(v5, v69);
				v71 = bsl_r(v70, v67, splat(4u32 as u32));
				v73 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(a4.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(3u32 as u32));
				v75 = ceq_r(v73, splat(0u32 as u32));
				v76 = bic_r(v5, v75);
				v77 = any(&v76);
				if v77 {
					v85 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v73, splat(1u32 as u32))));
					v87 = clt_r(v85, v59);
					v88 = bic_r(v76, v87);
					v90 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v76, a0, v46, bsl_r(v88, v59, v85), 2u32);
					v92 = bsl_r(v76, (lo::<2, 4>(v90)), splat(0u32 as u32));
					v95 = v92;
					break 'b6;
				} else {
					v95 = splat(0u32 as u32);
					break 'b6;
				}
			}
			v97 = add_r(v56, mul_r(splat(2u32 as u32), v73));
			v99 = clt_r(v97, v59);
			v100 = bic_r(v5, v99);
			v102 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v100, v59, v97), 2u32);
			v103 = lo::<2, 4>(v102);
			v105 = add_r(v56, mul_r(splat(2u32 as u32), v71));
			v108 = mul64(cat_w(and_r(a4, splat(255u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(72340172838076673u64 as u64));
			(v110, v111, v112) = (v5, v95, v95);
			'l7: loop {
				'b12: {
					v113 = any(&v110);
					if v113 {
						v154 = clt_r(v111, v103);
						v155 = and_r(v110, v154);
						v156 = any(&v155);
						if v156 {
							v159 = add_r(v105, v111);
							v161 = clt_r(v159, v59);
							v162 = bic_r(v155, v161);
							v164 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v155, a0, v46, bsl_r(v162, v59, v159), 8u32);
							v165 = orr_r(v164, splat64(9259542123273814144u64 as u64));
							v168 = sub64(v165, and_r(v108, splat64(((!9259542123273814144u64)) as u64)));
							v170 = and_r(mvn_r(v164), v108);
							v172 = mvn_r(eor_r(v164, v108));
							v176 = and_r(splat64(9259542123273814144u64 as u64), orr_r(v170, and_r(v172, mvn_r(v168))));
							v177 = sub_r(v103, v111);
							v179 = cge_r(v177, splat(8u32 as u32));
							v180 = bic_r(v155, v179);
							v186 = bsl_w(v180, and_r(v176, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(splat(8u32 as u32), v177), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64))), v176);
							v187 = { let w0 = l64(v186); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).count_ones() as u64) as u64); j += 1; } _o }) };
							v190 = bsl_r(v155, add_r(v112, (lo::<2, 4>(v187))), v112);
							if v156 {
								v193 = add_r(v111, splat(8u32 as u32));
								(v110, v111, v112) = (v155, v193, v190);
								continue 'l7;
							} else {
								v115 = v190;
								break 'b12;
							}
						} else {
							v115 = v112;
							break 'b12;
						}
					} else {
						v115 = v112;
						break 'b12;
					}
				}
				v120 = lda_u32(add64(a1, splat64((((16u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v5);
				v122 = (v40.wrapping_add(16u32) & 31u32);
				v124 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(v120.0[r], vdupq_n_s32(-(((v122 as u32) % 32) as i32))); r += 1; } R(_o) }), splat(15u32 as u32));
				v127 = add_r(v56, mul_r(splat(2u32 as u32), sub_r(v71, splat(1u32 as u32))));
				v129 = clt_r(v127, v59);
				v130 = bic_r(v5, v129);
				v132 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v130, v59, v127), 2u32);
				v134 = add_r(v105, (lo::<2, 4>(v132)));
				v136 = add_r(v134, mul_r(v115, v124));
				v138 = clt_r(v136, v59);
				v139 = bic_r(v5, v138);
				v141 = icb81523e1dbb6364(cx, fp.wrapping_add(9216), v5, a0, v46, bsl_r(v139, v59, v136), 8u32);
				v143 = cge_r(v124, splat(8u32 as u32));
				v144 = bic_r(v5, v143);
				v145 = (!0u64);
				v151 = and_r(v141, bsl_w(v144, sub64(shlv64(splat64(1u64 as u64), and_r(lo::<2, 4>(cat_w(mul_r(v124, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), splat(63))), splat64(1u64 as u64)), splat64(v145 as u64)));
				v81 = v151;
				break 'b5;
			}
		} else {
			v79 = id5141eb3e719aab8(cx, fp.wrapping_add(0), v5, v24, v28, v33, a3, a4);
			v81 = v79;
			break 'b5;
		}
	}
	return v81;
}

/// `wv_xprobe`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i54c57ae8e5edf0a2(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>, a3: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v16: u32;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<4>;
	let mut v20: R<2>;
	let mut v21: R<4>;
	let mut v22: bool;
	let mut v38: R<4>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<4>;
	let mut v28: R<4>;
	let mut v52: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: bool;
	let mut v29: R<4>;
	let mut v30: R<4>;
	let mut v31: u64;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v60: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v107: R<4>;
	let mut v111: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v115: R<4>;
	let mut v117: R<4>;
	let mut v118: R<4>;
	let mut v123: R<4>;
	let mut v125: R<4>;
	let mut v127: R<4>;
	let mut v72: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<4>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v84: R<2>;
	let mut v85: R<4>;
	let mut v86: R<4>;
	let mut v89: R<2>;
	let mut v90: R<4>;
	let mut v91: bool;
	let mut v103: u32;
	let mut v93: R<2>;
	let mut v94: R<4>;
	let mut v95: R<4>;
	let mut v98: R<2>;
	let mut v99: R<4>;
	let mut v101: R<2>;
	v2 = k;
	(v15, v16, v17, v18, v19, v20, v21) = (v2, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat64((0i64 as i64) as u64), splat(0u32 as u32), splat64((0i64 as i64) as u64));
	'l1: loop {
		'b6: {
			v22 = any(&v15);
			if v22 {
				v38 = lda_u64(add64(a0, splat64(176u64 as u64)), v15);
				v42 = lda_u32(add64(v38, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v15);
				v43 = clt_r(splat(v16 as u32), v42);
				v46 = and_r(v43, clt_r(v17, splat(2u32 as u32)));
				v47 = and_r(v15, v46);
				v48 = any(&v47);
				if v48 {
					'b11: {
						v52 = lda_u64(add64(a0, splat64(184u64 as u64)), v47);
						v53 = i4affa985f4d68392(cx, fp.wrapping_add(47616), v47, v52, a2, splat(v16 as u32));
						v54 = ceq_r(v53, splat(4294967295u32 as u32));
						v55 = v54;
						v56 = bic_r(v47, v55);
						v57 = any(&v56);
						if v57 {
							v60 = ia75f27808dd78841(cx, fp.wrapping_add(47616), v56, a0, a1, splat(v16 as u32));
							v62 = bsl_r(v56, ceq_r(v60, R([vdupq_n_u32(0); 2])), v54);
							v65 = v62;
							break 'b11;
						} else {
							v65 = v54;
							break 'b11;
						}
					}
					'b17: {
						v66 = v65;
						v67 = and_r(v47, v66);
						v68 = bic_r(v47, v67);
						v69 = any(&v68);
						if v69 {
							'b18: {
								v72 = ceq_r(v17, splat(0u32 as u32));
								v73 = and_r(v68, v72);
								v74 = bic_r(v68, v72);
								v75 = any(&v73);
								if v75 {
									v84 = bsl_r(v73, v53, v18);
									v85 = iab1ff5aebb2a359f(cx, fp.wrapping_add(47616), v73, a0, a1, splat(v16 as u32));
									v86 = bsl_w(v73, v85, v19);
									(v89, v90) = (v84, v86);
									break 'b18;
								} else {
									(v89, v90) = (v18, v19);
									break 'b18;
								}
							}
							'b23: {
								v91 = any(&v74);
								if v91 {
									v93 = bsl_r(v74, v53, v20);
									v94 = iab1ff5aebb2a359f(cx, fp.wrapping_add(47616), v74, a0, a1, splat(v16 as u32));
									v95 = bsl_w(v74, v94, v21);
									(v98, v99) = (v93, v95);
									break 'b23;
								} else {
									(v98, v99) = (v20, v21);
									break 'b23;
								}
							}
							v101 = bsl_r(v68, add_r(v17, splat(1u32 as u32)), v17);
							(v78, v79, v80, v81, v82) = (v101, v89, v90, v98, v99);
							break 'b17;
						} else {
							(v78, v79, v80, v81, v82) = (v17, v18, v19, v20, v21);
							break 'b17;
						}
					}
					if v48 {
						v103 = v16.wrapping_add(1u32);
						(v15, v16, v17, v18, v19, v20, v21) = (v47, v103, v78, v79, v80, v81, v82);
						continue 'l1;
					} else {
						(v24, v25, v26, v27, v28) = (v78, v79, v81, v80, v82);
						break 'b6;
					}
				} else {
					(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
					break 'b6;
				}
			} else {
				(v24, v25, v26, v27, v28) = (v17, v18, v20, v19, v21);
				break 'b6;
			}
		}
		'b12: {
			v29 = fla((fp as u64).wrapping_add(11264), 376);
			v30 = fla((fp as u64).wrapping_add(23296), 376);
			v31 = (l64(a0)[first(&v2) & 7] as u64);
			v33 = eq64(a0, splat64(v31 as u64));
			v34 = bic_r(v2, v33);
			v35 = any(&v34);
			if v35 {
				ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(47616), v2, a0, a3);
				v107 = fla((fp as u64).wrapping_add(65536), 376);
				cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(65536), &v2, 376);
				break 'b12;
			} else {
				i7888dccf5d0f6cd9(cx, fp.wrapping_add(47616), v2, v31, a3);
				v111 = fla((fp as u64).wrapping_add(65536), 376);
				cpyb((fp as u64).wrapping_add(23296), (fp as u64).wrapping_add(65536), &v2, 376);
				break 'b12;
			}
		}
		cpyb((fp as u64).wrapping_add(11264), (fp as u64).wrapping_add(23296), &v2, 376);
		v115 = fla((fp as u64).wrapping_add(11568), 376);
		stj_u32(v2, v24, |j| (((fp as u64).wrapping_add(11568)).wrapping_add(j as u64 * 376)) as *mut u8);
		v117 = fla((fp as u64).wrapping_add(11544), 376);
		v118 = cat_w(v25, R([vdupq_n_u32(0); 2]));
		stj_u64(v2, orr_r(v118, shl64(cat_w(v26, R([vdupq_n_u32(0); 2])), (4u64 as u32) % 64)), |j| (((fp as u64).wrapping_add(11544)).wrapping_add(j as u64 * 376)) as *mut u8);
		v123 = fla((fp as u64).wrapping_add(11528), 376);
		stj_u64(v2, v27, |j| (((fp as u64).wrapping_add(11528)).wrapping_add(j as u64 * 376)) as *mut u8);
		v125 = fla((fp as u64).wrapping_add(11536), 376);
		stj_u64(v2, v28, |j| (((fp as u64).wrapping_add(11536)).wrapping_add(j as u64 * 376)) as *mut u8);
		v127 = fla((fp as u64).wrapping_add(35328), 376);
		cpyb((fp as u64).wrapping_add(35328), (fp as u64).wrapping_add(11264), &v2, 376);
		return ;
	}
}

/// `wv_match_bound`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i54ecf3bf703fd7f8(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v16: R<4>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v29: bool;
	let mut v32: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: bool;
	let mut v52: R<4>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v55: R<4>;
	let mut v56: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v64: R<2>;
	let mut v59: R<2>;
	let mut v65: bool;
	let mut v60: R<2>;
	let mut v68: R<2>;
	let mut v69: R<2>;
	let mut v70: bool;
	let mut v74: R<2>;
	let mut v75: R<2>;
	let mut v76: bool;
	let mut v79: R<2>;
	'b5: {
		v1 = k;
		v16 = ib159f7f84125f488(cx, fp.wrapping_add(3584), v1, a0, a1, a2, a3, a4, a5);
		v17 = lo::<2, 4>(v16);
		v19 = lo::<2, 4>(shr64(v16, (32u64 as u32) % 64));
		v21 = ceq_r(v19, splat(1u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			'b6: {
				v27 = ceq_r(v19, splat(3u32 as u32));
				v28 = and_r(v23, v27);
				v29 = any(&v28);
				if v29 {
					v36 = lda_u32(add64(add64(a1, splat64(40u64 as u64)), splat64(4u64 as u64)), v28);
					v37 = bsl_r(v28, v36, splat(1u32 as u32));
					v38 = orr_r(v22, v28);
					(v41, v42) = (v38, v37);
					break 'b6;
				} else {
					(v41, v42) = (v22, splat(1u32 as u32));
					break 'b6;
				}
			}
			v43 = bic_r(v23, v41);
			v44 = any(&v43);
			if v44 {
				'b12: {
					v47 = ceq_r(v19, splat(2u32 as u32));
					v48 = and_r(v43, v47);
					v49 = any(&v48);
					if v49 {
						v52 = add64(a1, splat64(8u64 as u64));
						v53 = lda_u64(v52, v48);
						v54 = add64(a1, splat64(40u64 as u64));
						v55 = lda_u64(v52, v48);
						v56 = ife2e6a0c0a4296b8(cx, fp.wrapping_add(4608), v48, v53, v54, v55, v17);
						(v62, v63, v64) = (v48, v56, splat(0u32 as u32));
						'l11: loop {
							v65 = any(&v62);
							if v65 {
								v68 = cne_r(v63, splat(4294967295u32 as u32));
								v69 = and_r(v62, v68);
								v70 = any(&v69);
								if v70 {
									v74 = bsl_r(v69, add_r(v64, splat(1u32 as u32)), v64);
									v75 = bic_r(v69, v41);
									v76 = any(&v75);
									if v76 {
										v79 = ibd3cccdaa72b0f35(cx, fp.wrapping_add(3584), v75, a1, v17, v63);
										(v62, v63, v64) = (v75, v79, v74);
										continue 'l11;
									} else {
										v59 = v74;
										break 'b12;
									}
								} else {
									v59 = v64;
									break 'b12;
								}
							} else {
								v59 = v64;
								break 'b12;
							}
						}
					} else {
						v59 = splat(0u32 as u32);
						break 'b12;
					}
				}
				v60 = bsl_r(v43, v59, v42);
				v32 = v60;
				break 'b5;
			} else {
				v32 = v42;
				break 'b5;
			}
		} else {
			v32 = splat(1u32 as u32);
			break 'b5;
		}
	}
	return v32;
}

/// `wv_known_mask`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i54f889aac936aee1(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v10: R<2>;
	let mut v11: u32;
	let mut v12: R<2>;
	let mut v13: bool;
	let mut v20: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v15: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v46: u32;
	v0 = k;
	(v10, v11, v12) = (v0, 0u32, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v13 = any(&v10);
			if v13 {
				v20 = lda_u32(add64(a0, cat_w(add_r(a1, splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v10);
				v22 = clt_r(splat(v11 as u32), v20);
				v23 = and_r(v10, v22);
				v24 = any(&v23);
				if v24 {
					v33 = lda_u32(add64(a0, cat_w(add_r(a1, splat(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v11))) as u32)), R([vdupq_n_u32(0); 2]))), v23);
					v34 = ceq_r(v33, splat(2u32 as u32));
					v36 = orr_r(v34, ceq_r(v33, splat(4u32 as u32)));
					v39 = orr_r(v36, ceq_r(v33, splat(5u32 as u32)));
					v40 = and_r(v23, v39);
					v43 = bsl_r(v40, orr_r(v12, splat(1u32.wrapping_shl(v11 as u32) as u32)), v12);
					if v24 {
						v46 = v11.wrapping_add(1u32);
						(v10, v11, v12) = (v23, v46, v43);
						continue 'l1;
					} else {
						v15 = v43;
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
		return v15;
	}
}

/// `intern_hash_items_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i550bd511293df993(cx: &Cx, fp: *mut u8, k: R<2>, a27: R<2>) {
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
	let mut v44: u32;
	let mut v45: u32;
	let mut v47: u32;
	let mut v49: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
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
	let mut v142: u64;
	let mut v143: u64;
	let mut v145: R<4>;
	let mut v148: u32;
	let mut v149: u64;
	let mut v150: R<4>;
	let mut v151: R<4>;
	let mut v152: u64;
	let mut v156: u32;
	let mut v159: u32;
	let mut v161: u32;
	let mut v164: u32;
	v7 = k;
	v44 = 0u32;
	v45 = (((a3 as u64)) as *const u32).read_unaligned();
	v47 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v49 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(7680);
	v53 = (fp as u64).wrapping_add(13312);
	i10479d4debb85a5b(cx, fp.wrapping_add(20480), v7);
	v55 = (fp as u64).wrapping_add(37376);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v59 = cne_r(a27, splat(0u32 as u32));
	v60 = and_r(v7, v59);
	v61 = bic_r(v7, v60);
	v62 = any(&v61);
	if v62 {
		'b7: {
			if ((v45 == 0u32)) {
				v67 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v52 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
				v69 = ia238f23fa9a9e89a(cx, fp.wrapping_add(27136), v61, v67);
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
				if ((0u32 < v47)) {
					v82 = 0u32;
					'l13: loop {
						'b18: {
							v88 = ((v82.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
							v89 = a4.wrapping_add(v88);
							v90 = a5.wrapping_add(v88);
							v95 = (((v89.wrapping_add((((32u32.wrapping_add(v45) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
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
								v128 = v89.wrapping_add((((160u32.wrapping_add(v45) as u64)).wrapping_mul(4u64)));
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
								v139 = a1.wrapping_add((((v82.wrapping_mul(v49) as u64)).wrapping_mul(4u64)));
								v142 = a2.wrapping_add(((v82.wrapping_mul(v51) as u64)));
								v143 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v52 as u64) as *const u8, (v143 as u64) as *mut u8, 176);
								v145 = fla((fp as u64).wrapping_add(27904), 32);
								cpy(at((fp as u64).wrapping_add(27904), iota(0), 32), [(v142 as u64); 8], &v112, 32);
								v148 = (((v139.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								v149 = if4d177b29973b08b(cx, fp.wrapping_add(29696), v112, v143, v148);
								v150 = fla((fp as u64).wrapping_add(27920), 32);
								v151 = ld_u64(((fp as u64).wrapping_add(27920)) as *const u8, iota(0), 32);
								v152 = (((fp as u64).wrapping_add(27920).wrapping_add(first(&v112) as u64 * 32)) as *const u64).read_unaligned();
								v156 = (((v149.wrapping_add(((v152 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
								v159 = v156;
								break 'b25;
							} else {
								v159 = v44;
								break 'b25;
							}
						}
						v161 = (words2(bsl_r(v134, splat(0u32 as u32), splat(v159 as u32)))[first(&v61) & 7] as u32);
						i283df4dc9c98ca88(cx, fp.wrapping_add(20480), v61, v89, v161);
						if v62 {
							v164 = v82.wrapping_add(1u32);
							if v62 {
								if ((v164 < v47)) {
									v82 = v164;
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
		ice3f4281b74f12ed(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `k0_free_count`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5524bd7429f976f6(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u32 {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v11: u32;
	let mut v12: bool;
	let mut v21: bool;
	let mut v24: bool;
	let mut v29: u32;
	let mut v30: bool;
	let mut v33: bool;
	let mut v14: u32;
	let mut v15: u32;
	let mut v19: u32;
	let mut v16: u32;
	let mut v17: bool;
	let mut v40: u32;
	let mut v43: bool;
	let mut v46: bool;
	let mut v49: bool;
	let mut v54: u32;
	let mut v55: bool;
	let mut v58: bool;
	'b3: {
		v1 = k;
		v10 = (((a0.wrapping_add(376u64) as u64)) as *const u64).read_unaligned();
		v11 = (v10 as u32);
		v12 = (v11 != 0u32);
		if v12 {
			v21 = (0u32 < a1);
			v24 = v21;
			break 'b3;
		} else {
			v24 = v12;
			break 'b3;
		}
	}
	'b6: {
		if v24 {
			v29 = (((a0.wrapping_add(((v11.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			v30 = (v29 == 9u32);
			v33 = v30;
			break 'b6;
		} else {
			v33 = v24;
			break 'b6;
		}
	}
	'b10: {
		if v33 {
			(v14, v15) = (0u32, v11);
			'l9: loop {
				v16 = v14.wrapping_add(1u32);
				v17 = any(&v1);
				if v17 {
					v40 = (((a0.wrapping_add(((v15.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
					if v17 {
						'b17: {
							v43 = (v40 != 0u32);
							if v43 {
								v46 = (v16 < a1);
								v49 = v46;
								break 'b17;
							} else {
								v49 = v43;
								break 'b17;
							}
						}
						'b20: {
							if v49 {
								v54 = (((a0.wrapping_add(((v40.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
								v55 = (v54 == 9u32);
								v58 = v55;
								break 'b20;
							} else {
								v58 = v49;
								break 'b20;
							}
						}
						if v58 {
							(v14, v15) = (v16, v40);
							continue 'l9;
						} else {
							v19 = v16;
							break 'b10;
						}
					} else {
						v19 = v16;
						break 'b10;
					}
				} else {
					v19 = v16;
					break 'b10;
				}
			}
		} else {
			v19 = 0u32;
			break 'b10;
		}
	}
	return v19;
}

/// `merge_sort_items_n`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55353618199e5268(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v15: u64;
	let mut v19: u64;
	let mut v21: u32;
	let mut v22: u64;
	let mut v23: u64;
	let mut v24: u32;
	let mut v25: u64;
	let mut v26: u64;
	let mut v28: u64;
	let mut v31: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u64;
	let mut v38: u32;
	let mut v40: bool;
	v3 = k;
	v12 = (fp as u64).wrapping_add(7424);
	v13 = (fp as u64).wrapping_add(14336);
	ie53d3025947d15ff(cx, fp.wrapping_add(26624), v3, a0, a1, a2, false);
	v15 = (fp as u64).wrapping_add(46592);
	core::ptr::copy((v15 as u64) as *const u8, (v13 as u64) as *mut u8, 216);
	core::ptr::copy((v13 as u64) as *const u8, (v12 as u64) as *mut u8, 216);
	v19 = (((v13.wrapping_add(192u64) as u64)) as *const u64).read_unaligned();
	v21 = (((v13.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
	v22 = (fp as u64).wrapping_add(21248);
	v23 = a1.wrapping_add(4u64);
	v24 = (((v23 as u64)) as *const u32).read_unaligned();
	v25 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v24);
	v26 = (fp as u64).wrapping_add(23296);
	ieb18acef1b9e67bd(cx, fp.wrapping_add(26624), v3, v25, v21);
	v28 = (fp as u64).wrapping_add(29696);
	core::ptr::copy((v28 as u64) as *const u8, (v26 as u64) as *mut u8, 64);
	core::ptr::copy((v26 as u64) as *const u8, (v22 as u64) as *mut u8, 64);
	v31 = (((v23 as u64)) as *const u32).read_unaligned();
	v32 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v31);
	v33 = i4b5ab4a6667dd87f(cx, fp.wrapping_add(26624), v3, v12, v22, a5);
	v35 = (((a1.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v36 = if4d177b29973b08b(cx, fp.wrapping_add(26624), v3, a0, v35);
	v38 = (((a2.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v40 = i7e778346a79e589a(cx, fp.wrapping_add(26624), v3, v19, v36, v38, v32.wrapping_add(432u64));
	return v33;
}

/// `uglycl_gate_run_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i555f0639ed32beed(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v36: R<2>;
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
	let mut v109: u32;
	let mut v111: u32;
	let mut v113: u32;
	let mut v115: u32;
	let mut v134: R<2>;
	let mut v121: u32;
	let mut v123: u32;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v132: u64;
	let mut v136: R<2>;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v371: R<2>;
	let mut v372: R<2>;
	let mut v373: bool;
	let mut v141: bool;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: bool;
	let mut v150: R<2>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<2>;
	let mut v156: R<2>;
	let mut v157: R<2>;
	let mut v159: R<2>;
	let mut v160: R<2>;
	let mut v161: bool;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v168: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v172: bool;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v177: R<2>;
	let mut v178: R<2>;
	let mut v179: R<2>;
	let mut v186: R<2>;
	let mut v189: R<2>;
	let mut v191: R<2>;
	let mut v192: R<2>;
	let mut v193: R<2>;
	let mut v194: R<2>;
	let mut v195: bool;
	let mut v180: R<2>;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v199: R<2>;
	let mut v200: R<2>;
	let mut v201: R<2>;
	let mut v202: R<2>;
	let mut v203: R<2>;
	let mut v204: R<2>;
	let mut v205: bool;
	let mut v208: R<2>;
	let mut v209: R<2>;
	let mut v210: R<2>;
	let mut v282: R<2>;
	let mut v284: R<2>;
	let mut v285: R<2>;
	let mut v286: R<2>;
	let mut v287: bool;
	let mut v290: R<2>;
	let mut v291: R<2>;
	let mut v292: R<2>;
	let mut v293: R<2>;
	let mut v214: R<2>;
	let mut v216: R<2>;
	let mut v217: R<2>;
	let mut v218: R<2>;
	let mut v219: R<2>;
	let mut v220: R<2>;
	let mut v221: R<2>;
	let mut v222: bool;
	let mut v211: bool;
	let mut v298: R<2>;
	let mut v299: R<2>;
	let mut v300: R<2>;
	let mut v301: R<2>;
	let mut v302: R<2>;
	let mut v303: R<2>;
	let mut v304: R<2>;
	let mut v305: bool;
	let mut v308: R<2>;
	let mut v309: R<2>;
	let mut v294: R<2>;
	let mut v295: R<2>;
	let mut v226: R<2>;
	let mut v228: R<4>;
	let mut v229: R<4>;
	let mut v231: R<4>;
	let mut v233: R<2>;
	let mut v238: R<2>;
	let mut v239: R<2>;
	let mut v240: R<2>;
	let mut v241: R<2>;
	let mut v242: R<2>;
	let mut v243: R<2>;
	let mut v244: bool;
	let mut v247: R<2>;
	let mut v248: R<2>;
	let mut v249: R<2>;
	let mut v312: R<4>;
	let mut v315: R<4>;
	let mut v316: R<4>;
	let mut v317: R<2>;
	let mut v319: R<2>;
	let mut v320: R<2>;
	let mut v310: bool;
	let mut v255: R<2>;
	let mut v256: R<2>;
	let mut v257: R<2>;
	let mut v258: R<2>;
	let mut v259: R<2>;
	let mut v260: R<2>;
	let mut v261: bool;
	let mut v250: R<2>;
	let mut v251: R<2>;
	let mut v325: R<2>;
	let mut v328: R<2>;
	let mut v329: R<2>;
	let mut v330: R<2>;
	let mut v331: bool;
	let mut v264: R<4>;
	let mut v266: R<4>;
	let mut v267: R<4>;
	let mut v268: R<2>;
	let mut v269: R<2>;
	let mut v271: R<2>;
	let mut v274: R<2>;
	let mut v278: R<2>;
	let mut v335: R<2>;
	let mut v336: R<2>;
	let mut v337: R<2>;
	let mut v338: R<2>;
	let mut v339: R<2>;
	let mut v340: R<2>;
	let mut v341: R<2>;
	let mut v342: bool;
	let mut v345: R<2>;
	let mut v346: R<2>;
	let mut v347: R<2>;
	let mut v352: R<2>;
	let mut v353: R<4>;
	let mut v356: R<4>;
	let mut v357: R<4>;
	let mut v358: R<2>;
	let mut v360: R<4>;
	let mut v362: R<2>;
	let mut v363: u32;
	let mut v364: u32;
	let mut v365: u32;
	let mut v366: u32;
	let mut v348: R<2>;
	let mut v349: R<2>;
	v5 = k;
	v36 = R([vdupq_n_u32(0); 2]);
	v53 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v55 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v56 = (((a3 as u64)) as *const u32).read_unaligned();
	v57 = (fp as u64).wrapping_add(7936);
	v58 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(25088), v5);
	v60 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v60 as u64) as *const u8, (v58 as u64) as *mut u8, 176);
	core::ptr::copy((v58 as u64) as *const u8, (v57 as u64) as *mut u8, 176);
	v63 = ia215259217eebe44(cx, fp.wrapping_add(25088), v5, a27);
	if ((v63 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v67 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v5, v63);
			v71 = a1.wrapping_add((((v63.wrapping_mul(v53) as u64)).wrapping_mul(4u64)));
			v74 = a2.wrapping_add(((v63.wrapping_mul(v55) as u64)));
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
			v102 = (((v81.wrapping_add((((0u32.wrapping_add(v56) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v104 = cge_r(v97, splat(v102 as u32));
			v105 = and_r(v5, v104);
			v106 = bic_r(v5, v105);
			v107 = any(&v106);
			if v107 {
				'b12: {
					v109 = (((v74 as u64)) as *const u32).read_unaligned();
					v111 = (((v74.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v113 = 320u32.wrapping_add(4u32.wrapping_mul(v109));
					v115 = (((v82.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					if ((v113 > v115)) {
						v134 = splat(4u32 as u32);
						break 'b12;
					} else {
						v121 = 320u32.wrapping_add(4u32.wrapping_mul(v111));
						v123 = (((v82.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
						if ((v121 > v123)) {
							v134 = splat(4u32 as u32);
							break 'b12;
						} else {
							v128 = (((v71.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
							v129 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v106, v57, v128);
							v131 = (((v71.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
							v132 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v106, v57, v131);
							(v136, v137, v138, v139, v140) = (v106, splat(0u32 as u32), splat(0u32 as u32), v36, splat(0u32 as u32));
							'l17: loop {
								v141 = any(&v136);
								if v141 {
									v144 = clt_r(v137, splat(v109 as u32));
									v145 = and_r(v136, v144);
									v146 = any(&v145);
									if v146 {
										'b28: {
											v150 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v137));
											v153 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v145, v150), 1);
											v154 = ceq_r(v153, splat(1u32 as u32));
											v155 = ceq_r(v153, splat(2u32 as u32));
											v156 = orr_r(v154, v155);
											v157 = ceq_r(v153, splat(3u32 as u32));
											v159 = orr_r(v156, v157);
											v160 = and_r(v145, v159);
											v161 = any(&v160);
											if v161 {
												v164 = add_r(v137, splat(1u32 as u32));
												v166 = cge_r(v164, splat(v109 as u32));
												v167 = and_r(v160, v166);
												v168 = bsl_r(v167, splat(2u32 as u32), v138);
												v169 = orr_r(v139, v167);
												v170 = bic_r(v160, v169);
												v171 = bic_r(v170, v105);
												v172 = any(&v171);
												if v172 {
													'b35: {
														v186 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v164));
														v189 = ld_u32((0u64.wrapping_add((v129 as u64))) as *const u8, ix_on(v171, v186), 1);
														v191 = bsl_r(v171, add_r(v137, splat(2u32 as u32)), v137);
														v192 = v157;
														v193 = and_r(v171, v192);
														v194 = bic_r(v171, v192);
														v195 = any(&v193);
														if v195 {
															v199 = ceq_r(v140, splat(0u32 as u32));
															v200 = and_r(v193, v199);
															v201 = bsl_r(v200, splat(3u32 as u32), v168);
															v202 = orr_r(v169, v200);
															v203 = bic_r(v193, v202);
															v204 = bic_r(v203, v105);
															v205 = any(&v204);
															if v205 {
																v214 = bsl_r(v204, sub_r(v140, splat(1u32 as u32)), v140);
																v216 = cge_r(v189, splat(v111 as u32));
																v217 = and_r(v204, v216);
																v218 = bsl_r(v217, splat(4u32 as u32), v201);
																v219 = orr_r(v202, v217);
																v220 = bic_r(v204, v219);
																v221 = bic_r(v220, v105);
																v222 = any(&v221);
																if v222 {
																	v226 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v228 = add64(splat64(v132 as u64), cat_w(v226, R([vdupq_n_u32(0); 2])));
																	v229 = fla((fp as u64).wrapping_add(21248), 4);
																	v231 = mul64(cat_w(v214, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v233 = lda_u32(add64(v229, shl64(v231, (5u64 as u32) % 64)), v221);
																	{ let i = words2(v226); stj_u32(v221, v233, |j| ((0u64.wrapping_add((v132 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																} else {
																	(v208, v209, v210) = (v214, v218, v219);
																	break 'b35;
																}
															} else {
																(v208, v209, v210) = (v140, v201, v202);
																break 'b35;
															}
														} else {
															(v208, v209, v210) = (v140, v168, v169);
															break 'b35;
														}
													}
													'b48: {
														v211 = any(&v194);
														if v211 {
															v238 = ceq_r(v208, splat(16u32 as u32));
															v239 = and_r(v194, v238);
															v240 = bsl_r(v239, splat(3u32 as u32), v209);
															v241 = orr_r(v210, v239);
															v242 = bic_r(v194, v241);
															v243 = bic_r(v242, v105);
															v244 = any(&v243);
															if v244 {
																v255 = and_r(v155, cge_r(v189, splat(v111 as u32)));
																v256 = and_r(v243, v255);
																v257 = bsl_r(v256, splat(4u32 as u32), v240);
																v258 = orr_r(v241, v256);
																v259 = bic_r(v243, v258);
																v260 = bic_r(v259, v105);
																v261 = any(&v260);
																if v261 {
																	v264 = fla((fp as u64).wrapping_add(21248), 4);
																	v266 = mul64(cat_w(v208, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																	v267 = add64(v264, shl64(v266, (5u64 as u32) % 64));
																	v268 = v154;
																	v269 = bic_r(v260, v268);
																	v271 = add_r(splat(320u32 as u32), mul_r(splat(4u32 as u32), v189));
																	v274 = ld_u32(base_on(&v269, 0u64.wrapping_add((v132 as u64))), ix_on(v269, v271), 1);
																	{ let v = bsl_r(v269, v274, v189); sta_u32(v267, v260, v); }
																	v278 = bsl_r(v260, add_r(v208, splat(1u32 as u32)), v208);
																	(v247, v248, v249) = (v258, v278, v257);
																	break 'b48;
																} else {
																	(v247, v248, v249) = (v258, v208, v257);
																	break 'b48;
																}
															} else {
																(v247, v248, v249) = (v241, v208, v240);
																break 'b48;
															}
														} else {
															(v247, v248, v249) = (v210, v208, v209);
															break 'b48;
														}
													}
													v250 = bic_r(v171, v247);
													v251 = bic_r(v250, v105);
													(v175, v176, v177, v178, v179) = (v247, v251, v191, v248, v249);
													break 'b28;
												} else {
													(v175, v176, v177, v178, v179) = (v169, v36, v137, v140, v168);
													break 'b28;
												}
											} else {
												(v175, v176, v177, v178, v179) = (v139, v36, v137, v140, v138);
												break 'b28;
											}
										}
										'b38: {
											v180 = bic_r(v145, v175);
											v181 = bic_r(v180, v176);
											v182 = bic_r(v181, v105);
											v183 = any(&v182);
											if v183 {
												'b45: {
													v282 = bsl_r(v182, add_r(v177, splat(1u32 as u32)), v177);
													v284 = ceq_r(v153, splat(19u32 as u32));
													v285 = and_r(v182, v284);
													v286 = bic_r(v182, v284);
													v287 = any(&v285);
													if v287 {
														v298 = ceq_r(v178, splat(0u32 as u32));
														v299 = and_r(v285, v298);
														v300 = bsl_r(v299, splat(3u32 as u32), v179);
														v301 = orr_r(v175, v299);
														v302 = bic_r(v285, v301);
														v303 = bic_r(v302, v176);
														v304 = bic_r(v303, v105);
														v305 = any(&v304);
														if v305 {
															v312 = fla((fp as u64).wrapping_add(21248), 4);
															v315 = mul64(cat_w(sub_r(v178, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
															v316 = add64(v312, shl64(v315, (5u64 as u32) % 64));
															v317 = lda_u32(v316, v304);
															v319 = ceq_r(v317, splat(0u32 as u32));
															v320 = bic_r(v304, v319);
															{ let v = bsl_r(v320, splat(0u32 as u32), splat(1u32 as u32)); sta_u32(v316, v304, v); }
															(v308, v309) = (v300, v301);
															break 'b45;
														} else {
															(v308, v309) = (v300, v301);
															break 'b45;
														}
													} else {
														(v308, v309) = (v179, v175);
														break 'b45;
													}
												}
												v310 = any(&v286);
												if v310 {
													'b57: {
														v325 = cge_r(v153, splat(4u32 as u32));
														v328 = and_r(v325, cle_r(v153, splat(18u32 as u32)));
														v329 = and_r(v286, v328);
														v330 = bic_r(v286, v328);
														v331 = any(&v329);
														if v331 {
															v335 = clt_r(v178, splat(2u32 as u32));
															v336 = and_r(v329, v335);
															v337 = bsl_r(v336, splat(3u32 as u32), v308);
															v338 = orr_r(v309, v336);
															v339 = bic_r(v329, v338);
															v340 = bic_r(v339, v176);
															v341 = bic_r(v340, v105);
															v342 = any(&v341);
															if v342 {
																v352 = bsl_r(v341, sub_r(v178, splat(1u32 as u32)), v178);
																v353 = fla((fp as u64).wrapping_add(21248), 4);
																v356 = mul64(cat_w(sub_r(v352, splat(1u32 as u32)), R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																v357 = add64(v353, shl64(v356, (5u64 as u32) % 64));
																v358 = lda_u32(v357, v341);
																v360 = mul64(cat_w(v352, R([vdupq_n_u32(0); 2])), splat64(4u64 as u64));
																v362 = lda_u32(add64(v353, shl64(v360, (5u64 as u32) % 64)), v341);
																v363 = (words2(v153)[first(&v341) & 7] as u32);
																v364 = (words2(v358)[first(&v341) & 7] as u32);
																v365 = (words2(v362)[first(&v341) & 7] as u32);
																v366 = id45ee7afdb2a8cae(cx, fp.wrapping_add(25088), v341, v363, v364, v365);
																{ let v = splat(v366 as u32); sta_u32(v357, v341, v); }
																(v345, v346, v347) = (v337, v338, v352);
																break 'b57;
															} else {
																(v345, v346, v347) = (v337, v338, v178);
																break 'b57;
															}
														} else {
															(v345, v346, v347) = (v308, v309, v178);
															break 'b57;
														}
													}
													v348 = bsl_r(v330, splat(1u32 as u32), v345);
													v349 = orr_r(v346, v330);
													(v290, v291, v292, v293) = (v349, v282, v348, v347);
													break 'b38;
												} else {
													(v290, v291, v292, v293) = (v309, v282, v308, v178);
													break 'b38;
												}
											} else {
												(v290, v291, v292, v293) = (v175, v177, v179, v178);
												break 'b38;
											}
										}
										v294 = bic_r(v145, v290);
										v295 = bic_r(v294, v105);
										(v136, v137, v138, v139, v140) = (v295, v291, v292, v290, v293);
										continue 'l17;
									} else {
										v134 = v138;
										break 'b12;
									}
								} else {
									v134 = v138;
									break 'b12;
								}
							}
						}
					}
				}
				if v107 {
					v371 = cne_r(v134, splat(0u32 as u32));
					v372 = and_r(v106, v371);
					v373 = any(&v372);
					if v373 {
						(((v83 as u64)) as *mut u32).write_unaligned((words2(orr_r(splat(2147483648u32 as u32), v134))[last(&v372)] as u32));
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

/// `clif_f16_size`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5563a960d2edb34a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v2: R<2>;
	let mut v9: u64;
	let mut v18: u32;
	let mut v15: u32;
	'b3: {
		v2 = k;
		v9 = iff925b337920716a(cx, fp.wrapping_add(3584), v2, a0, a1, a2, 0u32, a3);
		if ((((v9 & 1u64)) != 0u64)) {
			v18 = 1u32;
			break 'b3;
		} else {
			v15 = (v9.wrapping_shr(1u64 as u32) as u32);
			if ((v15 < 1u32)) {
				v18 = 1u32;
				break 'b3;
			} else {
				v18 = v15;
				break 'b3;
			}
		}
	}
	return v18;
}

/// `room_of_room_of_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55986f8f38f29b73(cx: &Cx, fp: *mut u8, k: R<2>, a27: u64, a28: u64, a29: u32, a30: R<2>, a31: u32) {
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
	let mut v8: R<2>;
	let mut v50: u32;
	let mut v51: u32;
	let mut v52: u64;
	let mut v53: u64;
	let mut v55: u64;
	let mut v58: u32;
	let mut v62: u32;
	let mut v66: u64;
	let mut v72: u64;
	let mut v73: u64;
	let mut v74: u64;
	let mut v75: u32;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: bool;
	let mut v81: u64;
	let mut v86: u32;
	let mut v87: bool;
	let mut v101: R<2>;
	let mut v98: u32;
	let mut v99: bool;
	let mut v92: u32;
	let mut v93: bool;
	let mut v102: R<2>;
	let mut v103: R<2>;
	let mut v105: u32;
	let mut v114: R<2>;
	let mut v110: u32;
	let mut v112: R<2>;
	let mut v119: u32;
	let mut v120: u64;
	let mut v122: u32;
	let mut v123: u64;
	let mut v125: u32;
	let mut v126: u64;
	let mut v128: u32;
	let mut v129: u64;
	let mut v131: u32;
	let mut v115: R<2>;
	let mut v132: R<4>;
	let mut v205: u64;
	let mut v134: u64;
	let mut v204: u64;
	let mut v137: bool;
	let mut v143: u32;
	let mut v140: u64;
	let mut v141: u32;
	let mut v151: R<2>;
	let mut v152: R<2>;
	let mut v153: bool;
	let mut v160: R<2>;
	let mut v161: R<2>;
	let mut v162: bool;
	let mut v166: R<2>;
	let mut v169: R<4>;
	let mut v156: u64;
	let mut v157: u32;
	let mut v177: u32;
	let mut v174: R<2>;
	let mut v179: u64;
	let mut v207: u64;
	let mut v181: R<2>;
	let mut v182: u32;
	let mut v188: u64;
	let mut v189: u64;
	let mut v195: u32;
	v8 = k;
	v50 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v51 = (((a3 as u64)) as *const u32).read_unaligned();
	v52 = (fp as u64).wrapping_add(8704);
	v53 = (fp as u64).wrapping_add(14336);
	i10479d4debb85a5b(cx, fp.wrapping_add(25088), v8);
	v55 = (fp as u64).wrapping_add(41984);
	core::ptr::copy((v55 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	core::ptr::copy((v53 as u64) as *const u8, (v52 as u64) as *mut u8, 176);
	v58 = ia215259217eebe44(cx, fp.wrapping_add(25088), v8, a29);
	if ((v58 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v62 = i6506bd37c82c5674(cx, fp.wrapping_add(25088), v8, v58);
			v66 = a1.wrapping_add((((v58.wrapping_mul(v50) as u64)).wrapping_mul(4u64)));
			v72 = ((v58.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v73 = a4.wrapping_add(v72);
			v74 = a5.wrapping_add(v72);
			v75 = a29.wrapping_sub(v62);
			v77 = ceq_r(a30, splat(0u32 as u32));
			v78 = and_r(v8, v77);
			v79 = any(&v78);
			if v79 {
				'b8: {
					v81 = a27.wrapping_add(0u64);
					v86 = (((v73.wrapping_add((((0u32.wrapping_add(v51) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v87 = (v75 >= v86);
					if v87 {
						v101 = splat(if v87 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v98 = (((v74.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v99 = (v98 != 0u32);
							if v99 {
								v114 = splat(if v99 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v110 = (((v74.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v112 = bsl_r(v78, splat(if ((v110 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
								v114 = v112;
								break 'b13;
							}
						}
						v115 = bsl_r(v78, v114, splat(if v87 { u32::MAX } else { 0 }));
						v101 = v115;
						break 'b8;
					}
				}
				v102 = v101;
				v103 = bic_r(v78, v102);
				v105 = (words2(bsl_r(v103, splat(0u32 as u32), splat(1u32 as u32)))[first(&v78) & 7] as u32);
				(((v81 as u64)) as *mut u32).write_unaligned(v105);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v92 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v93 = (v92 != 0u32);
		if v93 {
			return ;
		} else {
			v119 = (((v66.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
			v120 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v8, v52, v119);
			v122 = (((v66.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
			v123 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v8, v52, v122);
			v125 = (((v66.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v126 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v8, v52, v125);
			v128 = (((v66.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v129 = if4d177b29973b08b(cx, fp.wrapping_add(25088), v8, v52, v128);
			v131 = 0u32;
			'l14: loop {
				'b19: {
					v132 = fla((fp as u64).wrapping_add(22016), 4);
					v205 = (fp as u64).wrapping_add(22016);
					v134 = ((v131 as u64)).wrapping_mul(4u64);
					v204 = v134.wrapping_shl(5u64 as u32);
					{ let v = splat(0u32 as u32); { let o: R<2> = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v204 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) }; let w: R<2> = bsl_r(v8, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v204 as u64))).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v137 = any(&v8);
					if v137 {
						v143 = v131.wrapping_add(1u32);
						if v137 {
							if ((v143 < 9u32)) {
								v131 = v143;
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
				v140 = (((v123.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
				v141 = (v140 as u32);
				(v151, v152) = (v8, a30);
				'l22: loop {
					'b27: {
						v153 = any(&v151);
						if v153 {
							v160 = clt_r(v152, splat(v141 as u32));
							v161 = and_r(v151, v160);
							v162 = any(&v161);
							if v162 {
								v166 = add_r(splat(336u32 as u32), mul_r(splat(8u32 as u32), v152));
								v169 = ld_u64((0u64.wrapping_add((v123 as u64))) as *const u8, ix_on(v161, v166), 1);
								i5e72ed78d5069526(cx, fp.wrapping_add(25088), v161, v120, (lo::<2, 4>(v169)), v205);
								if v162 {
									v174 = add_r(v152, splat(a31 as u32));
									(v151, v152) = (v161, v174);
									continue 'l22;
								} else {
									break 'b27;
								}
							} else {
								break 'b27;
							}
						} else {
							break 'b27;
						}
					}
					v156 = (((v126.wrapping_add(344u64) as u64)) as *const u64).read_unaligned();
					v157 = (v156 as u32);
					v177 = 0u32;
					'l30: loop {
						'b33: {
							v179 = ((v177 as u64)).wrapping_mul(4u64);
							v207 = v179.wrapping_shl(5u64 as u32);
							v181 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vld1q_u32((((fp as u64).wrapping_add(22016).wrapping_add((v207 as u64))).wrapping_add(0) as *const u32).add(4 * r)); r += 1; } R(_o) };
							v182 = i461b9ce87551112e(cx, fp.wrapping_add(25088), v8, v181, a30, a31, a27);
							if v79 {
								v188 = v129.wrapping_add(((320u32.wrapping_add(8u32.wrapping_mul(v177)) as u64)));
								v189 = (v182 as u64);
								(((v188 as u64)) as *mut u64).write_unaligned(v189.wrapping_add(((v157 as u64))));
								break 'b33;
							} else {
								break 'b33;
							}
						}
						if v137 {
							v195 = v177.wrapping_add(1u32);
							if v137 {
								if ((v195 < 9u32)) {
									v177 = v195;
									continue 'l30;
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
		}
	}
}

/// `ch_single`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i55f5ff2ae8873c35(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>) -> R<2> {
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
	let mut v27: bool;
	let mut v29: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: R<4>;
	let mut v38: R<4>;
	let mut v39: R<2>;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v45: bool;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v59: R<4>;
	let mut v60: R<2>;
	let mut v61: R<4>;
	let mut v62: R<4>;
	let mut v63: R<2>;
	let mut v64: R<4>;
	let mut v65: R<4>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: R<4>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v75: R<2>;
	let mut v76: R<4>;
	let mut v78: R<2>;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v89: bool;
	let mut v91: R<2>;
	let mut v92: R<4>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v96: R<2>;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: R<2>;
	let mut v101: R<2>;
	let mut v102: bool;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v107: R<2>;
	let mut v108: R<4>;
	let mut v109: R<2>;
	let mut v113: R<2>;
	let mut v115: R<2>;
	let mut v116: R<2>;
	let mut v117: R<2>;
	let mut v118: R<2>;
	let mut v119: R<2>;
	let mut v120: R<2>;
	let mut v121: bool;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v124: R<4>;
	let mut v125: R<4>;
	let mut v126: R<2>;
	let mut v128: R<2>;
	let mut v129: R<2>;
	let mut v130: R<2>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v133: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<4>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: R<2>;
	let mut v142: R<2>;
	let mut v143: R<2>;
	let mut v144: R<2>;
	let mut v145: R<2>;
	let mut v146: R<2>;
	let mut v147: R<4>;
	let mut v148: R<4>;
	let mut v151: R<2>;
	'b4: {
		v4 = k;
		v9 = R([vdupq_n_u32(0); 2]);
		v17 = false;
		v18 = (l64(a0)[first(&v4) & 7] as u64);
		v20 = eq64(a0, splat64(v18 as u64));
		v21 = bic_r(v4, v20);
		v22 = (l64(a1)[first(&v4) & 7] as u64);
		v24 = eq64(a1, splat64(v22 as u64));
		v25 = bic_r(v4, v24);
		v26 = orr_r(v21, v25);
		v27 = any(&v26);
		if v27 {
			v29 = i73aa95bd6276242e(cx, fp.wrapping_add(10752), v4, a0, a2, a3, splat(if true { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v4, v29, splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64), splat(if true { u32::MAX } else { 0 }), v9, splat(if v17 { u32::MAX } else { 0 }), splat(if false { u32::MAX } else { 0 }), splat64((0i64 as i64) as u64), splat(if false { u32::MAX } else { 0 }));
			'l3: loop {
				'b9: {
					v45 = any(&v35);
					if v45 {
						v54 = cne_r(v36, splat(4294967295u32 as u32));
						v55 = and_r(v35, v54);
						v56 = any(&v55);
						if v56 {
							'b12: {
								v59 = add64(a0, splat64(180u64 as u64));
								v60 = lda_u32(v59, v55);
								v61 = i577f513c44605e6f(cx, fp.wrapping_add(18432), v55, a0, v60, v36, splat(2u32 as u32));
								v62 = bsl_w(v55, v61, v37);
								v63 = lda_u32(v59, v55);
								v64 = i577f513c44605e6f(cx, fp.wrapping_add(18432), v55, a0, v63, v36, splat(3u32 as u32));
								v65 = bsl_w(v55, v64, v38);
								v66 = bsl_r(v55, splat(if false { u32::MAX } else { 0 }), v39);
								v67 = lda_u32(v59, v55);
								v68 = i577f513c44605e6f(cx, fp.wrapping_add(10752), v55, a0, v67, v36, splat(4u32 as u32));
								v69 = i2aec31032e4a43b1(cx, fp.wrapping_add(10752), v55, a1, v68);
								v70 = v69;
								v71 = bic_r(v55, v70);
								v72 = any(&v71);
								if v72 {
									v75 = lda_u32(v59, v71);
									v76 = i577f513c44605e6f(cx, fp.wrapping_add(10752), v71, a0, v75, v36, splat(4u32 as u32));
									v78 = lda_u32(add64(a1, splat64(432u64 as u64)), v71);
									v81 = bsl_r(v71, eq64(v76, cat_w(v78, R([vdupq_n_u32(0); 2]))), v69);
									v84 = v81;
									break 'b12;
								} else {
									v84 = v69;
									break 'b12;
								}
							}
							'b17: {
								v85 = v84;
								v86 = and_r(v55, v85);
								v87 = bic_r(v55, v86);
								v88 = bic_r(v87, v40);
								v89 = any(&v88);
								if v89 {
									v91 = lda_u32(v59, v88);
									v92 = i577f513c44605e6f(cx, fp.wrapping_add(10752), v88, a0, v91, v36, splat(5u32 as u32));
									v93 = if819be06cc50f075(cx, fp.wrapping_add(10752), v88, a0, a2, a3, v62, v65);
									v94 = i6608ffbe68efb8e6(cx, fp.wrapping_add(10752), v88, a1, v92, v93);
									v96 = ceq_r(v94, splat(4294967295u32 as u32));
									v97 = and_r(v88, v96);
									v98 = bsl_r(v97, splat(if false { u32::MAX } else { 0 }), v41);
									v99 = orr_r(v40, v97);
									v100 = bic_r(v88, v86);
									v101 = bic_r(v100, v99);
									v102 = any(&v101);
									if v102 {
										v113 = i6deef51d796ceeb3(cx, fp.wrapping_add(10752), v101, a0, a2, a3, v62, v65, splat64((0i64 as i64) as u64));
										v115 = ceq_r(v113, splat(4294967295u32 as u32));
										v116 = and_r(v101, v115);
										v117 = bsl_r(v116, splat(if false { u32::MAX } else { 0 }), v98);
										v118 = orr_r(v99, v116);
										v119 = bic_r(v101, v86);
										v120 = bic_r(v119, v118);
										v121 = any(&v120);
										if v121 {
											v124 = cat_w(v113, R([vdupq_n_u32(0); 2]));
											v125 = fla((fp as u64).wrapping_add(9728), 8);
											v126 = icfd1d4f486fac430(cx, fp.wrapping_add(10752), v120, a0, a2, v124, v125);
											v128 = cne_r(v126, splat(1u32 as u32));
											v129 = and_r(v120, v128);
											v130 = bsl_r(v129, splat(if false { u32::MAX } else { 0 }), v117);
											v131 = orr_r(v118, v129);
											v132 = bic_r(v120, v86);
											v133 = bic_r(v132, v131);
											v134 = v42;
											v135 = and_r(v133, v134);
											v136 = ld64n((fp as u64).wrapping_add(9728) as u64);
											v139 = and_r(v42, ne64(v43, v136));
											v140 = and_r(v133, v139);
											v141 = bsl_r(v140, splat(if false { u32::MAX } else { 0 }), v130);
											v142 = orr_r(v131, v140);
											v143 = bic_r(v133, v86);
											v144 = bic_r(v143, v142);
											v145 = bsl_r(v144, splat(if true { u32::MAX } else { 0 }), v44);
											v146 = bsl_r(v144, splat(if true { u32::MAX } else { 0 }), v42);
											v147 = ld64n((fp as u64).wrapping_add(9728) as u64);
											v148 = bsl_w(v144, v147, v43);
											(v105, v106, v107, v108, v109) = (v142, v141, v146, v148, v145);
											break 'b17;
										} else {
											(v105, v106, v107, v108, v109) = (v118, v117, v42, v43, v44);
											break 'b17;
										}
									} else {
										(v105, v106, v107, v108, v109) = (v99, v98, v42, v43, v44);
										break 'b17;
									}
								} else {
									(v105, v106, v107, v108, v109) = (v40, v41, v42, v43, v44);
									break 'b17;
								}
							}
							v110 = bic_r(v55, v105);
							v111 = any(&v110);
							if v111 {
								v151 = i73aa95bd6276242e(cx, fp.wrapping_add(10752), v110, a0, a2, a3, v66, v62, v65);
								(v35, v36, v37, v38, v39, v40, v41, v42, v43, v44) = (v110, v151, v62, v65, v66, v105, v106, v107, v108, v109);
								continue 'l3;
							} else {
								(v47, v48, v49) = (v105, v109, v106);
								break 'b9;
							}
						} else {
							(v47, v48, v49) = (v40, v44, v41);
							break 'b9;
						}
					} else {
						(v47, v48, v49) = (v40, v44, v41);
						break 'b9;
					}
				}
				v50 = bic_r(v4, v47);
				v51 = bsl_r(v50, v48, v49);
				v33 = v51;
				break 'b4;
			}
		} else {
			v31 = ib0ccc2df7db03ac3(cx, fp.wrapping_add(0), v4, v18, v22, a2, a3);
			v33 = v31;
			break 'b4;
		}
	}
	return v33;
}

/// `wv_chain_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i5652748907fd7d96(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v10: u64;
	let mut v12: R<2>;
	let mut v13: R<2>;
	let mut v14: bool;
	let mut v17: R<2>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v31: R<2>;
	let mut v32: R<2>;
	let mut v34: R<2>;
	let mut v38: R<2>;
	let mut v36: R<2>;
	'b3: {
		v1 = k;
		v10 = (l64(a0)[first(&v1) & 7] as u64);
		v12 = eq64(a0, splat64(v10 as u64));
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			v17 = lda_u32_o(add64(a0, splat64(520u64 as u64)), v1);
			v22 = lda_u32_o(add64(a0, cat_w(add_r(v17, mul_r(splat(4u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v1);
			v26 = lda_u32_o(add64(a0, cat_w(add_r(v22, splat(20u32 as u32)), R([vdupq_n_u32(0); 2]))), v1);
			v28 = ceq_r(v26, splat(3u32 as u32));
			v29 = bic_r(v1, v28);
			v31 = ceq_r(v26, splat(4u32 as u32));
			v32 = bic_r(v29, v31);
			v34 = bsl_r(v29, bsl_r(v32, splat(0u32 as u32), splat(2u32 as u32)), splat(1u32 as u32));
			v38 = v34;
			break 'b3;
		} else {
			v36 = i4b992fa50972d8c8(cx, fp.wrapping_add(0), v1, v10, a1);
			v38 = v36;
			break 'b3;
		}
	}
	return v38;
}

/// `killed_above`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i567d55d6d06c5336(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<4>, a3: R<2>) -> R<2> {
	let mut v2: R<2>;
	let mut v10: i32;
	let mut v12: u64;
	let mut v14: R<2>;
	let mut v15: R<2>;
	let mut v16: bool;
	let mut v20: R<4>;
	let mut v21: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: bool;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v34: R<2>;
	let mut v35: u32;
	let mut v36: R<2>;
	let mut v37: R<2>;
	let mut v38: bool;
	let mut v46: R<2>;
	let mut v47: R<2>;
	let mut v48: bool;
	let mut v40: R<2>;
	let mut v41: R<2>;
	let mut v53: R<4>;
	let mut v54: R<4>;
	let mut v56: R<4>;
	let mut v58: R<4>;
	let mut v59: R<2>;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v63: bool;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v66: R<2>;
	let mut v68: R<2>;
	let mut v71: R<2>;
	let mut v72: bool;
	let mut v74: R<2>;
	let mut v76: R<2>;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v86: bool;
	let mut v88: u32;
	'b5: {
		v2 = k;
		v10 = 0i32;
		v12 = (l64(a0)[first(&v2) & 7] as u64);
		v14 = eq64(a0, splat64(v12 as u64));
		v15 = bic_r(v2, v14);
		v16 = any(&v15);
		if v16 {
			v20 = add64(a0, mul64(cat_w(a1, R([vdupq_n_u32(0); 2])), splat64(80u64 as u64)));
			v21 = i2e7d03c969e0f45f(cx, fp.wrapping_add(2048), v2, v20, a3);
			v23 = ceq_r(v21, R([vdupq_n_u32(0); 2]));
			v24 = and_r(v2, v23);
			v25 = bic_r(v2, v24);
			v26 = any(&v25);
			if v26 {
				(v34, v35, v36, v37) = (v25, 0u32, splat(if true { u32::MAX } else { 0 }), v24);
				'l6: loop {
					'b11: {
						v38 = any(&v34);
						if v38 {
							v46 = clt_r(splat(v35 as u32), a1);
							v47 = and_r(v34, v46);
							v48 = any(&v47);
							if v48 {
								'b14: {
									v53 = add64(a0, splat64((((v35 as u64)).wrapping_mul(80u64)) as u64));
									v54 = fla((fp as u64).wrapping_add(2048), 80);
									cpy(at((fp as u64).wrapping_add(2048), iota(0), 80), l64(v53), &v47, 80);
									v56 = fla((fp as u64).wrapping_add(4608), 80);
									cpy(at((fp as u64).wrapping_add(4608), iota(0), 80), l64(v20), &v47, 80);
									v58 = fla((fp as u64).wrapping_add(2112), 80);
									v59 = cne_r(ld_u8(((fp as u64).wrapping_add(2112)) as *const u8, iota(0), 80), R([vdupq_n_u32(0); 2]));
									v60 = v59;
									v61 = and_r(v47, v60);
									v62 = bic_r(v47, v60);
									v63 = any(&v61);
									if v63 {
										v66 = i2dff19deb130ad55(cx, fp.wrapping_add(8192), v61, v54, v56, a3);
										v68 = and_r(({ let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vcltq_s32(vreinterpretq_s32_u32(v66.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])); r += 1; } R(_o) }), splat(1));
										v71 = v68;
										break 'b14;
									} else {
										v71 = splat(v10 as u32);
										break 'b14;
									}
								}
								'b17: {
									v72 = any(&v62);
									if v72 {
										v74 = i1bde30f04ae36d2a(cx, fp.wrapping_add(8192), v62, v54, a2, a3);
										v76 = bsl_r(v62, and_r(v74, splat(1)), v71);
										v79 = v76;
										break 'b17;
									} else {
										v79 = v71;
										break 'b17;
									}
								}
								v81 = cne_r(v79, R([vdupq_n_u32(0); 2]));
								v82 = and_r(v47, v81);
								v83 = bsl_r(v82, splat(if true { u32::MAX } else { 0 }), v36);
								v84 = orr_r(v37, v82);
								v85 = bic_r(v47, v84);
								v86 = any(&v85);
								if v86 {
									v88 = v35.wrapping_add(1u32);
									(v34, v35, v36, v37) = (v85, v88, v83, v84);
									continue 'l6;
								} else {
									(v40, v41) = (v84, v83);
									break 'b11;
								}
							} else {
								(v40, v41) = (v37, v36);
								break 'b11;
							}
						} else {
							(v40, v41) = (v37, v36);
							break 'b11;
						}
					}
					v42 = bic_r(v25, v40);
					v43 = bsl_r(v42, splat(if false { u32::MAX } else { 0 }), v41);
					v30 = v43;
					break 'b5;
				}
			} else {
				v30 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v28 = i59d4c053c39b64a4(cx, fp.wrapping_add(0), v2, v12, a1, a2, a3);
			v30 = v28;
			break 'b5;
		}
	}
	return v30;
}

/// `rg_of`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i567eaba4276a568a(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: u64, a3: u64, a4: u64) -> R<2> {
	let mut v1: R<2>;
	let mut v14: R<2>;
	let mut v17: R<2>;
	let mut v19: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: bool;
	let mut v30: R<2>;
	let mut v31: u32;
	let mut v32: R<2>;
	let mut v28: R<2>;
	let mut v33: bool;
	let mut v41: R<2>;
	let mut v42: R<2>;
	let mut v43: bool;
	let mut v35: R<2>;
	let mut v46: R<2>;
	let mut v49: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v59: u32;
	'b4: {
		v1 = k;
		v14 = add_r(a1, splat(12u32 as u32));
		v17 = ldg_u32_o((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v1, v14), 1);
		v19 = { let mut _o = [Z; 2]; let mut r = 0usize; while r < 2 { _o[r] = vshlq_u32(and_r(v17, splat(234881024u32 as u32)).0[r], vdupq_n_s32(-(((25u32 as u32) % 32) as i32))); r += 1; } R(_o) };
		v21 = ceq_r(v19, splat(0u32 as u32));
		v22 = and_r(v1, v21);
		v23 = bic_r(v1, v22);
		v24 = any(&v23);
		if v24 {
			(v30, v31, v32) = (v23, 0u32, a1);
			'l3: loop {
				'b9: {
					v33 = any(&v30);
					if v33 {
						v41 = clt_r(splat(v31 as u32), v19);
						v42 = and_r(v30, v41);
						v43 = any(&v42);
						if v43 {
							v46 = add_r(v32, splat(8u32 as u32));
							v49 = ld_u32((0u64.wrapping_add((a0 as u64))) as *const u8, ix_on(v42, v46), 1);
							v54 = bsl_r(v42, add_r(v32, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v49)))), v32);
							v55 = bic_r(v42, v22);
							v56 = any(&v55);
							if v56 {
								v59 = v31.wrapping_add(1u32);
								(v30, v31, v32) = (v55, v59, v54);
								continue 'l3;
							} else {
								v35 = v54;
								break 'b9;
							}
						} else {
							v35 = v32;
							break 'b9;
						}
					} else {
						v35 = v32;
						break 'b9;
					}
				}
				(((a2 as u64)) as *mut u32).write_unaligned((words2(v35)[last(&v23)] as u32));
				v37 = ib3d6b437335afac7(cx, fp.wrapping_add(2560), v23, splat64(a0 as u64), a1, v35, a3, a4);
				v38 = bsl_r(v23, v37, splat(if false { u32::MAX } else { 0 }));
				v28 = v38;
				break 'b4;
			}
		} else {
			v28 = splat(if false { u32::MAX } else { 0 });
			break 'b4;
		}
	}
	return v28;
}

