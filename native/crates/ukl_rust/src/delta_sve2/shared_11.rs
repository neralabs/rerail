//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::sve2::sve2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::sve2::w8::*;
use super::shared::*;

/// `consolidate_header_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i174161296865be3b(cx: Cx) {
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
	i8f2dac089609b454(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `consolidate_encplan_items`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i174fceed85d745cc(cx: Cx) {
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
	ic1327a1afd634543(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `probe_none`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i175e58e74df58048(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) {
	let mut v2: R<2>;
	let mut v30: u64;
	let mut v32: u64;
	let mut v33: u64;
	let mut v34: u64;
	v2 = k;
	v30 = (fp as u64).wrapping_add(5888);
	core::ptr::copy((a0 as u64) as *const u8, (v30 as u64) as *mut u8, 176);
	v32 = (fp as u64).wrapping_add(17920);
	v33 = v32.wrapping_add(0u64);
	v34 = v30.wrapping_add(0u64);
	core::ptr::copy((v34 as u64) as *const u8, (v33 as u64) as *mut u8, 176);
	(((v32.wrapping_add(176u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(264u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v32.wrapping_add(272u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v32.wrapping_add(280u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(288u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(296u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(300u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(304u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(308u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v32.wrapping_add(312u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(316u64) as u64)) as *mut u32).write_unaligned(a1);
	(((v32.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(2u32);
	(((v32.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(332u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(336u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(340u64) as u64)) as *mut u32).write_unaligned(0u32);
	(((v32.wrapping_add(344u64) as u64)) as *mut u64).write_unaligned(0u64);
	(((v32.wrapping_add(352u64) as u64)) as *mut u32).write_unaligned(4294967295u32);
	(((v32.wrapping_add(360u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	(((v32.wrapping_add(368u64) as u64)) as *mut i64).write_unaligned((0i64 as i64));
	return ;
}

/// `plan_lines_list_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17653bdca4a731ad(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v10: R<2>;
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
	let mut v77: u32;
	let mut v78: bool;
	let mut v85: bool;
	let mut v82: u32;
	let mut v83: bool;
	let mut v90: R<2>;
	let mut v95: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v99: R<2>;
	let mut v100: bool;
	let mut v103: u32;
	let mut v104: u64;
	let mut v106: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v111: u32;
	let mut v124: u32;
	let mut v114: u32;
	let mut v115: u32;
	let mut v121: u32;
	let mut v142: u32;
	let mut v145: u32;
	let mut v147: u32;
	v10 = k;
	v51 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v52 = (((a3 as u64)) as *const u32).read_unaligned();
	v53 = (fp as u64).wrapping_add(7936);
	v54 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(22016), v10);
	v56 = (fp as u64).wrapping_add(38912);
	core::ptr::copy((v56 as u64) as *const u8, (v54 as u64) as *mut u8, 176);
	core::ptr::copy((v54 as u64) as *const u8, (v53 as u64) as *mut u8, 176);
	v59 = ia215259217eebe44(cx, fp.wrapping_add(22016), v10, a27);
	if ((v59 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v63 = i6506bd37c82c5674(cx, fp.wrapping_add(22016), v10, v59);
			v67 = a1.wrapping_add((((v59.wrapping_mul(v51) as u64)).wrapping_mul(4u64)));
			v73 = ((v59.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v74 = a4.wrapping_add(v73);
			v75 = a5.wrapping_add(v73);
			v77 = (((v75.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v78 = (v77 != 0u32);
			if v78 {
				v85 = v78;
				break 'b5;
			} else {
				v82 = (((v75.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v83 = (v82 != 0u32);
				v85 = v83;
				break 'b5;
			}
		}
		if v85 {
			return ;
		} else {
			v90 = add_r(splat(a27.wrapping_sub(v63).wrapping_mul(8u32) as u32), a28);
			v95 = (((v74.wrapping_add((((0u32.wrapping_add(v52) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v97 = cge_r(v90, splat(v95 as u32));
			v98 = and_r(v10, v97);
			v99 = bic_r(v10, v98);
			v100 = any(&v99);
			if v100 {
				'b14: {
					v103 = (((v67.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v104 = if4d177b29973b08b(cx, fp.wrapping_add(22016), v99, v53, v103);
					v106 = (((v67.wrapping_add(52u64) as u64)) as *const u32).read_unaligned();
					v107 = if4d177b29973b08b(cx, fp.wrapping_add(22016), v99, v53, v106);
					v109 = (((v104.wrapping_add(484u64) as u64)) as *const u32).read_unaligned();
					v111 = 336u32.wrapping_add(1704u32.wrapping_mul(v109));
					if v100 {
						if ((0u32 < v109)) {
							(v114, v115) = (0u32, 0u32);
							'l15: loop {
								'b18: {
									v121 = (((v107.wrapping_add(((336u32.wrapping_add(1704u32.wrapping_mul(v114)).wrapping_add(416u32) as u64))) as u64)) as *const u32).read_unaligned();
									if ((v121 != 0u32)) {
										(((v107.wrapping_add(((v111.wrapping_add(4u32.wrapping_mul(v115)) as u64))) as u64)) as *mut u32).write_unaligned(v114);
										v142 = v115.wrapping_add(1u32);
										v145 = v142;
										break 'b18;
									} else {
										v145 = v115;
										break 'b18;
									}
								}
								if v100 {
									v147 = v114.wrapping_add(1u32);
									if v100 {
										if ((v147 < v109)) {
											(v114, v115) = (v147, v145);
											continue 'l15;
										} else {
											v124 = v145;
											break 'b14;
										}
									} else {
										v124 = v145;
										break 'b14;
									}
								} else {
									v124 = v145;
									break 'b14;
								}
							}
						} else {
							v124 = 0u32;
							break 'b14;
						}
					} else {
						v124 = 0u32;
						break 'b14;
					}
				}
				(((v107.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned(v124);
				(((v107.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(0u32);
				(((v107.wrapping_add(328u64) as u64)) as *mut u32).write_unaligned(v109);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `wv_port`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17976de484aa1d19(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>, a4: u32, a5: u32) -> R<2> {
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
		v15 = ifa849d96f136b07f(cx, fp.wrapping_add(2560), v1, a0, a1, a2, a3, a4, a5);
		v17 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
		v21 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v17 as u32), a3), splat(2u32 as u32))));
		v24 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v1, v21), 1);
		v26 = R(core::array::from_fn(|r| vcltq_s32(vreinterpretq_s32_u32(v24.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r]))));
		v27 = v26;
		v28 = and_r(v1, v27);
		v29 = any(&v28);
		if v29 {
			v31 = i65cee6ed981b08a2(cx, fp.wrapping_add(2560), v28, a0, a1, a2, a3, a4);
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

/// `k0_nodes`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17fb5f96b73f8571(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32) -> u32 {
	let mut v1: R<2>;
	let mut v9: u32;
	let mut v15: u64;
	let mut v17: u64;
	let mut v23: u64;
	let mut v27: u32;
	v1 = k;
	v9 = 8u32.wrapping_mul(a2);
	v15 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(2u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v17 = if4d177b29973b08b(cx, fp.wrapping_add(6656), v1, a0, ((v15 as u32)));
	v23 = (((a1.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(v9.wrapping_add(6u32))) as u64))) as u64)) as *const u64).read_unaligned();
	v27 = (((v17.wrapping_add(((v23 as u64))).wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
	return v27;
}

/// `ch_pv_head_arity`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i17fcf6065a921b7c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>) -> R<2> {
	let mut v0: R<2>;
	let mut v6: R<2>;
	let mut v9: u32;
	let mut v14: R<4>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: bool;
	let mut v21: R<4>;
	let mut v23: R<4>;
	let mut v24: i64;
	let mut v25: R<2>;
	let mut v28: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v33: R<2>;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<2>;
	let mut v43: R<2>;
	let mut v47: R<2>;
	let mut v48: R<2>;
	let mut v49: R<2>;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v63: R<2>;
	let mut v65: R<2>;
	'b3: {
		v0 = k;
		v6 = R([vdupq_n_u32(0); 2]);
		v9 = 0u32;
		v14 = add64(a2, splat64(28u64 as u64));
		v15 = lda_u32(v14, v0);
		v17 = ceq_r(v15, splat(0u32 as u32));
		v18 = and_r(v0, v17);
		v19 = any(&v18);
		if v19 {
			v21 = lda_u64(a2, v18);
			v23 = lda_u64(add64(a2, splat64(8u64 as u64)), v18);
			v24 = ((-1i64 as i32) as i64);
			v25 = i0c58f413b6a6787c(cx, fp.wrapping_add(9728), v18, a0, v21, v23, splat64(v24 as u64), splat64(v24 as u64));
			(v28, v29) = (v18, v25);
			break 'b3;
		} else {
			(v28, v29) = (v6, splat(v9 as u32));
			break 'b3;
		}
	}
	'b8: {
		v30 = bic_r(v0, v28);
		v31 = any(&v30);
		if v31 {
			'b9: {
				v33 = lda_u32(v14, v30);
				v35 = ceq_r(v33, splat(1u32 as u32));
				v36 = and_r(v30, v35);
				v37 = any(&v36);
				if v37 {
					v43 = lda_u32(add64(a2, splat64(32u64 as u64)), v36);
					v47 = lda_u32_o(add64(a1, cat_w(add_r(v43, splat(16u32 as u32)), R([vdupq_n_u32(0); 2]))), v36);
					v48 = R(core::array::from_fn(|r| vpopcntq_u32(v47.0[r])));
					v49 = bsl_r(v36, v48, v29);
					v50 = orr_r(v28, v36);
					(v53, v54) = (v50, v49);
					break 'b9;
				} else {
					(v53, v54) = (v28, v29);
					break 'b9;
				}
			}
			v55 = bic_r(v30, v53);
			v56 = any(&v55);
			if v56 {
				v59 = lda_u32(add64(a2, splat64(32u64 as u64)), v55);
				v63 = lda_u32_o(add64(a1, cat_w(add_r(v59, splat(12u32 as u32)), R([vdupq_n_u32(0); 2]))), v55);
				v65 = bsl_r(v55, add_r(v63, splat(1u32 as u32)), v54);
				v40 = v65;
				break 'b8;
			} else {
				v40 = v54;
				break 'b8;
			}
		} else {
			v40 = v29;
			break 'b8;
		}
	}
	return v40;
}

/// `square_map`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18102139831d2087(cx: Cx) {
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
	i07ef298fc4390f63(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `clif_rel_group_row`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i184abddaef3631ac(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v12: u32;
	let mut v15: u32;
	let mut v17: u32;
	let mut v19: u32;
	let mut v21: u32;
	let mut v24: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: u32;
	let mut v38: u32;
	v3 = k;
	v12 = a1.wrapping_add(112u32);
	v15 = (((a0.wrapping_add(((v12 as u64))) as u64)) as *const u32).read_unaligned();
	v17 = (((v15 as i32)) as u32);
	v19 = (v12 & ((18446744073709551608u64 as u32)));
	v21 = v19.wrapping_add(v17.wrapping_mul(8u32));
	v24 = v21.wrapping_add(a2.wrapping_mul(120u32)).wrapping_add(40u32);
	v27 = (((a0.wrapping_add(((v24 as u64))) as u64)) as *const u32).read_unaligned();
	v29 = (((v27 as i32)) as u32);
	v31 = (v24 & ((18446744073709551612u64 as u32)));
	v33 = v31.wrapping_add(v29.wrapping_mul(4u32));
	v38 = (((a0.wrapping_add(((v33.wrapping_add(a3.wrapping_mul(4u32)) as u64))) as u64)) as *const u32).read_unaligned();
	return v38;
}

/// `ch_next_step`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i184b6e44eadfc7bc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<4>, a2: R<4>, a3: bool, a4: i64, a5: i64) -> R<2> {
	let mut v2: R<2>;
	let mut v14: u32;
	let mut v40: R<2>;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v20: u64;
	let mut v22: u64;
	let mut v25: R<4>;
	let mut v27: R<4>;
	let mut v29: R<4>;
	let mut v31: R<4>;
	let mut v33: R<4>;
	let mut v35: R<4>;
	let mut v38: R<2>;
	let mut v42: R<2>;
	let mut v43: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<4>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v51: R<2>;
	let mut v52: bool;
	let mut v55: R<4>;
	let mut v56: R<4>;
	let mut v57: bool;
	let mut v60: R<2>;
	let mut v61: R<2>;
	let mut v66: R<2>;
	let mut v69: R<2>;
	let mut v70: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v73: bool;
	let mut v75: R<2>;
	let mut v76: R<2>;
	let mut v77: R<2>;
	let mut v78: bool;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: R<2>;
	let mut v96: R<2>;
	let mut v97: R<4>;
	let mut v98: R<4>;
	let mut v100: R<2>;
	'b3: {
		v2 = k;
		v14 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		if ((v14 == 4294967295u32)) {
			v40 = splat(4294967295u32 as u32);
			break 'b3;
		} else {
			v18 = fla((fp as u64).wrapping_add(8960), 376);
			v19 = fla((fp as u64).wrapping_add(41216), 376);
			v20 = (fp as u64).wrapping_add(53248);
			i175e58e74df58048(cx, fp.wrapping_add(77824), v2, a0, v14);
			v22 = (fp as u64).wrapping_add(95744);
			core::ptr::copy((v22 as u64) as *const u8, (v20 as u64) as *mut u8, 376);
			cpy(at((fp as u64).wrapping_add(41216), iota(0), 376), [(v20 as u64); 8], &v2, 376);
			v25 = fla((fp as u64).wrapping_add(41520), 376);
			stj_u32(v2, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(41520)).wrapping_add(j as u64 * 376)) as *mut u8);
			v27 = fla((fp as u64).wrapping_add(41496), 376);
			stj_u64(v2, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(41496)).wrapping_add(j as u64 * 376)) as *mut u8);
			v29 = fla((fp as u64).wrapping_add(41480), 376);
			stj_u64(v2, a1, |j| (((fp as u64).wrapping_add(41480)).wrapping_add(j as u64 * 376)) as *mut u8);
			v31 = fla((fp as u64).wrapping_add(41488), 376);
			stj_u64(v2, a2, |j| (((fp as u64).wrapping_add(41488)).wrapping_add(j as u64 * 376)) as *mut u8);
			v33 = fla((fp as u64).wrapping_add(65536), 376);
			cpyb((fp as u64).wrapping_add(65536), (fp as u64).wrapping_add(41216), &v2, 376);
			v35 = fla((fp as u64).wrapping_add(20992), 376);
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(65536), &v2, 376);
			cpyb((fp as u64).wrapping_add(8960), (fp as u64).wrapping_add(20992), &v2, 376);
			v38 = ie992af5b148089a0(cx, fp.wrapping_add(34304), v2, v18);
			(v42, v43, v44, v45, v46) = (v2, v38, splat(4294967295u32 as u32), splat64((0i64 as i64) as u64), splat64((0i64 as i64) as u64));
			'l4: loop {
				v47 = any(&v42);
				if v47 {
					v50 = cne_r(v43, splat(4294967295u32 as u32));
					v51 = and_r(v42, v50);
					v52 = any(&v51);
					if v52 {
						'b11: {
							v55 = ifbc6126f5f295dec(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(2u32 as u32));
							v56 = ifbc6126f5f295dec(cx, fp.wrapping_add(34304), v51, a0, splat(v14 as u32), v43, splat(3u32 as u32));
							v57 = (!a3);
							if v57 {
								v60 = lt64s(splat64(a4 as u64), v55);
								v61 = eq64(splat64(a4 as u64), v55);
								v66 = bsl_r(v51, ceq_r(orr_r(v60, and_r(v61, lt64s(splat64(a5 as u64), v56))), R([vdupq_n_u32(0); 2])), splat(if v57 { u32::MAX } else { 0 }));
								v69 = v66;
								break 'b11;
							} else {
								v69 = splat(if v57 { u32::MAX } else { 0 });
								break 'b11;
							}
						}
						'b16: {
							v70 = v69;
							v71 = and_r(v51, v70);
							v72 = bic_r(v51, v71);
							v73 = any(&v72);
							if v73 {
								'b17: {
									v75 = ceq_r(v44, splat(4294967295u32 as u32));
									v76 = v75;
									v77 = bic_r(v72, v76);
									v78 = any(&v77);
									if v78 {
										v85 = lt64s(v55, v45);
										v86 = eq64(v55, v45);
										v90 = bsl_r(v77, orr_r(v85, and_r(v86, lt64s(v56, v46))), v75);
										v93 = v90;
										break 'b17;
									} else {
										v93 = v75;
										break 'b17;
									}
								}
								v94 = v93;
								v95 = and_r(v72, v94);
								v96 = bsl_r(v95, v43, v44);
								v97 = bsl_w(v95, v55, v45);
								v98 = bsl_w(v95, v56, v46);
								(v81, v82, v83) = (v96, v97, v98);
								break 'b16;
							} else {
								(v81, v82, v83) = (v44, v45, v46);
								break 'b16;
							}
						}
						if v52 {
							v100 = ie992af5b148089a0(cx, fp.wrapping_add(34304), v51, v18);
							(v42, v43, v44, v45, v46) = (v51, v100, v81, v82, v83);
							continue 'l4;
						} else {
							v40 = v81;
							break 'b3;
						}
					} else {
						v40 = v44;
						break 'b3;
					}
				} else {
					v40 = v44;
					break 'b3;
				}
			}
		}
	}
	return v40;
}

/// `wave_retract_clear`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18545920ff5a4c7f(cx: Cx) {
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
	i9f818b9b6aa28f5d(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ix_less`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1877683cbddf151b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<2>, a2: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v18: R<4>;
	let mut v19: R<2>;
	let mut v20: R<2>;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v27: R<2>;
	let mut v28: bool;
	let mut v30: R<4>;
	let mut v31: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v38: R<2>;
	let mut v41: R<4>;
	let mut v42: R<2>;
	let mut v44: R<2>;
	let mut v45: R<4>;
	let mut v46: R<2>;
	let mut v48: R<4>;
	let mut v49: R<2>;
	let mut v51: R<4>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v56: R<2>;
	let mut v61: R<2>;
	let mut v62: R<2>;
	let mut v65: R<2>;
	let mut v66: R<2>;
	let mut v67: R<2>;
	let mut v68: bool;
	let mut v71: R<2>;
	let mut v73: R<2>;
	let mut v74: R<2>;
	let mut v75: bool;
	let mut v79: R<2>;
	let mut v81: R<2>;
	let mut v82: R<4>;
	let mut v83: R<4>;
	let mut v87: R<2>;
	let mut v95: R<2>;
	let mut v96: u32;
	let mut v97: R<2>;
	let mut v98: R<2>;
	let mut v90: R<2>;
	let mut v91: R<2>;
	let mut v99: bool;
	let mut v92: R<2>;
	let mut v93: bool;
	let mut v109: R<2>;
	let mut v110: R<2>;
	let mut v111: bool;
	let mut v101: R<2>;
	let mut v102: R<2>;
	let mut v143: R<4>;
	let mut v144: R<4>;
	let mut v145: R<2>;
	let mut v150: R<4>;
	let mut v151: R<2>;
	let mut v152: R<4>;
	let mut v153: R<2>;
	let mut v154: R<2>;
	let mut v155: R<4>;
	let mut v156: R<2>;
	let mut v161: R<4>;
	let mut v162: R<2>;
	let mut v163: R<2>;
	let mut v164: R<2>;
	let mut v166: R<2>;
	let mut v167: R<2>;
	let mut v169: R<2>;
	let mut v170: R<2>;
	let mut v171: R<2>;
	let mut v173: R<2>;
	let mut v114: R<4>;
	let mut v117: R<4>;
	let mut v121: R<2>;
	let mut v122: R<2>;
	let mut v123: R<4>;
	let mut v124: R<2>;
	let mut v126: R<4>;
	let mut v127: R<2>;
	let mut v129: R<4>;
	let mut v131: R<2>;
	let mut v132: R<2>;
	let mut v134: R<2>;
	let mut v135: R<2>;
	let mut v136: R<2>;
	let mut v137: bool;
	let mut v103: R<2>;
	let mut v105: R<2>;
	let mut v106: R<2>;
	let mut v140: u32;
	'b5: {
		v0 = k;
		v18 = add64(a0, splat64(20u64 as u64));
		v19 = lda_u32(v18, v0);
		v20 = bsl_r(v0, { let w0 = words2(a1); let w1 = words2(v19); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v21 = lda_u32(v18, v0);
		v22 = bsl_r(v0, { let w0 = words2(a2); let w1 = words2(v21); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2]));
		v24 = cne_r(v20, v22);
		v25 = and_r(v0, v24);
		v26 = clt_r(v20, v22);
		v27 = bic_r(v0, v25);
		v28 = any(&v27);
		if v28 {
			'b6: {
				v30 = add64(a0, splat64(32u64 as u64));
				v31 = lda_u32(v30, v27);
				v33 = cge_r(v20, v31);
				v34 = and_r(v27, v33);
				v35 = any(&v34);
				if v35 {
					v41 = lda_u64(add64(a0, splat64(256u64 as u64)), v34);
					v42 = lda_u32(v30, v34);
					v44 = i9ad522aaee75f25e(cx, fp.wrapping_add(12288), v34, v41, sub_r(v20, v42));
					v45 = add64(a0, splat64(40u64 as u64));
					v46 = lda_u32(v18, v34);
					v48 = i773cc761e5a0cbbf(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words2(a1); let w1 = words2(v46); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v49 = lda_u32(v18, v34);
					v51 = i773cc761e5a0cbbf(cx, fp.wrapping_add(12288), v34, v45, bsl_r(v34, { let w0 = words2(a2); let w1 = words2(v49); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v44);
					v53 = ne64(v48, v51);
					v54 = bic_r(v34, v53);
					v56 = and_r(lt64s(v48, v51), splat(1));
					v61 = bsl_r(v34, cne_r(bsl_r(v54, and_r(clt_r(a1, a2), splat(1)), v56), R([vdupq_n_u32(0); 2])), v26);
					v62 = orr_r(v25, v34);
					(v65, v66) = (v62, v61);
					break 'b6;
				} else {
					(v65, v66) = (v25, v26);
					break 'b6;
				}
			}
			v67 = bic_r(v27, v65);
			v68 = any(&v67);
			if v68 {
				'b12: {
					v71 = lda_u32(add64(a0, splat64(28u64 as u64)), v67);
					v73 = cge_r(v20, v71);
					v74 = and_r(v67, v73);
					v75 = any(&v74);
					if v75 {
						v79 = lda_u32(add64(a0, splat64(36u64 as u64)), v74);
						v81 = add_r(v79, mul_r(v20, splat(120u32 as u32)));
						v82 = add64(a0, splat64(8u64 as u64));
						v83 = lda_u64(v82, v74);
						v87 = lda_u32_o(add64(v83, cat_w(add_r(v81, splat(0u32 as u32)), R([vdupq_n_u32(0); 2]))), v74);
						(v95, v96, v97, v98) = (v74, 0u32, v66, v65);
						'l11: loop {
							'b19: {
								v99 = any(&v95);
								if v99 {
									v109 = clt_r(splat(v96 as u32), v87);
									v110 = and_r(v95, v109);
									v111 = any(&v110);
									if v111 {
										v114 = lda_u64(v82, v110);
										v117 = add64(add64(v114, cat_w(v81, R([vdupq_n_u32(0); 2]))), splat64(8u64 as u64));
										v121 = lda_u16(add64(v117, splat64(((2u32.wrapping_mul(v96) as u64)) as u64)), v110);
										v122 = v121;
										v123 = add64(a0, splat64(40u64 as u64));
										v124 = lda_u32(v18, v110);
										v126 = i773cc761e5a0cbbf(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words2(a1); let w1 = words2(v124); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v127 = lda_u32(v18, v110);
										v129 = i773cc761e5a0cbbf(cx, fp.wrapping_add(12288), v110, v123, bsl_r(v110, { let w0 = words2(a2); let w1 = words2(v127); regs2(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 2])), v122);
										v131 = ne64(v126, v129);
										v132 = and_r(v110, v131);
										v134 = bsl_r(v132, lt64s(v126, v129), v97);
										v135 = orr_r(v98, v132);
										v136 = bic_r(v110, v135);
										v137 = any(&v136);
										if v137 {
											v140 = v96.wrapping_add(1u32);
											(v95, v96, v97, v98) = (v136, v140, v134, v135);
											continue 'l11;
										} else {
											(v101, v102) = (v135, v134);
											break 'b19;
										}
									} else {
										(v101, v102) = (v98, v97);
										break 'b19;
									}
								} else {
									(v101, v102) = (v98, v97);
									break 'b19;
								}
							}
							v103 = bic_r(v74, v101);
							v105 = bsl_r(v103, clt_r(a1, a2), v102);
							v106 = orr_r(v101, v103);
							(v90, v91) = (v106, v105);
							break 'b12;
						}
					} else {
						(v90, v91) = (v65, v66);
						break 'b12;
					}
				}
				v92 = bic_r(v67, v90);
				v93 = any(&v92);
				if v93 {
					v143 = lda_u64(a0, v92);
					v144 = add64(a0, splat64(16u64 as u64));
					v145 = lda_u32(v144, v92);
					v150 = lda_u64_o(add64(v143, cat_w(add_r(v145, mul_r(splat(8u32 as u32), a1)), R([vdupq_n_u32(0); 2]))), v92);
					v151 = lo::<2, 4>(v150);
					v152 = add64(a0, splat64(24u64 as u64));
					v153 = lda_u32(v152, v92);
					v154 = and_r(v151, v153);
					v155 = lda_u64(a0, v92);
					v156 = lda_u32(v144, v92);
					v161 = lda_u64_o(add64(v155, cat_w(add_r(v156, mul_r(splat(8u32 as u32), a2)), R([vdupq_n_u32(0); 2]))), v92);
					v162 = lo::<2, 4>(v161);
					v163 = lda_u32(v152, v92);
					v164 = and_r(v162, v163);
					v166 = cne_r(v154, v164);
					v167 = and_r(v92, v166);
					v169 = bsl_r(v167, clt_r(v154, v164), v91);
					v170 = orr_r(v90, v167);
					v171 = bic_r(v92, v170);
					v173 = bsl_r(v171, clt_r(a1, a2), v169);
					v38 = v173;
					break 'b5;
				} else {
					v38 = v91;
					break 'b5;
				}
			} else {
				v38 = v66;
				break 'b5;
			}
		} else {
			v38 = v26;
			break 'b5;
		}
	}
	return v38;
}

/// `clif_col_at`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18aae3260ef19d16(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32, a2: u32, a3: u32) -> u32 {
	let mut v3: R<2>;
	let mut v18: u32;
	let mut v19: u64;
	let mut v21: u64;
	let mut v24: u64;
	let mut v26: u32;
	let mut v32: u64;
	let mut v33: u32;
	let mut v35: u32;
	let mut v36: u32;
	let mut v39: u32;
	let mut v41: u32;
	let mut v45: u32;
	let mut v48: u32;
	let mut v50: u32;
	let mut v52: u32;
	let mut v58: u32;
	let mut v59: u32;
	'b3: {
		v3 = k;
		v18 = (((a0.wrapping_add(((a1 as u64))) as u64)) as *const u32).read_unaligned();
		v19 = (a3 as u64);
		v21 = (((a2 & 63u32)) as u64);
		v24 = (v19.wrapping_shr(v21 as u32).wrapping_add(1u64).leading_zeros() as u64);
		v26 = 63u32.wrapping_sub(((v24 as u32)));
		v32 = v19.wrapping_sub(1u64.wrapping_shl(((((v26 & 63u32)) as u64)) as u32).wrapping_add(18446744073709551615u64).wrapping_shl(v21 as u32));
		v33 = a2.wrapping_add(v26);
		v35 = v33.wrapping_add(((18446744073709551614u64 as u32)));
		v36 = (v35 & 63u32);
		v39 = (v32.wrapping_shr(((v36 as u64)) as u32) as u32);
		v41 = v26.wrapping_shl(2u32 as u32).wrapping_add(v39);
		if ((v36 < 32u32)) {
			v45 = 1u32.wrapping_shl(((v35 & 31u32)) as u32);
			v48 = v45;
			break 'b3;
		} else {
			v48 = 0u32;
			break 'b3;
		}
	}
	v50 = v48.wrapping_add(((18446744073709551615u64 as u32)));
	v52 = (((v32 as u32)) & v50);
	v58 = (((a0.wrapping_add(((a1.wrapping_add(v41.wrapping_shl(3u32 as u32)).wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
	v59 = a1.wrapping_add(v58);
	return v59.wrapping_add(v52.wrapping_mul(v18));
}

/// `chains_scan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18b4ad261ab9a4f4(cx: Cx) {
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
	i3684811615d7358f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `by_cols`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18c8714d0c39ae8e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: R<2>, a2: R<2>) -> R<2> {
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
		v10 = (fp as u64).wrapping_add(0);
		core::ptr::copy((a0 as u64) as *const u8, (v10 as u64) as *mut u8, 104);
		v12 = (fp as u64).wrapping_add(96);
		v13 = (((v12 as u64)) as *const u32).read_unaligned();
		if ((0u32 < v13)) {
			(v16, v17, v18, v19) = (v0, 0u32, splat(if v9 { u32::MAX } else { 0 }), v5);
			'l3: loop {
				v20 = v10.wrapping_add(80u64);
				v23 = v20.wrapping_add((((v17 as u64)).wrapping_mul(4u64)));
				v24 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v25 = i534f13e99c059cde(cx, fp.wrapping_add(5120), v16, v10, a1, v24);
				v26 = (((base_on(&v16, (v23 as u64)) as u64)) as *const u32).read_unaligned();
				v27 = i534f13e99c059cde(cx, fp.wrapping_add(5120), v16, v10, a2, v26);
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

/// `wv_map_set`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i18d667e2ff079dee(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<4>, a3: R<4>, a4: R<2>, a5: R<4>, a6: R<2>, a7: R<2>, a8: R<2>) {
	let mut v2: R<2>;
	let mut v15: R<2>;
	let mut v21: R<4>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v29: u32;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<2>;
	let mut v37: bool;
	let mut v40: R<4>;
	let mut v43: R<4>;
	let mut v44: R<2>;
	let mut v45: R<2>;
	let mut v46: R<2>;
	let mut v47: bool;
	let mut v50: R<2>;
	let mut v53: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: bool;
	let mut v59: R<2>;
	let mut v62: R<2>;
	let mut v63: R<2>;
	let mut v66: R<2>;
	let mut v60: bool;
	let mut v67: R<2>;
	let mut v68: R<2>;
	let mut v69: bool;
	let mut v75: R<2>;
	let mut v77: R<2>;
	let mut v78: R<2>;
	let mut v79: R<2>;
	let mut v80: R<2>;
	let mut v82: R<2>;
	let mut v83: R<2>;
	let mut v84: R<2>;
	let mut v87: R<2>;
	let mut v88: R<2>;
	let mut v71: R<2>;
	let mut v72: R<2>;
	let mut v89: R<2>;
	let mut v90: R<2>;
	let mut v93: R<2>;
	let mut v94: R<2>;
	let mut v95: bool;
	let mut v97: u32;
	v2 = k;
	v15 = R([vdupq_n_u32(0); 2]);
	v21 = lda_u64_o(add64(a2, splat64(8u64 as u64)), v2);
	v23 = lda_u32_o(add64(v21, splat64(360u64 as u64)), v2);
	v24 = sub_r(v23, splat(1u32 as u32));
	v25 = i935fb2fa552c6225(cx, fp.wrapping_add(11264), v2, a4, a5, a6);
	v26 = and_r(v25, v24);
	(v28, v29, v30, v31) = (v2, 0u32, v26, v15);
	'l1: loop {
		v32 = any(&v28);
		if v32 {
			v35 = cle_r(splat(v29 as u32), v24);
			v36 = and_r(v28, v35);
			v37 = any(&v36);
			if v37 {
				'b10: {
					v40 = add64(a3, splat64(328u64 as u64));
					v43 = add64(v40, cat_w(mul_r(splat(4u32 as u32), v30), R([vdupq_n_u32(0); 2])));
					v44 = a7;
					v45 = and_r(v36, v44);
					v46 = bic_r(v36, v44);
					v47 = any(&v45);
					if v47 {
						'b11: {
							v50 = { let a = l64(v43); let xs = [0; 8]; let ys = [0; 8]; let b = bits(&v45); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).load(Relaxed) as _; } } regs2(o) };
							v53 = ceq_r(and_r(R(core::array::from_fn(|r| vshlq_u32(v50.0[r], vdupq_n_s32(-(((28u32 as u32) % 32) as i32))))), splat(7u32 as u32)), a4);
							v54 = v53;
							v55 = and_r(v45, v54);
							v56 = any(&v55);
							if v56 {
								v62 = i31d2b2a006f56894(cx, fp.wrapping_add(11264), v55, a0, a1, a2, a4, v50, a5, a6);
								v63 = bsl_r(v55, v62, v53);
								v66 = v63;
								break 'b11;
							} else {
								v66 = v53;
								break 'b11;
							}
						}
						v67 = v66;
						v68 = and_r(v45, v67);
						v69 = any(&v68);
						if v69 {
							{ let a = l64(v43); let xs = words2(a8); let ys = [0; 8]; let b = bits(&v68); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = AtomicU32::from_ptr(a[j] as *mut u32).swap((xs[j] as u32), Relaxed) as _; } } regs2(o) };
							v72 = orr_r(v31, v68);
							v59 = v72;
							break 'b10;
						} else {
							v59 = v31;
							break 'b10;
						}
					} else {
						v59 = v31;
						break 'b10;
					}
				}
				'b16: {
					v60 = any(&v46);
					if v60 {
						v75 = { let a = l64(v43); let xs = words2(splat(0u32 as u32)); let ys = words2(a8); let b = bits(&v46); let mut o = [0; 8]; for j in 0..8 { if b >> j & 1 != 0 { o[j] = match AtomicU32::from_ptr(a[j] as *mut u32).compare_exchange((xs[j] as u32), (ys[j] as u32), Relaxed, Relaxed) { Ok(o) | Err(o) => o } as _; } } regs2(o) };
						v77 = ceq_r(v75, splat(4294967295u32 as u32));
						v78 = and_r(v46, v77);
						v79 = bic_r(v46, v78);
						v80 = bic_r(v79, v59);
						v82 = ceq_r(v75, splat(0u32 as u32));
						v83 = and_r(v80, v82);
						v84 = orr_r(v59, v83);
						(v87, v88) = (v78, v84);
						break 'b16;
					} else {
						(v87, v88) = (v15, v59);
						break 'b16;
					}
				}
				v89 = bic_r(v36, v87);
				v90 = bic_r(v89, v88);
				v93 = bsl_r(v90, and_r(add_r(v30, splat(1u32 as u32)), v24), v30);
				v94 = bic_r(v36, v88);
				v95 = any(&v94);
				if v95 {
					v97 = v29.wrapping_add(1u32);
					(v28, v29, v30, v31) = (v94, v97, v93, v88);
					continue 'l1;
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

/// `ch_in_part`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1925cf1e1f45b71e(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u32, a3: u32, a4: R<2>) -> R<2> {
	let mut v4: R<2>;
	let mut v17: u32;
	let mut v18: R<4>;
	let mut v19: R<4>;
	let mut v22: R<2>;
	let mut v26: R<2>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v34: R<2>;
	let mut v35: bool;
	let mut v37: R<2>;
	let mut v38: R<2>;
	let mut v39: R<2>;
	let mut v40: bool;
	let mut v45: u64;
	let mut v50: R<2>;
	let mut v56: u32;
	let mut v60: R<2>;
	'b3: {
		v4 = k;
		v17 = (((a0.wrapping_add(180u64) as u64)) as *const u32).read_unaligned();
		v18 = i544d88d7863fb3a1(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 2u32);
		v19 = i544d88d7863fb3a1(cx, fp.wrapping_add(16896), v4, a0, v17, a4, 3u32);
		if ((a2 == 0u32)) {
			v22 = lt64s(v19, splat64((0i64 as i64) as u64));
			v26 = v22;
			break 'b3;
		} else {
			if ((a2 == 1u32)) {
				v28 = lt64s(v19, splat64((0i64 as i64) as u64));
				v30 = and_r(v28, ge64s(v18, splat64((0i64 as i64) as u64)));
				v32 = and_r(v30, lt64s(v18, splat64((64i64 as i64) as u64)));
				v33 = v32;
				v34 = and_r(v4, v33);
				v35 = any(&v34);
				if v35 {
					v45 = (((a1.wrapping_add(((a3.wrapping_add(24u32) as u64))) as u64)) as *const u64).read_unaligned();
					v50 = bsl_r(v34, ne64(and_r(shrv64(splat64(v45 as u64), and_r(lo::<2, 4>(v18), splat(63))), splat64(1u64 as u64)), splat64(0u64 as u64)), v32);
					v26 = v50;
					break 'b3;
				} else {
					v26 = v32;
					break 'b3;
				}
			} else {
				v37 = ge64s(v19, splat64((0i64 as i64) as u64));
				v38 = v37;
				v39 = and_r(v4, v38);
				v40 = any(&v39);
				if v40 {
					v56 = (((a1.wrapping_add(((a3.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
					v60 = bsl_r(v39, eq64(v18, splat64(((((v56 as i32)) as i64)) as u64)), v37);
					v26 = v60;
					break 'b3;
				} else {
					v26 = v37;
					break 'b3;
				}
			}
		}
	}
	return v26;
}

/// `merge_ranks`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1951d36e56fe9f4b(cx: Cx) {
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
	idb92df7f11b6ddf5(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `merge_passes`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i19842989c62a549f(cx: Cx) {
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
	ie12c5eed01cb5aaf(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i19aa0e4c17cc3b7d(cx: Cx) {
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
	i4a066ba2350c28a6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `order_seal`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i19f1e7c5eee77824(cx: Cx) {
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
	i54059924b8c904ee(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `chains_measure`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a3855da39bac912(cx: Cx) {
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
	i4ab1e80ad6208ba6(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_filter_write`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a729bfbef111058(cx: Cx) {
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
	i3be8713a9459b7b4(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `delta_guard`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1a77e86b9f084cb8(cx: Cx) {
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
	let mut v27: u32;
	let mut v33: u32;
	let mut v37: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v61: R<2>;
	let mut v51: u32;
	let mut v56: u32;
	'b5: {
		v1 = R([vdupq_n_u32(u32::MAX); 2]);
		v2 = (*cx.argv.add(0) as *const u64).read_unaligned();
		v3 = (*cx.argv.add(1) as u64);
		v4 = (*cx.argv.add(2) as *const u64).read_unaligned();
		v5 = (*cx.argv.add(3) as *const u64).read_unaligned();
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
		v27 = (*cx.argv.add(25) as *const u32).read_unaligned();
		if ((v26 != 0)) {
			v33 = (if (0u32 as usize) < 3 { cx.l.group[(0u32 as usize)] } else { 0 }) as u32;
			v37 = (((v26.wrapping_add((((v27 as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v33 >= v37)) {
				return;
			} else {
				v42 = (if (1u32 as usize) < 3 { cx.l.group[(1u32 as usize)] } else { 0 }) as u32;
				v47 = (((v26.wrapping_add((((v27.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
				if ((v42 >= v47)) {
					return;
				} else {
					v51 = (if (2u32 as usize) < 3 { cx.l.group[(2u32 as usize)] } else { 0 }) as u32;
					v56 = (((v26.wrapping_add((((v27.wrapping_add(2u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					if ((v51 >= v56)) {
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
	v61 = iota(cx.lid0.wrapping_add(cx.l.group[0].wrapping_mul(cx.l.block[0])));
	ie40e7907e922cf10(cx, fp.wrapping_add(8192), v1, v61);
	return;
}

/// `ic_data`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1ad73666598345c5(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>) -> R<4> {
	let mut v3: R<2>;
	let mut v6: u64;
	let mut v8: R<2>;
	let mut v9: R<2>;
	let mut v10: bool;
	let mut v14: i64;
	let mut v16: R<2>;
	let mut v22: R<4>;
	let mut v26: R<4>;
	let mut v24: u64;
	'b3: {
		v3 = k;
		v6 = (l64(a0)[first(&v3) & 7] as u64);
		v8 = eq64(a0, splat64(v6 as u64));
		v9 = bic_r(v3, v8);
		v10 = any(&v9);
		if v10 {
			v14 = (((48u32 & ((!7u32)))) as i64);
			v16 = lda_u32_o(add64(a0, splat64(48u64 as u64)), v3);
			v22 = add64(a0, cat_w((lo::<2, 4>(add64(splat64(v14 as u64), mul64(sx64(v16), splat64((8i64 as i64) as u64))))), R([vdupq_n_u32(0); 2])));
			v26 = v22;
			break 'b3;
		} else {
			v24 = i15cd18e2f38668d2(cx, fp.wrapping_add(0), v3, v6);
			v26 = splat64(v24 as u64);
			break 'b3;
		}
	}
	return v26;
}

/// `sk_register`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b1a43db55a54be8(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u32) -> u8 {
	let mut v1: R<2>;
	let mut v5: R<2>;
	let mut v10: u8;
	let mut v12: u32;
	let mut v13: R<2>;
	let mut v14: u8;
	let mut v15: u64;
	let mut v22: u32;
	let mut v27: u8;
	let mut v28: R<2>;
	let mut v31: R<2>;
	let mut v32: u8;
	let mut v33: R<2>;
	let mut v34: bool;
	let mut v36: u32;
	v1 = k;
	v5 = R([vdupq_n_u32(0); 2]);
	v10 = 0u8;
	(v12, v13, v14) = (32u32, v5, v10);
	'l1: loop {
		'b4: {
			v15 = a0.wrapping_add(51536u64);
			v22 = (((v15.wrapping_add((((a1.wrapping_mul(32u32).wrapping_add(v12).wrapping_sub(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			if ((v22 > 0u32)) {
				v27 = (v12 as u8);
				v28 = orr_r(v13, v1);
				(v31, v32) = (v28, v27);
				break 'b4;
			} else {
				(v31, v32) = (v13, v14);
				break 'b4;
			}
		}
		'b9: {
			v33 = bic_r(v1, v31);
			v34 = any(&v33);
			if v34 {
				v36 = v12.wrapping_sub(1u32);
				if v34 {
					if ((v36 > 0u32)) {
						(v12, v13, v14) = (v36, v31, v32);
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
		return (if any(&v33) { 0u8 } else { v32 });
	}
}

/// `house_hash_inner`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b2175e8ddd442f9(cx: &Cx, fp: *mut u8, k: R<2>, a27: u32, a28: R<2>) {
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
	let mut v62: u32;
	let mut v64: u32;
	let mut v65: u32;
	let mut v66: u64;
	let mut v67: u64;
	let mut v69: u64;
	let mut v72: u32;
	let mut v76: u32;
	let mut v80: u64;
	let mut v83: u64;
	let mut v89: u64;
	let mut v90: u64;
	let mut v91: u64;
	let mut v93: u32;
	let mut v94: bool;
	let mut v101: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v106: R<2>;
	let mut v111: u32;
	let mut v113: R<2>;
	let mut v114: R<2>;
	let mut v115: R<2>;
	let mut v116: bool;
	let mut v118: u64;
	let mut v121: u32;
	let mut v122: u64;
	let mut v123: u64;
	let mut v125: u64;
	let mut v127: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v137: R<2>;
	let mut v138: R<2>;
	let mut v139: R<2>;
	let mut v140: R<2>;
	let mut v141: bool;
	let mut v143: R<4>;
	let mut v145: R<4>;
	let mut v146: R<4>;
	let mut v147: R<2>;
	let mut v148: R<4>;
	let mut v149: R<2>;
	let mut v150: R<4>;
	let mut v235: u64;
	let mut v153: R<4>;
	let mut v155: R<4>;
	let mut v157: R<4>;
	let mut v159: R<4>;
	let mut v161: R<4>;
	let mut v163: R<4>;
	let mut v165: R<4>;
	let mut v169: R<2>;
	let mut v172: R<2>;
	let mut v173: u32;
	let mut v174: bool;
	let mut v181: R<2>;
	let mut v182: R<2>;
	let mut v183: bool;
	let mut v187: R<2>;
	let mut v188: bool;
	let mut v177: u32;
	let mut v178: u64;
	let mut v191: u32;
	let mut v194: u32;
	let mut v199: u32;
	let mut v201: R<2>;
	let mut v202: u32;
	let mut v204: R<2>;
	let mut v206: R<4>;
	let mut v208: u64;
	let mut v237: u64;
	let mut v210: R<2>;
	let mut v212: u32;
	let mut v219: u32;
	let mut v227: u32;
	v7 = k;
	v62 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v64 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v65 = (((a3 as u64)) as *const u32).read_unaligned();
	v66 = (fp as u64).wrapping_add(7936);
	v67 = (fp as u64).wrapping_add(13568);
	i10479d4debb85a5b(cx, fp.wrapping_add(23552), v7);
	v69 = (fp as u64).wrapping_add(40448);
	core::ptr::copy((v69 as u64) as *const u8, (v67 as u64) as *mut u8, 176);
	core::ptr::copy((v67 as u64) as *const u8, (v66 as u64) as *mut u8, 176);
	v72 = ia215259217eebe44(cx, fp.wrapping_add(23552), v7, a27);
	if ((v72 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v76 = i6506bd37c82c5674(cx, fp.wrapping_add(23552), v7, v72);
			v80 = a1.wrapping_add((((v72.wrapping_mul(v62) as u64)).wrapping_mul(4u64)));
			v83 = a2.wrapping_add(((v72.wrapping_mul(v64) as u64)));
			v89 = ((v72.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v90 = a4.wrapping_add(v89);
			v91 = a5.wrapping_add(v89);
			v93 = (((v91.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v94 = (v93 != 0u32);
			if v94 {
				v101 = v94;
				break 'b5;
			} else {
				v98 = (((v91.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v99 = (v98 != 0u32);
				v101 = v99;
				break 'b5;
			}
		}
		if v101 {
			return ;
		} else {
			v106 = add_r(splat(a27.wrapping_sub(v76).wrapping_mul(8u32) as u32), a28);
			v111 = (((v90.wrapping_add((((0u32.wrapping_add(v65) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v113 = cge_r(v106, splat(v111 as u32));
			v114 = and_r(v7, v113);
			v115 = bic_r(v7, v114);
			v116 = any(&v115);
			if v116 {
				'b12: {
					v118 = (fp as u64).wrapping_add(23808);
					core::ptr::copy((v66 as u64) as *const u8, (v118 as u64) as *mut u8, 176);
					v121 = (((v80.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v122 = if4d177b29973b08b(cx, fp.wrapping_add(30208), v115, v118, v121);
					v123 = (((v83 as u64)) as *const u64).read_unaligned();
					v125 = v122.wrapping_add(((v123 as u64)));
					v127 = (((v125.wrapping_add(336u64) as u64)) as *const u32).read_unaligned();
					v129 = (((v125.wrapping_add(332u64) as u64)) as *const u32).read_unaligned();
					if ((v127 < v129)) {
						v135 = v127;
						break 'b12;
					} else {
						v135 = v129;
						break 'b12;
					}
				}
				v137 = cge_r(v106, splat(v135 as u32));
				v138 = and_r(v115, v137);
				v139 = orr_r(v114, v138);
				v140 = bic_r(v115, v139);
				v141 = any(&v140);
				if v141 {
					v143 = i16ac204cdd657e7e(cx, fp.wrapping_add(23552), v140, v125, v106, 0u32);
					v145 = i936ffcc34030fcc5(cx, fp.wrapping_add(23552), v140, v66, (lo::<2, 4>(v143)));
					v146 = i16ac204cdd657e7e(cx, fp.wrapping_add(23552), v140, v125, v106, 1u32);
					v147 = lo::<2, 4>(v146);
					v148 = i16ac204cdd657e7e(cx, fp.wrapping_add(23552), v140, v125, v106, 2u32);
					v149 = lo::<2, 4>(v148);
					v150 = fla((fp as u64).wrapping_add(20992), 4);
					v235 = (fp as u64).wrapping_add(20992);
					zrow((fp as u64).wrapping_add(20992), &v140, 32);
					{ let v = splat(1779033703u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(20992)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v153 = fla((fp as u64).wrapping_add(21120), 4);
					{ let v = splat(3144134277u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21120)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v155 = fla((fp as u64).wrapping_add(21248), 4);
					{ let v = splat(1013904242u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21248)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v157 = fla((fp as u64).wrapping_add(21376), 4);
					{ let v = splat(2773480762u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21376)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v159 = fla((fp as u64).wrapping_add(21504), 4);
					{ let v = splat(1359893119u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21504)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v161 = fla((fp as u64).wrapping_add(21632), 4);
					{ let v = splat(2600822924u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21632)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v163 = fla((fp as u64).wrapping_add(21760), 4);
					{ let v = splat(528734635u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21760)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v165 = fla((fp as u64).wrapping_add(21888), 4);
					{ let v = splat(1541459225u32 as u32); { let o: R<2> = R(core::array::from_fn(|r| vld1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *const u32).add(4 * r)))); let w: R<2> = bsl_r(v140, v, o); for r in 0..2 { vst1q_u32((((fp as u64).wrapping_add(21888)).wrapping_add(0) as *mut u32).add(4 * r), w.0[r]); } } }
					v169 = R(core::array::from_fn(|r| vshlq_u32(add_r(add_r(v149, splat(9u32 as u32)), splat(63u32 as u32)).0[r], vdupq_n_s32(-6))));
					(v172, v173) = (v140, 0u32);
					'l15: loop {
						'b20: {
							v174 = any(&v172);
							if v174 {
								v181 = clt_r(splat(v173 as u32), v169);
								v182 = and_r(v172, v181);
								v183 = any(&v182);
								if v183 {
									iea9fb59864ceac8e(cx, fp.wrapping_add(23552), v182, v235, v145, v147, v149, v173);
									v187 = bic_r(v182, v139);
									v188 = any(&v187);
									if v188 {
										v191 = v173.wrapping_add(1u32);
										(v172, v173) = (v187, v191);
										continue 'l15;
									} else {
										break 'b20;
									}
								} else {
									break 'b20;
								}
							} else {
								break 'b20;
							}
						}
						v177 = (((v80.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
						v178 = if4d177b29973b08b(cx, fp.wrapping_add(23552), v140, v66, v177);
						if v141 {
							v194 = 0u32;
							'l25: loop {
								'b29: {
									if v141 {
										v199 = 0u32;
										'l28: loop {
											v201 = add_r(splat(320u32 as u32), mul_r(splat(40u32 as u32), v106));
											v202 = 4u32.wrapping_mul(v194);
											v204 = add_r(add_r(v201, splat(v202 as u32)), splat(v199 as u32));
											v206 = add64(splat64(v178 as u64), cat_w(v204, R([vdupq_n_u32(0); 2])));
											v208 = ((v194 as u64)).wrapping_mul(4u64);
											v237 = v208.wrapping_shl(5u64 as u32);
											v210 = R(core::array::from_fn::<_, 2, _>(|r| vld1q_u32((((fp as u64).wrapping_add(20992).wrapping_add((v237 as u64))).wrapping_add(0) as *const u32).add(4 * r))));
											v212 = 24u32.wrapping_sub(8u32.wrapping_mul(v199));
											{ let i = words2(v204); stj_u8(v140, and_r(R(core::array::from_fn(|r| vshlq_u32(v210.0[r], vdupq_n_s32(-(((v212 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v178 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											if v141 {
												v219 = v199.wrapping_add(1u32);
												if v141 {
													if ((v219 < 4u32)) {
														v199 = v219;
														continue 'l28;
													} else {
														break 'b29;
													}
												} else {
													break 'b29;
												}
											} else {
												break 'b29;
											}
										}
									} else {
										break 'b29;
									}
								}
								if v141 {
									v227 = v194.wrapping_add(1u32);
									if v141 {
										if ((v227 < 8u32)) {
											v194 = v227;
											continue 'l25;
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
				} else {
					return ;
				}
			} else {
				return ;
			}
		}
	}
}

/// `clif_tape_end`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b2c69047e488ddc(cx: &Cx, fp: *mut u8, k: R<2>, a0: u64, a1: u64, a2: u64, a3: R<2>) -> R<2> {
	let mut v0: R<2>;
	let mut v13: u32;
	let mut v16: R<2>;
	let mut v20: R<2>;
	let mut v18: R<2>;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = i5ba0874e2ff59739(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i26aae31aab361376(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `anti_rows_header`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b2e22d9ad1414f3(cx: Cx) {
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
	i65e98a01904d9994(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `wave_head_count`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b47a394210c0b11(cx: Cx) {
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
	i33ca97f53fee6b85(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_first2`, called.
#[inline(never)]
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b67ebef4960937b(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: u32, a2: R<4>, a3: R<4>) -> R<2> {
	let mut v1: R<2>;
	let mut v8: u64;
	let mut v10: R<2>;
	let mut v11: R<2>;
	let mut v12: bool;
	let mut v16: R<2>;
	let mut v18: R<2>;
	let mut v21: R<4>;
	let mut v22: R<4>;
	let mut v23: R<4>;
	let mut v26: R<4>;
	let mut v30: u64;
	let mut v34: R<4>;
	let mut v36: R<4>;
	let mut v38: R<4>;
	let mut v40: R<4>;
	let mut v42: R<4>;
	let mut v44: R<4>;
	let mut v47: R<2>;
	'b5: {
		v1 = k;
		v8 = (l64(a0)[first(&v1) & 7] as u64);
		v10 = eq64(a0, splat64(v8 as u64));
		v11 = bic_r(v1, v10);
		v12 = any(&v11);
		if v12 {
			if ((a1 == 4294967295u32)) {
				v18 = splat(4294967295u32 as u32);
				break 'b5;
			} else {
				'b8: {
					v21 = fla((fp as u64).wrapping_add(6400), 376);
					v22 = fla((fp as u64).wrapping_add(38144), 376);
					v23 = fla((fp as u64).wrapping_add(50176), 376);
					if v12 {
						ia1dbe6f0ba96bcb0(cx, fp.wrapping_add(74752), v1, a0, splat(a1 as u32));
						v26 = fla((fp as u64).wrapping_add(92672), 376);
						cpyb((fp as u64).wrapping_add(50176), (fp as u64).wrapping_add(92672), &v1, 376);
						break 'b8;
					} else {
						i175e58e74df58048(cx, fp.wrapping_add(74752), v1, v8, a1);
						v30 = (fp as u64).wrapping_add(92672);
						cpy(at((fp as u64).wrapping_add(50176), iota(0), 376), [(v30 as u64); 8], &v1, 376);
						break 'b8;
					}
				}
				cpyb((fp as u64).wrapping_add(38144), (fp as u64).wrapping_add(50176), &v1, 376);
				v34 = fla((fp as u64).wrapping_add(38448), 376);
				stj_u32(v1, splat(2u32 as u32), |j| (((fp as u64).wrapping_add(38448)).wrapping_add(j as u64 * 376)) as *mut u8);
				v36 = fla((fp as u64).wrapping_add(38424), 376);
				stj_u64(v1, splat64(16u64 as u64), |j| (((fp as u64).wrapping_add(38424)).wrapping_add(j as u64 * 376)) as *mut u8);
				v38 = fla((fp as u64).wrapping_add(38408), 376);
				stj_u64(v1, a2, |j| (((fp as u64).wrapping_add(38408)).wrapping_add(j as u64 * 376)) as *mut u8);
				v40 = fla((fp as u64).wrapping_add(38416), 376);
				stj_u64(v1, a3, |j| (((fp as u64).wrapping_add(38416)).wrapping_add(j as u64 * 376)) as *mut u8);
				v42 = fla((fp as u64).wrapping_add(62464), 376);
				cpyb((fp as u64).wrapping_add(62464), (fp as u64).wrapping_add(38144), &v1, 376);
				v44 = fla((fp as u64).wrapping_add(18432), 376);
				cpyb((fp as u64).wrapping_add(18432), (fp as u64).wrapping_add(62464), &v1, 376);
				cpyb((fp as u64).wrapping_add(6400), (fp as u64).wrapping_add(18432), &v1, 376);
				v47 = ie992af5b148089a0(cx, fp.wrapping_add(31232), v1, v21);
				v18 = v47;
				break 'b5;
			}
		} else {
			v16 = i829ff50d41f54cbe(cx, fp.wrapping_add(0), v1, v8, a1, a2, a3);
			v18 = v16;
			break 'b5;
		}
	}
	return v18;
}

/// `fx_rounds_own`, called.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1b9350df220e112c(cx: &Cx, fp: *mut u8, k: R<2>, a0: R<4>, a1: R<4>, a2: R<2>) -> R<2> {
	let mut v1: R<2>;
	let mut v11: u64;
	let mut v13: R<2>;
	let mut v14: R<2>;
	let mut v15: u64;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: bool;
	let mut v22: R<2>;
	let mut v23: R<2>;
	let mut v24: R<2>;
	let mut v25: R<2>;
	let mut v27: R<2>;
	let mut v29: R<2>;
	let mut v30: R<2>;
	let mut v31: R<2>;
	let mut v32: bool;
	let mut v34: R<2>;
	let mut v36: R<2>;
	let mut v39: R<2>;
	let mut v41: R<2>;
	let mut v43: R<2>;
	let mut v49: R<2>;
	let mut v51: R<2>;
	let mut v54: R<2>;
	let mut v55: R<2>;
	let mut v56: R<2>;
	let mut v57: R<2>;
	'b5: {
		v1 = k;
		v11 = (l64(a0)[first(&v1) & 7] as u64);
		v13 = eq64(a0, splat64(v11 as u64));
		v14 = bic_r(v1, v13);
		v15 = (l64(a1)[first(&v1) & 7] as u64);
		v17 = eq64(a1, splat64(v15 as u64));
		v18 = bic_r(v1, v17);
		v19 = orr_r(v14, v18);
		v20 = any(&v19);
		if v20 {
			'b6: {
				v22 = ibee7ab0da3a1ba7b(cx, fp.wrapping_add(3072), v1, a0, a1, a2);
				v23 = cne_r(v22, splat(4294967295u32 as u32));
				v24 = v23;
				v25 = and_r(v1, v24);
				v27 = lda_u32(add64(a1, splat64(40u64 as u64)), v25);
				v29 = and_r(v23, cne_r(v27, splat(0u32 as u32)));
				v30 = v29;
				v31 = and_r(v1, v30);
				v32 = any(&v31);
				if v32 {
					v39 = lda_u32(add64(a1, splat64(36u64 as u64)), v31);
					v41 = add_r(mul_r(v39, splat(8u32 as u32)), v22);
					v43 = lda_u32_o(add64(a0, splat64(324u64 as u64)), v31);
					v49 = lda_u32_o(add64(a0, cat_w(add_r(add_r(v43, mul_r(splat(128u32 as u32), v41)), splat(8u32 as u32)), R([vdupq_n_u32(0); 2]))), v31);
					v51 = bsl_r(v31, cne_r(v49, splat(0u32 as u32)), v29);
					v54 = v51;
					break 'b6;
				} else {
					v54 = v29;
					break 'b6;
				}
			}
			v55 = v54;
			v56 = bic_r(v1, v55);
			v57 = bsl_r(v56, splat(4294967295u32 as u32), v22);
			v36 = v57;
			break 'b5;
		} else {
			v34 = i49d5386cfc0a67cd(cx, fp.wrapping_add(0), v1, v11, v15, a2);
			v36 = v34;
			break 'b5;
		}
	}
	return v36;
}

/// `merge_sort`'s chunk of every lane.
#[target_feature(enable = "sve,sve2")]
#[target_feature(enable = "sve,sve2")]
pub(super) unsafe fn i1be30e36b2d457e9(cx: Cx) {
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
	iba320d7e8b3af495(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

