//! Some of `shared`'s instances (`rs::share_parts`), each its siblings' through it.

#![allow(unused, unused_mut, unused_parens, unused_unsafe, unused_assignments, unused_variables, unreachable_code, unused_labels, non_snake_case, improper_ctypes_definitions, clippy::all, unsafe_op_in_unsafe_fn)]

use crate::Launch;
use rerail_ukl_lanes::x86::avx2::*;
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use rerail_ukl_lanes::x86::avx2_w8::*;
use super::shared::*;

/// `merge_enckeys_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f3432ad18a92c1f(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i7a14e9d2fb290339(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `consolidate_encplan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f651c0f160d74af(cx: Cx) {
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
	iad92dc4bd5659c85(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `semi_change_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f9cfa8f3851ead7(cx: Cx) {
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
	i4f66dbd59e611f80(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `merge_sketch_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9f9e848df5e83ba9(cx: Cx) {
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
	i57f72d0efd5527c5(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `clif_tape_end`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn i9fee332de707605a(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v0: R<1>;
	let mut v13: u32;
	let mut v16: u32;
	let mut v20: u32;
	let mut v18: u32;
	'b3: {
		v0 = k;
		v13 = (((a1.wrapping_add((((12u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
		if ((v13 == 17u32)) {
			v16 = ied12b61d72be26ba(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v16;
			break 'b3;
		} else {
			v18 = i7063d0de8b3c5731(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v20 = v18;
			break 'b3;
		}
	}
	return v20;
}

/// `chains_finish_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia00241c3ac399f98(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v28: R<1>;
	let mut v59: R<1>;
	let mut v87: u32;
	let mut v89: u32;
	let mut v90: u32;
	let mut v91: u64;
	let mut v92: u64;
	let mut v95: R<2>;
	let mut v96: u64;
	let mut v98: u32;
	let mut v102: u32;
	let mut v106: u64;
	let mut v109: u64;
	let mut v115: u64;
	let mut v116: u64;
	let mut v117: u64;
	let mut v118: u64;
	let mut v119: u32;
	let mut v120: bool;
	let mut v127: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v132: R<1>;
	let mut v137: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: R<1>;
	let mut v142: bool;
	let mut v145: R<1>;
	let mut v146: R<1>;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v152: R<2>;
	let mut v153: u64;
	let mut v154: u64;
	let mut v158: R<1>;
	let mut v160: u32;
	let mut v161: u64;
	let mut v162: u32;
	let mut v164: u32;
	let mut v165: u64;
	let mut v166: u32;
	let mut v169: R<1>;
	let mut v170: u32;
	let mut v171: bool;
	let mut v186: R<1>;
	let mut v187: R<1>;
	let mut v188: bool;
	let mut v192: u32;
	let mut v195: u32;
	let mut v199: u32;
	let mut v203: u32;
	let mut v204: bool;
	let mut v173: u64;
	let mut v174: u32;
	let mut v175: u32;
	let mut v178: u32;
	let mut v179: u64;
	let mut v180: u64;
	let mut v253: R<1>;
	let mut v254: u32;
	let mut v208: R<1>;
	let mut v211: R<1>;
	let mut v255: bool;
	let mut v212: R<1>;
	let mut v213: R<1>;
	let mut v214: bool;
	let mut v258: R<1>;
	let mut v259: R<1>;
	let mut v260: bool;
	let mut v315: R<1>;
	let mut v316: u32;
	let mut v220: u32;
	let mut v224: u32;
	let mut v225: bool;
	let mut v226: R<1>;
	let mut v227: R<1>;
	let mut v228: bool;
	let mut v231: R<1>;
	let mut v264: u32;
	let mut v267: u64;
	let mut v268: u32;
	let mut v270: bool;
	let mut v317: bool;
	let mut v243: bool;
	let mut v244: R<1>;
	let mut v247: R<1>;
	let mut v234: u64;
	let mut v235: R<1>;
	let mut v236: R<1>;
	let mut v238: u32;
	let mut v240: R<1>;
	let mut v241: bool;
	let mut v274: u64;
	let mut v275: u32;
	let mut v280: u32;
	let mut v284: u32;
	let mut v285: u32;
	let mut v290: u32;
	let mut v294: u32;
	let mut v295: bool;
	let mut v296: R<1>;
	let mut v299: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: bool;
	let mut v365: R<1>;
	let mut v366: u32;
	let mut v248: R<1>;
	let mut v250: u32;
	let mut v300: R<1>;
	let mut v301: R<1>;
	let mut v302: bool;
	let mut v326: u32;
	let mut v330: u32;
	let mut v331: bool;
	let mut v332: R<1>;
	let mut v333: R<1>;
	let mut v337: u32;
	let mut v339: bool;
	let mut v367: bool;
	let mut v304: u32;
	let mut v342: bool;
	let mut v343: R<1>;
	let mut v346: R<1>;
	let mut v372: R<1>;
	let mut v373: R<1>;
	let mut v374: bool;
	let mut v309: R<1>;
	let mut v310: bool;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v378: u32;
	let mut v382: u32;
	let mut v385: R<1>;
	let mut v386: R<1>;
	let mut v387: bool;
	let mut v402: R<1>;
	let mut v403: u32;
	let mut v404: R<1>;
	let mut v405: R<1>;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: R<1>;
	let mut v312: u32;
	let mut v353: u64;
	let mut v354: u32;
	let mut v409: bool;
	let mut v359: R<1>;
	let mut v360: bool;
	let mut v396: R<1>;
	let mut v397: bool;
	let mut v418: R<1>;
	let mut v419: R<1>;
	let mut v420: bool;
	let mut v411: R<1>;
	let mut v412: R<1>;
	let mut v413: R<1>;
	let mut v414: R<1>;
	let mut v415: R<1>;
	let mut v362: u32;
	let mut v399: u32;
	let mut v424: u32;
	let mut v427: u32;
	let mut v431: u32;
	let mut v435: u32;
	let mut v437: R<1>;
	let mut v438: R<1>;
	let mut v439: R<1>;
	let mut v440: R<1>;
	let mut v441: bool;
	let mut v444: bool;
	let mut v455: R<1>;
	let mut v456: u32;
	let mut v457: R<1>;
	let mut v458: R<1>;
	let mut v459: R<1>;
	let mut v460: R<1>;
	let mut v461: R<1>;
	let mut v447: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v595: R<1>;
	let mut v597: R<1>;
	let mut v599: R<1>;
	let mut v602: R<1>;
	let mut v603: u32;
	let mut v604: R<1>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: R<1>;
	let mut v609: R<1>;
	let mut v610: R<1>;
	let mut v611: R<1>;
	let mut v612: R<1>;
	let mut v613: R<1>;
	let mut v614: R<1>;
	let mut v615: R<1>;
	let mut v462: bool;
	let mut v452: R<1>;
	let mut v453: bool;
	let mut v616: bool;
	let mut v465: R<1>;
	let mut v466: R<1>;
	let mut v467: bool;
	let mut v591: u32;
	let mut v627: R<1>;
	let mut v628: R<1>;
	let mut v629: bool;
	let mut v618: R<1>;
	let mut v619: R<1>;
	let mut v620: R<1>;
	let mut v621: R<1>;
	let mut v622: R<1>;
	let mut v623: R<1>;
	let mut v624: R<1>;
	let mut v475: u32;
	let mut v479: u32;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v483: R<1>;
	let mut v484: bool;
	let mut v633: u32;
	let mut v636: u32;
	let mut v640: u32;
	let mut v644: u32;
	let mut v646: R<1>;
	let mut v647: R<1>;
	let mut v648: bool;
	let mut v488: R<1>;
	let mut v489: R<1>;
	let mut v490: R<1>;
	let mut v491: R<1>;
	let mut v492: R<1>;
	let mut v496: u32;
	let mut v498: R<1>;
	let mut v499: R<1>;
	let mut v501: R<1>;
	let mut v504: R<1>;
	let mut v652: R<1>;
	let mut v653: u32;
	let mut v654: i64;
	let mut v655: i32;
	let mut v656: i64;
	let mut v657: u32;
	let mut v658: R<1>;
	let mut v660: R<1>;
	let mut v661: R<1>;
	let mut v665: R<1>;
	let mut v666: R<1>;
	let mut v667: R<1>;
	let mut v668: R<1>;
	let mut v669: R<1>;
	let mut v672: R<1>;
	let mut v673: R<1>;
	let mut v674: R<1>;
	let mut v675: R<1>;
	let mut v676: R<1>;
	let mut v1010: u64;
	let mut v1011: u32;
	let mut v1039: R<1>;
	let mut v1040: R<1>;
	let mut v1041: bool;
	let mut v677: R<1>;
	let mut v678: R<1>;
	let mut v679: bool;
	let mut v507: R<1>;
	let mut v510: R<1>;
	let mut v681: bool;
	let mut v695: R<1>;
	let mut v696: u32;
	let mut v697: R<1>;
	let mut v698: R<1>;
	let mut v699: R<1>;
	let mut v700: R<1>;
	let mut v701: R<1>;
	let mut v702: R<1>;
	let mut v703: R<1>;
	let mut v704: R<1>;
	let mut v684: R<1>;
	let mut v685: R<1>;
	let mut v686: R<1>;
	let mut v687: R<1>;
	let mut v688: R<1>;
	let mut v689: R<1>;
	let mut v690: R<1>;
	let mut v691: R<1>;
	let mut v1052: u64;
	let mut v1053: u32;
	let mut v1057: R<1>;
	let mut v1058: R<1>;
	let mut v1059: bool;
	let mut v511: R<1>;
	let mut v512: R<1>;
	let mut v513: R<1>;
	let mut v514: R<1>;
	let mut v515: bool;
	let mut v705: bool;
	let mut v692: R<1>;
	let mut v693: bool;
	let mut v518: R<1>;
	let mut v519: R<1>;
	let mut v520: R<1>;
	let mut v522: R<1>;
	let mut v524: R<1>;
	let mut v525: R<1>;
	let mut v526: R<1>;
	let mut v528: R<1>;
	let mut v529: R<1>;
	let mut v530: R<1>;
	let mut v531: R<1>;
	let mut v532: R<1>;
	let mut v534: R<1>;
	let mut v536: R<1>;
	let mut v537: R<1>;
	let mut v538: bool;
	let mut v541: R<1>;
	let mut v542: R<1>;
	let mut v543: R<1>;
	let mut v544: R<1>;
	let mut v545: R<1>;
	let mut v708: R<1>;
	let mut v709: R<1>;
	let mut v710: bool;
	let mut v1007: u32;
	let mut v549: u64;
	let mut v551: u32;
	let mut v552: u64;
	let mut v556: u32;
	let mut v557: u64;
	let mut v561: u32;
	let mut v562: bool;
	let mut v563: R<1>;
	let mut v564: R<1>;
	let mut v565: bool;
	let mut v568: R<1>;
	let mut v546: R<1>;
	let mut v547: bool;
	let mut v713: u32;
	let mut v718: u32;
	let mut v722: u32;
	let mut v723: u32;
	let mut v727: u32;
	let mut v729: R<1>;
	let mut v730: R<1>;
	let mut v731: R<1>;
	let mut v732: bool;
	let mut v574: u64;
	let mut v578: u32;
	let mut v581: bool;
	let mut v582: R<1>;
	let mut v585: R<1>;
	let mut v569: R<1>;
	let mut v570: R<1>;
	let mut v572: R<1>;
	let mut v588: u32;
	let mut v736: R<1>;
	let mut v737: R<1>;
	let mut v738: R<1>;
	let mut v739: R<1>;
	let mut v740: R<1>;
	let mut v744: u32;
	let mut v746: R<1>;
	let mut v747: R<1>;
	let mut v749: R<1>;
	let mut v752: R<1>;
	let mut v586: R<1>;
	let mut v755: R<1>;
	let mut v758: R<1>;
	let mut v759: R<1>;
	let mut v760: R<1>;
	let mut v761: R<1>;
	let mut v762: R<1>;
	let mut v763: bool;
	let mut v766: u64;
	let mut v768: u32;
	let mut v782: R<1>;
	let mut v783: u32;
	let mut v784: R<1>;
	let mut v771: R<1>;
	let mut v772: R<1>;
	let mut v773: R<1>;
	let mut v774: R<1>;
	let mut v775: R<1>;
	let mut v776: R<1>;
	let mut v777: R<1>;
	let mut v778: R<1>;
	let mut v785: bool;
	let mut v779: R<1>;
	let mut v780: bool;
	let mut v816: bool;
	let mut v787: R<1>;
	let mut v1004: u32;
	let mut v820: R<1>;
	let mut v823: R<1>;
	let mut v792: R<1>;
	let mut v793: R<1>;
	let mut v795: R<1>;
	let mut v796: R<1>;
	let mut v798: R<1>;
	let mut v801: u64;
	let mut v802: u32;
	let mut v804: R<1>;
	let mut v805: R<1>;
	let mut v806: u32;
	let mut v807: R<1>;
	let mut v808: u32;
	let mut v810: R<1>;
	let mut v811: R<1>;
	let mut v812: R<1>;
	let mut v813: R<1>;
	let mut v814: bool;
	let mut v824: R<1>;
	let mut v825: R<1>;
	let mut v826: bool;
	let mut v852: R<1>;
	let mut v854: R<1>;
	let mut v860: R<1>;
	let mut v828: bool;
	let mut v861: bool;
	let mut v836: u32;
	let mut v838: R<1>;
	let mut v841: R<1>;
	let mut v864: R<1>;
	let mut v865: R<1>;
	let mut v866: R<1>;
	let mut v867: bool;
	let mut v870: R<1>;
	let mut v871: R<1>;
	let mut v872: R<1>;
	let mut v873: R<1>;
	let mut v842: R<1>;
	let mut v843: R<1>;
	let mut v844: R<1>;
	let mut v845: R<1>;
	let mut v846: bool;
	let mut v876: R<1>;
	let mut v878: R<1>;
	let mut v884: R<1>;
	let mut v967: R<1>;
	let mut v968: u32;
	let mut v969: R<1>;
	let mut v848: u32;
	let mut v885: bool;
	let mut v970: bool;
	let mut v887: R<1>;
	let mut v888: R<1>;
	let mut v889: R<1>;
	let mut v890: bool;
	let mut v975: R<1>;
	let mut v976: R<1>;
	let mut v977: bool;
	let mut v972: R<1>;
	let mut v893: u64;
	let mut v895: u64;
	let mut v899: u32;
	let mut v900: u64;
	let mut v902: u32;
	let mut v903: bool;
	let mut v904: R<1>;
	let mut v905: R<1>;
	let mut v906: bool;
	let mut v909: R<1>;
	let mut v980: R<1>;
	let mut v983: R<1>;
	let mut v988: R<1>;
	let mut v989: R<1>;
	let mut v990: bool;
	let mut v915: u64;
	let mut v919: u32;
	let mut v922: bool;
	let mut v923: R<1>;
	let mut v926: R<1>;
	let mut v910: R<1>;
	let mut v911: R<1>;
	let mut v912: R<1>;
	let mut v913: bool;
	let mut v993: u32;
	let mut v996: R<1>;
	let mut v998: R<2>;
	let mut v999: R<1>;
	let mut v927: R<1>;
	let mut v930: R<1>;
	let mut v932: R<1>;
	let mut v938: R<1>;
	let mut v939: bool;
	let mut v941: R<1>;
	let mut v942: R<1>;
	let mut v943: bool;
	let mut v947: R<1>;
	let mut v949: R<1>;
	let mut v955: R<1>;
	let mut v956: bool;
	let mut v959: R<1>;
	let mut v961: R<1>;
	v28 = k;
	v59 = R([vdupq_n_u32(0); 1]);
	v87 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v89 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v90 = (((a3 as u64)) as *const u32).read_unaligned();
	v91 = (fp as u64).wrapping_add(7936);
	v92 = (fp as u64).wrapping_add(62976);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(46080), v28, v91.wrapping_sub(v92));
	v95 = fla((fp as u64).wrapping_add(7936), 176);
	v96 = (l64(v95)[first(&v28) & 7] as u64);
	core::ptr::copy((v96 as u64) as *const u8, (v91 as u64) as *mut u8, 176);
	v98 = i1589d6829c219f01(cx, fp.wrapping_add(46080), v28, a27);
	if ((v98 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v102 = i31c96e1c255d59d3(cx, fp.wrapping_add(46080), v28, v98);
			v106 = a1.wrapping_add((((v98.wrapping_mul(v87) as u64)).wrapping_mul(4u64)));
			v109 = a2.wrapping_add(((v98.wrapping_mul(v89) as u64)));
			v115 = ((v98.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v116 = a4.wrapping_add(v115);
			v117 = a5.wrapping_add(v115);
			v118 = v117.wrapping_add(360u64);
			v119 = (((v118 as u64)) as *const u32).read_unaligned();
			v120 = (v119 != 0u32);
			if v120 {
				v127 = v120;
				break 'b5;
			} else {
				v124 = (((v117.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v125 = (v124 != 0u32);
				v127 = v125;
				break 'b5;
			}
		}
		if v127 {
			return ;
		} else {
			v132 = add_r(splat(a27.wrapping_sub(v102).wrapping_mul(8u32) as u32), a28);
			v137 = (((v116.wrapping_add((((0u32.wrapping_add(v90) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v139 = cge_r(v132, splat(v137 as u32));
			v140 = and_r(v28, v139);
			v141 = bic_r(v28, v140);
			v142 = any(&v141);
			if v142 {
				v145 = cne_r(v132, splat(0u32 as u32));
				v146 = and_r(v141, v145);
				v147 = orr_r(v140, v146);
				v148 = bic_r(v141, v147);
				v149 = any(&v148);
				if v149 {
					v152 = fla((fp as u64).wrapping_add(26880), 216);
					v153 = (fp as u64).wrapping_add(26880);
					v154 = (fp as u64).wrapping_add(60928);
					i7457d82fbd447414(cx, fp.wrapping_add(46080), v148, splat64(v91 as u64), v109, v153.wrapping_sub(v154));
					v158 = ld_u32(((fp as u64).wrapping_add(26880).wrapping_add(176u64)) as *const u8, iota(0), 216);
					v160 = (((v106.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
					v161 = i3da52405010071fc(cx, fp.wrapping_add(46080), v148, v91, v160);
					v162 = i9de0fb19874b829b(cx, fp.wrapping_add(46080), v148, v91, v109);
					v164 = (((v161.wrapping_add(488u64) as u64)) as *const u32).read_unaligned();
					v165 = v161.wrapping_add(504u64);
					v166 = (((v165 as u64)) as *const u32).read_unaligned();
					(v169, v170) = (v148, 0u32);
					'l12: loop {
						'b17: {
							v171 = any(&v169);
							if v171 {
								v186 = splat(if ((v170 < v162)) { u32::MAX } else { 0 });
								v187 = and_r(v169, v186);
								v188 = any(&v187);
								if v188 {
									'b21: {
										v192 = 2784u32.wrapping_add(16u32.wrapping_mul(v170));
										v195 = (((v161.wrapping_add(((v192 as u64))) as u64)) as *const u32).read_unaligned();
										v199 = (((v161.wrapping_add(((v192.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
										v203 = (((v161.wrapping_add(((v192.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
										v204 = (v203 == 0u32);
										if v204 {
											v208 = bsl_r(v187, splat(if ((v199 > 0u32)) { u32::MAX } else { 0 }), splat(if v204 { u32::MAX } else { 0 }));
											v211 = v208;
											break 'b21;
										} else {
											v211 = splat(if v204 { u32::MAX } else { 0 });
											break 'b21;
										}
									}
									'b31: {
										v212 = v211;
										v213 = and_r(v187, v212);
										v214 = any(&v213);
										if v214 {
											'b36: {
												v220 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v195)) as u64))) as u64)) as *const u32).read_unaligned();
												v224 = (((v161.wrapping_add(((v220.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
												v225 = (v224 != 0u32);
												v226 = splat(if v225 { u32::MAX } else { 0 });
												v227 = and_r(v213, v226);
												v228 = any(&v227);
												if v228 {
													v243 = i3ce3ad7665636a95(cx, fp.wrapping_add(46080), v227, v161, v220);
													v244 = bsl_r(v227, splat(if v243 { u32::MAX } else { 0 }), splat(if v225 { u32::MAX } else { 0 }));
													v247 = v244;
													break 'b36;
												} else {
													v247 = splat(if v225 { u32::MAX } else { 0 });
													break 'b36;
												}
											}
											v248 = bsl_r(v213, v247, splat(if false { u32::MAX } else { 0 }));
											v231 = v248;
											break 'b31;
										} else {
											v231 = splat(if false { u32::MAX } else { 0 });
											break 'b31;
										}
									}
									v234 = v161.wrapping_add(((v192.wrapping_add(8u32) as u64)));
									v235 = v231;
									v236 = bic_r(v187, v235);
									v238 = (words1(bsl_r(v236, splat(0u32 as u32), splat(1u32 as u32)))[first(&v187) & 7] as u32);
									(((v234 as u64)) as *mut u32).write_unaligned(v238);
									v240 = bic_r(v187, v147);
									v241 = any(&v240);
									if v241 {
										v250 = v170.wrapping_add(1u32);
										(v169, v170) = (v240, v250);
										continue 'l12;
									} else {
										break 'b17;
									}
								} else {
									break 'b17;
								}
							} else {
								break 'b17;
							}
						}
						v173 = v161.wrapping_add(492u64);
						v174 = (((v173 as u64)) as *const u32).read_unaligned();
						v175 = v174.wrapping_add(7u32);
						v178 = ((v175 & ((!7u32)))).wrapping_add(0u32);
						v179 = (fp as u64).wrapping_add(37888);
						v180 = (fp as u64).wrapping_add(49152);
						i963267d3b6075ce2(cx, fp.wrapping_add(46080), v148, v161, v162, v164, v178, v179.wrapping_sub(v180));
						if3e05f02836e3607(cx, fp.wrapping_add(46080), v148, v179);
						(v253, v254) = (v148, 0u32);
						'l20: loop {
							'b28: {
								v255 = any(&v253);
								if v255 {
									v258 = splat(if ((v254 < v162)) { u32::MAX } else { 0 });
									v259 = and_r(v253, v258);
									v260 = any(&v259);
									if v260 {
										'b39: {
											v264 = 2784u32.wrapping_add(16u32.wrapping_mul(v254));
											v267 = v161.wrapping_add(((v264.wrapping_add(8u32) as u64)));
											v268 = (((v267 as u64)) as *const u32).read_unaligned();
											v270 = (((v268 & 1u32)) != 0u32);
											if v270 {
												v274 = v161.wrapping_add(((v264 as u64)));
												v275 = (((v274 as u64)) as *const u32).read_unaligned();
												v280 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v275)) as u64))) as u64)) as *const u32).read_unaligned();
												v284 = (((v161.wrapping_add(((v280.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v285 = (((v274 as u64)) as *const u32).read_unaligned();
												v290 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v285)) as u64))) as u64)) as *const u32).read_unaligned();
												v294 = (((v161.wrapping_add(((v290.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
												v295 = i9e4d7d775c623fcc(cx, fp.wrapping_add(46080), v259, v179, v284, v294, true);
												v296 = bsl_r(v259, splat(if v295 { u32::MAX } else { 0 }), splat(if v270 { u32::MAX } else { 0 }));
												v299 = v296;
												break 'b39;
											} else {
												v299 = splat(if v270 { u32::MAX } else { 0 });
												break 'b39;
											}
										}
										'b49: {
											v300 = v299;
											v301 = and_r(v259, v300);
											v302 = any(&v301);
											if v302 {
												v304 = (((v267 as u64)) as *const u32).read_unaligned();
												(((v267 as u64)) as *mut u32).write_unaligned(((v304 | 2u32)));
												break 'b49;
											} else {
												break 'b49;
											}
										}
										v309 = bic_r(v259, v147);
										v310 = any(&v309);
										if v310 {
											v312 = v254.wrapping_add(1u32);
											(v253, v254) = (v309, v312);
											continue 'l20;
										} else {
											(v315, v316) = (v148, 0u32);
											break 'b28;
										}
									} else {
										(v315, v316) = (v148, 0u32);
										break 'b28;
									}
								} else {
									(v315, v316) = (v148, 0u32);
									break 'b28;
								}
							}
							'l28: loop {
								'b42: {
									v317 = any(&v315);
									if v317 {
										v320 = splat(if ((v316 < v162)) { u32::MAX } else { 0 });
										v321 = and_r(v315, v320);
										v322 = any(&v321);
										if v322 {
											'b50: {
												v326 = 2784u32.wrapping_add(16u32.wrapping_mul(v316));
												v330 = (((v161.wrapping_add(((v326.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
												v331 = (v330 == 0u32);
												v332 = splat(if v331 { u32::MAX } else { 0 });
												v333 = and_r(v321, v332);
												v337 = (((base_on(&v333, (v161.wrapping_add(((v326.wrapping_add(4u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
												v339 = (v331 & ((v337 > 0u32)));
												if v339 {
													v342 = ifec6e8ea3526b709(cx, fp.wrapping_add(46080), v321, v179, v316);
													v343 = bsl_r(v321, splat(if v342 { u32::MAX } else { 0 }), splat(if v339 { u32::MAX } else { 0 }));
													v346 = v343;
													break 'b50;
												} else {
													v346 = splat(if v339 { u32::MAX } else { 0 });
													break 'b50;
												}
											}
											'b61: {
												v347 = v346;
												v348 = and_r(v321, v347);
												v349 = any(&v348);
												if v349 {
													v353 = v161.wrapping_add(((v326.wrapping_add(8u32) as u64)));
													v354 = (((v353 as u64)) as *const u32).read_unaligned();
													(((v353 as u64)) as *mut u32).write_unaligned(((v354 | 8u32)));
													break 'b61;
												} else {
													break 'b61;
												}
											}
											v359 = bic_r(v321, v147);
											v360 = any(&v359);
											if v360 {
												v362 = v316.wrapping_add(1u32);
												(v315, v316) = (v359, v362);
												continue 'l28;
											} else {
												(v365, v366) = (v148, 0u32);
												break 'b42;
											}
										} else {
											(v365, v366) = (v148, 0u32);
											break 'b42;
										}
									} else {
										(v365, v366) = (v148, 0u32);
										break 'b42;
									}
								}
								'l42: loop {
									'b53: {
										v367 = any(&v365);
										if v367 {
											v372 = splat(if ((v366 < v162)) { u32::MAX } else { 0 });
											v373 = and_r(v365, v372);
											v374 = any(&v373);
											if v374 {
												'b62: {
													v378 = 2784u32.wrapping_add(16u32.wrapping_mul(v366));
													v382 = (((v161.wrapping_add(((v378.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
													v385 = splat(if ((((v382 & 8u32)) != 0u32)) { u32::MAX } else { 0 });
													v386 = and_r(v373, v385);
													v387 = any(&v386);
													if v387 {
														(((v161.wrapping_add(((v378.wrapping_add(12u32) as u64))) as u64)) as *mut u32).write_unaligned(9u32);
														break 'b62;
													} else {
														break 'b62;
													}
												}
												v396 = bic_r(v373, v147);
												v397 = any(&v396);
												if v397 {
													v399 = v366.wrapping_add(1u32);
													(v365, v366) = (v396, v399);
													continue 'l42;
												} else {
													break 'b53;
												}
											} else {
												break 'b53;
											}
										} else {
											break 'b53;
										}
									}
									if3e05f02836e3607(cx, fp.wrapping_add(46080), v148, v179);
									(v402, v403, v404, v405, v406, v407, v408) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32));
									'l60: loop {
										'b71: {
											v409 = any(&v402);
											if v409 {
												v418 = splat(if ((v403 < v162)) { u32::MAX } else { 0 });
												v419 = and_r(v402, v418);
												v420 = any(&v419);
												if v420 {
													'b77: {
														v424 = 2784u32.wrapping_add(16u32.wrapping_mul(v403));
														v427 = (((v161.wrapping_add(((v424 as u64))) as u64)) as *const u32).read_unaligned();
														v431 = (((v161.wrapping_add(((v424.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
														v435 = (((v161.wrapping_add(((v424.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
														v437 = splat(if ((v435 != 0u32)) { u32::MAX } else { 0 });
														v438 = and_r(v419, v437);
														v439 = bic_r(v419, v438);
														v440 = bic_r(v439, v147);
														v441 = any(&v440);
														if v441 {
															v444 = i265d4bcb3eaf48ab(cx, fp.wrapping_add(46080), v440, v179, v403);
															(v455, v456, v457, v458, v459, v460, v461) = (v440, 0u32, v404, v405, v406, v407, v408);
															'l76: loop {
																v462 = any(&v455);
																if v462 {
																	v465 = splat(if ((v456 < v431)) { u32::MAX } else { 0 });
																	v466 = and_r(v455, v465);
																	v467 = any(&v466);
																	if v467 {
																		'b96: {
																			v475 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v427.wrapping_add(v456))) as u64))) as u64)) as *const u32).read_unaligned();
																			v479 = (((v161.wrapping_add(((v475.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																			v481 = splat(if ((v479 == 0u32)) { u32::MAX } else { 0 });
																			v482 = and_r(v466, v481);
																			v483 = bic_r(v466, v482);
																			v484 = any(&v483);
																			if v484 {
																				v488 = splat(if ((v479 == 2u32)) { u32::MAX } else { 0 });
																				v489 = and_r(v483, v488);
																				v490 = bsl_r(v489, splat(3u32 as u32), splat(0u32 as u32));
																				v491 = orr_r(v482, v489);
																				v492 = bic_r(v483, v491);
																				v496 = (((base_on(&v492, (v161.wrapping_add(((v475.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																				v498 = splat(if ((v496 == 4294967295u32)) { u32::MAX } else { 0 });
																				v499 = bic_r(v492, v498);
																				v501 = bsl_r(v492, bsl_r(v499, splat(2u32 as u32), splat(1u32 as u32)), v490);
																				v504 = v501;
																				break 'b96;
																			} else {
																				v504 = splat(0u32 as u32);
																				break 'b96;
																			}
																		}
																		'b105: {
																			if v444 {
																				v507 = bsl_r(v466, ceq_r(v504, splat(3u32 as u32)), splat(if v444 { u32::MAX } else { 0 }));
																				v510 = v507;
																				break 'b105;
																			} else {
																				v510 = splat(if v444 { u32::MAX } else { 0 });
																				break 'b105;
																			}
																		}
																		'b118: {
																			v511 = v510;
																			v512 = and_r(v466, v511);
																			v513 = bic_r(v466, v512);
																			v514 = bic_r(v513, v147);
																			v515 = any(&v514);
																			if v515 {
																				'b123: {
																					v518 = ceq_r(v504, splat(0u32 as u32));
																					v519 = and_r(v514, v518);
																					v520 = bic_r(v514, v518);
																					v522 = bsl_r(v519, add_r(v457, splat(1u32 as u32)), v457);
																					v524 = ceq_r(v504, splat(1u32 as u32));
																					v525 = and_r(v520, v524);
																					v526 = bic_r(v520, v524);
																					v528 = bsl_r(v525, add_r(v458, splat(1u32 as u32)), v458);
																					v529 = ceq_r(v504, splat(2u32 as u32));
																					v530 = v529;
																					v531 = and_r(v526, v530);
																					v532 = bic_r(v526, v530);
																					v534 = bsl_r(v531, add_r(v459, splat(1u32 as u32)), v459);
																					v536 = bsl_r(v532, add_r(v460, splat(1u32 as u32)), v460);
																					v537 = and_r(v514, v530);
																					v538 = any(&v537);
																					if v538 {
																						'b128: {
																							v549 = (fp as u64).wrapping_add(46080);
																							core::ptr::copy((v179 as u64) as *const u8, (v549 as u64) as *mut u8, 24);
																							v551 = v475.wrapping_add(48u32);
																							v552 = (((v549 as u64)) as *const u64).read_unaligned();
																							v556 = (((v552.wrapping_add(((v551.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v557 = (((v549 as u64)) as *const u64).read_unaligned();
																							v561 = (((v557.wrapping_add(((v475.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
																							v562 = (v556 == v561);
																							v563 = splat(if v562 { u32::MAX } else { 0 });
																							v564 = bic_r(v537, v563);
																							v565 = any(&v564);
																							if v565 {
																								v574 = (((v549 as u64)) as *const u64).read_unaligned();
																								v578 = (((v574.wrapping_add(((v551.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																								v581 = i9e4d7d775c623fcc(cx, fp.wrapping_add(48640), v564, v549, v556, v561, ((((v578 & 255u32)) == 255u32)));
																								v582 = bsl_r(v564, splat(if v581 { u32::MAX } else { 0 }), splat(if v562 { u32::MAX } else { 0 }));
																								v585 = v582;
																								break 'b128;
																							} else {
																								v585 = splat(if v562 { u32::MAX } else { 0 });
																								break 'b128;
																							}
																						}
																						v586 = bsl_r(v537, v585, v529);
																						v568 = v586;
																						break 'b123;
																					} else {
																						v568 = v529;
																						break 'b123;
																					}
																				}
																				v569 = v568;
																				v570 = and_r(v514, v569);
																				v572 = bsl_r(v570, add_r(v461, splat(1u32 as u32)), v461);
																				(v541, v542, v543, v544, v545) = (v522, v528, v534, v536, v572);
																				break 'b118;
																			} else {
																				(v541, v542, v543, v544, v545) = (v457, v458, v459, v460, v461);
																				break 'b118;
																			}
																		}
																		v546 = bic_r(v466, v147);
																		v547 = any(&v546);
																		if v547 {
																			v588 = v456.wrapping_add(1u32);
																			(v455, v456, v457, v458, v459, v460, v461) = (v546, v588, v541, v542, v543, v544, v545);
																			continue 'l76;
																		} else {
																			(v447, v448, v449, v450, v451) = (v541, v542, v543, v544, v545);
																			break 'b77;
																		}
																	} else {
																		(v447, v448, v449, v450, v451) = (v457, v458, v459, v460, v461);
																		break 'b77;
																	}
																} else {
																	(v447, v448, v449, v450, v451) = (v457, v458, v459, v460, v461);
																	break 'b77;
																}
															}
														} else {
															(v447, v448, v449, v450, v451) = (v404, v405, v406, v407, v408);
															break 'b77;
														}
													}
													v452 = bic_r(v419, v147);
													v453 = any(&v452);
													if v453 {
														v591 = v403.wrapping_add(1u32);
														(v402, v403, v404, v405, v406, v407, v408) = (v452, v591, v447, v448, v449, v450, v451);
														continue 'l60;
													} else {
														(v411, v412, v413, v414, v415) = (v447, v448, v449, v451, v450);
														break 'b71;
													}
												} else {
													(v411, v412, v413, v414, v415) = (v404, v405, v406, v408, v407);
													break 'b71;
												}
											} else {
												(v411, v412, v413, v414, v415) = (v404, v405, v406, v408, v407);
												break 'b71;
											}
										}
										if v149 {
											v595 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v411));
											v597 = add_r(v595, mul_r(splat(4u32 as u32), v412));
											v599 = add_r(v597, mul_r(splat(4u32 as u32), v413));
											(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615) = (v148, 0u32, splat(0u32 as u32), splat(0u32 as u32), splat((0i64 as i32) as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), splat(0u32 as u32), v414, splat(0u32 as u32));
											'l78: loop {
												'b89: {
													v616 = any(&v602);
													if v616 {
														v627 = splat(if ((v603 < v162)) { u32::MAX } else { 0 });
														v628 = and_r(v602, v627);
														v629 = any(&v628);
														if v629 {
															'b97: {
																v633 = 2784u32.wrapping_add(16u32.wrapping_mul(v603));
																v636 = (((v161.wrapping_add(((v633 as u64))) as u64)) as *const u32).read_unaligned();
																v640 = (((v161.wrapping_add(((v633.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																v644 = (((v161.wrapping_add(((v633.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																v646 = splat(if ((v644 != 0u32)) { u32::MAX } else { 0 });
																v647 = and_r(v628, v646);
																v648 = any(&v647);
																if v648 {
																	v652 = bsl_r(v647, add_r(v604, splat(1u32 as u32)), v604);
																	v653 = (((fp as u64).wrapping_add(26880).wrapping_add(176u64).wrapping_add(first(&v647) as u64 * 216)) as *const u32).read_unaligned();
																	v654 = i5763a414063836ad(cx, fp.wrapping_add(46080), v647, v91, v653, v603, 0u32);
																	v655 = (v654 as i32);
																	v656 = i5763a414063836ad(cx, fp.wrapping_add(46080), v647, v91, v653, v603, 1u32);
																	v657 = (v656 as u32);
																	v658 = ceq_r(v605, splat(0u32 as u32));
																	v660 = orr_r(v658, R([{ let r = 0usize; vcltq_s32(vreinterpretq_s32_u32(splat(v655 as u32).0[r]), vreinterpretq_s32_u32(v606.0[r])) }]));
																	v661 = ceq_r(splat(v655 as u32), v606);
																	v665 = orr_r(v660, and_r(v661, clt_r(splat(v657 as u32), v607)));
																	v666 = and_r(v647, v665);
																	v667 = bsl_r(v666, splat(v655 as u32), v606);
																	v668 = bsl_r(v666, splat(v657 as u32), v607);
																	v669 = bsl_r(v666, splat(v644 as u32), v605);
																	(v672, v673, v674, v675, v676) = (v647, v652, v669, v667, v668);
																	break 'b97;
																} else {
																	(v672, v673, v674, v675, v676) = (v59, v604, v605, v606, v607);
																	break 'b97;
																}
															}
															'b107: {
																v677 = bic_r(v628, v672);
																v678 = bic_r(v677, v147);
																v679 = any(&v678);
																if v679 {
																	v681 = i265d4bcb3eaf48ab(cx, fp.wrapping_add(46080), v678, v179, v603);
																	(v695, v696, v697, v698, v699, v700, v701, v702, v703, v704) = (v678, 0u32, v608, v609, v610, v611, v612, v613, v614, v615);
																	'l106: loop {
																		v705 = any(&v695);
																		if v705 {
																			v708 = splat(if ((v696 < v640)) { u32::MAX } else { 0 });
																			v709 = and_r(v695, v708);
																			v710 = any(&v709);
																			if v710 {
																				'b129: {
																					v713 = v636.wrapping_add(v696);
																					v718 = (((v161.wrapping_add(((v164.wrapping_add(4u32.wrapping_mul(v713)) as u64))) as u64)) as *const u32).read_unaligned();
																					v722 = (((v161.wrapping_add(((v718.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v723 = v718.wrapping_add(48u32);
																					v727 = (((v161.wrapping_add(((v718.wrapping_add(20u32) as u64))) as u64)) as *const u32).read_unaligned();
																					v729 = splat(if ((v727 == 0u32)) { u32::MAX } else { 0 });
																					v730 = and_r(v709, v729);
																					v731 = bic_r(v709, v730);
																					v732 = any(&v731);
																					if v732 {
																						v736 = splat(if ((v727 == 2u32)) { u32::MAX } else { 0 });
																						v737 = and_r(v731, v736);
																						v738 = bsl_r(v737, splat(3u32 as u32), splat(0u32 as u32));
																						v739 = orr_r(v730, v737);
																						v740 = bic_r(v731, v739);
																						v744 = (((base_on(&v740, (v161.wrapping_add(((v718.wrapping_add(16u32) as u64))) as u64)) as u64)) as *const u32).read_unaligned();
																						v746 = splat(if ((v744 == 4294967295u32)) { u32::MAX } else { 0 });
																						v747 = bic_r(v740, v746);
																						v749 = bsl_r(v740, bsl_r(v747, splat(2u32 as u32), splat(1u32 as u32)), v738);
																						v752 = v749;
																						break 'b129;
																					} else {
																						v752 = splat(0u32 as u32);
																						break 'b129;
																					}
																				}
																				'b132: {
																					if v681 {
																						v755 = bsl_r(v709, ceq_r(v752, splat(3u32 as u32)), splat(if v681 { u32::MAX } else { 0 }));
																						v758 = v755;
																						break 'b132;
																					} else {
																						v758 = splat(if v681 { u32::MAX } else { 0 });
																						break 'b132;
																					}
																				}
																				'b136: {
																					v759 = v758;
																					v760 = and_r(v709, v759);
																					v761 = bic_r(v709, v760);
																					v762 = bic_r(v761, v147);
																					v763 = any(&v762);
																					if v763 {
																						v766 = (v718.wrapping_add(8u32) as u64);
																						v768 = (((v161.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																						(v782, v783, v784) = (v762, 0u32, splat(4294967295u32 as u32));
																						'l135: loop {
																							'b143: {
																								v785 = any(&v782);
																								if v785 {
																									'b144: {
																										v816 = (v783 < 8u32);
																										if v816 {
																											v820 = bsl_r(v782, ceq_r(v784, splat(4294967295u32 as u32)), splat(if v816 { u32::MAX } else { 0 }));
																											v823 = v820;
																											break 'b144;
																										} else {
																											v823 = splat(if v816 { u32::MAX } else { 0 });
																											break 'b144;
																										}
																									}
																									v824 = v823;
																									v825 = and_r(v782, v824);
																									v826 = any(&v825);
																									if v826 {
																										'b154: {
																											v828 = (v768 != 0u32);
																											if v828 {
																												v836 = (((v161.wrapping_add(((320u32.wrapping_add(4u32.wrapping_mul(13u32.wrapping_add(v783))) as u64))) as u64)) as *const u32).read_unaligned();
																												v838 = bsl_r(v825, splat(if ((v836 == v768)) { u32::MAX } else { 0 }), splat(if v828 { u32::MAX } else { 0 }));
																												v841 = v838;
																												break 'b154;
																											} else {
																												v841 = splat(if v828 { u32::MAX } else { 0 });
																												break 'b154;
																											}
																										}
																										v842 = v841;
																										v843 = and_r(v825, v842);
																										v844 = bsl_r(v843, splat(v783 as u32), v784);
																										v845 = bic_r(v825, v147);
																										v846 = any(&v845);
																										if v846 {
																											v848 = v783.wrapping_add(1u32);
																											(v782, v783, v784) = (v845, v848, v844);
																											continue 'l135;
																										} else {
																											v787 = v844;
																											break 'b143;
																										}
																									} else {
																										v787 = v784;
																										break 'b143;
																									}
																								} else {
																									v787 = v784;
																									break 'b143;
																								}
																							}
																							'b149: {
																								(((v161.wrapping_add(((v718.wrapping_add(44u32) as u64))) as u64)) as *mut u32).write_unaligned((words1(v787)[last(&v762)] as u32));
																								v792 = ceq_r(v787, splat(4294967295u32 as u32));
																								v793 = ceq_r(v752, splat(0u32 as u32));
																								v795 = and_r(v792, v793);
																								v796 = and_r(v762, v795);
																								v798 = bsl_r(v796, add_r(v697, splat(1u32 as u32)), v697);
																								v801 = v161.wrapping_add(((v718.wrapping_add(28u32) as u64)));
																								v802 = (((v801 as u64)) as *const u32).read_unaligned();
																								v804 = cgt_r(splat(v802 as u32), v698);
																								v805 = and_r(v762, v804);
																								v806 = (((base_on(&v805, (v801 as u64)) as u64)) as *const u32).read_unaligned();
																								v807 = bsl_r(v805, splat(v806 as u32), v698);
																								v808 = ib66b28ff471ff25e(cx, fp.wrapping_add(46080), v762, v161, v718);
																								v810 = bsl_r(v762, add_r(v699, splat(v808 as u32)), v699);
																								v811 = v793;
																								v812 = and_r(v762, v811);
																								v813 = bic_r(v762, v811);
																								v814 = any(&v812);
																								if v814 {
																									v852 = bsl_r(v812, add_r(v700, splat(1u32 as u32)), v700);
																									v854 = add_r(splat(v166 as u32), mul_r(splat(4u32 as u32), v700));
																									{ let i = words1(v854); stj_u32(v812, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									v860 = v852;
																									break 'b149;
																								} else {
																									v860 = v700;
																									break 'b149;
																								}
																							}
																							'b157: {
																								v861 = any(&v813);
																								if v861 {
																									'b160: {
																										v864 = ceq_r(v752, splat(1u32 as u32));
																										v865 = and_r(v813, v864);
																										v866 = bic_r(v813, v864);
																										v867 = any(&v865);
																										if v867 {
																											v876 = bsl_r(v865, add_r(v701, splat(1u32 as u32)), v701);
																											v878 = add_r(v595, mul_r(splat(4u32 as u32), v701));
																											{ let i = words1(v878); stj_u32(v865, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																											v884 = v876;
																											break 'b160;
																										} else {
																											v884 = v701;
																											break 'b160;
																										}
																									}
																									v885 = any(&v866);
																									if v885 {
																										'b173: {
																											v887 = ceq_r(v752, splat(2u32 as u32));
																											v888 = v887;
																											v889 = and_r(v866, v888);
																											v890 = any(&v889);
																											if v890 {
																												'b178: {
																													v893 = (fp as u64).wrapping_add(46080);
																													core::ptr::copy((v179 as u64) as *const u8, (v893 as u64) as *mut u8, 24);
																													v895 = (((v893 as u64)) as *const u64).read_unaligned();
																													v899 = (((v895.wrapping_add(((v723.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
																													v900 = (((v893 as u64)) as *const u64).read_unaligned();
																													v902 = (((v900.wrapping_add(v766) as u64)) as *const u32).read_unaligned();
																													v903 = (v899 == v902);
																													v904 = splat(if v903 { u32::MAX } else { 0 });
																													v905 = bic_r(v889, v904);
																													v906 = any(&v905);
																													if v906 {
																														v915 = (((v893 as u64)) as *const u64).read_unaligned();
																														v919 = (((v915.wrapping_add(((v723.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
																														v922 = i9e4d7d775c623fcc(cx, fp.wrapping_add(48640), v905, v893, v899, v902, ((((v919 & 255u32)) == 255u32)));
																														v923 = bsl_r(v905, splat(if v922 { u32::MAX } else { 0 }), splat(if v903 { u32::MAX } else { 0 }));
																														v926 = v923;
																														break 'b178;
																													} else {
																														v926 = splat(if v903 { u32::MAX } else { 0 });
																														break 'b178;
																													}
																												}
																												v927 = bsl_r(v889, v926, v887);
																												v909 = v927;
																												break 'b173;
																											} else {
																												v909 = v887;
																												break 'b173;
																											}
																										}
																										'b181: {
																											v910 = v909;
																											v911 = and_r(v866, v910);
																											v912 = bic_r(v866, v910);
																											v913 = any(&v911);
																											if v913 {
																												v930 = bsl_r(v911, add_r(v702, splat(1u32 as u32)), v702);
																												v932 = add_r(v597, mul_r(splat(4u32 as u32), v702));
																												{ let i = words1(v932); stj_u32(v911, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												v938 = v930;
																												break 'b181;
																											} else {
																												v938 = v702;
																												break 'b181;
																											}
																										}
																										v939 = any(&v912);
																										if v939 {
																											'b186: {
																												v941 = and_r(v912, v888);
																												v942 = bic_r(v912, v888);
																												v943 = any(&v941);
																												if v943 {
																													v947 = bsl_r(v941, add_r(v703, splat(1u32 as u32)), v703);
																													v949 = add_r(v597, mul_r(splat(4u32 as u32), v703));
																													{ let i = words1(v949); stj_u32(v941, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																													v955 = v947;
																													break 'b186;
																												} else {
																													v955 = v703;
																													break 'b186;
																												}
																											}
																											v956 = any(&v942);
																											if v956 {
																												v959 = bsl_r(v942, add_r(v704, splat(1u32 as u32)), v704);
																												v961 = add_r(v599, mul_r(splat(4u32 as u32), v704));
																												{ let i = words1(v961); stj_u32(v942, splat(v713 as u32), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																												(v870, v871, v872, v873) = (v884, v938, v955, v959);
																												break 'b157;
																											} else {
																												(v870, v871, v872, v873) = (v884, v938, v955, v704);
																												break 'b157;
																											}
																										} else {
																											(v870, v871, v872, v873) = (v884, v938, v703, v704);
																											break 'b157;
																										}
																									} else {
																										(v870, v871, v872, v873) = (v884, v702, v703, v704);
																										break 'b157;
																									}
																								} else {
																									(v870, v871, v872, v873) = (v701, v702, v703, v704);
																									break 'b157;
																								}
																							}
																							(v967, v968, v969) = (v762, 0u32, splat(v723 as u32));
																							'l161: loop {
																								'b170: {
																									v970 = any(&v967);
																									if v970 {
																										v975 = splat(if ((v968 < v722)) { u32::MAX } else { 0 });
																										v976 = and_r(v967, v975);
																										v977 = any(&v976);
																										if v977 {
																											v980 = add_r(v969, splat(8u32 as u32));
																											v983 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v976, v980), 1);
																											v988 = bsl_r(v976, add_r(v969, mul_r(splat(4u32 as u32), add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v983)))), v969);
																											v989 = bic_r(v976, v147);
																											v990 = any(&v989);
																											if v990 {
																												v993 = v968.wrapping_add(1u32);
																												(v967, v968, v969) = (v989, v993, v988);
																												continue 'l161;
																											} else {
																												v972 = v988;
																												break 'b170;
																											}
																										} else {
																											v972 = v969;
																											break 'b170;
																										}
																									} else {
																										v972 = v969;
																										break 'b170;
																									}
																								}
																								if v681 {
																									v996 = add_r(v972, splat(12u32 as u32));
																									v998 = add64(splat64(v161 as u64), cat_w(v996, R([vdupq_n_u32(0); 1])));
																									v999 = ld_u32((0u64.wrapping_add((v161 as u64))) as *const u8, ix_on(v762, v996), 1);
																									{ let i = words1(v996); stj_u32(v762, orr_r(v999, splat(16777216u32 as u32)), |j| ((0u64.wrapping_add((v161 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																									(v771, v772, v773, v774, v775, v776, v777, v778) = (v798, v807, v810, v860, v870, v871, v872, v873);
																									break 'b136;
																								} else {
																									(v771, v772, v773, v774, v775, v776, v777, v778) = (v798, v807, v810, v860, v870, v871, v872, v873);
																									break 'b136;
																								}
																							}
																						}
																					} else {
																						(v771, v772, v773, v774, v775, v776, v777, v778) = (v697, v698, v699, v700, v701, v702, v703, v704);
																						break 'b136;
																					}
																				}
																				v779 = bic_r(v709, v147);
																				v780 = any(&v779);
																				if v780 {
																					v1004 = v696.wrapping_add(1u32);
																					(v695, v696, v697, v698, v699, v700, v701, v702, v703, v704) = (v779, v1004, v771, v772, v773, v774, v775, v776, v777, v778);
																					continue 'l106;
																				} else {
																					(v684, v685, v686, v687, v688, v689, v690, v691) = (v771, v772, v773, v774, v775, v776, v777, v778);
																					break 'b107;
																				}
																			} else {
																				(v684, v685, v686, v687, v688, v689, v690, v691) = (v697, v698, v699, v700, v701, v702, v703, v704);
																				break 'b107;
																			}
																		} else {
																			(v684, v685, v686, v687, v688, v689, v690, v691) = (v697, v698, v699, v700, v701, v702, v703, v704);
																			break 'b107;
																		}
																	}
																} else {
																	(v684, v685, v686, v687, v688, v689, v690, v691) = (v608, v609, v610, v611, v612, v613, v614, v615);
																	break 'b107;
																}
															}
															v692 = bic_r(v628, v147);
															v693 = any(&v692);
															if v693 {
																v1007 = v603.wrapping_add(1u32);
																(v602, v603, v604, v605, v606, v607, v608, v609, v610, v611, v612, v613, v614, v615) = (v692, v1007, v673, v674, v675, v676, v684, v685, v686, v687, v688, v689, v690, v691);
																continue 'l78;
															} else {
																(v618, v619, v620, v621, v622, v623, v624) = (v673, v685, v684, v686, v674, v675, v676);
																break 'b89;
															}
														} else {
															(v618, v619, v620, v621, v622, v623, v624) = (v604, v609, v608, v610, v605, v606, v607);
															break 'b89;
														}
													} else {
														(v618, v619, v620, v621, v622, v623, v624) = (v604, v609, v608, v610, v605, v606, v607);
														break 'b89;
													}
												}
												if v149 {
													'b104: {
														v1010 = v161.wrapping_add(476u64);
														v1011 = ibb91816e976a488a(cx, fp.wrapping_add(46080), v148, v161, v162);
														(((v1010 as u64)) as *mut u32).write_unaligned(v1011);
														(((v161.wrapping_add(460u64) as u64)) as *mut u32).write_unaligned((words1(v618)[last(&v148)] as u32));
														(((v161.wrapping_add(496u64) as u64)) as *mut u32).write_unaligned((words1(v619)[last(&v148)] as u32));
														(((v161.wrapping_add(500u64) as u64)) as *mut u32).write_unaligned((words1(v411)[last(&v148)] as u32));
														(((v165 as u64)) as *mut u32).write_unaligned(v166);
														(((v161.wrapping_add(512u64) as u64)) as *mut u32).write_unaligned((words1(v412)[last(&v148)] as u32));
														(((v161.wrapping_add(516u64) as u64)) as *mut u32).write_unaligned((words1(v595)[last(&v148)] as u32));
														(((v161.wrapping_add(520u64) as u64)) as *mut u32).write_unaligned((words1(v413)[last(&v148)] as u32));
														(((v161.wrapping_add(524u64) as u64)) as *mut u32).write_unaligned((words1(v597)[last(&v148)] as u32));
														(((v161.wrapping_add(528u64) as u64)) as *mut u32).write_unaligned((words1(v415)[last(&v148)] as u32));
														(((v161.wrapping_add(532u64) as u64)) as *mut u32).write_unaligned((words1(v599)[last(&v148)] as u32));
														(((v161.wrapping_add(508u64) as u64)) as *mut u32).write_unaligned((words1(v620)[last(&v148)] as u32));
														(((v161.wrapping_add(536u64) as u64)) as *mut u32).write_unaligned((words1(v414)[last(&v148)] as u32));
														(((v161.wrapping_add(540u64) as u64)) as *mut u32).write_unaligned((words1(v621)[last(&v148)] as u32));
														v1039 = cne_r(v622, splat(0u32 as u32));
														v1040 = and_r(v148, v1039);
														v1041 = any(&v1040);
														if v1041 {
															(((v161.wrapping_add(464u64) as u64)) as *mut u32).write_unaligned((words1(v622)[last(&v1040)] as u32));
															(((v161.wrapping_add(468u64) as u64)) as *mut i32).write_unaligned((words1(v623)[last(&v1040)] as i32));
															(((v161.wrapping_add(472u64) as u64)) as *mut u32).write_unaligned((words1(v624)[last(&v1040)] as u32));
															break 'b104;
														} else {
															break 'b104;
														}
													}
													v1052 = v117.wrapping_add(412u64);
													v1053 = (((v173 as u64)) as *const u32).read_unaligned();
													(((v1052 as u64)) as *mut u32).write_unaligned(v1053.wrapping_sub(320u32));
													v1057 = cne_r(v618, splat(0u32 as u32));
													v1058 = and_r(v148, v1057);
													v1059 = any(&v1058);
													if v1059 {
														(((v118 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(2147483648u32 as u32), v622))[last(&v1058)] as u32));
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
									}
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
}

/// `merge_place`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0102ef5eed9cf79(cx: Cx) {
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
	let mut v34: u64;
	let mut v35: u64;
	let mut v38: u32;
	let mut v42: u32;
	let mut v47: u32;
	let mut v52: u32;
	let mut v66: u32;
	let mut v67: R<1>;
	let mut v68: u32;
	let mut v56: u32;
	let mut v61: u32;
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
	i6a9ffccd3f42f6bd(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wv_value`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia012ff9781656376(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<2>, a4: R<1>, a5: R<1>) -> R<2> {
	let mut v1: R<1>;
	let mut v17: R<1>;
	let mut v19: R<1>;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v24: R<1>;
	let mut v25: R<1>;
	let mut v26: bool;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: bool;
	let mut v34: R<2>;
	let mut v37: R<2>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v47: R<1>;
	let mut v52: R<2>;
	let mut v54: R<2>;
	let mut v55: R<1>;
	let mut v58: R<1>;
	let mut v59: R<2>;
	let mut v60: R<1>;
	let mut v61: bool;
	let mut v63: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v80: R<1>;
	let mut v81: R<1>;
	let mut v84: R<1>;
	let mut v85: R<2>;
	let mut v86: R<2>;
	'b5: {
		v1 = k;
		v17 = and_r(a5, splat(255u32 as u32));
		v19 = and_r(R([{ let r = 0usize; vshlq_u32(a5.0[r], vdupq_n_s32(-(((8u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v21 = and_r(R([{ let r = 0usize; vshlq_u32(a5.0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(255u32 as u32));
		v23 = ceq_r(v19, splat(255u32 as u32));
		v24 = and_r(v1, v23);
		v25 = bic_r(v1, v24);
		v26 = any(&v25);
		if v26 {
			'b6: {
				v29 = ceq_r(v19, splat(253u32 as u32));
				v30 = and_r(v25, v29);
				v31 = any(&v30);
				if v31 {
					v37 = lda_u64_o(add64(a1, splat64(32u64 as u64)), v30);
					v38 = add_r(splat(4u32 as u32), v17);
					v40 = lda_u32(add64(a3, splat64(324u64 as u64)), v30);
					v47 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v40, a4), v38))), R([vdupq_n_u32(0); 1]))), v30);
					v52 = lda_u64_o(add64(v37, cat_w(add_r(splat(384u32 as u32), mul_r(splat(16u32 as u32), v47)), R([vdupq_n_u32(0); 1]))), v30);
					v54 = bsl_w(v30, v52, a2);
					v55 = orr_r(v24, v30);
					(v58, v59) = (v55, v54);
					break 'b6;
				} else {
					(v58, v59) = (v24, a2);
					break 'b6;
				}
			}
			v60 = bic_r(v25, v58);
			v61 = any(&v60);
			if v61 {
				'b11: {
					v63 = ceq_r(v19, splat(6u32 as u32));
					v66 = orr_r(v63, ceq_r(v17, splat(255u32 as u32)));
					v67 = bic_r(v60, v66);
					v68 = any(&v67);
					if v68 {
						v71 = add_r(splat(4u32 as u32), v17);
						v73 = lda_u32(add64(a3, splat64(324u64 as u64)), v67);
						v80 = lda_u32_o(add64(a3, cat_w(add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(v73, a4), v71))), R([vdupq_n_u32(0); 1]))), v67);
						v81 = bsl_r(v67, v80, splat(0u32 as u32));
						v84 = v81;
						break 'b11;
					} else {
						v84 = splat(0u32 as u32);
						break 'b11;
					}
				}
				v85 = ic6f3aa79d9ce9aee(cx, fp.wrapping_add(3072), v60, a0, a1, a2, v19, v84, v21);
				v86 = bsl_w(v60, v85, v59);
				v34 = v86;
				break 'b5;
			} else {
				v34 = v59;
				break 'b5;
			}
		} else {
			v34 = a2;
			break 'b5;
		}
	}
	return v34;
}

/// `change_rows_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia034ed5cc2b408a5(cx: Cx) {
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
	idb23f48b6d8948bd(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `refs_header_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0358375299e4627(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v52: R<2>;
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
	let mut v89: R<1>;
	let mut v94: u32;
	let mut v96: R<1>;
	let mut v97: R<1>;
	let mut v98: R<1>;
	let mut v99: bool;
	let mut v102: u32;
	let mut v103: u64;
	v5 = k;
	v44 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v46 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v47 = (((a3 as u64)) as *const u32).read_unaligned();
	v48 = (fp as u64).wrapping_add(7936);
	v49 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v5, v48.wrapping_sub(v49));
	v52 = fla((fp as u64).wrapping_add(7936), 176);
	v53 = (l64(v52)[first(&v5) & 7] as u64);
	core::ptr::copy((v53 as u64) as *const u8, (v48 as u64) as *mut u8, 176);
	v55 = i1589d6829c219f01(cx, fp.wrapping_add(20480), v5, a27);
	if ((v55 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v59 = i31c96e1c255d59d3(cx, fp.wrapping_add(20480), v5, v55);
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
				v102 = (((v63.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v103 = i3da52405010071fc(cx, fp.wrapping_add(20480), v98, v48, v102);
				i83043dc7b5b1af72(cx, fp.wrapping_add(20480), v98, v103, v66.wrapping_add(0u64), 30u32);
				return ;
			} else {
				return ;
			}
		}
	}
}

/// `consolidate_rowsout_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0425f5dce419129(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v55: R<2>;
	let mut v56: u64;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v61: R<1>;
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
	let mut v110: R<1>;
	let mut v121: R<1>;
	let mut v117: u32;
	let mut v119: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v123: R<1>;
	let mut v128: u64;
	let mut v129: u32;
	let mut v134: R<1>;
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
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v51.wrapping_sub(v52));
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
				v69 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v61, v67);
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
								v123 = bsl_r(v61, ceq_r(v121, R([vdupq_n_u32(0); 1])), splat(if v96 { u32::MAX } else { 0 }));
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
								v143 = i95a67907cec88cd1(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
								v146 = v143;
								break 'b25;
							} else {
								v146 = v43;
								break 'b25;
							}
						}
						v148 = (words1(bsl_r(v134, splat(0u32 as u32), splat(v146 as u32)))[first(&v61) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v61, v89, v148);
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v61);
		return ;
	} else {
		return ;
	}
}

/// `rr_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0459935ea52d69b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: u32) -> R<1> {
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
	v15 = i397c3a4202f9063d(cx, fp.wrapping_add(2560), v0, v12, v13, v14, a1);
	(v17, v18, v19, v20) = (v0, v15, splat(v10 as u32), v4);
	'l1: loop {
		'b6: {
			v21 = any(&v17);
			if v21 {
				v29 = cne_r(v18, splat(4294967295u32 as u32));
				v30 = and_r(v17, v29);
				v31 = any(&v30);
				if v31 {
					v34 = id09516735a995677(cx, fp.wrapping_add(2560), v30, a0, v18);
					v39 = ceq_r(R([{ let r = 0usize; vshlq_u32(and_r(v34, splat(((!2147483648u32)) as u32)).0[r], vdupq_n_s32(-(((16u32 as u32) % 32) as i32))) }]), splat(a2 as u32));
					v40 = and_r(v30, v39);
					v41 = bsl_r(v40, v18, v19);
					v42 = orr_r(v20, v40);
					v43 = bic_r(v30, v42);
					v44 = any(&v43);
					if v44 {
						v47 = i01a2d4bcfe8745e1(cx, fp.wrapping_add(1536), v43, a0, a1, v18);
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

/// `chg_next`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia06923843767de1e(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u64) -> u32 {
	let mut v1: R<1>;
	let mut v6: R<1>;
	let mut v20: u32;
	let mut v23: u64;
	let mut v25: u32;
	let mut v27: u32;
	let mut v29: u32;
	let mut v31: u32;
	let mut v33: R<1>;
	let mut v34: u32;
	let mut v35: u32;
	let mut v43: R<1>;
	let mut v38: R<1>;
	let mut v39: u32;
	let mut v45: u32;
	let mut v40: R<1>;
	let mut v41: bool;
	let mut v48: u32;
	let mut v50: u32;
	let mut v54: u32;
	let mut v55: bool;
	let mut v63: u32;
	let mut v64: bool;
	let mut v67: bool;
	let mut v58: bool;
	let mut v101: u32;
	let mut v70: u32;
	let mut v71: u32;
	let mut v79: u32;
	let mut v82: u32;
	let mut v87: u32;
	let mut v92: u32;
	let mut v98: u32;
	let mut v105: u32;
	let mut v106: u32;
	let mut v114: u32;
	let mut v119: u32;
	let mut v123: u32;
	let mut v129: u32;
	let mut v135: u32;
	let mut v145: u32;
	let mut v146: u32;
	let mut v150: u32;
	let mut v158: u32;
	let mut v162: u32;
	let mut v163: R<1>;
	v1 = k;
	v6 = R([vdupq_n_u32(0); 1]);
	v20 = 0u32;
	v23 = (((a0 as u64)) as *const u64).read_unaligned();
	v25 = (((a0.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v27 = (((a0.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v29 = (((a0.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v31 = (((a0.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
	(v33, v34) = (v6, v20);
	'l1: loop {
		'b4: {
			v35 = (((a1 as u64)) as *const u32).read_unaligned();
			if ((v35 == 4294967295u32)) {
				v43 = orr_r(v33, v1);
				(v38, v39) = (v43, 4294967295u32);
				break 'b4;
			} else {
				'b11: {
					v45 = (((a3 as u64)) as *const u32).read_unaligned();
					if ((v45 == 4294967295u32)) {
						'b12: {
							v48 = (((a1 as u64)) as *const u32).read_unaligned();
							v50 = 2784u32.wrapping_add(16u32.wrapping_mul(v48));
							v54 = (((v23.wrapping_add(((v50.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							v55 = (v54 == 0u32);
							if v55 {
								v63 = (((v23.wrapping_add(((v50.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
								v64 = (v63 > 0u32);
								v67 = v64;
								break 'b12;
							} else {
								v67 = v55;
								break 'b12;
							}
						}
						if ((!v67)) {
							v70 = (((a1 as u64)) as *const u32).read_unaligned();
							v71 = 2u32.wrapping_mul(v25);
							v79 = (((v23.wrapping_add(((v29.wrapping_add(4u32.wrapping_mul(v71.wrapping_add(v27.wrapping_mul(1u32)).wrapping_add(v70))) as u64))) as u64)) as *const u32).read_unaligned();
							(((a1 as u64)) as *mut u32).write_unaligned(v79);
							(v38, v39) = (v33, v34);
							break 'b4;
						} else {
							v82 = (((a1 as u64)) as *const u32).read_unaligned();
							v87 = (((v23.wrapping_add(((2784u32.wrapping_add(16u32.wrapping_mul(v82)) as u64))) as u64)) as *const u32).read_unaligned();
							v92 = (((v23.wrapping_add(((v31.wrapping_add(4u32.wrapping_mul(v87)) as u64))) as u64)) as *const u32).read_unaligned();
							(((a2 as u64)) as *mut u32).write_unaligned(v92.wrapping_add(48u32));
							v98 = (((v23.wrapping_add(((v92.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
							(((a3 as u64)) as *mut u32).write_unaligned(v98);
							break 'b11;
						}
					} else {
						break 'b11;
					}
				}
				v58 = any(&v1);
				if v58 {
					v101 = (((a3 as u64)) as *const u32).read_unaligned();
					if ((v101 == 0u32)) {
						v105 = (((a1 as u64)) as *const u32).read_unaligned();
						v106 = 2u32.wrapping_mul(v25);
						v114 = (((v23.wrapping_add(((v29.wrapping_add(4u32.wrapping_mul(v106.wrapping_add(v27.wrapping_mul(1u32)).wrapping_add(v105))) as u64))) as u64)) as *const u32).read_unaligned();
						(((a1 as u64)) as *mut u32).write_unaligned(v114);
						(((a3 as u64)) as *mut u32).write_unaligned(4294967295u32);
						(v38, v39) = (v33, v34);
						break 'b4;
					} else {
						if v58 {
							v119 = (((a2 as u64)) as *const u32).read_unaligned();
							v123 = (((v23.wrapping_add(((v119.wrapping_add(8u32) as u64))) as u64)) as *const u32).read_unaligned();
							(((a2 as u64)) as *mut u32).write_unaligned(v119.wrapping_add(4u32.wrapping_mul(8u32.wrapping_add(4u32.wrapping_mul(v123)))));
							v129 = (((a3 as u64)) as *const u32).read_unaligned();
							(((a3 as u64)) as *mut u32).write_unaligned(v129.wrapping_sub(1u32));
							v135 = (((v23.wrapping_add(((v119.wrapping_add(12u32) as u64))) as u64)) as *const u32).read_unaligned();
							if ((((v135 & 255u32)) != 255u32)) {
								(v38, v39) = (v33, v34);
								break 'b4;
							} else {
								if v58 {
									v145 = (((v23.wrapping_add(((v119.wrapping_add(4u32) as u64))) as u64)) as *const u32).read_unaligned();
									v146 = i002423e5ccfb5acb(cx, fp.wrapping_add(2560), v1, a0, v145);
									if ((v146 != 4294967295u32)) {
										v150 = 2u32.wrapping_mul(v25);
										v158 = (((v23.wrapping_add(((v29.wrapping_add(4u32.wrapping_mul(v150.wrapping_add(v27.wrapping_mul(2u32)).wrapping_add(v146))) as u64))) as u64)) as *const u32).read_unaligned();
										if ((v158 != 0u32)) {
											v162 = if any(&v1) { v146 } else { v34 };
											v163 = orr_r(v33, v1);
											(v38, v39) = (v163, v162);
											break 'b4;
										} else {
											(v38, v39) = (v33, v34);
											break 'b4;
										}
									} else {
										(v38, v39) = (v33, v34);
										break 'b4;
									}
								} else {
									(v38, v39) = (v33, v34);
									break 'b4;
								}
							}
						} else {
							(v38, v39) = (v33, v34);
							break 'b4;
						}
					}
				} else {
					(v38, v39) = (v33, v34);
					break 'b4;
				}
			}
		}
		v40 = bic_r(v1, v38);
		v41 = any(&v40);
		if v41 {
			(v33, v34) = (v38, v39);
			continue 'l1;
		} else {
			return v39;
		}
	}
}

/// `sk_log2_q30`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia070d71a2f4f9226(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>) -> R<2> {
	let mut v5: R<1>;
	let mut v10: R<2>;
	let mut v13: R<2>;
	let mut v15: R<2>;
	let mut v17: R<2>;
	let mut v18: R<2>;
	let mut v19: u32;
	let mut v21: R<2>;
	let mut v22: R<2>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<2>;
	let mut v30: R<2>;
	let mut v31: bool;
	let mut v36: u32;
	v5 = k;
	v10 = { let w0 = l64(a0); r64({ let mut _o = [0u64; 8]; let mut j = 0usize; while j < 8 { _o[j] = ((((w0[j] as u64)).leading_zeros() as u64) as u64); j += 1; } _o }) };
	v13 = sub64(splat64(63u64 as u64), cat_w((lo::<1, 2>(v10)), R([vdupq_n_u32(0); 1])));
	v15 = shrv64(shl64(a0, (30u64 as u32) % 64), and_r(lo::<1, 2>(v13), splat(63)));
	(v17, v18, v19) = (v15, splat64(0u64 as u64), 0u32);
	'l1: loop {
		'b6: {
			v21 = shr64(mul64(v17, v17), (30u64 as u32) % 64);
			v22 = shl64(v18, (1u64 as u32) % 64);
			v25 = ge64(v21, splat64(1u64.wrapping_shl(31u64 as u32) as u64));
			v26 = and_r(v5, v25);
			v28 = bsl_w(v26, shr64(v21, (1u64 as u32) % 64), v21);
			v30 = bsl_w(v26, orr_r(v22, splat64(1u64 as u64)), v22);
			v31 = any(&v5);
			if v31 {
				v36 = v19.wrapping_add(1u32);
				if v31 {
					if ((v36 < 30u32)) {
						(v17, v18, v19) = (v28, v30, v36);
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
		return orr_r(shl64(v13, (30u64 as u32) % 64), v30);
	}
}

/// `clif_f17_first_child`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia07ac0dc5e4e9cb1(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: u64;
	let mut v13: R<1>;
	let mut v14: R<1>;
	let mut v15: R<1>;
	let mut v16: u64;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v28: R<1>;
	let mut v32: R<1>;
	let mut v30: R<1>;
	'b3: {
		v0 = k;
		v7 = (l64(a0)[first(&v0) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v0, v9);
		v11 = (l64(a1)[first(&v0) & 7] as u64);
		v13 = eq64(a1, splat64(v11 as u64));
		v14 = bic_r(v0, v13);
		v15 = orr_r(v10, v14);
		v16 = (l64(a2)[first(&v0) & 7] as u64);
		v18 = eq64(a2, splat64(v16 as u64));
		v19 = bic_r(v0, v18);
		v20 = orr_r(v15, v19);
		v21 = any(&v20);
		if v21 {
			v23 = ib6a51f049ef18e3c(cx, fp.wrapping_add(1536), v0, a0, a1, a2, a3);
			v25 = cgt_r(v23, splat(1u32 as u32));
			v26 = bic_r(v0, v25);
			v28 = bsl_r(v26, splat(4294967295u32 as u32), add_r(a3, splat(1u32 as u32)));
			v32 = v28;
			break 'b3;
		} else {
			v30 = i86a3ba5dfe0522ab(cx, fp.wrapping_add(0), v0, v7, v11, v16, a3);
			v32 = v30;
			break 'b3;
		}
	}
	return v32;
}

/// `consolidate_enckeys`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia08ee6854d74b48a(cx: Cx) {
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
	i758ce541b3d8f03f(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `part_of`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia0c4c2739b7a7418(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<2> {
	let mut v2: R<1>;
	let mut v11: R<2>;
	let mut v13: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: bool;
	let mut v19: R<2>;
	let mut v21: R<1>;
	let mut v26: R<1>;
	let mut v27: R<2>;
	let mut v28: R<2>;
	let mut v31: R<2>;
	'b3: {
		v2 = k;
		v11 = lda_u64_o(add64(a0, splat64(184u64 as u64)), v2);
		v13 = lda_u32_o(add64(v11, splat64(4u64 as u64)), v2);
		v15 = ceq_r(v13, splat(4294967295u32 as u32));
		v16 = bic_r(v2, v15);
		v17 = any(&v16);
		if v17 {
			v19 = lda_u64(a1, v16);
			v21 = lda_u32(add64(a1, splat64(36u64 as u64)), v16);
			v26 = lda_u32_o(add64(v19, cat_w(add_r(v21, mul_r(splat(4u32 as u32), a2)), R([vdupq_n_u32(0); 1]))), v16);
			v27 = i070bafb0b05ae229(cx, fp.wrapping_add(10240), v16, a0, v26, v13);
			v28 = bsl_w(v16, v27, splat64((0i64 as i64) as u64));
			v31 = v28;
			break 'b3;
		} else {
			v31 = splat64((0i64 as i64) as u64);
			break 'b3;
		}
	}
	return v31;
}

