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
pub(super) unsafe fn ia9bad48c3b656691(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = id14c87d613d25db1(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `consolidate_stats_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9bb9c18af46ceda(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
								v143 = i66ad24d66b2b7d06(cx, fp.wrapping_add(20480), v112, v51, v139, a2.wrapping_add(((v82.wrapping_mul(v50) as u64))), v89, v90);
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

/// `anti_rows_clear_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9bfdc3a54fe401d(cx: Cx) {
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
	ic30cc225ff48ff89(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `wv_counts`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn ia9f95d7cc8b66d90(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>, a4: u32) -> R<1> {
	let mut v1: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v22: u32;
	let mut v26: R<1>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v34: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v57: R<1>;
	'b3: {
		v1 = k;
		v15 = i475c7a9cc94008ae(cx, fp.wrapping_add(2048), v1, a0, splat64(a1 as u64), splat64(a2 as u64), a3, a4);
		v16 = ceq_r(v15, splat(4294967295u32 as u32));
		v17 = v16;
		v18 = bic_r(v1, v17);
		v19 = any(&v18);
		if v19 {
			v22 = (((a2.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
			v26 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(v22 as u32), a3), splat(0u32 as u32))));
			v29 = ldg_u32_o((0u64.wrapping_add((a2 as u64))) as *const u8, ix_on(v18, v26), 1);
			v30 = i175e70350fa30a40(cx, fp.wrapping_add(2048), v18, a0, v29, splat(a4 as u32));
			v34 = lda_u32_o(add64(a0, cat_w(add_r(v30, splat(12u32 as u32)), R([vdupq_n_u32(0); 1]))), v18);
			v38 = bsl_r(v18, ceq_r(cne_r(and_r(v34, splat(16777216u32 as u32)), splat(0u32 as u32)), R([vdupq_n_u32(0); 1])), v16);
			v41 = v38;
			break 'b3;
		} else {
			v41 = v16;
			break 'b3;
		}
	}
	'b6: {
		v42 = v41;
		v43 = and_r(v1, v42);
		v44 = bic_r(v1, v43);
		v45 = any(&v44);
		if v45 {
			v50 = add_r(splat(384u32 as u32), mul_r(splat(4u32 as u32), add_r(mul_r(splat(8u32 as u32), v15), splat(7u32 as u32))));
			v53 = ldg_u32_o((0u64.wrapping_add((a1 as u64))) as *const u8, ix_on(v44, v50), 1);
			v54 = bsl_r(v44, v53, splat(4294967295u32 as u32));
			v57 = v54;
			break 'b6;
		} else {
			v57 = splat(4294967295u32 as u32);
			break 'b6;
		}
	}
	return v57;
}

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa03f4d9cea8e1aa(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: bool;
	let mut v10: u32;
	let mut v11: u64;
	let mut v21: R<1>;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v23: R<1>;
	let mut v25: R<1>;
	'b3: {
		v1 = k;
		v8 = ((((a0.wrapping_add(64u64) as u64)) as *const u8).read_unaligned() != 0);
		v10 = (((a0.wrapping_add(44u64) as u64)) as *const u32).read_unaligned();
		v11 = (((a0 as u64)) as *const u64).read_unaligned();
		if ((!v8)) {
			v21 = splat(if true { u32::MAX } else { 0 });
			break 'b3;
		} else {
			v15 = sub_r(a1, splat(v10 as u32));
			v16 = iadb44487dcdbb175(cx, fp.wrapping_add(3584), v1, v11, v15);
			v17 = v16;
			v18 = and_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				v23 = ia159b13efcc5ed9d(cx, fp.wrapping_add(3584), v18, v11, v15);
				v25 = bsl_r(v18, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v23.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v16);
				v21 = v25;
				break 'b3;
			} else {
				v21 = v16;
				break 'b3;
			}
		}
	}
	return v21;
}

/// `clif_f17_length`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa2371837cf5c700(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: u64, a2: u64, a3: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v8: R<2>;
	let mut v10: R<1>;
	let mut v12: R<1>;
	v1 = k;
	v8 = ie4110da55625581c(cx, fp.wrapping_add(2048), v1, a0, splat64(a1 as u64), splat64(a2 as u64), a3);
	v10 = lo::<1, 2>(shr64(v8, (32u64 as u32) % 64));
	v12 = i7e17cbdf209b10e7(cx, fp.wrapping_add(2048), v1, a0, splat64(a1 as u64), splat64(a2 as u64), v10, (lo::<1, 2>(v8)), 2u32, 3u32, a3);
	return v12;
}

/// `k0_text`, called.
#[inline]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa64c152b94178e4(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>) -> R<2> {
	let mut v0: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v12: R<1>;
	v0 = k;
	v7 = (((a0.wrapping_add(16u64) as u64)) as *const u64).read_unaligned();
	v9 = add_r(splat(328u32 as u32), mul_r(splat(8u32 as u32), a1));
	v12 = ldg_u32_o((0u64.wrapping_add((v7 as u64))) as *const u8, ix_on(v0, v9), 1);
	return cat_w(v12, R([vdupq_n_u32(0); 1]));
}

/// `clif_f17_parent`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaa75c2bf5366e76a(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<2>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v14: u32;
	let mut v17: R<2>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v25: R<1>;
	let mut v28: R<1>;
	let mut v29: R<2>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v37: R<1>;
	let mut v38: R<1>;
	let mut v40: R<2>;
	let mut v41: R<1>;
	let mut v43: R<1>;
	let mut v44: R<1>;
	let mut v45: bool;
	let mut v58: R<1>;
	let mut v59: R<1>;
	let mut v60: R<1>;
	let mut v49: R<1>;
	let mut v61: bool;
	let mut v50: R<1>;
	let mut v53: R<1>;
	let mut v54: R<1>;
	let mut v63: R<1>;
	let mut v64: u32;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: u64;
	let mut v69: u64;
	let mut v70: u64;
	let mut v71: u32;
	let mut v72: u32;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v76: R<1>;
	'b4: {
		v2 = k;
		v14 = 0u32;
		v17 = ie4110da55625581c(cx, fp.wrapping_add(3584), v2, a0, a1, a2, a3);
		v19 = lo::<1, 2>(shr64(v17, (32u64 as u32) % 64));
		v20 = lo::<1, 2>(v17);
		v25 = lda_u32_o(add64(a1, splat64((((40u32.checked_div(4u32).unwrap_or(0) as u64)).wrapping_mul(4u64)) as u64)), v2);
		v28 = add_r(add_r(splat(4u32 as u32), mul_r(splat(3u32 as u32), v25)), v20);
		v29 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(5632), v2, a0, v19, v28, 1u32);
		v30 = lo::<1, 2>(v29);
		v31 = cge_r(v30, splat(240u32 as u32));
		v34 = and_r(v31, cne_r(v30, splat(255u32 as u32)));
		v35 = bic_r(v2, v34);
		v37 = bsl_r(v35, splat(0u32 as u32), sub_r(v30, splat(239u32 as u32)));
		v38 = sub_r(a3, v37);
		v40 = if32e2fa59b1bf1d8(cx, fp.wrapping_add(5632), v2, a0, v19, sub_r(v28, v37), 1u32);
		v41 = lo::<1, 2>(v40);
		v43 = ceq_r(v41, splat(255u32 as u32));
		v44 = and_r(v2, v43);
		v45 = any(&v44);
		if v45 {
			(v58, v59, v60) = (v44, v44, splat(v14 as u32));
			'l3: loop {
				v61 = any(&v58);
				if v61 {
					v63 = iota(cx.lid0 % 32);
					v64 = (words1(v63)[first(&v58) & 7] as u32);
					v66 = ceq_r(v63, splat(v64 as u32));
					v67 = and_r(v58, v66);
					v68 = (l64(a0)[first(&v67) & 7] as u64);
					v69 = (l64(a1)[first(&v67) & 7] as u64);
					v70 = (l64(a2)[first(&v67) & 7] as u64);
					v71 = (words1(v38)[first(&v67) & 7] as u32);
					v72 = i75292d8800a24250(cx, fp.wrapping_add(3584), v67, v68, v69, v70, 4u32, v71);
					v73 = bsl_r(v67, splat(v72 as u32), v60);
					v74 = bic_r(v58, v67);
					(v58, v59, v60) = (v74, v67, v73);
					continue 'l3;
				} else {
					v76 = bsl_r(v44, v60, v41);
					v49 = v76;
					break 'b4;
				}
			}
		} else {
			v49 = v41;
			break 'b4;
		}
	}
	v50 = ceq_r(v49, splat(0u32 as u32));
	v53 = orr_r(v50, cgt_r(v49, v38));
	v54 = bic_r(v2, v53);
	return bsl_r(v54, sub_r(v38, v49), splat(4294967295u32 as u32));
}

/// `enc_run_start`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaa86f59ec2a956b(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v10: R<1>;
	let mut v15: u32;
	let mut v16: i64;
	let mut v18: R<2>;
	let mut v19: R<2>;
	let mut v20: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v55: R<1>;
	let mut v56: R<1>;
	let mut v57: bool;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v65: R<1>;
	let mut v71: R<1>;
	let mut v73: R<1>;
	let mut v74: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: R<1>;
	let mut v34: R<1>;
	let mut v35: R<1>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v40: R<1>;
	let mut v46: R<1>;
	let mut v48: R<1>;
	let mut v49: R<1>;
	let mut v50: R<1>;
	let mut v51: bool;
	let mut v81: R<2>;
	let mut v84: R<2>;
	let mut v85: R<2>;
	let mut v87: R<1>;
	let mut v88: R<1>;
	let mut v89: R<2>;
	let mut v90: R<1>;
	let mut v91: R<1>;
	let mut v92: R<1>;
	let mut v93: bool;
	let mut v101: R<1>;
	let mut v102: R<1>;
	let mut v103: bool;
	let mut v95: R<1>;
	let mut v96: R<1>;
	let mut v106: R<2>;
	let mut v107: R<1>;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v113: R<1>;
	let mut v114: R<1>;
	let mut v115: R<1>;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v119: R<1>;
	let mut v120: R<1>;
	let mut v121: R<2>;
	let mut v122: bool;
	let mut v97: R<1>;
	let mut v125: R<1>;
	v1 = k;
	v10 = R([vdupq_n_u32(0); 1]);
	v15 = 0u32;
	v16 = 0i64;
	v18 = lda_u64_o(add64(a0, splat64(248u64 as u64)), v1);
	v19 = add64(a1, splat64(20u64 as u64));
	v20 = lda_u32(v19, v1);
	v23 = R(core::array::from_fn(|r| vshlq_u32(sub_r(add_r(v20, splat(128u32 as u32)), splat(1u32 as u32)).0[r], vdupq_n_s32(-7))));
	(v25, v26, v27) = (v1, v23, splat(0u32 as u32));
	'l1: loop {
		'b6: {
			v28 = any(&v25);
			if v28 {
				v55 = cgt_r(sub_r(v26, v27), splat(1u32 as u32));
				v56 = and_r(v25, v55);
				v57 = any(&v56);
				if v57 {
					v61 = R(core::array::from_fn(|r| vshlq_u32(add_r(v27, v26).0[r], vdupq_n_s32(-1))));
					v63 = lda_u32(add64(a1, splat64(24u64 as u64)), v56);
					v65 = lda_u32(add64(a1, splat64(28u64 as u64)), v56);
					v71 = lda_u32(add64(v18, cat_w(add_r(add_r(v63, mul_r(v61, v65)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v56);
					v73 = cle_r(v71, a2);
					v74 = and_r(v56, v73);
					v75 = bic_r(v56, v73);
					v76 = bsl_r(v74, v61, v27);
					v77 = bsl_r(v75, v61, v26);
					(v25, v26, v27) = (v56, v77, v76);
					continue 'l1;
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		'b9: {
			v30 = mul_r(v27, splat(128u32 as u32));
			v31 = lda_u32(v19, v1);
			v32 = add_r(v30, splat(128u32 as u32));
			v34 = clt_r(v31, v32);
			v35 = bic_r(v1, v34);
			v36 = bsl_r(v35, v32, v31);
			v38 = lda_u32(add64(a1, splat64(24u64 as u64)), v1);
			v40 = lda_u32(add64(a1, splat64(28u64 as u64)), v1);
			v46 = lda_u32_o(add64(v18, cat_w(add_r(add_r(v38, mul_r(v27, v40)), splat(60u32 as u32)), R([vdupq_n_u32(0); 1]))), v1);
			v48 = cgt_r(v30, splat(0u32 as u32));
			v49 = and_r(v1, v48);
			v50 = bic_r(v1, v48);
			v51 = any(&v49);
			if v51 {
				v81 = i1fcac729088e0ea9(cx, fp.wrapping_add(15872), v49, a0, a1, sub_r(v30, splat(1u32 as u32)));
				v84 = v81;
				break 'b9;
			} else {
				v84 = splat64(v16 as u64);
				break 'b9;
			}
		}
		v85 = bsl_w(v50, splat64((0i64 as i64) as u64), v84);
		(v87, v88, v89, v90, v91, v92) = (v1, v30, v85, v46, splat(v15 as u32), v10);
		'l10: loop {
			'b15: {
				v93 = any(&v87);
				if v93 {
					v101 = clt_r(v88, v36);
					v102 = and_r(v87, v101);
					v103 = any(&v102);
					if v103 {
						v106 = i1fcac729088e0ea9(cx, fp.wrapping_add(15872), v102, a0, a1, v88);
						v107 = ceq_r(v88, splat(0u32 as u32));
						v110 = orr_r(v107, ne64(v106, v89));
						v111 = and_r(v102, v110);
						v113 = ceq_r(v90, a2);
						v114 = and_r(v111, v113);
						v115 = bsl_r(v114, v88, v91);
						v116 = orr_r(v92, v114);
						v117 = bic_r(v111, v116);
						v119 = bsl_r(v117, add_r(v90, splat(1u32 as u32)), v90);
						v120 = bic_r(v102, v116);
						v121 = bsl_w(v120, v106, v89);
						v122 = any(&v120);
						if v122 {
							v125 = add_r(v88, splat(1u32 as u32));
							(v87, v88, v89, v90, v91, v92) = (v120, v125, v121, v119, v115, v116);
							continue 'l10;
						} else {
							(v95, v96) = (v116, v115);
							break 'b15;
						}
					} else {
						(v95, v96) = (v92, v91);
						break 'b15;
					}
				} else {
					(v95, v96) = (v92, v91);
					break 'b15;
				}
			}
			v97 = bic_r(v1, v95);
			return bsl_r(v97, v36, v96);
		}
	}
}

/// `bloom_word_at`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaab990bb8daae247(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: R<1>, a3: R<1>) -> R<1> {
	let mut v2: R<1>;
	let mut v9: u64;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: u64;
	let mut v15: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: bool;
	let mut v21: R<1>;
	let mut v26: R<2>;
	let mut v27: R<1>;
	let mut v30: R<2>;
	let mut v33: R<1>;
	let mut v37: R<1>;
	let mut v40: R<1>;
	let mut v44: R<1>;
	let mut v42: R<1>;
	'b3: {
		v2 = k;
		v9 = (l64(a0)[first(&v2) & 7] as u64);
		v11 = eq64(a0, splat64(v9 as u64));
		v12 = bic_r(v2, v11);
		v13 = (l64(a1)[first(&v2) & 7] as u64);
		v15 = eq64(a1, splat64(v13 as u64));
		v16 = bic_r(v2, v15);
		v17 = orr_r(v12, v16);
		v18 = any(&v17);
		if v18 {
			v21 = ia4e0d2f3ca153a14(cx, fp.wrapping_add(2048), v2, a1, bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_div(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1])));
			v26 = lda_u64_o(add64(a0, cat_w(add_r(splat(400u32 as u32), mul_r(splat(8u32 as u32), v21)), R([vdupq_n_u32(0); 1]))), v2);
			v27 = lo::<1, 2>(v26);
			v30 = cat_w(and_r(v27, splat(((!7u32)) as u32)), R([vdupq_n_u32(0); 1]));
			v33 = lda_u32_o(add64(a0, cat_w(v27, R([vdupq_n_u32(0); 1]))), v2);
			v37 = lo::<1, 2>(add64(v30, mul64(sx64(v33), splat64((8i64 as i64) as u64))));
			v40 = add_r(v37, mul_r(splat(8u32 as u32), bsl_r(v2, { let w0 = words1(a3); let w1 = words1(a2); regs1(core::array::from_fn(|j| ((((w0[j] as u32)).checked_rem(((w1[j] as u32))).unwrap_or(0)) as u32))) }, R([vdupq_n_u32(0); 1]))));
			v44 = v40;
			break 'b3;
		} else {
			v42 = ide4318350fafa1d3(cx, fp.wrapping_add(0), v2, v9, v13, a2, a3);
			v44 = v42;
			break 'b3;
		}
	}
	return v44;
}

/// `clif_f17_size`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaadc88d09790bfe9(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32) -> u32 {
	let mut v1: R<1>;
	let mut v8: u64;
	let mut v10: u32;
	let mut v12: u32;
	let mut v17: u32;
	'b3: {
		v1 = k;
		v8 = icd8f8c4988549fc4(cx, fp.wrapping_add(2048), v1, a0, a1, a2, a3);
		v10 = (v8.wrapping_shr(32u64 as u32) as u32);
		v12 = idb9bd1453dcfa4a1(cx, fp.wrapping_add(2048), v1, a0, a1, a2, v10, ((v8 as u32)), 0u32, 1u32, a3);
		if ((v12 < 1u32)) {
			v17 = 1u32;
			break 'b3;
		} else {
			v17 = v12;
			break 'b3;
		}
	}
	return v17;
}

/// `own_alive`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaadf9c02bffe8c3e(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: u64;
	let mut v9: R<1>;
	let mut v10: R<1>;
	let mut v11: bool;
	let mut v14: R<1>;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: bool;
	let mut v21: R<1>;
	let mut v23: R<1>;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: R<2>;
	let mut v29: R<1>;
	let mut v30: R<1>;
	let mut v31: R<1>;
	let mut v32: bool;
	let mut v35: R<2>;
	let mut v36: R<1>;
	let mut v38: R<1>;
	let mut v41: R<1>;
	let mut v42: R<1>;
	'b5: {
		v1 = k;
		v7 = (l64(a0)[first(&v1) & 7] as u64);
		v9 = eq64(a0, splat64(v7 as u64));
		v10 = bic_r(v1, v9);
		v11 = any(&v10);
		if v11 {
			v14 = cne_r(lda_u8(add64(a0, splat64(64u64 as u64)), v1), R([vdupq_n_u32(0); 1]));
			v16 = ceq_r(v14, R([vdupq_n_u32(0); 1]));
			v17 = and_r(v1, v16);
			v18 = bic_r(v1, v17);
			v19 = any(&v18);
			if v19 {
				'b8: {
					v26 = lda_u32(add64(a0, splat64(44u64 as u64)), v18);
					v27 = sub_r(a1, v26);
					v28 = lda_u64(a0, v18);
					v29 = i0ec732a19d8d0894(cx, fp.wrapping_add(3584), v18, v28, v27);
					v30 = v29;
					v31 = and_r(v18, v30);
					v32 = any(&v31);
					if v32 {
						v35 = lda_u64(a0, v31);
						v36 = i6cdb46b6c563543f(cx, fp.wrapping_add(3584), v31, v35, v27);
						v38 = bsl_r(v31, R(core::array::from_fn(|r| vcgtq_s32(vreinterpretq_s32_u32(v36.0[r]), vreinterpretq_s32_u32(splat((0i64 as i32) as u32).0[r])))), v29);
						v41 = v38;
						break 'b8;
					} else {
						v41 = v29;
						break 'b8;
					}
				}
				v42 = bsl_r(v18, v41, splat(if true { u32::MAX } else { 0 }));
				v23 = v42;
				break 'b5;
			} else {
				v23 = splat(if true { u32::MAX } else { 0 });
				break 'b5;
			}
		} else {
			v21 = iaa03f4d9cea8e1aa(cx, fp.wrapping_add(0), v1, v7, a1);
			v23 = v21;
			break 'b5;
		}
	}
	return v23;
}

/// `k0_item`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaae0a0999029c17b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a3: u32, a4: u64, a5: u64) -> u32 {
	let mut v15: R<1>;
	let mut v46: u32;
	let mut v47: u64;
	let mut v48: u64;
	let mut v50: u64;
	let mut v52: u32;
	let mut v53: u64;
	let mut v55: u64;
	let mut v56: u32;
	let mut v59: u32;
	let mut v63: u64;
	let mut v64: u32;
	let mut v66: u32;
	let mut v67: u32;
	let mut v73: u32;
	let mut v75: u32;
	let mut v76: u64;
	let mut v77: u64;
	let mut v81: u64;
	let mut v82: u32;
	let mut v89: u64;
	let mut v92: u64;
	let mut v94: u32;
	let mut v97: u64;
	let mut v99: u32;
	let mut v102: u64;
	let mut v104: u32;
	let mut v107: u64;
	let mut v109: u32;
	let mut v112: u64;
	let mut v114: u32;
	let mut v117: u64;
	let mut v119: u32;
	let mut v122: u64;
	let mut v124: u32;
	let mut v127: u64;
	let mut v129: u32;
	let mut v132: u64;
	let mut v134: u32;
	let mut v137: u64;
	let mut v139: u32;
	let mut v142: u64;
	let mut v144: u32;
	let mut v153: u64;
	let mut v154: u32;
	let mut v156: u32;
	let mut v158: u32;
	let mut v164: u32;
	v15 = k;
	v46 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v47 = i3da52405010071fc(cx, fp.wrapping_add(14336), v15, a0, v46);
	v48 = (((a2 as u64)) as *const u64).read_unaligned();
	v50 = i3da52405010071fc(cx, fp.wrapping_add(20992), v15, a0, ((v48 as u32)));
	v52 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
	v53 = i3da52405010071fc(cx, fp.wrapping_add(14336), v15, a0, v52);
	v55 = (((v50.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
	v56 = (v55 as u32);
	v59 = 436u32.wrapping_add(4u32.wrapping_mul(v56.wrapping_add(1u32)));
	v63 = v47.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v56)) as u64)));
	v64 = (((v63 as u64)) as *const u32).read_unaligned();
	v66 = v59.wrapping_add(36u32.wrapping_mul(v64));
	v67 = 2u32.wrapping_mul(a3);
	v73 = (((v47.wrapping_add(((v66.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(0u32))) as u64))) as u64)) as *const u32).read_unaligned();
	(((a5 as u64)) as *mut u32).write_unaligned(v73);
	v75 = (((a5 as u64)) as *const u32).read_unaligned();
	v76 = (fp as u64).wrapping_add(7936);
	v77 = (fp as u64).wrapping_add(26624);
	i402dc5d17278ef1f(cx, fp.wrapping_add(14336), v15, a0, v50, v53, v75, v76.wrapping_sub(v77));
	core::ptr::copy((v76 as u64) as *const u8, (a4 as u64) as *mut u8, 176);
	v81 = a4.wrapping_add(176u64);
	v82 = (((a5 as u64)) as *const u32).read_unaligned();
	v89 = (((v50.wrapping_add(((352u32.wrapping_add(8u32.wrapping_mul(8u32.wrapping_mul(v82).wrapping_add(0u32))) as u64))) as u64)) as *const u64).read_unaligned();
	(((v81 as u64)) as *mut i64).write_unaligned(((v89 as i64)));
	v92 = a4.wrapping_add(184u64);
	v94 = (((v47.wrapping_add(388u64) as u64)) as *const u32).read_unaligned();
	(((v92 as u64)) as *mut i64).write_unaligned(((v94 as i64)));
	v97 = a4.wrapping_add(192u64);
	v99 = (((v47.wrapping_add(392u64) as u64)) as *const u32).read_unaligned();
	(((v97 as u64)) as *mut i64).write_unaligned(((v99 as i64)));
	v102 = a4.wrapping_add(200u64);
	v104 = (((v47.wrapping_add(396u64) as u64)) as *const u32).read_unaligned();
	(((v102 as u64)) as *mut i64).write_unaligned(((v104 as i64)));
	v107 = a4.wrapping_add(208u64);
	v109 = (((v47.wrapping_add(412u64) as u64)) as *const u32).read_unaligned();
	(((v107 as u64)) as *mut i64).write_unaligned(((v109 as i64)));
	v112 = a4.wrapping_add(216u64);
	v114 = (((v47.wrapping_add(416u64) as u64)) as *const u32).read_unaligned();
	(((v112 as u64)) as *mut i64).write_unaligned(((v114 as i64)));
	v117 = a4.wrapping_add(224u64);
	v119 = (((v47.wrapping_add(400u64) as u64)) as *const u32).read_unaligned();
	(((v117 as u64)) as *mut i64).write_unaligned(((v119 as i64)));
	v122 = a4.wrapping_add(232u64);
	v124 = (((v47.wrapping_add(404u64) as u64)) as *const u32).read_unaligned();
	(((v122 as u64)) as *mut i64).write_unaligned(((v124 as i64)));
	v127 = a4.wrapping_add(240u64);
	v129 = (((v47.wrapping_add(408u64) as u64)) as *const u32).read_unaligned();
	(((v127 as u64)) as *mut i64).write_unaligned(((v129 as i64)));
	v132 = a4.wrapping_add(248u64);
	v134 = (((v47.wrapping_add(420u64) as u64)) as *const u32).read_unaligned();
	(((v132 as u64)) as *mut i64).write_unaligned(((v134 as i64)));
	v137 = a4.wrapping_add(256u64);
	v139 = (((v47.wrapping_add(424u64) as u64)) as *const u32).read_unaligned();
	(((v137 as u64)) as *mut i64).write_unaligned(((v139 as i64)));
	v142 = a4.wrapping_add(264u64);
	v144 = (((v47.wrapping_add(428u64) as u64)) as *const u32).read_unaligned();
	(((v142 as u64)) as *mut i64).write_unaligned(((v144 as i64)));
	(((a4.wrapping_add(272u64) as u64)) as *mut u64).write_unaligned(v47);
	(((a4.wrapping_add(280u64) as u64)) as *mut u32).write_unaligned(v56);
	(((a4.wrapping_add(284u64) as u64)) as *mut u32).write_unaligned(a3);
	v153 = a4.wrapping_add(288u64);
	v154 = (((a5 as u64)) as *const u32).read_unaligned();
	(((v153 as u64)) as *mut u32).write_unaligned(v154);
	v156 = (((v63 as u64)) as *const u32).read_unaligned();
	v158 = v59.wrapping_add(36u32.wrapping_mul(v156));
	v164 = (((v47.wrapping_add(((v158.wrapping_add(4u32.wrapping_mul(v67.wrapping_add(1u32))) as u64))) as u64)) as *const u32).read_unaligned();
	return v164;
}

/// `named_blocks_named_blocks`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iaaed5363474c23e9(cx: Cx) {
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
	i041d8f8de7ea56d6(cx, fp.wrapping_add(8192), v1, v34, v35, v66, v67, v68);
	return;
}

/// `wave_filter_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5aa65295b45f0d(cx: &Cx, fp: *mut u8, k: R<1>, a27: u32, a28: R<1>) {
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
	let mut v12: R<1>;
	let mut v58: u32;
	let mut v60: u32;
	let mut v61: u32;
	let mut v62: u64;
	let mut v63: u64;
	let mut v66: R<2>;
	let mut v67: u64;
	let mut v69: u32;
	let mut v73: u32;
	let mut v77: u64;
	let mut v80: u64;
	let mut v86: u64;
	let mut v87: u64;
	let mut v88: u64;
	let mut v90: u32;
	let mut v91: bool;
	let mut v98: bool;
	let mut v95: u32;
	let mut v96: bool;
	let mut v103: R<1>;
	let mut v108: u32;
	let mut v110: R<1>;
	let mut v111: R<1>;
	let mut v112: R<1>;
	let mut v113: bool;
	let mut v116: R<1>;
	let mut v117: R<1>;
	let mut v118: R<1>;
	let mut v119: R<1>;
	let mut v120: bool;
	let mut v124: u32;
	let mut v125: u64;
	let mut v127: u32;
	let mut v128: u64;
	let mut v130: u32;
	let mut v132: u32;
	let mut v133: u32;
	let mut v134: u32;
	let mut v137: R<1>;
	let mut v138: u32;
	let mut v139: R<1>;
	let mut v140: R<1>;
	let mut v141: bool;
	let mut v147: R<1>;
	let mut v148: R<1>;
	let mut v149: bool;
	let mut v143: R<1>;
	let mut v144: R<1>;
	let mut v153: u32;
	let mut v160: u32;
	let mut v163: R<1>;
	let mut v164: R<1>;
	let mut v165: R<1>;
	let mut v166: R<1>;
	let mut v167: bool;
	let mut v170: bool;
	let mut v173: R<1>;
	let mut v174: R<1>;
	let mut v190: u32;
	let mut v180: R<1>;
	let mut v184: R<1>;
	let mut v175: R<1>;
	let mut v176: bool;
	let mut v201: u32;
	let mut v196: u32;
	let mut v197: u64;
	let mut v199: u32;
	let mut v186: u32;
	let mut v202: u64;
	let mut v203: u32;
	let mut v204: u64;
	let mut v206: u32;
	let mut v207: u32;
	let mut v212: u64;
	let mut v213: bool;
	let mut v222: u64;
	let mut v223: bool;
	let mut v230: u32;
	let mut v231: u64;
	let mut v234: u32;
	let mut v235: u64;
	let mut v236: u32;
	let mut v237: u64;
	let mut v239: u32;
	let mut v240: u64;
	let mut v243: R<1>;
	let mut v244: u32;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v247: bool;
	let mut v253: R<1>;
	let mut v254: R<1>;
	let mut v255: bool;
	let mut v249: R<1>;
	let mut v250: R<1>;
	let mut v258: u64;
	let mut v259: u32;
	let mut v266: u32;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v272: R<1>;
	let mut v273: bool;
	let mut v276: bool;
	let mut v279: R<1>;
	let mut v280: R<1>;
	let mut v284: u32;
	let mut v290: u64;
	let mut v295: R<1>;
	let mut v297: u32;
	let mut v303: u64;
	let mut v308: R<1>;
	let mut v281: R<1>;
	let mut v282: bool;
	let mut v310: u32;
	v12 = k;
	v58 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v60 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v61 = (((a3 as u64)) as *const u32).read_unaligned();
	v62 = (fp as u64).wrapping_add(7936);
	v63 = (fp as u64).wrapping_add(41984);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(25088), v12, v62.wrapping_sub(v63));
	v66 = fla((fp as u64).wrapping_add(7936), 176);
	v67 = (l64(v66)[first(&v12) & 7] as u64);
	core::ptr::copy((v67 as u64) as *const u8, (v62 as u64) as *mut u8, 176);
	v69 = i1589d6829c219f01(cx, fp.wrapping_add(25088), v12, a27);
	if ((v69 == 4294967295u32)) {
		return ;
	} else {
		'b5: {
			v73 = i31c96e1c255d59d3(cx, fp.wrapping_add(25088), v12, v69);
			v77 = a1.wrapping_add((((v69.wrapping_mul(v58) as u64)).wrapping_mul(4u64)));
			v80 = a2.wrapping_add(((v69.wrapping_mul(v60) as u64)));
			v86 = ((v69.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v87 = a4.wrapping_add(v86);
			v88 = a5.wrapping_add(v86);
			v90 = (((v88.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
			v91 = (v90 != 0u32);
			if v91 {
				v98 = v91;
				break 'b5;
			} else {
				v95 = (((v88.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
				v96 = (v95 != 0u32);
				v98 = v96;
				break 'b5;
			}
		}
		if v98 {
			return ;
		} else {
			v103 = add_r(splat(a27.wrapping_sub(v73).wrapping_mul(8u32) as u32), a28);
			v108 = (((v87.wrapping_add((((0u32.wrapping_add(v61) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
			v110 = cge_r(v103, splat(v108 as u32));
			v111 = and_r(v12, v110);
			v112 = bic_r(v12, v111);
			v113 = any(&v112);
			if v113 {
				v116 = cne_r(v103, splat(0u32 as u32));
				v117 = and_r(v112, v116);
				v118 = orr_r(v111, v117);
				v119 = bic_r(v112, v118);
				v120 = any(&v119);
				if v120 {
					v124 = (((v77.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
					v125 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v124);
					v127 = (((v77.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
					v128 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v127);
					v130 = (((v128.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
					v132 = (((v125.wrapping_add(496u64) as u64)) as *const u32).read_unaligned();
					v133 = 4u32.wrapping_add(v132);
					v134 = (((v80 as u64)) as *const u32).read_unaligned();
					(v137, v138, v139, v140) = (v119, 0u32, splat(0u32 as u32), splat(0u32 as u32));
					'l12: loop {
						'b17: {
							v141 = any(&v137);
							if v141 {
								v147 = splat(if ((v138 < v130)) { u32::MAX } else { 0 });
								v148 = and_r(v137, v147);
								v149 = any(&v148);
								if v149 {
									'b24: {
										v153 = (((v128.wrapping_add(324u64) as u64)) as *const u32).read_unaligned();
										v160 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v153.wrapping_mul(v138).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
										v163 = splat(if ((v160.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
										v164 = and_r(v148, v163);
										v165 = bic_r(v148, v164);
										v166 = bic_r(v165, v118);
										v167 = any(&v166);
										if v167 {
											v170 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v166, v125, v128, v138, v134);
											if v170 {
												v180 = bsl_r(v166, add_r(v139, splat(((v160 & 268435455u32)) as u32)), v139);
												(v173, v174) = (v180, v140);
												break 'b24;
											} else {
												v184 = bsl_r(v166, add_r(v140, splat(((v160 & 268435455u32)) as u32)), v140);
												(v173, v174) = (v139, v184);
												break 'b24;
											}
										} else {
											(v173, v174) = (v139, v140);
											break 'b24;
										}
									}
									v175 = bic_r(v148, v118);
									v176 = any(&v175);
									if v176 {
										v186 = v138.wrapping_add(1u32);
										(v137, v138, v139, v140) = (v175, v186, v173, v174);
										continue 'l12;
									} else {
										(v143, v144) = (v174, v173);
										break 'b17;
									}
								} else {
									(v143, v144) = (v140, v139);
									break 'b17;
								}
							} else {
								(v143, v144) = (v140, v139);
								break 'b17;
							}
						}
						if v120 {
							'b29: {
								v190 = (((v80.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
								if ((v190 != 0u32)) {
									v201 = 0u32;
									break 'b29;
								} else {
									v196 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
									v197 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v196);
									v199 = (((v197.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
									v201 = v199;
									break 'b29;
								}
							}
							v202 = v77.wrapping_add(28u64);
							v203 = (((v202 as u64)) as *const u32).read_unaligned();
							v204 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v203);
							v206 = (((v204.wrapping_add(320u64) as u64)) as *const u32).read_unaligned();
							v207 = 4u32.wrapping_mul(v133);
							v212 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v207 as u32), add_r(splat(v201 as u32), v143))), R([vdupq_n_u32(0); 1])))[first(&v119) & 7] as u64);
							v213 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v119, v88, 4u32, v212);
							if ((!v213)) {
								return ;
							} else {
								if v120 {
									v222 = (l64(cat_w(add_r(splat(384u32 as u32), mul_r(splat(v207 as u32), add_r(splat(v206 as u32), v144))), R([vdupq_n_u32(0); 1])))[first(&v119) & 7] as u64);
									v223 = idcafb06b740162c5(cx, fp.wrapping_add(25088), v119, v88, 7u32, v222);
									if ((!v223)) {
										return ;
									} else {
										if v120 {
											v230 = (((v77.wrapping_add(68u64) as u64)) as *const u32).read_unaligned();
											v231 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v230);
											i6aa9d44c78d80880(cx, fp.wrapping_add(25088), v119, v125, v128, v231, v130, v134, 5u32);
											v234 = (((v77.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
											v235 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v234);
											v236 = (((v202 as u64)) as *const u32).read_unaligned();
											v237 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v236);
											v239 = (((v77.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
											v240 = i3da52405010071fc(cx, fp.wrapping_add(25088), v119, v62, v239);
											(v243, v244, v245, v246) = (v119, 0u32, splat(v206 as u32), splat(v201 as u32));
											'l38: loop {
												'b43: {
													v247 = any(&v243);
													if v247 {
														v253 = splat(if ((v244 < v130)) { u32::MAX } else { 0 });
														v254 = and_r(v243, v253);
														v255 = any(&v254);
														if v255 {
															'b50: {
																v258 = v128.wrapping_add(324u64);
																v259 = (((v258 as u64)) as *const u32).read_unaligned();
																v266 = (((v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v259.wrapping_mul(v244).wrapping_add(3u32))) as u64))) as u64)) as *const u32).read_unaligned();
																v269 = splat(if ((v266.wrapping_shr(28u32 as u32) != 5u32)) { u32::MAX } else { 0 });
																v270 = and_r(v254, v269);
																v271 = bic_r(v254, v270);
																v272 = bic_r(v271, v118);
																v273 = any(&v272);
																if v273 {
																	v276 = i4352c662d3ba7db7(cx, fp.wrapping_add(25088), v272, v125, v128, v244, v134);
																	if v276 {
																		v284 = (((v258 as u64)) as *const u32).read_unaligned();
																		v290 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v284.wrapping_mul(v244).wrapping_add(3u32))) as u64)));
																		(((v290 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v245))[last(&v272)] as u32));
																		v295 = bsl_r(v272, add_r(v245, splat(((v266 & 268435455u32)) as u32)), v245);
																		(v279, v280) = (v295, v246);
																		break 'b50;
																	} else {
																		v297 = (((v258 as u64)) as *const u32).read_unaligned();
																		v303 = v128.wrapping_add(((384u32.wrapping_add(4u32.wrapping_mul(v297.wrapping_mul(v244).wrapping_add(3u32))) as u64)));
																		(((v303 as u64)) as *mut u32).write_unaligned((words1(orr_r(splat(1342177280u32 as u32), v246))[last(&v272)] as u32));
																		v308 = bsl_r(v272, add_r(v246, splat(((v266 & 268435455u32)) as u32)), v246);
																		(v279, v280) = (v245, v308);
																		break 'b50;
																	}
																} else {
																	(v279, v280) = (v245, v246);
																	break 'b50;
																}
															}
															v281 = bic_r(v254, v118);
															v282 = any(&v281);
															if v282 {
																v310 = v244.wrapping_add(1u32);
																(v243, v244, v245, v246) = (v281, v310, v279, v280);
																continue 'l38;
															} else {
																(v249, v250) = (v280, v279);
																break 'b43;
															}
														} else {
															(v249, v250) = (v246, v245);
															break 'b43;
														}
													} else {
														(v249, v250) = (v246, v245);
														break 'b43;
													}
												}
												if v120 {
													(((v235.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v249)[last(&v119)] as u32));
													(((v235.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													(((v237.wrapping_add(320u64) as u64)) as *mut u32).write_unaligned((words1(v250)[last(&v119)] as u32));
													(((v237.wrapping_add(324u64) as u64)) as *mut u32).write_unaligned(v133);
													return ;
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

/// `wave_head_scan`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab5e3750f5aec8e6(cx: Cx) {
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
	i8ac6eff4655a8cab(cx, fp.wrapping_add(8192), v1, v64, v65);
	return;
}

/// `ch_bound`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab6aa1a725d3dd8d(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<1>, a2: R<1>, a3: R<2>) -> R<1> {
	let mut v1: R<1>;
	let mut v7: R<1>;
	let mut v14: u32;
	let mut v16: R<1>;
	let mut v17: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: bool;
	let mut v26: R<1>;
	let mut v27: R<1>;
	let mut v28: bool;
	let mut v36: R<1>;
	let mut v39: R<1>;
	let mut v40: u32;
	let mut v41: R<1>;
	let mut v42: R<1>;
	let mut v22: R<1>;
	let mut v43: bool;
	let mut v54: R<1>;
	let mut v55: R<1>;
	let mut v56: bool;
	let mut v45: R<1>;
	let mut v46: R<1>;
	let mut v59: R<1>;
	let mut v61: R<1>;
	let mut v63: R<1>;
	let mut v64: R<1>;
	let mut v65: R<1>;
	let mut v66: R<1>;
	let mut v67: R<1>;
	let mut v68: bool;
	let mut v47: R<1>;
	let mut v51: R<1>;
	let mut v75: R<1>;
	let mut v76: R<1>;
	let mut v77: R<1>;
	let mut v78: R<1>;
	let mut v79: bool;
	let mut v82: R<1>;
	let mut v83: R<1>;
	let mut v89: R<1>;
	let mut v92: R<1>;
	let mut v93: R<2>;
	let mut v97: R<1>;
	let mut v103: R<1>;
	let mut v106: R<1>;
	let mut v84: R<1>;
	let mut v85: bool;
	let mut v107: R<1>;
	let mut v108: R<1>;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v112: u32;
	v1 = k;
	v7 = R([vdupq_n_u32(0); 1]);
	v14 = 0u32;
	(v16, v17, v18, v19) = (v1, splat(12u32 as u32), splat(v14 as u32), v7);
	'l1: loop {
		'b6: {
			v20 = any(&v16);
			if v20 {
				v26 = clt_r(v17, a2);
				v27 = and_r(v16, v26);
				v28 = any(&v27);
				if v28 {
					v36 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), add_r(v17, splat(2u32 as u32)))), R([vdupq_n_u32(0); 1]))), v27);
					(v39, v40, v41, v42) = (v27, 0u32, v18, v19);
					'l7: loop {
						'b12: {
							v43 = any(&v39);
							if v43 {
								v54 = clt_r(splat(v40 as u32), v36);
								v55 = and_r(v39, v54);
								v56 = any(&v55);
								if v56 {
									'b17: {
										v59 = add_r(v17, splat(8u32 as u32));
										v61 = add_r(v59, splat(4u32.wrapping_mul(v40) as u32));
										v63 = cge_r(v61, a2);
										v64 = and_r(v55, v63);
										v65 = bsl_r(v64, splat(4294967295u32 as u32), v41);
										v66 = orr_r(v42, v64);
										v67 = bic_r(v55, v66);
										v68 = any(&v67);
										if v68 {
											'b18: {
												v75 = lda_u32(add64(a0, cat_w(add_r(a1, mul_r(splat(4u32 as u32), v61)), R([vdupq_n_u32(0); 1]))), v67);
												v76 = ceq_r(v75, splat(1u32 as u32));
												v77 = v76;
												v78 = and_r(v67, v77);
												v79 = any(&v78);
												if v79 {
													v89 = add_r(a1, mul_r(splat(4u32 as u32), add_r(v61, splat(2u32 as u32))));
													v92 = lda_u32(add64(a0, cat_w(v89, R([vdupq_n_u32(0); 1]))), v78);
													v93 = cat_w(v92, R([vdupq_n_u32(0); 1]));
													v97 = lda_u32(add64(a0, cat_w(add_r(v89, splat(4u32 as u32)), R([vdupq_n_u32(0); 1]))), v78);
													v103 = bsl_r(v78, eq64(orr_r(v93, shl64(cat_w(v97, R([vdupq_n_u32(0); 1])), (32u64 as u32) % 64)), a3), v76);
													v106 = v103;
													break 'b18;
												} else {
													v106 = v76;
													break 'b18;
												}
											}
											v107 = v106;
											v108 = and_r(v67, v107);
											v109 = bsl_r(v108, v61, v65);
											v110 = orr_r(v66, v108);
											(v82, v83) = (v110, v109);
											break 'b17;
										} else {
											(v82, v83) = (v66, v65);
											break 'b17;
										}
									}
									v84 = bic_r(v55, v82);
									v85 = any(&v84);
									if v85 {
										v112 = v40.wrapping_add(1u32);
										(v39, v40, v41, v42) = (v84, v112, v83, v82);
										continue 'l7;
									} else {
										(v45, v46) = (v82, v83);
										break 'b12;
									}
								} else {
									(v45, v46) = (v42, v41);
									break 'b12;
								}
							} else {
								(v45, v46) = (v42, v41);
								break 'b12;
							}
						}
						v47 = bic_r(v27, v45);
						v51 = bsl_r(v47, add_r(v17, add_r(splat(8u32 as u32), mul_r(splat(4u32 as u32), v36))), v17);
						(v16, v17, v18, v19) = (v47, v51, v46, v45);
						continue 'l1;
					}
				} else {
					break 'b6;
				}
			} else {
				break 'b6;
			}
		}
		v22 = bic_r(v1, v19);
		return bsl_r(v22, splat(4294967295u32 as u32), v18);
	}
}

/// `po_rows`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iab7af8b97948729c(cx: &Cx, fp: *mut u8, k: R<1>, a0: R<2>, a1: R<2>, a2: u32) -> R<2> {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v39: u64;
	let mut v8: R<2>;
	let mut v40: u64;
	let mut v9: R<1>;
	let mut v11: R<1>;
	let mut v12: R<1>;
	let mut v13: R<1>;
	let mut v14: bool;
	let mut v16: R<1>;
	let mut v18: R<1>;
	let mut v19: R<1>;
	let mut v20: R<1>;
	let mut v21: R<1>;
	let mut v22: R<1>;
	let mut v23: R<1>;
	let mut v25: R<1>;
	let mut v26: R<1>;
	let mut v27: bool;
	let mut v30: R<2>;
	let mut v32: R<2>;
	let mut v33: R<2>;
	let mut v36: R<2>;
	let mut v37: R<2>;
	'b5: {
		v1 = k;
		v7 = fla((fp as u64).wrapping_add(9216), 4);
		v39 = (fp as u64).wrapping_add(9216);
		v8 = fla((fp as u64).wrapping_add(9472), 4);
		v40 = (fp as u64).wrapping_add(9472);
		v9 = i1619cbc0c769e60a(cx, fp.wrapping_add(10752), v1, a0, a1, splat(a2 as u32), v39, v40);
		v11 = ceq_r(v9, splat(4294967295u32 as u32));
		v12 = and_r(v1, v11);
		v13 = bic_r(v1, v12);
		v14 = any(&v13);
		if v14 {
			'b6: {
				v16 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r))));
				v18 = cne_r(v16, splat(4294967295u32 as u32));
				v19 = and_r(v13, v18);
				v20 = bic_r(v13, v18);
				v21 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9472)).wrapping_add(0) as *const u32).add(8 * r))));
				v22 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(9216)).wrapping_add(0) as *const u32).add(8 * r))));
				v23 = bsl_r(v20, v22, v21);
				v25 = ceq_r(v23, splat(4294967295u32 as u32));
				v26 = bic_r(v13, v25);
				v27 = any(&v26);
				if v27 {
					v32 = if85d84a1055635df(cx, fp.wrapping_add(10752), v26, a0, v23, splat64(0u64 as u64), splat(0u32 as u32));
					v33 = bsl_w(v26, v32, splat64(0u64 as u64));
					v36 = v33;
					break 'b6;
				} else {
					v36 = splat64(0u64 as u64);
					break 'b6;
				}
			}
			v37 = bsl_w(v13, v36, splat64(0u64 as u64));
			v30 = v37;
			break 'b5;
		} else {
			v30 = splat64(0u64 as u64);
			break 'b5;
		}
	}
	return v30;
}

/// `k0_pass_place_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabaf43ccc515798b(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v5: R<1>;
	let mut v13: u32;
	let mut v14: u64;
	let mut v15: u64;
	let mut v17: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v22: u64;
	let mut v23: u32;
	let mut v25: u64;
	let mut v35: u32;
	let mut v33: u32;
	'b3: {
		v5 = k;
		v13 = (((a1.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		v14 = i3da52405010071fc(cx, fp.wrapping_add(9216), v5, a0, v13);
		v15 = (((a2 as u64)) as *const u64).read_unaligned();
		v17 = i3da52405010071fc(cx, fp.wrapping_add(15872), v5, a0, ((v15 as u32)));
		v19 = (((a1.wrapping_add(56u64) as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(9216), v5, a0, v19);
		v22 = (((v17.wrapping_add(328u64) as u64)) as *const u64).read_unaligned();
		v23 = (v22 as u32);
		v25 = (((v14.wrapping_add(320u64) as u64)) as *const u64).read_unaligned();
		if ((v25 != 18446744073709551615u64)) {
			v35 = 0u32;
			break 'b3;
		} else {
			v33 = (((v14.wrapping_add(((436u32.wrapping_add(4u32.wrapping_mul(v23)) as u64))) as u64)) as *const u32).read_unaligned();
			v35 = v33;
			break 'b3;
		}
	}
	return v35;
}

/// `merge_xpasses_items_n`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabc37998797618a1(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: u64, a2: u64, a4: u64, a5: u64) -> u32 {
	let a3: u64 = (*cx.argv.add(3) as u64);
	let mut v3: R<1>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v17: u32;
	let mut v18: u64;
	let mut v19: u32;
	let mut v20: u64;
	let mut v21: u64;
	let mut v22: u64;
	let mut v26: u64;
	let mut v27: u32;
	let mut v28: u64;
	let mut v29: u64;
	let mut v31: u64;
	let mut v33: u32;
	let mut v45: u32;
	let mut v38: u64;
	let mut v40: u32;
	let mut v42: u32;
	let mut v49: u32;
	let mut v50: u64;
	let mut v51: u64;
	let mut v54: u32;
	let mut v55: u64;
	let mut v59: u32;
	let mut v60: u32;
	let mut v62: u64;
	let mut v64: u32;
	let mut v65: u32;
	let mut v67: u32;
	let mut v72: u32;
	let mut v73: u32;
	'b3: {
		v3 = k;
		v12 = (fp as u64).wrapping_add(7424);
		v13 = (fp as u64).wrapping_add(59904);
		i1a24eaf414c40895(cx, fp.wrapping_add(39936), v3, a0, a1, a2, false, v12.wrapping_sub(v13));
		v17 = (((v12.wrapping_add(212u64) as u64)) as *const u32).read_unaligned();
		v18 = a1.wrapping_add(4u64);
		v19 = (((v18 as u64)) as *const u32).read_unaligned();
		v20 = i3da52405010071fc(cx, fp.wrapping_add(39936), v3, a0, v19);
		v21 = (fp as u64).wrapping_add(21248);
		v22 = (fp as u64).wrapping_add(43008);
		i7e58f0dc5a9ddae0(cx, fp.wrapping_add(39936), v3, v20, v17, v21.wrapping_sub(v22));
		v26 = (((v21.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
		v27 = (((v18 as u64)) as *const u32).read_unaligned();
		v28 = i3da52405010071fc(cx, fp.wrapping_add(39936), v3, a0, v27);
		v29 = (fp as u64).wrapping_add(39936);
		core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
		v31 = (((v29 as u64)) as *const u64).read_unaligned();
		v33 = (((v31.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
		if ((v33 != 0u32)) {
			v45 = 0u32;
			break 'b3;
		} else {
			'b6: {
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v38 = (((v29 as u64)) as *const u64).read_unaligned();
				v40 = (((v38.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
				v42 = (((v26.wrapping_add(24u64) as u64)) as *const u32).read_unaligned();
				if ((v42 < v40)) {
					v49 = v40;
					break 'b6;
				} else {
					v49 = 0u32;
					break 'b6;
				}
			}
			'b9: {
				v50 = (fp as u64).wrapping_add(25600);
				v51 = (fp as u64).wrapping_add(55808);
				ica80115f6ed6b5f5(cx, fp.wrapping_add(39936), v3, v12, v50.wrapping_sub(v51));
				v54 = (((v50 as u64)) as *const u32).read_unaligned();
				v55 = (fp as u64).wrapping_add(32512);
				ica80115f6ed6b5f5(cx, fp.wrapping_add(39936), v3, v12, v55.wrapping_sub(v51));
				v59 = (((v55.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
				v60 = v54.wrapping_add(v59);
				core::ptr::copy((v21 as u64) as *const u8, (v29 as u64) as *mut u8, 64);
				v62 = (((v29 as u64)) as *const u64).read_unaligned();
				v64 = (((v62.wrapping_add(4u64) as u64)) as *const u32).read_unaligned();
				v65 = v60.wrapping_mul(v64);
				v67 = (((v26.wrapping_add(32u64) as u64)) as *const u32).read_unaligned();
				if ((v67 < v65)) {
					v72 = v65;
					break 'b9;
				} else {
					v72 = 0u32;
					break 'b9;
				}
			}
			v73 = v49.wrapping_add(v72);
			v45 = v73;
			break 'b3;
		}
	}
	return v45;
}

/// `state_get`, called.
#[inline(never)]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabc5cf5a2338ffdd(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u32, a3: u32) -> R<2> {
	let mut v0: R<1>;
	let mut v5: R<1>;
	let mut v6: R<2>;
	let mut v7: u64;
	let mut v8: u64;
	let mut v11: R<2>;
	v0 = k;
	v5 = ifc8e1fabad73610e(cx, fp.wrapping_add(9728), v0, a0, a1, a2);
	v6 = fla((fp as u64).wrapping_add(6400), 80);
	v7 = (fp as u64).wrapping_add(6400);
	v8 = (fp as u64).wrapping_add(18432);
	ibde4873f92057c3c(cx, fp.wrapping_add(9728), v0, a0, v5, v7.wrapping_sub(v8));
	v11 = i1e82e4c9d62ac2e7(cx, fp.wrapping_add(9728), v0, v6, splat(a2 as u32), splat(a3 as u32));
	return v11;
}

/// `merge_header_items`'s chunk of every lane.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabd18b564886b576(cx: Cx) {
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
	i6e9e8966b15fc961(cx, fp.wrapping_add(8192), v1, v64);
	return;
}

/// `rr_text`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iabf5049b04f59d73(cx: &Cx, fp: *mut u8, k: R<1>, a0: u64, a1: R<1>, a2: u64) {
	let mut v1: R<1>;
	let mut v7: R<2>;
	let mut v9: u64;
	let mut v11: R<2>;
	let mut v12: u64;
	let mut v13: u64;
	let mut v14: u64;
	let mut v15: u64;
	let mut v16: R<1>;
	let mut v18: R<2>;
	let mut v19: u64;
	let mut v20: u64;
	let mut v21: R<1>;
	let mut v23: R<2>;
	let mut v25: R<2>;
	v1 = k;
	v7 = fla((fp as u64).wrapping_add(512), 24);
	zrob((fp as u64).wrapping_add(512), &v1, 24);
	v9 = (((a0 as u64)) as *const u64).read_unaligned();
	stj_u64(v1, splat64(v9 as u64), |j| (((fp as u64).wrapping_add(512)).wrapping_add(j as u64 * 24)) as *mut u8);
	v11 = fla((fp as u64).wrapping_add(520), 24);
	v12 = a0.wrapping_add(8u64);
	v13 = (((v12 as u64)) as *const u64).read_unaligned();
	v14 = a0.wrapping_add(40u64);
	v15 = (((v12 as u64)) as *const u64).read_unaligned();
	v16 = idaf6bc66bea4a3f2(cx, fp.wrapping_add(2560), v1, v13, v14, v15, a1);
	stj_u32(v1, v16, |j| (((fp as u64).wrapping_add(520)).wrapping_add(j as u64 * 24)) as *mut u8);
	v18 = fla((fp as u64).wrapping_add(524), 24);
	v19 = (((v12 as u64)) as *const u64).read_unaligned();
	v20 = (((v12 as u64)) as *const u64).read_unaligned();
	v21 = i1d56c0e2e1b8a91a(cx, fp.wrapping_add(2560), v1, v19, v14, v20, a1);
	stj_u32(v1, v21, |j| (((fp as u64).wrapping_add(524)).wrapping_add(j as u64 * 24)) as *mut u8);
	v23 = fla((fp as u64).wrapping_add(528), 24);
	stj_u8(v1, and_r(splat(if false { u32::MAX } else { 0 }), splat(1)), |j| (((fp as u64).wrapping_add(528)).wrapping_add(j as u64 * 24)) as *mut u8);
	v25 = fla((fp as u64).wrapping_add(1536), 24);
	cpyb((fp as u64).wrapping_add(1536).wrapping_add((a2 as u64)), (fp as u64).wrapping_add(512), &v1, 24);
	return ;
}

/// `intern_scan_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac2affcd9e8cbad2(cx: &Cx, fp: *mut u8, k: R<1>, a27: u64, a28: u64, a29: u32, a30: R<1>, a31: u32) {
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
	let mut v13: R<1>;
	let mut v57: bool;
	let mut v58: u32;
	let mut v69: u64;
	let mut v76: u32;
	let mut v78: u32;
	let mut v79: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v84: R<2>;
	let mut v85: u64;
	let mut v87: u32;
	let mut v91: u32;
	let mut v95: u64;
	let mut v98: u64;
	let mut v104: u64;
	let mut v105: u64;
	let mut v106: u64;
	let mut v107: u32;
	let mut v109: R<1>;
	let mut v110: R<1>;
	let mut v111: bool;
	let mut v113: u64;
	let mut v118: u32;
	let mut v119: bool;
	let mut v133: R<1>;
	let mut v130: u32;
	let mut v131: bool;
	let mut v124: u32;
	let mut v125: bool;
	let mut v134: R<1>;
	let mut v135: R<1>;
	let mut v137: u32;
	let mut v146: R<1>;
	let mut v142: u32;
	let mut v144: R<1>;
	let mut v150: R<2>;
	let mut v151: R<2>;
	let mut v152: u64;
	let mut v153: u64;
	let mut v158: u32;
	let mut v159: u64;
	let mut v160: u64;
	let mut v163: u64;
	let mut v165: u32;
	let mut v168: u64;
	let mut v170: u32;
	let mut v171: u64;
	let mut v173: u32;
	let mut v174: u64;
	let mut v175: R<2>;
	let mut v176: R<2>;
	let mut v178: R<1>;
	let mut v181: R<1>;
	let mut v182: R<2>;
	let mut v183: R<1>;
	let mut v184: u64;
	let mut v185: u64;
	let mut v186: u64;
	let mut v189: R<2>;
	let mut v190: R<2>;
	let mut v191: R<1>;
	let mut v193: R<1>;
	let mut v194: R<1>;
	let mut v195: R<1>;
	let mut v196: R<1>;
	let mut v198: R<1>;
	let mut v199: u64;
	let mut v201: u64;
	let mut v202: u64;
	let mut v203: u32;
	let mut v207: u32;
	let mut v209: u64;
	let mut v210: u32;
	let mut v214: u32;
	let mut v216: u64;
	let mut v217: u32;
	let mut v221: u32;
	let mut v223: u64;
	let mut v224: u32;
	let mut v228: u32;
	let mut v231: u32;
	let mut v235: u64;
	let mut v239: u64;
	let mut v241: R<1>;
	let mut v242: u32;
	let mut v243: R<1>;
	let mut v244: R<1>;
	let mut v245: R<1>;
	let mut v246: R<1>;
	let mut v147: R<1>;
	let mut v247: bool;
	let mut v251: R<1>;
	let mut v252: R<1>;
	let mut v253: bool;
	let mut v256: u64;
	let mut v258: u32;
	let mut v261: R<1>;
	let mut v262: R<1>;
	let mut v263: R<1>;
	let mut v265: R<2>;
	let mut v267: R<1>;
	let mut v268: R<1>;
	let mut v269: R<1>;
	let mut v270: R<1>;
	let mut v271: R<1>;
	let mut v273: R<1>;
	let mut v274: R<1>;
	let mut v275: bool;
	let mut v278: R<2>;
	let mut v279: R<2>;
	let mut v280: u64;
	let mut v281: u64;
	let mut v284: R<2>;
	let mut v288: R<1>;
	let mut v290: R<1>;
	let mut v292: R<1>;
	let mut v293: R<1>;
	let mut v294: R<1>;
	let mut v295: R<1>;
	let mut v298: R<1>;
	let mut v299: R<1>;
	let mut v300: R<1>;
	let mut v645: u64;
	let mut v646: u32;
	let mut v301: R<1>;
	let mut v302: R<1>;
	let mut v303: R<1>;
	let mut v304: bool;
	let mut v306: R<2>;
	let mut v307: R<2>;
	let mut v310: R<2>;
	let mut v311: R<2>;
	let mut v313: R<2>;
	let mut v314: R<1>;
	let mut v317: R<1>;
	let mut v318: R<1>;
	let mut v319: R<1>;
	let mut v320: R<1>;
	let mut v321: R<1>;
	let mut v322: R<1>;
	let mut v325: R<2>;
	let mut v326: R<1>;
	let mut v327: R<1>;
	let mut v330: R<1>;
	let mut v333: R<2>;
	let mut v334: R<1>;
	let mut v338: R<1>;
	let mut v339: u32;
	let mut v340: R<1>;
	let mut v341: bool;
	let mut v352: R<1>;
	let mut v355: R<1>;
	let mut v356: R<1>;
	let mut v357: bool;
	let mut v343: R<1>;
	let mut v360: u32;
	let mut v363: u64;
	let mut v364: u32;
	let mut v365: bool;
	let mut v345: R<1>;
	let mut v346: R<1>;
	let mut v347: R<1>;
	let mut v348: R<1>;
	let mut v349: bool;
	let mut v372: u32;
	let mut v374: R<1>;
	let mut v377: R<1>;
	let mut v401: R<2>;
	let mut v402: R<1>;
	let mut v405: R<1>;
	let mut v378: R<1>;
	let mut v379: R<1>;
	let mut v380: bool;
	let mut v406: R<1>;
	let mut v407: R<1>;
	let mut v408: u64;
	let mut v409: u64;
	let mut v412: u64;
	let mut v416: u64;
	let mut v417: u32;
	let mut v421: u32;
	let mut v423: u64;
	let mut v424: u32;
	let mut v428: u32;
	let mut v430: u64;
	let mut v431: u32;
	let mut v435: u32;
	let mut v436: R<2>;
	let mut v437: R<1>;
	let mut v440: R<1>;
	let mut v441: R<1>;
	let mut v442: R<1>;
	let mut v443: R<2>;
	let mut v444: R<1>;
	let mut v448: R<1>;
	let mut v449: R<1>;
	let mut v450: R<1>;
	let mut v451: R<1>;
	let mut v455: R<1>;
	let mut v456: R<1>;
	let mut v457: bool;
	let mut v382: u32;
	let mut v383: R<2>;
	let mut v384: u64;
	let mut v385: u64;
	let mut v388: R<2>;
	let mut v389: R<1>;
	let mut v390: R<1>;
	let mut v393: R<1>;
	let mut v460: u32;
	let mut v461: u32;
	let mut v464: i32;
	let mut v465: u64;
	let mut v468: i32;
	let mut v472: u32;
	let mut v473: R<1>;
	let mut v474: R<1>;
	let mut v475: R<2>;
	let mut v476: R<2>;
	let mut v477: R<1>;
	let mut v496: R<1>;
	let mut v497: R<1>;
	let mut v498: R<1>;
	let mut v481: R<1>;
	let mut v482: R<1>;
	let mut v394: R<1>;
	let mut v395: R<1>;
	let mut v396: R<1>;
	let mut v499: bool;
	let mut v485: R<1>;
	let mut v487: u32;
	let mut v488: R<2>;
	let mut v490: u32;
	let mut v493: R<1>;
	let mut v494: bool;
	let mut v398: u32;
	let mut v550: R<2>;
	let mut v551: R<2>;
	let mut v552: R<1>;
	let mut v553: R<1>;
	let mut v554: R<1>;
	let mut v557: R<1>;
	let mut v558: R<1>;
	let mut v559: bool;
	let mut v501: R<1>;
	let mut v589: R<1>;
	let mut v590: u32;
	let mut v564: R<1>;
	let mut v565: u32;
	let mut v566: R<1>;
	let mut v503: u32;
	let mut v504: u32;
	let mut v505: u32;
	let mut v507: i32;
	let mut v508: u64;
	let mut v511: i32;
	let mut v513: i32;
	let mut v514: u32;
	let mut v515: R<1>;
	let mut v518: R<1>;
	let mut v520: R<2>;
	let mut v521: R<1>;
	let mut v527: u32;
	let mut v528: u32;
	let mut v530: i32;
	let mut v531: u64;
	let mut v534: i32;
	let mut v536: i32;
	let mut v537: u32;
	let mut v538: R<1>;
	let mut v541: R<1>;
	let mut v545: u32;
	let mut v546: R<1>;
	let mut v548: R<1>;
	let mut v597: R<1>;
	let mut v598: R<1>;
	let mut v599: bool;
	let mut v567: bool;
	let mut v601: R<2>;
	let mut v605: R<1>;
	let mut v606: R<1>;
	let mut v607: R<1>;
	let mut v608: bool;
	let mut v611: R<1>;
	let mut v570: R<1>;
	let mut v571: R<1>;
	let mut v572: bool;
	let mut v614: R<2>;
	let mut v615: R<1>;
	let mut v616: R<1>;
	let mut v617: R<1>;
	let mut v618: R<1>;
	let mut v619: u32;
	let mut v620: R<1>;
	let mut v624: R<1>;
	let mut v625: R<1>;
	let mut v630: R<1>;
	let mut v576: R<1>;
	let mut v578: R<2>;
	let mut v579: R<1>;
	let mut v580: u32;
	let mut v631: R<1>;
	let mut v632: R<1>;
	let mut v634: R<1>;
	let mut v638: R<1>;
	let mut v641: R<2>;
	let mut v642: R<1>;
	let mut v586: u32;
	v13 = k;
	v57 = false;
	v58 = 0u32;
	v69 = 0u64;
	v76 = (((a3.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
	v78 = (((a3.wrapping_add(16u64) as u64)) as *const u32).read_unaligned();
	v79 = (((a3 as u64)) as *const u32).read_unaligned();
	v80 = (fp as u64).wrapping_add(8704);
	v81 = (fp as u64).wrapping_add(63488);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(46592), v13, v80.wrapping_sub(v81));
	v84 = fla((fp as u64).wrapping_add(8704), 176);
	v85 = (l64(v84)[first(&v13) & 7] as u64);
	core::ptr::copy((v85 as u64) as *const u8, (v80 as u64) as *mut u8, 176);
	v87 = i1589d6829c219f01(cx, fp.wrapping_add(46592), v13, a29);
	if ((v87 == 4294967295u32)) {
		return ;
	} else {
		'b7: {
			v91 = i31c96e1c255d59d3(cx, fp.wrapping_add(46592), v13, v87);
			v95 = a1.wrapping_add((((v87.wrapping_mul(v76) as u64)).wrapping_mul(4u64)));
			v98 = a2.wrapping_add(((v87.wrapping_mul(v78) as u64)));
			v104 = ((v87.wrapping_mul((((137u32 & ((!15u32)))).wrapping_add(192u32))) as u64)).wrapping_mul(4u64);
			v105 = a4.wrapping_add(v104);
			v106 = a5.wrapping_add(v104);
			v107 = a29.wrapping_sub(v91);
			v109 = ceq_r(a30, splat(0u32 as u32));
			v110 = and_r(v13, v109);
			v111 = any(&v110);
			if v111 {
				'b8: {
					v113 = a27.wrapping_add(0u64);
					v118 = (((v105.wrapping_add((((0u32.wrapping_add(v79) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
					v119 = (v107 >= v118);
					if v119 {
						v133 = splat(if v119 { u32::MAX } else { 0 });
						break 'b8;
					} else {
						'b13: {
							v130 = (((v106.wrapping_add(360u64) as u64)) as *const u32).read_unaligned();
							v131 = (v130 != 0u32);
							if v131 {
								v146 = splat(if v131 { u32::MAX } else { 0 });
								break 'b13;
							} else {
								v142 = (((v106.wrapping_add(364u64) as u64)) as *const u32).read_unaligned();
								v144 = bsl_r(v110, splat(if ((v142 != 0u32)) { u32::MAX } else { 0 }), splat(if v131 { u32::MAX } else { 0 }));
								v146 = v144;
								break 'b13;
							}
						}
						v147 = bsl_r(v110, v146, splat(if v119 { u32::MAX } else { 0 }));
						v133 = v147;
						break 'b8;
					}
				}
				v134 = v133;
				v135 = bic_r(v110, v134);
				v137 = (words1(bsl_r(v135, splat(0u32 as u32), splat(1u32 as u32)))[first(&v110) & 7] as u32);
				(((v113 as u64)) as *mut u32).write_unaligned(v137);
				break 'b7;
			} else {
				break 'b7;
			}
		}
		v124 = (((a27.wrapping_add(0u64) as u64)) as *const u32).read_unaligned();
		v125 = (v124 != 0u32);
		if v125 {
			return ;
		} else {
			v150 = fla((fp as u64).wrapping_add(20992), 176);
			v151 = fla((fp as u64).wrapping_add(26624), 176);
			v152 = (fp as u64).wrapping_add(26624);
			v153 = (fp as u64).wrapping_add(59392);
			i88a1afb7ae91773a(cx, fp.wrapping_add(46592), v13, v80, v95, v98, v152.wrapping_sub(v153));
			cpyb((fp as u64).wrapping_add(20992), (fp as u64).wrapping_add(26624), &v13, 176);
			v158 = (((v95.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
			v159 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v158);
			v160 = (fp as u64).wrapping_add(32256);
			core::ptr::write_bytes((v160 as u64) as *mut u8, 0, 16);
			(((v160 as u64)) as *mut u64).write_unaligned(v159);
			v163 = (fp as u64).wrapping_add(32264);
			v165 = (((v159.wrapping_add(40u64) as u64)) as *const u32).read_unaligned();
			(((v163 as u64)) as *mut u32).write_unaligned(v165);
			v168 = (((v160.wrapping_add(0u64) as u64)) as *const u64).read_unaligned();
			v170 = (((v95.wrapping_add(12u64) as u64)) as *const u32).read_unaligned();
			v171 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v170);
			v173 = (((v95.wrapping_add(20u64) as u64)) as *const u32).read_unaligned();
			v174 = i3da52405010071fc(cx, fp.wrapping_add(46592), v13, v80, v173);
			v175 = fla((fp as u64).wrapping_add(21016), 176);
			v176 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v178 = lda_u32_o(add64(v176, splat64(332u64 as u64)), v13);
			v181 = ld_u32(((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64)) as *const u8, iota(0), 176);
			v182 = ld_u64(((fp as u64).wrapping_add(21016)) as *const u8, iota(0), 176);
			v183 = sub_r(v178, splat(1u32 as u32));
			v184 = (((fp as u64).wrapping_add(21016).wrapping_add(first(&v13) as u64 * 176)) as *const u64).read_unaligned();
			v185 = (fp as u64).wrapping_add(34304);
			v186 = (fp as u64).wrapping_add(49152);
			i5e967c0cfff14e76(cx, fp.wrapping_add(46592), v13, v184, v183, v185.wrapping_sub(v186));
			v189 = fla((fp as u64).wrapping_add(34304), 24);
			v190 = i0a09cef58e3e58f8(cx, fp.wrapping_add(46592), v13, v189);
			v191 = i794fa9a01e3b0bdc(cx, fp.wrapping_add(46592), v13, splat64(v160 as u64), v189, v190);
			v193 = ceq_r(v191, splat(4294967295u32 as u32));
			v194 = bic_r(v13, v193);
			v195 = bsl_r(v194, splat(0u32 as u32), v178);
			v196 = add_r(v195, splat(2u32 as u32));
			v198 = add_r(v196, mul_r(splat(2u32 as u32), v181));
			v199 = (fp as u64).wrapping_add(46592);
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v201 = (((v199 as u64)) as *const u64).read_unaligned();
			v202 = (fp as u64).wrapping_add(46600);
			v203 = (((v202 as u64)) as *const u32).read_unaligned();
			v207 = (((v201.wrapping_add(((v203.wrapping_add(0u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v209 = (((v199 as u64)) as *const u64).read_unaligned();
			v210 = (((v202 as u64)) as *const u32).read_unaligned();
			v214 = (((v209.wrapping_add(((v210.wrapping_add(16u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v216 = (((v199 as u64)) as *const u64).read_unaligned();
			v217 = (((v202 as u64)) as *const u32).read_unaligned();
			v221 = (((v216.wrapping_add(((v217.wrapping_add(24u32) as u64))) as u64)) as *const u32).read_unaligned();
			core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
			v223 = (((v199 as u64)) as *const u64).read_unaligned();
			v224 = (((v202 as u64)) as *const u32).read_unaligned();
			v228 = (((v223.wrapping_add(((v224.wrapping_add(48u32) as u64))) as u64)) as *const u32).read_unaligned();
			v231 = v228.wrapping_add(1u32).checked_div(4u32).unwrap_or(0).wrapping_mul(3u32);
			v235 = a28.wrapping_add((((2u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			v239 = a28.wrapping_add((((3u32.wrapping_mul(a31) as u64)).wrapping_mul(4u64)));
			(v241, v242, v243, v244, v245, v246) = (v13, 0u32, splat(if v57 { u32::MAX } else { 0 }), splat(if v57 { u32::MAX } else { 0 }), splat(v58 as u32), splat(v58 as u32));
			'l14: loop {
				'b19: {
					v247 = any(&v241);
					if v247 {
						v251 = clt_r(splat(v242 as u32), v198);
						v252 = and_r(v241, v251);
						v253 = any(&v252);
						if v253 {
							'b24: {
								v256 = id202cdbb5daf671c(cx, fp.wrapping_add(46592), v252, v150, v171, v195, v198, v242, v239, a30, a31, a27);
								v258 = (v256.wrapping_shr(32u64 as u32) as u32);
								v261 = clt_r(a30, splat(((v256 as u32)) as u32));
								v262 = and_r(v252, v261);
								v263 = bic_r(v252, v261);
								v265 = mul64(cat_w(a30, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64));
								v267 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v239 as u64))) as *const u32, a30.0[r], v262.0[r])));
								v268 = bsl_r(v263, splat(4294967295u32 as u32), v267);
								v269 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v243);
								v270 = bsl_r(v252, splat(if false { u32::MAX } else { 0 }), v244);
								v271 = bsl_r(v252, splat(4294967295u32 as u32), v245);
								v273 = cne_r(v268, splat(4294967295u32 as u32));
								v274 = and_r(v252, v273);
								v275 = any(&v274);
								if v275 {
									v278 = fla((fp as u64).wrapping_add(38656), 32);
									v279 = fla((fp as u64).wrapping_add(39680), 32);
									v280 = (fp as u64).wrapping_add(39680);
									v281 = (fp as u64).wrapping_add(54272);
									i4f40d567e671d3f9(cx, fp.wrapping_add(46592), v274, v150, v171, v174, v195, v268, v280.wrapping_sub(v281));
									v284 = add64(v278, splat64(0u64 as u64));
									cpy(at((fp as u64).wrapping_add(38656).wrapping_add(0u64), iota(0), 32), at((fp as u64).wrapping_add(39680).wrapping_add(0u64), iota(0), 32), &v274, 24);
									v288 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(24u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v290 = cne_r(ld_u8(((fp as u64).wrapping_add(39680).wrapping_add(25u64)) as *const u8, iota(0), 32), R([vdupq_n_u32(0); 1]));
									v292 = ld_u32(((fp as u64).wrapping_add(39680).wrapping_add(28u64)) as *const u8, iota(0), 32);
									v293 = bsl_r(v274, v288, v269);
									v294 = bsl_r(v274, v290, v270);
									v295 = bsl_r(v274, v292, v271);
									(v298, v299, v300) = (v293, v294, v295);
									break 'b24;
								} else {
									(v298, v299, v300) = (v269, v270, v271);
									break 'b24;
								}
							}
							'b27: {
								v301 = v298;
								v302 = and_r(v252, v301);
								v303 = bic_r(v252, v301);
								v304 = any(&v302);
								if v304 {
									v306 = fla((fp as u64).wrapping_add(38656), 32);
									v307 = i0a09cef58e3e58f8(cx, fp.wrapping_add(46592), v302, v306);
									v310 = v307;
									break 'b27;
								} else {
									v310 = splat64(v69 as u64);
									break 'b27;
								}
							}
							'b30: {
								v311 = bsl_w(v303, splat64(0u64 as u64), v310);
								if v304 {
									v313 = fla((fp as u64).wrapping_add(38656), 32);
									v314 = i794fa9a01e3b0bdc(cx, fp.wrapping_add(46592), v302, splat64(v160 as u64), v313, v311);
									v317 = v314;
									break 'b30;
								} else {
									v317 = splat(v58 as u32);
									break 'b30;
								}
							}
							v318 = bsl_r(v303, splat(4294967295u32 as u32), v317);
							v319 = and_r(v298, v299);
							v320 = ceq_r(v318, splat(4294967295u32 as u32));
							v321 = and_r(v319, v320);
							v322 = mul_r(splat(2u32 as u32), a30);
							v325 = add64(splat64(a28 as u64), mul64(cat_w(v322, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v326 = v321;
							v327 = bic_r(v252, v326);
							{ let i = words1(v322); stj_u32(v252, bsl_r(v327, splat(4294967295u32 as u32), v268), |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							v330 = add_r(v322, splat(1u32 as u32));
							v333 = add64(splat64(a28 as u64), mul64(cat_w(v330, R([vdupq_n_u32(0); 1])), splat64(4u64 as u64)));
							v334 = lo::<1, 2>(v311);
							{ let i = words1(v330); stj_u32(v252, v334, |j| ((0u64.wrapping_add((a28 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
							(v338, v339, v340) = (v252, 0u32, splat(4294967295u32 as u32));
							'l31: loop {
								'b36: {
									v341 = any(&v338);
									if v341 {
										v352 = and_r(v321, clt_r(splat(v339 as u32), a30));
										v355 = and_r(v352, ceq_r(v340, splat(4294967295u32 as u32)));
										v356 = and_r(v338, v355);
										v357 = any(&v356);
										if v357 {
											'b41: {
												v360 = 2u32.wrapping_mul(v339);
												v363 = a28.wrapping_add((((v360 as u64)).wrapping_mul(4u64)));
												v364 = (((v363 as u64)) as *const u32).read_unaligned();
												v365 = (v364 != 4294967295u32);
												if v365 {
													v372 = (((a28.wrapping_add((((v360.wrapping_add(1u32) as u64)).wrapping_mul(4u64))) as u64)) as *const u32).read_unaligned();
													v374 = bsl_r(v356, ceq_r(splat(v372 as u32), v334), splat(if v365 { u32::MAX } else { 0 }));
													v377 = v374;
													break 'b41;
												} else {
													v377 = splat(if v365 { u32::MAX } else { 0 });
													break 'b41;
												}
											}
											'b47: {
												v378 = v377;
												v379 = and_r(v356, v378);
												v380 = any(&v379);
												if v380 {
													v382 = (((v363 as u64)) as *const u32).read_unaligned();
													v383 = fla((fp as u64).wrapping_add(41984), 32);
													v384 = (fp as u64).wrapping_add(41984);
													v385 = (fp as u64).wrapping_add(54272);
													i4f40d567e671d3f9(cx, fp.wrapping_add(46592), v379, v150, v171, v174, v195, splat(v382 as u32), v384.wrapping_sub(v385));
													v388 = fla((fp as u64).wrapping_add(38656), 32);
													v389 = i0ea6ed5a14b37655(cx, fp.wrapping_add(46592), v379, v383, v388);
													v390 = bsl_r(v379, v389, v377);
													v393 = v390;
													break 'b47;
												} else {
													v393 = v377;
													break 'b47;
												}
											}
											v394 = v393;
											v395 = and_r(v356, v394);
											v396 = bsl_r(v395, splat(v339 as u32), v340);
											if v357 {
												v398 = v339.wrapping_add(1u32);
												(v338, v339, v340) = (v356, v398, v396);
												continue 'l31;
											} else {
												v343 = v396;
												break 'b36;
											}
										} else {
											v343 = v340;
											break 'b36;
										}
									} else {
										v343 = v340;
										break 'b36;
									}
								}
								'b42: {
									v345 = and_r(v321, ceq_r(v343, splat(4294967295u32 as u32)));
									v346 = v345;
									v347 = and_r(v252, v346);
									v348 = bic_r(v252, v346);
									v349 = any(&v347);
									if v349 {
										v401 = fla((fp as u64).wrapping_add(38656), 32);
										v402 = i1bc8c7539e1f5f5a(cx, fp.wrapping_add(46592), v347, v401);
										v405 = v402;
										break 'b42;
									} else {
										v405 = splat(v58 as u32);
										break 'b42;
									}
								}
								'b49: {
									v406 = bsl_r(v348, splat(0u32 as u32), v405);
									v407 = bsl_r(v348, splat(0u32 as u32), splat(1u32 as u32));
									v408 = (fp as u64).wrapping_add(42240);
									v409 = (fp as u64).wrapping_add(49664);
									i7866a5aa587751e9(cx, fp.wrapping_add(46592), v252, v407, a30, a31, a27, v408.wrapping_sub(v409));
									v412 = (fp as u64).wrapping_add(42752);
									i7866a5aa587751e9(cx, fp.wrapping_add(46592), v252, v406, a30, a31, a27, v412.wrapping_sub(v409));
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v416 = (((v199 as u64)) as *const u64).read_unaligned();
									v417 = (((v202 as u64)) as *const u32).read_unaligned();
									v421 = (((v416.wrapping_add(((v417.wrapping_add(32u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v423 = (((v199 as u64)) as *const u64).read_unaligned();
									v424 = (((v202 as u64)) as *const u32).read_unaligned();
									v428 = (((v423.wrapping_add(((v424.wrapping_add(40u32) as u64))) as u64)) as *const u32).read_unaligned();
									core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
									v430 = (((v199 as u64)) as *const u64).read_unaligned();
									v431 = (((v202 as u64)) as *const u32).read_unaligned();
									v435 = (((v430.wrapping_add(((v431.wrapping_add(56u32) as u64))) as u64)) as *const u32).read_unaligned();
									v436 = fla((fp as u64).wrapping_add(42240), 8);
									v437 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v440 = and_r(v345, clt_r(add_r(splat(v421 as u32), v437), splat(v214 as u32)));
									v441 = v440;
									v442 = and_r(v252, v441);
									v443 = fla((fp as u64).wrapping_add(42752), 8);
									v444 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
									v448 = and_r(v440, cle_r(add_r(add_r(splat(v428 as u32), v444), v406), splat(v221 as u32)));
									v449 = v448;
									v450 = and_r(v252, v449);
									v451 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
									v455 = and_r(v448, clt_r(add_r(splat(v435 as u32), v451), splat(v231 as u32)));
									v456 = and_r(v252, v455);
									v457 = any(&v456);
									if v457 {
										core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
										v460 = (((v202 as u64)) as *const u32).read_unaligned();
										v461 = v460.wrapping_add(88u32);
										v464 = (((v461 & ((!0u32)))) as i32);
										v465 = (((v199 as u64)) as *const u64).read_unaligned();
										v468 = (((v465.wrapping_add(((v461 as u64))) as u64)) as *const i32).read_unaligned();
										v472 = ((v464.wrapping_add(v468.wrapping_mul((1i64 as i32))) as u32)).wrapping_add(v428);
										v473 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
										v474 = add_r(splat(v472 as u32), v473);
										v475 = fla((fp as u64).wrapping_add(44800), 4);
										v476 = fla((fp as u64).wrapping_add(38664), 32);
										v477 = ld_u32(((fp as u64).wrapping_add(38664)) as *const u8, iota(0), 32);
										{ let v: R<1> = v477; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(44800)) as *mut u32).add(8 * r), v.0[r], v456.0[r]); } }
										(v496, v497, v498) = (v456, v246, v474);
										'l48: loop {
											'b58: {
												v499 = any(&v496);
												if v499 {
													v550 = fla((fp as u64).wrapping_add(38656), 32);
													v551 = fla((fp as u64).wrapping_add(45056), 4);
													v552 = i8cb1124d2f4c45da(cx, fp.wrapping_add(46592), v496, v550, v475, v551);
													v553 = bsl_r(v496, v552, v497);
													v554 = cne_r(v552, splat(0u32 as u32));
													v557 = and_r(v554, cne_r(v553, splat(4294967295u32 as u32)));
													v558 = and_r(v496, v557);
													v559 = any(&v558);
													if v559 {
														(v564, v565, v566) = (v558, 0u32, v498);
														'l60: loop {
															v567 = any(&v564);
															if v567 {
																v570 = clt_r(splat(v565 as u32), v553);
																v571 = and_r(v564, v570);
																v572 = any(&v571);
																if v572 {
																	v576 = bsl_r(v571, add_r(v566, splat(1u32 as u32)), v566);
																	v578 = add64(splat64(v168 as u64), cat_w(v566, R([vdupq_n_u32(0); 1])));
																	v579 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
																	v580 = 8u32.wrapping_mul(v565);
																	{ let i = words1(v566); stj_u8(v571, and_r(R(core::array::from_fn(|r| vshlq_u32(v579.0[r], vdupq_n_s32(-(((v580 as u32) % 32) as i32))))), splat(0xff)), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
																	if v572 {
																		v586 = v565.wrapping_add(1u32);
																		(v564, v565, v566) = (v571, v586, v576);
																		continue 'l60;
																	} else {
																		(v496, v497, v498) = (v558, v553, v576);
																		continue 'l48;
																	}
																} else {
																	(v496, v497, v498) = (v558, v553, v566);
																	continue 'l48;
																}
															} else {
																(v496, v497, v498) = (v558, v553, v566);
																continue 'l48;
															}
														}
													} else {
														v501 = v553;
														break 'b58;
													}
												} else {
													v501 = v497;
													break 'b58;
												}
											}
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v503 = (((v202 as u64)) as *const u32).read_unaligned();
											v504 = v503.wrapping_add(64u32);
											v505 = (!7u32);
											v507 = (((v504 & v505)) as i32);
											v508 = (((v199 as u64)) as *const u64).read_unaligned();
											v511 = (((v508.wrapping_add(((v504 as u64))) as u64)) as *const i32).read_unaligned();
											v513 = v507.wrapping_add(v511.wrapping_mul((8i64 as i32)));
											v514 = (v513 as u32);
											v515 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v518 = add_r(splat(v514 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v515)));
											v520 = add64(splat64(v168 as u64), cat_w(v518, R([vdupq_n_u32(0); 1])));
											v521 = ld_u32(((fp as u64).wrapping_add(42752)) as *const u8, iota(0), 8);
											{ let i = words1(v518); stj_u64(v456, cat_w(add_r(add_r(splat(v428 as u32), v521), v406), R([vdupq_n_u32(0); 1])), |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											core::ptr::copy((v160 as u64) as *const u8, (v199 as u64) as *mut u8, 16);
											v527 = (((v202 as u64)) as *const u32).read_unaligned();
											v528 = v527.wrapping_add(72u32);
											v530 = (((v528 & v505)) as i32);
											v531 = (((v199 as u64)) as *const u64).read_unaligned();
											v534 = (((v531.wrapping_add(((v528 as u64))) as u64)) as *const i32).read_unaligned();
											v536 = v530.wrapping_add(v534.wrapping_mul((8i64 as i32)));
											v537 = (v536 as u32);
											v538 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v541 = add_r(splat(v537 as u32), mul_r(splat(8u32 as u32), add_r(splat(v421 as u32), v538)));
											{ let i = words1(v541); stj_u64(v456, v311, |j| ((0u64.wrapping_add((v168 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
											v545 = v207.wrapping_add(v421);
											v546 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
											v548 = bsl_r(v456, add_r(splat(v545 as u32), v546), splat(4294967295u32 as u32));
											(v481, v482) = (v548, v501);
											break 'b49;
										}
									} else {
										(v481, v482) = (splat(4294967295u32 as u32), v246);
										break 'b49;
									}
								}
								'b59: {
									{ let i = words1(a30); stj_u32(v252, v481, |j| ((0u64.wrapping_add((v235 as u64))).wrapping_add(i[j] as u64 * 4)) as *mut u8); }
									v485 = bic_r(v252, v455);
									v487 = i2e80277ede116d37(cx, fp.wrapping_add(46592), v252, bsl_r(v485, splat(0u32 as u32), splat(1u32 as u32)), a30, a31, a27);
									v488 = fla((fp as u64).wrapping_add(44800), 4);
									v490 = i2e80277ede116d37(cx, fp.wrapping_add(46592), v252, bsl_r(v485, splat(0u32 as u32), v406), a30, a31, a27);
									{ let v: R<1> = splat(v490 as u32); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(44800)) as *mut u32).add(8 * r), v.0[r], v252.0[r]); } }
									v493 = and_r(v252, v109);
									v494 = any(&v493);
									if v494 {
										v589 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(44800)) as *const u32).add(8 * r))));
										v590 = (((fp as u64).wrapping_add(44800).wrapping_add(first(&v493) as u64 * 4)) as *const u32).read_unaligned();
										i3ac2702be93355fc(cx, fp.wrapping_add(46592), v493, v160, v207, v421, v487, v435, v428, v590);
										break 'b59;
									} else {
										break 'b59;
									}
								}
								'b67: {
									v597 = and_r(v298, cne_r(v300, splat(4294967295u32 as u32)));
									v598 = and_r(v252, v597);
									v599 = any(&v598);
									if v599 {
										'b70: {
											v601 = fla((fp as u64).wrapping_add(45056), 4);
											{ let v: R<1> = v318; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v598.0[r]); } }
											v605 = and_r(ceq_r(v299, R([vdupq_n_u32(0); 1])), v320);
											v606 = and_r(v598, v605);
											v607 = bic_r(v598, v605);
											v608 = any(&v606);
											if v608 {
												v614 = fla((fp as u64).wrapping_add(38656), 32);
												v615 = i794fa9a01e3b0bdc(cx, fp.wrapping_add(46592), v606, splat64(v160 as u64), v614, v311);
												v616 = cne_r(v615, splat(4294967295u32 as u32));
												v617 = v616;
												v618 = and_r(v606, v617);
												v619 = v207.wrapping_add(v421);
												v620 = ld_u32(((fp as u64).wrapping_add(42240)) as *const u8, iota(0), 8);
												v624 = and_r(v616, clt_r(v615, add_r(splat(v619 as u32), v620)));
												v625 = bic_r(v606, v624);
												{ let v: R<1> = bsl_r(v625, splat(0u32 as u32), v615); for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v606.0[r]); } }
												v630 = v615;
												break 'b70;
											} else {
												v630 = v482;
												break 'b70;
											}
										}
										v631 = and_r(v607, v346);
										v632 = bic_r(v607, v346);
										{ let v: R<1> = v481; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v631.0[r]); } }
										v634 = and_r(v632, v326);
										v638 = R(core::array::from_fn::<_, 1, _>(|r| gather_u32((0u64.wrapping_add((v235 as u64))) as *const u32, v343.0[r], v634.0[r])));
										{ let v: R<1> = v638; for r in 0..1 { store_masked_u32((((fp as u64).wrapping_add(45056)) as *mut u32).add(8 * r), v.0[r], v634.0[r]); } }
										v641 = add64(splat64(v171 as u64), cat_w(v300, R([vdupq_n_u32(0); 1])));
										v642 = R(core::array::from_fn::<_, 1, _>(|r| vld1q_u32((((fp as u64).wrapping_add(45056)) as *const u32).add(8 * r))));
										{ let i = words1(v300); stj_u32(v598, v642, |j| ((0u64.wrapping_add((v171 as u64))).wrapping_add(i[j] as u64 * 1)) as *mut u8); }
										v611 = v630;
										break 'b67;
									} else {
										v611 = v482;
										break 'b67;
									}
								}
								(v241, v242, v243, v244, v245, v246) = (v252, v258, v298, v299, v300, v611);
								continue 'l14;
							}
						} else {
							break 'b19;
						}
					} else {
						break 'b19;
					}
				}
				if v111 {
					v645 = v106.wrapping_add(380u64);
					v646 = (((fp as u64).wrapping_add(20992).wrapping_add(40u64).wrapping_add(4u64).wrapping_add(first(&v110) as u64 * 176)) as *const u32).read_unaligned();
					(((v645 as u64)) as *mut u32).write_unaligned(8u32.wrapping_add(8u32.wrapping_mul(v646)));
					return ;
				} else {
					return ;
				}
			}
		}
	}
}

/// `consolidate_open_items_inner`, called.
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
#[target_feature(enable = "avx2,bmi1,bmi2,lzcnt,popcnt")]
pub(super) unsafe fn iac40f22e01937d17(cx: &Cx, fp: *mut u8, k: R<1>, a27: R<1>) {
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
	let mut v39: u32;
	let mut v40: u32;
	let mut v42: u32;
	let mut v43: u64;
	let mut v44: u64;
	let mut v47: R<2>;
	let mut v48: u64;
	let mut v51: R<1>;
	let mut v52: R<1>;
	let mut v53: R<1>;
	let mut v54: bool;
	let mut v59: u64;
	let mut v61: u64;
	let mut v74: u32;
	let mut v80: u64;
	let mut v81: u64;
	let mut v82: u64;
	let mut v87: u32;
	let mut v88: bool;
	let mut v98: u32;
	let mut v99: bool;
	let mut v102: R<1>;
	let mut v113: R<1>;
	let mut v109: u32;
	let mut v111: R<1>;
	let mut v103: R<1>;
	let mut v104: R<1>;
	let mut v105: bool;
	let mut v115: R<1>;
	let mut v120: u64;
	let mut v121: u32;
	let mut v126: R<1>;
	let mut v128: u64;
	let mut v132: u32;
	let mut v134: u32;
	let mut v137: u32;
	v6 = k;
	v39 = 0u32;
	v40 = (((a3 as u64)) as *const u32).read_unaligned();
	v42 = (((a3.wrapping_add(8u64) as u64)) as *const u32).read_unaligned();
	v43 = (fp as u64).wrapping_add(7680);
	v44 = (fp as u64).wrapping_add(37376);
	i3ca0b1b865f67b87(cx, fp.wrapping_add(20480), v6, v43.wrapping_sub(v44));
	v47 = fla((fp as u64).wrapping_add(7680), 176);
	v48 = (l64(v47)[first(&v6) & 7] as u64);
	core::ptr::copy((v48 as u64) as *const u8, (v43 as u64) as *mut u8, 176);
	v51 = cne_r(a27, splat(0u32 as u32));
	v52 = and_r(v6, v51);
	v53 = bic_r(v6, v52);
	v54 = any(&v53);
	if v54 {
		'b7: {
			if ((v40 == 0u32)) {
				v59 = (fp as u64).wrapping_add(20480);
				core::ptr::copy((v43 as u64) as *const u8, (v59 as u64) as *mut u8, 176);
				v61 = i103b8b3bce299b15(cx, fp.wrapping_add(27136), v53, v59);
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
			if v54 {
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
										v111 = bsl_r(v53, splat(if ((v109 != 0u32)) { u32::MAX } else { 0 }), splat(if v99 { u32::MAX } else { 0 }));
										v113 = v111;
										break 'b19;
									}
								}
								v115 = bsl_r(v53, ceq_r(v113, R([vdupq_n_u32(0); 1])), splat(if v88 { u32::MAX } else { 0 }));
								v102 = v115;
								break 'b18;
							} else {
								v102 = splat(if v88 { u32::MAX } else { 0 });
								break 'b18;
							}
						}
						'b22: {
							v103 = v102;
							v104 = and_r(v53, v103);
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
							v126 = bic_r(v53, v103);
							if v105 {
								v128 = (fp as u64).wrapping_add(20480);
								core::ptr::copy((v43 as u64) as *const u8, (v128 as u64) as *mut u8, 176);
								v132 = 1u32;
								break 'b25;
							} else {
								v132 = v39;
								break 'b25;
							}
						}
						v134 = (words1(bsl_r(v126, splat(0u32 as u32), splat(v132 as u32)))[first(&v53) & 7] as u32);
						i85a55303f8996ecd(cx, fp.wrapping_add(20480), v53, v81, v134);
						if v54 {
							v137 = v74.wrapping_add(1u32);
							if v54 {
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
		if8b3e8c18ebdcca6(cx, fp.wrapping_add(20480), v53);
		return ;
	} else {
		return ;
	}
}

